// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original tables, workbooks and series with source-specific identities.
use super::lot_c::workbooks::{cell, count, label, numeric, values, worksheet};
use super::{invalid, unzip, Block, BrowserFile, Column, Result};
use calamine::{open_workbook_auto_from_rs, Reader, Sheets};
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;
mod clinical;
mod fields;
mod instruments;
#[cfg(all(feature = "net", not(target_os = "emscripten")))]
mod peat;
mod series;
type Book<'a> = Sheets<Cursor<&'a [u8]>>;
fn book(file: &BrowserFile) -> Result<Book<'_>> {
    open_workbook_auto_from_rs(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}
fn number(s: &str) -> Result<f64> {
    s.trim().parse::<f64>().map_err(invalid)
}
fn stem(name: &str) -> Result<&str> {
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| invalid("Invalid member name"))
}
fn archive(file: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let mut files = unzip(file)?;
    files.retain(|f| !f.name.starts_with("__MACOSX/"));
    files.sort_by(|a, b| a.name.cmp(&b.name));
    if files.windows(2).any(|p| p[0].name == p[1].name) {
        return Err(invalid("Duplicate original archive member"));
    }
    Ok(files)
}
fn block(name: &str, axis: Vec<f64>, x: Vec<Vec<f64>>, metadata: Vec<Column>) -> Result<Block> {
    if axis.len() < 2
        || !axis.iter().all(|n| n.is_finite())
        || !(axis.windows(2).all(|p| p[0] < p[1]) || axis.windows(2).all(|p| p[0] > p[1]))
        || x.iter().any(|r| {
            r.len() != axis.len()
                || r.iter().any(|x| x.is_infinite())
                || !r.iter().any(|x| x.is_finite())
        })
    {
        return Err(invalid(format!("{name}: invalid series or grid")));
    }
    Ok(Block {
        name: name.into(),
        axis,
        x,
        metadata,
        targets: vec![],
    })
}
fn cols(names: &[&str], rows: Vec<Vec<String>>) -> Result<Vec<Column>> {
    let mut output: Vec<Column> = names
        .iter()
        .map(|n| (n.to_string(), Vec::with_capacity(rows.len())))
        .collect();
    for row in rows {
        if row.len() != names.len() {
            return Err(invalid("Incomplete measurement labels"));
        }
        for ((_, values), value) in output.iter_mut().zip(row) {
            values.push(value)
        }
    }
    Ok(output)
}
type Read = fn(&[BrowserFile]) -> Result<Vec<Block>>;
fn reader(id: &str) -> Option<Read> {
    Some(match id {
        "locust_hemolymph" => fields::locust,
        "lena_delta" => fields::lena,
        "tomato_drought" => fields::tomato,
        "wheat_nutrients" => fields::wheat,
        "riotinto_rocks" => fields::rocks,
        "caco_nigella_atr" => instruments::cells,
        "ftpo_lorber_ftir" => instruments::polymer,
        "heritage_stones_ftir" => instruments::stones,
        "silver_paper_sers" => instruments::silver,
        "ferrierite_operando" => instruments::batch,
        #[cfg(all(feature = "net", not(target_os = "emscripten")))]
        "rewetspecs" => peat::project,
        "cervical_tissue_means" => tissues,
        "insulin_aggregate_atr" => insulin,
        "turmeric_chromate_ft_raman" => turmeric,
        "snow_bacteria" => snow,
        "carbyne_raman" => carbyne,
        "ev_temperature_atr" => clinical::ev,
        "murine_bones" => clinical::bones,
        "urine_spikes" => clinical::urine,
        "cell_nutrients" => clinical::nutrients,
        "immune_raman" => clinical::immune,
        "serum_cohort_sers" => clinical::serum,
        "soil_microplastics" => series::soil,
        "agricultural_particles" => series::particles,
        "plastictrace_raman_standards" => series::standards,
        _ => return None,
    })
}
pub(super) fn supports(id: &str) -> bool {
    reader(id).is_some()
}
pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    reader(id).ok_or_else(|| invalid("Unknown series"))?(files)
}

fn tissues(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut csv = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(files[0].bytes.as_slice());
    let ids: Vec<_> = csv
        .headers()
        .map_err(invalid)?
        .iter()
        .skip(1)
        .map(String::from)
        .collect();
    let mut x = vec![vec![]; ids.len()];
    let mut axis = vec![];
    for row in csv.records().skip(1) {
        let row = row.map_err(invalid)?;
        axis.push(number(&row[0].replace(',', "."))?);
        for (v, y) in row.iter().skip(1).zip(&mut x) {
            y.push(number(&v.replace(',', "."))?)
        }
    }
    Ok(vec![block(
        "Tissue means",
        axis,
        x,
        vec![
            ("observation_id".into(), ids.clone()),
            ("tissue_type".into(), ids),
        ],
    )?])
}

fn insulin(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut book = book(&files[0])?;
    let samples = book.worksheet_range("samples").map_err(invalid)?;
    let (n, w) = count(&samples)?;
    let ids: Vec<_> = (1..n).map(|i| format!("preparation_{i}")).collect();
    let mut meta = vec![
        ("observation_id".into(), ids.clone()),
        ("sample_id".into(), ids),
    ];
    for c in 0..w {
        let key = label(cell(&samples, 0, c));
        meta.push((
            if key == "column" {
                "native_preparation".into()
            } else {
                key
            },
            (1..n).map(|r| label(cell(&samples, r, c))).collect(),
        ));
    }
    let keys = &meta
        .iter()
        .find(|c| c.0 == "native_preparation")
        .ok_or_else(|| invalid("Missing preparation key"))?
        .1;
    let mut out = vec![];
    for name in ["raw", "corrected"] {
        let s = book.worksheet_range(name).map_err(invalid)?;
        let (rows, width) = count(&s)?;
        if width != n
            || (1..width)
                .map(|c| label(cell(&s, 0, c)))
                .ne(keys.iter().cloned())
        {
            return Err(invalid("Insulin preparation order mismatch"));
        }
        let x = (1..width)
            .map(|c| values(&s, 1..rows, c))
            .collect::<Result<_>>()?;
        out.push(block(name, values(&s, 1..rows, 0)?, x, meta.clone())?);
    }
    if out[0].axis != out[1].axis {
        return Err(invalid("Insulin axes differ"));
    }
    Ok(out)
}

fn turmeric(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut book = book(&files[1])?;
    let mut out = vec![];
    for (i, key) in [
        (1, "Spiked means"),
        (3, "Authentic means"),
        (4, "Vial blank"),
        (5, "Trial"),
    ] {
        let t = worksheet(&mut book, i)?;
        let (n, w) = count(&t)?;
        let start = if i == 1 { 2 } else { 1 };
        let axis = (start..w)
            .map(|c| numeric(cell(&t, 2, c)))
            .collect::<Result<_>>()?;
        let mut x = vec![];
        let mut rows = vec![];
        for r in 3..n {
            x.push(
                (start..w)
                    .map(|c| numeric(cell(&t, r, c)))
                    .collect::<Result<_>>()?,
            );
            let target = if matches!(i, 1 | 5) {
                (numeric(cell(&t, r, start - 1))? * 100.).to_string()
            } else {
                String::new()
            };
            rows.push(vec![
                format!("sheet_{i}_row_{}", r + 1),
                if i == 5 {
                    "Sample 7".into()
                } else {
                    label(cell(&t, r, 0))
                },
                target,
            ]);
        }
        out.push(block(
            key,
            axis,
            x,
            cols(
                &["observation_id", "source_material", "nominal_percent"],
                rows,
            )?,
        )?);
    }
    Ok(out)
}
fn snow(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let t = book(&files[0])?.worksheet_range("Ark1").map_err(invalid)?;
    let (n, w) = count(&t)?;
    let axis = (9..w)
        .map(|c| numeric(cell(&t, 0, c)))
        .collect::<Result<_>>()?;
    let mut x = vec![];
    let mut rows = vec![];
    let mut isolates = HashMap::new();
    for r in 1..n {
        let mut row: Vec<_> = (0..9).map(|c| label(cell(&t, r, c))).collect();
        if isolates
            .insert(row[3].clone(), row[1].clone())
            .is_some_and(|v| v != row[1])
        {
            return Err(invalid("Conflicting isolate genus"));
        }
        row.push(format!("isolate_{}", row[3]));
        row.push(format!("{}_{}", row[0], r + 1));
        rows.push(row);
        x.push(
            (9..w)
                .map(|c| numeric(cell(&t, r, c)))
                .collect::<Result<_>>()?,
        );
    }
    Ok(vec![block(
        "ftir",
        axis,
        x,
        cols(
            &[
                "code",
                "genus",
                "species",
                "isolate",
                "medium",
                "temperature",
                "conditions",
                "br",
                "tr",
                "sample_id",
                "observation_id",
            ],
            rows,
        )?,
    )?])
}

fn carbyne(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut book = book(&files[0])?;
    let mut result = vec![];
    let mut add = |name: &str, axis, x, ids: Vec<String>, laser: &str| {
        let modes = ids
            .iter()
            .map(|v| {
                if laser.is_empty() {
                    ""
                } else if v == "TERS intensity" {
                    "TERS"
                } else {
                    "confocal"
                }
                .to_owned()
            })
            .collect();
        result.push(block(
            name,
            axis,
            x,
            vec![
                ("laser_excitation_nm".into(), vec![laser.into(); ids.len()]),
                ("raman_mode".into(), modes),
                ("observation_id".into(), ids),
            ],
        )?);
        Ok::<_, crate::Error>(())
    };
    let t = book.worksheet_range("Figure 1b").map_err(invalid)?;
    let n = count(&t)?.0;
    add(
        "figure_1b",
        values(&t, 1..n, 6)?,
        vec![values(&t, 1..n, 7)?, values(&t, 1..n, 8)?],
        vec![label(cell(&t, 0, 7)), label(cell(&t, 0, 8))],
        "633",
    )?;
    for ch in ['a', 'b', 'c', 'd'] {
        let t = book
            .worksheet_range(&format!("Supporting figure 1{ch}"))
            .map_err(invalid)?;
        let n = count(&t)?.0;
        let name = format!("support_1{ch}");
        add(
            &name,
            values(&t, 1..n, 0)?,
            vec![values(&t, 1..n, 1)?],
            vec![name.clone()],
            "",
        )?;
    }
    for fig in ["1c", "2"] {
        let t = book
            .worksheet_range(&format!("Figure {fig}"))
            .map_err(invalid)?;
        for (c, ch) in [(1, "b"), (2, "c")] {
            let name = format!("figure_{fig}_{ch}");
            let (mut axis, mut row) = (vec![], vec![]);
            for r in 1..count(&t)?.0 {
                if label(cell(&t, r, 0)) == "--" || label(cell(&t, r, c)) == "--" {
                    continue;
                }
                let (a, y) = (numeric(cell(&t, r, 0))?, numeric(cell(&t, r, c))?);
                if a.is_finite() && y.is_finite() {
                    axis.push(a);
                    row.push(y)
                }
            }
            add(&name, axis, vec![row], vec![name.clone()], "532")?;
        }
    }
    Ok(result)
}

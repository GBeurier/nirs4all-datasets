// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::collections::HashMap;

use calamine::{Data, Reader};

use super::closure::{numeric_cell, sheet_value, workbook};
use super::*;

struct Trace {
    axis: Vec<f64>,
    values: Vec<f64>,
    fields: Vec<String>,
}

fn grouped(
    records: Vec<Trace>,
    prefix: &str,
    metadata: &[&str],
    targets: &[&str],
) -> Result<Vec<Block>> {
    let mut groups = Vec::<Vec<Trace>>::new();
    let mut grid_indices = HashMap::new();
    for record in records {
        let grid: Vec<u64> = record.axis.iter().map(|value| value.to_bits()).collect();
        let index = *grid_indices.entry(grid).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[index].push(record);
    }
    groups
        .into_iter()
        .enumerate()
        .map(|(index, records)| {
            let axis = records[0].axis.clone();
            let mut columns: Vec<_> = metadata
                .iter()
                .chain(targets.iter())
                .map(|name| (name.to_string(), Vec::with_capacity(records.len())))
                .collect();
            let mut x = Vec::with_capacity(records.len());
            for record in records {
                x.push(record.values);
                for ((_, column), cell) in columns.iter_mut().zip(record.fields) {
                    column.push(cell);
                }
            }
            let targets = columns.split_off(metadata.len());
            block(
                format!("{prefix}_{:03}", index + 1),
                axis,
                x,
                columns,
                targets,
            )
        })
        .collect()
}

fn names(archive: &zip::ZipArchive<Cursor<&[u8]>>) -> Result<Vec<String>> {
    let mut names = archive
        .file_names()
        .map(|name| name.map(|n| n.into_owned()).map_err(invalid))
        .collect::<Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

fn stem(name: &str) -> &str {
    name.rsplit('/')
        .next()
        .unwrap_or(name)
        .strip_suffix(".txt")
        .unwrap_or(name)
}

fn polymer(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = open_zip(file)?;
    let mut records = Vec::new();
    let mut bytes = Vec::new();
    for name in names(&zip)? {
        let id = stem(&name);
        if !name.ends_with(".txt")
            || !name.contains("/Spectra/")
            || !(id.starts_with("PE_A_") || id.starts_with("PE_B_"))
        {
            continue;
        }
        read_member(&mut zip.by_name(&name).map_err(invalid)?, &mut bytes)?;
        let rows = whitespace_rows::<2>(&bytes)
            .filter(|rows| rows.len() == 1015)
            .ok_or_else(|| invalid("Unexpected polyethylene reference spectrum"))?;
        let (axis, values) = rows.into_iter().map(|[axis, value]| (axis, value)).unzip();
        records.push(Trace {
            axis,
            values,
            fields: vec![id.to_string(), id[..4].to_string()],
        });
    }
    if records.len() != 40 {
        return Err(invalid("Expected the forty polyethylene reference spectra"));
    }
    grouped(records, "reference", &["observation_id", "sample_id"], &[])
}

fn bw_number(token: &[u8]) -> Result<f64> {
    if token.contains(&b',') {
        return std::str::from_utf8(token)
            .map_err(invalid)?
            .trim_ascii()
            .replace(',', ".")
            .parse()
            .map_err(invalid);
    }
    std::str::from_utf8(token)
        .map_err(invalid)?
        .trim_ascii()
        .parse()
        .map_err(invalid)
}

fn bw_spectrum(bytes: &[u8]) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut lines = bytes.split(|&byte| byte == b'\n');
    let header = lines
        .nth(88)
        .ok_or_else(|| invalid("Missing BWSpec column header"))?;
    let fields = header.split(|&byte| byte == b';').collect::<Vec<_>>();
    if fields.get(3) != Some(&b"Raman Shift".as_slice())
        || fields.get(7) != Some(&b"Dark Subtracted #1".as_slice())
    {
        return Err(invalid("Unexpected BWSpec channel labels"));
    }
    let mut axis = Vec::with_capacity(2048);
    let mut values = Vec::with_capacity(2048);
    for line in lines {
        let line = line.split(|&byte| byte == b'#').next().unwrap_or_default();
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let mut fields = line.split(|&byte| byte == b';');
        let mut field = |position| {
            fields
                .nth(position)
                .ok_or_else(|| invalid("Missing BWSpec channel value"))
        };
        if bw_number(field(0)?)? != axis.len() as f64 {
            return Err(invalid("Unexpected BWSpec pixel index"));
        }
        axis.push(bw_number(field(2)?)?);
        values.push(bw_number(field(3)?)?);
    }
    if axis.len() != 2048 {
        return Err(invalid("Expected a complete BWSpec frame"));
    }
    Ok((axis, values))
}

fn serum_spike(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = open_zip(file)?;
    let mut records = Vec::new();
    let mut bytes = Vec::new();
    for name in names(&zip)? {
        if !name.ends_with(".txt") || !name.contains("SERS spiked serum Merck/") {
            continue;
        }
        let id = stem(&name);
        let sample = id
            .rsplit_once('_')
            .ok_or_else(|| invalid("Missing spike repetition"))?
            .0;
        let (compound, dose) = sample
            .strip_prefix("SERS_spike_")
            .and_then(|sample| sample.rsplit_once('_'))
            .ok_or_else(|| invalid("Missing spike compound or dosage"))?;
        let concentration = if let Some(value) = dose.strip_suffix("uM") {
            let value: f64 = value.parse().map_err(invalid)?;
            if !value.is_finite() {
                return Err(invalid("Non-finite spike concentration"));
            }
            value.to_string()
        } else if matches!(dose, "30ngmL" | "5ngmL" | "na") {
            String::new()
        } else {
            return Err(invalid("Unrecognized spike concentration unit"));
        };
        read_member(&mut zip.by_name(&name).map_err(invalid)?, &mut bytes)?;
        let (axis, values) = bw_spectrum(&bytes)?;
        records.push(Trace {
            axis,
            values,
            fields: vec![
                id.to_string(),
                sample.to_string(),
                compound.to_string(),
                concentration,
            ],
        });
    }
    if records.len() != 270 {
        return Err(invalid("Expected the complete serum spike cohort"));
    }
    grouped(
        records,
        "raman",
        &["observation_id", "sample_id", "compound"],
        &["spike_umol_l"],
    )
}

fn hfq(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = open_zip(file)?;
    let mut bytes = Vec::new();
    read_member(&mut zip.by_name("FTIR.txt").map_err(invalid)?, &mut bytes)?;
    let rows = whitespace_rows::<3>(&bytes)
        .filter(|rows| rows.len() == 3097 && rows.iter().all(|row| row[2] == 0.))
        .ok_or_else(|| invalid("Unexpected FTIR.txt grid or auxiliary channel"))?;
    let (axis, values) = rows
        .into_iter()
        .map(|[axis, value, _]| (axis, value))
        .unzip();
    Ok(vec![block(
        "ftir",
        axis,
        vec![values],
        vec![("observation_id".into(), vec!["ftir-1".into()])],
        vec![],
    )?])
}

fn weathering(file: &BrowserFile) -> Result<Vec<Block>> {
    let sheet = workbook(file)?
        .worksheet_range("Figure 3")
        .map_err(invalid)?;
    let end = sheet
        .end()
        .ok_or_else(|| invalid("Empty polyethylene weathering sheet"))?;
    let mut blocks = Vec::new();
    for (start, phase, header) in [(1, "before", "BEFORE"), (6, "after", "AFTER")] {
        if sheet_value(&sheet, 2, start) != &Data::String(header.into()) {
            return Err(invalid("Unexpected polyethylene weathering phase"));
        }
        let labels = ["weathered LDPE", "weathered HDPE", "New LDPE"];
        for (index, label) in labels.iter().enumerate() {
            if sheet_value(&sheet, 4, start + index as u32 + 1) != &Data::String((*label).into()) {
                return Err(invalid("Unexpected polyethylene weathering labels"));
            }
        }
        let mut axis = Vec::new();
        let mut x = vec![Vec::new(); 3];
        for row in 5..=end.0 {
            let coordinate = sheet_value(&sheet, row, start);
            if matches!(coordinate, Data::Empty) {
                continue;
            }
            axis.push(numeric_cell(coordinate)?);
            for (index, values) in x.iter_mut().enumerate() {
                values.push(numeric_cell(sheet_value(
                    &sheet,
                    row,
                    start + index as u32 + 1,
                ))?);
            }
        }
        if axis.len() != 1650 {
            return Err(invalid("Unexpected polyethylene weathering grid"));
        }
        blocks.push(block(
            phase,
            axis,
            x,
            vec![
                (
                    "observation_id".into(),
                    (1..=3).map(|row| format!("{phase}-{row}")).collect(),
                ),
                (
                    "sample_id".into(),
                    labels.into_iter().map(str::to_string).collect(),
                ),
                ("phase".into(), vec![phase.into(); 3]),
            ],
            vec![(
                "polymer_grade".into(),
                ["LDPE", "HDPE", "LDPE"]
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
            )],
        )?);
    }
    Ok(blocks)
}

fn means(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = open_zip(file)?;
    let mut selected = None;
    for name in names(&zip)?
        .into_iter()
        .filter(|name| name.ends_with(".xlsx"))
    {
        let mut bytes = Vec::new();
        read_member(&mut zip.by_name(&name).map_err(invalid)?, &mut bytes)?;
        let candidate = BrowserFile { name, bytes };
        let mut book = workbook(&candidate)?;
        let sheets = book.sheet_names();
        if sheets
            .first()
            .is_some_and(|sheet| sheet.starts_with("Processed mean Raman"))
        {
            if selected.is_some() {
                return Err(invalid("Multiple processed mean Raman workbooks"));
            }
            selected = Some(book.worksheet_range(&sheets[0]).map_err(invalid)?);
        }
    }
    let sheet = selected.ok_or_else(|| invalid("Missing processed mean Raman workbook"))?;
    if sheet.end() != Some((10, 1016))
        || sheet_value(&sheet, 1, 1) != &Data::String("Molar mass [g/mol]".into())
    {
        return Err(invalid("Unexpected processed mean Raman workbook layout"));
    }
    let axis = (2..1017)
        .map(|column| numeric_cell(sheet_value(&sheet, 0, column)))
        .collect::<Result<Vec<_>>>()?;
    let mut x = Vec::new();
    let mut polymer = Vec::new();
    let mut mass = Vec::new();
    for row in 2..11 {
        x.push(
            (2..1017)
                .map(|column| numeric_cell(sheet_value(&sheet, row, column)))
                .collect::<Result<Vec<_>>>()?,
        );
        polymer.push(match sheet_value(&sheet, row, 0) {
            Data::Empty => "control".into(),
            Data::String(s) if s == "None" => "control".into(),
            value => value.to_string(),
        });
        let value = sheet_value(&sheet, row, 1);
        mass.push(match value {
            Data::Empty => String::new(),
            Data::String(text) if text == "-" => String::new(),
            _ => numeric_cell(value)?.to_string(),
        });
    }
    Ok(vec![block(
        "mean",
        axis,
        x,
        vec![
            (
                "observation_id".into(),
                (0..9).map(|row| format!("summary-{row}")).collect(),
            ),
            ("polymer".into(), polymer),
        ],
        vec![("nominal_mass_g_mol".into(), mass)],
    )?])
}

pub(super) fn read(layout: &str, file: &BrowserFile) -> Result<Vec<Block>> {
    match layout {
        "S0086" => hfq(file),
        "S0183" => polymer(file),
        "S0533" => weathering(file),
        "S0534" => means(file),
        "S0622" => serum_spike(file),
        _ => Err(invalid("Unsupported optical follow-up layout")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bw_spec_reads_the_selected_channels_and_decimal_comma() {
        let mut body = "auxiliary header\r\n".repeat(88);
        body.push_str(
            "Pixel;ignore;ignore;Raman Shift;ignore;ignore;ignore;Dark Subtracted #1;extra\r\n",
        );
        for pixel in 0..2048 {
            body.push_str(&format!("{pixel};x;x;{pixel},5;x;x;x;2,25;x\r\n"));
        }
        let (axis, signal) = bw_spectrum(body.as_bytes()).unwrap();
        assert_eq!((axis[0], axis[2047]), (0.5, 2047.5));
        assert!(signal.iter().all(|value| *value == 2.25));
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Field and laboratory projections with keyed plot, tree and sample records.
use crate::{
    browser::BrowserFile,
    measured_simple::{
        fields, file, invalid, join_reference, number, require, strings, table, Projection,
    },
    Error, Result,
};
use nirs4all_io_core::{
    materialize::{frame::Cell, loaders::read_delimited_records},
    spec::enums::Cardinality,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
type Row = Vec<String>;
type Rows = Vec<Row>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "forest_floor"
            | "nanhu_soils"
            | "tree_scattering"
            | "zlatia_wheat"
            | "spuikom"
            | "river_ice"
            | "lunar_ice"
    )
}

// Keep the full inventory available through originals. Unused photographs and
// duplicate workbooks are not required to reconstruct the named sources.
pub(crate) fn needs(id: &str, name: &str) -> bool {
    match id {
        "forest_floor" => name.ends_with(".csv") && !name.starts_with("forest_inventory"),
        "nanhu_soils" => name == "Nanhu.csv",
        "river_ice" => !name.ends_with(".rar"),
        "lunar_ice" => name.starts_with("raw_data_") && name != "raw_data_particle_size.xlsx",
        _ => true,
    }
}

fn data(f: &BrowserFile) -> Result<Rows> {
    let bytes = f.bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&f.bytes);
    let sep = if f.name.ends_with(".txt") { '\t' } else { ',' };
    let enc = match f.name.as_str() {
        "Nanhu.csv" => encoding_rs::GBK,
        n if n.starts_with("ESU_") => encoding_rs::WINDOWS_1252,
        _ => encoding_rs::UTF_8,
    };
    let text = enc
        .decode_without_bom_handling_and_without_replacement(bytes)
        .ok_or_else(|| invalid("Invalid field table encoding"))?;
    read_delimited_records(text.as_bytes(), sep, true, None).map_err(invalid)
}

fn csv(files: &[BrowserFile], name: &str) -> Result<Rows> {
    data(file(files, name)?)
}

struct Layout {
    output: Projection,
    names: Row,
}
impl Layout {
    fn new(d: &Value) -> Result<Self> {
        let vars = d["variables"]
            .as_array()
            .ok_or_else(|| invalid("Missing field declarations"))?;
        let mut names = strings(&["sample_id"]);
        names.extend(
            vars.iter()
                .filter(|v| v["role"] != "target")
                .map(|v| v["name"].as_str().unwrap().into()),
        );
        let output = Projection::new(d, names.clone())?;
        names.extend(
            vars.iter()
                .filter(|v| v["role"] == "target")
                .map(|v| v["name"].as_str().unwrap().into()),
        );
        Ok(Self { output, names })
    }
    fn select(&self, header: &Row, absent: &[&str]) -> Result<Vec<Option<usize>>> {
        self.names
            .iter()
            .map(|name| match header.iter().position(|h| h == name) {
                Some(i) => Ok(Some(i)),
                None if absent.contains(&name.as_str()) => Ok(None),
                _ => Err(invalid(format!("Missing field {name}"))),
            })
            .collect()
    }
}

fn project_row(order: &[Option<usize>], row: &Row) -> Row {
    order
        .iter()
        .map(|j| {
            j.and_then(|i| row.get(i))
                .filter(|v| !matches!(v.as_str(), "NA" | "NaN" | "N/A" | "nan"))
                .cloned()
                .unwrap_or_default()
        })
        .collect()
}

fn merge(left: &mut Rows, right: &Rows, keys: &[&str], cardinality: Cardinality) -> Result<()> {
    let (h, obs) = table(left)?;
    let (r, refs) = table(right)?;
    let attrs = r
        .iter()
        .filter(|x| !keys.contains(&x.as_str()))
        .cloned()
        .collect::<Row>();
    require(
        attrs.iter().all(|n| !h.contains(n)),
        "Ambiguous lookup columns",
    )?;
    // The survey can include plots or campaigns without a spectral measurement.
    let left_pos = fields(h, keys)?;
    let right_pos = fields(r, keys)?;
    let observed = obs
        .iter()
        .map(|row| {
            left_pos
                .iter()
                .map(|&j| row[j].as_str())
                .collect::<Vec<_>>()
        })
        .collect::<HashSet<_>>();
    let paired = refs
        .iter()
        .filter(|row| {
            observed.contains(
                &right_pos
                    .iter()
                    .map(|&j| row[j].as_str())
                    .collect::<Vec<_>>(),
            )
        })
        .cloned()
        .collect::<Rows>();
    let join = join_reference(keys, &attrs, h, obs, r, &paired, cardinality)?;
    for a in attrs {
        let col = join
            .column(&a)
            .ok_or_else(|| invalid("Missing joined field"))?;
        left[0].push(a);
        for (row, v) in left[1..].iter_mut().zip(&col.values) {
            row.push(if matches!(v, Cell::Na) {
                String::new()
            } else {
                v.to_str_scalar()
            });
        }
    }
    Ok(())
}

fn nanhu(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let rows = csv(files, "Nanhu.csv")?;
    let (h, obs) = table(&rows)?;
    require(
        h.starts_with(&strings(&["采样地点", "全氮"])),
        "Unexpected Nanhu headers",
    )?;
    let mut out = Projection::new(d, strings(&["sample_id", "locality"]))?;
    out.add(d, "nanhu", &h[2..], "", obs.iter().enumerate(), |(i, r)| {
        let id = format!("nanhu_{}", i + 2);
        Ok((
            id.clone(),
            r[2..].to_vec(),
            vec![id, r[0].clone(), r[1].clone()],
        ))
    })?;
    out.finish()
}

fn forest(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let q = csv(files, "other_data_quadrat_level.csv")?;
    let mut plots = csv(files, "other_data_plot_level.csv")?;
    require(
        plots
            .first()
            .is_some_and(|h| h.starts_with(&strings(&["Plot_ID", "Site", "Site_type", "Date"]))),
        "Unexpected plot fields",
    )?;
    for row in &mut plots {
        row.truncate(4);
    }
    let mut plan = Layout::new(d)?;
    for (name, width) in [("raw", 2), ("smoothed", 3)] {
        let t = csv(files, &format!("spectral_data_quadrat_level_{name}.csv"))?;
        let (h, obs) = table(&t)?;
        require(h.len() > width, "Missing forest floor bands")?;
        let mut m = t.iter().map(|r| r[..width].to_vec()).collect();
        merge(
            &mut m,
            &q,
            &["Plot_ID", "Quadrat_ID"],
            Cardinality::OneToOne,
        )?;
        merge(&mut m, &plots, &["Plot_ID"], Cardinality::ManyToOne)?;
        m[0].push("sample_id".into());
        let order = plan.select(&m[0], &["SWIR_class"])?;
        plan.output.add(
            d,
            name,
            &h[width..],
            "wl",
            obs.iter().zip(&mut m[1..]),
            |(r, labels)| {
                let sample = format!("{}_{}", r[0], r[1]);
                labels.push(sample.clone());
                Ok((
                    format!("{name}_{sample}"),
                    r[width..]
                        .iter()
                        .map(|v| if v == "NA" { String::new() } else { v.clone() })
                        .collect(),
                    project_row(&order, labels),
                ))
            },
        )?;
    }
    plan.output.finish()
}

fn trees(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let trees = csv(files, "trees.csv")?;
    let mut plan = Layout::new(d)?;
    for (name, table_name, labels, quantity) in [
        (
            "raw",
            "treespectra-DSC_tree_raw.csv",
            "treespectra-angles.csv",
            None,
        ),
        (
            "filtered",
            "treespectra-DSC_tree_filt.csv",
            "treespectra-angles.csv",
            None,
        ),
        (
            "reflectance",
            "elementspectra-spectra.csv",
            "elementspectra-list_of_samples.csv",
            Some("R"),
        ),
        (
            "transmittance",
            "elementspectra-spectra.csv",
            "elementspectra-list_of_samples.csv",
            Some("T"),
        ),
    ] {
        let mut m = csv(files, labels)?;
        let t = csv(files, table_name)?;
        let (h, obs) = table(&t)?;
        require(
            t.len() == m.len() && m[1..].iter().collect::<HashSet<_>>().len() == obs.len(),
            "Tree measurement list mismatch",
        )?;
        merge(&mut m, &trees, &["tree_ID"], Cardinality::ManyToOne)?;
        let tree = fields(&m[0], &["tree_ID"])?[0];
        let col = quantity
            .map(|_| fields(&m[0], &["quantity"]).map(|x| x[0]))
            .transpose()?;
        m[0].push("sample_id".into());
        let order = plan.select(
            &m[0],
            if quantity.is_some() {
                &["azimuth", "zenith"]
            } else {
                &["element", "sample_nr", "side", "quantity"]
            },
        )?;
        let chosen = obs
            .iter()
            .zip(&mut m[1..])
            .enumerate()
            .filter(|(_, (_, r))| col.is_none_or(|j| Some(r[j].as_str()) == quantity));
        plan.output
            .add(d, name, h, "wl", chosen, |(i, (r, labels))| {
                labels.push(labels[tree].clone());
                Ok((
                    format!("{name}_{}", i + 2),
                    r.clone(),
                    project_row(&order, labels),
                ))
            })?;
    }
    plan.output.finish()
}

fn wheat(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let t = csv(files, "ESU_Field_spectral_data.txt")?;
    let (h, obs) = table(&t)?;
    require(
        h.len() > 5 && h[2] == "ESU_ID",
        "Unexpected ESU identifiers",
    )?;
    let keys = h[..4].iter().map(String::as_str).collect::<Vec<_>>();
    let mut meta = t.iter().map(|r| r[..5].to_vec()).collect::<Rows>();
    for (name, kind) in [
        ("ESU_Biophysical_and_biochemical_crop_data.txt", "bio"),
        ("ESU_Phenological_data.txt", "phenology"),
        ("ESU_Soil_data.txt", "soil"),
    ] {
        let mut refs = csv(files, name)?;
        let header = refs
            .first_mut()
            .ok_or_else(|| invalid("Empty ESU lookup"))?;
        for n in header {
            *n = n.trim().replace('-', "_");
            if n == "Observation_date" {
                *n = format!("{kind}_date");
            }
        }
        merge(&mut meta, &refs, &keys, Cardinality::OneToOne)?;
    }
    let mut plan = Layout::new(d)?;
    meta[0].extend(strings(&["sample_id", "unit_code"]));
    let order = plan.select(&meta[0], &[])?;
    let axis = h[5..]
        .iter()
        .map(|s| {
            s.strip_prefix('p')
                .and_then(|v| v.strip_suffix("nm"))
                .map(str::to_owned)
                .ok_or_else(|| invalid("Unexpected ESU grid"))
        })
        .collect::<Result<Row>>()?;
    plan.output.add(
        d,
        "canopy",
        &axis,
        "",
        obs.iter().zip(&mut meta[1..]),
        |(r, m)| {
            let unit = r[2]
                .split('_')
                .nth(1)
                .ok_or_else(|| invalid("Missing ESU unit code"))?;
            m.extend(strings(&[&r[2], unit]));
            Ok((r[2].clone(), r[5..].to_vec(), project_row(&order, m)))
        },
    )?;
    plan.output.finish()
}

fn spuikom(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(
        d,
        strings(&[
            "sample_id",
            "label",
            "image",
            "date_time",
            "latitude",
            "longitude",
            "height_m",
        ]),
    )?;
    for (lo, hi) in [(350, 1000), (1001, 1750), (1751, 2500)] {
        let f = file(files, &format!("Garaba-etal_2021_{lo}-{hi}.tab"))?;
        let text = std::str::from_utf8(&f.bytes)
            .map_err(invalid)?
            .split_once("*/")
            .ok_or_else(|| invalid("Missing PANGAEA header"))?
            .1
            .trim_start_matches(['\r', '\n']);
        let t = read_delimited_records(text.as_bytes(), '\t', true, None).map_err(invalid)?;
        let (h, obs) = table(&t)?;
        require(
            h.len() == hi - lo + 9
                && h[8..]
                    .iter()
                    .zip(lo..=hi)
                    .all(|(a, k)| a == &format!("Refl (raw at {k} nm)")),
            "Unexpected reflectance grid",
        )?;
        let name = format!("reflectance_{lo}_{hi}");
        let axis = (lo..=hi).map(|k| k.to_string()).collect::<Row>();
        out.add(d, &name, &axis, "", obs.iter().enumerate(), |(i, row)| {
            let sample = ["PET_Bottles", "LDPE_PMD"]
                .into_iter()
                .find(|p| row[0].strip_prefix(p).is_some_and(|v| v.starts_with('_')))
                .unwrap_or(&row[0]);
            let mut labels = vec![sample.into()];
            labels.extend([0, 1, 4, 5, 6, 7, 2, 3].map(|j| row[j].clone()));
            Ok((format!("{name}_{}", i + 1), row[8..].to_vec(), labels))
        })?;
    }
    out.finish()
}

fn river(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let mut master = csv(files, "master_metadata.csv")?;
    for r in &mut master {
        r.truncate(19)
    }
    let (h, data) = table(&master)?;
    let mut header = h
        .iter()
        .map(|n| n.trim().replace(' ', "_"))
        .collect::<Row>();
    let key = fields(
        &header,
        &[
            "sample_id",
            "spectrum_file",
            "instrument",
            "bands_numbers",
            "river",
            "date",
            "tier1_main",
            "target",
        ],
    )?;
    header[key[7]] = "surface".into();
    header.extend(strings(&[
        "session",
        "ice_class",
        "longitude_sig",
        "latitude_sig",
    ]));
    let mut plan = Layout::new(d)?;
    let order = plan.select(&header, &[])?;
    let mut by_sig = HashMap::new();
    for r in data {
        require(
            format!("{}.sig", r[key[0]]) == r[key[1]]
                && by_sig.insert(r[key[1]].as_str(), r).is_none(),
            "Invalid river spectrum key",
        )?;
    }
    for (period, filename) in [
        ("freeze", "2025Freeze-upPeriodSVCSpectralDataSummary.xlsx"),
        ("breakup", "2026Break-upPeriodSVCSpectralDataSummary.xlsx"),
    ] {
        let book = crate::measured_food::book(file(files, filename)?)?;
        let get = |name: &str| {
            crate::measured_food::cells(
                book.sheets
                    .iter()
                    .find(|s| s.name == name)
                    .ok_or_else(|| invalid("Missing river sheet"))?,
            )
        };
        let r = get("Reflectance Wide Table")?;
        let l = get("Radiance Wide Table")?;
        let info = get("File Information Summary")?;
        require(
            r.len() > 1
                && r[0].len() > 1
                && info.len() == r[0].len()
                && info[0].len() >= 6
                && l.len() == r.len() + 1
                && l[0].len() == 2 * r[0].len() - 1,
            "Invalid river wide tables",
        )?;
        let axis = r[1..].iter().map(|row| row[0].clone()).collect::<Row>();
        for (wave, other) in axis.iter().zip(&l[2..]) {
            require(number(wave)? == number(&other[0])?, "River grids diverge")?;
        }
        let mut prepared = Vec::new();
        for (i, sig) in r[0].iter().enumerate().skip(1) {
            let j = 2 * i;
            let entry = by_sig
                .remove(sig.as_str())
                .ok_or_else(|| invalid("Unmatched river acquisition"))?;
            require(
                l[0][j - 1] == *sig
                    && l[0][j].is_empty()
                    && l[1][j - 1] == "Reference radiance"
                    && l[1][j] == "Target radiance"
                    && info[i][1] == *sig
                    && info[i][5] == entry[key[2]]
                    && number(&entry[key[3]])? == axis.len() as f64,
                "Invalid river radiance ordering or acquisition",
            )?;
            let mut row = entry.clone();
            let class = &entry[key[6]];
            row.extend([
                format!("{}_{}", entry[key[4]], entry[key[5]]),
                if class == "Unlabeled" {
                    String::new()
                } else {
                    class.clone()
                },
                info[i][2].clone(),
                info[i][3].clone(),
            ]);
            prepared.push((entry[key[0]].clone(), project_row(&order, &row)));
        }
        for (kind, values, step) in [("reflectance", &r[1..], 1), ("radiance", &l[2..], 2)] {
            let name = format!("{period}_{kind}");
            plan.output.add(
                d,
                &name,
                &axis,
                "",
                prepared.iter().enumerate(),
                |(idx, (id, labels))| {
                    Ok((
                        format!("{name}_{id}"),
                        values
                            .iter()
                            .map(|row| row[(idx + 1) * step].clone())
                            .collect(),
                        labels.clone(),
                    ))
                },
            )?;
        }
    }
    require(by_sig.is_empty(), "Unused river spectrum keys")?;
    plan.output.finish()
}

fn lunar(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(
        d,
        strings(&["sample_id", "file_label", "sheet", "source_column"]),
    )?;
    for (name, tail) in [
        ("condensation", "condensation_test"),
        ("abundance", "ice_abundance_mixtures"),
        ("shape", "particle_shape"),
        ("mixture_angles", "viewing_geometry_mixtures"),
        ("ice_angles", "viewing_geometry_pure_ice"),
    ] {
        let book = crate::measured_food::book(file(files, &format!("raw_data_{tail}.xlsx"))?)?;
        let mut rows = Vec::new();
        let mut axis = Row::new();
        for sheet in &book.sheets {
            let t = crate::measured_food::cells(sheet)?;
            let start = if name == "condensation" { 2 } else { 1 };
            require(t.len() > start && !t[0].is_empty(), "Empty ice sheet")?;
            let calibrated = matches!(name, "condensation" | "abundance");
            let native = if calibrated {
                t[start..]
                    .iter()
                    .map(|r| number(&r[0]).map(|n| n.to_string()))
                    .collect::<Result<Row>>()?
            } else {
                (1..t.len()).map(|i| i.to_string()).collect::<Row>()
            };
            require(
                axis.is_empty() || axis == native,
                "Inconsistent lunar ice grids",
            )?;
            axis = native;
            let sn = &sheet.name;
            let mut sep = "";
            for j in usize::from(calibrated)..t[0].len() {
                let title = &t[start - 1][j];
                let signal = t[start..].iter().map(|r| r[j].clone()).collect::<Row>();
                if signal.iter().all(String::is_empty) {
                    sep = title;
                    continue;
                }
                require(
                    !title.is_empty() && (name == "condensation" || !sep.is_empty()),
                    "Missing lunar ice condition",
                )?;
                let mut y = vec![String::new(); 5];
                let sample = match name {
                    "condensation" => {
                        y[0] = number(&t[0][j])?.to_string();
                        "condensation".into()
                    }
                    "abundance" => {
                        y[1] = number(sep.split('_').next().unwrap())?.to_string();
                        y[2] = number(
                            sn.split_once('=')
                                .ok_or_else(|| invalid("Missing phase"))?
                                .1
                                .trim_end_matches('°'),
                        )?
                        .to_string();
                        format!("mixture_{}", y[1])
                    }
                    "shape" => {
                        y[3] = sep.split('_').next().unwrap().into();
                        y[4] = sn.split('_').next().unwrap().into();
                        format!("ice_{}", y[3])
                    }
                    "mixture_angles" => {
                        y[1] = number(sn.trim_end_matches("wt"))?.to_string();
                        y[2] = number(sep)?.to_string();
                        format!("mixture_{}", y[1])
                    }
                    _ => {
                        y[3] = sn.clone();
                        y[2] = number(sep)?.to_string();
                        format!("ice_{sn}")
                    }
                };
                let mut labels = vec![sample, title.clone(), sn.clone(), (j + 1).to_string()];
                labels.extend(y);
                rows.push((format!("{name}_{sn}_{}", j + 1), signal, labels));
            }
        }
        out.add(d, name, &axis, "", rows, Ok)?;
    }
    out.finish()
}

pub(crate) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    require(
        d["id"] == id && d["tier"] == "public",
        "Unexpected field dataset",
    )?;
    match id {
        "nanhu_soils" => nanhu(files, d),
        "forest_floor" => forest(files, d),
        "tree_scattering" => trees(files, d),
        "zlatia_wheat" => wheat(files, d),
        "spuikom" => spuikom(files, d),
        "river_ice" => river(files, d),
        "lunar_ice" => lunar(files, d),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

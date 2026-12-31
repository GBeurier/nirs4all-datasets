// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original projections for mineral and polymer measurement series.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use nirs4all_formats::{open_bytes, open_with_sidecars, InMemorySidecars};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;
type Observations = Vec<(String, Row, Row)>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "biochar_residues"
            | "black_raman"
            | "hydrous_glass"
            | "mineral_water"
            | "mineral_zenith"
            | "plastic_mixtures"
            | "plastic_trace"
            | "german_urban_hymap"
    )
}

fn csv(bytes: &[u8]) -> Result<Rows> {
    read_delimited_records(bytes, ',', true, None).map_err(invalid)
}

fn whitespace(text: &str) -> Rows {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().map(str::to_owned).collect())
        .collect()
}

fn pair(bytes: &[u8]) -> Result<(Row, Row)> {
    whitespace(std::str::from_utf8(bytes).map_err(invalid)?)
        .into_iter()
        .map(|row| {
            let [axis, value] = <[String; 2]>::try_from(row)
                .map_err(|_| invalid("Unexpected two-column spectrum"))?;
            Ok((axis, value))
        })
        .collect::<Result<Vec<_>>>()
        .map(|rows| rows.into_iter().unzip())
}

fn text_number(value: f64) -> String {
    if value.is_nan() {
        String::new()
    } else {
        value.to_string()
    }
}

fn missing(token: &str) -> bool {
    token.is_empty() || token.eq_ignore_ascii_case("nan") || token.eq_ignore_ascii_case("na")
}

fn transposed(rows: &[Row], column: usize) -> Row {
    rows.iter()
        .map(|row| {
            if missing(&row[column]) {
                String::new()
            } else {
                row[column].clone()
            }
        })
        .collect()
}

#[derive(Default)]
struct Grids(Vec<(Vec<u64>, Row, Observations)>);

impl Grids {
    fn add(&mut self, axis: Row, values: Row, observation: String, labels: Row) -> Result<()> {
        let key = axis
            .iter()
            .map(|token| number(token).map(f64::to_bits))
            .collect::<Result<Vec<_>>>()?;
        if let Some((_, _, observations)) = self.0.iter_mut().find(|(axis, _, _)| *axis == key) {
            observations.push((observation, values, labels));
        } else {
            self.0
                .push((key, axis, vec![(observation, values, labels)]));
        }
        Ok(())
    }
}

fn biochar(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = sheet(
        file(
            files,
            "Datasets of NIRS spectra and Biochar properties.xlsx",
        )?,
        Some("Datasets Raw"),
        Some((28, 1564)),
    )?;
    let (header, data) = table(&rows)?;
    let expected = [
        "No",
        "pH",
        "Electrical conductivity (mS/cm)",
        "Volatile Matter (%)",
        "Ash (%)",
        "Fixed Carbon (%)",
        "Biochars Feedstock",
    ];
    require(
        header[..7]
            .iter()
            .map(|field| field.split_whitespace().collect::<Vec<_>>().join(" "))
            .eq(expected.into_iter().map(str::to_owned)),
        "Unexpected biochar laboratory references",
    )?;
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "number",
            "volatile_reported",
            "ash_reported",
            "fixed_carbon_reported",
        ]),
    )?;
    out.add(descriptor, "biochar", &header[7..], "", data, |row| {
        let labels = [6, 0, 3, 4, 5, 1, 2, 6]
            .map(|column| row[column].clone())
            .to_vec();
        Ok((format!("char_{}", row[0]), row[7..].to_vec(), labels))
    })?;
    out.finish()
}

fn glass(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let refs = csv(&file(files, "dataliste.csv")?.bytes)?;
    let (header, rows) = table(&refs)?;
    let cols = fields(header, &["Name", "Glass Product", "Water, wt%"])?;
    let labels: HashMap<_, _> = rows
        .iter()
        .map(|row| {
            (
                row[cols[0]].as_str(),
                (row[cols[1]].as_str(), row[cols[2]].as_str()),
            )
        })
        .collect();
    require(labels.len() == rows.len(), "Duplicate glass reference keys")?;
    let reader = flate2::read::GzDecoder::new(file(files, "spectra.tar.gz")?.bytes.as_slice());
    let mut archive = tar::Archive::new(reader);
    let pattern = Regex::new(r"^spectra/(\w+\.txt)$").map_err(invalid)?;
    let mut seen = HashSet::new();
    let mut grids = Grids::default();
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        if entry.header().entry_type().is_dir() && path == Path::new("spectra") {
            continue;
        }
        require(
            entry.header().entry_type().is_file() && entry.size() < 1_000_000,
            "Unexpected glass archive member",
        )?;
        let name = path
            .to_str()
            .ok_or_else(|| invalid("Invalid glass archive name"))?;
        let captures = pattern
            .captures(name)
            .ok_or_else(|| invalid("Unexpected glass archive path"))?;
        let key = &captures[1];
        let &(product, water) = labels
            .get(key)
            .ok_or_else(|| invalid("Unknown glass specimen"))?;
        require(seen.insert(key.to_owned()), "Duplicate glass spectrum")?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let (axis, values) = pair(&bytes)?;
        let water_number = number(water)?;
        let sample = format!("{product}_{water_number:?}");
        grids.add(
            axis,
            values,
            key.into(),
            vec![sample, product.into(), water.into()],
        )?;
    }
    require(
        seen.len() == labels.len(),
        "Incomplete glass specimen coverage",
    )?;
    let mut out = Projection::new(descriptor, strings(&["sample_id"]))?;
    for (index, (_, axis, observations)) in grids.0.into_iter().enumerate() {
        out.add(
            descriptor,
            &format!("glass_{:02}", index + 1),
            &axis,
            "",
            observations,
            Ok,
        )?;
    }
    out.finish()
}

fn envi_plot(file: &BrowserFile) -> Result<(Row, Rows)> {
    let content = std::str::from_utf8(&file.bytes).map_err(invalid)?;
    let (header, mut body) = content
        .split_once('\n')
        .ok_or_else(|| invalid("Missing ENVI plot header"))?;
    require(
        header.starts_with("ENVI ASCII Plot File"),
        "Unexpected ENVI plot header",
    )?;
    let mut labels = Vec::new();
    while body.starts_with("Column ") {
        let (line, rest) = body
            .split_once('\n')
            .ok_or_else(|| invalid("Missing ENVI plot data"))?;
        let (prefix, name) = line
            .trim()
            .split_once(": ")
            .ok_or_else(|| invalid("Invalid ENVI column label"))?;
        require(
            prefix == format!("Column {}", labels.len() + 1),
            "Unordered ENVI column labels",
        )?;
        labels.push(name.to_owned());
        body = rest;
    }
    require(
        labels.first().is_some_and(|label| label == "X Axis")
            && labels.iter().collect::<HashSet<_>>().len() == labels.len(),
        "Ambiguous ENVI plot labels",
    )?;
    let rows = if body
        .lines()
        .next()
        .is_some_and(|line| line.trim().is_empty())
    {
        let body = body.split_once('\n').map_or("", |(_, data)| data);
        read_delimited_records(body.as_bytes(), '\t', false, None)
            .map_err(invalid)?
            .into_iter()
            .filter(|row| row.iter().any(|token| !token.trim().is_empty()))
            .collect()
    } else {
        whitespace(body)
    };
    require(
        rows.iter().all(|row| row.len() == labels.len()),
        "ENVI plot contains unaligned columns",
    )?;
    Ok((labels, rows))
}

fn powders(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let pattern = Regex::new(r"^([A-Za-z]+)(\d+\.\d+)([abcd])([1-5])~~(\d+)$").map_err(invalid)?;
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "series", "repeat", "export_number"]),
    )?;
    for prefix in ["kao", "gyp", "mont", "FePh", "mala", "cal"] {
        let (names, data) = envi_plot(file(files, &format!("{prefix}_all_OR.txt"))?)?;
        let axis = transposed(&data, 0);
        let mut conditions = HashSet::new();
        out.add(
            descriptor,
            &prefix.to_ascii_lowercase(),
            &axis,
            "",
            1..names.len(),
            |column| {
                let key = &names[column];
                let captures = pattern
                    .captures(key)
                    .ok_or_else(|| invalid("Unknown mineral powder acquisition ID"))?;
                require(
                    captures[1].eq_ignore_ascii_case(prefix),
                    "Wrong mineral powder file",
                )?;
                let mineral = &captures[1];
                let moisture = number(&captures[2])?;
                require(
                    conditions.insert((
                        moisture.to_bits(),
                        captures[3].to_owned(),
                        captures[4].to_owned(),
                    )),
                    "Duplicate mineral powder condition",
                )?;
                let labels = vec![
                    mineral.into(),
                    captures[3].into(),
                    captures[4].into(),
                    captures[5].into(),
                    mineral.into(),
                    moisture.to_string(),
                ];
                Ok((key.clone(), transposed(&data, column), labels))
            },
        )?;
    }
    out.finish()
}

fn zenith(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    for (a, b) in [
        (
            "mixed_mineral_spectra-ROPca1.txt",
            "mixed_mineral_spectra.txt",
        ),
        (
            "pure_mineral_spectra-FuxvXy.txt",
            "pure_mineral_spectra.txt",
        ),
        ("feature isolation-27rgDz.xlsx", "feature isolation.xlsx"),
    ] {
        require(
            file(files, a)?.bytes == file(files, b)?.bytes,
            "Divergent mineral library copies",
        )?;
    }
    let (names, data) = envi_plot(file(files, "pure_mineral_spectra-FuxvXy.txt")?)?;
    let axis = transposed(&data, 0);
    let coordinates = axis
        .iter()
        .map(|value| number(value))
        .collect::<Result<Vec<_>>>()?;
    let short = coordinates
        .iter()
        .take_while(|&&value| value < 450.0)
        .count();
    require(
        short == 100 && coordinates[short..].iter().all(|&value| value >= 450.0),
        "Unexpected kaolinite wavelength support",
    )?;
    let pattern = Regex::new(r"^([a-z]+)_(\d+)_([1-5])$").map_err(invalid)?;
    let mut groups = [Vec::new(), Vec::new()];
    for (column, key) in names.iter().enumerate().skip(1) {
        let label = pattern
            .captures(key)
            .ok_or_else(|| invalid("Unknown zenith acquisition ID"))?;
        let mineral = &label[1];
        let is_kao = mineral == "kao";
        let mut values = transposed(&data, column);
        require(
            values
                .iter()
                .enumerate()
                .all(|(index, value)| value.is_empty() == (is_kao && index >= short)),
            "Changed kaolinite observation support",
        )?;
        if is_kao {
            values.truncate(short);
        }
        groups[usize::from(is_kao)].push((
            key.clone(),
            values,
            vec![
                mineral.into(),
                label[3].into(),
                mineral.into(),
                label[2].into(),
            ],
        ));
    }
    let mut out = Projection::new(descriptor, strings(&["sample_id", "repeat"]))?;
    for ((name, axis), observations) in [("pure", axis.as_slice()), ("kao", &axis[..short])]
        .into_iter()
        .zip(groups)
    {
        out.add(descriptor, name, axis, "", observations, Ok)?;
    }
    out.finish()
}

fn black(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let pure = Regex::new(r"\b(PET|PE|PP)\b").map_err(invalid)?;
    let height = Regex::new(r"[+-]\d+").map_err(invalid)?;
    let oil = Regex::new(r"(?i)hdpe (engine )?oil bottle").map_err(invalid)?;
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "mode", "laser_nm", "height_code", "member"]),
    )?;
    for (index, (series, filename)) in [
        ("f2", "F2 - Reference plastics VIS and DUV Raman.zip"),
        (
            "f3",
            "F3 - Comparison black and white HDPE VIS and DUV Raman.zip",
        ),
        ("f4", "F4- MDPE powder at different heights.zip"),
        (
            "f5",
            "F5 - 10 cm black shampoo bottle at different conveyor speed.zip",
        ),
        ("s1", "S1.zip"),
        ("s2", "S2.zip"),
        ("s3", "S3.zip"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut zip = archive(&file(files, filename)?.bytes)?;
        let mut grids = Grids::default();
        for (name, entry) in members(&mut zip, |name| {
            name.ends_with(".asc") || name.ends_with(".txt")
        })? {
            let key = stem(&name)?;
            let mode = name.rsplit('/').nth(1).unwrap_or(series);
            let laser = if name.ends_with(".txt") {
                "532"
            } else {
                "248.6"
            };
            let mut height_code = String::new();
            let mut speed = String::new();
            let mut polymer = String::new();
            let sample = match index {
                0 => {
                    polymer = pure
                        .captures(key)
                        .ok_or_else(|| invalid("Unknown reference polymer"))?[1]
                        .into();
                    format!("pure_{polymer}")
                }
                1 => {
                    polymer = "PE".into();
                    if key.contains("black") {
                        "hdpe_oil".into()
                    } else {
                        "hdpe_white".into()
                    }
                }
                2 => {
                    polymer = "PE".into();
                    height_code = height
                        .find(key)
                        .ok_or_else(|| invalid("Missing powder height"))?
                        .as_str()
                        .parse::<i64>()
                        .map_err(invalid)?
                        .to_string();
                    "mdpe_powder".into()
                }
                3 => {
                    speed = number(
                        key.split_whitespace()
                            .next()
                            .ok_or_else(|| invalid("Missing conveyor speed"))?,
                    )?
                    .to_string();
                    "shampoo".into()
                }
                4 if oil.is_match(key) => "hdpe_oil".into(),
                _ => series.into(),
            };
            let (axis, values) = pair(&member(&mut zip, entry)?)?;
            let labels = vec![
                sample,
                mode.into(),
                laser.into(),
                height_code,
                name.clone(),
                polymer,
                speed,
            ];
            grids.add(axis, values, format!("{series}_{name}"), labels)?;
        }
        for (_, axis, observations) in grids.0 {
            out.add(
                descriptor,
                &format!("{series}_{}", axis.len()),
                &axis,
                "",
                observations,
                Ok,
            )?;
        }
    }
    out.finish()
}

fn plastic_trace(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let prefix = Regex::new(r"^\(([A-Z])\) ").map_err(invalid)?;
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "input_label",
            "laboratory_code",
            "series",
            "pair_number",
        ]),
    )?;
    for (filename, view) in [
        (
            "Supplementary Material 01_spectra used in macro.xlsx",
            "macro",
        ),
        (
            "Supplementary Material 02_spectra used for validation ii.xlsx",
            "validation2",
        ),
        (
            "Supplementary Material 02_spectra used for validation iii.xlsx",
            "validation3",
        ),
        (
            "Supplementary Material 02_spectra used for validation.xlsx",
            "validation1",
        ),
    ] {
        let rows = sheet(file(files, filename)?, Some("insert your data here"), None)?;
        require(rows.len() > 4, "Missing plastic-trace workbook blocks")?;
        let mut grids = Grids::default();
        let at = |row: usize, column: usize| rows[row].get(column).map_or("", String::as_str);
        for pair in 0..200 {
            let col = 5 + 2 * pair;
            let key = at(2, col + 1).trim();
            if key.is_empty() {
                let axis: Vec<_> = (4..rows.len())
                    .map(|row| at(row, col))
                    .filter(|value| !missing(value))
                    .collect();
                let values: Vec<_> = (4..rows.len())
                    .map(|row| at(row, col + 1))
                    .filter(|value| !missing(value))
                    .collect();
                require(
                    (axis.is_empty() && values.is_empty())
                        || (view == "validation3"
                            && [68, 83].contains(&pair)
                            && axis.len() == 100
                            && values.len() == 100
                            && axis.iter().zip((500..=599).rev()).all(|(value, expected)| {
                                value
                                    .parse::<f64>()
                                    .is_ok_and(|value| value == f64::from(expected))
                            })
                            && values.iter().all(|value| number(value).is_ok())),
                    "Unknown unlabelled plastic-trace signal",
                )?;
                continue;
            }
            let mut axis = Vec::new();
            let mut values = Vec::new();
            let mut incomplete = false;
            for row in 4..rows.len() {
                let a = at(row, col);
                let y = at(row, col + 1);
                require(
                    missing(a) == missing(y),
                    "Unpaired plastic-trace IR channels",
                )?;
                if missing(a) {
                    incomplete = true;
                } else {
                    require(!incomplete, "Interrupted plastic-trace acquisition")?;
                    axis.push(a.to_owned());
                    values.push(y.to_owned());
                }
            }
            require(
                !axis.is_empty() && at(3, col) == "ṽ /cm-1" && at(3, col + 1) == "T",
                "Unexpected plastic-trace acquisition header",
            )?;
            let lab = prefix
                .captures(key)
                .map(|capture| capture[1].to_owned())
                .unwrap_or_default();
            let item = prefix.replace(key, "").replace("non PET", "non-PET");
            let target = if item.starts_with("non-PET ") {
                "non-PET"
            } else if item.starts_with("PET ") {
                "PET"
            } else {
                ""
            };
            let group = if item.starts_with("non-PET HO") || item.starts_with("non-PET CA") {
                item.trim_start_matches("non-PET ")
            } else {
                item.as_str()
            };
            let group = group.split_whitespace().collect::<Vec<_>>().join(" ");
            let row = vec![
                group,
                key.into(),
                lab,
                view.into(),
                (pair + 1).to_string(),
                target.into(),
            ];
            grids.add(axis, values, format!("{view}_{}", pair + 1), row)?;
        }
        for (_, axis, observations) in grids.0 {
            out.add(
                descriptor,
                &format!("{view}_{}", axis.len()),
                &axis,
                "",
                observations,
                Ok,
            )?;
        }
    }
    out.finish()
}

fn mixture_labels(key: &str, representation: &str) -> Result<Row> {
    let (substrate, polymer, quantity) = if key == "V_control" {
        ("V", "", String::new())
    } else {
        let parts: Vec<_> = key.split('_').collect();
        let [substrate, polymer, code] = parts.as_slice() else {
            return Err(invalid("Unexpected mixture combination"));
        };
        (
            *substrate,
            *polymer,
            number(&code.replace('X', "."))?.to_string(),
        )
    };
    let mut row = vec![key.to_owned(), substrate.into(), representation.into()];
    row.extend(std::iter::repeat_n(String::new(), 7));
    row.extend([polymer.to_owned(), quantity]);
    Ok(row)
}

fn metadata_token(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        other => other.to_string(),
    }
}

fn read_asd(name: &str, bytes: &[u8]) -> Result<nirs4all_formats::SpectralRecord> {
    let mut records = open_bytes(name, bytes).map_err(invalid)?;
    require(
        records.len() == 1,
        "Expected one ASD record per original file",
    )?;
    Ok(records.pop().unwrap())
}

fn mixtures(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "NIR_spectra_plastic_mixtures_ASD.zip")?.bytes)?;
    let entries = members(&mut zip, |name| !name.ends_with('/'))?;
    require(
        entries.len() == 8240 && entries.keys().all(|name| name.ends_with(".asd")),
        "Unexpected ASD mixture archive inventory",
    )?;
    let (first, index) = entries
        .first_key_value()
        .ok_or_else(|| invalid("Empty ASD mixture archive"))?;
    let record = read_asd(first, &member(&mut zip, *index)?)?;
    let axis = record
        .signals
        .get("reflectance")
        .ok_or_else(|| invalid("Missing ASD reflectance signal"))?
        .axis
        .clone();
    require(axis.unit == "nm", "Unexpected ASD mixture axis units")?;
    let coords = axis
        .values
        .iter()
        .copied()
        .map(text_number)
        .collect::<Row>();
    let mut combinations = HashSet::new();
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "substrate",
            "representation",
            "repeat",
            "local_time",
            "instrument_number",
            "integration_ms",
            "scans",
            "white_scans",
            "dark_scans",
        ]),
    )?;
    out.add(descriptor, "asd", &coords, "", entries, |(name, index)| {
        let (key, repeat) = stem(&name)?
            .rsplit_once('_')
            .ok_or_else(|| invalid("Missing ASD acquisition repeat"))?;
        let record = read_asd(&name, &member(&mut zip, index)?)?;
        let signal = record
            .signals
            .get("reflectance")
            .ok_or_else(|| invalid("Missing ASD reflectance signal"))?;
        require(signal.axis == axis, "ASD mixture wavelengths differ")?;
        if key != "V_control" {
            combinations.insert(key.to_owned());
        }
        let asd = record
            .metadata
            .get("asd")
            .ok_or_else(|| invalid("Missing ASD acquisition metadata"))?;
        let mut labels = mixture_labels(key, "asd")?;
        labels[3] = repeat.into();
        labels[4] = metadata_token(&asd["acquisition_time"]["local"]);
        for (index, field) in [
            "instrument_number",
            "integration_time_ms",
            "sample_count",
            "reference_count",
            "dark_current_count",
        ]
        .into_iter()
        .enumerate()
        {
            labels[index + 5] = metadata_token(&asd[field]);
        }
        Ok((
            format!("asd_{name}"),
            signal.values.iter().copied().map(text_number).collect(),
            labels,
        ))
    })?;
    for (view, filename) in [
        ("absorption", "__Mean_Spectra_Absorption.csv"),
        ("derivative1", "__Mean_Spectra_Absorption_der1.csv"),
        ("derivative2", "__Mean_Spectra_Absorption_der2.csv"),
        ("reflectance", "__Mean_Spectra_Reflectance.csv"),
    ] {
        let rows = csv(&file(files, filename)?.bytes)?;
        let (header, data) = table(&rows)?;
        require(
            header[0] == "wavelength"
                && header[1..].iter().cloned().collect::<HashSet<_>>() == combinations,
            "Unknown mean mixture combination",
        )?;
        let coords = transposed(data, 0);
        if view == "reflectance" {
            let header_name = "spectral_library_plastics.hdr";
            let data_name = "spectral_library_plastics.sli";
            let sidecars =
                InMemorySidecars::new().with(data_name, file(files, data_name)?.bytes.clone());
            let records = open_with_sidecars(
                header_name,
                &file(files, header_name)?.bytes,
                Arc::new(sidecars),
            )
            .map_err(invalid)?;
            require(
                records.len() + 1 == header.len(),
                "Unexpected ENVI mixture library size",
            )?;
            for (column, record) in records.iter().enumerate() {
                let signal = record
                    .signals
                    .values()
                    .next()
                    .ok_or_else(|| invalid("Missing ENVI spectral library signal"))?;
                let column = column + 1;
                require(
                    record.metadata.get("sample_id").and_then(Value::as_str)
                        == Some(header[column].as_str())
                        && signal.axis.values.len() == coords.len()
                        && signal.values.len() == data.len(),
                    "ENVI mixture library coordinates do not match reflectance table",
                )?;
                for ((&wavelength, &value), row) in
                    signal.axis.values.iter().zip(&signal.values).zip(data)
                {
                    require(
                        wavelength == number(&row[0])?
                            && value == f64::from(number(&row[column])? as f32),
                        "ENVI library values differ from reflectance table",
                    )?;
                }
            }
        }
        out.add(descriptor, view, &coords, "", 1..header.len(), |column| {
            let key = &header[column];
            Ok((
                format!("{view}_{key}"),
                transposed(data, column),
                mixture_labels(key, view)?,
            ))
        })?;
    }
    out.finish()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if descriptor["tier"] != "public" || descriptor["id"] != id {
        return Err(invalid("Expected the declared public dataset"));
    }
    match id {
        "biochar_residues" => biochar(files, descriptor),
        "black_raman" => black(files, descriptor),
        "hydrous_glass" => glass(files, descriptor),
        "mineral_water" => powders(files, descriptor),
        "mineral_zenith" => zenith(files, descriptor),
        "plastic_trace" => plastic_trace(files, descriptor),
        "german_urban_hymap" => urban(files, descriptor),
        "plastic_mixtures" => mixtures(files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

fn urban(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let sidecars = InMemorySidecars::new().with("DLR.sli", file(files, "DLR.sli")?.bytes.clone());
    let records = open_with_sidecars(
        "DLR.hdr",
        &file(files, "DLR.hdr")?.bytes,
        Arc::new(sidecars),
    )
    .map_err(invalid)?;
    let axis = &records
        .first()
        .and_then(|r| r.signals.get("spectrum"))
        .ok_or_else(|| invalid("Missing HyMap channel"))?
        .axis;
    require(
        records.len() == 5102 && axis.unit == "um" && axis.values.len() == 113,
        "Unexpected HyMap grid",
    )?;
    let lut = csv(&file(files, "lut.csv")?.bytes)?;
    let (header, rows) = table(&lut)?;
    require(
        header
            == &[
                "lc_old",
                "description",
                "GENLIB_LCH_BuC_MG",
                "GENLIB_LCH_BuC_AMT",
                "EAGLE_LCC",
            ],
        "Unexpected HyMap dictionary",
    )?;
    let labels: HashMap<_, _> = rows.iter().map(|r| (r[0].as_str(), r)).collect();
    require(
        labels.len() == rows.len(),
        "Ambiguous HyMap land cover code",
    )?;
    let mut out = Projection::new(d, strings(&["lc_old", "description", "native_axis_unit"]))?;
    let coords = axis.values.iter().map(ToString::to_string).collect::<Row>();
    out.add(d, "HyMap", &coords, "", &records, |r| {
        let id = r
            .metadata
            .get("sample_id")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("Missing HyMap sample identity"))?;
        let label = id
            .split_whitespace()
            .next()
            .and_then(|code| labels.get(code))
            .ok_or_else(|| invalid("Missing land cover definition"))?;
        let signal = r
            .signals
            .get("spectrum")
            .ok_or_else(|| invalid("Missing HyMap spectrum"))?;
        require(&signal.axis == axis, "Inconsistent HyMap grid")?;
        Ok((
            id.into(),
            signal.values.iter().copied().map(text_number).collect(),
            strings(&[
                &label[0],
                &label[1],
                "micrometre",
                &label[2],
                &label[3],
                &label[4],
            ]),
        ))
    })?;
    out.finish()
}

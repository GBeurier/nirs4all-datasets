// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! QIB ingredient library, grouped by each spectrum's native axis.

use std::collections::{HashMap, HashSet};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use super::{
    invalid,
    lot_c::{make_block, number},
    Block, BrowserFile, Result,
};

const SPECTRA: &str = "FTIR_Library_Spectra.csv";
const DESCRIPTIONS: &str = "FTIR_Library_Descriptions.csv";

pub(super) fn project(id: &str, source: &str, files: &[BrowserFile], d: &Value) -> Result<Block> {
    if !matches!(id, "new_dec26_s0492" | "s0492") {
        return Err(invalid("Unsupported QIB library"));
    }
    let spectra = input(files, SPECTRA)?;
    let descriptions = input(files, DESCRIPTIONS)?;
    let descriptions = table(&descriptions.bytes)?;
    let Some((header, descriptions)) = descriptions.split_first() else {
        return Err(invalid("Missing QIB description table"));
    };
    if !header.iter().map(String::as_str).eq([
        "Sample/spectrum description",
        "Sampling accessory",
        "Spectral resolution",
    ]) || descriptions.len() != 54
    {
        return Err(invalid("Unexpected QIB description schema or row count"));
    }

    // The spectra export declares Latin-1. Strip the optional transport BOM
    // before passing its text to IO's CSV reader.
    let bytes = spectra
        .bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(&spectra.bytes);
    let text: String = bytes.iter().map(|&byte| char::from(byte)).collect();
    let data = table(text.as_bytes())?;
    let Some((header, rows)) = data.split_first() else {
        return Err(invalid("Missing QIB spectra"));
    };
    if header.len() != descriptions.len() * 2 || rows.is_empty() {
        return Err(invalid("Unexpected QIB spectral column pairs"));
    }
    let labels = column_names(header)?;
    let mut group_by_axis = HashMap::<Vec<u64>, usize>::new();
    let mut grids: Vec<Grid> = Vec::new();
    let mut ingredients = HashSet::new();
    for column in (0..header.len()).step_by(2) {
        let mut axis = Vec::new();
        let mut values = Vec::new();
        for row in rows {
            let coordinate = &row[column];
            let signal = &row[column + 1];
            if missing(coordinate) && missing(signal) {
                continue;
            }
            axis.push(number(coordinate)?);
            values.push(if missing(signal) {
                f64::NAN
            } else {
                number(signal)?
            });
        }
        let increasing = axis.first() <= axis.last();
        if axis.len() < 2
            || !axis.iter().all(|value| value.is_finite())
            || !axis.windows(2).all(|pair| {
                if increasing {
                    pair[0] < pair[1]
                } else {
                    pair[0] > pair[1]
                }
            })
            || values.iter().any(|value| value.is_infinite())
        {
            return Err(invalid("Invalid QIB spectrum or wavenumber grid"));
        }
        let key = axis.iter().map(|value| value.to_bits()).collect();
        let index = *group_by_axis.entry(key).or_insert_with(|| {
            grids.push(Grid {
                axis,
                values: Vec::new(),
                labels: Vec::new(),
                ingredients: Vec::new(),
            });
            grids.len() - 1
        });
        let name = &labels[column + 1];
        let ingredient = ingredient(name);
        ingredients.insert(ingredient.clone());
        let grid = &mut grids[index];
        grid.values.push(values);
        grid.labels.push(name.clone());
        grid.ingredients.push(ingredient);
    }

    let declared = d["sources"]
        .as_array()
        .ok_or_else(|| invalid("Missing QIB source declarations"))?;
    if grids.len() != declared.len() || ingredients.len() != 32 {
        return Err(invalid(
            "QIB grid or ingredient coverage differs from the reviewed library",
        ));
    }
    let mut selected = None;
    for (index, (grid, spec)) in grids.into_iter().zip(declared).enumerate() {
        let key = format!("X{}", index + 1);
        if spec["source_id"] != key
            || spec["n_variables"].as_u64() != Some(grid.axis.len() as u64)
            || spec["n_observations"].as_u64() != Some(grid.values.len() as u64)
        {
            return Err(invalid(format!("Unexpected QIB source shape for {key}")));
        }
        if key == source {
            let observations: Vec<_> = (1..=grid.values.len())
                .map(|row| format!("{source}:r{row}"))
                .collect();
            let mut block = make_block(
                grid.axis,
                grid.values,
                vec![
                    ("label".into(), grid.labels),
                    ("ingredient".into(), grid.ingredients),
                ],
                Some(observations.clone()),
                Some(observations),
                &["ingredient"],
            )?;
            block.name = spec["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing QIB source name"))?
                .into();
            selected = Some(block);
        }
    }
    selected.ok_or_else(|| invalid("Unknown QIB source ID"))
}

struct Grid {
    axis: Vec<f64>,
    values: Vec<Vec<f64>>,
    labels: Vec<String>,
    ingredients: Vec<String>,
}

fn input<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|file| file.name == name)
        .ok_or_else(|| invalid(format!("Missing QIB input {name}")))
}

fn table(bytes: &[u8]) -> Result<Vec<Vec<String>>> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let rows = read_delimited_records(bytes, ',', true, None).map_err(invalid)?;
    if rows
        .first()
        .is_none_or(|header| rows.iter().any(|row| row.len() != header.len()))
    {
        return Err(invalid("Expected a rectangular QIB source table"));
    }
    Ok(rows)
}

fn column_names(header: &[String]) -> Result<Vec<String>> {
    // Match the source reader's duplicate header suffixes, including labels
    // whose original spelling already ends in a numeric suffix.
    let reserved: HashSet<_> = header.iter().map(String::as_str).collect();
    let mut used = HashSet::new();
    let mut suffixes = HashMap::new();
    let mut labels = Vec::with_capacity(header.len());
    for name in header {
        if name.trim().is_empty() {
            return Err(invalid("Empty QIB spectrum header"));
        }
        let mut candidate = name.clone();
        if used.contains(&candidate) {
            let suffix = suffixes.entry(name).or_insert(1);
            loop {
                candidate = format!("{name}.{suffix}");
                *suffix += 1;
                if !reserved.contains(candidate.as_str()) && !used.contains(&candidate) {
                    break;
                }
            }
        }
        used.insert(candidate.clone());
        labels.push(candidate);
    }
    Ok(labels)
}

fn ingredient(label: &str) -> String {
    let base = label
        .rsplit_once('.')
        .filter(|(_, suffix)| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
        .map_or(label, |(base, _)| base);
    base.strip_suffix(" (fingerprint region)")
        .unwrap_or(base)
        .replace(", fingerprint region)", ")")
}

fn missing(value: &str) -> bool {
    matches!(
        value,
        "" | "NA" | "N/A" | "#N/A" | "<NA>" | "NaN" | "nan" | "-NaN" | "-nan" | "NULL" | "null"
    )
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! LUMA SLUM solar reflectance and thermal emissivity with the library page keys.
use std::collections::{HashMap, HashSet};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use super::{
    invalid,
    lot_c::{make_block, number},
    Block, BrowserFile, Result,
};

const THERMAL: &str = "LUMA_SLUM_IR.csv";
const SOLAR: &str = "LUMA_SLUM_SW.csv";
const LIBRARY: &str = "2013_LUMA_SLUM.pdf";

fn file<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|file| file.name == name)
        .ok_or_else(|| invalid(format!("Missing SLUM resource {name}")))
}

fn records(file: &BrowserFile) -> Result<Vec<Vec<String>>> {
    read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)
}

fn keys(header: &[String]) -> Result<&[String]> {
    if header.first().map(String::as_str) != Some("wavelength") || header.len() != 75 {
        return Err(invalid(
            "Expected a wavelength and 74 SLUM specimen columns",
        ));
    }
    let ids = &header[1..];
    if ids.iter().any(|id| id.trim().is_empty())
        || ids.iter().collect::<HashSet<_>>().len() != ids.len()
    {
        return Err(invalid("Missing or repeated SLUM specimen code"));
    }
    Ok(ids)
}

fn library_index<'a>(
    file: &BrowserFile,
    codes: &'a HashSet<&str>,
) -> Result<HashMap<&'a str, (&'static str, u32)>> {
    const MATERIALS: [&str; 10] = [
        "BRICK",
        "ROOFING TILE",
        "ASPHALT",
        "METAL",
        "CONCRETE/CEMENT",
        "PVC",
        "STONE",
        "GRANITE",
        "ROOFING SHINGLE",
        "QUARTZITE",
    ];
    let headings: Vec<_> = MATERIALS
        .into_iter()
        .flat_map(|material| {
            let prefix: String = material.chars().filter(|c| !c.is_whitespace()).collect();
            codes
                .iter()
                .map(move |&code| (format!("{prefix}{code}"), code, material))
        })
        .collect();
    let pdf = lopdf::Document::load_mem(&file.bytes).map_err(invalid)?;
    let mut found = HashMap::new();
    for (page, _) in pdf.get_pages() {
        let text = pdf.extract_text(&[page]).map_err(invalid)?;
        // PDF glyph runs split both material headings and complete sample codes.
        let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let mut page_matches = headings
            .iter()
            .filter(|(heading, _, _)| text.contains(heading.as_str()));
        if let Some((_, code, material)) = page_matches.next() {
            if page_matches.next().is_some() {
                return Err(invalid(format!("Ambiguous SLUM library page {page}")));
            }
            if found.insert(*code, (*material, page)).is_some() {
                return Err(invalid(format!("Duplicate SLUM library page for {code}")));
            }
        }
    }
    if found.len() != codes.len() {
        return Err(invalid(format!(
            "Found {} of {} SLUM specimen headings in the original library",
            found.len(),
            codes.len()
        )));
    }
    Ok(found)
}

pub(super) fn project(
    id: &str,
    source: &str,
    files: &[BrowserFile],
    _descriptor: &Value,
) -> Result<Block> {
    if id.trim_start_matches("new_dec26_") != "s0372" {
        return Err(invalid("Unknown SLUM dataset"));
    }
    let (name, other, n_bands, role, unit) = match source {
        "X1" => (THERMAL, SOLAR, 556, "emissivity", "µm"),
        "X2" => (SOLAR, THERMAL, 988, "solar_reflectance", "nm"),
        _ => return Err(invalid("Unknown SLUM source")),
    };
    let rows = records(file(files, name)?)?;
    let (header, data) = rows
        .split_first()
        .ok_or_else(|| invalid("Missing SLUM table"))?;
    let samples = keys(header)?.to_vec();
    let code_set: HashSet<_> = samples.iter().map(String::as_str).collect();
    let alternate = records(file(files, other)?)?;
    let alternate_keys = keys(
        alternate
            .first()
            .ok_or_else(|| invalid("Missing paired SLUM header"))?,
    )?;
    if alternate_keys
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>()
        != code_set
    {
        return Err(invalid("Solar and thermal specimen keys differ"));
    }
    if data.len() != n_bands || data.iter().any(|row| row.len() != header.len()) {
        return Err(invalid("Unexpected SLUM table shape"));
    }
    let library = library_index(file(files, LIBRARY)?, &code_set)?;
    let mut axis = Vec::with_capacity(n_bands);
    let mut spectra = vec![Vec::with_capacity(n_bands); samples.len()];
    for row in data {
        axis.push(number(&row[0])?);
        for (signal, value) in spectra.iter_mut().zip(&row[1..]) {
            let value = match value.trim() {
                "" | "NA" | "NaN" => f64::NAN,
                value => number(value)?,
            };
            if value.is_infinite() {
                return Err(invalid("Infinite SLUM spectral value"));
            }
            signal.push(value);
        }
    }
    if spectra
        .iter()
        .any(|values| !values.iter().any(|value| value.is_finite()))
    {
        return Err(invalid("SLUM specimen has no recorded spectral values"));
    }
    let surfaces = samples
        .iter()
        .map(|code| library[code.as_str()].0.to_owned())
        .collect();
    let pages = samples
        .iter()
        .map(|code| library[code.as_str()].1.to_string())
        .collect();
    let observations = (1..=samples.len())
        .map(|index| format!("{source}:record_{index}"))
        .collect();
    let count = samples.len();
    let mut block = make_block(
        axis,
        spectra,
        vec![
            ("signal_role".into(), vec![role.into(); count]),
            ("surface".into(), surfaces),
            ("library_page".into(), pages),
            ("native_axis_unit".into(), vec![unit.into(); count]),
        ],
        Some(samples),
        Some(observations),
        &["surface"],
    )?;
    block.name = name.into();
    Ok(block)
}

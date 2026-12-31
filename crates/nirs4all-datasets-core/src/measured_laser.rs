// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native-grid projections of laser and infrared measurement series.

use std::collections::{HashMap, HashSet};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;

use crate::browser::{metadata, BrowserFile};
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{file, invalid, number, require, sheet, strings, table, Projection};
use crate::Result;

type Row = Vec<String>;
type SpectralRow = (String, Row, Row);

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "martin_regolith"
            | "sludge_material_raman"
            | "methane_ice_ftir"
            | "volcanic_glass_mir"
            | "stein_chloride_raman"
            | "exciton_phonon_raman"
            | "textile_composition_ftir"
            | "rex_pet_products"
            | "bath_violet_sers"
            | "cotton_redye"
            | "adenine_interlab"
            | "uric_coadsorption"
            | "betalactam_raman"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let inventory = metadata()["original_manifests"][id]["files"]
        .as_array()
        .ok_or_else(|| invalid("Missing laser original inventory"))?;
    let ordered = inventory
        .iter()
        .map(|item| {
            file(
                files,
                item["name"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing original filename"))?,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    match id {
        "martin_regolith"
        | "sludge_material_raman"
        | "methane_ice_ftir"
        | "textile_composition_ftir"
        | "rex_pet_products"
        | "bath_violet_sers" => text_series(id, &ordered, descriptor),
        "volcanic_glass_mir" => glass(&ordered, descriptor),
        "stein_chloride_raman" => chlorides(&ordered, descriptor),
        "exciton_phonon_raman" => exciton(files, &ordered, descriptor),
        "cotton_redye" => redye(&ordered, descriptor),
        "adenine_interlab" => adenine(&ordered, descriptor),
        "uric_coadsorption" => uric(&ordered, descriptor),
        "betalactam_raman" => betalactams(&ordered, descriptor),
        _ => Err(invalid(format!("Missing laser recipe for {id}"))),
    }
}

fn text(bytes: &[u8]) -> Result<&str> {
    Ok(std::str::from_utf8(bytes)
        .map_err(invalid)?
        .trim_start_matches('\u{feff}'))
}

fn after_lines(mut text: &str, count: usize) -> Result<&str> {
    for _ in 0..count {
        text = text
            .split_once('\n')
            .ok_or_else(|| invalid("Missing original text preamble"))?
            .1;
    }
    Ok(text)
}

fn whitespace(text: &str) -> Vec<Row> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split_whitespace().map(str::to_owned).collect())
        .collect()
}

fn csv(bytes: &[u8], delimiter: char, header: bool) -> Result<Vec<Row>> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}

fn two(rows: Vec<Row>) -> Result<(Row, Row)> {
    require(
        !rows.is_empty() && rows.iter().all(|row| row.len() == 2),
        "Expected original XY columns",
    )?;
    Ok(rows
        .into_iter()
        .map(|mut row| {
            let y = row.pop().expect("validated width");
            let x = row.pop().expect("validated width");
            (x, y)
        })
        .unzip())
}

fn bits(row: &[String]) -> Result<Vec<u64>> {
    row.iter().map(|v| number(v).map(f64::to_bits)).collect()
}

struct Grid {
    axis: Row,
    bits: Vec<u64>,
    rows: Vec<SpectralRow>,
}

#[derive(Default)]
struct Groups(Vec<(String, Vec<Grid>)>);

impl Groups {
    fn add(&mut self, title: &str, axis: Row, mut row: SpectralRow) -> Result<()> {
        for value in &mut row.1 {
            if missing(value)
                || value
                    .trim_start_matches(['-', '+'])
                    .eq_ignore_ascii_case("nan")
            {
                value.clear();
            }
        }
        let vector = bits(&axis)?;
        let title_index = self
            .0
            .iter()
            .position(|(name, _)| name == title)
            .unwrap_or_else(|| {
                self.0.push((title.into(), Vec::new()));
                self.0.len() - 1
            });
        let grids = &mut self.0[title_index].1;
        let grid_index = grids
            .iter()
            .position(|grid| grid.bits == vector)
            .unwrap_or_else(|| {
                grids.push(Grid {
                    axis,
                    bits: vector,
                    rows: Vec::new(),
                });
                grids.len() - 1
            });
        grids[grid_index].rows.push(row);
        Ok(())
    }

    fn write(self, projection: &mut Projection, descriptor: &Value, padded: bool) -> Result<()> {
        for (prefix, grids) in self.0 {
            let multiple = grids.len() > 1;
            for (index, grid) in grids.into_iter().enumerate() {
                let n = index + 1;
                let source = if padded {
                    format!("{prefix}_{n:02}")
                } else if multiple {
                    format!("{prefix}_{n}")
                } else {
                    prefix.clone()
                };
                projection.add(descriptor, &source, &grid.axis, "", grid.rows, Ok)?;
            }
        }
        Ok(())
    }

    fn finish(
        self,
        descriptor: &Value,
        padded: bool,
        metadata: &[&str],
    ) -> Result<Vec<BrowserFile>> {
        let mut projection = Projection::new(descriptor, strings(metadata))?;
        self.write(&mut projection, descriptor, padded)?;
        projection.finish()
    }
}

fn text_series(id: &str, files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut groups = Groups::default();
    let mut pair_keys = HashMap::<String, HashMap<String, Vec<u64>>>::new();
    let mut unique = HashSet::new();
    for (index, file) in files.iter().enumerate() {
        let key = stem(&file.name)?;
        let content = text(&file.bytes)?;
        let (title, axis, signal, observation, fields) = match id {
            "martin_regolith" => {
                let parts = key.split('_').collect::<Vec<_>>();
                let [mineral, lo, hi, void, mode] = parts.as_slice() else {
                    return Err(invalid("Unexpected regolith filename"));
                };
                require(
                    matches!(*mineral, "OLV" | "PYX"),
                    "Unknown regolith material",
                )?;
                let (title, header, scale) = match *mode {
                    "a" => ("ambient", "Wavenumber (cm-1)", 1.0),
                    "r" => ("wavelength", "Wavelength (micron)", 1000.0),
                    "sae" => ("asteroid", "Wavenumber (cm-1)", 1.0),
                    _ => return Err(invalid("Unknown regolith mode")),
                };
                require(
                    content.lines().next().is_some_and(|s| s.contains(header)),
                    "Regolith spectral unit does not match the mode",
                )?;
                let data = whitespace(after_lines(content, 1)?);
                require(
                    data.iter()
                        .all(|row| row.len() == 3 && number(&row[2]).is_ok()),
                    "Missing regolith uncertainty",
                )?;
                let axis = data
                    .iter()
                    .map(|row| number(&row[0]).map(|v| (v * scale).to_string()))
                    .collect::<Result<Row>>()?;
                (
                    title,
                    axis,
                    column(&data, 1),
                    key.to_owned(),
                    vec![
                        key.rsplit_once('_').unwrap().0.into(),
                        (*mineral).into(),
                        format!("{lo}-{hi}"),
                        number(void)?.to_string(),
                    ],
                )
            }
            "sludge_material_raman" => {
                let original = key
                    .strip_prefix("Raman spectrum_532nm_")
                    .ok_or_else(|| invalid("Missing sludge Raman filename prefix"))?;
                let (material, title) =
                    if let Some(label) = original.strip_suffix("_baseline corrected data") {
                        (label, "corrected")
                    } else {
                        (
                            original
                                .strip_suffix("_raw data")
                                .ok_or_else(|| invalid("Missing sludge Raman view"))?,
                            "raw",
                        )
                    };
                let (axis, signal) = two(whitespace(content))?;
                require(
                    pair_keys
                        .entry(material.into())
                        .or_default()
                        .insert(title.into(), bits(&axis)?)
                        .is_none(),
                    "Duplicate sludge Raman view",
                )?;
                let (base, treatment) = material
                    .strip_suffix("_H2O2")
                    .map_or((material, "original"), |base| (base, "H2O2"));
                (
                    title,
                    axis,
                    signal,
                    material.into(),
                    strings(&[base, treatment]),
                )
            }
            "methane_ice_ftir" => {
                let (label, title) = key
                    .split_once(", ")
                    .ok_or_else(|| invalid("Missing methane ice view"))?;
                let (temp, mixture) = label
                    .split_once(" K ")
                    .ok_or_else(|| invalid("Missing methane ice temperature"))?;
                require(
                    matches!(title, "raw" | "corrected"),
                    "Unknown methane ice view",
                )?;
                let (axis, signal) = two(csv(content.as_bytes(), ',', false)?)?;
                require(
                    pair_keys
                        .entry(label.into())
                        .or_default()
                        .insert(title.into(), Vec::new())
                        .is_none(),
                    "Duplicate methane ice view",
                )?;
                (
                    title,
                    axis,
                    signal,
                    label.into(),
                    vec![mixture.into(), number(temp)?.to_string()],
                )
            }
            "textile_composition_ftir" => {
                let (axis, signal) = two(csv(content.as_bytes(), ',', false)?)?;
                ("ftir", axis, signal, key.into(), vec![key.into()])
            }
            "rex_pet_products" => {
                let (axis, signal) = two(csv(after_lines(content, 1)?.as_bytes(), ';', false)?)?;
                let material = key
                    .strip_prefix("FT-IR ")
                    .unwrap_or(key)
                    .split(" sample")
                    .next()
                    .unwrap_or(key);
                require(unique.insert(bits(&signal)?), "Duplicate polymer curve")?;
                ("ftir", axis, signal, key.into(), vec![material.into()])
            }
            "bath_violet_sers" => {
                let region = if file.name.contains("siPart") {
                    "Si"
                } else {
                    "SERS"
                };
                let (axis, signal) = two(whitespace(content))?;
                let power = if index < 2 { "10" } else { "100" };
                require(
                    files.len() == 4
                        && (axis.len() == 1001) == (power == "10")
                        && (index % 2 == 1) == (region == "Si"),
                    "Unexpected crystal violet exposure or region",
                )?;
                (
                    "violet",
                    axis,
                    signal,
                    format!("{region}_{power}"),
                    strings(&[region, power]),
                )
            }
            _ => return Err(invalid("Unknown text-series recipe")),
        };
        groups.add(title, axis, (observation, signal, fields))?;
    }
    if id == "sludge_material_raman" {
        require(
            pair_keys.len() == 21
                && pair_keys
                    .values()
                    .all(|views| views.len() == 2 && views.get("raw") == views.get("corrected")),
            "Sludge raw and corrected axes do not match by specimen",
        )?;
    }
    if id == "methane_ice_ftir" {
        require(
            pair_keys.len() == 12 && pair_keys.values().all(|views| views.len() == 2),
            "Incomplete methane ice raw/corrected pairs",
        )?;
    }
    groups.finish(
        descriptor,
        false,
        if id == "martin_regolith" {
            &["preparation"]
        } else {
            &[]
        },
    )
}

fn glass(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut assays = HashMap::new();
    for input in files.iter().filter(|file| file.name.ends_with(".xlsx")) {
        let key = stem(&input.name)?
            .strip_suffix("_SEM")
            .ok_or_else(|| invalid("Unexpected glass chemistry basename"))?;
        let grid = sheet(input, None, None)?;
        require(
            grid.len() >= 3 && grid[0].len() == 2,
            "Unexpected glass assay layout",
        )?;
        let mapping = grid[2..]
            .iter()
            .map(|row| (row[0].to_ascii_lowercase(), row[1].clone()))
            .collect::<HashMap<_, _>>();
        require(
            mapping.len() == 14
                && mapping.get("so3").is_some_and(|v| v == "n.d.")
                && mapping.get("nio").is_some_and(|v| v == "n.d.")
                && assays.insert(key, mapping).is_none(),
            "Unexpected assay or duplicate glass",
        )?;
    }
    let mut groups = Groups::default();
    let mut fractions = HashMap::<String, HashSet<String>>::new();
    let targets = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing glass target declarations"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing glass target name"))
        })
        .collect::<Result<Vec<_>>>()?;
    for file in files.iter().filter(|file| file.name.ends_with(".txt")) {
        let fields = stem(&file.name)?.split('_').collect::<Vec<_>>();
        let [index, rock, size, temp, _, _] = fields.as_slice() else {
            return Err(invalid("Unrecognized glass filename"));
        };
        let key = format!("{index}_{rock}");
        let assay = assays
            .get(key.as_str())
            .ok_or_else(|| invalid("Missing matching glass assay"))?;
        let document = file
            .bytes
            .iter()
            .copied()
            .map(char::from)
            .collect::<String>();
        let (header, data) = document
            .split_once("#Wavenumber")
            .ok_or_else(|| invalid("Missing glass wavenumber heading"))?;
        let mut headings = header.lines().skip(1);
        require(
            headings.next().is_some_and(|line| line.trim() == *index)
                && headings.next().is_some_and(|line| line.trim() == *rock),
            "Glass accession disagrees with source spectrum",
        )?;
        let fields = header
            .split("### Background")
            .next()
            .unwrap_or(header)
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(key, value)| (key.trim(), value.split('\t').next().unwrap().trim()))
            .collect::<HashMap<_, _>>();
        require(
            fields.get("Grainsize") == Some(size)
                && number(
                    fields
                        .get("Temperature")
                        .ok_or_else(|| invalid("Missing glass temperature"))?,
                )? == number(temp)?,
            "Glass fraction metadata disagree",
        )?;
        let data = whitespace(after_lines(data, 1)?);
        for row in &data {
            require(
                row.len() == 3 && (number(&row[1])? - 10000.0 / number(&row[0])?).abs() <= 1e-6,
                "Glass wavelength and wavenumber disagree",
            )?;
        }
        fractions.entry(key).or_default().insert((*size).into());
        let get_val = |name: &str| -> Result<String> {
            let token = assay
                .get(name)
                .ok_or_else(|| invalid(format!("Missing glass assay {name}")))?;
            if token == "n.d." {
                Ok(String::new())
            } else {
                Ok(token.clone())
            }
        };
        let mut values = vec![
            format!("glass_{index}"),
            number(temp)?.to_string(),
            assay
                .get("c2o3")
                .ok_or_else(|| invalid("Missing reported C2O3"))?
                .clone(),
            get_val("mno")?,
        ];
        for target in &targets {
            values.push(match *target {
                "glass" => (*rock).into(),
                "fraction_um" => (*size).into(),
                name => get_val(name)?,
            });
        }
        groups.add(
            "diffuse",
            column(&data, 0),
            (format!("glass_{index}_{size}"), column(&data, 2), values),
        )?;
    }
    require(
        fractions.len() == assays.len() && fractions.values().all(|values| values.len() == 4),
        "Incomplete glass fraction or assay inventory",
    )?;
    groups.finish(
        descriptor,
        false,
        &["sample_id", "temperature_c", "c2o3_reported", "mno"],
    )
}

fn chlorides(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut groups = Groups::default();
    for file in files {
        let label = stem(&file.name)?;
        let content = text(&file.bytes)?;
        if label.ends_with("_fit") {
            let data = whitespace(content);
            require(
                data.len() == 1024 && data.iter().all(|row| row.len() == 4),
                "Unexpected derived chloride fit",
            )?;
        } else if label.starts_with("RT") {
            let data = whitespace(after_lines(content, 10)?);
            require(
                data.iter().all(|row| row.len() == 7),
                "Unexpected chloride sum columns",
            )?;
            let polar = label
                .split('_')
                .nth(1)
                .ok_or_else(|| invalid("Missing chloride polarisation"))?;
            let axis = column(&data, 0);
            for row in &data {
                // The reported total is independent when a channel has no measurement.
                if row[2..].iter().any(|v| missing(v)) {
                    continue;
                }
                let total = number(&row[1])?;
                let sum = row[2..]
                    .iter()
                    .map(|v| number(v))
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .sum::<f64>();
                require(
                    (total - sum).abs() <= 1e-12 * total.abs().max(1.0),
                    "Chloride reported sum differs from channels",
                )?;
            }
            for col in 1..7 {
                groups.add(
                    if col == 1 {
                        "reported_sum"
                    } else {
                        "wavenumber"
                    },
                    axis.clone(),
                    (
                        format!("rt_{polar}_{}", col - 1),
                        column(&data, col),
                        strings(&["K2ReCl6", "", polar]),
                    ),
                )?;
            }
        } else {
            let data = csv(content.as_bytes(), '\t', true)?;
            let (head, data) = table(&data)?;
            require(head[0] == "Energy", "Missing chloride energy axis")?;
            let axis = column(data, 0);
            for (col, name) in head.iter().enumerate().skip(1) {
                let (compound, polar, temp) = if label == "K2SnCl6" {
                    (
                        "K2SnCl6",
                        name.strip_prefix("c_").unwrap_or(name),
                        String::new(),
                    )
                } else {
                    let polar = if label == "Parallel" {
                        "par"
                    } else {
                        "crossed"
                    };
                    require(
                        name.starts_with(&polar[..1]),
                        "Chloride polarisation label disagrees",
                    )?;
                    let temp = name
                        .get(1..name.len().saturating_sub(1))
                        .ok_or_else(|| invalid("Missing chloride temperature"))?;
                    ("K2ReCl6", polar, number(temp.trim())?.to_string())
                };
                groups.add(
                    "energy",
                    axis.clone(),
                    (
                        format!("{label}_{name}"),
                        column(data, col),
                        vec![compound.into(), temp, polar.into()],
                    ),
                )?;
            }
        }
    }
    groups.finish(descriptor, false, &[])
}

fn adenine(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [zipfile, tablefile] = files else {
        return Err(invalid("Expected native and common-grid adenine originals"));
    };
    let table_data = csv(&tablefile.bytes, ',', true)?;
    let (head, data) = table(&table_data)?;
    require(
        head.len() > 9,
        "Missing adenine metadata or spectral columns",
    )?;
    let mut zip = archive(&zipfile.bytes)?;
    let mut selected = members(&mut zip, |name| name.ends_with(".txt"))?;
    let mut groups = Groups::default();
    let mut common = Vec::new();
    for row in data {
        let [lab, substrate, laser, method, code, role, dose, batch, rep] = &row[..9] else {
            return Err(invalid("Missing adenine identity columns"));
        };
        require(
            *method == format!("{substrate}@{laser}"),
            "Adenine laser and substrate labels disagree",
        )?;
        let sample = format!("{lab}_{substrate}_{laser}_{code}_{batch}");
        let rep = if rep == "NA" { "" } else { rep };
        let key = if rep.is_empty() {
            sample.clone()
        } else {
            format!("{sample}_{rep}")
        };
        let name = format!("Dataset/{key}.txt");
        let index = selected
            .remove(&name)
            .ok_or_else(|| invalid(format!("Missing adenine original {name}")))?;
        let native = member(&mut zip, index)?;
        let (axis, signal) = two(whitespace(text(&native)?))?;
        let labels = vec![
            sample,
            lab.clone(),
            substrate.clone(),
            laser.clone(),
            method.clone(),
            code.clone(),
            role.clone(),
            format!("batch_{batch}"),
            rep.into(),
            if missing(dose) {
                String::new()
            } else {
                number(dose)?.to_string()
            },
        ];
        groups.add("native", axis, (key.clone(), signal, labels.clone()))?;
        common.push((
            key,
            row[9..]
                .iter()
                .map(|v| if missing(v) { String::new() } else { v.clone() })
                .collect(),
            labels,
        ));
    }
    require(selected.is_empty(), "Unexpected unmatched adenine original")?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "lab",
            "substrate",
            "laser_nm",
            "method_code",
            "standard_code",
            "source_role",
            "batch",
            "replica",
        ]),
    )?;
    groups.write(&mut projection, descriptor, true)?;
    projection.add(descriptor, "common", &head[9..], "", common, Ok)?;
    projection.finish()
}

fn uric(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one coadsorption archive"));
    };
    let mut zip = archive(&file.bytes)?;
    let selected = members(&mut zip, |name| {
        name.ends_with(".txt") && !name.ends_with("read me.txt")
    })?;
    let mut groups = Groups::default();
    let time = Regex::new(r"(\d+(?:\.\d+)?)min").map_err(invalid)?;
    let level = Regex::new(r"^(\d+(?:\.\d+)?)uM/").map_err(invalid)?;
    for (name, index) in selected {
        let native = member(&mut zip, index)?;
        let (axis, signal) = two(whitespace(text(&native)?))?;
        let parts = name.split('/').collect::<Vec<_>>();
        require(parts.len() >= 3, "Missing coadsorption folder provenance")?;
        let sample = name.rsplit_once('/').unwrap().0;
        let subject = parts[2..parts.len() - 1].join("/");
        let capture = |re: &Regex| {
            re.captures(&subject)
                .and_then(|c| c.get(1))
                .map_or_else(String::new, |m| m.as_str().into())
        };
        let subject_upper = subject.to_ascii_uppercase();
        let reagent = ["4ATP", "CV", "MB", "R6G", "UA"]
            .into_iter()
            .find(|code| subject_upper.contains(*code))
            .unwrap_or_default();
        groups.add(
            "baseline",
            axis,
            (
                name.clone(),
                signal,
                vec![
                    sample.into(),
                    parts[1].into(),
                    reagent.into(),
                    capture(&time),
                    capture(&level),
                ],
            ),
        )?;
    }
    groups.finish(descriptor, true, &["sample_id", "figure", "reagent_code"])
}

fn betalactams(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one betalactam archive"));
    };
    let mut zip = archive(&file.bytes)?;
    let selected = members(&mut zip, |name| {
        name.ends_with(".csv") || name.ends_with(".asc")
    })?;
    let mut groups = Groups::default();
    let mut controls = HashMap::<String, Vec<u64>>::new();
    for (name, index) in selected {
        let basename = name.rsplit('/').next().unwrap_or(&name);
        let label = stem(basename)?;
        if let Some(drug) = label
            .strip_suffix("Powder")
            .filter(|_| name.ends_with(".csv"))
        {
            let raw = member(&mut zip, index)?;
            let latin = raw.into_iter().map(char::from).collect::<String>();
            let grid = csv(after_lines(&latin, 3)?.as_bytes(), ',', false)?;
            require(
                !grid.is_empty() && grid.iter().all(|row| row.len() >= 11),
                "Unexpected powder reference layout",
            )?;
            for (coordinate, columns, laser) in [
                (0, [1, 2], "1064"),
                (0, [3, 4], "785"),
                (5, [6, 7], "532"),
                (8, [9, 10], "633"),
            ] {
                for col in columns {
                    if grid
                        .iter()
                        .any(|row| missing(&row[coordinate]) != missing(&row[col]))
                    {
                        continue;
                    }
                    let mut axis = Row::new();
                    let mut signal = Row::new();
                    for row in grid.iter().filter(|row| !missing(&row[coordinate])) {
                        axis.push(row[coordinate].clone());
                        signal.push(row[col].clone());
                    }
                    groups.add(
                        "powder",
                        axis,
                        (
                            format!("{label}_column_{}", col + 1),
                            signal,
                            vec![
                                format!("{drug}_powder"),
                                laser.into(),
                                drug.into(),
                                String::new(),
                            ],
                        ),
                    )?;
                }
            }
        } else if name.contains("/colloids/") && name.ends_with(".csv") {
            let native = member(&mut zip, index)?;
            let (axis, signal) = two(csv(&native, ',', false)?)?;
            groups.add(
                "uv",
                axis,
                (
                    basename.into(),
                    signal,
                    strings(&[label, "", "", label.strip_suffix("NP").unwrap_or(label)]),
                ),
            )?;
        } else if name.ends_with(".asc") {
            let native = member(&mut zip, index)?;
            let content = text(&native)?;
            if basename.ends_with("50umx50um-ND2.asc") {
                require(
                    content.lines().count() == 9,
                    "Expected a matrix export outside the spectral population",
                )?;
                continue;
            }
            let (axis, signal) = two(whitespace(&content.replace(',', ".")))?;
            if label.contains("SemNp") {
                let fingerprint = bits(&signal)?;
                if let Some(previous) = controls.get(basename) {
                    require(
                        *previous == fingerprint,
                        "Conflicting duplicate betalactam reference",
                    )?;
                    continue;
                }
                controls.insert(basename.into(), fingerprint);
            }
            let drug = if label.starts_with("Meropenem") {
                "Meropenem"
            } else {
                "Ampicilina"
            };
            let metal = ["SemNp", "Co", "Cu", "V"]
                .into_iter()
                .find(|part| label.contains(*part))
                .ok_or_else(|| invalid("Missing betalactam colloid from original label"))?;
            groups.add(
                "sers",
                axis,
                (
                    basename.into(),
                    signal,
                    vec![
                        format!("{drug}_{metal}"),
                        String::new(),
                        drug.into(),
                        metal.into(),
                    ],
                ),
            )?;
        } else if name.contains("/AmpBi/") && name.ends_with(".csv") && !name.contains("Correcao") {
            let native = member(&mut zip, index)?;
            let (axis, signal) = two(csv(&native, ',', false)?)?;
            let (metal, code) = if basename.contains("BiNp") {
                ("Bi", "Bi")
            } else {
                ("unspecified", "")
            };
            groups.add(
                "sers",
                axis,
                (
                    basename.into(),
                    signal,
                    vec![
                        format!("Ampicilina_{metal}"),
                        String::new(),
                        "Ampicilina".into(),
                        code.into(),
                    ],
                ),
            )?;
        }
    }
    groups.finish(descriptor, true, &["sample_id", "laser_nm"])
}

fn missing(value: &str) -> bool {
    matches!(value, "" | "NA" | "N/A" | "NaN" | "nan" | "--")
}

fn redye(files: &[&BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    let mut originals = Vec::<(String, String, Vec<f64>)>::new();
    let mut original_axis = Vec::new();
    for (source, file) in ["table_one", "table_two"].into_iter().zip(files) {
        let mut data = csv(after_lines(text(&file.bytes)?, 8)?.as_bytes(), ',', true)?;
        if let Some(h) = data.first_mut() {
            for (i, name) in h.iter_mut().enumerate() {
                if name.is_empty() {
                    *name = format!("unnamed_{i}");
                }
            }
        }
        let (head, data) = table(&data)?;
        require(head.len() > 5, "Missing redye metadata columns")?;
        let axis = &head[4..head.len() - 1];
        let width = axis.len();
        let current = bits(axis)?;
        if source == "table_one" {
            original_axis = current;
        } else {
            require(
                original_axis.get(..width) == Some(current.as_slice()),
                "Redye overlap uses a different original grid",
            )?;
        }
        let mut rows = Vec::new();
        for row in data {
            let code = &row[2];
            require(code == &row[3], "Conflicting redye labels")?;
            let (underlying, overlay) = if let Some(extra) = code.strip_prefix("rredye") {
                ("red", extra)
            } else if code.ends_with("behrwhite") {
                (
                    match code.as_bytes()[0] {
                        b'r' => "red",
                        b'w' => "white",
                        b'g' => "green",
                        _ => return Err(invalid("Unknown painted redye sample")),
                    },
                    "behr_white",
                )
            } else {
                (code.as_str(), "none")
            };
            let spectrum = &row[4..head.len() - 1];
            let values = spectrum
                .iter()
                .map(|value| number(value))
                .collect::<Result<Vec<_>>>()?;
            let key = if !missing(&row[1]) {
                format!("scan_{}", row[1])
            } else {
                // The provider omitted this identity. Match the overlapping
                // channels with the original recipe's cosine criterion, and
                // accept only one spectrum across the whole reference view.
                let norm = values.iter().map(|value| value * value).sum::<f64>();
                let mut matched = originals.iter().filter(|(_, _, reference)| {
                    let reference = &reference[..width];
                    let other_norm = reference.iter().map(|value| value * value).sum::<f64>();
                    let dot = values
                        .iter()
                        .zip(reference)
                        .map(|(a, b)| a * b)
                        .sum::<f64>();
                    norm > 0.0 && other_norm > 0.0 && 1.0 - dot / (norm * other_norm).sqrt() < 1e-10
                });
                let (key, sample, _) = matched
                    .next()
                    .ok_or_else(|| invalid("Missing original redye identity"))?;
                require(
                    matched.next().is_none() && sample == code,
                    "Ambiguous or conflicting redye identity",
                )?;
                key.clone()
            };
            if source == "table_one" {
                originals.push((key.clone(), code.clone(), values));
            }
            rows.push((
                key,
                spectrum.to_vec(),
                vec![code.clone(), underlying.into(), overlay.into()],
            ));
        }
        projection.add(descriptor, source, axis, "", rows, Ok)?;
    }
    projection.finish()
}

fn delayed_table(file: &BrowserFile, preamble: usize) -> Result<Vec<Row>> {
    csv(
        after_lines(text(&file.bytes)?, preamble)?.as_bytes(),
        ',',
        true,
    )
}

fn exciton(
    files: &[BrowserFile],
    ordered: &[&BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let long_native = file(files, "data tr-raman.txt")?;
    let long_alt = file(files, "data tr-raman_5 K_long dynamics.txt")?;
    require(
        long_alt.bytes == file(files, "oscillation map long.txt")?.bytes,
        "Long-delay source copies differ",
    )?;
    let long = delayed_table(long_native, 0)?;
    let long_alt = delayed_table(long_alt, 0)?;
    let (long_header, long_rows) = table(&long)?;
    let (alt_header, alt_rows) = table(&long_alt)?;
    require(
        long_header[0] == "Delay_ps"
            && long_header.len() == alt_header.len()
            && long_rows.len() == alt_rows.len(),
        "Unexpected long delay table",
    )?;
    let explicit = long_header[1..]
        .iter()
        .map(|name| {
            name.strip_prefix("RamanShift_cm-1_")
                .map(str::to_owned)
                .ok_or_else(|| invalid("Missing long delay shift label"))
        })
        .collect::<Result<Row>>()?;
    require(
        bits(&explicit)? == bits(&alt_header[1..])?,
        "Long-delay grids disagree",
    )?;
    for (row, alternate) in long_rows.iter().zip(alt_rows) {
        for (a, b) in row.iter().zip(alternate) {
            require(
                (number(a)? - number(b)?).abs() <= 2e-12,
                "Long-delay signal views disagree",
            )?;
        }
    }
    let anti = delayed_table(file(files, "fluence_antistokes.txt")?, 1)?;
    let (anti_head, anti_rows) = table(&anti)?;
    require(
        anti_rows.len() == 8 && anti_head.len() == 1341,
        "Unexpected fluence Anti-Stokes map",
    )?;
    let map: [(&str, f64); 4] = [("18", 18.5), ("46", 46.2), ("130", 138.9), ("230", 231.5)];
    let mut anti_by_code = HashMap::<u64, &Row>::new();
    let mut groups = Groups::default();
    for row in anti_rows {
        let fluence = number(&row[0])?;
        require(
            anti_by_code.insert(fluence.to_bits(), row).is_none(),
            "Duplicate mapped fluence",
        )?;
        if !map.iter().any(|(_, v)| *v == fluence) {
            groups.add(
                "anti_fluence",
                anti_head[1..].to_vec(),
                (
                    format!("anti_fluence_{fluence}"),
                    row[1..].to_vec(),
                    strings(&["anti_fluence", &fluence.to_string(), ""]),
                ),
            )?;
        }
    }
    let filename = Regex::new(r"^(Anti-Stokes|Stokes)_(\d+)uJcm-2$").map_err(invalid)?;
    for file in ordered {
        let basename = stem(&file.name)?;
        if let Some(labels) = filename.captures(basename) {
            let series = &labels[1];
            let fluence = &labels[2];
            let table_data = delayed_table(file, 3)?;
            let (head, all) = table(&table_data)?;
            let selected = all
                .iter()
                .filter(|row| !missing(&row[0]))
                .collect::<Vec<_>>();
            let axis = selected.iter().map(|row| row[0].clone()).collect::<Row>();
            for (col, label) in head.iter().enumerate().skip(1) {
                let delay = number(label.trim_end_matches(" ps"))?;
                require(
                    selected.iter().all(|row| !missing(&row[col])),
                    "Unkeyed shift in exciton trace",
                )?;
                let key = format!("{basename}_{label}");
                let fields = vec![series.into(), fluence.into(), delay.to_string()];
                if series == "Anti-Stokes" && delay == 2.0 {
                    let map_code = map
                        .iter()
                        .find(|(code, _)| *code == fluence)
                        .ok_or_else(|| invalid("Missing mapped Anti-Stokes fluence"))?
                        .1;
                    let wide = anti_by_code
                        .get(&map_code.to_bits())
                        .ok_or_else(|| invalid("Missing matching Anti-Stokes map row"))?;
                    let trace = all
                        .iter()
                        .filter(|row| !missing(&row[col]))
                        .map(|row| row[col].clone())
                        .collect::<Row>();
                    let start = anti_head[1..]
                        .len()
                        .checked_sub(trace.len())
                        .ok_or_else(|| invalid("Invalid Anti-Stokes overlap width"))?;
                    require(
                        matches!(start, 0 | 386)
                            && bits(&trace)? == bits(&wide[start + 1..])?
                            && bits(&axis)?
                                == bits(
                                    anti_head
                                        .get(start + 1..start + 1 + axis.len())
                                        .ok_or_else(|| {
                                            invalid("Invalid Anti-Stokes overlap coordinates")
                                        })?,
                                )?,
                        "Unverified Anti-Stokes overlap",
                    )?;
                    groups.add(
                        "anti_fluence",
                        anti_head[1..].to_vec(),
                        (key, wide[1..].to_vec(), fields),
                    )?;
                    continue;
                }
                groups.add(
                    if series == "Stokes" { "stokes" } else { "anti" },
                    axis.clone(),
                    (
                        key,
                        selected.iter().map(|row| row[col].clone()).collect(),
                        fields,
                    ),
                )?;
            }
        } else if matches!(
            file.name.as_str(),
            "LF-5K.txt" | "HF-5K.txt" | "data tr-raman.txt"
        ) {
            let (source, series) = match file.name.as_str() {
                "LF-5K.txt" => ("lf", "LF"),
                "HF-5K.txt" => ("hf", "HF"),
                _ => ("long", "long"),
            };
            let owned;
            let (axis, data) = if series == "long" {
                (explicit.as_slice(), long_rows)
            } else {
                owned = delayed_table(file, 3 * usize::from(series == "LF"))?;
                let (head, data) = table(&owned)?;
                (&head[1..], data)
            };
            for row in data {
                let delay = number(&row[0])?.to_string();
                groups.add(
                    source,
                    axis.to_vec(),
                    (
                        format!("{series}_{delay}"),
                        row[1..].to_vec(),
                        vec![series.into(), String::new(), delay],
                    ),
                )?;
            }
        } else if matches!(
            file.name.as_str(),
            "Fluence Stokes.txt" | "pol-depend Raman Static.txt" | "static_stok_temperature.txt"
        ) {
            let kind = match file.name.as_str() {
                "Fluence Stokes.txt" => "fluence",
                "pol-depend Raman Static.txt" => "static_pol",
                _ => "static_temp",
            };
            let grid = delayed_table(file, usize::from(kind == "static_temp"))?;
            let (head, data) = table(&grid)?;
            let axis = column(data, 0);
            for (col, label) in head.iter().enumerate().skip(1) {
                let fluence = if kind == "fluence" {
                    number(label)?.to_string()
                } else {
                    String::new()
                };
                groups.add(
                    kind,
                    axis.clone(),
                    (
                        format!("{kind}_{label}"),
                        column(data, col),
                        vec![kind.into(), fluence, String::new()],
                    ),
                )?;
            }
        }
    }
    groups.finish(descriptor, false, &["series", "nominal_fluence"])
}

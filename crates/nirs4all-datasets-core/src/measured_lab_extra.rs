// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original projections for laboratory spectral series.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use nirs4all_formats::{open_bytes, SpectralArray};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{file, invalid, number, require, sheet, strings, Projection};
use crate::{Error, Result};

type Row = Vec<String>;
type Observations = Vec<(String, Row, Row)>;
type Block = (Vec<f64>, Observations);

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "aqueous_hcl_ir_raman"
            | "essential_antibiotic_powders"
            | "high_order_sers"
            | "pelagic_sargassum_atr"
            | "toffolo_sediments_ftir"
            | "diesel_cleaner_atr"
    )
}

fn numeric(data: &[f64]) -> Row {
    data.iter().map(f64::to_string).collect()
}

fn signal(name: &str, bytes: &[u8], key: &str) -> Result<SpectralArray> {
    let basename = Path::new(name)
        .file_name()
        .ok_or_else(|| invalid("Missing source basename"))?;
    let mut records = open_bytes(Path::new(basename), bytes).map_err(invalid)?;
    require(records.len() == 1, "Expected one native spectral record")?;
    let result = records
        .pop()
        .unwrap()
        .signals
        .remove(key)
        .ok_or_else(|| invalid(format!("Missing native signal {key}")))?;
    require(
        result.axis.unit == "cm-1",
        "Unexpected native spectral axis unit",
    )?;
    Ok(result)
}

fn pairs(bytes: &[u8], header: bool, missing: bool) -> Result<(Vec<f64>, Vec<f64>)> {
    let rows = read_delimited_records(bytes, ',', header, None).map_err(invalid)?;
    let rows = if header {
        rows.get(1..)
            .ok_or_else(|| invalid("Missing spectral table header"))?
    } else {
        rows.as_slice()
    };
    rows.iter()
        .map(|row| {
            let [axis, value] = row.as_slice() else {
                return Err(invalid("Unexpected spectral column count"));
            };
            let value = if missing && (value.is_empty() || value.eq_ignore_ascii_case("nan")) {
                f64::NAN
            } else {
                number(value)?
            };
            Ok((number(axis)?, value))
        })
        .collect::<Result<Vec<_>>>()
        .map(|rows| rows.into_iter().unzip())
}

fn compare(a: impl Iterator<Item = f64>, b: &[f64], size: usize, tolerance: f64) -> bool {
    size == b.len() && a.zip(b).all(|(a, &b)| (a - b).abs() <= tolerance)
}

fn cleaner(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "MZ100722EX.dx")?;
    let decoded = signal(&file.name, &file.bytes, "signal")?;
    let axis = &decoded.axis.values;
    let values = &decoded.values;
    let min = values
        .iter()
        .copied()
        .reduce(f64::min)
        .ok_or_else(|| invalid("Empty cleaner spectrum"))?;
    let max = values.iter().copied().reduce(f64::max).unwrap_or(min);
    require(
        decoded.unit.as_deref() == Some("TRANSMITTANCE")
            && file
                .bytes
                .windows(b"##TITLE=MZ100722EX".len())
                .any(|part| part == b"##TITLE=MZ100722EX")
            && axis.len() == 1868
            && (axis[0] - 399.2649).abs() <= 0.001
            && (axis[1867] - 4000.364).abs() <= 0.001
            && (min - 65.20).abs() <= 0.005
            && (max - 100.65).abs() <= 0.005,
        "Unexpected cleaner JCAMP declarations or scaling",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "material_code"]))?;
    projection.add(
        descriptor,
        "Cleaner ATR",
        &numeric(axis),
        "",
        [(
            "MZ100722EX".into(),
            numeric(values),
            strings(&["MZ100722EX", "MZ100722EX"]),
        )],
        Ok,
    )?;
    projection.finish()
}

fn acid(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "Oh_et_al_2026_data_and_code.zip")?.bytes)?;
    let mut projection = Projection::new(descriptor, strings(&["reading", "technique"]))?;
    for (mode, start, count, kind) in [
        ("IR", 1000, 23, "absorbance"),
        ("Raman", 200, 13, "intensity"),
    ] {
        let base = format!("Oh_et_al_2026_data_and_code/{mode}/{mode}_");
        let combined = format!("{base}all_concentrations.txt");
        let entries = members(&mut zip, |name| {
            name == combined || (name.starts_with(&base) && name.ends_with("M.csv"))
        })?;
        require(
            entries.len() == count + 1,
            "Unexpected HCl concentration count",
        )?;
        let bytes = member(
            &mut zip,
            *entries
                .get(&combined)
                .ok_or_else(|| invalid("Missing HCl concentration matrix"))?,
        )?;
        let matrix = std::str::from_utf8(&bytes)
            .map_err(invalid)?
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                line.split_whitespace()
                    .map(|token| {
                        if token.eq_ignore_ascii_case("nan") {
                            Ok(f64::NAN)
                        } else {
                            number(token)
                        }
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        require(
            matrix.iter().all(|row| row.len() == count + 1)
                && matrix
                    .iter()
                    .skip(1)
                    .map(|row| row[0])
                    .eq((start..=4000).map(f64::from)),
            "Unexpected HCl matrix shape or axis",
        )?;
        let levels: HashMap<_, _> = matrix[0]
            .iter()
            .enumerate()
            .skip(1)
            .map(|(index, level)| (level.to_bits(), index))
            .collect();
        require(levels.len() == count, "Duplicate HCl concentration")?;
        let mut observations = Vec::new();
        let mut seen = HashSet::new();
        let mut entries: Vec<_> = entries.into_iter().collect();
        entries.sort_by_key(|(_, index)| *index);
        for (name, index) in entries.into_iter().filter(|(name, _)| name != &combined) {
            let level = number(&name[base.len()..name.len() - 5])?;
            let column = *levels
                .get(&level.to_bits())
                .ok_or_else(|| invalid("Unknown HCl concentration"))?;
            require(seen.insert(column), "Duplicate HCl concentration file")?;
            let bytes = member(&mut zip, index)?;
            let expected = format!("wavenumber_cm-1,{kind}");
            require(
                std::str::from_utf8(&bytes)
                    .map_err(invalid)?
                    .lines()
                    .next()
                    .is_some_and(|header| header.trim() == expected),
                "Unexpected HCl signal declaration",
            )?;
            let (axis, values) = pairs(&bytes, true, true)?;
            require(
                axis.len() + 1 == matrix.len()
                    && matrix[1..]
                        .iter()
                        .zip(axis.iter().zip(&values))
                        .all(|(row, (&x, &y))| {
                            row[0] == x
                                && (row[column] == y || (row[column].is_nan() && y.is_nan()))
                        }),
                "HCl concentration file differs from combined matrix",
            )?;
            let retained = if mode == "Raman" {
                require(
                    values[0].is_nan() && values[values.len() - 1].is_nan(),
                    "Unexpected measured Raman endpoints",
                )?;
                &values[1..values.len() - 1]
            } else {
                values.as_slice()
            };
            require(
                retained.iter().all(|value| value.is_finite()),
                "Missing measured HCl values",
            )?;
            let id = stem(&name)?.to_owned();
            observations.push((
                id.clone(),
                numeric(retained),
                vec![id, mode.into(), level.to_string()],
            ));
        }
        let axis = if mode == "Raman" {
            (201..4000).map(|v| v.to_string()).collect::<Row>()
        } else {
            (start..=4000).map(|v| v.to_string()).collect()
        };
        projection.add(
            descriptor,
            &format!("HCl {mode}"),
            &axis,
            "",
            observations,
            Ok,
        )?;
    }
    projection.finish()
}

fn sers(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let pattern = Regex::new(r"^(Ag|Cu|Au)_(4ABT|AAP|BT|MB)_(\d+)(?:nm|_1200)?_(\d+)x(\d+)s_([0-9]+(?:mW|microW))_m(\d+)$").map_err(invalid)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "reading",
            "compound_code",
            "laser_nm",
            "accumulations",
            "duration_s",
            "power_token",
            "scan_code",
        ]),
    )?;
    for (filename, compound, count, analyte) in [
        ("4-ABT.zip", "4ABT", 90, "4-aminobenzenethiol"),
        ("AAP.zip", "AAP", 2, "Acetaminophen"),
        ("BT.zip", "BT", 50, "Benzenethiol"),
        ("MB.zip", "MB", 30, "Methylene blue"),
    ] {
        let mut zip = archive(&file(files, filename)?.bytes)?;
        let entries = members(&mut zip, |name| name.ends_with(".SPA"))?;
        require(entries.len() == count, "Unexpected SERS measurement count")?;
        let mut groups = BTreeMap::<String, (Block, HashSet<usize>)>::new();
        for (name, index) in entries {
            let label = stem(&name)?;
            let capture = pattern
                .captures(label)
                .ok_or_else(|| invalid("Unexpected SERS label"))?;
            require(&capture[2] == compound, "Unexpected SERS archive compound")?;
            let kind = label.rsplit_once("_m").unwrap().0;
            let index_number = capture[7].parse::<usize>().map_err(invalid)?;
            let signal = signal(&name, &member(&mut zip, index)?, "raman_intensity")?;
            let ((axis, observations), scans) = groups
                .entry(kind.into())
                .or_insert_with(|| ((signal.axis.values.clone(), Vec::new()), HashSet::new()));
            require(
                *axis == signal.axis.values && scans.insert(index_number),
                "SERS scan repeated or used another wavelength grid",
            )?;
            let labels = vec![
                label.into(),
                capture[2].into(),
                capture[3].into(),
                capture[4].into(),
                capture[5].into(),
                capture[6].into(),
                capture[7].into(),
                capture[1].into(),
                analyte.into(),
            ];
            observations.push((label.into(), numeric(&signal.values), labels));
        }
        for (condition, ((axis, observations), scans)) in groups {
            let n = if compound == "AAP" { 1 } else { 10 };
            require(
                scans.len() == n && (1..=n).all(|index| scans.contains(&index)),
                "Incomplete SERS repeat sequence",
            )?;
            projection.add(
                descriptor,
                &condition,
                &numeric(&axis),
                "",
                observations,
                Ok,
            )?;
        }
    }
    projection.finish()
}

fn sediments(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(
        &file(
            files,
            "FTIR spectral library of archaeological sediments_Michael Toffolo.zip",
        )?
        .bytes,
    )?;
    let clay = Regex::new(r"^Clay minerals ([3-9]00)ºC 4h$").map_err(invalid)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["material_label", "optical_mode", "reading"]),
    )?;
    let mut reference = Vec::new();
    for mode in ["ATR", "Transmission"] {
        let prefix = format!("Spectral library_Michael Toffolo/{mode}/");
        let entries = members(&mut zip, |name| {
            name.starts_with(&prefix) && (name.ends_with(".SPA") || name.ends_with(".CSV"))
        })?;
        let mut csv = entries
            .iter()
            .filter_map(|(name, &index)| name.strip_suffix(".CSV").map(|stem| (stem, index)))
            .collect::<BTreeMap<_, _>>();
        let names = entries
            .keys()
            .filter_map(|name| {
                name.strip_suffix(".SPA")
                    .map(|stem| stem[prefix.len()..].to_owned())
            })
            .collect::<Vec<_>>();
        require(
            names.len() == 74 && (reference.is_empty() || reference == names),
            "Sediment view material keys differ",
        )?;
        reference = names;
        let mut axis = Vec::new();
        let mut observations = Vec::new();
        let mut heated = HashSet::new();
        for (name, &index) in entries.iter().filter(|(name, _)| name.ends_with(".SPA")) {
            let stem = name.strip_suffix(".SPA").unwrap();
            let matched = if csv.contains_key(stem) {
                vec![stem]
            } else {
                csv.keys()
                    .copied()
                    .filter(|key| stem.starts_with(key))
                    .collect()
            };
            require(
                matched.len() == 1,
                "Missing or ambiguous paired sediment CSV",
            )?;
            let csv_index = csv.remove(matched[0]).unwrap();
            let signal = signal(name, &member(&mut zip, index)?, "absorbance")?;
            if axis.is_empty() {
                axis = signal.axis.values.clone();
            }
            require(
                axis.len() == 7468 && axis == signal.axis.values,
                "Unexpected sediment SPA grid",
            )?;
            let (coords, values) = pairs(&member(&mut zip, csv_index)?, false, false)?;
            require(
                coords.len() == 7469 && values[0] == 0.0 && (coords[0] - 399.6748).abs() < 1e-5,
                "Unexpected sediment export padding",
            )?;
            require(
                compare(
                    coords[1..].iter().rev().copied(),
                    &axis,
                    coords.len() - 1,
                    7e-4,
                ) && compare(
                    values[1..].iter().rev().copied(),
                    &signal.values,
                    values.len() - 1,
                    5.1e-7,
                ),
                "Sediment SPA and CSV differ",
            )?;
            let label = stem[prefix.len()..].to_owned();
            let (temperature, material) = if let Some(capture) = clay.captures(&label) {
                (capture[1].to_owned(), "Clay minerals".to_owned())
            } else {
                let (temperature, material) = match label.as_str() {
                    "Clay minerals unheated" => ("", "Clay minerals"),
                    "Anhydrite_gypsum heated to 600ºC 2h" => ("600", "Anhydrite"),
                    "Bassanite_gypsum heated to 300ºC 2h" => ("300", "Bassanite"),
                    other => {
                        require(
                            !other.contains("ºC"),
                            "Undocumented sediment heating condition",
                        )?;
                        ("", other.split('_').next().unwrap_or(other))
                    }
                };
                (temperature.into(), material.into())
            };
            if !temperature.is_empty() {
                heated.insert(label.clone());
            }
            let reading = format!("{mode}:{label}");
            observations.push((
                reading.clone(),
                numeric(&signal.values),
                vec![label, mode.into(), reading, temperature, material],
            ));
        }
        require(
            csv.is_empty() && heated.len() == 9,
            "Unpaired sediment spectrum or incomplete thermal inventory",
        )?;
        projection.add(
            descriptor,
            &format!("Sediments {mode}"),
            &numeric(&axis),
            "",
            observations,
            Ok,
        )?;
    }
    projection.finish()
}

fn sargassum(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "ATR-FTIR spectra of CE and SB from Sargassum.zip")?.bytes)?;
    let pattern =
        Regex::new(r"^(Ma2[34])_(CE|SB)_(\d\dd|NDS)_(\d)([a-e])\.CSV$").map_err(invalid)?;
    let entries = members(&mut zip, |name| !name.ends_with('/'))?;
    require(
        entries.len() == 102,
        "Unexpected Sargassum sample inventory",
    )?;
    let mut groups = BTreeMap::<String, Block>::new();
    let mut triplicates = HashMap::<String, HashSet<String>>::new();
    for (name, index) in entries {
        let capture = pattern
            .captures(&name)
            .ok_or_else(|| invalid("Unknown Sargassum sample name"))?;
        let campaign = &capture[1];
        let stage = &capture[3];
        require(
            (campaign == "Ma24") == (stage == "NDS"),
            "Sargassum campaign disagrees with stage",
        )?;
        let days = match stage {
            "00d" => "0",
            "01d" => "1",
            "07d" => "7",
            "14d" => "14",
            "28d" => "28",
            "56d" => "56",
            "NDS" => "",
            _ => return Err(invalid("Unknown decomposition stage")),
        };
        let (block, fraction) = if &capture[2] == "CE" {
            ("Crude extract".into(), "Aqueous crude extract")
        } else {
            (format!("Biomass {campaign}"), "Solid biomass")
        };
        let reading = stem(&name)?.to_owned();
        let sample = reading[..reading.len() - 1].to_owned();
        require(
            triplicates
                .entry(sample.clone())
                .or_default()
                .insert(capture[5].into()),
            "Repeated Sargassum acquisition",
        )?;
        let (grid, values) = pairs(&member(&mut zip, index)?, false, false)?;
        let (axis, observations) = groups
            .entry(block)
            .or_insert_with(|| (grid.clone(), Vec::new()));
        require(*axis == grid, "Sargassum within-view grid mismatch")?;
        let labels = vec![
            sample,
            reading.clone(),
            campaign.into(),
            capture[2].into(),
            stage.into(),
            capture[4].into(),
            capture[5].into(),
            days.into(),
            fraction.into(),
        ];
        observations.push((reading, numeric(&values), labels));
    }
    require(
        triplicates.values().all(|scans| scans.len() == 3),
        "Incomplete Sargassum triplicates",
    )?;
    let mut standards = archive(&file(files, "ATR-FTIR Spectra of Standards.zip")?.bytes)?;
    let entries = members(&mut standards, |name| {
        name.ends_with(".SPA") || name.ends_with(".CSV") || name.ends_with(".JDX")
    })?;
    let mut axis = Vec::new();
    let mut observations = Vec::new();
    let mut labels = HashSet::new();
    for (name, &index) in entries.iter().filter(|(name, _)| name.ends_with(".SPA")) {
        let key = stem(name)?;
        let signal = signal(name, &member(&mut standards, index)?, "absorbance")?;
        if axis.is_empty() {
            axis = signal.axis.values.clone();
        }
        require(
            axis == signal.axis.values,
            "Sargassum standards use different axes",
        )?;
        let csv_label = if key == "Citrate" {
            "Sodium citrate"
        } else {
            key
        };
        for (_, &csv) in entries
            .iter()
            .filter(|(name, _)| name.ends_with(&format!("/{csv_label}.CSV")))
        {
            let (coords, values) = pairs(&member(&mut standards, csv)?, false, false)?;
            require(
                compare(coords.iter().rev().copied(), &axis, coords.len(), 0.002)
                    && compare(
                        values.iter().rev().copied(),
                        &signal.values,
                        values.len(),
                        6e-8,
                    ),
                "Sargassum standard CSV and SPA differ",
            )?;
        }
        let jdx = format!("{}.JDX", name.strip_suffix(".SPA").unwrap());
        if let Some(&jdx_index) = entries.get(&jdx) {
            let second = self::signal(&jdx, &member(&mut standards, jdx_index)?, "signal")?;
            require(
                compare(
                    second.axis.values.iter().rev().copied(),
                    &axis,
                    second.axis.values.len(),
                    0.004,
                ) && compare(
                    second.values.iter().rev().copied(),
                    &signal.values,
                    second.values.len(),
                    1e-8,
                ),
                "Sargassum standard JCAMP and SPA differ",
            )?;
        }
        labels.insert(key.to_owned());
        let mut fields = strings(&[key, key]);
        fields.resize(9, String::new());
        observations.push((key.into(), numeric(&signal.values), fields));
    }
    require(
        labels
            == strings(&["Calcium lactate", "Citrate", "Sodium alginate"])
                .into_iter()
                .collect(),
        "Unexpected Sargassum standards",
    )?;
    groups.insert("Measured standards".into(), (axis, observations));
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "reading",
            "campaign_code",
            "material_code",
            "stage_code",
            "sample_number",
            "repeat_code",
        ]),
    )?;
    for (name, (axis, observations)) in groups {
        projection.add(descriptor, &name, &numeric(&axis), "", observations, Ok)?;
    }
    projection.finish()
}

fn antibiotics(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "n5wc25bg4f-v1.zip")?.bytes)?;
    let entries = members(&mut zip, |name| !name.ends_with('/'))?;
    require(
        entries.len() == 8
            && entries
                .keys()
                .filter(|name| name.contains("Theoretical"))
                .count()
                == 2,
        "Unexpected antibiotic workbook inventory",
    )?;
    let (_, &model) = entries
        .iter()
        .find(|(name, _)| name.contains("4-molecule"))
        .ok_or_else(|| invalid("Missing antibiotic simulation companion"))?;
    require(
        file(files, "4-molecule_IR_Raman_Nalidixic_acid .xlsx")?.bytes == member(&mut zip, model)?,
        "Antibiotic simulation origin mismatch",
    )?;
    let regex = Regex::new(r"^x0 = ([0-9.]+)\ndx = (-[0-9.]+) \(cm-1\)$").map_err(invalid)?;
    let mut panel = HashSet::new();
    let mut projection = Projection::new(
        descriptor,
        strings(&["molecule_label", "mode_label", "laser_nm", "reading"]),
    )?;
    for laser in [0, 488, 532, 633, 1064] {
        let prefix = if laser == 0 {
            "Average experimental IR".into()
        } else {
            format!("{laser} nm ")
        };
        let matching = entries
            .iter()
            .filter(|(name, _)| {
                name.rsplit('/')
                    .next()
                    .is_some_and(|name| name.starts_with(&prefix))
            })
            .collect::<Vec<_>>();
        let [(filename, index)] = matching.as_slice() else {
            return Err(invalid("Unexpected antibiotic experimental workbook"));
        };
        let book = BrowserFile {
            name: (*filename).clone(),
            bytes: member(&mut zip, **index)?,
        };
        let rows = sheet(&book, None, None)?;
        require(
            rows.len() > 3 && !rows[0].is_empty(),
            "Incomplete antibiotic worksheet",
        )?;
        let mode = if laser == 0 {
            "ATR-FTIR".into()
        } else {
            format!("Raman {laser} nm")
        };
        let mut groups = BTreeMap::<usize, Block>::new();
        let mut add = |label: &str, axis: Vec<f64>, values: Row| -> Result<()> {
            require(!label.is_empty(), "Missing antibiotic molecule label")?;
            let (grid, spectra) = groups
                .entry(axis.len())
                .or_insert_with(|| (axis.clone(), Vec::new()));
            require(
                *grid == axis && values.len() == grid.len(),
                "Antibiotic wavelength grid mismatch",
            )?;
            if laser == 0 {
                panel.insert(label.to_owned());
            }
            let target = if panel.contains(label) { label } else { "" };
            let reading = format!("{mode}:{label}");
            let laser = if laser == 0 {
                String::new()
            } else {
                laser.to_string()
            };
            spectra.push((
                reading.clone(),
                values,
                vec![label.into(), mode.clone(), laser, reading, target.into()],
            ));
            Ok(())
        };
        if matches!(laser, 488 | 633) {
            for column in 0..rows[0].len() {
                let params = regex
                    .captures(&rows[1][column])
                    .ok_or_else(|| invalid("Missing microscope Raman axis parameters"))?;
                let (start, delta) = (number(&params[1])?, number(&params[2])?);
                let count = rows[2..]
                    .iter()
                    .take_while(|row| !row[column].is_empty())
                    .count();
                require(
                    rows[2 + count..].iter().all(|row| row[column].is_empty()),
                    "Interrupted antibiotic microscope spectrum",
                )?;
                let axis = (0..count)
                    .map(|index| start + delta * index as f64)
                    .collect();
                add(
                    &rows[0][column],
                    axis,
                    rows[2..2 + count]
                        .iter()
                        .map(|row| row[column].clone())
                        .collect(),
                )?;
            }
        } else if laser == 532 {
            require(rows[0].len() % 2 == 0, "Unpaired microscope Raman columns")?;
            for column in (0..rows[0].len()).step_by(2) {
                require(
                    rows[1][column] == "cm-1" && rows[2][column] == rows[2][column + 1],
                    "Unexpected Raman pair labels",
                )?;
                let axis = rows[3..]
                    .iter()
                    .map(|row| number(&row[column]))
                    .collect::<Result<_>>()?;
                add(
                    &rows[2][column],
                    axis,
                    rows[3..]
                        .iter()
                        .map(|row| row[column + 1].clone())
                        .collect(),
                )?;
            }
        } else {
            let start = if laser == 0 { 2 } else { 1 };
            require(
                rows[0][0]
                    == if laser == 0 {
                        "Wavenumber"
                    } else {
                        "Raman shift (1/cm)"
                    },
                "Unexpected antibiotic laboratory spectral heading",
            )?;
            require(
                laser != 0
                    || (rows[1][0] == "1/cm"
                        && rows[1][1..]
                            .iter()
                            .all(|field| field == "Absorption (Abs.)")),
                "Unexpected IR absorption scale",
            )?;
            let axis = rows[start..]
                .iter()
                .map(|row| number(&row[0]))
                .collect::<Result<Vec<_>>>()?;
            for column in 1..rows[0].len() {
                add(
                    &rows[0][column],
                    axis.clone(),
                    rows[start..]
                        .iter()
                        .map(|row| row[column].clone())
                        .collect(),
                )?;
            }
        }
        let expected: &[(usize, usize)] = match laser {
            0 => &[(1000, 14)],
            488 => &[(1198, 2)],
            532 => &[(1000, 9)],
            633 => &[(988, 7), (2960, 4)],
            _ => &[(2201, 13)],
        };
        require(
            groups
                .iter()
                .map(|(&width, (_, observations))| (width, observations.len()))
                .eq(expected.iter().copied()),
            "Unexpected antibiotic experimental coverage",
        )?;
        if laser == 0 {
            require(panel.len() == 14, "Incomplete antibiotic ATR panel")?;
        }
        for (width, (axis, observations)) in groups {
            projection.add(
                descriptor,
                &format!("{mode} {width}"),
                &numeric(&axis),
                "",
                observations,
                Ok,
            )?;
        }
    }
    projection.finish()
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
        "aqueous_hcl_ir_raman" => acid(files, descriptor),
        "essential_antibiotic_powders" => antibiotics(files, descriptor),
        "high_order_sers" => sers(files, descriptor),
        "pelagic_sargassum_atr" => sargassum(files, descriptor),
        "toffolo_sediments_ftir" => sediments(files, descriptor),
        "diesel_cleaner_atr" => cleaner(files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source recipes with laboratory tables in legacy Excel workbooks.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use nirs4all_formats::{read_xls_sheets, XlsCell};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

type Row = Vec<String>;
type Record = (String, Row, Row);

const OXIDES: [&str; 10] = [
    "sio2", "tio2", "al2o3", "cr2o3", "feo", "mno", "mgo", "cao", "na2o", "k2o",
];

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, "lunar_nwa12279" | "maaninka_raw_milk_mems_nir")
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "lunar_nwa12279" => lunar(files, descriptor),
        "maaninka_raw_milk_mems_nir" => milk(files, descriptor),
        _ => Err(invalid(format!(
            "Missing original workbook recipe for {id}"
        ))),
    }
}

fn numbers(values: &[String]) -> Result<Vec<f64>> {
    values.iter().map(|value| number(value)).collect()
}

fn worksheet_number(value: &str) -> Result<u32> {
    let value = number(value)?;
    let index = value as u32;
    require(f64::from(index) == value, "Invalid worksheet integer")?;
    Ok(index)
}

fn lunar(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let profiles = sheet(
        file(
            files,
            "Table S5 Original V-NIR Spectroscopic data in NWA 12279.xlsx",
        )?,
        None,
        Some((2152, 7)),
    )?;
    let epma = legacy_sheet(file(files, "Table S10 EPMA compositions and corresponding Raman shift values of olivines in NWA 12279.xls")?, None)?;
    require(
        epma.len() == 36
            && epma[2].len() >= 13
            && epma[2][1..11]
                .iter()
                .map(|v| v.trim().to_ascii_lowercase())
                .eq(OXIDES.map(str::to_owned)),
        "Unexpected olivine EPMA worksheet schema",
    )?;
    let mut lookup = HashMap::new();
    for row in &epma[3..epma.len() - 1] {
        let code = worksheet_number(&row[0])?;
        require(lookup.insert(code, row).is_none(), "Repeated EPMA point")?;
    }
    let mut out = Projection::new(descriptor, strings(&["below_detection"]))?;
    let grid: Vec<_> = profiles[1..].iter().map(|row| row[0].clone()).collect();
    out.add(descriptor, "profile", &grid, "", 1..=6, |channel| {
        require(
            worksheet_number(&profiles[0][channel])? as usize == channel,
            "Invalid V-NIR profile code",
        )?;
        let values = profiles[1..]
            .iter()
            .map(|row| row[channel].clone())
            .collect();
        let mut labels = strings(&["", "rock"]);
        labels.resize(12, String::new());
        Ok((format!("profile_{channel}"), values, labels))
    })?;

    type GridGroup = (Vec<f64>, Row, Vec<Record>);
    for (table_number, phase) in [(6, "spinel"), (7, "olivine"), (8, "pyroxene")] {
        let filename = format!(
            "Table S{table_number} Original Raman spectral data of {phase}s in NWA 12279.xlsx"
        );
        let raw = sheet(file(files, &filename)?, None, None)?;
        require(
            raw.len() >= 3 && raw[0].len() % 2 == 0,
            "Invalid lunar Raman worksheet shape",
        )?;
        let mut point_ids = HashSet::new();
        let mut groups = Vec::<GridGroup>::new();
        for column in (0..raw[0].len()).step_by(2) {
            let code = raw[0][column]
                .strip_prefix("Point ")
                .ok_or_else(|| invalid("Missing lunar Raman point"))?;
            let point = code.parse::<u32>().map_err(invalid)?;
            require(
                point_ids.insert(point)
                    && raw[1][column] == "Raman Shift"
                    && raw[1][column + 1] == "Intensity",
                "Invalid or repeated lunar Raman point",
            )?;
            let (axis, values): (Vec<_>, Vec<_>) = raw[2..]
                .iter()
                .filter(|row| !row[column].is_empty() || !row[column + 1].is_empty())
                .map(|row| (row[column].clone(), row[column + 1].clone()))
                .unzip();
            let positions = numbers(&axis)?;
            let intensities = numbers(&values)?;
            let mut labels = vec![String::new(), phase.into()];
            if phase == "olivine" {
                let row = lookup
                    .remove(&point)
                    .ok_or_else(|| invalid("Missing olivine EPMA point"))?;
                for peak in &row[row.len() - 2..] {
                    let peak = number(peak)?;
                    let maximum = positions
                        .iter()
                        .zip(&intensities)
                        .filter(|(x, _)| (*x - peak).abs() <= 7.0)
                        .reduce(|old, candidate| if candidate.1 > old.1 { candidate } else { old })
                        .ok_or_else(|| invalid("Missing olivine EPMA peak window"))?;
                    require(
                        (*maximum.0 - peak).abs() <= 3.0,
                        "Olivine Raman peak differs from linked EPMA point",
                    )?;
                }
                let mut censored = Vec::new();
                for (oxide, value) in OXIDES.iter().zip(&row[1..11]) {
                    if value.trim() == "b. d." {
                        censored.push(*oxide);
                        labels.push(String::new());
                    } else {
                        number(value)?;
                        labels.push(value.clone());
                    }
                }
                labels[0] = if censored.is_empty() {
                    "none".into()
                } else {
                    censored.join(" ")
                };
            } else {
                labels.resize(12, String::new());
            }
            let record = (format!("{phase}_{point}"), values, labels);
            if let Some((_, _, records)) = groups.iter_mut().find(|(grid, _, _)| grid == &positions)
            {
                records.push(record);
            } else {
                groups.push((positions, axis, vec![record]));
            }
        }
        let count = groups.len();
        for (index, (_, axis, records)) in groups.into_iter().enumerate() {
            let name = if count == 1 {
                phase.into()
            } else {
                format!("{phase}_{}", index + 1)
            };
            out.add(descriptor, &name, &axis, "", records, Ok)?;
        }
    }
    require(lookup.is_empty(), "Unmatched olivine EPMA keys")?;
    out.finish()
}

fn legacy_sheet(file: &BrowserFile, name: Option<&str>) -> Result<Vec<Row>> {
    let workbook = read_xls_sheets(&file.bytes).map_err(invalid)?;
    let sheet = workbook
        .into_iter()
        .find(|sheet| name.is_none_or(|name| sheet.name == name))
        .ok_or_else(|| invalid("Missing original BIFF worksheet"))?;
    let epoch_1904 = sheet.epoch_1904;
    sheet
        .rows
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|cell| match cell {
                    XlsCell::Error(error) => {
                        Err(invalid(format!("Unexpected source Excel error {error}")))
                    }
                    XlsCell::DateTime(value) if epoch_1904 => Ok((value + 1462.0).to_string()),
                    _ => Ok(cell.to_string()),
                })
                .collect()
        })
        .collect()
}

const MODES: [(&str, u32, u32); 4] = [
    ("Multi SE14", 1100, 1350),
    ("Multi_new SE20", 1550, 1950),
    ("Multi SE25", 2000, 2450),
    ("Reflection SE20", 1550, 1950),
];
const SESSIONS: [&str; 6] = [
    "16092019_2",
    "17092019_1",
    "17092019_2",
    "18092019_1",
    "18092019_2",
    "19092019_1",
];
type MilkKey = (String, String);

fn milk_reference(file: &BrowserFile) -> Result<HashMap<MilkKey, Row>> {
    let mut zip = archive(&file.bytes)?;
    let names = members(&mut zip, |name| {
        name.ends_with(".xlsx") || name.ends_with(".xls")
    })?;
    let load = |zip: &mut _, name: &str| -> Result<BrowserFile> {
        let index = names
            .get(name)
            .ok_or_else(|| invalid(format!("Missing milk worksheet {name}")))?;
        Ok(BrowserFile {
            name: name.into(),
            bytes: member(zip, *index)?,
        })
    };
    let reference = legacy_sheet(
        &load(&mut zip, "SmartFarm_Valio_reference_data.xls")?,
        Some("Sheet1"),
    )?;
    let (header, rows) = table(&reference)?;
    let key = fields(header, &["Eläinnumero", "Päivämäärä", "Lypsykerta"])?;
    let variables = fields(
        header,
        &[
            "Rasva %",
            "Valkuainen %",
            "Laktoosi %",
            "Kuiva-aine(TS) %",
            "Urea mg/100ml",
            "Solut 1000/ml",
        ],
    )?;
    require(rows.len() == 302, "Unexpected Valio reference count")?;
    let mut references = HashMap::new();
    let mut sessions = BTreeSet::new();
    for row in rows {
        let cow = format!("N{}", worksheet_number(&row[key[0]])?);
        let date = worksheet_number(&row[key[1]])?;
        let day = date
            .checked_sub(43724)
            .filter(|day| *day < 4)
            .ok_or_else(|| {
                invalid("Valio laboratory date outside the recorded September 2019 campaign")
            })?
            + 16;
        let session = format!("{day}092019_{}", worksheet_number(&row[key[2]])?);
        let values = select(row, &variables);
        numbers(&values)?;
        sessions.insert(session.clone());
        require(
            references.insert((session, cow), values).is_none(),
            "Repeated Valio reference key",
        )?;
    }
    let mut paired = HashMap::new();
    for session in sessions {
        let filename = format!("Measurement notes_{session}.xlsx");
        let notes = sheet(&load(&mut zip, &filename)?, Some("Sheet1"), None)?;
        let (header, rows) = table(&notes)?;
        let columns = fields(
            header,
            &[
                "Sample",
                "Measurement",
                "Incubation started",
                "Measurement started",
                "Lamp temp",
                "Ref recording",
            ],
        )?;
        for row in rows {
            let cow = row[columns[0]].trim();
            if cow.is_empty() || row[columns[1]] == "Final Reference" {
                continue;
            }
            let key = (session.clone(), cow.to_owned());
            if let Some(values) = references.get(&key) {
                let mut labels = values.clone();
                labels.extend([
                    row[columns[1]].clone(),
                    note_time(&row[columns[2]]).into(),
                    note_time(&row[columns[3]]).into(),
                    row[columns[4]].clone(),
                    note_time(&row[columns[5]]).into(),
                ]);
                require(
                    paired.insert(key, labels).is_none(),
                    "Repeated Valio measurement note key",
                )?;
            }
        }
    }
    Ok(paired)
}

fn note_time(value: &str) -> &str {
    // Excel may render a clock time as a datetime on the serial epoch date.
    // These note columns describe session-local times of day.
    let Some((date, time)) = value.split_once([' ', 'T']) else {
        return value;
    };
    if date.len() == 10
        && date.as_bytes()[4] == b'-'
        && date.as_bytes()[7] == b'-'
        && time.as_bytes().get(2) == Some(&b':')
        && time.as_bytes().get(5) == Some(&b':')
    {
        time
    } else {
        value
    }
}

fn select(row: &[String], indices: &[usize]) -> Row {
    indices.iter().map(|&i| row[i].clone()).collect()
}

fn milk_matrix(bytes: &[u8], grid: &[f64]) -> Result<Vec<Row>> {
    let text = std::str::from_utf8(bytes).map_err(invalid)?;
    let normalized = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join("\t"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut rows = read_delimited_records(normalized.as_bytes(), '\t', false, None)
        .map_err(invalid)?
        .into_iter();
    let axis = rows
        .next()
        .ok_or_else(|| invalid("Missing milk spectral coordinates"))?;
    require(numbers(&axis)? == grid, "Unexpected milk spectral grid")?;
    let rows = rows
        .map(|row| {
            let values = numbers(&row)?;
            require(
                values.len() == grid.len() && values.iter().any(|&value| value != 0.0),
                "Empty or misshaped milk spectral scan",
            )?;
            Ok(row)
        })
        .collect::<Result<Vec<_>>>()?;
    require(rows.len() == 20, "Unexpected number of milk spectral scans")?;
    Ok(rows)
}

fn verify_milk_combination(bytes: &[u8], a: &[u8], b: &[u8]) -> Result<()> {
    let parse = |bytes: &[u8]| -> Result<Vec<f64>> {
        std::str::from_utf8(bytes)
            .map_err(invalid)?
            .split_whitespace()
            .map(number)
            .collect()
    };
    require(
        parse(bytes)?
            .into_iter()
            .eq(parse(a)?.into_iter().chain(parse(b)?)),
        "Unexpected final-session milk concatenation",
    )
}

fn milk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let paired = milk_reference(file(files, "Measurement notes.zip")?)?;
    let mut groups = BTreeMap::<String, Vec<Record>>::new();
    let mut skipped = BTreeSet::new();
    let mut linked = 0;
    for session in SESSIONS {
        let input = file(files, &format!("Spectra_{session}.zip"))?;
        let mut zip = archive(&input.bytes)?;
        let entries = members(&mut zip, |_| true)?;
        let cows: BTreeSet<_> = entries
            .keys()
            .map(|name| {
                name.split_once('_')
                    .map(|(cow, _)| cow)
                    .ok_or_else(|| invalid("Missing cow code"))
            })
            .collect::<Result<_>>()?;
        require(
            entries.len() == 8 * (cows.len() + usize::from(session == "19092019_1")),
            "Unexpected milk archive inventory",
        )?;
        for cow in cows {
            let row = paired.get(&(session.into(), cow.into()));
            if row.is_some() {
                linked += 1;
            } else {
                skipped.insert((session.to_owned(), cow.to_owned()));
            }
            for (mode, start, end) in MODES {
                for ext in ["txt", "sbm"] {
                    let name = format!("{cow}_{mode}.{ext}");
                    let index = entries
                        .get(&name)
                        .ok_or_else(|| invalid(format!("Missing milk spectrum {name}")))?;
                    let Some(row) = row else { continue };
                    let grid: Vec<_> = (start..=end).step_by(2).map(f64::from).collect();
                    let spectrum = milk_matrix(&member(&mut zip, *index)?, &grid)?;
                    let output = groups.entry(format!("{mode} {ext}")).or_default();
                    for (replicate, values) in spectrum.into_iter().enumerate() {
                        let number = (replicate + 1).to_string();
                        let sample = format!("{session}:{cow}");
                        let id = format!("{sample}:{mode}:{number}");
                        let mut labels = vec![session.into(), cow.into()];
                        labels.extend(row[3..].iter().cloned());
                        labels.extend([number, sample]);
                        labels.extend(row[..3].iter().cloned());
                        output.push((id, values, labels));
                    }
                }
            }
        }
        if session == "19092019_1" {
            for (mode, _, _) in MODES {
                for ext in ["txt", "sbm"] {
                    let mut read = |key| -> Result<Vec<u8>> {
                        let name = format!("{key}_{mode}.{ext}");
                        let index = entries.get(&name).ok_or_else(|| {
                            invalid(format!("Missing final-session milk spectrum {name}"))
                        })?;
                        member(&mut zip, *index)
                    };
                    verify_milk_combination(&read("N599_532")?, &read("N599")?, &read("N532")?)?;
                }
            }
        }
    }
    require(
        linked == 295
            && skipped.iter().map(|(a, b)| (a.as_str(), b.as_str())).eq([
                ("17092019_2", "N590"),
                ("18092019_2", "N683"),
                ("19092019_1", "N638"),
            ]),
        "Unexpected milk reference matches",
    )?;
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "session",
            "cow",
            "total_solids",
            "urea",
            "cell_count",
            "measurement_number",
            "incubation_start",
            "measurement_start",
            "lamp_temp",
            "reference_time",
            "replicate_order",
            "sample_id",
        ]),
    )?;
    for (mode, start, end) in MODES {
        let axis: Vec<_> = (start..=end)
            .step_by(2)
            .map(|wavelength| wavelength.to_string())
            .collect();
        for ext in ["txt", "sbm"] {
            let name = format!("{mode} {ext}");
            let rows = groups
                .remove(&name)
                .ok_or_else(|| invalid("Missing milk acquisition mode"))?;
            out.add(descriptor, &name, &axis, "", rows, Ok)?;
        }
    }
    out.finish()
}

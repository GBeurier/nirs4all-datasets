// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source projections for declared laboratory spectra and reference tables.

use std::collections::{HashMap, HashSet};

use nirs4all_formats::{
    decode_xlsx_cells, DecodedSheet, DecodedWorkbook, XlsxCellValue, XlsxDecodeLimits,
};
use nirs4all_io_core::materialize::frame::{Column, Frame};
use nirs4all_io_core::materialize::join::join_tables;
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_simple::{
    fields, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

#[derive(Clone, Copy)]
enum Recipe {
    Charcoal,
    AtrPairs,
    Collagen,
    Chitosan,
    Cinzas,
    Poplar,
    Analgesics,
    Pla,
    Wood,
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "amazon_charcoal" => Self::Charcoal,
            "atr_pairs" => Self::AtrPairs,
            "carp_collagen" => Self::Collagen,
            "chitosan_peg" => Self::Chitosan,
            "cinzas_isotopes" => Self::Cinzas,
            "italian_poplar_soils" => Self::Poplar,
            "paraguay_ftir" => Self::Analgesics,
            "pla_lignin" => Self::Pla,
            "wood_density" => Self::Wood,
            _ => return None,
        })
    }
}

pub(crate) fn supports(id: &str) -> bool {
    Recipe::for_id(id).is_some()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one declared laboratory original"));
    };
    match Recipe::for_id(id).ok_or_else(|| Error::UnknownDataset(id.into()))? {
        Recipe::Charcoal => charcoal(file, descriptor),
        Recipe::AtrPairs => atr_pairs(file, descriptor),
        Recipe::Collagen => collagen(file, descriptor),
        Recipe::Chitosan => chitosan(file, descriptor),
        Recipe::Cinzas => cinzas(file, descriptor),
        Recipe::Poplar => poplar(file, descriptor),
        Recipe::Analgesics => analgesics(file, descriptor),
        Recipe::Pla => pla(file, descriptor),
        Recipe::Wood => wood(file, descriptor),
    }
}

fn workbook(file: &BrowserFile) -> Result<DecodedWorkbook> {
    decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited()).map_err(invalid)
}

fn decoded_sheet(sheet: &DecodedSheet) -> Result<Rows> {
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Missing original worksheet data"))?;
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let text = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token) => token.clone(),
            XlsxCellValue::Date {
                rendered: Some(text),
                ..
            } => text.clone(),
            _ => return Err(invalid("Unsupported original laboratory worksheet cell")),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = text;
    }
    Ok(rows)
}

fn named(book: &DecodedWorkbook, name: &str) -> Result<Rows> {
    let sheet = book
        .sheets
        .iter()
        .find(|sheet| sheet.name == name)
        .ok_or_else(|| invalid(format!("Missing declared laboratory sheet {name:?}")))?;
    decoded_sheet(sheet)
}

fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}

fn numeric_axis(rows: &[Row], index: usize) -> Result<Vec<f64>> {
    rows.iter().map(|row| number(&row[index])).collect()
}

fn target_names(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared target list"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing declared target name"))
        })
        .collect()
}

fn analgesics(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let table = read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)?;
    let (header, rows) = table
        .split_first()
        .ok_or_else(|| invalid("Missing analgesic table"))?;
    require(
        header.len() == 151
            && rows.iter().all(|row| row.len() == header.len())
            && header[1..]
                .iter()
                .map(String::as_str)
                .collect::<HashSet<_>>()
                == HashSet::from(["Aspirin", "Ibuprofen", "Acetaminophen"]),
        "Invalid original analgesic columns",
    )?;
    let axis = column(rows, 0);
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(
        descriptor,
        "ftir",
        &axis,
        "",
        header.iter().enumerate().skip(1),
        |(index, name)| {
            Ok((
                format!("drug_{index}"),
                column(rows, index),
                vec![name.clone()],
            ))
        },
    )?;
    projection.finish()
}

fn collagen(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let table = sheet(file, Some("Worksheet"), None)?;
    require(
        table.len() > 19 && table[0].len() >= 2 && table[18][0] == "XYDATA",
        "Missing original collagen spectrum",
    )?;
    let count = number(&table[14][1])?;
    require(
        count.fract() == 0.0 && count > 0.0 && count <= (table.len() - 19) as f64,
        "Collagen range exceeds its source worksheet",
    )?;
    let end = 19 + count as usize;
    let distorted = Regex::new(r"^[0-9]{2}\.[0-9]{3}\.[0-9]{3}$").map_err(invalid)?;
    let mut axis = Vec::new();
    let mut values = Vec::new();
    let mut excluded = 0;
    for row in &table[19..end] {
        let signal = number(&row[1])?;
        if distorted.is_match(&row[0]) {
            require(signal == 10.0, "Unexpected malformed collagen record")?;
            excluded += 1;
        } else {
            axis.push(row[0].clone());
            values.push(row[1].clone());
        }
    }
    require(
        excluded == 4,
        "Unexpected count of malformed collagen records",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    projection.add(
        descriptor,
        "atr",
        &axis,
        "",
        [("Worksheet".into(), values, strings(&["Worksheet"]))],
        Ok,
    )?;
    projection.finish()
}

fn chitosan(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let raw = sheet(file, Some("Biocomposites"), None)?;
    let (header, rows) = raw
        .split_first()
        .ok_or_else(|| invalid("Missing chitosan table"))?;
    require(
        header.len() >= 22,
        "Missing declared chitosan worksheet columns",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    for (name, start, spectra) in [
        ("ch", 0, 1),
        ("cha", 3, 1),
        ("b1_7", 6, 7),
        ("b8_13", 15, 6),
    ] {
        let end = start + spectra + 1;
        let selected = rows
            .iter()
            .filter(|row| row[start..end].iter().any(|cell| !cell.trim().is_empty()))
            .collect::<Vec<_>>();
        let axis = selected
            .iter()
            .map(|row| row[start].clone())
            .collect::<Row>();
        projection.add(descriptor, name, &axis, "", start + 1..end, |index| {
            let key = header[index].clone();
            let values = selected
                .iter()
                .map(|row| row[index].clone())
                .collect::<Row>();
            require(
                values.iter().all(|cell| !cell.trim().is_empty()),
                "Incomplete chitosan spectrum",
            )?;
            Ok((key.clone(), values, vec![key]))
        })?;
    }
    projection.finish()
}

fn pla(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let obs = named(&book, "PLA_OBS")?;
    let obs_bm = named(&book, "PLA_OBSBM8")?;
    require(
        obs.len() > 3 && obs_bm.len() > 3 && obs[0].len() == 5 && obs_bm[0].len() == 8,
        "Unexpected PLA worksheet layout",
    )?;
    let ordinary = obs[3..]
        .iter()
        .filter(|row| row.iter().any(|cell| !cell.is_empty() && cell != "--"))
        .cloned()
        .collect::<Rows>();
    let modified = &obs_bm[3..];
    let axis = numeric_axis(&ordinary, 0)?;
    require(
        modified.len() == ordinary.len()
            && modified
                .iter()
                .zip(&ordinary)
                .zip(&axis)
                .all(|((modified, ordinary), axis)| {
                    (0..modified.len())
                        .step_by(2)
                        .all(|index| modified[index].parse::<f64>().ok() == Some(*axis))
                        && modified[1]
                            .parse::<f64>()
                            .ok()
                            .zip(ordinary[1].parse::<f64>().ok())
                            .is_some_and(|(a, b)| a == b)
                }),
        "PLA axes or native control differ",
    )?;
    let percent = Regex::new(r"([0-9.]+)%").map_err(invalid)?;
    let mut records = Vec::new();
    for (series, sheet, values, start, step) in [
        ("OBS", &obs, ordinary.as_slice(), 1, 1),
        ("OBSBM8", &obs_bm, modified, 3, 2),
    ] {
        for index in (start..sheet[2].len()).step_by(step) {
            let id = sheet[2][index].clone();
            let (fraction, series) = if series == "OBS" && index == 1 {
                ("0".to_owned(), "PLA")
            } else {
                let quantity = percent
                    .captures(&id)
                    .ok_or_else(|| invalid("Missing published PLA fraction"))?[1]
                    .to_owned();
                number(&quantity)?;
                (quantity, series)
            };
            let signal = column(values, index);
            require(
                signal.iter().all(|value| !value.trim().is_empty()),
                "Incomplete PLA signal",
            )?;
            records.push((id.clone(), signal, vec![series.to_owned(), id, fraction]));
        }
    }
    let mut projection = Projection::new(descriptor, strings(&["series", "sample_id"]))?;
    let axis: Row = axis.iter().map(f64::to_string).collect();
    projection.add(descriptor, "ftir", &axis, "", records, Ok)?;
    projection.finish()
}

fn atr_pairs(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let mut axis = Vec::new();
    let mut absorbance = Vec::new();
    let mut transmission = Vec::new();
    for sheet in &book.sheets {
        let mut rows = decoded_sheet(sheet)?;
        rows.retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
        require(rows.len() > 3, "Missing declared ATR triplet layout")?;
        let columns = (0..rows[0].len())
            .filter(|&idx| rows.iter().any(|row| !row[idx].trim().is_empty()))
            .collect::<Vec<_>>();
        require(
            columns.len() >= 3 && columns.len() % 3 == 0,
            "Invalid native ATR triplet count",
        )?;
        let data = rows[3..]
            .iter()
            .filter(|row| row[columns[0]].parse::<f64>().is_ok())
            .cloned()
            .collect::<Rows>();
        for triplet in columns.chunks_exact(3) {
            let [coordinate, ab, tr] = [triplet[0], triplet[1], triplet[2]];
            let id = &rows[2][coordinate];
            require(
                rows[0][coordinate] == "Número de Onda"
                    && rows[0][ab] == "Absorbância"
                    && rows[0][tr] == "Transmitância"
                    && id == &rows[2][ab]
                    && id == &rows[2][tr]
                    && !id.is_empty(),
                "Misaligned original ATR triplets",
            )?;
            let coordinates = numeric_axis(&data, coordinate)?;
            if axis.is_empty() {
                axis = coordinates;
            } else {
                require(axis == coordinates, "Distinct native ATR axes")?;
            }
            let ab = column(&data, ab);
            let tr = column(&data, tr);
            require(
                ab.iter().chain(&tr).all(|value| !value.trim().is_empty()),
                "Incomplete ATR triplet",
            )?;
            absorbance.push((id.clone(), ab, vec![sheet.name.clone()]));
            transmission.push((id.clone(), tr, vec![sheet.name.clone()]));
        }
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    let axis: Row = axis.iter().map(f64::to_string).collect();
    projection.add(descriptor, "absorbance", &axis, "", absorbance, Ok)?;
    projection.add(descriptor, "transmission", &axis, "", transmission, Ok)?;
    projection.finish()
}

fn cinzas(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let load = |name| -> Result<Rows> {
        let original = named(&book, name)?;
        let mut records: Row = Vec::new();
        for row in original {
            let cell = &row[0];
            if cell.is_empty() {
                continue;
            }
            if name == "MIR"
                && cell.starts_with(';')
                && records.last().is_some_and(|last| last.len() > 32_000)
            {
                records.last_mut().unwrap().push_str(cell);
            } else {
                records.push(cell.clone());
            }
        }
        read_delimited_records(records.join("\n").as_bytes(), ';', true, None).map_err(invalid)
    };
    let assays = load("biochemical data")?;
    let (reference_header, reference_rows) = table(&assays)?;
    let target_names = target_names(descriptor)?;
    let metadata = reference_header
        .iter()
        .filter(|name| !target_names.contains(&name.as_str()))
        .cloned()
        .collect::<Row>();
    let annotations = metadata
        .iter()
        .filter(|name| name.as_str() != "ID")
        .cloned()
        .chain(target_names.iter().map(|name| (*name).to_owned()))
        .collect::<Row>();
    let mut metadata_output = metadata.clone();
    metadata_output.push("sample_id".into());
    let mut projection = Projection::new(descriptor, metadata_output)?;
    for sheet in ["nir", "MIR"] {
        let raw = load(sheet)?;
        let (header, rows) = table(&raw)?;
        require(header[0] == "ID", "Missing original Cinzas sample key")?;
        let joined = join_reference(
            &["ID"],
            &annotations,
            header,
            rows,
            reference_header,
            reference_rows,
            Cardinality::OneToOne,
        )?;
        let response = target_names
            .iter()
            .map(|name| text_values(&joined, name))
            .collect::<Vec<_>>();
        let labels = metadata
            .iter()
            .map(|name| text_values(&joined, name))
            .collect::<Vec<_>>();
        let name = sheet.to_ascii_lowercase();
        projection.add(
            descriptor,
            &name,
            &header[1..],
            "",
            rows.iter().enumerate(),
            |(index, row)| {
                let sample = &row[0];
                let mut annotation = labels
                    .iter()
                    .map(|column| column[index].clone())
                    .collect::<Row>();
                annotation.push(sample.clone());
                annotation.extend(response.iter().map(|column| column[index].clone()));
                Ok((format!("{name}-{sample}"), row[1..].to_vec(), annotation))
            },
        )?;
    }
    projection.finish()
}

fn text_frame(headers: &[String], rows: &[Row]) -> Frame {
    Frame::from_columns(
        headers
            .iter()
            .enumerate()
            .map(|(index, field)| {
                Column::text(
                    field,
                    rows.iter().map(move |row| {
                        (!row[index].trim().is_empty()).then(|| row[index].clone())
                    }),
                )
            })
            .collect(),
        "Laboratory original",
    )
}

fn optional_reference(
    keys: &[&str],
    obs_fields: &[String],
    observations: &[Row],
    ref_fields: &[String],
    references: &[Row],
    cardinality: Cardinality,
) -> Result<Frame> {
    let left = text_frame(obs_fields, observations);
    let right = text_frame(ref_fields, references);
    let keys = strings(keys);
    let (joined, _) = join_tables(
        &left,
        &right,
        &keys,
        &keys,
        cardinality,
        Coverage::Warn,
        "laboratory spectra",
        "laboratory references",
    )
    .map_err(invalid)?;
    Ok(joined)
}

// Keep an absent reference empty in the CSV, including textual categories.
fn text_values(frame: &Frame, name: &str) -> Vec<String> {
    use nirs4all_io_core::materialize::frame::Cell;
    frame
        .column(name)
        .expect("declared IO reference column")
        .values
        .iter()
        .map(|cell| match cell {
            Cell::Na => String::new(),
            _ => cell.to_str_scalar(),
        })
        .collect()
}

fn gather(frame: &Frame, names: &[&str]) -> Vec<Vec<String>> {
    names.iter().map(|name| text_values(frame, name)).collect()
}

fn gather_row(columns: &[Vec<String>], row: usize) -> Row {
    columns.iter().map(|column| column[row].clone()).collect()
}

fn wood(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let spectra = named(&book, "Spectral dataset")?;
    let (header, rows) = table(&spectra)?;
    require(
        header.get(..5)
            == Some(
                strings(&[
                    "Sequence",
                    "Species",
                    "Surface",
                    "Spectra acquisition route",
                    "Log",
                ])
                .as_slice(),
            ),
        "Invalid wood spectral fields",
    )?;
    let observation_fields = strings(&["sequence", "species", "surface", "route", "log"]);
    let observations = rows
        .iter()
        .map(|row| {
            let mut metadata = row[..5].to_vec();
            metadata[1] = metadata[1].trim().to_owned();
            metadata
        })
        .collect::<Rows>();
    let taxa = observations
        .iter()
        .map(|row| row[1].as_str())
        .collect::<HashSet<_>>();
    let property_workbook = named(&book, "Phisical properties of wood")?;
    let (property_header, property_rows) = table(&property_workbook)?;
    require(
        property_header
            == &strings(&[
                "Species",
                "Log",
                "Moisture content (%, wet basis)",
                "Basic density (g cm-3)",
            ]),
        "Invalid wood property fields",
    )?;
    let reference_fields = strings(&[
        "reference_species",
        "log",
        "moisture_wet",
        "basic_density",
        "species",
    ]);
    let mut references = Vec::new();
    for row in property_rows {
        let name = row[0].trim();
        let hits = taxa
            .iter()
            .copied()
            .filter(|candidate| {
                name == *candidate
                    || candidate.split_once(' ').is_some_and(|(genus, rest)| {
                        genus
                            .chars()
                            .next()
                            .is_some_and(|first| format!("{first}. {rest}") == name)
                    })
            })
            .collect::<Vec<_>>();
        require(hits.len() <= 1, "Ambiguous abbreviated wood species")?;
        if let Some(full) = hits.first() {
            let mut values = row.clone();
            values.push((*full).to_owned());
            references.push(values);
        }
    }
    let joined = optional_reference(
        &["species", "log"],
        &observation_fields,
        &observations,
        &reference_fields,
        &references,
        Cardinality::ManyToOne,
    )?;
    let targets = gather(&joined, &target_names(descriptor)?);
    let meta_names = ["sequence", "surface", "route", "log", "reference_species"];
    let meta = gather(&joined, &meta_names);
    let mut metadata = strings(&meta_names);
    metadata.push("sample_id".into());
    let mut projection = Projection::new(descriptor, metadata)?;
    projection.add(
        descriptor,
        "sphere",
        &header[5..],
        "",
        rows.iter().enumerate(),
        |(index, row)| {
            let observed = &observations[index];
            require(
                !observed[1].is_empty() && !observed[4].is_empty(),
                "Missing wood species or log key",
            )?;
            let mut annotations = gather_row(&meta, index);
            annotations.push(format!("{}_{}", observed[1], observed[4]));
            annotations.extend(gather_row(&targets, index));
            Ok((
                format!("wood_{}", observed[0]),
                row[5..].to_vec(),
                annotations,
            ))
        },
    )?;
    projection.finish()
}

fn charcoal(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let spectra = named(&book, "Charcoal spectra")?;
    let (header, rows) = table(&spectra)?;
    require(header.len() > 3, "Missing charcoal spectral fields")?;
    let observation_fields = strings(&["species", "short_log", "piece"]);
    let observations = rows
        .iter()
        .map(|row| {
            let mut metadata = row[..3].to_vec();
            metadata[0] = metadata[0].trim().to_owned();
            metadata
        })
        .collect::<Rows>();
    let quality = named(&book, "Charcoal quality")?;
    let quality_columns = strings(&[
        "species",
        "short_log",
        "moisture",
        "volatiles",
        "ash",
        "fixed_carbon",
        "apparent_density",
    ]);
    let (quality_header, quality_rows) = table(&quality)?;
    require(
        quality_header.len() == quality_columns.len() && quality_rows.len() == 69,
        "Invalid charcoal quality rows",
    )?;
    let quality_rows = quality_rows
        .iter()
        .map(|row| {
            let mut row = row.clone();
            row[0] = row[0].trim().to_owned();
            row
        })
        .collect::<Rows>();
    let density = named(&book, "Wood basic density")?;
    let density_columns = strings(&["species", "short_log", "wood_density"]);
    let (density_header, density_rows) = table(&density)?;
    require(
        density_header.len() == density_columns.len(),
        "Invalid charcoal wood density columns",
    )?;
    let density_rows = density_rows
        .iter()
        .map(|row| {
            let mut row = row.clone();
            row[0] = match row[0].trim() {
                "D. excelsa" => "Dinizia excelsa",
                "T. guianensis" => "Tapirira guianensis",
                "B. gaudichaudii" => "Brosimum gaudichaudii",
                "S. guianensis" => "Simaba guianensis",
                "P. suaveolens" => "Pseudopiptadenia suaveolens",
                "Caryocar sp.2" => "Caryocar sp. 2",
                "Caryocar sp.1" => "Caryocar sp. 1",
                species => species,
            }
            .to_owned();
            row
        })
        .collect::<Rows>();
    let keys = ["species", "short_log"];
    let left = optional_reference(
        &keys,
        &observation_fields,
        &observations,
        &quality_columns,
        &quality_rows,
        Cardinality::ManyToOne,
    )?;
    let keys = strings(&keys);
    let density = text_frame(&density_columns, &density_rows);
    let (joined, _) = join_tables(
        &left,
        &density,
        &keys,
        &keys,
        Cardinality::ManyToOne,
        Coverage::Warn,
        "timber charcoal observations",
        "wood density observations",
    )
    .map_err(invalid)?;
    let ash = text_values(&joined, "ash");
    let volatiles = text_values(&joined, "volatiles");
    let carbon = text_values(&joined, "fixed_carbon");
    let moisture = text_values(&joined, "moisture");
    let density = text_values(&joined, "wood_density");
    require(
        moisture.iter().all(|cell| !cell.trim().is_empty())
            && density
                .iter()
                .filter(|cell| !cell.trim().is_empty())
                .count()
                == 610,
        "Unexpected charcoal assay coverage",
    )?;
    for (a, (v, c)) in ash.iter().zip(volatiles.iter().zip(&carbon)) {
        let total = number(a)? + number(v)? + number(c)?;
        require(
            (total - 100.0).abs() <= 0.00100001,
            "Charcoal mass fractions do not sum to 100",
        )?;
    }
    let metadata = ["short_log", "piece", "fixed_carbon"];
    let meta = gather(&joined, &metadata);
    let targets = gather(&joined, &target_names(descriptor)?);
    let mut names = strings(&metadata);
    names.push("sample_id".into());
    let mut projection = Projection::new(descriptor, names)?;
    let mut logs = HashMap::new();
    projection.add(
        descriptor,
        "charcoal",
        &header[3..],
        "",
        rows.iter().enumerate(),
        |(idx, row)| {
            let observation = &observations[idx];
            require(
                observation.iter().all(|cell| !cell.trim().is_empty()),
                "Incomplete charcoal sample identity",
            )?;
            let key = format!("{}:{}", observation[0], observation[1]);
            *logs.entry(key.clone()).or_insert(0) += 1;
            let id = format!("{key}:{}", observation[2]);
            let mut annotations = gather_row(&meta, idx);
            annotations.push(key);
            annotations.extend(gather_row(&targets, idx));
            Ok((id, row[3..].to_vec(), annotations))
        },
    )?;
    require(
        logs.len() == 69 && logs.values().all(|count| *count == 10),
        "Unexpected charcoal replicates per log",
    )?;
    projection.finish()
}

fn poplar(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = workbook(file)?;
    let facts = named(&book, "Soil samples")?;
    let (fact_header, fact_rows) = table(&facts)?;
    let spectra = named(&book, "Vis-NIR")?;
    let (spectrum_header, spectra) = table(&spectra)?;
    require(
        spectrum_header[0] == "COD_ELE" && fact_rows.len() == 137 && spectra.len() == 300,
        "Unexpected poplar library edition",
    )?;
    let source_fields = [
        "COD_ELE",
        "LAYER",
        "MAX_DEPTH",
        "WT_TEMP",
        "WT_PERM",
        "DATA",
        "IRRIG",
        "longitude",
        "latitude",
    ];
    let positions = fields(fact_header, &source_fields)?;
    let layer_measurements = ["CLAY", "SILT_F", "SILT_C", "SAND_F", "SAND_C"];
    let top_measurements = [
        "CaCO3", "N_NH4", "N_NO3", "P_P2O5", "MAT_ORG", "C_SOIL", "pH",
    ];
    let top_positions = fields(fact_header, &top_measurements)?;
    let mut horizons = Vec::new();
    let mut sites = HashSet::new();
    for row in fact_rows {
        let site = &row[positions[0]];
        require(
            !site.trim().is_empty() && sites.insert(site),
            "Invalid poplar site identity",
        )?;
        let n_layers = number(&row[positions[1]])?;
        require(
            n_layers.fract() == 0.0 && n_layers > 0.0 && n_layers <= fact_header.len() as f64,
            "Invalid declared number of poplar soil horizons",
        )?;
        for horizon in 1..=n_layers as usize {
            let code = format!("{}-{horizon}", site.replace('_', "-"));
            let depth = fields(fact_header, &[&format!("DEPTH_{horizon}")])?[0];
            let mut reference = vec![code, site.clone(), horizon.to_string(), row[depth].clone()];
            reference.extend(positions[1..6].iter().map(|&index| row[index].clone()));
            reference.push(row[positions[6]].to_uppercase());
            reference.extend(positions[7..].iter().map(|&index| row[index].clone()));
            for property in layer_measurements {
                let idx = fields(fact_header, &[&format!("{property}_{horizon}")])?[0];
                reference.push(row[idx].clone());
            }
            reference.extend(top_positions.iter().map(|&index| {
                if horizon == 1 {
                    row[index].clone()
                } else {
                    String::new()
                }
            }));
            horizons.push(reference);
        }
    }
    require(
        horizons.len() == 355,
        "Unexpected number of poplar soil horizons",
    )?;
    let meta = [
        "site",
        "horizon",
        "depth_cm",
        "LAYER",
        "MAX_DEPTH",
        "WT_TEMP",
        "WT_PERM",
        "sampling_date",
        "irrigation",
        "longitude",
        "latitude",
    ];
    let headers: Row = std::iter::once("COD_ELE")
        .chain(meta)
        .chain(layer_measurements)
        .chain(top_measurements)
        .map(str::to_owned)
        .collect();
    let observations: Rows = spectra.iter().map(|row| vec![row[0].clone()]).collect();
    let joined = optional_reference(
        &["COD_ELE"],
        &strings(&["COD_ELE"]),
        &observations,
        &headers,
        &horizons,
        Cardinality::OneToOne,
    )?;
    require(
        text_values(&joined, "site")
            .iter()
            .filter(|site| !site.is_empty())
            .count()
            == 291,
        "Unexpected poplar spectrum/horizon key coverage",
    )?;
    let labels = gather(&joined, &meta);
    let targets = gather(&joined, &target_names(descriptor)?);
    let mut projection = Projection::new(descriptor, strings(&meta))?;
    projection.add(
        descriptor,
        "soil_library",
        &spectrum_header[1..],
        "",
        spectra.iter().enumerate(),
        |(index, row)| {
            let mut annotations = gather_row(&labels, index);
            annotations.extend(gather_row(&targets, index));
            Ok((row[0].clone(), row[1..].to_vec(), annotations))
        },
    )?;
    projection.finish()
}

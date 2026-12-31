// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source projections for wave 5 tabular deposits.

use std::collections::{HashMap, HashSet};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

#[derive(Clone, Copy)]
enum Recipe {
    Austrian,
    Burial,
    Lignin,
    Vine,
    Sugarcane,
    Algae,
    Glucose,
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "austrian_soils" => Self::Austrian,
            "hair_burial" => Self::Burial,
            "lignin_char" => Self::Lignin,
            "vine_irrigation" => Self::Vine,
            "sugarcane_instruments" => Self::Sugarcane,
            "algal_filters" => Self::Algae,
            "glucose_sequences" => Self::Glucose,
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
    match Recipe::for_id(id).ok_or_else(|| Error::UnknownDataset(id.into()))? {
        recipe @ (Recipe::Austrian | Recipe::Vine) => workbook(recipe, files, descriptor),
        Recipe::Burial => burial(files, descriptor),
        Recipe::Lignin => lignin(files, descriptor),
        Recipe::Sugarcane => sugarcane(files, descriptor),
        Recipe::Algae => algae(files, descriptor),
        Recipe::Glucose => glucose(files, descriptor),
    }
}

fn targets(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared variables"))?
        .iter()
        .filter(|variable| variable["role"] == "target")
        .map(|variable| {
            variable["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing target name"))
        })
        .collect()
}

fn delimited(bytes: &[u8], delimiter: char, header: bool) -> Result<Rows> {
    let rows = read_delimited_records(bytes, delimiter, header, None).map_err(invalid)?;
    let width = rows.first().map_or(0, Vec::len);
    require(
        width > 0 && rows.iter().all(|row| row.len() == width),
        "Invalid original delimited table",
    )?;
    Ok(rows)
}

fn workbook(recipe: Recipe, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one native workbook"));
    };
    let austrian = matches!(recipe, Recipe::Austrian);
    let border = if austrian { 25 } else { 4 };
    let (source, extra) = if austrian {
        ("nir", "record_type")
    } else {
        ("leaf", "sheet_row")
    };
    let mut rows = sheet(file, austrian.then_some("Dataset"), None)?;
    rows.retain(|row| row.iter().any(|cell| !cell.is_empty()));
    let (header, rows) = table(&rows)?;
    require(header.len() > border, "Missing declared spectral channels")?;
    let experiment = if austrian {
        require(
            header[0] == "Sample_number" && header[24] == "Clay_in_suspension",
            "Unexpected soil worksheet layout",
        )?;
        Some(fields(&header[..border], &["Experiment_number"])?[0])
    } else {
        None
    };
    let target_names = targets(descriptor)?;
    let target_indices = fields(&header[..border], &target_names)?;
    let metadata_fields = header[..border]
        .iter()
        .enumerate()
        .filter(|(index, _)| !target_indices.contains(index))
        .collect::<Vec<_>>();
    let mut metadata: Row = metadata_fields
        .iter()
        .map(|(_, label)| (*label).clone())
        .collect();
    metadata.extend(strings(&[extra, "sample_id"]));
    let mut projection = Projection::new(descriptor, metadata)?;
    projection.add(
        descriptor,
        source,
        &header[border..],
        "",
        rows.iter().enumerate(),
        |(index, row)| {
            let id = if austrian {
                row[0].clone()
            } else {
                (index + 2).to_string()
            };
            let mut annotations: Row = metadata_fields
                .iter()
                .map(|(index, _)| row[*index].clone())
                .collect();
            let extra_value = if let Some(experiment) = experiment {
                if row[experiment].trim().is_empty() {
                    require(
                        row[11..border].iter().all(|cell| cell.trim().is_empty()),
                        "Unexpected soil standard reference",
                    )?;
                    "standard".into()
                } else {
                    "soil".into()
                }
            } else {
                id.clone()
            };
            annotations.extend([extra_value, id.clone()]);
            annotations.extend(target_indices.iter().map(|&idx| row[idx].replace(',', ".")));
            let signal = row[border..]
                .iter()
                .map(|value| value.replace(',', "."))
                .collect();
            Ok((id, signal, annotations))
        },
    )?;
    projection.finish()
}

fn burial(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "All_Spectra_Raw.csv")?;
    let rows = delimited(&source.bytes, ',', true)?;
    let (header, rows) = table(&rows)?;
    require(
        header.len() > 4 && header[0] == "Label",
        "Missing original burial keys or spectrum",
    )?;
    let by_name: HashMap<_, _> = rows.iter().map(|row| (row[0].as_str(), row)).collect();
    require(
        by_name.len() == rows.len(),
        "Duplicate original burial spectrum key",
    )?;
    let names = targets(descriptor)?;
    let target_indices = fields(&header[..4], &names)?;
    let group = fields(&header[..4], &["Color", "Soil"])?;
    for (name, row) in &by_name {
        if let Some(original) = name.strip_suffix(" - Copy") {
            let other = by_name
                .get(original)
                .ok_or_else(|| invalid("Missing primary burial spectrum"))?;
            require(
                row[1..].iter().zip(&other[1..]).all(|(left, right)| {
                    left == right
                        || left
                            .parse::<f64>()
                            .ok()
                            .zip(right.parse::<f64>().ok())
                            .is_some_and(|(l, r)| l == r)
                }),
                "Conflicting duplicate burial spectrum",
            )?;
        }
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    projection.add(
        descriptor,
        "burial",
        &header[4..],
        "",
        rows.iter().filter(|row| !row[0].ends_with(" - Copy")),
        |row| {
            require(
                group.iter().all(|&index| !row[index].trim().is_empty()),
                "Missing burial sample group",
            )?;
            let mut metadata = vec![format!("{}_{}", row[group[0]], row[group[1]])];
            metadata.extend(target_indices.iter().map(|&idx| row[idx].clone()));
            Ok((row[0].clone(), row[4..].to_vec(), metadata))
        },
    )?;
    projection.finish()
}

fn lignin(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "Shared data.zip")?;
    let mut zip = archive(&source.bytes)?;
    let trace_pattern = Regex::new(r"^FTIR/Char[0-9]+\.CSV$").map_err(invalid)?;
    let traces = members(&mut zip, |name| trace_pattern.is_match(name))?;
    let mut axis = Vec::new();
    let mut blocks = Vec::new();
    for (name, index) in traces {
        let data = delimited(&member(&mut zip, index)?, ',', false)?;
        require(
            data.iter().all(|row| row.len() == 2),
            "Invalid FTIR trace columns",
        )?;
        let coordinates = data
            .iter()
            .map(|row| number(&row[0]))
            .collect::<Result<Vec<_>>>()?;
        if axis.is_empty() {
            axis = coordinates;
        } else {
            require(axis == coordinates, "FTIR grid mismatch")?;
        }
        let sample = stem(&name)?.to_owned();
        let temp = sample[4..].to_owned();
        let values = data.into_iter().map(|mut row| row.remove(1)).collect();
        blocks.push((name, values, vec![sample, temp]));
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    let axis = axis.iter().map(f64::to_string).collect::<Row>();
    projection.add(descriptor, "ftir", &axis, "", blocks, Ok)?;
    projection.finish()
}

fn sugarcane(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "References.csv")?;
    let data = delimited(&source.bytes, ';', true)?;
    let (reference_header, reference_rows) = table(&data)?;
    require(
        reference_header == &strings(&["Sample", "TS", "CP", "ADF", "IVOMD"]),
        "Invalid sugarcane reference schema",
    )?;
    let target_names = strings(&targets(descriptor)?);
    let mut projection = Projection::new(
        descriptor,
        strings(&["Sample", "sample_id", "instrument_view"]),
    )?;
    for (name, filename) in [
        ("labspec", "Labspec.CSV"),
        ("nirscan", "Nirscan_nano.CSV"),
        ("scio", "Scio.CSV"),
        ("tellspec", "Tellspec.CSV"),
        ("micro1700_r3", "R3_1700.CSV"),
        ("micro1700_r2", "R2_1700.CSV"),
        ("micro1700_r1", "R1_1700.CSV"),
        ("micro2200", "2200.CSV"),
        ("nirone", "Nirone22.CSV"),
        ("f750", "F750.CSV"),
    ] {
        // Instruments use padded keys and a trailing blank record.
        let mut data = read_delimited_records(&file(files, filename)?.bytes, ';', true, None)
            .map_err(invalid)?;
        if data
            .last()
            .is_some_and(|row| row.len() == 1 && row[0].trim().is_empty())
        {
            data.pop();
        }
        for cell in data.iter_mut().flatten() {
            if cell.trim() != cell {
                *cell = cell.trim().to_owned();
            }
        }
        let (header, rows) = table(&data)?;
        require(
            header[0] == "Sample",
            "Missing original sugarcane sample key",
        )?;
        let joined = join_reference(
            &["Sample"],
            &target_names,
            header,
            rows,
            reference_header,
            reference_rows,
            Cardinality::OneToOne,
        )?;
        let targets = target_names
            .iter()
            .map(|name| joined.str_column(name))
            .collect::<Vec<_>>();
        projection.add(
            descriptor,
            name,
            &header[1..],
            "",
            rows.iter().enumerate(),
            |(idx, row)| {
                let key = &row[0];
                let mut metadata = strings(&[key, key, name]);
                metadata.extend(targets.iter().map(|column| {
                    let v = column[idx].trim();
                    if v == "NA" {
                        String::new()
                    } else {
                        v.to_owned()
                    }
                }));
                Ok((format!("{name}-{key}"), row[1..].to_vec(), metadata))
            },
        )?;
    }
    projection.finish()
}

fn algae(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let pattern = Regex::new(r"^([0-9]+)-([0-9]+)nm$").map_err(invalid)?;
    let mut intervals = Vec::new();
    let mut spectra = Vec::new();
    for (genus, partition, label) in [
        ("Chlorella", "test", "Test"),
        ("Chlorella", "training", "Training"),
        ("Monoraphidium", "training", "Training"),
        ("Monoraphidium", "test", "Test"),
    ] {
        let source = file(files, &format!("{genus} Cells per mL - {label} Data.csv"))?;
        let header_start = source
            .bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("Missing original algae preamble"))?
            + 1;
        let mut data = delimited(&source.bytes[header_start..], ',', true)?;
        let header = data.remove(0);
        require(
            header.last().is_some_and(|field| field == "Cell Count"),
            "Missing algae reference observations",
        )?;
        let bands = header[..header.len() - 1]
            .iter()
            .map(|name| {
                let capture = pattern
                    .captures(name)
                    .ok_or_else(|| invalid("Invalid native filter interval"))?;
                let (_, [start, end]) = capture.extract();
                let start = number(start)?;
                let end = number(end)?;
                require(start <= end, "Invalid native filter endpoints")?;
                Ok((start, end))
            })
            .collect::<Result<Vec<_>>>()?;
        if intervals.is_empty() {
            intervals = bands;
        } else {
            require(
                intervals == bands,
                "Different intervals across algae releases",
            )?;
        }
        for (index, mut row) in data.into_iter().enumerate() {
            let count = row.pop().unwrap();
            number(&count)?;
            spectra.push((
                format!("{genus}_{partition}_{}", index + 1),
                row,
                strings(&[genus, partition, &count]),
            ));
        }
    }
    let axis = intervals
        .iter()
        .map(|(start, end)| ((start + end) / 2.0).to_string())
        .collect::<Row>();
    let mut projection = Projection::new(descriptor, strings(&["genus", "source_partition"]))?;
    projection.add(descriptor, "filters", &axis, "", spectra, Ok)?;
    projection.finish()
}

fn glucose(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["series", "sample_id"]))?;
    for (name, labels, levels) in [
        ("Tenlabels", "glucose_10", 10),
        ("Fourteenlabels", "glucose_14", 14),
    ] {
        let source = file(files, &format!("{name}_RamanData.csv"))?;
        let reference = file(files, &format!("{name}_labels.csv"))?;
        let spectra = delimited(&source.bytes, ',', false)?;
        let labels_rows = delimited(&reference.bytes, ',', true)?;
        let (header, rows) = table(&labels_rows)?;
        let positions = fields(header, &["has_DM2", "Label name"])?;
        require(
            spectra.len() == rows.len() && rows.len() == 5 * levels,
            "Incomplete glucose label series",
        )?;
        let mut codes = HashSet::new();
        for (idx, row) in rows.iter().enumerate() {
            require(
                row[positions[0]].parse::<usize>().ok() == Some(idx / 5)
                    && row[positions[1]] == rows[idx / 5 * 5][positions[1]]
                    && !row[positions[1]].trim().is_empty(),
                "Original glucose row and label sequence differ",
            )?;
            if idx % 5 == 0 {
                require(
                    codes.insert(&row[positions[1]]),
                    "Duplicate native glucose level label",
                )?;
            }
        }
        let axis = (1..=spectra[0].len())
            .map(|band| band.to_string())
            .collect::<Row>();
        projection.add(
            descriptor,
            labels,
            &axis,
            "",
            spectra.into_iter().zip(rows).enumerate(),
            |(idx, (spectrum, row))| {
                let group = format!("{labels}_{}", row[positions[0]]);
                let metadata = strings(&[labels, &group, &row[positions[1]]]);
                Ok((format!("{labels}_{}", idx + 1), spectrum, metadata))
            },
        )?;
    }
    projection.finish()
}

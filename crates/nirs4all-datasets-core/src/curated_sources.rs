// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Offline projection of pinned Nirpy, TimeSeries, OHPL and MATLAB author files.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use nirs4all_formats::{
    read_arrays, read_mat5_struct_fields, read_timeseries, ArrayFile, ArrayValues, Mat5Field,
    Mat5StructFields,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::{json, Value};

use crate::browser::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{fields, file, invalid, number, require, strings, table, Projection};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

pub(crate) const PROFILE: &str = "nirs4all.datasets.local-curated-origin-plan.v1";
const ABS: &str = "nirpy_abs_plastic_frc_nir";
const HONEY: &str = "nirpy_honey_adulteration_nir_aquagram";
const AVOCADO: &str = "nirpy_avocado_whittaker_nir";
const FOAM: &str = "nirpy_black_foam_entropy_nir";
const PLUM: &str = "nirpy_plums_outlier_pca_nir";

fn declarations() -> &'static Value {
    static DECLARATIONS: OnceLock<Value> = OnceLock::new();
    DECLARATIONS.get_or_init(|| {
        serde_json::from_str(include_str!("curated_sources.json"))
            .expect("pinned original-file recipes")
    })
}

pub(crate) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let entry = declarations().get(id)?;
    let Some(descriptor) = local_descriptor(id) else {
        return Some(Err(Error::UnknownDataset(id.into())));
    };
    let Some(catalog) = descriptor["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|block| block["source_id"] == source)
    else {
        return Some(Err(invalid(format!(
            "{id}: unknown original source {source:?}"
        ))));
    };
    let mut block = catalog.clone();
    if let Some(min) = entry.get("axis_index_start") {
        block["axis_unit"] = json!("index");
        block["axis_min"] = min.clone();
        block["axis_max"] =
            json!(min.as_u64().unwrap() + block["n_variables"].as_u64().unwrap() - 1);
        block["axis_resolution"] = json!(1);
    }
    if let Some(axis) = entry["axes"][source].as_object() {
        for (key, value) in axis {
            block[key] = value.clone();
        }
    }
    let alignment = if matches!(
        id,
        MARZIPAN | KERNEL | "ohpl_beer_nir" | "ohpl_soil_nir" | "ohpl_wheat_nir"
    ) {
        "published_order_only"
    } else {
        "source_index"
    };
    Some(Ok(
        json!({"schema":PROFILE,"dataset_id":id,"source_id":source,"source":block,"access":"local_only",
        "resources":entry["resources"],"provenance":{"profile":PROFILE,"acquisition":"local","representation":"author-files",
        "catalog_source":catalog,"source_target_alignment":alignment,"source_axis_evidence":entry["axis_evidence"],"dataset_version":descriptor["versions"]["content"],"canonical_identity_claimed":false,
        "owner_version":env!("CARGO_PKG_VERSION")}}),
    ))
}

pub(crate) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let expected = plan["resources"]
        .as_array()
        .ok_or_else(|| invalid("Missing original resource declarations"))?;
    require(
        files.len() == expected.len(),
        "Supply the complete original-file inventory",
    )?;
    for original in expected {
        let name = original["name"]
            .as_str()
            .ok_or_else(|| invalid("Missing original filename"))?;
        let file = file(files, name)?;
        let digest = original["sha256"]
            .as_str()
            .ok_or_else(|| invalid("Missing original checksum pin"))?;
        require(
            original["size"].as_u64() == Some(file.bytes.len() as u64),
            "Unexpected original size",
        )?;
        let actual = sha256_hex_bytes(&file.bytes);
        if actual != digest {
            return Err(Error::ChecksumMismatch {
                name: name.into(),
                expected: digest.into(),
                actual,
            });
        }
    }
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let data = &file(files, expected[0]["name"].as_str().unwrap())?;
    let recipe = &declarations()[id];
    let tables = if let Some(problem) = recipe["problem"].as_str() {
        timeseries(id, problem, data, descriptor)?
    } else {
        match id {
            ABS => transposed_abs(id, data, descriptor),
            AVOCADO | FOAM => scans(id, data, descriptor),
            HONEY => honey(id, data, descriptor),
            MARZIPAN => marzipan(data, descriptor),
            KERNEL => kernels(data, descriptor),
            TABLET => tablets(data, descriptor),
            BREAD => bread(data, descriptor),
            SOIL => soil(data, descriptor),
            GRANULE_AMBIENT | GRANULE_CONTROLLED => granules(id, data, descriptor),
            "ohpl_beer_nir" | "ohpl_soil_nir" | "ohpl_wheat_nir" => {
                ohpl(id, data, descriptor, &plan["source"])
            }
            _ => nirpy_table(id, data, descriptor),
        }?
    };
    let mut proof = plan["provenance"].clone();
    proof["downloads"] = plan["resources"].clone();
    let mut contract = json!({"source":plan["source"],"identity":{"sample_status":if descriptor["ids"]["sample_id_available"]==true {"available"} else {"unavailable"},
        "identity":"column","columns":["sample_id"],"preserve_sample_tokens":true,"target_review":[proof["source_target_alignment"]]}});
    if matches!(id, GRANULE_AMBIENT | GRANULE_CONTROLLED) {
        contract["identity"]["identity"] = json!("granule_vial");
        proof["source_target_alignment"] = json!("Published position-paired MATLAB arrays, verified against the DSO concentration design column");
    }
    crate::standard::project_with_contract(id, source, &tables, proof, descriptor, &contract)
}

fn delimited(bytes: &[u8], delimiter: char, header: bool) -> Result<Rows> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn source_name(descriptor: &Value) -> Result<&str> {
    descriptor["sources"][0]["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared source name"))
}

fn targets(descriptor: &Value) -> Vec<&str> {
    descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["role"] == "target")
        .filter_map(|v| v["name"].as_str())
        .collect()
}

fn nirpy_table(id: &str, original: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = delimited(&original.bytes, ',', true)?;
    let (header, data) = table(&rows)?;
    let target_names = targets(descriptor);
    let target_columns = fields(header, &target_names)?;
    let has_id = header.first().is_some_and(String::is_empty);
    let first_band = target_columns.len() + usize::from(has_id);
    require(
        target_columns.iter().all(|&column| column < first_band),
        "Unexpected Nirpy target column position",
    )?;
    let band_names = &header[first_band..];
    let axis: Row = if id == PLUM {
        require(
            band_names.iter().map(String::as_str).eq((0..600)
                .map(|k| k.to_string())
                .collect::<Row>()
                .iter()
                .map(String::as_str)),
            "Unexpected original plum bands",
        )?;
        (1100..2300)
            .step_by(2)
            .map(|value| value.to_string())
            .collect()
    } else {
        band_names
            .iter()
            .map(|name| name.strip_prefix("wl").unwrap_or(name).to_owned())
            .collect()
    };
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "source_file", "source_row_id"]),
    )?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        data.iter().enumerate(),
        |(index, row)| {
            let position = index + 1;
            let native_id = if has_id {
                row[0].clone()
            } else {
                String::new()
            };
            let sample = if id == PLUM {
                format!("plum_scan_{position:05}")
            } else if has_id {
                native_id.clone()
            } else {
                format!("sample_{position:05}")
            };
            let mut labels = vec![sample, original.name.clone(), native_id];
            labels.extend(target_columns.iter().map(|&column| row[column].clone()));
            Ok((
                format!("{id}_{position:05}"),
                row[first_band..].to_vec(),
                labels,
            ))
        },
    )?;
    out.finish()
}

fn transposed_abs(
    id: &str,
    original: &BrowserFile,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let rows = delimited(&original.bytes, ',', true)?;
    let (header, data) = table(&rows)?;
    require(
        header
            .get(1)
            .is_some_and(|label| label == "Wavelength (nm)"),
        "Unexpected ABS wavelength column",
    )?;
    let axis: Row = data.iter().map(|row| row[1].clone()).collect();
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "source_column_id",
            "sample_material",
            "source_file",
        ]),
    )?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        2..header.len(),
        |column| {
            let position = column - 1;
            Ok((
                format!("{id}_{position:05}"),
                data.iter().map(|row| row[column].clone()).collect(),
                vec![
                    format!("abs_plastic_scan_{position:05}"),
                    header[column].clone(),
                    "ABS_plastic".into(),
                    original.name.clone(),
                ],
            ))
        },
    )?;
    out.finish()
}

fn honey(id: &str, original: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::positional(
        descriptor,
        strings(&[
            "sample_id",
            "source_sample_id",
            "source_file",
            "adulteration_percent_operator",
            "source_percent_value",
            "source_percent_substance",
            "source_group_code",
            "replicate_label",
            "secondary_axis_unit",
            "secondary_axis_min",
            "secondary_axis_max",
        ]),
        &[
            "sample_class",
            "adulterant_code",
            "adulteration_percent_value",
        ],
    )?;
    let rows = delimited(&original.bytes, ';', true)?;
    let (header, data) = table(&rows)?;
    require(
        header[0] == "Sample ID/Wavenumber (nm)" && data[0][0] == "Sample ID/Wavelengh (c-1)",
        "Unexpected honey dual-axis labels",
    )?;
    let concentrations = Regex::new(r"(>=|<=|>|<)?\s*(\d+(?:\.\d+)?)\s*%").map_err(invalid)?;
    let codes = Regex::new(r"\b(GLU|RS|JMAF|HONEY)\b").map_err(invalid)?;
    let groups = Regex::new(r"\(([GM])\)\s*([a-z])?\s*$").map_err(invalid)?;
    let secondary = data[0][1..]
        .iter()
        .map(|v| number(v))
        .collect::<Result<Vec<_>>>()?;
    let lo = secondary
        .iter()
        .copied()
        .reduce(f64::min)
        .unwrap_or_default()
        .to_string();
    let hi = secondary
        .iter()
        .copied()
        .reduce(f64::max)
        .unwrap_or_default()
        .to_string();
    out.add(
        descriptor,
        source_name(descriptor)?,
        &header[1..],
        "",
        data[1..].iter().enumerate(),
        |(index, row)| {
            let native_id = &row[0];
            let substance = codes
                .captures(native_id)
                .ok_or_else(|| invalid("Unknown honey source substance"))?;
            let substance = &substance[1];
            let amount = concentrations.captures(native_id);
            let value = amount
                .as_ref()
                .and_then(|capture| capture.get(2))
                .map(|value| number(value.as_str()))
                .transpose()?;
            let operator = amount
                .as_ref()
                .and_then(|capture| capture.get(1))
                .map_or_else(
                    || if value.is_some() { "=" } else { "" },
                    |item| item.as_str(),
                );
            let (class, adulterant, percent) = match (substance, value) {
                ("HONEY", Some(100.0)) => ("pure_honey", "", "0.0".into()),
                ("HONEY", _) => return Err(invalid("Unexpected honey-only source composition")),
                (_, Some(100.0)) => ("pure_adulterant", substance, "100.0".into()),
                (_, Some(value)) => ("adulterated_honey", substance, format!("{value:?}")),
                (_, None) => (
                    "adulterated_honey_unknown_percent",
                    substance,
                    String::new(),
                ),
            };
            let group = groups
                .captures(native_id)
                .ok_or_else(|| invalid("Missing honey source group"))?;
            let position = index + 1;
            let labels = vec![
                format!("honey_sample_{position:05}"),
                native_id.clone(),
                original.name.clone(),
                operator.into(),
                value.map(|amount| amount.to_string()).unwrap_or_default(),
                substance.into(),
                group[1].into(),
                group.get(2).map_or("", |value| value.as_str()).into(),
                "nm".into(),
                lo.clone(),
                hi.clone(),
                class.into(),
                adulterant.into(),
                percent,
            ];
            Ok((format!("{id}_{position:05}"), row[1..].to_vec(), labels))
        },
    )?;
    out.finish()
}

fn scans(id: &str, original: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    const HEADERS: &[(&str, &str)] = &[
        ("Host Date-Time:", "host_date_time"),
        ("System Temp (C):", "system_temp_c"),
        ("Detector Temp (C):", "detector_temp_c"),
        ("Humidity (%):", "humidity_percent"),
        ("Lamp PD:", "lamp_pd"),
        ("Serial Number:", "serial_number"),
        ("Scan Config Name:", "scan_config_name"),
        ("Scan Config Type:", "scan_config_type"),
        ("Start wavelength (nm):", "start_wavelength_nm"),
        ("End wavelength (nm):", "end_wavelength_nm"),
        ("Exposure (ms):", "exposure_ms"),
        ("Digital Resolution:", "digital_resolution"),
        ("PGA Gain:", "pga_gain"),
        (
            "Total Measurement Time in sec:",
            "total_measurement_time_sec",
        ),
    ];
    let mut meta = strings(&[
        "sample_id",
        "sample_material",
        "source_archive",
        "source_member_file",
        "source_scan_number",
        "source_scan_date",
        "source_scan_time",
        "absorbance_nonfinite_values_missing",
    ]);
    meta.extend(HEADERS.iter().map(|(_, label)| (*label).into()));
    let mut out = Projection::new(descriptor, meta)?;
    let mut zip = archive(&original.bytes)?;
    let inputs = members(&mut zip, |name| {
        name.ends_with(".csv") && !name.starts_with("__MACOSX/")
    })?;
    let material = if id == AVOCADO {
        "Hass_avocado"
    } else {
        "black_foam"
    };
    let mut axis = Vec::new();
    let mut blocks = [Vec::new(), Vec::new(), Vec::new()];
    for (index, (name, entry)) in inputs.into_iter().enumerate() {
        let origin = member(&mut zip, entry)?;
        let rows = delimited(&origin, ',', false)?;
        let header = rows
            .iter()
            .position(|row| {
                row == &[
                    "Wavelength (nm)",
                    "Absorbance (AU)",
                    "Reference Signal (unitless)",
                    "Sample Signal (unitless)",
                ]
            })
            .ok_or_else(|| invalid("Missing Nirpy scan column declaration"))?;
        let before: BTreeMap<_, _> = rows[..header]
            .iter()
            .filter(|row| row.len() >= 2)
            .map(|row| (row[0].as_str(), row[1].trim()))
            .collect();
        let data = &rows[header + 1..];
        require(
            data.len() == 228 && data.iter().all(|row| row.len() == 4),
            "Unexpected original Nirpy scan dimensions",
        )?;
        let grid: Row = data.iter().map(|row| row[0].clone()).collect();
        if axis.is_empty() {
            axis = grid;
        } else {
            require(axis == grid, "Restored Nirpy scan axes differ")?;
        }
        let stem = stem(&name)?;
        let mut tokens = stem.rsplitn(4, '_');
        let time = tokens
            .next()
            .ok_or_else(|| invalid("Missing original scan time"))?;
        let date = tokens
            .next()
            .ok_or_else(|| invalid("Missing original scan date"))?;
        let scan = tokens
            .next()
            .ok_or_else(|| invalid("Missing original scan number"))?;
        require(
            [time, date, scan]
                .iter()
                .all(|token| !token.is_empty() && token.bytes().all(|c| c.is_ascii_digit())),
            "Unexpected original scan identifiers",
        )?;
        let missing = data
            .iter()
            .filter(|row| !row[1].parse::<f64>().is_ok_and(f64::is_finite))
            .count();
        let mut labels = vec![
            format!("{material}_{:05}", index + 1),
            material.into(),
            original.name.clone(),
            name.clone(),
            scan.into(),
            date.into(),
            time.into(),
            missing.to_string(),
        ];
        for (key, _) in HEADERS {
            labels.push(before.get(key).copied().unwrap_or_default().into());
        }
        let reading = format!("{id}_{:05}", index + 1);
        for (view, column) in [1, 3, 2].into_iter().enumerate() {
            let values = data
                .iter()
                .map(|row| {
                    let value = row[column].trim();
                    if column == 1
                        && (value.is_empty()
                            || value.parse::<f64>().is_ok_and(|value| !value.is_finite()))
                    {
                        String::new()
                    } else {
                        value.into()
                    }
                })
                .collect();
            blocks[view].push((reading.clone(), values, labels.clone()));
        }
    }
    for (observations, source) in
        blocks
            .into_iter()
            .zip(["X_absorbance", "X_sample_signal", "X_reference_signal"])
    {
        let name = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|block| block["source_id"] == source)
            .and_then(|block| block["name"].as_str())
            .ok_or_else(|| invalid("Missing Nirpy scan source declaration"))?;
        out.add(descriptor, name, &axis, "", observations, Ok)?;
    }
    out.finish()
}

fn timeseries(
    id: &str,
    problem: &str,
    original: &BrowserFile,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&original.bytes)?;
    let width = descriptor["sources"][0]["n_variables"]
        .as_u64()
        .ok_or_else(|| invalid("Missing original series width"))? as usize;
    let axis: Row = (1..=width).map(|index| index.to_string()).collect();
    let mut class_order = None;
    let mut observations = Vec::new();
    for (native_split, split) in [("TRAIN", "train"), ("TEST", "test")] {
        let name = format!("{problem}_{native_split}.ts");
        let entries = members(&mut zip, |entry| {
            entry.rsplit('/').next() == Some(name.as_str())
        })?;
        require(
            entries.len() == 1,
            "Missing or ambiguous TimeSeries partition",
        )?;
        let bytes = member(&mut zip, *entries.values().next().unwrap())?;
        let decoded = read_timeseries(&bytes).map_err(invalid)?;
        require(
            decoded.problem_name.eq_ignore_ascii_case(problem) && decoded.series_length == width,
            "TimeSeries problem or width disagrees with catalog",
        )?;
        let class_codes = class_order.get_or_insert_with(|| decoded.classes.clone());
        require(
            class_codes.as_slice() == decoded.classes.as_slice(),
            "TimeSeries TRAIN and TEST class orders differ",
        )?;
        for (index, observation) in decoded.observations.into_iter().enumerate() {
            let raw_class = observation.class.as_str();
            let label = class_codes
                .iter()
                .position(|class| class == raw_class)
                .ok_or_else(|| invalid("Unknown TimeSeries class"))?;
            let values = observation
                .values
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect();
            let sample = format!("{problem}_{split}_{:04}", index + 1);
            let reference = if problem == "EthanolLevel" {
                ["35", "38", "40", "45"]
                    .get(label)
                    .copied()
                    .unwrap_or(raw_class)
            } else if problem == "Rock" {
                ["mafic", "quartzite", "marble", "schist"]
                    .get(label)
                    .copied()
                    .unwrap_or(raw_class)
            } else {
                raw_class
            };
            let position = observations.len() + 1;
            let labels = vec![
                sample.clone(),
                sample,
                "1".into(),
                problem.into(),
                split.into(),
                split.into(),
                raw_class.into(),
                reference.into(),
                label.to_string(),
                "1".into(),
                width.to_string(),
                original.name.clone(),
                label.to_string(),
            ];
            observations.push((format!("{id}__{position:06}"), values, labels));
        }
    }
    let mut output = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "ID_sample",
            "SpectralRep",
            "dataset",
            "split",
            "split_original",
            "raw_label",
            "reference_value",
            "class_index",
            "dimensions",
            "feature_count_per_dimension",
            "source_zip",
        ]),
    )?;
    output.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        observations,
        Ok,
    )?;
    output.finish()
}

const MARZIPAN: &str = "ucph_marzipan_multi_instrument_spectroscopy";
const KERNEL: &str = "ucph_wheat_kernel_nit";
const TABLET: &str = "ucph_tablet_nir";

fn archived(zip_bytes: &[u8], name: &str) -> Result<Vec<u8>> {
    let mut zip = archive(zip_bytes)?;
    let names = members(&mut zip, |entry| entry == name)?;
    let index = names
        .get(name)
        .ok_or_else(|| invalid(format!("Missing {name}")))?;
    member(&mut zip, *index)
}

fn mat_file(zip_bytes: &[u8], name: &str) -> Result<ArrayFile> {
    read_arrays(Path::new(name), &archived(zip_bytes, name)?, u64::MAX).map_err(invalid)
}

fn mat_values<'a>(doc: &'a ArrayFile, name: &str) -> Result<(&'a [usize], &'a ArrayValues)> {
    let mut arrays = doc.arrays.iter().filter(|array| array.name == name);
    let array = arrays
        .next()
        .ok_or_else(|| invalid(format!("Missing MATLAB array {name}")))?;
    require(
        arrays.next().is_none(),
        &format!("Repeated MATLAB array {name}"),
    )?;
    Ok((&array.shape, array.values.as_ref().map_err(invalid)?))
}

fn mat_numbers<'a>(doc: &'a ArrayFile, name: &str, shape: &[usize]) -> Result<&'a [f64]> {
    let (dimensions, values) = mat_values(doc, name)?;
    let ArrayValues::Numbers(values) = values else {
        return Err(invalid(format!("Expected numeric MATLAB array {name}")));
    };
    require(
        dimensions == shape && values.values.len() == shape.iter().product::<usize>(),
        &format!("Invalid shape for {name}"),
    )?;
    Ok(&values.values)
}

fn mat_texts(doc: &ArrayFile, name: &str, len: usize) -> Result<Row> {
    let (_, values) = mat_values(doc, name)?;
    let ArrayValues::Texts(values) = values else {
        return Err(invalid(format!("Expected text MATLAB array {name}")));
    };
    require(
        values.len() == len,
        &format!("Invalid text row count for {name}"),
    )?;
    Ok(values
        .iter()
        .map(|value| {
            value
                .trim_matches(|c: char| c == '\0' || c.is_whitespace())
                .to_owned()
        })
        .collect())
}

fn mat_strings(values: &[f64]) -> Row {
    values.iter().map(f64::to_string).collect()
}

fn marzipan(data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::positional(
        descriptor,
        strings(&["sample_id", "source_file"]),
        &["ref_sugar", "ref_moisture"],
    )?;
    let name = "marzipanWEBdata.mat";
    let doc = mat_file(&data.bytes, name)?;
    let samples = mat_texts(&doc, "samples", 32)?;
    let sugar = mat_numbers(&doc, "ref_sugar", &[32, 1])?;
    let moisture = mat_numbers(&doc, "ref_moisture", &[32, 1])?;
    // The IA260 measurements use a separate set of samples.
    let instruments = [
        ("nit", "nitaxis", 100),
        ("NIRS1", "NIRS1_axis", 1000),
        ("NIRS2", "NIRS2_axis", 600),
        ("infraprover", "infraprover_axis", 406),
        ("bomem", "bomemaxis", 664),
        ("IR", "IR_axis", 950),
    ];
    for (index, (signal, axis_name, width)) in instruments.into_iter().enumerate() {
        let block_id = format!("X{}", index + 1);
        let source = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["source_id"] == block_id)
            .and_then(|source| source["name"].as_str())
            .ok_or_else(|| invalid(format!("Missing Marzipan source {block_id}")))?;
        let spectra = mat_numbers(&doc, signal, &[32, width])?;
        let (shape, _) = mat_values(&doc, axis_name)?;
        require(
            shape == [width, 1] || shape == [1, width],
            "Invalid Marzipan axis",
        )?;
        let axis = mat_strings(mat_numbers(&doc, axis_name, shape)?);
        out.add(
            descriptor,
            source,
            &axis,
            "",
            spectra.chunks_exact(width).enumerate(),
            |(row, spectrum)| {
                let sample = &samples[row];
                require(!sample.is_empty(), "Missing Marzipan sample label")?;
                Ok((
                    format!("{MARZIPAN}_{sample}"),
                    mat_strings(spectrum),
                    vec![
                        sample.clone(),
                        name.into(),
                        sugar[row].to_string(),
                        moisture[row].to_string(),
                    ],
                ))
            },
        )?;
    }
    out.finish()
}

fn kernels(data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let name = "NITSingleSeed.mat";
    let doc = mat_file(&data.bytes, name)?;
    let axis = mat_texts(&doc, "VarLabels_X", 100)?;
    let calibration_x = mat_numbers(&doc, "Calibration_X", &[415, 100])?;
    let calibration_y = mat_numbers(&doc, "Calibration_Y", &[415, 1])?;
    let validation_x = mat_numbers(&doc, "Validation_X", &[108, 100])?;
    let validation_y = mat_numbers(&doc, "Validation_Y", &[108, 1])?;
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "original_split", "source_file"]),
    )?;
    let rows = calibration_x
        .chunks_exact(100)
        .zip(calibration_y)
        .map(|row| ("calibration", row))
        .chain(
            validation_x
                .chunks_exact(100)
                .zip(validation_y)
                .map(|row| ("validation", row)),
        )
        .enumerate();
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        rows,
        |(row, (split, (spectrum, target)))| {
            let position = row + 1;
            Ok((
                format!("{KERNEL}_{position:05}"),
                mat_strings(spectrum),
                vec![
                    position.to_string(),
                    split.into(),
                    name.into(),
                    target.to_string(),
                ],
            ))
        },
    )?;
    out.finish()
}

fn tablets(data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::positional(
        descriptor,
        strings(&[
            "sample_id",
            "batch",
            "replicate",
            "scale",
            "source_sample_id",
            "source_file",
        ]),
        &["active_w_w", "tablet_type"],
    )?;
    let name = "NIRdata_tablets.MAT";
    let doc = mat_file(&archived(&data.bytes, "Tablets_matlab.zip")?, name)?;
    let spectra = mat_numbers(&doc, "Matrix", &[310, 407])?;
    let mut columns = mat_texts(&doc, "VarLabels", 407)?;
    require(
        columns[..3]
            .iter()
            .map(String::as_str)
            .eq(["active (%w/w)", "Type", "Scale"]),
        "Invalid tablet reference labels",
    )?;
    let axis = columns.split_off(3);
    let samples = mat_texts(&doc, "ObjLabels", 310)?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        spectra.chunks_exact(407).zip(samples).enumerate(),
        |(index, (row, sample))| {
            let (batch, replicate) = sample
                .split_once('_')
                .ok_or_else(|| invalid("Invalid tablet sample label"))?;
            // These codes match the source sample labels in the original text edition.
            let tablet_type = match row[1] {
                1.0 => "A",
                2.0 => "B",
                3.0 => "C",
                4.0 => "D",
                _ => return Err(invalid("Unknown tablet type code")),
            };
            let scale = match row[2] {
                0.0 => "full",
                1.0 => "pilot",
                2.0 => "lab",
                _ => return Err(invalid("Unknown tablet scale code")),
            };
            Ok((
                format!("{TABLET}__{:06}", index + 1),
                mat_strings(&row[3..]),
                vec![
                    sample.clone(),
                    batch.into(),
                    replicate.into(),
                    scale.into(),
                    sample.clone(),
                    name.into(),
                    row[0].to_string(),
                    tablet_type.into(),
                ],
            ))
        },
    )?;
    out.finish()
}

fn ohpl(
    id: &str,
    data: &BrowserFile,
    descriptor: &Value,
    source: &Value,
) -> Result<Vec<BrowserFile>> {
    let name = source_name(descriptor)?;
    let blocks =
        nirs4all_formats::read_ohpl_workspace(name, &data.bytes, 1 << 20).map_err(invalid)?;
    let start = source["axis_min"]
        .as_i64()
        .ok_or_else(|| invalid("Missing OHPL axis start"))?;
    let step = source["axis_resolution"]
        .as_i64()
        .ok_or_else(|| invalid("Missing OHPL axis step"))?;
    let width = blocks[0].bands;
    require(
        blocks.iter().all(|block| block.bands == width),
        "Published OHPL partitions have incompatible spectrum widths",
    )?;
    let axis = (0..width)
        .map(|band| (start + step * band as i64).to_string())
        .collect::<Row>();
    let rows = blocks.iter().flat_map(|block| {
        let partition = if block.partition.is_empty() {
            "all"
        } else {
            block.partition
        };
        block
            .spectra
            .chunks_exact(width)
            .zip(block.targets.chunks_exact(block.references))
            .map(move |(spectrum, references)| (spectrum, references[0], partition))
    });
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "split_original", "source_file"]),
    )?;
    out.add(
        descriptor,
        name,
        &axis,
        "",
        rows.enumerate(),
        |(index, (spectrum, reference, partition))| {
            Ok((
                format!("{id}__{:06}", index + 1),
                mat_strings(spectrum),
                vec![
                    String::new(),
                    partition.into(),
                    data.name.clone(),
                    reference.to_string(),
                ],
            ))
        },
    )?;
    out.finish()
}

const BREAD: &str = "ucph_bread_staling_enzyme_nir";
const SOIL: &str = "ucph_soil_som_ergosterol_nir";
const GRANULE_AMBIENT: &str = "ucph_granules_ambient_moisture_api_nir";
const GRANULE_CONTROLLED: &str = "ucph_granules_moisture_controlled_api_nir";

fn dso_fields(bytes: &[u8], variable: &str, names: &[&str]) -> Result<BTreeMap<String, Mat5Field>> {
    let Mat5StructFields { shape, fields } =
        read_mat5_struct_fields(bytes, variable, names).map_err(invalid)?;
    require(shape == [1, 1], "Expected one legacy MATLAB dataset object")?;
    fields
        .into_iter()
        .map(|(name, mut values)| {
            let field = values
                .pop()
                .ok_or_else(|| invalid("Missing MATLAB dataset field"))?;
            Ok((name, field))
        })
        .collect()
}

fn cells(value: &Mat5Field) -> Result<&[Mat5Field]> {
    match value {
        Mat5Field::Cells { values, .. } => Ok(values),
        _ => Err(invalid("Expected a MATLAB cell array")),
    }
}

fn cell(value: &Mat5Field, position: usize) -> Result<&Mat5Field> {
    cells(value)?
        .get(position)
        .ok_or_else(|| invalid("Expected a MATLAB dataset cell"))
}

fn dso_numbers<'a>(field: &'a Mat5Field, shape: &[usize]) -> Result<&'a [f64]> {
    let Mat5Field::Numbers {
        shape: actual,
        values,
    } = field
    else {
        return Err(invalid("Expected a numeric MATLAB dataset field"));
    };
    require(actual == shape, "Unexpected MATLAB dataset dimensions")?;
    Ok(values)
}

fn texts(field: &Mat5Field, count: usize) -> Result<&[String]> {
    let Mat5Field::TextRows(rows) = field else {
        return Err(invalid("Expected a text MATLAB dataset field"));
    };
    require(
        rows.len() == count,
        "Unexpected MATLAB dataset text row count",
    )?;
    Ok(rows)
}

fn dso_classes<'a>(codes: &[f64], lookup: &'a Mat5Field) -> Result<Vec<&'a str>> {
    // Each row of the column-major DSO table pairs one code with one label.
    let Mat5Field::Cells { shape, .. } = lookup else {
        return Err(invalid("Expected a MATLAB class lookup"));
    };
    let &[count, 2] = shape.as_slice() else {
        return Err(invalid("Expected two MATLAB class lookup columns"));
    };
    require(count > 0, "Empty MATLAB class lookup")?;
    let mut mapping = BTreeMap::new();
    for index in 0..count {
        let entry = |column| {
            lookup
                .cell_at(&[index, column])
                .ok_or_else(|| invalid("Missing MATLAB class entry"))
        };
        let code = dso_numbers(entry(0)?, &[1, 1])?[0];
        let label = texts(entry(1)?, 1)?[0].trim();
        require(
            code.is_finite() && code == code as i64 as f64 && !label.is_empty(),
            "Invalid MATLAB class key",
        )?;
        require(
            mapping.insert(code as i64, label).is_none(),
            "Repeated MATLAB class key",
        )?;
    }
    codes
        .iter()
        .map(|&code| {
            require(
                code.is_finite() && code == code as i64 as f64,
                "Invalid MATLAB class value",
            )?;
            mapping
                .get(&(code as i64))
                .copied()
                .ok_or_else(|| invalid("Unknown MATLAB class value"))
        })
        .collect()
}

#[test]
fn dso_class_lookup_pairs_columns_by_row() {
    let codes = [4.0, 9.0, 3.0].map(|code| Mat5Field::Numbers {
        shape: vec![1, 1],
        values: vec![code],
    });
    let labels = ["four", "nine", "three"].map(|text| Mat5Field::TextRows(vec![text.into()]));
    let mut lookup = Mat5Field::Cells {
        shape: vec![3, 2],
        values: codes.into_iter().chain(labels).collect(),
    };
    assert_eq!(
        dso_classes(&[9., 3., 4.], &lookup).unwrap(),
        ["nine", "three", "four"]
    );
    if let Mat5Field::Cells { shape, .. } = &mut lookup {
        shape.reverse();
    }
    assert!(dso_classes(&[4.], &lookup).is_err());
}

#[test]
fn positional_curated_targets_refuse_a_swapped_descriptor() {
    let original = BrowserFile {
        name: "empty".into(),
        bytes: Vec::new(),
    };
    for id in [HONEY, MARZIPAN, TABLET] {
        crate::measured_simple::assert_target_order_is_checked(
            local_descriptor(id).unwrap(),
            |descriptor| match id {
                HONEY => honey(id, &original, descriptor),
                MARZIPAN => marzipan(&original, descriptor),
                _ => tablets(&original, descriptor),
            },
        );
    }
}

fn bread(data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let filename = "bread.mat";
    let bytes = archived(&data.bytes, filename)?;
    let nir = dso_fields(
        &bytes,
        "NIRbread",
        &["data", "axisscale", "class", "classlookup"],
    )?;
    let doe = dso_fields(&bytes, "DOEbread", &["data", "label", "classlookup"])?;
    let factors = ["type", "day", "loaf", "position", "replicate"];
    require(
        texts(cell(&doe["label"], 1)?, 5)?
            .iter()
            .map(|label| label.trim())
            .eq(factors),
        "Unexpected bread DOE factors",
    )?;
    let design = dso_numbers(&doe["data"], &[324, 5])?;
    let mut labels = Vec::new();
    for (index, factor) in factors.into_iter().enumerate() {
        let classes = &nir["class"];
        let scale = &nir["axisscale"];
        let lookup = cell(&nir["classlookup"], 2 * index)?;
        let codes = dso_numbers(cell(classes, 4 * index)?, &[1, 324])?;
        require(
            texts(cell(classes, 4 * index + 2)?, 1)?[0] == factor
                && codes == dso_numbers(cell(scale, 4 * index)?, &[1, 324])?
                && codes
                    .iter()
                    .copied()
                    .eq(design.chunks_exact(5).map(|row| row[index]))
                && lookup == cell(&doe["classlookup"], 2 * index)?,
            "Bread spectra and DOE assignments disagree",
        )?;
        labels.push(dso_classes(codes, lookup)?);
    }
    let spectra = dso_numbers(&nir["data"], &[324, 142])?;
    let axis = mat_strings(dso_numbers(cell(&nir["axisscale"], 1)?, &[1, 142])?);
    let columns = strings(&[
        "sample_id",
        "enzyme_treatment",
        "storage_day",
        "loaf",
        "bread_position",
        "replicate_position",
        "source_file",
    ]);
    let mut out = Projection::new(descriptor, columns)?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        spectra.chunks_exact(142).enumerate(),
        |(row, spectrum)| {
            let sample = format!("{}_{}_{}", labels[0][row], labels[1][row], labels[2][row]);
            let mut fields = vec![sample];
            fields.extend(labels.iter().map(|column| column[row].to_string()));
            fields.push(filename.to_string());
            Ok((
                format!("{BREAD}_{:05}", row + 1),
                mat_strings(spectrum),
                fields,
            ))
        },
    )?;
    out.finish()
}

fn soil(data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let filename = "NIRsoil.mat";
    let bytes = archived(&data.bytes, filename)?;
    let spectra = dso_fields(&bytes, "soil", &["data", "axisscale", "label"])?;
    let reference = dso_fields(&bytes, "soilref", &["data", "label"])?;
    let axis = mat_strings(dso_numbers(cell(&spectra["axisscale"], 1)?, &[1, 1050])?);
    let samples = texts(cell(&spectra["label"], 0)?, 108)?;
    let reference_names = texts(cell(&reference["label"], 1)?, 2)?;
    let target_columns = fields(reference_names, &targets(descriptor))?;
    let mut by_sample = BTreeMap::new();
    let reference_values = dso_numbers(&reference["data"], &[108, 2])?;
    for (name, values) in texts(cell(&reference["label"], 0)?, 108)?
        .iter()
        .zip(reference_values.chunks_exact(2))
    {
        require(
            !name.trim().is_empty() && by_sample.insert(name.trim(), values).is_none(),
            "Invalid soil reference label",
        )?;
    }
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "sample_no", "source_file"]),
    )?;
    let values = dso_numbers(&spectra["data"], &[108, 1050])?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        values.chunks_exact(1050).enumerate(),
        |(row, spectrum)| {
            let sample = samples[row].trim();
            let reference = by_sample
                .remove(sample)
                .ok_or_else(|| invalid("Unmatched soil sample number"))?;
            let mut fields = vec![sample.into(), sample.into(), filename.into()];
            fields.extend(
                target_columns
                    .iter()
                    .map(|&column| reference[column].to_string()),
            );
            Ok((
                format!("{SOIL}_{:05}", row + 1),
                mat_strings(spectrum),
                fields,
            ))
        },
    )?;
    out.finish()
}

fn granules(id: &str, data: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let ambient = id == GRANULE_AMBIENT;
    let variant = if ambient {
        "ambient_moisture"
    } else {
        "moisture_controlled"
    };
    let spectra_name = format!("Granules_NIR_data_{variant}");
    let target_name = format!("Granules_API_reference_{variant}");
    let spectra_file = format!("{spectra_name}.mat");
    let target_file = format!("{target_name}.mat");
    let spectra = dso_fields(
        &archived(&data.bytes, &spectra_file)?,
        &spectra_name,
        &["data", "axisscale", "label", "class", "classlookup"],
    )?;
    let references = mat_file(&data.bytes, &target_file)?;
    let reference = mat_numbers(&references, &target_name, &[648, 1])?;
    let axis = mat_strings(dso_numbers(cell(&spectra["axisscale"], 1)?, &[1, 1899])?);
    let times = dso_numbers(cell(&spectra["axisscale"], 0)?, &[1, 648])?;
    let labels = &spectra["label"];
    let samples = texts(cell(labels, 0)?, 648)?;
    let roles = texts(cell(labels, 4)?, 648)?;
    let ids = texts(cell(labels, 8)?, 648)?;
    let humidity = texts(cell(labels, 12)?, 648)?;
    let riblet_mass = texts(cell(labels, 20)?, 648)?;
    let solid_fraction = texts(cell(labels, 24)?, 648)?;
    let desiccators = texts(cell(labels, 28)?, 648)?;
    let batch = texts(cell(labels, 32)?, 648)?;
    let mut concentrations = None;
    for (factor, definitions) in cells(&spectra["class"])?.chunks_exact(4).enumerate() {
        if texts(&definitions[2], 1)?[0] == "API concentration [%]" {
            let codes = dso_numbers(&definitions[0], &[1, 648])?;
            concentrations = Some(dso_classes(
                codes,
                cell(&spectra["classlookup"], 2 * factor)?,
            )?);
            break;
        }
    }
    let concentrations =
        concentrations.ok_or_else(|| invalid("Missing granule concentration class"))?;
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "measurement_datetime_serial",
            "original_split",
            "nir_sample_id",
            "relative_humidity_percent",
            "api_concentration_design_percent",
            "riblet_mass_g",
            "solid_fraction",
            "desiccator",
            "batch_number",
            "source_file",
            "target_file",
        ]),
    )?;
    let values = dso_numbers(&spectra["data"], &[648, 1899])?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        values.chunks_exact(1899).enumerate(),
        |(row, spectrum)| {
            let target = reference[row];
            require(
                number(concentrations[row])? == target,
                "Granule reference differs from the aligned design concentration",
            )?;
            let fields = vec![
                samples[row].trim().into(),
                times[row].to_string(),
                roles[row].trim().into(),
                ids[row].trim().into(),
                humidity[row].trim().into(),
                concentrations[row].into(),
                riblet_mass[row].trim().into(),
                solid_fraction[row].trim().into(),
                desiccators[row].trim().into(),
                batch[row].trim().into(),
                spectra_file.clone(),
                target_file.clone(),
                target.to_string(),
            ];
            Ok((
                format!("{id}_{:05}", row + 1),
                mat_strings(spectrum),
                fields,
            ))
        },
    )?;
    out.finish()
}

pub(crate) const FERTIGATION: &str = "fertigation_dso";

pub(crate) fn project_fertigation(
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let source = file(files, "Wastewater_fertigation2026.mat")?;
    let fields = nirs4all_formats::read_fertigation_dso(&source.bytes).map_err(invalid)?;
    let names = texts(cell(&fields["label"], 0)?, 1620)?;
    let spectra = dso_numbers(&fields["data"], &[1620, 801])?;
    let grid = dso_numbers(cell(&fields["axisscale"], 1)?, &[1, 801])?;
    require(
        grid.iter().copied().eq((1000..=1800).map(f64::from)),
        "Unexpected fertigation wavelength grid",
    )?;
    let mut classified = Vec::new();
    for index in 0..5 {
        let field = cell(&fields["class"], 4 * index)?;
        let codes = dso_numbers(field, &[1, 1620])?;
        classified.push(dso_classes(
            codes,
            cell(&fields["classlookup"], 2 * index)?,
        )?);
    }
    let mut samples = BTreeMap::new();
    let output_columns = ["location", "conductivity", "ph", "temperature"];
    let mut out = Projection::new(descriptor, strings(&["sample_id", "dso_id", "native_file"]))?;
    let axis = mat_strings(grid);
    let target_columns = targets(descriptor)
        .iter()
        .map(|name| {
            output_columns
                .iter()
                .position(|column| column == name)
                .ok_or_else(|| invalid(format!("Unknown fertigation target {name:?}")))
        })
        .collect::<Result<Vec<_>>>()?;
    out.add(
        descriptor,
        source_name(descriptor)?,
        &axis,
        "",
        spectra.chunks_exact(801).enumerate(),
        |(row, spectrum)| {
            let native = classified[0][row];
            let (sample, replicate) = native
                .rsplit_once(' ')
                .ok_or_else(|| invalid("Missing fertigation replicate label"))?;
            require(
                !sample.is_empty() && !replicate.is_empty(),
                "Invalid fertigation replicate label",
            )?;
            let reference = [
                classified[1][row].to_string(),
                number(classified[2][row])?.to_string(),
                number(classified[3][row])?.to_string(),
                number(classified[4][row])?.to_string(),
            ];
            if let Some(previous) = samples.insert(sample, reference.clone()) {
                require(
                    previous == reference,
                    "Fertigation references differ for one sample",
                )?;
            }
            let mut labels = vec![sample.into(), native.into(), names[row].trim().into()];
            labels.extend(target_columns.iter().map(|&index| reference[index].clone()));
            Ok((format!("dso_{}", row + 1), mat_strings(spectrum), labels))
        },
    )?;
    out.finish()
}

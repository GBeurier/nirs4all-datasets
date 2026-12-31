// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local author-file projections for the catalogued Eigenvector sources.

use std::io::{Cursor, Read};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::{json, Value};

use super::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::{Error, Result};

pub(super) const PROFILE: &str = "nirs4all.datasets.local-eigenvector-origin-plan.v1";
const CORN: &str = "corn_eigenvector_nir";
const TABLETS: &str = "pharmaceutical_tablets_nir_shootout_eigenvector";
const CGL: &str = "cgl_nir_grain_eigenvector";
const DIESEL: &str = "diesel_fuels_nir_eigenvector";

type Pin = (&'static str, u64, &'static str);
// Author archive and constituent pins from the respective raw manifests.
const DIESEL_SPECTRA: Pin = (
    "diesel_spec.csv",
    2787595,
    "f0ba1ee6f4147ea8920bf106f1e22c4292601f4be12551b3317c466cd796027b",
);
const DIESEL_PROPERTIES: Pin = (
    "diesel_prop.csv",
    32362,
    "6086ffeb42f93b61fb184e72a294735d74f4f0e2ef301a5e4ee5c191610bb983",
);

fn originals(id: &str) -> Option<(Pin, &'static [Pin])> {
    Some(match id {
        CORN => (
            (
                "corn.mat_.zip",
                1094488,
                "8a2d1a03648b6ad334caaafa5d8377bf945ba1477a5082c4963d705d07cca795",
            ),
            &[(
                "corn.mat",
                1445616,
                "e28fd4be274a54ca57b1f2c67ef5a8bf4981f8314bcc73e4c64836fe658c46b5",
            )],
        ),
        TABLETS => (
            (
                "nir_shootout_2002.mat_.zip",
                5414232,
                "04c03a4314ab8e8f63e0ecc788b657b5d1b5450791ce465ad41ad90cb5d52125",
            ),
            &[(
                "nir_shootout_2002.mat",
                6868936,
                "129a32ec9e194e568cbd96a200c88aabeb347156081b5dfbb0120372fdd6c22a",
            )],
        ),
        CGL => (
            (
                "CGL_nir.mat_.zip",
                224320,
                "d5306358cd8584f4d12bd48715ffe5bc2709a87cf1b1e7f4d0563a2729d8adc4",
            ),
            &[(
                "CGL_nir.mat",
                224188,
                "49b0de6188544f3e67ab7103608dc9d9e2e574d4d8e2d6b5989712f86befc9b8",
            )],
        ),
        DIESEL => (
            (
                "SWRI_Diesel_NIR_CSV.zip",
                1029110,
                "c5eb0f7f5aacba47c40e2dbbbc81db944bedf568f1d3e7c6c8e381f610563c7a",
            ),
            &[DIESEL_SPECTRA, DIESEL_PROPERTIES],
        ),
        _ => return None,
    })
}

fn invalid(error: impl ToString) -> Error {
    Error::InvalidArgument(error.to_string())
}

fn resource((name, size, hash): Pin) -> Value {
    json!({"id":name,"name":name,"size_bytes":size,"sha256":hash})
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let (archive, members) = originals(id)?;
    let Some(descriptor) = local_descriptor(id) else {
        return Some(Err(Error::UnknownDataset(id.to_owned())));
    };
    let block = descriptor["sources"]
        .as_array()
        .and_then(|sources| sources.iter().find(|block| block["source_id"] == source));
    let Some(block) = block else {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    };
    let identity = match id {
        CORN => "source_row_index",
        TABLETS => "source_split_and_row_index",
        CGL => "source_sample_number",
        DIESEL => "source_sample_label",
        _ => unreachable!(),
    };
    Some(Ok(json!({
        "schema":PROFILE,"dataset_id":id,"source_id":source,"source":block,"access":"local_only",
        "resources":[resource(archive)],"extracted_resources":members.iter().copied().map(resource).collect::<Vec<_>>(),
        "provenance":{"profile":PROFILE,"acquisition":"local","representation":"author-files",
            "dataset_version":descriptor["versions"]["content"],"identity_policy":identity,
            "documented_splits":descriptor["splits"],"canonical_identity_claimed":false,
            "owner_version":env!("CARGO_PKG_VERSION")},
    })))
}

fn verify(bytes: &[u8], (name, size, expected): Pin) -> Result<()> {
    if bytes.len() as u64 != size {
        return Err(invalid(format!("Unexpected size for {name}")));
    }
    let actual = sha256_hex_bytes(bytes);
    if actual != expected {
        return Err(Error::ChecksumMismatch {
            name: name.into(),
            expected: expected.into(),
            actual,
        });
    }
    Ok(())
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let (archive, members) = originals(id).ok_or_else(|| Error::UnknownDataset(id.to_owned()))?;
    let mut provenance = plan["provenance"].clone();
    let extracted;
    let payloads = if let [file] = files {
        if file.name == archive.0 {
            verify(&file.bytes, archive)?;
            let mut zip = zip::ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
            extracted = members
                .iter()
                .map(|&(name, size, _)| {
                    let mut member = zip.by_name(name).map_err(invalid)?;
                    let mut bytes = Vec::with_capacity(size as usize);
                    member.read_to_end(&mut bytes)?;
                    Ok(BrowserFile {
                        name: name.into(),
                        bytes,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            provenance["archive"] = resource(archive);
            &extracted
        } else {
            files
        }
    } else {
        files
    };
    if payloads.len() != members.len() {
        return Err(invalid(
            "Supply the author archive or its complete extracted file set",
        ));
    }
    let payloads = members
        .iter()
        .map(|&pin| {
            let file = payloads
                .iter()
                .find(|file| file.name == pin.0)
                .ok_or_else(|| invalid(format!("Missing original {}", pin.0)))?;
            verify(&file.bytes, pin)?;
            Ok(file)
        })
        .collect::<Result<Vec<_>>>()?;
    provenance["downloads"] = if provenance.get("archive").is_some() {
        plan["resources"].clone()
    } else {
        plan["extracted_resources"].clone()
    };
    if id == DIESEL {
        return diesel(
            source,
            plan,
            &payloads[0].bytes,
            &payloads[1].bytes,
            provenance,
        );
    }
    mat(id, source, plan, payloads[0], provenance)
}

fn mat(
    id: &str,
    source: &str,
    plan: &Value,
    file: &BrowserFile,
    mut provenance: Value,
) -> Result<BrowserPrepared> {
    let (format, signal) = match (id, source) {
        (CORN, "X1") => ("matlab-eigenvector-corn", "m5spec"),
        (CORN, "X2") => ("matlab-eigenvector-corn", "mp5spec"),
        (CORN, "X3") => ("matlab-eigenvector-corn", "mp6spec"),
        (TABLETS, "X1") => ("matlab-eigenvector-nir-shootout", "instrument_1"),
        (TABLETS, "X2") => ("matlab-eigenvector-nir-shootout", "instrument_2"),
        (CGL, "X") => ("matlab-eigenvector-cgl", "spectra"),
        _ => return Err(invalid(format!("Unknown Eigenvector source {id}/{source}"))),
    };
    let records = nirs4all_formats::open_bytes(&file.name, &file.bytes).map_err(invalid)?;
    if plan["source"]["n_observations"].as_u64() != Some(records.len() as u64) {
        return Err(invalid(
            "Original record count differs from the declared source",
        ));
    }
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let target_names: Vec<_> = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|variable| variable["role"] == "target")
        .filter_map(|variable| variable["name"].as_str())
        .collect();
    let metadata_names: &[&str] = match id {
        CORN => &["source_sample_index", "source_dataset"],
        TABLETS => &["source_split", "source_split_index", "split_original"],
        CGL => &["source_sample_number", "split_original"],
        _ => unreachable!(),
    };
    let first = records
        .first()
        .ok_or_else(|| invalid("No Eigenvector records"))?;
    let selected = first
        .signals
        .get(signal)
        .ok_or_else(|| invalid(format!("Missing signal {signal}")))?;
    let axis = &selected.axis;
    if plan["source"]["n_variables"].as_u64() != Some(axis.values.len() as u64) || axis.unit != "nm"
    {
        return Err(invalid(format!("Unexpected axis for signal {signal}")));
    }
    let mut x = writer();
    let mut y = writer();
    let mut m = writer();
    x.write_record(
        std::iter::once("observation_id".to_owned()).chain(axis.values.iter().map(f64::to_string)),
    )
    .map_err(invalid)?;
    y.write_record(std::iter::once("observation_id").chain(target_names.iter().copied()))
        .map_err(invalid)?;
    m.write_record(
        ["observation_id", "sample_id"]
            .into_iter()
            .chain(metadata_names.iter().copied()),
    )
    .map_err(invalid)?;
    for record in &records {
        if record.provenance.format != format {
            return Err(invalid(format!("Expected {format} in {}", file.name)));
        }
        let selected = record
            .signals
            .get(signal)
            .ok_or_else(|| invalid(format!("Missing signal {signal}")))?;
        if selected.axis != *axis || selected.values.len() != axis.values.len() {
            return Err(invalid(format!(
                "Inconsistent geometry for signal {signal}"
            )));
        }
        let index = record.metadata.get("sample_index").and_then(Value::as_u64);
        let (key, metadata) = match id {
            CORN => {
                let index = index.ok_or_else(|| invalid("Missing Corn sample index"))? + 1;
                (
                    format!("corn_{index:03}"),
                    vec![index.to_string(), "Eigenvector corn.mat".into()],
                )
            }
            TABLETS => {
                let split = record
                    .metadata
                    .get("split")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("Missing Shootout source split"))?;
                let index =
                    index.ok_or_else(|| invalid("Missing Shootout source split index"))? + 1;
                let name = match split {
                    "calibrate" => "calibration",
                    "validate" => "validation",
                    other => other,
                };
                (
                    format!("{split}_{index:03}"),
                    vec![name.into(), index.to_string(), name.into()],
                )
            }
            CGL => {
                let number = record
                    .metadata
                    .get("sample_id")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| invalid("Missing CGL sample number"))?
                    .to_string();
                let split = record
                    .metadata
                    .get("source_split")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("Missing CGL source split"))?;
                (number.clone(), vec![number, split.into()])
            }
            _ => unreachable!(),
        };
        x.write_record(
            std::iter::once(key.clone()).chain(selected.values.iter().map(|value| {
                if value.is_nan() {
                    String::new()
                } else {
                    value.to_string()
                }
            })),
        )
        .map_err(invalid)?;
        let targets = target_names
            .iter()
            .map(|&name| {
                let value = if id == CORN {
                    record.targets.get(&name.to_ascii_lowercase())
                } else {
                    record.targets.get(name)
                };
                value
                    .map(|item| {
                        if item.is_null() {
                            String::new()
                        } else {
                            item.to_string()
                        }
                    })
                    .ok_or_else(|| invalid(format!("Missing target {name}")))
            })
            .collect::<Result<Vec<_>>>()?;
        y.write_record(std::iter::once(key.clone()).chain(targets))
            .map_err(invalid)?;
        m.write_record([key.clone(), key].into_iter().chain(metadata))
            .map_err(invalid)?;
    }
    provenance["format"] = json!(format);
    provenance["reader_version"] = json!(first.provenance.reader_version);
    provenance["signal"] = json!(signal);
    let mut block = plan["source"].clone();
    block["signal_type"] = serde_json::to_value(&selected.signal_type)?;
    project(id, source, block, [x, y, m], provenance)
}

fn diesel(
    source: &str,
    plan: &Value,
    spectral: &[u8],
    properties: &[u8],
    mut provenance: Value,
) -> Result<BrowserPrepared> {
    let x_raw = read_delimited_records(spectral, ',', false, None).map_err(invalid)?;
    let y_raw = read_delimited_records(properties, ',', false, None).map_err(invalid)?;
    let axis_row = x_raw
        .iter()
        .position(|row| row.first().is_some_and(|cell| cell == "Axisscale"))
        .ok_or_else(|| invalid("Missing Diesel wavelength axis"))?;
    let label_row = y_raw
        .iter()
        .position(|row| row.first().is_some_and(|cell| cell == "Label"))
        .ok_or_else(|| invalid("Missing Diesel property labels"))?;
    let axis: Vec<_> = x_raw[axis_row]
        .iter()
        .skip(2)
        .take_while(|cell| !cell.is_empty())
        .map(String::as_str)
        .collect();
    let labels: Vec<_> = y_raw[label_row]
        .iter()
        .skip(2)
        .take_while(|cell| !cell.is_empty())
        .map(String::as_str)
        .collect();
    if axis.len() != 401 || labels != ["BP50", "CN", "D4052", "FLASH", "FREEZE", "TOTAL", "VISC"] {
        return Err(invalid("Unexpected Diesel axis or property labels"));
    }
    let spectra = diesel_rows(DIESEL_SPECTRA.0, axis.len(), &x_raw[axis_row + 1..])?;
    let properties = diesel_rows(DIESEL_PROPERTIES.0, labels.len(), &y_raw[label_row + 1..])?;
    if spectra.len() != properties.len()
        || plan["source"]["n_observations"].as_u64() != Some(spectra.len() as u64)
    {
        return Err(invalid("Unexpected Diesel source or reference row count"));
    }
    let mut x = writer();
    let mut y = writer();
    let mut m = writer();
    x.write_record(std::iter::once("observation_id").chain(axis))
        .map_err(invalid)?;
    y.write_record(std::iter::once("observation_id").chain(labels))
        .map_err(invalid)?;
    m.write_record(["observation_id", "sample_id", "source_sample_label"])
        .map_err(invalid)?;
    for row in spectra {
        x.write_record(row).map_err(invalid)?;
        m.write_record([&row[0], &row[0], &row[0]])
            .map_err(invalid)?;
    }
    for row in properties {
        y.write_record(row).map_err(invalid)?;
    }
    provenance["target_coverage"] = json!("complete_sample_labels_with_missing_property_values");
    project(
        DIESEL,
        source,
        plan["source"].clone(),
        [x, y, m],
        provenance,
    )
}

fn diesel_rows<'a>(name: &str, width: usize, rows: &'a [Vec<String>]) -> Result<Vec<&'a [String]>> {
    rows.iter()
        .filter(|row| row.iter().any(|cell| !cell.is_empty()))
        .map(|row| {
            if row.len() < width + 2
                || !row[0].is_empty()
                || row[1].is_empty()
                || row[width + 2..].iter().any(|cell| !cell.is_empty())
            {
                return Err(invalid(format!("Unexpected data row in {name}")));
            }
            Ok(&row[1..width + 2])
        })
        .collect()
}

fn writer() -> csv::Writer<Vec<u8>> {
    csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer(Vec::new())
}

fn project(
    id: &str,
    source: &str,
    block: Value,
    writers: [csv::Writer<Vec<u8>>; 3],
    provenance: Value,
) -> Result<BrowserPrepared> {
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let tables = [format!("{source}.csv"), "Y.csv".into(), "M.csv".into()]
        .into_iter()
        .zip(writers)
        .map(|(name, writer)| {
            Ok(BrowserFile {
                name,
                bytes: writer.into_inner().map_err(invalid)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let review = if id == CGL || id == DIESEL {
        "source_id"
    } else {
        "source_index"
    };
    let contract = json!({"source":block,"identity":{"sample_status":"available", "identity":"column",
        "columns":["sample_id"],"preserve_sample_tokens":true,"target_review":[review]}});
    crate::standard::project_with_contract(id, source, &tables, provenance, descriptor, &contract)
}

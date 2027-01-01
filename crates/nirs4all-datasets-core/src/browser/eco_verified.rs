// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Pinned EcoSIS source packages with verified native observation keys.

use std::sync::OnceLock;

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use serde_json::{json, Value};

use super::{local_descriptor, provenance, refuse, sha256_hex_bytes, BrowserFile, BrowserPrepared};
use crate::measured_simple::{fields, file, invalid, join_reference, require, table, Projection};
use crate::Result;

pub(super) const PROFILE: &str = "ecosis-verified-original-v1";

fn declarations() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("eco_verified.json"))
            .expect("checked EcoSIS original resource declarations")
    })
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let recipe = declarations().get(id)?;
    Some((|| {
        let descriptor = local_descriptor(id).ok_or_else(|| refuse("Missing EcoSIS descriptor"))?;
        let source_block = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|entry| entry["source_id"] == source)
            .ok_or_else(|| refuse(format!("{id}: unknown source {source:?}")))?;
        require(
            source_block["name"] == recipe["resources"][0]["name"],
            "Unexpected original source name",
        )?;
        let mut proof = provenance(descriptor);
        proof["profile"] = json!(PROFILE);
        proof["source_evidence"] = json!("pinned EcoSIS original package");
        proof["identity_policy"] = if recipe["key"].is_null() {
            json!("source-record ordinal")
        } else {
            json!("sample key from provider, observation ID in original record order")
        };
        Ok(json!({
            "schema": PROFILE,
            "access": "local_only",
            "dataset_id": id,
            "source_id": source,
            "descriptor": descriptor,
            "source": source_block,
            "resources": recipe["resources"],
            "provenance": proof,
        }))
    })())
}

fn records(file: &BrowserFile) -> Result<Vec<Vec<String>>> {
    read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let declared = plan["resources"].as_array().unwrap();
    require(
        files.len() == declared.len(),
        "Unexpected EcoSIS package inventory",
    )?;
    let mut originals = Vec::new();
    let mut downloads = Vec::new();
    for resource in declared {
        let name = resource["name"].as_str().unwrap();
        let original = file(files, name)?;
        let digest = sha256_hex_bytes(&original.bytes);
        let expected = resource["sha256"].as_str().unwrap();
        if digest != expected {
            return Err(crate::Error::ChecksumMismatch {
                name: name.into(),
                actual: digest,
                expected: expected.into(),
            });
        }
        require(
            resource["size_bytes"].as_u64() == Some(original.bytes.len() as u64),
            "Original EcoSIS resource size mismatch",
        )?;
        originals.push(original);
        downloads.push(json!({
            "name": name, "sha256": digest, "size_bytes": original.bytes.len(),
            "integrity": "verified"
        }));
    }

    let recipe = &declarations()[id];
    let descriptor = &plan["descriptor"];
    let rows = records(originals[0])?;
    let (header, observations) = table(&rows)?;
    let band_start = recipe["first_band"].as_u64().unwrap() as usize;
    let axis: Vec<String> = header[band_start..]
        .iter()
        .map(|name| name.trim().into())
        .collect();
    let source_block = &plan["source"];
    let coordinate = |label: Option<&String>| label.and_then(|band| band.parse::<f64>().ok());
    require(
        coordinate(axis.first()) == source_block["axis_min"].as_f64()
            && coordinate(axis.last()) == source_block["axis_max"].as_f64(),
        "Original EcoSIS axis bounds differ from the descriptor",
    )?;
    let key = recipe["key"].as_str();
    let key_index = key
        .map(|name| fields(header, &[name]).map(|indexes| indexes[0]))
        .transpose()?;
    let targets: Vec<_> = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|field| field["role"] == "target")
        .map(|field| field["name"].as_str().unwrap().to_owned())
        .collect();
    let reference = if recipe["join"] == true {
        Some(records(originals[1])?)
    } else {
        None
    };
    let (ref_header, references) = if let Some(reference) = reference.as_ref() {
        let (header, rows) = table(reference)?;
        (header, rows)
    } else {
        (header, observations)
    };

    let mut native = Vec::new();
    let mut auxiliary = Vec::new();
    for variable in descriptor["variables"].as_array().unwrap() {
        let name = variable["name"].as_str().unwrap();
        if variable["role"] != "metadata" {
            continue;
        }
        let raw = match name {
            "Sample_Height" => "Sample Height",
            "group" | "group_aux" | "Data_Collection_Date" | "Plant_ID" | "Foliar_Trait_Code" => {
                name
            }
            _ => match name.strip_prefix("source_") {
                Some(raw) => raw,
                None => continue,
            },
        };
        let explicit_aux = raw.ends_with("_aux");
        let raw = raw.strip_suffix("_aux").unwrap_or(raw);
        let matching = |field: &String| field == raw || field.replace(' ', "_") == raw;
        if !explicit_aux {
            if let Some(index) = header[..band_start].iter().position(matching) {
                native.push((name.to_owned(), index));
                continue;
            }
        }
        if reference.is_some() {
            if let Some(field) = ref_header.iter().find(|field| matching(field)) {
                auxiliary.push((name.to_owned(), field.clone()));
            }
        }
    }
    let mut metadata: Vec<_> = native
        .iter()
        .map(|(name, _)| name.clone())
        .chain(auxiliary.iter().map(|(name, _)| name.clone()))
        .collect();
    if key.is_some() {
        metadata.push("sample_id".into());
    }
    // Retain a record of every field we could not reconstruct from the
    // selected original files. No placeholder column is invented.
    let unmapped: Vec<_> = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|field| field["role"] == "metadata")
        .filter_map(|field| field["name"].as_str())
        .filter(|name| !metadata.iter().any(|column| column == name))
        .collect();
    let annotation_names: Vec<_> = auxiliary
        .into_iter()
        .map(|(_, raw)| raw)
        .chain(targets.iter().cloned())
        .collect();
    let annotations = if reference.is_some() {
        let joined = join_reference(
            &[key.unwrap()],
            &annotation_names,
            header,
            observations,
            ref_header,
            references,
            Cardinality::OneToOne,
        )?;
        annotation_names
            .iter()
            .map(|name| joined.str_column(name))
            .collect::<Vec<_>>()
    } else {
        let names = annotation_names
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        fields(header, &names)?
            .into_iter()
            .map(|idx| observations.iter().map(|row| row[idx].clone()).collect())
            .collect()
    };
    let prefix = recipe["observation_prefix"].as_str().unwrap_or(id);
    let mut projection = Projection::new(descriptor, metadata)?;
    projection.add(
        descriptor,
        source_block["name"].as_str().unwrap(),
        &axis,
        "",
        observations.iter().enumerate(),
        |(index, row)| {
            let observation = format!("{prefix}_{:06}", index + 1);
            let mut labels: Vec<_> = native.iter().map(|(_, idx)| row[*idx].clone()).collect();
            let n_aux = annotations.len() - targets.len();
            labels.extend(
                annotations[..n_aux]
                    .iter()
                    .map(|values| values[index].clone()),
            );
            if let Some(idx) = key_index {
                labels.push(row[idx].clone());
            }
            labels.extend(
                annotations[n_aux..]
                    .iter()
                    .map(|values| values[index].trim().to_owned()),
            );
            Ok((observation, row[band_start..].to_vec(), labels))
        },
    )?;
    let mut proof = plan["provenance"].clone();
    proof["downloads"] = json!(downloads);
    if !unmapped.is_empty() {
        proof["unmapped_metadata"] = json!(unmapped);
    }
    crate::standard::project(id, source, &projection.finish()?, proof)
}

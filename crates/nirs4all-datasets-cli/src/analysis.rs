// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Explicit local execution. IO owns dataset reading, Preflight owns intrinsic
//! assessment, and Core owns the recipe language, scheduling and scores.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use nirs4all_datasets_core::hash::sha256_hex_bytes;
use nirs4all_io::{
    core::spec::DatasetSpec,
    materialize::{assemble_with_storage, AssembledDataset, NumericStorage, NumericStorageOptions},
    read_dataset::{read_dataset, DatasetRequest},
};
use serde_json::{json, Value};

mod card;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn methods(path: Option<PathBuf>) -> Result<PathBuf> {
    path.or_else(|| std::env::var_os("N4M_LIBRARY_PATH").map(PathBuf::from))
        .ok_or_else(|| "provide --methods-library or set N4M_LIBRARY_PATH".into())
}

fn execute(command: &mut Command) -> Result<Vec<u8>> {
    let output = command
        .output()
        .map_err(|e| format!("{}: {e}", command.get_program().to_string_lossy()))?;
    if !output.status.success() {
        return Err(format!(
            "{} exited with {}: {}",
            command.get_program().to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(output.stdout)
}

/// Only the development block is transported. No target, metadata covariate
/// or retained spectrum is sent to the intrinsic qualification engine.
fn intrinsic_input(dataset: &AssembledDataset, synthetic: bool) -> Result<Value> {
    let block = dataset.blocks.get("train").ok_or("no development block")?;
    let metadata = block.metadata.as_ref().ok_or("no observation identity")?;
    let column = |key: &Option<String>| -> Result<Vec<String>> {
        let name = key
            .as_ref()
            .ok_or("the spec must declare sample and observation identity")?;
        let col = metadata
            .column(name)
            .ok_or_else(|| format!("missing identity column {name}"))?;
        if col.values.iter().any(|cell| cell.join_key().is_none()) {
            return Err(format!("missing identity in {name}").into());
        }
        Ok(metadata.str_column(name))
    };
    let ids = column(&dataset.identity.sample_id)?;
    let observations = column(&dataset.identity.observation_id)?;
    let groups = dataset
        .identity
        .group_id
        .as_ref()
        .map(|_| column(&dataset.identity.group_id))
        .transpose()?;
    let mut samples = BTreeMap::new();
    for (i, id) in ids.iter().enumerate() {
        let sample = json!({"sample_id":id, "partition":"development", "independence_group":groups.as_ref().map(|v|&v[i])});
        if let Some(first) = samples.insert(id, sample.clone()) {
            if first != sample {
                return Err("inconsistent group for a repeated sample".into());
            }
        }
    }
    let mut sources = Vec::new();
    for (i, x) in block.x.iter().enumerate() {
        let axis = block.feature_headers[i]
            .iter()
            .map(|v| v.parse::<f64>())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if axis.len() != x.n_cols
            || axis.iter().any(|v| !v.is_finite())
            || x.n_cols == 0
            || x.n_rows != ids.len()
            || observations.len() != ids.len()
        {
            return Err("invalid axis or identity cardinality".into());
        }
        let values = x.data.chunks_exact(x.n_cols).collect::<Vec<_>>();
        let mask = x.validity.chunks_exact(x.n_cols).collect::<Vec<_>>();
        sources.push(json!({"source_id":block.source_ids[i], "observation_ids":observations, "sample_ids":ids,
          "axis":axis, "axis_unit":block.header_units[i], "signal_unit":"unknown",
          "signal_type":block.signal_types[i].as_deref().unwrap_or(&dataset.signal_type),
          "x": values, "valid_mask": if mask.is_empty(){None}else{Some(mask)}}));
    }
    Ok(
        json!({"schema_version":1,"data_origin":if synthetic {"synthetic"} else {"user_provided"},
        "samples":samples.into_values().collect::<Vec<_>>(), "sources":sources,"targets":[],
        "options":{"intrinsic_qc":{}}}),
    )
}

pub fn qualify(
    spec: &Path,
    preflight: &Path,
    library: Option<PathBuf>,
    synthetic: bool,
    card_out: Option<&Path>,
) -> Result<String> {
    let library = methods(library)?;
    let spec = spec.canonicalize()?;
    let text = fs::read(&spec)?;
    let definition = DatasetSpec::from_value(&serde_json::from_slice(&text)?)?;
    let dataset = assemble_with_storage(
        &definition,
        spec.parent().ok_or("missing spec directory")?,
        &NumericStorageOptions {
            features: Some(NumericStorage::Float64),
            ..Default::default()
        },
    )?;
    let request = intrinsic_input(&dataset, synthetic)?;
    let input = serde_json::to_vec(&request)?;
    let card_metadata = card_out
        .map(|_| card::metadata(&definition, &dataset, &request))
        .transpose()?;
    drop(request);
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("input.json");
    fs::write(&path, &input)?;
    let report_bytes = execute(
        Command::new(preflight)
            .arg("analyze")
            .arg(&path)
            .arg("--methods-library")
            .arg(library),
    )?;
    let report: Value = serde_json::from_slice(&report_bytes)?;
    if report["schema_version"] != 1
        || report["validation"]["valid"] != true
        || !report["metrics"].is_array()
    {
        return Err("unsupported or invalid Preflight report".into());
    }
    let envelope = json!({"schema":"nirs4all.datasets.intrinsic-card.v1","dataset_id":dataset.name,
        "population":"train","feature_storage":"float64","io_spec_sha256":sha256_hex_bytes(&text),"input_sha256":sha256_hex_bytes(&input),
        "warnings":dataset.warnings,"report":report});
    if let Some((path, metadata)) = card_out.zip(card_metadata) {
        let value =
            card::qualification_card(metadata, &envelope, &sha256_hex_bytes(&report_bytes))?;
        card::write(path, &value)?;
    }
    Ok(envelope.to_string())
}

pub fn run(
    spec: &Path,
    recipe: &Path,
    run_id: &str,
    core: &Path,
    library: Option<PathBuf>,
    seed: Option<u64>,
) -> Result<String> {
    let library = methods(library)?;
    let pipeline: Value = serde_json::from_slice(&fs::read(recipe)?)?;
    let dataset = read_dataset(DatasetRequest {
        input: Some(json!(spec.canonicalize()?)),
        ..Default::default()
    })?;
    for warning in &dataset.warnings {
        eprintln!("IO: {warning}");
    }
    let mut request = json!({"datasets":[dataset.item],"pipeline":pipeline,"save_charts":false});
    if let Some(seed) = seed {
        request["random_state"] = json!(seed);
    }
    let temp = tempfile::tempdir()?;
    let input = temp.path().join("request.json");
    let output = temp.path().join("result.json");
    fs::write(&input, serde_json::to_vec(&request)?)?;
    execute(
        Command::new(core)
            .arg("run")
            .arg("--input")
            .arg(input)
            .arg("--output")
            .arg(&output)
            .arg("--methods-library")
            .arg(library)
            .arg("--run-id")
            .arg(run_id),
    )?;
    Ok(fs::read_to_string(output)?)
}

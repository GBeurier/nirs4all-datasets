// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local qualification card over an IO materialization and its Preflight report.

use std::{collections::BTreeMap, io::Write, path::Path};

use nirs4all_io::{core::spec::DatasetSpec, materialize::AssembledDataset};
use serde_json::{json, Value};

use super::Result;

pub(super) fn metadata(
    definition: &DatasetSpec,
    dataset: &AssembledDataset,
    request: &Value,
) -> Result<Value> {
    let train = dataset.blocks.get("train").ok_or("no development block")?;
    let source_requests = request["sources"]
        .as_array()
        .ok_or("qualification input has no sources")?;
    let sources = source_requests
        .iter()
        .zip(&train.x)
        .map(|(source, matrix)| {
            json!({
                "source_id": source["source_id"],
                "axis": source["axis"],
                "axis_unit": source["axis_unit"],
                "signal_type": source["signal_type"],
                "signal_unit": source["signal_unit"],
                "development_observations": matrix.n_rows,
                "channels": matrix.n_cols,
            })
        })
        .collect::<Vec<_>>();
    let partitions = dataset
        .blocks
        .iter()
        .map(|(id, block)| {
            json!({
                "id": id,
                "observations": block.n_samples,
                "source_ids": block.source_ids,
                "target_columns": block.y_headers,
                "sent_to_preflight": id == "train",
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "schema": "nirs4all.datasets.qualification-card.v1",
        "visibility": "local",
        "dataset_id": dataset.name,
        "identity": {
            "id": dataset.name,
            "description": definition.description,
            "sample_id_column": dataset.identity.sample_id,
            "observation_id_column": dataset.identity.observation_id,
            "repetition_id_column": dataset.identity.repetition_id,
            "group_id_column": dataset.identity.group_id,
        },
        "task_type": dataset.task_type,
        "sources": sources,
        "partitions": partitions,
        "population": {
            "io_partition": "train",
            "preflight_partition": "development",
            "target_values_sent": false,
            "retained_spectra_sent": false,
        },
        "qualification_options": request["options"],
        "io_spec_schema_version": definition.schema_version,
    }))
}

pub(super) fn qualification_card(
    mut card: Value,
    envelope: &Value,
    report_sha256: &str,
) -> Result<Value> {
    let report = &envelope["report"];
    let metrics = report["metrics"]
        .as_array()
        .ok_or("Preflight report has no metric list")?;
    let mut scoped = BTreeMap::<Option<String>, Vec<&Value>>::new();
    for metric in metrics {
        let source = match metric.get("source_id") {
            Some(Value::String(source)) => Some(source.clone()),
            Some(Value::Null) => None,
            _ => return Err("invalid Preflight metric source identity".into()),
        };
        if metric["target_id"] != Value::Null {
            return Err(
                "Preflight metric refers to a target outside the qualification input".into(),
            );
        }
        scoped.entry(source).or_default().push(metric);
    }

    card["assessments"] = json!(scoped.remove(&None).unwrap_or_default());
    let sources = card["sources"]
        .as_array_mut()
        .ok_or("card has no sources")?;
    for source in sources {
        let id = source["source_id"]
            .as_str()
            .ok_or("card source has no id")?;
        source["assessments"] = json!(scoped.remove(&Some(id.to_owned())).unwrap_or_default());
    }
    if let Some((source, _)) = scoped.first_key_value() {
        return Err(format!("Preflight metric refers to unknown source {source:?}").into());
    }

    card["qualification"] = json!({
        "producer": "nirs4all-preflight",
        "report_schema_version": report["schema_version"],
        "data_origin": report["data_origin"],
        "engine_version": report["engine_version"],
        "protocol_bundle_version": report["protocol_bundle_version"],
        "profile_status": report["profile_status"],
        "status": report["status"],
        "validation": report["validation"],
        "capabilities": report["capabilities"],
        "findings": report["findings"],
        "limitations": report["limitations"],
    });
    card["provenance"] = json!({
        "card_producer": "nirs4all-datasets-cli",
        "card_producer_version": env!("CARGO_PKG_VERSION"),
        "io_spec_sha256": envelope["io_spec_sha256"],
        "preflight_input_sha256": envelope["input_sha256"],
        "preflight_stdout_sha256": report_sha256,
        "feature_storage": envelope["feature_storage"],
    });
    card["warnings"] = envelope["warnings"].clone();
    Ok(card)
}

pub(super) fn write(path: &Path, card: &Value) -> Result<()> {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut output = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(&mut output, card)?;
    output.write_all(b"\n")?;
    output.persist_noclobber(path).map_err(|error| {
        format!(
            "could not write qualification card {}: {}",
            path.display(),
            error.error
        )
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_payloads_and_availability_per_source() {
        let computed = json!({
            "metric_id": "structure.pca_eigenvalues", "protocol_version": "0.1.0",
            "source_id": "X2", "target_id": null, "status": "computed",
            "view_id": "centered", "population_id": "development_real",
            "value": [1.25, 0.125], "denominators": {"samples": 5},
        });
        let unavailable = json!({
            "metric_id": "structure.pca_eigenvalues", "protocol_version": "0.1.0",
            "source_id": "X1", "target_id": null, "status": "insufficient_data",
            "view_id": "centered", "population_id": "development_real",
            "value": null, "reason_code": "SOURCE_TOO_SMALL",
        });
        let population = json!({
            "metric_id": "population.development_real_samples",
            "source_id": null, "target_id": null, "status": "computed", "value": 5,
        });
        let metadata = json!({"sources": [{"source_id": "X1"}, {"source_id": "X2"}]});
        let mut envelope = json!({"report": {
            "schema_version": 1, "status": "partial", "engine_version": "0.3.0",
            "metrics": [computed, population, unavailable],
        }});
        let card = qualification_card(metadata.clone(), &envelope, "report-hash").unwrap();
        assert_eq!(card["assessments"], json!([population]));
        assert_eq!(card["sources"][0]["assessments"], json!([unavailable]));
        assert_eq!(card["sources"][1]["assessments"], json!([computed]));
        assert_eq!(card["qualification"]["status"], "partial");
        assert_eq!(card["provenance"]["preflight_stdout_sha256"], "report-hash");

        envelope["report"]["metrics"][0]["source_id"] = json!("foreign");
        assert!(qualification_card(metadata, &envelope, "report-hash").is_err());
    }

    #[test]
    fn writes_a_new_json_file_without_clobbering_existing_files() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("card.json");
        let card = json!({"dataset_id": "example"});
        write(&path, &card).unwrap();
        assert!(write(&path, &json!({"dataset_id": "other"})).is_err());
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), card);
    }
}

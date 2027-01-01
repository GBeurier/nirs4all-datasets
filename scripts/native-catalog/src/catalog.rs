// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Verify the descriptor dictionary and the two independent catalog views.
use super::{array, invalid, object, read, string, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

fn text_hash(bytes: &[u8]) -> Result<Value> {
    let text = std::str::from_utf8(bytes)?.replace("\r\n", "\n");
    Ok(json!(hex::encode(Sha256::digest(text))))
}

fn check_qualification(
    root: &Path,
    id: &str,
    row: &Value,
    source: &[u8],
    edition: Option<&Value>,
) -> Result<()> {
    let fail = || {
        invalid(format!(
            "{id}: stale or inconsistent qualification evidence"
        ))
    };
    let load = |name: &str| -> Result<(Value, Vec<u8>)> {
        let path = format!("datasets/{id}/{name}.json");
        if root.join(&path).try_exists()? {
            read(root, &path)
        } else {
            Ok((Value::Null, Vec::new()))
        }
    };
    let (card, card_bytes) = load("card")?;
    let (manifest, manifest_bytes) = load("manifest")?;
    let integrity = &card["integrity"];
    if row["is_stale"] != false
        || row["has_card"] != card.is_object()
        || row["has_manifest"] != manifest.is_object()
        || row.get("n_samples") != Some(&card["alignment"]["n_samples"])
        || row["card_protocol"] != card["protocol_version"]
        || (card.is_object() && card["identity"]["id"] != id)
        || (manifest.is_object() && manifest["dataset_id"] != id)
    {
        return Err(fail().into());
    }
    for key in ["processing_hash", "metadata_hash"] {
        let hash = string(&row[key])?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(fail().into());
        }
    }
    if let Some(edition) = edition {
        let manifest_hash = if manifest.is_object() {
            text_hash(&manifest_bytes)?
        } else {
            Value::Null
        };
        if !card.is_object()
            || row["qualification"]
                != json!({
                    "status": "reviewed_historical",
                    "processing_hash": integrity["processing_hash"],
                    "metadata_hash": integrity["metadata_hash"],
                })
            || *edition
                != json!({
                    "descriptor_sha256": text_hash(source)?,
                    "processing_hash": row["processing_hash"],
                    "metadata_hash": row["metadata_hash"],
                    "card_sha256": text_hash(&card_bytes)?,
                    "manifest_sha256": manifest_hash,
                    "qualification_processing_hash": integrity["processing_hash"],
                    "qualification_metadata_hash": integrity["metadata_hash"],
                    "n_samples": row["n_samples"],
                })
            || (manifest.is_object() && manifest["processing_hash"] != integrity["processing_hash"])
        {
            return Err(fail().into());
        }
    } else if row.get("qualification").is_some()
        || (card.is_object()
            && (integrity["processing_hash"] != row["processing_hash"]
                || integrity["metadata_hash"] != row["metadata_hash"]))
        || (manifest.is_object() && manifest["processing_hash"] != row["processing_hash"])
    {
        return Err(fail().into());
    }
    Ok(())
}

pub fn check(root: &Path, index: &Value) -> Result<()> {
    let dir = root.join("catalog/datasets");
    let (editions, _) = read(root, "catalog/reviewed-editions.json")?;
    let editions = object(&editions)?;
    let bank: Value = yaml_serde::from_slice(&fs::read(dir.with_extension("yaml"))?)?;
    let domains: Value =
        yaml_serde::from_slice(&fs::read(root.join("catalog/application_domains.yaml"))?)?;
    let assignments = object(&domains["datasets"])?;
    let entries = object(&index["datasets"])?;
    let names = fs::read_dir(&dir)?
        .map(|entry| Ok(entry?.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    let files = names
        .iter()
        .filter(|p| p.extension().is_some_and(|s| s == "yaml"))
        .filter_map(|p| p.file_stem()?.to_str())
        .collect::<BTreeSet<_>>();
    let mut ids = BTreeSet::new();
    let mut n_targets = 0;
    let mut n_sources = 0;
    let mut unknown_samples = 0;
    let mut total_samples = 0u64;
    for row in array(&bank["datasets"])? {
        let id = string(&row["id"])?;
        if !ids.insert(id) || !files.contains(id) || !entries.contains_key(id) {
            return Err(invalid(format!("Unexpected or duplicate entry {id}")).into());
        }
        if !assignments.contains_key(id)
            || assignments[id]["primary"] != row["application_domain"]
            || !array(&domains["domains"])?.contains(&row["application_domain"])
        {
            return Err(invalid(format!(
                "Missing or inconsistent application domain for {id}"
            ))
            .into());
        }
        let entry = &entries[id];
        let descriptor = &entry["descriptor"];
        let bytes = fs::read(dir.join(format!("{id}.yaml")))?;
        let source: Value = yaml_serde::from_slice(&bytes)?;
        check_qualification(root, id, row, &bytes, editions.get(id))?;
        if row["n_samples"].is_null() {
            unknown_samples += 1;
        } else {
            total_samples = total_samples
                .checked_add(
                    row["n_samples"]
                        .as_u64()
                        .ok_or_else(|| invalid(format!("Invalid sample count for {id}")))?,
                )
                .ok_or_else(|| invalid("Catalog sample count overflow"))?;
        }
        for key in ["id", "name", "tier", "domain", "description", "citation"] {
            if source[key] != descriptor[key] {
                return Err(invalid(format!("{id} differs from its descriptor at {key}")).into());
            }
        }
        for (collection, keys) in [
            (
                "variables",
                &[
                    "name",
                    "type",
                    "role",
                    "unit",
                    "semantic_role",
                    "original_name",
                    "equivalent_to",
                    "derived_from",
                ][..],
            ),
            (
                "sources",
                &[
                    "source_id",
                    "n_variables",
                    "n_observations",
                    "axis_unit",
                    "signal_type",
                ][..],
            ),
        ] {
            let fields = source[collection]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default();
            let projected = array(&descriptor[collection])?;
            if fields.len() != projected.len() {
                return Err(invalid(format!("{id} has a different number of {collection}")).into());
            }
            for (field, stored) in fields.iter().zip(projected) {
                for &key in keys {
                    let default = match key {
                        "derived_from" => json!([]),
                        "axis_unit" => json!("none"),
                        "signal_type" => json!("auto"),
                        _ => Value::Null,
                    };
                    if field.get(key).unwrap_or(&default) != stored.get(key).unwrap_or(&default) {
                        return Err(invalid(format!("{id} differs at {collection}.{key}")).into());
                    }
                }
            }
        }
        let sources = array(&descriptor["sources"])?;
        let targets = array(&descriptor["variables"])?
            .iter()
            .filter(|v| v["role"] == "target")
            .map(|v| &v["name"])
            .collect::<Vec<_>>();
        n_targets += targets.len();
        n_sources += sources.len();
        if source["versions"]["content"] != descriptor["versions"]["content"]
            || row["name"] != descriptor["name"]
            || row["tier"] != descriptor["tier"]
            || row["tier"] != entry["tier"]
            || row["content_version"] != descriptor["versions"]["content"]
            || row["n_sources"] != sources.len()
            || row["n_targets"] != targets.len()
            || row["targets"] != json!(targets)
            || row["source_ids"]
                != json!(sources.iter().map(|s| &s["source_id"]).collect::<Vec<_>>())
        {
            return Err(invalid(format!("Catalog row disagrees with {id}")).into());
        }
    }
    if editions.keys().any(|id| !ids.contains(id.as_str()))
        || assignments.len() != ids.len()
        || ids != files
        || entries.len() != ids.len()
        || index["n_datasets"] != ids.len()
        || bank["n_datasets"] != ids.len()
        || bank["summary"]["n_datasets"] != ids.len()
        || bank["summary"]["n_stale"] != 0
        || bank["summary"]["n_unknown_sample_identity"] != unknown_samples
        || bank["summary"]["samples"]["total"] != total_samples
        || bank["summary"]["total_targets"] != n_targets
        || bank["summary"]["total_sources"] != n_sources
    {
        return Err(invalid("Catalog inventory or totals are stale").into());
    }
    Ok(())
}

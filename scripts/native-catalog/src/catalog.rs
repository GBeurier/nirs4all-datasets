// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Verify the descriptor dictionary and the two independent catalog views.
use super::{array, invalid, object, string, Result};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};

pub fn check(root: &Path, index: &Value) -> Result<()> {
    let dir = root.join("catalog/datasets");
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
        let source: Value = yaml_serde::from_slice(&fs::read(dir.join(format!("{id}.yaml")))?)?;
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
                    if key == "derived_from"
                        && field[key].as_array().is_some_and(Vec::is_empty)
                        && stored[key].is_null()
                    {
                        continue;
                    }
                    if field.get(key).is_some_and(|value| *value != stored[key]) {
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
    if assignments.len() != ids.len()
        || ids != files
        || entries.len() != ids.len()
        || index["n_datasets"] != ids.len()
        || bank["n_datasets"] != ids.len()
        || bank["summary"]["n_datasets"] != ids.len()
        || bank["summary"]["total_targets"] != n_targets
        || bank["summary"]["total_sources"] != n_sources
    {
        return Err(invalid("Catalog inventory or totals are stale").into());
    }
    Ok(())
}

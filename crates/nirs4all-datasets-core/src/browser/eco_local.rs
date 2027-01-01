// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Offline declarations for nonpublic EcoSIS catalog entries.

use std::sync::OnceLock;

use serde_json::{json, Value};

use super::{
    local_descriptor, prepare_declared_table, provenance, reason_table, refuse, resources,
    BrowserFile, BrowserPrepared,
};
use crate::error::Result;

pub(super) const PROFILE: &str = "local-ecosis-original-v1";

fn declarations() -> &'static Value {
    static DECLARATIONS: OnceLock<Value> = OnceLock::new();
    DECLARATIONS.get_or_init(|| {
        serde_json::from_str(include_str!("eco_local.json"))
            .expect("checked local EcoSIS declarations")
    })
}

/// Only explicitly documented, field-specific missing codes are masked.
pub(crate) fn target_value<'a>(id: &str, name: &str, text: &'a str) -> &'a str {
    let Some(codes) = declarations()
        .get(id)
        .and_then(|d| d["source_sentinels"].get(name))
        .and_then(Value::as_array)
    else {
        return text;
    };
    if text
        .trim()
        .parse::<f64>()
        .is_ok_and(|v| codes.iter().any(|c| c.as_f64() == Some(v)))
    {
        ""
    } else {
        text
    }
}

pub(super) fn plan(dataset_id: &str, source_id: &str) -> Option<Result<Value>> {
    let declaration = declarations().get(dataset_id)?;
    Some((|| {
        let mut descriptor = local_descriptor(dataset_id)
            .ok_or_else(|| refuse(format!("{dataset_id}: missing local dataset descriptor")))?
            .clone();
        let recipe = &declaration["recipe"];
        let generated_identity = recipe["generated_observation_identity"] == true;
        let catalog_ids = descriptor["ids"].clone();
        let catalog_alignment = descriptor["alignment_level"].clone();
        if generated_identity {
            descriptor["ids"]["sample_id_available"] = json!(false);
            descriptor["alignment_level"] = json!("observation");
        }
        if descriptor["splits"]
            .as_array()
            .is_some_and(|splits| splits.iter().any(|split| split["path"].is_string()))
        {
            return Err(refuse(format!(
                "{dataset_id}: the local EcoSIS recipe does not project the declared partitions"
            )));
        }
        let source = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["source_id"] == source_id)
            .ok_or_else(|| refuse(format!("{dataset_id}: unknown source {source_id:?}")))?;
        if let Some(reason) = reason_table(&descriptor, source, recipe) {
            return Err(refuse(format!("{dataset_id}/{source_id}: {reason}")));
        }
        let mut proof = provenance(&descriptor);
        proof["profile"] = json!(PROFILE);
        proof["acquisition"] = json!("caller-supplied-local-original");
        proof["source_evidence"] = declaration["evidence"].clone();
        if let Some(sentinels) = declaration.get("source_sentinels") {
            proof["source_sentinels"] = sentinels.clone();
            proof["sentinel_policy"] = json!("mask-declared-target-codes");
        }
        if dataset_id == "ecosis_leaf_traits_compilation_reflectance_nirs" {
            proof["target_mask_policy"] = json!({"reason":"original field-specific source sentinels",
                "scope":"pinned original CSV", "historical_conflict_mask_applied":false,
                "identity_limit":"Original observation ordinals have no registered mapping to the reviewed historical observation hashes."});
        }
        if generated_identity {
            proof["identity_policy"] = json!("observation-ordinal-only");
            proof["catalog_declared_ids"] = catalog_ids;
            proof["catalog_declared_alignment_level"] = catalog_alignment;
        }
        Ok(json!({
            "schema": PROFILE,
            "access": "local_only",
            "dataset_id": dataset_id,
            "source_id": source_id,
            "descriptor": descriptor,
            "resources": resources(recipe),
            "provenance": proof,
        }))
    })())
}

pub(super) fn prepare(
    dataset_id: &str,
    source_id: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let recipe = &declarations()[dataset_id]["recipe"];
    let prepared = prepare_declared_table(dataset_id, source_id, plan, recipe, files)?;
    if recipe["sha256"].is_null() {
        let expected = plan["descriptor"]["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["source_id"] == source_id)
            .and_then(|source| source["n_observations"].as_u64());
        if prepared.provenance["n_observations"].as_u64() != expected {
            return Err(refuse(format!(
                "{dataset_id}/{source_id}: original observation count differs from the declared source"
            )));
        }
    }
    Ok(prepared)
}

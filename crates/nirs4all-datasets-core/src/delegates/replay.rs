// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Author-file recipes for local editions that also have a canonical snapshot.
use super::{fermentation, invalid, verify, BrowserFile, BrowserPrepared, Result};
use crate::browser::local_editions;
use serde_json::{json, Value};

pub(crate) const PROFILE: &str = "nirs4all.datasets.local-replay.v1";

pub(crate) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let entry = local_editions().get(id)?;
    let originals = entry.get("originals")?;
    let d = &entry["descriptor"];
    let Some(block) = d["sources"]
        .as_array()?
        .iter()
        .find(|s| s["source_id"] == source)
    else {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    };
    Some(Ok(json!({
        "schema":PROFILE,"dataset_id":id,"source_id":source,"source":block,
        "resources":originals["resources"],"access":"local_only",
        "provenance":{"profile":PROFILE, "recipe":originals["recipe"], "dataset_id":id,
            "dataset_version":d["versions"]["content"], "owner_version":env!("CARGO_PKG_VERSION"),
            "acquisition":"local", "representation":"original-source-tables","canonical_identity_claimed":false}
    })))
}

pub(crate) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let d = &local_editions()[id]["descriptor"];
    verify(files, plan["resources"].as_array().unwrap())?;
    let mut proof = plan["provenance"].clone();
    let block = match plan["provenance"]["recipe"].as_str() {
        Some("dmaps") => super::dmaps::project(id, source, files, d)?,
        Some("qib") => super::qib::project(id, source, files, d)?,
        Some("urban") => super::urban::project(id, source, files, d)?,
        Some("raman-partitions") => fermentation::project(id, files, d)?,
        Some("paired-tables") => super::paired_tables::project(
            id,
            source,
            d["sources"]
                .as_array()
                .unwrap()
                .iter()
                .position(|v| v["source_id"] == source)
                .unwrap(),
            files,
            &mut proof,
        )?,
        Some("ossl") if super::ossl::supports(id) => {
            super::ossl::project_source(id, source, files)?
        }
        Some("sg-library") => super::sg_library::project(id, source, &files[0], d)?,
        _ => return Err(invalid(format!("{id}: missing original recipe"))),
    };
    let declared = &plan["source"];
    if declared["n_observations"] != block.x.len() as u64
        || declared["n_variables"] != block.axis.len() as u64
        || declared["name"] != block.name
    {
        return Err(invalid(format!(
            "{id}/{source}: unexpected source name or dimensions"
        )));
    }
    let variables: Vec<_> = d["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["role"] == "target")
        .collect();
    let tables = block.tables(source, &json!({"variables":variables}))?;
    proof["downloads"] = plan["resources"].clone();
    let contract = json!({"source":declared, "identity":{"sample_status":if d["ids"]["sample_id_available"]==true{"available"}else{"unavailable"},
        "identity":"column","preserve_sample_tokens":true,"columns":["sample_id"],"target_review":["local_reader"]}});
    crate::standard::project_with_contract(id, source, &tables, proof, d, &contract)
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Filesystem-free origin recipes. The host transports declared original bytes;
//! IO reads tables and materializes the declared roles, identity and masks.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use nirs4all_io_core::materialize::frame::{Cell, Frame};
use nirs4all_io_core::materialize::join::join_tables;
use nirs4all_io_core::materialize::loaders::read_table_bytes;
use nirs4all_io_core::spec::dataset_spec::LoadingParams;
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::error::{Error, Result};
use crate::hash::sha256_hex_bytes;

const METADATA: &str = include_str!("browser_origin_metadata.json");
const PROFILE: &str = "public-single-table-v1";

/// Named original or prepared bytes, with no filesystem or network authority.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BrowserFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Inputs to the existing IO in-memory assembler; no inferred dataset policy.
#[derive(Debug, Serialize)]
pub struct BrowserPrepared {
    pub files: Vec<BrowserFile>,
    pub record_sets: Vec<Value>,
    pub spec: Value,
    pub provenance: Value,
}

pub(crate) fn metadata() -> &'static Value {
    static VALUE: OnceLock<Value> = OnceLock::new();
    VALUE.get_or_init(|| serde_json::from_str(METADATA).expect("generated public origin metadata"))
}

fn refuse(message: impl Into<String>) -> Error {
    Error::NotFetchable(message.into())
}

fn provenance(descriptor: &Value) -> Value {
    json!({"owner_version": env!("CARGO_PKG_VERSION"), "profile": PROFILE,
           "index_sha256": metadata()["index_sha256"], "recipes_sha256": metadata()["recipes_sha256"],
           "ids": descriptor["ids"], "alignment_level": descriptor["alignment_level"],
           "representation": "original-source-tables", "canonical_identity_claimed": false})
}

fn reason(entry: &Value, recipe: Option<&Value>) -> Option<String> {
    let descriptor = &entry["descriptor"];
    let routes = entry["retrieval"]["routes"].as_array();
    if !routes.is_some_and(|routes| {
        routes.iter().any(|route| {
            route["id"] == "public_origin_recipe"
                && route["access"] == "open"
                && route["automated_download_allowed"] == true
        })
    }) {
        return Some(format!("The declared retrieval policy does not admit automatic public-origin acquisition. See {}",origin(entry)));
    }
    let Some(recipe) = recipe else {
        let delegate = routes
            .and_then(|r| r.first())
            .and_then(|r| r["locator"].as_str())
            .unwrap_or("unknown");
        return Some(format!(
            "The declared recipe {delegate} is not implemented by browser profile {PROFILE}"
        ));
    };
    let workbook = recipe["reference_sheet"].is_string();
    if !workbook && descriptor["sources"].as_array().map_or(0, Vec::len) != 1 {
        return Some(format!("{PROFILE} requires one declared spectral source; multimodal recipes retain their native path"));
    }
    if descriptor["splits"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|r| r["path"].is_string()))
    {
        return Some(format!(
            "{PROFILE} does not yet project the declared native partition metadata"
        ));
    }
    let allowed = [
        "reference_sheet",
        "sha256",
        "size",
        "url",
        "filename",
        "resource_id",
        "sample_column",
        "metadata_columns",
        "target_columns",
        "target_maps",
        "axis_columns",
        "child",
        "join",
        "joins",
        "filter_notnull",
        "drop_empty_spectra",
        "metadata_constants",
        "metadata_prefix_count",
        "generated_observation_identity",
        "observation_id_width",
    ];
    if let Some(key) = recipe
        .as_object()
        .unwrap()
        .keys()
        .find(|key| !allowed.contains(&key.as_str()))
    {
        return Some(format!(
            "{PROFILE} does not implement the declared recipe operation {key:?}"
        ));
    }
    for join in joins(recipe) {
        let allowed = [
            "url",
            "filename",
            "resource_id",
            "size",
            "sha256",
            "on",
            "allow_unmatched",
            "rename",
        ];
        if let Some(key) = join
            .as_object()
            .unwrap()
            .keys()
            .find(|key| !allowed.contains(&key.as_str()))
        {
            return Some(format!(
                "{PROFILE} does not implement the declared join operation {key:?}"
            ));
        }
    }
    let source = &descriptor["sources"][0];
    if source["axis_min"].as_f64().is_none() || source["axis_max"].as_f64().is_none() {
        return Some("The recipe needs an explicit original spectral axis range".into());
    }
    if !matches!(source["axis_unit"].as_str(), Some("nm" | "cm-1" | "index")) {
        return Some("The declared axis unit is not supported by this browser profile".into());
    }
    if descriptor["ids"]["sample_id_available"] == true
        && recipe["sample_column"].as_str().is_none()
        && recipe["generated_observation_identity"] != true
    {
        return Some("The descriptor declares sample identity but the recipe names no original sample column".into());
    }
    let mut output_names = HashSet::from(["observation_id", "sample_id"]);
    let target_names = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|variable| variable["role"] == "target")
        .filter_map(|variable| variable["name"].as_str());
    for name in target_names
        .chain(
            recipe["metadata_columns"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str),
        )
        .chain(
            recipe["metadata_constants"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str),
        )
    {
        if !output_names.insert(name) {
            return Some(format!("{PROFILE} cannot represent the declared target/metadata output-name collision {name:?} in one table"));
        }
    }
    None
}

fn resource(recipe: &Value) -> Value {
    // Only original checksums belong here. Never reuse historical canonical
    // hashes or label the observed hash as an expected origin checksum.
    json!({"id": recipe.get("resource_id").unwrap_or(&recipe["filename"]), "name": recipe["filename"], "url": recipe["url"],
           "sha256": recipe["sha256"], "size_bytes": recipe["size"]})
}

fn joins(recipe: &Value) -> &[Value] {
    recipe["joins"]
        .as_array()
        .map(Vec::as_slice)
        .or_else(|| recipe.get("join").map(std::slice::from_ref))
        .unwrap_or_default()
}

fn resources(recipe: &Value) -> Vec<Value> {
    std::iter::once(recipe)
        .chain(joins(recipe))
        .map(resource)
        .collect()
}

/// A ready-to-use raw retrieval request, independent of preparation support.
/// Only explicitly open routes can enter the generated inventory.
pub fn original_request(id: &str) -> Result<Value> {
    let entry = metadata()["datasets"]
        .get(id)
        .ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let route = &entry["retrieval"]["routes"][0];
    if route["access"] != "open" || route["automated_download_allowed"] != true {
        return Err(refuse(format!(
            "{id}: manual access required at {}",
            origin(entry)
        )));
    }
    let manifest = &metadata()["original_manifests"][id];
    let files = manifest["files"].as_array().ok_or_else(|| {
        refuse(format!(
            "{id}: no static original manifest, see {}",
            origin(entry)
        ))
    })?;
    let resources = files.iter().enumerate().map(|(i, file)| {
        let selector = if file["url"].is_string() {
            json!({"kind":"direct_url","value":file["url"]})
        } else {
            json!({"kind":"api_file_name","value":file["name"]})
        };
        json!({"id":format!("original_{}", i+1), "file_name":file["name"], "sha256":file["sha256"],
            "size":file["size"], "required":true, "selector":selector})
    }).collect::<Vec<_>>();
    Ok(
        json!({"dataset_id":id, "route":{"id":"public-originals-v1", "method":"raw_retrieve",
        "access":"open", "provider":manifest["provider"], "locator":manifest["locator"], "resources":resources}}),
    )
}

fn origin(entry: &Value) -> String {
    let locator = entry["descriptor"]["origin_sources"][0]["locator"]
        .as_str()
        .unwrap_or_default();
    if locator.starts_with("10.") {
        format!("https://doi.org/{locator}")
    } else {
        locator.into()
    }
}

/// Public metadata and explicit per-source applicability, embedded by the owner.
pub fn browser_catalog() -> Value {
    let datasets = metadata()["datasets"].as_object().unwrap().iter().map(|(id, entry)| {
        let descriptor = &entry["descriptor"];
        let recipe = metadata()["table_recipes"].get(id);
        let reason = reason(entry, recipe);
        let sources = descriptor["sources"].as_array().unwrap().iter().map(|source| {
            let mut value = json!({"id": source["source_id"], "name": source["name"],
                "status": if reason.is_none() {"supported"} else {"unsupported"},
                "resources": if reason.is_none() {resources(recipe.unwrap())} else {vec![]}});
            if let Some(reason) = &reason { value["reason"] = Value::String(reason.clone()); }
            value
        }).collect::<Vec<_>>();
        json!({"id": id, "name": descriptor["name"], "tier": "public",
               "origin":origin(entry), "access":entry["retrieval"]["routes"][0]["access"],
               "original_request":original_request(id).ok(),
               "license": descriptor["governance"]["license"], "description": descriptor["description"], "sources": sources})
    }).collect::<Vec<_>>();
    json!({"schema": "nirs4all.datasets.public-origin-catalog.v1", "datasets": datasets,
           "provenance": provenance(&Value::Null)})
}

/// Resolve one declared source to original resources and the exact owner recipe.
pub fn resolve_browser_plan(dataset_id: &str, source_id: &str) -> Result<Value> {
    let entry = metadata()["datasets"]
        .get(dataset_id)
        .ok_or_else(|| Error::UnknownDataset(dataset_id.into()))?;
    let descriptor = &entry["descriptor"];
    if !descriptor["sources"]
        .as_array()
        .unwrap()
        .iter()
        .any(|source| source["source_id"] == source_id)
    {
        return Err(refuse(format!(
            "{dataset_id}: unknown source {source_id:?}"
        )));
    }
    let recipe = metadata()["table_recipes"].get(dataset_id);
    if let Some(reason) = reason(entry, recipe) {
        return Err(refuse(format!("{dataset_id}/{source_id}: {reason}")));
    }
    let mut descriptor = descriptor.clone();
    if recipe.unwrap()["generated_observation_identity"] == true {
        // The existing native recipe deliberately uses one observation per scan,
        // not the repeated upstream layer UUID. This is a profile descriptor;
        // the distributable index and existing resolve output are unchanged.
        descriptor["ids"]["sample_id_available"] = json!(false);
        descriptor["alignment_level"] = json!("observation");
    }
    let mut proof = provenance(&descriptor);
    if !joins(recipe.unwrap()).is_empty() {
        proof["profile"] = json!("public-joined-table-v1");
    }
    if recipe.unwrap()["reference_sheet"].is_string() {
        proof["profile"] = json!("public-reference-workbook-v1");
        proof["documented_splits"] = descriptor["splits"].clone();
    }
    if recipe.unwrap()["generated_observation_identity"] == true {
        proof["identity_policy"] = json!("owner-recipe-generated-observation");
        proof["catalog_declared_ids"] = entry["descriptor"]["ids"].clone();
        proof["catalog_declared_alignment_level"] = entry["descriptor"]["alignment_level"].clone();
    } else if descriptor["ids"]["sample_id_available"] == false {
        proof["identity_policy"] = json!("descriptor-declares-no-sample-identity");
        proof["recipe_sample_column"] = recipe.unwrap()["sample_column"].clone();
    }
    Ok(
        json!({"schema": "nirs4all.datasets.public-origin-plan.v1", "dataset_id": dataset_id,
              "source_id": source_id, "descriptor": descriptor, "resources": resources(recipe.unwrap()),
              "provenance": proof}),
    )
}

fn cell_is_missing(cell: &Cell) -> bool {
    matches!(cell, Cell::Na) || matches!(cell, Cell::Float(value) if value.is_nan())
}

fn cell_value(cell: &Cell) -> Value {
    match cell {
        Cell::Bool(value) => Value::Bool(*value),
        Cell::Int(value) => Value::from(*value),
        Cell::Float(value) => Value::from(*value),
        Cell::Str(value) => Value::from(value.clone()),
        Cell::Na => Value::Null,
    }
}

fn csv_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        other => other.to_string(),
    }
}

fn metadata_alias(name: &str) -> String {
    // Other._zenodo: re.sub(r"[^A-Za-z0-9_]+", "_", name).strip("_").
    let mut value = String::new();
    let mut invalid_run = false;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            value.push(character);
            invalid_run = false;
        } else if !invalid_run {
            value.push('_');
            invalid_run = true;
        }
    }
    value.trim_matches('_').to_string()
}

/// Keep recipe-owned aliases and the original metadata labels. IO owns matching,
/// cardinality and producing a left-aligned frame with missing lookup cells.
fn join_lookup(
    left: &Frame,
    mut right: Frame,
    primary: &str,
    join: &Value,
) -> Result<(Frame, Value)> {
    let filename = join["filename"].as_str().unwrap();
    let key = join["on"].as_str().unwrap().to_string();
    let keys = std::slice::from_ref(&key);
    if let Some(aliases) = join["rename"].as_object() {
        for (original, alias) in aliases {
            let alias = alias.as_str().unwrap();
            let mut column = right.column(original).cloned().ok_or_else(|| {
                refuse(format!("{filename}: missing declared column {original:?}"))
            })?;
            if right.has_column(alias) {
                return Err(refuse(format!(
                    "{filename}: duplicate lookup alias {alias:?}"
                )));
            }
            column.name = alias.into();
            right.columns.push(column);
        }
    }
    if right
        .column(&key)
        .is_some_and(|column| column.values.iter().any(cell_is_missing))
    {
        return Err(refuse(format!("{filename}: missing lookup key {key:?}")));
    }
    let stem = Path::new(filename).file_stem().unwrap().to_str().unwrap();
    let mut names = HashSet::new();
    for column in &mut right.columns {
        if column.name != key && left.has_column(&column.name) {
            column.name = format!("raw_{stem}_{}", column.name);
        }
        if !names.insert(column.name.clone())
            || (column.name != key && left.has_column(&column.name))
        {
            return Err(refuse(format!(
                "{filename}: conflicting lookup column {:?}",
                column.name
            )));
        }
    }
    let coverage = if join["allow_unmatched"] == true {
        Coverage::Warn
    } else {
        Coverage::Complete
    };
    let (mut joined, audit) = join_tables(
        left,
        &right,
        keys,
        keys,
        Cardinality::ManyToOne,
        coverage,
        primary,
        filename,
    )
    .map_err(|error| refuse(format!("{filename}: {error}")))?;
    // The recipe strips string payloads after matching on the original keys.
    // The existing spectral sample key is also trimmed by the host recipe.
    for column in &mut joined.columns {
        if names.contains(&column.name) {
            for cell in &mut column.values {
                if let Cell::Str(value) = cell {
                    *value = value.trim().to_owned();
                }
            }
        }
    }
    let audit = json!({
        "name": filename, "key": key, "cardinality": "many_to_one",
        "allow_unmatched": join["allow_unmatched"] == true,
        "matched_observations": audit.n_matched, "unmatched_observations": audit.n_left - audit.n_matched,
    });
    Ok((joined, audit))
}

fn read_original_csv(
    input: &BrowserFile,
    params: &LoadingParams,
) -> Result<(Frame, HashSet<Vec<u8>>)> {
    // EcoSIS declares UTF-8 for these CSVs. Refuse rather than accepting the
    // loader's generic Latin-1 fallback and matching changed sample labels.
    std::str::from_utf8(&input.bytes).map_err(|error| {
        refuse(format!(
            "{}: invalid UTF-8 original CSV: {error}",
            input.name
        ))
    })?;
    // IO owns table parsing. Inspect the literal header before IO disambiguates
    // duplicates, since a second "400" might appear to be a real 400.1 band.
    let mut reader = csv::Reader::from_reader(input.bytes.as_slice());
    let mut seen = HashSet::new();
    let mut repeated = HashSet::new();
    for header in reader.byte_headers().map_err(|e| refuse(e.to_string()))? {
        if !seen.insert(header) {
            repeated.insert(header.to_vec());
        }
    }
    let frame = read_table_bytes(&input.bytes, params).map_err(|e| {
        refuse(format!(
            "{}: IO could not read the original table: {e}",
            input.name
        ))
    })?;
    Ok((frame, repeated))
}

/// Prepare a supported origin table in memory, applying its declared row policy.
///
/// IO owns CSV parsing and the subsequent materialization. This owner projects
/// the existing source recipe's names, target maps and identity declarations.
pub fn prepare_browser_dataset(plan: &Value, files: &[BrowserFile]) -> Result<BrowserPrepared> {
    let dataset_id = plan["dataset_id"]
        .as_str()
        .ok_or_else(|| refuse("Plan needs dataset_id"))?;
    let source_id = plan["source_id"]
        .as_str()
        .ok_or_else(|| refuse("Plan needs source_id"))?;
    if *plan != resolve_browser_plan(dataset_id, source_id)? {
        return Err(refuse(format!(
            "{dataset_id}: the owner acquisition plan was modified"
        )));
    }
    let recipe = &metadata()["table_recipes"][dataset_id];
    let declared = plan["resources"].as_array().unwrap();
    let by_name: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect();
    if files.len() != declared.len()
        || by_name.len() != files.len()
        || !declared
            .iter()
            .all(|resource| by_name.contains_key(resource["name"].as_str().unwrap()))
    {
        return Err(refuse(format!(
            "{dataset_id}: expected exactly the declared original resources"
        )));
    }
    let mut downloads = Vec::new();
    for resource in declared {
        let name = resource["name"].as_str().unwrap();
        let file = by_name[name];
        let digest = sha256_hex_bytes(&file.bytes);
        let pinned = resource["sha256"].as_str();
        if let Some(expected) = pinned {
            if expected != digest {
                return Err(Error::ChecksumMismatch {
                    name: name.into(),
                    expected: expected.into(),
                    actual: digest,
                });
            }
        }
        if resource["size_bytes"]
            .as_u64()
            .is_some_and(|size| size != file.bytes.len() as u64)
        {
            return Err(refuse(format!("{name}: original size mismatch")));
        }
        downloads.push(
            json!({"name": name, "url": resource["url"], "sha256": digest,
            "size_bytes": file.bytes.len(), "expected_sha256": pinned,
            "integrity": if pinned.is_some() {"verified"} else {"observed-unpinned"}}),
        );
    }
    let params = LoadingParams::from_value(Some(
        &json!({"delimiter": ",", "has_header": true, "na": {"policy": "ignore"}}),
    ))
    .map_err(|error| refuse(error.to_string()))?;
    let descriptor = &plan["descriptor"];
    let source = descriptor["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["source_id"] == source_id)
        .unwrap();
    let filename = recipe["filename"].as_str().unwrap();
    let primary = by_name[filename];
    let (mut frame, repeated_headers) = if recipe["reference_sheet"].is_string() {
        (
            crate::workbook::joined_table(&primary.bytes, recipe, source, &params)?,
            HashSet::new(),
        )
    } else {
        read_original_csv(primary, &params)?
    };
    let original_rows = frame.n_rows;
    let mut join_audits = Vec::new();
    if !joins(recipe).is_empty() && !repeated_headers.is_empty() {
        return Err(refuse(format!(
            "{filename}: joined source contains duplicate original headers"
        )));
    }
    for join in joins(recipe) {
        let name = join["filename"].as_str().unwrap();
        let (lookup, duplicate_headers) = read_original_csv(by_name[name], &params)?;
        if !duplicate_headers.is_empty() {
            return Err(refuse(format!(
                "{name}: lookup contains duplicate original headers"
            )));
        }
        let (joined, audit) = join_lookup(&frame, lookup, filename, join)?;
        frame = joined;
        join_audits.push(audit);
    }
    if let Some(name) = recipe["filter_notnull"].as_str() {
        let values = &frame
            .column(name)
            .ok_or_else(|| refuse(format!("{dataset_id}: missing filter column {name:?}")))?
            .values;
        let mask: Vec<_> = values.iter().map(|cell| !cell_is_missing(cell)).collect();
        frame = frame.mask_rows(&mask);
    }
    for column in &frame.columns {
        if column
            .values
            .iter()
            .any(|cell| matches!(cell, Cell::Float(value) if value.is_infinite()))
        {
            return Err(refuse(format!(
                "{dataset_id}: nonfinite observed value in original column {:?}",
                column.name
            )));
        }
    }

    let axis_min = source["axis_min"].as_f64().unwrap();
    let axis_max = source["axis_max"].as_f64().unwrap();
    let aliases = recipe["axis_columns"].as_object();
    if let Some(declared) = aliases {
        if declared.len() != source["n_variables"].as_u64().unwrap() as usize
            || !declared
                .values()
                .all(|raw| raw.as_str().is_some_and(|name| frame.has_column(name)))
        {
            return Err(refuse(format!(
                "{dataset_id}: original table does not match the declared axis columns"
            )));
        }
    }
    let mut axis = Vec::new();
    let mut coordinates = HashSet::new();
    for column in &frame.columns {
        let label = aliases
            .and_then(|aliases| {
                aliases
                    .iter()
                    .find(|(_, raw)| raw.as_str() == Some(&column.name))
                    .map(|(name, _)| name.as_str())
            })
            .unwrap_or(&column.name);
        let Ok(value) = label.parse::<f64>() else {
            continue;
        };
        if !(axis_min..=axis_max).contains(&value) {
            continue;
        }
        if aliases.is_some_and(|declared| {
            declared.get(label).and_then(Value::as_str) != Some(column.name.as_str())
        }) {
            return Err(refuse(format!(
                "{dataset_id}: unexpected column within the declared axis"
            )));
        }
        // Distinct spellings (including signed zero) may denote the same coordinate.
        let key = if value == 0.0 { 0 } else { value.to_bits() };
        if repeated_headers.contains(column.name.as_bytes()) || !coordinates.insert(key) {
            return Err(refuse(format!(
                "{dataset_id}: duplicate numeric axis coordinate {label}"
            )));
        }
        axis.push((label.to_string(), column.name.clone()));
    }
    if axis.len() != source["n_variables"].as_u64().unwrap() as usize {
        return Err(refuse(format!(
            "{dataset_id}: original table has {} declared-axis columns, expected {}",
            axis.len(),
            source["n_variables"]
        )));
    }
    if recipe["drop_empty_spectra"] == true {
        let mut mask = vec![false; frame.n_rows];
        for (_, name) in &axis {
            for (keep, cell) in mask.iter_mut().zip(&frame.column(name).unwrap().values) {
                *keep |= !cell_is_missing(cell);
            }
        }
        frame = frame.mask_rows(&mask);
    }
    if frame.n_rows == 0 {
        return Err(refuse(format!(
            "{dataset_id}: no observations remain for the declared source"
        )));
    }
    let mut metadata_columns = recipe["metadata_columns"].as_object().unwrap().clone();
    let mut prefix_aliases = Map::new();
    for column in frame
        .columns
        .iter()
        .take(recipe["metadata_prefix_count"].as_u64().unwrap_or(0) as usize)
    {
        let alias = metadata_alias(&column.name);
        if prefix_aliases
            .insert(alias.clone(), Value::String(column.name.clone()))
            .is_some()
        {
            return Err(refuse(format!(
                "{dataset_id}: original metadata header aliases collide at {alias:?}"
            )));
        }
        if !descriptor["variables"]
            .as_array()
            .unwrap()
            .iter()
            .any(|variable| variable["role"] == "target" && variable["name"] == alias)
        {
            metadata_columns.insert(alias, Value::String(column.name.clone()));
        }
    }
    let mut targets = Map::new();
    let numeric_targets = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|variable| variable["role"] == "target" && variable["type"] == "numeric")
        .filter_map(|variable| variable["name"].as_str())
        .collect::<HashSet<_>>();
    for variable in descriptor["variables"].as_array().unwrap() {
        if variable["role"] == "target" {
            let name = variable["name"].as_str().unwrap();
            let original = recipe["target_columns"]
                .get(name)
                .and_then(Value::as_str)
                .or_else(|| prefix_aliases.get(name).and_then(Value::as_str))
                .unwrap_or(name);
            targets.insert(name.to_string(), Value::String(original.to_string()));
        }
    }
    for original in targets
        .values()
        .chain(metadata_columns.values())
        .filter_map(Value::as_str)
    {
        if !frame.has_column(original) {
            return Err(refuse(format!(
                "{dataset_id}: original table is missing declared column {original:?}"
            )));
        }
    }
    let sample_column = recipe["sample_column"].as_str();
    if let Some(name) = sample_column {
        let column = frame.column(name).ok_or_else(|| {
            refuse(format!(
                "{dataset_id}: original table is missing sample column {name:?}"
            ))
        })?;
        if !joins(recipe).is_empty()
            || recipe["filter_notnull"].is_string()
            || recipe["drop_empty_spectra"] == true
        {
            if let Some(row) = column.values.iter().position(cell_is_missing) {
                return Err(refuse(format!(
                    "{dataset_id}: missing original sample identity at row {}",
                    row + 1
                )));
            }
        }
    }
    let mut metadata_names = vec!["observation_id".to_string(), "sample_id".to_string()];
    metadata_names.extend(metadata_columns.keys().cloned());
    let constants = recipe["metadata_constants"].as_object().unwrap();
    metadata_names.extend(constants.keys().cloned());
    let mut extra = Vec::new();
    for column in &frame.columns {
        if recipe["reference_sheet"].is_string() {
            // The mapping already accounts for the complete reference sheet, including original labels.
            continue;
        }
        // The native soil recipe already projected these to aliased Y/M.
        // Re-emitting them would leak unmarked copies of targets into metadata.
        if prefix_aliases
            .values()
            .any(|original| original.as_str() == Some(&column.name))
        {
            continue;
        }
        if axis.iter().any(|(_, original)| original == &column.name) {
            continue;
        }
        if targets.contains_key(&column.name) && recipe["target_maps"].get(&column.name).is_none() {
            continue;
        }
        let output = if metadata_names.contains(&column.name)
            || targets.contains_key(&column.name)
            || ["dataset_id", "observation_id", "sample_id"].contains(&column.name.as_str())
        {
            format!("raw_{}", column.name)
        } else {
            column.name.clone()
        };
        metadata_names.push(output.clone());
        extra.push((output, column.name.clone()));
    }
    let mut names = axis
        .iter()
        .map(|(label, _)| label.clone())
        .collect::<Vec<_>>();
    names.extend(targets.keys().cloned());
    names.extend(metadata_names.clone());
    if names.iter().collect::<HashSet<_>>().len() != names.len() {
        return Err(refuse(format!(
            "{dataset_id}: source declarations produce conflicting output column names"
        )));
    }
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer
        .write_record(&names)
        .map_err(|error| refuse(error.to_string()))?;
    for row in 0..frame.n_rows {
        let value = |name: &str| cell_value(&frame.column(name).unwrap().values[row]);
        let width = recipe["observation_id_width"].as_u64().unwrap_or(6) as usize;
        let observation = format!("{dataset_id}_{:0width$}", row + 1);
        let sample = if descriptor["ids"]["sample_id_available"] == true {
            let cell = &frame.column(sample_column.unwrap()).unwrap().values[row];
            if cell_value(cell).is_null() {
                return Err(refuse(format!(
                    "{dataset_id}: missing original sample identity at row {}",
                    row + 1
                )));
            }
            cell.to_str_scalar()
        } else {
            observation.clone()
        };
        let mut values = Vec::new();
        for (_, original) in &axis {
            let cell = &frame.column(original).unwrap().values[row];
            let raw = cell_value(cell);
            if !raw.is_null() {
                let number = cell.to_numeric();
                if !number.is_finite() {
                    return Err(refuse(format!("{dataset_id}: nonnumeric or nonfinite observed spectrum at row {}, column {original:?}", row + 1)));
                }
            }
            values.push(csv_cell(&raw));
        }
        for (name, original) in &targets {
            let raw = value(original.as_str().unwrap());
            let mapped = if raw.is_null() {
                Value::Null
            } else if let Some(map) = recipe["target_maps"].get(name) {
                map.get(csv_cell(&raw)).cloned().ok_or_else(|| {
                    refuse(format!(
                        "{dataset_id}: unknown original category in target {name:?} at row {}",
                        row + 1
                    ))
                })?
            } else {
                raw
            };
            if numeric_targets.contains(name.as_str()) && !mapped.is_null() {
                let numeric = match &mapped {
                    Value::Number(value) => value.as_f64().is_some_and(f64::is_finite),
                    Value::Bool(_) => true,
                    Value::String(value) => Cell::Str(value.clone()).to_numeric().is_finite(),
                    _ => false,
                };
                if !numeric {
                    return Err(refuse(format!("{dataset_id}: declared numeric target {name:?} has unsupported nonnumeric or censored content at row {}", row + 1)));
                }
            }
            values.push(csv_cell(&mapped));
        }
        let observation = if recipe["reference_sheet"].is_string() {
            sample.clone()
        } else {
            observation
        };
        values.extend([observation, sample]);
        values.extend(
            metadata_columns
                .values()
                .map(|name| csv_cell(&value(name.as_str().unwrap()))),
        );
        values.extend(constants.values().map(csv_cell));
        values.extend(extra.iter().map(|(_, name)| csv_cell(&value(name))));
        writer
            .write_record(&values)
            .map_err(|error| refuse(error.to_string()))?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|error| refuse(error.to_string()))?;
    let prepared_name = format!("{dataset_id}-{source_id}-origin.csv");
    let spec = json!({"name": dataset_id, "signal_type": source["signal_type"],
        "sample_index": {"by": "id", "key": "sample_id", "observation_id": "observation_id"},
        "params": {"delimiter": ",", "has_header": true, "header_unit": source["axis_unit"], "na": {"policy": "ignore"}},
        "sources": [{"id": source_id, "role": "mixed", "input": prepared_name,
            "columns": [{"role": "features", "select": axis.iter().map(|(label, _)| label).collect::<Vec<_>>()},
                        {"role": "targets", "select": targets.keys().collect::<Vec<_>>()},
                        {"role": "metadata", "select": metadata_names}]}]});
    nirs4all_io_core::spec::dataset_spec::DatasetSpec::from_value(&spec).map_err(|error| {
        refuse(format!(
            "{dataset_id}: invalid owner IO declaration: {error}"
        ))
    })?;
    let mut provenance = plan["provenance"].clone();
    provenance["downloads"] = json!(downloads);
    if !join_audits.is_empty() {
        provenance["joins"] = json!(join_audits);
    }
    if recipe["filter_notnull"].is_string() || recipe["drop_empty_spectra"] == true {
        provenance["row_policy"] = json!({"original_observations": original_rows,
            "removed_observations": original_rows - frame.n_rows, "filter_notnull": recipe["filter_notnull"],
            "drop_empty_spectra": recipe["drop_empty_spectra"] == true});
    }
    provenance["n_observations"] = json!(frame.n_rows);
    provenance["target_maps"] = recipe["target_maps"].clone();
    provenance["csv_sha256"] = json!(sha256_hex_bytes(&bytes));
    provenance["target_types"] = Value::Object(
        descriptor["variables"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["role"] == "target")
            .map(|v| (v["name"].as_str().unwrap().to_string(), v["type"].clone()))
            .collect(),
    );
    Ok(BrowserPrepared {
        files: vec![BrowserFile {
            name: prepared_name,
            bytes,
        }],
        record_sets: vec![],
        spec,
        provenance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirs4all_io_core::materialize::assemble::{
        assemble_in_memory, InMemorySource, SourcePayload,
    };
    use nirs4all_io_core::spec::dataset_spec::DatasetSpec;
    use std::collections::HashMap;

    const CANOPY: &str = "canopy_treatment_2009_2016_to_cedar_ecosis";
    const CSV: &str = "Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note\ne244,Control,-0.0,0.2,,0.4,0.5,1,first\ne244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second\n";

    fn prepare(bytes: &[u8]) -> Result<BrowserPrepared> {
        prepare_browser_dataset(
            &resolve_browser_plan(CANOPY, "X")?,
            &[BrowserFile {
                name: "e244_multispec_raw_data.csv".into(),
                bytes: bytes.to_vec(),
            }],
        )
    }

    fn original(name: &str, csv: &str) -> BrowserFile {
        BrowserFile {
            name: name.into(),
            bytes: csv.as_bytes().to_vec(),
        }
    }

    fn full_axis_csv(columns: &[&str], rows: &[(&[&str], Option<&str>)]) -> Vec<u8> {
        let mut writer = csv::Writer::from_writer(Vec::new());
        writer
            .write_record(
                columns
                    .iter()
                    .map(|name| name.to_string())
                    .chain((350..=2500).map(|band| band.to_string())),
            )
            .unwrap();
        for (prefix, first_band) in rows {
            writer
                .write_record(
                    prefix
                        .iter()
                        .copied()
                        .chain(std::iter::once(first_band.unwrap_or("")))
                        .chain(std::iter::repeat_n("", 2150)),
                )
                .unwrap();
        }
        writer.into_inner().unwrap()
    }

    #[test]
    fn biotron_left_join_keeps_repeated_observations_and_declared_targets() {
        let id = "ecosis_2008_university_of_wisconsin_biotron_fresh_leaf_spectra_reflectance_nirs";
        let plan = resolve_browser_plan(id, "X").unwrap();
        assert_eq!(plan["resources"].as_array().unwrap().len(), 2);
        let source = BrowserFile {
            name: plan["resources"][0]["name"].as_str().unwrap().into(),
            bytes: full_axis_csv(
                &["Spectra", "Note"],
                &[
                    (&["S2", "second"], Some("0.3")),
                    (&["S1", "first"], Some("0.2")),
                    (&["S2", "repeat"], Some("0.4")),
                ],
            ),
        };
        let targets = "USDA_Species_Code,Geo_Species_Info,House_Num,Plant_Number,LI6400_Measurement_Temperature_degC,PLSR_Leaf_Temp_degC,Ev,Nmass_percent,SLA,LMA_gDW_m2,Narea,Vcmax_LI6400_Temperature,Vcmax_PLSR_Temperature";
        let lookup = original(
            plan["resources"][1]["name"].as_str().unwrap(),
            &format!("Spectra,Measurement_Date,Note,{targets}\nS1,2008-07-01,Aux1,AB,Geo1,1,P1,2,3,4,5,6,7,8,9,10\nS2,2008-07-02,Aux2,CD,Geo2,2,P2,3,4,5,6,,8,9,10,11\n"),
        );
        let prepared = prepare_browser_dataset(&plan, &[lookup.clone(), source.clone()]).unwrap();
        assert_eq!(prepared.provenance["joins"][0]["matched_observations"], 3);
        assert_eq!(prepared.provenance["downloads"][0]["name"], source.name);
        let params = LoadingParams::from_value(Some(&prepared.spec["params"])).unwrap();
        let table = read_table_bytes(&prepared.files[0].bytes, &params).unwrap();
        for (column, expected) in [
            ("sample_id", ["S2", "S1", "S2"]),
            ("Note", ["second", "first", "repeat"]),
            (
                "raw_UW_Biotron_2008_Compiled_Refl_Spectra_metadata_Note",
                ["Aux2", "Aux1", "Aux2"],
            ),
            ("USDA_Species_Code", ["CD", "AB", "CD"]),
        ] {
            let actual: Vec<_> = table
                .column(column)
                .unwrap()
                .values
                .iter()
                .map(Cell::to_str_scalar)
                .collect();
            assert_eq!(actual, expected);
        }
        assert!(cell_is_missing(&table.column("SLA").unwrap().values[0]));
        assert!(prepare_browser_dataset(&plan, std::slice::from_ref(&source)).is_err());
        assert!(prepare_browser_dataset(&plan, &[source.clone(), source.clone()]).is_err());
        let incomplete = original(
            &lookup.name,
            &String::from_utf8_lossy(&lookup.bytes).replace("S2,", "S3,"),
        );
        let err = prepare_browser_dataset(&plan, &[source, incomplete]).unwrap_err();
        assert!(err.to_string().contains("have no match"));
    }

    #[test]
    fn optional_lookup_preserves_unmatched_rows_and_refuses_ambiguous_keys() {
        let params = LoadingParams::from_value(Some(
            &json!({"delimiter": ",", "has_header": true, "na": {"policy": "ignore"}}),
        ))
        .unwrap();
        let left = read_table_bytes(b"key,note\nB,keep\nA,also\nB,repeat\n", &params).unwrap();
        let join = json!({"filename": "lookup.csv", "on": "key", "allow_unmatched": true,
            "rename": {"raw": "alias"}});
        let right = read_table_bytes(b"key,raw\nA, payload \n", &params).unwrap();
        let (joined, audit) = join_lookup(&left, right, "original.csv", &join).unwrap();
        assert_eq!(audit["unmatched_observations"], 2);
        let expected = vec![Cell::Na, Cell::Str("payload".into()), Cell::Na];
        assert_eq!(joined.column("alias").unwrap().values, expected);
        assert_eq!(joined.column("raw").unwrap().values, expected);
        for (bytes, expected) in [
            (b"key,raw\nA,one\nA,two\n".as_slice(), "duplicate keys"),
            (b"key,raw\n,unknown\n".as_slice(), "missing lookup key"),
        ] {
            let lookup = read_table_bytes(bytes, &params).unwrap();
            let err = join_lookup(&left, lookup, "original.csv", &join).unwrap_err();
            assert!(err.to_string().contains(expected));
        }
    }

    #[test]
    fn ecosis_filters_apply_before_observation_numbering() {
        for (id, headers, rows, policy) in [
            (
                "soil_elevation_2024_lake_fire_ecosis",
                vec!["date", "elevation"],
                vec![
                    (&["2024-01-01", ""][..], Some("0.1")),
                    (&["2024-01-02", "123"][..], Some("0.2")),
                ],
                "filter_notnull",
            ),
            (
                "ecosis_tabletop_leaf_drydowns_to_relate_leaf_spectra_and_leaf_reflectance_nirs",
                vec![
                    "sample_id",
                    "spec_id",
                    "species_binom",
                    "lwp(MPa)",
                    "lwa(g/cm2)",
                    "lma(g/cm2)",
                    "tlp(MPa)",
                    "capacitance(g/cm2/MPa)",
                    "genus",
                    "species",
                ],
                vec![
                    (
                        &["S1", "P1", "A-B", "1", "2", "3", "4", "5", "A", "B"][..],
                        None,
                    ),
                    (
                        &["S2", "P2", "A-C", "1", "2", "3", "4", "5", "A", "C"][..],
                        Some("0.2"),
                    ),
                ],
                "drop_empty_spectra",
            ),
        ] {
            let plan = resolve_browser_plan(id, "X").unwrap();
            let name = plan["resources"][0]["name"].as_str().unwrap();
            let prepared = prepare_browser_dataset(
                &plan,
                &[BrowserFile {
                    name: name.into(),
                    bytes: full_axis_csv(&headers, &rows),
                }],
            )
            .unwrap();
            assert_eq!(prepared.provenance["row_policy"]["removed_observations"], 1);
            assert!(!prepared.provenance["row_policy"][policy].is_null());
            assert_eq!(prepared.provenance["n_observations"], 1);
            let mut reader = csv::Reader::from_reader(&prepared.files[0].bytes[..]);
            let headers = reader.headers().unwrap().clone();
            let row = reader.records().next().unwrap().unwrap();
            assert_eq!(
                &row[headers
                    .iter()
                    .position(|name| name == "observation_id")
                    .unwrap()],
                format!("{id}_000001")
            );
            assert_eq!(&row[0], "0.2");
        }
    }

    #[test]
    fn catalogue_is_public_and_every_refusal_is_explicit() {
        for dataset in browser_catalog()["datasets"].as_array().unwrap() {
            assert_eq!(dataset["tier"], "public");
            for source in dataset["sources"].as_array().unwrap() {
                if source["status"] == "unsupported" {
                    assert!(!source["reason"].as_str().unwrap().is_empty());
                }
            }
        }
        assert!(resolve_browser_plan("corn_eigenvector_nir", "X1").is_err());
        for id in [
            "ecosis_dessain_project_reflectance_spectra_reflectance_nirs",
            "ecosis_intact_and_ground_leaf_litter_spectra_from_cedar_creek_reflectance_nirs",
        ] {
            assert!(resolve_browser_plan(id, "X")
                .unwrap_err()
                .to_string()
                .contains("output-name collision"));
            let catalogue = browser_catalog();
            let source = &catalogue["datasets"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["id"] == id)
                .unwrap()["sources"][0];
            assert_eq!(source["status"], "unsupported");
            assert!(source["reason"]
                .as_str()
                .unwrap()
                .contains("output-name collision"));
        }
    }

    #[test]
    fn canopy_preserves_declared_axes_treatment_identity_masks_and_metadata_through_io() {
        let prepared = prepare(CSV.as_bytes()).unwrap();
        let spec = DatasetSpec::from_value(&prepared.spec).unwrap();
        let files = prepared
            .files
            .iter()
            .map(|file| InMemorySource {
                name: file.name.clone(),
                payload: SourcePayload::Bytes(file.bytes.clone()),
            })
            .collect::<Vec<_>>();
        let assembled = assemble_in_memory(&spec, &files, &HashMap::new(), None).unwrap();
        let block = &assembled.blocks["train"];
        assert_eq!(block.x[0].n_rows, 2);
        assert_eq!(
            block.feature_headers[0],
            ["485", "560", "660", "830", "1650"]
        );
        assert_eq!(block.x[0].data[0].to_bits(), (-0.0_f64).to_bits());
        assert!(block.x[0].data[2].is_nan());
        assert_eq!(block.y.as_ref().unwrap().data, [1.0, 3.0]);
        let metadata = block.metadata.as_ref().unwrap();
        assert_eq!(
            metadata.str_column("sample_id"),
            [format!("{CANOPY}_000001"), format!("{CANOPY}_000002")]
        );
        assert_eq!(metadata.str_column("Experiment"), ["e244", "e244"]);
        assert_eq!(
            metadata.str_column("raw_Treatment"),
            ["Control", "Insecticide"]
        );
        assert_eq!(metadata.numeric_column_f64("PLOT"), [1.0, 2.0]);
        assert_eq!(prepared.provenance["ids"]["sample_id_available"], false);
        assert_eq!(prepared.provenance["alignment_level"], "observation");
        assert_eq!(
            prepared.provenance["identity_policy"],
            "descriptor-declares-no-sample-identity"
        );
        assert_eq!(prepared.provenance["recipe_sample_column"], "Experiment");
        assert_eq!(
            prepared.provenance["downloads"][0]["integrity"],
            "observed-unpinned"
        );
    }

    #[test]
    fn declared_axis_requires_original_headers_even_when_width_is_unchanged() {
        for replacement in ["561", "560", "485.0"] {
            let shifted = CSV.replace("560 (nm) wavelength ", replacement);
            assert!(prepare(shifted.as_bytes())
                .unwrap_err()
                .to_string()
                .contains("declared axis"));
        }
    }

    #[test]
    fn modified_plan_wrong_resource_and_unknown_treatment_fail_closed() {
        let mut plan = resolve_browser_plan(CANOPY, "X").unwrap();
        plan["resources"][0]["url"] = json!("https://invalid.example/other.csv");
        assert!(prepare_browser_dataset(&plan, &[])
            .unwrap_err()
            .to_string()
            .contains("modified"));
        assert!(
            prepare_browser_dataset(&resolve_browser_plan(CANOPY, "X").unwrap(), &[])
                .unwrap_err()
                .to_string()
                .contains("exactly")
        );
        assert!(prepare(CSV.replace("Control", "Unexpected").as_bytes())
            .unwrap_err()
            .to_string()
            .contains("unknown original category"));
        assert!(prepare(CSV.replace("0.2", "not-a-number").as_bytes())
            .unwrap_err()
            .to_string()
            .contains("nonnumeric"));
        assert!(prepare(CSV.replace("0.2", "inf").as_bytes())
            .unwrap_err()
            .to_string()
            .contains("nonfinite"));
    }

    #[test]
    fn zenodo_soil_recipe_keeps_all_scans_and_declared_traits_without_grouping_layer_uuid() {
        let id = "zenodo_neospectra_soil_nir_ccby";
        let original_metadata = [
            "id.layer_uuid_txt",
            "dataset.code_ascii_txt",
            "id.scan_local_c",
            "oc_usda.c729_w.pct",
            "c.tot_usda.a622_w.pct",
            "n.tot_usda.a623_w.pct",
            "clay.tot_usda.a334_w.pct",
            "sand.tot_usda.c60_w.pct",
            "silt.tot_usda.c62_w.pct",
            "bd_usda.a4_g.cm3",
            "ph.h2o_usda.a268_index",
            "caco3_usda.a54_w.pct",
            "k.ext_usda.a725_cmolc.kg",
        ];
        let mut headers = original_metadata
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>();
        headers.extend((0..601).map(|column| (1350 + column * 2).to_string()));
        let mut input = csv::Writer::from_writer(Vec::new());
        input.write_record(&headers).unwrap();
        for scan in 1..=2 {
            let mut row = vec![
                "same-layer".to_string(),
                "source".to_string(),
                scan.to_string(),
            ];
            row.extend((0..10).map(|target| (target + scan).to_string()));
            row.extend((0..601).map(|column| {
                if column == 2 {
                    String::new()
                } else {
                    (column + scan).to_string()
                }
            }));
            input.write_record(&row).unwrap();
        }
        let original = input.into_inner().unwrap();
        for replacement in [",1350,", ",1350.0,"] {
            let duplicate =
                std::str::from_utf8(&original)
                    .unwrap()
                    .replacen(",1352,", replacement, 1);
            assert!(prepare_browser_dataset(
                &resolve_browser_plan(id, "X").unwrap(),
                &[BrowserFile {
                    name: "1976_NSlibrary_withmetadata.csv".into(),
                    bytes: duplicate.into_bytes(),
                }],
            )
            .unwrap_err()
            .to_string()
            .contains("duplicate numeric axis"));
        }
        let prepared = prepare_browser_dataset(
            &resolve_browser_plan(id, "X").unwrap(),
            &[BrowserFile {
                name: "1976_NSlibrary_withmetadata.csv".into(),
                bytes: original.clone(),
            }],
        )
        .unwrap();
        let spec = DatasetSpec::from_value(&prepared.spec).unwrap();
        let sources = prepared
            .files
            .iter()
            .map(|file| InMemorySource {
                name: file.name.clone(),
                payload: SourcePayload::Bytes(file.bytes.clone()),
            })
            .collect::<Vec<_>>();
        let assembled = assemble_in_memory(&spec, &sources, &HashMap::new(), None).unwrap();
        let block = &assembled.blocks["train"];
        assert_eq!((block.x[0].n_rows, block.x[0].n_cols), (2, 601));
        assert_eq!(block.feature_headers[0].first().unwrap(), "1350");
        assert_eq!(block.feature_headers[0].last().unwrap(), "2550");
        assert!(block.x[0].data[2].is_nan());
        assert_eq!(block.y.as_ref().unwrap().data.len(), 20);
        assert_eq!(block.y.as_ref().unwrap().data[0], 1.0);
        let metadata = block.metadata.as_ref().unwrap();
        assert_eq!(
            metadata.str_column("sample_id"),
            [format!("{id}_00001"), format!("{id}_00002")]
        );
        assert_eq!(
            metadata.str_column("id_layer_uuid_txt"),
            ["same-layer", "same-layer"]
        );
        assert_eq!(
            metadata.column_names().into_iter().collect::<HashSet<_>>(),
            [
                "dataset_id",
                "observation_id",
                "sample_id",
                "id_layer_uuid_txt",
                "dataset_code_ascii_txt",
                "id_scan_local_c",
                "origin_url"
            ]
            .into_iter()
            .map(str::to_string)
            .collect()
        );
        assert_eq!(prepared.provenance["ids"]["sample_id_available"], false);
        assert_eq!(
            prepared.provenance["identity_policy"],
            "owner-recipe-generated-observation"
        );
        assert_eq!(
            prepared.provenance["catalog_declared_alignment_level"],
            "sample"
        );
        let censored = String::from_utf8(original).unwrap().replacen(
            "same-layer,source,1,1,",
            "same-layer,source,1,<LOD,",
            1,
        );
        let error = prepare_browser_dataset(
            &resolve_browser_plan(id, "X").unwrap(),
            &[BrowserFile {
                name: "1976_NSlibrary_withmetadata.csv".into(),
                bytes: censored.into_bytes(),
            }],
        )
        .unwrap_err();
        assert!(error.to_string().contains("declared numeric target"));
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Read reviewed X/M/Y tables. These are a separate input representation from
//! author originals. Never redirect an origin request to a mirror.

use crate::{
    browser::{metadata, BrowserFile, BrowserPrepared},
    hash::sha256_hex_bytes,
    Error, Result,
};
use nirs4all_io_core::{
    materialize::{
        frame::{Column, Frame},
        join::join_tables,
        loaders::read_delimited_records,
    },
    spec::{
        dataset_spec::DatasetSpec,
        enums::{Cardinality, Coverage},
    },
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::HashSet;

pub(crate) mod canonical;
mod targets;
const OBS: &str = "observation_id";
const SAMPLE: &str = "sample_id";
const PROFILE: &str = "nirs4all.datasets.standard-tables.v1";

fn invalid(message: impl ToString) -> Error {
    Error::InvalidArgument(message.to_string())
}

/// Return the source geometry of the accepted local standard tables.
/// Call only for the standard-table input representation.
pub(crate) fn effective_source<'a>(id: &str, source: &'a Value) -> Cow<'a, Value> {
    if id != "chembl_ir_raman_multiblock"
        || !matches!(source["source_id"].as_str(), Some("X1" | "X2"))
    {
        return Cow::Borrowed(source);
    }

    // Both pinned X headers contain 512 coordinates. The historical data
    // package declares them as wavenumbers in cm-1, also recorded in M.csv.
    // The exported labels are rounded, so there is no exact constant step.
    let mut fitted = source.clone();
    fitted["n_variables"] = json!(512);
    fitted["axis_unit"] = json!("cm-1");
    fitted["axis_min"] = json!(0);
    fitted["axis_max"] = json!(4000);
    fitted["axis_resolution"] = Value::Null;
    Cow::Owned(fitted)
}

/// Declare the exact local resources for one source. The file names and
/// digests belong to the curated edition, never to its upstream download.
pub fn plan(id: &str, source: &str) -> Result<Value> {
    let mut plan = base_plan(id, source)?;
    if plan["schema"] != PROFILE {
        return Ok(plan);
    }
    if let Cow::Owned(fitted) = effective_source(id, &plan["source"]) {
        plan["catalog_source"] = plan["source"].clone();
        plan["source"] = fitted;
    }
    Ok(plan)
}

fn base_plan(id: &str, source: &str) -> Result<Value> {
    if let Some(entry) = crate::browser::local_editions().get(id) {
        let src = entry["descriptor"]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["source_id"] == source)
            .ok_or_else(|| invalid(format!("{id}: unknown source {source:?}")))?;
        let canonical = entry["canonical"] == true;
        let names = if canonical {
            vec![
                format!("sources/{source}.parquet"),
                format!("precision/{source}_f64.parquet"),
                "variables.parquet".into(),
                "dataset.json".into(),
            ]
        } else {
            vec![format!("{source}.csv"), "M.csv".into(), "Y.csv".into()]
        };
        let files = entry["resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| names.iter().any(|n| r["name"] == *n))
            .collect::<Vec<_>>();
        return Ok(
            json!({"schema":if canonical{canonical::PROFILE}else{PROFILE},"dataset_id":id,"source_id":source,
            "resources":files,"source":src,"identity":entry["identity"]}),
        );
    }
    let entry = metadata()["datasets"]
        .get(id)
        .ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let block = entry["descriptor"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["source_id"] == source)
        .ok_or_else(|| invalid(format!("{id}: unknown source {source:?}")))?;
    let table = format!("{source}.csv");
    let resources: Vec<_> = metadata()["standard_tables"][id]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["name"] == table || f["name"] == "M.csv" || f["name"] == "Y.csv")
        .collect();
    Ok(
        json!({"schema":PROFILE, "dataset_id":id, "source_id":source,
        "resources":resources, "source":block,
        "identity":metadata()["standard_contracts"][id]}),
    )
}

/// Verify a local standardized copy before reading any scientific values.
pub fn prepare(id: &str, source: &str, files: &[BrowserFile]) -> Result<BrowserPrepared> {
    let plan = plan(id, source)?;
    let expected = plan["resources"].as_array().unwrap();
    let mut verified = Vec::new();
    if files.len() != expected.len() {
        return Err(invalid("Expected exactly the declared standard tables"));
    }
    for item in expected {
        let name = item["name"].as_str().unwrap();
        let data = bytes(files, name)?;
        let digest = sha256_hex_bytes(data);
        if item["sha256"] != digest || item["size_bytes"] != data.len() as u64 {
            return Err(Error::ChecksumMismatch {
                name: name.into(),
                expected: item["sha256"].as_str().unwrap().into(),
                actual: digest,
            });
        }
        verified.push(json!({"name":name,"sha256":digest,"size_bytes":data.len(),"integrity":"verified","expected_sha256":digest}));
    }
    let proof = json!({"profile":PROFILE, "acquisition":"local", "representation":"standard-tables",
        "owner_version":env!("CARGO_PKG_VERSION"), "canonical_identity_claimed":false,
        "index_sha256":metadata()["index_sha256"],"downloads":verified});
    if plan["schema"] == canonical::PROFILE {
        return canonical::project(id, source, files, proof, &plan);
    }
    let descriptor = crate::browser::local_descriptor(id)
        .unwrap_or_else(|| &metadata()["datasets"][id]["descriptor"]);
    project_with_contract(id, source, files, proof, descriptor, &plan)
}

fn bytes<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a [u8]> {
    files
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.bytes.as_slice())
        .ok_or_else(|| invalid(format!("Missing required table {name}")))
}

fn records(files: &[BrowserFile], name: &str) -> Result<Vec<Vec<String>>> {
    let rows = read_delimited_records(bytes(files, name)?, ';', true, None).map_err(invalid)?;
    let header = rows
        .first()
        .ok_or_else(|| invalid(format!("{name}: empty table")))?;
    let names: HashSet<_> = header.iter().collect();
    if header.is_empty()
        || names.len() != header.len()
        || rows.iter().any(|r| r.len() != header.len())
    {
        return Err(invalid(format!(
            "{name}: invalid width or duplicate column names"
        )));
    }
    Ok(rows)
}

fn position(header: &[String], key: &str) -> Result<usize> {
    header
        .iter()
        .position(|h| h == key)
        .ok_or_else(|| invalid(format!("Missing column {key:?}")))
}

// Keep keys as text, including leading zeroes. Joining only row references
// avoids copying wide tables into the join and preserves original cell tokens.
fn align(keys: &Frame, table: &[Vec<String>], name: &str) -> Result<Vec<usize>> {
    let col = position(&table[0], OBS)?;
    if table[1..].iter().any(|row| row[col].trim().is_empty()) {
        return Err(invalid(format!("{name}: empty observation key")));
    }
    let right = Frame::from_columns(
        vec![
            Column::text(OBS, table[1..].iter().map(|r| Some(r[col].clone()))),
            Column::text("row_ref", (1..table.len()).map(|i| Some(i.to_string()))),
        ],
        "",
    );
    let on = [OBS.to_string()];
    let (joined, _) = join_tables(
        keys,
        &right,
        &on,
        &on,
        Cardinality::OneToOne,
        Coverage::Complete,
        "spectra",
        name,
    )
    .map_err(invalid)?;
    joined
        .column("row_ref")
        .unwrap()
        .values
        .iter()
        .map(|cell| cell.to_str_scalar().parse::<usize>().map_err(invalid))
        .collect()
}

/// Each UCPH vial is measured three times. Keep the acquisition as metadata.
fn vial_keys(id: &str, m: &mut [Vec<String>]) -> Result<()> {
    if !matches!(
        id,
        "ucph_granules_moisture_controlled_api_nir" | "ucph_granules_ambient_moisture_api_nir"
    ) {
        return Err(invalid("Unexpected vial protocol"));
    }
    let column = position(&m[0], SAMPLE)?;
    m[0].push("acquisition_index".into());
    let mut acquisitions = std::collections::HashMap::<String, u8>::new();
    for row in &mut m[1..] {
        let (vial, index) = row[column]
            .rsplit_once('.')
            .filter(|(v, s)| {
                matches!(*s, "0" | "1" | "2")
                    && v.rsplit_once("_v").is_some_and(|(batch, n)| {
                        !batch.is_empty() && !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())
                    })
            })
            .ok_or_else(|| invalid("Invalid vial acquisition key"))?;
        let mask = acquisitions.entry(vial.to_owned()).or_default();
        let bit = 1 << (index.as_bytes()[0] - b'0');
        if *mask & bit != 0 {
            return Err(invalid("Repeated vial acquisition"));
        }
        *mask |= bit;
        let (vial, index) = (vial.to_owned(), index.to_owned());
        row[column] = vial;
        row.push(index);
    }
    if acquisitions.values().any(|&v| v != 7) {
        return Err(invalid("Missing vial acquisition"));
    }
    Ok(())
}

fn samples(
    contract: &Value,
    rows: &[Vec<String>],
    indices: &[usize],
    ids: &[String],
) -> Result<Vec<String>> {
    let status = contract["sample_status"].as_str().unwrap();
    if status == "unavailable" {
        return Ok(ids.to_owned());
    }
    let columns = contract["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| position(&rows[0], c.as_str().unwrap()))
        .collect::<Result<Vec<_>>>()?;
    let mut missing = HashSet::new();
    let mut observed = HashSet::new();
    let mut result = Vec::with_capacity(ids.len());
    for (index, id) in indices.iter().zip(ids) {
        let parts: Vec<_> = columns
            .iter()
            .map(|&c| {
                let key = rows[*index][c].as_str();
                if contract["preserve_sample_tokens"] == true {
                    key
                } else {
                    key.trim()
                }
            })
            .collect();
        if parts.iter().any(|v| v.trim().is_empty()) {
            if status != "partial" {
                return Err(invalid("Incomplete sample identity"));
            }
            missing.insert(id);
            result.push(id.clone());
            continue;
        }
        let sample = match (contract["identity"].as_str(), parts.as_slice()) {
            (Some("column"), [key]) => key.to_string(),
            (Some("composite"), [_, _, ..]) => serde_json::to_string(&parts)?,
            _ => return Err(invalid("Unsupported sample identity contract")),
        };
        observed.insert(sample.clone());
        result.push(sample);
    }
    if missing.iter().any(|k| observed.contains(*k)) {
        return Err(invalid("Missing identity aliases an observed sample"));
    }
    Ok(result)
}

/// Translate an already verified source. Original-file adapters can produce
/// equivalent keyed tables without claiming a match to historical CSV bytes.
pub(crate) fn project(
    id: &str,
    source: &str,
    files: &[BrowserFile],
    proof: Value,
) -> Result<BrowserPrepared> {
    let descriptor = crate::browser::local_descriptor(id)
        .unwrap_or_else(|| &metadata()["datasets"][id]["descriptor"]);
    let mut plan = base_plan(id, source)?;
    // Historical table reviews apply to their pinned inputs. An original reader
    // must supply its own evidence, even when both editions use observation IDs.
    plan["identity"]["target_review"] = match id {
        "data_in_brief_rice_amylose_transflection_nir_matio" | "guo_food_oils_raman" => {
            json!(["published_order_only"])
        }
        _ => Value::Null,
    };
    project_with_contract(id, source, files, proof, descriptor, &plan)
}

fn independent_target_review(review: &Value) -> bool {
    review.as_array().is_some_and(|checks| {
        !checks.is_empty()
            && checks
                .iter()
                .all(|check| matches!(check.as_str(), Some("source_id" | "source_spectrum")))
    })
}

/// Names unavailable as predictive metadata. Follow declared derivations and
/// both directions of an equivalence, including original column aliases.
pub(crate) fn excluded_metadata(descriptor: &Value) -> HashSet<&str> {
    let vars = descriptor["variables"].as_array().unwrap();
    let mut excluded = vars
        .iter()
        .filter(|v| v["role"] == "target" || v["semantic_role"] == "target_copy")
        .filter_map(|v| v["name"].as_str())
        .collect::<HashSet<_>>();
    loop {
        let before = excluded.len();
        for v in vars {
            let Some(name) = v["name"].as_str() else {
                continue;
            };
            let alias = v["original_name"].as_str();
            let equivalent = v["equivalent_to"].as_str();
            if excluded.contains(name)
                || alias.is_some_and(|n| excluded.contains(n))
                || equivalent.is_some_and(|n| excluded.contains(n))
                || v["derived_from"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .any(|n| excluded.contains(n))
            {
                excluded.insert(name);
                excluded.extend(alias);
                excluded.extend(equivalent);
            }
        }
        if before == excluded.len() {
            break;
        }
    }
    for v in vars {
        if matches!(
            v["semantic_role"].as_str(),
            Some("derived" | "provenance" | "governance")
        ) {
            excluded.extend(v["name"].as_str());
            excluded.extend(v["original_name"].as_str());
        }
    }
    excluded
}

pub(crate) fn ignore_metadata(spec: &mut Value, ignored: &[String]) {
    if ignored.is_empty() {
        return;
    }
    let columns = spec["sources"][0]["columns"].as_array_mut().unwrap();
    for group in columns.iter_mut().filter(|g| g["role"] == "metadata") {
        group["select"].as_array_mut().unwrap().retain(|name| {
            !ignored
                .iter()
                .any(|other| name.as_str() == Some(other.as_str()))
        });
    }
    columns.push(json!({"role":"ignore","select":ignored}));
}

pub(crate) fn project_with_contract(
    id: &str,
    source: &str,
    files: &[BrowserFile],
    mut proof: Value,
    descriptor: &Value,
    plan: &Value,
) -> Result<BrowserPrepared> {
    let block = &plan["source"];
    let contract = &plan["identity"];
    let x_bytes = bytes(files, &format!("{source}.csv"))?;
    // X is the fixed UTF-8 semicolon format of the standard, not an arbitrary
    // instrument file. Stream each wide spectrum instead of allocating a String per band.
    let reader = || {
        csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(x_bytes)
    };
    let mut x = reader();
    let header = x.headers().map_err(invalid)?.clone();
    if header.get(0) != Some(OBS) || header.len() < 2 {
        return Err(invalid("Missing observation key or spectral columns"));
    }
    let axis: Vec<_> = header.iter().skip(1).collect();
    let mut unique = HashSet::new();
    for &label in &axis {
        let coordinate = label.parse::<f64>().map_err(invalid)?;
        if !coordinate.is_finite()
            || !unique.insert(if coordinate == 0.0 {
                0
            } else {
                coordinate.to_bits()
            })
        {
            return Err(invalid(format!(
                "{id}/{source}: nonfinite or repeated axis coordinate"
            )));
        }
    }
    let mut ids = Vec::new();
    let mut row = csv::StringRecord::new();
    while x.read_record(&mut row).map_err(invalid)? {
        if row[0].trim().is_empty() {
            return Err(invalid("Missing observation identity"));
        }
        ids.push(row[0].to_owned());
    }
    if ids.is_empty() {
        return Err(invalid("Empty spectral table"));
    }
    let keys = Frame::from_columns(vec![Column::text(OBS, ids.iter().cloned().map(Some))], "");
    let mut m = records(files, "M.csv")?;
    let mut identity;
    let contract = if contract["identity"] == "granule_vial" {
        vial_keys(id, &mut m)?;
        identity = contract.clone();
        identity["identity"] = json!("column");
        &identity
    } else {
        contract
    };
    let mapped = align(&keys, &m, "M.csv")?;
    let sample = samples(contract, &m, &mapped, &ids)?;
    let mut raw_y = if files.iter().any(|f| f.name == "Y.csv") {
        records(files, "Y.csv")?
    } else {
        vec![]
    };
    if contract["keyed_sha256"].is_string()
        && !raw_y.is_empty()
        && !raw_y[0].iter().any(|name| name == OBS)
    {
        // Only the two exact M/Y byte streams certified against a keyed re-read
        // may restore this legacy relationship. Subsequent joins always use IDs.
        let original = crate::browser::local_editions()[id]["resources"]
            .as_array()
            .ok_or_else(|| invalid("Missing paired resources"))?;
        for name in ["M.csv", "Y.csv"] {
            let item = original
                .iter()
                .find(|v| v["name"] == name)
                .ok_or_else(|| invalid("Missing paired resource"))?;
            if item["sha256"] != sha256_hex_bytes(bytes(files, name)?) {
                return Err(invalid("Unverified legacy target identity"));
            }
        }
        if raw_y.len() != m.len() {
            return Err(invalid("Legacy reference count mismatch"));
        }
        let key = position(&m[0], OBS)?;
        let masks: HashSet<_> = contract["mask"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| (p[0].as_str().unwrap(), p[1].as_str().unwrap()))
            .collect();
        if !masks.is_empty() {
            proof["target_mask_policy"] = json!({"reason":"reviewed historical reference conflicts",
                "scope":"pinned standard M and Y tables", "identified_cells":masks.len()});
        }
        let names = raw_y[0].clone();
        for (i, row) in raw_y.iter_mut().enumerate() {
            let obs = &m[i][key];
            if i > 0 && !masks.is_empty() {
                let hash = sha256_hex_bytes(obs.as_bytes());
                for (field, value) in names.iter().zip(row.iter_mut()) {
                    if masks.contains(&(hash.as_str(), field.as_str())) {
                        value.clear();
                    }
                }
            }
            row.insert(0, obs.clone());
        }
        proof["target_key_evidence_sha256"] = contract["keyed_sha256"].clone();
    }
    let y = targets::select(id, descriptor, &ids, &m, &raw_y)?;
    let targets: Vec<_> = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["role"] == "target")
        .collect();
    let target_names: Vec<_> = targets
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    let matched = if !target_names.is_empty() {
        if y.is_empty()
            || y[0]
                .iter()
                .map(String::as_str)
                .ne(std::iter::once(OBS).chain(target_names.iter().copied()))
            || y.iter().any(|r| r.len() != target_names.len() + 1)
        {
            return Err(invalid("Targets differ from declared roles"));
        }
        align(&keys, &y, "Y.csv")?
    } else {
        Vec::new()
    };
    let mut names: HashSet<String> = axis
        .iter()
        .chain(&target_names)
        .map(|v| v.to_string())
        .collect();
    if names.len() != axis.len() + target_names.len()
        || !names.insert(OBS.into())
        || !names.insert(SAMPLE.into())
    {
        return Err(invalid(
            "A target name conflicts with the feature axis or an identity",
        ));
    }
    let mut metadata_names = vec![OBS.to_owned(), SAMPLE.to_owned()];
    let excluded = excluded_metadata(descriptor);
    let mut ignored = Vec::new();
    let mut extra = Vec::new();
    for (index, label) in m[0].iter().enumerate() {
        if label == OBS
            || (label == SAMPLE
                && contract["sample_status"] == "available"
                && contract["columns"] == json!([SAMPLE]))
        {
            continue;
        }
        let mut name = label.clone();
        while !names.insert(name.clone()) {
            name = format!("raw_{name}");
        }
        if excluded.contains(label.as_str()) {
            ignored.push(name.clone());
        }
        metadata_names.push(name);
        extra.push(index);
    }
    // Descriptive fields moved out of Y may still live in its source file.
    // Preserve their values and apply the same predictive exclusions as for M.
    let mut descriptive = Vec::new();
    let mut unkeyed = Vec::new();
    if let Some(header) = raw_y.first() {
        let keyed = header.iter().any(|name| name == OBS);
        for variable in descriptor["variables"].as_array().unwrap() {
            if variable["role"] != "metadata" {
                continue;
            }
            let label = variable["name"]
                .as_str()
                .ok_or_else(|| invalid("missing variable name"))?;
            if names.contains(label) {
                continue;
            }
            if let Some(col) = header
                .iter()
                .position(|k| k == label || Some(k.as_str()) == variable["original_name"].as_str())
            {
                if !keyed && excluded.contains(label) {
                    unkeyed.push(label);
                    continue;
                }
                if !names.insert(label.to_owned()) {
                    return Err(invalid("duplicate descriptive field"));
                }
                if excluded.contains(label) {
                    ignored.push(label.to_owned());
                }
                descriptive.push(col);
                metadata_names.push(label.to_owned());
            }
        }
    }
    let description_map = if descriptive.is_empty() {
        Vec::new()
    } else {
        align(&keys, &raw_y, "Y.csv metadata")?
    };
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer
        .write_record(
            axis.iter()
                .chain(&target_names)
                .copied()
                .chain(metadata_names.iter().map(String::as_str)),
        )
        .map_err(invalid)?;
    let mut x = reader();
    let mut i = 0;
    while x.read_record(&mut row).map_err(invalid)? {
        for v in row.iter().skip(1) {
            if !v.is_empty() && !v.parse::<f64>().is_ok_and(f64::is_finite) {
                return Err(invalid(format!(
                    "{id}/{source}: invalid spectral value at observation {}",
                    i + 1
                )));
            }
            writer.write_field(v).map_err(invalid)?;
        }
        if !matched.is_empty() {
            for (v, name) in y[matched[i]][1..].iter().zip(&target_names) {
                writer
                    .write_field(crate::browser::eco_local::target_value(id, name, v))
                    .map_err(invalid)?;
            }
        }
        writer.write_field(&ids[i]).map_err(invalid)?;
        writer.write_field(&sample[i]).map_err(invalid)?;
        for &c in &extra {
            writer.write_field(&m[mapped[i]][c]).map_err(invalid)?;
        }
        writer
            .write_record(descriptive.iter().map(|c| &raw_y[description_map[i]][*c]))
            .map_err(invalid)?;
        i += 1;
    }
    let csv = writer.into_inner().map_err(invalid)?;
    let name = format!("{id}-{source}-prepared.csv");
    let mut spec = json!({"name":id,"signal_type":block["signal_type"],
    "sample_index":{"by":"id","key":SAMPLE,"observation_id":OBS},
    "params":{"delimiter":",","has_header":true,"header_unit":block["axis_unit"],"keep_default_na":false,"na_values":[""],"na":{"policy":"ignore"}},
    "sources":[{"id":source,"role":"mixed","input":name,"columns":[
        {"role":"features","select":axis},{"role":"targets","select":target_names},
        {"role":"metadata","select":metadata_names}
    ]}]});
    if id == crate::other_origin::PLASTICS {
        spec["sample_index"]["group_id"] = json!("group_id");
    }
    ignore_metadata(&mut spec, &ignored);
    proof["excluded_metadata"] = json!(ignored);
    if !unkeyed.is_empty() {
        proof["unprojected_unkeyed_metadata"] = json!(unkeyed);
    }
    DatasetSpec::from_value(&spec).map_err(invalid)?;
    proof["identity_policy"] = plan["identity"].clone();
    proof["source_id"] = json!(source);
    proof["n_observations"] = json!(ids.len());
    proof["n_variables"] = json!(axis.len());
    proof["documented_splits"] = descriptor["splits"].clone();
    proof["declared_source"] = block.clone();
    if let Some(catalog_source) = plan.get("catalog_source") {
        proof["catalog_source"] = catalog_source.clone();
        proof["catalog_descriptor"] = descriptor.clone();
        proof["source_edition"] = json!("historical-fitted-grid");
    }
    proof["matches_declared_dimensions"] = json!(
        block["n_observations"] == ids.len() as u64 && block["n_variables"] == axis.len() as u64
    );
    proof["csv_sha256"] = json!(sha256_hex_bytes(&csv));
    proof["target_alignment"] = json!(if targets.is_empty() {
        "none"
    } else {
        "observation_id"
    });
    proof["independently_verified_target_ids"] =
        json!(!targets.is_empty() && independent_target_review(&contract["target_review"]));
    for (field, key) in [("target_types", "type"), ("target_units", "unit")] {
        proof[field] = Value::Object(
            targets
                .iter()
                .map(|v| (v["name"].as_str().unwrap().to_owned(), v[key].clone()))
                .collect(),
        );
    }
    Ok(BrowserPrepared {
        files: vec![BrowserFile { name, bytes: csv }],
        record_sets: vec![],
        spec,
        provenance: proof,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chembl_preserves_distinct_historical_and_original_axis_contracts() {
        let id = "chembl_ir_raman_multiblock";
        for source in ["X1", "X2"] {
            let original = base_plan(id, source).unwrap();
            let historical = plan(id, source).unwrap();
            assert_eq!(original["source"]["axis_unit"], "index");
            assert_eq!(original["source"]["n_variables"], 291);
            assert!(original.get("catalog_source").is_none());
            assert_eq!(historical["catalog_source"], original["source"]);
            assert_eq!(historical["resources"], original["resources"]);
            let fitted = &historical["source"];
            assert_eq!(fitted["n_variables"], 512);
            assert_eq!(fitted["n_observations"], 50_000);
            assert_eq!(fitted["axis_unit"], "cm-1");
            assert_eq!(fitted["axis_min"], 0);
            assert_eq!(fitted["axis_max"], 4_000);
            assert!(fitted["axis_resolution"].is_null());
        }
        let other = json!({"source_id":"X1","n_variables":291,"axis_unit":"index"});
        assert!(matches!(
            effective_source("other", &other),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn each_public_source_has_one_unambiguous_inventory() {
        let entries = metadata()["datasets"].as_object().unwrap();
        let mut count = 0;
        for (id, entry) in entries {
            for source in entry["descriptor"]["sources"].as_array().unwrap() {
                let key = source["source_id"].as_str().unwrap();
                let plan = plan(id, key).unwrap();
                let resources = plan["resources"].as_array().unwrap();
                let names: HashSet<_> = resources
                    .iter()
                    .map(|r| r["name"].as_str().unwrap())
                    .collect();
                assert_eq!(names.len(), resources.len());
                assert!(names.contains("M.csv") && names.contains(format!("{key}.csv").as_str()));
                assert!(resources
                    .iter()
                    .all(|r| r["size_bytes"].as_u64().unwrap() > 0
                        && hex::decode(r["sha256"].as_str().unwrap()).unwrap().len() == 32));
                count += 1;
            }
        }
        assert_eq!((entries.len(), count), (332, 1035));
    }

    #[test]
    fn local_editions_are_offline_and_pin_each_source() {
        let local = crate::browser::local_editions().as_object().unwrap();
        let mut sources = 0;
        let mut original_count = 0;
        for (id, entry) in local {
            assert!(metadata()["datasets"].get(id).is_none());
            assert!(crate::browser::original_request(id).is_err());
            let choices = crate::selection::info(id).unwrap();
            assert_eq!(choices["access"], "local_only");
            let originals = choices["inputs"]
                .as_array()
                .unwrap()
                .contains(&json!("originals"));
            original_count += usize::from(originals);
            assert!(plan(id, "../unknown").is_err());
            for source in entry["descriptor"]["sources"].as_array().unwrap() {
                let key = source["source_id"].as_str().unwrap();
                let input = plan(id, key).unwrap();
                let files = input["resources"].as_array().unwrap();
                let expected = if entry["canonical"] == true {
                    format!("sources/{key}.parquet")
                } else {
                    format!("{key}.csv")
                };
                assert!(files.iter().any(|r| r["name"] == expected), "{id} {key}");
                assert!(files.iter().all(|r| r["size_bytes"].as_u64().unwrap() > 0
                    && hex::decode(r["sha256"].as_str().unwrap()).unwrap().len() == 32));
                if originals {
                    let p = crate::browser::resolve_browser_plan(id, key)
                        .unwrap_or_else(|e| panic!("{id}/{key} {e}"));
                    assert_eq!(p["access"], "local_only");
                    assert!(crate::browser::prepare_browser_dataset(&p, &[]).is_err());
                }
                sources += 1;
            }
        }
        assert_eq!((local.len(), sources, original_count), (286, 1599, 154));
        for (id, key) in [("corn_eigenvector_nir", "X1"), ("au_formulations_ir", "X1")] {
            let damaged = plan(id, key).unwrap()["resources"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| file(r["name"].as_str().unwrap(), "wrong edition"))
                .collect::<Vec<_>>();
            assert!(matches!(
                prepare(id, key, &damaged),
                Err(Error::ChecksumMismatch { .. })
            ));
        }
    }

    #[test]
    fn granule_acquisitions_share_a_vial_and_require_complete_triplicates() {
        let id = "ucph_granules_ambient_moisture_api_nir";
        let mut rows: Vec<Vec<String>> = ["sample_id", "batch_v2.2", "batch_v2.0", "batch_v2.1"]
            .iter()
            .map(|s| vec![s.to_string()])
            .collect();
        assert!(vial_keys(id, &mut rows[..3].to_vec()).is_err());
        let mut repeated = rows.clone();
        repeated[1] = rows[2].clone();
        assert!(vial_keys(id, &mut repeated).is_err());
        vial_keys(id, &mut rows).unwrap();
        assert_eq!(rows[1], ["batch_v2", "2"]);
        assert_eq!(rows[3], ["batch_v2", "1"]);
    }

    #[test]
    fn missing_codes_are_specific_to_the_edition_and_variable() {
        use crate::browser::eco_local::target_value;
        let id = "ecosis_leaf_traits_compilation_reflectance_nirs";
        assert_eq!(target_value(id, "Chla+b", "-999.0"), "");
        assert_eq!(target_value(id, "EWT", "-99990000"), "");
        assert_eq!(target_value(id, "EWT", "-999"), "-999");
        assert_eq!(target_value("other", "Chla+b", "-999"), "-999");
    }

    fn file(name: &str, data: &str) -> BrowserFile {
        BrowserFile {
            name: name.into(),
            bytes: data.as_bytes().to_vec(),
        }
    }

    #[test]
    fn independent_ids_require_positive_evidence_for_every_review() {
        for review in [
            Value::Null,
            json!([]),
            json!(["source_index"]),
            json!(["published_order_only"]),
            json!(["partial_conflict"]),
            json!(["source_verified"]),
            json!(["source_id", "partial_conflict"]),
        ] {
            assert!(!independent_target_review(&review), "{review}");
        }
        assert!(independent_target_review(&json!([
            "source_id",
            "source_spectrum"
        ])));
        let rice = plan("data_in_brief_rice_amylose_transflection_nir_matio", "X").unwrap();
        assert!(!independent_target_review(
            &rice["identity"]["target_review"]
        ));
        let files = [
            file("X.csv", "observation_id;500\na;0.1\n"),
            file("M.csv", "observation_id;sample_id\na;s\n"),
            file("Y.csv", "observation_id;amylose_percent\na;12\n"),
        ];
        let original = project(
            "data_in_brief_rice_amylose_transflection_nir_matio",
            "X",
            &files,
            json!({}),
        )
        .unwrap();
        assert_eq!(
            original.provenance["identity_policy"]["target_review"],
            json!(["published_order_only"])
        );
        assert_eq!(
            original.provenance["independently_verified_target_ids"],
            false
        );
        let source = crate::browser::local_descriptor("ucph_wheat_kernel_nit").unwrap()["sources"]
            [0]["source_id"]
            .as_str()
            .unwrap();
        let wheat = crate::curated_sources::plan("ucph_wheat_kernel_nit", source)
            .unwrap()
            .unwrap();
        assert_eq!(
            wheat["provenance"]["source_target_alignment"],
            "published_order_only"
        );
    }

    #[test]
    fn metadata_policy_preserves_original_cells_without_admitting_responses() {
        let descriptor = json!({"variables":[{"name":"response","role":"target","type":"numeric"},
            {"name":"mean","role":"metadata","semantic_role":"derived"},
            {"name":"encoded","role":"metadata","derived_from":["response"]},
            {"name":"second","role":"metadata","derived_from":["encoded"]}]});
        let plan = json!({"source":{"signal_type":"auto","axis_unit":"nm"},"identity":{"sample_status":"unavailable"}});
        for (m, y) in [
            (
                "observation_id;mean;encoded;second;site\no;3;A;7;lab\n",
                "observation_id;response\no;3\n",
            ),
            (
                "observation_id;site\no;lab\n",
                "observation_id;response;mean;encoded;second\no;3;3;A;7\n",
            ),
        ] {
            let files = [
                file("X.csv", "observation_id;500\no;0.1\n"),
                file("M.csv", m),
                file("Y.csv", y),
            ];
            let result =
                project_with_contract("example", "X", &files, json!({}), &descriptor, &plan)
                    .unwrap();
            let columns = &result.spec["sources"][0]["columns"];
            assert_eq!(
                columns[2]["select"],
                json!(["observation_id", "sample_id", "site"])
            );
            assert_eq!(
                columns[3],
                json!({"role":"ignore","select":["mean","encoded","second"]})
            );
            assert_eq!(
                result.provenance["independently_verified_target_ids"],
                false
            );
            let mut reader = csv::Reader::from_reader(result.files[0].bytes.as_slice());
            let names = reader.headers().unwrap().clone();
            let row = reader.records().next().unwrap().unwrap();
            for (name, value) in [("mean", "3"), ("encoded", "A"), ("second", "7")] {
                assert_eq!(
                    row.get(names.iter().position(|n| n == name).unwrap()),
                    Some(value)
                );
            }
        }
    }

    #[test]
    fn declared_copy_excludes_its_descendants_without_claiming_an_equivalence() {
        let descriptor = json!({"variables":[
            {"name":"temperature","role":"target","derived_from":["condition"]},
            {"name":"encoded","role":"metadata","derived_from":["condition"]},
            {"name":"condition","role":"metadata","semantic_role":"target_copy"},
            {"name":"terms","role":"metadata","semantic_role":"governance"},
            {"name":"site","role":"metadata"}
        ]});
        assert_eq!(
            excluded_metadata(&descriptor),
            HashSet::from(["temperature", "condition", "encoded", "terms"])
        );
    }

    #[test]
    fn embedded_response_encodings_remain_in_csv_with_ignore_role() {
        let mut cases: Vec<(&str, &[&str])> = vec![
            ("new_dec26_s0492", &["label"]),
            (
                "ucph_granules_moisture_controlled_api_nir",
                &["api_concentration_design_percent"],
            ),
            (
                "ucph_granules_ambient_moisture_api_nir",
                &["api_concentration_design_percent"],
            ),
            ("blend_transfer", &["reported_class"]),
            ("powder_blend", &["label"]),
            ("mango_dmc_f750", &["legacy_DM"]),
            (
                "dryad_sea_cucumber_representative_nir_manual",
                &["class_label"],
            ),
            ("snow_field", &["TargetType"]),
            ("ice_ir_series", &["condition_label"]),
            (
                "chilli_sudan_iv_atr",
                &[
                    "native_label",
                    "dose_code",
                    "reading",
                    "source_suffix",
                    "variety_number",
                ],
            ),
            ("minced_chicken_quality_nir", &["ratio", "chroma", "hue"]),
            (
                "nirpy_honey_adulteration_nir_aquagram",
                &[
                    "source_percent_value",
                    "source_percent_substance",
                    "source_sample_id",
                    "adulterant_name",
                    "honey_percent_inferred",
                    "adulteration_percent_operator",
                ],
            ),
            (
                "leaf_sample_category_fresh_dry_ecosis",
                &[
                    "Sample category",
                    "class_label",
                    "raw_label",
                    "reference_value",
                    "class_index",
                ],
            ),
            ("apple_pesticide_spikes_atr", &["level_code"]),
            ("lightning_raman", &["mineral_code"]),
            (
                "ecostress_vegetation_tir_1737points_342rows",
                &[
                    "source_name",
                    "source_material_name",
                    "source_class",
                    "species",
                    "material_type",
                ],
            ),
        ];
        let series = crate::browser::local_editions()
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| id.starts_with("timeseries_"));
        for id in series {
            cases.push((id, &["raw_label", "reference_value", "class_index"]));
        }
        let plan = json!({"source":{"signal_type":"auto","axis_unit":"nm"},"identity":{"sample_status":"unavailable"}});
        for (id, fields) in cases {
            let descriptor = crate::browser::local_descriptor(id)
                .unwrap_or_else(|| &metadata()["datasets"][id]["descriptor"]);
            let targets = descriptor["variables"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| v["role"] == "target")
                .map(|v| v["name"].as_str().unwrap())
                .collect::<Vec<_>>();
            let m = format!(
                "observation_id;lab;{}\n001;a{}\n",
                fields.join(";"),
                ";0007".repeat(fields.len())
            );
            let y = format!(
                "observation_id;{}\n001{}\n",
                targets.join(";"),
                ";1".repeat(targets.len())
            );
            let files = [
                file("X.csv", "observation_id;500\n001;0.1\n"),
                file("M.csv", &m),
                file("Y.csv", &y),
            ];
            let result = project_with_contract(id, "X", &files, json!({}), descriptor, &plan)
                .unwrap_or_else(|error| panic!("{id}: {error}"));
            let columns = &result.spec["sources"][0]["columns"];
            assert_eq!(columns[1]["select"], json!(targets), "{id}");
            assert_eq!(
                columns[2]["select"],
                json!(["observation_id", "sample_id", "lab"]),
                "{id}"
            );
            assert_eq!(columns[3], json!({"role":"ignore","select":fields}), "{id}");
            assert_eq!(
                result.provenance["excluded_metadata"],
                json!(fields),
                "{id}"
            );
            let mut reader = csv::Reader::from_reader(result.files[0].bytes.as_slice());
            let names = reader.headers().unwrap().clone();
            let row = reader.records().next().unwrap().unwrap();
            for &field in fields {
                let index = names.iter().position(|name| name == field).unwrap();
                assert_eq!(&row[index], "0007", "{id}/{field}");
            }
        }
    }

    #[test]
    fn standard_tables_join_by_exact_text_and_keep_observation_order() {
        let mut files = [
            file("X.csv", "observation_id;500;501\n01;0.3;\n1;0.4;0.5\n"),
            file(
                "M.csv",
                "observation_id;sample_id;batch\n1;005;b\n01;007;a\n",
            ),
            file("Y.csv", "observation_id;thickness_cm\n1;3\n01;2\n"),
        ];
        let run = |files: &[BrowserFile]| project("aerosol_deposition", "X", files, json!({}));
        let table = run(&files).unwrap();
        let out = String::from_utf8(table.files[0].bytes.clone()).unwrap();
        assert_eq!(out,"500,501,thickness_cm,observation_id,sample_id,batch\n0.3,,2,01,007,a\n0.4,0.5,3,1,005,b\n");
        assert_eq!(table.provenance["target_alignment"], "observation_id");
        assert!(prepare("aerosol_deposition", "X", &files).is_err());
        files[1] = file("M.csv", "observation_id;sample_id\n1;005\n1;007\n");
        assert!(run(&files).is_err());
    }

    #[test]
    fn partial_identity_cannot_alias_a_known_sample() {
        let contract =
            json!({"sample_status":"partial","identity":"column","columns":["sample_id"]});
        let rows = vec![vec![SAMPLE.into()], vec!["001".into()], vec!["".into()]];
        assert_eq!(
            samples(&contract, &rows, &[1, 2], &["a".into(), "b".into()]).unwrap(),
            ["001", "b"]
        );
        assert!(samples(&contract, &rows, &[1, 2], &["a".into(), "001".into()]).is_err());
    }
}

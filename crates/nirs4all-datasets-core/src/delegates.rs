// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local projections of author files. These recipes grant no network access.
//! The private edition and the public catalog have separate inventories.

use crate::browser::{BrowserFile, BrowserPrepared};
use crate::{Error, Result};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{Cursor, Read};
use std::sync::OnceLock;

mod dmaps;
mod fermentation;
mod heritage;
mod lot_a;
mod lot_b;
pub(crate) mod lot_c;
mod lot_d;
mod measured;
mod mushroom;
mod nist;
mod optics;
mod ossl;
mod paired_tables;
mod qib;
pub(crate) mod replay;
mod sg_library;
mod soil;
mod spatial;
#[cfg(test)]
mod tests;
mod urban;
mod wood;

pub(crate) const PROFILE: &str = "nirs4all.datasets.local-origin-plan.v1";
type Column = (String, Vec<String>);

#[derive(Debug)]
struct Block {
    name: String,
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    metadata: Vec<Column>,
    targets: Vec<Column>,
}

fn invalid(message: impl ToString) -> Error {
    Error::InvalidArgument(message.to_string())
}

pub(crate) fn registry() -> &'static Value {
    static REGISTRY: OnceLock<Value> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        serde_json::from_str(include_str!("delegates/local_recipes.json"))
            .expect("local recipe registry")
    })
}

type Recipe = fn(&str, &[BrowserFile]) -> Result<Vec<Block>>;

fn reader(id: &str) -> Option<Recipe> {
    let short = id.strip_prefix("new_dec26_").unwrap_or(id);
    if id == "new_dec26_s0308" {
        return Some(nist::project);
    }
    if lot_a::supports(short) {
        return Some(lot_a::project);
    }
    if lot_b::supports(short) {
        return Some(lot_b::project);
    }
    if spatial::supports(id) {
        return Some(spatial::project);
    }
    if heritage::supports(id) {
        return Some(heritage::project);
    }
    if lot_d::supports(short) {
        return Some(lot_d::project);
    }
    if measured::supports(id) {
        return Some(measured::project);
    }
    if optics::supports(id) {
        return Some(optics::project);
    }
    if lot_c::supports(short) {
        return Some(lot_c::project);
    }
    if soil::supports(id) {
        return Some(soil::project);
    }
    None
}

pub(crate) fn contains(id: &str) -> bool {
    registry().get(id).is_some()
}

pub(crate) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    if !contains(id) {
        return None;
    }
    #[cfg(any(not(feature = "net"), target_os = "emscripten"))]
    if matches!(id, "rewetspecs" | "cryptogam_mask_means") {
        return Some(Err(Error::NotFetchable(format!(
            "{id}: requires the native filesystem reader"
        ))));
    }
    let entry = &registry()[id];
    let Some(block) = entry["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["source_id"] == source)
    else {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    };
    Some(Ok(
        json!({"schema":PROFILE,"dataset_id":id,"source_id":source,
        "resources":entry["resources"], "source":block,
        "access":"local_only","scope":entry["scope"], "formats":entry["formats"],
        "provenance":{"profile":PROFILE,"acquisition":"local","representation":"original-source-tables",
        "dataset_id":id, "dataset_version":entry["version"], "formats":entry["formats"],
        "owner_version":env!("CARGO_PKG_VERSION"),"canonical_identity_claimed":false,"scope":entry["scope"],
        "recipe_sha256":crate::hash::sha256_hex_bytes(&serde_json::to_vec(entry).unwrap())}}),
    ))
}

fn verify(files: &[BrowserFile], resources: &[Value]) -> Result<()> {
    if files.len() != resources.len() {
        return Err(invalid("Expected the complete local origin inventory"));
    }
    for (f, item) in files.iter().zip(resources) {
        if item["name"] != f.name {
            return Err(invalid("Supply original resources in plan order"));
        }
        if item["size"] != f.bytes.len() as u64 {
            return Err(invalid(format!("Unexpected size for {}", f.name)));
        }
        let hash = crate::hash::sha256_hex_bytes(&f.bytes);
        if item["sha256"] != hash {
            return Err(Error::ChecksumMismatch {
                name: f.name.clone(),
                expected: item["sha256"].as_str().unwrap().into(),
                actual: hash,
            });
        }
    }
    Ok(())
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let entry = &registry()[id];
    let resources = entry["resources"].as_array().unwrap();
    verify(files, resources)?;
    let declared = entry["sources"].as_array().unwrap();
    let index = declared
        .iter()
        .position(|b| b["source_id"] == source)
        .unwrap();
    let short = id.strip_prefix("new_dec26_").unwrap_or(id);
    let selected = match short {
        _ if wood::supports(id) => Some(wood::project_source(files, index)?),
        "mushroom_caps" => Some(mushroom::project_source(files, index)?),
        "s0095" => Some(lot_a::static_ir(files, index)?),
        "s0458" | "s0475" => Some(lot_c::large_source(short, files, index)?),
        _ => None,
    };
    let (blocks, declared) = if let Some(one) = selected {
        (vec![one], &declared[index..=index])
    } else {
        let recipe = reader(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
        (recipe(short, files)?, declared.as_slice())
    };
    if blocks.len() != declared.len() {
        return Err(invalid(format!(
            "{id}: expected {} sources, got {}",
            declared.len(),
            blocks.len()
        )));
    }
    for (block, src) in blocks.iter().zip(declared) {
        if src["name"] != block.name
            || src["n_observations"] != block.x.len() as u64
            || src["n_variables"] != block.axis.len() as u64
            || block.x.iter().any(|r| r.len() != block.axis.len())
        {
            return Err(invalid(format!(
                "{id}: {} shape {} × {} differs from declared {} ({} × {})",
                block.name,
                block.x.len(),
                block.axis.len(),
                src["name"],
                src["n_observations"],
                src["n_variables"]
            )));
        }
    }
    let position = declared
        .iter()
        .position(|b| b["source_id"] == source)
        .unwrap();
    // The edition has a shared variable schema. Absent measurements from other
    // sources remain empty, with stable first-seen column order.
    let mut fields = Vec::new();
    let mut seen = HashSet::new();
    for (name, _) in blocks
        .iter()
        .flat_map(|b| b.metadata.iter().chain(&b.targets))
    {
        if seen.insert(name) {
            fields.push(name.clone());
        }
    }
    let mut block = blocks.into_iter().nth(position).unwrap();
    for name in fields {
        if !block
            .metadata
            .iter()
            .chain(&block.targets)
            .any(|c| c.0 == name)
        {
            block
                .metadata
                .push((name, vec![String::new(); block.x.len()]));
        }
    }
    let mut variables = entry["targets"].clone();
    for target in variables.as_array_mut().unwrap() {
        target["role"] = json!("target");
    }
    let descriptor = json!({"variables":variables,"splits":[]});
    let tables = block.tables(source, &descriptor)?;
    let mut proof = plan["provenance"].clone();
    proof["downloads"] = json!(resources);
    let known = entry["ids"]["sample_id_available"] == true;
    let contract = json!({"source":plan["source"],"identity":{"sample_status":if known {"available"}else{"unavailable"},
        "identity":"column","preserve_sample_tokens":true,"columns":["sample_id"],"target_review":["local_reader"]}});
    crate::standard::project_with_contract(id, source, &tables, proof, &descriptor, &contract)
}

impl Block {
    fn tables(self, source: &str, descriptor: &Value) -> Result<Vec<BrowserFile>> {
        let mut names = HashSet::new();
        let columns = self
            .metadata
            .iter()
            .chain(&self.targets)
            .collect::<Vec<_>>();
        if columns
            .iter()
            .any(|(key, col)| key.is_empty() || !names.insert(key) || col.len() != self.x.len())
        {
            return Err(invalid("Invalid or duplicate local source fields"));
        }
        let obs = columns
            .iter()
            .find(|c| c.0 == "observation_id")
            .ok_or_else(|| invalid("Missing observation_id"))?;
        let mut x = csv::WriterBuilder::new()
            .delimiter(b';')
            .from_writer(Vec::new());
        x.write_field("observation_id").map_err(invalid)?;
        x.write_record(self.axis.iter().map(f64::to_string))
            .map_err(invalid)?;
        for (row, key) in self.x.into_iter().zip(&obs.1) {
            x.write_field(key).map_err(invalid)?;
            x.write_record(row.into_iter().map(|n| {
                if n.is_nan() {
                    String::new()
                } else {
                    n.to_string()
                }
            }))
            .map_err(invalid)?;
        }
        let mut files = vec![BrowserFile {
            name: format!("{source}.csv"),
            bytes: x.into_inner().map_err(invalid)?,
        }];
        let y = descriptor["variables"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["name"].as_str().unwrap())
            .collect::<HashSet<_>>();
        for role in ["M", "Y"] {
            if role == "Y" && y.is_empty() {
                continue;
            }
            let fields = columns
                .iter()
                .filter(|c| c.0 == "observation_id" || y.contains(c.0.as_str()) == (role == "Y"))
                .collect::<Vec<_>>();
            let mut out = csv::WriterBuilder::new()
                .delimiter(b';')
                .from_writer(Vec::new());
            out.write_record(fields.iter().map(|c| &c.0))
                .map_err(invalid)?;
            for i in 0..obs.1.len() {
                out.write_record(fields.iter().map(|c| &c.1[i]))
                    .map_err(invalid)?;
            }
            files.push(BrowserFile {
                name: format!("{role}.csv"),
                bytes: out.into_inner().map_err(invalid)?,
            });
        }
        Ok(files)
    }
}
fn unzip(file: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut member = archive.by_index(i).map_err(invalid)?;
        if member.is_dir() {
            continue;
        }
        let name = member
            .enclosed_name()
            .ok_or_else(|| invalid("Unsafe archive member"))?
            .to_string_lossy()
            .into_owned();
        let mut bytes = Vec::new();
        member.read_to_end(&mut bytes)?;
        files.push(BrowserFile { name, bytes });
    }
    Ok(files)
}

fn unrar(file: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let mut archive = rar_reader::Archive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
    let mut files = Vec::new();
    for i in 0..archive.entries().len() {
        let entry = &archive.entries()[i];
        if !entry.is_file() {
            continue;
        }
        let name = entry.sanitized_path().map_err(invalid)?;
        let mut bytes = Vec::new();
        archive.extract(i, &mut bytes).map_err(invalid)?;
        files.push(BrowserFile { name, bytes });
    }
    Ok(files)
}

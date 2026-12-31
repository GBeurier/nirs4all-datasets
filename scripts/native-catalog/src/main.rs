// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
mod audit;
mod catalog;
mod pages;
mod projection;

const INDEX: &str = "catalog/index.json";
const ECOSIS: &str = "src/nirs4all_datasets/public_pull/ecosis_recipes.json";
const MEASURED: &str = "src/nirs4all_datasets/public_pull/measured.json";
const OTHER: &str = "src/nirs4all_datasets/public_pull/other_recipes.json";
const REGISTRY: &str = "src/nirs4all_datasets/public_pull/registry.json";
// Static original declarations extracted from the former Python-generated
// inventory where no existing data file declares the same origin.
const ORIGINALS: &str = "scripts/native-catalog/originals.json";
const REVIEWED: &str = "catalog/reviewed-tables.json";
const OUTPUT: &str = "crates/nirs4all-datasets-core/src/browser_origin_metadata.json";
const SOIL: &str = "zenodo_neospectra_soil_nir_ccby";
const BUTTER: &str = "padua_butter_nir";
const MAIZE: &str = "european_maize_mycotoxins";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn read(root: &Path, path: &str) -> Result<(Value, Vec<u8>)> {
    let bytes = fs::read(root.join(path))
        .map_err(|error| io::Error::new(error.kind(), format!("{path}: {error}")))?;
    let value =
        serde_json::from_slice(&bytes).map_err(|error| invalid(format!("{path}: {error}")))?;
    Ok((value, bytes))
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value> {
    value
        .get(name)
        .ok_or_else(|| invalid(format!("Missing {name}")).into())
}

fn object(value: &Value) -> Result<&Map<String, Value>> {
    value
        .as_object()
        .ok_or_else(|| invalid("Expected an object").into())
}

fn array(value: &Value) -> Result<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| invalid("Expected an array").into())
}

fn string(value: &Value) -> Result<&str> {
    value
        .as_str()
        .ok_or_else(|| invalid("Expected a string").into())
}

fn direct_file(file: &Value, filename_key: &str) -> Result<Value> {
    let url = string(field(file, "url")?)?;
    if !url.starts_with("https://") {
        return Err(invalid(format!("Expected a direct HTTPS URL: {url}")).into());
    }
    Ok(json!({
        "name": string(field(file, filename_key)?)?,
        "url": url,
        "sha256": file["sha256"],
        "size": file["size"],
    }))
}

fn safe_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
}

fn manifest(provider: &str, locator: &str, files: Vec<Value>) -> Result<Value> {
    let mut names = HashSet::new();
    for file in &files {
        let name = string(field(file, "name")?)?;
        if !safe_name(name) || !names.insert(name.to_lowercase()) {
            return Err(invalid(format!("Invalid or duplicate origin filename {name:?}")).into());
        }
    }
    if locator.is_empty() || (files.is_empty() && provider != "mendeley") {
        return Err(invalid(format!("Empty origin inventory for {locator}")).into());
    }
    Ok(json!({ "provider": provider, "locator": locator, "files": files }))
}

fn direct_manifest(files: Vec<Value>) -> Result<Value> {
    let locator = files
        .first()
        .and_then(|file| file["url"].as_str())
        .ok_or_else(|| invalid("Empty direct origin inventory"))?
        .to_owned();
    manifest("url", &locator, files)
}

fn ecosis_manifest(recipe: &Value) -> Result<Value> {
    let blocks: Vec<_> = match recipe.get("blocks").map(object).transpose()? {
        Some(blocks) if !blocks.is_empty() => blocks.values().collect(),
        _ => vec![recipe],
    };
    let mut files = Vec::new();
    for block in blocks {
        files.push(ecosis_file(block)?);
        if let Some(joins) = block.get("joins") {
            for join in array(joins)? {
                files.push(ecosis_file(join)?);
            }
        } else if let Some(join) = block.get("join") {
            files.push(ecosis_file(join)?);
        }
    }
    direct_manifest(files)
}

fn ecosis_file(file: &Value) -> Result<Value> {
    // These recipes declare URLs and names, without original checksums/sizes.
    direct_file(
        &json!({"url": file["url"], "name": file["filename"]}),
        "name",
    )
}

fn measured_manifest(recipe: &Value, descriptor: &Value) -> Result<Value> {
    let files = array(field(recipe, "files")?)?;
    let hashes: Vec<_> = files.iter().map(|file| &file["sha256"]).collect();
    let expected = array(field(field(descriptor, "provenance")?, "raw_sha256")?)?;
    if !hashes.into_iter().eq(expected) {
        return Err(invalid("Measured files differ from descriptor origin hashes").into());
    }
    direct_manifest(
        files
            .iter()
            .map(|file| direct_file(file, "filename"))
            .collect::<Result<_>>()?,
    )
}

fn rod_manifest(recipe: &Value) -> Result<Value> {
    let files = array(field(recipe, "codes")?)?
        .iter()
        .map(|code| {
            let code = string(code)?;
            direct_file(
                &json!({
                    "name": format!("{code}.rod"),
                    "url": format!("https://solsa.crystallography.net/rod/{code}.rod"),
                }),
                "name",
            )
        })
        .collect::<Result<Vec<_>>>()?;
    direct_manifest(files)
}

fn declared_manifest(declaration: &Value, module: &str) -> Result<Value> {
    if declaration["module"] != module {
        return Err(invalid("Original declaration differs from registry module").into());
    }
    let provider = string(field(declaration, "provider")?)?;
    let files = array(field(declaration, "files")?)?;
    match provider {
        "url" => direct_manifest(
            files
                .iter()
                .map(|file| direct_file(file, "name"))
                .collect::<Result<_>>()?,
        ),
        "mendeley" | "figshare" | "zenodo" => manifest(
            provider,
            string(field(declaration, "locator")?)?,
            files.to_vec(),
        ),
        _ => Err(invalid(format!("Unsupported original provider {provider:?}")).into()),
    }
}

fn measured_table(id: &str, recipe: &Value, descriptor: &Value) -> Result<Value> {
    let [original] = array(field(recipe, "files")?)? else {
        return Err(invalid("Expected one original table").into());
    };
    let mut table = object(original)?.clone();
    table.insert("resource_id".into(), field(original, "filename")?.clone());
    table.insert("metadata_constants".into(), json!({}));
    if id == BUTTER {
        let mut labels = BTreeMap::new();
        for (raw, name) in object(field(recipe, "labels")?)? {
            labels.insert(string(name)?, raw.as_str());
        }
        let mut metadata = Map::new();
        let mut targets = Map::new();
        for variable in array(field(descriptor, "variables")?)? {
            let name = string(field(variable, "name")?)?;
            match variable["role"].as_str() {
                Some("metadata") => {
                    metadata.insert(
                        name.into(),
                        json!(labels.get(name).copied().unwrap_or(name)),
                    );
                }
                Some("target") => {
                    let raw = labels
                        .get(name)
                        .ok_or_else(|| invalid(format!("Missing origin column for {name}")))?;
                    targets.insert(name.into(), json!(raw));
                }
                _ => {}
            }
        }
        table.insert("sample_column".into(), json!("ID"));
        table.insert("reference_sheet".into(), json!("Chemichal"));
        table.insert("metadata_columns".into(), Value::Object(metadata));
        table.insert("target_columns".into(), Value::Object(targets));
    } else {
        if recipe["reader"] != "single" || recipe["layout"] != "maize" {
            return Err(invalid("Original maize table recipe changed").into());
        }
        table.insert("sample_column".into(), json!("sample"));
        table.insert("unique_sample_observations".into(), json!(true));
        table.insert("metadata_columns".into(), json!({"sample": "sample"}));
        table.insert("target_columns".into(), json!({"DON": "DON", "ZON": "ZON"}));
    }
    Ok(Value::Object(table))
}

fn soil_table(manifest: &Value) -> Result<Value> {
    let [original] = array(field(manifest, "files")?)? else {
        return Err(invalid("Expected one original soil table").into());
    };
    let name = field(original, "name")?;
    let url = field(original, "url")?;
    Ok(json!({
        "url": url,
        "filename": name,
        "resource_id": name,
        "sample_column": null,
        "metadata_columns": {},
        "metadata_prefix_count": 13,
        "generated_observation_identity": true,
        "observation_id_width": 5,
        "metadata_constants": {"dataset_id": SOIL, "origin_url": url},
    }))
}

fn standard_tables(root: &Path, id: &str, descriptor: &Value) -> Result<Vec<Value>> {
    if !safe_name(id) {
        return Err(invalid(format!("Unsafe dataset ID {id:?}")).into());
    }
    let path = format!("datasets/{id}/manifest.json");
    let (manifest, _) = read(root, &path)?;
    if manifest["dataset_id"] != id {
        return Err(invalid(format!("{path}: unexpected dataset ID")).into());
    }
    let mut names = HashSet::from(["m.csv".to_owned(), "y.csv".to_owned()]);
    let mut expected = Vec::new();
    for source in array(field(descriptor, "sources")?)? {
        let source_id = string(field(source, "source_id")?)?;
        let filename = format!("{source_id}.csv");
        if !safe_name(source_id) || !names.insert(filename.to_lowercase()) {
            return Err(invalid(format!(
                "{path}: unsafe or duplicate source ID {source_id:?}"
            ))
            .into());
        }
        expected.push(filename);
    }
    expected.push("M.csv".into());
    expected.push("Y.csv".into());
    let raw = array(field(&manifest, "files")?)?;
    let mut tables = Vec::new();
    for filename in expected {
        let raw_path = format!("raw/{filename}");
        let mut entries = raw
            .iter()
            .filter(|file| file["path"] == raw_path && file["role"] == "raw");
        let Some(file) = entries.next() else {
            if filename == "Y.csv" {
                continue;
            }
            return Err(invalid(format!("{path}: missing {raw_path}")).into());
        };
        if entries.next().is_some() {
            return Err(invalid(format!("{path}: duplicate {raw_path}")).into());
        }
        let hash = string(field(file, "sha256")?)?;
        if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid(format!("{path}: invalid SHA-256 for {raw_path}")).into());
        }
        let size = file["size"]
            .as_u64()
            .filter(|size| *size > 0)
            .ok_or_else(|| invalid(format!("{path}: invalid size for {raw_path}")))?;
        tables.push(json!({"name": filename, "sha256": hash, "size_bytes": size}));
    }
    Ok(tables)
}

fn generate(root: &Path) -> Result<Value> {
    let (index, index_bytes) = read(root, INDEX)?;
    catalog::check(root, &index)?;
    let mut sources = BTreeMap::new();
    for path in [ECOSIS, MEASURED, OTHER, REGISTRY, ORIGINALS, REVIEWED] {
        sources.insert(path, read(root, path)?);
    }
    let ecosis = &sources[ECOSIS].0;
    let measured = &sources[MEASURED].0;
    let other = &sources[OTHER].0;
    let declarations = &sources[ORIGINALS].0;
    let registry = field(&sources[REGISTRY].0, "datasets")?;

    let mut datasets = Map::new();
    let mut recipes = Map::new();
    let mut manifests = Map::new();
    let mut standardized = Map::new();
    let mut contracts = Map::new();
    for (id, entry) in object(field(&index, "datasets")?)? {
        let Some(registration) = registry.get(id).or_else(|| {
            declarations.get(id).filter(|r| {
                matches!(
                    r["module"].as_str(),
                    Some("native_ftir_plastics" | "native_potato_manitoba_v3")
                )
            })
        }) else {
            continue;
        };
        let descriptor = &entry["descriptor"];
        if entry["tier"] != "public" || descriptor["tier"] != "public" {
            continue;
        }
        let retrieval = field(entry, "retrieval")?;
        datasets.insert(
            id.clone(),
            json!({"descriptor": descriptor, "retrieval": retrieval}),
        );
        let mut tables = standard_tables(root, id, descriptor)?;
        let revision = &sources[REVIEWED].0[id];
        if let Some(replacements) = revision.get("replacements") {
            for (name, item) in object(replacements)? {
                let Some(table) = tables.iter_mut().find(|t| t["name"] == *name) else {
                    return Err(invalid(format!("{id}: missing table {name}")).into());
                };
                let hash = string(field(item, "sha256")?)?;
                if !matches!(name.as_str(), "Y.csv" | "M.csv")
                    || item["prior_sha256"] != table["sha256"]
                    || hash.len() != 64
                    || !hash.bytes().all(|b| b.is_ascii_hexdigit())
                    || item["size_bytes"].as_u64().unwrap_or(0) == 0
                {
                    return Err(invalid(format!("{id}: incompatible review for {name}")).into());
                }
                table["sha256"] = json!(hash);
                table["size_bytes"] = item["size_bytes"].clone();
            }
        }
        standardized.insert(id.clone(), json!(tables));
        let (card, _) = read(root, &format!("datasets/{id}/card.json"))?;
        let identity = &card["curation"]["identity"];
        if identity["sample_id_available"] != descriptor["ids"]["sample_id_available"]
            || card["identity"]["id"] != *id
        {
            return Err(invalid(format!("{id}: review the sample identity contract")).into());
        }
        contracts.insert(
            id.clone(),
            json!({
                "categorical":[], "target_review":revision["proof"],
                "identity": identity["method"], "columns": identity["source_columns"],
                "sample_status": identity["status"], "paired_targets": false,
            }),
        );
        if let Some(recipe) = ecosis.get(id) {
            let mut recipe = object(recipe)?.clone();
            // The provider file may still label identifiers and covariates as
            // responses. Preserve their original input names for IO metadata.
            for field in array(&descriptor["variables"])? {
                if field["role"] != "metadata" {
                    continue;
                }
                let name = string(&field["name"])?;
                let Some(column) = recipe
                    .get_mut("target_columns")
                    .and_then(Value::as_object_mut)
                    .and_then(|m| m.shift_remove(name))
                else {
                    continue;
                };
                if !matches!(
                    field["semantic_role"].as_str(),
                    Some("derived" | "provenance")
                ) {
                    let mapping = recipe
                        .get_mut("metadata_columns")
                        .and_then(Value::as_object_mut)
                        .ok_or("missing metadata mapping")?;
                    if mapping
                        .insert(name.into(), column.clone())
                        .is_some_and(|prior| prior != column)
                    {
                        return Err(invalid(format!(
                            "{id}: conflicting provider metadata for {name}"
                        ))
                        .into());
                    }
                }
            }
            let mut constants = json!({"ecosis_resource_id": recipe.get("resource_id")});
            if recipe.get("child").is_some_and(|child| child == true) {
                constants["SpectralRep"] = json!(1);
            }
            recipe.insert("metadata_constants".into(), constants);
            recipes.insert(id.clone(), Value::Object(recipe));
        }
        let route = retrieval["routes"]
            .get(0)
            .ok_or_else(|| invalid(format!("{id}: missing retrieval route")))?;
        if route["id"] != "public_origin_recipe"
            || route["access"] != "open"
            || route["automated_download_allowed"] != true
        {
            continue;
        }
        let module = string(field(registration, "module")?)?;
        let original = match module {
            "ecosis" => field(ecosis, id).and_then(ecosis_manifest),
            "measured" => {
                field(measured, id).and_then(|recipe| measured_manifest(recipe, descriptor))
            }
            "other" if other.get(id).is_some() => field(other, id).and_then(rod_manifest),
            // These origins require server-issued authorization.
            "fairdata" | "harvard_forage" => continue,
            _ => field(declarations, id)
                .and_then(|declaration| declared_manifest(declaration, module)),
        }
        .map_err(|error| invalid(format!("{id}: {error}")))?;
        if id == SOIL {
            recipes.insert(id.clone(), soil_table(&original)?);
        } else if matches!(id.as_str(), BUTTER | MAIZE) {
            recipes.insert(
                id.clone(),
                measured_table(id, field(measured, id)?, descriptor)?,
            );
        }
        manifests.insert(id.clone(), original);
    }

    let mut all_recipes = Sha256::new();
    let mut recipe_sources = Map::new();
    for (index, (path, (_, bytes))) in sources.iter().enumerate() {
        if index != 0 {
            all_recipes.update(b"\0");
        }
        all_recipes.update(bytes);
        recipe_sources.insert(
            (*path).into(),
            json!(format!("{:x}", Sha256::digest(bytes))),
        );
    }

    let mut value = json!({
        "schema": "nirs4all.datasets.browser-origin-metadata.v1",
        "index_sha256": format!("{:x}", Sha256::digest(index_bytes)),
        "recipes_sha256": format!("{:x}", all_recipes.finalize()),
        "recipe_sources": recipe_sources,
        "datasets": datasets,
        "table_recipes": recipes,
        "original_manifests": manifests,
        "standard_tables": standardized,
        "standard_contracts": contracts,
    });
    value.sort_all_objects();
    Ok(value)
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let check = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [arg, dest] if arg == "--pages" => return pages::build(&root, Path::new(dest)),
        [arg, dest] if arg == "--audit" => return audit::audit(Path::new(dest)),
        [] => false,
        [arg] if arg == "--check" => true,
        [arg] if arg == "--help" || arg == "-h" => {
            println!(
                "Usage: nirs4all-datasets-native-catalog [--check | --pages DIR | --audit DIR]"
            );
            return Ok(());
        }
        _ => return Err(invalid("Expected --check, --pages DIR, --audit DIR or --help").into()),
    };
    let value = generate(&root)?;
    let count = object(&value["datasets"])?.len();
    let mut bytes = serde_json::to_vec(&value)?;
    bytes.push(b'\n');
    let output = root.join(OUTPUT);
    if check {
        if fs::read(output)? != bytes {
            return Err(invalid("Browser origin metadata is stale; run the native catalog generator without --check").into());
        }
    } else {
        fs::write(output, &bytes)?;
    }
    println!(
        "Browser origin metadata: {count} public descriptors; {} bytes; no dataset payloads",
        bytes.len()
    );
    Ok(())
}

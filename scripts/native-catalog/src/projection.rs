// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Public Pages data assembled from the versioned registry and reviewed display metadata.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};

use regex::Regex;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SPECTRAL: &[&str] = &["curve", "score_plot", "xy"];

fn read(path: &Path) -> Result<Value> {
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))?)
}

fn object(value: &Value) -> Result<&Map<String, Value>> {
    value
        .as_object()
        .ok_or_else(|| "expected a JSON object".into())
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn items(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flatten()
}

fn truth(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
    }
}

fn first<'a>(left: &'a Value, right: &'a Value) -> &'a Value {
    if truth(left) {
        left
    } else {
        right
    }
}

fn required_text<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value[field]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing {field}").into())
}

fn integer(value: &Value) -> Result<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .ok_or_else(|| format!("expected a nonnegative integer, got {value}").into())
}

fn select(value: &Value, fields: &[&str]) -> Map<String, Value> {
    fields
        .iter()
        .filter_map(|&key| value.get(key).map(|field| (key.to_owned(), field.clone())))
        .collect()
}

fn remove(value: &mut Value, fields: &[&str]) {
    if let Some(fields_map) = value.as_object_mut() {
        for field in fields {
            fields_map.shift_remove(*field);
        }
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// Reviewed edition digests use sorted keys and Python's compact JSON float
// spelling. Output JSON keeps source order because it drives UI ordering.
fn canonical_json(value: &Value, out: &mut String) -> Result<()> {
    match value {
        Value::Object(object) => {
            out.push('{');
            for (index, (key, value)) in object
                .iter()
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .enumerate()
            {
                if index != 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key)?);
                out.push(':');
                canonical_json(value, out)?;
            }
            out.push('}');
        }
        Value::Array(values) => {
            out.push('[');
            for (index, value) in values.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                canonical_json(value, out)?;
            }
            out.push(']');
        }
        Value::Number(number) if number.is_f64() => {
            let text = number.to_string();
            if let Some((mantissa, exponent)) = text.split_once('e') {
                let exponent: i32 = exponent.parse()?;
                out.push_str(&format!("{mantissa}e{exponent:+03}"));
            } else if let Some(digits) = text
                .strip_prefix("0.0000")
                .filter(|digits| digits.starts_with(|digit: char| matches!(digit, '1'..='9')))
            {
                write_small_float(out, "", digits);
            } else if let Some(digits) = text
                .strip_prefix("-0.0000")
                .filter(|digits| digits.starts_with(|digit: char| matches!(digit, '1'..='9')))
            {
                write_small_float(out, "-", digits);
            } else {
                out.push_str(&text);
            }
        }
        value => out.push_str(&serde_json::to_string(value)?),
    }
    Ok(())
}

fn write_small_float(out: &mut String, sign: &str, digits: &str) {
    let (leading, trailing) = digits.split_at(1);
    out.push_str(sign);
    out.push_str(leading);
    if !trailing.is_empty() {
        out.push('.');
        out.push_str(trailing);
    }
    out.push_str("e-05");
}

fn edition(value: &Value) -> Result<String> {
    let mut text = String::new();
    canonical_json(value, &mut text)?;
    Ok(sha(text.as_bytes()))
}

fn check_and_write(path: &Path, bytes: &[u8], private: &Regex) -> Result<()> {
    if private.is_match(std::str::from_utf8(bytes)?) {
        return Err(format!("check public metadata in {}", path.display()).into());
    }
    fs::write(path, bytes)?;
    Ok(())
}

fn write_json(path: &Path, value: &Value, private: &Regex) -> Result<()> {
    check_and_write(path, &serde_json::to_vec(value)?, private)
}

fn project_statistics(spectral: &mut Value, tier: &Value, restricted: bool) {
    let scores = &spectral["score_plot"];
    if truth(scores) && (matches!(tier.as_str(), Some("private" | "public_origin")) || restricted) {
        let mut aggregate = select(scores, &["explained_variance_ratio"]);
        if !restricted && scores["grid"] == 32 && scores["projected"].is_i64() {
            let cells = list(&scores["points"])
                .iter()
                .filter(|cell| cell["count"].as_i64().is_some_and(|count| count > 1))
                .map(|cell| Value::Object(select(cell, &["x", "y", "count"])))
                .collect::<Vec<_>>();
            if !cells.is_empty() {
                aggregate.insert("grid".into(), scores["grid"].clone());
                aggregate.insert("projected".into(), scores["projected"].clone());
                aggregate.insert("points".into(), json!(cells));
            }
        }
        spectral["score_plot"] = Value::Object(aggregate);
    }
    if restricted {
        if let Some(profile) = spectral.get_mut("profile") {
            remove(profile, &["diagnostics"]);
        }
        if truth(&spectral["curve"]) {
            spectral["curve"] = Value::Object(select(
                &spectral["curve"],
                &[
                    "axis",
                    "mean",
                    "median",
                    "q05",
                    "q25",
                    "q75",
                    "q95",
                    "relative",
                    "nativeAxis",
                ],
            ));
        }
    }
}

fn project_card(card: &mut Value, tier: &Value, restricted: bool, private: &Regex) -> Result<()> {
    // Historical cards retain their original qualification metadata on disk.
    if tier == "public_origin" {
        for section in ["identity", "governance"] {
            if card[section]["tier"] == "private" {
                card[section]["tier"] = tier.clone();
            }
        }
    }
    if let Some(sources) = card.get_mut("sources").and_then(Value::as_array_mut) {
        for source in sources {
            if truth(&source["spectral"]) {
                project_statistics(&mut source["spectral"], tier, restricted);
            }
            if restricted {
                remove(source, &["assets", "warnings"]);
            }
        }
    }
    if restricted {
        remove(
            card,
            &["curation", "variable_join_key", "assets", "warnings"],
        );
        if let Some(alignment) = card.get_mut("alignment") {
            remove(
                alignment,
                &["identity", "repetition_semantics", "source_coverage"],
            );
        }
    }
    if let Some(variables) = card.get_mut("variables").and_then(Value::as_array_mut) {
        for variable in variables {
            if restricted {
                // Restricted previews include the dictionary, edition flag and
                // counts. Histogram endpoints and quartiles can identify values.
                let unverified = variable["statistics_status"] == "unverified_for_this_edition";
                *variable = Value::Object(select(
                    variable,
                    &[
                        "name",
                        "role",
                        "type",
                        "unit",
                        "semantic_role",
                        "denominator",
                        "stats",
                    ],
                ));
                if unverified {
                    variable["statistics_status"] = json!("unverified_for_this_edition");
                }
                if let Some(stats) = variable.get_mut("stats") {
                    *stats = Value::Object(select(stats, &["n", "n_missing", "n_classes"]));
                }
            } else if let Some(stats) = variable.get_mut("stats") {
                if private.is_match(&serde_json::to_string(&stats["top_classes"])?) {
                    remove(stats, &["top_classes"]);
                }
            }
        }
    }
    Ok(())
}

fn project_descriptor(descriptor: &mut Value, restricted: bool) {
    if let Some(reproducibility) = descriptor.get_mut("reproducibility") {
        remove(reproducibility, &["source_script_references"]);
    }
    if restricted {
        remove(descriptor, &["ids"]);
        if let Some(variables) = descriptor
            .get_mut("variables")
            .and_then(Value::as_array_mut)
        {
            for variable in variables {
                remove(variable, &["classes"]);
            }
        }
    }
}

// The scientific role and dependencies belong to the current dictionary,
// even if no target statistics were refreshed.
fn variable_directives(variable: &mut Value, field: &Value) {
    for key in ["semantic_role", "derived_from", "equivalent_to"] {
        if let Some(value) = field.get(key) {
            variable[key] = value.clone();
        } else {
            remove(variable, &[key]);
        }
    }
}

// Display the reviewed role dictionary over the historical, immutable signal
// qualification. A changed target never inherits a numeric plot or reference
// metric from another role, keyed edition or class encoding.
fn apply_review(card: &mut Value, descriptor: &Value, stats: &Value, review: &Value) -> Result<()> {
    if !truth(card) || !truth(descriptor) {
        return Ok(());
    }
    let id = required_text(descriptor, "id")?;
    let replacements = &review["replacements"];
    let recorded_y = card["curation"]["source_hashes"]["Y.csv"].as_str();
    let active_y = replacements["Y.csv"]["sha256"]
        .as_str()
        .or_else(|| stats["y_sha256"].as_str());
    // A distribution and its X–Y pairing have different inputs. An identified
    // change in M can invalidate a pairing even when Y is byte-identical.
    let same_y = active_y.map_or_else(|| !truth(review), |hash| Some(hash) == recorded_y);
    let same_m = !truth(&replacements["M.csv"])
        || replacements["M.csv"]["sha256"]
            .as_str()
            .is_some_and(|hash| Some(hash) == card["curation"]["source_hashes"]["M.csv"].as_str());
    let same_alignment = same_y && same_m;
    let fields = list(&descriptor["variables"]);
    let mut changed = truth(&stats["variables"]) || truth(review);
    let mut numeric = BTreeSet::new();
    let mut targets = Vec::new();
    let mut metadata = Vec::new();
    for field in fields {
        let name = required_text(field, "name")?;
        let original = list(&card["variables"]).iter().find(|x| x["name"] == name);
        let fresh = list(&stats["variables"]).iter().find(|x| x["name"] == name);
        let mut v = fresh.or(original).unwrap_or(field).clone();
        // Adding a missing unit or changing its spelling does not rescale the
        // measured values. A change of scale or reference basis still needs a
        // fresh summary, even if the table itself has not changed.
        let same_target = original.is_some_and(|v| {
            let unit = v["unit"].as_str();
            let current = field["unit"].as_str();
            v["role"] == "target"
                && v["type"] == field["type"]
                && (unit.is_none()
                    || unit == current
                    || matches!(
                        (unit, current),
                        (Some("% v/v"), Some("vol.-%"))
                            | (Some("um"), Some("µm"))
                            | (Some("mg/dL"), Some("mg/dl"))
                    ))
        });
        changed |=
            v["role"] != field["role"] || v["unit"] != field["unit"] || v["type"] != field["type"];
        // Metadata summaries describe the historical M column. They cannot follow
        // a replaced table or a field that is no longer of the same type.
        let outdated = if field["role"] == "target" {
            !(same_y && same_target)
        } else {
            original.is_some_and(|o| !same_m || o["type"] != field["type"])
        };
        if fresh.is_none() && outdated {
            v = field.clone();
            v["statistics_status"] = json!("unverified_for_this_edition");
            changed = true;
        }
        variable_directives(&mut v, field);
        for k in ["role", "unit", "type"] {
            if let Some(value) = field.get(k) {
                v[k] = value.clone()
            }
        }
        if v["normalization"].is_object() {
            v["normalization"]["unit"] = field["unit"].clone()
        }
        if field["role"] == "target" {
            if field["type"] == "numeric" && same_alignment && same_target {
                numeric.insert(name);
            }
            targets.push(v);
        } else {
            if original.is_some_and(|o| o["role"] == "target") {
                v = field.clone();
            }
            metadata.push(v);
        }
    }
    if !changed {
        if let Some(variables) = card["variables"].as_array_mut() {
            for variable in variables {
                if let Some(field) = fields.iter().find(|f| f["name"] == variable["name"]) {
                    variable_directives(variable, field);
                }
            }
        }
        if let Some(sources) = card["sources"].as_array_mut() {
            for source in sources {
                let pca = &stats["sources"][required_text(source, "source_id")?]["pca"];
                if pca["status"] == "constant_spectra" {
                    if source["n_observations"] != pca["rows"]
                        || truth(&source["spectral"]["score_plot"])
                    {
                        return Err(format!("{id}: PCA population changed").into());
                    }
                    source["spectral"]["pca"] = pca.clone();
                }
            }
        }
        return Ok(());
    }
    if truth(&stats["y_sha256"]) {
        let table = if truth(review) {
            &review["replacements"]["Y.csv"]["sha256"]
        } else {
            &Value::Null
        };
        if truth(table) && table != &stats["y_sha256"] {
            return Err(format!("{id}: stale reviewed statistics").into());
        }
        card["reviewed_references"] = json!({"engine":"nirs4all-methods","source_sha256":stats["y_sha256"],"edition":"2026-12-31"});
    }
    if truth(review) {
        card["reference_alignment"] = json!({"key":"observation_id","checks":review["proof"]});
    }
    if card["protocol_version"] == "native-1" {
        card["variable_join_key"] = json!("observation_id");
    }
    if card["curation"].is_object() {
        remove(
            &mut card["curation"],
            &[
                "mapping",
                "views",
                "variables",
                "warnings",
                "source_hashes",
                "source_values",
                "contract_sha256",
            ],
        );
    }
    card["reviewed_edition"] = json!({
        "date":"2026-12-31", "variables_sha256":edition(&descriptor["variables"])?,
        "integrity_scope": if card["protocol_version"]=="native-1" {"standard_profile"} else {"historical_qualification"},
    });
    targets.extend(metadata);
    card["variables"] = json!(targets);
    card["identity"]["description"] = descriptor["description"].clone();
    if let Some(sources) = card["sources"].as_array_mut() {
        for source in sources {
            let patch = &stats["sources"][required_text(source, "source_id")?];
            let spectral = &mut source["spectral"];
            if let Some(xy) = spectral.get_mut("xy").and_then(Value::as_array_mut) {
                let previous = xy.len();
                xy.retain(|p| p["target"].as_str().is_some_and(|k| numeric.contains(k)));
                if xy.len() < previous {
                    spectral["xy_status"] = json!("historical_profiles_excluded");
                }
            }
            if truth(patch) {
                spectral
                    .as_object_mut()
                    .ok_or("missing spectral record")?
                    .extend(select(patch, &["xy", "curve", "pca", "score_plot"]));
            }
        }
    }
    Ok(())
}

fn apply_display(slug: &str, card: &mut Value, display: &Value, study: &Value) -> Result<()> {
    if ["blocks", "modes", "images"]
        .iter()
        .any(|key| display.get(key).is_some())
        && (!truth(study) || display["study"] != edition(study)?)
    {
        return Err(format!("review display summaries for the new study edition of {slug}").into());
    }
    if display.get("blocks").is_some() && truth(card) {
        return Err(format!("{slug} has a new card; review the selected blocks").into());
    }
    if let Some(digest) = display.get("card") {
        if *digest != edition(card)? {
            return Err(
                format!("refresh display summaries for the new card edition of {slug}").into(),
            );
        }
        for (id, patch) in items(&display["sources"]) {
            let sources = card["sources"]
                .as_array_mut()
                .ok_or("missing card sources")?;
            let source = sources
                .iter_mut()
                .find(|source| source["source_id"] == id.as_str())
                .ok_or_else(|| format!("{slug} display refers to unknown source {id}"))?;
            source["spectral"]
                .as_object_mut()
                .ok_or("missing spectral metadata")?
                .extend(select(patch, SPECTRAL));
        }
        for (name, histogram) in items(&display["targets"]) {
            let variables = card["variables"]
                .as_array_mut()
                .ok_or("missing card variables")?;
            let target = variables
                .iter_mut()
                .find(|variable| variable["role"] == "target" && variable["name"] == name.as_str())
                .ok_or_else(|| format!("{slug} display refers to unknown target {name}"))?;
            target["histogram"] = histogram.clone();
        }
    }
    Ok(())
}

fn copy_images(
    root: &Path,
    out: &Path,
    slug: &str,
    display: &Value,
    sources: &[Value],
) -> Result<()> {
    let images = object(&display["images"])?;
    let manifest = object(&display["image_files"])?;
    let mut seen = BTreeSet::new();
    for (index, (id, image)) in images.iter().enumerate() {
        if !sources
            .iter()
            .any(|source| source["source_id"] == id.as_str())
        {
            return Err(format!("{slug} has an unbound preview").into());
        }
        let paths = std::iter::once(&image["composite"])
            .chain(image["planes"].as_array().ok_or("missing preview planes")?);
        for (panel, path) in paths.enumerate() {
            let name = format!("{slug}-scene-{index}-{panel}.png");
            if path != &format!("data/{name}") {
                return Err(format!("{slug} has an unexpected preview path").into());
            }
            let image_path = root.join("catalog/display/images").join(&name);
            if !fs::symlink_metadata(&image_path)?.file_type().is_file() {
                return Err(format!("{slug} preview is not a regular file").into());
            }
            let bytes = fs::read(image_path)?;
            let valid_png = bytes.len() >= 33
                && bytes.starts_with(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR")
                && [16, 20].iter().all(|index| {
                    let dimension =
                        u32::from_be_bytes(bytes[*index..index + 4].try_into().unwrap());
                    (1..=200).contains(&dimension)
                })
                && bytes[24] == 8
                && matches!(bytes[25], 4 | 6);
            if !valid_png || manifest.get(&name).and_then(Value::as_str) != Some(&sha(&bytes)) {
                return Err(format!("{slug} has an unexpected preview for {name}").into());
            }
            fs::write(out.join(&name), bytes)?;
            seen.insert(name);
        }
    }
    if seen.len() != manifest.len() {
        return Err(format!("{slug} has an inconsistent preview manifest").into());
    }
    Ok(())
}

fn access_info(
    entry: &Value,
    index: &Value,
    study: &Value,
    review: &Value,
    native: Option<&Value>,
) -> Value {
    let plan = &index["retrieval"];
    let routes = list(&plan["routes"]);
    let recipe = routes.iter().find(|route| {
        route["id"] == "public_origin_recipe"
            && (route["method"] == "delegate"
                || (route["method"] == "raw_retrieve"
                    && route["canonicalization"]["engine"] == "rust_recipe"))
    });
    let local = index["descriptor"]["tier"] == "public" && native.is_some();
    let direct = local
        && native.is_some_and(|capabilities| {
            capabilities["originals"] == true && !list(&capabilities["sources"]).is_empty()
        });
    let raw_routes =
        if !truth(&study["dataset"]) && truth(&study["raw_count"]) && study["id"] == entry["id"] {
            std::slice::from_ref(&study["route"])
        } else {
            routes
        };
    let open = raw_routes.iter().any(|route| {
        route["method"] == "raw_retrieve"
            && route.get("access").is_none_or(|value| value == "open")
            && route.get("automated_download_allowed").is_none_or(truth)
    });
    let study_access = entry["access"].as_str().unwrap_or_default();
    let (mode, action) = if matches!(study_access, "Duplicate" | "Embargo" | "Withdrawn") {
        ("archive", study_access)
    } else if plan["status"] == "token_required" {
        ("gated", "Token")
    } else if review["originReview"] == "restricted" || index["descriptor"]["tier"] == "private" {
        ("gated", "Provider")
    } else if study_access == "Request access" {
        ("gated", "Request")
    } else if let Some(route) = recipe {
        if direct
            && plan["status"] == "raw_reproducible"
            && truth(&plan["public_retrievable"])
            && route["access"] == "open"
            && truth(&route["automated_download_allowed"])
        {
            ("direct", "Recipe")
        } else if plan["status"] == "manual_only" {
            ("gated", "Guestbook")
        } else {
            ("external", "Provider")
        }
    } else if !local && open {
        ("external", "Files")
    } else {
        ("external", "Provider")
    };
    json!({
        "access": action, "accessMode": mode, "retrievalStatus": plan["status"], "localRecipe": local && (matches!(mode, "direct" | "external") || action == "Guestbook"),
        "recipeVersion": recipe.map(|route| &route["canonicalization"]["recipe_version"]),
    })
}

fn catalog_entries(bank: &Value, studies: &[Value]) -> Result<Map<String, Value>> {
    let mut entries = Map::new();
    for entry in bank["datasets"]
        .as_array()
        .ok_or("missing catalog entries")?
    {
        let slug = required_text(entry, "id")?;
        if entries.insert(slug.into(), entry.clone()).is_some() {
            return Err(format!("duplicate catalog identifier {slug}").into());
        }
    }
    for study in studies {
        let sid = required_text(study, "id")?;
        let slug = study["dataset"].as_str().unwrap_or_default();
        let entry = if slug.is_empty() {
            if entries.contains_key(sid) {
                continue;
            }
            entries.entry(sid.to_owned()).or_insert_with(|| json!({
                "id": sid, "name": study["title"], "tier": "public_origin",
                "domain": study["domain"], "spectro_family": study["technique"],
                "n_sources": if truth(&study["blocks"]) { &study["blocks"] } else { &Value::Null },
            }))
        } else if let Some(entry) = entries.get_mut(slug) {
            if entry["tier"] == "anonymized" {
                continue;
            }
            entry
        } else {
            continue;
        };
        entry["study_id"] = study["id"].clone();
        entry["access"] = study["access"].clone();
    }
    Ok(entries)
}

fn validated_availability(value: &Value) -> Result<()> {
    if object(value)?.keys().any(|key| {
        !matches!(
            key.as_str(),
            "originals" | "sources" | "formats" | "editions" | "nativeOnly"
        )
    }) || !value["originals"].is_boolean()
        || !value["sources"].as_array().is_some_and(|sources| {
            sources
                .iter()
                .all(|source| source.as_str().is_some_and(|s| !s.is_empty()))
        })
    {
        return Err("invalid native availability".into());
    }
    if let Some(native) = value.get("nativeOnly") {
        let sources = list(&value["sources"]);
        if !native
            .as_array()
            .is_some_and(|ids| !ids.is_empty() && ids.iter().all(|id| sources.contains(id)))
        {
            return Err("native-only source missing from provider inventory".into());
        }
    }
    Ok(())
}

fn image_credit(
    tier: &Value,
    restricted: bool,
    study: &Value,
    descriptor: &Value,
    review: &Value,
) -> Result<Value> {
    let declared = first(
        &study["source_license"],
        &descriptor["governance"]["license"],
    );
    let url = study["url"].as_str().unwrap_or_default();
    let host = url
        .split_once("://")
        .filter(|(scheme, _)| matches!(*scheme, "http" | "https"))
        .map(|(_, rest)| rest.split(['/', '?', '#']).next().unwrap_or_default())
        .filter(|host| !host.is_empty() && !host.contains(['@', ' ']));
    if matches!(tier.as_str(), Some("private" | "public_origin"))
        || restricted
        || review["originLicense"] != "CC-BY-4.0"
        || declared != "CC-BY-4.0"
        || !truth(&study["title"])
        || host.is_none()
    {
        return Err("unauthorized spatial preview".into());
    }
    Ok(json!({"title":study["title"], "url":study["url"]}))
}

fn signal_status(
    blocks: &[Value],
    visible: usize,
    descriptor: &Value,
    selected: bool,
) -> &'static str {
    if selected {
        "Selected blocks"
    } else if blocks.is_empty() {
        if truth(descriptor) {
            "Descriptor only"
        } else {
            "Source record"
        }
    } else if visible == blocks.len() {
        "All sources"
    } else if visible != 0 {
        "Some sources"
    } else if blocks.iter().all(|block| {
        block["spectral"]["profile"]["integrity"]["finite_ratio"].as_f64() == Some(0.0)
    }) {
        "No finite signal"
    } else {
        "No curve in review"
    }
}

pub fn project(root: &Path, out: &Path) -> Result<()> {
    fs::create_dir_all(out)?;
    if !fs::symlink_metadata(out)?.file_type().is_dir() || fs::read_dir(out)?.next().is_some() {
        return Err("public data destination must be an empty directory".into());
    }
    let private = Regex::new(
        r"(?i)[\w.+-]+@[\w.-]+\.[A-Za-z]{2,}|mailto:|/(?:home|Users|mnt)/|[A-Za-z]:\\\\|\.claims\.gz",
    )?;
    let identifier = Regex::new(r"\A[A-Za-z0-9_-]+\z")?;
    let catalog = root.join("catalog");
    let display_dir = catalog.join("display");
    let registry = read(&catalog.join("studies.json"))?;
    let bank: Value = yaml_serde::from_str(&fs::read_to_string(catalog.join("datasets.yaml"))?)?;
    let index = read(&catalog.join("index.json"))?;
    let metadata = read(&display_dir.join("coverage.json"))?;
    let displays = read(&display_dir.join("summaries.json"))?;
    let availability = read(&display_dir.join("native.json"))?;
    let local_inputs = read(&display_dir.join("local-inputs.json"))?;
    for (id, inputs) in object(&local_inputs)? {
        if index["datasets"][id]["descriptor"]["tier"] != "public_origin"
            || availability.get(id).is_some()
            || !inputs.as_array().is_some_and(|kinds| {
                !kinds.is_empty()
                    && kinds.iter().all(|k| {
                        matches!(
                            k.as_str(),
                            Some("originals" | "standard_tables" | "canonical")
                        )
                    })
            })
        {
            return Err(format!("invalid offline capabilities for {id}").into());
        }
    }
    let literature = read(&display_dir.join("literature.json"))?;
    let withheld = catalog.join("withheld.yaml");
    let reviewed = read(&catalog.join("reviewed-tables.json"))?;
    let stats = read(&display_dir.join("reviewed-statistics.json"))?;
    let science = read(&display_dir.join("scientific-reviews.json"))?;
    let nature = read(&display_dir.join("variable-nature.json"))?;
    let origin_reviews = read(&display_dir.join("origin-reviews.json"))?;
    let held: BTreeSet<String> = if withheld.is_file() {
        yaml_serde::from_str::<Option<_>>(&fs::read_to_string(withheld)?)?.unwrap_or_default()
    } else {
        BTreeSet::new()
    };
    let measured = read(&root.join("src/nirs4all_datasets/public_pull/measured.json"))?;
    let metric_inventory = read(&root.join("src/nirs4all_datasets/qualify/metric_inventory.json"))?;
    let help: Value = serde_json::from_str(include_str!("../metric-help.json"))?;
    let study_rows = registry["studies"].as_array().ok_or("missing studies")?;
    let mut studies = BTreeMap::new();
    for study in study_rows {
        let sid = required_text(study, "id")?;
        if !identifier.is_match(sid) || studies.insert(sid, study).is_some() {
            return Err(format!("invalid or duplicate study identifier {sid}").into());
        }
    }

    let entries = catalog_entries(&bank, study_rows)?;
    let records = object(&metadata["records"])?;
    if metadata["date"] != registry["as_of"]
        || entries
            .keys()
            .filter(|id| !held.contains(*id))
            .collect::<BTreeSet<_>>()
            != records.keys().collect::<BTreeSet<_>>()
        || object(&displays)?
            .keys()
            .chain(object(&availability)?.keys())
            .chain(object(&local_inputs)?.keys())
            .chain(object(&literature)?.keys())
            .any(|id| !records.contains_key(id))
    {
        return Err("refresh the reviewed catalog statistics".into());
    }
    let fields = object(&metadata["fields"])?;
    let mut coverage_by_field = Map::new();
    let mut counts = Map::new();
    let mut historical = 0;
    let mut gained = 0;
    let mut added = 0;
    let mut conflicts = 0;
    let mut documented = 0;
    let mut rows = Vec::new();
    let mut seen_studies = BTreeSet::new();

    for (slug, entry) in entries {
        if held.contains(&slug) {
            if truth(&entry["has_card"]) {
                return Err(format!("{slug} has a new card; reassess the catalog hold").into());
            }
            continue;
        }
        if !identifier.is_match(&slug) || matches!(slug.as_str(), "audit" | "catalog" | "landing") {
            return Err(format!("invalid public record identifier {slug}").into());
        }
        if !matches!(
            entry["tier"].as_str(),
            Some("public" | "public_origin" | "private")
        ) || truth(&entry["is_stale"])
        {
            return Err(format!("{slug} has an unsupported tier or stale catalog metadata").into());
        }
        let sid = entry["study_id"].as_str();
        let null = Value::Null;
        let study = if let Some(sid) = sid {
            if !seen_studies.insert(sid.to_owned()) {
                return Err(format!("duplicate public study identifier {sid}").into());
            }
            studies.get(sid).copied().ok_or("missing study binding")?
        } else {
            historical += 1;
            &null
        };
        let empty = json!({});
        let study = if study.is_null() { &empty } else { study };
        let review = &records[&slug];
        let info = &review["review"];
        let display = &displays[&slug];
        let resolved = &index["datasets"][&slug];
        let native = availability.get(&slug);
        if let Some(native) = native {
            validated_availability(native)?;
        }

        let datasets = root.join("datasets").join(&slug);
        let mut card = if truth(&entry["has_card"]) {
            let path = datasets.join("card.json");
            if !fs::symlink_metadata(&path)?.file_type().is_file() {
                return Err(format!("{slug} card is not a regular file").into());
            }
            read(&path)?
        } else {
            json!({})
        };
        let mut descriptor = resolved["descriptor"].clone();
        if truth(&descriptor)
            && !truth(&card)
            && descriptor["reproducibility"]["qualification_status"] != "not_run"
        {
            return Err(format!("{slug} has no qualification card or documented reason").into());
        }
        if descriptor["tier"] == "anonymized"
            || card["identity"]["tier"] == "anonymized"
            || card["governance"]["tier"] == "anonymized"
        {
            return Err(format!("{slug} has an anonymized descriptor or card").into());
        }
        let access = access_info(&entry, resolved, study, review, native);
        let access_mode = required_text(&access, "accessMode")?;
        let tier = if truth(resolved) {
            &entry["tier"]
        } else {
            &null
        };
        let restricted = tier == "private"
            || access["access"] == "Token"
            || review["originReview"] == "restricted"
            || (tier == "public_origin" && access["retrievalStatus"] == "documented_only");
        let original_sources = list(&card["sources"]);
        let declared_channels = &entry["n_features_total"];
        let total_channels = if !original_sources.is_empty()
            && original_sources
                .iter()
                .all(|source| !source["n_variables"].is_null())
        {
            json!(original_sources
                .iter()
                .map(|source| integer(&source["n_variables"]))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .sum::<u64>())
        } else {
            declared_channels.clone()
        };

        apply_display(&slug, &mut card, display, study)?;
        let refreshed = &stats[&slug];
        if let Some(digest) = refreshed["y_sha256"].as_str() {
            if reviewed[&slug]["replacements"]["Y.csv"]["sha256"].is_null() {
                let manifest = read(&datasets.join("manifest.json"))?;
                if !list(&manifest["files"])
                    .iter()
                    .any(|f| f["path"] == "raw/Y.csv" && f["sha256"] == digest)
                {
                    return Err(format!(
                        "{slug}: reviewed statistics differ from the declared Y table"
                    )
                    .into());
                }
            }
        } else if !list(&refreshed["variables"]).is_empty()
            || items(&refreshed["sources"]).any(|(_, v)| v.get("xy").is_some())
        {
            return Err(
                format!("{slug}: reviewed reference statistics lack a Y table digest").into(),
            );
        }
        apply_review(&mut card, &descriptor, refreshed, &reviewed[&slug])?;
        if entry["qualification"]["status"] == "reviewed_historical" {
            card["qualification_status"] = json!("reviewed_historical");
        }
        project_card(&mut card, tier, restricted, &private)?;
        project_descriptor(&mut descriptor, restricted);
        let mut visual = display["blocks"].clone();
        let selected = truth(&visual) && !truth(&card);
        if let Some(sources) = visual.as_array_mut() {
            for source in sources {
                project_statistics(&mut source["spectral"], tier, restricted);
            }
        }
        let sources = if selected {
            list(&visual)
        } else {
            list(&card["sources"])
        };
        let modes = &display["modes"];
        let (images, credit) = if display.get("images").is_some() {
            let credit = image_credit(tier, restricted, study, &descriptor, review)?;
            copy_images(root, out, &slug, display, sources)?;
            (&display["images"], credit)
        } else {
            (&empty, null.clone())
        };

        let mut covered = Map::new();
        let mut conflict_fields = Vec::new();
        let mut gained_field = false;
        for field in fields.keys() {
            let state = review["coverage"].get(field).unwrap_or(&Value::Null);
            let state = state.as_str().unwrap_or("not_extracted");
            covered.insert(field.clone(), json!(state));
            let distribution = coverage_by_field
                .entry(field.clone())
                .or_insert_with(|| json!({}));
            increment(
                distribution
                    .as_object_mut()
                    .ok_or("invalid coverage distribution")?,
                state,
            );
            match state {
                "conflict" => {
                    conflicts += 1;
                    conflict_fields.push(field);
                }
                "added" => {
                    gained_field = true;
                    added += 1;
                    documented += 1;
                }
                "prior" | "revisited" => documented += 1,
                _ => {}
            }
        }
        gained += usize::from(gained_field);

        let papers = &first(&study["review"], &registry["historical"][&slug])["papers"];
        if papers.is_null() {
            return Err(format!("{slug} has no documentary papers field").into());
        }
        let recipes = if entry["tier"] == "public" {
            list(&measured[&slug]["files"]).iter().map(|file| json!({
                "file_name": file["filename"], "size": file["size"], "sha256": file["sha256"],
            })).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        let mut row = catalog_row(
            CatalogRow {
                slug: &slug,
                entry: &entry,
                card: &card,
                descriptor: &descriptor,
                study,
                review,
                access: &access,
                tier,
                total_channels: &total_channels,
                sources,
                selected,
                modes,
                images,
                credit,
                conflict_fields: &conflict_fields,
            },
            &mut counts,
        )?;
        let mut detail = json!({
            "card": card, "supplement": truth(display) && !truth(modes), "modes": modes,
            "images": images, "visualSources": if selected { &visual } else { &null },
            "descriptor": descriptor, "retrieval": resolved["retrieval"], "recipeFiles": recipes,
            "study": study, "review": info, "references": [], "coverage": covered, "facts": {},
            "experiments": {}, "limitations": null, "papers": papers, "blocks": [], "science": {},
        });
        if let Some(native) = native {
            // The public file request is independent of the ability to prepare it.
            row["inputs"] = if native["sources"] == json!([]) {
                json!(["standard_tables"])
            } else {
                json!(["originals", "standard_tables"])
            };
            detail["native"] = native.clone();
        } else if let Some(inputs) = local_inputs.get(&slug) {
            row["inputs"] = inputs.clone();
            detail["localInputs"] = inputs.clone();
        }
        if let Some(note) = science
            .get(&slug)
            .or_else(|| sid.and_then(|key| science.get(key)))
        {
            detail["scientificReview"] = note.clone();
        }
        if let Some(items) = nature["datasets"].get(&slug) {
            detail["variableNature"] = items.clone();
        }
        if let Some(note) = origin_reviews["datasets"].get(&slug) {
            detail["originUpdate"] = note.clone();
        }
        if let Some(reviewed) = literature.get(&slug) {
            let public_citation = restricted
                && list(&reviewed["papers"]).iter().all(|p| {
                    !truth(&p["reported"])
                        && truth(&p["doi"])
                        && list(&descriptor["publications"])
                            .iter()
                            .any(|d| d["doi"] == p["doi"])
                });
            if access_mode != "archive"
                && (!restricted || public_citation)
                && if truth(resolved) {
                    reviewed["content"] == resolved["descriptor"]["versions"]["content"]
                } else {
                    reviewed["study"] == slug && reviewed["origin"] == study["url"]
                }
            {
                detail["literature"] = reviewed.clone();
            }
        }
        write_json(&out.join(format!("{slug}.json")), &detail, &private)?;
        if tier == "public" {
            if truth(&card) {
                write_json(&out.join(format!("{slug}.card.json")), &card, &private)?;
            }
            let source = datasets.join("croissant.json");
            if source.is_file() {
                if !fs::symlink_metadata(&source)?.file_type().is_file() {
                    return Err(format!("{slug} Croissant metadata is not a regular file").into());
                }
                let mut document = read(&source)?;
                if truth(&card["reviewed_edition"]) && card["protocol_version"] != "native-1" {
                    // Preserve the original storage types, joins and Parquet digests.
                    // A revised projection only updates the scientific dictionary.
                    document["description"] = json!(format!(
                        "{} Distribution checksums identify the historical qualification files. The reviewed dictionary describes scientific roles. See the card for reference table revisions.",
                        descriptor["description"].as_str().unwrap_or_default()
                    ));
                    for section in document["recordSet"]
                        .as_array_mut()
                        .ok_or("Missing record sets")?
                    {
                        if section["@id"] != "variables" {
                            continue;
                        }
                        for field in section["field"].as_array_mut().ok_or("Missing fields")? {
                            if let Some(v) = list(&descriptor["variables"])
                                .iter()
                                .find(|v| v["name"] == field["name"])
                            {
                                field["description"] = json!(format!(
                                    "Reviewed role {}. Statistical type {}.{}",
                                    required_text(v, "role")?,
                                    required_text(v, "type")?,
                                    v["unit"]
                                        .as_str()
                                        .map(|u| format!(" Unit {u}."))
                                        .unwrap_or_default()
                                ));
                            }
                        }
                    }
                }
                write_json(
                    &out.join(format!("{slug}.croissant.json")),
                    &document,
                    &private,
                )?;
            }
        }
        rows.push(row);
    }
    write_json(&out.join("catalog.json"), &json!(rows), &private)?;
    write_json(
        &out.join("audit.json"),
        &json!({
            "totals": {"historical": historical, "recent": studies.len(), "conflicts": conflicts,
                "documented": documented, "added": added, "gained": gained, "registry": metadata["registry"], "tasks": 0},
            "inventory": null, "fields": fields, "coverage": coverage_by_field, "counts": counts,
            "metrics": metric_inventory["metrics"], "help": help,
            "date": registry["as_of"], "public": true, "policy": null,
        }),
        &private,
    )?;
    Ok(())
}

fn increment(counts: &mut Map<String, Value>, key: &str) {
    let number = counts.entry(key.to_owned()).or_insert(json!(0));
    *number = json!(number.as_u64().unwrap_or_default() + 1);
}

struct CatalogRow<'a> {
    slug: &'a str,
    entry: &'a Value,
    card: &'a Value,
    descriptor: &'a Value,
    study: &'a Value,
    review: &'a Value,
    access: &'a Value,
    tier: &'a Value,
    total_channels: &'a Value,
    sources: &'a [Value],
    selected: bool,
    modes: &'a Value,
    images: &'a Value,
    credit: Value,
    conflict_fields: &'a [&'a String],
}

fn catalog_row(input: CatalogRow<'_>, counts: &mut Map<String, Value>) -> Result<Value> {
    let CatalogRow {
        slug,
        entry,
        card,
        descriptor,
        study,
        review,
        access,
        tier,
        total_channels,
        sources,
        selected,
        modes,
        images,
        credit,
        conflict_fields,
    } = input;
    let info = &review["review"];
    let profiled = sources
        .iter()
        .filter(|source| {
            list(&source["spectral"]["curve"]["median"])
                .iter()
                .any(|value| !value.is_null())
        })
        .collect::<Vec<_>>();
    let variables = list(&card["variables"]);
    let histograms = variables
        .iter()
        .filter(|v| v["role"] == "target" && truth(&v["histogram"]))
        .count();
    let pca = sources
        .iter()
        .filter(|s| truth(&s["spectral"]["score_plot"]["points"]))
        .count();
    let correlations = sources
        .iter()
        .map(|s| list(&s["spectral"]["xy"]).len())
        .sum::<usize>();
    let conflicts = integer(&info["conflicts"])?;
    let features = [
        ("Spatial image", truth(images)),
        (
            "Observation count",
            truth(&card["alignment"]["n_observations_total"]),
        ),
        ("Structured descriptor", !tier.is_null()),
        ("Identity card", truth(card)),
        ("Sample count", !entry["n_samples"].is_null()),
        ("At least one target", truth(&entry["n_targets"])),
        ("Supplied split", truth(&entry["has_split"])),
        ("Quantile curve", !profiled.is_empty()),
        ("Calculated modes", truth(modes)),
        ("Target histogram", histograms != 0),
        (
            "Spectral profile",
            sources.iter().any(|s| truth(&s["spectral"]["profile"])),
        ),
        ("PCA scores", pca != 0),
        ("Channel correlations", correlations != 0),
        ("Documentary conflict", conflicts != 0),
        ("Multiple sources", sources.len() > 1),
    ]
    .into_iter()
    .filter_map(|(name, available)| available.then_some(name))
    .collect::<Vec<_>>();
    for label in &features {
        increment(counts, label);
    }

    let null = Value::Null;
    let descriptor_sources = list(&descriptor["sources"]);
    let available = if sources.is_empty() {
        descriptor_sources
    } else {
        sources
    };
    let source = profiled
        .first()
        .copied()
        .or_else(|| available.first())
        .unwrap_or(&null);
    let observations = if selected {
        &null
    } else if truth(card) {
        &card["alignment"]["n_observations_total"]
    } else if available.len() == 1 {
        &source["n_observations"]
    } else {
        &null
    };
    let preview = if profiled.is_empty() {
        &null
    } else {
        &source["spectral"]["curve"]
    };
    let licenses = list(&descriptor["origin_sources"])
        .iter()
        .filter_map(|origin| origin["license"].as_str())
        .filter(|license| !license.is_empty())
        .collect::<BTreeSet<_>>();
    let sole_license = if licenses.len() == 1 {
        json!(licenses.first())
    } else {
        null.clone()
    };
    let (image_source, image) = items(images)
        .next()
        .map_or((None, &null), |(id, image)| (Some(id), image));
    let mut modalities = study["modalities"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| vec![json!("spectroscopy")]);
    if truth(images) && !modalities.contains(&json!("hyperspectral")) {
        modalities.push(json!("hyperspectral"));
    }
    if !truth(images)
        && descriptor_sources
            .iter()
            .any(|source| source["modality"] == "hyperspectral")
    {
        modalities.push(json!("hyperspectral spectra"));
    }
    let mut signal_types = descriptor_sources
        .iter()
        .filter_map(|s| s["signal_type"].as_str())
        .filter(|s| !matches!(*s, "auto" | "unknown"))
        .collect::<BTreeSet<_>>();
    if signal_types.is_empty() {
        signal_types = list(&study["signals"])
            .iter()
            .filter_map(Value::as_str)
            .collect();
    }
    let scope = if truth(modes) {
        json!("Calculated modes")
    } else if selected {
        json!("Selected blocks")
    } else if truth(&entry["analysis_scope"]) {
        entry["analysis_scope"].clone()
    } else if truth(card) {
        let version = &card["protocol_version"];
        let version = version
            .as_str()
            .map_or_else(|| version.to_string(), str::to_owned);
        json!(format!("Protocol {version}"))
    } else if truth(descriptor) {
        json!("Descriptor only")
    } else {
        null.clone()
    };
    let search = [
        study["url"].as_str().unwrap_or_default(),
        entry["doi"].as_str().unwrap_or_default(),
    ]
    .into_iter()
    .chain(list(&study["devices"]).iter().filter_map(Value::as_str))
    .chain(
        list(&card["identity"]["keywords"])
            .iter()
            .filter_map(Value::as_str),
    )
    .collect::<Vec<_>>()
    .join(" ");

    let mut row = select(review, &["matrixRows", "cubeCount", "bandCounts"]);
    // Keep the large row as several groups to avoid an excessively deep macro expansion.
    row.extend(object(&json!({
        "id": slug, "productIDs": review["productIDs"], "reportedDevices": review["reportedDevices"],
        "referenceVariables": first(&review["referenceVariables"], &null),
        "documents": integer(&info["documents"])?,
        "imageSource": image_source, "image": image["composite"], "imageCredit": credit, "imageShape": image["shape"],
        "cropped": image_source.is_some() && list(&image["window"]).get(2..) != list(&image["shape"]).get(..2),
        "modeSummary": if truth(modes) {json!({"structures": modes["structures"], "count": modes["count"],
            "bins": modes["columns"]["frequency"]["histogram"]["counts"]})} else {null.clone()},
        "sid": entry["study_id"], "name": entry["name"],
        "domain": first(&entry["application_domain"], &entry["domain"]),
        "collection": if truth(descriptor) { &entry["domain"] } else { &null },
        "family": if truth(descriptor) { &entry["spectro_family"] } else { &null },
        "totalChannels": total_channels, "declaredChannels": entry["n_features_total"],
        "signalTypes": signal_types, "catalogLicense": entry["license"],
        "technique": first(&study["technique"], &entry["spectro_family"]), "modalities": modalities,
    }))?.clone());
    row.extend(object(&json!({
        "n": entry["n_samples"], "obs": observations, "sources": entry["n_sources"],
        "channels": source["n_variables"], "unit": source["axis_unit"], "lo": source["axis_min"],
        "hi": source["axis_max"], "instrument": source["instrument_name"],
        "previewSource": if truth(preview) { &source["source_id"] } else { &null },
        "signalStatus": signal_status(sources, profiled.len(), descriptor, selected),
        "curveCount": profiled.len(), "pcaCount": pca, "histogramCount": histograms, "correlationCount": correlations,
        "targets": entry["targets"], "targetCount": entry["n_targets"], "task": entry["task"],
        "tier": tier, "covered": integer(&info["combined"])?, "conflicts": conflicts,
        "conflictFields": conflict_fields, "features": features,
        "originLicense": first(&review["originLicense"], first(&study["source_license"], &sole_license)),
        "originReview": review["originReview"], "scope": scope, "local": null,
        "material": first(&study["representation"], &json!("Historical")),
        "group": study["group"], "version": entry["content_version"], "search": search,
        "preview": [preview["axis"], preview["median"]],
    }))?.clone());
    row.extend(object(access)?.clone());
    Ok(Value::Object(row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotating_a_unit_preserves_the_same_measurements_but_rescaling_requires_review() {
        let original = json!({"identity": {}, "variables":[{"name":"trait","role":"target",
            "type":"numeric","stats":{"n":3},"histogram":{"counts":[3]}}],
            "sources":[{"source_id":"X","spectral":{"xy":[{"target":"trait"}]}}]});
        for (old, new, retained) in [
            (None, "mg/kg", true),
            (Some("% v/v"), "vol.-%", true),
            (Some("um"), "µm", true),
            (Some("mg/dL"), "mg/dl", true),
            (Some("g/kg"), "mg/kg", false),
            (Some("mg/dL"), "g/dl", false),
            (Some("%"), "% DW", false),
        ] {
            let mut card = original.clone();
            card["variables"][0]["unit"] = json!(old);
            let descriptor = json!({"id":"example","variables":[{"name":"trait","role":"target",
                "type":"numeric","unit":new}]});
            apply_review(&mut card, &descriptor, &Value::Null, &Value::Null).unwrap();
            assert_eq!(card["variables"][0]["unit"], new);
            assert_eq!(card["variables"][0].get("histogram").is_some(), retained);
            assert_eq!(
                card["sources"][0]["spectral"]["xy"]
                    .as_array()
                    .unwrap()
                    .len(),
                usize::from(retained)
            );
        }
    }

    #[test]
    fn unit_annotations_still_require_the_same_reference_tables() {
        let original = json!({"identity":{},"curation":{"source_hashes":{"Y.csv":"y","M.csv":"m"}},
            "variables":[{"name":"trait","role":"target","type":"numeric","stats":{"n":3},"histogram":{"counts":[3]}}],
            "sources":[{"source_id":"X","spectral":{"xy":[{"target":"trait"}]}}]});
        for (old, new) in [(None, "mg/kg"), (Some("mg/dL"), "mg/dl")] {
            // A replaced Y invalidates both summaries; a replaced M only the X-Y pairing.
            for (y, m, summary, pairing) in [
                ("y", "m", true, true),
                ("reordered", "m", false, false),
                ("y", "changed", true, false),
            ] {
                let mut card = original.clone();
                card["variables"][0]["unit"] = json!(old);
                let descriptor = json!({"id":"example","variables":[{"name":"trait","role":"target",
                    "type":"numeric","unit":new}]});
                let review = json!({"replacements":{"Y.csv":{"sha256":y},"M.csv":{"sha256":m}}});
                apply_review(&mut card, &descriptor, &Value::Null, &review).unwrap();
                let variable = &card["variables"][0];
                assert_eq!(variable["unit"], new);
                assert_eq!(variable.get("stats").is_some(), summary);
                assert_eq!(variable.get("histogram").is_some(), summary);
                assert_eq!(variable.get("statistics_status").is_none(), summary);
                assert_eq!(
                    card["sources"][0]["spectral"]["xy"]
                        .as_array()
                        .unwrap()
                        .len(),
                    usize::from(pairing)
                );
            }
        }
    }

    #[test]
    fn current_directives_do_not_require_new_measurements() {
        let mut card = json!({"variables":[{"name":"code","equivalent_to":"old","role":"metadata",
            "type":"categorical","semantic_role":"experimental_context","stats":{"n":10}}]});
        let descriptor = json!({"id":"example","variables":[{"name":"code","role":"metadata",
            "type":"categorical","semantic_role":"provenance","derived_from":["class"]}]});
        apply_review(&mut card, &descriptor, &Value::Null, &Value::Null).unwrap();
        assert_eq!(card["variables"][0]["derived_from"], json!(["class"]));
        assert_eq!(card["variables"][0]["semantic_role"], "provenance");
        assert_eq!(card["variables"][0]["stats"]["n"], 10);
        // A withdrawn directive disappears without reordering the displayed fields.
        let keys = card["variables"][0].as_object().unwrap().keys();
        assert_eq!(
            keys.collect::<Vec<_>>(),
            [
                "name",
                "role",
                "type",
                "semantic_role",
                "stats",
                "derived_from"
            ]
        );
    }

    #[test]
    fn guestbook_preserves_local_preparation_and_public_origin_preserves_aggregation() {
        let index = json!({"descriptor":{"tier":"public"},"retrieval":{"status":"manual_only",
            "routes":[{"id":"public_origin_recipe","method":"delegate","access":"manual","automated_download_allowed":false}]}});
        let route = access_info(
            &json!({}),
            &index,
            &Value::Null,
            &Value::Null,
            Some(&json!({})),
        );
        assert_eq!(route["accessMode"], "gated");
        assert_eq!(route["access"], "Guestbook");
        assert_eq!(route["localRecipe"], true);
        let mut card = json!({"identity":{"tier":"private"},"governance":{"tier":"private"},
              "sources":[{"spectral":{"score_plot":{"grid":32,"projected":3,
              "points":[{"x":0,"y":1,"count":1},{"x":1,"y":1,"count":2}]}}}]});
        project_card(
            &mut card,
            &json!("public_origin"),
            false,
            &Regex::new("!").unwrap(),
        )
        .unwrap();
        assert_eq!(card["identity"]["tier"], "public_origin");
        assert_eq!(card["governance"]["tier"], "public_origin");
        assert_eq!(
            card["sources"][0]["spectral"]["score_plot"]["points"],
            json!([{"x":1,"y":1,"count":2}])
        );
    }

    #[test]
    fn restricted_preview_retains_counts_and_omits_reference_distributions() {
        let mut card = json!({"variables":[{"name":"trait","role":"target","class_stats":{"A":1},
            "statistics_status":"unverified_for_this_edition",
            "stats":{"min":1,"max":5,"median":2,"n":7,"n_missing":1,"top_classes":[{"name":"A","count":1}]},
            "histogram":{"edges":[1,3,5],"counts":[1,5]}},{"name":"other","statistics_status":{"min":1}}]});
        project_card(
            &mut card,
            &json!("public_origin"),
            true,
            &Regex::new("!").unwrap(),
        )
        .unwrap();
        assert_eq!(
            card["variables"][0],
            json!({"name":"trait","role":"target","statistics_status":"unverified_for_this_edition","stats":{"n":7,"n_missing":1}})
        );
        assert_eq!(card["variables"][1], json!({"name":"other"}));
    }

    #[test]
    fn replaced_reference_tables_require_edition_specific_statistics() {
        let descriptor =
            json!({"id":"example","variables":[{"name":"trait","role":"target","type":"numeric"}]});
        let original = json!({"identity":{},"curation":{"source_hashes":{"Y.csv":"old"}},
            "variables":[{"name":"trait","role":"target","type":"numeric","stats":{"min":1},"histogram":{"counts":[1]}}],
            "sources":[{"source_id":"X","spectral":{"xy":[{"target":"trait"}],"curve":{"axis":[500]}}}]});
        for (replacement, proof) in [
            ("reordered", json!(["source_id"])),
            ("blanked", Value::Null),
        ] {
            let review = json!({"proof":proof,"replacements":{"Y.csv":{"sha256":replacement}}});
            let mut card = original.clone();
            apply_review(&mut card, &descriptor, &Value::Null, &review).unwrap();
            let variable = &card["variables"][0];
            assert_eq!(variable["statistics_status"], "unverified_for_this_edition");
            assert!(variable.get("stats").is_none() && variable.get("histogram").is_none());
            assert_eq!(card["sources"][0]["spectral"]["xy"], json!([]));
            assert_eq!(
                card["sources"][0]["spectral"]["curve"],
                original["sources"][0]["spectral"]["curve"]
            );

            let mut card = original.clone();
            let stats = json!({"y_sha256":replacement, "variables":[{"name":"trait","role":"target","type":"numeric","stats":{"n":5}}]});
            apply_review(&mut card, &descriptor, &stats, &review).unwrap();
            assert_eq!(card["variables"][0]["stats"], json!({"n":5}));
            assert_eq!(card["sources"][0]["spectral"]["xy"], json!([]));
        }
    }

    #[test]
    fn metadata_summaries_require_the_same_table_and_type() {
        let original = json!({"identity":{},"curation":{"source_hashes":{"M.csv":"old","Y.csv":"y"}},
            "variables":[{"name":"plot","role":"metadata","type":"numeric","stats":{"min":1},"histogram":{"counts":[1]}}]});
        let replaced = |hash| json!({"replacements":{"M.csv":{"sha256":hash}}});
        for (kind, review, retained) in [
            ("numeric", replaced("old"), true),
            ("numeric", replaced("new"), false),
            ("categorical", Value::Null, false),
        ] {
            let descriptor = json!({"id":"example","variables":[{"name":"plot","role":"metadata","type":kind,"unit":"m"}]});
            let mut card = original.clone();
            apply_review(&mut card, &descriptor, &Value::Null, &review).unwrap();
            let variable = &card["variables"][0];
            assert_eq!(variable["type"], kind);
            assert_eq!(variable["unit"], "m");
            assert_eq!(variable.get("stats").is_some(), retained);
            assert_eq!(variable.get("histogram").is_some(), retained);
            assert_eq!(variable.get("statistics_status").is_none(), retained);
        }
    }
}

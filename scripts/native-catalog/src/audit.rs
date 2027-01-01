// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Offline publication gate for the December public Pages catalog.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

use quick_xml::{events::Event, Reader};
use regex::Regex;
use scraper::{Html, Selector};
use serde_json::{json, Value};
use url::Url;

use super::{array, invalid, object, string, Result};

const HELD: &str = "zenodo_lyonia_petal_transmission_uvvisnir_wave3";
const NO_DATA: &[&str] = &[
    "blocks",
    "experiments",
    "facts",
    "references",
    "scene",
    "science",
    "limitations",
];
const DOCUMENTED: &[&str] = &["prior", "added", "revisited"];
const TABS: &[&str] = &[
    "Overview",
    "Signals",
    "Variables",
    "Quality",
    "Design",
    "Sources",
    "Access",
    "Results",
    "Evidence",
    "Literature",
];
const ROOT_FILES: &[&str] = &[
    ".nojekyll",
    "CNAME",
    "app.js",
    "catalog.html",
    "guide.html",
    "horizontal.svg",
    "ibm-plex-sans.woff2",
    "icon.svg",
    "index.html",
    "inter.woff2",
    "plex-italic.woff2",
    "record-link.js",
    "robots.txt",
    "sitemap.xml",
    "studies.html",
    "style.css",
    "viz.css",
];
const BRAND_FILES: &[&str] = &[
    "brand/favicon.ico",
    "brand/icon.svg",
    "brand/icon-180.png",
    "brand/og.png",
];

static PRIVATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
    r#"(?i)\.claims\.gz|/(?:home|Users|mnt)/|[A-Za-z]:\\\\"#,
    r#"|-----BEGIN (?:[A-Z]+ )*PRIVATE KEY-----"#,
    r#"|gh[pousr]_[A-Za-z0-9_]{20,}|github_pat_[A-Za-z0-9_]{30,}"#,
    r#"|https?://[^/\s"@]+:[^/\s"@]+@"#,
    r#"|[?&](?:api[_-]?key|access[_-]?token|password)=[^&#"\s]+"#,
    r#"|"(?:api[_-]?key|access[_-]?token|dataverse[_-]?token|password|secret|token)"\s*:\s*"[^"]+""#,
)).unwrap()
});
static RECORD_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9_-]+\z").unwrap());
static STUDY_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\AS[0-9]{4}\z").unwrap());
static PREVIEW_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[0-9]+-[0-9]+\.png\z").unwrap());
static REFRESH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)url\s*=\s*(.+)").unwrap());

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if !condition {
        return Err(invalid(message).into());
    }
    Ok(())
}

fn inspect_text(payload: &str, name: &str) -> Result<()> {
    require(
        !PRIVATE.is_match(payload),
        format!("{name} contains a private marker"),
    )?;
    require(
        !payload.contains(HELD),
        format!("{name} references the held record"),
    )
}

fn read_json(path: &Path) -> Result<Value> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let payload = fs::read_to_string(path)?;
    inspect_text(&payload, &name)?;
    serde_json::from_str(&payload).map_err(|error| invalid(format!("{name}: {error}")).into())
}

fn truth(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::String(value) => !value.is_empty(),
        Value::Number(value) => value.as_f64() != Some(0.0),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn count(value: &Value) -> Result<u64> {
    value
        .as_u64()
        .ok_or_else(|| invalid("Expected an unsigned count").into())
}

fn real(value: &Value) -> Result<f64> {
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid("Expected a finite number").into())
}

fn total(values: impl IntoIterator<Item = Result<u64>>) -> Result<u64> {
    values.into_iter().try_fold(0_u64, |sum, value| {
        sum.checked_add(value?)
            .ok_or_else(|| invalid("Count overflow").into())
    })
}

fn ordered(values: &[Value], strict: bool) -> Result<bool> {
    let numbers = values.iter().map(real).collect::<Result<Vec<_>>>()?;
    Ok(if strict {
        numbers.windows(2).all(|pair| pair[0] < pair[1])
    } else {
        numbers.windows(2).all(|pair| pair[0] <= pair[1])
            || numbers.windows(2).all(|pair| pair[0] >= pair[1])
    })
}

fn has_feature(row: &Value, feature: &str) -> bool {
    row["features"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == feature))
}

fn fields_present(value: &Value, fields: &[&str]) -> bool {
    fields.iter().any(|field| value.get(*field).is_some())
}

fn sources(detail: &Value) -> Result<&[Value]> {
    let sources = &detail["card"]["sources"];
    let visual = &detail["visualSources"];
    if truth(sources) {
        array(sources)
    } else if truth(visual) {
        array(visual)
    } else {
        Ok(&[])
    }
}

fn optional_array(value: &Value) -> Result<&[Value]> {
    if value.is_null() {
        Ok(&[])
    } else {
        array(value)
    }
}

fn requires_gate(row: &Value) -> bool {
    row["tier"] == "private" || row["access"] == "Token" || row["originReview"] == "restricted"
}

fn restricted(row: &Value) -> bool {
    requires_gate(row)
        || (row["tier"] == "public_origin" && row["retrievalStatus"] == "documented_only")
}

fn capabilities(row: &Value, detail: &Value) -> Result<()> {
    let access = string(&row["access"])?;
    let mode = string(&row["accessMode"])?;
    let plan = &detail["retrieval"];
    let descriptor = &detail["descriptor"];
    let study = &detail["study"];
    let routes = optional_array(&plan["routes"])?;
    require(
        row["tier"] == descriptor["tier"]
            && ["identity", "governance"].iter().all(|section| {
                let tier = &detail["card"][*section]["tier"];
                tier.is_null() || tier == &row["tier"]
            }),
        "Catalog, descriptor and projected card tiers disagree",
    )?;
    require(
        row["retrievalStatus"] == plan["status"],
        "Retrieval status differs from the plan",
    )?;
    require(
        !requires_gate(row) || mode == "gated" || mode == "archive",
        "Restricted route missing access gate",
    )?;
    match mode {
        "direct" => require(
            access == "Recipe"
                && row["tier"] == "public"
                && row["localRecipe"] == true
                && detail["native"]["originals"] == true
                && !optional_array(&detail["native"]["sources"])?.is_empty()
                && truth(&row["recipeVersion"]),
            "Direct access requires a public request and a supported source recipe",
        )?,
        "archive" => require(
            ["Duplicate", "Embargo", "Withdrawn"].contains(&access) && !truth(&row["localRecipe"]),
            "Archived records cannot expose local recipes",
        )?,
        "gated" => require(
            (matches!(access, "Token" | "Guestbook" | "Request")
                || (access == "Provider" && requires_gate(row)))
                && (!truth(&row["localRecipe"])
                    || (access == "Guestbook" && row["tier"] == "public" && !restricted(row))),
            "Unsupported gated access or local recipe",
        )?,
        "external" => require(
            ["Provider", "Files"].contains(&access),
            "Unsupported external access action",
        )?,
        _ => return Err(invalid("Unsupported access mode").into()),
    }
    match access {
        "Files" => {
            let routes = if truth(&row["tier"]) {
                routes
            } else {
                require(
                    study["id"] == row["id"]
                        && !truth(&study["dataset"])
                        && truth(&study["raw_count"]),
                    "File access requires a study's original files",
                )?;
                std::slice::from_ref(&study["route"])
            };
            require(
                mode == "external"
                    && !truth(&row["localRecipe"])
                    && routes.iter().any(|route| {
                        route["method"] == "raw_retrieve"
                            && route.get("access").is_none_or(|value| value == "open")
                            && route
                                .get("automated_download_allowed")
                                .is_none_or(|value| value == true)
                    }),
                "File access needs an open raw-retrieval route",
            )?;
        }
        "Recipe" => require(
            mode == "direct"
                && descriptor["tier"] == "public"
                && plan["status"] == "raw_reproducible"
                && plan["public_retrievable"] == true
                && routes.iter().any(|route| {
                    route["id"] == "public_origin_recipe"
                        && (route["method"] == "delegate"
                            || (route["method"] == "raw_retrieve"
                                && route["canonicalization"]["engine"] == "rust_recipe"))
                        && route["access"] == "open"
                        && route["automated_download_allowed"] == true
                }),
            "Public recipe has no open delegation route",
        )?,
        "Request" => require(
            mode == "gated" && study["access"] == "Request access",
            "Request requires provider approval",
        )?,
        "Guestbook" => require(
            mode == "gated"
                && plan["status"] == "manual_only"
                && routes.iter().any(|route| {
                    route["access"] == "manual" && route["automated_download_allowed"] == false
                }),
            "Guestbook access requires a manual route",
        )?,
        "Token" => require(
            mode == "gated"
                && matches!(row["tier"].as_str(), Some("public_origin" | "private"))
                && plan["status"] == "token_required",
            "Token access requires an authorized route",
        )?,
        _ => {}
    }
    Ok(())
}

fn check_privacy(row: &Value, detail: &Value, sources: &[Value]) -> Result<()> {
    let card = &detail["card"];
    let descriptor = &detail["descriptor"];
    require(
        !truth(&row["local"])
            && NO_DATA.iter().all(|key| !truth(&detail[*key]))
            && !truth(&detail["review"]["dataset_id"])
            && !truth(&descriptor["reproducibility"]["source_script_references"]),
        "Internal artifact fields are exposed",
    )?;
    if truth(&detail["literature"]) {
        require(
            row["accessMode"] != "archive"
                && (!restricted(row)
                    || array(&detail["literature"]["papers"])?.iter().all(|p| {
                        !truth(&p["reported"])
                            && truth(&p["doi"])
                            && descriptor["publications"]
                                .as_array()
                                .is_some_and(|ds| ds.iter().any(|d| d["doi"] == p["doi"]))
                    }))
                && (if truth(descriptor) {
                    detail["literature"]["content"] == descriptor["versions"]["content"]
                } else {
                    detail["literature"]["study"] == row["id"]
                        && detail["literature"]["origin"] == detail["study"]["url"]
                })
                && !array(&detail["literature"]["papers"])?.is_empty(),
            "Literature requires a scoped binding on a publicly documented record",
        )?;
    }
    if matches!(row["tier"].as_str(), Some("public_origin" | "private")) {
        for source in sources {
            let plot = &source["spectral"]["score_plot"];
            if truth(&plot["points"]) {
                require(
                    !restricted(row) && plot["grid"] == 32,
                    "Source-controlled scores require 32-cell aggregation and an open view",
                )?;
                for point in array(&plot["points"])? {
                    require(
                        object(point)?.len() == 3
                            && point.get("x").is_some()
                            && point.get("y").is_some()
                            && count(&point["count"])? > 1,
                        "A source-controlled score exposes an individual observation",
                    )?;
                }
            }
        }
    }
    if restricted(row) {
        require(
            !truth(&detail["images"])
                && !truth(&row["localRecipe"])
                && !truth(&detail["recipeFiles"])
                && !fields_present(
                    card,
                    &["curation", "variable_join_key", "assets", "warnings"],
                )
                && !fields_present(
                    &card["alignment"],
                    &["identity", "repetition_semantics", "source_coverage"],
                )
                && descriptor.get("ids").is_none(),
            "A restricted record contains private detail",
        )?;
        for variable in optional_array(&card["variables"])? {
            require(
                object(variable)?.keys().all(|key| {
                    (key == "statistics_status" && variable[key] == "unverified_for_this_edition")
                        || matches!(
                            key.as_str(),
                            "name"
                                | "role"
                                | "type"
                                | "unit"
                                | "semantic_role"
                                | "denominator"
                                | "stats"
                        )
                }) && variable.get("stats").is_none_or(|stats| {
                    stats.as_object().is_some_and(|fields| {
                        fields.iter().all(|(key, value)| {
                            matches!(key.as_str(), "n" | "n_missing" | "n_classes")
                                && value.is_u64()
                        })
                    })
                }),
                "A restricted variable exposes a distribution, class, or value statistic",
            )?;
        }
        for source in sources {
            require(
                !truth(&source["spectral"]["score_plot"]["points"])
                    && !fields_present(source, &["assets", "warnings"]),
                "A restricted source exposes points or source assets",
            )?;
        }
    }
    Ok(())
}

fn check_images(
    site: &Path,
    slug: &str,
    row: &Value,
    detail: &Value,
    sources: &[Value],
    images: &mut BTreeSet<String>,
) -> Result<()> {
    let previews = object(&detail["images"])?;
    require(
        previews.is_empty() != has_feature(row, "Spatial image"),
        "Spatial image feature count differs",
    )?;
    if !previews.is_empty() {
        let credit = &row["imageCredit"];
        require(
            truth(&credit["title"])
                && Url::parse(string(&credit["url"])?)
                    .is_ok_and(|url| matches!(url.scheme(), "http" | "https")),
            "An image preview has no valid credit",
        )?;
        require(
            previews
                .get(string(&row["imageSource"])?)
                .is_some_and(|image| image["composite"] == row["image"])
                && array(&row["modalities"])?
                    .iter()
                    .any(|mode| mode == "hyperspectral"),
            "Image preview does not match the catalog row",
        )?;
    }
    for (id, image) in previews {
        let shape = array(&image["shape"])?;
        let window = array(&image["window"])?;
        let [height, width, bands] = shape else {
            return Err(invalid("Expected a three-dimensional image shape").into());
        };
        let [y, x, crop_height, crop_width] = window else {
            return Err(invalid("Expected a four-value image window").into());
        };
        let (height, width, bands) = (count(height)?, count(width)?, count(bands)?);
        let (y, x, crop_height, crop_width) = (
            count(y)?,
            count(x)?,
            count(crop_height)?,
            count(crop_width)?,
        );
        require(
            crop_height > 0
                && crop_width > 0
                && y.checked_add(crop_height).is_some_and(|end| end <= height)
                && x.checked_add(crop_width).is_some_and(|end| end <= width),
            "Image window is outside the source scene",
        )?;
        let source = sources
            .iter()
            .find(|source| source["source_id"] == id.as_str())
            .ok_or_else(|| invalid("Image source identifier is missing"))?;
        let axis = array(&image["axis"])?;
        let planes = array(&image["planes"])?;
        let indices = array(&image["indices"])?
            .iter()
            .map(count)
            .collect::<Result<Vec<_>>>()?;
        require(
            indices.len() == axis.len()
                && axis.len() == planes.len()
                && planes.len() == 9
                && count(&source["n_variables"])? == bands
                && indices.first() == Some(&0)
                && indices.last().copied() == bands.checked_sub(1)
                && indices.windows(2).all(|pair| pair[0] < pair[1])
                && ordered(axis, false)?,
            "Image indices, planes or axis disagree with source shape",
        )?;
        let prefix = format!("{slug}-scene-");
        for reference in std::iter::once(&image["composite"]).chain(planes) {
            let name = string(reference)?
                .strip_prefix("data/")
                .ok_or_else(|| invalid("Image reference is outside public data"))?;
            require(
                name.strip_prefix(&prefix)
                    .is_some_and(|suffix| PREVIEW_NAME.is_match(suffix))
                    && images.insert(name.to_string()),
                "Image path is invalid or reused",
            )?;
            let mut signature = [0; 8];
            fs::File::open(site.join("data").join(name))?.read_exact(&mut signature)?;
            require(
                signature == *b"\x89PNG\r\n\x1a\n",
                "Image file is not a PNG",
            )?;
        }
    }
    Ok(())
}

fn check_histogram(histogram: &Value, expected: u64) -> Result<()> {
    let counts = array(&histogram["counts"])?;
    let edges = array(&histogram["edges"])?;
    require(
        edges.len() == counts.len() + 1
            && ordered(edges, true)?
            && total(counts.iter().map(count))? == expected,
        "Histogram edges or denominator disagree",
    )
}

fn check_record(
    row: &Value,
    detail: &Value,
    sources: &[Value],
    croissant: Option<&Value>,
) -> Result<()> {
    let card = &detail["card"];
    let descriptor = &detail["descriptor"];
    let study = &detail["study"];
    if truth(study) {
        let url = string(&study["url"])?;
        require(
            study["id"] == row["sid"]
                && ["https://", "http://", "10."]
                    .iter()
                    .any(|prefix| url.starts_with(prefix)),
            "Study identity or URL differs from the catalog",
        )?;
    }
    let variables = optional_array(&card["variables"])?;
    let targets: Vec<_> = variables
        .iter()
        .filter(|variable| variable["role"] == "target")
        .collect();
    let mut check_visuals = true;
    if !truth(descriptor) {
        require(
            truth(study) && !truth(card) && !truth(&row["tier"]),
            "Study-only entry mixes dataset identities",
        )?;
        let modes = &detail["modes"];
        if truth(modes) {
            let columns = object(&modes["columns"])?;
            require(
                row["material"] == "Discrete modes"
                    && has_feature(row, "Calculated modes")
                    && columns.len() == 2
                    && columns.contains_key("frequency")
                    && columns.contains_key("intensity"),
                "Invalid calculated modes entry",
            )?;
            for column in columns.values() {
                check_histogram(&column["histogram"], count(&modes["count"])?)?;
            }
        }
        if sources.is_empty() {
            require(
                !truth(&row["curveCount"]) && !truth(&row["pcaCount"]),
                "Study without signals exposes previews",
            )?;
            check_visuals = false;
        } else {
            require(
                row["signalStatus"] == "Selected blocks"
                    && row["obs"].is_null()
                    && sources.iter().all(|source| {
                        matches!(
                            source["previewUnit"].as_str(),
                            Some("rows" | "pixels" | "scene means")
                        )
                    }),
                "Study preview has an invalid observation scope",
            )?;
        }
    } else {
        require(
            row["id"] == descriptor["id"]
                && row["name"] == descriptor["name"]
                && row["version"] == descriptor["versions"]["content"],
            "Descriptor identity differs from the catalog",
        )?;
        if !truth(card) {
            require(
                row["scope"] == "Descriptor only"
                    && descriptor["reproducibility"]["qualification_status"] == "not_run",
                "Unqualified descriptor exposes a card scope",
            )?;
            check_visuals = false;
        } else {
            require(
                card["identity"]["id"] == row["id"] && card["identity"]["name"] == row["name"],
                "Card identity differs from the catalog",
            )?;
            let source_ids = sources
                .iter()
                .map(|source| string(&source["source_id"]))
                .collect::<Result<BTreeSet<_>>>()?;
            let descriptor_ids = array(&descriptor["sources"])?
                .iter()
                .map(|source| string(&source["source_id"]))
                .collect::<Result<BTreeSet<_>>>()?;
            require(
                source_ids == descriptor_ids
                    && source_ids.len() == sources.len()
                    && sources.len() as u64 == count(&row["sources"])?
                    && count(&row["totalChannels"])?
                        == total(sources.iter().map(|source| count(&source["n_variables"])))?
                    && count(&row["obs"])?
                        == total(
                            sources
                                .iter()
                                .map(|source| count(&source["n_observations"])),
                        )?
                    && row["n"] == card["alignment"]["n_samples"],
                "Card source identity or dimensions differ from the descriptor",
            )?;
            require(
                array(&row["targets"])?
                    .iter()
                    .eq(targets.iter().map(|entry| &entry["name"])),
                "Card target names or order differ from the catalog",
            )?;
            if !variables.is_empty() && !restricted(row) {
                let key = string(&card["variable_join_key"])?;
                require(
                    ["sample_id", "observation_id"].contains(&key),
                    "Invalid variable join key",
                )?;
                if let Some(croissant) = croissant {
                    let variables = array(&croissant["recordSet"])?
                        .iter()
                        .find(|section| section["@id"] == "variables")
                        .ok_or_else(|| invalid("Croissant variables record set is missing"))?;
                    require(
                        variables["key"]["@id"] == format!("variables/{key}")
                            && variables["field"][0]["source"]["extract"]["column"] == key,
                        "Croissant variable join key differs from the card",
                    )?;
                }
            }
        }
    }
    if check_visuals {
        for target in &targets {
            let histogram = &target["histogram"];
            if truth(histogram) {
                let stats = &target["stats"];
                let edges = array(&histogram["edges"])?;
                if stats.get("min").is_some() && stats.get("max").is_some() {
                    let range = edges.first().zip(edges.last());
                    require(
                        range.is_some_and(|(first, last)| {
                            first.as_f64() == stats["min"].as_f64()
                                && last.as_f64() == stats["max"].as_f64()
                        }),
                        "Target histogram bounds do not match statistics",
                    )?;
                }
                let present = count(&stats["n"])?
                    .checked_sub(count(&stats["n_missing"])?)
                    .ok_or_else(|| invalid("Invalid target missing count"))?;
                check_histogram(histogram, present)?;
            }
        }
        check_signals(row, detail, sources)?;
    }
    for (field, feature) in [
        ("pcaCount", "PCA scores"),
        ("histogramCount", "Target histogram"),
        ("correlationCount", "Channel correlations"),
    ] {
        require(
            truth(&row[field]) == has_feature(row, feature),
            format!("{field} differs from feature inventory"),
        )?;
    }
    require(
        count(&row["histogramCount"])?
            == targets
                .iter()
                .filter(|target| truth(&target["histogram"]))
                .count() as u64
            && count(&row["correlationCount"])?
                == total(
                    sources
                        .iter()
                        .map(|source| Ok(optional_array(&source["spectral"]["xy"])?.len() as u64)),
                )?,
        "Target histogram or correlation count differs from the record",
    )?;
    if truth(&row["previewSource"]) {
        let source = sources
            .iter()
            .find(|source| source["source_id"] == row["previewSource"])
            .ok_or_else(|| invalid("Preview source does not exist"))?;
        let curve = &source["spectral"]["curve"];
        require(
            row["preview"] == json!([curve["axis"], curve["median"]]),
            "Catalog preview differs from the source curve",
        )?;
    }
    Ok(())
}

fn check_signals(row: &Value, detail: &Value, sources: &[Value]) -> Result<()> {
    let mut visible = Vec::new();
    let mut pca = 0;
    for source in sources {
        let spectral = &source["spectral"];
        let curve = &spectral["curve"];
        let observations = count(&source["n_observations"])?;
        if truth(curve) {
            let axis = array(&curve["axis"])?;
            let median = array(&curve["median"])?;
            require(
                axis.len() as u64 <= count(&source["n_variables"])?
                    && ordered(axis, false)?
                    && object(curve)?
                        .values()
                        .filter_map(Value::as_array)
                        .all(|item| item.len() == axis.len()),
                "Curve dimensions or ordering differ from the source",
            )?;
            if truth(&curve["relative"]) {
                require(
                    !fields_present(curve, &["q05", "q25", "mean", "q75", "q95"])
                        && median.iter().all(|value| {
                            value.is_null()
                                || value
                                    .as_f64()
                                    .is_some_and(|value| (0.0..=100.0).contains(&value))
                        }),
                    "Relative curve exposes absolute statistics or invalid percentage",
                )?;
            } else {
                let keys: &[&str] = if detail["card"]["protocol_version"] == "native-1"
                    && curve.get("q05").is_none()
                    && curve.get("q95").is_none()
                {
                    &["q25", "median", "q75"]
                } else {
                    &["q05", "q25", "median", "q75", "q95"]
                };
                let quantiles = keys.iter().map(|key| array(&curve[*key]));
                let quantiles = quantiles.into_iter().collect::<Result<Vec<_>>>()?;
                for index in 0..axis.len() {
                    if quantiles.iter().all(|values| values[index].is_null()) {
                        continue;
                    }
                    let channel = quantiles
                        .iter()
                        .map(|values| real(&values[index]))
                        .collect::<Result<Vec<_>>>()?;
                    require(
                        channel.windows(2).all(|pair| pair[0] <= pair[1]),
                        "Curve quantiles are out of order",
                    )?;
                }
            }
            if median.iter().any(|value| !value.is_null()) {
                visible.push(&source["source_id"]);
            }
        }
        let plot = &spectral["score_plot"];
        if row["tier"] == "public" && observations >= 3 && !truth(&plot["points"]) {
            let reason = &spectral["pca"];
            require(
                reason["status"] == "constant_spectra"
                    && reason["rows"] == observations
                    && reason["source_sha256"]
                        .as_str()
                        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())),
                "Missing public PCA without a verified constant spectrum block",
            )?;
        }
        if truth(&plot["points"]) {
            pca += 1;
            let points = array(&plot["points"])?;
            if truth(&plot["grid"]) {
                let projected = count(&plot["projected"])?;
                let represented = total(points.iter().map(|point| count(&point["count"])))?;
                require(
                    represented > 0
                        && represented <= projected
                        && projected <= observations.min(800)
                        && (matches!(row["tier"].as_str(), Some("public_origin" | "private"))
                            || represented == projected)
                        && points.iter().all(|point| {
                            point.as_object().is_some_and(|map| map.len() == 3)
                                && point.get("x").is_some()
                                && point.get("y").is_some()
                                && point["count"].as_u64().is_some_and(|n| n > 0)
                        }),
                    "PCA grid counts disagree with represented observations",
                )?;
            }
            let variance: f64 = array(&plot["explained_variance_ratio"])?
                .iter()
                .map(real)
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .sum();
            require(
                points.len() as u64 <= observations
                    && points
                        .iter()
                        .all(|point| real(&point["x"]).is_ok() && real(&point["y"]).is_ok())
                    && variance > 0.0
                    && variance <= 1.0 + 1e-10,
                "Invalid PCA point count, coordinate or variance",
            )?;
        }
        for xy in optional_array(&spectral["xy"])? {
            let maximum = real(&xy["max_abs_corr"])?;
            require(
                array(&row["targets"])?.contains(&xy["target"])
                    && (3..=observations).contains(&count(&xy["n"])?)
                    && array(&xy["curve"]["axis"])?.len() == array(&xy["curve"]["corr"])?.len()
                    && (0.0..=1.0 + 1e-10).contains(&maximum)
                    && array(&xy["curve"]["corr"])?.iter().all(|value| {
                        value.is_null()
                            || value
                                .as_f64()
                                .is_some_and(|value| value.abs() <= maximum + 1e-10)
                    }),
                "Channel correlation target, denominator or range is invalid",
            )?;
        }
    }
    require(
        count(&row["curveCount"])? == visible.len() as u64
            && &row["previewSource"] == visible.first().copied().unwrap_or(&Value::Null)
            && visible.is_empty() != has_feature(row, "Quantile curve")
            && count(&row["pcaCount"])? == pca
            && ((row["tier"] != "public" && !truth(&detail["supplement"]))
                || visible.len() == sources.len()),
        "Signal preview inventory differs from the catalog",
    )
}

fn file_inventory(site: &Path) -> Result<BTreeSet<String>> {
    fn walk(site: &Path, directory: &Path, files: &mut BTreeSet<String>) -> Result<()> {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            let name = path
                .strip_prefix(site)?
                .to_str()
                .ok_or_else(|| invalid("Non-UTF-8 artifact path"))?;
            let top = name.split('/').next().unwrap();
            let file_type = entry.file_type()?;
            require(
                !file_type.is_symlink() && !name.contains(HELD),
                format!("Forbidden artifact path {name}"),
            )?;
            if file_type.is_dir() {
                require(
                    (name == top
                        && ["brand", "data", "dataset", "study", "licenses"].contains(&top))
                        || top == "licenses",
                    format!("Unexpected artifact directory {name}"),
                )?;
                walk(site, &path, files)?;
            } else {
                let license = top == "licenses"
                    && (entry.file_name() == "LICENSE"
                        || matches!(
                            path.extension().and_then(|ext| ext.to_str()),
                            Some("md" | "txt")
                        ));
                require(
                    file_type.is_file()
                        && (ROOT_FILES.contains(&name)
                            || BRAND_FILES.contains(&name)
                            || ["data", "dataset", "study"].contains(&top)
                            || license),
                    format!("Unexpected artifact file {name}"),
                )?;
                files.insert(name.to_string());
            }
        }
        Ok(())
    }
    require(
        fs::symlink_metadata(site)?.is_dir(),
        "Public artifact must be a directory",
    )?;
    let mut files = BTreeSet::new();
    walk(site, site, &mut files)?;
    require(
        ROOT_FILES
            .iter()
            .chain(BRAND_FILES)
            .all(|name| files.contains(*name)),
        "A required site asset is missing",
    )?;
    Ok(files)
}

fn html_links(payload: &str) -> Result<Vec<String>> {
    static LINKS: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("[href], [src], meta[http-equiv]").unwrap());
    let document = Html::parse_document(payload);
    let mut urls = Vec::new();
    for element in document.select(&LINKS) {
        let element = element.value();
        for key in ["href", "src"] {
            if let Some(value) = element.attr(key).filter(|value| !value.is_empty()) {
                urls.push(value.to_string());
            }
        }
        if element.name() == "meta"
            && element
                .attr("http-equiv")
                .is_some_and(|value| value.eq_ignore_ascii_case("refresh"))
        {
            let target = element
                .attr("content")
                .and_then(|content| REFRESH.captures(content))
                .and_then(|captures| captures.get(1))
                .ok_or_else(|| invalid("Missing refresh target"))?;
            urls.push(target.as_str().trim().trim_matches(['\'', '"']).to_string());
        }
    }
    Ok(urls)
}

fn decoded_url(value: &str) -> String {
    let mut bytes = Vec::with_capacity(value.len());
    let mut source = value.as_bytes();
    while let Some((&next, remainder)) = source.split_first() {
        let mut decoded = [0];
        if next == b'%'
            && remainder.len() >= 2
            && hex::decode_to_slice(&remainder[..2], &mut decoded).is_ok()
        {
            bytes.push(decoded[0]);
            source = &remainder[2..];
        } else {
            bytes.push(next);
            source = remainder;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn check_links(
    site: &Path,
    files: &BTreeSet<String>,
    records: &BTreeMap<&str, &Value>,
    by_study: &HashMap<&str, &Value>,
    landing: &Value,
) -> Result<()> {
    let host = fs::read_to_string(site.join("CNAME"))?;
    inspect_text(&host, "CNAME")?;
    let host = host.trim();
    let origin = Url::parse(&format!("https://{host}/")).map_err(|_| invalid("Invalid CNAME"))?;
    require(
        origin.host_str() == Some(host),
        "CNAME must contain only the site host",
    )?;
    let check = |url: &str, page: &str| -> Result<()> {
        inspect_text(&decoded_url(url), page)?;
        let url = origin
            .join(page)?
            .join(url)
            .map_err(|_| invalid(format!("{page} contains an invalid URL")))?;
        require(
            ["http", "https", "mailto", "data"].contains(&url.scheme()),
            format!("{page} links to an unsupported scheme"),
        )?;
        require(
            url.username().is_empty() && url.password().is_none(),
            format!("{page} links with embedded credentials"),
        )?;
        if url.host_str() != Some(host) {
            return Ok(());
        }
        let path = decoded_url(url.path());
        let mut path = path.trim_start_matches('/').to_string();
        inspect_text(&path, page)?;
        if path.is_empty() || path.ends_with('/') {
            path.push_str("index.html");
        }
        require(
            files.contains(&path),
            format!("{page} links to a missing public file"),
        )?;
        if let Some(fragment) = url.fragment() {
            let fragment = decoded_url(fragment);
            if let Some(route) = fragment.strip_prefix("/record/") {
                let mut parts = route.split('/');
                let slug = parts.next().unwrap();
                require(
                    records.contains_key(slug)
                        && parts.next().is_none_or(|tab| TABS.contains(&tab)),
                    format!("{page} links to an unknown catalog route"),
                )?;
            }
        }
        Ok(())
    };
    for name in files.iter().filter(|name| name.ends_with(".html")) {
        let payload = fs::read_to_string(site.join(name))?;
        inspect_text(&payload, name)?;
        let links = html_links(&payload)?;
        for url in &links {
            check(url, name)?;
        }
        let stem = Path::new(name)
            .file_stem()
            .and_then(|item| item.to_str())
            .unwrap();
        if name.starts_with("dataset/") {
            require(
                links.contains(&format!("../#/record/{stem}/Overview")),
                format!("{name} has no overview link"),
            )?;
        }
        if name.starts_with("study/") {
            let row = by_study
                .get(stem)
                .ok_or_else(|| invalid("Study page has no catalog entry"))?;
            let tab = if row["accessMode"] == "archive" {
                "Access"
            } else {
                "Sources"
            };
            require(
                links.contains(&format!("../#/record/{}/{tab}", string(&row["id"])?)),
                format!("{name} has no source or access link"),
            )?;
        }
    }
    let links = html_links(string(&landing["charts"])?)?;
    let mut charts = links
        .iter()
        .filter(|url| url.starts_with("#/record/"))
        .peekable();
    require(
        charts.peek().is_some(),
        "Landing charts have no record links",
    )?;
    for url in charts {
        check(url, "index.html")?;
    }
    let sitemap = fs::read_to_string(site.join("sitemap.xml"))?;
    inspect_text(&sitemap, "sitemap.xml")?;
    let mut reader = Reader::from_str(&sitemap);
    let mut locations = 0;
    loop {
        match reader.read_event()? {
            Event::Start(element) if element.local_name().as_ref() == b"loc" => {
                let location = reader.read_text(element.name())?;
                let text = location.decode()?;
                let location = quick_xml::escape::unescape(&text)?;
                require(!location.trim().is_empty(), "Sitemap has an empty location")?;
                check(&location, "sitemap.xml")?;
                locations += 1;
            }
            Event::Empty(element) if element.local_name().as_ref() == b"loc" => {
                return Err(invalid("Sitemap has an empty location").into());
            }
            Event::DocType(_) => return Err(invalid("Sitemap includes a document type").into()),
            Event::Eof => break,
            _ => {}
        }
    }
    require(locations > 0, "Sitemap has no locations")
}

#[derive(Default)]
struct CoverageTotals {
    historical: u64,
    recent: u64,
    added: u64,
    gained: u64,
}

impl CoverageTotals {
    fn observe(&mut self, row: &Value, coverage: &serde_json::Map<String, Value>) {
        if truth(&row["sid"]) {
            self.recent += 1;
        } else {
            self.historical += 1;
        }
        let added = coverage.values().filter(|state| *state == "added").count() as u64;
        self.added += added;
        self.gained += u64::from(added > 0);
    }

    fn verify(&self, totals: &Value, snapshot: &Value) -> Result<()> {
        for (key, actual) in [
            ("historical", self.historical),
            ("recent", self.recent),
            ("added", self.added),
            ("gained", self.gained),
        ] {
            require(
                count(&totals[key])? == actual && count(&snapshot[key])? == actual,
                format!("Coverage total {key} differs between records, summary or snapshot"),
            )?;
        }
        Ok(())
    }
}

/// Validate the complete built site with no network or browser access.
pub fn audit(site: &Path) -> Result<()> {
    let files = file_inventory(site)?;
    let data = site.join("data");
    let catalog = read_json(&data.join("catalog.json"))?;
    let report = read_json(&data.join("audit.json"))?;
    let landing = read_json(&data.join("landing.json"))?;
    let rows = array(&catalog)?;
    let snapshot: Value = serde_json::from_str(include_str!("../publication-snapshot.json"))?;
    require(
        rows.len() as u64 == count(&snapshot["records"])?,
        "Public catalog size differs from the reviewed snapshot",
    )?;
    let mut records = BTreeMap::new();
    let mut by_study = HashMap::new();
    let mut modes: BTreeMap<&str, u64> = BTreeMap::new();
    for row in rows {
        let slug = string(&row["id"])?;
        require(
            RECORD_ID.is_match(slug) && slug != HELD && records.insert(slug, row).is_none(),
            "Invalid or duplicate catalog ID",
        )?;
        if truth(&row["sid"]) {
            let sid = string(&row["sid"])?;
            require(
                STUDY_ID.is_match(sid) && by_study.insert(sid, row).is_none(),
                format!("{slug}: invalid or duplicate study ID"),
            )?;
        }
        *modes.entry(string(&row["accessMode"])?).or_default() += 1;
    }
    require(
        json!(modes) == snapshot["access_modes"]
            && rows.iter().filter(|row| row["access"] == "Files").count() as u64
                == count(&snapshot["original_files"])?,
        "Public acquisition mode inventory differs",
    )?;
    require(
        report["public"] == true
            && !truth(&report["inventory"])
            && !truth(&report["policy"])
            && report["totals"].get("claims").is_none(),
        "Audit summary exposes source evidence",
    )?;
    let fields = object(&report["fields"])?;
    require(
        fields.len() as u64 == count(&snapshot["coverage_fields"])?,
        "Coverage dictionary differs from the reviewed snapshot",
    )?;

    let mut expected = BTreeSet::from([
        "data/catalog.json".to_string(),
        "data/audit.json".to_string(),
        "data/landing.json".to_string(),
    ]);
    expected.extend(by_study.keys().map(|sid| format!("study/{sid}.html")));
    let mut images = BTreeSet::new();
    let mut features: BTreeMap<String, u64> = BTreeMap::new();
    let mut reviewed_landing = crate::pages::landing::Landing::default();
    let mut totals = CoverageTotals::default();
    let mut coverage: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (slug, row) in &records {
        let detail = read_json(&data.join(format!("{slug}.json")))?;
        reviewed_landing.observe(row, &detail);
        let mut check = || -> Result<()> {
            let duplicate = &detail["study"]["duplicate_of"];
            if truth(duplicate) {
                let duplicate = string(duplicate)?;
                require(
                    (records.contains_key(duplicate) || by_study.contains_key(duplicate))
                        && *slug != duplicate
                        && row["sid"] != duplicate,
                    "Invalid duplicate-record reference",
                )?;
            }
            let record_coverage = object(&detail["coverage"])?;
            totals.observe(row, record_coverage);
            require(
                record_coverage.len() == fields.len()
                    && record_coverage
                        .keys()
                        .all(|field| fields.contains_key(field)),
                "Record coverage fields differ from summary",
            )?;
            require(
                count(&row["covered"])?
                    == record_coverage
                        .values()
                        .filter(|state| {
                            state
                                .as_str()
                                .is_some_and(|state| DOCUMENTED.contains(&state))
                        })
                        .count() as u64,
                "Record documented-field count differs",
            )?;
            require(
                count(&row["conflicts"])? == array(&row["conflictFields"])?.len() as u64
                    && array(&row["conflictFields"])?.len()
                        == record_coverage
                            .values()
                            .filter(|state| *state == "conflict")
                            .count(),
                "Record conflict count differs",
            )?;
            let row_features = array(&row["features"])?
                .iter()
                .map(string)
                .collect::<Result<BTreeSet<_>>>()?;
            require(
                row_features.len() == array(&row["features"])?.len(),
                "Record has duplicate feature labels",
            )?;
            capabilities(row, &detail)?;
            let sources = sources(&detail)?;
            check_privacy(row, &detail, sources)?;
            check_images(site, slug, row, &detail, sources, &mut images)?;
            let mut croissant = None;
            if row["tier"] == "public" {
                if truth(&detail["card"]) {
                    let path = format!("{slug}.card.json");
                    require(
                        read_json(&data.join(&path))? == detail["card"],
                        "Public card differs from detail",
                    )?;
                    expected.insert(format!("data/{path}"));
                }
                let path = format!("{slug}.croissant.json");
                if files.contains(&format!("data/{path}")) {
                    let record = read_json(&data.join(&path))?;
                    require(truth(&record["recordSet"]), "Croissant has no record set")?;
                    croissant = Some(record);
                    expected.insert(format!("data/{path}"));
                }
            }
            check_record(row, &detail, sources, croissant.as_ref())?;
            for feature in row_features {
                *features.entry(feature.to_string()).or_default() += 1;
            }
            for (field, state) in record_coverage {
                *coverage
                    .entry(field.to_string())
                    .or_default()
                    .entry(string(state)?.to_string())
                    .or_default() += 1;
            }
            expected.insert(format!("data/{slug}.json"));
            if truth(&row["tier"]) {
                expected.insert(format!("dataset/{slug}.html"));
            }
            Ok(())
        };
        check().map_err(|error| invalid(format!("{slug}: {error}")))?;
    }

    totals.verify(&report["totals"], &snapshot)?;
    require(
        json!(features) == report["counts"] && json!(coverage) == report["coverage"],
        "Summary counts differ from the records",
    )?;
    require(
        reviewed_landing.finish() == landing,
        "Collection charts differ from the projected records",
    )?;
    let mut states: BTreeMap<&str, u64> = BTreeMap::new();
    for field in coverage.values() {
        for (state, n) in field {
            *states.entry(state).or_default() += n;
        }
    }
    require(
        states.values().sum::<u64>() == (rows.len() * fields.len()) as u64
            && DOCUMENTED
                .iter()
                .map(|state| states.get(state).copied().unwrap_or_default())
                .sum::<u64>()
                == count(&snapshot["documented"])?
            && report["totals"]["documented"] == snapshot["documented"]
            && states.get("conflict").copied().unwrap_or_default()
                == count(&snapshot["conflicts"])?
            && report["totals"]["conflicts"] == snapshot["conflicts"],
        "Coverage summary totals differ from the publication snapshot",
    )?;
    require(
        features.get("Spatial image").copied().unwrap_or_default()
            == count(&snapshot["spatial_records"])?
            && images.len() as u64 == count(&snapshot["spatial_images"])?,
        "Spatial preview inventory differs",
    )?;
    expected.extend(images.iter().map(|name| format!("data/{name}")));
    let observed: BTreeSet<_> = files
        .iter()
        .filter(|name| {
            ["data/", "dataset/", "study/"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
        })
        .cloned()
        .collect();
    if let Some(name) = observed.difference(&expected).next() {
        return Err(invalid(format!("Unexpected catalog file {name}")).into());
    }
    if let Some(name) = expected.difference(&observed).next() {
        return Err(invalid(format!("Missing catalog file {name}")).into());
    }
    check_links(site, &files, &records, &by_study, &landing)?;
    println!(
        "Audited {} records, {} fields and {} PNGs",
        rows.len(),
        fields.len(),
        images.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{check_privacy, decoded_url, html_links, inspect_text, CoverageTotals};

    #[test]
    fn coverage_totals_must_match_records_and_snapshot() {
        let mut observed = CoverageTotals::default();
        observed.observe(
            &json!({"sid":"S0001"}),
            json!({"a":"added","b":"added"}).as_object().unwrap(),
        );
        observed.observe(
            &json!({}),
            json!({"a":"prior","b":"revisited"}).as_object().unwrap(),
        );
        let totals = json!({"recent":1,"historical":1,"added":2,"gained":1});
        observed.verify(&totals, &totals).unwrap();
        for name in ["recent", "historical", "added", "gained"] {
            let mut changed = totals.clone();
            changed[name] = json!(0);
            assert!(observed.verify(&changed, &totals).is_err());
            assert!(observed.verify(&totals, &changed).is_err());
            assert!(observed.verify(&changed, &changed).is_err());
        }
    }

    #[test]
    fn offline_links_include_entity_decoded_urls_and_legacy_redirects() {
        let links = html_links(
            r#"<meta http-equiv="REFRESH" content="0; URL=../#/record/S0123/Access">
            <a href="https://example.test/?a=1&amp;b=2">Query</a>
            <img src=data/preview.png>"#,
        )
        .unwrap();
        assert_eq!(
            links,
            [
                "../#/record/S0123/Access",
                "https://example.test/?a=1&b=2",
                "data/preview.png"
            ],
        );
        assert!(html_links(r#"<meta http-equiv="refresh" content="0">"#).is_err());
        assert!(inspect_text(&decoded_url("data/hidden%2Eclaims%2Egz"), "fixture").is_err());
    }

    #[test]
    fn restricted_variables_allow_counts_and_refuse_observed_values() {
        let row = json!({"tier":"public_origin","accessMode":"gated","access":"Token"});
        let preview = |v| json!({"card":{"variables":[v]}});
        assert!(
            check_privacy(&row, &preview(json!({"statistics_status":"unverified_for_this_edition","stats":{"n":10,"n_missing":1}})), &[]).is_ok()
        );
        for v in [
            json!({"statistics_status":{"min":1}}),
            json!({"statistics_status":"1.0"}),
            json!({"stats":{"min":1}}),
            json!({"stats":{"max":9}}),
            json!({"histogram":{"edges":[0,1,2],"counts":[1,8]}}),
            json!({"class_stats":[{"name":"A"}]}),
        ] {
            assert!(check_privacy(&row, &preview(v), &[]).is_err());
        }
    }

    #[test]
    fn public_origin_details_reject_identity_and_single_observation_scores() {
        let row = json!({"tier": "public_origin", "accessMode": "external"});
        let quantized = json!({"spectral": {"score_plot": {"grid": 32, "points": [{"x": 1, "y": 2, "count": 2}]}}});
        assert!(check_privacy(&row, &json!({}), std::slice::from_ref(&quantized)).is_ok());
        let mut singleton = quantized;
        singleton["spectral"]["score_plot"]["points"][0]["count"] = json!(1);
        assert!(check_privacy(&row, &json!({}), &[singleton]).is_err());
        let restricted =
            json!({"tier": "public_origin", "accessMode": "gated", "originReview": "restricted"});
        assert!(check_privacy(&restricted, &json!({"descriptor": {"ids": {}}}), &[]).is_err());
    }
}

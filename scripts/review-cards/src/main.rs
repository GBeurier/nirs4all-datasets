// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Refresh aggregate summaries from keyed reference tables, without exporting rows.
use n4m::{
    diagnostics::{correlation_test, CorrelationMethod},
    preflight, Context, MatrixRef,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const POTATO: &str = "potato_manitoba_v3";
const PLASTIC: &str = "zenodo_ftir_plastics";
fn load(p: impl AsRef<Path>) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
fn verified(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let b = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&b)) != expected {
        return Err(format!("Wrong edition at {}", path.display()).into());
    }
    Ok(b)
}
fn distribution(ctx: &Context, v: &Value, cells: &[&str]) -> Result<Value> {
    let mut out = json!({"name":v["name"],"type":v["type"],"role":"target","unit":v["unit"],"denominator":"canonical_observations"});
    let n = cells.len();
    let mut values = Vec::new();
    let mut classes = BTreeMap::new();
    for &s in cells {
        if s.trim().is_empty() {
            continue;
        }
        if v["type"] == "numeric" {
            let value = s.trim().replace(',', ".").parse::<f64>()?;
            if !value.is_finite() {
                return Err("nonfinite reference".into());
            }
            values.push(value);
        } else {
            *classes.entry(s.trim()).or_insert(0usize) += 1;
        }
    }
    let valid = if v["type"] == "numeric" {
        values.len()
    } else {
        classes.values().sum()
    };
    out["normalization"] =
        json!({"present":valid,"missing":n-valid,"total":n,"name":v["name"],"unit":v["unit"]});
    if v["type"] == "numeric" && valid > 0 {
        let [_, min, max, mean, std, q1, median, q3] = preflight::summary(ctx, &values, None)?;
        out["stats"] = json!({"n":n,"n_missing":n-valid,"min":min,"max":max,"mean":mean,"std":std,"q1":q1,"median":median,"q3":q3});
        if max > min {
            let bins = 24;
            let step = (max - min) / bins as f64;
            let mut counts = vec![0usize; bins];
            for v in values {
                counts[(((v - min) / step) as usize).min(bins - 1)] += 1;
            }
            let mut edges = (0..bins).map(|i| min + i as f64 * step).collect::<Vec<_>>();
            edges.push(max);
            out["histogram"] = json!({"counts":counts,"edges":edges});
        }
    } else if v["type"] != "numeric" {
        let mut top: Vec<_> = classes.iter().collect();
        top.sort_by_key(|(_, c)| std::cmp::Reverse(**c));
        let top = top
            .iter()
            .take(20)
            .map(|(name, count)| json!({"name":name,"count":count}))
            .collect::<Vec<_>>();
        out["stats"] =
            json!({"n":n,"n_missing":n-valid,"n_classes":classes.len(),"top_classes":top});
    } else {
        out["stats"] = json!({"n":n,"n_missing":n});
    }
    Ok(out)
}
fn xy(
    ctx: &Context,
    axis: &[f64],
    x: &[f64],
    y: &[Option<f64>],
    target: &Value,
    derivative: bool,
) -> Result<Option<Value>> {
    let observed: Vec<_> = y
        .iter()
        .enumerate()
        .filter_map(|(i, y)| y.map(|v| (i, v)))
        .collect();
    if observed.len() < 3 || observed.iter().all(|v| v.1 == observed[0].1) {
        return Ok(None);
    }
    let values = observed.iter().map(|p| p.1).collect::<Vec<_>>();
    let mut corr = Vec::new();
    let mut coords = Vec::new();
    for (j, &coord) in axis.iter().enumerate() {
        let mut column = observed
            .iter()
            .map(|p| x[p.0 * axis.len() + j])
            .collect::<Vec<_>>();
        if column.iter().all(|v| *v == column[0]) {
            continue;
        }
        if derivative && column.iter().any(|v| v.abs() > 0.0 && v.abs() < 1e-12) {
            for v in &mut column {
                *v += 0.125;
            }
        }
        let r =
            correlation_test(ctx, &column, &values, CorrelationMethod::Pearson, 0, 0)?.coefficient;
        if r.is_finite() {
            corr.push(r);
            coords.push(coord);
        }
    }
    if corr.is_empty() {
        return Ok(None);
    }
    let abs = corr.iter().map(|v| v.abs()).collect::<Vec<_>>();
    let best = (0..abs.len())
        .max_by(|&i, &j| abs[i].total_cmp(&abs[j]))
        .unwrap();
    let mean = preflight::summary(ctx, &abs, None)?[3];
    let take = (0..abs.len())
        .step_by(abs.len().div_ceil(256))
        .chain([best, abs.len() - 1])
        .collect::<std::collections::BTreeSet<_>>();
    let selected = |a: &[f64]| take.iter().map(|&i| a[i]).collect::<Vec<_>>();
    Ok(Some(
        json!({"target":target,"population":"complete_spectra_and_observed_target","n":observed.len(),"max_abs_corr":abs[best],"argmax_axis":coords[best],"mean_abs_corr":mean,"frac_abs_corr_gt_0_5":abs.iter().filter(|v|**v>0.5).count() as f64/abs.len() as f64,"curve":{"axis":selected(&coords),"corr":selected(&corr),"abs_corr":selected(&abs)}}),
    ))
}
fn spectra(ctx: &Context, x: &[f64], axis: &[f64], derivative: bool) -> Result<Value> {
    let rows = x.len() / axis.len();
    // Bound the descriptive PCA using an even systematic sample over the full
    // acquisition order. All measured coordinates are retained for the fit.
    let stride = rows.div_ceil(256);
    let sample = x
        .chunks_exact(axis.len())
        .step_by(stride)
        .flatten()
        .copied()
        .collect::<Vec<_>>();
    // Centered PCA is translation invariant. Shift signed derivatives away from
    // roundoff near zero for the bounded dynamic range of the Methods solver.
    let mut sample = sample;
    if derivative && sample.iter().any(|v| v.abs() > 0.0 && v.abs() < 1e-12) {
        for v in &mut sample {
            *v += 0.125;
        }
    }
    let pca = preflight::pca(
        ctx,
        MatrixRef::row_major(&sample, sample.len() / axis.len(), axis.len())?,
        2,
    )?;
    if !pca.full_moments[0].is_finite() || pca.full_moments[0] <= 0.0 {
        return Err("PCA requires positive finite variance".into());
    }
    let ratio = pca
        .eigenvalues
        .iter()
        .map(|v| v / pca.full_moments[0])
        .collect::<Vec<_>>();
    let points = pca
        .scores
        .data
        .chunks_exact(2)
        .map(|s| json!({"x":s[0],"y":s[1]}))
        .collect::<Vec<_>>();
    let mut curve = json!({"axis":[],"mean":[],"median":[],"q25":[],"q75":[]});
    for j in (0..axis.len())
        .step_by(axis.len().div_ceil(300))
        .chain([axis.len() - 1])
        .collect::<std::collections::BTreeSet<_>>()
    {
        let col = x.chunks_exact(axis.len()).map(|r| r[j]).collect::<Vec<_>>();
        let [_, _, _, mean, _, q1, median, q3] = preflight::summary(ctx, &col, None)?;
        for (key, value) in [
            ("axis", axis[j]),
            ("mean", mean),
            ("q25", q1),
            ("median", median),
            ("q75", q3),
        ] {
            curve[key].as_array_mut().unwrap().push(json!(value));
        }
    }
    Ok(
        json!({"curve":curve,"score_plot":{"points":points,"explained_variance_ratio":ratio},"pca":{"sample_size":pca.scores.rows,"sampling_stride":stride,"components":2,"explained_variance_ratio":ratio}}),
    )
}
// Check the missing dairy projections at native precision. Each block has
// distinct observation IDs but duplicates one spectrum on its own grid.
fn verify_dairy_blocks(base: &Path) -> Result<Value> {
    let id = "dairy_carbohydrates_ftir";
    let root = Path::new("datasets").join(id);
    let card = load(root.join("card.json"))?;
    let manifest = load(root.join("manifest.json"))?;
    let mut blocks = json!({});
    for source in card["sources"].as_array().ok_or("Missing source blocks")? {
        let n = source["n_observations"]
            .as_u64()
            .ok_or("Missing row count")? as usize;
        if n < 3 || source["spectral"]["score_plot"].is_object() {
            continue;
        }
        let key = source["source_id"].as_str().ok_or("Missing source name")?;
        let name = format!("{key}.csv");
        let file = manifest["files"]
            .as_array()
            .ok_or("Missing manifest")?
            .iter()
            .find(|f| f["path"] == format!("raw/{name}"))
            .ok_or("Unlisted source")?;
        let digest = file["sha256"].as_str().ok_or("Missing source digest")?;
        let bytes = verified(&base.join(id).join(&name), digest)?;
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(bytes.as_slice());
        let axis = reader
            .headers()?
            .iter()
            .skip(1)
            .map(str::parse::<f64>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut x = Vec::new();
        let mut keys = HashSet::new();
        for row in reader.records() {
            let row = row?;
            if row[0].is_empty() || !keys.insert(row[0].to_owned()) {
                return Err(format!("Duplicate or empty observation in {name}").into());
            }
            for value in row.iter().skip(1) {
                x.push(value.parse::<f64>()?);
            }
        }
        if keys.len() != n
            || source["n_variables"] != axis.len()
            || !x.iter().all(|v| v.is_finite())
        {
            return Err(format!("Invalid block {name}").into());
        }

        if axis.is_empty()
            || x.chunks_exact(axis.len())
                .any(|row| row != &x[..axis.len()])
        {
            return Err(format!("Review the changed spectrum population in {name}").into());
        }
        blocks[key] = json!({"pca":{"status":"constant_spectra","rows":n,"source_sha256":digest}});
    }
    Ok(json!({"sources":blocks}))
}

fn main() -> Result<()> {
    let base = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Pass private reviewed tables directory")?,
    );
    let ctx = Context::new()?;
    let index = load("catalog/index.json")?;
    let reviewed = load("catalog/reviewed-tables.json")?;
    let mut records = json!({});
    for id in [
        "fairdata_bovine_knee_ligament_nir_manual",
        "harvard_dataverse_forage_quality_visnir_manual",
        "mendeley_chicken_meat_authenticity_handheld_nir",
        "figshare_uva_illicit_drugs_avg_nir",
        "rod_raman_native_axis_1925points_13194863",
        "rod_raman_native_axis_972points_70adf657",
        POTATO,
        PLASTIC,
    ] {
        let d = &index["datasets"][id]["descriptor"];
        let dir = base.join(id);
        let source_root = Path::new("datasets").join(id);
        let manifest = load(source_root.join("manifest.json"))?;
        let read = |name: &str| -> Result<Vec<u8>> {
            let expected = &reviewed[id]["replacements"][name];
            if let Some(hash) = expected["sha256"].as_str() {
                return verified(&dir.join(name), hash);
            }
            let raw = format!("raw/{name}");
            let entry = manifest["files"]
                .as_array()
                .ok_or("no files")?
                .iter()
                .find(|f| f["path"] == raw)
                .ok_or("no matching table")?;
            verified(
                &if matches!(id, PLASTIC | POTATO) {
                    dir.join(name)
                } else {
                    source_root.join(&raw)
                },
                entry["sha256"].as_str().ok_or("no digest")?,
            )
        };
        let y = read("Y.csv")?;
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(y.as_slice());
        let header = reader.headers()?.clone();
        if header.get(0) != Some("observation_id") {
            return Err("Expected keyed references".into());
        }
        let mut targets = BTreeMap::new();
        for row in reader.records() {
            let row = row?;
            if row[0].is_empty() || targets.insert(row[0].to_owned(), row).is_some() {
                return Err("Invalid Y key".into());
            }
        }
        let mut variables = Vec::new();
        let mut numeric = Vec::new();
        for v in d["variables"]
            .as_array()
            .ok_or("missing variables")?
            .iter()
            .filter(|v| v["role"] == "target")
        {
            let name = v["name"].as_str().ok_or("no target name")?;
            let j = header
                .iter()
                .position(|k| k == name)
                .ok_or_else(|| format!("{id}: missing {name}"))?;
            if id == POTATO {
                let m = read("M.csv")?;
                let mut meta = csv::ReaderBuilder::new()
                    .delimiter(b';')
                    .from_reader(m.as_slice());
                let sample = meta
                    .headers()?
                    .iter()
                    .position(|v| v == "sample_id")
                    .ok_or("missing plot key")?;
                let mut plots = BTreeMap::new();
                let mut seen = HashSet::new();
                for record in meta.records() {
                    let r = record?;
                    let value = &targets.get(&r[0]).ok_or("no reference for plot")?[j];
                    if r[sample].is_empty()
                        || !seen.insert(r[0].to_owned())
                        || plots
                            .insert(r[sample].to_owned(), value)
                            .is_some_and(|prior| prior != value)
                    {
                        return Err("Contradictory plot references".into());
                    }
                }
                if seen.len() != targets.len() || plots.len() != 60 {
                    return Err("Unexpected Manitoba key set".into());
                }
                let mut summary =
                    distribution(&ctx, v, &plots.values().copied().collect::<Vec<_>>())?;
                summary["denominator"] = json!("sample_id");
                variables.push(summary);
            } else {
                let cells = targets.values().map(|r| &r[j]).collect::<Vec<_>>();
                variables.push(distribution(&ctx, v, &cells)?);
            }
            if v["type"] == "numeric" {
                numeric.push((j, &v["name"]));
            }
        }
        let mut blocks = json!({});
        for src in d["sources"].as_array().ok_or("no sources")? {
            let source = src["source_id"].as_str().ok_or("source")?;
            let derivative = id == POTATO && matches!(source, "X7" | "X8" | "X9");
            if numeric.is_empty() && id != PLASTIC {
                continue;
            }
            let b = read(&format!("{source}.csv"))?;
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(b';')
                .from_reader(b.as_slice());
            let axis = reader
                .headers()?
                .iter()
                .skip(1)
                .map(str::parse::<f64>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let mut seen = HashSet::new();
            let mut keys = Vec::new();
            let mut x = Vec::new();
            for record in reader.records() {
                let row = record?;
                if !seen.insert(row[0].to_owned()) || !targets.contains_key(&row[0]) {
                    return Err(format!("{id} key mismatch").into());
                }
                if id == PLASTIC && targets[&row[0]][1].is_empty() {
                    continue;
                }
                // Use the same complete-spectrum population on every band of a profile.
                if row.iter().skip(1).any(|s| s.trim().is_empty()) {
                    continue;
                }
                keys.push(row[0].to_owned());
                for cell in row.iter().skip(1) {
                    let value = cell.parse::<f64>()?;
                    if !value.is_finite() {
                        return Err("Invalid X".into());
                    }
                    x.push(value);
                }
            }
            if id == PLASTIC {
                if keys.len() != 2993 {
                    return Err("Unexpected verified FTIR population".into());
                }
                blocks[source] = spectra(&ctx, &x, &axis, derivative)?;
            } else {
                let mut profiles = vec![];
                for &(col, name) in &numeric {
                    let values = keys
                        .iter()
                        .map(|k| {
                            let v = targets[k][col].trim();
                            if v.is_empty() {
                                Ok(None)
                            } else {
                                v.replace(',', ".").parse::<f64>().map(Some)
                            }
                        })
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    if let Some(profile) = xy(&ctx, &axis, &x, &values, name, derivative)? {
                        profiles.push(profile)
                    }
                }
                let mut block = if id == POTATO {
                    spectra(&ctx, &x, &axis, derivative)?
                } else {
                    json!({})
                };
                block["xy"] = json!(profiles);
                blocks[source] = block;
            }
        }
        eprintln!(
            "{id} {} observations, {} targets",
            targets.len(),
            variables.len()
        );
        records[id] = json!({"variables":variables,"sources":blocks,"y_sha256":format!("{:x}",Sha256::digest(&y))});
    }
    // Recompute class counts for variables whose former numerical summaries
    // are no longer applicable. No raw class values enter the catalog index.
    for (id, entry) in index["datasets"].as_object().ok_or("no entries")? {
        let root = Path::new("datasets").join(id);
        if !root.join("card.json").is_file() {
            continue;
        }
        let card = load(root.join("card.json"))?;
        let mut changed = vec![];
        for v in entry["descriptor"]["variables"]
            .as_array()
            .ok_or("no variables")?
        {
            if v["role"] == "target"
                && v["type"] == "categorical"
                && card["variables"].as_array().is_some_and(|variables| {
                    variables
                        .iter()
                        .any(|orig| orig["type"] == "numeric" && orig["name"] == v["name"])
                })
            {
                changed.push(v)
            }
        }
        if changed.is_empty() {
            continue;
        }
        let manifest = load(root.join("manifest.json"))?;
        let file = manifest["files"]
            .as_array()
            .ok_or("files")?
            .iter()
            .find(|f| f["path"] == "raw/Y.csv")
            .ok_or("expected Y.csv")?;
        let rev = &reviewed[id]["replacements"]["Y.csv"];
        let expected = rev["sha256"]
            .as_str()
            .or(file["sha256"].as_str())
            .ok_or("missing digest")?;
        let p = base.join(id).join("Y.csv");
        let bytes = verified(
            &if p.is_file() {
                p
            } else {
                root.join("raw/Y.csv")
            },
            expected,
        )?;
        let mut r = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(bytes.as_slice());
        let header = r.headers()?.clone();
        let data = r.records().collect::<std::result::Result<Vec<_>, _>>()?;
        let mut vars = vec![];
        for v in changed {
            let j = header
                .iter()
                .position(|k| k == v["name"])
                .ok_or_else(|| format!("{id}: missing {}", v["name"]))?;
            let cells = data.iter().map(|r| &r[j]).collect::<Vec<_>>();
            vars.push(distribution(&ctx, v, &cells)?);
        }
        records[id] = json!({"variables":vars,"sources":{},"y_sha256":expected});
    }
    records["dairy_carbohydrates_ftir"] = verify_dairy_blocks(&base)?;
    fs::write(
        "catalog/display/reviewed-statistics.json",
        serde_json::to_string(&records)? + "\n",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_references_do_not_become_classes_or_values() -> Result<()> {
        let ctx = Context::new()?;
        let cells = ["1", "", "2", "1", "3"];
        let numeric = distribution(&ctx, &json!({"type":"numeric"}), &cells)?;
        assert_eq!(numeric["stats"]["mean"], 1.75);
        assert_eq!(numeric["normalization"]["missing"], 1);
        let labels = distribution(&ctx, &json!({"type":"categorical"}), &cells)?;
        assert_eq!(labels["stats"]["n_classes"], 3);
        assert_eq!(
            labels["stats"]["top_classes"][0],
            json!({"name":"1","count":2})
        );
        Ok(())
    }

    #[test]
    fn correlation_uses_the_same_observed_rows_on_each_band() -> Result<()> {
        let ctx = Context::new()?;
        let y = [Some(1.), None, Some(3.), Some(4.)];
        let x = [2., 5., 100., 1., 6., 5., 8., 5.];
        let profile = xy(&ctx, &[400., 500.], &x, &y, &json!("target"), false)?.unwrap();
        assert_eq!(profile["n"], 3);
        assert_eq!(profile["curve"]["axis"], json!([400.0]));
        assert!((profile["max_abs_corr"].as_f64().unwrap() - 1.).abs() < 1e-12);
        Ok(())
    }
}

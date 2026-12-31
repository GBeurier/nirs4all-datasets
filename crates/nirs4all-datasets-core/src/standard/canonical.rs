// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Adapt a pinned canonical edition to the same keyed tables as local CSV.
//! Formats decodes Parquet. This module owns the canonical directory layout,
//! the precision companion and the edition-specific variable key.

use super::*;
use crate::delegates::lot_c::columnar::{scalar, vector};
use arrow_array::{Array, Float32Array, RecordBatch};
use std::collections::HashMap;

pub(super) const PROFILE: &str = "nirs4all.datasets.canonical-tables.v1";

#[cfg(feature = "net")]
pub(crate) fn load(id: &str, source: &str, path: &std::path::Path) -> Result<BrowserPrepared> {
    let nested = path.join("canonical");
    let base = if path.join("dataset.json").is_file() {
        path
    } else {
        &nested
    };
    if !base.is_dir() || base.is_symlink() {
        return Err(invalid(format!("{id}: supply the authorized directory containing canonical/dataset.json or dataset.json")));
    }
    let plan = plan(id, source)?;
    let mut files = Vec::new();
    for r in plan["resources"].as_array().unwrap() {
        let name = r["name"].as_str().unwrap();
        let file = base.join(name);
        if file.is_symlink() || file.parent().is_some_and(|p| p.is_symlink()) || !file.is_file() {
            return Err(invalid(format!("Missing canonical file {name}")));
        }
        files.push(BrowserFile {
            name: name.into(),
            bytes: std::fs::read(file)?,
        });
    }
    prepare(id, source, &files)
}

fn batches(raw: &[u8]) -> Result<impl Iterator<Item = Result<RecordBatch>>> {
    Ok(
        nirs4all_formats::parquet_batches(bytes::Bytes::copy_from_slice(raw), &[], 256)
            .map_err(invalid)?
            .map(|b| b.map_err(invalid)),
    )
}

fn field<'a>(batch: &'a RecordBatch, key: &str) -> Result<&'a arrow_array::ArrayRef> {
    batch
        .column_by_name(key)
        .ok_or_else(|| invalid(format!("Missing canonical field {key}")))
}

fn precision(
    files: &[BrowserFile],
    source: &str,
    width: usize,
) -> Result<HashMap<String, Vec<f64>>> {
    let mut values = HashMap::new();
    let name = format!("precision/{source}_f64.parquet");
    let Some(file) = files.iter().find(|f| f.name == name) else {
        return Ok(values);
    };
    for b in batches(&file.bytes)? {
        let b = b?;
        if b.num_columns() != 2 {
            return Err(invalid("Expected one keyed precision vector"));
        }
        for row in 0..b.num_rows() {
            let id = scalar(field(&b, OBS)?, row)?;
            let x = vector(b.column(1), row, Some(width))?;
            if values.insert(id, x).is_some() {
                return Err(invalid("Duplicate companion observation"));
            }
        }
    }
    if values.is_empty() {
        return Err(invalid("Empty precision companion"));
    }
    Ok(values)
}

#[derive(Default)]
struct Variables {
    names: Vec<String>,
    rows: HashMap<String, Vec<String>>,
    by_sample: bool,
}

fn variables(files: &[BrowserFile], cfg: &Value) -> Result<Variables> {
    let mut vars = Variables::default();
    let Some(file) = files.iter().find(|f| f.name == "variables.parquet") else {
        if !cfg["variables"].is_null() {
            return Err(invalid("Missing variable table"));
        }
        return Ok(vars);
    };
    let key = cfg["variables"]["join_key"]
        .as_str()
        .filter(|k| matches!(*k, OBS | SAMPLE))
        .ok_or_else(|| invalid("Invalid variable join key"))?;
    vars.by_sample = key == SAMPLE;
    for b in batches(&file.bytes)? {
        let b = b?;
        let keys = field(&b, key)?;
        vars.names = b
            .schema()
            .fields()
            .iter()
            .map(|f| f.name().to_owned())
            .collect();
        for row in 0..b.num_rows() {
            let k = scalar(keys, row)?;
            let values = b
                .columns()
                .iter()
                .map(|c| scalar(c, row))
                .collect::<Result<_>>()?;
            if k.is_empty() || vars.rows.insert(k, values).is_some() {
                return Err(invalid("Empty or repeated variable key"));
            }
        }
    }
    Ok(vars)
}

fn table(name: String) -> (String, csv::Writer<Vec<u8>>) {
    (
        name,
        csv::WriterBuilder::new()
            .delimiter(b';')
            .from_writer(Vec::new()),
    )
}

pub(super) fn project(
    id: &str,
    source: &str,
    files: &[BrowserFile],
    mut proof: Value,
    plan: &Value,
) -> Result<BrowserPrepared> {
    let descriptor =
        crate::browser::local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let cfg: Value = serde_json::from_slice(bytes(files, "dataset.json")?)?;
    let block = &plan["source"];
    let name = format!("sources/{source}.parquet");
    if cfg["id"] != id
        || !cfg["sources"].as_array().is_some_and(|a| {
            a.iter()
                .any(|s| s["source_id"] == source && s["path"] == format!("canonical/{name}"))
        })
    {
        return Err(invalid("Canonical source mismatch"));
    }
    let width = block["n_variables"]
        .as_u64()
        .ok_or_else(|| invalid("Missing canonical width"))? as usize;
    let mut full = precision(files, source, width)?;
    let precise = !full.is_empty();
    let vars = variables(files, &cfg)?;
    let indices = (0..vars.names.len())
        .filter(|&j| !matches!(vars.names[j].as_str(), OBS | SAMPLE))
        .collect::<Vec<_>>();
    let mut x = table(format!("{source}.csv"));
    let mut m = table("M.csv".into());
    let mut y = table("Y.csv".into());
    let targets = descriptor["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["role"] == "target")
        .collect::<Vec<_>>();
    let is_target = |name: &str| {
        targets
            .iter()
            .any(|t| t["name"] == name || t["original_name"] == name)
    };
    let meta = indices
        .iter()
        .copied()
        .filter(|&j| !is_target(&vars.names[j]))
        .collect::<Vec<_>>();
    let response = indices
        .iter()
        .copied()
        .filter(|&j| is_target(&vars.names[j]))
        .collect::<Vec<_>>();
    m.1.write_record(
        [OBS, SAMPLE]
            .into_iter()
            .chain(meta.iter().map(|&j| vars.names[j].as_str())),
    )
    .map_err(invalid)?;
    y.1.write_record(
        [OBS]
            .into_iter()
            .chain(response.iter().map(|&j| vars.names[j].as_str())),
    )
    .map_err(invalid)?;
    let mut count = 0;
    for b in batches(bytes(files, &name)?)? {
        let b = b?;
        let schema = b.schema();
        let signals = schema
            .fields()
            .iter()
            .enumerate()
            .filter(|(_, f)| f.name().parse::<f64>().is_ok())
            .collect::<Vec<_>>();
        if signals.len() != width {
            return Err(invalid(format!(
                "Expected {width} bands, received {}",
                signals.len()
            )));
        }
        if count == 0 {
            x.1.write_record(
                std::iter::once(OBS).chain(signals.iter().map(|(_, f)| f.name().as_str())),
            )
            .map_err(invalid)?;
        }
        let obs = field(&b, OBS)?;
        let samples = field(&b, SAMPLE)?;
        let cols = signals
            .iter()
            .map(|(i, _)| {
                b.column(*i)
                    .as_any()
                    .downcast_ref::<Float32Array>()
                    .ok_or_else(|| invalid("Expected canonical float32 measurements"))
            })
            .collect::<Result<Vec<_>>>()?;
        for i in 0..b.num_rows() {
            let key = scalar(obs, i)?;
            let sample = scalar(samples, i)?;
            x.1.write_field(&key).map_err(invalid)?;
            let exact = full.remove(&key);
            if precise && exact.is_none() {
                return Err(invalid("Missing observation in precision companion"));
            }
            for (j, c) in cols.iter().enumerate() {
                let val = if let Some(row) = &exact {
                    row[j]
                } else if c.is_null(i) {
                    f64::NAN
                } else {
                    f64::from(c.value(i))
                };
                if val.is_nan() {
                    x.1.write_field("").map_err(invalid)?;
                } else {
                    // Keep float-valued signals outside the integer domain in float notation.
                    if val.abs() >= (1_u64 << 53) as f64 {
                        x.1.write_field(format!("{val:e}")).map_err(invalid)?;
                    } else {
                        x.1.write_field(val.to_string()).map_err(invalid)?;
                    }
                }
            }
            x.1.write_record(None::<&str>).map_err(invalid)?;
            let matched = vars.rows.get(if vars.by_sample { &sample } else { &key });
            if !vars.names.is_empty() && matched.is_none() {
                return Err(invalid("Unmatched canonical variable key"));
            }
            let col = |&j: &usize| matched.map(|v| v[j].as_str()).unwrap_or_default();
            m.1.write_record(
                [key.as_str(), sample.as_str()]
                    .into_iter()
                    .chain(meta.iter().map(col)),
            )
            .map_err(invalid)?;
            y.1.write_record(std::iter::once(key.as_str()).chain(response.iter().map(col)))
                .map_err(invalid)?;
            count += 1;
        }
    }
    if !full.is_empty() || block["n_observations"] != count as u64 {
        return Err(invalid("Incomplete canonical observations"));
    }
    let tables = [x, m, y]
        .into_iter()
        .map(|(name, w)| {
            Ok(BrowserFile {
                name,
                bytes: w.into_inner().map_err(invalid)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut plan = plan.clone();
    plan["identity"] = json!({"sample_status":if descriptor["ids"]["sample_id_available"]==true{"available"}else{"unavailable"},"columns":[SAMPLE],"identity":"column","target_review":["canonical"],"preserve_sample_tokens":true});
    proof["profile"] = json!(PROFILE);
    proof["representation"] = json!("canonical");
    proof["source_precision"] = json!(if precise { "float64" } else { "float32" });
    project_with_contract(id, source, &tables, proof, descriptor, &plan)
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! GeoPackage tabular attributes, ordered by the author's feature identifiers.
use super::*;
use rusqlite::{types::ValueRef, Connection, OpenFlags};
use serde_json::{json, Value};
use std::io::Write;

fn table(file: &BrowserFile, name: &str) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let mut copy = tempfile::NamedTempFile::new()?;
    copy.write_all(&file.bytes)?;
    let db = Connection::open_with_flags(copy.path(), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(invalid)?;
    db.execute_batch("PRAGMA trusted_schema=OFF")
        .map_err(invalid)?;
    let mut stmt = db
        .prepare(&format!("SELECT * FROM {name} ORDER BY fid"))
        .map_err(invalid)?;
    let keys = stmt
        .column_names()
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    let mut cursor = stmt.query([]).map_err(invalid)?;
    let mut rows = vec![];
    while let Some(row) = cursor.next().map_err(invalid)? {
        let mut data = vec![];
        for (i, key) in keys.iter().enumerate() {
            data.push(match row.get_ref(i).map_err(invalid)? {
                ValueRef::Null => String::new(),
                ValueRef::Integer(n) => n.to_string(),
                ValueRef::Real(n) => n.to_string(),
                ValueRef::Text(s) => std::str::from_utf8(s).map_err(invalid)?.into(),
                ValueRef::Blob(b) if key == "geom" => hex::encode(b),
                ValueRef::Blob(b) => std::str::from_utf8(b).map_err(invalid)?.into(),
            });
        }
        rows.push(data);
    }
    Ok((keys, rows))
}

pub(super) fn project(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut surveys = HashMap::new();
    for (file, month) in files.iter().zip(["2023-06", "2023-09"]) {
        let mut csv = csv::Reader::from_reader(file.bytes.as_slice());
        let header = csv.headers().map_err(invalid)?.clone();
        for r in csv.records() {
            let r = r.map_err(invalid)?;
            let mut cover = json!({});
            for (k, v) in header
                .iter()
                .zip(r.iter())
                .skip(1)
                .filter(|(k, _)| *k != "X")
            {
                cover[k] = json!(number(v)?)
            }
            surveys.insert((month, r[r.len() - 1].to_owned()), cover.to_string());
        }
    }
    let mut blocks = vec![];
    let mut cover = HashMap::new();
    for (file, (name, views)) in files[2..].iter().zip([
        ("hyplant_asd_updated_speclib", &["hyplant", "asd"][..]),
        (
            "asd_gnss_filtered_final_grouped_perday",
            &["plot", "species"][..],
        ),
        ("enmap_speclib", &["enmap"][..]),
    ]) {
        let (names, records) = table(file, name)?;
        let fields = names
            .iter()
            .filter(|n| !matches!(n.as_str(), "profiles_sd" | "profiles_refl"))
            .map(|n| {
                if n == "geom" {
                    "geometry_hex"
                } else {
                    n.as_str()
                }
            })
            .collect::<Vec<_>>();
        for &view in views {
            let mut axis = vec![];
            let mut x = vec![];
            let mut rows = vec![];
            for row in &records {
                let get = |key: &str| {
                    names
                        .iter()
                        .position(|v| v == key)
                        .map(|p| row[p].as_str())
                        .unwrap_or_default()
                };
                let species = get("species");
                let id = get("id");
                let group = match view {
                    "hyplant" | "asd" => {
                        if !get("sensor").eq_ignore_ascii_case(view) {
                            continue;
                        }
                        format!("flight-{}", get("measurement_id"))
                    }
                    "enmap" => format!("enmap-{}", get("pixel")),
                    _ => {
                        let plot = species
                            .strip_prefix('N')
                            .is_some_and(|s| s.parse::<u32>().is_ok());
                        if plot != (view == "plot") {
                            continue;
                        }
                        if plot {
                            format!("plot-{species}")
                        } else {
                            format!("mean-{id}")
                        }
                    }
                };
                let class = match get("share_NPV") {
                    "" => "",
                    v => match number(v)? {
                        0. => "0",
                        33. => "1-33",
                        66. => "34-66",
                        99. => "67-99",
                        100. => "100",
                        _ => return Err(invalid("Invalid vegetation cover interval")),
                    },
                };
                if !class.is_empty()
                    && cover
                        .insert(group.clone(), class)
                        .is_some_and(|v| v != class)
                {
                    return Err(invalid("Conflicting vegetation cover"));
                }
                let data: Value = serde_json::from_str(get("profiles_refl"))?;
                let a: Vec<f64> = serde_json::from_value(data["x"].clone())?;
                if data["xUnit"] != "Nanometers"
                    || !data["bbl"]
                        .as_array()
                        .is_some_and(|v| v.len() == a.len() && v.iter().all(|n| n == 1))
                    || (!axis.is_empty() && axis != a)
                {
                    return Err(invalid("Incompatible GeoPackage grid"));
                }
                axis = a;
                x.push(
                    data["y"]
                        .as_array()
                        .ok_or_else(|| invalid("Missing reflectance"))?
                        .iter()
                        .map(|n| n.as_f64().unwrap_or(f64::NAN))
                        .collect(),
                );
                let mut label = fields
                    .iter()
                    .map(|&k| get(if k == "geometry_hex" { "geom" } else { k }).to_owned())
                    .collect::<Vec<_>>();
                let survey = if view == "plot" {
                    surveys
                        .get(&(get("Date").get(..7).unwrap_or_default(), species.into()))
                        .ok_or_else(|| invalid("Missing plot survey"))?
                        .clone()
                } else {
                    String::new()
                };
                label.extend([format!("{view}-{id}"), group, class.into(), survey]);
                rows.push(label);
            }
            let mut keys = fields.clone();
            keys.extend([
                "observation_id",
                "sample_id",
                "npv_cover_class",
                "survey_cover_pct",
            ]);
            blocks.push(block(view, axis, x, cols(&keys, rows)?)?);
        }
    }
    Ok(blocks)
}

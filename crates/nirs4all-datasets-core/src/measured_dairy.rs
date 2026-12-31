// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Retain the dairy release's distinct instrument grids and ambiguous labels.
use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{invalid, number, require, sheet, strings, Projection};
use crate::Result;
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub(crate) fn supports(id: &str) -> bool {
    id == "dairy_carbohydrates_ftir"
}

struct Scan {
    observation: String,
    values: Vec<String>,
    labels: Vec<String>,
    digest: String,
}
struct Group {
    name: String,
    axis: Vec<String>,
    rows: Vec<Scan>,
}

fn read(file: BrowserFile, blank: bool) -> Result<(&'static str, Vec<f64>, Vec<f64>)> {
    let csv = file.name.ends_with(".csv");
    let rows = if csv {
        read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)?
    } else {
        sheet(&file, None, None)?
    };
    require(
        rows.len() > 5 && rows.iter().all(|r| r.len() == 2),
        "Invalid dairy spectrum",
    )?;
    let labeled = rows[0][0] == "XLabel";
    if csv || labeled {
        require(
            labeled
                && rows[0][1] == "Wavenumber"
                && rows[1][1] == "Absorbance"
                && (!csv || rows[2] == ["FileType", "Absorbance"]),
            "Unexpected dairy units",
        )?;
    }
    let mut axis = Vec::new();
    let mut values = Vec::new();
    for r in &rows[if labeled { 5 } else { 0 }..] {
        axis.push(number(&r[0])?);
        values.push(number(&r[1])?);
    }
    let kind = if !csv && axis.len() == 1896 {
        require(
            blank
                && axis.windows(2).all(|p| p[0] >= p[1])
                && axis
                    .iter()
                    .map(|v| v.to_bits())
                    .collect::<HashSet<_>>()
                    .len()
                    == 1869,
            "Unexpected blank grid",
        )?;
        axis = (1..=axis.len()).map(|i| i as f64).collect();
        "Indexed blank"
    } else if labeled {
        "Absorbance"
    } else {
        "Unspecified signal"
    };
    Ok((kind, axis, values))
}

pub(crate) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    require(
        supports(id) && d["tier"] == "public" && d["id"] == id && files.len() == 2,
        "Expected both dairy archives",
    )?;
    let mut ordered = files.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|f| &f.name);
    let re = Regex::new(r"G([\d.]+)Glt([\d.]+)L([\d.]+)").unwrap();
    let mut groups = Vec::<Group>::new();
    let mut indices = HashMap::new();
    let mut assignments = HashMap::new();
    let mut conflicts = HashSet::new();
    for file in ordered {
        let commercial = file.name.starts_with("Comercials");
        let mut z = archive(&file.bytes)?;
        let names = members(&mut z, |_| true)?;
        require(
            names.len() == if commercial { 8 } else { 861 },
            "Missing dairy measurements",
        )?;
        for (name, pos) in names {
            let label = stem(&name)?;
            let mut sugars = vec![String::new(); 3];
            let mut lot = "";
            let series = if commercial {
                "commercial"
            } else {
                let mut path = name.split('/').skip(1);
                let s = path
                    .next()
                    .and_then(|v| v.strip_prefix("Dataset_"))
                    .ok_or_else(|| invalid("Invalid series"))?;
                if s != "blanco" {
                    lot = path.next().ok_or_else(|| invalid("Missing lot"))?;
                }
                let caps = re
                    .captures(label)
                    .ok_or_else(|| invalid("Missing dairy recipe"))?;
                for i in 0..3 {
                    sugars[i] = number(&caps[i + 1])?.to_string();
                }
                s
            };
            let (kind, axis, values) = read(
                BrowserFile {
                    name: name.clone(),
                    bytes: member(&mut z, pos)?,
                },
                series == "blanco",
            )?;
            let identity = axis
                .iter()
                .chain(&values)
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>();
            let digest = crate::hash::sha256_hex_bytes(&identity);
            if !commercial
                && assignments
                    .insert(digest.clone(), sugars.clone())
                    .is_some_and(|s| s != sugars)
            {
                conflicts.insert(digest.clone());
            }
            let key = (
                series.to_owned(),
                kind,
                axis.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            );
            let i = *indices.entry(key).or_insert_with(|| {
                let n = groups.len() + 1;
                groups.push(Group {
                    name: format!("{series} {n} {kind}"),
                    axis: axis.iter().map(ToString::to_string).collect(),
                    rows: Vec::new(),
                });
                n - 1
            });
            let mut labels = strings(&[label, lot, series, ""]);
            labels.extend(sugars);
            groups[i].rows.push(Scan {
                observation: name.replace('/', ":"),
                values: values.iter().map(ToString::to_string).collect(),
                labels,
                digest,
            });
        }
    }
    require(
        groups.len() == 140 && conflicts.len() == 4,
        format!(
            "Unexpected dairy groups {} or conflicts {}",
            groups.len(),
            conflicts.len()
        )
        .as_str(),
    )?;
    let mut out = Projection::new(
        d,
        strings(&["source_name", "lot_code", "series", "ambiguous_recipe"]),
    )?;
    for g in groups {
        out.add(d, &g.name, &g.axis, "", g.rows, |mut scan| {
            if conflicts.contains(&scan.digest) {
                scan.labels[3] = "yes".into();
                scan.labels[4..].fill(String::new());
            }
            Ok((scan.observation, scan.values, scan.labels))
        })?;
    }
    out.finish()
}

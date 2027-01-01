// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original tables with declared keys and source-specific metadata.
use super::{
    invalid,
    lot_c::{archive, entry_name, make_block, member, number, one_member},
    Block, BrowserFile, Column, Result,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use std::collections::{HashMap, HashSet};
type Rows = Vec<Vec<String>>;

fn rows(bytes: &[u8]) -> Result<Rows> {
    let rows = read_delimited_records(bytes, ',', false, None).map_err(invalid)?;
    if rows.is_empty() || rows.iter().any(|r| r.len() != rows[0].len()) {
        return Err(invalid("Expected a rectangular source table"));
    }
    Ok(rows)
}

fn numbers(row: &[String]) -> Result<Vec<f64>> {
    row.iter().map(|s| number(s)).collect()
}

fn lookup(data: &[Vec<String>]) -> Result<HashMap<&str, &[String]>> {
    let mut keys = HashMap::new();
    for row in data {
        if row[0].is_empty() || keys.insert(row[0].as_str(), &row[1..]).is_some() {
            return Err(invalid("Missing or repeated table key"));
        }
    }
    Ok(keys)
}

fn polymer(source: &str, file: &BrowserFile) -> Result<Block> {
    let mut zip = archive(file)?;
    let links = one_member(&zip, "/graphs.csv")?;
    let properties = one_member(&zip, "/meta.csv")?;
    let links = rows(&member(&mut zip, links)?)?;
    let properties = rows(&member(&mut zip, properties)?)?;
    let by_graph = lookup(&links)?;
    let by_polymer = lookup(&properties)?;
    // Exactly two pairs have identical native grids in this pinned archive.
    // Group by graph identity, preserving the first occurrence of each grid.
    let mut seen = HashSet::new();
    let mut order = Vec::new();
    let mut members = HashMap::new();
    for i in 0..zip.len() {
        let path = entry_name(&zip, i)?;
        if let Some((_, name)) = path.rsplit_once("/data/") {
            if let Some(key) = name.strip_suffix(".csv") {
                if !by_graph.contains_key(key) || members.insert(key.to_owned(), i).is_some() {
                    return Err(invalid("Unknown or duplicate graph"));
                }
                let first = match key {
                    "779" => "778",
                    "822" => "821",
                    other => other,
                };
                if seen.insert(first.to_owned()) {
                    order.push(vec![key.to_owned()]);
                } else {
                    order.last_mut().unwrap().push(key.to_owned());
                }
            }
        }
    }
    if members.len() != links.len() || order.len() != 858 {
        return Err(invalid("Incomplete polymer graph inventory"));
    }
    let index = source
        .trim_start_matches('X')
        .parse::<usize>()
        .map_err(invalid)?;
    let mut axis = Vec::new();
    let mut spectra = Vec::new();
    let mut samples = Vec::new();
    let mut tg = Vec::new();
    let mut tm = Vec::new();
    for key in &order[index - 1] {
        let data = rows(&member(&mut zip, members[key])?)?;
        let native = data
            .iter()
            .map(|r| number(&r[0]))
            .collect::<Result<Vec<_>>>()?;
        if !axis.is_empty() && axis != native {
            return Err(invalid("Polymer grid mismatch"));
        }
        axis = native;
        spectra.push(data.iter().map(|r| number(&r[1])).collect::<Result<_>>()?);
        let polymer = &by_graph[key.as_str()][0];
        let props = by_polymer
            .get(polymer.as_str())
            .ok_or_else(|| invalid("Missing polymer properties"))?;
        let measured = |s: &str| if s == "0" { String::new() } else { s.into() };
        tg.push(measured(&props[0]));
        tm.push(measured(&props[1]));
        samples.push(polymer.clone());
    }
    let obs = (1..=samples.len())
        .map(|i| format!("{source}:r{i}"))
        .collect();
    make_block(
        axis,
        spectra,
        vec![
            ("polymer".into(), samples.clone()),
            ("Tg".into(), tg),
            ("Tm".into(), tm),
        ],
        Some(samples),
        Some(obs),
        &["Tg", "Tm"],
    )
}

fn fuel(file: &BrowserFile) -> Result<Block> {
    let mut zip = archive(file)?;
    let mut get = |name: &str| {
        let i = one_member(&zip, name)?;
        rows(&member(&mut zip, i)?)
    };
    let spectra = get("/ftir_spectra.csv")?;
    let assays = get("/reference_properties.csv")?;
    let metadata = get("/sample_metadata.csv")?;
    let refs = lookup(&assays[1..])?;
    let blends = lookup(&metadata[1..])?;
    if refs.len() != blends.len() || refs.len() != lookup(&spectra[1..])?.len() {
        return Err(invalid("Different fuel key sets"));
    }
    let mut cols: Vec<Column> = assays[0][1..]
        .iter()
        .chain(&metadata[0][2..])
        .map(|k| (k.clone(), Vec::new()))
        .collect();
    let mut x = Vec::new();
    for row in &spectra[1..] {
        let key = row[0].as_str();
        let data = refs
            .get(key)
            .ok_or_else(|| invalid("Missing fuel reference"))?;
        let blend = blends.get(key).ok_or_else(|| invalid("Missing blend"))?;
        if data[0] != blend[0] {
            return Err(invalid("Conflicting Sample_ID"));
        }
        for ((_, values), v) in cols.iter_mut().zip(data.iter().chain(&blend[1..])) {
            values.push(v.clone());
        }
        x.push(numbers(&row[1..])?);
    }
    let samples = cols[0].1.clone();
    let targets = assays[0][2..]
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    make_block(
        numbers(&spectra[0][1..])?,
        x,
        cols,
        Some(samples),
        None,
        &targets,
    )
}

fn measured(id: &str, source: &str, index: usize, file: &BrowserFile) -> Result<Block> {
    let mut data = if id == "s0442" {
        let mut zip = archive(file)?;
        let i = one_member(&zip, "02_feature_matrix_raw_T.csv")?;
        rows(&member(&mut zip, i)?)?
    } else {
        rows(&file.bytes)?
    };
    if id == "s0753" {
        for row in &mut data {
            if row.len() != 2055 || row.pop().as_deref() != Some("") {
                return Err(invalid("Expected an empty terminal ZJUT field"));
            }
        }
    }
    let header = data.remove(0);
    let mut samples = Vec::new();
    let mut ids = Vec::new();
    let mut fields = Vec::<Column>::new();
    let mut targets = Vec::new();
    let start = match id {
        "s0434" => {
            // The first two columns are demographic information excluded by
            // the source review. No subject linkage exists between files.
            fields.push(("series".into(), vec![(index + 1).to_string(); data.len()]));
            for (j, key) in ["HEMOGLOBIN", "GLUCOSE"].iter().enumerate() {
                fields.push((
                    key.to_string(),
                    data.iter()
                        .map(|r| {
                            if index == 1 {
                                r[j + 2].clone()
                            } else {
                                String::new()
                            }
                        })
                        .collect(),
                ));
                targets.push(*key);
            }
            2 + 2 * index
        }
        "s0442" | "s0753" => {
            for (j, name) in header.iter().take(6).enumerate() {
                let values = data
                    .iter()
                    .map(|r| {
                        if name == "Spectrum_ID" {
                            r[j].parse::<usize>()
                                .map(|n| n.to_string())
                                .map_err(invalid)
                        } else {
                            Ok(r[j].clone())
                        }
                    })
                    .collect::<Result<_>>()?;
                fields.push((name.clone(), values));
            }
            if id == "s0442" {
                lookup(&data)?;
                targets.extend(["Type", "Subtype"]);
            } else {
                let label = file.name.split('_').next().unwrap();
                fields.push(("substance".into(), vec![label.into(); data.len()]));
                targets.push("substance");
            }
            6
        }
        _ => return Err(invalid("Unknown measured table")),
    };
    for (i, r) in data.iter().enumerate() {
        let k = i + 1;
        let (obs, sample) = match id {
            "s0442" => (format!("r{k}"), r[1].clone()),
            "s0753" => (
                format!("{source}:{source}:row:{k}"),
                format!("{source}:row:{k}"),
            ),
            _ => (format!("{source}:r{k}"), format!("{source}:r{k}")),
        };
        ids.push(obs);
        samples.push(sample);
    }
    let x = data
        .iter()
        .map(|r| numbers(&r[start..]))
        .collect::<Result<_>>()?;
    make_block(
        numbers(&header[start..])?,
        x,
        fields,
        Some(samples),
        Some(ids),
        &targets,
    )
}

pub(super) fn project(
    id: &str,
    source: &str,
    index: usize,
    files: &[BrowserFile],
    proof: &mut serde_json::Value,
) -> Result<Block> {
    let key = id.trim_start_matches("new_dec26_");
    let mut block = match key {
        "s0001" | "s0078" => {
            let data = rows(&files[0].bytes)?;
            if key == "s0001" {
                let uncertainty = data
                    .iter()
                    .map(|r| number(&r[2]))
                    .collect::<Result<Vec<_>>>()?;
                proof["band_uncertainty"] = serde_json::json!(uncertainty);
            }
            let axis = data.iter().map(|r| number(&r[0])).collect::<Result<_>>()?;
            let values = data.iter().map(|r| number(&r[1])).collect::<Result<_>>()?;
            let ids = vec!["row_1".into()];
            make_block(
                axis,
                vec![values],
                vec![],
                Some(ids.clone()),
                Some(ids),
                &[],
            )?
        }
        "s0589" | "s0590" => {
            let data = rows(&files[0].bytes)?;
            let axis = (0..1200).map(|i| i as f64).collect();
            let x = data
                .iter()
                .map(|r| numbers(&r[..1200]))
                .collect::<Result<_>>()?;
            let labels = data
                .iter()
                .map(|r| number(&r[1200]).map(|v| v.to_string()))
                .collect::<Result<_>>()?;
            let ids: Vec<_> = (1..=data.len())
                .map(|k| format!("{}:{k}", key.to_ascii_uppercase()))
                .collect();
            make_block(
                axis,
                x,
                vec![("class_code".into(), labels)],
                Some(ids.clone()),
                Some(ids),
                &["class_code"],
            )?
        }
        "s0413" => polymer(source, &files[0])?,
        "s0517" => fuel(&files[0])?,
        _ => measured(key, source, index, &files[index])?,
    };
    block.name = if matches!(key, "s0589" | "s0590") {
        "Raman"
    } else {
        source
    }
    .into();
    Ok(block)
}

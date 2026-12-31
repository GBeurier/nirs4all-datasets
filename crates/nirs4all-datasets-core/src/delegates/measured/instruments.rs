// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use regex::Regex;

struct Signal {
    axis: Vec<f64>,
    values: Vec<f64>,
    kind: String,
    meta: serde_json::Value,
}
fn native(file: &BrowserFile, name: &str) -> Result<Signal> {
    let mut records = nirs4all_formats::open_bytes(name, &file.bytes).map_err(invalid)?;
    if records.len() != 1 {
        return Err(invalid("Expected one native record"));
    }
    let r = records.remove(0);
    let (kind, s) = r
        .signals
        .into_iter()
        .next()
        .ok_or_else(|| invalid("Missing native signal"))?;
    Ok(Signal {
        axis: s.axis.values,
        values: s.values,
        kind,
        meta: serde_json::to_value(r.metadata)?,
    })
}
fn add(
    groups: &mut Vec<Block>,
    name: &str,
    s: Signal,
    fields: &[&str],
    labels: Vec<String>,
) -> Result<()> {
    if let Some(b) = groups
        .iter_mut()
        .find(|b| b.name == name && b.axis == s.axis)
    {
        b.x.push(s.values);
        for (c, v) in b.metadata.iter_mut().zip(labels) {
            c.1.push(v)
        }
    } else {
        groups.push(block(
            name,
            s.axis,
            vec![s.values],
            cols(fields, vec![labels])?,
        )?)
    }
    Ok(())
}
fn grouped(groups: Vec<Block>) -> Vec<Block> {
    let mut out = vec![];
    let mut pending = groups;
    while !pending.is_empty() {
        let name = pending[0].name.clone();
        let (mut views, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|b| b.name == name);
        if views.len() > 1 {
            for (i, b) in views.iter_mut().enumerate() {
                b.name = format!("{}_{}", name, i + 1)
            }
        }
        out.extend(views);
        pending = rest;
    }
    out
}
pub(super) fn cells(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut out = Vec::new();
    for f in files {
        let signal = native(f, "sample.0")?;
        let key = signal.meta["bruker_opus_history"][0]
            .as_str()
            .and_then(|v| v.split('\t').nth(2))
            .and_then(|v| v.strip_suffix(".0"))
            .ok_or_else(|| invalid("Missing OPUS trial label"))?
            .to_owned();
        let parts = key.split('-').collect::<Vec<_>>();
        let [trial, group, rep] = parts.as_slice() else {
            return Err(invalid("Invalid trial keys"));
        };
        if signal.kind != "absorbance"
            || !signal.meta["bruker_opus_params"]
                .as_object()
                .is_some_and(|m| {
                    m.values().any(|e| {
                        e["label"] == "Sample Origin Parameters" && e["parameters"]["SNM"] == key
                    })
                })
        {
            return Err(invalid("Inconsistent OPUS trial identity"));
        }
        add(
            &mut out,
            "atr",
            signal,
            &[
                "observation_id",
                "sample_id",
                "trial",
                "treatment",
                "aliquot",
            ],
            vec![
                key.clone(),
                format!("{trial}-{group}"),
                format!("run_{trial}"),
                group.to_string(),
                format!("rep_{rep}"),
            ],
        )?;
    }
    Ok(grouped(out))
}
pub(super) fn stones(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let tag = Regex::new(r"(?i) (KKT|ATR|log refl|ER)(?:\.[01])?$").map_err(invalid)?;
    let suffix = Regex::new(r"\.[01]\.?$").map_err(invalid)?;
    let direction = Regex::new(r"(?i) (para|parallel|orto|perpendicular) c\b").map_err(invalid)?;
    let mut out = vec![];
    let mut orientations = HashMap::new();
    for f in files {
        let s = native(f, &f.name)?;
        let name = stem(&f.name)?;
        let (base, file_mode) = if let Some(c) = tag.captures(name) {
            (
                &name[..c.get(0).unwrap().start()],
                c.get(1).unwrap().as_str(),
            )
        } else {
            (name, "unspecified")
        };
        let material = suffix.replace(base, "").into_owned();
        let opus = f.bytes.starts_with(&[10, 10, 254, 254]);
        let mode = if file_mode == "unspecified" {
            "er".into()
        } else {
            file_mode.to_ascii_lowercase().replace(' ', "_")
        };
        let mode = if mode == "er" && (!opus || s.kind != "reflectance") {
            "uncertain"
        } else if mode != "er" && s.kind == "reflectance" {
            "conflict"
        } else {
            &mode
        };
        let kind = if opus { s.kind.clone() } else { "text".into() };
        let label = s.meta["bruker_opus_history"][0]
            .as_str()
            .and_then(|h| h.split('\t').nth(2))
            .unwrap_or_default();
        if let Some(c) = direction
            .captures(label)
            .or_else(|| direction.captures(name))
        {
            // The OPUS history records the direction under a long instrument name.
            // Join it to the verified inventory key, including DOS aliases.
            let key = &f.name;
            let text = if c[1].to_lowercase().starts_with("par") {
                "parallel"
            } else {
                "perpendicular"
            };
            orientations.insert(key.to_lowercase(), text);
        }
        let negatives = s.values.iter().filter(|v| **v < 0.).count();
        add(
            &mut out,
            mode,
            s,
            &[
                "observation_id",
                "material_label",
                "file_mode",
                "data_kind",
                "negative_channels",
            ],
            vec![
                f.name.clone(),
                material,
                file_mode.into(),
                kind,
                negatives.to_string(),
            ],
        )?;
    }
    if orientations.len() != 20 {
        return Err(invalid(format!(
            "Expected 20 c-axis orientations, got {}",
            orientations.len()
        )));
    }
    for b in &mut out {
        let values = b.metadata[0]
            .1
            .iter()
            .map(|n| {
                orientations
                    .get(&n.to_lowercase())
                    .copied()
                    .unwrap_or_default()
                    .into()
            })
            .collect();
        b.metadata.push(("c_axis_orientation".into(), values));
    }
    Ok(grouped(out))
}

pub(super) fn polymer(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let re = Regex::new(r"^Sample (PP|ABS)(?:-g-MA| V[23]?|_dissolved1|-g-furan1)?$")
        .map_err(invalid)?;
    let mut seen: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut labels: Vec<Vec<String>> = vec![];
    let mut x = vec![];
    let mut axis = vec![];
    for (i, f) in files.iter().enumerate() {
        let fig = f
            .name
            .split_once("Figure")
            .and_then(|(_, v)| v.split_once('_'))
            .ok_or_else(|| invalid("Unknown FTIR figure"))?
            .0;
        let mut book = book(f)?;
        for sheet in book.sheet_names() {
            let t = book.worksheet_range(&sheet).map_err(invalid)?;
            let n = count(&t)?.0;
            let a = values(&t, 2..n, 0)?;
            let y = values(&t, 2..n, 1)?;
            if !axis.is_empty() && axis != a {
                return Err(invalid("Different figure axes"));
            }
            axis = a;
            let title = label(cell(&t, 0, 1));
            let title = title.split(" By ").next().unwrap();
            let family = if matches!(i, 5 | 7 | 8) {
                re.captures(title)
                    .map(|c| c[1].to_owned())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let id = format!("ftpo_{sheet}");
            let digest = y.iter().map(|v| v.to_bits()).collect();
            if let Some(&j) = seen.get(&digest) {
                let row = &mut labels[j];
                if row[0] != id {
                    return Err(invalid("Ambiguous FTIR sheet"));
                }
                row[1].push_str(&format!(" {fig}"));
                if !row[2].split(" / ").any(|s| s == title) {
                    row[2].push_str(&format!(" / {title}"))
                }
                if !family.is_empty() {
                    row[3] = family
                }
            } else {
                seen.insert(digest, x.len());
                x.push(y);
                labels.push(vec![id, fig.into(), title.into(), family]);
            }
        }
    }
    if labels.iter().filter(|r| !r[3].is_empty()).count() != 12 {
        return Err(invalid("Unexpected polymer label coverage"));
    }
    Ok(vec![block(
        "ftir",
        axis,
        x,
        cols(
            &[
                "observation_id",
                "figures",
                "header_labels",
                "polymer_family",
            ],
            labels,
        )?,
    )?])
}

pub(super) fn batch(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut out = vec![];
    let mut starts = HashMap::<String, f64>::new();
    let mut amounts = HashMap::new();
    for file in unzip(&files[0])? {
        if file.name.ends_with("_concentrations.csv") {
            let key = stem(&file.name)?
                .trim_end_matches("_concentrations")
                .to_owned();
            let rows = csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(file.bytes.as_slice())
                .records()
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(invalid)?;
            if rows.len() != 15 {
                return Err(invalid("Unexpected kinetics table"));
            }
            for j in 0..rows[0].len() {
                let time = (number(&rows[14][j])? * 1000.).round() as i64;
                amounts.insert(
                    (key.clone(), time),
                    rows[..11]
                        .iter()
                        .map(|r| r[j].to_owned())
                        .collect::<Vec<_>>(),
                );
            }
        }
        if !file.name.ends_with(".spa") {
            continue;
        }
        let s = native(&file, &file.name)?;
        if s.kind != "absorbance" {
            return Err(invalid("Missing batch absorbance"));
        }
        let parts = file.name.split('/').collect::<Vec<_>>();
        let [_, run, phase, name] = parts.as_slice() else {
            return Err(invalid("Unknown kinetic series"));
        };
        let title = if *run == "references_for_MCR" {
            "reference"
        } else {
            phase
        };
        let time = s.meta["omnic_timestamp_seconds"]
            .as_f64()
            .ok_or_else(|| invalid("Missing OMNIC time"))?;
        if *phase == "gas" {
            let start = starts.entry(run.to_string()).or_insert(time);
            *start = start.min(time)
        }
        let scans = s.meta["scan_count"].to_string();
        add(
            &mut out,
            title,
            s,
            &[
                "observation_id",
                "series",
                "compartment",
                "scans",
                "omnic_seconds",
            ],
            vec![
                format!("{run}_{phase}_{name}"),
                run.to_string(),
                phase.to_string(),
                scans,
                time.to_string(),
            ],
        )?;
    }
    for b in &mut out {
        let mut elapsed = vec![];
        let mut data = vec![vec![]; 11];
        for i in 0..b.x.len() {
            let run = &b.metadata[1].1[i];
            let mut profile = None;
            if let Some(start) = starts.get(run) {
                let hours = (number(&b.metadata[4].1[i])? - start) / 3600.;
                elapsed.push(hours.to_string());
                if b.metadata[2].1[i] == "sample" {
                    profile =
                        amounts.remove(&(run.clone(), (hours * 1000.).round_ties_even() as i64));
                }
            } else {
                elapsed.push(String::new())
            }
            for (j, col) in data.iter_mut().enumerate() {
                col.push(profile.as_ref().map(|v| v[j].clone()).unwrap_or_default());
            }
        }
        b.metadata.push(("elapsed_hours".into(), elapsed));
        for (name, column) in [
            "adsorbed_isobutanol",
            "adsorbed_2_butanol",
            "adsorbed_trans_2_butene",
            "pore_oligomer",
            "gas_isobutanol",
            "external_sites",
            "gas_water",
            "gas_2_butenes",
            "gas_isobutene",
            "bronsted_sites",
            "adsorbed_water",
        ]
        .into_iter()
        .zip(data)
        {
            b.metadata.push((format!("profile_{name}_umol"), column))
        }
    }
    if !amounts.is_empty() {
        return Err(invalid("Unmatched kinetic records"));
    }
    Ok(grouped(out))
}

pub(super) fn silver(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let originals = archive(files.last().unwrap())?;
    let mut out = vec![];
    for (file, fig) in files.iter().zip([2, 4, 5, 6, 7]) {
        let mut csv = csv::Reader::from_reader(file.bytes.as_slice());
        let header = csv.headers().map_err(invalid)?.clone();
        let spec = header
            .iter()
            .enumerate()
            .filter_map(|(i, k)| k.parse::<f64>().ok().map(|v| (i, v)))
            .collect::<Vec<_>>();
        let axis = spec.iter().map(|p| p.1).collect::<Vec<_>>();
        let meta = header
            .iter()
            .enumerate()
            .filter(|(_, name)| !name.is_empty() && *name != "X1" && name.parse::<f64>().is_err())
            .collect::<Vec<_>>();
        let mut names: HashMap<Vec<u64>, Vec<String>> = HashMap::new();
        for txt in originals
            .iter()
            .filter(|f| f.name.starts_with(&format!("Figure {fig}/")) && f.name.ends_with(".txt"))
        {
            let mut key = vec![];
            for (i, line) in txt
                .bytes
                .split(|&v| v == b'\n')
                .skip(89)
                .filter(|l| l.len() > 1)
                .enumerate()
            {
                let cols = std::str::from_utf8(line)
                    .map_err(invalid)?
                    .split(';')
                    .collect::<Vec<_>>();
                if cols.len() < 8
                    || i >= axis.len()
                    || (number(&cols[3].replace(',', "."))? - axis[i]).abs() > 2e-11
                {
                    return Err(invalid("SERS raw axis mismatch"));
                }
                key.push(number(&cols[7].replace(',', "."))?.to_bits());
            }
            names.entry(key).or_default().push(stem(&txt.name)?.into());
        }
        let mut labels: Vec<Vec<String>> = vec![];
        let mut x = vec![];
        let mut seen: HashMap<Vec<u64>, usize> = HashMap::new();
        let conc = header.iter().position(|k| k == "conc");
        for rec in csv.records() {
            let r = rec.map_err(invalid)?;
            let row = spec
                .iter()
                .map(|(i, _)| number(&r[*i]))
                .collect::<Result<Vec<_>>>()?;
            let key = row.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
            let mut protocol = meta
                .iter()
                .map(|(i, _)| r[*i].to_owned())
                .collect::<Vec<_>>();
            protocol.push(
                conc.map(|i| r[i].trim_end_matches("uM").into())
                    .unwrap_or_default(),
            );
            if let Some(&i) = seen.get(&key) {
                if labels[i][3..] != protocol {
                    return Err(invalid("Conflicting SERS protocol"));
                }
                labels[i][2].push_str(&format!("_{}", &r[0]));
            } else {
                let members = names
                    .remove(&key)
                    .ok_or_else(|| invalid("SERS trace not found in original exports"))?;
                let mut fields = vec![
                    format!("f{fig}_{}", members.join("_")),
                    format!("fig{fig}"),
                    r[0].to_owned(),
                ];
                fields.extend(protocol);
                seen.insert(key, x.len());
                x.push(row);
                labels.push(fields);
            }
        }
        if !names.is_empty() {
            return Err(invalid("Unpaired SERS exports"));
        }
        let mut fields: Vec<String> =
            vec!["observation_id".into(), "figure".into(), "csv_keys".into()];
        fields.extend(
            meta.iter()
                .map(|(_, n)| format!("protocol_{}", n.to_lowercase())),
        );
        fields.push("spike_um".into());
        out.push(block(
            &format!("fig{fig}"),
            axis,
            x,
            cols(
                &fields.iter().map(String::as_str).collect::<Vec<_>>(),
                labels,
            )?,
        )?);
    }
    Ok(out)
}

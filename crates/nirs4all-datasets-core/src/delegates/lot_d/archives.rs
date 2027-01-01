// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::*;
use flate2::read::GzDecoder;
use rds2rust::{RObject, VectorData};
use regex::Regex;
use std::io::Cursor;

pub(super) fn plastics(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let mut traces = Vec::new();
    for file in files {
        let polymer = Path::new(&file.name)
            .file_stem()
            .and_then(|p| p.to_str())
            .and_then(|stem| stem.rsplit('-').next())
            .ok_or_else(|| invalid("Missing original plastic archive label"))?;
        let mut zip = archive(file)?;
        for index in selected_members(&zip, &[".txt"])? {
            let name = entry_name(&zip, index)?.into_owned();
            if name.contains(".ipynb_checkpoints") {
                continue;
            }
            let setting = Path::new(&name)
                .parent()
                .and_then(Path::file_name)
                .and_then(|label| label.to_str())
                .unwrap_or_default()
                .to_string();
            let raw = member(&mut zip, index)?;
            let marker = b"Pixel;Wavelength;Wavenumber;Raman Shift;";
            let start = raw
                .windows(marker.len())
                .position(|v| v == marker)
                .ok_or_else(|| invalid("Missing original Raman table header"))?;
            let text = std::str::from_utf8(&raw[start..]).map_err(invalid)?;
            let (header, data) = text
                .split_once('\n')
                .ok_or_else(|| invalid("Missing Raman data rows"))?;
            if header.split(';').nth(7) != Some("Dark Subtracted #1") {
                return Err(invalid("Missing original dark-subtracted Raman signal"));
            }
            let mut axis = Vec::new();
            let mut x = Vec::new();
            for line in data.lines().filter(|v| !v.trim().is_empty()) {
                let line = line.trim();
                let cells: Vec<_> = line.strip_suffix(';').unwrap_or(line).split(';').collect();
                if cells.len() != 11 {
                    return Err(invalid("Unexpected Raman export column count"));
                }
                axis.push(number(&cells[3].replace(',', "."))?);
                x.push(number(&cells[7].replace(',', "."))?);
            }
            if x.len() != 2048 {
                return Err(invalid("Unexpected plastic Raman channel count"));
            }
            traces.push(Trace::new(
                axis,
                x,
                [
                    ("member", name),
                    ("polymer", polymer.into()),
                    ("setting", setting),
                ],
            ));
        }
    }
    if traces.len() != 3000 {
        return Err(invalid("Unexpected original plastic profile count"));
    }
    Ok(traces)
}

pub(super) fn maps(file: &BrowserFile) -> Result<Vec<Trace>> {
    let mut zip = archive(file)?;
    let mut traces = Vec::new();
    for (ordinal, index) in selected_members(&zip, &[".txt"])?.into_iter().enumerate() {
        let data = member(&mut zip, index)?;
        let file_index = (ordinal + 1).to_string();
        let lines = data.split(|&byte| byte == b'\n').count() - usize::from(data.ends_with(b"\n"));
        if lines == 50 {
            let text = std::str::from_utf8(&data).map_err(invalid)?;
            let mut lines = text.lines();
            let mut header = lines.next().unwrap_or_default().split('\t');
            let missing =
                |field: &str| field.trim().is_empty() || field.trim().eq_ignore_ascii_case("nan");
            if !header.next().is_some_and(missing) || !header.next().is_some_and(missing) {
                return Err(invalid(
                    "Raman map header must begin with two missing coordinates",
                ));
            }
            let axis = header.map(number).collect::<Result<Vec<_>>>()?;
            for (position, line) in lines.enumerate() {
                let v = line.split('\t').map(number).collect::<Result<Vec<_>>>()?;
                if v.len() != axis.len() + 2 || !v.iter().all(|n| n.is_finite()) {
                    return Err(invalid("Unexpected original Raman map row"));
                }
                traces.push(Trace::new(
                    axis.clone(),
                    v[2..].to_vec(),
                    [
                        ("file_index", file_index.clone()),
                        ("position", (position + 1).to_string()),
                        ("map_x", v[0].to_string()),
                        ("map_y", v[1].to_string()),
                    ],
                ));
            }
        } else if lines >= 1000 {
            let (axis, x) = read_pair(data.as_slice(), 0, None)?;
            traces.push(Trace::new(
                axis,
                x,
                [("file_index", file_index), ("position", "1".into())],
            ));
        } else {
            return Err(invalid("Unexpected short original Raman trace"));
        }
    }
    Ok(traces)
}

fn native_signal(file: &BrowserFile) -> Result<(Vec<f64>, Vec<f64>)> {
    let record = nirs4all_formats::open_bytes(&file.name, &file.bytes)
        .map_err(invalid)?
        .into_iter()
        .next()
        .ok_or_else(|| invalid("Missing native Raman spectral record"))?;
    let signal = record
        .signals
        .into_values()
        .next()
        .ok_or_else(|| invalid("Missing native Raman signal"))?;
    if signal.axis.unit != "cm-1" {
        return Err(invalid("Expected original Raman wavenumber units"));
    }
    Ok((signal.axis.values, signal.values))
}

fn orient(axis: &mut [f64], values: &mut [f64]) {
    if axis.windows(2).all(|p| p[0] > p[1]) {
        axis.reverse();
        values.reverse();
    }
}

pub(super) fn polymers(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let mut traces = Vec::new();
    for file in files.iter().filter(|file| file.name.ends_with(".JDX")) {
        let (axis, x) = native_signal(file)?;
        let csv_name = format!("{}.CSV", file.name.trim_end_matches(".JDX"));
        let csv = files
            .iter()
            .find(|f| f.name == csv_name)
            .ok_or_else(|| invalid("Missing paired original Raman CSV"))?;
        let (check_axis, check_signal) = read_pair(csv.bytes.as_slice(), 0, Some(','))?;
        if !axis_close(&axis, &check_axis, 0.005) || !axis_close(&x, &check_signal, 0.01) {
            return Err(invalid("Original paired JCAMP and Raman CSV differ"));
        }
        let polymer = file.name.split('-').next().unwrap_or_default().to_string();
        traces.push(Trace::new(
            axis,
            x,
            [("member", file.name.clone()), ("polymer", polymer)],
        ));
    }
    let alias = files
        .iter()
        .find(|file| file.name.ends_with(".SPA"))
        .ok_or_else(|| invalid("Missing original OMNIC alias"))?;
    let primary = traces
        .iter()
        .find(|trace| trace.field("polymer") == "CA")
        .ok_or_else(|| invalid("Missing primary JCAMP record for OMNIC cross-check"))?;
    let (mut axis, mut x) = native_signal(alias)?;
    orient(&mut axis, &mut x);
    let mut primary_axis = primary.axis.clone();
    let mut primary_x = primary.x.clone();
    orient(&mut primary_axis, &mut primary_x);
    if !axis_close(&axis, &primary_axis, 5e-4) || !axis_close(&x, &primary_x, 5e-5) {
        return Err(invalid(
            "Original OMNIC alias differs from the primary Raman spectrum",
        ));
    }
    Ok(traces)
}

pub(super) fn rar_spectra(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let mut traces = Vec::new();
    for (archive, file) in files
        .iter()
        .filter(|file| file.name.ends_with(".rar"))
        .enumerate()
    {
        // The source observation metadata uses positions in the archive,
        // including non-spectral members before each text trace.
        let mut rar =
            rar_reader::Archive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)?;
        for index in 0..rar.entries().len() {
            let entry = &rar.entries()[index];
            if !entry.is_file() || !entry.name.to_ascii_lowercase().ends_with(".txt") {
                continue;
            }
            if entry.size >= 10_000_000 {
                return Err(invalid("Unexpected size for the original Raman trace"));
            }
            let data = rar.extract_to_vec(index).map_err(invalid)?;
            let (axis, x) = read_pair(data.as_slice(), 0, None)?;
            traces.push(Trace::new(
                axis,
                x,
                [
                    ("archive_index", (archive + 1).to_string()),
                    ("member_number", (index + 1).to_string()),
                ],
            ));
        }
    }
    Ok(traces)
}

pub(super) fn component_library(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let file = files
        .iter()
        .find(|file| file.name.rsplit('/').next() == Some("raman_spectra_db.csv"))
        .ok_or_else(|| invalid("Missing original Raman library table"))?;
    let mut reader = csv::Reader::from_reader(file.bytes.as_slice());
    let headers = reader.headers().map_err(invalid)?;
    let field = |name| {
        headers
            .iter()
            .position(|v| v == name)
            .ok_or_else(|| invalid(format!("Missing original Raman library field {name}")))
    };
    let key = field("id")?;
    let component = field("component")?;
    let axis = field("wavenumbers")?;
    let x = field("intensity")?;
    let mut seen = HashSet::new();
    let mut traces = Vec::new();
    for row in reader.records() {
        let row = row.map_err(invalid)?;
        if row[key].is_empty()
            || !seen.insert(row[key].to_string())
            || row[component].trim().is_empty()
        {
            return Err(invalid("Missing or repeated Raman library record or class"));
        }
        let axis = serde_json::from_str(&row[axis]).map_err(invalid)?;
        let x = serde_json::from_str(&row[x]).map_err(invalid)?;
        traces.push(Trace::new(
            axis,
            x,
            [
                ("library_id", row[key].into()),
                ("component", row[component].into()),
            ],
        ));
    }
    if traces
        .iter()
        .map(|trace| trace.field("component"))
        .collect::<HashSet<_>>()
        .len()
        < 2
    {
        return Err(invalid("Missing Raman library class variation"));
    }
    Ok(traces)
}

pub(super) fn glass(source: &str, file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let naming =
        Regex::new(r"/Raman_([^_]+)_(untreated|[0-9]+deg)_depth([0-9]+)\.txt$").map_err(invalid)?;
    let mut traces = Vec::new();
    for index in selected_members(&zip, &[".txt", ".csv"])? {
        let name = entry_name(&zip, index)?.into_owned();
        if !name.contains("Raman_") {
            continue;
        }
        let payload = member(&mut zip, index)?;
        if !payload.starts_with(b"#Wave") {
            continue;
        }
        let delimiter = payload.starts_with(b"#Wave,").then_some(',');
        let [axis, x] = <[Vec<f64>; 2]>::try_from(load_numeric(
            payload.as_slice(),
            0,
            delimiter,
            Some([0, 1]),
        )?)
        .map_err(|_| invalid("Expected original Raman Wave and Intensity columns"))?;
        let labels = naming
            .captures(&name)
            .ok_or_else(|| invalid("Invalid original Raman glass experiment name"))?;
        let fields = [
            ("glass_composition", labels[1].into()),
            ("treatment_code", labels[2].into()),
            ("depth_index", labels[3].into()),
            ("member", name),
        ];
        traces.push(Trace::new(axis, x, fields));
    }
    if traces.len() != 30 {
        return Err(invalid(
            "Unexpected number of original Raman glass profiles",
        ));
    }
    let mut blocks = group(source, traces, &["glass_composition", "treatment_code"])?;
    quarantine_conflicts(&mut blocks, 2)?;
    Ok(blocks)
}

pub(in crate::delegates) fn quarantine_conflicts(
    blocks: &mut [Block],
    expected: usize,
) -> Result<()> {
    let mut groups = HashMap::<(Vec<u64>, Vec<u64>), usize>::new();
    let labels: HashSet<_> = blocks
        .iter()
        .flat_map(|block| block.targets[0].1.iter().cloned())
        .collect();
    let mut labels: Vec<_> = labels.into_iter().collect();
    labels.sort();
    let mut ranks: BTreeMap<_, _> = labels
        .into_iter()
        .enumerate()
        .map(|(i, label)| (label, i + 1))
        .collect();
    let mut marked = Vec::with_capacity(blocks.len());
    let mut profiles = Vec::<Vec<(usize, usize)>>::new();
    for (source, block) in blocks.iter().enumerate() {
        let axis: Vec<_> = block.axis.iter().map(|v| v.to_bits()).collect();
        let mut view = Vec::with_capacity(block.x.len());
        for (row, signal) in block.x.iter().enumerate() {
            let key = (
                axis.clone(),
                signal
                    .iter()
                    .map(|v| {
                        if v.is_nan() {
                            f64::NAN.to_bits()
                        } else {
                            v.to_bits()
                        }
                    })
                    .collect(),
            );
            let group = *groups.entry(key).or_insert_with(|| {
                profiles.push(Vec::new());
                profiles.len() - 1
            });
            profiles[group].push((source, row));
            view.push(group);
        }
        marked.push(view);
    }
    let mut held = 0;
    for profile in profiles.iter().filter(|profile| profile.len() > 1) {
        let (source, row) = profile[0];
        if !profile[1..].iter().any(|&(s, r)| {
            blocks[source]
                .targets
                .iter()
                .zip(&blocks[s].targets)
                .any(|(a, b)| a.1[row] != b.1[r])
        }) {
            return Err(invalid(
                "Repeated original library profile lacks the expected target conflict",
            ));
        }
        let mut affected: Vec<_> = profile
            .iter()
            .map(|&(s, r)| ranks[&blocks[s].targets[0].1[r]])
            .collect();
        affected.sort_unstable();
        let first = affected[0];
        for rank in ranks.values_mut() {
            if affected.binary_search(rank).is_ok() {
                *rank = first;
            }
        }
        held += profile.len();
    }
    if held != expected {
        return Err(invalid(
            "Unexpected number of conflicting original library profiles",
        ));
    }
    for (source, block) in blocks.iter_mut().enumerate() {
        let mut auditing: Columns = [
            "leakage_group",
            "exact_signal_group",
            "quarantined",
            "target_conflict",
            "profile_status",
        ]
        .into_iter()
        .map(|name| (name.into(), Vec::new()))
        .collect();
        auditing.extend(
            block
                .targets
                .iter()
                .map(|(name, _)| (format!("quarantine_{name}"), Vec::new())),
        );
        for (row, &group) in marked[source].iter().enumerate() {
            let held = profiles[group].len() > 1;
            auditing[0]
                .1
                .push(ranks[&block.targets[0].1[row]].to_string());
            auditing[1].1.push((group + 1).to_string());
            auditing[2].1.push(held.to_string());
            auditing[3].1.push(held.to_string());
            auditing[4].1.push(if held {
                "duplicate_conflict".into()
            } else {
                "unique".into()
            });
            for ((_, target), (_, archive)) in block.targets.iter_mut().zip(&mut auditing[5..]) {
                archive.push(if held {
                    std::mem::take(&mut target[row])
                } else {
                    String::new()
                });
            }
        }
        block.metadata.extend(auditing);
    }
    Ok(())
}

pub(super) fn tablet(source: &str, file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let index = *selected_members(&zip, &[".rdata"])?
        .first()
        .ok_or_else(|| invalid("Missing original tablet R workspace"))?;
    let payload = member(&mut zip, index)?;
    let mut workspace = Vec::new();
    GzDecoder::new(payload.as_slice())
        .read_to_end(&mut workspace)
        .map_err(invalid)?;
    if !workspace.starts_with(b"RDX2\n") && !workspace.starts_with(b"RDX3\n") {
        return Err(invalid("Expected an XDR R workspace for the tablet map"));
    }
    let parsed = rds2rust::read_rds(&workspace[5..])
        .map_err(invalid)?
        .object
        .into_concrete_deep();
    let RObject::Pairlist(objects) = parsed else {
        return Err(invalid("Expected original named R workspace objects"));
    };
    let tablet = objects
        .into_iter()
        .find(|object| object.tag.as_deref() == Some("test_data"))
        .ok_or_else(|| invalid("Missing original tablet hyperSpec object"))?;
    let RObject::S4Object(mut tablet) = tablet.value else {
        return Err(invalid("Expected native hyperSpec slots"));
    };
    let axis = tablet
        .slots
        .shift_remove("wavelength")
        .ok_or_else(|| invalid("Missing original tablet axis"))?;
    let axis = r_numeric(axis)?;
    let Some(RObject::DataFrame(mut data)) = tablet.slots.shift_remove("data") else {
        return Err(invalid("Expected original tablet data frame"));
    };
    let metadata = ["posx", "posy"]
        .into_iter()
        .map(|name| {
            let values = data
                .columns
                .shift_remove(name)
                .ok_or_else(|| invalid("Missing tablet map position"))?;
            let values = r_numeric(values)?
                .into_iter()
                .map(|v| {
                    if v.is_nan() {
                        String::new()
                    } else {
                        v.to_string()
                    }
                })
                .collect();
            Ok((name.into(), values))
        })
        .collect::<Result<Columns>>()?;
    let spectra = data
        .columns
        .shift_remove("spc")
        .ok_or_else(|| invalid("Missing tablet spectra matrix"))?;
    let (spectra, attributes) = match spectra {
        RObject::WithAttributes { object, attributes } => (*object, attributes),
        RObject::S3Object(s3) => (*s3.base, s3.attributes),
        _ => return Err(invalid("Missing tablet spectra matrix dimensions")),
    };
    let Some(RObject::Integer(VectorData::Owned(dim))) = attributes.get("dim") else {
        return Err(invalid("Missing original tablet matrix dimensions"));
    };
    let [rows, width] = dim.as_slice() else {
        return Err(invalid("Expected a two-dimensional tablet spectra matrix"));
    };
    let rows = usize::try_from(*rows).map_err(invalid)?;
    let width = usize::try_from(*width).map_err(invalid)?;
    let data = r_numeric(spectra)?;
    if rows == 0 || width != axis.len() || rows.checked_mul(width) != Some(data.len()) {
        return Err(invalid("Invalid original tablet spectra dimensions"));
    }
    let mut x = vec![Vec::with_capacity(width); rows];
    for column in data.chunks_exact(rows) {
        for (row, value) in x.iter_mut().zip(column) {
            row.push(*value);
        }
    }
    Ok(vec![block(source, axis, x, metadata, None, &[])?])
}

fn r_numeric(object: RObject) -> Result<Vec<f64>> {
    match object {
        RObject::Real(VectorData::Owned(values)) => Ok(values),
        RObject::Integer(VectorData::Owned(values)) => Ok(values
            .into_iter()
            .map(|v| {
                if v == i32::MIN {
                    f64::NAN
                } else {
                    f64::from(v)
                }
            })
            .collect()),
        RObject::WithAttributes { object, .. } => r_numeric(*object),
        _ => Err(invalid("Expected a native R numeric vector")),
    }
}

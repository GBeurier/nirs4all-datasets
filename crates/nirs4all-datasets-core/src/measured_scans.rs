// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Author inventories with time, map and particle-level identities.
use crate::{
    browser::BrowserFile,
    measured_series::{archive, member, members, stem},
    measured_simple::{fields, file, invalid, number, require, sheet, strings, table, Projection},
    Error, Result,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek};
type Row = Vec<String>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "irradiated_ices"
            | "oxygen_ice_series"
            | "plastic_fractions"
            | "weathered_particles"
            | "droplet_maps"
            | "sugar_scans"
    )
}

pub(crate) fn needs(id: &str, source: &str, f: &str) -> bool {
    match id {
        "irradiated_ices" => matches!(
            (source, f),
            ("h2co", "2021_05_15_W1_H2COpure_data.csv") | ("co2", "CO2_Abs_Wavenumber_Fluence.csv")
        ),
        "oxygen_ice_series" => f.strip_suffix("_IR.txt") == Some(source),
        "plastic_fractions" => matches!(
            (source, f),
            ("library", "clean_reference_library.csv")
                | ("pvc", "PVC_colour.csv")
                | ("hdpe", "hdpe_black.csv")
        ),
        "weathered_particles" => f.ends_with(".txt") || f == "content.xlsx",
        _ => true,
    }
}

fn read(bytes: &[u8], sep: char) -> Result<Vec<Row>> {
    read_delimited_records(
        bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes),
        sep,
        true,
        None,
    )
    .map_err(invalid)
}

fn irradiation(d: &Value, f: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let name = if f.name.starts_with("CO2_") {
        "co2"
    } else {
        "h2co"
    };
    let rows = read(&f.bytes, ';')?;
    let (header, data) = table(&rows)?;
    let k = fields(header, &["Wavenumber"])?[0];
    let bands = data
        .iter()
        .filter(|r| !matches!(r[k].as_str(), "NAN" | "NaN" | ""))
        .collect::<Vec<_>>();
    let axis = bands.iter().map(|r| r[k].clone()).collect::<Row>();
    let scans = header.iter().enumerate().filter(|(_, name)| {
        name.strip_prefix("Absorbance_")
            .is_some_and(|n| n.parse::<usize>().is_ok())
    });
    let mut out = Projection::new(d, strings(&["sample_id"]))?;
    out.add(d, name, &axis, "", scans.enumerate(), |(i, (j, col))| {
        require(
            *col == format!("Absorbance_{i}"),
            "Unexpected absorbance sequence",
        )?;
        let values = bands
            .iter()
            .map(|r| match r[j].as_str() {
                "NAN" | "NaN" => String::new(),
                _ => r[j].clone(),
            })
            .collect::<Row>();
        require(
            values.iter().any(|x| !x.is_empty()),
            "Empty ice acquisition",
        )?;
        Ok((format!("{name}_{col}"), values, strings(&[name, name])))
    })?;
    out.finish()
}

fn oxygen(d: &Value, f: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let name = f
        .name
        .strip_suffix("_IR.txt")
        .ok_or_else(|| invalid("Invalid oxygen experiment"))?;
    let text = std::str::from_utf8(&f.bytes).map_err(invalid)?;
    let (header, body) = text
        .split_once('\n')
        .ok_or_else(|| invalid("Missing time series"))?;
    let mut labels = header.trim().split('\t');
    require(
        labels.next() == Some("# Wavenumber"),
        "Unexpected oxygen time header",
    )?;
    let times = labels.collect::<Vec<_>>();
    let body = body
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let rows = read_delimited_records(body.as_bytes(), '\t', false, None).map_err(invalid)?;
    require(
        rows.iter().all(|r| r.len() == times.len() + 1),
        "Oxygen signal width mismatch",
    )?;
    let axis = rows.iter().map(|r| r[0].clone()).collect::<Row>();
    let mut out = Projection::new(d, strings(&["sample_id"]))?;
    out.add(
        d,
        name,
        &axis,
        "",
        times.into_iter().enumerate(),
        |(j, t)| {
            let minutes = t.parse::<i64>().map_err(invalid)?;
            Ok((
                format!("{name}_t{t}"),
                rows.iter().map(|r| r[j + 1].clone()).collect(),
                vec![name.into(), minutes.to_string()],
            ))
        },
    )?;
    out.finish()
}

fn fractions(d: &Value, f: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let name = match f.name.as_str() {
        "PVC_colour.csv" => "pvc",
        "hdpe_black.csv" => "hdpe",
        "clean_reference_library.csv" => "library",
        _ => return Err(invalid("Unexpected plastic library")),
    };
    let mut groups = BTreeMap::<[String; 4], Vec<(f64, String)>>::new();
    let records = read(&f.bytes, ',')?;
    let (header, data) = table(&records)?;
    let cols = fields(
        header,
        &[
            "plastic_type",
            "color",
            "fraction",
            "measurement_id",
            "wavelength",
            "reflectance",
        ],
    )?;
    for r in data {
        let key = [0, 1, 2, 3].map(|i| r[cols[i]].to_string());
        require(
            key.iter().all(|k| !k.is_empty()) && !r[cols[5]].is_empty(),
            "Incomplete particle scan",
        )?;
        groups
            .entry(key)
            .or_default()
            .push((number(&r[cols[4]])?, r[cols[5]].to_owned()));
    }
    let mut rows = Vec::new();
    let mut axis = Vec::<f64>::new();
    for ([kind, color, fraction, measurement], mut scan) in groups {
        scan.sort_by(|a, b| a.0.total_cmp(&b.0));
        if axis.is_empty() {
            axis = scan.iter().map(|v| v.0).collect();
        }
        require(
            scan.iter().map(|v| v.0).eq(axis.iter().copied()),
            "Incomplete particle grid",
        )?;
        let sample = format!("{kind}_{color}_{fraction}");
        rows.push((
            format!("{name}_{sample}_{measurement}"),
            scan.into_iter().map(|p| p.1).collect(),
            vec![sample, measurement, kind, color, fraction],
        ));
    }
    let grid = axis.iter().map(ToString::to_string).collect::<Row>();
    let mut out = Projection::new(d, strings(&["sample_id", "measurement_id"]))?;
    out.add(d, name, &grid, "", rows, Ok)?;
    out.finish()
}

fn weathered(d: &Value, files: &[BrowserFile]) -> Result<Vec<BrowserFile>> {
    let labels = sheet(file(files, "content.xlsx")?, None, None)?;
    let pat = regex::Regex::new(r"^(?:wea|sta)-\d+$").map_err(invalid)?;
    let mut lookup = HashMap::new();
    for r in &labels {
        if r.len() == 6 && pat.is_match(&r[0]) {
            require(
                lookup.insert(r[0].as_str(), r).is_none(),
                "Duplicate particle label",
            )?;
        }
    }
    let mut out = Projection::new(
        d,
        strings(&["sample_id", "reference_set", "identification"]),
    )?;
    let mut groups = BTreeMap::new();
    for item in crate::browser::metadata()["original_manifests"]["weathered_particles"]["files"]
        .as_array()
        .unwrap()
    {
        let filename = item["name"].as_str().unwrap();
        if !filename.ends_with(".txt") {
            continue;
        }
        let f = file(files, filename)?;
        let id = stem(filename)?;
        let r = lookup
            .remove(id)
            .ok_or_else(|| invalid("Unmatched particle"))?;
        let mut data = read_delimited_records(&f.bytes, '\t', false, None).map_err(invalid)?;
        data.retain(|row| row.iter().any(|v| !v.trim().is_empty()));
        require(
            !data.is_empty() && data.iter().all(|r| r.len() == 2),
            "Unexpected particle trace",
        )?;
        let axis = data
            .iter()
            .map(|r| number(&r[0]))
            .collect::<Result<Vec<_>>>()?;
        let group = format!("raman_{}_{:.0}", axis.len(), axis[0] * 100.);
        let (grid, scans) = groups
            .entry(group)
            .or_insert_with(|| (axis.clone(), Vec::new()));
        require(
            axis.iter().zip(grid).all(|(a, b)| (a - *b).abs() <= 2e-10),
            "Unexpected particle wavenumber",
        )?;
        let polymer = if r[1] == "/" { "" } else { r[1].as_str() };
        scans.push((
            id.into(),
            data.into_iter().map(|r| r[1].clone()).collect(),
            strings(&[
                id,
                &r[3].to_lowercase(),
                &r[5],
                id.split('-').next().unwrap(),
                polymer,
            ]),
        ));
    }
    require(lookup.is_empty(), "Missing particle traces")?;
    for (name, (axis, rows)) in groups {
        out.add(
            d,
            &name,
            &axis.iter().map(ToString::to_string).collect::<Row>(),
            "",
            rows,
            Ok,
        )?;
    }
    out.finish()
}

fn droplets(d: &Value, f: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let mut z = archive(&f.bytes)?;
    let maps = members(&mut z, |s| s.ends_with(".wdf"))?;
    let digits = regex::Regex::new(r"\d+").map_err(invalid)?;
    let mut out = Projection::new(
        d,
        strings(&["sample_id", "replicate", "map_name", "x_um", "y_um"]),
    )?;
    require(maps.len() == 20, "Incomplete droplet maps")?;
    for (filename, index) in maps {
        let base = stem(&filename)?;
        let keys = digits
            .find_iter(base)
            .map(|s| s.as_str())
            .collect::<Vec<_>>();
        let [code, rep] = keys.as_slice() else {
            return Err(invalid("Expected a mixture and replicate"));
        };
        let mode = if base.starts_with("map_") {
            "wide"
        } else {
            "short"
        };
        let name = format!("{mode}_{code}_{rep}");
        let sample = format!("mix_{code}");
        let records =
            nirs4all_formats::open_bytes(&filename, &member(&mut z, index)?).map_err(invalid)?;
        let grid = &records
            .first()
            .and_then(|r| r.signals.get("raw_counts"))
            .ok_or_else(|| invalid("No Raman counts"))?
            .axis
            .values;
        let axis = grid.iter().map(ToString::to_string).collect::<Row>();
        out.add(
            d,
            &name,
            &axis,
            "",
            records.iter().enumerate(),
            |(j, record)| {
                let counts = record
                    .signals
                    .get("raw_counts")
                    .ok_or_else(|| invalid("Missing Raman counts"))?;
                require(
                    counts.axis.unit == "cm-1" && counts.axis.values == *grid,
                    "Inconsistent droplet map grid",
                )?;
                let coord = |key: &str| {
                    record
                        .metadata
                        .get(key)
                        .and_then(Value::as_f64)
                        .map(|v| v.to_string())
                        .ok_or_else(|| invalid("Missing Raman coordinates"))
                };
                Ok((
                    format!("{name}_{j}"),
                    counts
                        .values
                        .iter()
                        .map(|v| {
                            if v.is_nan() {
                                String::new()
                            } else {
                                v.to_string()
                            }
                        })
                        .collect(),
                    strings(&[
                        &sample,
                        rep,
                        &name,
                        &coord("spatial_x")?,
                        &coord("spatial_y")?,
                        &sample,
                    ]),
                ))
            },
        )?;
    }
    out.finish()
}

pub(crate) fn project_sugar_zip<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    d: &Value,
) -> Result<Vec<BrowserFile>> {
    require(
        d["id"] == "sugar_scans" && d["tier"] == "public",
        "Unexpected scan descriptor",
    )?;
    let base =
        "Raw data/Experimental data from sugar mixtures/Raw data files/Sugar_Concentration_Test";
    let parts = members(zip, |n| {
        n.starts_with(base) && n.ends_with(".csv") && n.contains("_ALL_")
    })?;
    let mut out = Projection::new(
        d,
        strings(&[
            "sample_id",
            "samp",
            "row",
            "col",
            "plate",
            "round",
            "meas",
            "rep",
            "Total Volume [ul]",
        ]),
    )?;
    for (tag, tail) in [("standard", ""), ("fast", "_Fast")] {
        let mut get = |kind: &str| -> Result<Vec<Row>> {
            let n = format!("{base}{tail}_ALL_{kind}.csv");
            let key = parts
                .get(&n)
                .ok_or_else(|| invalid("Missing sugar aggregate file"))?;
            read(&member(zip, *key)?, ',')
        };
        let meta = get("metadata")?;
        let (head, labels) = table(&meta)?;
        require(
            head == &strings(&[
                "samp",
                "row",
                "col",
                "plate",
                "round",
                "meas",
                "rep",
                "filename",
                "Sucrose [ul]",
                "Fructose [ul]",
                "Maltose [ul]",
                "Glucose [ul]",
                "Water [ul]",
                "Total Volume [ul]",
            ]),
            "Unexpected sugar mixture annotations",
        )?;
        let mut by_name = labels.iter().map(|r| (&r[7], r)).collect::<HashMap<_, _>>();
        let t = get("spectra")?;
        let (h, data) = table(&t)?;
        require(
            h[0] == "Wavenumber [cm-1]"
                && by_name.len() == labels.len()
                && h.len() == labels.len() + 1,
            "Sugar scan inventory differs",
        )?;
        let axis = data.iter().map(|r| r[0].clone()).collect::<Row>();
        out.add(d, tag, &axis, "", h.iter().enumerate().skip(1), |(j, n)| {
            let r = by_name
                .remove(n)
                .ok_or_else(|| invalid("Unpaired sugar measurement"))?;
            let total = r[8..13].iter().map(|v| number(v)).sum::<Result<f64>>()?;
            require(total == number(&r[13])?, "Invalid sugar mixture volume")?;
            let mut fields = vec![format!("{}{}_{}", r[1], r[2], r[3])];
            fields.extend_from_slice(&r[..7]);
            fields.push(r[13].clone());
            fields.extend_from_slice(&r[8..13]);
            Ok((
                n.clone(),
                data.iter().map(|row| row[j].clone()).collect(),
                fields,
            ))
        })?;
    }
    out.finish()
}

pub(crate) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    require(
        d["id"] == id && d["tier"] == "public",
        "Unexpected scan descriptor",
    )?;
    if id == "weathered_particles" {
        return weathered(d, files);
    }
    let [f] = files else {
        return Err(invalid("Select the declared scan resource"));
    };
    match id {
        "irradiated_ices" => irradiation(d, f),
        "oxygen_ice_series" => oxygen(d, f),
        "plastic_fractions" => fractions(d, f),
        "droplet_maps" => droplets(d, f),
        "sugar_scans" => project_sugar_zip(&mut archive(&f.bytes)?, d),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    #[test]
    fn sugar_zip_file_and_byte_inputs_project_identical_measurements() {
        let variables = [
            "Sucrose [ul]",
            "Fructose [ul]",
            "Maltose [ul]",
            "Glucose [ul]",
            "Water [ul]",
        ]
        .map(|name| json!({"name":name,"role":"target"}));
        let descriptor = json!({
            "id":"sugar_scans", "tier":"public",
            "sources":[
                {"name":"standard","source_id":"X1","n_variables":2,"n_observations":1},
                {"name":"fast","source_id":"X2","n_variables":2,"n_observations":1},
            ],
            "variables": variables,
        });
        let storage = tempfile::tempdir().unwrap();
        let path = storage.path().join("sugar.zip");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let prefix = "Raw data/Experimental data from sugar mixtures/Raw data files/Sugar_Concentration_Test";
        for (suffix, scan) in [("", "standard_scan"), ("_Fast", "fast_scan")] {
            let options = zip::write::SimpleFileOptions::default();
            writer
                .start_file(format!("{prefix}{suffix}_ALL_metadata.csv"), options)
                .unwrap();
            writeln!(writer, "samp,row,col,plate,round,meas,rep,filename,Sucrose [ul],Fructose [ul],Maltose [ul],Glucose [ul],Water [ul],Total Volume [ul]").unwrap();
            writeln!(writer, "1,A,2,3,1,1,1,{scan},1,2,3,4,5,15").unwrap();
            writer
                .start_file(format!("{prefix}{suffix}_ALL_spectra.csv"), options)
                .unwrap();
            writeln!(writer, "Wavenumber [cm-1],{scan}\n101,0.2\n102,0.3").unwrap();
        }
        writer.finish().unwrap();

        let mut zip = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        let streamed = project_sugar_zip(&mut zip, &descriptor).unwrap();
        let buffered = project(
            "sugar_scans",
            &[BrowserFile {
                name: "sugar.zip".into(),
                bytes: std::fs::read(path).unwrap(),
            }],
            &descriptor,
        )
        .unwrap();
        assert_eq!(streamed.len(), 4);
        assert_eq!(streamed.len(), buffered.len());
        for (disk, memory) in streamed.iter().zip(buffered) {
            assert_eq!(disk.name, memory.name);
            assert_eq!(disk.bytes, memory.bytes);
        }
        assert_eq!(
            streamed[0].bytes.as_slice(),
            b"observation_id;101;102\nstandard_scan;0.2;0.3\n"
        );
        assert_eq!(
            streamed[1].bytes.as_slice(),
            b"observation_id;101;102\nfast_scan;0.2;0.3\n"
        );
    }
}

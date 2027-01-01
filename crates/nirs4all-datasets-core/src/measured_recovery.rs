// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Public original-source conversions with independently checked companion tables.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use nirs4all_formats::{decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

type Row = Vec<String>;
type Record = (String, Row, Row);

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "coffee_silverskin_atr" | "auravle_binary_raman" | "mango_dmc_f750"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "coffee_silverskin_atr" => coffee(files, descriptor),
        "auravle_binary_raman" => auravle(files, descriptor),
        "mango_dmc_f750" => mango(files, descriptor),
        _ => Err(invalid(format!("Missing original recipe for {id}"))),
    }
}

fn one_hot(row: &[String], positions: &[usize]) -> Result<usize> {
    let mut selected = None;
    for (index, &column) in positions.iter().enumerate() {
        match number(&row[column])? {
            0.0 => {}
            1.0 if selected.is_none() => selected = Some(index),
            _ => return Err(invalid("Invalid silverskin indicator")),
        }
    }
    selected.ok_or_else(|| invalid("Missing silverskin indicator"))
}

fn numbers(row: &[String]) -> Result<Vec<f64>> {
    row.iter().map(|value| number(value)).collect()
}

fn coffee(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let old = sheet(
        file(files, "SpectralDataSilverskin.xlsx")?,
        Some("data"),
        Some((421, 914)),
    )?;
    let new = sheet(
        file(files, "RawSpectralDataCoffeeSilverskin.xlsx")?,
        Some("Raw_data"),
        Some((421, 914)),
    )?;
    let (old_header, original) = table(&old)?;
    let (new_header, revised) = table(&new)?;
    let moisture = "Moisture content (%wet basis)";
    require(
        old_header[0] == "Treatment"
            && new_header[0] == "Treatment"
            && old_header[13] == moisture
            && new_header[13] == moisture
            && numbers(&old_header[14..])? == numbers(&new_header[14..])?,
        "Silverskin workbook heading or coordinate mismatch",
    )?;
    let process = ["Washed", "Semi-dry"];
    let cultivars = ["Caturra", "Colombia", "Castillo"];
    let old_temp = ["ED", "T(15ºC)", "T(25ºC)", "T(35ºC)"];
    let new_temp = ["ED", "T(20ºC)", "T(25ºC)", "T(32ºC)"];
    let durations = ["F(12h)", "F(24h)", "F(48h)"];
    let old_process = fields(old_header, &process)?;
    let new_process = fields(new_header, &process)?;
    let old_cultivar = fields(old_header, &cultivars)?;
    let new_cultivar = fields(new_header, &cultivars)?;
    let old_temperature = fields(old_header, &old_temp)?;
    let new_temperature = fields(new_header, &new_temp)?;
    let old_hours = fields(old_header, &durations)?;
    let new_hours = fields(new_header, &durations)?;
    let mut treatments = HashSet::new();
    let mut counts_variety = [0; 3];
    let mut counts_temp = [0; 4];
    let mut rows = Vec::new();
    for (index, (a, b)) in original.iter().zip(revised).enumerate() {
        let p = one_hot(a, &old_process)?;
        let c0 = one_hot(a, &old_cultivar)?;
        let c = one_hot(b, &new_cultivar)?;
        let t = one_hot(a, &old_temperature)?;
        let h = one_hot(a, &old_hours)?;
        let parts: Vec<_> = a[0].splitn(3, '-').collect();
        let condition = if t == 0 {
            "ED-24".into()
        } else {
            format!("{}-{}", old_temp[t], durations[h])
        };
        let expected = a[0]
            .replace("T(15ºC)", "T(20ºC)")
            .replace("T(35ºC)", "T(32ºC)")
            .replace("-ED-24", "-ED-F(24h)");
        require(
            parts.len() == 3
                && parts[0] == ["W", "SD"][p]
                && parts[1] == cultivars[c]
                && (cultivars[c0] != parts[1] || c0 == c)
                && parts[2] == condition
                && b[0] == expected
                && p == one_hot(b, &new_process)?
                && t == one_hot(b, &new_temperature)?
                && h == one_hot(b, &new_hours)?
                && (t != 0 || h == 1),
            "Silverskin treatment indicators disagree",
        )?;
        let value = number(&a[13])?;
        require(
            (0.0..=100.0).contains(&value)
                && value == number(&b[13])?
                && numbers(&a[14..])? == numbers(&b[14..])?,
            "Silverskin revised workbook differs in moisture or spectral values",
        )?;
        treatments.insert(&a[0]);
        counts_variety[c] += 1;
        counts_temp[t] += 1;
        let id = (index + 2).to_string();
        let mut metadata = a[..13].to_vec();
        metadata.push(id.clone());
        metadata.extend([
            a[13].clone(),
            process[p].to_owned(),
            cultivars[c].to_owned(),
            ["", "20", "25", "32"][t].to_owned(),
            ["12", "24", "48"][h].to_owned(),
        ]);
        rows.push((id, a[14..].to_vec(), metadata));
    }
    require(
        treatments.len() == 36 && counts_variety == [140; 3] && counts_temp == [60, 120, 120, 120],
        "Unexpected silverskin cohort counts",
    )?;
    let mut metadata = old_header[..13].to_vec();
    metadata.push("workbook_row".into());
    let mut out = Projection::new(descriptor, metadata)?;
    out.add(
        descriptor,
        "Coffee silverskin ATR-FTIR",
        &old_header[14..],
        "",
        rows,
        Ok,
    )?;
    out.finish()
}

type Archive<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;
type MemberIndex = BTreeMap<String, usize>;
type Reference = BTreeMap<String, String>;

fn stem(name: &str) -> Result<&str> {
    Path::new(name)
        .file_stem()
        .and_then(|part| part.to_str())
        .ok_or_else(|| invalid("Missing original spectrum name"))
}

fn vle_sheet(name: &str, bytes: &[u8]) -> Result<Vec<Row>> {
    let workbook =
        decode_xlsx_cells(bytes, name, XlsxDecodeLimits::unlimited()).map_err(invalid)?;
    let sheet = workbook
        .sheets
        .first()
        .ok_or_else(|| invalid("Missing VLE worksheet"))?;
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty VLE worksheet"))?;
    let mut grid = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Bool(value) => if *value { "True" } else { "False" }.into(),
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token)
            | XlsxCellValue::Date {
                rendered: Some(token),
                ..
            } => token.clone(),
            XlsxCellValue::Error(error) if error == "#N/A" => continue,
            _ => return Err(invalid("Unsupported VLE worksheet cell")),
        };
        let (row, column) = cell.position;
        grid[row as usize][column as usize] = value;
    }
    Ok(grid)
}

fn vle_references(
    zip: &mut Archive<'_>,
    members: &MemberIndex,
) -> Result<HashMap<String, Reference>> {
    let schema = regex::Regex::new(r"/evaluated/(liquid_calibration|vapor_calibration|vle_measurements)(?:_initial|_corrected)?\.(?:csv|xlsx)$")
        .map_err(invalid)?;
    let mut references = HashMap::<String, Reference>::new();
    for (name, &index) in members {
        let Some(matched) = schema.captures(name) else {
            continue;
        };
        let kind = &matched[1];
        let system = name
            .split('/')
            .nth(1)
            .ok_or_else(|| invalid("Missing VLE system"))?;
        let base = stem(name)?;
        let variant = if base.ends_with("_initial") {
            "initial"
        } else if base.ends_with("_corrected") {
            "corrected"
        } else {
            "single"
        };
        let bytes = member(zip, index)?;
        let grid = if name.ends_with(".xlsx") {
            vle_sheet(name, &bytes)?
        } else {
            read_delimited_records(&bytes, ',', true, None).map_err(invalid)?
        };
        let (header, rows) = table(&grid)?;
        let positions: HashMap<_, _> = header
            .iter()
            .enumerate()
            .map(|(i, v)| (v.as_str(), i))
            .collect();
        for row in rows {
            let get = |key: &str| {
                positions
                    .get(key)
                    .map(|i| row[*i].as_str())
                    .ok_or_else(|| invalid(format!("Missing VLE calibration field {key}")))
            };
            let paths = match kind {
                "liquid_calibration" => vec![get(if positions.contains_key("file name") {
                    "file name"
                } else {
                    "Spectrum file path"
                })?],
                "vapor_calibration" => vec![get("Spectrum file path")?],
                _ => vec![
                    get("Liquid spectrum file path")?,
                    get("Vapor spectrum file path")?,
                ],
            };
            for path in paths {
                require(
                    path.strip_prefix(system)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                        && members.contains_key(&format!("auRaVLE_consistency_data/{path}")),
                    "Unknown VLE reference spectrum",
                )?;
                let record = references.entry(path.to_owned()).or_default();
                match kind {
                    "liquid_calibration" => {
                        let value = if positions.contains_key("file name") {
                            let (first, second) = match system {
                                "acetone_ethanol" => ("x_acetone", "x_ethanol"),
                                "butylamine_2-pentanone" => ("x_butylamine", "x_pentanone"),
                                _ => return Err(invalid("Unknown VLE liquid calibration system")),
                            };
                            let a = number(get(first)?)?;
                            let b = number(get(second)?)?;
                            require((a + b - 1.0).abs() < 1e-10, "Invalid VLE mole fractions")?;
                            a
                        } else {
                            let expected = match system {
                                "acetone_methanol" => "['methanol', 'acetone']",
                                "diethylether_cyclopentane" => "['diethylether', 'cyclopentane']",
                                _ => return Err(invalid("Unknown VLE named component system")),
                            };
                            let fractions: [f64; 2] =
                                serde_json::from_str(get("Mole fractions [-]")?)
                                    .map_err(invalid)?;
                            require(
                                expected == get("Components")?
                                    && (fractions[0] + fractions[1] - 1.0).abs() < 1e-10,
                                "Invalid VLE components or mole fractions",
                            )?;
                            fractions[usize::from(system == "acetone_methanol")]
                        };
                        require((0.0..=1.0).contains(&value), "Invalid nominal VLE fraction")?;
                        if let Some(old) = record.insert("nominal_x1".into(), value.to_string()) {
                            require(number(&old)? == value, "Conflicting nominal VLE fraction")?;
                        }
                    }
                    "vapor_calibration" => {
                        record.insert("component".into(), get("Component")?.into());
                        record.insert(
                            "nitrogen_fraction".into(),
                            get("Nitrogen mole fraction [-]")?.into(),
                        );
                    }
                    _ => {
                        for field in ["x1", "y1", "valid"] {
                            record.insert(format!("{variant}_{field}"), get(field)?.into());
                        }
                        record.insert("equilibrium_time".into(), get("Time")?.into());
                    }
                }
                if positions.contains_key("Temperature [K]") {
                    record.insert("temperature_K".into(), get("Temperature [K]")?.into());
                    record.insert("pressure_Pa".into(), get("Pressure [Pa]")?.into());
                }
            }
        }
    }
    require(
        references.len() == 407
            && references
                .values()
                .filter(|row| row.contains_key("nominal_x1"))
                .count()
                == 31,
        "Unexpected VLE reference coverage",
    )?;
    Ok(references)
}

fn vle_spectrum(zip: &mut Archive<'_>, index: usize) -> Result<(Vec<f64>, Row)> {
    let bytes = member(zip, index)?;
    let grid = read_delimited_records(&bytes, ',', true, None).map_err(invalid)?;
    let (header, data) = table(&grid)?;
    require(
        header == &strings(&["Wavenumber", "Intensity"]) && data.len() == 2000,
        "Invalid VLE spectral table",
    )?;
    let mut axis = Vec::new();
    let mut spectrum = Vec::new();
    for row in data {
        axis.push(number(&row[0])?);
        number(&row[1])?;
        spectrum.push(row[1].clone());
    }
    Ok((axis, spectrum))
}

fn auravle(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "auRaVLE_consistency_data_collection.zip")?;
    let mut zip = archive(&file.bytes)?;
    let entries = members(&mut zip, |name| {
        name.ends_with(".csv") || name.ends_with(".xlsx")
    })?;
    let mut references = vle_references(&mut zip, &entries)?;
    let mut singles = BTreeMap::<(&str, &str), Vec<&str>>::new();
    let mut medians = BTreeMap::<(&str, &str), Vec<&str>>::new();
    let mut median_order = Vec::new();
    let mut originals = BTreeMap::new();
    for name in entries
        .keys()
        .filter(|name| name.contains("/spectra/") && name.ends_with(".csv"))
    {
        let label = stem(name)?;
        if name.contains("/original_") {
            require(
                originals.insert(label, name.as_str()).is_none(),
                "Repeated VLE original basename",
            )?;
            continue;
        }
        let run = name
            .split('/')
            .nth(2)
            .ok_or_else(|| invalid("Missing VLE run"))?;
        let stage = label
            .split_once("__")
            .ok_or_else(|| invalid("Missing VLE stage"))?
            .1;
        let stage = stage.strip_suffix("_median").unwrap_or(stage);
        let key = (run, stage);
        if name.contains("/spectra/csv/") {
            singles.entry(key).or_default().push(name.as_str());
        } else {
            // The archive is traversed by full member path, including the
            // system prefix. Preserve each group's first position in that order.
            medians
                .entry(key)
                .or_insert_with(|| {
                    median_order.push(key);
                    Vec::new()
                })
                .push(name.as_str());
        }
    }
    require(
        singles.keys().eq(medians.keys()) && originals.len() == 26,
        "Unexpected VLE spectral member inventory",
    )?;
    let metadata = [
        "reading",
        "system",
        "run",
        "stage_code",
        "phase",
        "series",
        "timestamp_code",
        "measurement",
        "corrected_x1",
        "corrected_y1",
        "corrected_valid",
        "equilibrium_time",
        "temperature_K",
        "pressure_Pa",
        "initial_x1",
        "initial_y1",
        "initial_valid",
        "single_x1",
        "single_y1",
        "single_valid",
        "component",
        "nitrogen_fraction",
    ];
    let mut axes = HashMap::<&str, Vec<f64>>::new();
    let mut groups = BTreeMap::<String, (&str, Vec<Record>)>::new();
    for (run, stage) in median_order {
        let batch = &medians[&(run, stage)];
        let scans = &singles[&(run, stage)];
        require(scans.len() == batch.len() * 3, "Missing VLE triplicate")?;
        let phase = if stage.contains("vapor") {
            "vapor"
        } else {
            "liquid"
        };
        let block = if stage.starts_with("dark_image") {
            "dark"
        } else {
            phase
        };
        for (median, triplet) in batch.iter().copied().zip(scans.chunks_exact(3)) {
            let system = median
                .split('/')
                .nth(1)
                .ok_or_else(|| invalid("Missing VLE spectrum system"))?;
            let measurement = stem(median)?;
            let original = originals.remove(measurement);
            let mut reads = Vec::new();
            for (position, name) in triplet
                .iter()
                .copied()
                .chain([original.unwrap_or(median)])
                .chain(original.map(|_| median))
                .enumerate()
            {
                let (axis, values) = vle_spectrum(&mut zip, entries[name])?;
                if let Some(native) = axes.get("single") {
                    require(
                        axis.iter().zip(native).all(|(a, b)| (a - b).abs() <= 2e-12),
                        "Changed VLE Raman grid",
                    )?;
                }
                let kind = match position {
                    0..=2 => {
                        reads.push(numbers(&values)?);
                        "single"
                    }
                    3 => {
                        let observed = numbers(&values)?;
                        require(
                            observed.iter().enumerate().all(|(i, &v)| {
                                let mut ordered = [reads[0][i], reads[1][i], reads[2][i]];
                                ordered.sort_by(f64::total_cmp);
                                v == ordered[1]
                            }),
                            "VLE median disagrees with source triplicates",
                        )?;
                        "median"
                    }
                    _ if axes.get("median") == Some(&axis) => "corrected original grid",
                    _ => "corrected",
                };
                require(
                    axes.entry(kind).or_insert_with(|| axis.clone()).as_slice() == axis.as_slice(),
                    "VLE grid variation within one view",
                )?;
                let label = stem(name)?;
                let id = format!("{kind}:{system}:{label}");
                let mut labels = vec![
                    id.clone(),
                    system.into(),
                    run.into(),
                    stage.into(),
                    phase.into(),
                    kind.into(),
                    label.chars().take(15).collect(),
                    measurement.into(),
                ];
                let reference = if name == median {
                    let relative = name
                        .split_once('/')
                        .ok_or_else(|| invalid("Invalid VLE archive path"))?
                        .1;
                    references.remove(relative).unwrap_or_default()
                } else {
                    Reference::new()
                };
                labels.extend(
                    metadata[8..]
                        .iter()
                        .map(|key| reference.get(*key).cloned().unwrap_or_default()),
                );
                labels.push(reference.get("nominal_x1").cloned().unwrap_or_default());
                groups
                    .entry(format!("auRaVLE {block} {kind}"))
                    .or_insert_with(|| (kind, Vec::new()))
                    .1
                    .push((id, values, labels));
            }
        }
    }
    require(
        references.is_empty()
            && originals.is_empty()
            && groups.values().map(|(_, rows)| rows.len()).sum::<usize>() == 2154,
        "Unexpected VLE observation coverage",
    )?;
    let mut out = Projection::new(descriptor, strings(&metadata))?;
    for (name, (kind, rows)) in groups {
        let grid: Vec<_> = axes[kind].iter().map(f64::to_string).collect();
        out.add(descriptor, &name, &grid, "", rows, Ok)?;
    }
    out.finish()
}

fn mango_values(signal: &[String]) -> Result<Vec<f64>> {
    signal
        .iter()
        .map(|value| {
            if value.is_empty() {
                Ok(f64::NAN)
            } else {
                number(value)
            }
        })
        .collect()
}

fn rounded_profile(values: &[f64]) -> String {
    let bytes: Vec<_> = values
        .iter()
        .flat_map(|value| {
            let rounded = (value * 1e12).round_ties_even() / 1e12 + 0.0;
            rounded.to_le_bytes()
        })
        .collect();
    sha256_hex_bytes(&bytes)
}

struct MangoLegacy {
    fields: Row,
    signal: Row,
    values: Vec<f64>,
    matching: Option<Row>,
}

fn mango(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let v3 = file(files, "MangoDMC_NIR_Data_v3.csv")?;
    let v4 = file(files, "MangoDMC_NIR_Data_v4.csv")?;
    // Stream the original hundred-megabyte workbook export while keeping only
    // the v3 lookups and the spectra needed for the resulting projection.
    let mut old = csv::Reader::from_reader(v3.bytes.as_slice());
    let mut new = csv::Reader::from_reader(v4.bytes.as_slice());
    let old_header: Row = old
        .headers()
        .map_err(invalid)?
        .iter()
        .map(str::to_owned)
        .collect();
    let new_header: Row = new
        .headers()
        .map_err(invalid)?
        .iter()
        .map(str::to_owned)
        .collect();
    let old_names = [
        "Set", "Season", "Region", "Date", "Type", "Cultivar", "Pop", "Temp", "DM",
    ];
    let v4_names = [
        "reference_no",
        "instrument",
        "spectra_no",
        "partition_1",
        "outlier_flag_1",
        "subsequent_flag_1",
        "train_partition_1",
        "sample_order_1",
        "partition_ext",
        "origin",
        "population",
        "date",
        "season",
        "region",
        "cultivar",
        "physio_stage",
        "temp",
    ];
    require(
        old_header.len() == 315
            && new_header.len() == 324
            && old_header[..9].iter().map(String::as_str).eq(old_names)
            && numbers(&old_header[9..])? == numbers(&new_header[18..])?,
        "Mango v3 and v4 headers or grids disagree",
    )?;
    let new_indices = fields(&new_header[..18], &v4_names)?;
    let dry_matter = fields(&new_header[..18], &["dry_matter"])?[0];
    let mut metadata: Row = old_names
        .iter()
        .map(|name| format!("legacy_{name}"))
        .collect();
    metadata.push("reading".into());
    metadata.extend(strings(&v4_names));
    let mut legacy = Vec::new();
    let mut find_old = HashMap::new();
    for row in old.records() {
        let row: Row = row.map_err(invalid)?.iter().map(str::to_owned).collect();
        let values = mango_values(&row[9..])?;
        require(
            find_old
                .insert(rounded_profile(&values), legacy.len())
                .is_none(),
            "Repeated mango v3 profile",
        )?;
        legacy.push(MangoLegacy {
            fields: row[..9].to_vec(),
            signal: row[9..].to_vec(),
            values,
            matching: None,
        });
    }
    require(legacy.len() == 12011, "Unexpected mango v3 row count")?;
    let mut seen_new = HashSet::new();
    let mut out = Projection::new(descriptor, metadata)?;
    out.add(
        descriptor,
        "MangoDMC_NIR_Data_v4",
        &new_header[18..],
        "",
        new.records(),
        |row| {
            let row = row.map_err(invalid)?;
            let signal: Row = row.iter().skip(18).map(str::to_owned).collect();
            let values = mango_values(&signal)?;
            let key = rounded_profile(&values);
            let id = format!("v4:{}", row[new_indices[2]].trim());
            let fields: Row = new_indices.iter().map(|&i| row[i].to_owned()).collect();
            let target = &row[dry_matter];
            require(seen_new.insert(key.clone()), "Repeated mango v4 profile")?;
            if let Some(&index) = find_old.get(&key) {
                let old = &mut legacy[index];
                require(
                    old.matching.is_none()
                        && old
                            .values
                            .iter()
                            .zip(values)
                            .all(|(a, b)| (a - b).abs() <= 2e-16)
                        && fields[1] == "15006"
                        && number(&old.fields[8])? == number(target)?,
                    "Mango v3 scan or laboratory reference differs from v4",
                )?;
                old.matching = Some(fields[..3].to_vec());
            }
            let mut labels = vec![String::new(); 9];
            labels.push(id.clone());
            labels.extend(fields);
            labels.push(target.to_owned());
            Ok((id, signal, labels))
        },
    )?;
    let v3 = legacy.into_iter().enumerate().map(|(index, row)| {
        let id = format!("v3:{}", index + 2);
        let mut labels = row.fields;
        let reference = labels[8].clone();
        labels.push(id.clone());
        labels.extend(
            row.matching
                .ok_or_else(|| invalid("Unmatched mango v3 profile"))?,
        );
        labels.extend(std::iter::repeat_n(String::new(), v4_names.len() - 3));
        labels.push(reference);
        Ok((id, row.signal, labels))
    });
    out.add(
        descriptor,
        "MangoDMC_NIR_Data_v3",
        &old_header[9..],
        "",
        v3,
        |row| row,
    )?;
    out.finish()
}

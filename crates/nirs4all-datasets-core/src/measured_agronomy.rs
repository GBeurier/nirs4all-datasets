// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native projections of declared wave 5 agronomy originals.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use nirs4all_formats::{
    decode_xlsx_cells, open_bytes, SignalType, XlsxCellValue, XlsxDecodeLimits,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

const APPLE: &str = "apple_bolzano";
const BADONG: &str = "badong_soils";
const MILK: &str = "milk_greenfeed";
const POTATO: &str = "potato_manitoba";
const PROBE: &str = "probefield";

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, APPLE | BADONG | MILK | POTATO | PROBE)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        APPLE => apple(files, descriptor),
        BADONG => badong(files, descriptor),
        MILK => milk(files, descriptor),
        POTATO => potato(files, descriptor),
        PROBE => probe(files, descriptor),
        _ => Err(Error::UnknownDataset(id.to_owned())),
    }
}

fn delimited(bytes: &[u8], delimiter: char, header: bool) -> Result<Rows> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn labels(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared reference variables"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing reference name"))
        })
        .collect()
}

fn missing(token: &str) -> bool {
    matches!(token.trim(), "" | "NA" | "N/A" | "NaN" | "nan" | "NULL")
}

fn nullable(token: &str) -> String {
    if missing(token) {
        String::new()
    } else {
        token.to_owned()
    }
}

fn integer(token: &str) -> Result<i64> {
    let n = number(token)?;
    require(
        n.fract() == 0.0 && n >= i64::MIN as f64 && n < -(i64::MIN as f64),
        "Expected an original integral code",
    )?;
    Ok(n as i64)
}

fn join_fields(
    keys: &[&str],
    annotations: &[String],
    obs_header: &[String],
    obs_rows: &[Row],
    ref_header: &[String],
    ref_rows: &[Row],
) -> Result<Vec<Row>> {
    let aligned = join_reference(
        keys,
        annotations,
        obs_header,
        obs_rows,
        ref_header,
        ref_rows,
        Cardinality::OneToOne,
    )?;
    Ok(annotations
        .iter()
        .map(|name| aligned.str_column(name))
        .collect())
}

fn row_at(columns: &[Row], index: usize) -> Row {
    columns.iter().map(|column| column[index].clone()).collect()
}

fn badong(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    // R's write.table adds a one-based row index without a column name.
    let indexed = |name| -> Result<Rows> {
        let mut rows = delimited(&file(files, name)?.bytes, ' ', true)?;
        rows.first_mut()
            .ok_or_else(|| invalid("Empty soil table"))?
            .insert(0, "source_row".into());
        require(
            rows.iter()
                .skip(1)
                .enumerate()
                .all(|(i, r)| r.first().is_some_and(|v| v.parse::<usize>() == Ok(i + 1))),
            "Invalid soil row index",
        )?;
        Ok(rows)
    };
    let x = indexed("MID_IR_spectra.txt")?;
    let y = indexed("soil_data.txt")?;
    let (xh, xr) = table(&x)?;
    let (yh, yr) = table(&y)?;
    let keys = ["ID_Lab", "ID_Field"];
    let left = fields(xh, &keys)?;
    let right = fields(yh, &keys)?;
    for (rows, indices) in [(xr, &left), (yr, &right)] {
        for &idx in indices {
            require(
                rows.iter().all(|row| !missing(&row[idx]))
                    && rows
                        .iter()
                        .map(|row| &row[idx])
                        .collect::<HashSet<_>>()
                        .len()
                        == rows.len(),
                "Duplicate or missing Badong soil identifier",
            )?;
        }
    }
    let names = labels(descriptor)?;
    let annotations = ["x", "y"]
        .into_iter()
        .chain(names.iter().copied())
        .map(str::to_owned)
        .collect::<Row>();
    let reference = join_fields(&keys, &annotations, xh, xr, yh, yr)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["ID_Lab", "ID_Field", "x", "y", "spectrum_row", "sample_id"]),
    )?;
    projection.add(
        descriptor,
        "mir",
        &xh[3..],
        "",
        xr.iter().enumerate(),
        |(idx, row)| {
            let id = &row[left[1]];
            let mut metadata = strings(&[
                &row[left[0]],
                id,
                &reference[0][idx],
                &reference[1][idx],
                &row[0],
                id,
            ]);
            metadata.extend(row_at(&reference[2..], idx));
            Ok((
                id.clone(),
                row[3..].iter().map(|cell| nullable(cell)).collect(),
                metadata,
            ))
        },
    )?;
    projection.finish()
}

fn potato(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "potato_vnir_swir_pnn_2024.zip")?;
    let mut zip = archive(&file.bytes)?;
    let prefix = "potato_vnir_swir_pnn_2024/";
    let table_members = members(&mut zip, |name| {
        matches!(
            name,
            "potato_vnir_swir_pnn_2024/metadata/plot_metadata.csv"
                | "potato_vnir_swir_pnn_2024/metadata/pnn_data_cleaned.csv"
        )
    })?;
    let load = |zip: &mut _, name| -> Result<Rows> {
        let index = table_members
            .get(&format!("{prefix}metadata/{name}.csv"))
            .ok_or_else(|| invalid("Missing original plot metadata table"))?;
        delimited(&member(zip, *index)?, ',', true)
    };
    let mut plots = load(&mut zip, "plot_metadata")?;
    // The reference outer join orders the unique plot identifiers lexicographically.
    let key = fields(table(&plots)?.0, &["plot_id"])?[0];
    plots[1..].sort_by(|a, b| a[key].cmp(&b[key]));
    let pnn = load(&mut zip, "pnn_data_cleaned")?;
    let (ph, pr) = table(&plots)?;
    let (yh, yr) = table(&pnn)?;
    let targets = labels(descriptor)?;
    let keys = ["plot_id", "plot_num"];
    let plot_id = fields(ph, &["plot_id"])?[0];
    require(
        pr.iter()
            .map(|row| &row[plot_id])
            .collect::<HashSet<_>>()
            .len()
            == pr.len(),
        "Duplicate original potato plot ID",
    )?;
    let annotations = yh
        .iter()
        .filter(|name| !keys.contains(&name.as_str()))
        .cloned()
        .collect::<Row>();
    let joined = join_fields(&keys, &annotations, ph, pr, yh, yr)?;
    let cols = fields(&annotations, &targets)?;
    let pnn_meta = (0..annotations.len())
        .filter(|index| !cols.contains(index))
        .collect::<Vec<_>>();
    let mut metadata = ph.clone();
    metadata.extend(pnn_meta.iter().map(|&index| annotations[index].clone()));
    metadata.extend(strings(&["sample_type", "sample_id"]));
    let mut projection = Projection::new(descriptor, metadata)?;
    for view in ["field_canopy", "lab_fresh_leaf", "lab_powder"] {
        let directory = format!("{prefix}plot_level_averaged_spectra/{view}/");
        let files = members(&mut zip, |name| {
            name.starts_with(&directory) && name.ends_with(".csv")
        })?;
        require(
            files.len() == pr.len(),
            "Unexpected per-view original potato files",
        )?;
        let mut common = Vec::new();
        let mut spectra = Vec::new();
        for row in pr {
            let name = format!("{directory}{}.csv", row[plot_id]);
            let index = files
                .get(&name)
                .ok_or_else(|| invalid(format!("Missing original potato plot {name:?}")))?;
            let table = delimited(&member(&mut zip, *index)?, ',', false)?;
            require(
                table.iter().enumerate().all(|(index, row)| {
                    row.len() >= 4 && integer(&row[1]).ok() == Some(index as i64 + 1)
                }),
                "Invalid original potato spectral row or coordinate index",
            )?;
            let axis = table
                .iter()
                .map(|row| number(&row[2]))
                .collect::<Result<Vec<_>>>()?;
            if common.is_empty() {
                common = axis;
            } else {
                require(common == axis, "Conflicting potato plot axes")?;
            }
            spectra.push(
                table
                    .into_iter()
                    .map(|mut row| row.remove(3))
                    .collect::<Row>(),
            );
        }
        let axis = common.iter().map(f64::to_string).collect::<Row>();
        projection.add(
            descriptor,
            view,
            &axis,
            "",
            spectra.into_iter().enumerate(),
            |(index, signal)| {
                let row = &pr[index];
                let key = &row[plot_id];
                let mut labels: Row = row.iter().map(|value| nullable(value)).collect();
                labels.extend(pnn_meta.iter().map(|&col| joined[col][index].clone()));
                labels.extend([view.into(), key.clone()]);
                labels.extend(cols.iter().map(|&col| joined[col][index].clone()));
                Ok((format!("{view}-{key}"), signal, labels))
            },
        )?;
    }
    projection.finish()
}

fn probe(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let stage_files = [
        (
            "epo",
            "D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_EPO_V1.csv",
        ),
        (
            "iss",
            "D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_ISS_V1.csv",
        ),
        (
            "dt",
            "D3.2_20240117_ProbeField_Preprosessed_Spectra_DT_raw_V1.csv",
        ),
    ];
    let targets = labels(descriptor)?;
    let mut projection = None;
    let mut reference = None;
    for (stage, filename) in stage_files {
        let data = delimited(&file(files, filename)?.bytes, ';', true)?;
        let (header, rows) = table(&data)?;
        require(header.len() > 21, "Missing ProbeField spectral block")?;
        let target_indices = fields(&header[..21], &targets)?;
        let positions = fields(
            &header[..21],
            &["ID", "Partner", "Instrument", "Pretreatment", "Scantype"],
        )?;
        let metadata_indices = (0..21)
            .filter(|index| !target_indices.contains(index))
            .collect::<Vec<_>>();
        let mut metadata: Row = metadata_indices
            .iter()
            .map(|&index| header[index].clone())
            .collect();
        metadata.extend(strings(&["source_row", "sample_id"]));
        if projection.is_none() {
            projection = Some(Projection::new(descriptor, metadata)?);
        }
        let projection = projection.as_mut().unwrap();
        let mut groups = BTreeMap::new();
        let mut references = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            let key = positions
                .iter()
                .map(|&position| nullable(&row[position]))
                .collect::<Row>();
            let values = target_indices
                .iter()
                .map(|&position| {
                    let value = nullable(&row[position]).replace(',', ".");
                    if value.is_empty() {
                        Ok(None)
                    } else {
                        number(&value).map(Some)
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            require(
                references.insert(key, values).is_none(),
                "Duplicate ProbeField original reference key",
            )?;
            let instrument = match row[positions[2]].as_str() {
                "Field Spec" => "field_spec",
                "Spectral Evolution PSR 3500" => "psr",
                "LabSpec" => "labspec",
                "Spectral evolution RS5400" => "rs5400_cnr",
                "ASD Fieldspec" => "asd",
                "ASD Fieldspec 3" => "asd3",
                "FieldSpec Pro FR" => "pro_fr",
                "Quality spec trek" => "trek",
                "Spectral Evolution RS5400" => "rs5400_um",
                _ => return Err(invalid("Unknown original ProbeField instrument")),
            };
            groups
                .entry(instrument)
                .or_insert_with(Vec::new)
                .push((index, row));
        }
        if let Some(first) = &reference {
            require(
                first == &references,
                "Conflicting ProbeField references across releases",
            )?;
        } else {
            reference = Some(references);
        }
        for (instrument, rows) in groups {
            let name = format!("{stage}_{instrument}");
            projection.add(descriptor, &name, &header[21..], "", rows, |(idx, row)| {
                let sample = &row[positions[0]];
                let partner = &row[positions[1]];
                let treatment = &row[positions[3]];
                require(
                    !missing(sample) && !missing(partner),
                    "Missing ProbeField observation identity",
                )?;
                let treatment = if missing(treatment) { "NA" } else { treatment };
                let metadata = metadata_indices.iter().map(|&index| {
                    let value = nullable(&row[index]);
                    if index >= 10 && header[index] != "TOC_method" {
                        value.replace(',', ".")
                    } else {
                        value
                    }
                });
                let mut labels = metadata
                    .chain([(idx + 2).to_string(), sample.clone()])
                    .collect::<Row>();
                labels.extend(
                    target_indices
                        .iter()
                        .map(|&index| nullable(&row[index]).replace(',', ".")),
                );
                let signal = row[21..]
                    .iter()
                    .map(|cell| nullable(cell).replace(',', "."))
                    .collect();
                Ok((
                    format!("{name}-{partner}-{sample}-{treatment}"),
                    signal,
                    labels,
                ))
            })?;
        }
    }
    projection
        .ok_or_else(|| invalid("Missing ProbeField originals"))?
        .finish()
}

fn workbook(file: &BrowserFile, name: Option<&str>) -> Result<Rows> {
    let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    let sheet = book
        .sheets
        .iter()
        .find(|sheet| name.is_none_or(|name| sheet.name == name))
        .ok_or_else(|| invalid("Missing original agronomy worksheet"))?;
    let size = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty agronomy worksheet"))?;
    let mut rows = vec![vec![String::new(); size.width as usize]; size.height as usize];
    for cell in &sheet.cells {
        let value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(token)
            | XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. } => token.clone(),
            XlsxCellValue::Date {
                rendered: Some(rendered),
                ..
            } => rendered.clone(),
            XlsxCellValue::Bool(flag) => flag.to_string(),
            XlsxCellValue::Error(error)
                if file.name.ends_with("tXc_Scholander2.xlsx")
                    && error == "#VALUE!"
                    && matches!(cell.position.1, 4 | 5) =>
            {
                continue
            }
            _ => return Err(invalid("Unsupported original agronomy worksheet cell")),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = value;
    }
    Ok(rows)
}

fn date(token: &str) -> Result<&str> {
    let iso = token
        .get(..10)
        .ok_or_else(|| invalid("Missing original calendar date"))?;
    let bytes = iso.as_bytes();
    require(
        bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(index, ch)| matches!(index, 4 | 7) || ch.is_ascii_digit()),
        "Invalid original calendar date",
    )?;
    Ok(iso)
}

fn day_index(token: &str) -> Result<i64> {
    let iso = date(token)?;
    let year = iso[..4].parse::<i64>().map_err(invalid)?;
    let month = iso[5..7].parse::<usize>().map_err(invalid)?;
    let day = iso[8..].parse::<i64>().map_err(invalid)?;
    let leap = |year: i64| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31,
        28 + i64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    require(
        year > 0 && (1..=12).contains(&month) && day > 0 && day <= lengths[month - 1],
        "Invalid calendar fields in original records",
    )?;
    let y = year - 1;
    Ok(365 * y + y / 4 - y / 100 + y / 400 + lengths[..month - 1].iter().sum::<i64>() + day)
}

fn minutes(token: &str) -> Result<f64> {
    let [hour, minute, second] = token
        .trim()
        .split(':')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| invalid("Invalid original SED observation clock"))?;
    let hour = number(hour)?;
    let minute = number(minute)?;
    let second = number(second)?;
    require(
        (0.0..24.0).contains(&hour)
            && (0.0..60.0).contains(&minute)
            && (0.0..60.0).contains(&second),
        "Invalid original SED observation time",
    )?;
    Ok(hour * 60.0 + minute + second / 60.0)
}

fn apple(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let field_book = file(files, "Data_log_spectral_measurements_tXc_July_2023.xlsx")?;
    let data = workbook(field_book, Some("Final"))?;
    let (header, rows) = table(&data)?;
    let names = [
        "Date",
        "Index.scan",
        "TreeID",
        "LeafID",
        "Error",
        "Treatment",
        "Chamber",
        "Temp",
        "Time",
    ];
    let pos = fields(header, &names)?;
    let [day, index, tree, leaf, error, treatment, chamber, temp, time] =
        [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|idx| pos[idx]);
    let mut valid = HashMap::new();
    for row in rows {
        if row[index].parse::<f64>().is_err()
            || missing(&row[tree])
            || missing(&row[leaf])
            || !matches!(row[error].trim(), "false" | "FALSE" | "0")
        {
            continue;
        }
        let scan = integer(&row[index])?;
        let date = date(&row[day])?.to_owned();
        require(
            valid.insert((date, scan), row).is_none(),
            "Duplicate original apple date and scan key",
        )?;
    }
    let source = file(files, "apple.zip")?;
    let mut zip = archive(&source.bytes)?;
    let references = members(&mut zip, |name| {
        name.ends_with("/Physiological Data/tXc_Scholander2.xlsx")
    })?;
    require(
        references.len() == 1,
        "Missing unique original apple pressure workbook",
    )?;
    let (name, index) = references.into_iter().next().unwrap();
    let pressure = workbook(
        &BrowserFile {
            name,
            bytes: member(&mut zip, index)?,
        },
        None,
    )?;
    let (header, rows) = table(&pressure)?;
    let pos = fields(
        header,
        &[
            "date",
            "tree",
            "trt",
            "chamber",
            "timing",
            "pressure",
            "sampling",
            "hour",
            "minute",
            "hour_shifted",
            "minute_shifted",
        ],
    )?;
    let [pd, pt, pr, pc, pi, pv, sampling, hour, minute, hour_shifted, minute_shifted] =
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(|idx| pos[idx]);
    let mut pressure_lookup = HashMap::new();
    for row in rows.iter().filter(|row| row[pi] == "midday") {
        let key = (
            date(&row[pd])?.to_owned(),
            integer(&row[pt])?,
            row[pr].clone(),
            row[pc].clone(),
        );
        require(
            pressure_lookup.insert(key, row).is_none(),
            "Ambiguous original apple pressure key",
        )?;
    }
    let scans = members(&mut zip, |name| name.ends_with(".sed"))?;
    let metadata = [
        "Date",
        "scan",
        "sed_time",
        "file",
        "foreoptic",
        "instrument",
        "integration",
        "averages",
        "Time",
        "Chamber",
        "TreeID",
        "Treatment",
        "LeafID",
        "Error",
        "sampling",
        "hour",
        "minute",
        "hour_shifted",
        "minute_shifted",
        "timing",
        "offset_minutes",
        "sample_id",
        "signal_unit",
    ];
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    let target_names = labels(descriptor)?;
    let mut spectra = Vec::new();
    let mut common = Vec::new();
    for (path, member_index) in scans {
        let filename = Path::new(&path)
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or_else(|| invalid("Missing original SED filename"))?;
        let scan = stem(&path)?
            .rsplit('_')
            .next()
            .unwrap()
            .parse::<i64>()
            .map_err(invalid)?;
        let bytes = member(&mut zip, member_index)?;
        let mut records = open_bytes(filename, &bytes).map_err(invalid)?;
        require(records.len() == 1, "Expected one original SED record")?;
        let record = records.pop().unwrap();
        let iso = record
            .metadata
            .get("acquisition_end_date")
            .or_else(|| record.metadata.get("acquisition_start_date"))
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("Missing Formats SED acquisition date"))?;
        let Some(row) = valid.get(&(iso.to_owned(), scan)) else {
            continue;
        };
        require(
            record.signals.len() == 1,
            "Expected one original apple spectral signal",
        )?;
        let signal = record.signals.values().next().unwrap();
        require(
            signal.unit.as_deref() == Some("%")
                && signal.axis.unit == "nm"
                && signal.signal_type == SignalType::Reflectance,
            "Unexpected native apple SED units or signal",
        )?;
        if common.is_empty() {
            common = signal.axis.values.clone();
        } else {
            require(
                common == signal.axis.values,
                "Conflicting original apple SED wavelength grids",
            )?;
        }
        let vendor = record
            .metadata
            .get("vendor")
            .ok_or_else(|| invalid("Missing original SED vendor metadata"))?;
        let vendor = |key: &str| vendor[key].as_str().unwrap_or_default();
        let sed_time = vendor("time").rsplit(',').next().unwrap().trim();
        let tree_id = integer(&row[tree])?;
        let reference = pressure_lookup.get(&(
            iso.to_owned(),
            tree_id,
            row[treatment].clone(),
            row[chamber].clone(),
        ));
        let pressure_cell = |k: usize| reference.map_or("", |row| row[k].as_str());
        let offset =
            if pressure_cell(hour).trim().is_empty() || pressure_cell(minute).trim().is_empty() {
                String::new()
            } else {
                (minutes(sed_time)?
                    - number(pressure_cell(hour))? * 60.0
                    - number(pressure_cell(minute))?)
                .to_string()
            };
        let mut metadata = strings(&[
            iso,
            &scan.to_string(),
            sed_time,
            filename,
            vendor("foreoptic"),
            vendor("instrument"),
            vendor("integration"),
            vendor("averages"),
            row[time].rsplit(' ').next().unwrap_or_default(),
            &row[chamber],
            &tree_id.to_string(),
            &row[treatment],
            &row[leaf],
            &row[error],
            pressure_cell(sampling),
            pressure_cell(hour),
            pressure_cell(minute),
            pressure_cell(hour_shifted),
            pressure_cell(minute_shifted),
            reference.map_or("", |row| row[pi].as_str()),
            &offset,
            &tree_id.to_string(),
            "%",
        ]);
        for target in &target_names {
            let value = match *target {
                "Temp" => &row[temp],
                "pressure" => reference.map_or("", |row| row[pv].as_str()),
                _ => return Err(invalid("Unrecognized apple target")),
            };
            metadata.push(nullable(value));
        }
        let values = signal
            .values
            .iter()
            .map(|value| {
                if value.is_nan() {
                    String::new()
                } else {
                    value.to_string()
                }
            })
            .collect::<Row>();
        spectra.push((format!("{iso}-{scan}"), values, metadata));
    }
    let axis = common.iter().map(f64::to_string).collect::<Row>();
    projection.add(descriptor, "leaf", &axis, "", spectra, Ok)?;
    projection.finish()
}

struct Visit {
    date: i64,
    methane: Option<f64>,
    experiment: String,
    parity: String,
    calving: String,
}

fn milk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let methane = workbook(file(files, "CH4_share.xlsx")?, None)?;
    let (mh, visits) = table(&methane)?;
    require(mh.len() == 9, "Unexpected original methane visit schema")?;
    let mut animals: HashMap<&str, Vec<Visit>> = HashMap::new();
    for row in visits {
        let day = day_index(&row[7])?;
        let methane = if missing(&row[8]) {
            None
        } else {
            Some(number(&row[8])?)
        };
        let calving = if missing(&row[5]) {
            String::new()
        } else {
            date(&row[5])?.to_owned()
        };
        require(!missing(&row[1]), "Missing original GreenFeed animal ID")?;
        animals.entry(&row[1]).or_default().push(Visit {
            date: day,
            methane,
            experiment: nullable(&row[0]),
            parity: nullable(&row[6]),
            calving,
        });
    }
    let data = workbook(file(files, "spectra_share.xlsx")?, None)?;
    let (header, rows) = table(&data)?;
    require(header.len() > 2, "Missing original milk spectra")?;
    let coordinates = header[2..]
        .iter()
        .map(|label| {
            let label = label.strip_prefix("...").unwrap_or(label);
            integer(label).map(|value| value.to_string())
        })
        .collect::<Result<Row>>()?;
    let names = [
        "animal",
        "date",
        "n_visits",
        "n_ch4",
        "n_experiments",
        "experiment",
        "parity",
        "calving",
        "days_since_calving",
        "sample_id",
    ];
    let mut projection = Projection::new(descriptor, strings(&names))?;
    projection.add(descriptor, "mir", &coordinates, "", rows, |row| {
        let animal = row[0].as_str();
        let date = date(&row[1])?;
        let day = day_index(date)?;
        let visits = animals
            .get(animal)
            .ok_or_else(|| invalid("Missing original GreenFeed animal ID"))?;
        let window = visits
            .iter()
            .filter(|visit| (visit.date - day).abs() <= 5)
            .collect::<Vec<_>>();
        let concentrations = window
            .iter()
            .filter_map(|visit| visit.methane)
            .collect::<Vec<_>>();
        let experiments = window
            .iter()
            .filter(|visit| !visit.experiment.is_empty())
            .map(|visit| &visit.experiment)
            .collect::<HashSet<_>>();
        let lactations = window
            .iter()
            .map(|visit| {
                (
                    visit.experiment.as_str(),
                    visit.parity.as_str(),
                    visit.calving.as_str(),
                )
            })
            .collect::<HashSet<_>>();
        let mut labels = vec![
            animal.into(),
            date.into(),
            window.len().to_string(),
            concentrations.len().to_string(),
            experiments.len().to_string(),
        ];
        let mut target = String::new();
        if let (1, Some(&(experiment, parity, calving))) =
            (lactations.len(), lactations.iter().next())
        {
            if [experiment, parity, calving]
                .iter()
                .all(|field| !field.is_empty())
            {
                labels.extend(strings(&[
                    experiment,
                    parity,
                    calving,
                    &(day - day_index(calving)?).to_string(),
                ]));
                if concentrations.len() >= 10 {
                    // This is the author's visit-window reference, not a spectral prediction.
                    target = (concentrations.iter().sum::<f64>() / concentrations.len() as f64)
                        .to_string();
                }
            }
        }
        labels.resize(9, String::new());
        labels.extend([animal.into(), target]);
        Ok((
            format!("{animal}-{date}"),
            row[2..].iter().map(|cell| nullable(cell)).collect(),
            labels,
        ))
    })?;
    projection.finish()
}

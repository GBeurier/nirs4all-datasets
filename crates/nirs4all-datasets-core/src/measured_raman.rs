// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Project measured Raman and infrared datasets on their published native grids.

use std::collections::{HashMap, HashSet};

use nirs4all_formats::{
    decode_xlsx_cells, DecodedSheet, DecodedWorkbook, XlsxCellOrigin, XlsxCellValue,
    XlsxDecodeLimits, XLSX_CELLS_OPERATION, XLSX_CELLS_VERSION,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{fields, invalid, number, require, sheet, strings, table, Projection};
use crate::Result;

type Row = Vec<String>;
type SpectralRow = (String, Row, Row);

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "dyespy_sers"
            | "hair_brand_sers"
            | "helicity_raman"
            | "ice_ir_series"
            | "lightning_raman"
            | "martian_kaolinite"
            | "metformin_variogram"
            | "microfibres_bath"
            | "pani_bath"
            | "peg_raman"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one declared original resource"));
    };
    match id {
        "dyespy_sers" => sers(file, descriptor, true),
        "hair_brand_sers" => sers(file, descriptor, false),
        "helicity_raman" => helicity(file, descriptor),
        "ice_ir_series" => ice(file, descriptor),
        "lightning_raman" => lightning(file, descriptor),
        "martian_kaolinite" => martian(file, descriptor),
        "metformin_variogram" => metformin(file, descriptor),
        "microfibres_bath" => bath(file, descriptor, false),
        "pani_bath" => bath(file, descriptor, true),
        "peg_raman" => peg(file, descriptor),
        _ => Err(invalid(format!("Missing measured recipe for {id}"))),
    }
}

fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}

fn decode(file: &BrowserFile) -> Result<DecodedWorkbook> {
    let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    require(
        book.operation == XLSX_CELLS_OPERATION && book.version == XLSX_CELLS_VERSION,
        "Unsupported typed workbook profile",
    )?;
    Ok(book)
}

fn grid(sheet: DecodedSheet, literal_rows_from: Option<u32>) -> Result<Vec<Row>> {
    let Some(extent) = sheet.used_extent else {
        return Ok(Vec::new());
    };
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in sheet.cells {
        if literal_rows_from.is_some_and(|start| cell.position.0 >= start)
            && cell.origin == XlsxCellOrigin::FormulaCache
        {
            return Err(invalid(
                "Unexpected formula in an originally literal worksheet",
            ));
        }
        let token = match cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token) => token,
            _ => return Err(invalid(format!("Unsupported data cell in {}", sheet.name))),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = token;
    }
    Ok(rows)
}

fn export(
    projection: &mut Projection,
    descriptor: &Value,
    name: &str,
    axis: &[String],
    rows: Vec<SpectralRow>,
) -> Result<()> {
    projection.add(descriptor, name, axis, "", rows, Ok)
}

fn sers(file: &BrowserFile, descriptor: &Value, dye: bool) -> Result<Vec<BrowserFile>> {
    let target_order: &[&str] = if dye {
        &["ID", "Mix"]
    } else {
        &["Brand", "Type", "Color"]
    };
    let mut projection = Projection::positional(
        descriptor,
        if dye {
            strings(&["Label", "material", "formulation", "curve_group"])
        } else {
            strings(&["Label", "curve_group"])
        },
        target_order,
    )?;
    let data = read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)?;
    let (header, data) = table(&data)?;
    let prefix = if dye { 3 } else { 4 };
    require(
        header.len() == 1340 + prefix,
        "Unexpected SERS column count",
    )?;
    let label = fields(header, &["Label"])?[0];
    let rows = if dye {
        let [id, mix]: [usize; 2] = fields(header, &["ID", "Mix"])?
            .try_into()
            .map_err(invalid_columns)?;
        let controls = |code: &str| {
            let mut rows = data
                .iter()
                .filter(|row| row[id] == code)
                .collect::<Vec<_>>();
            rows.sort_by(|a, b| a[label].cmp(&b[label]));
            rows
        };
        let nanorods = controls("NRs");
        let aliases = controls("AuNRs");
        require(
            data.len() == 2617
                && data
                    .iter()
                    .filter(|row| row[id].starts_with("synD"))
                    .count()
                    == 17
                && nanorods.len() == 5
                && aliases.len() == 5,
            "Unexpected SERS formulation or control count",
        )?;
        for (reference, alias) in nanorods.into_iter().zip(aliases) {
            require(
                reference[label] == alias[label]
                    && reference[prefix..]
                        .iter()
                        .zip(&alias[prefix..])
                        .all(|(a, b)| number(a).ok() == number(b).ok()),
                "SERS control alias differs from the original curve",
            )?;
        }
        let re = Regex::new(r"^[ash](D\d+)$").map_err(invalid)?;
        let mut formulations = HashSet::new();
        let mut rows = Vec::new();
        for row in data
            .iter()
            .filter(|row| !row[id].starts_with("synD") && row[id] != "AuNRs")
        {
            let name = &row[id];
            let material = if name.starts_with("aD") {
                "prepared"
            } else if name.starts_with("sD") {
                "solution"
            } else if name.starts_with("hD") {
                "on_hair"
            } else if name.len() <= 2 && name.bytes().all(|b| b.is_ascii_uppercase()) {
                "short_code"
            } else if name.len() == 3 && name.bytes().all(|b| b.is_ascii_uppercase()) {
                "combined_code"
            } else if matches!(name.as_str(), "NRs" | "Hair Control") {
                "control"
            } else {
                "time_series"
            };
            let formulation = re
                .captures(name)
                .and_then(|c| c.get(1))
                .map_or("", |m| m.as_str());
            if !formulation.is_empty() {
                formulations.insert(formulation);
            }
            let group = curve_hash(&row[prefix..])?;
            rows.push((
                format!("dye:{name}:{}", row[label]),
                row[prefix..].to_vec(),
                vec![
                    row[label].clone(),
                    material.into(),
                    formulation.into(),
                    group,
                    name.clone(),
                    row[mix].clone(),
                ],
            ));
        }
        require(
            formulations.len() == 60,
            "Unexpected number of commercial dye formulations",
        )?;
        rows
    } else {
        let [brand, kind, color]: [usize; 3] = fields(header, &["Brand", "Type", "Color"])?
            .try_into()
            .map_err(invalid_columns)?;
        require(
            data.len() == 1713
                && data
                    .iter()
                    .map(|row| &row[brand])
                    .collect::<HashSet<_>>()
                    .len()
                    == 4
                && data
                    .iter()
                    .map(|row| row[kind].as_str())
                    .collect::<HashSet<_>>()
                    == HashSet::from(["Perm", "Demi", "Semi"]),
            "Unexpected SERS hair classes",
        )?;
        data.iter()
            .map(|row| {
                Ok((
                    format!("brand:{}", row[label]),
                    row[prefix..].to_vec(),
                    vec![
                        row[label].clone(),
                        curve_hash(&row[prefix..])?,
                        row[brand].clone(),
                        row[kind].clone(),
                        row[color].clone(),
                    ],
                ))
            })
            .collect::<Result<_>>()?
    };
    export(&mut projection, descriptor, "sers", &header[prefix..], rows)?;
    projection.finish()
}

fn invalid_columns(_: Vec<usize>) -> crate::Error {
    invalid("Unexpected number of original class columns")
}

fn curve_hash(row: &[String]) -> Result<String> {
    let mut bytes = Vec::with_capacity(row.len() * 8);
    for token in row {
        bytes.extend(number(token)?.to_le_bytes());
    }
    Ok(sha256_hex_bytes(&bytes))
}

fn helicity(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    for (name, source) in [("Fig2c", "fig2c"), ("Fig2e", "fig2e")] {
        let table = sheet(file, Some(name), Some((1004, 3)))?;
        let data = &table[3..];
        let rows = (1..3)
            .map(|col| {
                let label = &table[2][col];
                (
                    format!("{name}|{label}"),
                    column(data, col),
                    vec![name.into(), label.clone()],
                )
            })
            .collect();
        export(&mut projection, descriptor, source, &column(data, 0), rows)?;
    }
    projection.finish()
}

struct SpectralGrid {
    axis: Row,
    bits: Vec<u64>,
    rows: Vec<SpectralRow>,
}

fn axis_bits(axis: &[String]) -> Result<Vec<u64>> {
    axis.iter()
        .map(|token| number(token).map(f64::to_bits))
        .collect()
}

fn ice(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::positional(
        descriptor,
        strings(&["sample_id", "condition_label"]),
        &["temperature_k", "exposure_min"],
    )?;
    let mut zip = archive(&file.bytes)?;
    let selection = members(&mut zip, |name| {
        name.to_ascii_lowercase().ends_with(".csv") && !name.contains("__MACOSX")
    })?;
    require(selection.len() == 23, "Unexpected ice archive series count")?;
    let mut groups = Vec::<SpectralGrid>::new();
    let temp = Regex::new(r"^(\d+)\s*K$").map_err(invalid)?;
    let exposure = Regex::new(r"^(\d+(?:\.\d+)?)\s*min$").map_err(invalid)?;
    let mut empty = 0;
    for (name, index) in selection {
        let grid =
            read_delimited_records(&member(&mut zip, index)?, ',', true, None).map_err(invalid)?;
        let (head, data) = grid
            .split_first()
            .ok_or_else(|| invalid("Missing ice series header"))?;
        require(
            head.first()
                .is_some_and(|label| label.trim_start_matches('\u{feff}') == "Wavenumber")
                && data.iter().all(|row| row.len() == head.len()),
            "Unexpected ice wavenumber table",
        )?;
        let axis = column(data, 0);
        let bits = axis_bits(&axis)?;
        let group = find_grid(&mut groups, axis, bits);
        for (col, label) in head.iter().enumerate().skip(1) {
            let mut spectrum = column(data, col);
            for token in &mut spectrum {
                if matches!(token.as_str(), "NA" | "N/A" | "NaN" | "nan") {
                    token.clear();
                }
            }
            if spectrum.iter().all(String::is_empty) {
                require(
                    matches!(
                        name.as_str(),
                        "Experiment_8_IR_data.csv" | "Experiment_13_IR_data.csv"
                    ) && label == "300K",
                    "Unexpected empty ice spectrum",
                )?;
                empty += 1;
                continue;
            }
            group.rows.push((
                format!("{name}:{col}"),
                spectrum,
                vec![
                    stem(&name)?.into(),
                    label.clone(),
                    capture_number(&temp, label),
                    capture_number(&exposure, label),
                ],
            ));
        }
    }
    require(
        empty == 2 && groups.len() == 5,
        "Unexpected number of ice axes or intentionally empty spectra",
    )?;
    let mut widths = HashMap::<_, usize>::new();
    for group in groups {
        let width = group.axis.len();
        let count = widths.entry(width).or_default();
        *count += 1;
        let name = if *count == 1 {
            format!("series_{width}")
        } else {
            format!("series_{width}_{count}")
        };
        export(&mut projection, descriptor, &name, &group.axis, group.rows)?;
    }
    projection.finish()
}

fn find_grid(groups: &mut Vec<SpectralGrid>, axis: Row, bits: Vec<u64>) -> &mut SpectralGrid {
    let index = groups
        .iter()
        .position(|group| group.bits == bits)
        .unwrap_or_else(|| {
            groups.push(SpectralGrid {
                axis,
                bits,
                rows: Vec::new(),
            });
            groups.len() - 1
        });
    &mut groups[index]
}

fn capture_number(pattern: &Regex, label: &str) -> String {
    pattern
        .captures(label.trim())
        .and_then(|c| c.get(1))
        .map_or_else(String::new, |m| m.as_str().into())
}

fn lightning(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::positional(
        descriptor,
        strings(&["sample_id", "particle", "spot", "mineral_code"]),
        &["mineral", "current_ka"],
    )?;
    let re = Regex::new(r"^([A-Za-z]+)(25|40) R(\d+)(?:\.(\d+))?$").map_err(invalid)?;
    let mut groups = Vec::<SpectralGrid>::new();
    for sheet in decode(file)?.sheets {
        let mineral = sheet
            .name
            .split_whitespace()
            .next()
            .ok_or_else(|| invalid("Missing lightning mineral name"))?
            .to_owned();
        let table = grid(sheet, None)?;
        if table.is_empty() {
            continue;
        }
        let (header, columns) = table
            .iter()
            .take(12)
            .enumerate()
            .find(|(_, row)| row.iter().any(|label| label == "v"))
            .ok_or_else(|| invalid("Missing raw lightning coordinate columns"))?;
        require(header > 0, "Missing original lightning spot labels")?;
        for (col, _) in columns
            .iter()
            .enumerate()
            .filter(|(_, name)| name.as_str() == "v")
        {
            require(
                columns
                    .get(col + 1)
                    .is_some_and(|cell| cell.trim() == "Iobs"),
                "Missing raw Raman intensity",
            )?;
            let key = table[header - 1][col].trim();
            let captures = re
                .captures(key)
                .ok_or_else(|| invalid(format!("Unexpected lightning spot key {key:?}")))?;
            let mut axis = Vec::new();
            let mut spectrum = Vec::new();
            for row in &table[header + 1..] {
                if row[col].is_empty() && row[col + 1].is_empty() {
                    continue;
                }
                axis.push(row[col].clone());
                spectrum.push(row[col + 1].clone());
            }
            let bits = axis_bits(&axis)?;
            let group = find_grid(&mut groups, axis, bits);
            let sample = key.split_once('.').map_or(key, |(key, _)| key);
            group.rows.push((
                key.into(),
                spectrum,
                vec![
                    sample.into(),
                    captures[3].into(),
                    captures.get(4).map_or("unspecified", |m| m.as_str()).into(),
                    captures[1].into(),
                    mineral.clone(),
                    captures[2].into(),
                ],
            ));
        }
    }
    require(groups.len() == 5, "Unexpected lightning axis inventory")?;
    for (index, group) in groups.into_iter().enumerate() {
        export(
            &mut projection,
            descriptor,
            &format!("grid_{}", index + 1),
            &group.axis,
            group.rows,
        )?;
    }
    projection.finish()
}

fn martian(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let table = sheet(file, Some("Data"), None)?;
    require(table[0].len() >= 66, "Missing planetary workbook columns")?;
    let mut projection =
        Projection::new(descriptor, strings(&["sample_id", "region", "mars_label"]))?;
    for (name, region, first, stop, coordinate) in [
        ("nili_raw", "Nili Fossae", 1, 13, Some(0)),
        ("nili", "Nili Fossae", 15, 20, Some(13)),
        ("mawrth_raw", "Mawrth Vallis", 20, 38, None),
        ("mawrth", "Mawrth Vallis", 40, 46, Some(38)),
        ("mawrth_kmn", "Mawrth Vallis", 48, 51, Some(46)),
        ("leighton_raw", "Leighton Crater", 52, 59, None),
        ("leighton", "Leighton Crater", 61, 66, Some(59)),
    ] {
        let start = if name.ends_with("_raw") { 2 } else { 1 };
        let width = table[start..]
            .iter()
            .take_while(|row| row[first..stop].iter().any(|v| !v.is_empty()))
            .count();
        require(
            table[start + width..]
                .iter()
                .all(|row| row[first..stop].iter().all(String::is_empty)),
            "Missing internal planetary grid row",
        )?;
        let data = &table[start..start + width];
        let axis = data
            .iter()
            .enumerate()
            .map(|(index, row)| match coordinate {
                None => Ok((index + 1).to_string()),
                Some(0) => Ok((number(&row[0])? * 1000.0).to_string()),
                Some(col) => {
                    let a = number(&row[col])?;
                    let b = number(&row[col + 1])?;
                    require(
                        (a - b * 1000.0).abs() <= 1e-8,
                        "Planetary wavelength units disagree",
                    )?;
                    Ok(row[col].clone())
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let rows = (first..stop)
            .map(|col| {
                let label = &table[start - 1][col];
                require(!label.is_empty(), "Missing planetary spectrum label")?;
                let id = format!("{name}_{label}");
                Ok((
                    id.clone(),
                    column(data, col),
                    vec![id, region.into(), label.clone()],
                ))
            })
            .collect::<Result<_>>()?;
        export(&mut projection, descriptor, name, &axis, rows)?;
    }
    projection.finish()
}

fn metformin(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = decode(file)?;
    require(
        book.sheets.len() >= 4,
        "Expected three metformin model sheets and one validation sheet",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "primary_id",
            "partition_name",
            "acquisition_order",
        ]),
    )?;
    for ((name, count), sheet) in [
        ("model1", 500),
        ("model2", 500),
        ("model3", 500),
        ("validation", 400),
    ]
    .into_iter()
    .zip(book.sheets)
    {
        let table = grid(sheet, Some(3))?;
        require(
            table.len() == count + 3 && table[0].len() == 4150,
            "Unexpected metformin grid dimensions",
        )?;
        require(
            table[1][2..]
                .iter()
                .enumerate()
                .all(|(i, label)| *label == format!("Var_{}", i + 1)),
            "Missing metformin band labels",
        )?;
        let axis = table[2][2..].to_vec();
        let mut rows = Vec::with_capacity(count);
        for (index, row) in table.into_iter().skip(3).enumerate() {
            let order = index + 1;
            let mut fields = row.into_iter();
            let primary = fields
                .next()
                .ok_or_else(|| invalid("Missing metformin primary ID"))?;
            require(!primary.is_empty(), "Missing metformin primary ID")?;
            let token = fields
                .next()
                .ok_or_else(|| invalid("Missing metformin percentage"))?;
            let concentration = number(&token)?;
            // Match the source grouping key generated from the original decimal assay.
            let sample = format!("{name}_{concentration:?}");
            let spectrum: Row = fields.collect();
            require(
                spectrum.iter().all(|v| !v.is_empty()),
                "Unreported coordinate in the metformin grid",
            )?;
            rows.push((
                format!("{name}_{order}"),
                spectrum,
                vec![sample, primary, name.into(), order.to_string(), token],
            ));
        }
        export(&mut projection, descriptor, name, &axis, rows)?;
    }
    projection.finish()
}

fn bath(file: &BrowserFile, descriptor: &Value, pani: bool) -> Result<Vec<BrowserFile>> {
    let book = decode(file)?;
    let mut projection = Projection::new(descriptor, strings(&["family"]))?;
    let layouts: &[(&str, usize, usize, usize, usize, &str)] = if pani {
        &[
            ("uv_vis", 0, 0, 0, 4, "pani"),
            ("ftir_pani", 1, 0, 0, 4, "pani"),
            ("ftir_membrane", 2, 0, 0, 4, "membrane"),
        ]
    } else {
        &[
            ("cake", 0, 1, 0, 7, "cake"),
            ("materials", 0, 1, 8, 13, "materials"),
        ]
    };
    let mut decoded = HashMap::new();
    for (index, sheet) in book.sheets.into_iter().enumerate() {
        if layouts.iter().any(|(_, selected, ..)| *selected == index) {
            decoded.insert(index, grid(sheet, None)?);
        }
    }
    for &(name, index, header, axis_col, stop, family) in layouts {
        let source = decoded
            .get(&index)
            .ok_or_else(|| invalid("Missing original bath worksheet"))?;
        require(
            source.len() > header + 1 && source[header].len() >= stop,
            "Invalid original bath worksheet section",
        )?;
        let data = &source[header + 1..];
        let rows = (axis_col + 1..stop)
            .map(|col| {
                let key = &source[header][col];
                (
                    key.clone(),
                    column(data, col),
                    vec![family.into(), key.clone()],
                )
            })
            .collect();
        export(
            &mut projection,
            descriptor,
            name,
            &column(data, axis_col),
            rows,
        )?;
    }
    projection.finish()
}

fn peg(file: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = decode(file)?;
    require(book.sheets.len() >= 2, "Missing PEG signal worksheet")?;
    let re = Regex::new(r"^PEG(\d{2})k \((calibration|validation/test)\)$").map_err(invalid)?;
    let mut keys = HashSet::new();
    let mut projection = Projection::new(descriptor, strings(&["subset"]))?;
    for ((order, name), sheet) in ["normalized", "processed"]
        .into_iter()
        .enumerate()
        .zip(book.sheets)
    {
        let table = grid(sheet, None)?;
        require(
            table.len() == 17 && table[0].len() == 1016,
            "Unexpected PEG worksheet dimensions",
        )?;
        let mut observed = HashSet::new();
        let mut groups = HashMap::<String, HashSet<String>>::new();
        let mut rows = Vec::new();
        for row in &table[1..] {
            let label = &row[0];
            let parsed = re
                .captures(label)
                .ok_or_else(|| invalid(format!("Unexpected PEG source label {label:?}")))?;
            let subset = parsed[2].to_owned();
            let mass = parsed[1].to_owned();
            groups
                .entry(mass.clone())
                .or_default()
                .insert(subset.clone());
            observed.insert(label.clone());
            rows.push((label.clone(), row[1..].to_vec(), vec![subset, mass]));
        }
        require(
            groups.values().all(|groups| groups.len() == 2),
            "Missing PEG native partition or grade",
        )?;
        if order == 0 {
            keys = observed;
        } else {
            require(
                observed == keys,
                "PEG signal views disagree on original observation IDs",
            )?;
        }
        export(&mut projection, descriptor, name, &table[0][1..], rows)?;
    }
    projection.finish()
}

#[test]
fn positional_raman_targets_refuse_a_swapped_descriptor() {
    let original = BrowserFile {
        name: "empty".into(),
        bytes: Vec::new(),
    };
    for id in [
        "dyespy_sers",
        "hair_brand_sers",
        "ice_ir_series",
        "lightning_raman",
    ] {
        crate::measured_simple::assert_target_order_is_checked(
            &crate::browser::metadata()["datasets"][id]["descriptor"],
            |descriptor| project(id, std::slice::from_ref(&original), descriptor),
        );
    }
}

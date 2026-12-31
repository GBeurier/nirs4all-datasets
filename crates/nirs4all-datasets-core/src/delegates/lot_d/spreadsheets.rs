// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::lot_c::workbooks::{cell, count, label, numeric, values, worksheet};
use super::*;
use calamine::{open_workbook_auto_from_rs, Data, Range, Reader, Sheets};
use std::io::Cursor;

fn workbook(file: &BrowserFile) -> Result<Sheets<Cursor<&[u8]>>> {
    open_workbook_auto_from_rs(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

pub(super) fn kidney(file: &BrowserFile) -> Result<Vec<Trace>> {
    let mut book = workbook(file)?;
    if book.sheet_names().len() != 5 {
        return Err(invalid("Expected five original kidney workbook sheets"));
    }
    let copy = worksheet(&mut book, 2)?;
    let spectra = worksheet(&mut book, 4)?;
    let (rows, cols) = count(&spectra)?;
    let (copy_rows, copy_cols) = count(&copy)?;
    if rows != copy_rows || cols != copy_cols + 1 {
        return Err(invalid(
            "Original duplicate kidney spectra have different dimensions",
        ));
    }
    for column in 0..copy_cols {
        for row in 0..rows {
            let a = numeric(cell(&copy, row, column))?;
            let b = numeric(cell(&spectra, row, column + 1))?;
            if a != b && !(a.is_nan() && b.is_nan()) {
                return Err(invalid("Original duplicate kidney replicates differ"));
            }
        }
    }
    let mut records = Vec::new();
    for (sheet, data) in [
        (1, worksheet(&mut book, 0)?),
        (4, worksheet(&mut book, 3)?),
        (5, spectra),
    ] {
        let (height, width) = count(&data)?;
        let rows = 0..(height - u32::from(sheet == 1));
        let axis = values(&data, rows.clone(), 0)?;
        for column in 1..width {
            let x = values(&data, rows.clone(), column)?;
            if x.iter().any(|value| !value.is_nan()) {
                records.push(Trace::new(
                    axis.clone(),
                    x,
                    [
                        ("sheet", sheet.to_string()),
                        ("series", (column + 1).to_string()),
                    ],
                ));
            }
        }
    }
    Ok(records)
}

pub(super) fn rats(source: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    for file in files {
        let mut book = workbook(file)?;
        for name in book.sheet_names() {
            let sheet = book.worksheet_range(&name).map_err(invalid)?;
            if sheet.width() == 736 {
                return Ok(vec![rat_sheet(source, &sheet)?]);
            }
        }
    }
    Err(invalid("Missing original rat-serum spectra workbook sheet"))
}

fn rat_sheet(source: &str, sheet: &Range<Data>) -> Result<Block> {
    let (rows, cols) = count(sheet)?;
    let axis = (1..cols)
        .map(|column| numeric(cell(sheet, 0, column)))
        .collect::<Result<_>>()?;
    let mut counts = HashMap::new();
    let mut samples = Vec::new();
    let mut classes = Vec::new();
    let mut x = Vec::new();
    for row in 1..rows {
        let sample = label(cell(sheet, row, 0));
        *counts.entry(sample.clone()).or_insert(0) += 1;
        classes.push(sample.split('_').next().unwrap_or_default().into());
        samples.push(sample);
        x.push(
            (1..cols)
                .map(|column| numeric(cell(sheet, row, column)))
                .collect::<Result<_>>()?,
        );
    }
    if counts.len() != 20 || counts.values().any(|count| *count != 5) {
        return Err(invalid("Unexpected original rat-serum replication counts"));
    }
    block(
        source,
        axis,
        x,
        vec![("group".into(), classes)],
        Some(samples),
        &["group"],
    )
}

pub(super) fn platelets(file: &BrowserFile) -> Result<Vec<Trace>> {
    let mut book = workbook(file)?;
    let mut traces = Vec::new();
    let mut missing = 0;
    for index in 1..=2 {
        let sheet = worksheet(&mut book, index)?;
        let (rows, cols) = count(&sheet)?;
        if cols % 2 != 0 {
            return Err(invalid(
                "Expected original platelet axis and signal column pairs",
            ));
        }
        for column in (0..cols).step_by(2) {
            let axis = values(&sheet, 1..rows, column)?;
            let x: Vec<_> = (1..rows)
                .map(|row| numeric(cell(&sheet, row, column + 1)).unwrap_or(f64::NAN))
                .collect();
            missing += x.iter().filter(|value| value.is_nan()).count();
            traces.push(Trace::new(
                axis,
                x,
                [
                    ("sheet", (index + 1).to_string()),
                    ("column", (column + 2).to_string()),
                ],
            ));
        }
    }
    if missing != 29 {
        return Err(invalid("Unexpected original platelet missing-value mask"));
    }
    Ok(traces)
}

fn cp1252(bytes: &[u8]) -> String {
    const CONTROLS: &[char; 32] = &[
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|&v| {
            if (0x80..0xa0).contains(&v) {
                CONTROLS[usize::from(v - 0x80)]
            } else {
                char::from(v)
            }
        })
        .collect()
}

fn numeric_field(field: &str) -> Result<f64> {
    if matches!(
        field.trim(),
        "" | "NaN" | "NA" | "N/A" | "#N/A" | "nan" | "NULL"
    ) {
        Ok(f64::NAN)
    } else {
        number(field)
    }
}

pub(super) fn platelet_figures(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let mut traces = Vec::new();
    let mut figures = Vec::new();
    for file in files {
        let alias = match file.name.as_str() {
            "Fig. 2_data_c.csv" => Some(("Fig. 2_data_a.csv", "Fig. 2_data_b.csv")),
            "Metadata.csv" => Some(("Fig. S4_data.csv", "Fig. S5_data.csv")),
            _ => None,
        };
        if let Some((original, alias)) = alias {
            if !files.iter().any(|file| file.name == alias) {
                let original = files
                    .iter()
                    .find(|file| file.name == original)
                    .ok_or_else(|| invalid("Missing original byte-identical Raman figure"))?;
                figures.push((alias, original.bytes.as_slice()));
            }
        }
        figures.push((file.name.as_str(), file.bytes.as_slice()));
    }
    for (name, bytes) in figures {
        let text = bytes.splitn(3, |&byte| byte == b'\n').collect::<Vec<_>>();
        let first = text[0].strip_prefix(b"\xef\xbb\xbf").unwrap_or(text[0]);
        if !first.starts_with(b"Raman Shift") {
            continue;
        }
        let data = text
            .get(2)
            .ok_or_else(|| invalid("Missing original Raman figure table"))?;
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(*data);
        let mut rows = reader.byte_records();
        let labels = rows
            .next()
            .ok_or_else(|| invalid("Missing original Raman figure labels"))?
            .map_err(invalid)?;
        if labels.len() % 3 != 0 {
            return Err(invalid(
                "Expected original Raman figure coordinate, signal, and uncertainty triplets",
            ));
        }
        let mut columns = Vec::new();
        for index in (0..labels.len()).step_by(3) {
            columns.push((
                Vec::new(),
                Vec::new(),
                Vec::new(),
                [
                    ("member", name.into()),
                    ("column", (index + 2).to_string()),
                    ("condition", cp1252(&labels[index + 1])),
                    ("uncertainty_kind", cp1252(&labels[index + 2])),
                ],
            ));
        }
        for row in rows {
            let row = row.map_err(invalid)?;
            for (index, (axis, x, error, _)) in columns.iter_mut().enumerate() {
                let col = index * 3;
                let coordinate = numeric_field(&cp1252(&row[col])).unwrap_or(f64::NAN);
                if !coordinate.is_nan() {
                    axis.push(coordinate);
                    x.push(numeric_field(&cp1252(&row[col + 1]))?);
                    let uncertainty = numeric_field(&cp1252(&row[col + 2]))?;
                    error.push((!uncertainty.is_nan()).then_some(uncertainty));
                }
            }
        }
        traces.extend(columns.into_iter().map(|(axis, x, error, fields)| {
            let mut trace = Trace::new(axis, x, fields);
            trace.fields.push(("uncertainty", uncertainty_text(&error)));
            trace
        }));
    }
    Ok(traces)
}

fn electrochemical_csv(file: &BrowserFile) -> Result<Trace> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(b';')
        .flexible(true)
        .from_reader(file.bytes.as_slice());
    let mut rows = reader.records();
    let label_row = rows
        .next()
        .ok_or_else(|| invalid("Missing original EC-SERS CSV label"))?
        .map_err(invalid)?;
    let title_row = rows
        .next()
        .ok_or_else(|| invalid("Missing original EC-SERS CSV header"))?
        .map_err(invalid)?;
    if !title_row
        .get(0)
        .is_some_and(|field| field.contains("Raman Shift"))
    {
        return Err(invalid("Missing original EC-SERS Raman axis label"));
    }
    let mut axis = Vec::new();
    let mut x = Vec::new();
    for row in rows {
        let row = row.map_err(invalid)?;
        if row.len() >= 2 && &row[0] != "Secondary axis" {
            axis.push(number(&row[0].replace(',', ""))?);
            x.push(number(&row[1].replace(',', ""))?);
        }
    }
    Ok(Trace::new(
        axis,
        x,
        [
            ("version", "csv".into()),
            ("member", file.name.clone()),
            ("series", label_row.get(0).unwrap_or_default().into()),
        ],
    ))
}

fn electrochemical_workbook(file: &BrowserFile) -> Result<Vec<Trace>> {
    let mut book = workbook(file)?;
    let mut traces = Vec::new();
    for name in book.sheet_names() {
        if name == "Read Me" {
            continue;
        }
        let sheet = book.worksheet_range(&name).map_err(invalid)?;
        let (rows, cols) = count(&sheet)?;
        let mut axis = None;
        for column in 0..cols {
            let title = label(cell(&sheet, 0, column));
            if title.contains("Raman Shift") {
                axis = Some(values(&sheet, 1..rows, column)?);
            } else if (1..rows).any(|row| !label(cell(&sheet, row, column)).is_empty()) {
                let original = axis
                    .as_deref()
                    .ok_or_else(|| invalid("Missing paired EC-SERS axis"))?;
                let mut signal = Vec::new();
                let mut axis = Vec::new();
                for (offset, &coordinate) in original.iter().enumerate() {
                    let value = cell(&sheet, offset as u32 + 1, column);
                    if coordinate.is_nan() {
                        if numeric(value).is_ok_and(|value| !value.is_nan()) {
                            return Err(invalid("Original EC-SERS intensity lacks a coordinate"));
                        }
                    } else {
                        axis.push(coordinate);
                        signal.push(numeric(value)?);
                    }
                }
                traces.push(Trace::new(
                    axis,
                    signal,
                    [
                        ("version", "xlsx".into()),
                        ("member", name.clone()),
                        ("series", title),
                        ("column", (column + 1).to_string()),
                    ],
                ));
            }
        }
    }
    Ok(traces)
}

pub(super) fn electrochemical_library(files: &[BrowserFile]) -> Result<Vec<Trace>> {
    let mut primary = Vec::new();
    let mut exports = Vec::new();
    for file in files {
        if file.name.ends_with(".csv") {
            exports.push(electrochemical_csv(file)?);
        } else {
            primary.extend(electrochemical_workbook(file)?);
        }
    }
    let original_count = primary.len() + exports.len();
    let mut distinct = Vec::new();
    for export in exports {
        let mut matches = primary.iter_mut().filter(|trace| {
            axis_close(&trace.axis, &export.axis, 1e-10) && axis_close(&trace.x, &export.x, 1e-10)
        });
        if let Some(trace) = matches.next() {
            if matches.next().is_some() || !trace.field("csv_alias").is_empty() {
                return Err(invalid("Ambiguous EC-SERS export linkage"));
            }
            trace
                .fields
                .push(("csv_alias", export.field("member").into()));
        } else {
            distinct.push(export);
        }
    }
    primary.extend(distinct);
    if primary.len() != 162 || original_count != 288 {
        return Err(invalid("Unexpected EC-SERS workbook and CSV overlap"));
    }
    Ok(primary)
}

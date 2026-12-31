// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::lot_c::workbooks::{cell, count, label, numeric as cell_number};
use super::*;
use calamine::{open_workbook_auto_from_rs, Data, Range, Reader, Sheets};
use std::io::Cursor;

pub(super) fn workbook(file: &BrowserFile) -> Result<Sheets<Cursor<&[u8]>>> {
    open_workbook_auto_from_rs(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

pub(super) fn sheet_table(sheet: &Range<Data>, header: u32) -> Result<Table> {
    let (rows, cols) = count(sheet)?;
    let names = (0..cols)
        .map(|column| {
            let name = label(cell(sheet, header, column));
            if name.is_empty() {
                format!("Unnamed: {column}")
            } else {
                name
            }
        })
        .collect();
    let rows = ((header + 1)..rows)
        .map(|row| {
            (0..cols)
                .map(|column| {
                    let cell = cell(sheet, row, column);
                    let value = match cell {
                        Data::DateTime(date) if date.is_datetime() => date
                            .as_datetime()
                            .map_or_else(|| label(cell), |date| date.to_string()),
                        Data::Error(_) => String::new(),
                        _ => label(cell),
                    };
                    if missing(&value) {
                        String::new()
                    } else {
                        value
                    }
                })
                .collect()
        })
        .collect();
    Ok(Table {
        headers: names,
        rows,
    })
}

pub(super) fn probefield(file: &BrowserFile) -> Result<Vec<Block>> {
    let sheet = workbook(file)?
        .worksheet_range("Samples")
        .map_err(invalid)?;
    let mut table = sheet_table(&sheet, 0)?;
    if table.headers.len() != 68 + 2151 {
        return Err(invalid("Unexpected ProbeField spectral grid width"));
    }
    let targets: Vec<_> = [12, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28]
        .into_iter()
        .map(|column| table.headers[column].as_str())
        .collect();
    let sample = table.column("Labnumber")?;
    for row in &mut table.rows {
        for value in &mut row[68..] {
            if value == "m" {
                value.clear();
            }
        }
    }
    table
        .rows
        .retain(|row| row[68..].iter().any(|value| !missing(value)));
    let (axis, x) = spectra(&table, 68, table.headers.len(), "")?;
    if axis != (350..=2500).map(f64::from).collect::<Vec<_>>() || x.len() != 153 {
        return Err(invalid(
            "Unexpected ProbeField original reflectance rows or axis",
        ));
    }
    let metadata = table.columns(0..66);
    let samples = table.rows.iter().map(|row| row[sample].clone()).collect();
    Ok(vec![block(
        "Samples",
        axis,
        x,
        metadata,
        Some(samples),
        &targets,
    )?])
}

pub(super) fn powder(file: &BrowserFile) -> Result<Vec<Block>> {
    let sheet = workbook(file)?.worksheet_range("Munka1").map_err(invalid)?;
    let data = sheet_table(&sheet, 0)?;
    let sample = data.column("SampleCode")?;
    let metadata = data.columns(0..4);
    let samples = data.rows.iter().map(|row| row[sample].clone()).collect();
    let (axis, x) = spectra(&data, 4, data.headers.len(), "X")?;
    Ok(vec![block(
        "Munka1",
        axis,
        x,
        metadata,
        Some(samples),
        &[&data.headers[1], "InsectName"],
    )?])
}

pub(super) fn forms(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut book = workbook(file)?;
    let mut output = Vec::new();
    for name in book.sheet_names() {
        let sheet = book.worksheet_range(&name).map_err(invalid)?;
        let (height, width) = count(&sheet)?;
        let columns: Vec<_> = (0..width)
            .filter(|&column| (0..height).any(|row| !missing(&label(cell(&sheet, row, column)))))
            .collect();
        let Some((&first, channels)) = columns.split_first() else {
            return Err(invalid("Missing original NHa worksheet columns"));
        };
        if !label(cell(&sheet, 3, first))
            .to_ascii_lowercase()
            .contains("nha")
        {
            return Err(invalid("Missing original NHa formulation heading"));
        }
        let axis = channels
            .iter()
            .map(|&column| cell_number(cell(&sheet, 3, column)))
            .collect::<Result<_>>()?;
        let mut section = "calibration";
        let mut x = Vec::new();
        let mut section_col = Vec::new();
        let mut sheet_rows = Vec::new();
        let mut labels = Vec::new();
        let mut mixtures = Vec::new();
        for row in 4..height {
            let value = cell(&sheet, row, first);
            let source = label(value);
            let heading = source.trim().to_ascii_lowercase();
            section = match heading.as_str() {
                "accuracy" => "accuracy",
                "precision" => "precision",
                "wet granulation" => "wet granulation",
                "ball milling" => "ball milling",
                _ if heading.starts_with("%nha") => "interference",
                _ => section,
            };
            if !channels
                .iter()
                .any(|&column| !missing(&label(cell(&sheet, row, column))))
            {
                continue;
            }
            let signal = channels
                .iter()
                .map(|&column| {
                    let v = cell(&sheet, row, column);
                    if matches!(v, Data::String(text) if text == "2.307+HY18:IO18507") {
                        Ok(f64::NAN)
                    } else {
                        cell_number(v)
                    }
                })
                .collect::<Result<_>>()?;
            let mixture = if matches!(section, "calibration" | "accuracy" | "precision") {
                let amount = cell_number(value)?;
                if amount.is_nan() {
                    String::new()
                } else {
                    amount.to_string()
                }
            } else {
                String::new()
            };
            x.push(signal);
            section_col.push(section.into());
            sheet_rows.push((row + 1).to_string());
            labels.push(source);
            mixtures.push(mixture);
        }
        let metadata = vec![
            ("section".into(), section_col),
            ("sheet_row".into(), sheet_rows),
            ("source_label".into(), labels),
            ("NHa".into(), mixtures),
        ];
        output.push(block(name, axis, x, metadata, None, &["NHa"])?);
    }
    Ok(output)
}

pub(super) fn pistacia(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let source = find_file(files, "Associated_data.xlsx")?;
    let sheet = workbook(source)?
        .worksheet_range_at(0)
        .ok_or_else(|| invalid("Missing original specimen reference worksheet"))?
        .map_err(invalid)?;
    let mut lookup = sheet_table(&sheet, 1)?;
    lookup.drop_column("Collector name");
    lookup.drop_column("Specimen URL (for herbarium)");
    let lookup_id = lookup.column("Spectrum code")?;
    lookup.set_column(lookup_id, "id");
    let fields: Vec<_> = (0..lookup.headers.len())
        .filter(|&index| index != lookup_id)
        .collect();
    [("pistacia_raw_X.csv", 2), ("pistacia_agg_X.csv", 1)]
        .into_iter()
        .map(|(name, first)| {
            let file = find_file(files, name)?;
            let scan = read_table(&file.bytes, b';', 0, false, false)?;
            let scan_id = scan.column("id")?;
            let rows: Vec<_> = (0..scan.rows.len()).collect();
            let mut metadata = scan.columns(0..first);
            metadata.extend(join(
                &scan,
                &lookup,
                &[scan_id],
                &[lookup_id],
                &rows,
                &fields,
                false,
            )?);
            let samples = scan.rows.iter().map(|row| row[scan_id].clone()).collect();
            let (axis, x) = spectra(&scan, first, scan.headers.len(), "")?;
            block(name, axis, x, metadata, Some(samples), &["Specie"])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use calamine::{ExcelDateTime, ExcelDateTimeType};

    #[test]
    fn worksheet_table_serializes_dates_and_distinguishes_censor_tokens() {
        let mut sheet = Range::new((0, 0), (3, 1));
        sheet.set_value((0, 0), Data::String("Sampling date".into()));
        sheet.set_value((0, 1), Data::String("Density".into()));
        sheet.set_value(
            (1, 0),
            Data::DateTime(ExcelDateTime::new(
                43831.0,
                ExcelDateTimeType::DateTime,
                false,
            )),
        );
        sheet.set_value((1, 1), Data::String("NA".into()));
        sheet.set_value((2, 1), Data::String("m".into()));
        sheet.set_value((3, 1), Data::Error(calamine::CellErrorType::Div0));
        let table = sheet_table(&sheet, 0).unwrap();
        assert_eq!(table.rows[0], ["2020-01-01 00:00:00", ""]);
        assert_eq!(table.rows[1], ["", "m"]);
        assert_eq!(table.rows[2], ["", ""]);
    }
}

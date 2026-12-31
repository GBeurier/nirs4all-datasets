// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::*;
use calamine::{open_workbook_auto_from_rs, Data, Range, Reader, Sheets};

pub(in crate::delegates) fn worksheet<T: Read + std::io::Seek>(
    book: &mut Sheets<T>,
    index: usize,
) -> Result<Range<Data>> {
    book.worksheet_range_at(index)
        .ok_or_else(|| invalid(format!("Missing original worksheet {}", index + 1)))?
        .map_err(invalid)
}

pub(in crate::delegates) fn cell(sheet: &Range<Data>, row: u32, column: u32) -> &Data {
    sheet.get_value((row, column)).unwrap_or(&Data::Empty)
}

pub(in crate::delegates) fn count(sheet: &Range<Data>) -> Result<(u32, u32)> {
    sheet
        .end()
        .map(|(row, col)| (row + 1, col + 1))
        .ok_or_else(|| invalid("Missing original workbook cells"))
}

fn is_missing(cell: &Data) -> bool {
    matches!(cell, Data::Empty) || matches!(cell, Data::String(value) if value.is_empty())
}

pub(in crate::delegates) fn numeric(cell: &Data) -> Result<f64> {
    match cell {
        Data::Int(value) => Ok(*value as f64),
        Data::Float(value) => Ok(*value),
        Data::Bool(value) => Ok(u8::from(*value).into()),
        Data::String(value) if !value.is_empty() => number(value),
        Data::String(_) | Data::Empty => Ok(f64::NAN),
        _ => Err(invalid("Expected an original numeric worksheet cell")),
    }
}

pub(in crate::delegates) fn label(cell: &Data) -> String {
    if is_missing(cell) {
        String::new()
    } else {
        cell.to_string()
    }
}

pub(in crate::delegates) fn values(
    sheet: &Range<Data>,
    rows: std::ops::Range<u32>,
    column: u32,
) -> Result<Vec<f64>> {
    rows.map(|row| numeric(cell(sheet, row, column))).collect()
}

pub(super) fn figure(file: &BrowserFile, sheets: &[usize]) -> Result<Vec<Block>> {
    let mut book =
        open_workbook_auto_from_rs(Cursor::new(file.bytes.as_slice())).map_err(invalid)?;
    sheets
        .iter()
        .map(|&index| {
            let sheet = worksheet(&mut book, index)?;
            let (rows, cols) = count(&sheet)?;
            let mut data = Vec::new();
            for column in 0..cols {
                let values = values(&sheet, 0..rows, column)?;
                if values.iter().any(|value| !value.is_nan()) {
                    data.push(values);
                }
            }
            let mut data = data.into_iter();
            let axis = data.next().ok_or_else(|| invalid("Missing figure axis"))?;
            make_block(axis, data.collect(), Vec::new(), None, None, &[])
        })
        .collect()
}

pub(super) fn protein_composition(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let recipes = [
        (
            3..53,
            4..205,
            207,
            &["helix", "sheet", "turn", "helix310", "random"][..],
            1.0,
            3,
            0,
        ),
        (
            2..32,
            2..209,
            209,
            &["helix_pct", "sheet_pct", "other_pct"][..],
            100.0,
            0,
            1,
        ),
    ];
    recipes
        .into_iter()
        .enumerate()
        .map(
            |(index, (cols, rows, reference, names, expected, code_row, name_row))| {
                let mut zip = archive(file(files, index)?)?;
                let workbook = one_member(&zip, ".xlsx")?;
                let payload = member(&mut zip, workbook)?;
                let mut book = open_workbook_auto_from_rs(Cursor::new(payload)).map_err(invalid)?;
                let sheet = worksheet(&mut book, 0)?;
                let (height, width) = count(&sheet)?;
                if width < cols.end || height < reference + names.len() as u32 {
                    return Err(invalid("Incomplete original protein workbook grid"));
                }
                let axis = values(&sheet, rows.clone(), 1)?;
                let mut x = Vec::with_capacity(cols.len());
                let mut groups = Vec::with_capacity(cols.len());
                let mut protein = Vec::with_capacity(cols.len());
                let mut metadata: Columns = names
                    .iter()
                    .map(|name| (name.to_string(), Vec::with_capacity(cols.len())))
                    .collect();
                for column in cols {
                    let mut composition = 0.0;
                    for (offset, (_, target)) in metadata.iter_mut().enumerate() {
                        let v = numeric(cell(&sheet, reference + offset as u32, column))?;
                        if v.is_nan() {
                            target.push(String::new());
                        } else {
                            composition += v;
                            target.push(v.to_string());
                        }
                    }
                    if (composition - expected).abs() > 0.025 * expected + 1e-8 {
                        return Err(invalid(
                            "Original PDB compositions do not sum to the declared scale",
                        ));
                    }
                    x.push(values(&sheet, rows.clone(), column)?);
                    groups.push(label(cell(&sheet, code_row, column)));
                    protein.push(label(cell(&sheet, name_row, column)));
                }
                if groups.iter().collect::<HashSet<_>>().len() != groups.len() {
                    return Err(invalid("Repeated original protein codes"));
                }
                metadata.push(("protein".into(), protein));
                make_block(axis, x, metadata, Some(groups), None, names)
            },
        )
        .collect()
}

pub(super) fn condition_series(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut book =
        open_workbook_auto_from_rs(Cursor::new(file.bytes.as_slice())).map_err(invalid)?;
    book.sheet_names()
        .into_iter()
        .map(|name| {
            let sheet = book.worksheet_range(&name).map_err(invalid)?;
            let (rows, cols) = count(&sheet)?;
            let axis = values(&sheet, 1..rows, 0)?;
            let x = (1..cols)
                .map(|column| values(&sheet, 1..rows, column))
                .collect::<Result<Vec<_>>>()?;
            let series = vec![name; x.len()];
            make_block(
                axis,
                x,
                vec![("series".into(), series)],
                None,
                None,
                &["series"],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worksheet_access_uses_absolute_cell_coordinates() {
        let mut range = Range::new((2, 1), (3, 1));
        range.set_value((2, 1), Data::Int(7));
        range.set_value((3, 1), Data::Float(5.5));
        assert_eq!(count(&range).unwrap(), (4, 2));
        let answer = values(&range, 1..4, 1).unwrap();
        assert!(answer[0].is_nan());
        assert_eq!(&answer[1..], &[7.0, 5.5]);
    }
}

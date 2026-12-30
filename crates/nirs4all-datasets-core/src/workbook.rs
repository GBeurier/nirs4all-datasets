// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Pinned spectroscopy workbooks with a separate reference worksheet.
//! Formats supplies typed cells. IO reads and joins the two selected tables.

use crate::{Error, Result};
use nirs4all_formats::{
    decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits, XLSX_CELLS_OPERATION, XLSX_CELLS_VERSION,
};
use nirs4all_io_core::materialize::{
    frame::{Cell, Frame},
    join::join_tables,
    loaders::{read_sheet, SheetCell},
};
use nirs4all_io_core::spec::{
    dataset_spec::LoadingParams,
    enums::{Cardinality, Coverage},
};
use serde_json::Value;

pub(crate) fn joined_table(
    bytes: &[u8],
    recipe: &Value,
    source: &Value,
    params: &LoadingParams,
) -> Result<Frame> {
    let bad = |message: &str| Error::NotFetchable(format!("Reference workbook: {message}"));
    // The full original is fingerprinted before invoking the workbook decoder.
    let book = decode_xlsx_cells(
        bytes,
        recipe["filename"].as_str().unwrap(),
        XlsxDecodeLimits::unlimited(),
    )
    .map_err(|e| bad(&e.to_string()))?;
    if book.operation != XLSX_CELLS_OPERATION || book.version != XLSX_CELLS_VERSION {
        return Err(bad("unsupported Formats typed-cell version"));
    }
    let table = |name: &str| -> Result<Frame> {
        let sheet = book
            .sheets
            .iter()
            .find(|s| s.name == name)
            .ok_or_else(|| bad("missing declared sheet"))?;
        let extent = sheet.used_extent.ok_or_else(|| bad("empty sheet"))?;
        if extent.height != source["n_observations"].as_u64().unwrap() + 1 {
            return Err(bad(
                "sheet height differs from the declared observation count",
            ));
        }
        let mut rows =
            vec![vec![SheetCell::Cell(Cell::Na); extent.width as usize]; extent.height as usize];
        for cell in &sheet.cells {
            let (r, c) = cell.position;
            if matches!(cell.value, XlsxCellValue::Empty) {
                continue;
            }
            rows[r as usize][c as usize] = match &cell.value {
                XlsxCellValue::IntegerLexeme { token } => SheetCell::IntegerLexeme(token.clone()),
                XlsxCellValue::Float64 { bits, token } => SheetCell::Float64 {
                    bits: *bits,
                    token: token.clone(),
                },
                XlsxCellValue::Text(s) => SheetCell::Cell(Cell::Str(s.clone())),
                _ => return Err(bad("unrecognized measurement cell type")),
            };
        }
        read_sheet(&[(name.into(), rows)], params, None).map_err(|e| bad(&e.to_string()))
    };
    let instrument = source["name"].as_str().unwrap();
    let reference = recipe["reference_sheet"].as_str().unwrap();
    let x = table(instrument)?;
    let y = table(reference)?;
    let keys = [recipe["sample_column"].as_str().unwrap().to_string()];
    let (frame, _) = join_tables(
        &x,
        &y,
        &keys,
        &keys,
        Cardinality::OneToOne,
        Coverage::Complete,
        instrument,
        reference,
    )
    .map_err(|e| bad(&e.to_string()))?;
    Ok(frame)
}

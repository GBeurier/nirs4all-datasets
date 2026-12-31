// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Versioned Mendeley worksheet projections through the Formats cell decoder.

use std::collections::HashSet;
use std::fmt::Display;

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{
    decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits, XLSX_CELLS_OPERATION, XLSX_CELLS_VERSION,
};
use nirs4all_io_core::{
    materialize::{
        frame::{Cell, Column, Frame},
        join::join_tables,
    },
    spec::enums::{Cardinality, Coverage},
};
use serde_json::Value;

use crate::browser::{metadata, BrowserFile};
use crate::{Error, Result};

#[path = "mendeley_extra.rs"]
mod extra;

type Record = Vec<String>;

#[derive(Clone, Copy)]
enum Targets {
    Columns(usize),
    Tail,
    Reference(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Extras {
    MangoLabel,
    MangoVariety,
    Split,
    None,
}

struct Recipe {
    sheet: &'static str,
    header: usize,
    spectral_start: usize,
    spectral_tail: usize,
    targets: Targets,
    names: &'static [&'static str],
    extras: Extras,
}

fn recipe(id: &str) -> Option<Recipe> {
    let (sheet, header, spectral_start, spectral_tail, targets, names, extras) = match id {
        "mendeley_intact_mango_raw_nir" => (
            "RawData",
            0,
            5,
            1,
            Targets::Columns(1),
            &["Mango_Cultivar", "Vit_C_mg_100g", "TA_mg_100g", "SSC_oBrix"][..],
            Extras::MangoLabel,
        ),
        "mendeley_intact_mango_ta_vitc_raw_nir" => (
            "Raw Spectra data",
            0,
            2,
            0,
            Targets::Reference("TA and Vit C"),
            &["TA_mg_100gr_FM", "Vit_C_mg_100gr_FM"][..],
            Extras::MangoVariety,
        ),
        "mendeley_agricultural_soil_fertility_nir" => (
            "Data X (spectra data)",
            0,
            1,
            0,
            Targets::Reference("Data Y (soil properties)"),
            &[
                "N_content_pct",
                "P_ppm",
                "K_cmol_kg",
                "pH_KCl",
                "Mg_cmol_kg",
                "Ca_cmol_kg",
            ][..],
            Extras::None,
        ),
        "mendeley_homemade_soil_om_tc_nir" => (
            "Raw spectral + chemical",
            0,
            1,
            2,
            Targets::Tail,
            &["OM_pct", "TC_pct"][..],
            Extras::None,
        ),
        "mendeley_cucurbitaceae_fruits_visnir" => (
            "Calibration Set",
            0,
            3,
            0,
            Targets::Columns(1),
            &["Water_Content_pct", "SSC_pct"][..],
            Extras::Split,
        ),
        "mendeley_cocoa_beans_moisture_fat_nir" => (
            "Absorbance Spectrum",
            6,
            1,
            2,
            Targets::Tail,
            &["Moisture_Content_pct", "Fat_Content_pct"][..],
            Extras::None,
        ),
        _ => return None,
    };
    Some(Recipe {
        sheet,
        header,
        spectral_start,
        spectral_tail,
        targets,
        names,
        extras,
    })
}

pub(crate) fn supports(id: &str) -> bool {
    recipe(id).is_some() || extra::supports(id)
}

fn invalid(message: impl Display) -> Error {
    Error::NotFetchable(format!("Mendeley original: {message}"))
}

fn sheet(
    book: &nirs4all_formats::DecodedWorkbook,
    name: &str,
    header: usize,
    max_rows: usize,
    expected_columns: Option<usize>,
) -> Result<Vec<Record>> {
    let sheet = book
        .sheets
        .iter()
        .find(|sheet| sheet.name == name)
        .ok_or_else(|| invalid(format!("Missing declared worksheet {name:?}")))?;
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid(format!("Empty worksheet {name:?}")))?;
    if extent.height <= (header + 1) as u64
        || extent.height > (header + max_rows + 1) as u64
        || extent.width > expected_columns.unwrap_or(128) as u64
        || expected_columns.is_some_and(|columns| extent.width != columns as u64)
    {
        return Err(invalid(format!("Unexpected source dimensions in {name:?}")));
    }
    let mut output =
        vec![vec![String::new(); extent.width as usize]; extent.height as usize - header];
    for cell in &sheet.cells {
        let (row, column) = cell.position;
        if (row as usize) < header {
            continue;
        }
        let value = output
            .get_mut(row as usize - header)
            .and_then(|row| row.get_mut(column as usize))
            .ok_or_else(|| invalid(format!("Cell outside dimensions of {name:?}")))?;
        *value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(text)
            | XlsxCellValue::IntegerLexeme { token: text }
            | XlsxCellValue::Float64 { token: text, .. } => text.clone(),
            _ => return Err(invalid(format!("Unexpected cell type in {name:?}"))),
        };
    }
    Ok(output)
}

fn targets_by_sample(
    measurements: &[Record],
    samples: &[Record],
    names: &[&str],
) -> Result<Vec<Record>> {
    if measurements.len() != samples.len() || samples.iter().any(|row| row.len() <= names.len()) {
        return Err(invalid(
            "Reference sheet differs in sample count or assay columns",
        ));
    }
    let keys = ["sample_id".into()];
    let ids =
        |data: &[Record]| Column::text("sample_id", data.iter().map(|row| Some(row[0].clone())));
    let left = Frame::from_columns(vec![ids(measurements)], "");
    let mut reference_columns = vec![ids(samples)];
    for (index, name) in names.iter().enumerate() {
        reference_columns.push(Column::text(
            name,
            samples
                .iter()
                .map(|row| (!row[index + 1].is_empty()).then(|| row[index + 1].clone())),
        ));
    }
    let right = Frame::from_columns(reference_columns, "");
    let (joined, _) = join_tables(
        &left,
        &right,
        &keys,
        &keys,
        Cardinality::OneToOne,
        Coverage::Complete,
        "spectral worksheet",
        "reference worksheet",
    )
    .map_err(invalid)?;
    let columns = names
        .iter()
        .map(|name| {
            joined
                .column(name)
                .ok_or_else(|| invalid(format!("Missing joined reference {name:?}")))
        })
        .collect::<Result<Vec<_>>>()?;
    (0..measurements.len())
        .map(|index| {
            columns
                .iter()
                .map(|column| match &column.values[index] {
                    Cell::Str(text) => Ok(text.clone()),
                    Cell::Na => Ok(String::new()),
                    _ => Err(invalid("Unexpected joined reference type")),
                })
                .collect()
        })
        .collect()
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn output(writer: Writer<Vec<u8>>, name: &str) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

fn finite(text: &str) -> Result<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| {
            invalid(format!(
                "Expected finite spectral coordinate or value, got {text:?}"
            ))
        })
}

fn project_book(
    id: &str,
    file: &BrowserFile,
    descriptor: &Value,
    recipe: Recipe,
) -> Result<Vec<BrowserFile>> {
    let source = match descriptor["sources"].as_array().map(Vec::as_slice) {
        Some([source]) if source["source_id"] == "X" && source["axis_unit"] == "nm" => source,
        _ => return Err(invalid("Expected a single declared source in nanometres")),
    };
    let [Some(rows), Some(bands)] = [
        source["n_observations"].as_u64(),
        source["n_variables"].as_u64(),
    ] else {
        return Err(invalid("Missing descriptor dimensions"));
    };
    if !(1..=512).contains(&rows)
        || !(2..=2048).contains(&bands)
        || descriptor["ids"]["sample_id_available"] != true
        || !descriptor["variables"].as_array().is_some_and(|vars| {
            vars.iter()
                .filter(|var| var["role"] == "target")
                .map(|var| var["name"].as_str())
                .eq(recipe.names.iter().copied().map(Some))
        })
    {
        return Err(invalid(
            "Unexpected dimensions, identity or targets in descriptor",
        ));
    }
    let (rows, bands) = (rows as usize, bands as usize);
    let columns = recipe.spectral_start + bands + recipe.spectral_tail;
    let book = decode_xlsx_cells(
        &file.bytes,
        &file.name,
        XlsxDecodeLimits {
            max_decoded_file_bytes: 64 * 1024 * 1024,
            decoded_allowance: 128 * 1024 * 1024,
        },
    )
    .map_err(invalid)?;
    if book.operation != XLSX_CELLS_OPERATION || book.version != XLSX_CELLS_VERSION {
        return Err(invalid("Unsupported Formats worksheet contract"));
    }
    let mut data = sheet(&book, recipe.sheet, recipe.header, rows, Some(columns))?;
    let calibration_count = data.len() - 1;
    if recipe.extras == Extras::Split {
        let prediction = sheet(
            &book,
            "Prediction Set",
            0,
            rows - calibration_count,
            Some(columns),
        )?;
        if prediction[0] != data[0] {
            return Err(invalid(
                "Prediction and calibration worksheet columns differ",
            ));
        }
        data.extend(prediction.into_iter().skip(1));
    }
    let measurements = &data[1..];
    let mut samples = HashSet::new();
    if measurements.len() != rows
        || !measurements
            .iter()
            .all(|row| !row[0].trim().is_empty() && samples.insert(row[0].as_str()))
    {
        return Err(invalid(
            "Original observations differ from declared dimensions or sample identity",
        ));
    }

    let spectral = recipe.spectral_start..recipe.spectral_start + bands;
    let axis = data[0][spectral.clone()]
        .iter()
        .map(|text| finite(text))
        .collect::<Result<Vec<_>>>()?;
    let close = |field: &str, value: f64| {
        source[field]
            .as_f64()
            .is_some_and(|expected| (expected - value).abs() <= 1e-8 * expected.abs().max(1.0))
    };
    if !axis.windows(2).all(|pair| pair[0] < pair[1])
        || !close("axis_min", axis[0])
        || !close("axis_max", axis[bands - 1])
    {
        return Err(invalid(
            "Original spectral axis differs from the declared native grid",
        ));
    }
    let values = match recipe.targets {
        Targets::Reference(name) => {
            let references = sheet(&book, name, 0, rows, None)?;
            if references[1..].iter().any(|row| row[0].trim().is_empty()) {
                return Err(invalid("Missing original reference sample ID"));
            }
            targets_by_sample(measurements, &references[1..], recipe.names)?
        }
        Targets::Columns(first) => measurements
            .iter()
            .map(|row| row[first..first + recipe.names.len()].to_vec())
            .collect(),
        Targets::Tail => measurements
            .iter()
            .map(|row| row[columns - recipe.names.len()..].to_vec())
            .collect(),
    };

    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    x.write_record(
        std::iter::once("observation_id")
            .chain(data[0][spectral.clone()].iter().map(String::as_str)),
    )
    .map_err(invalid)?;
    y.write_record(std::iter::once("observation_id").chain(recipe.names.iter().copied()))
        .map_err(invalid)?;
    let extra_columns: &[&str] = match recipe.extras {
        Extras::MangoLabel => &["original_label"],
        Extras::MangoVariety => &["mango_variety", "source_target_sheet"],
        Extras::Split => &["commodity", "original_split", "split_original"],
        Extras::None => &[],
    };
    m.write_record(
        ["observation_id", "sample_id", "source_file", "source_sheet"]
            .into_iter()
            .chain(extra_columns.iter().copied()),
    )
    .map_err(invalid)?;
    for (index, (row, targets)) in measurements.iter().zip(values).enumerate() {
        let observation = format!("{id}_{:05}", index + 1);
        let spectrum = &row[spectral.clone()];
        let mut finite_cells = 0;
        for value in spectrum {
            if !value.is_empty() {
                finite(value)?;
                finite_cells += 1;
            }
        }
        if finite_cells == 0 {
            return Err(invalid(format!("Empty spectrum for sample {:?}", row[0])));
        }
        let worksheet = if recipe.extras == Extras::Split && index >= calibration_count {
            "Prediction Set"
        } else {
            recipe.sheet
        };
        let mut labels = vec![
            observation.as_str(),
            row[0].as_str(),
            file.name.as_str(),
            worksheet,
        ];
        match recipe.extras {
            Extras::MangoLabel => labels.push(row[columns - 1].as_str()),
            Extras::MangoVariety => labels.extend([row[1].as_str(), "TA and Vit C"]),
            Extras::Split => {
                let commodity = row[0]
                    .rsplit_once(' ')
                    .map_or(row[0].as_str(), |(prefix, _)| prefix);
                let split = if index < calibration_count {
                    "calibration"
                } else {
                    "prediction"
                };
                labels.extend([commodity, split, split]);
            }
            Extras::None => {}
        }
        m.write_record(labels).map_err(invalid)?;
        x.write_record(
            std::iter::once(observation.as_str()).chain(spectrum.iter().map(String::as_str)),
        )
        .map_err(invalid)?;
        y.write_record(std::iter::once(observation).chain(targets))
            .map_err(invalid)?;
    }
    Ok(vec![
        output(x, "X.csv")?,
        output(m, "M.csv")?,
        output(y, "Y.csv")?,
    ])
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if extra::supports(id) {
        return extra::project(id, files, descriptor);
    }
    let recipe =
        recipe(id).ok_or_else(|| invalid(format!("No native worksheet profile for {id}")))?;
    let declared = &metadata()["original_manifests"][id];
    let (Some([original]), [file]) = (declared["files"].as_array().map(Vec::as_slice), files)
    else {
        return Err(invalid("Expected one declared Mendeley workbook"));
    };
    if declared["provider"] != "mendeley"
        || original["name"] != file.name
        || !file.name.ends_with(".xlsx")
    {
        return Err(invalid("Unexpected Mendeley workbook name or provider"));
    }
    project_book(id, file, descriptor, recipe)
}

#[cfg(test)]
mod tests {
    use nirs4all_formats::{
        DecodedCell, DecodedSheet, DecodedWorkbook, XlsxCellOrigin, XlsxUsedExtent,
    };
    use serde_json::json;

    use super::*;

    #[test]
    fn joins_original_reference_sheet_by_sample_identity() {
        let spectral = vec![vec!["B".into()], vec!["A".into()]];
        let reference = vec![
            vec!["A".into(), "11".into(), "".into()],
            vec!["B".into(), "22".into(), "0".into()],
        ];
        let result = targets_by_sample(&spectral, &reference, &["first", "second"]).unwrap();
        assert_eq!(json!(result), json!([["22", "0"], ["11", ""]]));
        let duplicate = vec![reference[0].clone(), reference[0].clone()];
        assert!(targets_by_sample(&spectral, &duplicate, &["first", "second"]).is_err());
    }

    #[test]
    fn cocoa_worksheet_starts_at_the_declared_header_and_preserves_cell_tokens() {
        let name = "Absorbance Spectrum";
        let value = |position, value| DecodedCell {
            position,
            value,
            origin: XlsxCellOrigin::Literal,
            reference: None,
            cell_type: None,
        };
        let text = |position, token: &str| value(position, XlsxCellValue::Text(token.into()));
        let mut book = DecodedWorkbook {
            operation: XLSX_CELLS_OPERATION.into(),
            version: XLSX_CELLS_VERSION,
            source_name: "test.xlsx".into(),
            source_sha256: String::new(),
            sheet_names: vec![name.into()],
            sheets: vec![DecodedSheet {
                name: name.into(),
                used_extent: Some(XlsxUsedExtent {
                    height: 8,
                    width: 3,
                }),
                cells: vec![
                    text((0, 0), "Notes"),
                    text((6, 0), "Sample number"),
                    text((6, 1), "999.9"),
                    text((6, 2), "1000.3"),
                    text((7, 0), "001"),
                    value(
                        (7, 2),
                        XlsxCellValue::Float64 {
                            bits: 0.125_f64.to_bits(),
                            token: "1.25E-1".into(),
                        },
                    ),
                ],
            }],
            usage: Default::default(),
        };
        let records = sheet(&book, name, 6, 1, Some(3)).unwrap();
        assert_eq!(
            json!(records),
            json!([["Sample number", "999.9", "1000.3"], ["001", "", "1.25E-1"]])
        );
        book.sheets[0].cells.push(text((1000, 0), "Outside extent"));
        assert!(sheet(&book, name, 6, 1, Some(3)).is_err());
    }
}

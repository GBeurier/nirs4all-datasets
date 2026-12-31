// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Additional projections of pinned Dryad archives.

use super::{
    align_native_union, archive, column, compare_axis, entries, file_label, invalid, member,
    number, one_signal, parent_label, read_member, records, signal, standard_tables, Archive,
    BrowserFile, Dimensions, Row, Tables, TextRow, MIB,
};
use crate::Result;
use nirs4all_formats::{
    decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits, XLSX_CELLS_OPERATION, XLSX_CELLS_VERSION,
};
use nirs4all_io_core::materialize::{
    frame::{Cell, Column, Frame},
    join::join_tables,
};
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::io::Cursor;
use std::path::Path;

const GRASSLAND: &str = "dryad_grassland_hyspex_species_manual";
const TREE_TISSUE: &str = "dryad_tree_tissue_nsc_nir_manual";
const TREE_LEAF: &str = "dryad_tree_leaf_girdling_visnir_manual";
const AVOCADO_FELIX: &str = "dryad_avocado_felix_handheld_nir_manual";
const AVOCADO_OO: &str = "dryad_avocado_oo_benchtop_snv_nir_manual";
const WALNUT: &str = "dryad_walnut_moisture_nir_manual";
const GASTROPODS: &str = "dryad_gastropods_reflectance_manual";
const RICE: &str = "dryad_rice_leaf_reflectance_manual";
const SEA_CUCUMBER: &str = "dryad_sea_cucumber_representative_nir_manual";

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        GRASSLAND
            | TREE_TISSUE
            | TREE_LEAF
            | AVOCADO_FELIX
            | AVOCADO_OO
            | WALNUT
            | GASTROPODS
            | RICE
            | SEA_CUCUMBER
    )
}

pub(super) fn project(
    id: &str,
    archive: &mut Archive<'_>,
    descriptor: &Value,
    dimensions: Dimensions,
) -> Result<Vec<BrowserFile>> {
    let tables = match id {
        GRASSLAND => grassland(archive),
        TREE_TISSUE => tree_tissue(archive),
        TREE_LEAF => tree_leaf(archive, dimensions),
        AVOCADO_FELIX | AVOCADO_OO => avocado(id, archive, dimensions),
        WALNUT => walnut(id, archive, dimensions),
        GASTROPODS => gastropods(archive),
        RICE => rice(archive, dimensions),
        SEA_CUCUMBER => sea_cucumber(archive, dimensions),
        _ => return Err(invalid(format!("No extended recipe for {id}"))),
    }?;
    standard_tables(id, tables, descriptor)
}

fn source_targets(descriptor: &'static Value) -> Result<Vec<&'static str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared targets"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing target name"))
        })
        .collect()
}

fn lookup(
    keys: &[String],
    rows: &[TextRow],
    key_column: usize,
    columns: &[usize],
    coverage: Coverage,
    canonicalize: impl Fn(&str) -> String,
) -> Result<Vec<TextRow>> {
    let key = ["original_key".to_owned()];
    let right_keys: Vec<_> = rows
        .iter()
        .map(|row| canonicalize(&row[key_column]))
        .collect();
    if keys.iter().chain(&right_keys).any(String::is_empty) {
        return Err(invalid("Missing original lookup key"));
    }
    let primary = Frame::from_columns(
        vec![Column::text(&key[0], keys.iter().cloned().map(Some))],
        "",
    );
    let mut right = vec![Column::text(&key[0], right_keys.into_iter().map(Some))];
    right.extend(columns.iter().enumerate().map(|(index, &column)| {
        Column::text(
            &format!("column_{index}"),
            rows.iter().map(|row| Some(row[column].clone())),
        )
    }));
    let reference = Frame::from_columns(right, "");
    let (joined, _) = join_tables(
        &primary,
        &reference,
        &key,
        &key,
        Cardinality::OneToOne,
        coverage,
        "spectra",
        "reference",
    )
    .map_err(invalid)?;
    (0..keys.len())
        .map(|row| {
            joined.columns[1..]
                .iter()
                .map(|column| match &column.values[row] {
                    Cell::Str(value) => Ok(value.clone()),
                    Cell::Na => Ok(String::new()),
                    _ => Err(invalid("Expected text in keyed reference table")),
                })
                .collect()
        })
        .collect()
}

fn select(row: &TextRow, columns: &[usize]) -> TextRow {
    columns.iter().map(|&index| row[index].clone()).collect()
}

fn positions(header: &[String], labels: &[&str]) -> Result<Vec<usize>> {
    labels.iter().map(|label| column(header, label)).collect()
}

fn row_values(row: &[String]) -> Result<Vec<f64>> {
    row.iter().map(|cell| signal(cell)).collect()
}

fn grassland(archive: &mut Archive<'_>) -> Result<Tables> {
    let spectra = records(&member(archive, "Hyspex.csv", 8 * MIB)?, ',', true)?;
    let plants = records(
        &member(archive, "Plant_species_data.csv", 8 * MIB)?,
        ',',
        true,
    )?;
    let plots = records(&member(archive, "Plots_info.csv", 8 * MIB)?, ',', true)?;
    let spectra_key = column(&spectra[0], "Plot_ID")?;
    let plants_key = column(&plants[0], "Plot_ID")?;
    let plots_key = column(&plots[0], "Plot_ID")?;
    let metadata_columns = positions(
        &plots[0],
        &["Plot_ID", "Site", "Age", "SWE99TM_X", "SWE99TM_Y"],
    )?;
    let targets = source_targets(&super::metadata()["datasets"][GRASSLAND]["descriptor"])?;
    let target_columns = positions(&plants[0], &targets)?;
    let keys: Vec<_> = spectra[1..]
        .iter()
        .map(|row| row[spectra_key].clone())
        .collect();
    let plants = lookup(
        &keys,
        &plants[1..],
        plants_key,
        &target_columns,
        Coverage::Complete,
        str::to_owned,
    )?;
    let plots = lookup(
        &keys,
        &plots[1..],
        plots_key,
        &metadata_columns,
        Coverage::Complete,
        |key| key.replace('_', ""),
    )?;
    let axis = spectra[0]
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != spectra_key)
        .map(|(_, label)| number(label.strip_prefix('X').unwrap_or(label)))
        .collect::<Result<_>>()?;
    let mut rows = Vec::new();
    for (((row, key), plant), plot) in spectra[1..].iter().zip(keys).zip(plants).zip(plots) {
        let mut meta = vec![key.clone()];
        meta.extend(plot);
        let spectrum = row
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != spectra_key)
            .map(|(_, cell)| signal(cell))
            .collect::<Result<_>>()?;
        rows.push(Row {
            id: format!("grassland_{key}"),
            meta,
            targets: plant,
            spectrum,
        });
    }
    Ok(Tables {
        axis,
        meta: vec![
            "plot_id",
            "plot_id_info",
            "site",
            "age",
            "swe99tm_x",
            "swe99tm_y",
        ],
        targets,
        rows,
    })
}

fn latin1(bytes: Vec<u8>) -> String {
    bytes.into_iter().map(char::from).collect()
}

fn tree_tissue(archive: &mut Archive<'_>) -> Result<Tables> {
    let spectra = latin1(member(archive, "spectra_data.csv", 64 * MIB)?);
    let spectra = records(spectra.as_bytes(), ',', true)?;
    let info = latin1(member(archive, "info_samples.csv", 8 * MIB)?);
    let info = records(info.as_bytes(), ',', true)?;
    let chemistry = latin1(member(archive, "NSC_data.csv", 8 * MIB)?);
    let chemistry = records(chemistry.as_bytes(), ',', true)?;
    let info_key = column(&info[0], "sample")?;
    let chemistry_key = column(&chemistry[0], "Probe name")?;
    let info_columns = positions(
        &info[0],
        &["analysis date", "tissue", "site", "species", "time"],
    )?;
    let chem_meta = positions(&chemistry[0], &["Probe", "tissue", "place", "TG*10"])?;
    let target_columns = positions(&chemistry[0], &["Sugars", "Starch", "NSC"])?;
    let keys: Vec<_> = spectra[1..].iter().map(|row| row[0].clone()).collect();
    let info = lookup(
        &keys,
        &info[1..],
        info_key,
        &info_columns,
        Coverage::Warn,
        str::to_owned,
    )?;
    let columns: Vec<_> = chem_meta.iter().chain(&target_columns).copied().collect();
    let chemistry = lookup(
        &keys,
        &chemistry[1..],
        chemistry_key,
        &columns,
        Coverage::Warn,
        str::to_owned,
    )?;
    let axis = (1..spectra[0].len()).map(|band| band as f64).collect();
    let mut rows = Vec::new();
    for (((row, key), info), mut chemistry) in
        spectra[1..].iter().zip(keys).zip(info).zip(chemistry)
    {
        let mut meta = vec![key.clone(), key.clone()];
        meta.extend(info);
        let targets = chemistry.split_off(chem_meta.len());
        meta.extend(chemistry);
        rows.push(Row {
            id: format!("tree_tissue_{key}"),
            meta,
            targets,
            spectrum: row_values(&row[1..])?,
        });
    }
    Ok(Tables {
        axis,
        meta: vec![
            "sample_id",
            "source_sample_id",
            "analysis_date",
            "tissue",
            "site",
            "species",
            "time",
            "nsc_probe",
            "nsc_tissue",
            "nsc_place",
            "TG*10",
        ],
        targets: vec!["Sugars", "Starch", "NSC"],
        rows,
    })
}

fn sheets(
    bytes: &[u8],
    filename: &str,
    wanted: &[&str],
    max_rows: u64,
    max_columns: u64,
) -> Result<Vec<Vec<TextRow>>> {
    let book = decode_xlsx_cells(
        bytes,
        filename,
        XlsxDecodeLimits {
            max_decoded_file_bytes: 192 * MIB,
            decoded_allowance: 512 * MIB,
        },
    )
    .map_err(invalid)?;
    if book.operation != XLSX_CELLS_OPERATION || book.version != XLSX_CELLS_VERSION {
        return Err(invalid("Unsupported Formats worksheet contract"));
    }
    let names = if wanted.is_empty() {
        vec![book
            .sheet_names
            .first()
            .ok_or_else(|| invalid("Missing workbook sheet"))?
            .as_str()]
    } else {
        wanted.to_vec()
    };
    names
        .into_iter()
        .map(|name| {
            let sheet = book
                .sheets
                .iter()
                .find(|sheet| sheet.name == name)
                .ok_or_else(|| invalid(format!("Missing {name:?} in {filename}")))?;
            let extent = sheet
                .used_extent
                .ok_or_else(|| invalid("Empty source sheet"))?;
            if extent.height > max_rows
                || extent.width > max_columns
                || extent.height < 2
                || extent.width < 2
            {
                return Err(invalid(format!(
                    "Unexpected source table dimensions in {filename}/{name}"
                )));
            }
            let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
            for cell in &sheet.cells {
                let text = match &cell.value {
                    XlsxCellValue::Empty => continue,
                    XlsxCellValue::Text(text)
                    | XlsxCellValue::IntegerLexeme { token: text }
                    | XlsxCellValue::Float64 { token: text, .. } => text.clone(),
                    XlsxCellValue::Date {
                        rendered: Some(text),
                        ..
                    } => text.replace('T', " "),
                    XlsxCellValue::Error(error) => error.clone(),
                    _ => {
                        return Err(invalid(format!(
                            "Unexpected cell kind in {filename}/{name}"
                        )))
                    }
                };
                let (r, c) = cell.position;
                rows[r as usize][c as usize] = text;
            }
            Ok(rows)
        })
        .collect()
}

fn tree_leaf(archive: &mut Archive<'_>, dimensions: Dimensions) -> Result<Tables> {
    let files = entries(archive, |path| {
        path.file_name()
            .and_then(|part| part.to_str())
            .is_some_and(|name| name.starts_with("Cam") && name.ends_with("_spectra.xlsx"))
    })?;
    if files.len() != 10 {
        return Err(invalid("Expected ten tree leaf spectral workbooks"));
    }
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    for (name, index) in files {
        let label = file_label(Path::new(&name))?;
        let parts: Vec<_> = label.split('_').collect();
        let [camera, kind, "spectra"] = parts.as_slice() else {
            return Err(invalid(format!("Unexpected tree leaf filename {name}")));
        };
        let treatment = match *kind {
            "con" => "control",
            "grd" => "girdled",
            _ => return Err(invalid(format!("Unknown tree leaf treatment {kind}"))),
        };
        let bytes = read_member(archive, index, 96 * MIB)?;
        let sheets = sheets(
            &bytes,
            &name,
            &[],
            dimensions.observations + 1,
            dimensions.bands + 1,
        )?;
        let table = &sheets[0];
        let new_axis = table[0][1..]
            .iter()
            .map(|token| number(token))
            .collect::<Result<Vec<_>>>()?;
        compare_axis(&mut axis, &new_axis)?;
        for (index, row) in table[1..].iter().enumerate() {
            let leaf = &row[0];
            if leaf.is_empty() {
                return Err(invalid("Missing original leaf code"));
            }
            let safe = leaf
                .split(|character: char| !character.is_ascii_alphanumeric())
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("_");
            rows.push(Row {
                id: format!("tree_leaf_{camera}_{treatment}_{index}_{safe}"),
                meta: vec![leaf.clone(), (*camera).into()],
                targets: vec![treatment.into()],
                spectrum: row_values(&row[1..])?,
            });
        }
    }
    Ok(Tables {
        axis,
        meta: vec!["leaf_code", "camera"],
        targets: vec!["treatment"],
        rows,
    })
}

fn avocado(id: &str, archive: &mut Archive<'_>, dimensions: Dimensions) -> Result<Tables> {
    let felix = id == AVOCADO_FELIX;
    let (filename, first_band, instrument) = if felix {
        ("Felix_2nd_ave.xlsx", 5, "Felix_F750_handheld_2023")
    } else {
        ("OO_All199_ave_SNV.xlsx", 2, "bench_top_NIRQuest_2022_SNV")
    };
    let bytes = member(archive, filename, 48 * MIB)?;
    let sheets = sheets(
        &bytes,
        filename,
        &[],
        dimensions.observations + 1,
        dimensions.bands + first_band as u64,
    )?;
    let table = &sheets[0];
    let header = &table[0];
    let sample = column(header, "Sample ID")?;
    let metadata = if felix {
        positions(header, &["Harvest Date", "NIR Date", "Days in Room Temp"])?
    } else {
        positions(header, &["Variety"])?
    };
    let target_columns = positions(header, &["Variety"])?;
    let axis = header
        .get(first_band..)
        .ok_or_else(|| invalid("Missing avocado axis"))?
        .iter()
        .map(|token| number(token.trim_start_matches('W').trim_end_matches("nm")))
        .collect::<Result<_>>()?;
    let mut rows = Vec::new();
    for (index, row) in table[1..].iter().enumerate() {
        let original = &row[sample];
        if original.is_empty() {
            return Err(invalid("Missing avocado sample identifier"));
        }
        let mut meta = vec![
            original.clone(),
            original.clone(),
            instrument.into(),
            filename.into(),
        ];
        meta.extend(select(row, &metadata));
        let targets = select(row, &target_columns);
        if felix && number(&meta[6]).is_err() {
            meta[6].clear();
        }
        rows.push(Row {
            id: format!("{id}_{:05}", index + 1),
            meta,
            targets,
            spectrum: row_values(&row[first_band..])?,
        });
    }
    let mut meta = vec![
        "sample_id",
        "source_sample_id",
        "instrument_context",
        "manual_download_file",
    ];
    meta.extend(if felix {
        vec!["harvest_date", "nir_date", "Days in Room Temp"]
    } else {
        vec!["variety"]
    });
    let targets = vec!["Variety"];
    Ok(Tables {
        axis,
        meta,
        targets,
        rows,
    })
}

fn signatures(table: &[TextRow]) -> Result<Vec<[i64; 8]>> {
    if table.len() < 10 {
        return Err(invalid("Missing walnut partition signature rows"));
    }
    (1..table[0].len())
        .map(|column| {
            let mut signature = [0; 8];
            for (out, row) in signature.iter_mut().zip(&table[2..10]) {
                *out = (number(&row[column])? * 1e9).round_ties_even() as i64;
            }
            Ok(signature)
        })
        .collect()
}

fn walnut(id: &str, archive: &mut Archive<'_>, dimensions: Dimensions) -> Result<Tables> {
    let filename = "Measured_value+Raw_spectral_data.xlsx";
    let bytes = member(archive, filename, 48 * MIB)?;
    let tables = sheets(
        &bytes,
        filename,
        &[
            "Measured value+ spectral data",
            "Calibration set",
            "Prediction set",
        ],
        dimensions.bands + 2,
        dimensions.observations + 1,
    )?;
    let full = &tables[0];
    let axis = full
        .get(2..)
        .ok_or_else(|| invalid("Missing walnut axis"))?
        .iter()
        .map(|row| number(&row[0]))
        .collect::<Result<Vec<_>>>()?;
    let calibration: HashSet<_> = signatures(&tables[1])?.into_iter().collect();
    let prediction: HashSet<_> = signatures(&tables[2])?.into_iter().collect();
    let mut rows = Vec::new();
    for (index, signature) in signatures(full)?.iter().enumerate() {
        let col = index + 1;
        let split = match (
            calibration.contains(signature),
            prediction.contains(signature),
        ) {
            (true, false) => "calibration",
            (false, true) => "prediction",
            _ => "",
        };
        let spectrum = full[2..]
            .iter()
            .map(|row| signal(&row[col]))
            .collect::<Result<_>>()?;
        let moisture = number(&full[1][col])?.to_string();
        rows.push(Row {
            id: format!("{id}_{col:05}"),
            meta: vec![
                format!("walnut_kernel_{col:05}"),
                if split.is_empty() {
                    "unknown".into()
                } else {
                    split.into()
                },
                split.into(),
                filename.into(),
            ],
            targets: vec![moisture],
            spectrum,
        });
    }
    Ok(Tables {
        axis,
        meta: vec![
            "sample_id",
            "split",
            "split_original",
            "manual_download_file",
        ],
        targets: vec!["moisture_content_percent"],
        rows,
    })
}

fn gastropods(outer: &mut Archive<'_>) -> Result<Tables> {
    let nested = member(outer, "Spec_RealDat.zip", 96 * MIB)?;
    let mut zip = archive(&nested)?;
    let files = entries(&mut zip, |path| {
        path.extension().is_some_and(|part| part == "txt")
    })?;
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    let mut grids = Vec::new();
    for (name, index) in files {
        let label = file_label(Path::new(&name))?;
        let codes: Vec<_> = label.split('_').collect();
        let [species, individual, state, region, size, ..] = codes.as_slice() else {
            return Err(invalid(format!(
                "Unexpected gastropod sample label {label}"
            )));
        };
        let (grid, spectrum) =
            one_signal(&name, &read_member(&mut zip, index, 2 * MIB)?, "processed")?;
        let (grid, spectrum) = super::sorted_spectrum(grid.into_iter().zip(spectrum).collect())?;
        axis.extend_from_slice(&grid);
        grids.push(grid);
        rows.push(Row {
            id: format!("gastropod_{label}"),
            meta: [label, species, individual, state, region, size]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            targets: vec![],
            spectrum,
        });
    }
    align_native_union(&mut axis, &mut rows, grids)?;
    Ok(Tables {
        axis,
        meta: vec![
            "source_sample_id",
            "species_code",
            "individual_id",
            "state",
            "body_region",
            "size_code",
        ],
        targets: vec![],
        rows,
    })
}

fn rar_members(
    archive: &mut Archive<'_>,
    name: &str,
    suffix: &str,
    max_members: usize,
    max_bytes: u64,
) -> Result<Vec<BrowserFile>> {
    let payload = member(archive, name, 96 * MIB)?;
    let mut rar = rar_reader::Archive::new(Cursor::new(payload)).map_err(invalid)?;
    let mut names = BTreeMap::new();
    for (index, entry) in rar.entries().iter().enumerate() {
        if !entry.is_file() {
            continue;
        }
        let path = entry.sanitized_path().map_err(invalid)?;
        if !path.to_ascii_lowercase().ends_with(suffix) {
            continue;
        }
        if entry.size > max_bytes
            || names.insert(path, index).is_some()
            || names.len() > max_members
        {
            return Err(invalid("Unexpected size or duplicate RAR member"));
        }
    }
    names
        .into_iter()
        .map(|(name, index)| {
            let bytes = rar.extract_to_vec(index).map_err(invalid)?;
            Ok(BrowserFile { name, bytes })
        })
        .collect()
}

fn rice(archive: &mut Archive<'_>, dimensions: Dimensions) -> Result<Tables> {
    let files = rar_members(
        archive,
        "data for publish.rar",
        "_reflectance_flag leaf.xlsx",
        6,
        32 * MIB,
    )?;
    if files.len() != 6 {
        return Err(invalid("Expected the six rice variety workbooks"));
    }
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    for file in files {
        let name = Path::new(&file.name)
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or_else(|| invalid("Missing rice workbook filename"))?;
        let variety = name
            .strip_suffix("_Reflectance_flag leaf.xlsx")
            .ok_or_else(|| invalid(format!("Unexpected rice workbook {name}")))?;
        let sheets = sheets(
            &file.bytes,
            name,
            &[],
            dimensions.bands + 1,
            dimensions.observations + 1,
        )?;
        let table = &sheets[0];
        let coordinates = table[1..]
            .iter()
            .enumerate()
            .map(|(row, cells)| {
                if cells[0] == "475.99S24942364" {
                    // The pinned release contains one malformed coordinate. Its
                    // position is checked against the common native grid.
                    axis.get(row)
                        .copied()
                        .filter(|&value: &f64| (value - 475.99).abs() < 0.001)
                        .ok_or_else(|| {
                            invalid("Rice source axis typo lacks a matching reference coordinate")
                        })
                } else {
                    number(&cells[0])
                }
            })
            .collect::<Result<Vec<_>>>()?;
        compare_axis(&mut axis, &coordinates)?;
        for (index, code) in table[0].iter().enumerate().skip(1) {
            if code.is_empty() {
                return Err(invalid("Missing rice sample label"));
            }
            let spectrum = table[1..]
                .iter()
                .map(|row| signal(&row[index]))
                .collect::<Result<_>>()?;
            rows.push(Row {
                id: format!("rice_leaf_{variety}_{code}"),
                meta: vec![variety.into(), code.clone(), name.into()],
                targets: vec![],
                spectrum,
            });
        }
    }
    Ok(Tables {
        axis,
        meta: vec!["variety", "source_sample_id", "source_member"],
        targets: vec![],
        rows,
    })
}

fn sea_cucumber(archive: &mut Archive<'_>, dimensions: Dimensions) -> Result<Tables> {
    let files = rar_members(
        archive,
        "representative original spectra.rar",
        ".dpt",
        dimensions.observations as usize,
        2 * MIB,
    )?;
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    for file in files {
        let path = Path::new(&file.name);
        let label = file_label(path)?;
        let class = parent_label(path)?;
        let (grid, spectrum) = if std::str::from_utf8(&file.bytes).is_ok() {
            let table = records(&file.bytes, ',', false)?;
            if table[0].len() != 2 {
                return Err(invalid("Expected two source spectrum columns"));
            }
            table
                .iter()
                .map(|row| Ok((number(&row[0])?, signal(&row[1])?)))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .unzip()
        } else {
            one_signal(&file.name, &file.bytes, "absorbance")?
        };
        if axis.is_empty() {
            axis = grid;
        } else if axis.len() != grid.len()
            || axis.iter().zip(grid).any(|(a, b)| (a - b).abs() > 1e-5)
        {
            return Err(invalid(format!(
                "Sea cucumber coordinate grid differs in {}",
                file.name
            )));
        }
        rows.push(Row {
            id: format!("sea_cucumber_{class}_{label}"),
            meta: vec![label.into(), class.into()],
            targets: vec![class.into()],
            spectrum,
        });
    }
    Ok(Tables {
        axis,
        meta: vec!["source_sample_id", "class_label"],
        targets: vec!["class"],
        rows,
    })
}

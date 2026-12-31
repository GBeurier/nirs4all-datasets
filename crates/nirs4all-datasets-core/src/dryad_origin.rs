// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source projections for the declared Dryad archives.

use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read};
use std::path::{Component, Path};

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{
    decode_xlsx_cells, open_bytes, XlsxCellValue, XlsxDecodeLimits, XLSX_CELLS_OPERATION,
    XLSX_CELLS_VERSION,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::{metadata, BrowserFile};
use crate::{Error, Result};

#[path = "dryad_extra.rs"]
mod extra;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
type TextRow = Vec<String>;

const MIB: u64 = 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 32_000;

#[derive(Clone, Copy)]
enum Recipe {
    Beetle(&'static str),
    Beech,
    Bird(&'static str),
    Drosophila,
    Frogs,
    Guava,
    Herbarium,
}

pub(crate) fn supports(id: &str) -> bool {
    recipe(id).is_some() || extra::supports(id)
}

fn recipe(id: &str) -> Option<Recipe> {
    Some(match id {
        "dryad_beetle_reflectance_manual" => Recipe::Beetle("1_Reflectancedata.csv"),
        "dryad_beetle_transmittance_top_manual" => Recipe::Beetle("2_Transmittancetopdata.csv"),
        "dryad_beetle_transmittance_ventral_manual" => {
            Recipe::Beetle("3_Transmittanceventraldata.csv")
        }
        "dryad_scarab_reflectance_firstbatch_manual" => {
            Recipe::Beetle("2_Reflectance_FirstBatch.csv")
        }
        "dryad_beech_leaf_second_derivative_nir_manual" => Recipe::Beech,
        "dryad_bird_nh_reflectance_manual" => Recipe::Bird("NHReflectance"),
        "dryad_bird_nn_reflectance_manual" => Recipe::Bird("NNReflectance"),
        "dryad_drosophila_spc_nir_manual" => Recipe::Drosophila,
        "dryad_frogs_spectraldata_reflectance_manual" => Recipe::Frogs,
        "dryad_guava_leaf_infestation_visnir_manual" => Recipe::Guava,
        "dryad_herbarium_resurvey_nirs_manual" => Recipe::Herbarium,
        _ => return None,
    })
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Dryad original: {message}"))
}

fn archive(bytes: &[u8]) -> Result<Archive<'_>> {
    let archive = ZipArchive::new(Cursor::new(bytes)).map_err(invalid)?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(invalid("Too many members in the Dryad release archive"));
    }
    Ok(archive)
}

fn entries(
    archive: &mut Archive<'_>,
    select: impl Fn(&Path) -> bool,
) -> Result<Vec<(String, usize)>> {
    let mut selected = BTreeMap::new();
    for index in 0..archive.len() {
        let file = archive.by_index(index).map_err(invalid)?;
        let name = file.name().map_err(invalid)?.into_owned();
        let path = Path::new(&name);
        if !file.is_file() || file.is_symlink() || !select(path) {
            continue;
        }
        if name.contains(['\\', ':'])
            || path
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(invalid("Unsafe archive member path"));
        }
        if path.components().any(|part| part.as_os_str() == "__MACOSX") {
            continue;
        }
        if selected.insert(name.to_owned(), index).is_some() {
            return Err(invalid(format!("Duplicate archive member {:?}", name)));
        }
    }
    Ok(selected.into_iter().collect())
}

fn member(archive: &mut Archive<'_>, name: &str, max_bytes: u64) -> Result<Vec<u8>> {
    let found = entries(archive, |path| {
        path.file_name().is_some_and(|file| file == name)
    })?;
    let [(_, index)] = found.as_slice() else {
        return Err(invalid(format!("Expected exactly one {name:?} member")));
    };
    read_member(archive, *index, max_bytes)
}

fn read_member(archive: &mut Archive<'_>, index: usize, max_bytes: u64) -> Result<Vec<u8>> {
    let file = archive.by_index(index).map_err(invalid)?;
    if file.size() > max_bytes {
        return Err(invalid(
            "Original archive member exceeds its recipe byte budget",
        ));
    }
    let size = file.size();
    let mut data = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut data)
        .map_err(invalid)?;
    if data.len() as u64 != size {
        return Err(invalid("Archive member size differs from its declaration"));
    }
    Ok(data)
}

fn records(bytes: &[u8], delimiter: char, header: bool) -> Result<Vec<TextRow>> {
    let text = std::str::from_utf8(bytes).map_err(invalid)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let records =
        read_delimited_records(text.as_bytes(), delimiter, header, None).map_err(invalid)?;
    let width = records.first().map_or(0, Vec::len);
    if width == 0 || records.iter().any(|row| row.len() != width) {
        return Err(invalid("Empty or irregular source table"));
    }
    Ok(records)
}

#[derive(Clone, Copy)]
struct Dimensions {
    observations: u64,
    bands: u64,
}

impl Dimensions {
    fn from_descriptor(descriptor: &Value) -> Result<Self> {
        let Some([source]) = descriptor["sources"].as_array().map(Vec::as_slice) else {
            return Err(invalid("Expected one declared source"));
        };
        let [Some(observations), Some(bands)] = [
            source["n_observations"].as_u64(),
            source["n_variables"].as_u64(),
        ] else {
            return Err(invalid("Missing declared dimensions"));
        };
        // This profile includes at most 2718 spectra and 11311 bands. A
        // small explicit margin also covers synthetic fixtures for this API.
        if !(1..=3000).contains(&observations)
            || !(2..=12000).contains(&bands)
            || observations * bands > 6_000_000
        {
            return Err(invalid("Invalid dimensions for the pinned Dryad archives"));
        }
        Ok(Self {
            observations,
            bands,
        })
    }
}

fn worksheet(
    bytes: &[u8],
    filename: &str,
    name: &str,
    dimensions: Dimensions,
) -> Result<Vec<TextRow>> {
    let book = decode_xlsx_cells(
        bytes,
        filename,
        XlsxDecodeLimits {
            max_decoded_file_bytes: 192 * MIB,
            decoded_allowance: 256 * MIB,
        },
    )
    .map_err(invalid)?;
    if book.operation != XLSX_CELLS_OPERATION || book.version != XLSX_CELLS_VERSION {
        return Err(invalid("Unsupported Formats worksheet contract"));
    }
    let sheet = book
        .sheets
        .iter()
        .find(|sheet| sheet.name == name)
        .ok_or_else(|| invalid(format!("Missing declared sheet in {filename}")))?;
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty worksheet"))?;
    if extent.width != dimensions.observations + 1 || extent.height != dimensions.bands + 1 {
        return Err(invalid(
            "Original worksheet dimensions differ from the descriptor",
        ));
    }
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let (row, column) = cell.position;
        let output = rows
            .get_mut(row as usize)
            .and_then(|row| row.get_mut(column as usize))
            .ok_or_else(|| {
                invalid("Workbook cell falls outside the declared worksheet dimensions")
            })?;
        *output = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(text)
            | XlsxCellValue::IntegerLexeme { token: text }
            | XlsxCellValue::Float64 { token: text, .. } => text.clone(),
            _ => {
                return Err(invalid(format!(
                    "Unexpected source cell kind in {filename}"
                )))
            }
        };
    }
    Ok(rows)
}

fn number(text: &str) -> Result<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| {
            invalid(format!(
                "Expected a finite coordinate or value, got {text:?}"
            ))
        })
}

fn signal(text: &str) -> Result<f64> {
    if text.trim().is_empty() || matches!(text, "NA" | "N/A" | "NaN" | "nan" | "#N/A") {
        Ok(f64::NAN)
    } else {
        number(text)
    }
}

fn decimal_comma(text: &str) -> String {
    text.replace(',', ".")
}

fn column(header: &[String], name: &str) -> Result<usize> {
    let mut matches = header.iter().enumerate().filter(|(_, key)| *key == name);
    match (matches.next(), matches.next()) {
        (Some((index, _)), None) => Ok(index),
        _ => Err(invalid(format!("Expected one original column {name:?}"))),
    }
}

struct Row {
    id: String,
    meta: TextRow,
    targets: TextRow,
    spectrum: Vec<f64>,
}

struct Tables {
    axis: Vec<f64>,
    meta: Vec<&'static str>,
    targets: Vec<&'static str>,
    rows: Vec<Row>,
}

fn transpose(
    matrix: &[TextRow],
    columns: Vec<usize>,
    width: usize,
    mut labels: impl FnMut(&str) -> Row,
    decimal: bool,
) -> Result<Vec<Row>> {
    let mut rows = Vec::with_capacity(columns.len());
    for index in columns {
        let label = &matrix[0][index];
        if label.trim().is_empty() {
            return Err(invalid("Missing source column identity"));
        }
        let mut row = labels(label);
        row.spectrum = Vec::with_capacity(width);
        for cells in &matrix[1..] {
            let text = &cells[index];
            let value = if decimal {
                signal(&decimal_comma(text))?
            } else {
                signal(text)?
            };
            row.spectrum.push(value);
        }
        rows.push(row);
    }
    Ok(rows)
}

fn beetle(id: &str, archive: &mut Archive<'_>, filename: &str) -> Result<Tables> {
    let matrix = records(&member(archive, filename, 24 * MIB)?, ',', true)?;
    if matrix[0][0] != "wl" {
        return Err(invalid("Unexpected Dryad beetle axis field"));
    }
    let axis = matrix[1..]
        .iter()
        .map(|cells| number(&cells[0]))
        .collect::<Result<Vec<_>>>()?;
    let rows = transpose(
        &matrix,
        (1..matrix[0].len()).collect(),
        axis.len(),
        |label| Row {
            id: format!("{id}_{label}"),
            meta: vec![label.into()],
            targets: vec![],
            spectrum: vec![],
        },
        false,
    )?;
    Ok(Tables {
        axis,
        meta: vec!["source_sample_id"],
        targets: vec![],
        rows,
    })
}

fn beech(archive: &mut Archive<'_>) -> Result<Tables> {
    let matrix = records(
        &member(archive, "Second_derivative_ANF.csv", 8 * MIB)?,
        ',',
        true,
    )?;
    let axis = matrix[0]
        .iter()
        .map(|cell| number(cell.strip_prefix('X').unwrap_or(cell)))
        .collect::<Result<_>>()?;
    let rows = matrix[1..]
        .iter()
        .enumerate()
        .map(|(index, cells)| {
            let index = index + 1;
            Ok(Row {
                id: format!("beech_leaf_{index:04}"),
                meta: vec![index.to_string()],
                targets: vec![],
                spectrum: cells
                    .iter()
                    .map(|cell| signal(cell))
                    .collect::<Result<_>>()?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Tables {
        axis,
        meta: vec!["source_row_index"],
        targets: vec![],
        rows,
    })
}

fn bird(archive: &mut Archive<'_>, name: &'static str, dimensions: Dimensions) -> Result<Tables> {
    let filename = "Final.BirdData.xlsx";
    let matrix = worksheet(
        &member(archive, filename, 96 * MIB)?,
        filename,
        name,
        dimensions,
    )?;
    let axis = matrix[1..]
        .iter()
        .map(|cells| Ok(number(&cells[0])? * 1000.0))
        .collect::<Result<Vec<_>>>()?;
    let rows = transpose(
        &matrix,
        (1..matrix[0].len()).collect(),
        axis.len(),
        |label| Row {
            id: format!("bird_{}_{label}", name.to_ascii_lowercase()),
            meta: vec![label.into(), name.into()],
            targets: vec![],
            spectrum: vec![],
        },
        false,
    )?;
    Ok(Tables {
        axis,
        meta: vec!["source_sample_id", "source_sheet"],
        targets: vec![],
        rows,
    })
}

fn guava(archive: &mut Archive<'_>) -> Result<Tables> {
    let nested = member(archive, "Dataset-Spectral.zip", 24 * MIB)?;
    let mut nested = self::archive(&nested)?;
    let matrix = records(
        &member(&mut nested, "Data-global.csv", 16 * MIB)?,
        ';',
        true,
    )?;
    let wavelength = column(&matrix[0], "Wavelength")?;
    let axis = matrix[1..]
        .iter()
        .map(|cells| number(&decimal_comma(&cells[wavelength])))
        .collect::<Result<Vec<_>>>()?;
    let indices: Vec<_> = matrix[0]
        .iter()
        .enumerate()
        .filter(|(_, name)| {
            (name.starts_with("Infested L") || name.starts_with("Uninfested L"))
                && name.contains("-R")
        })
        .map(|(index, _)| index)
        .collect();
    if indices.len() != 15 {
        return Err(invalid("Expected exactly fifteen guava replicate spectra"));
    }
    let rows = transpose(
        &matrix,
        indices,
        axis.len(),
        |label| {
            let class = if label.starts_with("Uninfested") {
                "uninfested".into()
            } else {
                label
                    .split('-')
                    .next()
                    .unwrap_or_default()
                    .to_lowercase()
                    .replace(' ', "_")
            };
            Row {
                id: format!("guava_leaf_{}", label.replace([' ', '-'], "_")),
                meta: vec![label.into()],
                targets: vec![class],
                spectrum: vec![],
            }
        },
        true,
    )?;
    Ok(Tables {
        axis,
        meta: vec!["source_sample_id"],
        targets: vec!["infestation_status"],
        rows,
    })
}

fn frogs(archive: &mut Archive<'_>) -> Result<Tables> {
    let matrix = records(&member(archive, "spectraldata.csv", 8 * MIB)?, ',', true)?;
    let indices = ["species", "NIR", "type", "treatment"].map(|name| column(&matrix[0], name));
    let [Ok(species), Ok(nir), Ok(kind), Ok(treatment)] = indices else {
        return Err(invalid("Missing or repeated frog spectral identity field"));
    };
    let wavelength = column(&matrix[0], "wl")?;
    let reflectance = column(&matrix[0], "refl")?;
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for row in &matrix[1..] {
        let key = [species, nir, kind, treatment].map(|index| row[index].as_str());
        if key.iter().any(|label| label.is_empty()) {
            return Err(invalid("Missing frog spectral identity"));
        }
        groups
            .entry(key)
            .or_default()
            .push((number(&row[wavelength])?, signal(&row[reflectance])?));
    }
    let mut axis = Vec::new();
    let mut grids = Vec::with_capacity(groups.len());
    let mut rows = Vec::with_capacity(groups.len());
    for (group, spectrum) in groups {
        let (x, y) = sorted_spectrum(spectrum)?;
        axis.extend_from_slice(&x);
        grids.push(x);
        let mut meta = group.map(String::from).to_vec();
        meta.push("mean_reflectance".into());
        rows.push(Row {
            id: format!("frogs_{}", group.join("_")),
            meta,
            targets: vec![],
            spectrum: y,
        });
    }
    align_native_union(&mut axis, &mut rows, grids)?;
    Ok(Tables {
        axis,
        meta: vec![
            "species",
            "nir_class",
            "type",
            "treatment",
            "source_statistic",
        ],
        targets: vec![],
        rows,
    })
}

fn sorted_spectrum(mut points: Vec<(f64, f64)>) -> Result<(Vec<f64>, Vec<f64>)> {
    points.sort_by(|(left, _), (right, _)| left.total_cmp(right));
    if points.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err(invalid("Repeated wavelength in the same spectrum"));
    }
    Ok(points.into_iter().unzip())
}

fn align_native_union(axis: &mut Vec<f64>, rows: &mut [Row], grids: Vec<Vec<f64>>) -> Result<()> {
    axis.sort_by(f64::total_cmp);
    axis.dedup();
    // A coordinate absent in an individual observation remains missing.
    for (row, grid) in rows.iter_mut().zip(grids) {
        let mut aligned = vec![f64::NAN; axis.len()];
        for (point, value) in grid.into_iter().zip(&row.spectrum) {
            let index = axis
                .binary_search_by(|probe| probe.total_cmp(&point))
                .map_err(|_| invalid("Coordinate missing from native union"))?;
            aligned[index] = *value;
        }
        row.spectrum = aligned;
    }
    Ok(())
}

fn compare_axis(expected: &mut Vec<f64>, axis: &[f64]) -> Result<()> {
    if expected.is_empty() {
        expected.extend_from_slice(axis);
    } else if expected != axis {
        return Err(invalid("Source observations disagree on the native axis"));
    }
    Ok(())
}

fn file_label(path: &Path) -> Result<&str> {
    path.file_stem()
        .and_then(|part| part.to_str())
        .ok_or_else(|| invalid("Missing source file label"))
}

fn parent_label(path: &Path) -> Result<&str> {
    path.parent()
        .and_then(Path::file_name)
        .and_then(|part| part.to_str())
        .ok_or_else(|| invalid("Missing source folder label"))
}

fn one_signal(name: &str, bytes: &[u8], signal: &str) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut records = open_bytes(name, bytes).map_err(invalid)?;
    if records.len() != 1 {
        return Err(invalid(format!("{name}: expected one decoded spectrum")));
    }
    let record = records
        .pop()
        .ok_or_else(|| invalid("Missing decoded spectrum"))?;
    let mut channels = record.signals;
    let channel = channels
        .remove(signal)
        .ok_or_else(|| invalid(format!("{name}: missing decoded {signal:?} channel")))?;
    if channel.dims != ["x"] || channel.axis.unit != "nm" {
        return Err(invalid(format!("{name}: expected a single nanometre axis")));
    }
    Ok((channel.axis.values, channel.values))
}

fn nested_spectra(
    archive: &mut Archive<'_>,
    recipe: Recipe,
    dimensions: Dimensions,
) -> Result<Tables> {
    let (container, suffix) = match recipe {
        Recipe::Drosophila => ("NIRS.zip", "spc"),
        Recipe::Herbarium => ("Kuehn_et_al._Resurvey_-_JEcol_Open_Data.zip", "dpt"),
        _ => unreachable!(),
    };
    let nested = member(archive, container, 192 * MIB)?;
    let mut nested = self::archive(&nested)?;
    let selected = entries(&mut nested, |path| {
        path.extension().is_some_and(|ext| ext == suffix)
    })?;
    if selected.len() as u64 != dimensions.observations {
        return Err(invalid(
            "Original spectrum count differs from the descriptor",
        ));
    }
    let mut axis = Vec::new();
    let mut rows = Vec::with_capacity(selected.len());
    for (name, index) in selected {
        let path = Path::new(&name);
        let label = file_label(path)?;
        let bytes = read_member(&mut nested, index, dimensions.bands * 128 + 32 * 1024)?;
        let row = match recipe {
            Recipe::Drosophila => {
                let (grid, spectrum) = one_signal(&name, &bytes, "absorbance")?;
                if axis.is_empty() {
                    axis = grid;
                } else if grid.len() != axis.len()
                    || grid.iter().zip(&axis).any(|(a, b)| (a - b).abs() > 1e-5)
                {
                    return Err(invalid(format!("{name}: Drosophila axis changed")));
                }
                Row {
                    id: format!("drosophila_{label}"),
                    meta: vec![
                        label.into(),
                        parent_label(path)?.into(),
                        name.clone(),
                        "nirs4all_formats::readers::galactic_spc".into(),
                        "galactic-spc".into(),
                        "absorbance".into(),
                        label.trim_end_matches(|c: char| c.is_ascii_digit()).into(),
                    ],
                    targets: vec![],
                    spectrum,
                }
            }
            Recipe::Herbarium => {
                let data = records(&bytes, '\t', false)?;
                if data[0].len() != 2 {
                    return Err(invalid(format!(
                        "{name}: expected wavelength and signal columns"
                    )));
                }
                let (grid, spectrum): (Vec<_>, Vec<_>) = data
                    .iter()
                    .map(|cells| Ok((number(&cells[0])?, signal(&cells[1])?)))
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .unzip();
                compare_axis(&mut axis, &grid)?;
                let subset = parent_label(path)?;
                Row {
                    id: format!("herbarium_{subset}_{label}"),
                    meta: vec![label.into(), subset.into(), name.clone()],
                    targets: vec![],
                    spectrum,
                }
            }
            _ => unreachable!(),
        };
        rows.push(row);
    }
    let (meta, targets) = match recipe {
        Recipe::Drosophila => (
            vec![
                "source_sample_id",
                "source_folder",
                "source_member",
                "format_reader",
                "format_name",
                "signal_type",
                "sample_group_code",
            ],
            vec![],
        ),
        Recipe::Herbarium => (
            vec!["source_sample_id", "source_subset", "source_member"],
            vec![],
        ),
        _ => unreachable!(),
    };
    Ok(Tables {
        axis,
        meta,
        targets,
        rows,
    })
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

fn standard_tables(id: &str, tables: Tables, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = match descriptor["sources"].as_array().map(Vec::as_slice) {
        Some([source]) if source["source_id"] == "X" => source,
        _ => return Err(invalid("Expected the declared single spectral source")),
    };
    let [Some(a), Some(b)] = [source["axis_min"].as_f64(), source["axis_max"].as_f64()] else {
        return Err(invalid("Missing declared spectral bounds"));
    };
    let close =
        |expected: f64, actual: f64| (expected - actual).abs() <= 1e-8 * expected.abs().max(1.0);
    if !matches!(
        (tables.axis.first(), tables.axis.last()),
        (Some(&first), Some(&last)) if close(a.min(b), first.min(last)) && close(a.max(b), first.max(last))
    ) || !(tables.axis.windows(2).all(|pair| pair[0] < pair[1])
        || tables.axis.windows(2).all(|pair| pair[0] > pair[1]))
        || source["n_variables"].as_u64() != Some(tables.axis.len() as u64)
        || source["n_observations"].as_u64() != Some(tables.rows.len() as u64)
    {
        return Err(invalid(
            "Native axes or observations differ from the descriptor",
        ));
    }
    let variables = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared variables"))?;
    let declared_targets = variables
        .iter()
        .filter(|variable| variable["role"] == "target")
        .map(|variable| variable["name"].as_str());
    let identity = &metadata()["standard_contracts"][id];
    let sample_columns = identity["columns"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared sample identity contract"))?;
    if !declared_targets.eq(tables.targets.iter().copied().map(Some))
        || (descriptor["ids"]["sample_id_available"] == true) == sample_columns.is_empty()
        || !sample_columns.iter().all(|column| {
            column
                .as_str()
                .is_some_and(|name| tables.meta.contains(&name))
        })
    {
        return Err(invalid(
            "Native target or sample columns differ from the descriptor",
        ));
    }

    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    x.write_record(
        std::iter::once("observation_id".into()).chain(tables.axis.iter().map(f64::to_string)),
    )
    .map_err(invalid)?;
    m.write_record(std::iter::once("observation_id").chain(tables.meta.iter().copied()))
        .map_err(invalid)?;
    if !tables.targets.is_empty() {
        y.write_record(std::iter::once("observation_id").chain(tables.targets.iter().copied()))
            .map_err(invalid)?;
    }
    let mut ids = HashSet::new();
    for row in tables.rows {
        if row.id.trim().is_empty()
            || !ids.insert(row.id.clone())
            || row.spectrum.len() != tables.axis.len()
            || !row.spectrum.iter().any(|value| value.is_finite())
            || row.spectrum.iter().any(|value| value.is_infinite())
        {
            return Err(invalid(
                "Missing or duplicate identity, or invalid spectral row",
            ));
        }
        x.write_record(
            std::iter::once(row.id.clone()).chain(row.spectrum.into_iter().map(|value| {
                if value.is_nan() {
                    String::new()
                } else {
                    value.to_string()
                }
            })),
        )
        .map_err(invalid)?;
        m.write_record(std::iter::once(row.id.as_str()).chain(row.meta.iter().map(String::as_str)))
            .map_err(invalid)?;
        if !tables.targets.is_empty() {
            y.write_record(std::iter::once(row.id).chain(row.targets))
                .map_err(invalid)?;
        }
    }
    let mut output_files = vec![output(x, "X.csv")?, output(m, "M.csv")?];
    if !tables.targets.is_empty() {
        output_files.push(output(y, "Y.csv")?);
    }
    Ok(output_files)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let recipe = recipe(id);
    if recipe.is_none() && !extra::supports(id) {
        return Err(invalid(format!("No native recipe for {id}")));
    }
    let name = metadata()["original_manifests"][id]["files"][0]["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared archive"))?;
    let [file] = files else {
        return Err(invalid("Expected exactly one Dryad archive"));
    };
    if file.name != name {
        return Err(invalid(format!("Expected original archive {name:?}")));
    }
    let dimensions = Dimensions::from_descriptor(descriptor)?;
    let mut archive = archive(&file.bytes)?;
    let Some(recipe) = recipe else {
        return extra::project(id, &mut archive, descriptor, dimensions);
    };
    let tables = match recipe {
        Recipe::Beetle(filename) => beetle(id, &mut archive, filename),
        Recipe::Beech => beech(&mut archive),
        Recipe::Bird(name) => bird(&mut archive, name, dimensions),
        Recipe::Drosophila | Recipe::Herbarium => nested_spectra(&mut archive, recipe, dimensions),
        Recipe::Frogs => frogs(&mut archive),
        Recipe::Guava => guava(&mut archive),
    }?;
    standard_tables(id, tables, descriptor)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use serde_json::json;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    use super::*;

    fn zip(parts: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, value) in parts {
            archive
                .start_file(*name, SimpleFileOptions::default())
                .unwrap();
            archive.write_all(value).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }

    fn descriptor(axis_min: u64, axis_max: u64) -> Value {
        json!({
            "sources": [{
                "source_id": "X",
                "axis_min": axis_min,
                "axis_max": axis_max,
                "n_variables": 2,
                "n_observations": 2
            }],
            "ids": {"sample_id_available": true},
            "variables": []
        })
    }

    fn original(id: &str, bytes: Vec<u8>) -> BrowserFile {
        BrowserFile {
            name: metadata()["original_manifests"][id]["files"][0]["name"]
                .as_str()
                .unwrap()
                .into(),
            bytes,
        }
    }

    #[test]
    fn beetle_projects_archive_columns_as_observations() {
        let id = "dryad_beetle_reflectance_manual";
        let bytes = zip(&[("Data/1_Reflectancedata.csv", b"wl,b,a\n400,1,2\n401,3,4\n")]);
        let tables = project(id, &[original(id, bytes)], &descriptor(400, 401)).unwrap();
        assert_eq!(
            tables[0].bytes,
            b"observation_id;400;401\ndryad_beetle_reflectance_manual_b;1;3\ndryad_beetle_reflectance_manual_a;2;4\n"
        );
        assert_eq!(
            tables[1].bytes,
            b"observation_id;source_sample_id\ndryad_beetle_reflectance_manual_b;b\ndryad_beetle_reflectance_manual_a;a\n"
        );
    }

    #[test]
    fn drosophila_preserves_the_group_code_as_metadata() {
        let id = "dryad_drosophila_spc_nir_manual";
        // A little-endian Galactic SPC header, one subheader and two f32 bands.
        let mut spc = [0; 552];
        spc[1] = 0x4b;
        spc[3] = 0x80;
        spc[4..8].copy_from_slice(&2_i32.to_le_bytes());
        spc[8..16].copy_from_slice(&400_f64.to_le_bytes());
        spc[16..24].copy_from_slice(&401_f64.to_le_bytes());
        spc[24..28].copy_from_slice(&1_i32.to_le_bytes());
        spc[28] = 3; // nm
        spc[29] = 2; // absorbance
        spc[544..548].copy_from_slice(&0.25_f32.to_le_bytes());
        spc[548..552].copy_from_slice(&0.5_f32.to_le_bytes());
        let spectra = zip(&[("Data/groupA01.spc", &spc), ("Data/groupB01.spc", &spc)]);
        let package = zip(&[("NIRS.zip", &spectra)]);
        let mut descriptor = descriptor(400, 401);
        descriptor["variables"] =
            json!([{"name":"sample_group_code","role":"metadata","type":"categorical"}]);
        let files = project(id, &[original(id, package)], &descriptor).unwrap();
        assert_eq!(
            files[0].bytes,
            b"observation_id;400;401\ndrosophila_groupA01;0.25;0.5\ndrosophila_groupB01;0.25;0.5\n"
        );
        assert_eq!(
            files[1].bytes,
            b"observation_id;source_sample_id;source_folder;source_member;format_reader;format_name;signal_type;sample_group_code\ndrosophila_groupA01;groupA01;Data;Data/groupA01.spc;nirs4all_formats::readers::galactic_spc;galactic-spc;absorbance;groupA\ndrosophila_groupB01;groupB01;Data;Data/groupB01.spc;nirs4all_formats::readers::galactic_spc;galactic-spc;absorbance;groupB\n"
        );
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn bird_selects_the_typed_worksheet_and_converts_micrometres() {
        let id = "dryad_bird_nh_reflectance_manual";
        let workbook = zip(&[
            ("[Content_Types].xml", br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#),
            ("_rels/.rels", br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#),
            ("xl/workbook.xml", br#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="NHReflectance" sheetId="1" r:id="rId1"/></sheets></workbook>"#),
            ("xl/_rels/workbook.xml.rels", br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#),
            ("xl/worksheets/sheet1.xml", br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
                <row r="1"><c r="A1" t="inlineStr"><is><t>um</t></is></c><c r="B1"><v>15</v></c><c r="C1"><v>16</v></c></row>
                <row r="2"><c r="A2"><v>0.3</v></c><c r="B2"><v>1</v></c><c r="C2"><v>2</v></c></row>
                <row r="3"><c r="A3"><v>0.4</v></c><c r="B3"><v>3</v></c><c r="C3"><v>4</v></c></row>
            </sheetData></worksheet>"#),
        ]);
        let original = original(id, zip(&[("Final.BirdData.xlsx", &workbook)]));
        let result = project(id, &[original], &descriptor(300, 400)).unwrap();
        assert_eq!(
            result[0].bytes,
            b"observation_id;300;400\nbird_nhreflectance_15;1;3\nbird_nhreflectance_16;2;4\n"
        );
        assert_eq!(
            result[1].bytes,
            b"observation_id;source_sample_id;source_sheet\nbird_nhreflectance_15;15;NHReflectance\nbird_nhreflectance_16;16;NHReflectance\n"
        );
    }

    #[test]
    fn rejects_irregular_member_and_duplicate_member_selection() {
        let id = "dryad_beetle_reflectance_manual";
        let malformed = zip(&[("1_Reflectancedata.csv", b"wl,b,a\n400,1\n401,3,4\n")]);
        let error = project(id, &[original(id, malformed)], &descriptor(400, 401)).unwrap_err();
        assert!(error.to_string().contains("irregular"));

        let duplicate = zip(&[
            ("first/1_Reflectancedata.csv", b"wl,b,a\n400,1,2\n401,3,4\n"),
            (
                "second/1_Reflectancedata.csv",
                b"wl,b,a\n400,1,2\n401,3,4\n",
            ),
        ]);
        let error = project(id, &[original(id, duplicate)], &descriptor(400, 401)).unwrap_err();
        assert!(error.to_string().contains("Expected exactly one"));

        let oversized = zip(&[("member.csv", b"0123456789")]);
        let mut archive = archive(&oversized).unwrap();
        let error = member(&mut archive, "member.csv", 9).unwrap_err();
        assert!(error.to_string().contains("byte budget"));
    }
}

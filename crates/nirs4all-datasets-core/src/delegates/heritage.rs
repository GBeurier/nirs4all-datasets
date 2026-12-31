// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Curated source projections for spectroscopy, materials, vegetation and images.

use super::{invalid, Block, BrowserFile, Result};
use calamine::{Data, Range, Reader, Xlsx};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use zip::ZipArchive;

mod images;
mod materials;
mod spectroscopy;
mod vegetation;

// Keep the advertised route set and execution dispatch identical.
type Project = fn(&[BrowserFile]) -> Result<Vec<Block>>;

fn reader(id: &str) -> Option<Project> {
    Some(match id {
        "bath_hydrogel_ftir" => spectroscopy::hydrogel,
        "interface_condensation_ftir" => spectroscopy::interfaces,
        "rhenium_alloys_raman" => spectroscopy::rhenium,
        "polyoxometalate_raman" => spectroscopy::polyoxometalates,
        "mxene_rhodium_raman" => spectroscopy::mxenes,
        "plastic_lif_nir" => spectroscopy::plastics,
        "acetylated_pine" => spectroscopy::wood,
        "palladium_titania_ftir" => spectroscopy::palladium,
        "epfl_lab_ftir" => spectroscopy::epfl,
        "gold_titania_modulation" => materials::oxidation,
        "sorption_material_atr" => materials::sorption,
        "bath_nanohelix_linear" => materials::nanohelix,
        "calcium_polymorph_points" => materials::calcium,
        "aramo_native_spectra" => materials::aramo,
        "rampi_annotated_maps" => materials::rampi,
        "tighza_raman_row_means" => images::tighza,
        "fityk_sers_fingerprints" => materials::fityk,
        "dom_plant_residues" => vegetation::dom,
        "brazil_gap_species" => vegetation::brazil,
        "knotweed_uvc_atr" => vegetation::knotweed,
        "munsell_color_chips" => vegetation::munsell,
        "cryptogam_mask_means" => images::cryptogams,
        "sodankyla_snow_mosaics" => images::snow,
        _ => return None,
    })
}

pub(super) fn supports(id: &str) -> bool {
    reader(id).is_some()
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    reader(id).ok_or_else(|| invalid(format!("Unknown source projection {id}")))?(files)
}

pub(super) fn check(test: bool, message: impl ToString) -> Result<()> {
    if test {
        Ok(())
    } else {
        Err(invalid(message))
    }
}

pub(super) fn count(files: &[BrowserFile], expected: usize) -> Result<()> {
    check(
        files.len() == expected,
        format!("Expected {expected} original resources"),
    )
}

fn digest(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

fn stem(name: &str) -> Result<&str> {
    std::path::Path::new(name)
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(|| invalid(format!("Missing source filename in {name}")))
}

pub(super) fn text(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes).map_err(invalid)
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

pub(super) fn number(value: &str) -> Result<f64> {
    value
        .trim()
        .parse::<f64>()
        .map_err(|_| invalid(format!("Invalid number {value:?}")))
}

pub(super) fn missing(value: &str) -> bool {
    matches!(
        value,
        "" | "#N/A"
            | "#N/A N/A"
            | "#NA"
            | "-1.#IND"
            | "-1.#QNAN"
            | "-NaN"
            | "-nan"
            | "1.#IND"
            | "1.#QNAN"
            | "<NA>"
            | "N/A"
            | "NA"
            | "NULL"
            | "NaN"
            | "None"
            | "n/a"
            | "nan"
            | "null"
    )
}

pub(super) fn records(data: &[u8], delimiter: u8) -> Result<Vec<csv::StringRecord>> {
    csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(data)
        .records()
        .collect::<std::result::Result<_, _>>()
        .map_err(invalid)
}

pub(super) fn csv_cell(row: &csv::StringRecord, column: usize) -> Result<&str> {
    row.get(column)
        .ok_or_else(|| invalid(format!("Missing table column {}", column + 1)))
}

pub(super) fn csv_col(header: &csv::StringRecord, name: &str) -> Result<usize> {
    header
        .iter()
        .position(|v| v == name)
        .ok_or_else(|| invalid(format!("Missing column {name}")))
}

pub(super) fn csv_head(
    rows: &[csv::StringRecord],
) -> Result<(&csv::StringRecord, &[csv::StringRecord])> {
    rows.split_first()
        .ok_or_else(|| invalid("Empty source table"))
}

pub(super) fn numeric_text(data: &[u8], delimiter: Option<char>) -> Result<Vec<Vec<f64>>> {
    text(data)?
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .map(|line| match delimiter {
            Some(delimiter) => line.split(delimiter).map(number).collect(),
            None => line.split_whitespace().map(number).collect(),
        })
        .collect()
}

pub(super) fn numeric_col(rows: &[Vec<f64>], column: usize) -> Result<Vec<f64>> {
    rows.iter()
        .map(|row| {
            row.get(column)
                .copied()
                .ok_or_else(|| invalid("Incomplete numeric row"))
        })
        .collect()
}

pub(super) type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
pub(super) type Book<'a> = Xlsx<Cursor<&'a [u8]>>;
pub(super) type Sheet = Range<Data>;

pub(super) fn zip(file: &BrowserFile) -> Result<Archive<'_>> {
    let archive = ZipArchive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)?;
    for name in archive.file_names() {
        name.map_err(invalid)?;
    }
    Ok(archive)
}

pub(super) fn member(archive: &mut Archive<'_>, name: &str) -> Result<Vec<u8>> {
    let mut entry = archive.by_name(name).map_err(invalid)?;
    check(!entry.is_dir(), format!("Expected archive file {name}"))?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).map_err(invalid)?;
    Ok(bytes)
}

pub(super) fn names(archive: &Archive<'_>, predicate: impl Fn(&str) -> bool) -> Vec<String> {
    let mut members: Vec<_> = archive
        .file_names()
        .map(|name| name.expect("validated archive member name"))
        .filter(|name| predicate(name))
        .map(|name| name.into_owned())
        .collect();
    members.sort_unstable();
    members
}

pub(super) fn workbook(bytes: &[u8]) -> Result<Book<'_>> {
    Xlsx::new(Cursor::new(bytes)).map_err(invalid)
}

pub(super) fn sheet(book: &mut Book<'_>, name: &str) -> Result<Sheet> {
    book.worksheet_range(name).map_err(invalid)
}

pub(super) fn first_sheet(book: &mut Book<'_>) -> Result<Sheet> {
    book.worksheet_range_at(0)
        .ok_or_else(|| invalid("Missing worksheet"))?
        .map_err(invalid)
}

pub(super) fn dimensions(sheet: &Sheet) -> (usize, usize) {
    sheet
        .end()
        .map_or((0, 0), |(row, col)| (row as usize + 1, col as usize + 1))
}

pub(super) fn cell(sheet: &Sheet, row: usize, col: usize) -> &Data {
    sheet
        .get_value((row as u32, col as u32))
        .unwrap_or(&Data::Empty)
}

pub(super) fn label(sheet: &Sheet, row: usize, col: usize) -> &str {
    match cell(sheet, row, col) {
        Data::String(value) => value,
        _ => "",
    }
}

pub(super) fn scalar(sheet: &Sheet, row: usize, col: usize) -> Result<f64> {
    match cell(sheet, row, col) {
        Data::Int(value) => Ok(*value as f64),
        Data::Float(value) => Ok(*value),
        Data::String(value) => number(value),
        _ => Err(invalid(format!(
            "Missing numeric cell at row {}, column {}",
            row + 1,
            col + 1
        ))),
    }
}

pub(super) fn column(sheet: &Sheet, rows: std::ops::Range<usize>, col: usize) -> Result<Vec<f64>> {
    rows.map(|row| scalar(sheet, row, col)).collect()
}

pub(super) fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|value| value.to_bits()).collect()
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite())
}

pub(super) fn monotone(values: &[f64]) -> bool {
    values.windows(2).all(|pair| pair[0] < pair[1])
        || values.windows(2).all(|pair| pair[0] > pair[1])
}

struct Spectra {
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    labels: Vec<Vec<String>>,
}

impl Spectra {
    fn new(axis: Vec<f64>) -> Self {
        Self {
            axis,
            x: Vec::new(),
            labels: Vec::new(),
        }
    }

    fn push(&mut self, signal: Vec<f64>, labels: Vec<String>) {
        self.x.push(signal);
        self.labels.push(labels);
    }

    fn finish(
        self,
        name: impl Into<String>,
        fields: &[&str],
        target: Option<&str>,
    ) -> Result<Block> {
        check(
            self.axis.len() > 1 && finite(&self.axis) && monotone(&self.axis),
            "Invalid or unordered spectral axis",
        )?;
        check(
            !self.x.is_empty()
                && self
                    .x
                    .iter()
                    .all(|row| row.len() == self.axis.len() && finite(row)),
            "Invalid spectral matrix",
        )?;
        check(
            fields.first() == Some(&"observation_id") && self.labels.len() == self.x.len(),
            "Missing observation identity",
        )?;
        let mut columns: Vec<_> = fields
            .iter()
            .map(|field| (field.to_string(), Vec::with_capacity(self.labels.len())))
            .collect();
        for row in self.labels {
            check(row.len() == fields.len(), "Incomplete observation metadata")?;
            for ((_, column), value) in columns.iter_mut().zip(row) {
                column.push(value);
            }
        }
        let mut ids = HashSet::new();
        check(
            columns[0]
                .1
                .iter()
                .all(|id| !id.is_empty() && ids.insert(id)),
            "Duplicate or empty observation identifier",
        )?;
        let (targets, metadata) = columns
            .into_iter()
            .partition(|(field, _)| Some(field.as_str()) == target);
        Ok(Block {
            name: name.into(),
            axis: self.axis,
            x: self.x,
            metadata,
            targets,
        })
    }
}

#[derive(Default)]
struct Grids {
    order: Vec<Spectra>,
    indexes: HashMap<Vec<u64>, usize>,
}

impl Grids {
    fn push(&mut self, axis: &[f64], signal: Vec<f64>, labels: Vec<String>) {
        let index = *self.indexes.entry(bits(axis)).or_insert_with(|| {
            let index = self.order.len();
            self.order.push(Spectra::new(axis.to_vec()));
            index
        });
        self.order[index].push(signal, labels);
    }

    fn counts(&self) -> Vec<usize> {
        self.order.iter().map(|grid| grid.x.len()).collect()
    }

    fn finish(
        self,
        prefix: &str,
        always_number: bool,
        fields: &[&str],
        target: Option<&str>,
    ) -> Result<Vec<Block>> {
        let numbered = always_number || self.order.len() > 1;
        self.order
            .into_iter()
            .enumerate()
            .map(|(index, grid)| {
                let name = if numbered {
                    format!("{prefix}_{}", index + 1)
                } else {
                    prefix.to_owned()
                };
                grid.finish(name, fields, target)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grids_keep_first_seen_order_and_a_separate_target() {
        let mut grids = Grids::default();
        grids.push(
            &[800.0, 400.0],
            vec![1.0, 2.0],
            vec!["a".into(), "x".into()],
        );
        grids.push(
            &[800.0, 500.0],
            vec![3.0, 4.0],
            vec!["b".into(), "y".into()],
        );
        grids.push(
            &[800.0, 400.0],
            vec![5.0, 6.0],
            vec!["c".into(), "z".into()],
        );
        let result = grids
            .finish("atr", false, &["observation_id", "label"], Some("label"))
            .unwrap();
        assert_eq!(result[0].name, "atr_1");
        assert_eq!(result[0].axis, [800.0, 400.0]);
        assert_eq!(result[0].metadata[0].1, ["a", "c"]);
        assert_eq!(result[0].targets[0].1, ["x", "z"]);
        assert_eq!(result[1].x[0], [3.0, 4.0]);
    }
}

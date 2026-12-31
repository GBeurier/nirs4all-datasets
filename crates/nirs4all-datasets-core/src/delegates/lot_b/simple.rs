// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::lot_c::tables::load_numeric;
use super::*;
use nirs4all_formats::{read_arrays, ArrayValues, FileArray};
use std::path::Path;

#[derive(Default)]
struct Average {
    sum: f64,
    compensation: f64,
    count: usize,
}

impl Average {
    fn push(&mut self, value: f64) {
        if !value.is_nan() {
            let term = value - self.compensation;
            let sum = self.sum + term;
            self.compensation = (sum - self.sum) - term;
            self.sum = sum;
            self.count += 1;
        }
    }

    fn mean(&self) -> f64 {
        self.sum / self.count as f64
    }

    fn text(&self) -> String {
        if self.count > 0 {
            self.mean().to_string()
        } else {
            String::new()
        }
    }
}

pub(super) fn gas(files: &[BrowserFile]) -> Result<Vec<Block>> {
    files
        .iter()
        .map(|file| {
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .delimiter(b'\t')
                .from_reader(file.bytes.as_slice());
            let mut pairs = Vec::new();
            let mut conditions = [Average::default(), Average::default()];
            let mut total = 0;
            let mut width = 0;
            let value = |text: &str| {
                if text == "--" {
                    Ok(f64::NAN)
                } else {
                    numeric(text)
                }
            };
            for row in reader.records() {
                let row = row.map_err(invalid)?;
                width = row.len();
                if !matches!(width, 2 | 4) {
                    return Err(invalid("Unexpected gas export columns"));
                }
                total += 1;
                let coordinate = value(&row[0])?;
                let measurement = value(&row[1])?;
                if !coordinate.is_nan() && !measurement.is_nan() {
                    pairs.push((coordinate, measurement));
                    for (field, average) in row.iter().skip(2).zip(&mut conditions) {
                        average.push(value(field)?);
                    }
                }
            }
            let rows = pairs.len();
            pairs.sort_by(|(a, _), (b, _)| a.total_cmp(b));
            let mut axis = Vec::new();
            let mut x = Vec::new();
            for group in pairs.chunk_by(|(a, _), (b, _)| a == b) {
                let mut average = Average::default();
                for (_, value) in group {
                    average.push(*value);
                }
                axis.push(group[0].0);
                x.push(average.mean());
            }
            if axis.len() < 1000 || axis[0] <= 7000.0 || axis[axis.len() - 1] >= 9000.0 {
                return Err(invalid("Unexpected original gas wavenumber range"));
            }
            let mut metadata = vec![
                ("source_file".into(), vec![file.name.clone()]),
                ("selected_points".into(), vec![rows.to_string()]),
                ("unusable_pairs".into(), vec![(total - rows).to_string()]),
                (
                    "replicates_averaged".into(),
                    vec![(rows - axis.len()).to_string()],
                ),
            ];
            if width == 4 {
                metadata.push(("pressure_Torr_mean".into(), vec![conditions[0].text()]));
                metadata.push(("temperature_C_mean".into(), vec![conditions[1].text()]));
            }
            block(&file.name, axis, vec![x], metadata, None, &[])
        })
        .collect()
}

pub(super) fn clinical_csv(file: &BrowserFile) -> Result<Vec<Block>> {
    let table = read_table(&file.bytes, b',', 0, false, false)?;
    let image = table.column("img_id")?;
    let diagnosis = table.column("diagnosis")?;
    let label = table.column("label")?;
    let mut groups = HashMap::new();
    let mut image_group = Vec::new();
    for row in &table.rows {
        let index = groups.len() + 1;
        let (previous, code) = groups
            .entry(&row[image])
            .or_insert((&row[diagnosis], index));
        if row[image].is_empty() || *previous != &row[diagnosis] {
            return Err(invalid(
                "Original image key missing or has incompatible classes",
            ));
        }
        image_group.push(code.to_string());
    }
    let mut metadata = table.columns([diagnosis, label]);
    metadata.push(("image_group".into(), image_group));
    let (axis, x) = spectra(&table, 3, table.headers.len(), "")?;
    Ok(vec![block(
        "clinical_csv",
        axis,
        x,
        metadata,
        None,
        &["diagnosis", "label"],
    )?])
}

fn mat_numbers(array: FileArray) -> Result<Vec<f64>> {
    match array.values.map_err(invalid)? {
        ArrayValues::Numbers(values) => Ok(values.values),
        _ => Err(invalid("Expected an original numeric MAT array")),
    }
}

fn mat_labels(array: FileArray) -> Result<Vec<String>> {
    match array.values.map_err(invalid)? {
        ArrayValues::Numbers(values) => Ok(values.values.iter().map(f64::to_string).collect()),
        ArrayValues::Texts(texts) => Ok(texts),
    }
}

pub(super) fn clinical_mat(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let file = find_file(files, ".mat")?;
    let arrays = read_arrays(Path::new(&file.name), &file.bytes, u64::MAX).map_err(invalid)?;
    let mut arrays: HashMap<_, _> = arrays
        .arrays
        .into_iter()
        .map(|array| (array.name.clone(), array))
        .collect();
    let mut take = |name| {
        arrays
            .remove(name)
            .ok_or_else(|| invalid(format!("Missing original MAT array {name}")))
    };
    let x = take("X")?;
    let shape = x.shape.clone();
    let [rows, width] = shape.as_slice() else {
        return Err(invalid(
            "Expected a two-dimensional clinical spectra matrix",
        ));
    };
    let axis = mat_numbers(take("num")?)?;
    let numbers = mat_numbers(x)?;
    if axis.len() != *width || rows.checked_mul(*width) != Some(numbers.len()) || *width == 0 {
        return Err(invalid(
            "Invalid original clinical spectra matrix dimensions",
        ));
    }
    let x = numbers.chunks_exact(*width).map(<[f64]>::to_vec).collect();
    let labels = ["yclass", "yclass2"];
    let mut metadata = Columns::new();
    for name in labels {
        metadata.push((name.into(), mat_labels(take(name)?)?));
    }
    Ok(vec![block(
        "clinical_mat",
        axis,
        x,
        metadata,
        None,
        &labels,
    )?])
}

pub(super) fn lignin(files: &[BrowserFile]) -> Result<Vec<Block>> {
    files
        .iter()
        .map(|file| {
            let plant = file
                .name
                .strip_prefix("DRIFT-NIR_OL_")
                .and_then(|name| name.split('_').next())
                .filter(|value| !value.is_empty() && value.chars().all(|c| c.is_ascii_alphabetic()))
                .ok_or_else(|| invalid("Missing original botanical material name"))?;
            let [axis, y] = <[Vec<f64>; 2]>::try_from(load_numeric(
                file.bytes.as_slice(),
                7,
                Some(','),
                Some([2, 3]),
            )?)
            .map_err(|_| invalid("Expected original botanical axis and signal pair"))?;
            let metadata = vec![
                ("source".into(), vec![file.name.clone()]),
                ("plant".into(), vec![plant.into()]),
            ];
            block(&file.name, axis, vec![y], metadata, None, &["plant"])
        })
        .collect()
}

pub(super) fn pine(file: &BrowserFile) -> Result<Vec<Block>> {
    let table = read_table(&file.bytes, b',', 0, false, false)?;
    let sample = table.column("ID")?;
    let operator = table.column("operator")?;
    let metadata = table.columns((0..11).filter(|&key| key != operator));
    let samples = table.rows.iter().map(|row| row[sample].clone()).collect();
    let (axis, x) = spectra(&table, 11, table.headers.len(), "")?;
    Ok(vec![block(
        "FT-NIR",
        axis,
        x,
        metadata,
        Some(samples),
        &["GCU", "Country"],
    )?])
}

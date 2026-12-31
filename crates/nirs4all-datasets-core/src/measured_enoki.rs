// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source projection for the two Enoki powder laboratory assays.

use std::collections::HashSet;

use nirs4all_formats::read_unsb_matrix;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_simple::{file, invalid, number, require, sheet, strings, Projection};
use crate::Result;

const DATASET: &str = "enoki_powder_absorbance";
const PROJECT_MATRIX: &str = "3885638338487";
const BASE: &str = "Dataset_Absorbance_Near infrared spectral Dataset of Enoki Powder";

pub(crate) fn supports(id: &str) -> bool {
    id == DATASET
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    require(supports(id), "Missing Enoki recipe")?;
    let workbook = file(files, &format!("{BASE}.xlsx"))?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["split_original", "local_number", "project_row_code"]),
    )?;
    let target_names: Vec<_> = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|value| value["role"] == "target")
        .filter_map(|value| value["name"].as_str())
        .collect();
    let mut profiles = Vec::new();
    for (name, project_suffix, target, summary) in [
        (
            "water content",
            "water content",
            "water_content",
            "Water content (%)",
        ),
        (
            "Antioxidant",
            "antioxidant",
            "antioxidant_activity",
            "Antioxidant activity (mg/L)",
        ),
    ] {
        let grid = sheet(workbook, Some(name), None)?;
        require(
            grid.len() > 76 && grid.iter().all(|row| row.len() == 232),
            "Unexpected Enoki worksheet dimensions",
        )?;
        let axis = &grid[0][3..];
        let coordinates = axis
            .iter()
            .map(|value| number(value))
            .collect::<Result<Vec<_>>>()?;
        require(
            coordinates
                .iter()
                .copied()
                .eq((381..=1065).step_by(3).map(f64::from)),
            "Unexpected Enoki worksheet coordinates",
        )?;
        let original = file(files, &format!("{BASE}_{project_suffix}.unsb"))?;
        let matrix =
            read_unsb_matrix(&original.bytes, PROJECT_MATRIX, u64::MAX).map_err(invalid)?;
        require(
            (matrix.rows, matrix.columns) == (75, 230),
            "Unexpected Enoki project dimensions",
        )?;
        let project_coordinates = matrix.headers[1..]
            .iter()
            .map(|value| number(value))
            .collect::<Result<Vec<_>>>()?;
        require(
            project_coordinates == coordinates,
            "Enoki project axis differs from worksheet",
        )?;

        let mut matched = HashSet::new();
        let mut unique_profiles = HashSet::new();
        let mut output = Vec::new();
        let mut reference = Vec::new();
        for (index, row) in grid[1..76].iter().enumerate() {
            let (partition, local_number) = if index < 50 {
                ("calibration", index + 1)
            } else {
                ("Prediction", index - 49)
            };
            let local_number = local_number.to_string();
            require(
                row[0] == partition && number(&row[1])? == number(&local_number)?,
                "Unexpected Enoki worksheet row labels",
            )?;
            let values = row[2..]
                .iter()
                .map(|value| number(value))
                .collect::<Result<Vec<_>>>()?;
            reference.push(values[0]);
            require(
                unique_profiles.insert(values[1..].iter().map(|v| v.to_bits()).collect::<Vec<_>>()),
                "Duplicate spectral profile in Enoki worksheet",
            )?;
            // Identify the source row using the assay reference and all wavelengths together.
            let mut candidates = matrix
                .values
                .chunks_exact(matrix.columns)
                .enumerate()
                .filter(|(_, native)| {
                    (f64::from(native[0]) - values[0]).abs() < 0.001
                        && native[1..]
                            .iter()
                            .zip(&values[1..])
                            .all(|(&x, &y)| (f64::from(x) - y).abs() < 0.00013)
                });
            let (native_index, _) = candidates
                .next()
                .ok_or_else(|| invalid("Missing worksheet row in Enoki project"))?;
            require(
                candidates.next().is_none()
                    && matched.insert(native_index)
                    && (native_index < 50) == (index < 50),
                "Ambiguous Enoki project row or partition mismatch",
            )?;
            let mut labels = vec![
                partition.to_owned(),
                local_number.clone(),
                matrix.sample_codes[native_index].clone(),
            ];
            labels.extend(target_names.iter().map(|&name| {
                if name == target {
                    row[2].clone()
                } else {
                    String::new()
                }
            }));
            output.push((
                format!("{name}:{partition}:{local_number}"),
                row[3..].to_vec(),
                labels,
            ));
        }
        let mut summary_cells = grid[76..].iter().flat_map(|row| {
            row.iter()
                .enumerate()
                .filter(move |(_, value)| *value == summary)
                .map(move |(column, _)| row.get(column + 1..column + 4))
        });
        let stats = summary_cells
            .next()
            .flatten()
            .ok_or_else(|| invalid("Missing Enoki laboratory summary"))?;
        require(
            summary_cells.next().is_none(),
            "Repeated Enoki laboratory summary",
        )?;
        let limits = [
            reference.iter().copied().fold(f64::INFINITY, f64::min),
            reference.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            reference.iter().sum::<f64>() / reference.len() as f64,
        ];
        for (stat, expected) in stats.iter().zip(limits) {
            require(
                (number(stat)? - expected).abs() <= 1e-8 + 1e-6 * expected.abs(),
                "Enoki laboratory summary differs from worksheet values",
            )?;
        }
        projection.add(descriptor, name, axis, "", output, Ok)?;
        profiles.push(unique_profiles);
    }
    require(
        profiles[0].intersection(&profiles[1]).count() == 33,
        "Unexpected spectral overlap between Enoki assays",
    )?;
    projection.finish()
}

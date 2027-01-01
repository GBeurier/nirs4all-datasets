// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original paired tomato leaf spectra from the four author MAT5 files.

use std::collections::{BTreeMap, HashSet};

use nirs4all_formats::{read_mat5_struct_fields, Mat5Field};
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_simple::{file, invalid, require, strings, Projection};
use crate::Result;

const ID: &str = "zenodo_tomato_leaf_stress_visnir_matio";
const WIDTH: usize = 832;
const SIGNALS: [(&str, &str); 3] = [
    ("X_reflectance", "refl_real"),
    ("X_transmittance", "trans_real"),
    ("X_absorbance", "abs_real"),
];
const AUXILIARY: [&str; 7] = [
    "PAR",
    "PARf",
    "Fup",
    "Fdw",
    "refl_real_smooth",
    "trans_real_smooth",
    "abs_real_smooth",
];

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    require(
        id == ID && files.len() == 4,
        "Expected the four original tomato measurement files",
    )?;
    let mut keys = strings(&[
        "sample_id",
        "treatment",
        "par_condition",
        "day_after_stress",
        "replicate",
        "leaf_sample",
        "source_file",
    ]);
    keys.extend(strings(&AUXILIARY));
    let mut out = Projection::new(descriptor, keys)?;
    let mut grid = Vec::new();
    let mut labels = Vec::new();
    let mut identities = HashSet::new();
    let mut spectra: [Vec<Vec<f64>>; 3] = Default::default();
    let mut fields = vec!["wvl", "treatment", "repli", "sample"];
    fields.extend(SIGNALS.map(|(_, field)| field));
    fields.extend(AUXILIARY);
    for (day, rows) in [(0, 6), (2, 30), (4, 36), (7, 36)] {
        let filename = format!("2023_d{day}_Leaf_Spec_Tomato_Stress.mat");
        let original = file(files, &filename)?;
        for condition in ["PAR1000", "PAR300"] {
            let group =
                read_mat5_struct_fields(&original.bytes, condition, &fields).map_err(invalid)?;
            require(
                group.shape == [1, 1],
                "Expected one MATLAB structure per tomato PAR condition",
            )?;
            let group = group.fields;

            let wavelengths = matrix(&group, "wvl", rows)?;
            if grid.is_empty() {
                grid.extend_from_slice(&wavelengths[..WIDTH]);
            }
            require(
                wavelengths.chunks_exact(WIDTH).all(|row| {
                    row.iter()
                        .zip(&grid)
                        .all(|(value, reference): (&f64, &f64)| (value - reference).abs() <= 1e-7)
                }),
                "Incompatible wavelength grids in the tomato originals",
            )?;
            for ((_, name), all) in SIGNALS.iter().zip(&mut spectra) {
                all.extend(
                    matrix(&group, name, rows)?
                        .chunks_exact(WIDTH)
                        .map(<[f64]>::to_vec),
                );
            }

            let treatments = labels_vector(&group, "treatment", rows)?;
            let replicates = labels_vector(&group, "repli", rows)?;
            let leaves = labels_vector(&group, "sample", rows)?;
            let auxiliary = AUXILIARY
                .iter()
                .map(|name| matrix(&group, name, rows))
                .collect::<Result<Vec<_>>>()?;
            for row in 0..rows {
                let (treatment, replicate, leaf) =
                    (&treatments[row], &replicates[row], &leaves[row]);
                let sample = format!("{treatment}_{replicate}_{leaf}_{condition}_d{day}");
                require(
                    identities.insert(sample.clone()),
                    "Duplicate original tomato sample key",
                )?;
                let mut metadata = vec![
                    sample,
                    treatment.clone(),
                    condition.into(),
                    day.to_string(),
                    replicate.clone(),
                    leaf.clone(),
                    filename.clone(),
                ];
                metadata.extend(
                    auxiliary
                        .iter()
                        .map(|matrix| {
                            serde_json::to_string(&matrix[row * WIDTH..(row + 1) * WIDTH])
                                .map_err(invalid)
                        })
                        .collect::<Result<Vec<_>>>()?,
                );
                labels.push(metadata);
            }
        }
    }

    let axis: Vec<_> = grid.iter().map(f64::to_string).collect();
    for ((source_id, _), all) in SIGNALS.into_iter().zip(spectra) {
        let name = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["source_id"] == source_id)
            .and_then(|source| source["name"].as_str())
            .ok_or_else(|| invalid(format!("Missing tomato source {source_id}")))?;
        out.add(
            descriptor,
            name,
            &axis,
            "",
            all.into_iter().zip(&labels).enumerate(),
            |(row, (spectrum, metadata))| {
                Ok((
                    format!("{id}_{:05}", row + 1),
                    spectrum
                        .iter()
                        .map(|value| {
                            if value.is_nan() {
                                String::new()
                            } else {
                                value.to_string()
                            }
                        })
                        .collect(),
                    metadata.clone(),
                ))
            },
        )?;
    }
    out.finish()
}

fn field<'a>(fields: &'a BTreeMap<String, Vec<Mat5Field>>, name: &str) -> Result<&'a Mat5Field> {
    fields
        .get(name)
        .and_then(|values| values.first())
        .ok_or_else(|| invalid(format!("Missing original tomato field {name:?}")))
}

fn matrix<'a>(
    fields: &'a BTreeMap<String, Vec<Mat5Field>>,
    name: &str,
    rows: usize,
) -> Result<&'a [f64]> {
    let Mat5Field::Numbers { shape, values } = field(fields, name)? else {
        return Err(invalid(format!("Expected numeric tomato field {name:?}")));
    };
    require(
        shape == &[rows, WIDTH],
        "Incompatible tomato matrix dimensions",
    )?;
    Ok(values)
}

fn labels_vector<'a>(
    fields: &'a BTreeMap<String, Vec<Mat5Field>>,
    name: &str,
    rows: usize,
) -> Result<&'a [String]> {
    let Mat5Field::TextRows(values) = field(fields, name)? else {
        return Err(invalid(format!("Expected text tomato field {name:?}")));
    };
    require(
        values.len() == rows && values.iter().all(|value| !value.trim().is_empty()),
        "Incomplete tomato identity labels",
    )?;
    Ok(values)
}

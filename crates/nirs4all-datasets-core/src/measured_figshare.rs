// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Project the published Figshare spectra and reference tables.

use std::collections::BTreeMap;

use nirs4all_formats::{read_mat5_struct_fields, Mat5Field};
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

const UVA: &str = "figshare_uva_illicit_drugs_avg_nir";
const CARTILAGE: &str = "cartilage_spectroscopy_scientificdata_nir";
const CARTILAGE_FILE: &str = "nirs_and_references_revised.mat";
const INSTRUMENTS: &[(&str, &str)] = &[
    ("X_asd", "ASD"),
    ("X_micronir", "MicroNIR"),
    ("X_neospectra", "NeoSpectra"),
    ("X_nirone", "NIRONE"),
    ("X_scio", "Scio"),
];

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, UVA | CARTILAGE)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        UVA => uva(file(files, "dataset.zip")?, descriptor),
        CARTILAGE => cartilage(file(files, CARTILAGE_FILE)?, descriptor),
        _ => Err(invalid(format!("Unknown Figshare original {id:?}"))),
    }
}

// Two instruments pad the numeric part of PAM codes with leading zeros.
// Only match a normalized key when it occurs in the published reference table.
fn pam_key(code: &str) -> Option<String> {
    let digits = code.strip_prefix("PAM0")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let index = digits.parse::<u32>().ok()?;
    (index != 0).then(|| format!("PAM{index}"))
}

fn uva(original: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&original.bytes)?;
    let names = members(&mut zip, |name| {
        name == "metadata.xlsx"
            || name.starts_with("datafiles averaged per sample/") && name.ends_with(".xlsx")
    })?;
    let metadata = "metadata.xlsx";
    let metadata_rows = sheet(
        &BrowserFile {
            name: metadata.into(),
            bytes: member(
                &mut zip,
                *names
                    .get(metadata)
                    .ok_or_else(|| invalid("Missing UVA metadata workbook"))?,
            )?,
        },
        None,
        None,
    )?;
    let (header, rows) = table(&metadata_rows)?;
    let key = fields(header, &["code"])?[0];
    let mut metadata_by_code = BTreeMap::new();
    for row in rows {
        let sample = &row[key];
        require(
            !sample.is_empty() && metadata_by_code.insert(sample.as_str(), row).is_none(),
            "Repeated or empty UVA metadata code",
        )?;
    }

    let metadata_fields = ["set", "salt_form", "matrix", "nr", "other"];
    let meta_columns = fields(header, &["set", "salt form", "matrix", "nr", "other"])?;
    let targets: Vec<_> = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|variable| variable["role"] == "target")
        .filter_map(|variable| variable["name"].as_str())
        .collect();
    let target_columns = fields(header, &targets)?;
    let mut metadata_names = strings(&[
        "sample_id",
        "source_sample_id",
        "instrument",
        "instrument_code",
        "source_file",
        "source_set_from_file",
    ]);
    metadata_names.extend(strings(&metadata_fields));
    let mut out = Projection::new(descriptor, metadata_names)?;
    let mut offset = 0;
    for &(source_id, instrument) in INSTRUMENTS {
        let source = descriptor["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|source| source["source_id"] == source_id)
            .ok_or_else(|| invalid(format!("Missing UVA source {source_id}")))?;
        let source_name = source["name"]
            .as_str()
            .ok_or_else(|| invalid(format!("Missing UVA source name for {source_id}")))?;
        let instrument_name = source["instrument_name"].as_str().unwrap_or(instrument);
        let mut axis = Vec::new();
        let mut spectra = Vec::new();
        // Observation IDs in the standard edition use this workbook order.
        // Sorting the filenames would move PAM ahead of P.
        for set in ["K", "NCD", "P", "PAM", "T"] {
            if source_id == "X_nirone" && set == "K" {
                continue;
            }
            let filename = format!("{set}_Avg_{instrument}.xlsx");
            let path = format!("datafiles averaged per sample/{filename}");
            let entry = *names
                .get(&path)
                .ok_or_else(|| invalid(format!("Missing UVA workbook {filename}")))?;
            let workbook = BrowserFile {
                name: filename.clone(),
                bytes: member(&mut zip, entry)?,
            };
            let rows = sheet(&workbook, None, None)?;
            let (header, rows) = table(&rows)?;
            require(header.len() > 1, "Missing UVA spectral columns")?;
            let coordinates = header[1..]
                .iter()
                .map(|value| number(value))
                .collect::<Result<Vec<_>>>()?;
            if axis.is_empty() {
                axis = coordinates;
            } else {
                // NCD NeoSpectra has one final decimal digit of variation
                // in 25 labels. Keep the first published wavelength grid.
                let roundoff_nm = if source_id == "X_neospectra" && set == "NCD" {
                    1.1e-11
                } else {
                    0.0
                };
                require(
                    axis.len() == coordinates.len()
                        && axis
                            .iter()
                            .zip(&coordinates)
                            .all(|(left, right)| (left - right).abs() <= roundoff_nm),
                    &format!("UVA workbook {filename} disagrees with the instrument grid"),
                )?;
            }
            for row in rows {
                let code = row[0].as_str();
                require(!code.trim().is_empty(), "Missing UVA spectrum code")?;
                let normalized = pam_key(code);
                let key = normalized
                    .as_deref()
                    .filter(|k| {
                        !metadata_by_code.contains_key(code) && metadata_by_code.contains_key(k)
                    })
                    .unwrap_or(code);
                let metadata = metadata_by_code.get(key).copied();
                let mut labels = vec![
                    key.into(),
                    code.into(),
                    instrument_name.into(),
                    source_id.trim_start_matches("X_").into(),
                    filename.clone(),
                    set.into(),
                ];
                labels.extend(meta_columns.iter().chain(&target_columns).map(|&col| {
                    metadata.map_or_else(String::new, |row| row[col].trim().to_owned())
                }));
                spectra.push((row[1..].to_vec(), labels));
            }
        }
        let count = spectra.len();
        let axis = axis.iter().map(f64::to_string).collect::<Vec<_>>();
        out.add(
            descriptor,
            source_name,
            &axis,
            "",
            spectra.into_iter().enumerate(),
            |(row, (values, labels))| {
                Ok((format!("{UVA}_{:06}", offset + row + 1), values, labels))
            },
        )?;
        offset += count;
    }
    out.finish()
}

fn cartilage(original: &BrowserFile, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = descriptor["sources"][0]["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing cartilage source name"))?;
    let metadata = [
        "joint_id",
        "area_of_interest_id",
        "measurement_point_id",
        "calcified_layer_thickness",
        "indenter_diameter",
    ];
    let targets: Vec<_> = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|variable| variable["role"] == "target")
        .filter_map(|variable| variable["name"].as_str())
        .collect();
    let target_fields: Vec<_> = targets
        .iter()
        .map(|name| {
            if let Some(prefix) = name.strip_suffix("_hz") {
                format!("{prefix}hz")
            } else {
                (*name).to_string()
            }
        })
        .collect();
    let mut names = vec!["wavelength", "raw_spectra", "sample_id"];
    names.extend(metadata);
    names.extend(target_fields.iter().map(String::as_str));
    let input = read_mat5_struct_fields(&original.bytes, "dataset", &names).map_err(invalid)?;
    let fields = input.fields;
    let wavelength = &fields["wavelength"];
    let Some(Mat5Field::Numbers {
        shape,
        values: axis,
    }) = wavelength.first()
    else {
        return Err(invalid("Missing cartilage wavelength axis"));
    };
    require(
        shape == &[1, axis.len()],
        "Invalid cartilage wavelength shape",
    )?;
    for field in wavelength {
        require(
            matches!(field, Mat5Field::Numbers { shape: other_shape, values }
            if other_shape == shape && values == axis),
            "Cartilage observations have differing wavelength grids",
        )?;
    }

    let mut labels = strings(&["sample_id", "source_file", "replicate"]);
    labels.extend(strings(&metadata));
    let mut out = Projection::new(descriptor, labels)?;
    let mut rows = Vec::new();
    for (sample, field) in fields["raw_spectra"].iter().enumerate() {
        let Mat5Field::Numbers { shape, values } = field else {
            return Err(invalid("Missing cartilage spectra"));
        };
        let [count, width] = shape.as_slice() else {
            return Err(invalid("Expected a matrix of cartilage spectra"));
        };
        require(
            *count > 0 && *width == axis.len(),
            "Invalid cartilage spectra shape",
        )?;
        let sample_id = scalar(&fields["sample_id"][sample])?;
        require(!sample_id.is_empty(), "Missing cartilage sample identifier")?;
        let declared = metadata
            .iter()
            .copied()
            .chain(target_fields.iter().map(String::as_str))
            .map(|column| scalar(&fields[column][sample]))
            .collect::<Result<Vec<_>>>()?;
        for (replicate, spectrum) in values.chunks_exact(*width).enumerate() {
            let mut labels = vec![
                sample_id.clone(),
                original.name.clone(),
                (replicate + 1).to_string(),
            ];
            labels.extend(declared.iter().cloned());
            rows.push((spectrum, labels));
        }
    }
    let axis = axis.iter().map(f64::to_string).collect::<Vec<_>>();
    out.add(
        descriptor,
        source,
        &axis,
        "",
        rows.into_iter().enumerate(),
        |(row, (spectrum, labels))| {
            let values = spectrum
                .iter()
                .map(|value| {
                    if value.is_nan() {
                        String::new()
                    } else {
                        value.to_string()
                    }
                })
                .collect();
            Ok((format!("{CARTILAGE}__{:06}", row + 1), values, labels))
        },
    )?;
    out.finish()
}

fn scalar(field: &Mat5Field) -> Result<String> {
    match field {
        Mat5Field::Empty => Ok(String::new()),
        Mat5Field::TextRows(rows) if rows.len() == 1 => Ok(rows[0].clone()),
        Mat5Field::Numbers { values, .. } if values.is_empty() => Ok(String::new()),
        Mat5Field::Numbers { values, .. } if values.len() == 1 => {
            if values[0].is_nan() {
                Ok(String::new())
            } else {
                Ok(values[0].to_string())
            }
        }
        _ => Err(invalid("Expected a scalar cartilage reference")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn padded_uva_keys_are_specific_to_numbered_pam_samples() {
        assert_eq!(pam_key("PAM007").as_deref(), Some("PAM7"));
        for code in ["PAM000", "PAMWhite", "P01", "PAM0x", "PAM12"] {
            assert_eq!(pam_key(code), None);
        }
    }
}

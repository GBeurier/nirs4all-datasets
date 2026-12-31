// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Additional Mendeley projects from pinned author tables.

use std::collections::HashMap;

use nirs4all_io_core::materialize::{
    frame::{Cell, Column, Frame},
    join::join_tables,
    loaders::read_delimited_records,
};
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use serde_json::Value;

use super::{finite, invalid, metadata, BrowserFile, Record};
use crate::measured_simple::{fields, file, sheet, strings, table, Projection};
use crate::Result;

const FEED: &str = "mendeley_animal_feed_quality_nir";
const PMMA: &str = "mendeley_black_pmma_transmissivity_uvvisnir";
const CHICKEN: &str = "mendeley_chicken_meat_authenticity_handheld_nir";
const DRYING: &str = "mendeley_coffee_drying_ftnir_moisture";
const ARM: &str = "mendeley_human_arm_muscle_vis_swir_reflectance";
const SPECIALTY: &str = "mendeley_specialty_coffee_green_roasted_ftnir";
const TOBACCO: &str = "mendeley_tobacco_leaf_chemical_nir_manual";

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        FEED | PMMA | CHICKEN | DRYING | ARM | SPECIALTY | TOBACCO
    )
}

pub(super) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let manifest = &metadata()["original_manifests"][id];
    let names = manifest["files"]
        .as_array()
        .ok_or_else(|| invalid("Missing original inventory"))?;
    if manifest["provider"] != "mendeley"
        || files.len() != names.len()
        || names.iter().any(|entry| {
            files
                .iter()
                .filter(|file| entry["name"] == file.name)
                .count()
                != 1
        })
    {
        return Err(invalid("Unexpected Mendeley original inventory"));
    }
    match id {
        FEED => feed(files, descriptor),
        PMMA => pmma(files, descriptor),
        CHICKEN => chicken(files, descriptor),
        DRYING => drying(files, descriptor),
        ARM => arm(files, descriptor),
        SPECIALTY => specialty(files, descriptor),
        TOBACCO => tobacco(files, descriptor),
        _ => Err(invalid(format!("Missing original recipe for {id}"))),
    }
}

fn standard_rows(
    descriptor: &Value,
    axis: &[String],
    metadata_names: &[&str],
    rows: Vec<(String, Record, Record)>,
) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(metadata_names))?;
    add(&mut projection, descriptor, 0, axis, rows)?;
    projection.finish()
}

fn add(
    projection: &mut Projection,
    descriptor: &Value,
    ordinal: usize,
    axis: &[String],
    rows: Vec<(String, Record, Record)>,
) -> Result<()> {
    let declared = &descriptor["sources"][ordinal];
    let name = declared["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared source"))?;
    let start = axis
        .first()
        .ok_or_else(|| invalid("Missing original axis"))?;
    let end = axis
        .last()
        .ok_or_else(|| invalid("Missing original axis"))?;
    let [a, b] = [finite(start)?, finite(end)?];
    let declared_start = declared["axis_min"]
        .as_f64()
        .ok_or_else(|| invalid("Missing declared axis start"))?;
    let declared_end = declared["axis_max"]
        .as_f64()
        .ok_or_else(|| invalid("Missing declared axis end"))?;
    // Tobacco's descriptor uses the shortest decimal round-trip at
    // instrument precision. Retain the original f64 axis in the result.
    let close = |a: f64, b: f64| {
        (a - b).abs() <= 1e-8 * b.abs().max(1.0)
            || (descriptor["id"] == TOBACCO && (a as f32).is_finite() && (a as f32) == (b as f32))
    };
    if !close(a.min(b), declared_start.min(declared_end))
        || !close(a.max(b), declared_start.max(declared_end))
    {
        return Err(invalid(format!("Original axis bounds differ for {name}")));
    }
    projection.add(descriptor, name, axis, "", rows, Ok)
}

fn values(row: &Record, indices: &[usize]) -> Record {
    indices.iter().map(|&index| row[index].clone()).collect()
}

fn column(rows: &[Record], index: usize) -> Record {
    rows.iter().map(|row| row[index].clone()).collect()
}

fn observation(id: &str, index: usize) -> String {
    format!("{id}_{:05}", index + 1)
}

fn lookup(
    keys: &[String],
    reference_keys: &[String],
    data: &[Record],
    width: usize,
    cardinality: Cardinality,
    coverage: Coverage,
) -> Result<Vec<Record>> {
    if keys
        .iter()
        .chain(reference_keys)
        .any(|key| key.trim().is_empty())
    {
        return Err(invalid("Empty original join key"));
    }
    let ids = |keys: &[String]| Column::text("native_key", keys.iter().cloned().map(Some));
    let left = Frame::from_columns(vec![ids(keys)], "");
    let mut right = vec![ids(reference_keys)];
    right.extend((0..width).map(|index| {
        Column::text(
            &format!("column_{index}"),
            data.iter().map(|row| Some(row[index].clone())),
        )
    }));
    let right = Frame::from_columns(right, "");
    let keys_spec = ["native_key".into()];
    let (joined, _) = join_tables(
        &left,
        &right,
        &keys_spec,
        &keys_spec,
        cardinality,
        coverage,
        "spectral original",
        "reference original",
    )
    .map_err(invalid)?;
    (0..keys.len())
        .map(|row| {
            joined.columns[1..]
                .iter()
                .map(|col| match &col.values[row] {
                    Cell::Str(value) => Ok(value.clone()),
                    Cell::Na => Ok(String::new()),
                    _ => Err(invalid("Unexpected value in the original reference join")),
                })
                .collect()
        })
        .collect()
}

fn feed(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let filename = "Dataset NIR Spectrum of Animal Feed.xlsx";
    let grid = sheet(file(files, filename)?, Some("RAW spectrum"), None)?;
    let header = grid
        .get(3)
        .filter(|row| row.len() == 1562)
        .ok_or_else(|| invalid("Unexpected animal feed header"))?;
    let target_columns = fields(header, &["IVOMD", "IVDMD", "NDF", "ADF"])?;
    let rows = grid[4..]
        .iter()
        .filter(|row| finite(&row[0]).is_ok())
        .enumerate()
        .map(|(index, row)| {
            let mut labels = vec![row[0].clone(), filename.into(), "RAW spectrum".into()];
            labels.extend(values(row, &target_columns));
            (observation(FEED, index), row[1..1558].to_vec(), labels)
        })
        .collect();
    standard_rows(
        descriptor,
        &header[1..1558],
        &["sample_id", "source_file", "source_sheet"],
        rows,
    )
}

fn pmma(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut axis = Vec::new();
    let mut rows = Vec::new();
    for thickness in [50, 73] {
        let filename = format!("Transmissivity_{thickness}µm_UV-Vis-NIR.xlsx");
        let grid = sheet(file(files, &filename)?, None, Some((2352, 2)))?;
        let (header, data) = table(&grid)?;
        if header
            .iter()
            .map(String::as_str)
            .ne(["Wavelength (µm)", "Transmissivity (%)"])
        {
            return Err(invalid("Unexpected PMMA wavelength or signal heading"));
        }
        let coordinates = data
            .iter()
            .map(|row| finite(&row[0]).map(|um| (um * 1000.0).to_string()))
            .collect::<Result<Vec<_>>>()?;
        if axis.is_empty() {
            axis = coordinates;
        } else if coordinates != axis {
            return Err(invalid(
                "PMMA films differ in their original wavelength axes",
            ));
        }
        rows.push((
            format!("{PMMA}_{thickness}um"),
            column(data, 1),
            vec![
                format!("black_PMMA_{thickness}um"),
                filename,
                thickness.to_string(),
            ],
        ));
    }
    standard_rows(descriptor, &axis, &["sample_id", "source_file"], rows)
}

fn chicken(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let filename = "Data-Parastar et al 2020 Food Control v2.csv";
    let grid =
        read_delimited_records(&file(files, filename)?.bytes, ';', true, None).map_err(invalid)?;
    let (header, data) = table(&grid)?;
    let indices = fields(
        header,
        &[
            "Sample_number",
            "Production_system",
            "Scan_type",
            "Freshness",
        ],
    )?;
    let spectral: Vec<_> = header
        .iter()
        .enumerate()
        .filter(|(_, name)| name.starts_with('X'))
        .map(|(index, _)| index)
        .collect();
    let axis: Vec<_> = spectral
        .iter()
        .map(|&index| header[index][1..].to_owned())
        .collect();
    let mut consensus = HashMap::<_, [Option<&str>; 2]>::new();
    let mut records = Vec::new();
    for row in data {
        let features = values(row, &spectral);
        let bits = features
            .iter()
            .map(|text| finite(text).map(|x| if x == 0.0 { 0 } else { x.to_bits() }))
            .collect::<Result<Vec<_>>>()?;
        let key = (row[indices[0]].as_str(), bits);
        let labels = [row[indices[1]].as_str(), row[indices[2]].as_str()];
        consensus
            .entry(key.clone())
            .and_modify(|agreed| {
                for (known, incoming) in agreed.iter_mut().zip(labels) {
                    if known.is_some_and(|known| known != incoming) {
                        *known = None;
                    }
                }
            })
            .or_insert(labels.map(Some));
        records.push((key, features, &row[indices[3]]));
    }
    let rows = records
        .into_iter()
        .enumerate()
        .map(|(index, (key, features, freshness))| {
            let [production, scan] = consensus[&key];
            (
                observation(CHICKEN, index),
                features,
                vec![
                    key.0.into(),
                    production.unwrap_or_default().into(),
                    scan.unwrap_or_default().into(),
                    filename.into(),
                    freshness.clone(),
                ],
            )
        })
        .collect();
    standard_rows(
        descriptor,
        &axis,
        &["sample_id", "Production_system", "Scan_type", "source_file"],
        rows,
    )
}

fn drying(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let spectra_name = "FTNIR_Data.xlsx";
    let moisture_name = "Moisture_values.xlsx";
    let spectra = sheet(
        file(files, spectra_name)?,
        Some("FTNIR_data "),
        Some((2002, 77)),
    )?;
    let (labels, data) = table(&spectra)?;
    let groups: Vec<_> = labels[1..]
        .iter()
        .map(|label| {
            label
                .rsplit_once('_')
                .ok_or_else(|| invalid("Missing coffee replicate label"))
        })
        .collect::<Result<_>>()?;
    let keys: Vec<_> = groups
        .iter()
        .map(|(group, _)| (*group).to_owned())
        .collect();
    let moisture = sheet(file(files, moisture_name)?, Some("Hoja1"), None)?;
    let (head, assays) = table(&moisture)?;
    let cols = fields(
        head,
        &[
            "Standard deviation",
            "Coefficient of variation (%)",
            "Moisture W.B",
        ],
    )?;
    let samples = column(assays, fields(head, &["Sample"])?[0]);
    let reference = assays
        .iter()
        .map(|row| values(row, &cols))
        .collect::<Vec<_>>();
    let joined = lookup(
        &keys,
        &samples,
        &reference,
        3,
        Cardinality::ManyToOne,
        Coverage::Warn,
    )?;
    let rows = groups
        .into_iter()
        .zip(joined)
        .enumerate()
        .map(|(i, ((group, replicate), mut wet))| {
            let mut metadata = vec![
                labels[i + 1].clone(),
                group.into(),
                replicate.into(),
                spectra_name.into(),
                moisture_name.into(),
            ];
            metadata.append(&mut wet);
            (observation(DRYING, i), column(data, i + 1), metadata)
        })
        .collect();
    standard_rows(
        descriptor,
        &column(data, 0),
        &[
            "sample_id",
            "sample_group",
            "replicate",
            "source_file",
            "source_file_targets",
            "moisture_standard_deviation",
            "moisture_coefficient_of_variation_pct",
        ],
        rows,
    )
}

fn whole(token: &str) -> Result<u64> {
    let value = finite(token)?;
    if !(0.0..1e12).contains(&value) || value.fract() != 0.0 {
        return Err(invalid(format!(
            "Expected an original integer identifier, got {token:?}"
        )));
    }
    Ok(value as u64)
}

fn coffee_keys(samples: &[String], replicates: &[String]) -> Result<Vec<(u64, u64)>> {
    let mut sample = None;
    samples
        .iter()
        .zip(replicates)
        .map(|(value, replicate)| {
            if !value.trim().is_empty() {
                sample = Some(whole(value)?);
            }
            Ok((
                sample.ok_or_else(|| invalid("Missing coffee sample header"))?,
                whole(replicate)?,
            ))
        })
        .collect()
}

fn specialty(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let green_name = "RawSpectra_GreenCoffee.xlsx";
    let roasted_name = "RawSpectra_RoastedCoffee.xlsx";
    let sensory_name = "SensoryQuality_RoastedCoffee.xlsx";
    let green = sheet(file(files, green_name)?, None, Some((2004, 193)))?;
    let roasted = sheet(file(files, roasted_name)?, None, Some((2004, 193)))?;
    let keys = coffee_keys(&green[0][1..], &green[1][1..])?;
    if keys != coffee_keys(&roasted[0][1..], &roasted[1][1..])?
        || column(&green[3..], 0) != column(&roasted[3..], 0)
    {
        return Err(invalid(
            "Green and roasted coffee identities or axes differ",
        ));
    }
    let encode = |&(sample, replicate): &(u64, u64)| format!("{sample}:{replicate}");
    let sensory = sheet(file(files, sensory_name)?, None, None)?;
    let (_, sensory_rows) = table(&sensory)?;
    if sensory_rows[0].len() < 3 {
        return Err(invalid("Missing sensory score sheet"));
    }
    let reference_keys = coffee_keys(&column(sensory_rows, 0), &column(sensory_rows, 1))?
        .iter()
        .map(encode)
        .collect::<Vec<_>>();
    let reference = sensory_rows
        .iter()
        .map(|row| vec![row[2].clone()])
        .collect::<Vec<_>>();
    let targets = lookup(
        &keys.iter().map(encode).collect::<Vec<_>>(),
        &reference_keys,
        &reference,
        1,
        Cardinality::OneToOne,
        Coverage::Complete,
    )?;
    let axis = column(&green[3..], 0);
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "replicate",
            "source_file_green",
            "source_file_roasted",
            "source_file_targets",
        ]),
    )?;
    for (index, data) in [&green[3..], &roasted[3..]].into_iter().enumerate() {
        let rows = keys
            .iter()
            .zip(&targets)
            .enumerate()
            .map(|(column_index, (&(sample, replicate), score))| {
                let mut meta = vec![
                    sample.to_string(),
                    replicate.to_string(),
                    green_name.into(),
                    roasted_name.into(),
                    sensory_name.into(),
                ];
                meta.extend(score.iter().cloned());
                (
                    format!("{SPECIALTY}_{sample:03}_{replicate}"),
                    column(data, column_index + 1),
                    meta,
                )
            })
            .collect();
        add(&mut projection, descriptor, index, &axis, rows)?;
    }
    projection.finish()
}

fn arm_marker(label: &str) -> Result<(&str, &str)> {
    let mut parts = label.split_whitespace();
    let bad_label = || invalid(format!("Unknown original subject/aspect {label:?}"));
    let subject = parts.next().ok_or_else(bad_label)?;
    let aspect = parts.next().ok_or_else(bad_label)?;
    if matches!(aspect, "B" | "D")
        && parts.next().is_none()
        && subject
            .strip_prefix('S')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Ok((subject, aspect));
    }
    Err(bad_label())
}

fn export_csv(file: &BrowserFile) -> Result<Vec<Record>> {
    let mut grid = read_delimited_records(&file.bytes, ',', false, None).map_err(invalid)?;
    grid.retain(|row| row.len() != 1 || !row[0].is_empty());
    Ok(grid)
}

fn arm(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let filename = "Reflectance_spectra.csv";
    let reference_name = "Table.csv";
    let mut grid = export_csv(file(files, filename)?)?;
    // The exported ASD matrix terminates every row with an extra delimiter.
    if grid
        .get(8)
        .is_some_and(|h| h.len() == 2056 && h[2055].is_empty())
    {
        for row in &mut grid[8..] {
            if row.pop().as_deref() != Some("") {
                return Err(invalid("Unexpected data after the last wavelength"));
            }
        }
    }
    let reference = export_csv(file(files, reference_name)?)?;
    let data = grid
        .get(9..)
        .ok_or_else(|| invalid("Missing reflectance matrix"))?;
    let head = grid
        .get(8)
        .ok_or_else(|| invalid("Missing reflectance wavelength header"))?;
    if head.len() < 5 || data.iter().any(|row| row.len() != head.len()) {
        return Err(invalid("Irregular reflectance matrix"));
    }
    let subjects = reference
        .get(10..)
        .ok_or_else(|| invalid("Missing subject reference rows"))?;
    let subjects = subjects
        .iter()
        .filter(|row| row.get(1).is_some_and(|key| !key.trim().is_empty()))
        .collect::<Vec<_>>();
    if subjects.iter().any(|row| row.len() < 8) {
        return Err(invalid("Irregular subject reference rows"));
    }
    let labels = data
        .iter()
        .map(|row| arm_marker(&row[1]))
        .collect::<Result<Vec<_>>>()?;
    let keys = labels
        .iter()
        .map(|(subject, _)| (*subject).into())
        .collect::<Vec<_>>();
    let ref_keys = subjects
        .iter()
        .map(|row| row[1].trim().to_owned())
        .collect::<Vec<_>>();
    let measurements = subjects
        .iter()
        .map(|row| row[3..8].to_vec())
        .collect::<Vec<_>>();
    let demographics = lookup(
        &keys,
        &ref_keys,
        &measurements,
        5,
        Cardinality::ManyToOne,
        Coverage::Complete,
    )?;
    let mut replicate = HashMap::new();
    let rows = data
        .iter()
        .zip(labels)
        .zip(demographics)
        .enumerate()
        .map(|(index, ((record, (subject, aspect)), mut traits))| {
            let label = format!("{subject} {aspect}");
            let count = replicate.entry((subject, aspect)).or_insert(0);
            *count += 1;
            let side = if aspect == "B" {
                "ventral_arm"
            } else {
                "dorsal_arm"
            };
            let sex = match traits[1].as_str() {
                "0" => "male",
                "1" => "female",
                _ => "",
            };
            let mut meta = vec![
                label.clone(),
                label.clone(),
                format!("{label}_rep{count:02}"),
                subject.into(),
                aspect.into(),
                count.to_string(),
                side.into(),
                filename.into(),
                reference_name.into(),
            ];
            meta.append(&mut traits);
            meta.push(sex.into());
            meta.push(record[3].clone());
            (observation(ARM, index), record[4..].to_vec(), meta)
        })
        .collect();
    standard_rows(
        descriptor,
        &head[4..],
        &[
            "source_label",
            "source_id",
            "sample_id",
            "subject_id",
            "arm_aspect_code",
            "replicate_index_within_subject_aspect",
            "arm_aspect",
            "source_file",
            "metadata_source_file",
            "age_years",
            "sex_code",
            "weight_kg",
            "height_cm",
            "bmi",
            "sex_label",
        ],
        rows,
    )
}

fn tobacco(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let spectral_name = "Raw-nir-spectra-data-B9Y2sV.xlsx";
    let reference_name = "13-Chemical-Components-data-auTyGX.xlsx";
    let spectra = sheet(file(files, spectral_name)?, None, Some((348, 1561)))?;
    let chemistry = sheet(file(files, reference_name)?, None, Some((348, 14)))?;
    let (head, observed) = table(&spectra)?;
    let (reference_head, reference) = table(&chemistry)?;
    let names = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing tobacco assay declarations"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing assay name"))
        })
        .collect::<Result<Vec<_>>>()?;
    let columns = fields(reference_head, &names)?;
    let ids = |rows: &[Record]| {
        rows.iter()
            .map(|row| whole(&row[0]).map(|sample| sample.to_string()))
            .collect::<Result<Vec<_>>>()
    };
    let samples = ids(observed)?;
    let values_by_sample = lookup(
        &samples,
        &ids(reference)?,
        &reference
            .iter()
            .map(|row| values(row, &columns))
            .collect::<Vec<_>>(),
        columns.len(),
        Cardinality::OneToOne,
        Coverage::Complete,
    )?;
    let rows = observed
        .iter()
        .zip(samples)
        .zip(values_by_sample)
        .map(|((row, sample), traits)| {
            let key = format!("tobacco_leaf_{sample:0>3}");
            let mut meta = vec![
                sample,
                row[1].clone(),
                row[2].clone(),
                row[3].clone(),
                spectral_name.into(),
                reference_name.into(),
            ];
            meta.extend(traits);
            (key, row[4..].to_vec(), meta)
        })
        .collect();
    standard_rows(
        descriptor,
        &head[4..],
        &[
            "source_sample_number",
            "year",
            "origin_label",
            "source_row_number",
            "source_file",
            "source_file_targets",
        ],
        rows,
    )
}

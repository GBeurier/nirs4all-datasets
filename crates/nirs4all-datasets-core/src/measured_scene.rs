// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native scene projections with the original sampling support and measured axes.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;

use nirs4all_formats::{
    read_arrays, ArrayValues, CubeWindow, EnviByteOrder, EnviInterleave, EnviLayoutExpectation,
    EnviScene, EnviSceneOptions, NumberKind,
};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "paprika_specim_fx10_fx17" | "sftci_apple_tile" | "spectrofood_apple_cube_means"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "paprika_specim_fx10_fx17" => paprika(files, descriptor),
        "sftci_apple_tile" => apple_tile(files, descriptor),
        "spectrofood_apple_cube_means" => spectrofood(files, descriptor),
        _ => Err(invalid(format!("Missing original scene recipe for {id}"))),
    }
}

fn paprika(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(
        files,
        "paprika_spectra_unified_2023-2025_zenodo_package.zip",
    )?;
    let mut zip = archive(&source.bytes)?;
    let names = members(&mut zip, |name| {
        name.ends_with(".xlsx") || name == "CHECKSUMS.sha256"
    })?;
    let index = names
        .get("CHECKSUMS.sha256")
        .ok_or_else(|| invalid("Missing paprika checksum manifest"))?;
    let checksum = member(&mut zip, *index)?;
    let checksums = std::str::from_utf8(&checksum).map_err(invalid)?;
    let mut cameras = HashSet::new();
    let mut keys_per_camera = Vec::new();
    let mut projection = Projection::new(descriptor, strings(&["year", "native_sample"]))?;
    for line in checksums.lines() {
        let mut parts = line.split_whitespace();
        let digest = parts
            .next()
            .ok_or_else(|| invalid("Missing paprika workbook digest"))?;
        let name = parts
            .next()
            .ok_or_else(|| invalid("Missing paprika workbook name"))?;
        require(parts.next().is_none(), "Unexpected paprika checksum syntax")?;
        let camera = name
            .split('_')
            .next()
            .ok_or_else(|| invalid("Missing paprika camera name"))?;
        require(
            matches!(camera, "FX10" | "FX17") && cameras.insert(camera),
            "Unknown or repeated paprika imager",
        )?;
        let index = names
            .get(name)
            .ok_or_else(|| invalid(format!("Missing paprika workbook {name}")))?;
        let bytes = member(&mut zip, *index)?;
        require(
            sha256_hex_bytes(&bytes) == digest,
            "Paprika workbook checksum mismatch",
        )?;
        let grid = sheet(
            &BrowserFile {
                name: name.into(),
                bytes,
            },
            None,
            None,
        )?;
        let (header, rows) = table(&grid)?;
        require(
            rows.len() == 91 && header.len() > 2,
            "Unexpected paprika worksheet shape",
        )?;
        let index = fields(header, &["Muestra", "Año"])?;
        require(index == [0, 1], "Unexpected paprika sample columns")?;
        let axis = header[2..]
            .iter()
            .map(|name| {
                let suffix = name
                    .char_indices()
                    .nth(1)
                    .map(|(index, _)| &name[index..])
                    .ok_or_else(|| invalid("Missing paprika band coordinate"))?;
                Ok(suffix.replace('_', "."))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut years = HashSet::new();
        let mut keys = HashSet::new();
        projection.add(descriptor, camera, &axis, "", rows, |row| {
            let sample = &row[index[0]];
            let year = &row[index[1]];
            let id = format!("{year}_{sample}");
            require(
                !sample.trim().is_empty() && keys.insert(id.clone()),
                "Invalid paprika sample key",
            )?;
            years.insert(year.as_str());
            Ok((id, row[2..].to_vec(), vec![year.clone(), sample.clone()]))
        })?;
        require(
            years == HashSet::from(["2023", "2024", "2025"]),
            "Unexpected paprika acquisition years",
        )?;
        keys_per_camera.push(keys);
    }
    require(
        keys_per_camera.len() == 2
            && keys_per_camera[0].intersection(&keys_per_camera[1]).count() == 90,
        "Unexpected paprika cross-imager coverage",
    )?;
    projection.finish()
}

fn apple_tile(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let header = file(files, "square.hdr")?;
    let binary = file(files, "square")?;
    let mut scene = EnviScene::new_with_options(
        Path::new(&header.name),
        &header.bytes,
        Path::new(&binary.name),
        Cursor::new(binary.bytes.as_slice()),
        &EnviSceneOptions {
            expected_layout: Some(EnviLayoutExpectation {
                interleave: EnviInterleave::Bsq,
                data_type: 4,
                byte_order: EnviByteOrder::Little,
                header_offset: 0,
                exact_length: true,
            }),
            ..EnviSceneOptions::default()
        },
    )
    .map_err(invalid)?;
    let [height, width, bands] = scene.shape();
    require(
        [height, width, bands] == [64, 64, 120],
        "Unexpected apple tile extent",
    )?;
    let axis = scene
        .calibration()
        .map_err(invalid)?
        .wavelength
        .as_ref()
        .ok_or_else(|| invalid("Missing apple tile wavelength axis"))?;
    let axis: Vec<_> = axis.iter().map(f64::to_string).collect();
    let record = scene
        .read_window(CubeWindow::new(0, None, 0, None))
        .map_err(invalid)?;
    let signal = record
        .signals
        .into_values()
        .next()
        .ok_or_else(|| invalid("Missing apple tile signal"))?;
    require(
        signal.values.len() == height * width * bands,
        "Unexpected apple tile voxel count",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "tile"]))?;
    projection.add(
        descriptor,
        "Unassigned tile",
        &axis,
        "",
        signal.values.chunks_exact(bands).enumerate(),
        |(index, pixel)| {
            let id = format!("pixel_{}_{}", index / width, index % width);
            let values = pixel
                .iter()
                .map(|value| {
                    if value.is_nan() {
                        String::new()
                    } else {
                        value.to_string()
                    }
                })
                .collect();
            Ok((id, values, strings(&["square", "square"])))
        },
    )?;
    projection.finish()
}

fn spectrofood(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let raw = file(files, "Apple.mat")?;
    let mat = read_arrays(Path::new(&raw.name), &raw.bytes, u64::MAX).map_err(invalid)?;
    let mut arrays = HashMap::new();
    for array in mat.arrays {
        let name = array.name.clone();
        require(
            arrays.insert(name, array).is_none(),
            "Duplicate SpectroFood MATLAB array",
        )?;
    }
    let labels = arrays
        .remove("Labels")
        .ok_or_else(|| invalid("Missing SpectroFood apple codes"))?;
    let ArrayValues::Texts(labels) = labels.values.map_err(invalid)? else {
        return Err(invalid("Expected SpectroFood apple text codes"));
    };
    let labels: Vec<_> = labels
        .into_iter()
        .map(|label| label.trim().to_owned())
        .collect();
    let expected: HashSet<_> = (1..=240).map(|index| format!("A{index}")).collect();
    require(
        labels.len() == 240
            && labels.iter().cloned().collect::<HashSet<_>>() == expected
            && arrays
                .keys()
                .filter(|key| key.starts_with('A'))
                .cloned()
                .collect::<HashSet<_>>()
                == expected,
        "Unexpected SpectroFood apple code inventory",
    )?;
    let wavelengths = arrays
        .remove("Wavelengths")
        .ok_or_else(|| invalid("Missing SpectroFood wavelengths"))?;
    let ArrayValues::Numbers(wavelengths) = wavelengths.values.map_err(invalid)? else {
        return Err(invalid("Invalid SpectroFood wavelength type"));
    };
    let axis = wavelengths.values;
    require(axis.len() == 141, "Unexpected SpectroFood wavelength count")?;
    let mut summaries = Vec::with_capacity(labels.len());
    for name in &labels {
        let array = arrays
            .remove(name)
            .ok_or_else(|| invalid("Missing SpectroFood apple cube"))?;
        let [height, width, bands] = array.shape.as_slice() else {
            return Err(invalid(
                "Expected a three-dimensional SpectroFood apple cube",
            ));
        };
        let ArrayValues::Numbers(number) = array.values.map_err(invalid)? else {
            return Err(invalid("Expected a numeric SpectroFood apple cube"));
        };
        require(
            *bands == axis.len()
                && number.kind == NumberKind::Integer
                && height
                    .checked_mul(*width)
                    .and_then(|pixels| pixels.checked_mul(*bands))
                    == Some(number.values.len()),
            "Unexpected SpectroFood apple cube shape or storage class",
        )?;
        let mut sums = vec![0.0; *bands];
        let mut count = 0usize;
        for pixel in number.values.chunks_exact(*bands) {
            require(
                pixel.iter().all(|value| (0.0..=65535.0).contains(value)),
                "Unexpected SpectroFood source sample",
            )?;
            if pixel.iter().any(|&value| value != 0.0) {
                for (sum, &value) in sums.iter_mut().zip(pixel) {
                    *sum += value;
                }
                count += 1;
            }
        }
        require(count > 0, "SpectroFood apple cube contains only background")?;
        let values = sums
            .into_iter()
            .map(|sum| (sum / count as f64).to_string())
            .collect::<Vec<_>>();
        summaries.push((count.to_string(), values));
    }
    let reference = file(files, "SpectroFood_dataset.csv")?;
    let records = read_delimited_records(&reference.bytes, ',', false, None).map_err(invalid)?;
    let mut headings = records.iter().enumerate().filter(|(_, row)| {
        row.first().is_some_and(|value| value == "Apple")
            && row.get(1).is_some_and(|value| value == "Dry matter")
    });
    let (index, row) = headings
        .next()
        .ok_or_else(|| invalid("Missing SpectroFood apple reference section"))?;
    require(
        headings.next().is_none()
            && row.len() >= 143
            && row[2..143]
                .iter()
                .map(|value| number(value))
                .collect::<Result<Vec<_>>>()?
                == axis,
        "Unexpected SpectroFood apple reference grid",
    )?;
    let data = records
        .get(index + 1..index + 241)
        .ok_or_else(|| invalid("Incomplete SpectroFood apple table"))?;
    let mut lookup = HashMap::new();
    for row in data {
        require(
            row.len() >= 143 && lookup.insert(row[0].as_str(), row).is_none(),
            "Invalid or duplicate SpectroFood reference key",
        )?;
    }
    let axis: Vec<_> = axis.iter().map(f64::to_string).collect();
    let mut computed = Vec::new();
    let mut published = Vec::new();
    for (name, (count, spectrum)) in labels.into_iter().zip(summaries) {
        let reference = lookup
            .remove(name.as_str())
            .ok_or_else(|| invalid("Missing SpectroFood apple laboratory reference"))?;
        number(&reference[1])?;
        require(
            reference[2..143]
                .iter()
                .all(|value| !value.trim().is_empty()),
            "Incomplete SpectroFood published mean",
        )?;
        let fields = vec![count, reference[1].clone()];
        computed.push((name.clone(), spectrum, fields.clone()));
        published.push((name, reference[2..143].to_vec(), fields));
    }
    let mut projection = Projection::new(descriptor, strings(&["pixel_count"]))?;
    projection.add(descriptor, "Nonzero pixel means", &axis, "", computed, Ok)?;
    projection.add(
        descriptor,
        "Published apple means",
        &axis,
        "",
        published,
        Ok,
    )?;
    projection.finish()
}

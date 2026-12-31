// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Central cap spectra and sample-keyed dry matter from the author exports.
use super::heritage::{check, count, csv_cell, missing, monotone, number, records};
use super::{invalid, Block, BrowserFile, Result};
use nirs4all_formats::{ArrayValues, NumberKind};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub(super) fn project_source(files: &[BrowserFile], index: usize) -> Result<Block> {
    count(files, 6)?;
    check(index < 5, "Unknown mushroom source")?;
    let input = &files[index];
    check(
        input.bytes.get(126..128) == Some(b"IM"),
        "Unexpected little-endian mushroom MAT v5 export",
    )?;
    // These pinned MAT v5 cubes are uncompressed float64 arrays. Only the
    // selected original reaches Formats, so other cubes never need decoding.
    let mut mat = nirs4all_formats::read_arrays(
        Path::new(&input.name),
        &input.bytes,
        input.bytes.len() as u64,
    )
    .map_err(invalid)?
    .arrays;
    check(mat.len() == 52, "Unexpected mushroom cube inventory")?;
    let axis = mat.pop().unwrap();
    let labels = mat.pop().unwrap();
    check(
        axis.name == "Wavelengths" && labels.name == "Labels",
        "Missing mushroom grid or sample labels",
    )?;
    let ArrayValues::Numbers(axis) = axis.values.map_err(invalid)? else {
        return Err(invalid("Expected numerical mushroom wavelengths"));
    };
    let ArrayValues::Texts(labels) = labels.values.map_err(invalid)? else {
        return Err(invalid("Expected text mushroom sample keys"));
    };
    let axis = axis.values;
    check(
        axis.len() == 204
            && axis.iter().all(|value| value.is_finite())
            && monotone(&axis)
            && labels.len() == 50,
        "Changed mushroom grid or sample count",
    )?;
    let mut targets = dry_matter(&files[5].bytes, &axis)?;
    let names = [
        "observation_id",
        "sample_id",
        "rows",
        "columns",
        "row_start",
        "row_stop",
        "column_start",
        "column_stop",
        "pixel_count",
    ];
    let mut metadata: Vec<_> = names
        .into_iter()
        .map(|name| (name.into(), Vec::with_capacity(labels.len())))
        .collect();
    let mut values = Vec::with_capacity(labels.len());
    let mut fractions = Vec::with_capacity(labels.len());
    let mut seen = HashSet::new();
    for (cube, label) in mat.into_iter().zip(&labels) {
        let key = label.trim();
        check(
            cube.name == key
                && key.len() == 4
                && key.starts_with('M')
                && key[1..].bytes().all(|value| value.is_ascii_digit())
                && seen.insert(key),
            "Unexpected or duplicate mushroom sample key",
        )?;
        let [height, width, bands] = cube.shape.as_slice() else {
            return Err(invalid("Expected a mushroom hyperspectral cube"));
        };
        let (height, width, bands) = (*height, *width, *bands);
        check(
            (10..=512).contains(&height) && (10..=512).contains(&width) && bands == axis.len(),
            "Unexpected mushroom cube dimensions",
        )?;
        let ArrayValues::Numbers(cube) = cube.values.map_err(invalid)? else {
            return Err(invalid("Expected numerical mushroom cubes"));
        };
        check(
            cube.kind == NumberKind::Float && cube.values.len() == height * width * bands,
            "Unexpected mushroom MAT cube data type",
        )?;
        let (r0, r1, c0, c1) = (height * 2 / 5, height * 3 / 5, width * 2 / 5, width * 3 / 5);
        let pixel_count = (r1 - r0) * (c1 - c0);
        let mut mean = vec![0.0; bands];
        for column in c0..c1 {
            for row in r0..r1 {
                let offset = (row * width + column) * bands;
                for (sum, &value) in mean.iter_mut().zip(&cube.values[offset..offset + bands]) {
                    *sum += value;
                }
            }
        }
        for value in &mut mean {
            *value /= pixel_count as f64;
        }
        check(
            mean.iter().all(|value| value.is_finite()),
            "Nonfinite mushroom cap mean",
        )?;
        values.push(mean);
        let fraction = targets
            .remove(key)
            .ok_or_else(|| invalid("Missing keyed mushroom dry matter reference"))?;
        fractions.push(fraction.to_string());
        let row = [
            key.into(),
            key.into(),
            height.to_string(),
            width.to_string(),
            r0.to_string(),
            r1.to_string(),
            c0.to_string(),
            c1.to_string(),
            pixel_count.to_string(),
        ];
        for ((_, column), value) in metadata.iter_mut().zip(row) {
            column.push(value);
        }
    }
    Ok(Block {
        name: format!("caps_{}", index + 1),
        axis,
        x: values,
        metadata,
        targets: vec![("dry_matter_fraction".into(), fractions)],
    })
}

fn dry_matter(bytes: &[u8], axis: &[f64]) -> Result<HashMap<String, f64>> {
    let table = records(bytes, b',')?;
    let headers: Vec<_> = table
        .iter()
        .filter(|row| row.get(0) == Some("Mush No"))
        .collect();
    check(
        headers.len() == 1 && headers[0].get(1) == Some("Dry matter"),
        "Unexpected mushroom reference header",
    )?;
    let header = headers[0];
    check(
        header.len() >= 206 && header.iter().skip(206).all(missing),
        "Unexpected mushroom reference grid width",
    )?;
    let reference_axis = header
        .iter()
        .skip(2)
        .take(204)
        .map(number)
        .collect::<Result<Vec<_>>>()?;
    check(
        reference_axis == axis,
        "Incompatible mushroom and reference wavelength grids",
    )?;
    let mut fractions = HashMap::new();
    for row in &table {
        let Some(key) = row.get(0).and_then(|label| label.strip_prefix('M')) else {
            continue;
        };
        if key.is_empty()
            || key.starts_with('0')
            || !key.bytes().all(|value| value.is_ascii_digit())
        {
            continue;
        }
        let sample: usize = key.parse().map_err(invalid)?;
        let fraction = number(csv_cell(row, 1)?)?;
        check(
            (0.0..=1.0).contains(&fraction)
                && row.len() >= 206
                && row.iter().skip(206).all(missing)
                && fractions
                    .insert(format!("M{sample:03}"), fraction)
                    .is_none(),
            "Unexpected mushroom dry matter row or repeated key",
        )?;
    }
    check(
        fractions.len() == 250,
        "Unexpected mushroom reference coverage",
    )?;
    Ok(fractions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mushroom_references_use_normalized_sample_keys_and_the_native_grid() {
        use std::fmt::Write;

        let axis: Vec<_> = (400..604).map(f64::from).collect();
        let mut csv = format!(
            "Mush No,Dry matter,{}\n",
            axis.iter()
                .map(f64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
        let spectra = ",0".repeat(axis.len());
        for sample in (1..=250).rev() {
            writeln!(csv, "M{sample},{}{spectra}", f64::from(sample) / 1000.0).unwrap();
        }
        let table = dry_matter(csv.as_bytes(), &axis).unwrap();
        assert_eq!(table["M001"], 0.001);
        assert_eq!(table["M250"], 0.25);

        let mut changed = axis;
        changed[0] = 399.0;
        assert!(dry_matter(csv.as_bytes(), &changed).is_err());
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! RWTH Raman mixtures in the authors' positional pairing.

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use super::{
    invalid,
    lot_c::{make_block, number},
    Block, BrowserFile, Column, Result,
};

const WIDTH: usize = 11_084;

pub(super) fn project(
    id: &str,
    source: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Block> {
    let (n, components, spectra_name, concentration_name, vertical) =
        match id.strip_prefix("new_dec26_").unwrap_or(id) {
            "s0188" => (45, 5, "spectra_11084.csv", "concentrations_5D.csv", true),
            "s0189" => (30, 3, "raman_11084.csv", "concentrations_3D.csv", false),
            _ => return Err(invalid(format!("Unknown RWTH dataset {id:?}"))),
        };
    if source != "X" || files.len() != 2 {
        return Err(invalid(
            "Expected the Raman CSV and its RWTH concentration CSV",
        ));
    }

    let read = |name| {
        let file = files
            .iter()
            .find(|file| file.name == name)
            .ok_or_else(|| invalid(format!("Missing RWTH original {name:?}")))?;
        read_delimited_records(&file.bytes, ',', true, None).map_err(invalid)
    };
    let spectra = read(spectra_name)?;
    let (header, data) = spectra
        .split_first()
        .ok_or_else(|| invalid("Missing RWTH Raman header"))?;
    let (height, width, title) = if vertical {
        (WIDTH, n + 1, "Raman shift")
    } else {
        (n + 1, WIDTH, "Raman shift_intensities")
    };
    if header.first().map(String::as_str) != Some(title)
        || data.len() != height
        || data.iter().any(|row| row.len() != width)
    {
        return Err(invalid("Unexpected RWTH Raman dimensions or header"));
    }
    let mut axis = Vec::with_capacity(WIDTH);
    let mut x = Vec::with_capacity(n);
    if vertical {
        x.resize_with(n, || Vec::with_capacity(WIDTH));
        for row in data {
            axis.push(finite(&row[0])?);
            for (spectrum, token) in x.iter_mut().zip(&row[1..]) {
                spectrum.push(finite(token)?);
            }
        }
    } else {
        axis.extend(
            data[0]
                .iter()
                .map(|token| finite(token))
                .collect::<Result<Vec<_>>>()?,
        );
        for row in &data[1..] {
            x.push(
                row.iter()
                    .map(|token| finite(token))
                    .collect::<Result<_>>()?,
            );
        }
    }
    if axis
        .iter()
        .enumerate()
        .any(|(i, v)| (v - (99.9 + i as f64 * 0.3)).abs() > 0.001)
    {
        return Err(invalid("Raman axis differs from the published RWTH grid"));
    }

    let concentrations = read(concentration_name)?;
    let (labels, data) = concentrations
        .split_first()
        .ok_or_else(|| invalid("Missing RWTH concentration header"))?;
    let targets = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|variable| variable["role"] == "target")
        .map(|variable| {
            variable["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing RWTH target name"))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut columns = concentrations_columns(labels, data, &targets, n, components)?;
    // Dataset identity is unavailable. The row pairing follows the published
    // loader, using the original orientation and order of each source CSV.
    columns.push(("alignment".into(), vec!["published_order_only".into(); n]));
    let observations = (1..=n).map(|row| format!("X1:row:{row}")).collect();
    let mut block = make_block(axis, x, columns, None, Some(observations), &targets)?;
    block.name = source.into();
    Ok(block)
}

fn concentrations_columns(
    labels: &[String],
    rows: &[Vec<String>],
    targets: &[&str],
    n: usize,
    components: usize,
) -> Result<Vec<Column>> {
    if labels.len() != components || targets.len() != components || rows.len() != n {
        return Err(invalid("Unexpected RWTH concentration dimensions"));
    }
    let positions = targets
        .iter()
        .map(|name| {
            let mut positions = labels
                .iter()
                .enumerate()
                .filter(|(_, key)| key.as_str() == *name);
            let (position, _) = positions
                .next()
                .ok_or_else(|| invalid(format!("Missing RWTH concentration {name:?}")))?;
            if positions.next().is_some() {
                return Err(invalid(format!("Repeated RWTH concentration {name:?}")));
            }
            Ok(position)
        })
        .collect::<Result<Vec<_>>>()?;
    let mut columns: Vec<Column> = targets
        .iter()
        .map(|name| ((*name).into(), Vec::with_capacity(n)))
        .collect();
    for row in rows {
        if row.len() != components {
            return Err(invalid("Unexpected RWTH concentration width"));
        }
        let sum = row.iter().map(|token| finite(token)).sum::<Result<f64>>()?;
        if (sum - 1.0).abs() > 0.00101 {
            return Err(invalid(
                "RWTH mole fractions do not sum to one within the published tolerance",
            ));
        }
        for (&position, (_, values)) in positions.iter().zip(&mut columns) {
            values.push(row[position].trim().to_owned());
        }
    }
    Ok(columns)
}

fn finite(token: &str) -> Result<f64> {
    let value = number(token)?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid("Nonfinite RWTH table value"))
    }
}

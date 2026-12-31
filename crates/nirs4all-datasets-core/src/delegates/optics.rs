// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Archive-specific optical selections. Wavelength grids and observation grain
//! follow the originating files and the reviewed conversion.

use std::io::{Cursor, Read};

use super::*;

mod closure;
mod followup;
mod stellar;

const ROUTES: &[(&str, &str, usize)] = &[
    ("nir_atr_archive", "S0004", 2),
    ("hfq_infrared", "S0086", 1),
    ("ir_archive_grid", "S0099", 7),
    ("raman_grid_1376", "S0165", 1),
    ("raman_native_axes", "S0167", 1),
    ("pe_raman_reference", "S0183", 1),
    ("unlabelled_optical_traces", "S0186", 1),
    ("igrins_k_stellar_atlas", "S0275", 83),
    ("infrared_reference_exports", "S0488", 1),
    ("ftir_material_references", "S0496", 2),
    ("polyethylene_weathering", "S0533", 1),
    ("mean_raman_polymer_series", "S0534", 1),
    ("raman_map_averages", "S0565", 5),
    ("optical_text_grid", "S0569", 3),
    ("asc_native_grids", "S0581", 4),
    ("serum_spike_sers", "S0622", 2),
    ("unlinked_raman_tsv", "S0741", 1),
    ("shared_raman_archive", "S0752", 1),
];

pub(super) fn supports(id: &str) -> bool {
    ROUTES.iter().any(|(route, _, _)| id == *route)
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let (_, layout, count) = ROUTES
        .iter()
        .find(|(route, _, _)| id == *route)
        .ok_or_else(|| invalid("Unsupported optical projection"))?;
    if *layout == "S0275"
        && !files
            .iter()
            .any(|file| file.name == stellar::REFERENCE_NAME)
    {
        return Err(invalid(
            "IGRINS requires the verified private stellar reference JSON",
        ));
    }
    if files.len() != *count {
        return Err(invalid(format!(
            "{id}: expected {count} selected resources"
        )));
    }
    match *layout {
        "S0275" => stellar::read(files),
        "S0086" | "S0183" | "S0533" | "S0534" | "S0622" => followup::read(layout, &files[0]),
        _ => closure::read(layout, files),
    }
}

fn open_zip(file: &BrowserFile) -> Result<zip::ZipArchive<Cursor<&[u8]>>> {
    zip::ZipArchive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

fn read_member(member: &mut impl Read, buffer: &mut Vec<u8>) -> Result<()> {
    buffer.clear();
    member.read_to_end(buffer).map_err(invalid)?;
    Ok(())
}

fn increasing(axis: &[f64]) -> bool {
    axis.windows(2).all(|pair| pair[0] < pair[1])
}

fn valid_axis(axis: &[f64]) -> bool {
    axis.len() > 1
        && axis.iter().all(|coordinate| coordinate.is_finite())
        && (increasing(axis) || axis.windows(2).all(|pair| pair[0] > pair[1]))
}

fn whitespace_rows<const N: usize>(bytes: &[u8]) -> Option<Vec<[f64; N]>> {
    let mut rows = Vec::new();
    for line in bytes.split(|&byte| byte == b'\n') {
        let uncommented = line.split(|&byte| byte == b'#').next()?;
        let text = std::str::from_utf8(uncommented).ok()?.trim_ascii();
        if text.is_empty() {
            continue;
        }
        let mut words = text.split_ascii_whitespace();
        let mut row = [0.; N];
        for value in &mut row {
            *value = words.next()?.parse().ok()?;
        }
        if words.next().is_some() {
            return None;
        }
        rows.push(row);
    }
    Some(rows)
}

fn block(
    name: impl Into<String>,
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    metadata: Vec<(String, Vec<String>)>,
    targets: Vec<(String, Vec<String>)>,
) -> Result<Block> {
    if !valid_axis(&axis)
        || x.is_empty()
        || x.iter().any(|row| row.len() != axis.len())
        || x.iter().flatten().any(|value| value.is_infinite())
        || !x.iter().flatten().any(|value| value.is_finite())
    {
        return Err(invalid("Invalid optical axis or signal matrix"));
    }
    Ok(Block {
        name: name.into(),
        axis,
        x,
        metadata,
        targets,
    })
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Author-defined regions, registered layers, and reference-linked spectra.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

use super::{invalid, Block, BrowserFile, Column, Result};

mod astronomy;
mod coastal;
mod cubes;
mod regions;
mod vector;
mod workbooks;

type Archive<'a> = zip::ZipArchive<Cursor<&'a [u8]>>;

struct Row {
    x: Vec<f64>,
    fields: Vec<String>,
}

fn archive(bytes: &[u8]) -> Result<Archive<'_>> {
    zip::ZipArchive::new(Cursor::new(bytes)).map_err(invalid)
}

fn member(archive: &mut Archive<'_>, name: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    archive
        .by_name(name)
        .map_err(invalid)?
        .read_to_end(&mut bytes)
        .map_err(invalid)?;
    Ok(bytes)
}

fn member_names(archive: &Archive<'_>) -> Result<Vec<String>> {
    archive
        .file_names()
        .map(|name| name.map(std::borrow::Cow::into_owned).map_err(invalid))
        .collect()
}

fn stem(name: &str) -> &str {
    let file = name.rsplit('/').next().unwrap_or(name);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

fn validate(condition: bool, message: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(invalid(message))
    }
}

fn finite(text: &str) -> Result<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid("Expected a finite source number"))
}

fn make_block(
    name: impl Into<String>,
    axis: Vec<f64>,
    rows: Vec<Row>,
    metadata: &[&str],
    targets: &[&str],
) -> Result<Block> {
    validate(
        axis.len() > 1
            && axis.iter().all(|coordinate| coordinate.is_finite())
            && (axis.windows(2).all(|pair| pair[0] < pair[1])
                || axis.windows(2).all(|pair| pair[0] > pair[1])),
        "Expected a finite, strictly monotonic grid",
    )?;
    let count = rows.len();
    let mut columns: Vec<Column> = metadata
        .iter()
        .chain(targets.iter())
        .map(|&name| (name.into(), Vec::with_capacity(count)))
        .collect();
    let mut x = Vec::with_capacity(count);
    let mut ids = HashSet::new();
    for row in rows {
        validate(
            row.x.len() == axis.len() && row.fields.len() == columns.len(),
            "Unexpected spatial row width",
        )?;
        validate(
            !row.fields[0].is_empty() && ids.insert(row.fields[0].clone()),
            "Duplicate spatial observation ID",
        )?;
        validate(
            !row.x.iter().any(|value| value.is_infinite()),
            "Infinite signal",
        )?;
        for ((_, column), field) in columns.iter_mut().zip(row.fields) {
            column.push(field);
        }
        x.push(row.x);
    }
    validate(
        x.iter().flatten().any(|value| value.is_finite()),
        "No finite spatial observations",
    )?;
    let targets = columns.split_off(metadata.len());
    Ok(Block {
        name: name.into(),
        axis,
        x,
        metadata: columns,
        targets,
    })
}

struct GridGroups {
    groups: Vec<(Vec<f64>, Vec<Row>)>,
    positions: HashMap<Vec<u64>, usize>,
}

impl GridGroups {
    fn new() -> Self {
        Self {
            groups: Vec::new(),
            positions: HashMap::new(),
        }
    }

    fn push(&mut self, axis: Vec<f64>, row: Row) {
        let grid = axis.iter().map(|value| value.to_bits()).collect();
        let index = *self.positions.entry(grid).or_insert_with(|| {
            self.groups.push((axis, Vec::new()));
            self.groups.len() - 1
        });
        self.groups[index].1.push(row);
    }

    fn blocks(self, prefix: &str, metadata: &[&str], targets: &[&str]) -> Result<Vec<Block>> {
        self.groups
            .into_iter()
            .enumerate()
            .map(|(index, (axis, rows))| {
                make_block(
                    format!("{prefix}_{:03}", index + 1),
                    axis,
                    rows,
                    metadata,
                    targets,
                )
            })
            .collect()
    }
}

type Reader = fn(&[BrowserFile]) -> Result<Vec<Block>>;

fn reader(id: &str) -> Option<(usize, Reader)> {
    Some(match id {
        "magoss_standards" => (13, astronomy::standards),
        "drone_context_regions" => (1, regions::context),
        "drone_polymer_regions" => (1, regions::drone),
        "hyrank_land_cover" => (1, regions::hyrank),
        "jeon_training_pixels" => (1, workbooks::training),
        "silicon_ingot_scans" => (1, cubes::ingots),
        "mwir_plastic_masks" => (1, cubes::masks),
        "beehive_panels" => (4, cubes::beehive),
        "philpot_soil_drying" => (4, workbooks::soil),
        "porous_stone_saturation" => (1, cubes::stones),
        "venere_lines" => (6, cubes::venere),
        "spex_stellar_flux" => (2, astronomy::stars),
        "microplastic_scene" => (1, cubes::micro),
        "jeon_group1_residual" => (3, workbooks::residual),
        "zimmermann_plastic_plots" => (1, vector::products),
        "asr_omnic_query_plots" => (1, vector::reports),
        "ghorai_coastal_debris" => (25, coastal::read),
        _ => return None,
    })
}

pub(super) fn supports(id: &str) -> bool {
    reader(id).is_some()
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let (count, read) = reader(id).ok_or_else(|| invalid("Unsupported spatial projection"))?;
    if files.len() != count {
        return Err(invalid(format!(
            "{id}: expected {count} selected resources"
        )));
    }
    read(files)
}

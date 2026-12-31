// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source infrared tables, workbooks, and archives.

use super::{invalid, Block, BrowserFile, Result};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

pub(crate) mod columnar;
pub(super) mod tables;
pub(super) mod workbooks;

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "s0412"
            | "s0426"
            | "s0435"
            | "s0436"
            | "s0441"
            | "s0445"
            | "s0448"
            | "s0458"
            | "s0462"
            | "s0463"
            | "s0464"
            | "s0467"
            | "s0473"
            | "s0474"
            | "s0475"
            | "s0503"
            | "s0505"
            | "s0510"
    )
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut blocks = match id {
        "s0412" => tables::two_series(files),
        "s0426" => tables::column_series(file(files, 0)?),
        "s0435" => workbooks::figure(file(files, 0)?, &[2, 3]),
        "s0436" => workbooks::figure(file(files, 0)?, &[2]),
        "s0441" => tables::leaf_fractions(file(files, 1)?),
        "s0445" => tables::film_profiles(file(files, 0)?),
        "s0448" => tables::time_series(files),
        "s0458" => columnar::simulated_frequencies(files, None),
        "s0462" | "s0463" => tables::plant_series(files),
        "s0464" => tables::microplastic_database(file(files, 1)?),
        "s0467" => tables::cross_sections(file(files, 0)?),
        "s0473" => tables::microscan(file(files, 0)?),
        "s0474" => tables::specimens(file(files, 1)?),
        "s0475" => columnar::multimodal_simulation(file(files, 0)?, None),
        "s0503" => columnar::structural_indicators(file(files, 0)?),
        "s0505" => workbooks::protein_composition(files),
        "s0510" => workbooks::condition_series(file(files, 2)?),
        _ => return Err(invalid(format!("No native infrared delegate for {id}"))),
    }?;
    if blocks.is_empty() {
        return Err(invalid(format!("{id}: missing infrared spectra")));
    }
    let multisource = blocks.len() > 1;
    for (index, block) in blocks.iter_mut().enumerate() {
        name_source(block, multisource.then_some(index));
    }
    Ok(blocks)
}

pub(super) fn large_source(id: &str, files: &[BrowserFile], source_index: usize) -> Result<Block> {
    let mut blocks = match id {
        "s0458" => columnar::simulated_frequencies(files, Some(source_index)),
        "s0475" => columnar::multimodal_simulation(file(files, 0)?, Some(source_index)),
        _ => {
            return Err(invalid(format!(
                "No source-specific infrared delegate for {id}"
            )))
        }
    }?;
    let mut block = blocks
        .pop()
        .ok_or_else(|| invalid("Missing original infrared source"))?;
    name_source(&mut block, Some(source_index));
    Ok(block)
}

fn name_source(block: &mut Block, index: Option<usize>) {
    if let Some(index) = index {
        block.name = format!("X{}", index + 1);
        let prefix = format!("{}:", block.name);
        for id in &mut block.metadata[0].1 {
            id.insert_str(0, &prefix);
        }
    } else {
        block.name = "X".into();
    }
    // Generated canonical sample identities have the same source scope.
    if !block.metadata.iter().any(|(name, _)| name == "sample_id") {
        let ids = block.metadata[0].1.clone();
        block.metadata.insert(1, ("sample_id".into(), ids));
    }
}

pub(super) fn file(files: &[BrowserFile], index: usize) -> Result<&BrowserFile> {
    files.get(index).ok_or_else(|| {
        invalid(format!(
            "Missing infrared delegate input at original position {}",
            index + 1
        ))
    })
}

pub(super) type Archive<'a> = zip::ZipArchive<Cursor<&'a [u8]>>;
pub(super) type Columns = Vec<(String, Vec<String>)>;

pub(super) fn archive(file: &BrowserFile) -> Result<Archive<'_>> {
    zip::ZipArchive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

pub(super) fn entry_name<'a>(archive: &'a Archive<'_>, index: usize) -> Result<Cow<'a, str>> {
    archive
        .name_for_index(index)
        .ok_or_else(|| invalid("Missing infrared archive member"))?
        .map_err(invalid)
}

pub(super) fn one_member(archive: &Archive<'_>, suffix: &str) -> Result<usize> {
    let mut selected = None;
    for index in 0..archive.len() {
        let name = entry_name(archive, index)?;
        if name.ends_with(suffix) && !name.contains("__MACOSX") && selected.replace(index).is_some()
        {
            return Err(invalid(format!(
                "Duplicate archive members ending in {suffix}"
            )));
        }
    }
    selected.ok_or_else(|| invalid(format!("Missing archive member ending in {suffix}")))
}

pub(super) fn member(archive: &mut Archive<'_>, index: usize) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    archive
        .by_index(index)
        .map_err(invalid)?
        .read_to_end(&mut data)
        .map_err(invalid)?;
    Ok(data)
}

pub(super) fn number(text: &str) -> Result<f64> {
    text.trim()
        .parse()
        .map_err(|_| invalid("Expected a numeric spectral value"))
}

pub(super) fn make_block(
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    mut metadata: Columns,
    samples: Option<Vec<String>>,
    obs: Option<Vec<String>>,
    target_names: &[&str],
) -> Result<Block> {
    let n = x.len();
    let increasing = axis.first() <= axis.last();
    if axis.is_empty()
        || n == 0
        || !axis.iter().all(|v| v.is_finite())
        || !axis.windows(2).all(|pair| {
            if increasing {
                pair[0] < pair[1]
            } else {
                pair[0] > pair[1]
            }
        })
        || x.iter().any(|row| row.len() != axis.len())
    {
        return Err(invalid("Invalid infrared matrix shape or native axis"));
    }
    let obs = match obs {
        Some(ids) => {
            if ids.len() != n
                || ids.iter().any(|id| id.trim().is_empty())
                || ids.iter().collect::<HashSet<_>>().len() != n
            {
                return Err(invalid(
                    "Missing or repeated infrared observation identifiers",
                ));
            }
            ids
        }
        None => (1..=n).map(|row| format!("r{row}")).collect(),
    };
    if let Some(samples) = samples {
        if samples.len() != n || samples.iter().any(|id| id.trim().is_empty()) {
            return Err(invalid("Missing infrared sample or group identifier"));
        }
        metadata.insert(0, ("sample_id".into(), samples));
    }
    metadata.insert(0, ("observation_id".into(), obs));
    if metadata.iter().any(|(_, values)| values.len() != n) {
        return Err(invalid(
            "Infrared metadata and spectra have different row counts",
        ));
    }
    let mut target_columns = Vec::with_capacity(target_names.len());
    for &name in target_names {
        let position = metadata
            .iter()
            .position(|(key, _)| key == name)
            .ok_or_else(|| invalid(format!("Missing declared infrared target {name}")))?;
        target_columns.push(metadata.remove(position));
    }
    Ok(Block {
        name: String::new(),
        axis,
        x,
        metadata,
        targets: target_columns,
    })
}

struct GridBlock {
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    columns: Columns,
    samples: Option<Vec<String>>,
}

struct Grids<'a> {
    indices: HashMap<Vec<u64>, usize>,
    blocks: Vec<GridBlock>,
    columns: &'a [&'a str],
    targets: &'a [&'a str],
}

impl<'a> Grids<'a> {
    fn new(columns: &'a [&'a str], targets: &'a [&'a str]) -> Self {
        Self {
            indices: HashMap::new(),
            blocks: Vec::new(),
            columns,
            targets,
        }
    }

    fn add(
        &mut self,
        axis: Vec<f64>,
        y: Vec<f64>,
        fields: impl IntoIterator<Item = String>,
        sample: Option<String>,
    ) {
        let id = self
            .indices
            .entry(axis.iter().map(|value| value.to_bits()).collect())
            .or_insert_with(|| {
                let id = self.blocks.len();
                self.blocks.push(GridBlock {
                    axis,
                    x: Vec::new(),
                    columns: self
                        .columns
                        .iter()
                        .map(|name| (name.to_string(), Vec::new()))
                        .collect(),
                    samples: sample.as_ref().map(|_| Vec::new()),
                });
                id
            });
        let block = &mut self.blocks[*id];
        for ((_, column), value) in block.columns.iter_mut().zip(fields) {
            column.push(value);
        }
        if let Some(samples) = &mut block.samples {
            samples.push(sample.unwrap_or_default());
        }
        block.x.push(y);
    }

    fn finish(self) -> Result<Vec<Block>> {
        self.blocks
            .into_iter()
            .map(|block| {
                make_block(
                    block.axis,
                    block.x,
                    block.columns,
                    block.samples,
                    None,
                    self.targets,
                )
            })
            .collect()
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native projections of the pinned December original-source cohort.
use super::heritage::{
    bits, cell, check, column, count, csv_cell, csv_col, csv_head, dimensions, first_sheet, label,
    member, missing, monotone, names, number, numeric_col, numeric_text, records, scalar, sheet,
    text, workbook, zip, Archive, Sheet,
};
use super::{invalid, Block, BrowserFile, Result};
use calamine::{Data, Reader};
use std::collections::{HashMap, HashSet};

mod ferment;
mod infrared;
mod legacy;
mod original;

pub(super) use infrared::static_ir;

type Project = fn(&[BrowserFile]) -> Result<Vec<Block>>;

fn reader(id: &str) -> Option<Project> {
    Some(match id {
        "s0054" => original::spectrofood,
        "s0061" => original::soil_2019,
        "s0062" => original::wallis,
        "s0067" => original::photo_catalyst,
        "s0119" => original::pollen,
        "s0137" => original::soil_2007,
        "s0170" => original::methanol,
        "s0172" => original::plastics,
        "s0187" => original::raspi,
        "s0244" => legacy::sieved,
        "s0253" => legacy::aqueous,
        "s0370" => legacy::silicon,
        "s0395" => legacy::transfer,
        "s0519" => ferment::chapter,
        "s0570" => |files| ferment::fuel(files, "S0570"),
        "s0571" => |files| ferment::fuel(files, "S0571"),
        "s0620" => legacy::sers,
        _ => return None,
    })
}

pub(super) fn supports(id: &str) -> bool {
    id == "s0095" || reader(id).is_some()
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    reader(id).ok_or_else(|| invalid(format!("Unknown December projection {id}")))?(files)
}

fn file<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| invalid(format!("Missing original file {name}")))
}

fn unique_member(archive: &mut Archive<'_>, pred: impl Fn(&str) -> bool) -> Result<String> {
    let found = names(archive, pred);
    check(
        found.len() == 1,
        "Missing or ambiguous source archive member",
    )?;
    Ok(found.into_iter().next().unwrap())
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn numeric_or_na(value: &str) -> Result<f64> {
    if missing(value) {
        Ok(f64::NAN)
    } else {
        number(value)
    }
}

fn sheet_value(table: &Sheet, row: usize, column: usize) -> Result<String> {
    match cell(table, row, column) {
        Data::Empty => Ok(String::new()),
        Data::String(value) => Ok(value.clone()),
        Data::Float(value) => Ok(value.to_string()),
        Data::Int(value) => Ok(value.to_string()),
        _ => Err(invalid("Unexpected worksheet cell type")),
    }
}

struct Rows {
    name: String,
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    cols: Vec<(String, Vec<String>)>,
}

impl Rows {
    fn new(name: impl Into<String>, axis: Vec<f64>, fields: &[&str]) -> Self {
        Self {
            name: name.into(),
            axis,
            x: Vec::new(),
            cols: fields
                .iter()
                .map(|name| (name.to_string(), Vec::new()))
                .collect(),
        }
    }

    fn push(&mut self, x: Vec<f64>, values: Vec<String>) -> Result<()> {
        check(
            values.len() == self.cols.len() && x.len() == self.axis.len(),
            "Unexpected retained observation width",
        )?;
        self.x.push(x);
        for ((_, column), value) in self.cols.iter_mut().zip(values) {
            column.push(value);
        }
        Ok(())
    }

    fn finish(self, targets: &[&str]) -> Result<Block> {
        check(
            self.axis.len() > 1 && self.axis.iter().all(|v| v.is_finite()) && monotone(&self.axis),
            "Invalid native coordinate sequence",
        )?;
        check(
            !self.x.is_empty() && self.x.iter().flatten().all(|v| !v.is_infinite()),
            "Invalid native spectral signal",
        )?;
        check(
            self.cols
                .first()
                .is_some_and(|(key, _)| key == "observation_id"),
            "Missing observation identity",
        )?;
        let mut ids = HashSet::new();
        check(
            self.cols[0]
                .1
                .iter()
                .all(|id| !id.is_empty() && ids.insert(id)),
            "Repeated or empty observation identity",
        )?;
        let (targets, metadata) = self
            .cols
            .into_iter()
            .partition(|(key, _)| targets.contains(&key.as_str()));
        Ok(Block {
            name: self.name,
            axis: self.axis,
            x: self.x,
            metadata,
            targets,
        })
    }
}

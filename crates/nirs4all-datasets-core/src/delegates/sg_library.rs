// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Retain separate SGSpecDB grids in encounter order, with no interpolation.
use super::{
    invalid,
    lot_c::{archive, make_block, member, one_member},
    lot_d::archives::quarantine_conflicts,
    Block, BrowserFile, Column, Result,
};
use serde_json::Value;
use std::collections::HashMap;

pub(super) fn project(id: &str, source: &str, file: &BrowserFile, d: &Value) -> Result<Block> {
    let mut zip = archive(file)?;
    let records = one_member(&zip, ".sgdr")?;
    let definitions = one_member(&zip, ".sgdd")?;
    let data = nirs4all_formats::read_sgspecdb(
        &member(&mut zip, records)?,
        &member(&mut zip, definitions)?,
    )
    .map_err(invalid)?;
    let mut lookup = HashMap::new();
    let mut grids: Vec<Vec<nirs4all_formats::SgSpectrum>> = Vec::new();
    for row in data {
        let key: Vec<_> = row.axis.iter().map(|v| v.to_bits()).collect();
        let k = *lookup.entry(key).or_insert_with(|| {
            grids.push(Vec::new());
            grids.len() - 1
        });
        grids[k].push(row);
    }
    let declared = d["sources"].as_array().unwrap();
    if grids.len() != declared.len() {
        return Err(invalid(
            "SGSpecDB grid count differs from the declared library",
        ));
    }
    let targets = d["variables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| v["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    let mut blocks = Vec::new();
    for (group, spec) in grids.into_iter().zip(declared) {
        let key = spec["source_id"].as_str().unwrap();
        let axis = group[0].axis.clone();
        let mut columns: Vec<Column> = vec![("sg_label".into(), Vec::new())];
        columns.extend(group[0].fields.keys().map(|f| {
            (
                format!("sg_{}", f.to_ascii_lowercase().replace([' ', '/'], "_")),
                Vec::new(),
            )
        }));
        let mut ids = Vec::new();
        let mut x = Vec::new();
        for row in group {
            ids.push(format!("{key}:{}", row.key));
            columns[0].1.push(row.label);
            for (field, v) in columns[1..].iter_mut().zip(row.fields.into_values()) {
                field.1.push(v.unwrap_or_default());
            }
            x.push(row.values);
        }
        let mut block = make_block(axis, x, columns, Some(ids.clone()), Some(ids), &targets)?;
        block.name = key.into();
        blocks.push(block);
    }
    if id == "new_dec26_s0096" {
        quarantine_conflicts(&mut blocks, 4)?;
    }
    blocks
        .into_iter()
        .find(|b| b.name == source)
        .ok_or_else(|| invalid("Missing SGSpecDB grid"))
}

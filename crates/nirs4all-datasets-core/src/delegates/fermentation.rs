// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Partitioned Raman measurements. Each provider record contains its own
//! references. Partition labels are retained as metadata, never applied as CV.
use super::{
    invalid,
    lot_c::{columnar::scalar, make_block},
    Block, BrowserFile, Column, Result,
};
use arrow_array::{Array, Float32Array, Float64Array};
use serde_json::Value;
use std::collections::HashMap;

pub(super) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Block> {
    let study = id.trim_start_matches("new_dec26_").to_ascii_uppercase();
    let numbered = matches!(study.as_str(), "S0560" | "S0561" | "S0616" | "S0625");
    let variables = d["variables"].as_array().unwrap();
    let targets = variables
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| v["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    let mut fields: Vec<Column> = variables
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .take_while(|&n| n != "partition")
        .map(|key| (key.into(), Vec::new()))
        .collect();
    let mut obs = Vec::new();
    let mut partitions = Vec::new();
    let mut record = Vec::new();
    let mut axis = Vec::new();
    let mut x = Vec::new();
    for file in files {
        let part = file.name.trim_end_matches(".parquet");
        let batches =
            nirs4all_formats::parquet_batches(bytes::Bytes::copy_from_slice(&file.bytes), &[], 256)
                .map_err(invalid)?;
        let mut row = 0;
        for batch in batches {
            let batch = batch.map_err(invalid)?;
            let schema = batch.schema();
            let bands = schema
                .fields
                .iter()
                .enumerate()
                .filter_map(|(i, f)| f.name().parse::<f64>().ok().map(|a| (i, a)))
                .collect::<Vec<_>>();
            let grid = bands.iter().map(|b| b.1).collect::<Vec<_>>();
            if axis.is_empty() {
                axis = grid;
            } else if axis != grid {
                return Err(invalid("Raman axis differs between partitions"));
            }
            let mut rows = vec![Vec::with_capacity(axis.len()); batch.num_rows()];
            for (j, _) in bands {
                let col = batch.column(j);
                if let Some(values) = col.as_any().downcast_ref::<Float64Array>() {
                    for (dst, v) in rows.iter_mut().zip(values.iter()) {
                        dst.push(v.unwrap_or(f64::NAN));
                    }
                } else if let Some(values) = col.as_any().downcast_ref::<Float32Array>() {
                    for (dst, v) in rows.iter_mut().zip(values.iter()) {
                        dst.push(v.map(f64::from).unwrap_or(f64::NAN));
                    }
                } else {
                    for (i, dst) in rows.iter_mut().enumerate() {
                        dst.push(if col.is_null(i) {
                            f64::NAN
                        } else {
                            scalar(col, i)?.parse().map_err(invalid)?
                        });
                    }
                }
            }
            for (name, values) in &mut fields {
                let col = batch
                    .column_by_name(name)
                    .ok_or_else(|| invalid(format!("Missing Raman reference {name}")))?;
                for i in 0..batch.num_rows() {
                    values.push(scalar(col, i)?);
                }
            }
            for signal in rows {
                row += 1;
                x.push(signal);
                obs.push(if numbered {
                    format!("{study}:{}", x.len())
                } else {
                    format!("{study}:{part}:{row}")
                });
                partitions.push(part.into());
                record.push(row.to_string());
            }
        }
    }
    if study == "S0525" {
        mask_conflicts(&x, &mut fields)?;
    }
    fields.push(("partition".into(), partitions));
    if numbered {
        fields.push(("record".into(), record));
    } else {
        fields.push(("source_row".into(), record));
        let initial: Vec<_> = (1..=x.len()).map(|i| format!("X1:row:{i}")).collect();
        fields.push(("first_observation_id".into(), initial.clone()));
        fields.push(("first_sample_id".into(), initial));
    }
    let mut block = make_block(axis, x, fields, Some(obs.clone()), Some(obs), &targets)?;
    block.name = if numbered { "Raman" } else { "Raman spectra" }.into();
    Ok(block)
}

// The Kaiser export contains three duplicated spectra with contradictory
// assay values. Keep both records and retain the labels only as metadata.
fn mask_conflicts(x: &[Vec<f64>], fields: &mut Vec<Column>) -> Result<()> {
    let mut groups = HashMap::<Vec<u64>, Vec<usize>>::new();
    for (i, row) in x.iter().enumerate() {
        groups
            .entry(row.iter().map(|v| v.to_bits()).collect())
            .or_default()
            .push(i);
    }
    let mut mask = vec![false; x.len()];
    for group in groups.values() {
        if fields
            .iter()
            .any(|(_, v)| group.iter().any(|&i| v[i] != v[group[0]]))
        {
            for &i in group {
                mask[i] = true;
            }
        }
    }
    if mask.iter().filter(|&&m| m).count() != 6 {
        return Err(invalid("Unexpected Kaiser reference conflicts"));
    }
    let mut archive = vec![(
        "contradictory_reference".to_owned(),
        mask.iter().map(bool::to_string).collect(),
    )];
    for (name, values) in fields.iter_mut() {
        archive.push((
            format!("archive_{name}"),
            values
                .iter_mut()
                .zip(&mask)
                .map(|(value, &m)| {
                    if m {
                        std::mem::take(value)
                    } else {
                        String::new()
                    }
                })
                .collect(),
        ));
    }
    fields.extend(archive);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discordant_raman_references_are_only_archival() {
        let rows = [1., 2., 1., 2., 3., 3., 4., 4.].map(|v| vec![v]);
        let values = ["A", "B", "C", "D", "E", "F", "G", "G"].map(String::from);
        let mut fields = vec![("assay".into(), values.to_vec())];
        mask_conflicts(&rows, &mut fields).unwrap();
        assert_eq!(fields[0].1, ["", "", "", "", "", "", "G", "G"]);
        assert_eq!(fields[1].0, "contradictory_reference");
        assert_eq!(fields[1].1[6], "false");
        assert_eq!(fields[2].0, "archive_assay");
        assert_eq!(fields[2].1, ["A", "B", "C", "D", "E", "F", "", ""]);
    }
}

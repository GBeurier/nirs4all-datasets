// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source Raman data projections.

use super::lot_c::tables::{load_numeric, read_pair};
use super::lot_c::{archive, entry_name, file, make_block, member, number, Columns};
use super::{invalid, Block, BrowserFile, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::Path;

pub(super) mod archives;
mod spreadsheets;

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "s0521"
            | "s0555"
            | "s0556"
            | "s0557"
            | "s0567"
            | "s0568"
            | "s0584"
            | "s0595"
            | "s0599"
            | "s0604"
            | "s0608"
            | "s0624"
    )
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let source = id.to_ascii_uppercase();
    let mut blocks = match id {
        "s0521" => group(&source, archives::plastics(files)?, &["polymer"]),
        "s0555" => archives::tablet(&source, file(files, 0)?),
        "s0556" => group(&source, spreadsheets::kidney(file(files, 0)?)?, &[]),
        "s0557" => spreadsheets::rats(&source, files),
        "s0567" => group(&source, archives::maps(file(files, 0)?)?, &[]),
        "s0568" => group(&source, archives::polymers(files)?, &["polymer"]),
        "s0584" => group(&source, spreadsheets::platelet_figures(files)?, &[]),
        "s0595" => group(&source, spreadsheets::electrochemical_library(files)?, &[]),
        "s0599" => group(&source, spreadsheets::platelets(file(files, 0)?)?, &[]),
        "s0604" => group(&source, archives::rar_spectra(files)?, &[]),
        "s0608" => group(&source, archives::component_library(files)?, &["component"]),
        "s0624" => archives::glass(&source, file(files, 0)?),
        _ => return Err(invalid(format!("No native Raman delegate for {id}"))),
    }?;
    if blocks.is_empty() {
        return Err(invalid("Missing original Raman spectra"));
    }
    let multisource = blocks.len() > 1;
    for (index, block) in blocks.iter_mut().enumerate() {
        block.name = "Raman".into();
        if multisource {
            let prefix = format!("X{}:", index + 1);
            for id in &mut block.metadata[0].1 {
                id.insert_str(0, &prefix);
            }
        }
        if !block.metadata.iter().any(|(key, _)| key == "sample_id") {
            let samples = block.metadata[0].1.clone();
            block.metadata.insert(1, ("sample_id".into(), samples));
        }
    }
    Ok(blocks)
}

type Fields = Vec<(&'static str, String)>;

struct Trace {
    axis: Vec<f64>,
    x: Vec<f64>,
    fields: Fields,
}

impl Trace {
    fn new(
        axis: Vec<f64>,
        x: Vec<f64>,
        fields: impl IntoIterator<Item = (&'static str, String)>,
    ) -> Self {
        Self {
            axis,
            x,
            fields: fields.into_iter().collect(),
        }
    }

    fn field(&self, name: &str) -> &str {
        self.fields
            .iter()
            .find(|(key, _)| *key == name)
            .map_or("", |(_, value)| value)
    }
}

fn block(
    source: &str,
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    metadata: Columns,
    samples: Option<Vec<String>>,
    targets: &[&str],
) -> Result<Block> {
    let obs = (1..=x.len()).map(|r| format!("{source}:{r}")).collect();
    make_block(axis, x, metadata, samples, Some(obs), targets)
}

fn uncertainty_text(values: &[Option<f64>]) -> String {
    let values = values
        .iter()
        .map(|value| {
            value
                .and_then(serde_json::Number::from_f64)
                .map_or_else(|| "null".into(), |number| number.to_string())
        })
        .collect::<Vec<_>>();
    format!("[{}]", values.join(", "))
}

fn group(source: &str, traces: Vec<Trace>, targets: &[&str]) -> Result<Vec<Block>> {
    let mut indices = HashMap::new();
    let mut views = Vec::<Vec<Trace>>::new();
    for mut trace in traces {
        if trace.axis.len() != trace.x.len() {
            return Err(invalid("Original Raman axis and signal dimensions differ"));
        }
        let reverse = trace.axis.windows(2).all(|p| p[0] > p[1]);
        if reverse {
            trace.axis.reverse();
            trace.x.reverse();
            if let Some((_, values)) = trace
                .fields
                .iter_mut()
                .find(|(key, _)| *key == "uncertainty")
            {
                let mut uncertainty: Vec<Option<f64>> =
                    serde_json::from_str(values).map_err(invalid)?;
                uncertainty.reverse();
                *values = uncertainty_text(&uncertainty);
            }
        }
        trace.fields.push((
            "reversed_axis",
            if reverse { "1".into() } else { "0".into() },
        ));
        let key = trace.axis.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        let index = *indices.entry(key).or_insert_with(|| {
            views.push(Vec::new());
            views.len() - 1
        });
        views[index].push(trace);
    }
    views
        .into_iter()
        .map(|view| {
            let n = view.len();
            let axis = view[0].axis.clone();
            let mut matrix = Vec::with_capacity(n);
            let mut columns = Columns::new();
            let mut column_indices = HashMap::new();
            for (row, trace) in view.into_iter().enumerate() {
                matrix.push(trace.x);
                for column in &mut columns {
                    column.1.push(String::new());
                }
                for (name, value) in trace.fields {
                    let column = *column_indices.entry(name).or_insert_with(|| {
                        columns.push((name.into(), vec![String::new(); row + 1]));
                        columns.len() - 1
                    });
                    columns[column].1[row] = value;
                }
            }
            block(source, axis, matrix, columns, None, targets)
        })
        .collect()
}

fn axis_close(left: &[f64], right: &[f64], tolerance: f64) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(a, b)| (a - b).abs() <= tolerance)
}

fn selected_members(zip: &super::lot_c::Archive<'_>, extensions: &[&str]) -> Result<Vec<usize>> {
    let mut indices = Vec::new();
    for index in 0..zip.len() {
        let name = entry_name(zip, index)?;
        let base = name.rsplit('/').next().unwrap_or(&name);
        if !name.contains("__MACOSX")
            && !base.starts_with("._")
            && extensions
                .iter()
                .any(|extension| name.to_ascii_lowercase().ends_with(extension))
        {
            indices.push(index);
        }
    }
    Ok(indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_reverses_native_axes_and_keeps_uncertainty_aligned() {
        let traces = vec![
            Trace::new(
                vec![2.0, 1.0],
                vec![4.0, 3.0],
                [("uncertainty", "[0.5, null]".into())],
            ),
            Trace::new(vec![1.0, 2.0], vec![5.0, 6.0], []),
        ];
        let result = group("S0584", traces, &[]).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x[0], [3.0, 4.0]);
        assert_eq!(result[0].metadata[1].1, ["[null, 0.5]", ""]);
        assert_eq!(result[0].metadata[2].1, ["1", "0"]);
    }
}

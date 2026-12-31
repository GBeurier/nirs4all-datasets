// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::lot_c::tables::load_numeric;
use super::*;
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::path::Path;

mod chemistry;
mod grapes;

pub(super) use chemistry::drainage;
pub(super) use grapes::grapes;

pub(super) fn debris(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut rar = rar_reader::Archive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)?;
    let mut blocks = Vec::new();
    for index in 0..rar.entries().len() {
        let entry = &rar.entries()[index];
        if entry.size == 0 {
            continue;
        }
        let name = entry.sanitized_path().map_err(invalid)?;
        if entry.size >= 10_000_000
            || !matches!(
                name.as_str(),
                "original_data/testing_data.txt" | "original_data/training_data.txt"
            )
        {
            return Err(invalid("Unexpected original debris archive member"));
        }
        let partition = Path::new(&name)
            .file_stem()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        let data = rar.extract_to_vec(index).map_err(invalid)?;
        let mut columns = load_numeric(data.as_slice(), 0, None, None)?;
        if columns.len() != 225 {
            return Err(invalid("Unexpected original debris row width"));
        }
        let classes = columns.pop().unwrap_or_default();
        let code: Vec<_> = classes.iter().map(f64::to_string).collect();
        if code.iter().map(String::as_str).collect::<HashSet<_>>()
            != HashSet::from(["1", "2", "3", "4", "5", "7"])
        {
            return Err(invalid("Unexpected original debris class code"));
        }
        let x = (0..code.len())
            .map(|r| columns.iter().map(|column| column[r]).collect())
            .collect();
        let metadata = vec![
            ("native_set".into(), vec![partition.into(); code.len()]),
            ("class_code".into(), code),
        ];
        blocks.push(block(
            name,
            (0..224).map(f64::from).collect(),
            x,
            metadata,
            None,
            &["class_code"],
        )?);
    }
    Ok(blocks)
}

pub(super) fn tundra(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut blocks = Vec::new();
    for file in files {
        let mut zip = archive(file)?;
        let samples = one_member(&zip, "_reference_dataset.txt")?;
        let description = one_member(&zip, "_sample_description.txt")?;
        let data = read_table_stream(zip.by_index(samples).map_err(invalid)?, b'\t', false, false)?;
        let reference = read_table_stream(
            zip.by_index(description).map_err(invalid)?,
            b'\t',
            false,
            false,
        )?;
        let scan_key = data.column("Sample_ID")?;
        let lab_key = reference.column("Sample_ID")?;
        let label_index = data.headers.len() - 1;
        let label = &data.headers[label_index];
        let rows: Vec<_> = (0..data.rows.len()).collect();
        let context: Vec<_> = (0..reference.headers.len())
            .filter(|&k| k != lab_key)
            .collect();
        let mut metadata = data.columns([scan_key, label_index]);
        let lab = join(
            &data,
            &reference,
            &[scan_key],
            &[lab_key],
            &rows,
            &context,
            true,
        )?;
        if context.first() != Some(&1) {
            return Err(invalid("Unexpected original tundra measurement column"));
        }
        let measured = &lab[0].1;
        let mut negative = Vec::new();
        for (export, original) in metadata[1].1.iter_mut().zip(measured) {
            let value = numeric(export)?;
            if value != numeric(original)? {
                return Err(invalid(
                    "Original tundra dry weight measurements disagree by sample key",
                ));
            }
            if label == "P" {
                let invalid = value < 0.0;
                negative.push(invalid.to_string());
                if invalid {
                    export.clear();
                }
            }
        }
        metadata.extend(lab);
        if label == "P" {
            if negative.iter().filter(|v| *v == "true").count() != 1 {
                return Err(invalid("Unexpected original negative phosphorus count"));
            }
            metadata.push(("negative_P".into(), negative));
        }
        let sample_ids = data.rows.iter().map(|row| row[scan_key].clone()).collect();
        let (axis, x) = spectra(&data, 1, label_index, "X")?;
        blocks.push(block(
            &file.name,
            axis,
            x,
            metadata,
            Some(sample_ids),
            &[label],
        )?);
    }
    tundra_groups(&mut blocks)?;
    Ok(blocks)
}

#[derive(Default)]
struct Components(Vec<usize>);

impl Components {
    fn insert(&mut self) -> usize {
        let node = self.0.len();
        self.0.push(node);
        node
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.0[node] != node {
            self.0[node] = self.0[self.0[node]];
            node = self.0[node];
        }
        node
    }

    fn join(&mut self, profile: usize, sample: usize) {
        let a = self.root(profile);
        let b = self.root(sample);
        self.0[a] = b;
    }
}

fn tundra_groups(blocks: &mut [Block]) -> Result<()> {
    const FIELDS: [&str; 6] = [
        "Season",
        "Functional_group",
        "Species",
        "Origin",
        "River_catchment_Fennoscandia_only",
        "Habitat_Alps_only",
    ];
    let mut components = Components::default();
    let mut profiles = HashMap::new();
    let mut samples = HashMap::new();
    let mut profiles_by_sample = HashMap::<_, HashSet<_>>::new();
    let mut samples_by_profile = HashMap::<_, HashSet<_>>::new();
    let mut views = HashMap::<_, HashSet<_>>::new();
    let mut context = HashMap::<String, [HashSet<String>; 6]>::new();
    let mut rows = Vec::new();
    for (view, block) in blocks.iter().enumerate() {
        let values = FIELDS
            .iter()
            .map(|&name| {
                block
                    .metadata
                    .iter()
                    .find(|(column, _)| column == name)
                    .map(|(_, values)| values)
                    .ok_or_else(|| invalid(format!("Missing original tundra context {name}")))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut prefix = Sha256::new();
        for value in &block.axis {
            prefix.update(value.to_le_bytes());
        }
        let mut view_rows = Vec::new();
        for (row, (signal, sample)) in block.x.iter().zip(&block.metadata[1].1).enumerate() {
            let mut hasher = prefix.clone();
            for v in signal {
                hasher.update(v.to_le_bytes());
            }
            let fingerprint: [u8; 32] = hasher.finalize().into();
            let id = *profiles
                .entry(fingerprint)
                .or_insert_with(|| components.insert());
            let key = *samples
                .entry(sample.clone())
                .or_insert_with(|| components.insert());
            components.join(id, key);
            profiles_by_sample.entry(key).or_default().insert(id);
            samples_by_profile.entry(id).or_default().insert(key);
            views.entry(id).or_default().insert(view);
            let labels = context.entry(sample.clone()).or_default();
            for (labels, field) in labels.iter_mut().zip(&values) {
                if !field[row].is_empty() {
                    labels.insert(field[row].clone());
                }
            }
            view_rows.push((id, sample.clone()));
        }
        rows.push(view_rows);
    }
    let conflict_count = context
        .values()
        .filter(|fields| fields.iter().any(|labels| labels.len() > 1))
        .count();
    let ambiguous = profiles_by_sample.values().filter(|v| v.len() > 1).count();
    let shared = samples_by_profile.values().filter(|v| v.len() > 1).count();
    if conflict_count != 6 || ambiguous != 6 || shared != 1 {
        return Err(invalid(
            "Unexpected original tundra sample/profile relationships",
        ));
    }
    let mut ordered = HashMap::new();
    for (block, view_rows) in blocks.iter_mut().zip(rows) {
        let mut split_group = Vec::new();
        let mut across_views = Vec::new();
        let mut conflict = Vec::new();
        for (profile, sample) in view_rows {
            let root = components.root(profile);
            let next_label = ordered.len() + 1;
            split_group.push(ordered.entry(root).or_insert(next_label).to_string());
            across_views.push((views[&profile].len() > 1).to_string());
            conflict.push(
                context[&sample]
                    .iter()
                    .any(|labels| labels.len() > 1)
                    .to_string(),
            );
        }
        block.metadata.extend([
            ("split_group".into(), split_group),
            ("profile_across_views".into(), across_views),
            ("description_conflict".into(), conflict),
        ]);
    }
    Ok(())
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local FLOPP and FLOPP-e projections of the pinned supplementary ZIP.

use std::path::Path;

use nirs4all_formats::{open_bytes, AxisKind};
use serde_json::{json, Value};

use super::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{strings, Projection};
use crate::{Error, Result};

pub(super) const PROFILE: &str = "nirs4all.datasets.local-flopp-origin-plan.v1";
const ARCHIVE_NAME: &str = "ac1c02549_si_002.zip";
const ARCHIVE_SIZE: u64 = 11_620_193;
const ARCHIVE_SHA256: &str = "0128c4938e14deb51753116d02f57090d8cbf01997537362369c85fe1bd3ec89";
const LANDING: &str = "https://acs.figshare.com/articles/dataset/_ATR-FTIR_Spectral_Libraries_of_Plastic_Particles_FLOPP_and_FLOPP-e_for_the_Analysis_of_Microplastics/17070059";

fn library(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        "plastic_polymer_name_grouped_flopp_ftir" => ("FLOPP", "FLOPP and FLOPP-e/FLOPP .csv/"),
        "plastic_polymer_name_grouped_flopp_e_ftir" => {
            ("FLOPP-e", "FLOPP and FLOPP-e/FLOPP-e .csv/")
        }
        _ => return None,
    })
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::InvalidArgument(format!("FLOPP original: {error}"))
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let (library, _) = library(id)?;
    let Some(descriptor) = local_descriptor(id) else {
        return Some(Err(Error::UnknownDataset(id.into())));
    };
    let block = &descriptor["sources"][0];
    if block["source_id"] != source {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    }
    Some(Ok(json!({
        "schema": PROFILE, "dataset_id": id, "source_id": source, "source": block,
        "access": "local_only",
        "resources": [{"id": ARCHIVE_NAME, "name": ARCHIVE_NAME, "size_bytes": ARCHIVE_SIZE, "sha256": ARCHIVE_SHA256}],
        "provenance": {"profile": PROFILE, "acquisition": "local", "representation": "author-files",
            "dataset_version": descriptor["versions"]["content"], "owner_version": env!("CARGO_PKG_VERSION"),
            "canonical_identity_claimed": false, "origin": LANDING, "library": library, "license": "CC-BY-NC-4.0",
            "identity_policy": "source_filename_stem"}
    })))
}

fn parse_label(sample: &str) -> (&str, &str) {
    let label = sample.trim();
    let Some((polymer, description)) = label.split_once('.') else {
        return (label, "");
    };
    let polymer = polymer.trim();
    let mut tokens = polymer.rsplitn(2, char::is_whitespace);
    let last = tokens.next().unwrap_or_default();
    let name = if !last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit()) {
        tokens.next().unwrap_or_default().trim()
    } else {
        polymer
    };
    (
        if name.is_empty() { label } else { name },
        description.trim(),
    )
}

fn spectrum(filename: &str, raw: &[u8], bands: usize) -> Result<(Vec<f64>, Vec<f64>)> {
    // These CSV exports omit the column headings. Provide the declared layout
    // to the Formats reader without changing the archived input or its hash.
    let header = b"Wavenumber (cm-1),Intensity\n";
    let mut labeled = Vec::with_capacity(header.len() + raw.len());
    labeled.extend_from_slice(header);
    labeled.extend_from_slice(raw);
    let mut records = open_bytes(filename, &labeled).map_err(invalid)?;
    let record = records
        .pop()
        .ok_or_else(|| invalid("Missing decoded spectrum"))?;
    if !records.is_empty()
        || record.provenance.format != "row-spectral-table"
        || record.signals.len() != 1
    {
        return Err(invalid(format!(
            "{filename}: expected one row-oriented spectral record"
        )));
    }
    let signal = record
        .signals
        .into_values()
        .next()
        .expect("one decoded signal");
    if signal.axis.kind != AxisKind::Wavenumber
        || signal.axis.unit != "cm-1"
        || signal.dims != ["x"]
        || signal.axis.values.len() != bands
        || signal.values.len() != bands
        || signal.values.iter().any(|point| !point.is_finite())
    {
        return Err(invalid(format!("{filename}: unexpected ATR-FTIR signal")));
    }
    let mut axis = signal.axis.values;
    let mut values = signal.values;
    if axis.first() > axis.last() {
        axis.reverse();
        values.reverse();
    }
    if !axis.windows(2).all(|pair| pair[0] < pair[1]) {
        return Err(invalid(format!(
            "{filename}: unexpected native wavenumber grid"
        )));
    }
    Ok((axis, values))
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let (library, folder) = library(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let [file] = files else {
        return Err(invalid(
            "Expected the complete original supplementary archive",
        ));
    };
    if file.name != ARCHIVE_NAME || file.bytes.len() as u64 != ARCHIVE_SIZE {
        return Err(invalid("Unexpected FLOPP archive name or length"));
    }
    let sha256 = sha256_hex_bytes(&file.bytes);
    if sha256 != ARCHIVE_SHA256 {
        return Err(Error::ChecksumMismatch {
            name: ARCHIVE_NAME.into(),
            expected: ARCHIVE_SHA256.into(),
            actual: sha256,
        });
    }
    let mut zip = archive(&file.bytes)?;
    let selected = members(&mut zip, |name| {
        name.strip_prefix(folder)
            .is_some_and(|basename| !basename.contains('/') && basename.ends_with(".CSV"))
    })?;
    let mut selected: Vec<_> = selected.into_iter().collect();
    selected.sort_by_cached_key(|(name, _)| name.to_lowercase());
    let declared = &plan["source"];
    let bands = declared["n_variables"]
        .as_u64()
        .ok_or_else(|| invalid("Missing declared axis size"))? as usize;
    if declared["axis_unit"] != "cm-1"
        || declared["n_observations"].as_u64() != Some(selected.len() as u64)
        || selected.is_empty()
    {
        return Err(invalid(
            "Archive members differ from the declared FLOPP source",
        ));
    }
    let metadata_names = strings(&[
        "dataset_id",
        "sample_id",
        "source_sample_index",
        "source_file",
        "source_url",
        "library_name",
        "spectroscopy_type",
        "sample_type",
        "sample_description",
        "axis_unit",
        "axis_min",
        "axis_max",
        "n_points_original",
        "signal_type",
        "split_original",
        "split_source",
    ]);
    let mut projection = Projection::new(descriptor, metadata_names)?;
    let mut common_axis: Vec<f64> = Vec::new();
    let mut rows = Vec::with_capacity(selected.len());
    for (index, (name, entry)) in selected.into_iter().enumerate() {
        let sample = Path::new(&name)
            .file_stem()
            .and_then(|part| part.to_str())
            .ok_or_else(|| invalid("Missing original sample filename"))?;
        let (polymer, description) = parse_label(sample);
        let (axis, values) = spectrum(&name, &member(&mut zip, entry)?, bands)?;
        if common_axis.is_empty() {
            common_axis = axis;
        } else if axis
            .iter()
            .zip(&common_axis)
            .any(|(a, b)| (a - b).abs() > 1e-6)
        {
            return Err(invalid(format!("{name}: inconsistent wavenumber grid")));
        }
        let order = index + 1;
        rows.push((
            format!("{id}_{order:04}"),
            values.iter().map(f64::to_string).collect::<Vec<_>>(),
            vec![
                id.into(),
                sample.into(),
                order.to_string(),
                name.clone(),
                LANDING.into(),
                library.into(),
                "FTIR".into(),
                "plastic particle".into(),
                description.into(),
                "cm^-1".into(),
                common_axis[0].to_string(),
                common_axis[bands - 1].to_string(),
                bands.to_string(),
                "ATR-FTIR intensity".into(),
                "not_provided".into(),
                "not_applicable".into(),
                polymer.into(),
            ],
        ));
    }
    let source_name = declared["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared source name"))?;
    let axis: Vec<_> = common_axis.iter().map(f64::to_string).collect();
    projection.add(descriptor, source_name, &axis, "", rows, Ok)?;
    let mut provenance = plan["provenance"].clone();
    provenance["downloads"] = plan["resources"].clone();
    provenance["formats_reader"] = json!("nirs4all_formats::readers::spectral_table");
    let contract = json!({"source": declared,
        "identity": {"sample_status":"available", "identity":"column", "preserve_sample_tokens":true,
            "columns":["sample_id"], "target_review":["source_id"]}});
    crate::standard::project_with_contract(
        id,
        source,
        &projection.finish()?,
        provenance,
        descriptor,
        &contract,
    )
}

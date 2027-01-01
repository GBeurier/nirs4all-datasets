// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original Mendeley OPUS measurements and the publisher's diesel labels.

use std::collections::HashMap;
use std::path::Path;

use nirs4all_formats::{open_bytes, AxisKind, AxisOrder};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde::Deserialize;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{file, invalid, require, strings, Projection};
use crate::Result;

const ALPHA: &str = "mendeley_eliquid_alpha_mid_opus_manual";
const INVENIO: &str = "mendeley_eliquid_invenio_fir_mid_nir_opus_manual";
const DIESEL: &str = "mendeley_diesel_biodiesel_ftmir_opus";
const DESCRIPTION: &str = "d7sx7bf2hk.snapshot.json";

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, ALPHA | INVENIO | DIESEL)
}

struct DieselLabels {
    products: HashMap<String, (String, String)>,
    license_id: String,
    license_url: String,
}

fn diesel_labels(files: &[BrowserFile]) -> Result<DieselLabels> {
    let source = file(files, DESCRIPTION)?;
    let snapshot: Value = serde_json::from_slice(&source.bytes).map_err(invalid)?;
    let description = snapshot["description"]
        .as_str()
        .ok_or_else(|| invalid("Missing official diesel catalogue description"))?;
    let license = &snapshot["licence"];
    require(
        snapshot["id"] == "d7sx7bf2hk"
            && snapshot["version"] == 1
            && snapshot["doi"] == "10.17632/d7sx7bf2hk.1"
            && snapshot["is_confidential"] == false
            && license["short_name"] == "CC BY 4.0"
            && description.contains("B7 (DE5)")
            && description.contains("B10 (D0)"),
        "Unexpected Mendeley diesel release or rights metadata",
    )?;
    let rows = description
        .split_once("\tProduct \tBrand\tLot number ")
        .ok_or_else(|| invalid("Missing official diesel product table"))?
        .1
        .trim();
    let rows = read_delimited_records(rows.as_bytes(), '\t', false, None).map_err(invalid)?;
    require(
        rows.len() == 30,
        "Unexpected number of published diesel labels",
    )?;
    let mut products = HashMap::new();
    for (number, row) in rows.into_iter().enumerate() {
        let [index, product, brand, lot]: [String; 4] = row
            .try_into()
            .map_err(|_| invalid("Invalid Mendeley diesel descriptor row"))?;
        require(
            index.trim() == (number + 1).to_string()
                && !product.trim().is_empty()
                && !brand.trim().is_empty()
                && (lot.starts_with("DE5_") || lot.starts_with("D0_"))
                && products
                    .insert(
                        lot.trim().into(),
                        (product.trim().into(), brand.trim().into()),
                    )
                    .is_none(),
            "Invalid or repeated official diesel product label",
        )?;
    }
    Ok(DieselLabels {
        products,
        license_id: license["id"]
            .as_str()
            .ok_or_else(|| invalid("Missing diesel license identifier"))?
            .into(),
        license_url: license["url"]
            .as_str()
            .ok_or_else(|| invalid("Missing diesel license URL"))?
            .into(),
    })
}

#[derive(Deserialize)]
struct MemberPin {
    name: String,
    size: u64,
    sha256: String,
}

struct OpusMember {
    path: String,
    input: BrowserFile,
}

fn pinned_members(files: &[BrowserFile], deposit: &str) -> Result<Vec<OpusMember>> {
    let source = file(files, &format!("{deposit}.zip"))?;
    let pins: HashMap<String, Vec<MemberPin>> =
        serde_json::from_str(include_str!("measured_opus.json")).map_err(invalid)?;
    let pins = pins
        .get(deposit)
        .ok_or_else(|| invalid("Missing official Mendeley OPUS member manifest"))?;
    let mut zip = archive(&source.bytes)?;
    let entries = members(&mut zip, |name| name.ends_with(".0"))?;
    require(
        entries.len() == pins.len(),
        "Unexpected Mendeley OPUS member count",
    )?;
    let mut by_name = HashMap::new();
    for (name, index) in entries {
        let path = Path::new(&name);
        let basename = path
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or_else(|| invalid("Missing Mendeley OPUS member basename"))?;
        require(
            path.components().count() == 2
                && by_name.insert(basename.to_owned(), (name, index)).is_none(),
            "Invalid or repeated Mendeley OPUS member path",
        )?;
    }
    let mut output = Vec::with_capacity(pins.len());
    for pin in pins {
        let (path, index) = by_name
            .remove(&pin.name)
            .ok_or_else(|| invalid(format!("Missing original OPUS member {}", pin.name)))?;
        require(
            zip.by_index(index).map_err(invalid)?.size() == pin.size,
            "Mendeley OPUS member size mismatch",
        )?;
        let bytes = member(&mut zip, index)?;
        require(
            sha256_hex_bytes(&bytes) == pin.sha256,
            "Mendeley OPUS member checksum mismatch",
        )?;
        output.push(OpusMember {
            path,
            input: BrowserFile {
                name: pin.name.clone(),
                bytes,
            },
        });
    }
    Ok(output)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let (source, family, deposit, landing) = match id {
        ALPHA => (
            "X",
            "eliquid_alpha",
            "ddrzk7t5nt",
            "https://data.mendeley.com/datasets/ddrzk7t5nt/1",
        ),
        INVENIO => (
            "X",
            "eliquid_invenio",
            "2cwtxdtstn",
            "https://data.mendeley.com/datasets/2cwtxdtstn/1",
        ),
        DIESEL => (
            "OPUS transmittance spectra",
            "",
            "d7sx7bf2hk",
            "https://data.mendeley.com/datasets/d7sx7bf2hk/1",
        ),
        _ => return Err(invalid(format!("Missing Mendeley OPUS recipe for {id}"))),
    };
    let mut labels = (id == DIESEL).then(|| diesel_labels(files)).transpose()?;
    let originals = pinned_members(files, deposit)?;
    let metadata = if id == DIESEL {
        strings(&[
            "sample_id",
            "lot_number",
            "source_file",
            "api_url",
            "files_api_url",
            "doi_dataset",
            "license",
            "license_id",
            "license_url",
            "spectroscopy_type",
            "spectral_signal",
            "axis_unit",
            "axis_min",
            "axis_max",
            "n_points_original",
            "decoder",
            "decoder_signal",
        ])
    } else {
        strings(&[
            "sample_id",
            "source_sample_id",
            "original_sample_id",
            "source_member",
            "instrument_family",
            "format_reader",
            "format_name",
            "signal_name",
            "axis_kind",
            "axis_unit",
            "axis_order",
            "official_source_url",
        ])
    };
    let mut projection = Projection::new(descriptor, metadata)?;
    let mut axes: Option<Vec<f64>> = None;
    let mut rows = Vec::new();
    for (
        index,
        OpusMember {
            path: member_path,
            input,
        },
    ) in originals.into_iter().enumerate()
    {
        let path = Path::new(&input.name);
        let sample = path
            .file_stem()
            .and_then(|part| part.to_str())
            .ok_or_else(|| invalid("Missing Mendeley OPUS sample identifier"))?;
        let decoded = open_bytes(path, &input.bytes).map_err(invalid)?;
        let [record] = decoded.as_slice() else {
            return Err(invalid("Expected one Mendeley OPUS spectrum"));
        };
        let signal = record
            .signals
            .get("transmittance")
            .ok_or_else(|| invalid("Missing Mendeley OPUS transmittance signal"))?;
        require(
            signal.axis.kind == AxisKind::Wavenumber
                && signal.axis.unit == "cm-1"
                && signal.values.len() == signal.axis.values.len()
                && signal.axis.values.len() > 1,
            "Unexpected Mendeley OPUS axis or signal extent",
        )?;
        let axis = axes.get_or_insert_with(|| signal.axis.values.clone());
        require(
            signal.axis.values.len() == axis.len()
                && signal
                    .axis
                    .values
                    .iter()
                    .zip(axis)
                    .all(|(value, reference)| (value - *reference).abs() <= 1e-5),
            "Mendeley OPUS spectral axes disagree",
        )?;
        let values = signal
            .values
            .iter()
            .map(|value| {
                if value.is_nan() {
                    String::new()
                } else {
                    value.to_string()
                }
            })
            .collect();

        let (observation, row) = if let Some(labels) = labels.as_mut() {
            let lot = sample.replacen("DO_", "D0_", 1);
            let (product, brand) = labels
                .products
                .remove(&lot)
                .ok_or_else(|| invalid(format!("Unknown official diesel lot for {sample}")))?;
            let class = if lot.starts_with("DE5_") { "B7" } else { "B10" };
            let (lo, hi) = if signal.axis.order == AxisOrder::Ascending {
                (
                    signal.axis.values[0],
                    signal.axis.values[signal.axis.values.len() - 1],
                )
            } else {
                (
                    signal.axis.values[signal.axis.values.len() - 1],
                    signal.axis.values[0],
                )
            };
            let fields = vec![
                sample.into(),
                lot,
                input.name.clone(),
                "https://data.mendeley.com/public-api/datasets/d7sx7bf2hk/snapshot/1".into(),
                "https://data.mendeley.com/public-api/datasets/d7sx7bf2hk/files?folder_id=root&version=1&$start=0&$limit=1000".into(),
                "10.17632/d7sx7bf2hk.1".into(),
                "Creative Commons Attribution 4.0 International".into(),
                labels.license_id.clone(),
                labels.license_url.clone(),
                "FTIR".into(),
                "transmittance".into(),
                signal.axis.unit.clone(),
                lo.to_string(),
                hi.to_string(),
                signal.values.len().to_string(),
                "nirs4all-formats".into(),
                "transmittance".into(),
                class.into(),
                product,
                brand,
            ];
            (format!("{id}_{:05}", index + 1), fields)
        } else {
            let order = match signal.axis.order {
                AxisOrder::Ascending => "ascending",
                AxisOrder::Descending => "descending",
                AxisOrder::NonMonotonic => return Err(invalid("Non-monotone Mendeley OPUS axis")),
            };
            (
                format!("{family}_{sample}"),
                vec![
                    sample.into(),
                    sample.into(),
                    sample.into(),
                    member_path,
                    family.into(),
                    record.provenance.reader.clone(),
                    record.provenance.format.clone(),
                    "transmittance".into(),
                    "wavenumber".into(),
                    signal.axis.unit.clone(),
                    order.into(),
                    landing.into(),
                ],
            )
        };
        rows.push((observation, values, row));
    }
    require(
        labels.is_none_or(|labels| labels.products.is_empty()),
        "Official diesel lots do not match the delivered OPUS files",
    )?;
    let axis = axes
        .ok_or_else(|| invalid("Missing Mendeley OPUS axes"))?
        .iter()
        .map(f64::to_string)
        .collect::<Vec<_>>();
    projection.add(descriptor, source, &axis, "", rows, Ok)?;
    projection.finish()
}

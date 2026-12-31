// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Offline projection of the 20-file NIST/PNNL quantitative IR edition.

use std::collections::{HashMap, HashSet};

use nirs4all_formats::open_bytes;
use serde_json::{json, Value};

use super::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::measured_simple::{invalid, require, strings, Projection};
use crate::{Error, Result};

pub(super) const PROFILE: &str = "nirs4all.datasets.local-pnnl-quant-ir-plan.v1";
const ID: &str = "pnnl_quant_ir";
const ORDINATE_UNIT: &str = "(micromol/mol)-1m-1 (base 10)";
const METADATA: &[&str] = &[
    "source_file",
    "cas_number",
    "formula",
    "spectroscopy_type",
    "axis_unit",
    "axis_min",
    "axis_max",
    "n_points_original",
    "signal_type",
    "phase",
    "pressure",
    "temperature",
    "resolution",
    "instrument",
    "acquisition_conditions",
    "data_source",
    "rights_status",
    "usage_scope",
    "jcamp_labels",
];

type Pin = (&'static str, u64, &'static str);
// Exact original files observed in the authorized local Quant IR edition.
// These pins identify the local edition and grant no retrieval authority.
const PINS: &[Pin] = &[
    (
        "001_74_85_1_quant_ir.jdx",
        31894,
        "7407233e028892c98d25722338c08e7a183f844d7a9cf64b01e7a00c773f60a1",
    ),
    (
        "002_67_64_1_quant_ir.jdx",
        35228,
        "ccdc89594dbf42d16880361b2e65afbc21f6441fa2dd62c5908d8c43359c3f15",
    ),
    (
        "003_64_17_5_quant_ir.jdx",
        36422,
        "37389b5927ada19e057ed7bbb2191f1674fc66d4c4c2b6c9ea2a0d1443d3f335",
    ),
    (
        "004_67_56_1_quant_ir.jdx",
        34845,
        "8c7109bee6fd4973103a4ae8331a922e75cb0c61800f691e093754697dc75bd8",
    ),
    (
        "005_67_63_0_quant_ir.jdx",
        36154,
        "7cf882e7fbcd694e980357fe46e8e193cdfb8f3a7c9d79366a08902e2d09e3d7",
    ),
    (
        "006_141_78_6_quant_ir.jdx",
        34258,
        "184a58ab380b5ad5f287b9b91c53ffee9a8583064731f2894b38e99c7be6636b",
    ),
    (
        "007_71_36_3_quant_ir.jdx",
        36451,
        "af58229f5b5be23cf178a55a4ef412ed3e741073089a3ab9ce32ae3a18a2c010",
    ),
    (
        "008_74_83_9_quant_ir.jdx",
        35127,
        "a69f9ec6164036402079cacda405ff990b4879d65c16b0823cb82d288a80099f",
    ),
    (
        "009_75_05_8_quant_ir.jdx",
        35265,
        "cfd611f9e0eecf9b4843ffc9b2f852c30a25deccfd00cc5561322a83a4e8358e",
    ),
    (
        "010_75_21_8_quant_ir.jdx",
        33473,
        "024ddf05152c01cf598fbf73c0f9d7d685fc351b167cf424c3e828f1d7e00bec",
    ),
    (
        "011_75_56_9_quant_ir.jdx",
        36193,
        "b051fa03777361a5da905c5e0718dbf3f96fc65cbdab8f863d6ba2b1ba4770e4",
    ),
    (
        "012_78_93_3_quant_ir.jdx",
        35287,
        "633e5b871be8b470bf2a0f2e30c441928b285bc5f8a287debf9c5432ddda2db1",
    ),
    (
        "013_637_92_3_quant_ir.jdx",
        35292,
        "04b8145e0e16694d1530f4bec5bd6e6ebe720641cdda9f9b53a46da18e8eeabe",
    ),
    (
        "014_106_99_0_quant_ir.jdx",
        34195,
        "b06a2107ec4f0eea578b6b985e1eca92b7c4dfacf8ee176cb356abdd0883e084",
    ),
    (
        "015_107_13_1_quant_ir.jdx",
        33959,
        "2612792cab699c721a6ca4080ad754e1e2c089d4ec4d7b71956c999f21b87c6a",
    ),
    (
        "016_108_05_4_quant_ir.jdx",
        34355,
        "336bce10e82c88b6ff446232f62c9a68a5eefac2e52cc37a0e0ed490c8384753",
    ),
    (
        "017_108_88_3_quant_ir.jdx",
        35159,
        "df81d2317a9dc39942f6bf994f25276ea849008b842249ab06044e1149e39ecc",
    ),
    (
        "018_140_88_5_quant_ir.jdx",
        34593,
        "6d16dfdf13d2d70560db4be1351e18b12184ad86a631636c7731029f90b06f71",
    ),
    (
        "019_1634_04_4_quant_ir.jdx",
        34862,
        "4e752639fd1cf10e1a46966612476d64f8a3f88245a40b395c3c3f8834a8c9d7",
    ),
    (
        "020_7446_09_5_quant_ir.jdx",
        31227,
        "d128114182dab69bc568614484a51dd7e3b4b4c2f9aa89e46fe812dbaeb09c11",
    ),
];

fn resource((name, size, hash): Pin) -> Value {
    json!({"id": name, "name": name, "size_bytes": size, "sha256": hash})
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    if id != ID {
        return None;
    }
    let Some(descriptor) = local_descriptor(id) else {
        return Some(Err(Error::UnknownDataset(id.to_owned())));
    };
    let block = &descriptor["sources"][0];
    if block["source_id"] != source {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    }
    Some(Ok(json!({
        "schema": PROFILE,
        "dataset_id": id,
        "source_id": source,
        "source": block,
        "access": "local_only",
        "scope": "private_use_only",
        "resources": PINS.iter().copied().map(resource).collect::<Vec<_>>(),
        "provenance": {
            "profile": PROFILE,
            "acquisition": "local",
            "representation": "original-source-spectra",
            "dataset_version": descriptor["versions"]["content"],
            "owner_version": env!("CARGO_PKG_VERSION"),
            "documented_splits": descriptor["splits"],
            "canonical_identity_claimed": false,
            "signal_unit": ORDINATE_UNIT,
            "observation_key_policy": "edition-file-order"
        }
    })))
}

fn header<'a>(labels: &'a Value, key: &str) -> &'a str {
    labels[key].as_str().unwrap_or_default()
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let block = &plan["source"];
    let inputs: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), &file.bytes))
        .collect();
    require(
        files.len() == PINS.len() && inputs.len() == PINS.len(),
        "Expected the complete pinned PNNL original file set",
    )?;
    for &(name, size, expected) in PINS {
        let bytes = inputs
            .get(name)
            .ok_or_else(|| invalid(format!("Missing original {name}")))?;
        require(
            bytes.len() as u64 == size,
            &format!("Unexpected size for {name}"),
        )?;
        let actual = sha256_hex_bytes(bytes);
        if actual != expected {
            return Err(Error::ChecksumMismatch {
                name: name.into(),
                expected: expected.into(),
                actual,
            });
        }
    }

    let mut spectra = Vec::new();
    let mut common_axis = Vec::new();
    let mut diagnostics = Vec::new();
    let mut compounds = HashSet::new();
    for (index, &(name, _, _)) in PINS.iter().enumerate() {
        let mut records = open_bytes(name, inputs[name]).map_err(invalid)?;
        require(
            records.len() == 1,
            &format!("{name}: expected one decoded JCAMP spectrum"),
        )?;
        let mut record = records.pop().unwrap();
        require(
            record.signals.len() == 1 && record.provenance.format == "jcamp-dx",
            &format!("{name}: unexpected Formats record contract"),
        )?;
        let channel = record
            .signals
            .remove("signal")
            .ok_or_else(|| invalid(format!("{name}: missing decoded JCAMP signal")))?;
        require(
            channel.dims == ["x"]
                && channel.axis.unit == "cm-1"
                && channel.unit.as_deref() == Some(ORDINATE_UNIT)
                && block["n_variables"].as_u64() == Some(channel.values.len() as u64),
            &format!("{name}: unexpected native Quant IR dimensions or units"),
        )?;
        if common_axis.is_empty() {
            common_axis = channel.axis.values.clone();
        } else {
            require(
                common_axis == channel.axis.values,
                &format!("{name}: native spectral axis differs"),
            )?;
        }

        let labels = record
            .metadata
            .get("jcamp")
            .ok_or_else(|| invalid("Missing Formats JCAMP labels"))?;
        let compound = header(labels, "title");
        let cas = header(labels, "cas_registry_no");
        require(
            !compound.is_empty()
                && !cas.is_empty()
                && compounds.insert(cas.to_owned())
                && header(labels, "$nist_source") == "QUANT-IR",
            &format!("{name}: invalid Quant IR compound identity"),
        )?;
        let first = common_axis[0].to_string();
        let last = common_axis[common_axis.len() - 1].to_string();
        let points = common_axis.len().to_string();
        let conditions = [
            "instrument_parameters",
            "sample_description",
            "sampling_procedure",
            "data_processing",
        ]
        .iter()
        .map(|key| header(labels, key))
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");
        let mut metadata = strings(&[
            name,
            cas,
            header(labels, "molform"),
            "IR",
            &channel.axis.unit,
            &first,
            &last,
            &points,
            ORDINATE_UNIT,
            header(labels, "state"),
            header(labels, "pressure"),
            header(labels, "temperature"),
            header(labels, "resolution"),
            header(labels, "spectrometer_data_system"),
            &conditions,
            header(labels, "$nist_source"),
            "manual_review_needed",
            "private_use_only",
        ]);
        metadata.push(serde_json::to_string(labels)?);
        // Both declared categorical targets name the same original JCAMP TITLE.
        metadata.extend(strings(&[compound, compound]));
        let values = channel
            .values
            .into_iter()
            .map(|value| value.to_string())
            .collect();
        spectra.push((format!("{id}_{:06}", index + 1), values, metadata));
        if !record.provenance.warnings.is_empty() {
            diagnostics.push(json!({"name": name, "warnings": record.provenance.warnings}));
        }
    }

    let mut projection = Projection::new(descriptor, strings(METADATA))?;
    let axis = common_axis.iter().map(f64::to_string).collect::<Vec<_>>();
    let name = block["name"]
        .as_str()
        .ok_or_else(|| invalid("Missing declared PNNL spectral source"))?;
    projection.add(descriptor, name, &axis, "", spectra, Ok)?;
    let tables = projection.finish()?;

    let mut proof = plan["provenance"].clone();
    proof["downloads"] = plan["resources"].clone();
    proof["formats_diagnostics"] = json!(diagnostics);
    let contract = json!({
        "source": block,
        "identity": {
            "sample_status": "unavailable",
            "identity": "unavailable",
            "columns": [],
            "target_review": ["source_spectrum"]
        }
    });
    crate::standard::project_with_contract(id, source, &tables, proof, descriptor, &contract)
}

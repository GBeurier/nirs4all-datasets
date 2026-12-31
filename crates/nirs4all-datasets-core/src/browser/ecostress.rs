// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local ECOSTRESS edition recipes. The inventory pins membership, order and
//! native axes from the edition. The catalog does not pin the upstream bytes.

use std::collections::HashMap;
use std::sync::OnceLock;

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{open_bytes, AxisKind};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::{Error, Result};

pub(super) const PROFILE: &str = "nirs4all.datasets.ecostress-local-origin-plan.v1";
const ORIGIN: &str = "https://speclib.jpl.nasa.gov/download";
const SUFFIX: &str = ".spectrum.txt";

#[derive(Deserialize)]
struct Recipe {
    prefix: String,
    axis_sha256: String,
    files: Vec<String>,
}

fn recipe(id: &str) -> Option<&'static Recipe> {
    static RECIPES: OnceLock<HashMap<String, Recipe>> = OnceLock::new();
    RECIPES
        .get_or_init(|| {
            serde_json::from_str(include_str!("ecostress.json")).expect("ECOSTRESS inventory")
        })
        .get(id)
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::InvalidArgument(format!("ECOSTRESS original: {error}"))
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    let recipe = recipe(id)?;
    let descriptor = local_descriptor(id)?;
    let declared = &descriptor["sources"][0];
    if declared["source_id"] != source {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    }
    let resources = recipe
        .files
        .iter()
        .map(|name| json!({"id":name,"name":name,"size_bytes":null,"sha256":null}))
        .collect::<Vec<_>>();
    Some(Ok(json!({
        "schema": PROFILE, "dataset_id": id, "source_id": source, "source": declared,
        "access": "local_only", "scope": "private_use_only", "resources": resources,
        "provenance": {"profile": PROFILE, "origin": ORIGIN, "acquisition": "local",
            "dataset_version": descriptor["versions"]["content"], "owner_version": env!("CARGO_PKG_VERSION"),
            "representation": "original-source-spectra", "canonical_identity_claimed": false,
            "expected_native_axis_sha256": recipe.axis_sha256, "original_bytes_pinned": false}
    })))
}

fn table() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn finish(name: &str, writer: Writer<Vec<u8>>) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

fn header_value<'a>(header: &'a Value, key: &str) -> &'a str {
    header[key].as_str().unwrap_or_default()
}

struct Observation<'a> {
    filename: &'a str,
    resource: &'a str,
    category: &'a str,
    instrument: &'a str,
    header: &'a Value,
    axis_min: String,
    axis_max: String,
    axis_len: String,
}

impl Observation<'_> {
    fn value(&self, name: &str) -> Result<&str> {
        let key = match name {
            "material_name" | "source_material_name" => "name",
            "class_label" => "class",
            "type" | "material_type" => "type",
            "location" => "origin",
            "date" => "collection_date",
            "sample_description" => "description",
            "acquisition_mode" => "measurement",
            "axis_unit" => "x_units",
            "signal_type" => "y_units",
            "notes" => "additional_information",
            "sample_id" | "source_sample_no" => "sample_no_",
            "ecostress_resource_id" => return Ok(self.resource),
            "source_file" | "source_source_file_name" => return Ok(self.filename),
            "source_url" => return Ok(ORIGIN),
            "category" | "source_sample_type" => return Ok(self.category),
            "instrument" => return Ok(self.instrument),
            "axis_min" => return Ok(&self.axis_min),
            "axis_max" => return Ok(&self.axis_max),
            "n_points_original" => return Ok(&self.axis_len),
            "publication_doi" => return Ok("10.1016/j.rse.2019.05.015"),
            "citation" => return Ok("Meerdink et al. 2019, Baldridge et al. 2009"),
            "license" => {
                return Ok(
                    "Copyright California Institute of Technology / JPL, all rights reserved",
                )
            }
            "rights_status" => return Ok("manual_review_needed"),
            "usage_scope" => return Ok("private_use_only"),
            "site" | "country" | "latitude" | "longitude" | "year" | "genus" | "family" => {
                return Ok("")
            }
            "species" if matches!(self.category, "vegetation" | "nonphotosyntheticvegetation") => {
                "class"
            }
            "species" => return Ok(""),
            "subclass" | "particle_size" | "owner" | "measurement" => name,
            name => name
                .strip_prefix("source_")
                .ok_or_else(|| invalid(format!("unknown column {name:?}")))?,
        };
        let value = header_value(self.header, key);
        if key == "sample_no_" && value.is_empty() {
            return Ok(header_value(self.header, "sample_no"));
        }
        Ok(value)
    }
}

fn columns<'a>(descriptor: &'a Value, role: &str) -> Result<Vec<&'a str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("missing variable declarations"))?
        .iter()
        .filter(|field| field["role"] == role)
        .map(|field| {
            field["name"]
                .as_str()
                .ok_or_else(|| invalid("missing variable name"))
        })
        .collect()
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let recipe = recipe(id).ok_or_else(|| invalid("unknown edition"))?;
    let descriptor = local_descriptor(id).ok_or_else(|| invalid("missing edition descriptor"))?;
    let declared = &plan["source"];
    let by_name: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect();
    if files.len() != recipe.files.len()
        || by_name.len() != files.len()
        || declared["n_observations"].as_u64() != Some(files.len() as u64)
    {
        return Err(invalid(
            "supply the complete original inventory with unique filenames",
        ));
    }
    let category = id
        .split('_')
        .nth(1)
        .ok_or_else(|| invalid("missing category"))?;
    let metadata_columns = columns(descriptor, "metadata")?;
    let targets = columns(descriptor, "target")?;
    let mut x = table();
    let mut m = table();
    let mut y = table();
    m.write_record(
        [
            "dataset_id",
            "observation_id",
            "sample_id",
            "source_file",
            "source_url",
        ]
        .into_iter()
        .chain(metadata_columns.iter().copied()),
    )
    .map_err(invalid)?;
    y.write_record(std::iter::once("observation_id").chain(targets.iter().copied()))
        .map_err(invalid)?;
    let mut common_axis = Vec::new();
    let mut inputs = Vec::with_capacity(files.len());
    let edition_id = recipe
        .prefix
        .strip_suffix('_')
        .ok_or_else(|| invalid("invalid observation prefix"))?;
    for (index, name) in recipe.files.iter().enumerate() {
        let file = by_name
            .get(name.as_str())
            .ok_or_else(|| invalid(format!("missing {name}")))?;
        let records =
            open_bytes(name, &file.bytes).map_err(|error| invalid(format!("{name}: {error}")))?;
        let [record] = records.as_slice() else {
            return Err(invalid(format!("{name}: expected one Formats record")));
        };
        let signal = record
            .signals
            .values()
            .next()
            .filter(|signal| {
                record.signals.len() == 1
                    && signal.dims == ["x"]
                    && signal.axis.kind == AxisKind::Wavelength
                    && signal.axis.unit == "um"
                    && signal.values.iter().all(|value| value.is_finite())
            })
            .ok_or_else(|| {
                invalid(format!(
                    "{name}: expected one finite spectrum on a micrometer axis"
                ))
            })?;
        let native_axis = &signal.axis.values;
        if common_axis.is_empty() {
            let coordinates: Vec<_> = native_axis
                .iter()
                .flat_map(|point| point.to_le_bytes())
                .collect();
            if declared["n_variables"].as_u64() != Some(native_axis.len() as u64)
                || sha256_hex_bytes(&coordinates) != recipe.axis_sha256
                || declared["axis_unit"] != "nm"
            {
                return Err(invalid(format!(
                    "{name}: native axis differs from the declared edition"
                )));
            }
            common_axis.clone_from(native_axis);
            x.write_record(
                std::iter::once("observation_id".to_owned())
                    .chain(native_axis.iter().map(|value| (value * 1000.0).to_string())),
            )
            .map_err(invalid)?;
        } else if native_axis != &common_axis {
            return Err(invalid(format!(
                "{name}: spectrum differs from the common native axis"
            )));
        }
        let header = record
            .metadata
            .get("vendor")
            .ok_or_else(|| invalid(format!("{name}: missing Formats header fields")))?;
        if header_value(header, "number_of_x_values")
            .parse::<usize>()
            .ok()
            != Some(native_axis.len())
        {
            return Err(invalid(format!(
                "{name}: spectrum differs from its declared point count"
            )));
        }
        let resource = name
            .strip_suffix(".txt")
            .ok_or_else(|| invalid("invalid resource filename"))?;
        let stem = name
            .strip_suffix(SUFFIX)
            .ok_or_else(|| invalid("invalid spectrum filename"))?;
        let (prefix, detector) = stem
            .rsplit_once('.')
            .ok_or_else(|| invalid("missing detector"))?;
        let (_, laboratory) = prefix
            .rsplit_once('.')
            .ok_or_else(|| invalid("missing laboratory"))?;
        let instrument = format!("{laboratory}.{detector}");
        let (start, end) = native_axis
            .first()
            .zip(native_axis.last())
            .ok_or_else(|| invalid("empty axis"))?;
        let observation = Observation {
            filename: name,
            resource,
            instrument: &instrument,
            category,
            header,
            axis_min: start.min(*end).to_string(),
            axis_max: start.max(*end).to_string(),
            axis_len: native_axis.len().to_string(),
        };
        let sample = observation.value("sample_id")?;
        if sample.is_empty() {
            return Err(invalid(format!("{name}: missing original sample number")));
        }
        let key = format!("{}{:06}", recipe.prefix, index + 1);
        let extras = metadata_columns
            .iter()
            .map(|name| observation.value(name))
            .collect::<Result<Vec<_>>>()?;
        m.write_record(
            [edition_id, key.as_str(), sample, name, ORIGIN]
                .into_iter()
                .chain(extras),
        )
        .map_err(invalid)?;
        let target_values = targets
            .iter()
            .map(|name| observation.value(name))
            .collect::<Result<Vec<_>>>()?;
        y.write_record(std::iter::once(key.as_str()).chain(target_values))
            .map_err(invalid)?;
        x.write_record(std::iter::once(key).chain(signal.values.iter().map(f64::to_string)))
            .map_err(invalid)?;
        inputs.push(json!({"name": name, "size_bytes":file.bytes.len(), "sha256":sha256_hex_bytes(&file.bytes)}));
    }
    let tables = [
        finish("X.csv", x)?,
        finish("M.csv", m)?,
        finish("Y.csv", y)?,
    ];
    let mut proof = plan["provenance"].clone();
    proof["downloads"] = json!(inputs);
    let contract = json!({"source": declared,
        "identity":{"sample_status":"available", "identity":"column", "preserve_sample_tokens":true,
            "columns":["sample_id"],"target_review":["source_spectrum"]}});
    crate::standard::project_with_contract(id, source, &tables, proof, descriptor, &contract)
}

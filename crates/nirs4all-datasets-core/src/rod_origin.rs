// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native-axis Raman Open Database recipes over the Formats registry.

use std::collections::HashMap;

use csv::{Writer, WriterBuilder};
use nirs4all_formats::{open_bytes, AxisKind, SpectralRecord};
use serde_json::Value;

use crate::browser::{metadata, BrowserFile};
use crate::hash::sha256_hex_bytes;
use crate::{Error, Result};

const BASE_URL: &str = "https://solsa.crystallography.net/rod/";
const TARGET: &str = "mineral_name";

struct AxisProfile {
    label: &'static str,
    sha256: &'static str,
}

fn profile(id: &str) -> Option<AxisProfile> {
    // Preserve the published group labels. Each independent SHA-256 pin is
    // calculated from the original standardized X header, as little-endian f64.
    let (label, sha256) = match id {
        "rod_raman_native_axis_1925points_13194863" => (
            "131948632f658817",
            "43956f7386aff11ebf8e9649f90bdcde4ce032575ad40b1b2570b2f7e763437e",
        ),
        "rod_raman_native_axis_2023points" => (
            "8dc604ea4b2c277f",
            "03f34873b4421ad6b92b0242ad31c9903c7aa4786dbbbae4360e0c29afbaa552",
        ),
        "rod_raman_native_axis_2478points_f5432ef0" => (
            "f5432ef05bf368f1",
            "3ceaf73f8ff689b0464441de8a31e9ccd3ab2ce19bfae9f4b4b86b52fbb7de1f",
        ),
        "rod_raman_native_axis_2515points_4efbe55b" => (
            "4efbe55b7913edc6",
            "c2a71ccbe410eba84e0796c113f5fa9e46ed890c28fb35e35c4af673fc559db7",
        ),
        "rod_raman_native_axis_2542points_f4e30a51" => (
            "f4e30a51825ab03c",
            "844d9a86d59adb94bc8c439435f5b43fb9437d2f9c1e6bc53b4b7302dab7bdc2",
        ),
        "rod_raman_native_axis_3071points_8b265991" => (
            "8b2659916ff2178e",
            "de87105fa97a2529458c0d97af8f47f6ff05ddc1532850564fc4e7ecb74191a0",
        ),
        "rod_raman_native_axis_3528points_0d479baa" => (
            "0d479baab4cbc2fc",
            "d4af08c722208f4c7a198f7627db3773d395a8a98624ff80ad7b1b9a774280a0",
        ),
        "rod_raman_native_axis_972points_5b53a6fe" => (
            "5b53a6fecfabbeea",
            "207cc2e8614cf9761f25783307c826dea79df29f0a515b5aea8e6f00139955a8",
        ),
        "rod_raman_native_axis_972points_70adf657" => (
            "70adf657ab5cfea1",
            "308808529e2e3b4a2f1132cf942be8a65ee54fca89ea27009562a4fa1ed7fe84",
        ),
        "rod_raman_native_axis_977points_4244c525" => (
            "4244c5254fe8c103",
            "daf8a9e016dec3cb77479e4103eae8279069a3d0ca2bd936773bcf410d97aee0",
        ),
        _ => return None,
    };
    Some(AxisProfile { label, sha256 })
}

pub(crate) fn supports(id: &str) -> bool {
    profile(id).is_some()
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("ROD original: {message}"))
}

fn code(filename: &str) -> Result<&str> {
    let code = filename
        .strip_suffix(".rod")
        .ok_or_else(|| invalid("Expected a ROD filename"))?;
    if code.len() != 7 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid(format!(
            "Invalid native sample code in {filename:?}"
        )));
    }
    Ok(code)
}

fn decode(file: &BrowserFile) -> Result<SpectralRecord> {
    let mut records = open_bytes(&file.name, &file.bytes)
        .map_err(|error| invalid(format!("{}: {error}", file.name)))?;
    if records.len() != 1 || records[0].provenance.format != "raman-open-database" {
        return Err(invalid(format!(
            "{}: expected one Formats ROD record",
            file.name
        )));
    }
    Ok(records.remove(0))
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn output(writer: Writer<Vec<u8>>, name: &str) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

fn axis_hash(axis: &[f64]) -> String {
    let coordinates: Vec<_> = axis.iter().flat_map(|point| point.to_le_bytes()).collect();
    sha256_hex_bytes(&coordinates)
}

fn field<'a>(record: &'a SpectralRecord, name: &str) -> Result<&'a str> {
    match record.metadata.get(name) {
        None | Some(Value::Null) => Ok(""),
        Some(Value::String(text)) => Ok(text),
        Some(_) => Err(invalid(format!("Expected scalar text for {name}"))),
    }
}

fn assemble(
    id: &str,
    files: &[&BrowserFile],
    descriptor: &Value,
    axis_profile: &AxisProfile,
) -> Result<Vec<BrowserFile>> {
    let source = match descriptor["sources"].as_array().map(Vec::as_slice) {
        Some([source]) if source["source_id"] == "X" && source["axis_unit"] == "cm-1" => source,
        _ => return Err(invalid("Expected the declared single wavenumber source")),
    };
    if source["n_observations"].as_u64() != Some(files.len() as u64)
        || files.is_empty()
        || descriptor["ids"]["sample_id_available"] != true
    {
        return Err(invalid(
            "Original records differ from the declared identity or dimensions",
        ));
    }
    let variables = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing descriptor variables"))?;
    let targets: Vec<_> = variables
        .iter()
        .filter(|variable| variable["role"] == "target")
        .filter_map(|variable| variable["name"].as_str())
        .collect();
    if targets != [TARGET] {
        return Err(invalid("Expected mineral_name as the sole declared target"));
    }
    let metadata_columns: Vec<_> = variables
        .iter()
        .filter(|variable| variable["role"] == "metadata")
        .map(|variable| {
            variable["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing metadata name"))
        })
        .collect::<Result<_>>()?;

    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    let provenance_columns = [
        "dataset_id",
        "observation_id",
        "sample_id",
        "source_file",
        "source_url",
    ];
    m.write_record(
        provenance_columns
            .into_iter()
            .chain(metadata_columns.iter().copied()),
    )
    .map_err(invalid)?;
    y.write_record(["observation_id", TARGET])
        .map_err(invalid)?;
    let mut common_axis = Vec::new();
    for file in files {
        let sample = code(&file.name)?;
        let observation = format!("{id}_{sample}");
        let record = decode(file)?;
        let signal = record
            .signals
            .get("intensity")
            .filter(|signal| {
                record.signals.len() == 1
                    && signal.dims == ["x"]
                    && signal.axis.kind == AxisKind::Wavenumber
                    && signal.axis.unit == "cm-1"
                    && signal.values.iter().all(|point| point.is_finite())
            })
            .ok_or_else(|| {
                invalid(format!(
                    "{}: expected a finite Raman intensity spectrum",
                    file.name
                ))
            })?;
        let axis = &signal.axis.values;
        if common_axis.is_empty() {
            if source["n_variables"].as_u64() != Some(axis.len() as u64)
                || axis_hash(axis) != axis_profile.sha256
            {
                return Err(invalid(format!(
                    "{}: differs from the declared native axis",
                    file.name
                )));
            }
            common_axis.clone_from(axis);
            let labels: Vec<_> = axis.iter().map(|point| point.to_string()).collect();
            x.write_record(
                std::iter::once("observation_id").chain(labels.iter().map(String::as_str)),
            )
            .map_err(invalid)?;
        } else if axis != &common_axis {
            return Err(invalid(format!(
                "{}: differs from the common native axis",
                file.name
            )));
        }
        let min = axis
            .first()
            .zip(axis.last())
            .map(|(a, b)| a.min(*b))
            .unwrap_or_default();
        let max = axis
            .first()
            .zip(axis.last())
            .map(|(a, b)| a.max(*b))
            .unwrap_or_default();
        let provenance = [id, &observation, sample, &file.name, BASE_URL];
        let axis_min = min.to_string();
        let axis_max = max.to_string();
        let points = axis.len().to_string();
        let extra = metadata_columns
            .iter()
            .map(|name| {
                Ok(match *name {
                    "axis_digest" => axis_profile.label,
                    "axis_unit" => "cm^-1",
                    "axis_min" => &axis_min,
                    "axis_max" => &axis_max,
                    "n_points_original" => &points,
                    "spectroscopy_type" => "Raman",
                    "axis_status" => "real_common_axis_subset",
                    "interpolation_applied" => "false",
                    "compound_source" => field(&record, "chemical_compound_source")?,
                    "rod_database_code" => sample,
                    name => field(&record, name)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        m.write_record(provenance.into_iter().chain(extra))
            .map_err(invalid)?;
        let mineral = field(&record, "chemical_name_mineral")?;
        let target = if mineral.trim().eq_ignore_ascii_case("unknown_mineral") {
            ""
        } else {
            mineral
        };
        y.write_record([observation.as_str(), target])
            .map_err(invalid)?;
        let values = signal.values.iter().map(|point| point.to_string());
        x.write_record(std::iter::once(observation).chain(values))
            .map_err(invalid)?;
    }
    Ok(vec![
        output(x, "X.csv")?,
        output(m, "M.csv")?,
        output(y, "Y.csv")?,
    ])
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let axis_profile = profile(id).ok_or_else(|| invalid(format!("No native recipe for {id}")))?;
    let expected = metadata()["original_manifests"][id]["files"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared originals"))?;
    let by_name: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect();
    if by_name.len() != files.len() || expected.len() != files.len() {
        return Err(invalid("Missing, duplicate or undeclared original files"));
    }
    let ordered = expected
        .iter()
        .map(|entry| {
            let name = entry["name"]
                .as_str()
                .ok_or_else(|| invalid("Invalid declared filename"))?;
            by_name
                .get(name)
                .copied()
                .ok_or_else(|| invalid(format!("Missing {name}")))
        })
        .collect::<Result<Vec<_>>>()?;
    assemble(id, &ordered, descriptor, &axis_profile)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn projects_formats_rod_records_with_only_mineral_as_target() {
        let profile = AxisProfile {
            label: "synthetic-axis",
            sha256: "a4b23c908ea257cbd55554c9fbf3267cb369889cc099e2addaf715f8dfec0c13",
        };
        let descriptor = json!({
            "sources":[{"source_id":"X","axis_unit":"cm-1","n_variables":2,"n_observations":2}],
            "ids":{"sample_id_available":true},
            "variables":[
                {"name":"mineral_name","role":"target"},
                {"name":"chemical_formula_sum","role":"metadata","semantic_role":"provenance"},
                {"name":"compound_source","role":"metadata","semantic_role":"provenance"},
                {"name":"rod_database_code","role":"metadata","semantic_role":"identifier"},
                {"name":"axis_digest","role":"metadata"},
                {"name":"chemical_name_mineral","role":"metadata"}
            ]
        });
        let file = BrowserFile {
            name: "3500102.rod".into(),
            bytes: b"data_3500102\n_chemical_name_mineral Corundum\n_chemical_formula_sum 'Al2 O3'\n_chemical_compound_source Natural\nloop_\n_raman_spectrum.raman_shift\n_raman_spectrum.intensity\n50.5 10\n51.5 20\n".to_vec(),
        };
        let unknown = BrowserFile {
            name: "0000123.rod".into(),
            bytes: b"data_0000123\n_chemical_name_mineral unknown_mineral\nloop_\n_raman_spectrum.raman_shift\n_raman_spectrum.intensity\n50.5 21\n51.5 11\n".to_vec(),
        };
        let files = [&file, &unknown];
        let tables = assemble("sample", &files, &descriptor, &profile).unwrap();
        assert_eq!(
            tables[0].bytes,
            b"observation_id;50.5;51.5\nsample_3500102;10;20\nsample_0000123;21;11\n"
        );
        assert_eq!(
            tables[1].bytes,
            b"dataset_id;observation_id;sample_id;source_file;source_url;chemical_formula_sum;compound_source;rod_database_code;axis_digest;chemical_name_mineral\nsample;sample_3500102;3500102;3500102.rod;https://solsa.crystallography.net/rod/;Al2 O3;Natural;3500102;synthetic-axis;Corundum\nsample;sample_0000123;0000123;0000123.rod;https://solsa.crystallography.net/rod/;;;0000123;synthetic-axis;unknown_mineral\n"
        );
        assert_eq!(
            tables[2].bytes,
            b"observation_id;mineral_name\nsample_3500102;Corundum\nsample_0000123;\n"
        );
        let mut obsolete_descriptor = descriptor.clone();
        obsolete_descriptor["variables"][3]["role"] = json!("target");
        assert!(assemble("sample", &files, &obsolete_descriptor, &profile).is_err());
        assert!(assemble(
            "sample",
            &files,
            &descriptor,
            &AxisProfile {
                label: "different-axis",
                sha256: ""
            }
        )
        .is_err());
    }
}

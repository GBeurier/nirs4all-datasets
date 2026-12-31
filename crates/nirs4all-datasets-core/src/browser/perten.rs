// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local projection of the original Perten cereal archive.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::{json, Value};

use super::{local_descriptor, BrowserFile, BrowserPrepared};
use crate::hash::sha256_hex_bytes;
use crate::measured_simple::{invalid, require, sheet, strings, table, Projection};
use crate::{Error, Result};

pub(super) const PROFILE: &str = "nirs4all.datasets.local-perten-origin-plan.v1";
const ID: &str = "perten_cereals_nir";
type Pin = (&'static str, u64, &'static str);
const ARCHIVE: Pin = (
    "sensAIfood_Perten.zip",
    499245,
    "aa90b0df79f8206a491851bb60c102e72c4256ea2744c8d5eb90029d7eab259f",
);
const MEMBERS: [(&str, Pin, Pin); 3] = [
    (
        "barley",
        (
            "Barley_sensAIfood_Perten.csv",
            263812,
            "55cbcbcb6e83f71cb911c4e52e9a6f94559b5bcbe64878784d261c53904a9af0",
        ),
        (
            "Barley_sensAIfood_Perten_metadata.xlsx",
            19307,
            "de05b57e6b50aea1508d8870c555517c9da7c259f1b978e6807c3495606be112",
        ),
    ),
    (
        "corn",
        (
            "Corn_sensAIfood_Perten.csv",
            263018,
            "967428a8f062e6e90294101af44e3b74ce8a242f1c6a9149f2896f88fcaec0e9",
        ),
        (
            "Corn_sensAIfood_Perten_metadata.xlsx",
            19285,
            "0ac5692b47f3130e59d3a6c9bdbb5567112c349c683f925f66a9740bdab0349f",
        ),
    ),
    (
        "wheat",
        (
            "Wheat_sensAIfood_Perten.csv",
            263926,
            "ffc92fabbbce0acf11aab3f3787fcfe19a2c347c8198e7fb8956d833fee4fc7e",
        ),
        (
            "Wheat_sensAIfood_Perten_metadata.xlsx",
            19346,
            "4d922a0efc7256c32cf78f80dcbbcf20d6457eddc1e984d33a089843df2a1b8f",
        ),
    ),
];

fn resource((name, size, hash): Pin) -> Value {
    json!({"id":name,"name":name,"size_bytes":size,"sha256":hash})
}

pub(super) fn plan(id: &str, source: &str) -> Option<Result<Value>> {
    if id != ID {
        return None;
    }
    let Some(descriptor) = local_descriptor(id) else {
        return Some(Err(Error::UnknownDataset(id.into())));
    };
    let Some(block) = descriptor["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|item| item["source_id"] == source)
    else {
        return Some(Err(invalid(format!("{id}: unknown source {source:?}"))));
    };
    let extracted = MEMBERS
        .iter()
        .flat_map(|&(_, csv, metadata)| [resource(csv), resource(metadata)])
        .collect::<Vec<_>>();
    Some(Ok(
        json!({"schema":PROFILE,"dataset_id":id,"source_id":source,"source":block,"access":"local_only",
        "resources":[resource(ARCHIVE)],"extracted_resources":extracted,
        "provenance":{"profile":PROFILE,"acquisition":"local","representation":"author-files",
            "dataset_version":descriptor["versions"]["content"],"identity_policy":"source_csv_id",
            "documented_splits":descriptor["splits"],"canonical_identity_claimed":false,
            "owner_version":env!("CARGO_PKG_VERSION")}}),
    ))
}

fn verify(file: &BrowserFile, (name, size, expected): Pin) -> Result<()> {
    require(
        file.name == name && file.bytes.len() as u64 == size,
        &format!("Unexpected original name or size for {name}"),
    )?;
    let actual = sha256_hex_bytes(&file.bytes);
    if actual != expected {
        return Err(Error::ChecksumMismatch {
            name: name.into(),
            expected: expected.into(),
            actual,
        });
    }
    Ok(())
}

fn workbook_fields(file: &BrowserFile) -> Result<BTreeMap<String, String>> {
    let rows = sheet(file, Some("spectra_metadata"), None)?;
    require(
        rows[0] == ["Field", "Value", "Extra comments"],
        "Unexpected Perten protocol columns",
    )?;
    let mut fields = BTreeMap::new();
    for row in rows.iter().skip(1).filter(|row| !row[0].is_empty()) {
        let key = row[0]
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        for (prefix, token) in [("meta_", &row[1]), ("meta_comment_", &row[2])] {
            if !token.is_empty() {
                require(
                    fields
                        .insert(format!("{prefix}{key}"), token.clone())
                        .is_none(),
                    "Duplicate Perten protocol field",
                )?;
            }
        }
    }
    require(
        fields
            .get("meta_Wavelength_Range_nm")
            .is_some_and(|axis| axis == "950-1650")
            && fields.contains_key("meta_Geometry"),
        "Unexpected Perten wavelength or geometry declaration",
    )?;
    Ok(fields)
}

pub(super) fn prepare(
    id: &str,
    source: &str,
    plan: &Value,
    files: &[BrowserFile],
) -> Result<BrowserPrepared> {
    let descriptor = local_descriptor(id).ok_or_else(|| Error::UnknownDataset(id.into()))?;
    let mut provenance = plan["provenance"].clone();
    let mut archive = if let [file] = files {
        verify(file, ARCHIVE)?;
        provenance["archive"] = resource(ARCHIVE);
        Some(zip::ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?)
    } else {
        require(
            files.len() == 2 * MEMBERS.len(),
            "Supply the Perten archive or all six data and metadata members",
        )?;
        None
    };
    let mut entry = |pin: Pin| -> Result<BrowserFile> {
        let file = if let Some(zip) = &mut archive {
            let mut item = zip.by_name(pin.0).map_err(invalid)?;
            let mut bytes = Vec::with_capacity(pin.1 as usize);
            item.read_to_end(&mut bytes)?;
            BrowserFile {
                name: pin.0.into(),
                bytes,
            }
        } else {
            crate::measured_simple::file(files, pin.0)?.clone()
        };
        verify(&file, pin)?;
        Ok(file)
    };
    let mut fields = BTreeSet::new();
    let mut crops = Vec::new();
    for (name, csv, metadata) in MEMBERS {
        let rows = read_delimited_records(&entry(csv)?.bytes, ',', true, None).map_err(invalid)?;
        let workbook = workbook_fields(&entry(metadata)?)?;
        fields.extend(workbook.keys().cloned());
        crops.push((name, csv.0, rows, workbook));
    }
    let axis: Vec<_> = (950..=1650)
        .step_by(5)
        .map(|wavelength| wavelength.to_string())
        .collect();
    let mut metadata = strings(&[
        "sample_id",
        "cereal_type",
        "crop",
        "product_type",
        "target_set",
        "source_file",
        "original_row_id",
        "instrument",
        "acquisition_mode",
        "wavelength_unit",
        "country",
        "year",
        "variety",
        "notes",
        "source_Spectrometer",
        "source_Country",
        "source_Year",
        "source_Variety",
    ]);
    metadata.extend(fields.iter().cloned());
    let mut input = Vec::new();
    for (crop, filename, rows, workbook) in &crops {
        let (header, data) = table(rows)?;
        require(
            data.len() == 150
                && header[..8]
                    == [
                        "ID",
                        "Spectrometer",
                        "Cereal",
                        "Variety",
                        "Country",
                        "Year",
                        "Moisture",
                        "Protein",
                    ]
                && header[8..] == axis,
            "Unexpected Perten columns or crop row count",
        )?;
        input.extend(data.iter().map(|row| (*crop, *filename, row, workbook)));
    }
    let mut projection = Projection::new(descriptor, metadata)?;
    projection.add(
        descriptor,
        "Perten NIR spectra",
        &axis,
        "",
        input,
        |(crop, filename, row, workbook)| {
            require(
                row[2] == crop,
                "Perten source row has a mismatched cereal label",
            )?;
            let sample = &row[0];
            let optional = |index: usize| {
                if row[index] == "0" {
                    String::new()
                } else {
                    row[index].clone()
                }
            };
            let mut labels = vec![
                sample.clone(),
                row[2].clone(),
                row[2].clone(),
                "whole grain".into(),
                "moisture_and_protein".into(),
                filename.into(),
                sample.clone(),
                optional(1),
                workbook["meta_Geometry"].clone(),
                "nm".into(),
                optional(4),
                optional(5),
                optional(3),
                "Zero-valued source metadata indicates unknown or missing values.".into(),
                row[1].clone(),
                row[4].clone(),
                row[5].clone(),
                row[3].clone(),
            ];
            labels.extend(
                fields
                    .iter()
                    .map(|key| workbook.get(key).cloned().unwrap_or_default()),
            );
            labels.extend_from_slice(&row[6..8]);
            Ok((sample.clone(), row[8..].to_vec(), labels))
        },
    )?;
    let tables = projection.finish()?;
    provenance["downloads"] = if provenance.get("archive").is_some() {
        plan["resources"].clone()
    } else {
        plan["extracted_resources"].clone()
    };
    let contract = json!({"source":plan["source"],"identity":{"sample_status":"available", "identity":"column",
        "columns":["sample_id"],"preserve_sample_tokens":true,"target_review":["source_id"]}});
    crate::standard::project_with_contract(id, source, &tables, provenance, descriptor, &contract)
}

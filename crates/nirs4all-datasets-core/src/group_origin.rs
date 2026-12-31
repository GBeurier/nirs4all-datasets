// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Pinned measured-origin groups with the same declared table layout.

use std::collections::HashMap;

use csv::{ReaderBuilder, StringRecord, Writer, WriterBuilder};
use serde_json::Value;

use crate::browser::{metadata, BrowserFile};
use crate::{Error, Result};

mod cotton;
mod raman;

#[derive(Clone, Copy)]
enum Recipe {
    Pears,
    Ilmenite,
    Silicate,
    Cotton,
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "rocha_ceot_2019" | "rocha_ceot_2021" => Self::Pears,
            "ilmenite_vials" => Self::Ilmenite,
            "silicate_grains" => Self::Silicate,
            "cotton_immersion" => Self::Cotton,
            _ => return None,
        })
    }

    fn filenames(self) -> &'static [&'static str] {
        match self {
            Self::Pears => &["data_train.csv", "data_test.csv"],
            Self::Ilmenite => &[
                "231101_ilmenite_metadata.csv",
                "231101_ilmenite_spectra.csv",
            ],
            Self::Silicate => &[
                "metadata_raman_grainsize.csv",
                "spectra_raman_grainsize.csv",
            ],
            Self::Cotton => &[
                "BlueLakeFabric_Raw.csv",
                "BlueOceanFabric_Raw.csv",
                "MagentaLakeFabric_Raw.csv",
                "MagentaOceanFabric_Raw.csv",
            ],
        }
    }
}

pub(crate) fn supports(id: &str) -> bool {
    Recipe::for_id(id).is_some()
}

/// Project original bytes already verified by the retrieval layer.
pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let recipe = Recipe::for_id(id).ok_or_else(|| invalid("Unsupported measured group"))?;
    let declared = metadata()["original_manifests"][id]["files"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared measured originals"))?;
    let expected = recipe.filenames();
    let by_name: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect();
    if files.len() != expected.len()
        || by_name.len() != expected.len()
        || declared.len() != expected.len()
        || !declared.iter().all(|entry| {
            entry["name"]
                .as_str()
                .is_some_and(|name| expected.contains(&name))
                && entry["sha256"].is_string()
                && entry["size"].is_u64()
                && entry["url"].is_string()
        })
    {
        return Err(invalid(
            "Missing, duplicate or undeclared measured originals",
        ));
    }
    let ordered = expected
        .iter()
        .map(|&name| {
            by_name
                .get(name)
                .copied()
                .ok_or_else(|| invalid(format!("Missing {name}")))
        })
        .collect::<Result<Vec<_>>>()?;
    let sources = descriptor["sources"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared sources"))?;
    match (recipe, ordered.as_slice(), sources.as_slice()) {
        (Recipe::Pears, [train, test], [source]) => pears(train, test, source),
        (Recipe::Ilmenite | Recipe::Silicate, [reference, spectra], [source]) => raman::assemble(
            reference,
            spectra,
            source,
            matches!(recipe, Recipe::Silicate),
        ),
        (Recipe::Cotton, _, [_, _, _, _]) => cotton::assemble(&ordered, sources),
        _ => Err(invalid(
            "Measured source count differs from the declaration",
        )),
    }
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Measured original: {message}"))
}

fn reader(bytes: &[u8]) -> csv::Reader<&[u8]> {
    ReaderBuilder::new().from_reader(bytes)
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn output(writer: Writer<Vec<u8>>, name: impl Into<String>) -> Result<BrowserFile> {
    Ok(BrowserFile {
        name: name.into(),
        bytes: writer.into_inner().map_err(invalid)?,
    })
}

fn number(text: &str) -> Result<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid("Expected a finite measured number"))
}

fn observation(value: &str) -> Result<&str> {
    if value.trim().is_empty() {
        return Err(invalid("Missing original observation key"));
    }
    Ok(value)
}

fn axis(labels: impl Iterator<Item = f64>, source: &Value) -> Result<Vec<String>> {
    let axis: Vec<_> = labels.collect();
    if axis.len() < 2
        || source["n_variables"].as_u64() != Some(axis.len() as u64)
        || (!axis.windows(2).all(|pair| pair[0] < pair[1])
            && !axis.windows(2).all(|pair| pair[0] > pair[1]))
    {
        return Err(invalid(
            "Original axis does not match the declared monotone grid",
        ));
    }
    Ok(axis.iter().map(f64::to_string).collect())
}

fn matrix_header(writer: &mut Writer<Vec<u8>>, axis: &[String]) -> Result<()> {
    writer
        .write_record(std::iter::once("observation_id").chain(axis.iter().map(String::as_str)))
        .map_err(invalid)
}

fn measured_cell(value: &str) -> Result<&str> {
    let value = value.trim();
    if value.is_empty() || value.eq_ignore_ascii_case("nan") {
        Ok("")
    } else {
        number(value)?;
        Ok(value)
    }
}

fn write_spectrum(
    writer: &mut Writer<Vec<u8>>,
    key: &str,
    values: impl Iterator<Item = Result<impl AsRef<str>>>,
) -> Result<()> {
    let mut row = StringRecord::new();
    row.push_field(key);
    for value in values {
        row.push_field(value?.as_ref());
    }
    writer.write_record(&row).map_err(invalid)
}

fn pears(train: &BrowserFile, test: &BrowserFile, source: &Value) -> Result<Vec<BrowserFile>> {
    use std::collections::HashSet;

    if source["name"] != "Rocha" || source["axis_unit"] != "nm" || source["source_id"] != "X" {
        return Err(invalid("Expected the declared Rocha pear source"));
    }
    let mut train = reader(&train.bytes);
    let mut test = reader(&test.bytes);
    let headers = train.headers().map_err(invalid)?.clone();
    if &headers != test.headers().map_err(invalid)? || headers.len() < 4 {
        return Err(invalid(
            "Train/test pear headers do not describe the same grid",
        ));
    }
    let width = headers.len() - 2;
    let labels = headers
        .iter()
        .skip(1)
        .take(width)
        .map(|label| number(&label.replace(',', ".")))
        .collect::<Result<Vec<_>>>()?;
    let axis = axis(labels.into_iter(), source)?;
    let mut x = writer();
    let mut y = writer();
    let mut m = writer();
    matrix_header(&mut x, &axis)?;
    y.write_record(["observation_id", "brix"])
        .map_err(invalid)?;
    m.write_record(["observation_id", "measurement", "split_original"])
        .map_err(invalid)?;
    let mut keys = HashSet::new();
    // The existing recipe retains source-declared partitions in train/test
    // file order, without applying a split or treating measurements as samples.
    for (records, split) in [(train.records(), "train"), (test.records(), "test")] {
        for row in records {
            let row = row.map_err(invalid)?;
            let key = observation(&row[0])?;
            if !keys.insert(key.to_string()) {
                return Err(invalid(
                    "Duplicate pear measurement across original partitions",
                ));
            }
            let brix = &row[width + 1];
            number(brix)?;
            write_spectrum(
                &mut x,
                key,
                row.iter().skip(1).take(width).map(measured_cell),
            )?;
            y.write_record([key, brix]).map_err(invalid)?;
            m.write_record([key, key, split]).map_err(invalid)?;
        }
    }
    if source["n_observations"].as_u64() != Some(keys.len() as u64) {
        return Err(invalid(
            "Pear observation count differs from the declaration",
        ));
    }
    Ok(vec![
        output(x, "X.csv")?,
        output(m, "M.csv")?,
        output(y, "Y.csv")?,
    ])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn pear_records_keep_measurement_keys_brix_and_the_declared_partition() {
        let train = BrowserFile {
            name: "data_train.csv".into(),
            bytes: b"measurement,500.0,501.5,Brix\n0004,0.12,,11.5\n".to_vec(),
        };
        let mut test = BrowserFile {
            name: "data_test.csv".into(),
            bytes: b"measurement,500.0,501.5,Brix\n0002,0.15,0.42,14.2\n".to_vec(),
        };
        let source = json!({"name":"Rocha","axis_unit":"nm","source_id":"X","n_variables":2,"n_observations":2});
        let tables = pears(&train, &test, &source).unwrap();
        assert_eq!(
            tables[0].bytes,
            b"observation_id;500;501.5\n0004;0.12;\n0002;0.15;0.42\n"
        );
        assert_eq!(
            tables[1].bytes,
            b"observation_id;measurement;split_original\n0004;0004;train\n0002;0002;test\n"
        );
        assert_eq!(
            tables[2].bytes,
            b"observation_id;brix\n0004;11.5\n0002;14.2\n"
        );
        test.bytes = b"measurement,500.0,501.5,Brix\n0004,0.15,0.42,14.2\n".to_vec();
        assert!(pears(&train, &test, &source).is_err());
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! sensAIfood member dictionaries and product-labelled chocolate spectra.
use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{invalid, number, require, sheet, strings, table, Projection};
use crate::{Error, Result};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use std::collections::HashMap;

const CHOCOLATE: &str = "chocolate_bars_milk_nir";
const CORDOBA: &str = "cordoba_cereals_nir";
pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        CHOCOLATE | CORDOBA | "craw_cereals_nir" | "grainit_cereals_nir"
    )
}

fn cereals(id: &str, file: &BrowserFile, d: &Value) -> Result<Vec<BrowserFile>> {
    let mut z = archive(&file.bytes)?;
    let all = members(&mut z, |n| n.ends_with(".csv") || n.ends_with(".xlsx"))?;
    let mut csv = all
        .iter()
        .filter(|(k, _)| k.ends_with(".csv"))
        .collect::<Vec<_>>();
    // Preparation and observation prefix use the original ZIP order.
    csv.sort_by_key(|(_, i)| **i);
    require(
        csv.len() == d["sources"].as_array().unwrap().len(),
        "Incomplete cereal archive",
    )?;
    let mut out = Projection::new(
        d,
        strings(&[
            "ID",
            "Spectrometer",
            "Cereal",
            "Variety",
            "Country",
            "Year",
            "member",
            "preparation",
            "reading",
            "moisture_raw",
            "moisture_unit",
            "moisture_method",
            "protein_raw",
            "protein_unit",
            "protein_method",
            "moisture_basis",
        ]),
    )?;
    for (index, (name, pos)) in csv.into_iter().enumerate() {
        require(
            d["sources"][index]["name"] == *name,
            "Unexpected cereal member order",
        )?;
        let base = name.trim_end_matches(".csv").trim_end_matches("_v2");
        let companion = format!("{base}_metadata.xlsx");
        let key = all
            .get(&companion)
            .ok_or_else(|| invalid("Missing cereal dictionary"))?;
        let dict = sheet(
            &BrowserFile {
                name: companion,
                bytes: member(&mut z, *key)?,
            },
            None,
            None,
        )?;
        let fields = dict
            .iter()
            .filter(|r| r.len() >= 2)
            .map(|r| (r[0].trim(), r[1].trim()))
            .collect::<HashMap<_, _>>();
        let get = |k: &str| {
            fields
                .get(k)
                .copied()
                .ok_or_else(|| invalid(format!("Missing cereal dictionary entry {k}")))
        };
        let refs = [
            (
                get("Units for Moisture")?,
                get("Reference Method Moisture")?,
            ),
            (get("Units for Protein")?, get("Reference Method Protein")?),
        ];
        let mut rows =
            read_delimited_records(&member(&mut z, *pos)?, ',', true, None).map_err(invalid)?;
        rows.retain(|row| row.iter().any(|field| !field.trim().is_empty()));
        let (h, data) = table(&rows)?;
        require(
            h.len() > 8
                && h[..8]
                    == [
                        "ID",
                        "Spectrometer",
                        "Cereal",
                        "Variety",
                        "Country",
                        "Year",
                        "Moisture",
                        "Protein",
                    ],
            "Unexpected cereal headers",
        )?;
        let preparation = if id == CORDOBA && matches!(index, 1 | 5) {
            "ground"
        } else {
            "whole"
        };
        out.add(d, name, &h[8..], "", data, |r| {
            require(!r[0].is_empty(), "Missing cereal ID")?;
            let reading = format!("{}:{}", index + 1, r[0]);
            let mut fields_out = r[..6].to_vec();
            fields_out.extend(strings(&[name, preparation, &reading]));
            let mut targets = Vec::new();
            for (value, (unit, method)) in r[6..8].iter().zip(refs) {
                let raw = number(value)?;
                let absent = unit.starts_with("Not available");
                require(
                    if absent {
                        raw == 0. && method.is_empty()
                    } else {
                        unit.starts_with('%') && !method.is_empty()
                    },
                    "Invalid cereal reference method",
                )?;
                fields_out.extend(strings(&[value, unit, method]));
                // Keep the vendor's estimate as metadata only.
                targets.push(if absent || raw == 0. || method.contains("NIR XDS") {
                    String::new()
                } else {
                    value.clone()
                });
            }
            fields_out.push(
                fields
                    .get("Reference for moisture")
                    .copied()
                    .unwrap_or_default()
                    .into(),
            );
            fields_out.extend(targets);
            Ok((reading, r[8..].to_vec(), fields_out))
        })?;
    }
    out.finish()
}

fn values(v: &Value) -> Result<Vec<String>> {
    v.as_array()
        .filter(|a| a.len() == 228)
        .ok_or_else(|| invalid("Expected 228 chocolate channels"))?
        .iter()
        .map(|n| {
            n.as_number()
                .map(ToString::to_string)
                .ok_or_else(|| invalid("Expected numeric chocolate signals"))
        })
        .collect()
}
fn chocolate(file: &BrowserFile, d: &Value) -> Result<Vec<BrowserFile>> {
    let mut rows: serde_json::Map<String, Value> = serde_json::from_slice(&file.bytes)?;
    require(
        rows.shift_remove("Output") == Some(Value::from("Leche"))
            && rows.shift_remove("Labels")
                == Some(serde_json::json!({"Leche":"Numerical","Cacao":"Numerical"}))
            && rows.len() == 505,
        "Unexpected chocolate file",
    )?;
    let grid = &rows.values().next().unwrap()["Wavelength"];
    let axis = values(grid)?;
    let mut labels = HashMap::new();
    let mut out = Projection::new(
        d,
        strings(&[
            "hour",
            "Cacao",
            "product_key",
            "repetition",
            "protocol_temperature",
        ]),
    )?;
    for (key, row) in &rows {
        let (product, rep) = key
            .rsplit_once('_')
            .ok_or_else(|| invalid("Missing product repetition"))?;
        require(
            !product.is_empty()
                && (rep == "Leche" || rep.parse::<usize>().is_ok())
                && &row["Wavelength"] == grid
                && row["Hour"].is_string(),
            "Unexpected chocolate measurement",
        )?;
        let label = &row["Labels"];
        require(
            label["Cacao"].is_number()
                && label["Leche"].is_number()
                && labels.insert(product, label).is_none_or(|old| old == label),
            "Conflicting chocolate labels",
        )?;
    }
    require(
        labels.len() == 33
            && labels
                .values()
                .filter(|l| l["Leche"].as_f64() == Some(1.))
                .count()
                == 11
            && labels
                .values()
                .filter(|l| l["Leche"].as_f64() == Some(0.))
                .count()
                == 22,
        "Unexpected milk groups",
    )?;
    for signal in ["Intensity", "Absorbance", "Reflectance"] {
        out.add(d, signal, &axis, "", &rows, |(key, row)| {
            let (product, rep) = key.rsplit_once('_').unwrap();
            Ok((
                key.clone(),
                values(&row[signal])?,
                strings(&[
                    row["Hour"].as_str().unwrap(),
                    &row["Labels"]["Cacao"].to_string(),
                    product,
                    rep,
                    "8",
                    &row["Labels"]["Leche"].to_string(),
                ]),
            ))
        })?;
    }
    out.finish()
}
pub(crate) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected one product archive or JSON file"));
    };
    if d["tier"] != "public" || d["id"] != id || !supports(id) {
        return Err(Error::UnknownDataset(id.into()));
    }
    if id == CHOCOLATE {
        chocolate(file, d)
    } else {
        cereals(id, file, d)
    }
}

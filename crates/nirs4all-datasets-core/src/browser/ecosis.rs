// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Source-specific EcoSIS recipe declarations and lookup row policy.

use std::collections::HashMap;

use nirs4all_io_core::materialize::frame::{Column, Frame};
use serde_json::{json, Map, Value};

use super::{cell_value, refuse};
use crate::error::Result;

pub(super) const BLOCK_PROFILE: &str = "public-ecosis-source-table-v1";

pub(super) fn source_recipe<'a>(recipe: &'a Value, source: &str) -> &'a Value {
    recipe
        .get("blocks")
        .map_or(recipe, |blocks| &blocks[source])
}

/// The selected table occupies its declared range in the dataset-level sequence.
pub(super) fn observation_offset(sources: &[Value], source: &str) -> u64 {
    sources
        .iter()
        .take_while(|item| item["source_id"] != source)
        .map(|item| item["n_observations"].as_u64().unwrap())
        .sum()
}

/// Reduce a lookup before the IO many-to-one join, retaining the complete
/// original rows for each repeated key in source order.
pub(super) fn first_with_records(
    frame: Frame,
    keys: &[String],
    filename: &str,
    stem: &str,
) -> Result<(Frame, Value)> {
    if !frame.has_column(&keys[0]) {
        return Err(refuse(format!(
            "{filename}: missing lookup key {:?}",
            keys[0]
        )));
    }
    let mut groups = HashMap::new();
    let mut mask = vec![false; frame.n_rows];
    for (row, key) in frame.join_key_tuples(keys).into_iter().enumerate() {
        let key =
            key.ok_or_else(|| refuse(format!("{filename}: missing lookup key {:?}", keys[0])))?;
        let rows: &mut Vec<usize> = groups.entry(key).or_default();
        mask[row] = rows.is_empty();
        rows.push(row);
    }
    let mut duplicates = 0;
    let mut duplicate_rows = 0;
    let mut records = vec![None; frame.n_rows];
    for rows in groups.values().filter(|rows| rows.len() > 1) {
        duplicates += 1;
        duplicate_rows += rows.len();
        let original: Vec<Map<String, Value>> = rows
            .iter()
            .map(|&row| {
                frame
                    .columns
                    .iter()
                    .map(|column| {
                        let cell = &column.values[row];
                        if matches!(cell, nirs4all_io_core::materialize::frame::Cell::Float(value) if value.is_infinite()) {
                            return Err(refuse(format!(
                                "{filename}: nonfinite observed value in lookup column {:?}",
                                column.name
                            )));
                        }
                        Ok((column.name.clone(), cell_value(cell)))
                    })
                    .collect::<Result<_>>()
            })
            .collect::<Result<_>>()?;
        records[rows[0]] =
            Some(serde_json::to_string(&original).map_err(|error| refuse(error.to_string()))?);
    }
    let retained = if duplicates > 0 {
        let mut retained = frame.mask_rows(&mask);
        let name = format!("raw_{stem}_duplicate_records");
        if retained.has_column(&name) {
            return Err(refuse(format!(
                "{filename}: conflicting lookup column {name:?}"
            )));
        }
        retained.columns.push(Column::text(
            &name,
            records
                .into_iter()
                .zip(mask)
                .filter_map(|(record, keep)| keep.then_some(record)),
        ));
        retained
    } else {
        frame
    };
    Ok((
        retained,
        json!({"duplicate_policy": "first_with_records", "duplicate_keys": duplicates,
               "duplicate_lookup_rows": duplicate_rows, "discarded_lookup_rows": duplicate_rows - duplicates}),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::super::{
        browser_catalog, join_lookup, metadata, prepare_browser_dataset, read_original_csv, reason,
        resolve_browser_plan, BrowserFile, LoadingParams,
    };

    #[test]
    fn cabo_sources_keep_their_own_axis_targets_and_origin_identity() {
        let id = "ecosis_cabo_2018_2019_leaf_level_spectra_v2_nirs";
        let catalog = browser_catalog();
        let dataset = catalog["datasets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|dataset| dataset["id"] == id)
            .unwrap();
        for (index, (source, filename, target, absent_target, row_number)) in [
            ("X_reflectance", "ref_spec.csv", "LMA", "EWT", "000001"),
            ("X_transmittance", "trans_spec.csv", "EWT", "LMA", "001972"),
        ]
        .into_iter()
        .enumerate()
        {
            let plan = resolve_browser_plan(id, source).unwrap();
            assert_eq!(dataset["sources"][index]["status"], "supported");
            assert_eq!(dataset["sources"][index]["resources"], plan["resources"]);
            assert_eq!(plan["resources"].as_array().unwrap().len(), 1);
            assert_eq!(plan["resources"][0]["name"], filename);
            let mut headers = vec!["sample_id".to_string(), target.to_string(), "note".into()];
            headers.extend((400..=2400).map(|band| band.to_string()));
            let mut row = vec!["CABO-1", "3.125", "leaf"];
            row.resize(headers.len(), "0.5");
            let mut csv = csv::Writer::from_writer(Vec::new());
            csv.write_record(&headers).unwrap();
            csv.write_record(&row).unwrap();
            let prepared = prepare_browser_dataset(
                &plan,
                &[BrowserFile {
                    name: filename.into(),
                    bytes: csv.into_inner().unwrap(),
                }],
            )
            .unwrap();
            let columns = &prepared.spec["sources"][0]["columns"];
            assert_eq!(columns[0]["select"].as_array().unwrap().len(), 2001);
            assert_eq!(columns[1]["select"], json!([target]));
            assert_eq!(
                prepared.provenance["target_types"],
                json!({(target): "numeric"})
            );
            let mut output = csv::Reader::from_reader(&prepared.files[0].bytes[..]);
            let headers = output.headers().unwrap().clone();
            assert!(!headers.iter().any(|name| name == absent_target));
            let row = output.records().next().unwrap().unwrap();
            let column = |name| &row[headers.iter().position(|field| field == name).unwrap()];
            assert_eq!(column("observation_id"), format!("{id}_{row_number}"));
            assert_eq!(column("sample_id"), "CABO-1");
            assert_eq!(
                column("ecosis_resource_id"),
                plan["resources"][0]["id"].as_str().unwrap()
            );
            assert_eq!(column(target), "3.125");
            assert_eq!(column("note"), "leaf");
            assert_eq!(
                prepared.spec["signal_type"],
                if index == 0 {
                    "reflectance"
                } else {
                    "transmittance"
                }
            );
        }
    }

    #[test]
    fn declared_duplicate_lookup_keeps_first_match_and_all_duplicate_records() {
        let params = LoadingParams::from_value(Some(&json!({"delimiter": ",", "has_header": true,
            "na": {"policy": "ignore"}})))
        .unwrap();
        let (left, _) = read_original_csv(
            &BrowserFile {
                name: "spectra.csv".into(),
                bytes: b"SampleID,400\nB,0.2\nA,0.3\nA,0.4\nC,0.5\n".to_vec(),
            },
            &params,
            None,
        )
        .unwrap();
        let input = BrowserFile {
            name: "traits.csv".into(),
            bytes: b"SampleID,LMA,Label\nA,12.5,caf\xc3\xa9\nB,8.5,unique\nA,13.75,other\n"
                .to_vec(),
        };
        let (right, _) = read_original_csv(&input, &params, Some("latin-1")).unwrap();
        let mut join = json!({"filename": "traits.csv", "on": "SampleID", "allow_unmatched": true});
        assert!(join_lookup(&left, right.clone(), "spectra.csv", &join).is_err());
        join["duplicate_policy"] = json!("first_with_records");
        let (joined, audit) = join_lookup(&left, right, "spectra.csv", &join).unwrap();
        assert_eq!(joined.str_column("SampleID"), ["B", "A", "A", "C"]);
        let targets = joined.numeric_column_f64("LMA");
        assert_eq!(targets[..3], [8.5, 12.5, 12.5]);
        assert!(targets[3].is_nan());
        assert_eq!(joined.str_column("Label")[1], "cafÃ©");
        let name = "raw_traits_duplicate_records";
        let records = joined.str_column(name);
        let duplicate: Value = serde_json::from_str(&records[1]).unwrap();
        assert_eq!(
            duplicate,
            json!([
                {"SampleID": "A", "LMA": 12.5, "Label": "cafÃ©"},
                {"SampleID": "A", "LMA": 13.75, "Label": "other"},
            ])
        );
        assert_eq!(records[1], records[2]);
        assert!(super::super::cell_is_missing(
            &joined.column(name).unwrap().values[0]
        ));
        assert!(super::super::cell_is_missing(
            &joined.column(name).unwrap().values[3]
        ));
        assert_eq!(audit["duplicate_keys"], 1);
        assert_eq!(audit["duplicate_lookup_rows"], 2);
        assert_eq!(audit["discarded_lookup_rows"], 1);
        assert_eq!(audit["matched_observations"], 3);
        assert_eq!(audit["unmatched_observations"], 1);
    }

    #[test]
    fn all_declared_duplicate_recipes_resolve_and_unknown_policies_refuse() {
        let metadata = metadata();
        let mut checked = 0;
        for (id, recipe) in metadata["table_recipes"].as_object().unwrap() {
            if super::super::joins(recipe)
                .iter()
                .any(|join| join.get("duplicate_policy").is_some())
            {
                checked += 1;
                assert!(resolve_browser_plan(id, "X").is_ok(), "{id}");
            }
        }
        assert_eq!(checked, 5);
        let id = "ecosis_nasa_fft_project_leaf_reflectance_morphology_and_bioche_reflectance_nirs";
        let mut recipe = metadata["table_recipes"][id].clone();
        recipe["joins"][1]["duplicate_policy"] = json!("last");
        assert!(reason(&metadata["datasets"][id], Some(&recipe))
            .unwrap()
            .contains("duplicate policy"));
        recipe["joins"][1]["duplicate_policy"] = json!("first_with_records");
        recipe["joins"][1]["encoding"] = json!("utf-16");
        assert!(reason(&metadata["datasets"][id], Some(&recipe))
            .unwrap()
            .contains("encoding"));
    }
}

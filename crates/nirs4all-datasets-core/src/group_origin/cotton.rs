// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Cotton immersion Raman spectra with shared controls declared by scan key.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::{
    axis, invalid, matrix_header, measured_cell, number, observation, output, reader,
    write_spectrum, writer,
};
use crate::browser::BrowserFile;
use crate::Result;

const BLOCKS: [(&str, &str, &str); 4] = [
    ("X1", "blue", "lake"),
    ("X2", "blue", "ocean"),
    ("X3", "mag", "lake"),
    ("X4", "mag", "ocean"),
];

fn body(bytes: &[u8]) -> Result<&[u8]> {
    // These pinned exports place their tabular header after eight
    // physical lines of acquisition metadata.
    let header = bytes
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == b'\n')
        .nth(7)
        .map(|(index, _)| index + 1)
        .ok_or_else(|| invalid("Missing cotton export preamble"))?;
    Ok(&bytes[header..])
}

pub(super) fn assemble(files: &[&BrowserFile], sources: &[Value]) -> Result<Vec<BrowserFile>> {
    let mut outputs = Vec::new();
    let mut controls = HashMap::new();
    let mut observations = HashSet::new();
    let mut m = writer();
    let mut y = writer();
    m.write_record(["observation_id", "sample_id"])
        .map_err(invalid)?;
    y.write_record(["observation_id", "dye", "medium", "week"])
        .map_err(invalid)?;

    for ((source, file), (source_id, expected_dye, expected_medium)) in
        sources.iter().zip(files).zip(BLOCKS)
    {
        let expected_name = format!("{expected_dye}_{expected_medium}");
        if source["source_id"] != source_id
            || source["name"] != expected_name
            || source["axis_unit"] != "cm-1"
        {
            return Err(invalid(
                "Cotton source does not match the declared measurement block",
            ));
        }
        let mut table = reader(body(&file.bytes)?);
        let header = table.headers().map_err(invalid)?.clone();
        if header.len() < 7 {
            return Err(invalid("Incomplete cotton spectral header"));
        }
        let width = header.len() - 5;
        let points = header
            .iter()
            .skip(4)
            .take(width)
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        let labels = axis(points.into_iter(), source)?;
        let mut x = writer();
        matrix_header(&mut x, &labels)?;
        let mut count = 0;
        let mut rows = HashSet::new();
        for row in table.records() {
            let row = row.map_err(invalid)?;
            if row[2] != row[3] {
                return Err(invalid("Disagreeing cotton class labels"));
            }
            if !rows.insert(row.iter().map(str::to_owned).collect::<Vec<_>>()) {
                continue;
            }
            let scan = observation(&row[1])?;
            let class: Vec<_> = row[2].split('_').collect();
            let [dye, medium, week] = class.as_slice() else {
                return Err(invalid("Invalid cotton class label"));
            };
            if *dye != expected_dye || *medium != expected_medium {
                return Err(invalid(
                    "Cotton class does not match the published source block",
                ));
            }
            let mut dye = if *dye == "mag" { "magenta" } else { "blue" };
            let mut medium = *medium;
            let week = week.parse::<i64>().map_err(invalid)?.to_string();
            let mut key = format!("scan_{scan}");
            let values = row
                .iter()
                .skip(4)
                .take(width)
                .map(measured_cell)
                .collect::<Result<Vec<_>>>()?;
            if !values.iter().any(|value| !value.is_empty()) {
                return Err(invalid("Cotton scan has no measured spectrum"));
            }
            if week == "0" {
                // Both media report the same unexposed control. Require
                // the same scan key and exact values on the same axis.
                let spectrum = values
                    .iter()
                    .map(|value| number(value))
                    .collect::<Result<Vec<_>>>()?;
                if medium == "ocean" {
                    if !controls
                        .remove(&key)
                        .is_some_and(|(axis, values)| axis == labels && values == spectrum)
                    {
                        return Err(invalid("Mismatched shared cotton control"));
                    }
                    continue;
                }
                if controls
                    .insert(key.clone(), (labels.clone(), spectrum))
                    .is_some()
                {
                    return Err(invalid("Duplicate shared cotton control"));
                }
                medium = "control";
                if matches!(scan, "36831" | "36832") {
                    // The declared ambiguous controls keep their acquisition
                    // identity, with the dye label masked.
                    key = format!("{dye}_{key}");
                    dye = "unresolved";
                }
            }
            if !observations.insert(key.clone()) {
                return Err(invalid("Ambiguous observation across cotton blocks"));
            }
            let sample = format!("{dye}_{medium}");
            m.write_record([&key, &sample]).map_err(invalid)?;
            y.write_record([
                key.as_str(),
                if dye == "unresolved" { "" } else { dye },
                medium,
                &week,
            ])
            .map_err(invalid)?;
            write_spectrum(&mut x, &key, values.into_iter().map(Ok::<_, crate::Error>))?;
            count += 1;
        }
        if source["n_observations"].as_u64() != Some(count) {
            return Err(invalid(
                "Cotton block observation count differs from the declaration",
            ));
        }
        outputs.push(output(x, format!("{source_id}.csv"))?);
    }
    if !controls.is_empty() {
        return Err(invalid(
            "An unexposed cotton control is missing from its companion block",
        ));
    }
    outputs.push(output(m, "M.csv")?);
    outputs.push(output(y, "Y.csv")?);
    Ok(outputs)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn original(name: &str, records: &str) -> BrowserFile {
        BrowserFile {
            name: name.to_string(),
            bytes: format!(
                "{}row,key,label,label,350,351,tail\n{records}",
                "Export preamble\n".repeat(8)
            )
            .into_bytes(),
        }
    }

    #[test]
    fn shared_controls_keep_one_observation_and_mask_declared_ambiguous_dye() {
        let lake = original("blue-lake", "1,36831,blue_lake_0,blue_lake_0,0.2,0.3,\n");
        let mut ocean = original(
            "blue-ocean",
            "1,36831,blue_ocean_0,blue_ocean_0,0.20,0.30,\n2,001,blue_ocean_1,blue_ocean_1,0.5,0.6,\n",
        );
        let sources = [
            json!({"source_id":"X1","name":"blue_lake","axis_unit":"cm-1","n_variables":2,"n_observations":1}),
            json!({"source_id":"X2","name":"blue_ocean","axis_unit":"cm-1","n_variables":2,"n_observations":1}),
        ];
        let tables = assemble(&[&lake, &ocean], &sources).unwrap();
        assert_eq!(
            tables[0].bytes,
            b"observation_id;350;351\nblue_scan_36831;0.2;0.3\n"
        );
        assert_eq!(
            tables[1].bytes,
            b"observation_id;350;351\nscan_001;0.5;0.6\n"
        );
        assert_eq!(
            tables[2].bytes,
            b"observation_id;sample_id\nblue_scan_36831;unresolved_control\nscan_001;blue_ocean\n"
        );
        assert_eq!(
            tables[3].bytes,
            b"observation_id;dye;medium;week\nblue_scan_36831;;control;0\nscan_001;blue;ocean;1\n"
        );
        ocean = original(
            "blue-ocean",
            "1,36831,blue_ocean_0,blue_ocean_0,0.21,0.30,\n",
        );
        assert!(assemble(&[&lake, &ocean], &sources)
            .unwrap_err()
            .to_string()
            .contains("Mismatched shared"));
    }
}

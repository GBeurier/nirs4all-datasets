// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Pinned Zenodo Raman tables stored with one sample per column.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::{
    axis, invalid, matrix_header, measured_cell, number, observation, output, reader,
    write_spectrum, writer,
};
use crate::browser::BrowserFile;
use crate::Result;

pub(super) fn assemble(
    reference: &BrowserFile,
    spectra: &BrowserFile,
    source: &Value,
    silicate: bool,
) -> Result<Vec<BrowserFile>> {
    let name = if silicate { "grains" } else { "raman" };
    if source["name"] != name || source["source_id"] != "X" || source["axis_unit"] != "cm-1" {
        return Err(invalid("Expected the declared Raman measurement source"));
    }

    let mut reference = reader(&reference.bytes);
    let header = reference.headers().map_err(invalid)?.clone();
    let expected_width = if silicate { 3 } else { 4 };
    if header.len() != expected_width {
        return Err(invalid("Unexpected Raman reference columns"));
    }
    // Silicate pkey is named in the published file; the remaining two
    // columns are the measured mineral and size-fraction labels.
    let key_index = header
        .iter()
        .position(|name| name == "pkey")
        .ok_or_else(|| invalid("Missing Raman reference pkey"))?;
    let fields = (0..header.len())
        .filter(|&column| column != key_index)
        .collect::<Vec<_>>();
    if !silicate
        && (header.get(fields[1]) != Some("%ilmenite")
            || header.get(fields[2]) != Some("%geikielite"))
    {
        return Err(invalid(
            "Missing published ilmenite/geikielite composition columns",
        ));
    }
    let mut references = HashMap::new();
    for row in reference.records() {
        let row = row.map_err(invalid)?;
        let key = observation(&row[key_index])?;
        let values = fields
            .iter()
            .map(|&field| observation(&row[field]).map(str::to_string))
            .collect::<Result<Vec<_>>>()?;
        if !silicate && number(&values[1])? + number(&values[2])? != 100.0 {
            return Err(invalid(
                "Ilmenite and geikielite composition must sum to 100 percent",
            ));
        }
        if references.insert(key.to_string(), values).is_some() {
            return Err(invalid("Duplicate Raman reference pkey"));
        }
    }

    let mut spectra = reader(&spectra.bytes);
    let header = spectra.headers().map_err(invalid)?.clone();
    let keys: Vec<_> = header.iter().skip(1).collect();
    if header.get(0) != Some("pkey")
        || source["n_observations"].as_u64() != Some(keys.len() as u64)
        || keys.len() != references.len()
        || keys.iter().copied().collect::<HashSet<_>>().len() != keys.len()
        || !keys.iter().all(|key| references.contains_key(*key))
    {
        return Err(invalid(
            "Raman reference and spectral pkeys do not match one-to-one",
        ));
    }
    let mut shifts = Vec::new();
    let mut vectors = vec![Vec::new(); keys.len()];
    for row in spectra.records() {
        let row = row.map_err(invalid)?;
        // The extra silicate intensities have no original wavenumber.
        if silicate && matches!(row[0].trim(), "" | "NA" | "NaN") {
            continue;
        }
        shifts.push(number(&row[0])?);
        for (vector, value) in vectors.iter_mut().zip(row.iter().skip(1)) {
            let value = if silicate {
                measured_cell(value)?
            } else {
                number(value)?;
                value
            };
            vector.push(value.to_string());
        }
    }
    let axis = axis(shifts.into_iter(), source)?;
    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    matrix_header(&mut x, &axis)?;
    if silicate {
        m.write_record(["observation_id", "sample_id"])
            .map_err(invalid)?;
        y.write_record(["observation_id", "mineral", "size_fraction"])
            .map_err(invalid)?;
    } else {
        m.write_record(["observation_id", "sample_id", "vial", "geikielite_pct"])
            .map_err(invalid)?;
        y.write_record(["observation_id", "ilmenite_pct"])
            .map_err(invalid)?;
    }
    for (key, values) in keys.into_iter().zip(vectors) {
        let reference = &references[key];
        if silicate {
            if values.iter().all(String::is_empty) {
                return Err(invalid("Missing entire grain spectrum"));
            }
            m.write_record([key, &reference[0]]).map_err(invalid)?;
            y.write_record([key, &reference[0], &reference[1]])
                .map_err(invalid)?;
        } else {
            // Vial composition records carry their sample key separately
            // from the original vial description.
            m.write_record([key, key, &reference[0], &reference[2]])
                .map_err(invalid)?;
            y.write_record([key, &reference[1]]).map_err(invalid)?;
        }
        write_spectrum(&mut x, key, values.iter().map(Ok::<_, crate::Error>))?;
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
    fn grains_join_by_key_and_drop_intensities_without_a_native_shift() {
        let reference = BrowserFile {
            name: "metadata_raman_grainsize.csv".into(),
            bytes: b"pkey,mineral,size\ns002,diopside,fine\ns001,quartz,coarse\n".to_vec(),
        };
        let spectra = BrowserFile {
            name: "spectra_raman_grainsize.csv".into(),
            bytes: b"pkey,s001,s002\n320,0.2,0.8\n321,0.3,\n,,0.4\n".to_vec(),
        };
        let source = json!({"name":"grains","axis_unit":"cm-1","source_id":"X","n_variables":2,"n_observations":2});
        let tables = assemble(&reference, &spectra, &source, true).unwrap();
        assert_eq!(
            tables[0].bytes,
            b"observation_id;320;321\ns001;0.2;0.3\ns002;0.8;\n"
        );
        assert_eq!(
            tables[1].bytes,
            b"observation_id;sample_id\ns001;quartz\ns002;diopside\n"
        );
        assert_eq!(
            tables[2].bytes,
            b"observation_id;mineral;size_fraction\ns001;quartz;coarse\ns002;diopside;fine\n"
        );
    }

    #[test]
    fn ilmenite_requires_matching_vials_and_complementary_composition() {
        let mut reference = BrowserFile {
            name: "231101_ilmenite_metadata.csv".into(),
            bytes: b"pkey,Vial,%ilmenite,%geikielite\n002,Vial B,30,70\n001,Vial A,45.5,54.5\n"
                .to_vec(),
        };
        let spectra = BrowserFile {
            name: "231101_ilmenite_spectra.csv".into(),
            bytes: b"pkey,001,002\n320,0.2,0.8\n321,0.3,0.9\n".to_vec(),
        };
        let source = json!({"name":"raman","axis_unit":"cm-1","source_id":"X","n_variables":2,"n_observations":2});
        let tables = assemble(&reference, &spectra, &source, false).unwrap();
        assert_eq!(tables[1].bytes, b"observation_id;sample_id;vial;geikielite_pct\n001;001;Vial A;54.5\n002;002;Vial B;70\n");
        assert_eq!(
            tables[2].bytes,
            b"observation_id;ilmenite_pct\n001;45.5\n002;30\n"
        );
        reference.bytes =
            b"pkey,Vial,%ilmenite,%geikielite\n002,Vial B,30,71\n001,Vial A,45.5,54.5\n".to_vec();
        assert!(assemble(&reference, &spectra, &source, false).is_err());
    }
}

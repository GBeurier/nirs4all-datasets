// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original reference audits with explicit treatment of conflicts.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{Cursor, Read};

use csv::StringRecord;
use serde_json::Value;
use zip::ZipArchive;

use super::{
    check_dimensions, identity, invalid, number, output, spectrum, table, write_axis, writer, Table,
};
use crate::browser::BrowserFile;
use crate::Result;

pub(super) fn sediment(file: &BrowserFile, source: &Value) -> Result<Vec<BrowserFile>> {
    let table = table(&file.bytes, b'\t')?;
    let axis: Vec<_> = (350..=2500).map(|point| point.to_string()).collect();
    check_dimensions(source, "X", table.rows.len(), axis.len())?;
    if source["axis_unit"] != "nm"
        || !table.header.iter().eq(std::iter::once("Sample_ID")
            .chain(axis.iter().map(String::as_str))
            .chain(["LOI", "Lake"]))
    {
        return Err(invalid("Unexpected sediment fields or wavelength grid"));
    }
    let columns: Vec<_> = (1..=axis.len()).collect();
    let loi = axis.len() + 1;
    let lake = loi + 1;
    let mut keys = HashMap::new();
    let mut lakes = HashSet::new();
    for row in &table.rows {
        *keys.entry(identity(&row[0])?).or_insert(0_u32) += 1;
        lakes.insert(identity(&row[lake])?);
        number(&row[loi])?;
    }
    if lakes.len() != 6 || keys.values().filter(|&&count| count > 1).sum::<u32>() != 2 {
        return Err(invalid("Unexpected lake inventory or reference conflicts"));
    }
    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    write_axis(&mut x, &axis)?;
    m.write_record(["observation_id", "sample_id", "Lake", "key_conflict"])
        .map_err(invalid)?;
    y.write_record(["observation_id", "LOI"]).map_err(invalid)?;
    for (index, row) in table.rows.iter().enumerate() {
        let obs = format!("X1:row:{}", index + 1);
        let sample = &row[0];
        let conflict = keys[sample] > 1;
        spectrum(&mut x, &obs, row, &columns)?;
        m.write_record([
            obs.as_str(),
            sample,
            &row[lake],
            if conflict { "1" } else { "0" },
        ])
        .map_err(invalid)?;
        y.write_record([obs.as_str(), if conflict { "" } else { &row[loi] }])
            .map_err(invalid)?;
    }
    Ok(vec![
        output(x, "X.csv")?,
        output(m, "M.csv")?,
        output(y, "Y.csv")?,
    ])
}

const TRACEABILITY: [&str; 6] = [
    "ID_muestra",
    "ID_laboratorio",
    "lote",
    "fecha_muestra",
    "fecha_envio",
    "fecha_analisis",
];

fn audit(rows: &Table, references: &Table) -> Result<()> {
    let original = rows.columns(&TRACEABILITY)?;
    let checked = references.columns(&TRACEABILITY)?;
    let target = rows.columns(&["N_Dumas"])?[0];
    let audit_target = references.columns(&["N_Dumas_pct_DM"])?[0];
    let mut lookup = HashMap::new();
    for row in &references.rows {
        if lookup.insert(identity(&row[checked[0]])?, row).is_some() {
            return Err(invalid("Repeated citrus sample in Dumas audit"));
        }
    }
    for row in &rows.rows {
        let reference = lookup
            .remove(identity(&row[original[0]])?)
            .ok_or_else(|| invalid("Citrus measurements and audit have different sample keys"))?;
        for (index, (&left, &right)) in original.iter().zip(&checked).enumerate() {
            if row[left] != reference[right] {
                return Err(invalid(format!(
                    "Citrus audit disagrees on {}",
                    TRACEABILITY[index]
                )));
            }
        }
        if row[target] != reference[audit_target] {
            return Err(invalid("Citrus audit disagrees on N_Dumas"));
        }
    }
    if !lookup.is_empty() {
        return Err(invalid("Citrus audit contains unmatched sample keys"));
    }
    Ok(())
}

pub(super) fn huelva(
    file: &BrowserFile,
    source: &Value,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let mut archive = ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
    let mut read = |name| -> Result<_> {
        let member = format!("ATTENTIA_citrus_N_reproducibility/{name}");
        if archive
            .file_names()
            .filter(|entry| entry.as_ref().is_ok_and(|name| name == &member))
            .count()
            != 1
        {
            return Err(invalid(
                "Missing or repeated declared citrus archive member",
            ));
        }
        let mut bytes = Vec::new();
        archive
            .by_name(&member)
            .map_err(invalid)?
            .read_to_end(&mut bytes)?;
        table(&bytes, b';')
    };
    let rows = read("citrus_leaf_nitrogen_VNIR_fresh.csv")?;
    let references = read("Dumas_traceability_audit.csv")?;
    audit(&rows, &references)?;
    project_citrus(rows, source, descriptor)
}

fn project_citrus(rows: Table, source: &Value, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let width = source["n_variables"].as_u64().unwrap_or_default() as usize;
    let start = rows
        .header
        .len()
        .checked_sub(width)
        .ok_or_else(|| invalid("Citrus spectral columns are missing"))?;
    check_dimensions(source, "X", rows.rows.len(), width)?;
    if source["axis_unit"] != "nm" {
        return Err(invalid("Expected the citrus wavelength axis"));
    }
    let axis: Vec<_> = rows.header.iter().skip(start).map(str::to_string).collect();
    let points = axis
        .iter()
        .map(|point| number(point))
        .collect::<Result<Vec<_>>>()?;
    if !points.windows(2).all(|pair| pair[0] < pair[1]) {
        return Err(invalid("Citrus wavelength axis must increase"));
    }
    let frame_columns = rows.columns(&[
        "ID_captura_fresca",
        "ID_muestra",
        "N_Dumas",
        "observaciones",
        "finca",
        "muestreador",
    ])?;
    if frame_columns.iter().any(|&column| column >= start) {
        return Err(invalid("Citrus sample fields overlap the spectral columns"));
    }
    let (capture, sample, target) = (frame_columns[0], frame_columns[1], frame_columns[2]);
    let metadata_columns: Vec<_> = (0..start)
        .filter(|column| !frame_columns[..4].contains(column))
        .collect();
    let numeric: HashSet<_> = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing citrus variables"))?
        .iter()
        .filter(|variable| variable["type"] == "numeric")
        .filter_map(|variable| variable["name"].as_str())
        .collect();
    let numeric_columns: HashSet<_> = rows
        .header
        .iter()
        .enumerate()
        .filter_map(|(column, name)| numeric.contains(name).then_some(column))
        .collect();
    let pseudonyms = [
        ("orchard", frame_columns[4]),
        ("operator", frame_columns[5]),
    ]
    .map(|(prefix, column)| {
        let values = rows
            .rows
            .iter()
            .map(|row| &row[column])
            .filter(|name| !name.is_empty())
            .collect::<BTreeSet<_>>();
        let names = values
            .into_iter()
            .enumerate()
            .map(|(index, name)| (name, format!("{prefix}_{}", index + 1)))
            .collect::<HashMap<_, _>>();
        (column, names)
    });
    let decimal = |text: &str| text.replace(',', ".");
    let mut ids = HashSet::new();
    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    write_axis(&mut x, &axis)?;
    m.write_record(
        ["observation_id", "sample_id"]
            .into_iter()
            .chain(metadata_columns.iter().map(|&column| &rows.header[column])),
    )
    .map_err(invalid)?;
    y.write_record(["observation_id", "N_Dumas"])
        .map_err(invalid)?;
    for row in &rows.rows {
        let obs = identity(&row[capture])?;
        if !ids.insert(obs) {
            return Err(invalid("Repeated fresh citrus capture"));
        }
        let mut spectral = StringRecord::new();
        spectral.push_field(obs);
        for value in row.iter().skip(start) {
            let value = decimal(value);
            number(&value)?;
            spectral.push_field(&value);
        }
        x.write_record(&spectral).map_err(invalid)?;
        let nitrogen = decimal(&row[target]);
        number(&nitrogen)?;
        y.write_record([obs, &nitrogen]).map_err(invalid)?;
        let mut fields = StringRecord::new();
        fields.push_field(obs);
        fields.push_field(identity(&row[sample])?);
        for &column in &metadata_columns {
            let value = &row[column];
            if let Some((_, names)) = pseudonyms.iter().find(|(index, _)| *index == column) {
                fields.push_field(names.get(value).map_or("", String::as_str));
            } else if numeric_columns.contains(&column) && !value.is_empty() {
                let value = decimal(value);
                number(&value)?;
                fields.push_field(&value);
            } else {
                fields.push_field(value);
            }
        }
        m.write_record(&fields).map_err(invalid)?;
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
    fn citrus_audit_reorders_by_source_key_and_drops_free_text() {
        let rows = table(b"ID_muestra;ID_laboratorio;lote;fecha_muestra;fecha_envio;fecha_analisis;N_Dumas;ID_captura_fresca;observaciones;finca;muestreador;400;401\na;lab_a;1;a;b;c;1,2;capture_2;sensitive;West;Alice;0,2;0,3\nb;lab_b;1;a;b;c;2,3;capture_1;free text;East;Bob;0,4;0,5\n", b';').unwrap();
        let mut references = table(b"ID_muestra;ID_laboratorio;lote;fecha_muestra;fecha_envio;fecha_analisis;N_Dumas_pct_DM\nb;lab_b;1;a;b;c;2,3\na;lab_a;1;a;b;c;1,2\n", b';').unwrap();
        audit(&rows, &references).unwrap();
        references.rows[0] = ["b", "lab_b", "1", "a", "b", "c", "1,2"]
            .into_iter()
            .collect();
        assert!(audit(&rows, &references).is_err());
        let source =
            json!({"source_id":"X", "axis_unit":"nm", "n_variables":2, "n_observations":2});
        let descriptor = json!({"variables":[{"name":"N_Dumas","type":"numeric"}]});
        let files = project_citrus(rows, &source, &descriptor).unwrap();
        assert_eq!(
            files[2].bytes,
            b"observation_id;N_Dumas\ncapture_2;1.2\ncapture_1;2.3\n"
        );
        let m = table(&files[1].bytes, b';').unwrap();
        let columns = m.columns(&["finca", "muestreador"]).unwrap();
        assert_eq!(
            (&m.rows[0][columns[0]], &m.rows[0][columns[1]]),
            ("orchard_2", "operator_1")
        );
        assert!(m.columns(&["observaciones"]).is_err());
    }

    #[test]
    fn sediment_retains_conflicting_spectra_and_masks_both_targets() {
        let axis = (350..=2500)
            .map(|point| point.to_string())
            .collect::<Vec<_>>()
            .join("\t");
        let values = vec!["0.5"; 2151].join("\t");
        let mut original = format!("Sample_ID\t{axis}\tLOI\tLake\n");
        for (id, lake) in [
            ("A", "A"),
            ("B", "B"),
            ("C", "C"),
            ("D", "D"),
            ("E", "E"),
            ("A", "F"),
        ] {
            original.push_str(&format!("{id}\t{values}\t1.2\t{lake}\n"));
        }
        let input = BrowserFile {
            name: "17646".into(),
            bytes: original.into_bytes(),
        };
        let source =
            json!({"source_id":"X", "axis_unit":"nm", "n_variables":2151, "n_observations":6});
        let tables = sediment(&input, &source).unwrap();
        assert_eq!(tables[2].bytes, b"observation_id;LOI\nX1:row:1;\nX1:row:2;1.2\nX1:row:3;1.2\nX1:row:4;1.2\nX1:row:5;1.2\nX1:row:6;\n");
        let x = table(&tables[0].bytes, b';').unwrap();
        assert_eq!(x.rows.len(), 6);
        assert_eq!(&x.rows[5][2151], "0.5");
    }
}

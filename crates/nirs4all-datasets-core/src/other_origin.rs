// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source table projections for named public data deposits.

use std::collections::{HashMap, HashSet};

use csv::{ReaderBuilder, StringRecord, Writer, WriterBuilder};
use serde_json::Value;

use crate::browser::{metadata, BrowserFile};
use crate::{Error, Result};

mod audited;
mod plastics;
mod potato;

pub use {plastics::project_ftir_plastics, potato::project_potato_manitoba_v3};

const MILK: &str = "zenodo_milk_composition_transmittance_nir";
const SOIL: &str = "zenodo_western_highveld_soil_nir_mir";
const TWIN: &str = "zenodo_twinspectra_rdf_nir";
const SEDIMENT: &str = "lake_sediment_loi";
const HUELVA: &str = "huelva_citrus_leaf_nitrogen";
pub(crate) const PLASTICS: &str = "zenodo_ftir_plastics";
const POTATO_V3: &str = "potato_manitoba_v3";

fn names(id: &str) -> Option<&'static [&'static str]> {
    Some(match id {
        MILK => &["data_table.csv"],
        SOIL => &["NWU_NIR_MIR_Dataset.csv"],
        TWIN => &["measurements_2151.csv", "measurements_125.csv"],
        SEDIMENT => &["17646"],
        HUELVA => &["reproducibility_package.zip"],
        PLASTICS => &[plastics::ARCHIVE],
        POTATO_V3 => &[potato::ARCHIVE],
        _ => return None,
    })
}

pub(crate) fn supports(id: &str) -> bool {
    names(id).is_some()
}

/// The acquisition layer verifies the declared resource sizes and hashes.
pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let names = names(id).ok_or_else(|| invalid("Unsupported origin recipe"))?;
    let declared = metadata()["original_manifests"][id]["files"]
        .as_array()
        .ok_or_else(|| invalid("Missing original manifest"))?;
    let by_name: HashMap<_, _> = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect();
    if files.len() != names.len()
        || by_name.len() != names.len()
        || declared.len() != names.len()
        || !declared.iter().all(|file| {
            file["name"]
                .as_str()
                .is_some_and(|name| names.contains(&name))
        })
    {
        return Err(invalid("Unexpected original resource inventory"));
    }
    let inputs = names
        .iter()
        .map(|name| {
            by_name
                .get(name)
                .copied()
                .ok_or_else(|| invalid(format!("Missing {name}")))
        })
        .collect::<Result<Vec<_>>>()?;
    let sources = descriptor["sources"]
        .as_array()
        .ok_or_else(|| invalid("Missing source declarations"))?;
    match (id, inputs.as_slice(), sources.as_slice()) {
        (MILK, [file], [_]) => zenodo(id, file, sources, true),
        (SOIL, [file], [_, _]) => zenodo(id, file, sources, false),
        (TWIN, [left, right], [a, b]) => twins(id, [(left, a), (right, b)]),
        (SEDIMENT, [file], [source]) => audited::sediment(file, source),
        (HUELVA, [file], [source]) => audited::huelva(file, source, descriptor),
        (PLASTICS, [file], [_, _]) => plastics::project(file, sources),
        (POTATO_V3, [file], [_, _, _, _, _, _, _, _, _]) => potato::project(file, sources),
        _ => Err(invalid("Unexpected number of declared sources")),
    }
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Original tables: {message}"))
}

fn number(value: &str) -> Result<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid("Expected a finite original number"))
}

fn cell(value: &str) -> Result<&str> {
    let value = value.trim();
    if matches!(value, "" | "NA" | "N/A" | "NaN" | "nan" | "NULL") {
        Ok("")
    } else {
        number(value)?;
        Ok(value)
    }
}

fn identity(value: &str) -> Result<&str> {
    if value.trim().is_empty() || matches!(value, "NA" | "NaN") {
        return Err(invalid("Missing original sample identity"));
    }
    Ok(value)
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

struct Table {
    header: StringRecord,
    rows: Vec<StringRecord>,
}

impl Table {
    fn columns(&self, names: &[&str]) -> Result<Vec<usize>> {
        names
            .iter()
            .map(|name| {
                self.header
                    .iter()
                    .position(|label| label == *name)
                    .ok_or_else(|| invalid(format!("Missing original column {name:?}")))
            })
            .collect()
    }
}

fn table(bytes: &[u8], delimiter: u8) -> Result<Table> {
    let mut reader = ReaderBuilder::new().delimiter(delimiter).from_reader(bytes);
    let header = reader.headers().map_err(invalid)?.clone();
    if header.is_empty() || header.iter().collect::<HashSet<_>>().len() != header.len() {
        return Err(invalid("Missing or repeated original headers"));
    }
    let rows = reader
        .records()
        .collect::<std::result::Result<_, _>>()
        .map_err(invalid)?;
    Ok(Table { header, rows })
}

fn check_dimensions(source: &Value, id: &str, rows: usize, columns: usize) -> Result<()> {
    if source["source_id"] != id
        || source["n_variables"].as_u64() != Some(columns as u64)
        || source["n_observations"].as_u64() != Some(rows as u64)
    {
        return Err(invalid(format!(
            "Source {id} differs from its declared dimensions"
        )));
    }
    Ok(())
}

fn write_axis(x: &mut Writer<Vec<u8>>, labels: &[String]) -> Result<()> {
    let values = labels
        .iter()
        .map(|label| number(label))
        .collect::<Result<Vec<_>>>()?;
    if values.len() < 2
        || !(values.windows(2).all(|p| p[0] < p[1]) || values.windows(2).all(|p| p[0] > p[1]))
    {
        return Err(invalid("Original axis is not strictly monotone"));
    }
    x.write_record(std::iter::once("observation_id").chain(labels.iter().map(String::as_str)))
        .map_err(invalid)
}

fn spectrum(
    x: &mut Writer<Vec<u8>>,
    obs: &str,
    row: &StringRecord,
    columns: &[usize],
) -> Result<()> {
    let mut projected = StringRecord::new();
    projected.push_field(obs);
    for &column in columns {
        projected.push_field(cell(&row[column])?);
    }
    x.write_record(&projected).map_err(invalid)
}

fn zenodo(
    id: &str,
    input: &BrowserFile,
    sources: &[Value],
    milk: bool,
) -> Result<Vec<BrowserFile>> {
    let table = table(&input.bytes, if milk { b',' } else { b';' })?;
    let targets: &[&str] = if milk {
        &["Fat", "Prot", "Lact", "SCC", "Urea", "Milk_yield"]
    } else {
        &["pH(KCl)", "P(Bray 1)", "K", "Ca", "Mg", "Na"]
    };
    let target_columns = table.columns(targets)?;
    let names = ["Dark", "Sample", "White"];
    let channels = |channel: &str| {
        let headers: Vec<_> = (1..=256).map(|i| format!("Trans_{channel}_{i}")).collect();
        table.columns(&headers.iter().map(String::as_str).collect::<Vec<_>>())
    };
    let (columns, axes, auxiliary, metadata_columns) = if milk {
        let prefix: Vec<_> = (0..14).collect();
        if table.header.len() < 14 || !target_columns.iter().all(|column| prefix.contains(column)) {
            return Err(invalid("Unexpected milk reference columns"));
        }
        let axis: Vec<String> = (0..256)
            .map(|i| {
                let value = f64::from(i) * (730.0 / 255.0) + 960.0;
                let decimals = if value < 1000.0 { 7 } else { 6 };
                format!("{value:.decimals$}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            })
            .collect();
        (
            vec![channels("Tot")?],
            vec![axis],
            names
                .iter()
                .map(|channel| channels(channel))
                .collect::<Result<Vec<_>>>()?,
            prefix,
        )
    } else {
        let bands: Vec<_> = table
            .header
            .iter()
            .enumerate()
            .filter(|(_, header)| header.starts_with("spec."))
            .collect();
        if bands.len() != 1906 {
            return Err(invalid("Unexpected Western Highveld NIR/MIR axes"));
        }
        let groups = [&bands[..251], &bands[251..]];
        let columns: Vec<Vec<usize>> = groups
            .iter()
            .map(|block| block.iter().map(|(column, _)| *column).collect())
            .collect();
        let axes: Vec<Vec<String>> = groups
            .iter()
            .map(|block| {
                block
                    .iter()
                    .map(|(_, label)| label[5..].to_string())
                    .collect()
            })
            .collect();
        let metadata_columns = table
            .header
            .iter()
            .enumerate()
            .filter_map(|(column, name)| (!name.starts_with("spec.")).then_some(column))
            .collect();
        (columns, axes, vec![], metadata_columns)
    };
    let source_ids: &[&str] = if milk { &["X"] } else { &["X1", "X2"] };
    let mut spectra = Vec::new();
    for (((declaration, source_id), columns), axis) in
        sources.iter().zip(source_ids).zip(&columns).zip(&axes)
    {
        check_dimensions(declaration, source_id, table.rows.len(), columns.len())?;
        if declaration["axis_unit"] != if milk { "nm" } else { "cm-1" } {
            return Err(invalid("Unexpected original axis unit"));
        }
        let mut x = writer();
        write_axis(&mut x, axis)?;
        spectra.push(x);
    }
    let sample_column = if milk {
        None
    } else {
        Some(table.columns(&["Sample Name"])?[0])
    };
    let metadata_columns: Vec<_> = metadata_columns
        .into_iter()
        .filter(|i| !target_columns.contains(i))
        .collect();
    let mut m = writer();
    let mut y = writer();
    let auxiliary_names = ["Trans_Dark", "Trans_Sample", "Trans_White"];
    let metadata_names = metadata_columns
        .iter()
        .map(|&index| {
            let name = &table.header[index];
            name.strip_prefix("source_")
                .map_or_else(|| name.to_string(), |suffix| format!("origin_{suffix}"))
        })
        .collect::<Vec<_>>();
    let origin = metadata()["original_manifests"][id]["locator"]
        .as_str()
        .ok_or_else(|| invalid("Missing origin URL"))?;
    m.write_record(
        ["dataset_id", "observation_id", "sample_id"]
            .into_iter()
            .chain(metadata_names.iter().map(String::as_str))
            .chain(auxiliary_names.into_iter().take(auxiliary.len()))
            .chain(["origin_url"]),
    )
    .map_err(invalid)?;
    y.write_record(std::iter::once("observation_id").chain(targets.iter().copied()))
        .map_err(invalid)?;
    for (index, row) in table.rows.iter().enumerate() {
        let obs = format!("{id}_{:05}", index + 1);
        let sample = match sample_column {
            Some(index) => identity(&row[index])?,
            None => &obs,
        };
        for (x, columns) in spectra.iter_mut().zip(&columns) {
            spectrum(x, &obs, row, columns)?;
        }
        let target_values = target_columns
            .iter()
            .map(|&index| cell(&row[index]))
            .collect::<Result<Vec<_>>>()?;
        y.write_record(std::iter::once(obs.as_str()).chain(target_values))
            .map_err(invalid)?;
        let detector = auxiliary
            .iter()
            .map(|channel| -> Result<_> {
                let values = channel
                    .iter()
                    .map(|&column| {
                        let value = cell(&row[column])?;
                        if value.is_empty() {
                            Ok(None)
                        } else {
                            number(value).map(Some)
                        }
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(serde_json::to_string(&values)?)
            })
            .collect::<Result<Vec<_>>>()?;
        m.write_record(
            [id, &obs, sample]
                .into_iter()
                .chain(metadata_columns.iter().map(|&column| &row[column]))
                .chain(detector.iter().map(String::as_str))
                .chain([origin]),
        )
        .map_err(invalid)?;
    }
    let mut files = spectra
        .into_iter()
        .zip(source_ids)
        .map(|(x, name)| output(x, format!("{name}.csv")))
        .collect::<Result<Vec<_>>>()?;
    files.extend([output(m, "M.csv")?, output(y, "Y.csv")?]);
    Ok(files)
}

fn twins(id: &str, blocks: [(&BrowserFile, &Value); 2]) -> Result<Vec<BrowserFile>> {
    let mut files = Vec::new();
    let mut m = writer();
    let mut y = writer();
    let mut offset = 0;
    m.write_record([
        "dataset_id",
        "observation_id",
        "sample_id",
        "id",
        "sample",
        "fold",
        "origin_file",
        "origin_url",
    ])
    .map_err(invalid)?;
    y.write_record(["observation_id", "group"])
        .map_err(invalid)?;
    for ((file, source), source_id) in blocks.into_iter().zip(["X_fieldspec", "X_micronir"]) {
        let table = table(&file.bytes, b',')?;
        let fields = table.columns(&["id", "sample", "group", "fold"])?;
        if fields.iter().any(|&field| field >= 4) || source["axis_unit"] != "nm" {
            return Err(invalid("Unexpected TwinSpectra origin labels or axis unit"));
        }
        let axis: Vec<_> = table.header.iter().skip(4).map(str::to_string).collect();
        let columns: Vec<_> = (4..table.header.len()).collect();
        check_dimensions(source, source_id, table.rows.len(), axis.len())?;
        let mut x = writer();
        write_axis(&mut x, &axis)?;
        for row in &table.rows {
            offset += 1;
            let obs = format!("{id}_{offset:05}");
            let sample = identity(&row[fields[1]])?;
            spectrum(&mut x, &obs, row, &columns)?;
            y.write_record([&obs, &row[fields[2]]]).map_err(invalid)?;
            m.write_record([
                id,
                &obs,
                sample,
                &row[fields[0]],
                sample,
                &row[fields[3]],
                &file.name,
                "https://zenodo.org/records/18471662",
            ])
            .map_err(invalid)?;
        }
        files.push(output(x, format!("{source_id}.csv"))?);
    }
    files.extend([output(m, "M.csv")?, output(y, "Y.csv")?]);
    Ok(files)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn milk_projects_total_transmittance_and_keeps_auxiliary_channels() {
        let mut header = [
            "Cow_ID",
            "Fat",
            "Prot",
            "Lact",
            "SCC",
            "Urea",
            "Milk_yield",
            "Milk_Interv",
            "SET",
            "Time_Dark",
            "Time_Milk",
            "Time_PrevMilk",
            "Time_Sample",
            "Time_White",
        ]
        .map(str::to_string)
        .to_vec();
        let mut values = vec!["1".to_string(); header.len()];
        for (index, channel) in ["Tot", "Dark", "Sample", "White"].into_iter().enumerate() {
            for band in 1..=256 {
                header.push(format!("Trans_{channel}_{band}"));
                values.push((index * 1000 + band).to_string());
            }
        }
        let bytes = format!("{}\n{}\n", header.join(","), values.join(",")).into_bytes();
        let input = BrowserFile {
            name: "data_table.csv".into(),
            bytes,
        };
        let source =
            json!({"source_id":"X", "axis_unit":"nm", "n_variables":256, "n_observations":1});
        let files = zenodo(MILK, &input, &[source], true).unwrap();
        let x = table(&files[0].bytes, b';').unwrap();
        assert_eq!((&x.header[1], &x.header[256]), ("960", "1690"));
        assert_eq!((&x.rows[0][1], &x.rows[0][256]), ("1", "256"));
        let m = table(&files[1].bytes, b';').unwrap();
        let columns = m
            .columns(&["sample_id", "Cow_ID", "Trans_Dark", "Trans_White"])
            .unwrap();
        assert_eq!(&m.rows[0][columns[0]], format!("{MILK}_00001"));
        assert_eq!(&m.rows[0][columns[1]], "1");
        assert!(m.rows[0][columns[2]].starts_with("[1001.0,"));
        assert!(m.rows[0][columns[3]].starts_with("[3001.0,"));
        assert!(files[2]
            .bytes
            .starts_with(b"observation_id;Fat;Prot;Lact;SCC;Urea;Milk_yield\n"));
    }

    #[test]
    fn twins_keep_asymmetric_instrument_observations_and_their_sample_keys() {
        let a = BrowserFile {
            name: "measurements_2151.csv".into(),
            bytes: b"id,sample,group,fold,350,351\n4,001,A,0,0.2,0.3\n".to_vec(),
        };
        let b = BrowserFile {
            name: "measurements_125.csv".into(),
            bytes: b"id,sample,group,fold,908.1,914.2\n8,009,B,1,0.4,0.5\n7,001,A,0,0.5,0.6\n"
                .to_vec(),
        };
        let a_decl =
            json!({"source_id":"X_fieldspec","axis_unit":"nm","n_variables":2,"n_observations":1});
        let b_decl =
            json!({"source_id":"X_micronir","axis_unit":"nm","n_variables":2,"n_observations":2});
        let files = twins("twin", [(&a, &a_decl), (&b, &b_decl)]).unwrap();
        assert_eq!(
            files[0].bytes,
            b"observation_id;350;351\ntwin_00001;0.2;0.3\n"
        );
        assert_eq!(
            files[1].bytes,
            b"observation_id;908.1;914.2\ntwin_00002;0.4;0.5\ntwin_00003;0.5;0.6\n"
        );
        let m = table(&files[2].bytes, b';').unwrap();
        assert_eq!(
            m.rows.iter().map(|row| &row[2]).collect::<Vec<_>>(),
            ["001", "009", "001"]
        );
        assert_eq!(
            files[3].bytes,
            b"observation_id;group\ntwin_00001;A\ntwin_00002;B\ntwin_00003;A\n"
        );
    }
}

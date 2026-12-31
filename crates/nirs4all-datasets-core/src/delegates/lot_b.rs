// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source NIR research tables, worksheets, and spectra.

use super::lot_c::{archive, entry_name, file, make_block, member, number, one_member, Columns};
use super::{invalid, Block, BrowserFile, Result};
use std::collections::{HashMap, HashSet};
use std::io::Read;

mod archives;
mod joins;
mod simple;
mod workbooks;

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "s0203"
            | "s0205"
            | "s0227"
            | "s0231"
            | "s0236"
            | "s0241"
            | "s0270"
            | "s0286"
            | "s0290"
            | "s0295"
            | "s0306"
            | "s0307"
            | "s0324"
            | "s0325"
            | "s0337"
            | "s0367"
            | "s0392"
    )
}

pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut blocks = match id {
        "s0203" => simple::gas(files),
        "s0205" => joins::agroscope(files),
        "s0227" | "s0286" => joins::soil(files, id == "s0286"),
        "s0231" => workbooks::probefield(file(files, 0)?),
        "s0236" => archives::debris(file(files, 0)?),
        "s0241" => archives::drainage(file(files, 0)?),
        "s0270" => simple::clinical_csv(file(files, 0)?),
        "s0290" => simple::lignin(files),
        "s0295" => workbooks::powder(file(files, 0)?),
        "s0306" => workbooks::forms(file(files, 0)?),
        "s0307" => simple::clinical_mat(files),
        "s0324" => simple::pine(file(files, 0)?),
        "s0325" => workbooks::pistacia(files),
        "s0337" => archives::grapes(files),
        "s0367" => joins::phenotypes(files),
        "s0392" => archives::tundra(files),
        _ => return Err(invalid(format!("No native NIR delegate for {id}"))),
    }?;
    if blocks.is_empty() {
        return Err(invalid("Missing original NIR source"));
    }
    let multisource = blocks.len() > 1;
    for (index, block) in blocks.iter_mut().enumerate() {
        if multisource {
            let prefix = format!("X{}:", index + 1);
            for id in &mut block.metadata[0].1 {
                id.insert_str(0, &prefix);
            }
        }
        if !block.metadata.iter().any(|(key, _)| key == "sample_id") {
            let samples = block.metadata[0].1.clone();
            block.metadata.insert(1, ("sample_id".into(), samples));
        }
    }
    Ok(blocks)
}

fn block(
    name: impl Into<String>,
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    metadata: Columns,
    samples: Option<Vec<String>>,
    targets: &[&str],
) -> Result<Block> {
    let obs = (1..=x.len()).map(|r| format!("record_{r}")).collect();
    let mut data = make_block(axis, x, metadata, samples, Some(obs), targets)?;
    data.name = name.into();
    Ok(data)
}

fn missing(text: &str) -> bool {
    matches!(
        text,
        "" | "NA"
            | "N/A"
            | "NaN"
            | "nan"
            | "NULL"
            | "null"
            | "None"
            | "#N/A"
            | "#N/A N/A"
            | "#NA"
            | "-1.#IND"
            | "-1.#QNAN"
            | "-NaN"
            | "-nan"
            | "1.#IND"
            | "1.#QNAN"
            | "<NA>"
            | "n/a"
    )
}

fn numeric(text: &str) -> Result<f64> {
    if missing(text) {
        Ok(f64::NAN)
    } else {
        number(text)
    }
}

fn find_file<'a>(files: &'a [BrowserFile], suffix: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|file| file.name.ends_with(suffix))
        .ok_or_else(|| invalid(format!("Missing original resource ending in {suffix}")))
}

struct Table {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn column(&self, name: &str) -> Result<usize> {
        self.headers
            .iter()
            .position(|v| v == name)
            .ok_or_else(|| invalid(format!("Missing original column {name}")))
    }

    fn set_column(&mut self, field: usize, name: &str) {
        self.headers[field] = name.into();
    }

    fn drop_column(&mut self, name: &str) {
        if let Ok(index) = self.column(name) {
            self.headers.remove(index);
            for row in &mut self.rows {
                row.remove(index);
            }
        }
    }

    fn lookup(&self, keys: &[usize]) -> Result<HashMap<Vec<&str>, &[String]>> {
        let mut lookup = HashMap::new();
        for row in &self.rows {
            let key: Vec<_> = keys.iter().map(|&index| row[index].as_str()).collect();
            if key.iter().any(|cell| cell.trim().is_empty())
                || lookup.insert(key, row.as_slice()).is_some()
            {
                return Err(invalid("Missing or repeated original lookup key"));
            }
        }
        Ok(lookup)
    }

    fn columns(&self, fields: impl IntoIterator<Item = usize>) -> Columns {
        fields
            .into_iter()
            .map(|index| {
                (
                    self.headers[index].clone(),
                    self.rows.iter().map(|r| r[index].clone()).collect(),
                )
            })
            .collect()
    }
}

fn read_table(
    bytes: &[u8],
    delimiter: u8,
    skip: usize,
    latin1: bool,
    keep_missing: bool,
) -> Result<Table> {
    let mut lines = bytes.splitn(skip + 1, |&byte| byte == b'\n');
    let body = lines
        .nth(skip)
        .ok_or_else(|| invalid("Missing original file header"))?;
    read_table_stream(body, delimiter, latin1, keep_missing)
}

fn read_table_stream(
    body: impl Read,
    delimiter: u8,
    latin1: bool,
    keep_missing: bool,
) -> Result<Table> {
    let decode = |cell: &[u8]| -> Result<String> {
        if latin1 {
            Ok(cell.iter().map(|&v| char::from(v)).collect())
        } else {
            Ok(std::str::from_utf8(cell).map_err(invalid)?.into())
        }
    };
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(body);
    let mut headers: Vec<_> = reader
        .byte_headers()
        .map_err(invalid)?
        .iter()
        .map(decode)
        .collect::<Result<_>>()?;
    let mut used = HashSet::new();
    for (index, name) in headers.iter_mut().enumerate() {
        if name.is_empty() {
            *name = format!("Unnamed: {index}");
        }
        if !used.insert(name.clone()) {
            let mut suffix = 1;
            loop {
                let candidate = format!("{name}.{suffix}");
                if used.insert(candidate.clone()) {
                    *name = candidate;
                    break;
                }
                suffix += 1;
            }
        }
    }
    let width = headers.len();
    let mut rows = Vec::new();
    for record in reader.byte_records() {
        let record = record.map_err(invalid)?;
        if record.len() > width {
            return Err(invalid("Original table row exceeds its declared header"));
        }
        let mut row = record.iter().map(decode).collect::<Result<Vec<_>>>()?;
        row.resize_with(width, String::new);
        if !keep_missing {
            for cell in &mut row {
                if missing(cell) {
                    cell.clear();
                }
            }
        }
        rows.push(row);
    }
    Ok(Table { headers, rows })
}

fn join(
    source: &Table,
    reference: &Table,
    source_keys: &[usize],
    reference_keys: &[usize],
    source_rows: &[usize],
    output: &[usize],
    complete: bool,
) -> Result<Columns> {
    let lookup = reference.lookup(reference_keys)?;
    let mut columns: Columns = output
        .iter()
        .map(|&index| (reference.headers[index].clone(), Vec::new()))
        .collect();
    for &index in source_rows {
        let key: Vec<_> = source_keys
            .iter()
            .map(|&field| source.rows[index][field].as_str())
            .collect();
        let row = lookup.get(&key);
        if complete && row.is_none() {
            return Err(invalid("Original spectrum has no declared reference row"));
        }
        for ((_, column), &field) in columns.iter_mut().zip(output) {
            column.push(row.map_or_else(String::new, |row| row[field].clone()));
        }
    }
    Ok(columns)
}

fn spectra(
    table: &Table,
    first: usize,
    end: usize,
    prefix: &str,
) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let axis = table.headers[first..end]
        .iter()
        .map(|column| number(column.strip_prefix(prefix).unwrap_or(column)))
        .collect::<Result<_>>()?;
    let matrix = table
        .rows
        .iter()
        .map(|row| row[first..end].iter().map(|v| numeric(v)).collect())
        .collect::<Result<_>>()?;
    Ok((axis, matrix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_measurements_without_reusing_reference_row_order() {
        let scan = read_table(b"key,signal\nb,9\nc,2\na,1\n", b',', 0, false, false).unwrap();
        let lab = read_table(b"key,target\na,30\nb,10\n", b',', 0, false, false).unwrap();
        assert_eq!(
            join(&scan, &lab, &[0], &[0], &[0, 1, 2], &[1], false).unwrap()[0].1,
            ["10", "", "30"]
        );
        assert!(join(&scan, &lab, &[0], &[0], &[0, 1, 2], &[1], true).is_err());
    }
}

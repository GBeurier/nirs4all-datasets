// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::*;
use arrow_array::{
    Array, ArrayRef, BooleanArray, FixedSizeListArray, Float32Array, Float64Array, Int16Array,
    Int32Array, Int64Array, Int8Array, LargeListArray, LargeStringArray, ListArray, RecordBatch,
    StringArray, StringViewArray, UInt16Array, UInt32Array, UInt64Array, UInt8Array,
};
use bytes::Bytes;
use parquet::arrow::{
    arrow_reader::{ParquetRecordBatchReader, ParquetRecordBatchReaderBuilder},
    ProjectionMask,
};
use std::collections::BTreeMap;

fn batches(payload: Bytes, selected: &[&str]) -> Result<ParquetRecordBatchReader> {
    let builder = ParquetRecordBatchReaderBuilder::try_new(payload).map_err(invalid)?;
    let mut builder = builder.with_batch_size(64);
    if !selected.is_empty() {
        let fields = selected
            .iter()
            .map(|name| builder.schema().index_of(name).map_err(invalid))
            .collect::<Result<Vec<_>>>()?;
        let projection = ProjectionMask::roots(builder.parquet_schema(), fields);
        builder = builder.with_projection(projection);
    }
    builder.build().map_err(invalid)
}

fn column<'a>(batch: &'a RecordBatch, name: &str) -> Result<&'a ArrayRef> {
    batch
        .column_by_name(name)
        .ok_or_else(|| invalid(format!("Missing original Parquet field {name}")))
}

fn vector(column: &ArrayRef, index: usize, width: Option<usize>) -> Result<Vec<f64>> {
    if column.is_null(index) {
        return Err(invalid("Missing original infrared vector"));
    }
    let source = if let Some(array) = column.as_any().downcast_ref::<ListArray>() {
        array.value(index)
    } else if let Some(array) = column.as_any().downcast_ref::<LargeListArray>() {
        array.value(index)
    } else if let Some(array) = column.as_any().downcast_ref::<FixedSizeListArray>() {
        array.value(index)
    } else {
        return Err(invalid(
            "Expected an original Parquet list of spectral values",
        ));
    };
    if width.is_some_and(|width| source.len() != width) || source.is_empty() {
        return Err(invalid("Invalid original infrared vector length"));
    }
    if let Some(values) = source.as_any().downcast_ref::<Float64Array>() {
        if values.null_count() == 0 {
            Ok(values.values().to_vec())
        } else {
            Ok(values.iter().map(|v| v.unwrap_or(f64::NAN)).collect())
        }
    } else if let Some(values) = source.as_any().downcast_ref::<Float32Array>() {
        Ok(values
            .iter()
            .map(|v| v.map_or(f64::NAN, f64::from))
            .collect())
    } else if let Some(values) = source.as_any().downcast_ref::<Int32Array>() {
        Ok(values
            .iter()
            .map(|v| v.map_or(f64::NAN, f64::from))
            .collect())
    } else if let Some(values) = source.as_any().downcast_ref::<Int64Array>() {
        values
            .iter()
            .map(|value| match value {
                Some(value) if value.unsigned_abs() > (1 << 53) => Err(invalid(
                    "Original infrared integer exceeds exact double precision",
                )),
                Some(value) => Ok(value as f64),
                None => Ok(f64::NAN),
            })
            .collect()
    } else {
        Err(invalid(
            "Expected numeric original infrared vector elements",
        ))
    }
}

fn scalar(column: &ArrayRef, index: usize) -> Result<String> {
    if column.is_null(index) {
        return Ok(String::new());
    }
    macro_rules! scalar_type {
        ($($ty:ty),+ $(,)?) => {
            $(
                if let Some(array) = column.as_any().downcast_ref::<$ty>() {
                    return Ok(array.value(index).to_string());
                }
            )+
        };
    }
    scalar_type!(
        StringArray,
        LargeStringArray,
        StringViewArray,
        Float64Array,
        Float32Array,
        Int8Array,
        Int16Array,
        Int32Array,
        Int64Array,
        UInt8Array,
        UInt16Array,
        UInt32Array,
        UInt64Array,
        BooleanArray,
    );
    Err(invalid("Expected an original scalar Parquet field"))
}

fn ordinal_axis(width: usize) -> Vec<f64> {
    (0..width).map(|p| p as f64).collect()
}

fn molecular_block(
    axis: Vec<f64>,
    x: Vec<Vec<f64>>,
    structures: Vec<String>,
    obs: Vec<String>,
) -> Result<Block> {
    let metadata = vec![("structure".into(), structures.clone())];
    make_block(axis, x, metadata, Some(structures), Some(obs), &[])
}

pub(super) fn simulated_frequencies(
    files: &[BrowserFile],
    selected: Option<usize>,
) -> Result<Vec<Block>> {
    const WIDTH: usize = 12_000;
    const ROWS: [usize; 9] = [
        20_000, 20_000, 20_000, 20_000, 20_000, 20_000, 20_000, 20_000, 17_461,
    ];
    const FIELDS: &[&str] = &["Frequency(cm^-1)", "ir_spectra", "smiles", "id"];
    let mut out = Vec::new();
    let shards: Vec<_> = files
        .iter()
        .filter(|file| file.name.starts_with("IR_data_chunk"))
        .collect();
    if shards.len() != ROWS.len() {
        return Err(invalid("Incomplete original simulated infrared shards"));
    }
    for (index, file) in shards.into_iter().enumerate() {
        if selected.is_some_and(|source| source != index) {
            continue;
        }
        let mut axis = Vec::new();
        let mut x = Vec::new();
        let mut structures = Vec::new();
        let mut obs = Vec::new();
        // Keep only one compressed shard and one decoded batch in the reader.
        for batch in batches(Bytes::copy_from_slice(&file.bytes), FIELDS)? {
            let batch = batch.map_err(invalid)?;
            let frequency = column(&batch, FIELDS[0])?;
            let spectra = column(&batch, FIELDS[1])?;
            let smiles = column(&batch, FIELDS[2])?;
            let ids = column(&batch, FIELDS[3])?;
            for i in 0..batch.num_rows() {
                let coordinates = vector(frequency, i, Some(WIDTH))?;
                if axis.is_empty() {
                    axis = coordinates;
                } else if axis != coordinates {
                    return Err(invalid("Inconsistent original simulated frequency grid"));
                }
                x.push(vector(spectra, i, Some(WIDTH))?);
                structures.push(scalar(smiles, i)?);
                obs.push(scalar(ids, i)?);
            }
        }
        if x.len() != ROWS[index] {
            return Err(invalid("Incomplete original simulated infrared shard"));
        }
        out.push(molecular_block(axis, x, structures, obs)?);
    }
    Ok(out)
}

pub(super) fn multimodal_simulation(
    file: &BrowserFile,
    selected: Option<usize>,
) -> Result<Vec<Block>> {
    const WIDTH: usize = 1_800;
    const FIELDS: &[&str] = &["smiles", "ir_spectra"];
    let mut zip = archive(file)?;
    let mut entries = Vec::new();
    for index in 0..zip.len() {
        let name = entry_name(&zip, index)?;
        if name.ends_with(".parquet") {
            entries.push((name.into_owned(), index));
        }
    }
    entries.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
    let mut out = Vec::new();
    for (group, entries) in entries.chunks(12).enumerate() {
        if selected.is_some_and(|source| source != group) {
            continue;
        }
        let mut x = Vec::new();
        let mut obs = Vec::new();
        let mut structures = Vec::new();
        for (part, (_, index)) in entries.iter().enumerate() {
            let payload = member(&mut zip, *index)?;
            let identifier = group * 12 + part + 1;
            let mut rows = 0;
            for batch in batches(Bytes::from(payload), FIELDS)? {
                let batch = batch.map_err(invalid)?;
                let spectra = column(&batch, FIELDS[1])?;
                let smiles = column(&batch, FIELDS[0])?;
                for i in 0..batch.num_rows() {
                    x.push(vector(spectra, i, Some(WIDTH))?);
                    structures.push(scalar(smiles, i)?);
                    rows += 1;
                    obs.push(format!("{identifier}.{rows}"));
                }
            }
        }
        out.push(molecular_block(ordinal_axis(WIDTH), x, structures, obs)?);
    }
    Ok(out)
}

pub(super) fn structural_indicators(file: &BrowserFile) -> Result<Vec<Block>> {
    const SPECTRA: &str = "spectra_y";
    let mut groups = BTreeMap::<usize, (Vec<Vec<f64>>, Vec<String>, Columns)>::new();
    let mut tag_names = Vec::new();
    for batch in batches(Bytes::copy_from_slice(&file.bytes), &[])? {
        let batch = batch.map_err(invalid)?;
        let schema = batch.schema();
        let names: Vec<_> = schema
            .fields()
            .iter()
            .map(|field| field.name().as_str())
            .filter(|&name| name != SPECTRA)
            .collect();
        if tag_names.is_empty() {
            tag_names = names
                .iter()
                .filter(|name| name.starts_with("has_"))
                .map(|&name| name.to_string())
                .collect();
        }
        let spectra = column(&batch, SPECTRA)?;
        let smiles = column(&batch, "smiles")?;
        let fields = names
            .iter()
            .map(|name| column(&batch, name))
            .collect::<Result<Vec<_>>>()?;
        for i in 0..batch.num_rows() {
            let y = vector(spectra, i, None)?;
            let (x, samples, columns) = groups.entry(y.len()).or_insert_with(|| {
                (
                    Vec::new(),
                    Vec::new(),
                    names
                        .iter()
                        .map(|&name| (name.into(), Vec::new()))
                        .collect(),
                )
            });
            x.push(y);
            samples.push(scalar(smiles, i)?);
            for ((name, column), values) in columns.iter_mut().zip(&fields) {
                let mut value = scalar(values, i)?;
                if name.starts_with("has_") {
                    value = match value.as_str() {
                        "0" | "false" => "absent".into(),
                        "1" | "true" => "present".into(),
                        _ => {
                            return Err(invalid(format!(
                                "Unexpected original structural indicator {name}"
                            )))
                        }
                    };
                }
                column.push(value);
            }
        }
    }
    let tags: Vec<_> = tag_names.iter().map(String::as_str).collect();
    groups
        .into_iter()
        .map(|(width, (x, samples, metadata))| {
            make_block(ordinal_axis(width), x, metadata, Some(samples), None, &tags)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use arrow_array::types::Float32Type;
    use parquet::arrow::ArrowWriter;
    use std::sync::Arc;

    #[test]
    fn structure_groups_are_sorted_by_width_and_indicators_are_declared_targets() {
        let signal = ListArray::from_iter_primitive::<Float32Type, _, _>([
            Some(vec![Some(9.0), Some(4.0), Some(7.0)]),
            Some(vec![Some(1.0), None]),
            Some(vec![Some(2.0), Some(3.0)]),
        ]);
        let batch = RecordBatch::try_from_iter(vec![
            (
                "smiles",
                Arc::new(StringArray::from(vec!["CCO", "N", "C"])) as ArrayRef,
            ),
            (
                "has_alcohol",
                Arc::new(Int32Array::from(vec![1, 0, 0])) as ArrayRef,
            ),
            ("spectra_y", Arc::new(signal) as ArrayRef),
        ])
        .unwrap();
        let mut payload = Vec::new();
        let mut writer = ArrowWriter::try_new(&mut payload, batch.schema(), None).unwrap();
        writer.write(&batch).unwrap();
        writer.close().unwrap();
        let input = BrowserFile {
            name: "source.parquet".into(),
            bytes: payload,
        };
        let blocks = project("s0503", &[input]).unwrap();
        assert_eq!(blocks[0].axis, [0.0, 1.0]);
        assert_eq!(blocks[0].metadata[1].1, ["N", "C"]);
        assert_eq!(blocks[0].targets[0].1, ["absent", "absent"]);
        assert!(blocks[0].x[0][1].is_nan());
        assert_eq!(blocks[1].targets[0].1, ["present"]);
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::Field;

const FUEL_FIELDS: [&str; 12] = [
    "Research Octane Number",
    "Motor Octane Number",
    "Ethanol Content (%)",
    "Ethyl Tert-Butyl Ether (ETBE)",
    "Methyl Tert-Butyl Ether (MTBE)",
    "Density at 15°C",
    "Water Content",
    "Oxygenates Content",
    "Oxygen Content",
    "Olefins Content",
    "Aromatics Content",
    "Benzene Content",
];

fn parquet_number(field: &Field) -> Result<f64> {
    match field {
        Field::Null => Ok(f64::NAN),
        Field::Float(value) => Ok(f64::from(*value)),
        Field::Double(value) => Ok(*value),
        Field::Int(value) => Ok(f64::from(*value)),
        Field::Long(value) => Ok(*value as f64),
        _ => Err(invalid("Unexpected fuel Parquet cell type")),
    }
}

fn num_label(n: f64) -> String {
    if n.is_nan() {
        String::new()
    } else {
        n.to_string()
    }
}

pub(super) fn fuel(files: &[BrowserFile], id: &str) -> Result<Vec<Block>> {
    count(files, 3)?;
    let fields = [
        vec!["observation_id"],
        FUEL_FIELDS.to_vec(),
        vec![
            "partition",
            "source_row",
            "first_observation_id",
            "first_sample_id",
        ],
    ]
    .concat();
    let mut block: Option<Rows> = None;
    let mut signal_refs = HashMap::new();
    for (part, expected_count) in [("train", 107), ("val", 36), ("test", 36)] {
        let source = file(files, &format!("{part}.parquet"))?;
        let reader = SerializedFileReader::new(bytes::Bytes::copy_from_slice(&source.bytes))
            .map_err(invalid)?;
        let mut count = 0;
        for (index, row) in reader.get_row_iter(None).map_err(invalid)?.enumerate() {
            let row = row.map_err(invalid)?;
            let mut reference = HashMap::new();
            let mut spectral = Vec::new();
            for (name, value) in row.get_column_iter() {
                let value = parquet_number(value)?;
                if FUEL_FIELDS.contains(&name.as_str()) {
                    check(
                        reference.insert(name.as_str(), value).is_none(),
                        "Repeated fuel reference Parquet field",
                    )?;
                } else {
                    spectral.push((number(name)?, value));
                }
            }
            check(
                reference.len() == FUEL_FIELDS.len(),
                "Missing fuel reference Parquet fields",
            )?;
            let (axis, values): (Vec<_>, Vec<_>) = spectral.into_iter().unzip();
            let block =
                block.get_or_insert_with(|| Rows::new("Raman spectra", axis.clone(), &fields));
            check(
                block.axis == axis,
                "Fuel Raman axis drift across input partitions",
            )?;
            let refs: Vec<_> = FUEL_FIELDS.iter().map(|name| reference[name]).collect();
            let key = bits(&values);
            let labels = bits(&refs);
            check(
                signal_refs.entry(key).or_insert_with(|| labels.clone()) == &labels,
                "Conflicting references for duplicate fuel spectra",
            )?;
            let source_row = index + 1;
            let first = format!("X1:row:{}", block.x.len() + 1);
            let mut labels = vec![format!("{id}:{part}:{source_row}")];
            labels.extend(refs.into_iter().map(num_label));
            labels.extend([part.into(), source_row.to_string(), first.clone(), first]);
            block.push(values, labels)?;
            count += 1;
        }
        check(count == expected_count, "Changed fuel partition row count")?;
    }
    Ok(vec![block
        .ok_or_else(|| invalid("Missing fuel spectra"))?
        .finish(&FUEL_FIELDS)?])
}

const CHEMISTRY: [&str; 3] = ["Glucose [mM]", "Ethanol [mM]", "Biomass [g/L]"];

struct ChapterTable {
    archive_name: String,
    headers: Vec<String>,
    rows: Vec<(String, Vec<f64>)>,
}

fn chapter_table(archive: &mut Archive<'_>, index: usize) -> Result<ChapterTable> {
    use std::io::Read;
    let mut source = archive.by_index(index - 1).map_err(invalid)?;
    check(
        !source.is_dir() && source.name().map_err(invalid)?.ends_with(".xlsx"),
        "Unexpected fermentation workbook archive order",
    )?;
    let archive_name = source.name().map_err(invalid)?.into_owned();
    let mut bytes = Vec::new();
    source.read_to_end(&mut bytes).map_err(invalid)?;
    let table = first_sheet(&mut workbook(&bytes)?)?;
    let (height, width) = dimensions(&table);
    let cols = (1..width)
        .filter(|&col| {
            let value = cell(&table, 0, col);
            value != &Data::Empty && !label(&table, 0, col).starts_with("Unnamed:")
        })
        .collect::<Vec<_>>();
    let headers = cols
        .iter()
        .map(|&col| sheet_value(&table, 0, col))
        .collect::<Result<Vec<_>>>()?;
    let mut keys = HashSet::new();
    let mut rows = Vec::new();
    for row in 1..height {
        if (0..width).all(|col| cell(&table, row, col) == &Data::Empty) {
            continue;
        }
        let sample = label(&table, row, 0).trim();
        check(
            !sample.is_empty() && keys.insert(sample),
            "Missing or repeated fermentation sample label",
        )?;
        let values = cols
            .iter()
            .map(|&col| {
                if cell(&table, row, col) == &Data::Empty {
                    Ok(f64::NAN)
                } else {
                    numeric_or_na(&sheet_value(&table, row, col)?)
                }
            })
            .collect::<Result<_>>()?;
        rows.push((sample.into(), values));
    }
    Ok(ChapterTable {
        archive_name,
        headers,
        rows,
    })
}

fn reference_key(sample: &str) -> String {
    match sample.strip_prefix("MAKL005_") {
        Some(key) if !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit()) => {
            format!("FB S{key}")
        }
        _ => sample.into(),
    }
}

fn close(a: f64, b: f64, atol: f64, rtol: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= atol + rtol * b.abs()
}

fn reference_rows(table: &ChapterTable) -> Result<HashMap<&str, [f64; 3]>> {
    let mut cols = Vec::new();
    let mut unique = HashSet::new();
    for field in &table.headers {
        check(
            unique.insert(field),
            "Repeated fermentation workbook reference field",
        )?;
        cols.push(
            CHEMISTRY
                .iter()
                .position(|name| name == field)
                .ok_or_else(|| {
                    invalid(format!("Unexpected fermentation reference field {field}"))
                })?,
        );
    }
    Ok(table
        .rows
        .iter()
        .map(|(key, values)| {
            let mut row = [f64::NAN; 3];
            for (&col, &value) in cols.iter().zip(values) {
                row[col] = value;
            }
            (key.as_str(), row)
        })
        .collect())
}

struct BatchReference {
    chemistry: [f64; 3],
    partition: &'static str,
    observation: String,
    group: String,
}

fn overview_chemistry(files: &[BrowserFile], raw: &HashMap<String, BatchReference>) -> Result<()> {
    let overview = file(files, "Fermentation Overview.xlsx")?;
    let table = sheet(&mut workbook(&overview.bytes)?, "MAKL005")?;
    let (height, width) = dimensions(&table);
    let num = (0..width)
        .find(|&col| label(&table, 6, col) == "#")
        .ok_or_else(|| invalid("Missing overview sample index"))?;
    let fields = CHEMISTRY[..2]
        .iter()
        .map(|field| {
            (0..width)
                .find(|&col| label(&table, 6, col) == *field)
                .ok_or_else(|| invalid("Missing overview reference field"))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut seen = HashSet::new();
    for row in 7..height {
        if fields
            .iter()
            .all(|&col| cell(&table, row, col) == &Data::Empty)
        {
            continue;
        }
        let index = scalar(&table, row, num)?;
        let key = format!("FB S{index}");
        let original = raw
            .get(&key)
            .ok_or_else(|| invalid("Missing fermentation overview sample"))?;
        check(seen.insert(key), "Repeated fermentation overview sample")?;
        for (index, &col) in fields.iter().enumerate() {
            let value = if cell(&table, row, col) == &Data::Empty {
                f64::NAN
            } else {
                scalar(&table, row, col)?
            };
            check(
                close(value, original.chemistry[index], 0.0, 1e-7),
                "Fermentation overview alias reference differs",
            )?;
        }
    }
    check(
        seen.len() == 14,
        "Changed fermentation overview alias coverage",
    )
}

pub(super) fn chapter(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 2)?;
    let mut archive = zip(file(files, "Chapter 2.zip")?)?;
    let refs = [3, 26, 19, 12, 14, 16]
        .into_iter()
        .map(|index| Ok((index, chapter_table(&mut archive, index)?)))
        .collect::<Result<HashMap<_, _>>>()?;
    let references = refs
        .iter()
        .map(|(&key, reference)| Ok((key, reference_rows(reference)?)))
        .collect::<Result<HashMap<_, _>>>()?;
    let fields = [
        vec!["observation_id", "sample_id"],
        CHEMISTRY.to_vec(),
        vec![
            "source_label",
            "source_member",
            "reference_member",
            "partition",
            "standard_only",
            "group_id",
            "first_observation_id",
            "window_minutes",
        ],
    ]
    .concat();
    let mut physical = HashMap::new();
    let mut result = Vec::new();
    let views = [
        (
            Some(1),
            vec![(5, 3, "base"), (28, 26, "validation"), (20, 19, "test")],
        ),
        (
            Some(2),
            vec![(6, 3, "base"), (29, 26, "validation"), (21, 19, "test")],
        ),
        (
            Some(4),
            vec![(7, 3, "base"), (30, 26, "validation"), (22, 19, "test")],
        ),
        (
            Some(6),
            vec![(8, 3, "base"), (31, 26, "validation"), (23, 19, "test")],
        ),
        (
            Some(8),
            vec![(9, 3, "base"), (32, 26, "validation"), (24, 19, "test")],
        ),
        (Some(10), vec![(4, 3, "base"), (27, 26, "validation")]),
        (None, vec![(13, 12, "base")]),
        (None, vec![(15, 14, "base")]),
        (None, vec![(17, 16, "base")]),
    ];
    for (view, (duration, inputs)) in views.into_iter().enumerate() {
        let name = match duration {
            Some(duration) => format!("Raman {duration} min"),
            None => format!(
                "Supplemented {}",
                refs[&inputs[0].1]
                    .headers
                    .first()
                    .ok_or_else(|| invalid("Missing supplemented reference field"))?
            ),
        };
        let axis = if duration.is_none() {
            (350..=1800).map(f64::from).collect()
        } else {
            (100..=3425).map(f64::from).collect()
        };
        let mut block = Rows::new(name, axis, &fields);
        for (member, reference_member, partition) in inputs {
            let source = chapter_table(&mut archive, member)?;
            check(
                source
                    .headers
                    .iter()
                    .map(|name| number(name))
                    .collect::<Result<Vec<_>>>()?
                    == block.axis,
                "Changed fermentation workbook axis",
            )?;
            let reference = &references[&reference_member];
            check(
                reference.len() == source.rows.len(),
                "Fermentation reference and signal coverages differ",
            )?;
            let mut seen = HashSet::new();
            let mut known = 0;
            for (source_label, x) in source.rows {
                let key = reference_key(&source_label);
                check(
                    seen.insert(key.clone()),
                    "Repeated normalized fermentation sample label",
                )?;
                let chemistry = *reference
                    .get(key.as_str())
                    .ok_or_else(|| invalid("Missing fermentation sample reference"))?;
                if duration == Some(1) {
                    let group = key.split_whitespace().next().unwrap_or_default();
                    check(
                        !group.is_empty()
                            && match partition {
                                "base" => matches!(group, "B1" | "B2" | "B3"),
                                "validation" => group == "B4",
                                "test" => group == "FB",
                                _ => false,
                            },
                        "Changed fermentation batch partition",
                    )?;
                    let value = BatchReference {
                        chemistry,
                        partition,
                        observation: format!("X1:row:{}", block.x.len() + 1),
                        group: group.into(),
                    };
                    check(
                        physical.insert(key.clone(), value).is_none(),
                        "Repeated sample across initial fermentation partitions",
                    )?;
                }
                let original = physical.get(&key);
                if let Some(original) = original {
                    known += 1;
                    check(
                        original.partition == partition,
                        "Changed fermentation sample partition",
                    )?;
                    for (col, title) in CHEMISTRY.iter().enumerate() {
                        if refs[&reference_member]
                            .headers
                            .iter()
                            .any(|header| header == *title)
                        {
                            check(
                                close(chemistry[col], original.chemistry[col], 1e-11, 1e-11),
                                "Fermentation reference differs from baseline",
                            )?;
                        }
                    }
                }
                let sample = if original.is_some() {
                    key
                } else {
                    format!("standard:{member}:{key}")
                };
                let mut labels = vec![
                    format!("X{}:xlsx:{member}:{source_label}", view + 1),
                    sample,
                ];
                labels.extend(chemistry.map(num_label));
                labels.extend([
                    source_label,
                    source.archive_name.clone(),
                    refs[&reference_member].archive_name.clone(),
                    partition.into(),
                    u8::from(original.is_none()).to_string(),
                    original.map(|item| item.group.clone()).unwrap_or_default(),
                    if duration == Some(1) {
                        original
                            .map(|item| item.observation.clone())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    },
                    duration.map(|value| value.to_string()).unwrap_or_default(),
                ]);
                block.push(x, labels)?;
            }
            check(
                known
                    == if duration.is_none() {
                        38
                    } else {
                        reference.len()
                    },
                "Unexpected fermentation sample or standard coverage",
            )?;
        }
        result.push(block.finish(&CHEMISTRY)?);
    }
    check(
        physical.len() == 65
            && physical
                .values()
                .filter(|sample| sample.chemistry[0].is_nan())
                .count()
                == 5,
        "Changed initial fermentation reference coverage",
    )?;
    overview_chemistry(files, &physical)?;
    Ok(result)
}

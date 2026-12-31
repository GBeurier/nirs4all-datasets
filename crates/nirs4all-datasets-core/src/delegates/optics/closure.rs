// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use sha2::{Digest, Sha256};

use super::*;

type Hash = [u8; 32];
type AxisBucket = (Vec<f64>, BTreeMap<Hash, Vec<f64>>);

#[derive(Default)]
struct Axes {
    buckets: HashMap<Hash, AxisBucket>,
}

fn numeric_hash(row: &[f64]) -> Hash {
    let bytes: Vec<u8> = row.iter().flat_map(|value| value.to_le_bytes()).collect();
    Sha256::digest(bytes).into()
}

impl Axes {
    fn add(&mut self, axis: Vec<f64>, rows: impl IntoIterator<Item = Vec<f64>>) -> Result<()> {
        if !valid_axis(&axis) {
            return Err(invalid("Expected a finite monotonic optical axis"));
        }
        let length = axis.len();
        let (_, unique) = self
            .buckets
            .entry(numeric_hash(&axis))
            .or_insert_with(|| (axis, BTreeMap::new()));
        for row in rows {
            if row.len() != length || row.iter().any(|value| !value.is_finite()) {
                return Err(invalid(
                    "Optical measurement does not match its finite axis",
                ));
            }
            if row.iter().any(|&value| value != row[0]) {
                unique.insert(numeric_hash(&row), row);
            }
        }
        Ok(())
    }

    fn finish(self, layout: &str) -> Result<Vec<Block>> {
        if self.buckets.is_empty() {
            return Err(invalid("No eligible optical measurements"));
        }
        let mut buckets: Vec<_> = self.buckets.into_iter().collect();
        buckets.sort_by(|(hash_a, (a, _)), (hash_b, (b, _))| {
            a.len()
                .cmp(&b.len())
                .then_with(|| a[0].partial_cmp(&b[0]).expect("finite coordinates"))
                .then_with(|| hash_a.cmp(hash_b))
        });
        buckets
            .into_iter()
            .enumerate()
            .map(|(index, (_, (axis, rows)))| {
                let name = format!("optical_{}", index + 1);
                let ids = (1..=rows.len())
                    .map(|row| format!("opt_{layout}_{name}_{row}"))
                    .collect();
                block(
                    name,
                    axis,
                    rows.into_values().collect(),
                    vec![("observation_id".into(), ids)],
                    vec![],
                )
            })
            .collect()
    }
}

fn csv_input<R: Read>(source: R, delimiter: u8) -> csv::Reader<R> {
    csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(source)
}

fn csv_value(bytes: &[u8]) -> Result<f64> {
    let text = std::str::from_utf8(bytes).map_err(invalid)?;
    // Round-trip parsing preserves the numerical bytes used by the reviewed hash order.
    text.trim_ascii()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| invalid("Expected a finite number in the selected export"))
}

fn selected_row(row: &csv::ByteRecord, columns: &[usize]) -> Result<Vec<f64>> {
    columns
        .iter()
        .map(|&index| {
            let field = row
                .get(index)
                .ok_or_else(|| invalid("Missing selected optical export column"))?;
            csv_value(field)
        })
        .collect()
}

enum TableAxis {
    Header(Range<usize>),
    HeaderFrom800,
    FirstRow(Range<usize>),
}

fn table(source: impl Read, delimiter: u8, selection: TableAxis, axes: &mut Axes) -> Result<()> {
    let mut csv = csv_input(source, delimiter);
    let headers = csv.byte_headers().map_err(invalid)?;
    let columns: Vec<_> = match &selection {
        TableAxis::Header(range) | TableAxis::FirstRow(range) => range.clone().collect(),
        TableAxis::HeaderFrom800 => headers
            .iter()
            .enumerate()
            .filter_map(|(index, label)| {
                let label = std::str::from_utf8(label).ok()?;
                let wave = label.parse::<u16>().ok()?;
                ((800..=1300).contains(&wave) && wave.to_string() == label).then_some(index)
            })
            .collect(),
    };
    let mut row = csv::ByteRecord::new();
    let axis = match selection {
        TableAxis::FirstRow(_) => {
            if !csv.read_byte_record(&mut row).map_err(invalid)? {
                return Err(invalid("Missing optical grid row"));
            }
            let axis = selected_row(&row, &columns)?;
            if !axis
                .iter()
                .copied()
                .eq((400..3152).step_by(2).map(f64::from))
            {
                return Err(invalid("Unexpected Raman archive grid"));
            }
            axis
        }
        TableAxis::HeaderFrom800 => {
            let axis = selected_row(headers, &columns)?;
            if !axis.iter().copied().eq((800..=1300).rev().map(f64::from)) {
                return Err(invalid("Unexpected infrared archive grid"));
            }
            axis
        }
        TableAxis::Header(_) => selected_row(headers, &columns)?,
    };
    // Read one spectrum at a time. Some source tables contain millions of
    // measurements, so do not allocate another matrix while removing duplicates.
    if !valid_axis(&axis) {
        return Err(invalid("Expected a finite monotonic optical header"));
    }
    let digest = numeric_hash(&axis);
    let (_, unique) = axes
        .buckets
        .entry(digest)
        .or_insert_with(|| (axis, BTreeMap::new()));
    while csv.read_byte_record(&mut row).map_err(invalid)? {
        let values = selected_row(&row, &columns)?;
        if values.iter().any(|&value| value != values[0]) {
            unique.insert(numeric_hash(&values), values);
        }
    }
    Ok(())
}

fn largest_table(
    file: &BrowserFile,
    delimiter: u8,
    selection: TableAxis,
    axes: &mut Axes,
) -> Result<()> {
    let mut zip = open_zip(file)?;
    let largest = (0..zip.len())
        .map(|index| {
            zip.by_index_raw(index)
                .map(|member| (!member.is_dir()).then_some((member.size(), Reverse(index))))
                .map_err(invalid)
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .max()
        .ok_or_else(|| invalid("The optical archive has no file member"))?;
    let member = zip.by_index(largest.1 .0).map_err(invalid)?;
    table(member, delimiter, selection, axes)
}

pub(super) fn workbook(file: &BrowserFile) -> Result<calamine::Xlsx<Cursor<&[u8]>>> {
    use calamine::Reader;
    calamine::Xlsx::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

pub(super) fn sheet_value(
    sheet: &calamine::Range<calamine::Data>,
    row: u32,
    column: u32,
) -> &calamine::Data {
    sheet
        .get_value((row, column))
        .unwrap_or(&calamine::Data::Empty)
}

pub(super) fn numeric_cell(cell: &calamine::Data) -> Result<f64> {
    match cell {
        calamine::Data::Float(value) => Ok(*value),
        calamine::Data::Int(value) => Ok(*value as f64),
        calamine::Data::String(value) => value.trim().parse().map_err(invalid),
        _ => Err(invalid(
            "Expected a numeric cell in the selected optical workbook",
        )),
    }
}

fn workbook_rows(
    sheet: &calamine::Range<calamine::Data>,
    columns: Range<u32>,
    drop_empty: bool,
    axes: &mut Axes,
) -> Result<()> {
    let bottom = sheet
        .end()
        .ok_or_else(|| invalid("Empty optical workbook sheet"))?
        .0;
    let mut rows = Vec::new();
    for row in 0..=bottom {
        let selected = columns
            .clone()
            .map(|column| sheet_value(sheet, row, column));
        if drop_empty
            && selected
                .clone()
                .all(|cell| matches!(cell, calamine::Data::Empty))
        {
            continue;
        }
        rows.push(selected.map(numeric_cell).collect::<Result<Vec<_>>>()?);
    }
    let mut rows = rows.into_iter();
    let axis = rows
        .next()
        .ok_or_else(|| invalid("Missing optical workbook grid"))?;
    axes.add(axis, rows)
}

fn text_archives(files: &[BrowserFile], layout: &str, axes: &mut Axes) -> Result<()> {
    let mut buffer = Vec::new();
    for file in files {
        let mut zip = open_zip(file)?;
        for index in 0..zip.len() {
            let mut member = zip.by_index(index).map_err(invalid)?;
            let name = member.name().map_err(invalid)?.to_ascii_lowercase();
            if name.starts_with("__macosx/") || !(name.ends_with(".txt") || name.ends_with(".asc"))
            {
                continue;
            }
            if (layout == "S0752"
                && !name
                    .rsplit('/')
                    .next()
                    .is_some_and(|stem| stem.contains("_spec")))
                || (layout == "S0569" && !(8000..=20000).contains(&member.size()))
            {
                continue;
            }
            read_member(&mut member, &mut buffer)?;
            let Some(rows) = whitespace_rows::<2>(&buffer).filter(|rows| rows.len() >= 100) else {
                continue;
            };
            if layout == "S0752" {
                let minimum = rows.iter().map(|row| row[1]).reduce(f64::min);
                let maximum = rows.iter().map(|row| row[1]).reduce(f64::max);
                if minimum == Some(0.) && maximum.is_some_and(|maximum| maximum <= 1.01) {
                    continue;
                }
            }
            let width = if layout == "S0581" { 1600 } else { rows.len() };
            if rows.len() % width != 0 {
                return Err(invalid("Incomplete ASC spectrum"));
            }
            for series in rows.chunks_exact(width) {
                let axis: Vec<_> = series.iter().map(|row| row[0]).collect();
                let values: Vec<_> = series.iter().map(|row| row[1]).collect();
                if valid_axis(&axis) && values.iter().all(|value| value.is_finite()) {
                    axes.add(axis, [values])?;
                }
            }
        }
    }
    Ok(())
}

fn spatial_export(source: impl Read, axes: &mut Axes) -> Result<()> {
    const WIDTH: usize = 1011;
    let mut csv = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .has_headers(false)
        .comment(Some(b'#'))
        .from_reader(source);
    let mut coordinates = Vec::with_capacity(WIDTH);
    let mut intensities = Vec::with_capacity(WIDTH);
    let mut position = [0.; 2];
    let mut grids: HashMap<Hash, (Vec<f64>, Vec<f64>, usize)> = HashMap::new();
    for record in csv.byte_records() {
        let record = record.map_err(invalid)?;
        if record.len() != 4 {
            return Err(invalid("Expected position, Raman shift and intensity"));
        }
        let next_position = [csv_value(&record[0])?, csv_value(&record[1])?];
        if coordinates.is_empty() {
            position = next_position;
        } else if position != next_position {
            return Err(invalid("Map position changes within a Raman spectrum"));
        }
        coordinates.push(csv_value(&record[2])?);
        intensities.push(csv_value(&record[3])?);
        if coordinates.len() == WIDTH {
            let (axis, sum, count) = grids
                .entry(numeric_hash(&coordinates))
                .or_insert_with(|| (coordinates.clone(), vec![0.; WIDTH], 0));
            debug_assert_eq!(axis.len(), WIDTH);
            for (total, &value) in sum.iter_mut().zip(&intensities) {
                *total += value;
            }
            *count += 1;
            coordinates.clear();
            intensities.clear();
        }
    }
    if !coordinates.is_empty() {
        return Err(invalid("Incomplete Raman map spectrum"));
    }
    for (axis, mut sums, count) in grids.into_values() {
        for value in &mut sums {
            *value /= count as f64;
        }
        axes.add(axis, [sums])?;
    }
    Ok(())
}

fn maps(files: &[BrowserFile], axes: &mut Axes) -> Result<()> {
    let mut seen = HashSet::<Hash>::new();
    let mut buffer = Vec::new();
    for file in files {
        if file.name.ends_with(".zip") {
            let mut zip = open_zip(file)?;
            for index in 0..zip.len() {
                let mut member = zip.by_index(index).map_err(invalid)?;
                let name = member.name().map_err(invalid)?;
                if !name.starts_with("__MACOSX/") && name.to_ascii_lowercase().ends_with(".txt") {
                    read_member(&mut member, &mut buffer)?;
                    if seen.insert(Sha256::digest(&buffer).into()) {
                        spatial_export(buffer.as_slice(), axes)?;
                    }
                }
            }
        } else {
            spatial_export(file.bytes.as_slice(), axes)?;
        }
    }
    Ok(())
}

pub(super) fn read(layout: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    use calamine::Reader;
    let mut axes = Axes::default();
    match layout {
        "S0004" => {
            table(
                files[0].bytes.as_slice(),
                b',',
                TableAxis::Header(2..259),
                &mut axes,
            )?;
            let sheet = workbook(&files[1])?
                .worksheet_range_at(0)
                .ok_or_else(|| invalid("Missing ATR workbook sheet"))?
                .map_err(invalid)?;
            workbook_rows(&sheet, 2..1806, false, &mut axes)?;
        }
        "S0099" => {
            for file in files {
                table(
                    file.bytes.as_slice(),
                    b',',
                    TableAxis::HeaderFrom800,
                    &mut axes,
                )?;
            }
        }
        "S0165" => largest_table(&files[0], b',', TableAxis::FirstRow(1..1377), &mut axes)?,
        "S0741" => largest_table(&files[0], b'\t', TableAxis::Header(1..2001), &mut axes)?,
        "S0488" => {
            let mut book = workbook(&files[0])?;
            for (index, start) in [(2, 6), (3, 7)] {
                let sheet = book
                    .worksheet_range_at(index)
                    .ok_or_else(|| invalid("Missing infrared reference sheet"))?
                    .map_err(invalid)?;
                let end = sheet
                    .end()
                    .ok_or_else(|| invalid("Empty infrared reference sheet"))?
                    .1;
                workbook_rows(&sheet, start..end + 1, true, &mut axes)?;
            }
        }
        "S0496" => {
            let mut book = workbook(&files[0])?;
            for index in 0..2 {
                let sheet = book
                    .worksheet_range_at(index)
                    .ok_or_else(|| invalid("Missing FTIR material sheet"))?
                    .map_err(invalid)?;
                let end = sheet
                    .end()
                    .ok_or_else(|| invalid("Empty FTIR material sheet"))?
                    .1;
                workbook_rows(&sheet, 1..end + 1, false, &mut axes)?;
            }
            let background = workbook(&files[1])?
                .worksheet_range_at(0)
                .ok_or_else(|| invalid("Missing FTIR background sheet"))?
                .map_err(invalid)?;
            let end = background
                .end()
                .ok_or_else(|| invalid("Empty FTIR background sheet"))?;
            let axis = (1..=end.0)
                .map(|row| numeric_cell(sheet_value(&background, row, 1)))
                .collect::<Result<Vec<_>>>()?;
            let values = (1..=end.0)
                .map(|row| numeric_cell(sheet_value(&background, row, 2)))
                .collect::<Result<Vec<_>>>()?;
            axes.add(axis, [values])?;
        }
        "S0565" => maps(files, &mut axes)?,
        "S0167" | "S0186" | "S0569" | "S0581" | "S0752" => {
            text_archives(files, layout, &mut axes)?;
        }
        _ => return Err(invalid("Unsupported unlabelled optical archive layout")),
    }
    axes.finish(layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optical_rows_are_bucketed_by_native_axis_and_sorted_by_hash() {
        let mut axes = Axes::default();
        let descending = vec![3., 2., 1.];
        let first = vec![0., 1., 2.];
        let second = vec![10., 9., 7.];
        axes.add(
            descending.clone(),
            [first.clone(), vec![9.; 3], second.clone(), first.clone()],
        )
        .unwrap();
        axes.add(vec![1., 2.], [vec![2., 3.]]).unwrap();
        let blocks = axes.finish("S0167").unwrap();
        assert_eq!(blocks[0].axis, [1., 2.]);
        assert_eq!(blocks[1].axis, descending);
        assert_eq!(blocks[1].x.len(), 2);
        let mut expected = vec![first, second];
        expected.sort_by_key(|row| numeric_hash(row));
        assert_eq!(blocks[1].x, expected);
        assert_eq!(
            blocks[1].metadata[0].1,
            ["opt_S0167_optical_2_1", "opt_S0167_optical_2_2"]
        );
    }
}

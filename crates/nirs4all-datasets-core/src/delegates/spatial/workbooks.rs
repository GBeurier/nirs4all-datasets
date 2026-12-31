// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use calamine::{Data, DataRef, Reader, Xlsx};

use super::*;

const CHANNELS: usize = 224;
const POLYMERS: [&str; 5] = ["PE", "PP", "PET", "PS", "PVC"];
type Profile = [u16; CHANNELS];
type Workbook<'a> = Xlsx<Cursor<&'a [u8]>>;

fn workbook(file: &BrowserFile) -> Result<Workbook<'_>> {
    Xlsx::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

fn integer(cell: &DataRef<'_>) -> Result<i64> {
    match cell {
        DataRef::Int(value) => Ok(*value),
        DataRef::Float(value)
            if value.fract() == 0. && *value >= i64::MIN as f64 && *value < -(i64::MIN as f64) =>
        {
            Ok(*value as i64)
        }
        _ => Err(invalid("Expected an integral raw spreadsheet cell")),
    }
}

fn sheet_rows(
    workbook: &mut Workbook<'_>,
    sheet: &str,
    skip_header: bool,
    columns: usize,
    mut take: impl FnMut(usize, &[i64]) -> Result<()>,
) -> Result<()> {
    let mut cells = workbook.worksheet_cells_reader(sheet).map_err(invalid)?;
    let mut values = Vec::with_capacity(columns);
    let mut row = if skip_header { 1 } else { 0 };
    while let Some(cell) = cells.next_cell().map_err(invalid)? {
        let (position, column) = cell.get_position();
        if skip_header && position == 0 {
            continue;
        }
        if position as usize != row {
            validate(
                position as usize == row + 1 && values.len() == columns,
                "Incomplete original spreadsheet row",
            )?;
            take(row + 1, &values)?;
            row += 1;
            values.clear();
        }
        validate(
            column as usize == values.len() && values.len() < columns,
            "Unexpected spreadsheet cell position",
        )?;
        values.push(integer(cell.get_value())?);
    }
    validate(values.len() == columns, "Incomplete final spreadsheet row")?;
    take(row + 1, &values)
}

fn profile(data: &[i64]) -> Result<Profile> {
    let mut result = [0; CHANNELS];
    for (&value, output) in data.iter().zip(&mut result) {
        *output = value.try_into().map_err(invalid)?;
    }
    Ok(result)
}

fn cell_number(cell: &Data) -> Result<f64> {
    match cell {
        Data::Int(value) => Ok(*value as f64),
        Data::Float(value) if value.is_finite() => Ok(*value),
        Data::String(value) => finite(value),
        _ => Err(invalid("Expected a finite workbook coordinate")),
    }
}

pub(super) fn training(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut book = workbook(&files[0])?;
    validate(
        book.sheet_names()
            .get(3)
            .is_some_and(|sheet| sheet == "trainSet"),
        "Missing Jeon training worksheet",
    )?;
    let wavelengths = book.worksheet_range("wavelength").map_err(invalid)?;
    let mut axis = Vec::new();
    for (index, row) in wavelengths.rows().skip(1).enumerate() {
        validate(
            row.len() >= 2 && cell_number(&row[0])? == (index + 1) as f64,
            "Unexpected Jeon wavelength table",
        )?;
        axis.push(cell_number(&row[1])?);
    }
    validate(axis.len() == CHANNELS, "Incomplete Jeon wavelength table")?;
    {
        let mut cells = book.worksheet_cells_reader("trainSet").map_err(invalid)?;
        let headings = ["class_id", "coord_lateral", "coord_driving"]
            .map(str::to_string)
            .into_iter()
            .chain((1..=CHANNELS).map(|channel| format!("ch.{channel}")));
        for (index, name) in headings.enumerate() {
            let cell = cells
                .next_cell()
                .map_err(invalid)?
                .ok_or_else(|| invalid("Missing Jeon training heading"))?;
            validate(
                cell.get_position() == (0, index as u32)
                    && calamine::DataType::get_string(cell.get_value()) == Some(name.as_str()),
                "Unexpected Jeon training heading",
            )?;
        }
    }
    let mut positions = HashMap::new();
    let mut pixels = Vec::<((i64, i64), i64, Profile, usize)>::new();
    let mut count = 0;
    sheet_rows(&mut book, "trainSet", true, CHANNELS + 3, |_, data| {
        let position = (data[1], data[2]);
        let raw = profile(&data[3..])?;
        let index = *positions.entry(position).or_insert(pixels.len());
        if let Some((_, class, previous, repeats)) = pixels.get_mut(index) {
            validate(
                *class == data[0] && *previous == raw,
                "Inconsistent pixel repetitions",
            )?;
            *repeats += 1;
        } else {
            pixels.push((position, data[0], raw, 1));
        }
        count += 1;
        Ok(())
    })?;
    validate(
        count == 50000
            && pixels.len() == 8905
            && pixels
                .iter()
                .map(|(_, _, raw, _)| raw)
                .collect::<HashSet<_>>()
                .len()
                == 8905,
        "Unexpected Jeon training footprint",
    )?;
    let rows = pixels
        .into_iter()
        .map(|((lateral, driving), class, raw, count)| {
            let id = format!("pixel_{lateral}_{driving}");
            let polymer = usize::try_from(class - 1)
                .ok()
                .and_then(|index| POLYMERS.get(index))
                .ok_or_else(|| invalid("Unknown Jeon polymer code"))?;
            Ok(Row {
                x: raw.into_iter().map(f64::from).collect(),
                fields: vec![
                    id.clone(),
                    id,
                    lateral.to_string(),
                    driving.to_string(),
                    count.to_string(),
                    (*polymer).into(),
                ],
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(vec![make_block(
        "train_pixels",
        axis,
        rows,
        &[
            "observation_id",
            "sample_id",
            "coord_lateral",
            "coord_driving",
            "multiplicity",
        ],
        &["polymer"],
    )?])
}

fn group(file: &BrowserFile, labels: usize) -> Result<Vec<(Profile, &'static str, usize)>> {
    let mut book = workbook(file)?;
    let mut rows = Vec::new();
    let sheets = book.sheet_names();
    for (index, &polymer) in POLYMERS.iter().take(labels).enumerate() {
        let sheet = sheets
            .get(index * 2)
            .ok_or_else(|| invalid("Missing Jeon group worksheet"))?;
        sheet_rows(&mut book, sheet, false, CHANNELS, |row, data| {
            rows.push((profile(data)?, polymer, row));
            Ok(())
        })?;
    }
    validate(
        rows.iter()
            .map(|(raw, _, _)| raw)
            .collect::<HashSet<_>>()
            .len()
            == rows.len(),
        "Duplicate Jeon group spectrum",
    )?;
    Ok(rows)
}

fn excluded(file: &BrowserFile) -> Result<HashMap<Profile, (i64, i64)>> {
    let mut book = workbook(file)?;
    let sheets = book.sheet_names();
    let mut coordinates = HashMap::new();
    let mut profiles = HashMap::new();
    for (index, (size, distinct)) in [(50000, 8905), (100000, 17220), (500000, 244466)]
        .into_iter()
        .enumerate()
    {
        let sheet = sheets
            .get(3 + index)
            .ok_or_else(|| invalid("Missing Jeon overlap worksheet"))?;
        let mut observed = HashSet::new();
        let mut count = 0;
        sheet_rows(&mut book, sheet, true, CHANNELS + 3, |_, data| {
            let coordinate = (data[1], data[2]);
            let raw = profile(&data[3..])?;
            let next_index = profiles.len();
            let entry = profiles.entry(raw).or_insert((coordinate, next_index));
            validate(
                entry.0 == coordinate,
                "Jeon spectrum maps to multiple coordinates",
            )?;
            validate(
                *coordinates.entry(coordinate).or_insert(entry.1) == entry.1,
                "Jeon coordinate maps to multiple spectra",
            )?;
            observed.insert(coordinate);
            count += 1;
            Ok(())
        })?;
        validate(
            (count, observed.len()) == (size, distinct),
            "Unexpected Jeon overlap footprint",
        )?;
    }
    Ok(profiles
        .into_iter()
        .map(|(profile, (coordinate, _))| (profile, coordinate))
        .collect())
}

pub(super) fn residual(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let first = group(&files[0], 5)?;
    let second = group(&files[1], 4)?;
    validate(
        (first.len(), second.len()) == (25000, 60000),
        "Unexpected Jeon release group sizes",
    )?;
    let second: HashMap<_, _> = second
        .into_iter()
        .map(|(raw, polymer, _)| (raw, polymer))
        .collect();
    let mut overlap = 0;
    for (raw, label, _) in &first {
        if let Some(other) = second.get(raw) {
            validate(label == other, "Conflicting Jeon release polymer labels")?;
            overlap += 1;
        }
    }
    validate(overlap == 298, "Unexpected Jeon cross-group overlap")?;
    let excluded = excluded(&files[2])?;
    let mut remaining = second
        .keys()
        .filter(|raw| !excluded.contains_key(*raw))
        .count();
    let mut rows = Vec::new();
    for (raw, polymer, row) in first {
        if second.contains_key(&raw) || excluded.contains_key(&raw) {
            continue;
        }
        remaining += 1;
        rows.push(Row {
            x: raw.into_iter().map(f64::from).collect(),
            fields: vec![
                format!("g1_{polymer}_{row}"),
                "jeon_S0284_S0674".into(),
                format!("{polymer}_raw"),
                row.to_string(),
                polymer.into(),
            ],
        });
    }
    validate(
        (remaining, rows.len()) == (27647, 7925),
        "Unexpected residual Jeon population",
    )?;
    let axis = (1..=CHANNELS).map(|value| value as f64).collect();
    Ok(vec![make_block(
        "group1",
        axis,
        rows,
        &["observation_id", "sample_id", "source_sheet", "source_row"],
        &["polymer"],
    )?])
}

pub(super) fn soil(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut grids = GridGroups::new();
    for file in files {
        let name = file
            .name
            .split_once("_2025")
            .ok_or_else(|| invalid("Unexpected soil export name"))?
            .0;
        let (end, count) = match name {
            "Medina" => (2500, 188),
            "Elba-Harrington" => (2499, 210),
            "Elliott_IHSS" => (2500, 257),
            "Las_Palmas" => (2500, 116),
            _ => return Err(invalid("Unknown Philpot soil group")),
        };
        let rows = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(file.bytes.as_slice())
            .records()
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(invalid)?;
        validate(
            rows.first()
                .is_some_and(|row| row.iter().any(|field| field == "Reflectance")),
            "Expected Philpot reflectance export",
        )?;
        let header = rows
            .iter()
            .position(|row| row.get(0) == Some("Wavelength (nm)"))
            .ok_or_else(|| invalid("Missing Philpot wavelength row"))?;
        let mass = rows
            .iter()
            .find(|row| row.get(0) == Some("weight (gm)"))
            .ok_or_else(|| invalid("Missing Philpot mass row"))?;
        let axis: Vec<_> = (350..=end).map(f64::from).collect();
        let signals = rows
            .get(header + 1..header + 1 + axis.len())
            .ok_or_else(|| invalid("Incomplete Philpot grid"))?;
        for (row, &coordinate) in signals.iter().zip(&axis) {
            validate(
                finite(row.get(0).unwrap_or_default())? == coordinate,
                "Unexpected Philpot coordinate",
            )?;
        }
        let columns: Vec<_> = rows[header]
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(index, key)| (!key.is_empty()).then_some(index))
            .collect();
        validate(columns.len() == count, "Unexpected Philpot spectrum count")?;
        for index in columns {
            let mut weight = String::new();
            if matches!(name, "Medina" | "Elliott_IHSS")
                && !(name == "Elliott_IHSS" && matches!(index, 1 | 2))
            {
                let value = mass.get(index).unwrap_or_default();
                if !value.is_empty() {
                    let grams = finite(value)?;
                    validate(grams > 300. && grams < 500., "Unexpected Philpot soil mass")?;
                    weight = grams.to_string();
                }
            }
            let x = signals
                .iter()
                .map(|row| match row.get(index) {
                    Some("") => Ok(f64::NAN),
                    Some(value) => finite(value),
                    None => Err(invalid("Missing Philpot spectral column")),
                })
                .collect::<Result<Vec<_>>>()?;
            grids.push(
                axis.clone(),
                Row {
                    x,
                    fields: vec![
                        format!("{name}-{index}"),
                        name.into(),
                        (index + 1).to_string(),
                        weight,
                    ],
                },
            );
        }
    }
    grids.blocks(
        "soil",
        &["observation_id", "sample_id", "source_column"],
        &["total_mass_g"],
    )
}

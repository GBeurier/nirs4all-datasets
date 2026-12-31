// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original-source projections for food measurements and kit releases.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;

use nirs4all_formats::{decode_xlsx_cells, open_bytes, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::{
    frame::{Cell, Column, Frame},
    join::join_tables,
    loaders::read_delimited_records,
};
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

type Row = Vec<String>;
type SpectralRow = (String, Row, Row);
type Index = BTreeMap<String, usize>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "camel_meat_adulteration_atr"
            | "granada_olive_blends_ir_raman"
            | "milk_impurities_photodiodes"
            | "naturally_aged_oils_ir_raman"
            | "plant_milk_austria_croatia_ir"
            | "venus_golden_bagged_apples_nir"
            | "zhu_fruit_multiband"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "camel_meat_adulteration_atr" => camel(files, descriptor),
        "granada_olive_blends_ir_raman" => granada(files, descriptor),
        "milk_impurities_photodiodes" => diodes(files, descriptor),
        "naturally_aged_oils_ir_raman" => oils(files, descriptor),
        "plant_milk_austria_croatia_ir" => drinks(files, descriptor),
        "venus_golden_bagged_apples_nir" => apples(files, descriptor),
        "zhu_fruit_multiband" => fruit(files, descriptor),
        _ => Err(invalid(format!("Missing crop recipe for {id}"))),
    }
}

fn csv(bytes: &[u8], delimiter: char, header: bool) -> Result<Vec<Row>> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn gets(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, index: &Index, name: &str) -> Result<Vec<u8>> {
    member(
        zip,
        *index
            .get(name)
            .ok_or_else(|| invalid(format!("Missing original member {name:?}")))?,
    )
}

fn label(row: &Row, index: &[usize]) -> Row {
    index.iter().map(|&col| row[col].clone()).collect()
}
fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}
fn absent(v: &str) -> bool {
    matches!(v.trim(), "" | "NA" | "N/A" | "nan" | "NaN")
}
fn axis_bits(row: &[String]) -> Result<Vec<u64>> {
    row.iter().map(|v| number(v).map(f64::to_bits)).collect()
}

fn add(
    projection: &mut Projection,
    descriptor: &Value,
    source: &str,
    axis: &[String],
    rows: Vec<SpectralRow>,
) -> Result<()> {
    projection.add(descriptor, source, axis, "", rows, Ok)
}

struct Table {
    header: Row,
    rows: Vec<Row>,
}

impl Table {
    fn new(grid: Vec<Row>) -> Result<Self> {
        let (header, rows) = table(&grid)?;
        Ok(Self {
            header: header.clone(),
            rows: rows.to_vec(),
        })
    }
    fn positions(&self, names: &[&str]) -> Result<Vec<usize>> {
        fields(&self.header, names)
    }
    fn column(&self, name: &str) -> Result<usize> {
        Ok(self.positions(&[name])?[0])
    }
    fn rename(&mut self, old: &str, new: &str) -> Result<()> {
        let at = self.column(old)?;
        self.header[at] = new.into();
        Ok(())
    }
    fn frame(&self) -> Frame {
        Frame::from_columns(
            self.header
                .iter()
                .enumerate()
                .map(|(index, name)| {
                    Column::text(
                        name,
                        self.rows.iter().map(move |row| Some(row[index].clone())),
                    )
                })
                .collect(),
            "",
        )
    }
}

fn joined(left: &Table, right: &Table, keys: &[&str], cardinality: Cardinality) -> Result<Table> {
    for input in [left, right] {
        let positions = input.positions(keys)?;
        require(
            input
                .rows
                .iter()
                .all(|row| positions.iter().all(|&at| !absent(&row[at]))),
            "Missing original lookup key",
        )?;
    }
    let left_frame = left.frame();
    let right_frame = right.frame();
    let key = strings(keys);
    let left_ids = left_frame.join_key_tuples(&key);
    let right_ids = right_frame.join_key_tuples(&key);
    require(
        left_ids.iter().collect::<HashSet<_>>() == right_ids.iter().collect::<HashSet<_>>()
            && !left_ids.iter().chain(&right_ids).any(Option::is_none),
        "Original lookup keys are missing or differ",
    )?;
    let (result, _) = join_tables(
        &left_frame,
        &right_frame,
        &key,
        &key,
        cardinality,
        Coverage::Complete,
        "spectra",
        "reference",
    )
    .map_err(invalid)?;
    let header = result.column_names();
    let rows = (0..result.n_rows)
        .map(|row| {
            result
                .columns
                .iter()
                .map(|col| match &col.values[row] {
                    Cell::Str(text) => Ok(text.clone()),
                    Cell::Na => Ok(String::new()),
                    _ => Err(invalid("Unexpected joined cell type")),
                })
                .collect()
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Table { header, rows })
}

fn fruit(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "data.zip")?.bytes)?;
    let names = members(&mut zip, |name| name.ends_with(".csv"))?;
    require(names.len() == 320, "Unexpected fruit recording count")?;
    let pattern = Regex::new(r"^data/(file_19700101_\d+_(\d+)_(\d+))\.csv$").map_err(invalid)?;
    let mut rows = Vec::new();
    let mut counts = HashMap::<_, usize>::new();
    for (name, index) in names {
        let fields = pattern
            .captures(&name)
            .ok_or_else(|| invalid("Unexpected original fruit recording name"))?;
        let data = csv(&member(&mut zip, index)?, ',', false)?;
        *counts.entry(data.len()).or_default() += 1;
        for (row, signal) in data.into_iter().enumerate() {
            rows.push((
                format!("{}:{}", &fields[1], row + 1),
                signal,
                vec![
                    fields[1].into(),
                    fields[2].into(),
                    fields[3].into(),
                    (row + 1).to_string(),
                ],
            ));
        }
    }
    require(
        counts == HashMap::from([(13, 108), (25, 106), (5, 102), (2, 4)]),
        "Unexpected fruit recording lengths",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["recording", "code_a", "code_b", "file_row"]),
    )?;
    add(
        &mut projection,
        descriptor,
        "Fruit sensor",
        &(1..=18).map(|n| n.to_string()).collect::<Row>(),
        rows,
    )?;
    projection.finish()
}

fn granada(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let input = file(files, "Data_set_FTIR_Raman.rar")?;
    let mut rar = rar_reader::Archive::new(Cursor::new(&input.bytes)).map_err(invalid)?;
    let names = rar
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.is_file())
        .map(|(index, entry)| Ok((entry.sanitized_path().map_err(invalid)?, index)))
        .collect::<Result<Index>>()?;
    require(names.len() == 4, "Unexpected oil blend workbook inventory")?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "native_label",
            "file_row",
            "study",
            "design_group",
            "repeat_suffix",
        ]),
    )?;
    let validation = [
        "68", "17.5", "93", "44", "5", "68", "70", "31", "52", "25", "90", "40",
    ];
    let valid = Regex::new(r"^EVA1EVA\d{3}$").map_err(invalid)?;
    let calibr = Regex::new(r"^OLI[024689]OLI\d{3}$").map_err(invalid)?;
    for (mode, tab, count, width) in [
        ("FTIR", "Sheet1", [438, 81], 7157),
        ("Raman", "Hoja1", [144, 30], 3001),
    ] {
        let mut endpoints = Vec::new();
        for (position, study) in ["Classification", "Quantification"].into_iter().enumerate() {
            let name = format!("Data_set_FTIR_Raman/{mode}/{mode}_spectra_{study} Study.xlsx");
            let index = names
                .get(&name)
                .ok_or_else(|| invalid(format!("Missing original {name}")))?;
            let grid = sheet(
                &BrowserFile {
                    name,
                    bytes: rar.extract_to_vec(*index).map_err(invalid)?,
                },
                Some(tab),
                Some((count[position] + 1, width + 1)),
            )?;
            let axis = &grid[0][1..];
            let bounds = vec![number(&axis[0])?, number(axis.last().unwrap())?];
            if position == 0 {
                endpoints = bounds;
            } else {
                require(endpoints == bounds, "Oil study wavelength bounds differ")?;
            }
            let source = format!("{mode} {study}");
            let mut cases = HashMap::new();
            let mut levels = HashMap::new();
            let mut seen = HashSet::new();
            let mut duplicates = Vec::new();
            let mut rows = Vec::new();
            for (index, row) in grid[1..].iter().enumerate() {
                let native = &row[0];
                require(!absent(native), "Missing original oil blend label")?;
                let id = format!("{source}:{}", index + 2);
                let (mut sample, mut design, mut repeat, mut fraction) =
                    (String::new(), String::new(), String::new(), String::new());
                if position == 1 {
                    if valid.is_match(native) {
                        let end = if mode == "FTIR" { 9 } else { 10 };
                        let blend = native[7..end].parse::<usize>().map_err(invalid)?;
                        fraction = validation
                            .get(blend.wrapping_sub(1))
                            .ok_or_else(|| invalid("Unknown validation blend"))?
                            .to_string();
                        *cases.entry(blend).or_insert(0) += 1;
                        sample = format!("validation:{blend}");
                        design = "validation".into();
                    } else {
                        require(calibr.is_match(native), "Unknown oil calibration label")?;
                        let level = native.as_bytes()[3];
                        fraction = match level {
                            b'0' => "0",
                            b'2' => "20",
                            b'4' => "40",
                            b'6' => "60",
                            b'8' => "80",
                            _ => "",
                        }
                        .into();
                        *levels.entry(level).or_insert(0) += 1;
                        design = "calibration".into();
                    }
                    if mode == "FTIR" {
                        repeat = native[native.len() - 1..].into();
                        if !seen.insert(native) {
                            duplicates.push(native.as_str());
                        }
                    }
                }
                rows.push((
                    id,
                    row[1..].to_vec(),
                    vec![
                        sample,
                        native.clone(),
                        (index + 2).to_string(),
                        study.into(),
                        design,
                        repeat,
                        fraction,
                    ],
                ));
            }
            if position == 1 {
                let repeat = if mode == "FTIR" { 3 } else { 1 };
                let expected_levels = if mode == "FTIR" {
                    b"02468".as_slice()
                } else {
                    b"024689".as_slice()
                };
                require(
                    cases
                        == (1..=12)
                            .map(|index| (index, repeat))
                            .collect::<HashMap<_, _>>()
                        && levels
                            == expected_levels
                                .iter()
                                .map(|&v| (v, 3 * repeat))
                                .collect::<HashMap<_, _>>()
                        && (mode != "FTIR" || duplicates == ["OLI8OLI023"]),
                    "Unexpected oil blend design",
                )?;
            }
            add(&mut projection, descriptor, &source, axis, rows)?;
        }
    }
    projection.finish()
}

fn diodes(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut frames = BTreeMap::new();
    for file in files {
        let data = csv(&file.bytes, ',', true)?;
        let (header, rows) = table(&data)?;
        require(
            header.len() >= 12
                && header[3..11]
                    .iter()
                    .enumerate()
                    .all(|(i, name)| name.trim() == format!("Diode {}", i + 1)),
            "Unexpected photodiode acquisition header",
        )?;
        let data = rows
            .iter()
            .map(|row| {
                row[..12]
                    .iter()
                    .map(|v| v.trim_start().to_owned())
                    .collect::<Row>()
            })
            .collect::<Vec<_>>();
        frames.insert(file.name.as_str(), data);
    }
    let aggregate = frames
        .remove("final-01.csv")
        .ok_or_else(|| invalid("Missing photodiode aggregate"))?;
    let duplicate = frames
        .remove("final-solid-samples.csv")
        .ok_or_else(|| invalid("Missing duplicate photodiode aggregate"))?;
    let occurrences = |rows: &[Row]| {
        let mut counts = HashMap::new();
        for row in rows {
            *counts.entry(row.clone()).or_insert(0) += 1;
        }
        counts
    };
    require(
        aggregate.len() == 23279 && occurrences(&aggregate) == occurrences(&duplicate),
        "Photodiode aggregate files disagree",
    )?;
    let mut aggregate_keys = HashMap::<Vec<String>, usize>::new();
    for row in &aggregate {
        *aggregate_keys.entry(row[..11].to_vec()).or_default() += 1;
    }
    let mut overlap = 0;
    let mut projection = Projection::new(
        descriptor,
        strings(&["time", "integration", "current", "recording"]),
    )?;
    let axis = (1..=8).map(|i| i.to_string()).collect::<Row>();
    for phase in ["solid", "liquid"] {
        let mut rows = Vec::new();
        let mut observed = 0;
        for (name, data) in &frames {
            if name.contains("labelled") || name.contains("liquid") != (phase == "liquid") {
                continue;
            }
            let recording = name
                .strip_suffix(".csv")
                .ok_or_else(|| invalid("Unexpected photodiode recording name"))?;
            let membership = if phase == "solid" {
                let source = frames
                    .get(format!("{recording}-labelled.csv").as_str())
                    .ok_or_else(|| invalid("Missing original purity labels"))?;
                let classes = source
                    .iter()
                    .map(|row| row[11].trim())
                    .collect::<HashSet<_>>();
                require(
                    classes.len() == 1
                        && classes
                            .iter()
                            .all(|class| matches!(*class, "Pure" | "Impure")),
                    "Conflicting purity classes in original recording",
                )?;
                let mut labels = HashMap::new();
                for row in source {
                    require(
                        labels.insert(&row[..11], row[11].trim()).is_none(),
                        "Duplicate purity reference key",
                    )?;
                }
                labels
            } else {
                HashMap::new()
            };
            let mut times = HashSet::new();
            let mut local_overlap = HashMap::<&[String], usize>::new();
            for row in data {
                require(
                    times.insert(&row[0]) && row[1] == "8mS" && row[2] == "80nA",
                    "Photodiode acquisition identity or settings disagree",
                )?;
                *local_overlap.entry(&row[..11]).or_default() += 1;
                let purity = membership.get(&row[..11]).copied().unwrap_or_default();
                observed += usize::from(!purity.is_empty());
                rows.push((
                    format!("{recording}:{}", row[0]),
                    row[3..11].to_vec(),
                    vec![
                        row[0].clone(),
                        row[1].clone(),
                        row[2].clone(),
                        recording.into(),
                        purity.into(),
                    ],
                ));
            }
            overlap += local_overlap
                .iter()
                .map(|(key, n)| (*n).min(aggregate_keys.get(*key).copied().unwrap_or_default()))
                .sum::<usize>();
        }
        require(
            if phase == "solid" {
                rows.len() == 23777 && observed == 23776
            } else {
                rows.len() == 19143
            },
            "Unexpected photodiode reference coverage",
        )?;
        add(&mut projection, descriptor, phase, &axis, rows)?;
    }
    require(overlap == 23276, "Photodiode aggregate overlap differs")?;
    projection.finish()
}

fn xlsx_table(file: &BrowserFile, name: &str) -> Result<Table> {
    let decoded = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    let source = decoded
        .sheets
        .into_iter()
        .find(|sheet| sheet.name == name)
        .ok_or_else(|| invalid("Missing selected crop worksheet"))?;
    let size = source
        .used_extent
        .ok_or_else(|| invalid("Empty crop worksheet"))?;
    let mut grid = vec![vec![String::new(); size.width as usize]; size.height as usize];
    for cell in source.cells {
        let token = match cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(v)
            | XlsxCellValue::IntegerLexeme { token: v }
            | XlsxCellValue::Float64 { token: v, .. } => v,
            XlsxCellValue::Date {
                rendered: Some(date),
                ..
            } => date,
            _ => return Err(invalid("Unexpected crop worksheet cell")),
        };
        let (r, c) = cell.position;
        grid[r as usize][c as usize] = token;
    }
    Table::new(grid)
}

fn drinks(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let reference = xlsx_table(file(files, "Meta.xlsx")?, "thawed")?;
    require(
        reference.header.iter().map(String::as_str).eq([
            "Sample_ID",
            "Typ",
            "Country",
            "Product",
            "expiry date",
            "batch number",
            "kcal/100 mL",
        ]),
        "Unexpected drink reference table columns",
    )?;
    require(
        reference
            .rows
            .iter()
            .filter(|row| row[2] == "Austria")
            .count()
            == 116
            && reference
                .rows
                .iter()
                .filter(|row| row[2] == "Croatia")
                .count()
                == 38,
        "Unexpected beverage campaign population",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "native_label",
            "country",
            "product",
            "expiry_date",
            "batch_number",
            "energy",
            "campaign_year",
            "replicate_order",
        ]),
    )?;
    for (mode, separator) in [("MIR", ';'), ("NIR", ',')] {
        let mut data = csv(
            &file(files, &format!("{mode}_spectra.csv"))?.bytes,
            separator,
            false,
        )?;
        while data.last().is_some_and(|row| row.iter().all(|v| absent(v))) {
            data.pop();
        }
        require(data.len() > 2, "Missing beverage spectral data")?;
        let width = data
            .iter()
            .map(Vec::len)
            .max()
            .ok_or_else(|| invalid("Missing beverage spectral columns"))?;
        for row in &mut data {
            row.resize(width, String::new());
        }
        let active = (0..width)
            .filter(|&col| data.iter().any(|row| !absent(&row[col])))
            .collect::<Vec<_>>();
        require(
            data[1][0] == "Wavenumbers [1/cm]"
                && active[1..]
                    .iter()
                    .all(|&col| data[1][col].eq_ignore_ascii_case("absorbance")),
            "Unexpected beverage spectral headings",
        )?;
        let mut lookup = Table {
            header: strings(&["sample_id"]),
            rows: Vec::new(),
        };
        for &col in &active[1..] {
            let name = &data[0][col];
            lookup.rows.push(vec![if mode == "MIR" {
                name.strip_suffix('T').unwrap_or(name).into()
            } else {
                name.clone()
            }]);
        }
        let expected = Table {
            header: strings(&[
                "sample_id",
                "product_type",
                "country",
                "product",
                "expiry_date",
                "batch_number",
                "energy",
            ]),
            rows: reference
                .rows
                .iter()
                .filter(|row| row[0] != "AO_000" && (row[2] == "Austria" || mode == "MIR"))
                .cloned()
                .collect(),
        };
        let joined = joined(&lookup, &expected, &["sample_id"], Cardinality::ManyToOne)?;
        let mut repeats = HashMap::<&str, usize>::new();
        let mut rows = Vec::new();
        for (&col, metadata) in active[1..].iter().zip(&joined.rows) {
            let sample = metadata[0].as_str();
            let replicate = repeats.entry(sample).or_default();
            *replicate += 1;
            let year = if metadata[2] == "Austria" {
                "2025"
            } else {
                "2024"
            };
            let mut labels = vec![sample.into(), data[0][col].clone()];
            labels.extend_from_slice(&metadata[2..]);
            labels.extend([year.into(), replicate.to_string(), metadata[1].clone()]);
            rows.push((
                format!("{mode}:{sample}:{replicate}"),
                column(&data[2..], col),
                labels,
            ));
        }
        require(
            repeats.values().all(|count| *count == 3),
            "Missing beverage triplicate",
        )?;
        add(
            &mut projection,
            descriptor,
            mode,
            &column(&data[2..], 0),
            rows,
        )?;
    }
    projection.finish()
}

fn oils(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let classes = Table::new(csv(&file(files, "OilClassKey.csv")?.bytes, ',', true)?)?;
    let class_columns = classes.positions(&["Class Number", "Class Name"])?;
    let dictionary = classes
        .rows
        .iter()
        .map(|row| (&row[class_columns[0]], &row[class_columns[1]]))
        .collect::<HashMap<_, _>>();
    require(
        dictionary.len() == 19 && (1..=19).all(|n| dictionary.contains_key(&n.to_string())),
        "Unexpected oil class catalogue",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "Class",
            "file_row",
            "collection",
            "collection_year",
            "path_mm",
            "replicate_order",
            "class_name_key",
            "EVOO",
            "Almond",
            "Canola",
            "Corn",
        ]),
    )?;
    let mut collections = HashMap::<&str, Vec<Row>>::new();
    for (name, expected) in [
        ("NIR8mm1A", 100),
        ("NIR24mm1A", 300),
        ("MIR1A", 100),
        ("Raman1A", 100),
        ("NIR2mm1B", 100),
        ("NIR24mm1B", 100),
        ("Raman2", 215),
        ("ATRPure3", 356),
        ("ATRAdulteration3", 120),
    ] {
        let data = csv(&file(files, &format!("{name}.csv"))?.bytes, ',', true)?;
        let (head, data) = table(&data)?;
        let fields: &[&str] = match name {
            "ATRPure3" => &["Class"],
            "ATRAdulteration3" => &["EVOO", "Almond", "Canola", "Corn"],
            _ => &["Class", "PeroxideValue"],
        };
        require(
            head.get(..fields.len())
                .is_some_and(|prefix| prefix.iter().map(String::as_str).eq(fields.iter().copied()))
                && data.len() == expected,
            "Unexpected aged oil matrix labels or count",
        )?;
        let collection = if name.ends_with("1A") {
            "1A"
        } else if name.ends_with("1B") {
            "1B"
        } else if name.ends_with('2') {
            "2"
        } else {
            "3"
        };
        let year = match collection {
            "1A" | "2" => "2016",
            "1B" => "2019",
            _ => "2020",
        };
        let path = if let Some(spec) = name.strip_prefix("NIR") {
            spec.split_once("mm").map_or("", |(length, _)| length)
        } else if name == "MIR1A" {
            "0.05"
        } else {
            ""
        };
        if matches!(collection, "1A" | "1B") {
            let keys = data.iter().map(|row| row[..2].to_vec()).collect::<Vec<_>>();
            let comparable = collections
                .entry(collection)
                .or_insert_with(|| keys.clone());
            let duplicates = if name == "NIR24mm1A" { 3 } else { 1 };
            require(
                keys.iter().eq(comparable
                    .iter()
                    .flat_map(|key| std::iter::repeat_n(key, duplicates))),
                "Oil reference order does not match the repeated acquisition evidence",
            )?;
        }
        let mut runs = HashMap::<Vec<String>, usize>::new();
        let mut rows = Vec::new();
        let mut missing = Vec::new();
        for (index, row) in data.iter().enumerate() {
            let order = index + 2;
            let spectrum = row[fields.len()..]
                .iter()
                .map(|v| if absent(v) { String::new() } else { v.clone() })
                .collect::<Row>();
            if spectrum.iter().all(String::is_empty) {
                missing.push(order);
                continue;
            }
            let pure = fields[0] == "Class";
            let class = if pure { row[0].clone() } else { String::new() };
            let class_name = if pure && (collection == "3" || number(&class)? < 4.0) {
                dictionary
                    .get(&class)
                    .map_or_else(String::new, |v| (*v).clone())
            } else {
                String::new()
            };
            let replicate = if collection == "1A" {
                let repeat = runs.entry(row[..2].to_vec()).or_default();
                *repeat += 1;
                repeat.to_string()
            } else {
                String::new()
            };
            let peroxide = if fields.len() == 2 && !absent(&row[1]) {
                require(number(&row[1])? > 0.0, "Invalid oil peroxide reference")?;
                row[1].clone()
            } else {
                String::new()
            };
            let mut labels = vec![
                class,
                order.to_string(),
                collection.into(),
                year.into(),
                path.into(),
                replicate,
                class_name,
            ];
            if pure {
                labels.extend(vec![String::new(); 4]);
            } else {
                let fractions = row[..4]
                    .iter()
                    .map(|v| number(v))
                    .collect::<Result<Vec<_>>>()?;
                require(
                    fractions.iter().sum::<f64>() == 100.0
                        && fractions[1..].iter().filter(|&&v| v > 0.0).count() == 1,
                    "Invalid oil blend labels",
                )?;
                labels.extend_from_slice(&row[..4]);
            }
            labels.push(peroxide);
            rows.push((format!("{name}:{order}"), spectrum, labels));
        }
        let expected_missing: &[usize] = match name {
            "NIR24mm1A" => &[78, 79],
            "Raman1A" => &[76],
            _ => &[],
        };
        require(
            missing == expected_missing,
            "Unexpected entirely missing oil spectrum",
        )?;
        add(
            &mut projection,
            descriptor,
            name,
            &head[fields.len()..],
            rows,
        )?;
    }
    projection.finish()
}

fn archive_table(
    zip: &mut zip::ZipArchive<Cursor<&[u8]>>,
    index: &Index,
    name: &str,
) -> Result<Table> {
    Table::new(csv(&gets(zip, index, name)?, ',', true)?)
}

fn camel(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "Raw_spectra_Mendeley.zip")?.bytes)?;
    let selected = members(&mut zip, |name| !name.ends_with('/'))?;
    let mut scans = archive_table(&mut zip, &selected, "prepared_sample_manifest.csv")?;
    scans.rename("preparation_id", "sample_id")?;
    let batches = archive_table(&mut zip, &selected, "spectra/revision_sample_manifest.csv")?;
    let classes = archive_table(&mut zip, &selected, "class_labels.csv")?;
    let mut exports = archive_table(&mut zip, &selected, "spectra/original_export_manifest.csv")?;
    let package = exports.column("package_file")?;
    require(
        exports.rows.len() == 2248
            && batches.rows.len() == 749
            && exports
                .rows
                .iter()
                .map(|row| &row[package])
                .collect::<HashSet<_>>()
                == selected
                    .keys()
                    .filter(|name| name.ends_with(".CSV"))
                    .collect::<HashSet<_>>(),
        "Unexpected camel export inventory",
    )?;
    exports.header.push("file_name".into());
    for row in &mut exports.rows {
        let name = row[package]
            .rsplit('/')
            .next()
            .unwrap_or(&row[package])
            .to_owned();
        row.push(name);
    }
    let measurements = joined(
        &exports,
        &scans,
        &["sample_id", "file_name"],
        Cardinality::OneToOne,
    )?;
    let measurements = joined(
        &measurements,
        &batches,
        &["sample_id", "ratio", "split", "validation_fold"],
        Cardinality::ManyToOne,
    )?;
    let measurements = joined(
        &measurements,
        &classes,
        &["class_id"],
        Cardinality::ManyToOne,
    )?;
    let columns = measurements.positions(&[
        "sample_id",
        "file_name",
        "package_file",
        "size_bytes",
        "sha256",
        "validation_fold",
        "adulterant",
        "sample_number",
        "measurement_number",
        "class_id",
        "scans",
        "split",
        "ratio",
        "class_label",
    ])?;
    let mut lookup = HashMap::<(&str, &str), Vec<(&str, &str)>>::new();
    let mut counts = HashMap::new();
    for row in &measurements.rows {
        let values = label(row, &columns);
        let ratio = number(&values[12])?;
        require(
            (0.0..=1.0).contains(&ratio)
                && values[13]
                    == if ratio > 0.0 {
                        &values[6]
                    } else {
                        "Pure_Camel"
                    },
            "Camel label disagrees with adulterant and ratio",
        )?;
        lookup
            .entry((&row[columns[0]], &row[columns[8]]))
            .or_default()
            .push((&row[columns[1]], &row[columns[4]]));
        *counts.entry(&row[columns[0]]).or_insert(0_u32) += 1;
    }
    let repeats = lookup
        .values()
        .filter(|rows| rows.len() > 1)
        .collect::<Vec<_>>();
    require(
        repeats.len() == 1
            && repeats[0].len() == 2
            && repeats[0].iter().map(|row| row.0).collect::<HashSet<_>>()
                == HashSet::from(["J50-17-3.CSV", "J50-17-3-1.CSV"])
            && repeats[0][0].1 != repeats[0][1].1,
        "Unexpected repeated camel measurement identifier",
    )?;
    let mut groups = Vec::<(Row, Vec<u64>, Vec<SpectralRow>)>::new();
    let mut samples = HashSet::new();
    for row in &measurements.rows {
        let values = label(row, &columns);
        let [sample, name, member_name, size, digest, fold, adulterant, sample_number, measurement, class, scans, split, ratio, class_label] =
            values.as_slice()
        else {
            return Err(invalid("Missing camel joined metadata"));
        };
        require(
            scans.parse::<u32>().ok() == counts.get(&row[columns[0]]).copied(),
            "Camel scan count disagrees with preparation manifest",
        )?;
        let raw = gets(&mut zip, &selected, member_name)?;
        require(
            size.parse::<usize>().ok() == Some(raw.len()) && sha256_hex_bytes(&raw) == *digest,
            "Camel export bytes disagree with the upstream manifest",
        )?;
        let grid = csv(&raw, ',', false)?;
        require(
            grid.iter().all(|row| row.len() == 2),
            "Expected camel XY export",
        )?;
        let axis = column(&grid, 0);
        let bits = axis_bits(&axis)?;
        let index = groups
            .iter()
            .position(|(_, other, _)| *other == bits)
            .unwrap_or_else(|| {
                groups.push((axis, bits, Vec::new()));
                groups.len() - 1
            });
        let sample = sample.rsplit("::").next().unwrap_or(sample);
        samples.insert(sample.to_owned());
        groups[index].2.push((
            format!("{sample}:{name}"),
            column(&grid, 1),
            vec![
                sample.into(),
                fold.clone(),
                name.clone(),
                adulterant.clone(),
                sample_number.clone(),
                measurement.clone(),
                class.clone(),
                scans.clone(),
                split.clone(),
                ratio.clone(),
                class_label.clone(),
            ],
        ));
    }
    require(
        samples.len() == 749 && groups.len() == 4,
        "Camel preparations or axes disagree with declared source",
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "validation_fold",
            "file_name",
            "adulterant",
            "sample_number",
            "measurement_number",
            "class_id",
            "scans",
            "split_original",
        ]),
    )?;
    for (index, (mut axis, coordinates, rows)) in groups.into_iter().enumerate() {
        if index == 2 {
            require(
                rows.len() == 10
                    && coordinates.iter().collect::<HashSet<_>>().len() == 901
                    && coordinates
                        .windows(2)
                        .all(|p| f64::from_bits(p[0]) <= f64::from_bits(p[1])),
                "Unexpected rounded camel coordinates",
            )?;
            axis = (1..=axis.len()).map(|i| i.to_string()).collect();
        }
        add(
            &mut projection,
            descriptor,
            &format!("ATR grid {}", index + 1),
            &axis,
            rows,
        )?;
    }
    projection.finish()
}

fn apples(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "Mendeley_Data_Venus_Golden_NIR_20261117.zip")?.bytes)?;
    let selected = members(&mut zip, |name| !name.ends_with('/'))?;
    let raw = archive_table(&mut zip, &selected, "data/raw_reference_measurements.csv")?;
    let processed = archive_table(&mut zip, &selected, "data/processed/apple_reference.csv")?;
    let raw_id = raw.column("apple_id")?;
    let ref_id = processed.column("apple_id")?;
    let raw_columns =
        processed.positions(&raw.header.iter().map(String::as_str).collect::<Vec<_>>())?;
    let raw_index = raw
        .rows
        .iter()
        .map(|row| (&row[raw_id], row))
        .collect::<HashMap<_, _>>();
    require(
        raw_index.len() == 130 && processed.rows.len() == 130,
        "Unexpected raw apple reference inventory",
    )?;
    let mut mature = 0;
    let trait_indices = processed.positions(&[
        "ssc_reading_1_brix",
        "ssc_reading_2_brix",
        "ssc_mean_brix",
        "mature_class",
        "equator_L_star",
        "equator_a_star",
        "equator_b_star",
        "bottom_L_star",
        "bottom_a_star",
        "bottom_b_star",
        "mean_L_star",
        "mean_a_star",
        "mean_b_star",
    ])?;
    for row in &processed.rows {
        let originate = raw_index
            .get(&row[ref_id])
            .ok_or_else(|| invalid("Missing apple reference ID"))?;
        let matched = label(row, &raw_columns);
        require(
            matched
                .iter()
                .zip(*originate)
                .all(|(a, b)| number(a).ok() == number(b).ok()),
            "Raw and processed apple references disagree",
        )?;
        let fields = label(row, &trait_indices)
            .iter()
            .map(|v| number(v))
            .collect::<Result<Vec<_>>>()?;
        require(
            (fields[2] - (fields[0] + fields[1]) / 2.0).abs() <= 1e-12
                && fields[3] == f64::from(u8::from(fields[2] >= 15.0)),
            "Apple SSC or maturity reference disagrees",
        )?;
        mature += fields[3] as usize;
        for band in 0..3 {
            require(
                (fields[10 + band] - (fields[4 + band] + fields[7 + band]) / 2.0).abs() <= 1e-12,
                "Apple colour mean disagrees",
            )?;
        }
    }
    require(mature == 41, "Unexpected apple maturity coverage")?;
    let folds = archive_table(
        &mut zip,
        &selected,
        "results/reference/outer_fold_assignments.csv",
    )?;
    let fold_cols = folds.positions(&["apple_id", "repeat", "fold", "seed"])?;
    let mut assignments = BTreeMap::<String, [Option<String>; 5]>::new();
    for row in &folds.rows {
        let fields = label(row, &fold_cols);
        let repeat = fields[1].parse::<usize>().map_err(invalid)?;
        require(
            repeat < 5
                && fields[3].parse::<usize>().ok() == Some(42 + 1000 * repeat)
                && fields[2].parse::<u8>().is_ok_and(|fold| fold < 5),
            "Unexpected original apple fold assignment",
        )?;
        require(
            assignments.entry(fields[0].clone()).or_default()[repeat]
                .replace(fields[2].clone())
                .is_none(),
            "Duplicate original apple fold",
        )?;
    }
    let mut headers = vec!["apple_id".into()];
    headers.extend((0..5).map(|i| format!("original_fold_{i}")));
    let fold_rows = assignments
        .into_iter()
        .map(|(key, folds)| {
            let mut row = vec![key];
            for fold in folds {
                row.push(fold.ok_or_else(|| invalid("Missing original apple fold"))?);
            }
            Ok(row)
        })
        .collect::<Result<Vec<_>>>()?;
    let reference = joined(
        &processed,
        &Table {
            header: headers,
            rows: fold_rows,
        },
        &["apple_id"],
        Cardinality::OneToOne,
    )?;
    let grid = archive_table(&mut zip, &selected, "data/processed/spectral_axis.csv")?;
    let grid_cols = grid.positions(&["channel_name", "wavenumber_cm_inverse", "wavelength_nm"])?;
    let wave = column(&grid.rows, grid_cols[1]);
    for row in &grid.rows {
        require(
            (1e7 / number(&row[grid_cols[1]])? - number(&row[grid_cols[2]])?).abs() <= 1e-10,
            "Apple axis conversions disagree",
        )?;
    }
    let manifest = archive_table(&mut zip, &selected, "data/raw_spectral_manifest.csv")?;
    let manifest_cols = manifest.positions(&["apple_id", "condition", "file", "sha256"])?;
    require(
        manifest.rows.len() == 393
            && manifest
                .rows
                .iter()
                .map(|row| &row[manifest_cols[2]])
                .collect::<HashSet<_>>()
                == selected
                    .keys()
                    .filter(|name| name.ends_with(".spa"))
                    .collect::<HashSet<_>>(),
        "Apple SPA archive inventory differs",
    )?;
    let metadata = [
        "sample_id",
        "ssc_mean_brix",
        "mature_class",
        "mean_L_star",
        "mean_a_star",
        "mean_b_star",
        "original_fold_0",
        "original_fold_1",
        "original_fold_2",
        "original_fold_3",
        "original_fold_4",
        "condition",
        "spectra_date_start",
        "spectra_date_end",
        "ssc_date",
        "bag_condition",
    ];
    let targets = [
        "ssc_reading_1_brix",
        "ssc_reading_2_brix",
        "equator_L_star",
        "equator_a_star",
        "equator_b_star",
        "bottom_L_star",
        "bottom_a_star",
        "bottom_b_star",
    ];
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    let reference_columns = reference.positions(&metadata[1..11])?;
    let target_columns = reference.positions(&targets)?;
    let ref_key = reference.column("apple_id")?;
    let by_id = reference
        .rows
        .iter()
        .map(|row| (&row[ref_key], row))
        .collect::<HashMap<_, _>>();
    let expected_header = column(&grid.rows, grid_cols[0]);
    for name in [
        "through_bag_equator",
        "through_bag_bottom",
        "after_removal_equator",
        "empty_bag_spectra",
    ] {
        let data = archive_table(&mut zip, &selected, &format!("data/processed/{name}.csv"))?;
        let blanks = name == "empty_bag_spectra";
        require(
            data.header[1..] == expected_header
                && data.header[0] == if blanks { "bag_condition" } else { "apple_id" },
            "Apple processed channel order or identity differs",
        )?;
        let members = manifest
            .rows
            .iter()
            .filter(|row| {
                if blanks {
                    absent(&row[manifest_cols[0]])
                } else {
                    row[manifest_cols[1]] == name
                }
            })
            .map(|row| (&row[manifest_cols[if blanks { 1 } else { 0 }]], row))
            .collect::<HashMap<_, _>>();
        require(
            members.len() == data.rows.len()
                && data
                    .rows
                    .iter()
                    .map(|row| &row[0])
                    .collect::<HashSet<_>>()
                    .len()
                    == members.len(),
            "Ambiguous apple block identity",
        )?;
        let mut rows = Vec::new();
        for row in &data.rows {
            let key = &row[0];
            let entry = members
                .get(key)
                .ok_or_else(|| invalid("Missing original apple spectrum"))?;
            let filename = &entry[manifest_cols[2]];
            let raw = gets(&mut zip, &selected, filename)?;
            require(
                sha256_hex_bytes(&raw) == entry[manifest_cols[3]],
                "Apple SPA checksum differs",
            )?;
            let mut records = open_bytes(filename, &raw).map_err(invalid)?;
            require(records.len() == 1, "Expected one original SPA record")?;
            let signal = records
                .remove(0)
                .signals
                .remove("absorbance")
                .ok_or_else(|| invalid("Missing original apple absorbance"))?;
            require(
                signal.axis.unit == "cm-1"
                    && signal.axis.values.len() == wave.len()
                    && signal.values.len() == wave.len(),
                "Apple SPA signal dimensions differ",
            )?;
            for (recorded, expected) in signal.axis.values.iter().zip(&wave) {
                require(
                    (recorded - number(expected)?).abs() <= 1e-10,
                    "Apple SPA coordinates differ",
                )?;
            }
            for (recorded, expected) in signal.values.iter().zip(&row[1..]) {
                require(
                    *recorded == number(expected)?,
                    "Apple SPA measurements differ from processed export",
                )?;
            }
            let (id, labels) = if blanks {
                let mut labels = vec![String::new(); metadata.len() + targets.len()];
                labels[15] = key.clone();
                (format!("paper:{key}"), labels)
            } else {
                let reference = by_id
                    .get(key)
                    .ok_or_else(|| invalid("Missing original apple reference"))?;
                let sample = format!("apple:{key}");
                let mut labels = vec![sample.clone()];
                labels.extend(label(reference, &reference_columns));
                labels.extend([
                    name.into(),
                    if name.starts_with("after") {
                        "2026-10-31"
                    } else {
                        "2026-10-29"
                    }
                    .into(),
                    "2026-10-31".into(),
                    "2026-10-31".into(),
                    String::new(),
                ]);
                labels.extend(label(reference, &target_columns));
                (format!("{name}:{sample}"), labels)
            };
            rows.push((id, row[1..].to_vec(), labels));
        }
        add(&mut projection, descriptor, name, &wave, rows)?;
    }
    projection.finish()
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original-file projections for pinned food and blend workbooks.

use std::collections::{HashMap, HashSet};

use nirs4all_formats::{decode_xlsx_cells, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_simple::{file, invalid, number, require, sheet, strings, table, Projection};
use crate::{Error, Result};

const APPLE: &str = "apple_pesticide_spikes_atr";
const CHILLI: &str = "chilli_sudan_iv_atr";
const HONEY: &str = "latvia_atr_honey";
const CHICKEN: &str = "minced_chicken_quality_nir";
const COCONUT: &str = "subang_coconut_milk_ftir";
const TOMATO: &str = "tomato_taste_nir";
const TRANSFER: &str = "blend_transfer";
const GLEHNIA: &str = "glehnia_counterfeits";
const POWDER: &str = "powder_blend";

type Rows = Vec<Vec<String>>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        APPLE | CHILLI | HONEY | CHICKEN | COCONUT | TOMATO | TRANSFER | GLEHNIA | POWDER
    )
}

fn integer(value: &str) -> Result<String> {
    let value = number(value)?;
    require(value.fract() == 0.0, "Expected an original integer label")?;
    Ok(value.to_string())
}

pub(crate) fn book(file: &BrowserFile) -> Result<nirs4all_formats::DecodedWorkbook> {
    decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited()).map_err(invalid)
}

pub(crate) fn cells(sheet: &nirs4all_formats::DecodedSheet) -> Result<Rows> {
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty original sheet"))?;
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let token = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token) => token,
            XlsxCellValue::Date {
                rendered: Some(rendered),
                ..
            } => rendered,
            _ => return Err(invalid(format!("Unsupported cell in {}", sheet.name))),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = token.clone();
    }
    Ok(rows)
}

fn apple(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = sheet(file(files, "FTIRDATASET.xlsx")?, None, None)?;
    require(
        rows.len() >= 111 && rows[0].len() >= 3739,
        "Unexpected pesticide workbook shape",
    )?;
    require(
        rows[0][1870] == "VALIDATION PART" && rows[1][1] == "ppm" && rows[1][1870] == "ppm_1",
        "Unexpected pesticide workbook labels",
    )?;
    let axis = &rows[1][3..1870];
    for (calibration, validation) in axis.iter().zip(&rows[1][1872..3739]) {
        let coordinate = validation
            .split('_')
            .next()
            .unwrap_or_default()
            .replace(',', ".");
        require(
            number(calibration)? == number(&coordinate)?,
            "Validation and calibration axes differ",
        )?;
    }
    let calibration: Vec<_> = rows[2..]
        .iter()
        .map(|row| {
            row[1..1870]
                .iter()
                .map(|v| number(v))
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<_>>()?;
    let mut lookup = HashMap::new();
    let mut exact = 0;
    for (index, row) in rows[2..]
        .iter()
        .filter(|row| row[1870..3739].iter().any(|token| !token.is_empty()))
        .enumerate()
    {
        let values = row[1870..3739]
            .iter()
            .map(|v| number(v))
            .collect::<Result<Vec<_>>>()?;
        let mut matches = calibration.iter().enumerate().filter(|(_, other)| {
            values
                .iter()
                .zip(*other)
                .all(|(a, b)| (a - b).abs() <= 5.01e-6)
        });
        let (cal_row, matched) = matches
            .next()
            .ok_or_else(|| invalid("Missing validation counterpart"))?;
        require(
            matches.next().is_none() && lookup.insert(cal_row, index + 3).is_none(),
            "Ambiguous validation counterpart",
        )?;
        exact += usize::from(values.as_slice() == matched.as_slice());
    }
    require(
        lookup.len() == 33 && exact == 32,
        "Unexpected calibration/validation overlap",
    )?;
    let mut output = Projection::new(descriptor, strings(&["level_code", "also_validation_row"]))?;
    output.add(
        descriptor,
        "Apple ATR",
        axis,
        "",
        rows[2..].iter().enumerate(),
        |(row, cells)| {
            let label = lookup
                .get(&row)
                .map_or_else(|| "absent".into(), usize::to_string);
            Ok((
                format!("cal_{}", row + 3),
                cells[3..1870].to_vec(),
                vec![integer(&cells[2])?, label, cells[1].clone()],
            ))
        },
    )?;
    output.finish()
}

fn chilli(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let workbook = file(files, "FTIR_DATA_Pure_RcP_Sudan(IV)_AdulteratedRcP.xlsx")?;
    let pure_pattern = Regex::new(r"^(KT|JP|WH|UT|BM|CH|GM)([1-8])$").map_err(invalid)?;
    let spike_pattern =
        Regex::new(r"^(GM|UT|BM)Sd_(0\.[1246]|1\.0)\(([a-e]?)\)$").map_err(invalid)?;
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "native_label",
            "workbook_column",
            "reading",
            "variety_code",
            "dose_code",
            "source_suffix",
            "variety_number",
        ]),
    )?;
    let mut spike_axis = Vec::new();
    for (source, pure, start, bounds) in [
        (
            "RcP_Adulterted_with_SudanIV",
            false,
            2,
            (650.4205, 3999.4335),
        ),
        ("Pure_RcP", true, 4, (700.7395, 3699.3828)),
    ] {
        let rows = sheet(
            workbook,
            Some(source),
            Some(if pure { (1614, 57) } else { (1800, 85) }),
        )?;
        require(
            rows[usize::from(!pure)][0] == "Wavenumber"
                && rows[start - 1][1..]
                    .iter()
                    .all(|field| field == "Intensity"),
            "Unexpected chilli worksheet headings",
        )?;
        let axis: Vec<_> = rows[start..].iter().map(|row| row[0].clone()).collect();
        let grid = axis.iter().map(|v| number(v)).collect::<Result<Vec<_>>>()?;
        require(
            (grid[0], grid[grid.len() - 1]) == bounds,
            "Unexpected chilli wavelength bounds",
        )?;
        if pure {
            require(
                rows[1][0] == "cm-1" && rows[1][1..].iter().all(|x| x == "%"),
                "Missing chilli units",
            )?;
            require(
                &spike_axis[27..1637] == grid.as_slice(),
                "Chilli wavelengths disagree across common support",
            )?;
        } else {
            spike_axis = grid;
        }
        let mut counts = HashMap::new();
        out.add(descriptor, source, &axis, "", 1..rows[0].len(), |column| {
            let native = &rows[0][column];
            let reading = format!("{source}:{}", column + 1);
            let (variety, dose, suffix, variety_number) = if pure {
                let captures = pure_pattern
                    .captures(native)
                    .ok_or_else(|| invalid("Unknown pure chilli label"))?;
                let variety = captures[1].to_owned();
                let number = integer(&rows[2][column])?;
                let expected = ["KT", "JP", "WH", "UT", "BM", "CH", "GM"]
                    .iter()
                    .position(|name| *name == variety)
                    .ok_or_else(|| invalid("Unknown chilli variety"))?
                    + 1;
                require(
                    number == expected.to_string(),
                    "Conflicting chilli variety number",
                )?;
                (variety, String::new(), captures[2].to_owned(), number)
            } else {
                let captures = spike_pattern
                    .captures(native)
                    .ok_or_else(|| invalid("Unknown Sudan IV label"))?;
                *counts
                    .entry((captures[1].to_owned(), captures[2].to_owned()))
                    .or_insert(0) += 1;
                (
                    captures[1].to_owned(),
                    captures[2].to_owned(),
                    captures[3].to_owned(),
                    String::new(),
                )
            };
            let metadata = vec![
                native.clone(),
                (column + 1).to_string(),
                reading.clone(),
                variety,
                dose,
                suffix,
                variety_number,
                if pure { "pure" } else { "adulterated" }.into(),
            ];
            Ok((
                reading,
                rows[start..]
                    .iter()
                    .map(|row| row[column].clone())
                    .collect(),
                metadata,
            ))
        })?;
        require(
            pure || counts.values().all(|count| *count == 6),
            "Unexpected Sudan IV replicate groups",
        )?;
    }
    out.finish()
}

fn honey(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(
        files,
        "Characterization of Latvian honey through FTIR–ATR spectroscopy (1).csv",
    )?;
    let rows = read_delimited_records(&source.bytes, ';', true, None).map_err(invalid)?;
    let (header, data) = table(&rows)?;
    require(
        header[1..]
            .iter()
            .filter(|name| name.starts_with("Wil_"))
            .count()
            == 7,
        "Unexpected willow observations",
    )?;
    let axis: Vec<_> = data.iter().map(|row| row[0].clone()).collect();
    let mut out = Projection::new(descriptor, strings(&["column_code"]))?;
    out.add(descriptor, "Honey", &axis, "", 1..header.len(), |column| {
        let code = &header[column];
        let (flower, index) = code
            .split_once('_')
            .ok_or_else(|| invalid("Missing honey column code"))?;
        require(
            !index.is_empty() && index.bytes().all(|ch| ch.is_ascii_digit()),
            "Invalid honey column index",
        )?;
        let flower = match flower.to_ascii_lowercase().as_str() {
            "clo" => "Clover",
            "lin" => "Linden",
            "wil" => "Willow",
            "rap" => "Rapeseed",
            "buck" => "Buckwheat",
            "hea" => "Heather",
            "api" => "Apiaceae",
            "ras" => "Raspberry",
            "man" => "Manuka",
            _ => return Err(invalid("Unknown honey flower code")),
        };
        Ok((
            code.clone(),
            data.iter().map(|row| row[column].clone()).collect(),
            vec![code.clone(), flower.into()],
        ))
    })?;
    out.finish()
}

fn chicken(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::positional(
        descriptor,
        strings(&["sample_id", "ratio", "chroma", "hue", "fillet_code"]),
        &[
            "ph",
            "lightness",
            "quality",
            "redness",
            "yellowness",
            "whc",
            "texture",
        ],
    )?;
    let rows = sheet(file(files, "Dados spectra frango.xlsx")?, None, None)?;
    require(
        rows.len() == 164
            && rows[0].get(1051..).is_some_and(|headers| {
                headers
                    == [
                        "pH", "L", "Classe", "a", "b", "a/b", "CRA", "textura", "chroma", "hue",
                    ]
            }),
        "Unexpected chicken reference columns",
    )?;
    require(
        rows[160..].iter().map(|row| row[1053].as_str()).eq([
            "1 = PSE",
            "2 = normal",
            "3 = palida",
            "4 = DFD",
        ]),
        "Unexpected chicken class labels",
    )?;
    let (mut counts, mut observed, mut duplicates) =
        (HashMap::new(), HashSet::new(), HashSet::new());
    out.add(
        descriptor,
        "Minced fillets",
        &rows[0][1..1051],
        "",
        rows[1..159].iter().enumerate(),
        |(index, row)| {
            let refs = &row[1051..];
            let code = row[0].clone();
            require(!code.is_empty(), "Missing fillet code")?;
            if !observed.insert(code.clone()) {
                duplicates.insert(code.clone());
            }
            let quality = match integer(&refs[2])?.as_str() {
                "1" => "PSE",
                "2" => "normal",
                "3" => "pale",
                "4" => "DFD",
                _ => return Err(invalid("Unknown fillet class")),
            };
            *counts.entry(quality).or_insert(0) += 1;
            let mut labels = vec![
                format!("code_{code}"),
                refs[5].clone(),
                refs[8].clone(),
                refs[9].clone(),
                code,
            ];
            labels.extend([
                refs[0].clone(),
                refs[1].clone(),
                quality.into(),
                refs[3].clone(),
                refs[4].clone(),
                refs[6].clone(),
                refs[7].clone(),
            ]);
            Ok((format!("row_{}", index + 2), row[1..1051].to_vec(), labels))
        },
    )?;
    require(
        counts == HashMap::from([("pale", 86), ("normal", 41), ("PSE", 24), ("DFD", 7)])
            && duplicates == HashSet::from(["48".into(), "87".into()]),
        "Unexpected fillet classes or repeated codes",
    )?;
    out.finish()
}

fn coconut(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = sheet(
        file(files, "2. 2021_Raw Data.xlsx")?,
        Some("Raw data"),
        Some((43, 731)),
    )?;
    let (header, values) = table(&rows)?;
    require(
        header[..2] == ["Coconut milk type", "Add water (%)"],
        "Unexpected coconut milk columns",
    )?;
    let axis = &header[2..];
    let grid = axis.iter().map(|v| number(v)).collect::<Result<Vec<_>>>()?;
    require(
        (grid[0] - 2501.4232792).abs() <= 1e-7
            && (grid[728] - 4000.2184615).abs() <= 1e-7
            && grid
                .windows(2)
                .all(|v| (1e7 / v[1] - 1e7 / v[0] + 2.057501).abs() <= 2e-6),
        "Unexpected coconut milk axis",
    )?;
    let mut out = Projection::new(
        descriptor,
        strings(&["milk_type", "worksheet_row", "reading"]),
    )?;
    let mut groups = HashMap::new();
    out.add(
        descriptor,
        "Coconut milk FTIR",
        axis,
        "",
        values.iter().enumerate(),
        |(index, row)| {
            let kind = row[0].trim_end();
            let water = integer(&row[1])?;
            require(
                matches!(
                    kind,
                    "Coconut milk from traditional market" | "Instant coconut milk"
                ) && matches!(water.as_str(), "0" | "10" | "20"),
                "Unexpected coconut milk design",
            )?;
            *groups.entry((kind.to_owned(), water.clone())).or_insert(0) += 1;
            let index = index + 2;
            let reading = format!("milk:{index}");
            Ok((
                reading.clone(),
                row[2..].to_vec(),
                vec![row[0].clone(), index.to_string(), reading, water],
            ))
        },
    )?;
    require(
        groups.len() == 6 && groups.values().all(|count| *count == 7),
        "Unexpected coconut milk replicate counts",
    )?;
    out.finish()
}

fn tomato(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::positional(
        descriptor,
        strings(&["sample_id", "native_number", "source_sheet"]),
        &["ssc", "malic", "citric", "glutamic", "fructose", "glucose"],
    )?;
    let decoded = book(file(files, "Data Journal of Food Engineering 2019_Non-destructive determination of taste-related compounds in tomato using NIR.xlsx")?)?;
    let sheets = decoded
        .sheets
        .get(1..13)
        .ok_or_else(|| invalid("Missing tomato source worksheets"))?;
    let expected = [
        "Sample",
        "SSC (ºBrix)",
        "MALIC (g kg-1)",
        "CITRIC (g kg-1)",
        "GLUTAMIC (g kg-1)",
        "FRUCTOSE (g kg-1)",
        "GLUCOSE (g kg-1)",
    ];
    let mut spectra = Vec::new();
    let mut header = Vec::new();
    let mut checks = HashMap::<Vec<u64>, i32>::new();
    for (index, sheet) in sheets.iter().enumerate() {
        let rows = cells(sheet)?;
        let labels = rows
            .get(1)
            .ok_or_else(|| invalid("Missing tomato columns"))?;
        require(
            labels.len() == 181 && labels[..7] == expected,
            "Unexpected tomato assay headers",
        )?;
        if index == 0 {
            header.clone_from(labels);
        }
        require(*labels == header, "Inconsistent tomato worksheet columns")?;
        let mut ids = HashSet::new();
        for row in rows
            .into_iter()
            .skip(2)
            .filter(|row| row.iter().any(|cell| !cell.is_empty()))
        {
            require(
                !row[0].is_empty() && ids.insert(row[0].clone()),
                "Duplicate tomato sample within a worksheet",
            )?;
            let bits = row[1..]
                .iter()
                .map(|value| number(value).map(f64::to_bits))
                .collect::<Result<Vec<_>>>()?;
            if index < 10 {
                *checks.entry(bits).or_default() += 1;
                spectra.push((sheet.name.clone(), row));
            } else {
                *checks.entry(bits).or_default() -= 1;
            }
        }
    }
    require(
        checks.values().all(|count| *count == 0),
        "The combined tomato worksheets disagree with their source sheets",
    )?;
    let mut unique = HashSet::new();
    out.add(
        descriptor,
        "Tomato",
        &header[7..],
        "",
        spectra,
        |(sheet_name, row)| {
            let mut raw = Vec::with_capacity((row.len() - 7) * 8);
            for value in &row[7..] {
                raw.extend_from_slice(&number(value)?.to_le_bytes());
            }
            let hash = sha256_hex_bytes(&raw);
            let sample = format!("profile_{}", &hash[..20]);
            unique.insert(sample.clone());
            let id = format!("{sheet_name}_{}", row[0]);
            let mut labels = vec![sample, row[0].clone(), sheet_name];
            labels.extend_from_slice(&row[1..7]);
            Ok((id, row[7..].to_vec(), labels))
        },
    )?;
    require(unique.len() == 648, "Unexpected repeated tomato spectra")?;
    out.finish()
}

fn transfer(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = book(file(files, "Spectral Matrix Paper data.xlsx")?)?;
    let mut out = Projection::new(
        descriptor,
        strings(&["primary_id", "partition_name", "reported_class"]),
    )?;
    let names = [
        "calibration",
        "test",
        "development",
        "additional",
        "cm_line",
    ];
    require(
        book.sheets.len() >= names.len(),
        "Missing transfer worksheets",
    )?;
    let headings: Vec<_> = (1..=4148).map(|band| format!("Var_{band}")).collect();
    let cross = Regex::new(r"^(\d+)%").map_err(invalid)?;
    for (name, sheet) in names.into_iter().zip(book.sheets) {
        let rows = cells(&sheet)?;
        drop(sheet);
        let (header, first_col) = rows
            .iter()
            .enumerate()
            .find_map(|(index, row)| {
                row.iter()
                    .position(|v| v == "Var_1")
                    .map(|column| (index, column))
            })
            .ok_or_else(|| invalid("Missing transfer band labels"))?;
        let end = first_col + headings.len();
        require(
            rows[header].get(first_col..end) == Some(headings.as_slice())
                && header + 2 < rows.len(),
            "Unexpected transfer spectral columns",
        )?;
        let axis = &rows[header + 1][first_col..end];
        let classified = !matches!(name, "test" | "additional");
        out.add(
            descriptor,
            name,
            axis,
            "",
            rows[header + 2..]
                .iter()
                .filter(|row| row.iter().any(|cell| !cell.is_empty()))
                .enumerate(),
            |(index, row)| {
                let prefix: Vec<_> = row[..first_col]
                    .iter()
                    .filter(|field| !field.is_empty())
                    .collect();
                require(
                    prefix.len() == if classified { 2 } else { 1 }
                        && row[first_col..end].iter().all(|cell| !cell.is_empty()),
                    "Incomplete transfer study row",
                )?;
                let class = if classified { prefix[1].as_str() } else { "" };
                let level = if name == "calibration" {
                    cross
                        .captures(class)
                        .ok_or_else(|| invalid("Unknown transfer calibration class"))?[1]
                        .to_owned()
                } else {
                    String::new()
                };
                let fields = vec![prefix[0].to_owned(), name.into(), class.into(), level];
                Ok((
                    format!("{name}_{}", index + 1),
                    row[first_col..end].to_vec(),
                    fields,
                ))
            },
        )?;
    }
    out.finish()
}

fn glehnia(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = book(file(files, "raw data.xlsx")?)?;
    let sheets = book
        .sheets
        .get(..2)
        .ok_or_else(|| invalid("Missing Glehnia worksheets"))?;
    let mut axis = Vec::new();
    let mut observations = Vec::new();
    for (index, sheet) in sheets.iter().enumerate() {
        let data = cells(sheet)?;
        require(
            data[0].len() == index + 1501,
            "Unexpected botanical spectrum width",
        )?;
        for (row, cells) in data.iter().enumerate().skip(1) {
            if !cells[index]
                .parse::<f64>()
                .is_ok_and(|value| value == 10000.0)
            {
                continue;
            }
            let wavelengths = &cells[index..];
            if axis.is_empty() {
                axis = wavelengths.to_vec();
            }
            require(
                axis.iter()
                    .zip(wavelengths)
                    .all(|(left, right)| left.parse::<f64>().ok() == right.parse::<f64>().ok()),
                "Changed Glehnia spectral grid",
            )?;
            let heading = &data[row - 1][0];
            require(!heading.is_empty(), "Missing Glehnia class heading")?;
            let (taxon, set) = if index == 0 {
                ("Glehniae Radix", heading.as_str())
            } else {
                (heading.as_str(), "counterfeit")
            };
            for (offset, record) in data[row + 1..]
                .iter()
                .take_while(|row| row.iter().any(|cell| !cell.is_empty()))
                .enumerate()
            {
                let file_row = row + offset + 2;
                let id = format!("sheet{}_row{file_row}", index + 1);
                let specimen = if index == 1 {
                    integer(&record[0])?
                } else {
                    String::new()
                };
                observations.push((
                    id.clone(),
                    record[index..].to_vec(),
                    vec![id, set.into(), specimen, taxon.into()],
                ));
            }
        }
    }
    let mut out = Projection::new(
        descriptor,
        strings(&["sample_id", "original_set", "specimen_number"]),
    )?;
    out.add(descriptor, "nir", &axis, "", observations, Ok)?;
    out.finish()
}

fn powder(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let book = book(file(files, "Blending dataset.xlsx")?)?;
    let sheet = book
        .sheets
        .iter()
        .find(|sheet| sheet.name == "Sheet1")
        .ok_or_else(|| invalid("Missing blend worksheet"))?;
    let rows = cells(sheet)?;
    require(rows[0].len() >= 135, "Unexpected blend source columns")?;
    let mut design = HashSet::new();
    let mut trials = HashMap::new();
    let mut timestamps = HashSet::new();
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "trial",
            "minutes",
            "label",
            "configuration",
            "serial",
            "temperature",
            "timestamp",
            "speed_rpm",
            "batch_kg",
        ]),
    )?;
    out.add(descriptor, "nir", &rows[0][6..131], "", &rows[1..], |row| {
        let configuration = row[4].as_str();
        let (speed, batch) = match configuration {
            "X1" => ("27", "0.5"),
            "X2" => ("27", "1"),
            "X3" => ("13.5", "0.5"),
            "X4" => ("13.5", "1"),
            _ => return Err(invalid("Unknown powder blend configuration")),
        };
        let concentration = number(&row[2])?;
        let label = row[3]
            .strip_suffix('%')
            .ok_or_else(|| invalid("Missing nominal powder concentration label"))?;
        require(
            number(label)? == concentration && (10.0..=15.0).contains(&number(&row[1])?),
            "Unexpected powder blend label or process time",
        )?;
        if let Some(previous) = trials.insert(&row[0], configuration) {
            require(
                previous == configuration,
                "Conflicting powder blend trial conditions",
            )?;
        }
        require(
            !row[134].is_empty() && timestamps.insert(&row[134]),
            "Ambiguous powder blend timestamp",
        )?;
        design.insert((configuration, concentration.to_bits()));
        let mut labels = [0, 1, 3, 4, 131, 132, 134]
            .map(|column| row[column].clone())
            .to_vec();
        labels.extend(strings(&[speed, batch, &row[2]]));
        Ok((row[5].clone(), row[6..131].to_vec(), labels))
    })?;
    require(
        design.len() == 12,
        "Unexpected powder blend experiment design",
    )?;
    out.finish()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if descriptor["tier"] != "public" || descriptor["id"] != id {
        return Err(invalid("Expected the declared public dataset"));
    }
    match id {
        APPLE => apple(files, descriptor),
        CHILLI => chilli(files, descriptor),
        HONEY => honey(files, descriptor),
        CHICKEN => chicken(files, descriptor),
        COCONUT => coconut(files, descriptor),
        TOMATO => tomato(files, descriptor),
        TRANSFER => transfer(files, descriptor),
        GLEHNIA => glehnia(files, descriptor),
        POWDER => powder(files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

#[test]
fn positional_assays_refuse_swapped_numeric_targets_before_reading_the_workbook() {
    for id in [CHICKEN, TOMATO] {
        let mut descriptor = crate::browser::metadata()["datasets"][id]["descriptor"].clone();
        let missing = project(id, &[], &descriptor).unwrap_err();
        assert!(missing.to_string().contains("Missing "), "{missing}");
        let variables = descriptor["variables"].as_array_mut().unwrap();
        let positions = variables
            .iter()
            .enumerate()
            .filter(|(_, variable)| variable["role"] == "target" && variable["type"] == "numeric")
            .take(2)
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        variables.swap(positions[0], positions[1]);
        let error = project(id, &[], &descriptor).unwrap_err();
        assert!(
            error.to_string().contains("Target order mismatch"),
            "{error}"
        );
    }
}

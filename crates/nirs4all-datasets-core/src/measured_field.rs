// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native projections of published wave 4 field and materials tables.

use std::collections::{BTreeMap, HashMap, HashSet};

use nirs4all_formats::{decode_xlsx_cells, DecodedSheet, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::frame::{Column, Frame};
use nirs4all_io_core::materialize::join::join_tables;
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::{Cardinality, Coverage};
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

const ACETYL: &str = "acetylated_pine_decay";
const ASTRAGALUS: &str = "astragalus_raman_uv";
const SPHAGNUM: &str = "boreal_sphagnum_optics";
const GRAZING: &str = "grazing_invertebrates";
const HESPERIDIN: &str = "hesperidin_atr";
const ICOS: &str = "icos_understory";
const KRAFT: &str = "kraft_pulp";
const PHBV: &str = "phbv_atr";
const URBAN: &str = "urban_pe";
const WOOD: &str = "waste_wood_italy";
const WATER: &str = "water_titration_sers";

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        ACETYL
            | ASTRAGALUS
            | SPHAGNUM
            | GRAZING
            | HESPERIDIN
            | ICOS
            | KRAFT
            | PHBV
            | URBAN
            | WOOD
            | WATER
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        ACETYL => acetyl(files, descriptor),
        ASTRAGALUS => astragalus(files, descriptor),
        SPHAGNUM => sphagnum(files, descriptor),
        GRAZING => grazing(files, descriptor),
        HESPERIDIN => hesperidin(files, descriptor),
        ICOS => icos(files, descriptor),
        KRAFT => kraft(files, descriptor),
        PHBV => phbv(files, descriptor),
        URBAN => urban(files, descriptor),
        WOOD => wood(files, descriptor),
        WATER => water(files, descriptor),
        _ => Err(Error::UnknownDataset(id.to_owned())),
    }
}

fn records(file: &BrowserFile, delimiter: char, header: bool, preamble: usize) -> Result<Rows> {
    let mut bytes = file.bytes.as_slice();
    for _ in 0..preamble {
        let start = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("Missing original field-table preamble"))?
            + 1;
        bytes = &bytes[start..];
    }
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn cells(sheet: &DecodedSheet) -> Result<Rows> {
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty field worksheet"))?;
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token) => token.clone(),
            XlsxCellValue::Date {
                rendered: Some(text),
                ..
            } => text.clone(),
            _ => return Err(invalid("Unsupported original field worksheet cell")),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = value;
    }
    Ok(rows)
}

fn missing(token: &str) -> bool {
    matches!(
        token.trim(),
        "" | "-" | "NA" | "N/A" | "NaN" | "nan" | "NULL"
    )
}

fn nullable(token: &str) -> String {
    if missing(token) {
        String::new()
    } else {
        token.to_owned()
    }
}

fn integer(token: &str) -> Result<i64> {
    let value = number(token)?;
    require(
        value.fract() == 0.0 && value >= i64::MIN as f64 && value < -(i64::MIN as f64),
        "Expected an original integer code",
    )?;
    Ok(value as i64)
}

fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| nullable(&row[index])).collect()
}

fn axis(rows: &[Row], index: usize) -> Result<Vec<f64>> {
    rows.iter().map(|row| number(&row[index])).collect()
}

fn labels(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared reference variables"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing reference name"))
        })
        .collect()
}

fn numeric_eq(left: &str, right: &str) -> bool {
    left == right
        || (missing(left) && missing(right))
        || left
            .parse::<f64>()
            .ok()
            .zip(right.parse::<f64>().ok())
            .is_some_and(|(a, b)| a == b)
}

fn astragalus(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["code"]))?;
    for (name, filename, start, step, width) in [
        ("raman", "7044.txt", 100, 2, 2090),
        ("uv", "7143.txt", 200, 1, 601),
    ] {
        let records = records(file(files, filename)?, ',', true, 0)?;
        let (header, rows) = table(&records)?;
        require(
            header[0] == "Label"
                && header.len() == width + 1
                && header[1..].iter().enumerate().all(|(index, value)| {
                    value.parse::<f64>().ok() == Some(f64::from(start + step * index as i32))
                }),
            "Unexpected native astragalus axis",
        )?;
        let mut counts = [0; 4];
        projection.add(
            descriptor,
            name,
            &header[1..],
            "",
            rows.iter().enumerate(),
            |(index, row)| {
                let code = usize::try_from(integer(&row[0])?).map_err(invalid)?;
                let province = ["Inner Mongolia", "Sichuan", "Shanxi", "Gansu"]
                    .get(code)
                    .ok_or_else(|| invalid("Unknown native astragalus province code"))?;
                counts[code] += 1;
                Ok((
                    format!("{name}:{}", index + 2),
                    row[1..].to_vec(),
                    strings(&[&row[0], province]),
                ))
            },
        )?;
        require(counts == [10; 4], "Incomplete astragalus province coverage")?;
    }
    projection.finish()
}

fn grazing(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let data = records(file(files, "FTIR.csv")?, ',', true, 0)?;
    let (header, rows) = table(&data)?;
    let names = [
        "SampleName",
        "Group",
        "Block",
        "Treatment",
        "Camera",
        "Year",
    ];
    let positions = fields(&header[..6], &names)?;
    let mut groups = HashSet::new();
    let mut treatments = HashSet::new();
    let mut locations = HashSet::new();
    let metadata = [
        "SampleName",
        "Block",
        "Treatment",
        "Camera",
        "Year",
        "location_year",
    ];
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    let targets = labels(descriptor)?;
    projection.add(descriptor, "ftir", &header[6..], "", rows, |row| {
        let [id, group, block, treatment, camera, year] =
            [0, 1, 2, 3, 4, 5].map(|idx| row[positions[idx]].as_str());
        let keys = id.split('_').collect::<Vec<_>>();
        require(
            keys.get(1..4) == Some(&[treatment, camera, year]),
            "Conflicting native grazing identifiers",
        )?;
        let display = match treatment {
            "High" => "high",
            "None" => "no_livestock",
            _ => return Err(invalid("Unknown grazing treatment")),
        };
        groups.insert(group);
        treatments.insert(treatment);
        let location = format!("{block}:{display}:{camera}:{year}");
        require(
            locations.insert((location.clone(), group)),
            "Duplicate invertebrate group at a location/year",
        )?;
        let mut labels = strings(&[
            id,
            block,
            &format!("code:{treatment}"),
            camera,
            year,
            &location,
        ]);
        for target in &targets {
            labels.push(
                match *target {
                    "Group" => group,
                    "grazing" => display,
                    _ => return Err(invalid("Unexpected field grazing target")),
                }
                .into(),
            );
        }
        Ok((id.into(), row[6..].to_vec(), labels))
    })?;
    require(
        groups.len() == 8 && treatments.len() == 2,
        "Unexpected grazing trial groups",
    )?;
    projection.finish()
}

fn hesperidin(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let ccd = sheet(
        file(files, "Table 1 CCD data.xlsx")?,
        Some("CCD_data"),
        Some((29, 6)),
    )?;
    let spectra = sheet(
        file(files, "FTIR-Spectra_28_runs.xlsx")?,
        Some("FTIR-spectra_28_runs"),
        Some((1869, 85)),
    )?;
    let mut references = BTreeMap::new();
    for row in &ccd[1..] {
        let run = integer(&row[0])?;
        require(
            (1..=28).contains(&run) && references.insert(run, row[1..].to_vec()).is_none(),
            "Duplicate or missing original CCD runs",
        )?;
        for value in &row[1..] {
            number(value)?;
        }
    }
    let re = Regex::new(r"^Run([0-9]{2})_rep([1-3])$").map_err(invalid)?;
    let names = [
        "mass_g",
        "extraction_minutes",
        "extraction_ph",
        "neutralisation_ph",
        "sample_id",
    ];
    let mut projection = Projection::new(descriptor, strings(&names))?;
    let axis = column(&spectra[1..], 0);
    projection.add(descriptor, "atr", &axis, "", 1..85, |index| {
        let key = &spectra[0][index];
        let captures = re
            .captures(key)
            .ok_or_else(|| invalid("Invalid native CCD replicate key"))?;
        let run = captures[1].parse::<i64>().map_err(invalid)?;
        let reference = references
            .get(&run)
            .ok_or_else(|| invalid("Unmatched original CCD run"))?;
        let mut metadata = reference[..4].to_vec();
        metadata.push(format!("Run{run:02}"));
        metadata.push(reference[4].clone());
        Ok((key.clone(), column(&spectra[1..], index), metadata))
    })?;
    projection.finish()
}

fn phbv(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "PHBV_Fermentation_ATR-FTIR_and_HPLC_Dataset.xlsx")?;
    let book = decode_xlsx_cells(&source.bytes, &source.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["series", "u_fructose", "u_propionic_acid", "u_nh4cl"]),
    )?;
    let targets = labels(descriptor)?;
    for name in ["DA", "DB", "DC", "DD"] {
        let worksheet = book
            .sheets
            .iter()
            .find(|sheet| sheet.name == name)
            .ok_or_else(|| invalid("Missing declared PHBV preparation sheet"))?;
        let source = cells(worksheet)?;
        let expected = if name == "DA" {
            strings(&["Fructose", "Propionic Acid", "NH4Cl"])
        } else {
            strings(&[
                "Fructose",
                "u_Fructose",
                "Propionic Acid",
                "u_Propionic Acid",
                "NH4Cl",
                "u_NH4Cl",
            ])
        };
        let n = expected.len();
        require(
            source.len() > 2 && source[1].get(..n) == Some(expected.as_slice()),
            "Unexpected original PHBV assay schema",
        )?;
        let axis = &source[1][n..];
        projection.add(
            descriptor,
            &name.to_lowercase(),
            axis,
            "",
            source[2..].iter().enumerate(),
            |(index, row)| {
                let mut labels = vec![name.to_owned()];
                if n == 3 {
                    labels.extend([String::new(), String::new(), String::new()]);
                } else {
                    labels.extend([1, 3, 5].into_iter().map(|index| nullable(&row[index])));
                }
                for target in &targets {
                    let position = match *target {
                        "fructose" => 0,
                        "propionic_acid" => 1,
                        "nh4cl" => 2,
                        _ => return Err(invalid("Unknown PHBV assay field")),
                    };
                    labels.push(nullable(&row[position * (n / 3)]));
                }
                Ok((
                    format!("{name}_{}", index + 3),
                    row[n..].iter().map(|value| nullable(value)).collect(),
                    labels,
                ))
            },
        )?;
    }
    projection.finish()
}

fn urban(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["particle_label", "collection"]))?;
    for (name, filename) in [
        ("sediments", "Sediments_all_raw_FTIR_spectra.xlsx"),
        ("storm_03_06", "Storm_03_06_all_raw_FTIR_spectra.xlsx"),
        ("storm_18_10", "Storm_18_10_all_raw_FTIR_spectra.xlsx"),
        ("suspended", "Susp_solids_all_raw_FTIR_spectra.xlsx"),
    ] {
        let raw = sheet(file(files, filename)?, None, None)?;
        let (labels, rows) = raw
            .split_first()
            .ok_or_else(|| invalid("Missing native particle headers"))?;
        let axis = column(rows, 0);
        projection.add(
            descriptor,
            name,
            &axis,
            "",
            (1..labels.len()).zip(&labels[1..]),
            |(index, label)| {
                Ok((
                    format!("{name}_{}", index + 1),
                    column(rows, index),
                    strings(&[label, name]),
                ))
            },
        )?;
    }
    let uv = records(file(files, "UV_aged_films_FTIR_spectra.CSV")?, ';', true, 0)?;
    let (_, uv) = table(&uv)?;
    let mut positions = HashSet::new();
    require(
        uv.iter().any(|row| !positions.insert(&row[0])),
        "Original UV comparison table has a changed grid",
    )?;
    projection.finish()
}

fn water(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let attributes = [
        "water",
        "spectrum",
        "step_no",
        "series",
        "experiment",
        "meas_sample",
        "EDTA",
        "EBT",
        "metal",
        "nanoparticles",
        "laser",
        "power_setting",
        "integration_s",
        "averaged",
    ];
    let targets = labels(descriptor)?;
    let positions = fields(&strings(&attributes), &targets)?;
    let mut metadata: Row = attributes
        .iter()
        .filter(|name| !targets.contains(name))
        .map(|name| (*name).to_owned())
        .collect();
    metadata.push("sample_id".into());
    let mut projection = Projection::new(descriptor, metadata)?;
    let mut prior = None;
    for laser in ["638", "785"] {
        let filename = format!("MD150 to 155_Master_df_{laser}_corrected_mod_v02.csv");
        let records = records(file(files, &filename)?, ';', true, 0)?;
        let (header, rows) = table(&records)?;
        require(
            header.len() > 14 && rows.len() == 432,
            "Unexpected SERS titration table layout",
        )?;
        let mut keys = HashSet::new();
        let mut groups = HashMap::new();
        let mut references = BTreeMap::new();
        let name = format!("sers_{laser}");
        projection.add(descriptor, &name, &header[14..], "", rows, |row| {
            require(
                integer(&row[10])?.to_string() == laser
                    && keys.insert(row[1].as_str())
                    && (number(&row[8])? == 0.0) == (row[3] == "D"),
                "Conflicting laser, spectrum identity or titration blank",
            )?;
            let edta = number(&row[6])?;
            let group = format!("{}:{}", row[4], row[3]);
            let entries = groups.entry(group.clone()).or_insert_with(HashSet::new);
            require(
                entries.insert(edta.to_bits()),
                "Duplicate experimental EDTA step",
            )?;
            let key = format!("{group}:{edta:?}");
            references.insert(
                key.clone(),
                std::iter::once(0)
                    .chain(2..10)
                    .map(|index| row[index].clone())
                    .collect::<Row>(),
            );
            let mut labels: Row = row[..14]
                .iter()
                .enumerate()
                .filter(|(index, _)| !positions.contains(index))
                .map(|(_, value)| nullable(value))
                .collect();
            labels.push(key);
            labels.extend(positions.iter().map(|&index| nullable(&row[index])));
            Ok((format!("{laser}:{}", row[1]), row[14..].to_vec(), labels))
        })?;
        require(
            groups.values().all(|entries| entries.len() == 18),
            "Incomplete native titration series",
        )?;
        if let Some(first) = &prior {
            let first: &BTreeMap<String, Row> = first;
            require(
                references.keys().eq(first.keys())
                    && references
                        .values()
                        .zip(first.values())
                        .all(|(a, b)| a.iter().zip(b).all(|(a, b)| numeric_eq(a, b))),
                "Inconsistent descriptors across titration views",
            )?;
        } else {
            prior = Some(references);
        }
    }
    projection.finish()
}

fn icos(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let site_file = file(files, "Pisek_et_al_2021_BG_Table1.csv")?;
    // The pinned site dictionary is ISO-8859-1.
    let text = site_file
        .bytes
        .iter()
        .copied()
        .map(char::from)
        .collect::<String>();
    let sites = read_delimited_records(text.as_bytes(), ',', true, None).map_err(invalid)?;
    let (header, rows) = table(&sites)?;
    let fields = fields(
        header,
        &["Site Code", "Sampling date", "Spectrometer model"],
    )?;
    let mut site_lookup = HashMap::new();
    for row in rows {
        let code = row[fields[0]].to_lowercase();
        require(
            !code.trim().is_empty()
                && site_lookup
                    .insert(code, (&row[fields[1]], &row[fields[2]]))
                    .is_none(),
            "Duplicate original ICOS site key",
        )?;
    }
    let source = file(files, "Pisek_et_al_2021_BG_supp_data.xlsx")?;
    let book = decode_xlsx_cells(&source.bytes, &source.name, XlsxDecodeLimits::unlimited())
        .map_err(invalid)?;
    type SiteSeries = (Row, Vec<(String, Row, Row)>);
    let mut by_width: BTreeMap<usize, SiteSeries> = BTreeMap::new();
    require(
        book.sheets.len() == 40,
        "Unexpected number of ICOS original site sheets",
    )?;
    for sheet in &book.sheets {
        let fields = sheet.name.split_whitespace().collect::<Vec<_>>();
        let [code, date] = fields.as_slice() else {
            return Err(invalid("Invalid original ICOS site sheet key"));
        };
        let mut rows = cells(sheet)?;
        require(
            rows.len() >= 2 && rows[0].len() >= 3,
            "Missing ICOS worksheet spectral columns",
        )?;
        rows.remove(0);
        rows.retain(|row| row[..3].iter().any(|cell| !cell.trim().is_empty()));
        let axis = column(&rows, 0);
        let values = column(&rows, 1);
        let (table_date, device) = site_lookup
            .get(&code.to_lowercase())
            .map_or(("", ""), |(date, device)| (date.as_str(), device.as_str()));
        let group = by_width
            .entry(axis.len())
            .or_insert_with(|| (axis.clone(), Vec::new()));
        require(
            group.0.iter().zip(&axis).all(|(a, b)| numeric_eq(a, b)),
            "Distinct ICOS axes have the same declared width",
        )?;
        group.1.push((
            sheet.name.clone(),
            values,
            strings(&[code, date, table_date, device]),
        ));
    }
    let mut projection = Projection::new(
        descriptor,
        strings(&["site", "sheet_date", "table_date", "reported_device"]),
    )?;
    for (width, (axis, records)) in by_width {
        projection.add(descriptor, &format!("mean_{width}"), &axis, "", records, Ok)?;
    }
    projection.finish()
}

fn acetyl(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let data = records(
        file(files, "Mass data and acetyl content.csv")?,
        ';',
        true,
        0,
    )?;
    let (header, original) = table(&data)?;
    let reference_columns = strings(&[
        "sample_id",
        "preparation",
        "fungus",
        "tube",
        "position",
        "initial_mass",
        "modified_mass",
        "wet_mass",
        "decayed_mass",
        "acetyl",
    ]);
    require(
        header.len() == reference_columns.len(),
        "Unexpected acetylated-pine reference schema",
    )?;
    let references = original
        .iter()
        .filter(|row| !missing(&row[9]))
        .map(|row| row.iter().map(|cell| nullable(cell)).collect())
        .collect::<Rows>();
    let target_names = labels(descriptor)?;
    let metadata = ["sample_id", "tube", "position", "occurrence"];
    let mut lookup = strings(&["tube", "position"]);
    lookup.extend(strings(&target_names));
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    let mut specimen_order: Option<Vec<String>> = None;
    for (prefix, name) in [("Preprocessed", "processed"), ("Unprocessed", "raw")] {
        let mut common = Vec::new();
        let mut keys = Vec::new();
        let mut spectra = Vec::new();
        for suffix in ["18%", "9%", "reference"] {
            let file = file(files, &format!("{prefix} FTIR spectra_{suffix}.csv"))?;
            let data = records(file, ';', false, 0)?;
            let (header, rows) = data
                .split_first()
                .ok_or_else(|| invalid("Missing original pine spectrum table"))?;
            require(
                rows.iter().all(|row| row.len() == header.len()),
                "Inconsistent pine table shape",
            )?;
            let grid = axis(rows, 0)?;
            if common.is_empty() {
                common = grid;
            } else {
                require(
                    common == grid,
                    "Different grids across original pine preparations",
                )?;
            }
            for (index, key) in header.iter().enumerate().skip(1) {
                keys.push(vec![key.clone()]);
                spectra.push(column(rows, index));
            }
        }
        let order = keys.iter().map(|row| row[0].clone()).collect::<Vec<_>>();
        if let Some(previous) = &specimen_order {
            require(
                previous == &order,
                "The original pine views do not share specimen order",
            )?;
        } else {
            specimen_order = Some(order);
        }
        let joined = join_reference(
            &["sample_id"],
            &lookup,
            &strings(&["sample_id"]),
            &keys,
            &reference_columns,
            &references,
            Cardinality::ManyToOne,
        )?;
        let joined = lookup
            .iter()
            .map(|name| joined.str_column(name))
            .collect::<Vec<_>>();
        let mut occurrences = HashMap::new();
        let axis = common.iter().map(f64::to_string).collect::<Row>();
        projection.add(
            descriptor,
            name,
            &axis,
            "",
            spectra.into_iter().enumerate(),
            |(idx, spectrum)| {
                let sample = &keys[idx][0];
                let occurrence = occurrences.entry(sample).or_insert(0_u32);
                *occurrence += 1;
                let mut labels = vec![
                    sample.clone(),
                    joined[0][idx].clone(),
                    joined[1][idx].clone(),
                    occurrence.to_string(),
                ];
                labels.extend(joined[2..].iter().map(|column| column[idx].clone()));
                Ok((format!("{name}:{sample}:{occurrence}"), spectrum, labels))
            },
        )?;
        require(
            occurrences.values().filter(|&&count| count == 3).count() == 89
                && occurrences.values().filter(|&&count| count == 2).count() == 1
                && occurrences.len() == 90,
            "Unexpected native pine replicate counts",
        )?;
    }
    projection.finish()
}

fn curve_digest(row: &[String]) -> Result<String> {
    let mut bytes = Vec::with_capacity(row.len() * 8);
    for value in row {
        bytes.extend(number(value)?.to_le_bytes());
    }
    Ok(sha256_hex_bytes(&bytes))
}

struct MossView {
    axis: Row,
    groups: HashMap<String, String>,
    records: Vec<(String, Row, Row)>,
}

fn sphagnum(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut views = Vec::new();
    for mode in ["raw", "smoothed"] {
        let base = format!("Reflectance_spectra_of_nine_boreal_Sphagnum_moss_species_{mode}");
        let archived = records(file(files, &format!("{base}.csv"))?, ',', true, 3)?;
        let revised = records(file(files, &format!("{base}_V3.csv"))?, ',', true, 3)?;
        let mut archive_members: HashMap<(String, String), u32> = HashMap::new();
        let columns = |header: &[String]| -> Result<(usize, usize)> {
            let positions = fields(header, &["wl350", "Species"])?;
            require(
                header.len() - positions[0] == 2151
                    && header[positions[0]..]
                        .iter()
                        .zip(350..=2500)
                        .all(|(label, number)| label == &format!("wl{number}")),
                "Changed native sphagnum axis",
            )?;
            Ok((positions[0], positions[1]))
        };
        let (header, data) = table(&archived)?;
        let (start, taxon) = columns(header)?;
        for row in data {
            let key = (row[taxon].clone(), curve_digest(&row[start..])?);
            *archive_members.entry(key).or_default() += 1;
        }
        let (header, data) = table(&revised)?;
        let (start, taxon) = columns(header)?;
        let positions = fields(
            header,
            &[
                "Sample",
                "Sample_ID",
                "Moisture_percent",
                "Time",
                "Location",
            ],
        )?;
        let mut curve_counts = HashMap::new();
        let mut counts = HashMap::new();
        let mut species = HashSet::new();
        let mut groups = HashMap::new();
        for row in data {
            let hash = curve_digest(&row[start..])?;
            let entry = archive_members
                .get_mut(&(row[taxon].clone(), hash.clone()))
                .ok_or_else(|| invalid("Unmatched original moss spectrum"))?;
            require(*entry > 0, "Surplus moss spectrum in revised release")?;
            *entry -= 1;
            *curve_counts.entry(hash.clone()).or_insert(0_u32) += 1;
            let name = &row[taxon];
            let number = &row[positions[1]];
            let time = &row[positions[3]];
            let sample = format!("{}_{}", name.replace(' ', "_"), number);
            require(
                row[positions[0]] == format!("{sample}_{time}"),
                "Conflicting revised moss specimen and time key",
            )?;
            require(
                counts
                    .entry(sample)
                    .or_insert_with(HashSet::new)
                    .insert(time),
                "Repeated moss specimen/time pair",
            )?;
            require(
                groups.insert(row[positions[0]].clone(), hash).is_none(),
                "Repeated revised moss observation key",
            )?;
            species.insert(name);
        }
        require(
            archive_members.values().all(|count| *count == 0)
                && species.len() == 9
                && counts.len() == 90
                && counts.values().all(|times| times.len() == 4)
                && curve_counts
                    .values()
                    .filter(|&&count| count > 1)
                    .sum::<u32>()
                    == 4,
            "Unexpected moss release coverage or duplicate policy",
        )?;
        let mut records = Vec::new();
        for row in data {
            let key = &row[positions[0]];
            let taxon = &row[taxon];
            let specimen = &row[positions[1]];
            let moisture = &row[positions[2]];
            let time = &row[positions[3]];
            let location = &row[positions[4]];
            require(
                (0.0..=100.0).contains(&number(moisture)?),
                "Invalid revised moss moisture",
            )?;
            let sample = format!("{}_{}", taxon.replace(' ', "_"), specimen);
            let verified = if curve_counts[&groups[key]] > 1 {
                ""
            } else {
                moisture
            };
            records.push((
                key.clone(),
                row[start..].to_vec(),
                strings(&[
                    key, specimen, moisture, location, &sample, taxon, time, verified,
                ]),
            ));
        }
        views.push(MossView {
            axis: header[start..].to_vec(),
            groups,
            records,
        });
    }
    let raw = &views[0].groups;
    let smooth = &views[1].groups;
    let targets = labels(descriptor)?;
    let positions = fields(
        &strings(&["Species", "Time", "verified_moisture"]),
        &targets,
    )?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "Sample",
            "specimen_number",
            "Moisture_percent",
            "Location",
            "sample_id",
            "raw_group",
            "smoothed_group",
        ]),
    )?;
    for (name, view) in ["raw", "smoothed"].into_iter().zip(&views) {
        projection.add(
            descriptor,
            name,
            &view.axis,
            "wl",
            &view.records,
            |(key, spectra, fields)| {
                let a = raw
                    .get(key)
                    .ok_or_else(|| invalid("Moss observation missing from raw table"))?;
                let b = smooth
                    .get(key)
                    .ok_or_else(|| invalid("Moss observation missing from smoothed table"))?;
                let mut annotation = fields[..5].to_vec();
                annotation.extend([a.clone(), b.clone()]);
                annotation.extend(positions.iter().map(|&idx| fields[5 + idx].clone()));
                Ok((key.clone(), spectra.clone(), annotation))
            },
        )?;
    }
    projection.finish()
}

const EXTRACTIVES: &[&str] = &[
    "carboxylic_acids",
    "sugars",
    "alcohols",
    "fatty_acids",
    "stearic_acid",
    "triterpenoids_prenols",
    "betulinol",
    "triglycerides",
    "steryl_esters",
    "other_esters",
    "other",
    "small_molecules",
    "short_gc",
    "long_gc",
    "total_gc",
    "gravimetric",
];

fn kraft(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "code",
            "wood_type",
            "batch",
            "pulp_code",
            "reference_code",
            "reference_basis",
            "pulp_concordance",
        ]),
    )?;
    let targets = labels(descriptor)?;
    let indices = fields(&strings(EXTRACTIVES), &targets)?;
    for (mode, filename, cutoff, total, unmatched) in [
        ("nir", "Data NIR.xlsx", 2, 432, 1),
        ("raman", "Data Raman.xlsx", 1, 198, 25),
    ] {
        let file = file(files, filename)?;
        let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
            .map_err(invalid)?;
        let ref_sheet = book
            .sheets
            .iter()
            .find(|sheet| sheet.name == "extractive contents")
            .ok_or_else(|| invalid("Missing original extractive contents sheet"))?;
        let raw_reference = cells(ref_sheet)?;
        require(raw_reference.len() > cutoff, "Missing pulp reference rows")?;
        let raw_reference = &raw_reference[cutoff..];
        let reference_fields = (0..raw_reference[0].len())
            .filter(|&idx| raw_reference.iter().any(|row| !missing(&row[idx])))
            .collect::<Vec<_>>();
        require(
            reference_fields.len() == 19,
            "Unexpected pulp reference schema",
        )?;
        let refs = raw_reference
            .iter()
            .map(|row| {
                reference_fields
                    .iter()
                    .map(|&index| nullable(&row[index]))
                    .collect()
            })
            .collect::<Rows>();
        let mut exact: HashMap<&str, Vec<&Row>> = HashMap::new();
        let mut groups: HashMap<&str, Vec<&Row>> = HashMap::new();
        for row in &refs {
            let key = row[2].as_str();
            require(!key.trim().is_empty(), "Missing original pulp reference ID")?;
            exact.entry(key).or_default().push(row);
            groups
                .entry(key.split('.').next().unwrap())
                .or_default()
                .push(row);
        }
        let close = |a: &str, b: &str| -> bool {
            (missing(a) && missing(b))
                || a.parse::<f64>()
                    .ok()
                    .zip(b.parse::<f64>().ok())
                    .is_some_and(|(a, b)| (a - b).abs() <= 1e-10 + b.abs() * 1e-10)
        };
        let mut summaries = HashMap::new();
        for (key, mut rows) in groups {
            let first = rows[0];
            let concordant = rows.iter().all(|row| {
                row[..2] == first[..2] && row[3..].iter().zip(&first[3..]).all(|(a, b)| close(a, b))
            });
            rows.sort_by(|a, b| a[2].cmp(&b[2]));
            summaries.insert(key, (rows[0], concordant));
        }
        require(book.sheets.len() >= 7, "Missing native pulp spectral views")?;
        let mut initial = HashSet::new();
        for (index, view) in ["raw", "derivative", "snv", "combined", "filtered"]
            .into_iter()
            .enumerate()
        {
            let mut data = cells(&book.sheets[index + 2])?;
            data.retain(|row| row.iter().any(|cell| !missing(cell)));
            require(
                data.len() > 2 && data[1].len() > 1,
                "Missing original pulp view",
            )?;
            let rows = &data[2..];
            let keys = rows
                .iter()
                .map(|row| row[0].clone())
                .collect::<HashSet<_>>();
            if index == 0 {
                require(
                    keys.len() == total
                        && keys
                            .iter()
                            .filter(|key| !exact.contains_key(key.as_str()))
                            .count()
                            == unmatched,
                    "Unexpected original pulp reference coverage",
                )?;
                initial = keys;
            } else if index < 4 {
                require(keys == initial, "Incomplete original pulp view")?;
            } else {
                require(
                    keys.is_subset(&initial) && keys.len() < initial.len(),
                    "Invalid original filtered pulp subset",
                )?;
            }
            projection.add(
                descriptor,
                &format!("{mode}_{view}"),
                &data[1][1..],
                "",
                rows,
                |row| {
                    let code = row[0].as_str();
                    let group = code
                        .split('.')
                        .next()
                        .unwrap()
                        .split_whitespace()
                        .next()
                        .unwrap_or("");
                    let (reference, concordant) = summaries
                        .get(group)
                        .copied()
                        .ok_or_else(|| invalid("Unknown native pulp group"))?;
                    let direct = exact
                        .get(code)
                        .filter(|rows| rows.len() == 1)
                        .map(|rows| rows[0]);
                    require(
                        direct.is_some() || concordant,
                        "Ambiguous original pulp references",
                    )?;
                    let chosen = direct.unwrap_or(reference);
                    let mut metadata = strings(&[
                        code,
                        &chosen[0],
                        &chosen[1],
                        group,
                        &chosen[2],
                        if direct.is_some() { "exact" } else { "pulp" },
                        if concordant { "consistent" } else { "mixed" },
                    ]);
                    metadata.extend(indices.iter().map(|&idx| chosen[3 + idx].clone()));
                    Ok((
                        format!("{mode}_{code}"),
                        row[1..].iter().map(|value| nullable(value)).collect(),
                        metadata,
                    ))
                },
            )?;
        }
    }
    projection.finish()
}

fn wood(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = |name| -> Result<(Row, Rows)> {
        let data = records(file(files, name)?, ';', true, 0)?;
        let (header, rows) = data
            .split_first()
            .ok_or_else(|| invalid("Missing original waste wood table"))?;
        let keep = (0..header.len())
            .filter(|&idx| {
                rows.iter()
                    .any(|row| row.get(idx).is_some_and(|cell| !missing(cell)))
            })
            .collect::<Vec<_>>();
        let names = keep
            .iter()
            .map(|&index| {
                match header[index].as_str() {
                    "Sample code" => "observation_id",
                    "Mois (%)" => "moisture",
                    "PCN (J/g)" => "pcn_reported",
                    name => name,
                }
                .to_owned()
            })
            .collect::<Row>();
        let rows = rows
            .iter()
            .map(|row| {
                keep.iter()
                    .map(|&index| {
                        row.get(index)
                            .map(|value| nullable(value))
                            .ok_or_else(|| invalid("Inconsistent original wood table width"))
                    })
                    .collect()
            })
            .collect::<Result<Rows>>()?;
        Ok((names, rows))
    };
    let (field_header, field) = source("DT-Sam_Tot_210602_v01.csv")?;
    let (subset_header, subset) = source("DT-Sam_Red_210302_v01.csv")?;
    let (lab_header, lab) = source("DT-Lab_210602_v01.csv")?;
    let field_id = fields(&field_header, &["observation_id"])?[0];
    let subset_cols = fields(
        &subset_header,
        &field_header.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    let subset_keys = fields(
        &subset_header,
        &["observation_id", "moisture", "pcn_reported"],
    )?;
    let full: HashMap<_, _> = field
        .iter()
        .map(|row| (row[field_id].as_str(), row))
        .collect();
    require(
        full.len() == field.len() && subset.len() == 640,
        "Invalid native field/subset coverage",
    )?;
    for row in &subset {
        let reference = full
            .get(row[subset_keys[0]].as_str())
            .ok_or_else(|| invalid("Unknown wood subset key"))?;
        require(
            reference
                .iter()
                .zip(&subset_cols)
                .all(|(value, &index)| numeric_eq(value, &row[index])),
            "Native wood subset spectra or metadata differ",
        )?;
    }
    let left = Frame::from_columns(
        vec![Column::text(
            "observation_id",
            field.iter().map(|row| Some(row[field_id].clone())),
        )],
        "field spectra",
    );
    let right = Frame::from_columns(
        ["observation_id", "moisture", "pcn_reported"]
            .into_iter()
            .zip(&subset_keys)
            .map(|(name, &index)| {
                Column::text(
                    name,
                    subset
                        .iter()
                        .map(move |row| (!missing(&row[index])).then(|| row[index].clone())),
                )
            })
            .collect(),
        "field laboratory subset",
    );
    let key = strings(&["observation_id"]);
    let (joined, _) = join_tables(
        &left,
        &right,
        &key,
        &key,
        Cardinality::OneToOne,
        Coverage::Warn,
        "Field",
        "Subset",
    )
    .map_err(invalid)?;
    let attached = [
        joined.str_column("moisture"),
        joined.str_column("pcn_reported"),
    ];
    let targets = labels(descriptor)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "lot",
            "rep",
            "day",
            "pcn_reported",
            "scan",
            "rep2",
            "aliquot",
            "sample_id",
        ]),
    )?;
    let mut means = BTreeMap::new();
    for (mode, header, rows) in [("field", &field_header, &field), ("lab", &lab_header, &lab)] {
        let keys = fields(header, &["observation_id", "lot", "rep", "day", "908.1"])?;
        let band = keys[4];
        require(
            header.len() >= band + 125,
            "Missing declared waste wood spectral columns",
        )?;
        let lab_fields = if mode == "lab" {
            fields(header, &["moisture", "pcn_reported", "rep2"])?
        } else {
            Vec::new()
        };
        let mut specimens = HashSet::new();
        let mut assays: BTreeMap<String, [(f64, u32); 2]> = BTreeMap::new();
        projection.add(
            descriptor,
            mode,
            &header[band..band + 125],
            "",
            rows.iter().enumerate(),
            |(index, row)| {
                let id = &row[keys[0]];
                let compact = id.replace(' ', "");
                let parts = compact.split('-').collect::<Vec<_>>();
                require(
                    parts.len() >= if mode == "lab" { 4 } else { 3 },
                    "Invalid original waste wood sample code",
                )?;
                let group = format!("{}-{}", parts[0], parts[1]);
                require(
                    parts[0] == format!("S{}", integer(&row[keys[1]])?),
                    "Conflicting original waste wood lot code",
                )?;
                let scan = parts
                    .last()
                    .unwrap()
                    .strip_suffix(".sam")
                    .unwrap_or(parts.last().unwrap());
                let scan = integer(scan)?.to_string();
                let (moisture, calorific, second_rep, aliquot) = if mode == "lab" {
                    (
                        &row[lab_fields[0]],
                        &row[lab_fields[1]],
                        row[lab_fields[2]].as_str(),
                        parts[2],
                    )
                } else {
                    (&attached[0][index], &attached[1][index], "", "")
                };
                specimens.insert(group.clone());
                let net = if ["S8-14", "S8-7"].contains(&group.as_str()) {
                    ""
                } else {
                    calorific.as_str()
                };
                for (designation, value) in [moisture.as_str(), net].into_iter().enumerate() {
                    if !missing(value) {
                        let entry = &mut assays.entry(group.clone()).or_default()[designation];
                        entry.0 += number(value)?;
                        entry.1 += 1;
                    }
                }
                let mut annotations = strings(&[
                    &row[keys[1]],
                    &row[keys[2]],
                    &row[keys[3]],
                    &nullable(calorific),
                    &scan,
                    second_rep,
                    aliquot,
                    &group,
                ]);
                for target in &targets {
                    let value = match *target {
                        "moisture" => moisture,
                        "net_calorific" => net,
                        _ => return Err(invalid("Unexpected waste wood target")),
                    };
                    annotations.push(nullable(value));
                }
                Ok((id.clone(), row[band..band + 125].to_vec(), annotations))
            },
        )?;
        require(
            specimens.len() == if mode == "lab" { 64 } else { 384 },
            "Unexpected waste wood increment coverage",
        )?;
        let means_by_group: BTreeMap<_, _> = assays
            .into_iter()
            .filter(|(_, measures)| measures[0].1 > 0)
            .map(|(group, measures)| {
                (
                    group,
                    measures.map(|(sum, count)| (count > 0).then(|| sum / f64::from(count))),
                )
            })
            .collect();
        means.insert(mode, means_by_group);
    }
    let field = &means["field"];
    let lab = &means["lab"];
    require(
        field.keys().eq(lab.keys())
            && field
                .values()
                .zip(lab.values())
                .all(|(a, b)| a[1] == b[1] && (a[0].unwrap() - b[0].unwrap()).abs() <= 0.005001),
        "Field and laboratory wood references disagree",
    )?;
    projection.finish()
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native projections of declared ecological spectra and field references.

use std::collections::{BTreeMap, HashMap, HashSet};

use nirs4all_formats::{decode_xlsx_cells, DecodedSheet, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

const CLOVER: &str = "red_clover_broomrape_reflectance";
const HELSINKI: &str = "helsinki_boreal_foliage_optics";
const THREE_SITE: &str = "three_site_tree_foliage_optics";
const PEAT: &str = "peatland_reflectance";
const SHALLOT: &str = "shallot_water_stress";
const NPK: &str = "npk_preparations";
const CHILOE: &str = "chiloe_marine_debris_tir";
const BARK: &str = "baltic_bark_reflectance";
const FEP: &str = "soil_fep_film";

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        CLOVER | HELSINKI | THREE_SITE | PEAT | SHALLOT | NPK | CHILOE | BARK | FEP
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        CLOVER => clover(files, descriptor),
        HELSINKI | THREE_SITE => foliage(id == HELSINKI, files, descriptor),
        PEAT => peat(files, descriptor),
        SHALLOT => shallot(files, descriptor),
        NPK => npk(files, descriptor),
        CHILOE => chiloe(files, descriptor),
        BARK => bark(files, descriptor),
        FEP => fep(files, descriptor),
        _ => Err(Error::UnknownDataset(id.to_owned())),
    }
}

fn records(file: &BrowserFile, delimiter: char, preamble: usize) -> Result<Rows> {
    let mut bytes = file.bytes.as_slice();
    for _ in 0..preamble {
        let start = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("Missing original ecology preamble"))?
            + 1;
        bytes = &bytes[start..];
    }
    read_delimited_records(bytes, delimiter, true, None).map_err(invalid)
}

fn integer(token: &str) -> Result<i64> {
    let n = number(token)?;
    require(
        n.fract() == 0.0 && n >= i64::MIN as f64 && n < -(i64::MIN as f64),
        "Expected an original integral code",
    )?;
    Ok(n as i64)
}

fn missing(token: &str) -> bool {
    matches!(token.trim(), "" | "NA" | "N/A" | "NaN" | "nan" | "NULL")
}

fn nullable(token: &str) -> String {
    if missing(token) {
        String::new()
    } else {
        token.to_owned()
    }
}

fn targets(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared variables"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing declared target name"))
        })
        .collect()
}

fn axis_is_wavelengths(axis: &[String], prefix: &str) -> bool {
    axis.len() == 2151
        && axis.iter().zip(350..=2500).all(|(label, w)| {
            label
                .strip_prefix(prefix)
                .and_then(|label| label.parse::<f64>().ok())
                == Some(f64::from(w))
        })
}

fn clover(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "native_sample_code",
            "treatment_code",
            "campaign",
            "reading",
        ]),
    )?;
    for campaign in ["2024 Field", "2024 GH", "2025 Field", "2025 GH"] {
        let data = sheet(
            file(files, &format!("{campaign}.xlsx"))?,
            Some("Sheet1"),
            None,
        )?;
        let (header, rows) = table(&data)?;
        require(
            header.get(..3)
                == Some(strings(&["sample_id", "treatment", "treatment_code"]).as_slice())
                && axis_is_wavelengths(&header[3..], ""),
            "Invalid clover labels or wavenumber grid",
        )?;
        projection.add(descriptor, campaign, &header[3..], "", rows, |row| {
            let code = match row[1].as_str() {
                "healthy" => 0,
                "parasitized" => 1,
                _ => return Err(invalid("Unknown clover treatment")),
            };
            require(
                !row[0].trim().is_empty() && integer(&row[2])? == code,
                "Conflicting clover sample or treatment code",
            )?;
            let id = format!("{campaign}:{}:{}", row[1], row[0]);
            let metadata = strings(&[&row[0], &row[2], campaign, &id, &row[1]]);
            Ok((id, row[3..].to_vec(), metadata))
        })?;
    }
    projection.finish()
}

fn foliage(aligned: bool, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let dictionary = records(file(files, "sample_list.csv")?, ',', 0)?;
    let (header, rows) = table(&dictionary)?;
    let fields_expected = [
        "date",
        "species",
        "tree_nr",
        "canopy_position",
        "age_cohort",
        "sample_nr",
    ];
    let mut available = HashMap::new();
    if aligned {
        require(
            header == &strings(&fields_expected) && rows.len() == 708,
            "Invalid Helsinki foliage dictionary",
        )?;
        let taxa = rows
            .iter()
            .map(|row| row[1].as_str())
            .map(|taxon| if taxon == "PICGLAA" { "PICGLA" } else { taxon })
            .collect::<HashSet<_>>();
        require(taxa.len() == 25, "Invalid Helsinki foliage taxon coverage")?;
    } else {
        require(rows.len() == 267, "Invalid three-site foliage records")?;
        let positions = fields(header, &["species", "canopy_position", "age_cohort"])?;
        for (index, row) in rows.iter().enumerate() {
            if row[positions[1]] != "TOP" {
                continue;
            }
            let species = row[positions[0]].as_str();
            let cohort = row[positions[2]].as_str();
            if ["PI_AB", "PI_SY", "BE_PE", "AL_GL", "PO_TR"].contains(&species) {
                available.insert(index, (species, cohort));
            }
        }
        let counts = ["PI_AB", "PI_SY", "BE_PE", "AL_GL", "PO_TR"].map(|taxon| {
            available
                .values()
                .filter(|(species, _)| *species == taxon)
                .count()
        });
        require(
            counts == [54, 36, 18, 9, 9],
            "Changed published three-site canopy groups",
        )?;
        let native_axis = records(file(files, "wavelengths.csv")?, ',', 0)?;
        let (header, entries) = table(&native_axis)?;
        let x = fields(header, &["wavelength"])?[0];
        let axis = entries.iter().map(|row| row[x].clone()).collect::<Row>();
        require(
            axis_is_wavelengths(&axis, ""),
            "Changed documented three-site wavelengths",
        )?;
    }

    let names = if aligned {
        strings(&[
            "date",
            "species",
            "tree_nr",
            "canopy_position",
            "sample_nr",
            "foliage_code",
            "sample_id",
        ])
    } else {
        strings(&["file_row", "source_table", "reading"])
    };
    let mut projection = Projection::new(descriptor, names)?;
    let target_names = targets(descriptor)?;
    let sources = descriptor["sources"]
        .as_array()
        .ok_or_else(|| invalid("Missing foliage sources"))?;
    let mut means = BTreeMap::new();
    for source in sources {
        let label = source["name"]
            .as_str()
            .ok_or_else(|| invalid("Missing original foliage label"))?;
        let data = records(file(files, &format!("{label}.csv"))?, ',', 0)?;
        let (axis, data) = table(&data)?;
        require(
            axis_is_wavelengths(axis, "wl") && data.len() == rows.len(),
            "Unexpected foliage axis or record count",
        )?;
        if aligned {
            let expected = if label.contains("_B") { 132 } else { 0 };
            require(
                data.iter()
                    .filter(|row| row.iter().all(|cell| missing(cell)))
                    .count()
                    == expected,
                "Changed Helsinki missing-face observations",
            )?;
        } else {
            // This evidence qualifies group labels only. It does not create physical IDs.
            let mut summary = [[0.0; 4]; 2];
            let mut counts = [0; 2];
            for (&index, &(species, cohort)) in &available {
                if species != "PI_AB" {
                    continue;
                }
                let cohort = match cohort {
                    "c0" => 0,
                    "c1" => 1,
                    _ => continue,
                };
                for (band, wavelength) in [490, 560, 665, 865].iter().enumerate() {
                    summary[cohort][band] += number(&data[index][wavelength - 350])?;
                }
                counts[cohort] += 1;
            }
            require(
                counts.iter().all(|count| *count > 0),
                "Incomplete spruce reference cohorts",
            )?;
            means.insert(
                label,
                [0, 1].map(|idx| summary[idx].map(|value| value / f64::from(counts[idx]))),
            );
        }
        projection.add(
            descriptor,
            label,
            axis,
            "wl",
            data.iter().enumerate(),
            |(idx, row)| {
                let (id, mut annotations, target_values) = if aligned {
                    let meta = &rows[idx];
                    let key = meta.join(":");
                    let taxon = if meta[1] == "PICGLAA" {
                        "PICGLA"
                    } else {
                        &meta[1]
                    };
                    let metadata =
                        strings(&[&meta[0], &meta[1], &meta[2], &meta[3], &meta[5], &key, &key]);
                    (key, metadata, [meta[4].as_str(), taxon])
                } else {
                    let row_number = (idx + 2).to_string();
                    let id = format!("{label}:{row_number}");
                    let metadata = strings(&[&row_number, label, &id]);
                    let (species, cohort) = available.get(&idx).copied().unwrap_or(("", ""));
                    let cohort = if ["PI_AB", "PI_SY"].contains(&species) {
                        cohort
                    } else {
                        ""
                    };
                    (id, metadata, [species, cohort])
                };
                let declared = if aligned {
                    ["age_cohort", "tree_species"]
                } else {
                    ["canopy_species", "needle_cohort"]
                };
                for &target in &target_names {
                    let position = declared
                        .iter()
                        .position(|name| *name == target)
                        .ok_or_else(|| invalid("Unexpected foliage target"))?;
                    annotations.push(target_values[position].to_owned());
                }
                Ok((
                    id,
                    row.iter().map(|cell| nullable(cell)).collect(),
                    annotations,
                ))
            },
        )?;
    }
    if !aligned {
        for (signal, published) in [
            (
                "reflectance",
                [[0.063, 0.160, 0.057, 0.492], [0.057, 0.131, 0.053, 0.492]],
            ),
            (
                "transmittance",
                [[0.042, 0.102, 0.042, 0.414], [0.040, 0.073, 0.040, 0.358]],
            ),
        ] {
            let a = means
                .get(format!("{signal}_A").as_str())
                .ok_or_else(|| invalid("Missing foliage side A"))?;
            let b = means
                .get(format!("{signal}_B").as_str())
                .ok_or_else(|| invalid("Missing foliage side B"))?;
            for idx in 0..2 {
                for band in 0..4 {
                    let mean = (a[idx][band] + b[idx][band]) * 0.5;
                    require(
                        (mean * 1000.0).round() == (published[idx][band] * 1000.0_f64).round(),
                        "Three-site groups disagree with published spruce means",
                    )?;
                }
            }
        }
    }
    projection.finish()
}

fn peat(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let target_names = targets(descriptor)?;
    let mut previous: Option<BTreeMap<String, Row>> = None;
    let mut projection = None;
    for name in ["smoothed", "raw"] {
        let filename =
            format!("Reflectance_spectra_of_peatland_vegetation_Finland_Estonia_{name}_V2.csv");
        let mut data = records(file(files, &filename)?, ',', 3)?;
        for label in &mut data[0] {
            if label == "PFT_lichens" {
                *label = "PFT_lichen".into();
            }
        }
        let (header, rows) = table(&data)?;
        require(
            header.len() > 30,
            "Missing peatland soil and spectral fields",
        )?;
        let target_indices = fields(&header[..30], &target_names)?;
        let key_indices = fields(&header[..30], &["Plot_ID", "Site", "SWIR_class"])?;
        let cover_indices = header[..30]
            .iter()
            .enumerate()
            .filter(|(_, field)| field.starts_with("PFT_"))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let mut metadata = header[..30]
            .iter()
            .enumerate()
            .filter(|(index, _)| !target_indices.contains(index))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        metadata.push(key_indices[0]);
        let mut metadata_names = metadata
            .iter()
            .map(|&index| header[index].clone())
            .collect::<Row>();
        *metadata_names.last_mut().unwrap() = "sample_id".into();
        if projection.is_none() {
            projection = Some(Projection::new(descriptor, metadata_names)?);
        }
        let proj = projection.as_mut().unwrap();
        let mut flags = [0; 3];
        let mut sites = HashSet::new();
        let mut attributes = BTreeMap::new();
        require(
            cover_indices.len() == 11,
            "Unexpected peatland cover fields",
        )?;
        let axis = header[30..]
            .iter()
            .map(|label| {
                label
                    .get(2..)
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("Missing peatland wavelength"))
            })
            .collect::<Result<Row>>()?;
        proj.add(descriptor, name, &axis, "", rows, |row| {
            let code = usize::try_from(integer(&row[key_indices[2]])?).map_err(invalid)?;
            let flag = flags
                .get_mut(code)
                .ok_or_else(|| invalid("Invalid peatland SWIR flag"))?;
            *flag += 1;
            sites.insert(row[key_indices[1]].as_str());
            let total = cover_indices
                .iter()
                .map(|&index| number(&row[index]))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .sum::<f64>();
            require(
                total == 100.0,
                "Peatland fractional cover does not sum to 100",
            )?;
            let key = row[key_indices[0]].clone();
            attributes.insert(key.clone(), row[..30].to_vec());
            let fields = metadata
                .iter()
                .chain(&target_indices)
                .map(|&index| nullable(&row[index]))
                .collect();
            Ok((
                key,
                row[30..].iter().map(|cell| nullable(cell)).collect(),
                fields,
            ))
        })?;
        require(
            sites.len() == 13 && flags == [371, 23, 52],
            "Unexpected peatland site or SWIR coverage",
        )?;
        if let Some(first) = &previous {
            require(
                first == &attributes,
                "Peatland references differ across representations",
            )?;
        } else {
            previous = Some(attributes);
        }
    }
    projection
        .ok_or_else(|| invalid("Missing original peatland spectra"))?
        .finish()
}

fn shallot(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "Biochemical_results & Raw_spectra.xlsx")?;
    let info = sheet(source, Some("Information"), None)?;
    let raw = sheet(source, Some("Biochem data + RAW absorbance"), None)?;
    let rows = raw
        .iter()
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .collect::<Vec<_>>();
    require(
        rows.len() == 145 && rows[0].len() == 237,
        "Unknown shallot workbook layout",
    )?;
    let mut dictionary = HashMap::new();
    for row in &info {
        if row.len() >= 4 && !row[1].trim().is_empty() && !row[3].trim().is_empty() {
            dictionary.insert(row[1].as_str(), row[3].as_str());
        }
    }
    let names = [
        "flavonoids",
        "phenolics",
        "quercetin",
        "kaempferol",
        "IC50",
        "AEAC",
    ];
    let mut cultivar_values = HashSet::new();
    let mut watering_values = HashSet::new();
    let mut treatments = HashMap::new();
    let mut numbers = HashSet::new();
    let target_names = targets(descriptor)?;
    let mut projection =
        Projection::new(descriptor, strings(&["treatment", "number", "sample_id"]))?;
    projection.add(
        descriptor,
        "bulbs",
        &rows[0][8..],
        "",
        rows[1..].iter().copied(),
        |row| {
            let n = integer(&row[1])?;
            let (cultivar, watering) = row[0]
                .split_once('.')
                .ok_or_else(|| invalid("Invalid native shallot treatment code"))?;
            require(
                (1..=144).contains(&n)
                    && numbers.insert(n)
                    && watering == format!("T{}", (n - 1) / 36 + 1),
                "Inconsistent shallot sample or treatment",
            )?;
            let cultivar = *dictionary
                .get(cultivar)
                .ok_or_else(|| invalid("Missing original shallot cultivar"))?;
            let watering = *dictionary
                .get(watering)
                .ok_or_else(|| invalid("Missing original shallot watering label"))?;
            cultivar_values.insert(cultivar);
            watering_values.insert(watering);
            *treatments.entry(row[0].as_str()).or_insert(0) += 1;
            let key = format!("shallot:{n}");
            let mut annotations = vec![row[0].clone(), n.to_string(), key.clone()];
            for &target in &target_names {
                let value = match target {
                    "cultivar" => cultivar,
                    "watering" => watering,
                    name => {
                        let index = names
                            .iter()
                            .position(|field| *field == name)
                            .ok_or_else(|| invalid("Unexpected shallot target declaration"))?;
                        number(&row[2 + index])?;
                        &row[2 + index]
                    }
                };
                annotations.push(value.to_owned());
            }
            Ok((key, row[8..].to_vec(), annotations))
        },
    )?;
    require(
        cultivar_values.len() == 3
            && watering_values.len() == 4
            && treatments.values().all(|count| *count == 12),
        "Incomplete native shallot experiment",
    )?;
    projection.finish()
}

fn chiloe(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "PANGAEA.919536.tsv")?;
    let text = std::str::from_utf8(&source.bytes)
        .map_err(invalid)?
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    let (header, data) = text
        .split_once("*/\n")
        .ok_or_else(|| invalid("Missing original PANGAEA header"))?;
    let parameter = Regex::new(r"Thermal infrared reflectance at ([0-9]+) nm .*?\(HyLogger-3\)")
        .map_err(invalid)?;
    let grid = 6000..=14500;
    let grid = grid
        .step_by(25)
        .map(|wave| wave.to_string())
        .collect::<Row>();
    require(
        parameter
            .captures_iter(header)
            .map(|c| c[1].to_owned())
            .eq(grid.iter().cloned()),
        "Unknown original Chiloé thermal parameters",
    )?;
    let events = Regex::new(r"(Chiloe_\w+) \([^\n]+?Beach: ([^\n]+)").map_err(invalid)?;
    let events = events
        .captures_iter(header)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect::<HashMap<_, _>>();
    require(events.len() == 61, "Unexpected original Chiloé events")?;
    let data = read_delimited_records(data.as_bytes(), '\t', true, None).map_err(invalid)?;
    let (columns, rows) = table(&data)?;
    let keys = fields(&columns[..5], &["Event", "Event 2", "Sample ID"])?;
    require(
        columns.len() == 346
            && columns[5..]
                .iter()
                .zip(&grid)
                .all(|(column, wavelength)| column == &format!("TIR {wavelength} nm")),
        "Unknown native thermal columns",
    )?;
    let mut metadata = columns[..5].to_vec();
    metadata.extend(strings(&["beach", "surface", "event_prefix"]));
    let mut projection = Projection::new(descriptor, metadata)?;
    let sand = [
        "n69", "n70", "n71", "n72", "n73", "n74", "n75", "n84", "n85", "n86", "n100", "n101",
        "n102",
    ];
    let debris = [
        "t01", "t02", "t03", "t04", "t05", "t06", "t07", "t08", "n52", "n54", "n60", "n04", "n08",
        "n17", "n90", "c01", "c02", "c03", "c04", "n24", "n26", "n28", "n31", "n33", "n35", "p01",
        "p02", "b01", "b02", "b03", "b04", "b05", "b06", "b07", "f01", "f02", "f03", "f04", "f05",
        "f06", "f07", "n37", "n44", "n47",
    ];
    let mut observed = HashSet::new();
    let mut subsamples = 0;
    projection.add(descriptor, "Thermal infrared", &grid, "", rows, |row| {
        let event = &row[keys[0]];
        let tag = row[keys[1]].as_str();
        let sample = &row[keys[2]];
        let (sample_tag, side) = sample.split_once('_').unwrap_or((sample, ""));
        require(
            sample_tag == tag
                && event == &format!("Chiloe_{tag}")
                && ["", "inside", "outside"].contains(&side),
            "Invalid Chiloé event or subsample identifier",
        )?;
        let beach = events
            .get(event)
            .ok_or_else(|| invalid("Missing original Chiloé beach annotation"))?;
        observed.insert(event);
        subsamples += usize::from(!side.is_empty());
        let target = if sand.contains(&tag) {
            "beach_sediment"
        } else if debris.contains(&tag) {
            "anthropogenic_debris"
        } else {
            require(
                ["alga", "conc", "n20", "n58"].contains(&tag),
                "Unknown documented Chiloé tray tag",
            )?;
            ""
        };
        let mut metadata = row[..5].to_vec();
        metadata.extend(strings(&[
            beach,
            side,
            tag.trim_end_matches(|c: char| c.is_ascii_digit()),
            target,
        ]));
        Ok((sample.clone(), row[5..].to_vec(), metadata))
    })?;
    require(
        observed.len() == events.len() && subsamples == 30,
        "Incomplete original Chiloé event coverage",
    )?;
    projection.finish()
}

fn sheet_rows(sheet: &DecodedSheet, transpose: bool) -> Result<Rows> {
    let size = sheet
        .used_extent
        .ok_or_else(|| invalid("Missing soil preparation worksheet"))?;
    let (height, width) = if transpose {
        (size.width, size.height)
    } else {
        (size.height, size.width)
    };
    let mut rows = vec![vec![String::new(); width as usize]; height as usize];
    for cell in &sheet.cells {
        let value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. }
            | XlsxCellValue::Text(token) => token.clone(),
            _ => return Err(invalid("Unsupported original soil preparation cell")),
        };
        let (r, c) = cell.position;
        let (row, column) = if transpose { (c, r) } else { (r, c) };
        rows[row as usize][column as usize] = value;
    }
    Ok(rows)
}

struct Preparation {
    sample: String,
    id: String,
    readings: Row,
    attributes: Row,
    reference: [f64; 3],
}

#[derive(Default)]
struct Grid {
    axis: Row,
    coordinates: Vec<f64>,
    records: Vec<Preparation>,
    reference: BTreeMap<String, [f64; 3]>,
    groups: HashMap<String, usize>,
    conditions: HashSet<(String, String, String)>,
    sheets: usize,
}

fn npk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut modes: HashMap<&str, Grid> = HashMap::new();
    for (mode, texture, filename) in [
        ("vis_nir", "Sandy", "Vis-NIR_Sandy.xlsx"),
        ("vis_nir", "Clayey", "Vis-NIR_Clayey.xlsx"),
        ("atr", "Sandy", "MIR_ATR_Sandy.xlsx"),
        ("atr", "Clayey", "MIR_ATR_Clayey.xlsx"),
    ] {
        let file = file(files, filename)?;
        let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
            .map_err(invalid)?;
        let grid = modes.entry(mode).or_default();
        for sheet in &book.sheets {
            let table = sheet_rows(sheet, mode == "atr")?;
            let (header, rows) = table
                .split_first()
                .ok_or_else(|| invalid("Missing soil preparation labels"))?;
            require(
                rows.len() == 100
                    && header.get(..4)
                        == Some(
                            strings(&["Sample ID", "N g.Kg-¹", "P mg.dm-³", "K mmolc.dm-³"])
                                .as_slice(),
                        ),
                "Unexpected native soil preparation references",
            )?;
            let title = sheet.name.replace('°', "");
            let (drying, sieve) = title
                .split_once("C-")
                .ok_or_else(|| invalid("Invalid soil preparation sheet annotation"))?;
            let sieve = sieve
                .strip_suffix("mm")
                .ok_or_else(|| invalid("Invalid soil preparation sieve unit"))?;
            let drying = number(drying)?.to_string();
            let sieve = number(sieve)?.to_string();
            let coordinates = header[4..]
                .iter()
                .map(|value| number(value))
                .collect::<Result<Vec<_>>>()?;
            if grid.axis.is_empty() {
                grid.axis = header[4..].to_vec();
                grid.coordinates = coordinates;
            } else {
                require(
                    grid.coordinates == coordinates,
                    "Conflicting native soil preparation grids",
                )?;
            }
            grid.sheets += 1;
            for row in rows {
                let key = integer(&row[0])?;
                let sample = format!("{texture}:{key}");
                let identity = format!("{mode}:{sample}:{}", sheet.name);
                let reference = [number(&row[1])?, number(&row[2])?, number(&row[3])?];
                if let Some(previous) = grid.reference.insert(sample.clone(), reference) {
                    require(
                        previous == reference,
                        "Conflicting reference within one preparation mode",
                    )?;
                }
                require(
                    grid.conditions
                        .insert((sample.clone(), drying.clone(), sieve.clone())),
                    "Duplicate original preparation condition",
                )?;
                *grid.groups.entry(sample.clone()).or_insert(0) += 1;
                grid.records.push(Preparation {
                    attributes: vec![
                        key.to_string(),
                        row[1].clone(),
                        row[2].clone(),
                        texture.into(),
                        drying.clone(),
                        sieve.clone(),
                        sheet.name.clone(),
                        sample.clone(),
                    ],
                    sample,
                    id: identity,
                    readings: row[4..].to_vec(),
                    reference,
                });
            }
        }
        require(
            grid.sheets <= 12,
            "Unexpected additional soil preparation sheets",
        )?;
    }
    let visible = &modes["vis_nir"];
    let mid = &modes["atr"];
    let mut withheld = HashSet::new();
    require(
        visible.reference.keys().eq(mid.reference.keys()),
        "Unmatched sample keys across preparation modes",
    )?;
    for (key, a) in &visible.reference {
        let b = &mid.reference[key];
        require(
            a[0] == b[0] && a[2] == b[2],
            "Conflicting N or K references across preparation modes",
        )?;
        if a[1] != b[1] {
            withheld.insert(key.clone());
        }
    }
    require(
        withheld
            == (1..=5)
                .map(|key| format!("Clayey:{key}"))
                .collect::<HashSet<_>>(),
        "Unexpected difference between original soil phosphorus references",
    )?;
    let targets = targets(descriptor)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "id",
            "N_reported",
            "P_reported",
            "texture",
            "drying_c",
            "sieve_mm",
            "sheet",
            "sample_id",
        ]),
    )?;
    for mode in ["vis_nir", "atr"] {
        let grid = modes.remove(mode).unwrap();
        require(
            grid.sheets == 12 && grid.groups.values().all(|count| *count == 6),
            "Incomplete preparation series",
        )?;
        projection.add(
            descriptor,
            mode,
            &grid.axis,
            "",
            grid.records,
            |mut observation| {
                for target in &targets {
                    let value = match *target {
                        "potassium" => observation.reference[2].to_string(),
                        "P_available" if withheld.contains(&observation.sample) => String::new(),
                        "P_available" => observation.reference[1].to_string(),
                        _ => return Err(invalid("Unknown declared soil preparation target")),
                    };
                    observation.attributes.push(value);
                }
                Ok((observation.id, observation.readings, observation.attributes))
            },
        )?;
    }
    projection.finish()
}

fn bark(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let old_name = "a_dataset_of_stem_bark_reflectance_spectra_for_boreal_and_temperate_tree_species_Juola_et_al_2021.csv";
    let tree_name = "200_stem_bark_reflectance_spectra_Juola_et_al_2022.csv";
    let mean_name = "mean_tree_species_stem_bark_reflectance_spectra_Juola_et_al_2021.csv";
    let old = records(file(files, old_name)?, ',', 0)?;
    let (old_header, old) = table(&old)?;
    let mut spectra = Vec::new();
    for filename in [tree_name, mean_name] {
        let file = file(files, filename)?;
        let text = std::str::from_utf8(&file.bytes)
            .map_err(invalid)?
            .trim_start_matches('\u{feff}');
        let citations = text.lines().take(3).collect::<Vec<_>>();
        require(
            citations.len() == 3
                && citations.iter().all(|line| line.starts_with('#'))
                && citations[2].contains("10.17632/pwfxgzz5fj.2"),
            "Missing native bark edition citation",
        )?;
        spectra.push(records(file, ',', 3)?);
    }
    let (tree_header, trees) = table(&spectra[0])?;
    let (mean_header, means) = table(&spectra[1])?;
    require(
        trees.len() == 200
            && means.len() == 10
            && old.len() == 10
            && tree_header.len() == 205
            && tree_header[0] == "tree_species"
            && tree_header == mean_header,
        "Invalid bark release layout",
    )?;
    let tree_axis = tree_header[1..]
        .iter()
        .map(|value| {
            let value = value
                .strip_prefix("wl")
                .ok_or_else(|| invalid("Missing original bark wavelength prefix"))?;
            number(value)
        })
        .collect::<Result<Vec<_>>>()?;
    let old_axis = old_header[1..]
        .iter()
        .map(|value| number(value))
        .collect::<Result<Vec<_>>>()?;
    require(
        old_axis == tree_axis
            && tree_axis.first() == Some(&397.32)
            && tree_axis.last() == Some(&1003.58),
        "Conflicting bark spectral grids",
    )?;
    let old_taxa = old
        .iter()
        .map(|row| row[0].as_str())
        .collect::<HashSet<_>>();
    let new_taxa = means
        .iter()
        .map(|row| row[0].as_str())
        .collect::<HashSet<_>>();
    require(
        old_taxa.len() == 10 && old_taxa == new_taxa,
        "Mismatched bark taxon sets",
    )?;

    let mut counts = HashMap::new();
    let mut mean_by_species = HashMap::new();
    let mut distinct = HashSet::new();
    for tree in trees {
        let taxon = tree[0].as_str();
        let sum = mean_by_species
            .entry(taxon)
            .or_insert_with(|| vec![0.0; tree_axis.len()]);
        *counts.entry(taxon).or_insert(0_u32) += 1;
        let mut signature = Vec::new();
        for (sum, value) in sum.iter_mut().zip(&tree[1..]) {
            let value = number(value)?;
            *sum += value;
            signature.push(value.to_bits());
        }
        require(
            distinct.insert(signature),
            "Duplicate native bark stem spectra",
        )?;
    }
    require(
        counts.keys().copied().collect::<HashSet<_>>() == old_taxa
            && counts.values().all(|count| *count == 20),
        "Unexpected bark stem counts per taxon",
    )?;
    for prototype in means.iter().chain(old) {
        let summary = &mean_by_species[prototype[0].as_str()];
        for (sum, value) in summary.iter().zip(&prototype[1..]) {
            require(
                (sum / 20.0 - number(value)?).abs() <= 1e-12,
                "Published bark mean differs from individual traces",
            )?;
        }
    }
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(
        descriptor,
        "Species means",
        &old_header[1..],
        "",
        old,
        |row| Ok((row[0].clone(), row[1..].to_vec(), vec![row[0].clone()])),
    )?;
    projection.add(
        descriptor,
        "Individual trees",
        &tree_header[1..],
        "wl",
        trees.iter().enumerate(),
        |(idx, row)| {
            Ok((
                format!("tree_{}", idx + 5),
                row[1..].to_vec(),
                vec![row[0].clone()],
            ))
        },
    )?;
    projection.finish()
}

fn fep(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let chemistry = sheet(
        file(files, "Reference lab results.xlsx")?,
        Some("Custom_ Ext Data Soil"),
        None,
    )?;
    let (header, references) = table(&chemistry)?;
    require(header.len() == 28, "Unexpected FEP reference field count")?;
    let reference_columns = fields(header, &["Depth", "Client_Sample_ID", "Site ID", "Horizon"])?;
    let analytes = strings(&[
        "DOC",
        "acidity",
        "Al",
        "Ca",
        "H",
        "Mg",
        "K",
        "Na",
        "LOI",
        "pH_CaCl2",
        "pH_water",
        "moisture",
        "total_carbon",
        "total_nitrogen",
    ]);
    let metadata = ["client", "site", "horizon"];
    let mut reference_header = strings(&["sample_id", "client", "site", "horizon"]);
    reference_header.extend(analytes);
    let references = references
        .iter()
        .map(|row| {
            reference_columns
                .iter()
                .map(|&index| nullable(&row[index]))
                .chain(row[14..].iter().map(|cell| nullable(cell)))
                .collect()
        })
        .collect::<Rows>();
    let targets = targets(descriptor)?;
    let mut lookup = strings(&metadata);
    lookup.extend(strings(&targets));
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "client", "site", "horizon"]),
    )?;
    let pattern = Regex::new(r"^[0-9]+-(138a EFG[0-9]+(?:-[0-9]+)?)\s*(?:plastic)?-[0-9]+\.asp$")
        .map_err(invalid)?;
    for (name, filename) in [
        ("direct", "Direct original scans.xlsx"),
        ("indirect", "Indirect original scans.xlsx"),
    ] {
        let mut data = sheet(file(files, filename)?, Some("Combined_data"), None)?;
        // The indirect workbook has two unlabelled columns after its spectral grid.
        require(
            data.first()
                .is_some_and(|h| h.iter().skip(1799).all(String::is_empty)),
            "Unexpected fields after the FEP grid",
        )?;
        for row in &mut data {
            row.truncate(1799);
        }
        let (header, rows) = table(&data)?;
        let key = fields(header, &["Sample_Name"])?[0];
        require(
            header.len() >= 1799,
            "Missing declared FEP spectral columns",
        )?;
        let spectra = rows
            .iter()
            .filter(|row| row[key].ends_with(".asp"))
            .collect::<Vec<_>>();
        let mut groups = HashMap::new();
        let mut keys = Vec::new();
        for row in &spectra {
            let capture = pattern
                .captures(&row[key])
                .ok_or_else(|| invalid("Unrecognized original FEP scan key"))?;
            let key = capture[1].to_owned();
            *groups.entry(key.clone()).or_insert(0) += 1;
            keys.push(vec![key]);
        }
        require(
            groups.values().all(|count| *count == 5),
            "Incomplete original scan replicates",
        )?;
        let joined = join_reference(
            &["sample_id"],
            &lookup,
            &strings(&["sample_id"]),
            &keys,
            &reference_header,
            &references,
            Cardinality::ManyToOne,
        )?;
        let joined = lookup
            .iter()
            .map(|name| joined.str_column(name))
            .collect::<Vec<_>>();
        projection.add(
            descriptor,
            name,
            &header[1..1799],
            "",
            spectra.into_iter().enumerate(),
            |(index, row)| {
                let mut labels = keys[index].clone();
                labels.extend(joined.iter().map(|column| column[index].clone()));
                Ok((row[key].clone(), row[1..1799].to_vec(), labels))
            },
        )?;
    }
    let scan = records(file(files, "FEP_scan.csv")?, ',', 7)?;
    let (header, rows) = table(&scan)?;
    require(rows.len() == 3, "Missing two film scans and summary")?;
    for ((a, b), reported) in rows[0][1..].iter().zip(&rows[1][1..]).zip(&rows[2][1..]) {
        let mean = (number(a)? + number(b)?) * 0.5;
        require(
            (mean - number(reported)?).abs() <= 2e-9,
            "Published film mean differs",
        )?;
    }
    projection.add(
        descriptor,
        "film",
        &header[1..],
        "",
        rows[..2].iter().enumerate(),
        |(index, row)| {
            Ok((
                format!("film:{}", index + 9),
                row[1..].to_vec(),
                vec![String::new(); 4 + targets.len()],
            ))
        },
    )?;
    projection.finish()
}

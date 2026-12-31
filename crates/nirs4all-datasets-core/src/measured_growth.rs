// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source growth and harvest projections.

use std::collections::{BTreeMap, HashMap, HashSet};

use nirs4all_formats::{decode_xlsx_cells, DecodedSheet, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members};
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Rows = Vec<Row>;

const BROILER: &str = "broiler_tissue_nir";
const WHEAT: &str = "spanish_wheat_canopy";
const LAMINAR: &str = "laminar_chlorophyll";

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, BROILER | WHEAT | LAMINAR)
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        BROILER => broiler(files, descriptor),
        WHEAT => wheat(files, descriptor),
        LAMINAR => laminar(files, descriptor),
        _ => Err(Error::UnknownDataset(id.to_owned())),
    }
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

fn variable_names<'a>(descriptor: &'a Value, role: &str) -> Result<Vec<&'a str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing declared reference variables"))?
        .iter()
        .filter(|v| v["role"] == role)
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing reference name"))
        })
        .collect()
}

#[derive(Default)]
struct Scans {
    ranks: HashSet<i64>,
    first: Option<i64>,
    last: Option<i64>,
}

fn broiler(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = file(files, "Mendeley_Data_dataset.zip")?;
    let mut zip = archive(&source.bytes)?;
    let names = [
        "Mendeley_Data_dataset/spectra/sample_spectra.csv",
        "Mendeley_Data_dataset/metadata/samples.csv",
        "Mendeley_Data_dataset/metadata/row_log.csv",
    ];
    let available = members(&mut zip, |name| names.contains(&name))?;
    let mut read = |name| -> Result<Rows> {
        let index = available
            .get(name)
            .ok_or_else(|| invalid(format!("Missing original {name:?}")))?;
        read_delimited_records(&member(&mut zip, *index)?, ',', true, None).map_err(invalid)
    };
    let spectra = read(names[0])?;
    let metadata = read(names[1])?;
    let log = read(names[2])?;
    let (sh, spectra) = table(&spectra)?;
    let (mh, metadata) = table(&metadata)?;
    let (lh, log) = table(&log)?;
    let sc = fields(
        lh,
        &[
            "sample",
            "state",
            "tissue",
            "file",
            "status",
            "scan_in_sample",
            "file_row",
        ],
    )?;
    let mut scans: HashMap<[String; 4], Scans> = HashMap::new();
    let mut all_rows = HashSet::new();
    let mut all_ranks = HashSet::new();
    let mut analysed = 0;
    for row in log {
        let rt = integer(&row[sc[6]])?;
        require(
            all_rows.insert((&row[sc[3]], rt)),
            "Duplicate original broiler scan row",
        )?;
        if row[sc[4]] != "analysed" {
            continue;
        }
        let sample = integer(&row[sc[0]])?.to_string();
        let rank = integer(&row[sc[5]])?;
        require(
            (1..=12).contains(&rank) && all_ranks.insert((sample.clone(), rank)),
            "Invalid original broiler scan rank",
        )?;
        analysed += 1;
        let key = [
            sample,
            row[sc[1]].clone(),
            row[sc[2]].clone(),
            row[sc[3]].clone(),
        ];
        let scan = scans.entry(key).or_default();
        scan.ranks.insert(rank);
        scan.first = Some(scan.first.map_or(rt, |previous| previous.min(rt)));
        scan.last = Some(scan.last.map_or(rt, |previous| previous.max(rt)));
    }
    require(
        log.len() == 9482 && analysed == 9300,
        "Invalid native broiler scan log coverage",
    )?;
    let keys = ["sample", "tissue", "state"];
    require(
        sh.get(..3) == Some(strings(&keys).as_slice()),
        "Unexpected original broiler spectral keys",
    )?;
    let names = [
        "set",
        "position_in_set",
        "scanning_day",
        "scan_time",
        "acquisition_order",
        "file",
        "first_file_row",
        "last_file_row",
    ];
    let references = join_reference(
        &keys,
        &strings(&names),
        sh,
        spectra,
        mh,
        metadata,
        Cardinality::OneToOne,
    )?;
    let annotations = names
        .iter()
        .map(|name| references.str_column(name))
        .collect::<Vec<_>>();
    let mut metadata = strings(&["sample", "tissue"]);
    metadata.extend(strings(&names));
    metadata.extend(strings(&["count", "bird_id", "sample_id"]));
    let mut projection = Projection::new(descriptor, metadata)?;
    let mut portions = HashSet::new();
    let mut birds = HashSet::new();
    projection.add(
        descriptor,
        "Published sample means",
        &sh[3..],
        "",
        spectra.iter().enumerate(),
        |(idx, row)| {
            let [sample, tissue, state] = [&row[0], &row[1], &row[2]];
            let file = &annotations[5][idx];
            let key = [sample.clone(), state.clone(), tissue.clone(), file.clone()];
            let scan = scans
                .get(&key)
                .ok_or_else(|| invalid("Missing original broiler scan group"))?;
            let set = &annotations[0][idx];
            let position = &annotations[1][idx];
            require(
                scan.ranks.len() == 12
                    && scan.first == Some(integer(&annotations[6][idx])?)
                    && scan.last == Some(integer(&annotations[7][idx])?),
                "Original broiler scan bounds differ from sample metadata",
            )?;
            require(
                ["FC", "FT"].contains(&state.as_str())
                    && ["Breast", "Thigh", "Drumstick", "Liver"].contains(&tissue.as_str())
                    && (1..=20).contains(&integer(set)?)
                    && (1..=5).contains(&integer(position)?),
                "Unknown broiler storage, tissue or bird key",
            )?;
            let bird = format!("{set}:{position}");
            require(
                portions.insert((bird.clone(), state, tissue)),
                "Duplicate original bird portion",
            )?;
            birds.insert(bird.clone());
            let mut metadata = strings(&[sample, tissue]);
            metadata.extend(annotations.iter().map(|column| column[idx].clone()));
            metadata.extend([
                scan.ranks.len().to_string(),
                bird,
                sample.clone(),
                state.clone(),
            ]);
            Ok((sample.clone(), row[3..].to_vec(), metadata))
        },
    )?;
    require(
        birds.len() == 100 && scans.len() == 775,
        "Incomplete original broiler bird or sample coverage",
    )?;
    projection.finish()
}

fn worksheet(sheet: &DecodedSheet) -> Result<Rows> {
    let extent = sheet
        .used_extent
        .ok_or_else(|| invalid("Empty growth worksheet"))?;
    let mut rows = vec![vec![String::new(); extent.width as usize]; extent.height as usize];
    for cell in &sheet.cells {
        let value = match &cell.value {
            XlsxCellValue::Empty => continue,
            XlsxCellValue::Text(token)
            | XlsxCellValue::IntegerLexeme { token }
            | XlsxCellValue::Float64 { token, .. } => token.clone(),
            XlsxCellValue::Date {
                rendered: Some(rendered),
                ..
            } => rendered.clone(),
            _ => return Err(invalid("Unsupported source growth worksheet cell")),
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = value;
    }
    rows.retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
    Ok(rows)
}

fn wheat_labels(name: &str) -> Result<Row> {
    let names = match name {
        "Spikes" | "Stem & leaves" | "Total biomass" => {
            let prefix = match name {
                "Spikes" => "spike",
                "Stem & leaves" => "stem_leaf",
                _ => "total",
            };
            return Ok(["biomass", "C", "N", "CN", "N_uptake"]
                .into_iter()
                .map(|name| format!("{prefix}_{name}"))
                .collect());
        }
        name if name.starts_with("Grain") => {
            &["grain_yield", "grain_C", "grain_N", "grain_CN", "N_output"][..]
        }
        name if name.starts_with("Temperature") => {
            &["canopy_temperature", "dry_temperature", "wet_temperature"][..]
        }
        name if name.starts_with("Dualex") => &["Chl", "Flav", "Anth", "NBI"][..],
        name if name.starts_with("GreenSeeker") => &["ndvi"][..],
        _ => return Err(invalid(format!("Unknown native wheat worksheet {name:?}"))),
    };
    Ok(strings(names))
}

struct WheatView {
    keys: Vec<Row>,
    values: Rows,
    fields: Row,
}

fn wheat(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let keys = [
        "year",
        "replication",
        "precedent",
        "plot",
        "water",
        "genotype",
        "nitrogen",
    ];
    let mut spectra = BTreeMap::new();
    let mut final_refs = Vec::new();
    let mut observations = Vec::new();
    let mut common = Vec::new();
    for file in files {
        let book = decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited())
            .map_err(invalid)?;
        for sheet in &book.sheets {
            let title = sheet.name.as_str();
            if title == "Key" {
                continue;
            }
            let rows = worksheet(sheet)?;
            let (header, rows) = table(&rows)?;
            require(header.len() > 8, "Missing original wheat plot fields")?;
            let part = fields(&header[..8], &["Part plant"])?[0];
            let mut observed = HashSet::new();
            let mut plot_keys = Vec::new();
            for row in rows {
                let mut key = row[..8]
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| *index != part)
                    .map(|(_, value)| value.clone())
                    .collect::<Row>();
                for index in [0, 1, 3] {
                    key[index] = integer(&key[index])?.to_string();
                }
                require(
                    key.iter().all(|value| !missing(value)) && observed.insert(key.clone()),
                    "Incomplete or duplicate native wheat plot key",
                )?;
                plot_keys.push(key);
            }
            let view = WheatView {
                keys: plot_keys,
                fields: if title.starts_with("Reflectance") {
                    Vec::new()
                } else {
                    wheat_labels(title)?
                },
                values: rows
                    .iter()
                    .map(|row| row[8..].iter().map(|value| nullable(value)).collect())
                    .collect(),
            };
            let stage = title.rsplit('_').next().unwrap();
            if title.starts_with("Reflectance") {
                require(
                    rows.iter().all(|row| row[part] == "Canopy")
                        && header.len() == 744
                        && header[8..]
                            .iter()
                            .zip(339..1075)
                            .all(|(value, band)| integer(value).ok() == Some(band)),
                    "Unexpected native wheat canopy wavelengths",
                )?;
                if common.is_empty() {
                    common = header[8..].to_vec();
                }
                require(
                    spectra.insert(stage.to_owned(), view).is_none(),
                    "Repeated original wheat growth stage",
                )?;
            } else {
                require(
                    header.len() == 8 + view.fields.len(),
                    "Unexpected original wheat reference width",
                )?;
                if stage.starts_with("GS") {
                    observations.push((stage.to_owned(), view));
                } else {
                    final_refs.push(view);
                }
            }
        }
    }
    require(
        spectra.len() == 5 && final_refs.len() == 4 && observations.len() == 9,
        "Incomplete original wheat field components",
    )?;
    let universe = final_refs[0].keys.iter().collect::<HashSet<_>>();
    require(
        universe.len() == 192
            && final_refs
                .iter()
                .chain(observations.iter().map(|(_, data)| data))
                .all(|table| table.keys.iter().collect::<HashSet<_>>() == universe),
        "Inconsistent original wheat plot design",
    )?;
    let mut metadata = variable_names(descriptor, "metadata")?;
    metadata.push("sample_id");
    let targets = variable_names(descriptor, "target")?;
    let mut rows = Vec::new();
    for (stage, view) in spectra {
        let mut assembled = HashMap::new();
        for table in final_refs.iter().chain(
            observations
                .iter()
                .filter(|(reference_stage, _)| reference_stage == &stage)
                .map(|(_, data)| data),
        ) {
            let indexed = table
                .keys
                .iter()
                .zip(&table.values)
                .collect::<HashMap<_, _>>();
            for (key, output) in view.keys.iter().map(|key| (key, indexed.get(key).copied())) {
                let output = output.ok_or_else(|| invalid("Unmatched original wheat plot"))?;
                let row = assembled.entry(key).or_insert_with(HashMap::new);
                for (field, value) in table.fields.iter().zip(output) {
                    require(
                        row.insert(field.as_str(), value.as_str()).is_none(),
                        "Conflicting wheat measurement columns",
                    )?;
                }
            }
        }
        let mut excluded = 0;
        for (key, spectrum) in view.keys.iter().zip(view.values) {
            if spectrum.iter().all(|value| missing(value)) {
                excluded += 1;
                continue;
            }
            let sample = format!("{}:plot:{}", key[0], key[3]);
            let measurements = assembled
                .get(key)
                .ok_or_else(|| invalid("Missing native wheat observations"))?;
            let mut labels = Vec::new();
            for field in metadata.iter().chain(&targets) {
                let value = if let Some(position) = keys.iter().position(|name| name == field) {
                    key[position].as_str()
                } else {
                    match *field {
                        "sample_id" => &sample,
                        "stage" => &stage,
                        name => measurements.get(name).copied().unwrap_or_default(),
                    }
                };
                labels.push(value.to_owned());
            }
            rows.push((format!("{sample}:{stage}"), spectrum, labels));
        }
        require(
            excluded == if stage == "GS32" { 9 } else { 0 },
            "Changed original wheat canopy coverage",
        )?;
    }
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    projection.add(descriptor, "canopy", &common, "", rows, Ok)?;
    projection.finish()
}

fn laminar(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let source = |name| -> Result<Rows> {
        read_delimited_records(&file(files, name)?.bytes, '\t', true, None).map_err(invalid)
    };
    let tissue = source("01_2025Lhotakova_et_al_All leaves_LMA_PhotosTissues.txt")?;
    let full = source("01_2025Lhotakova_et_al_All leaves_chlorophyll_meters.txt")?;
    let test = source("01_2025Lhotakova_et_al_Floodplain_validation.txt")?;
    let anatomy = source("01_2025Lhotakova_et_al_Laminar_Chlm_anatomy.txt")?;
    let bio = source("01_2025Lhotakova_et_al_Laminar_Chlm_biophys.txt")?;
    let category = source("02_2024Lhotakova_et_al_Laminar_LA_HA.txt")?;
    let (full_header, full) = table(&full)?;
    let (validation_header, validation) = table(&test)?;
    let (tissue_header, tissues) = table(&tissue)?;
    require(
        full.len() == 1095
            && validation.len() == 233
            && tissues.len() == 70
            && full_header.len() == 2164
            && validation_header.len() == 2161
            && full_header[13].is_char_boundary(1)
            && validation_header[10].is_char_boundary(1),
        "Unexpected original chlorophyll survey tables",
    )?;
    let retained = full
        .iter()
        .enumerate()
        .filter(|(_, row)| row[13..].iter().any(|cell| !missing(cell)))
        .collect::<Vec<_>>();
    require(retained.len() == 193, "Changed laminar spectral coverage")?;

    let raw_labels = |header: &[String], row: &[String], width| {
        header[..width]
            .iter()
            .zip(&row[..width])
            .map(|(name, value)| {
                let name = match name.as_str() {
                    "Leaf type" => "leaf_type",
                    "Needle age" => "needle_age",
                    _ => name,
                };
                (name.to_owned(), nullable(value))
            })
            .collect::<HashMap<String, String>>()
    };
    let mut information = retained
        .iter()
        .map(|(_, row)| {
            let mut labels = raw_labels(full_header, row, 13);
            let taxon = labels["Species"].replace("Scleromorphic_HY_", "Ficus_");
            labels.insert("taxon".into(), taxon);
            labels
        })
        .collect::<Vec<_>>();

    let meters = ["CCMCFR", "Dxvalues", "SPADvalues"];
    let fingerprints = ["Year", "DOY", "Species", "CCMCFR", "Dxvalues", "SPADvalues"];
    let near = |a: &str, b: &str, eps: f64| -> bool {
        (missing(a) && missing(b))
            || a.parse::<f64>()
                .ok()
                .zip(b.parse::<f64>().ok())
                .is_some_and(|(a, b)| (a - b).abs() <= eps)
    };
    for (source, begin) in [(&anatomy, Some(9)), (&bio, Some(8)), (&category, None)] {
        let (header, references) = table(source)?;
        let positions = fields(header, &fingerprints)?;
        let output = if let Some(begin) = begin {
            require(
                header.len() >= begin,
                "Missing original chlorophyll reference columns",
            )?;
            (begin..header.len()).collect::<Vec<_>>()
        } else {
            fields(header, &["Anth_category"])?
        };
        let chl = header.iter().position(|field| field == "TotalChl_ugcm2");
        let mut matched = HashSet::new();
        for row in references {
            let hits = information
                .iter()
                .enumerate()
                .filter(|(_, target)| {
                    near(&target["Year"], &row[positions[0]], 0.0)
                        && near(&target["DOY"], &row[positions[1]], 0.0)
                        && target["taxon"] == row[positions[2]]
                        && meters
                            .iter()
                            .zip(&positions[3..])
                            .all(|(&key, &idx)| near(&target[key], &row[idx], 0.005001))
                })
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            let [index] = hits.as_slice() else {
                return Err(invalid("Ambiguous original leaf meter fingerprint"));
            };
            require(matched.insert(*index), "Repeated original leaf meter match")?;
            let found = &mut information[*index];
            if let Some(chl) = chl {
                require(
                    near(&found["TotalChl_ugcm2"], &row[chl], 0.0051),
                    "Conflicting matched leaf chlorophyll assay",
                )?;
            }
            for &column in &output {
                require(
                    found
                        .insert(header[column].clone(), nullable(&row[column]))
                        .is_none(),
                    "Repeated reference field for matched leaf",
                )?;
            }
        }
    }

    let keys = fields(
        tissue_header,
        &[
            "Anatomy",
            "Year",
            "DOY",
            "Species",
            "LMA_mgcm2",
            "Mesophyll_area_fraction",
            "Non_photos_area_fraction",
            "Photo_NonPhoto_ratio",
        ],
    )?;
    let mut tissue_matches = HashSet::new();
    for row in tissues.iter().filter(|row| row[keys[0]] == "Laminar") {
        let native_lma = number(&row[keys[4]])?;
        let hits = information
            .iter()
            .enumerate()
            .filter(|(_, target)| {
                near(&target["Year"], &row[keys[1]], 0.0)
                    && near(&target["DOY"], &row[keys[2]], 0.0)
                    && target["taxon"] == row[keys[3]]
                    && target
                        .get("LMA_gcm2")
                        .and_then(|value| value.parse::<f64>().ok())
                        .is_some_and(|lma| (lma * 1e7).round_ties_even() / 1e4 == native_lma)
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let [index] = hits.as_slice() else {
            return Err(invalid("Ambiguous original laminar tissue fingerprint"));
        };
        let labels = &mut information[*index];
        require(
            tissue_matches.insert(*index)
                && labels
                    .get("Leaf_Thickness_um")
                    .is_some_and(|value| !missing(value))
                && (number(&row[keys[5]])? + number(&row[keys[6]])? - 1.0).abs() <= 1e-8,
            "Inconsistent original laminar tissue references",
        )?;
        for &idx in &keys[5..] {
            labels.insert(tissue_header[idx].clone(), nullable(&row[idx]));
        }
    }
    require(
        tissue_matches.len() == 16
            && information
                .iter()
                .all(|row| row.get("LMA_gcm2").is_some_and(|v| !missing(v)))
            && information
                .iter()
                .filter(|row| row.get("Leaf_Thickness_um").is_some_and(|v| !missing(v)))
                .count()
                == 60,
        "Incomplete original laminar assay coverage",
    )?;

    let metadata = variable_names(descriptor, "metadata")?;
    let targets = variable_names(descriptor, "target")?;
    let values = |record: &HashMap<String, String>| {
        metadata
            .iter()
            .chain(&targets)
            .map(|name| record.get(*name).cloned().unwrap_or_default())
            .collect::<Row>()
    };
    let mut projection = Projection::new(descriptor, strings(&metadata))?;
    projection.add(
        descriptor,
        "survey",
        &full_header[13..],
        &full_header[13][..1],
        retained.into_iter().zip(&information),
        |((index, row), record)| {
            Ok((
                format!("survey:{}", index + 2),
                row[13..].iter().map(|value| nullable(value)).collect(),
                values(record),
            ))
        },
    )?;
    projection.add(
        descriptor,
        "validation",
        &validation_header[10..],
        &validation_header[10][..1],
        validation.iter().enumerate(),
        |(index, row)| {
            let record = raw_labels(validation_header, row, 10);
            Ok((
                format!("validation:{}", index + 2),
                row[10..].iter().map(|value| nullable(value)).collect(),
                values(&record),
            ))
        },
    )?;
    projection.finish()
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Source projections for measured Wave 4 tables and workbooks.

use std::collections::{BTreeMap, HashMap, HashSet};

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_simple::{file, number, require, sheet, strings, table, Projection};
use crate::{Error, Result};

const TECHNOSOLS: &str = "brejui_technosols";
const PROFILES: &str = "profile_imaging_swir";
const OASIS: &str = "oasis_soil_vnir";
const TILDEN: &str = "tilden_leaf_means";
const BROADLEAVES: &str = "finland_broadleaf_views";
const FUEL: &str = "household_fuel_ftir";
const BEIJING: &str = "beijing_leaf_optics";
const DTPA: &str = "dtpa_soil_metals";

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        TECHNOSOLS | PROFILES | OASIS | TILDEN | BROADLEAVES | FUEL | BEIJING | DTPA
    )
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("Wave 4 original: {error}"))
}

fn records(files: &[BrowserFile], name: &str, delimiter: char) -> Result<Vec<Vec<String>>> {
    read_delimited_records(&file(files, name)?.bytes, delimiter, true, None).map_err(invalid)
}

fn position(header: &[String], name: &str) -> Result<usize> {
    header
        .iter()
        .position(|field| field == name)
        .ok_or_else(|| invalid(format!("Missing original header {name:?}")))
}

fn target_columns(descriptor: &Value) -> Result<Vec<&str>> {
    descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing variable declarations"))?
        .iter()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing target name"))
        })
        .collect()
}

fn technosols(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "id", "area", "years_of_accumulation"]),
    )?;
    let targets = target_columns(descriptor)?;
    let mut references = BTreeMap::new();
    for (name, filename) in [("nir", "nir.csv"), ("mir", "mir.csv")] {
        let mut rows = records(files, filename, ',')?;
        let header = rows
            .first_mut()
            .ok_or_else(|| invalid("Empty technosol table"))?;
        for (original, renamed) in [("pH H2O", "pH_H2O"), ("pH KCl", "pH_KCl")] {
            let index = position(header, original)?;
            header[index] = renamed.into();
        }
        let (header, data) = table(&rows)?;
        let native = header
            .get(..28)
            .ok_or_else(|| invalid("Missing technosol reference columns"))?;
        let id = position(native, "id")?;
        let area = position(native, "area")?;
        let target_indices = targets
            .iter()
            .map(|name| position(native, name))
            .collect::<Result<Vec<_>>>()?;
        let mut counts = HashMap::new();
        projection.add(descriptor, name, &header[28..], "", data, |row| {
            let key = &row[id];
            let zone = &row[area];
            require(
                key.split_once('-')
                    .is_some_and(|(stem, _)| stem.eq_ignore_ascii_case(zone)),
                "Technosol ID disagrees with its area",
            )?;
            *counts.entry(zone.clone()).or_insert(0) += 1;
            let mut labels = vec![
                key.clone(),
                key.clone(),
                zone.clone(),
                zone.trim_start_matches('s').into(),
            ];
            labels.extend(
                target_indices
                    .iter()
                    .map(|&index| {
                        if row[index].is_empty() || row[index].eq_ignore_ascii_case("nan") {
                            Ok(String::new())
                        } else {
                            number(&row[index]).map(|value| value.to_string())
                        }
                    })
                    .collect::<Result<Vec<_>>>()?,
            );
            if name == "nir" {
                references.insert(key.clone(), labels.clone());
            } else {
                require(
                    references.get(key) == Some(&labels),
                    "Technosol chemistry differs between modalities",
                )?;
            }
            Ok((key.clone(), row[28..].to_vec(), labels))
        })?;
        require(
            counts.len() == 3
                && ["s2", "s10", "s40"]
                    .iter()
                    .all(|&area| counts.get(area) == Some(&40)),
            "Unexpected technosol area membership",
        )?;
    }
    projection.finish()
}

fn profiles(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "sample"]))?;
    let targets = target_columns(descriptor)?;
    let axis: Vec<_> = (1..=256).map(|value| value.to_string()).collect();
    let headings: Vec<_> = axis.iter().map(|value| format!("band{value}")).collect();
    let mut texture = BTreeMap::new();
    let mut different = HashSet::new();
    let texture_rows = records(files, "Texture_spectra.csv", ',')?;
    let tcn_rows = records(files, "tcn_spectra.csv", ',')?;
    for (source, rows, other) in [
        ("texture", &texture_rows, &tcn_rows),
        ("tcn", &tcn_rows, &texture_rows),
    ] {
        let (header, data) = table(rows)?;
        let first_band = position(header, "band1")?;
        require(
            header[first_band..] == headings,
            "Unexpected profile band labels",
        )?;
        let native = &header[..first_band];
        let sample_idx = position(native, "sample")?;
        let target_indices: Vec<_> = targets
            .iter()
            .map(|name| native.iter().position(|field| field == name))
            .collect();
        require(
            target_indices.iter().any(Option::is_some),
            "Missing profile targets",
        )?;
        // Both assays describe the same samples. Keep each instrument's own
        // spectra and join the complementary assays by the native sample key.
        let missing: Vec<String> = targets
            .iter()
            .zip(&target_indices)
            .filter(|(_, idx)| idx.is_none())
            .map(|(name, _)| name.to_string())
            .collect();
        let (other_header, other_data) = table(other)?;
        let joined = crate::measured_simple::join_reference(
            &["sample"],
            &missing,
            header,
            data,
            other_header,
            other_data,
            nirs4all_io_core::spec::enums::Cardinality::OneToOne,
        )?;
        let complementary: Vec<_> = missing.iter().map(|name| joined.str_column(name)).collect();
        projection.add(
            descriptor,
            source,
            &axis,
            "",
            data.iter().enumerate(),
            |(row_index, row)| {
                let sample = &row[sample_idx];
                let values = &row[first_band..];
                let numeric = values
                    .iter()
                    .map(|value| number(value))
                    .collect::<Result<Vec<_>>>()?;
                if source == "texture" {
                    texture.insert(sample.clone(), numeric);
                } else {
                    let other = texture
                        .get(sample)
                        .ok_or_else(|| invalid("Unpaired profile sample"))?;
                    if *other != numeric {
                        let sample_number = number(sample)?;
                        require(
                            sample_number.fract() == 0.0,
                            "Invalid profile sample number",
                        )?;
                        different.insert(sample_number as i64);
                    }
                }
                let sample_id = format!("profile:{sample}");
                let mut labels = vec![sample_id.clone(), sample.clone()];
                let mut fields = complementary.iter();
                for index in &target_indices {
                    labels.push(match index {
                        Some(i) => row[*i].clone(),
                        None => fields.next().unwrap()[row_index].clone(),
                    });
                }
                Ok((format!("{source}:{sample_id}"), values.to_vec(), labels))
            },
        )?;
    }
    require(
        different == HashSet::from([22, 276, 299, 322]),
        "Unexpected discrepancies between profile measurements",
    )?;
    projection.finish()
}

fn oasis(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = sheet(
        file(files, "Soil hyperspectral.xlsx")?,
        None,
        Some((83, 2151)),
    )?;
    let (header, data) = table(&rows)?;
    require(
        header.iter().zip(350..=2500).all(|(value, expected)| {
            value
                .parse::<f64>()
                .is_ok_and(|value| value == f64::from(expected))
        }),
        "Unexpected Oasis wavelengths",
    )?;
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(
        descriptor,
        "soil",
        header,
        "",
        data.iter().enumerate(),
        |(row, values)| Ok((format!("sheet1:{}", row + 2), values.clone(), Vec::new())),
    )?;
    projection.finish()
}

fn tilden(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["OTU"]))?;
    let mut inventory = HashSet::new();
    for (source, filename) in [
        (
            "continuum",
            "Griffith-etal-2022-Tilden-ASD-spectra-corrected-means-continuum-removal.csv",
        ),
        (
            "corrected",
            "Griffith-etal-2022-Tilden-ASD-spectra-corrected-means.csv",
        ),
    ] {
        let rows = records(files, filename, ',')?;
        let (header, data) = table(&rows)?;
        let species = position(header, "Species")?;
        let region = position(header, "CFP_Region")?;
        let otu = position(header, "OTU")?;
        let mut keys = HashSet::new();
        let target_indices = target_columns(descriptor)?
            .into_iter()
            .map(|name| position(header, name))
            .collect::<Result<Vec<_>>>()?;
        let axis: Vec<_> = header[species + 1..]
            .iter()
            .map(|label| label.strip_prefix("X_").unwrap_or(label).to_owned())
            .collect();
        projection.add(descriptor, source, &axis, "", data, |row| {
            let id = format!("{}|{}|{}", row[region], row[otu], row[species]);
            keys.insert(id.clone());
            let labels = std::iter::once(row[otu].clone())
                .chain(target_indices.iter().map(|&index| row[index].clone()))
                .collect();
            Ok((id, row[species + 1..].to_vec(), labels))
        })?;
        require(
            data.iter()
                .map(|row| &row[region])
                .collect::<HashSet<_>>()
                .len()
                == 12
                && data
                    .iter()
                    .map(|row| &row[species])
                    .collect::<HashSet<_>>()
                    .len()
                    == 518,
            "Unexpected Tilden region or species coverage",
        )?;
        if source == "continuum" {
            inventory = keys;
        } else {
            require(inventory == keys, "Unpaired Tilden regional means")?;
        }
    }
    projection.finish()
}

fn broadleaves(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let samples = records(files, "samples.csv", ';')?;
    let (header, rows) = table(&samples)?;
    let keys =
        ["species", "tree_nr", "crown_position", "sample_nr"].map(|key| position(header, key));
    let [species, tree, crown, sample] = keys;
    let (species, tree, crown, sample) = (species?, tree?, crown?, sample?);
    let mut inventory = HashSet::new();
    let mut groups = HashMap::new();
    for row in rows {
        let group = (&row[species], &row[tree], &row[crown]);
        require(
            inventory.insert((group, &row[sample])),
            "Repeated leaf inventory key",
        )?;
        *groups.entry(group).or_insert(0) += 1;
    }
    require(
        rows.len() == 192 && groups.values().all(|count| *count == 3),
        "Unexpected leaf inventory",
    )?;
    let headings: Vec<_> = (350..=2500).map(|value| format!("wl{value}")).collect();
    let mut projection = Projection::new(descriptor, Vec::new())?;
    for source in [
        "transmittance_abaxial",
        "transmittance_adaxial",
        "reflectance_abaxial",
        "reflectance_adaxial",
    ] {
        let rows = records(files, &format!("{source}.csv"), ',')?;
        let (header, data) = table(&rows)?;
        require(header == &headings, "Unexpected broadleaf wavelengths")?;
        // Spectrum tables do not carry the keys of the separate sample inventory.
        projection.add(
            descriptor,
            source,
            header,
            "wl",
            data.iter().enumerate(),
            |(index, values)| {
                Ok((
                    format!("{source}:{}", index + 2),
                    values.clone(),
                    Vec::new(),
                ))
            },
        )?;
    }
    projection.finish()
}

fn fuel(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let rows = records(files, "Mean_Spectra.csv", ',')?;
    let (header, data) = table(&rows)?;
    let phase = position(header, "Phase")?;
    let fuel = position(header, "Fuel Type")?;
    let mean = position(header, "mean")?;
    require(header.len() > 2, "Missing fuel wavenumbers")?;
    let mut groups = Vec::<((String, String), Vec<&Vec<String>>)>::new();
    let mut indices = HashMap::new();
    for row in data {
        let key = (row[fuel].clone(), row[phase].clone());
        let index = *indices.entry(key.clone()).or_insert_with(|| {
            groups.push((key, Vec::new()));
            groups.len() - 1
        });
        groups[index].1.push(row);
    }
    let axis: Vec<_> = groups
        .first()
        .ok_or_else(|| invalid("Missing fuel groups"))?
        .1
        .iter()
        .map(|row| row[2].clone())
        .collect();
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(
        descriptor,
        "means",
        &axis,
        "",
        groups,
        |((fuel, phase), rows)| {
            require(
                rows.iter().map(|row| &row[2]).eq(axis.iter()),
                "Fuel groups have different wavenumber axes",
            )?;
            Ok((
                format!("{fuel}:{phase}"),
                rows.iter().map(|row| row[mean].clone()).collect(),
                vec![fuel, phase],
            ))
        },
    )?;
    projection.finish()
}

fn beijing(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["worksheet_column"]))?;
    for (source, filename) in [
        ("reflectance", "Reflectance.xlsx"),
        ("transmittance", "Transmittance.xlsx"),
    ] {
        let rows = sheet(file(files, filename)?, None, Some((2001, 854)))?;
        let axis: Vec<_> = rows.iter().map(|row| row[0].clone()).collect();
        require(
            axis.iter()
                .zip(400..=2400)
                .all(|(value, expected)| value.parse::<f64>() == Ok(f64::from(expected))),
            "Unexpected Beijing wavelengths",
        )?;
        projection.add(descriptor, source, &axis, "", 1..854, |column| {
            let index = column + 1;
            Ok((
                format!("{source}_{index}"),
                rows.iter().map(|row| row[column].clone()).collect(),
                vec![index.to_string()],
            ))
        })?;
    }
    projection.finish()
}

fn dtpa(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let workbook = file(files, "NIR_soil_CuFeMgZn_dataset.xlsx")?;
    let waves = sheet(workbook, Some("Wavelengths"), None)?;
    let axis: Vec<_> = waves.iter().skip(1).map(|row| row[0].clone()).collect();
    let numeric_axis = axis
        .iter()
        .map(|value| number(value))
        .collect::<Result<Vec<_>>>()?;
    let targets = target_columns(descriptor)?;
    let mut projection = Projection::new(descriptor, strings(&["element", "curve_group"]))?;
    let mut curves = HashSet::new();
    for symbol in ["Cu", "Fe", "Mg", "Zn"] {
        let rows = sheet(
            workbook,
            Some(symbol),
            Some((if symbol == "Zn" { 192 } else { 181 }, 1558)),
        )?;
        let (header, data) = table(&rows)?;
        let target_name = format!("{symbol}_mg_kg");
        require(
            header[0] == target_name && header[1..].len() == numeric_axis.len(),
            "Unexpected soil assay header",
        )?;
        for (label, &wavelength) in header[1..].iter().zip(&numeric_axis) {
            require(
                number(label)? == wavelength.round_ties_even(),
                "Soil assay band labels disagree with the independent wavelength array",
            )?;
        }
        projection.add(
            descriptor,
            &symbol.to_lowercase(),
            &axis,
            "",
            data.iter().enumerate(),
            |(index, row)| {
                let mut bytes = Vec::with_capacity(numeric_axis.len() * 8);
                for token in &row[1..] {
                    bytes.extend_from_slice(&number(token)?.to_le_bytes());
                }
                let curve = sha256_hex_bytes(&bytes);
                curves.insert(curve.clone());
                let mut labels = vec![symbol.to_owned(), curve];
                labels.extend(targets.iter().map(|&target| {
                    if target == target_name {
                        row[0].clone()
                    } else {
                        String::new()
                    }
                }));
                Ok((format!("{symbol}:{}", index + 2), row[1..].to_vec(), labels))
            },
        )?;
    }
    require(curves.len() == 243, "Unexpected DTPA spectral overlap")?;
    projection.finish()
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
        TECHNOSOLS => technosols(files, descriptor),
        PROFILES => profiles(files, descriptor),
        OASIS => oasis(files, descriptor),
        TILDEN => tilden(files, descriptor),
        BROADLEAVES => broadleaves(files, descriptor),
        FUEL => fuel(files, descriptor),
        BEIJING => beijing(files, descriptor),
        DTPA => dtpa(files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

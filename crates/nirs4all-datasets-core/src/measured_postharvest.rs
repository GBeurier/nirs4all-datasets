// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original point, image-mean and reference spectra with native specimen keys.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Seek};
use std::path::{Component, Path};

use nirs4all_formats::{read_arrays, ArrayFile, ArrayValues};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::Result;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "beef_protein_patties"
            | "cinnamon_adulteration"
            | "turmeric_wheat"
            | "sameer_ftir"
            | "sispec_snow"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if id == "sameer_ftir" {
        return sameer(files, descriptor);
    }
    let [source] = files else {
        return Err(invalid("Expected one original ZIP"));
    };
    let mut zip = ZipArchive::new(Cursor::new(source.bytes.as_slice())).map_err(invalid)?;
    project_zip(id, &mut zip, descriptor)
}

/// Project the measured members of a ZIP64 archive through a seekable input.
pub(crate) fn project_zip<R: Read + Seek>(
    id: &str,
    zip: &mut ZipArchive<R>,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let names = inventory(zip)?;
    match id {
        "turmeric_wheat" => turmeric(zip, &names, descriptor),
        "cinnamon_adulteration" => cinnamon(zip, &names, descriptor),
        "beef_protein_patties" => burgers(zip, &names, descriptor),
        "sispec_snow" => snow(zip, &names, descriptor),
        _ => Err(invalid("Unknown postharvest ZIP recipe")),
    }
}

fn inventory<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Result<BTreeMap<String, usize>> {
    require(
        zip.len() <= 3000,
        "Unexpected postharvest archive inventory",
    )?;
    let mut names = BTreeMap::new();
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(invalid)?;
        let name = entry.name().map_err(invalid)?.into_owned();
        require(
            !entry.is_symlink()
                && !name.contains(['\\', ':'])
                && Path::new(&name)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_))),
            "Invalid postharvest archive member",
        )?;
        require(
            names.insert(name, index).is_none(),
            "Duplicate postharvest archive member",
        )?;
    }
    Ok(names)
}

fn one_member(
    names: &BTreeMap<String, usize>,
    pick: impl Fn(&str) -> bool,
) -> Result<(&str, usize)> {
    let mut matches = names.iter().filter(|(name, _)| pick(name));
    let (name, index) = matches
        .next()
        .ok_or_else(|| invalid("Missing postharvest source member"))?;
    require(
        matches.next().is_none(),
        "Ambiguous postharvest source member",
    )?;
    Ok((name, *index))
}

fn read_member<R: Read + Seek>(zip: &mut ZipArchive<R>, index: usize) -> Result<Vec<u8>> {
    let mut entry = zip.by_index(index).map_err(invalid)?;
    let size = entry.size();
    require(
        entry.is_file() && size <= 24_000_000,
        "Unexpected postharvest member size",
    )?;
    let mut bytes = Vec::with_capacity(size as usize);
    (&mut entry)
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(invalid)?;
    require(
        bytes.len() as u64 == size,
        "Original member length mismatch",
    )?;
    Ok(bytes)
}

fn spice_code(id: &str, label: &str, series: &str) -> Result<String> {
    let (dose, sample) = id
        .strip_prefix(series)
        .and_then(|code| code.split_once('S'))
        .ok_or_else(|| invalid("Invalid spice specimen key"))?;
    require(
        !dose.is_empty()
            && dose.bytes().all(|b| b.is_ascii_digit())
            && sample.len() == 2
            && sample.bytes().all(|b| b.is_ascii_digit()),
        "Invalid spice specimen key",
    )?;
    let expected = dose.parse::<u32>().map_err(invalid)?;
    let label = label.trim();
    let percent = if let Some(percent) = label.strip_suffix('%') {
        number(percent)?
    } else {
        100.0 * number(label)?
    };
    require(
        (f64::from(expected) - percent).abs() < 1e-10,
        "Conflicting spice dose",
    )?;
    Ok(expected.to_string())
}

fn turmeric<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "series",
            "adulterant",
            "cie_L",
            "cie_a",
            "cie_b",
        ]),
    )?;
    let mut atr_keys = HashMap::new();
    for (name, suffix, start) in [
        ("atr", "/FTIR_Data.csv", 1),
        ("hunterlab", "/Hunter_Lab_colorimeter.csv", 4),
    ] {
        let (_, index) = one_member(names, |path| path.ends_with(suffix))?;
        let rows =
            read_delimited_records(&read_member(zip, index)?, ',', true, None).map_err(invalid)?;
        let (header, data) = rows
            .split_first()
            .ok_or_else(|| invalid("Missing turmeric table"))?;
        let stop = fields(header, &["Target"])?[0];
        require(
            stop > start
                && header.iter().filter(|name| *name == "Target").count() == 1
                && data.iter().all(|row| row.len() > stop),
            "Invalid turmeric spectral layout",
        )?;
        let cie = if start == 4 {
            fields(header, &["L*", "a*", "b*"])?
        } else {
            Vec::new()
        };
        projection.add(descriptor, name, &header[start..stop], "", data, |row| {
            require(
                row[stop + 1..].iter().all(|v| v.trim().is_empty()),
                "Unexpected trailing turmeric columns",
            )?;
            let key = row[0].clone();
            let dose = spice_code(&key, &row[stop], "T")?;
            let material = if dose == "0" { "pure" } else { "wheat_flour" };
            let mut labels = vec![key.clone(), "T".into(), material.into()];
            let observation = if start == 1 {
                require(
                    atr_keys.insert(key.clone(), dose.clone()).is_none(),
                    "Duplicate turmeric specimen",
                )?;
                labels.extend([String::new(), String::new(), String::new()]);
                key
            } else {
                require(
                    atr_keys.remove(&key).as_ref() == Some(&dose),
                    "Turmeric modalities disagree",
                )?;
                for &column in &cie {
                    number(&row[column])?;
                    labels.push(row[column].clone());
                }
                format!("hunterlab_{key}")
            };
            for value in &row[start..stop] {
                number(value)?;
            }
            labels.push(dose);
            Ok((observation, row[start..stop].to_vec(), labels))
        })?;
    }
    require(atr_keys.is_empty(), "Missing turmeric HunterLab spectra")?;
    projection.finish()
}

fn cinnamon<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let mut axis = Vec::new();
    let mut spectra = Vec::new();
    let mut pure = HashSet::new();
    for (folder, series, material) in [
        ("Peanut", "CP", "peanut_shell"),
        ("Walnut", "CW", "walnut_shell"),
        ("Wood_Dust", "CD", "wood_dust"),
    ] {
        let segment = format!("/{folder}/FTIR/");
        let (name, index) = one_member(names, |path| {
            path.contains(&segment) && path.ends_with(".xlsx")
        })?;
        let book = BrowserFile {
            name: name.into(),
            bytes: read_member(zip, index)?,
        };
        let rows = sheet(&book, None, None)?;
        let (header, data) = table(&rows)?;
        require(
            header.first().is_some_and(|x| x == "sample_name")
                && header.last().is_some_and(|x| x == "category"),
            "Unexpected cinnamon FTIR headers",
        )?;
        let last = header.len() - 1;
        let grid = header[1..last]
            .iter()
            .map(|x| number(x))
            .collect::<Result<Vec<_>>>()?;
        require(axis.is_empty() || axis == grid, "Cinnamon FTIR axes differ")?;
        axis = grid;
        for row in data {
            let key = row[0].clone();
            let dose = spice_code(&key, &row[last], series)?;
            let values = row[1..last]
                .iter()
                .map(|x| number(x))
                .collect::<Result<Vec<_>>>()?;
            let material = if dose == "0" {
                let signature: Vec<_> = values
                    .iter()
                    .map(|&x| if x == 0.0 { 0 } else { x.to_bits() })
                    .collect();
                require(pure.insert(signature), "Repeated pure cinnamon control")?;
                "pure"
            } else {
                material
            };
            spectra.push((
                key.clone(),
                values,
                vec![key, series.into(), material.into(), dose],
            ));
        }
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "series"]))?;
    let axis: Vec<_> = axis.iter().map(f64::to_string).collect();
    projection.add(
        descriptor,
        "atr",
        &axis,
        "",
        spectra,
        |(key, values, fields)| Ok((key, values.iter().map(f64::to_string).collect(), fields)),
    )?;
    projection.finish()
}

fn mat_numbers<'a>(book: &'a ArrayFile, name: &str) -> Result<(&'a [usize], &'a [f64])> {
    let mut arrays = book.arrays.iter().filter(|a| a.name == name);
    let array = arrays
        .next()
        .ok_or_else(|| invalid(format!("Missing MATLAB array {name}")))?;
    require(arrays.next().is_none(), "Ambiguous MATLAB array name")?;
    let ArrayValues::Numbers(values) = array.values.as_ref().map_err(invalid)? else {
        return Err(invalid("Expected a numeric MATLAB array"));
    };
    Ok((&array.shape, &values.values))
}

fn integer(n: f64) -> Result<i64> {
    require(
        n.is_finite() && n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_992.0,
        "Expected an exact integer formulation code",
    )?;
    Ok(n as i64)
}

fn burgers<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "replicate",
            "serial",
            "temperature",
            "acquired",
            "integration_time",
            "mask_member",
        ]),
    )?;
    let (_, index) = one_member(names, |path| path == "Burger_Dataset/microNIR/All_data.csv")?;
    let mut rows =
        read_delimited_records(&read_member(zip, index)?, ';', true, None).map_err(invalid)?;
    rows.retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
    let (header, data) = table(&rows)?;
    let columns = fields(
        header,
        &[
            "sample_code",
            "sample_protein",
            "sample_percentage",
            "Instrument Serial Number",
            "Temperature",
            "Timestamp",
            "Integration Time",
        ],
    )?;
    let [code, protein, percent, end, temperature, timestamp, integration] = columns[..] else {
        return Err(invalid("Invalid burger point metadata"));
    };
    let mut points = HashMap::new();
    projection.add(descriptor, "micronir", &header[3..end], "", data, |row| {
        let key = row[code].trim();
        let (sample, replicate) = key
            .strip_suffix(".sam")
            .and_then(|s| s.split_once('-'))
            .ok_or_else(|| invalid("Invalid burger point identifier"))?;
        require(
            sample.len() == 5 && sample.bytes().all(|b| b.is_ascii_digit()),
            "Invalid burger specimen key",
        )?;
        let repeat = replicate.parse::<u32>().map_err(invalid)?;
        require(
            replicate.len() == 1 && (1..=5).contains(&repeat),
            "Invalid burger replicate",
        )?;
        let formulation = integer(number(&row[protein].replace(',', "."))?)?;
        let dose = number(&row[percent].replace(',', "."))?;
        let group = points
            .entry(sample.to_owned())
            .or_insert((formulation, dose, 0u8));
        let mask = 1u8 << (repeat - 1);
        require(
            group.0 == formulation && group.1 == dose && group.2 & mask == 0,
            "Conflicting burger point formulations or replicates",
        )?;
        group.2 |= mask;
        let values = row[3..end]
            .iter()
            .map(|value| {
                let value = value.trim().replace(',', ".");
                number(&value)?;
                Ok(value)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((
            key.into(),
            values,
            vec![
                sample.into(),
                replicate.into(),
                row[end].trim().into(),
                row[temperature].trim().replace(',', "."),
                row[timestamp].trim().into(),
                row[integration].trim().replace(',', "."),
                String::new(),
                format!("P{formulation}"),
                dose.to_string(),
            ],
        ))
    })?;
    let (_, index) = one_member(names, |path| {
        path == "Burger_Dataset/HSI/meanSpectra/All_mean.mat"
    })?;
    let mat = read_arrays(
        Path::new("All_mean.mat"),
        &read_member(zip, index)?,
        24_000_000,
    )
    .map_err(invalid)?;
    let (_, axis) = mat_numbers(&mat, "wv")?;
    let (_, labels) = mat_numbers(&mat, "allLabels")?;
    let (_, proteins) = mat_numbers(&mat, "protein")?;
    let (_, doses) = mat_numbers(&mat, "percentage")?;
    let (shape, values) = mat_numbers(&mat, "hsAll")?;
    require(
        shape == [labels.len(), axis.len()]
            && labels.len() == proteins.len()
            && labels.len() == doses.len()
            && !axis.is_empty()
            && values.len() == labels.len() * axis.len(),
        "Unexpected burger HSI matrix shape",
    )?;
    let grid: Vec<_> = axis.iter().map(f64::to_string).collect();
    projection.add(
        descriptor,
        "hsi",
        &grid,
        "",
        values.chunks_exact(axis.len()).enumerate(),
        |(i, row)| {
            let key = integer(labels[i])?.to_string();
            let protein = integer(proteins[i])?;
            let dose = doses[i];
            let mask = format!("Burger_Dataset/HSI/gtruth/{key}-gtruth.png");
            require(
                names.contains_key(&mask) && points.remove(&key) == Some((protein, dose, 31)),
                "Burger HSI specimen, mask or formulation disagrees with point scans",
            )?;
            Ok((
                key.clone(),
                row.iter().map(f64::to_string).collect(),
                vec![
                    key,
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    mask,
                    format!("P{protein}"),
                    dose.to_string(),
                ],
            ))
        },
    )?;
    require(points.is_empty(), "Unmatched burger point specimens")?;
    projection.finish()
}

fn sameer(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    use nirs4all_formats::{read_xls_sheets, XlsCell};
    let raw = file(files, "SPECTRUM FTIR.xls")?;
    let sheet = read_xls_sheets(&raw.bytes)
        .map_err(invalid)?
        .into_iter()
        .find(|sheet| sheet.name == "A10")
        .ok_or_else(|| invalid("Missing Sameer FTIR worksheet A10"))?;
    let header = [XlsCell::Text("cm-1".into()), XlsCell::Text("%T".into())];
    require(
        sheet
            .rows
            .get(4)
            .is_some_and(|row| row.as_slice() == header),
        "Unexpected Sameer FTIR header",
    )?;
    let mut axis = Vec::new();
    let mut values = Vec::new();
    for row in &sheet.rows[5..] {
        let [XlsCell::Number(x), XlsCell::Number(y)] = row.as_slice() else {
            return Err(invalid(
                "Expected a numeric Sameer FTIR coordinate/value pair",
            ));
        };
        axis.push(x.to_string());
        values.push(y.to_string());
    }
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(descriptor, "ftir", &axis, "", [values], |values| {
        Ok(("A10".into(), values, Vec::new()))
    })?;
    projection.finish()
}

fn nc_values(data: &hdf5_reader::Dataset) -> Result<(Vec<f64>, f64)> {
    use hdf5_reader::Datatype;
    let fill = data.attribute("_FillValue").map_err(invalid)?;
    require(
        fill.num_elements().map_err(invalid)? == 1,
        "Invalid NetCDF fill value",
    )?;
    macro_rules! read {
        ($ty:ty) => {{
            let array = data.read_array::<$ty>().map_err(invalid)?;
            let fill = fill.read_scalar::<$ty>().map_err(invalid)?;
            Ok((array.iter().map(|&x| x as f64).collect(), fill as f64))
        }};
    }
    match data.dtype() {
        Datatype::FloatingPoint { size: 4, .. } => read!(f32),
        Datatype::FloatingPoint { size: 8, .. } => read!(f64),
        Datatype::FixedPoint {
            size: 1,
            signed: true,
            ..
        } => read!(i8),
        Datatype::FixedPoint {
            size: 1,
            signed: false,
            ..
        } => read!(u8),
        Datatype::FixedPoint {
            size: 2,
            signed: true,
            ..
        } => read!(i16),
        Datatype::FixedPoint {
            size: 2,
            signed: false,
            ..
        } => read!(u16),
        Datatype::FixedPoint {
            size: 4,
            signed: true,
            ..
        } => read!(i32),
        Datatype::FixedPoint {
            size: 4,
            signed: false,
            ..
        } => read!(u32),
        _ => Err(invalid("Unsupported numeric SISpec variable")),
    }
}

fn nc_token(value: f64, fill: f64) -> String {
    if value == fill || (value.is_nan() && fill.is_nan()) {
        String::new()
    } else {
        value.to_string()
    }
}

fn snow<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    names: &BTreeMap<String, usize>,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let names_for_role = |role: &str| {
        descriptor["variables"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|field| field["role"] == role)
            .filter_map(|field| field["name"].as_str())
            .collect::<Vec<_>>()
    };
    let metadata = names_for_role("metadata");
    let targets = names_for_role("target");
    let mut spectra = Vec::new();
    let mut axis = Vec::new();
    for (name, &index) in names.iter().filter(|(name, _)| name.ends_with(".nc")) {
        let bytes = read_member(zip, index)?;
        let file = nirs4all_formats::open_hdf5_bytes(&bytes).map_err(invalid)?;
        let root = file.root_group().map_err(invalid)?;
        let attr = |name| {
            root.attribute(name)
                .and_then(|a| a.read_string())
                .map_err(invalid)
        };
        let key = attr("distribution_name")?;
        require(
            *name == format!("{key}.nc"),
            "Conflicting SISpec observation identity",
        )?;
        let wavelength = file.dataset("wavelength").map_err(invalid)?;
        require(
            wavelength.shape() == [2151],
            "Unexpected SISpec spectral grid",
        )?;
        let grid: Vec<f64> = match wavelength.dtype() {
            hdf5_reader::Datatype::FloatingPoint { size: 4, .. } => wavelength
                .read_array::<f32>()
                .map_err(invalid)?
                .iter()
                .copied()
                .map(f64::from)
                .collect(),
            hdf5_reader::Datatype::FloatingPoint { size: 8, .. } => wavelength
                .read_array::<f64>()
                .map_err(invalid)?
                .iter()
                .copied()
                .collect(),
            _ => return Err(invalid("Unexpected SISpec coordinate type")),
        };
        require(
            axis.is_empty() || grid == axis,
            "Inconsistent SISpec wavelengths",
        )?;
        axis = grid;
        let reflectance = file.dataset("reflectance").map_err(invalid)?;
        require(
            matches!(reflectance.shape(), [_, 2151]),
            "Unexpected SISpec reflectance layout",
        )?;
        let (values, fill) = nc_values(&reflectance)?;
        let values = values
            .get(..axis.len())
            .ok_or_else(|| invalid("Missing SISpec reflectance"))?
            .iter()
            .map(|&value| nc_token(value, fill))
            .collect::<Vec<_>>();
        let mut fields: HashMap<String, String> = HashMap::from([
            (
                "station".into(),
                key.get(..3)
                    .ok_or_else(|| invalid("Invalid SISpec station"))?
                    .into(),
            ),
            ("instrument".into(), attr("instrument")?),
            ("serial".into(), attr("instrument_id")?),
        ]);
        for field in [
            "lat",
            "lon",
            "alt",
            "time",
            "rough_code",
            "rough_lat",
            "rough_vert",
            "air_temp",
            "snow_temp",
            "cloud",
            "wind",
            "density",
            "thickness",
            "hardness",
            "wetness",
            "main_type",
            "sub_type",
            "fraction",
            "size",
        ] {
            let data = match root.dataset(field) {
                Ok(data) => data,
                Err(hdf5_reader::error::Error::DatasetNotFound(_)) => continue,
                Err(err) => return Err(invalid(err)),
            };
            let (values, fill) = nc_values(&data)?;
            let repeated = matches!(field, "main_type" | "sub_type" | "fraction" | "size");
            require(
                repeated || values.len() == 1,
                "Unexpected SISpec metadata shape",
            )?;
            for (i, value) in values.into_iter().enumerate() {
                let name = if repeated {
                    format!("{field}_{}", i + 1)
                } else {
                    field.into()
                };
                fields.insert(name, nc_token(value, fill));
            }
        }
        let mut labels = vec![key.clone()];
        labels.extend(
            metadata
                .iter()
                .chain(&targets)
                .map(|name| fields.remove(*name).unwrap_or_default()),
        );
        spectra.push((key, values, labels));
    }
    let columns = std::iter::once("sample_id")
        .chain(metadata)
        .map(str::to_owned)
        .collect();
    let mut projection = Projection::new(descriptor, columns)?;
    let axis = axis.iter().map(f64::to_string).collect::<Vec<_>>();
    projection.add(descriptor, "reflectance", &axis, "", spectra, Ok)?;
    projection.finish()
}

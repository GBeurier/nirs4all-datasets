// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original-file projections for the Priority D spectral series.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::Path;

use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::measured_simple::{fields, invalid, number, require, strings, table, Projection};
use crate::{Error, Result};

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
type Row = Vec<String>;

const MIR: [(&str, usize); 5] = [
    ("boglosa", 62),
    ("cellulose_lacquer", 149),
    ("dalecarlia", 18),
    ("kiruna", 7),
    ("kristianopel", 7),
];

pub(crate) fn supports(id: &str) -> bool {
    MIR.iter().any(|&(name, _)| id == name)
        || matches!(
            id,
            "vasa_salts_1"
                | "vasa_salts_2"
                | "graphene_bias"
                | "liquid_atr"
                | "montesinho"
                | "semiconductor_means"
                | "mineral_vtir"
                | "methanol_ices"
                | "coal_multiangle"
        )
}

fn archive(files: &[BrowserFile]) -> Result<Archive<'_>> {
    let [file] = files else {
        return Err(invalid("Expected one Priority D archive"));
    };
    ZipArchive::new(Cursor::new(file.bytes.as_slice())).map_err(invalid)
}

fn selected(zip: &mut Archive<'_>, suffix: &str) -> Result<Vec<String>> {
    let mut names = Vec::new();
    let mut unique = HashSet::new();
    let mut bytes = 0_u64;
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(invalid)?;
        let name = entry.name().map_err(invalid)?.into_owned();
        if entry.is_dir()
            || name.contains("__MACOSX")
            || !name.to_ascii_lowercase().ends_with(suffix)
        {
            continue;
        }
        require(
            entry.enclosed_name().is_some()
                && !name.contains('\\')
                && unique.insert(name.to_owned())
                && entry.size() <= 25_000_000,
            "Invalid spectral archive member",
        )?;
        bytes += entry.size();
        names.push(name.to_owned());
    }
    require(
        !names.is_empty() && names.len() <= 600 && bytes < 1_300_000_000,
        "Unexpected spectral archive inventory",
    )?;
    names.sort();
    Ok(names)
}

fn read(zip: &mut Archive<'_>, name: &str) -> Result<Vec<u8>> {
    let mut value = Vec::new();
    zip.by_name(name)
        .map_err(invalid)?
        .read_to_end(&mut value)?;
    Ok(value)
}

fn stem(name: &str) -> Result<&str> {
    Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| invalid("Missing spectrum file stem"))
}

fn text(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes)
        .map(|value| value.trim_start_matches('\u{feff}'))
        .map_err(invalid)
}

fn after(mut text: &str, count: usize) -> Result<&str> {
    for _ in 0..count {
        text = text
            .split_once('\n')
            .ok_or_else(|| invalid("Incomplete spectrum header"))?
            .1;
    }
    Ok(text)
}

fn delimited(bytes: &[u8], delimiter: char, header: bool) -> Result<Vec<Row>> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}

fn two(payload: &str, delimiter: Option<char>) -> Result<(Row, Row)> {
    let (a, x) = if let Some(delimiter) = delimiter {
        delimited(payload.as_bytes(), delimiter, false)?
            .into_iter()
            .map(|row| match <[String; 2]>::try_from(row) {
                Ok([axis, signal]) => Ok((axis, signal)),
                _ => Err(invalid("Expected two spectrum columns")),
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip()
    } else {
        payload
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let fields: Vec<_> = line.split_whitespace().collect();
                let [axis, signal] = fields.as_slice() else {
                    return Err(invalid("Expected two spectrum columns"));
                };
                Ok(((*axis).into(), (*signal).into()))
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip()
    };
    Ok((a, x))
}

struct Block {
    tag: String,
    axis: Row,
    axis_bits: Vec<u64>,
    series: Vec<(String, Row, Row)>,
}

#[derive(Default)]
struct Views(Vec<Block>);

impl Views {
    fn add(
        &mut self,
        tag: &str,
        axis: Row,
        mut values: Row,
        id: String,
        metadata: Row,
    ) -> Result<()> {
        require(
            axis.len() == values.len() && values.iter().any(|value| !value.is_empty()),
            "Incomplete spectral series",
        )?;
        for value in &mut values {
            if value.eq_ignore_ascii_case("nan") {
                value.clear();
            }
        }
        require(
            values.iter().any(|value| !value.is_empty()),
            "Empty spectral series",
        )?;
        let axis_bits = axis
            .iter()
            .map(|value| number(value).map(f64::to_bits))
            .collect::<Result<Vec<_>>>()?;
        if let Some(block) = self
            .0
            .iter_mut()
            .find(|block| block.tag == tag && block.axis_bits == axis_bits)
        {
            block.series.push((id, values, metadata));
        } else {
            self.0.push(Block {
                tag: tag.into(),
                axis,
                axis_bits,
                series: vec![(id, values, metadata)],
            });
        }
        Ok(())
    }

    fn finish(self, descriptor: &Value, metadata: &[&str]) -> Result<Vec<BrowserFile>> {
        require(
            descriptor["sources"]
                .as_array()
                .is_some_and(|sources| sources.len() == self.0.len()),
            "Unexpected number of measured spectral axes",
        )?;
        let mut projection = Projection::new(descriptor, strings(metadata))?;
        let mut counts = HashMap::new();
        for Block {
            tag, axis, series, ..
        } in self.0
        {
            let count = counts.entry(tag.clone()).or_insert(0);
            *count += 1;
            let name = if *count == 1 {
                tag
            } else {
                format!("{tag}_{count}")
            };
            projection.add(descriptor, &name, &axis, "", series, Ok)?;
        }
        projection.finish()
    }
}

fn museum_mir(
    zip: &mut Archive<'_>,
    expected: usize,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let names = selected(zip, ".csv")?;
    require(
        names.len() == expected,
        "Unexpected number of museum FTIR spectra",
    )?;
    let mut views = Views::default();
    for name in names {
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        let units = content
            .lines()
            .nth(1)
            .ok_or_else(|| invalid("Missing FTIR export scale"))?
            .trim();
        let (tag, scale) = match units {
            "cm-1,A" => ("abs", "A"),
            "cm-1,%R" => ("refl", "%R"),
            "cm-1,%T" => ("trans", "%T"),
            _ => return Err(invalid("Unknown FTIR export scale")),
        };
        let (axis, values) = two(after(content, 2)?, Some(','))?;
        views.add(
            &format!("ftir_{tag}_{}", axis.len()),
            axis,
            values,
            name,
            vec![scale.into()],
        )?;
    }
    views.finish(descriptor, &["export_scale"])
}

fn museum_raman(
    zip: &mut Archive<'_>,
    first: bool,
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    let names = selected(zip, ".txt")?;
    require(
        names.len() == if first { 21 } else { 36 },
        "Unexpected Vasa Raman population",
    )?;
    let mut views = Views::default();
    let id_regex = Regex::new(r"[0-9]{5}").map_err(invalid)?;
    for name in names {
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        let lines: Vec<_> = content.lines().collect();
        let special = name.ends_with("/66080_orange30%.txt");
        let (skip, columns, tags) = if special {
            require(
                lines.get(96).is_some_and(|header| {
                    header.starts_with("Raman Shift ; Dark ; Reference ; Raw data")
                }),
                "Unexpected alternate Raman export header",
            )?;
            (97, [0, 3, 4], ["raw_grid", "dark_subtracted_grid"])
        } else {
            require(
                lines.len() == 2137
                    && lines[3] == "model;BTC665N-785S-SYS"
                    && lines[88].split(';').skip(3).take(5).eq([
                        "Raman Shift",
                        "Dark",
                        "Reference",
                        "Raw data #1",
                        "Dark Subtracted #1",
                    ]),
                "Unexpected Raman export header",
            )?;
            (89, [3, 6, 7], ["raw", "dark_subtracted"])
        };
        let data = delimited(after(content, skip)?.as_bytes(), ';', false)?;
        let trace = |column| {
            data.iter()
                .map(|row| {
                    row.get(column)
                        .map(|token: &String| token.trim().replace(',', "."))
                        .ok_or_else(|| invalid("Incomplete Raman row"))
                })
                .collect::<Result<Row>>()
        };
        let axis = trace(columns[0])?;
        let specimen = id_regex
            .find(stem(&name)?)
            .ok_or_else(|| invalid("Missing Vasa specimen code"))?
            .as_str();
        for (tag, column) in tags.into_iter().zip(&columns[1..]) {
            views.add(
                tag,
                axis.clone(),
                trace(*column)?,
                name.clone(),
                vec![format!("object_{specimen}")],
            )?;
        }
    }
    views.finish(descriptor, &["sample_id"])
}

fn plants(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let names = selected(zip, ".csv")?;
    require(names.len() == 538, "Unexpected Montesinho population")?;
    let mut views = Views::default();
    for name in names {
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        let key = stem(&name)?;
        let mut lines = content.lines();
        require(
            lines.next().is_some_and(|line| line.trim() == key)
                && lines
                    .next()
                    .is_some_and(|line| line.trim() == "Wavelength [nm] Reflectance"),
            "Montesinho spectrum key or header differs",
        )?;
        let (axis, x) = two(after(content, 2)?, None)?;
        require(
            axis.len() == 2151
                && axis.iter().zip(350..=2500).all(|(value, expected)| {
                    value
                        .parse::<f64>()
                        .is_ok_and(|value| value == f64::from(expected))
                }),
            "Unexpected Montesinho wavelength axis",
        )?;
        let sample = key
            .strip_suffix("_F")
            .or_else(|| key.strip_suffix("_B"))
            .unwrap_or(key);
        let taxon = key.split('_').next().unwrap_or(key);
        views.add(
            "reflectance",
            axis,
            x,
            key.into(),
            vec![sample.into(), taxon.into()],
        )?;
    }
    views.finish(descriptor, &["sample_id"])
}

fn liquids(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut views = Views::default();
    for name in selected(zip, ".csv")? {
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        require(
            content.lines().next().is_some_and(|line| {
                matches!(
                    line,
                    "Wavenumbers,Absorbance" | "Wavenumbers [1/cm],Absorbance"
                )
            }),
            "Unexpected liquid ATR header",
        )?;
        let (axis, x) = two(after(content, 1)?, Some(','))?;
        let parent = name
            .rsplit('/')
            .nth(1)
            .ok_or_else(|| invalid("Missing ATR acquisition session"))?;
        let metadata = vec![parent.chars().take(6).collect(), stem(&name)?.into()];
        views.add(&format!("atr_{}", axis.len()), axis, x, name, metadata)?;
    }
    views.finish(descriptor, &["session", "liquid_name"])
}

fn graphene(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let bias = Regex::new(r"spectra (\d+)V\d+m?A_").map_err(invalid)?;
    let mut views = Views::default();
    for name in selected(zip, ".txt")? {
        let sources = bias
            .captures(&name)
            .ok_or_else(|| invalid("Missing graphene voltage"))?;
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        require(
            content
                .lines()
                .next()
                .is_some_and(|line| line.contains("Raman shift (cm-1)")),
            "Unexpected graphene Raman header",
        )?;
        let (axis, x) = two(after(content, 1)?, None)?;
        views.add(
            "raman",
            axis,
            x,
            stem(&name)?.into(),
            vec![sources[1].into()],
        )?;
    }
    views.finish(descriptor, &[])
}

fn chips(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let log_file = "HSI/Sample description.csv";
    let log = delimited(&read(zip, log_file)?, ',', true)?;
    let (header, rows) = table(&log)?;
    let indices = fields(header, &["Sample Name", "Material/Semiconductor"])?;
    let specimens: HashMap<_, _> = rows
        .iter()
        .map(|row| (row[indices[0]].as_str(), row[indices[1]].as_str()))
        .collect();
    require(
        rows.len() == 18 && specimens.len() == 18,
        "Unexpected semiconductor inventory",
    )?;
    let mut views = Views::default();
    let mut assigned = HashSet::new();
    let mut covered = HashSet::new();
    for name in selected(zip, ".csv")? {
        if name == log_file || name.contains(" background_") {
            continue;
        }
        let (key, band) = stem(&name)?
            .rsplit_once('_')
            .ok_or_else(|| invalid("Missing semiconductor band name"))?;
        let material = specimens
            .get(key)
            .ok_or_else(|| invalid("Unknown semiconductor specimen"))?;
        require(
            assigned.insert((key.to_owned(), band.to_owned())),
            "Duplicate semiconductor range",
        )?;
        covered.insert(key.to_owned());
        let tag = match band {
            "VNIR+SWIR" => "vnir_swir",
            "MWIR" => "mwir",
            "LWIR" => "lwir",
            _ => return Err(invalid("Unknown semiconductor band")),
        };
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        require(
            content.lines().next() == Some("Wavelength,Mean Reflectance"),
            "Unexpected semiconductor export header",
        )?;
        let (axis, x) = two(after(content, 1)?, Some(','))?;
        views.add(
            tag,
            axis,
            x,
            key.into(),
            vec![key.to_owned(), (*material).to_owned()],
        )?;
    }
    require(
        assigned.len() == 49 && covered.len() == specimens.len(),
        "Incomplete semiconductor material coverage",
    )?;
    views.finish(descriptor, &["sample_id"])
}

fn minerals(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut views = Views::default();
    for name in selected(zip, ".txt")? {
        if name.contains("ancillary") {
            continue;
        }
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        let h: Vec<_> = content.lines().take(21).collect();
        require(
            h.len() == 21 && h[14].contains("micrometers") && h[15].contains("percent"),
            "Unexpected mineral export units",
        )?;
        let mineral = h[0]
            .strip_prefix("Name: ")
            .ok_or_else(|| invalid("Missing mineral name"))?
            .trim()
            .to_lowercase();
        let size = h[4]
            .strip_prefix("Particle Size: ")
            .ok_or_else(|| invalid("Missing mineral particle size"))?
            .trim();
        let sample = h[5]
            .strip_prefix("Sample No.: ")
            .ok_or_else(|| invalid("Missing mineral sample number"))?
            .trim();
        let (axis, x) = two(after(content, 21)?, None)?;
        let key = stem(&name)?;
        require(
            axis.len() == 7840 && key.split('-').next() == Some(sample),
            "Unexpected mineral sample ID or wavelength count",
        )?;
        let axis = axis
            .iter()
            .map(|v| number(v).map(|v| (v * 1000.0).to_string()))
            .collect::<Result<Row>>()?;
        views.add(
            "published",
            axis,
            x,
            key.into(),
            vec![format!("nhm_{sample}"), mineral, size.into()],
        )?;
    }
    views.finish(descriptor, &["sample_id"])
}

fn methanol(zip: &mut Archive<'_>, descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let files = selected(zip, ".dat")?;
    require(files.len() == 102, "Unexpected methanol ice population")?;
    let temperature = Regex::new(r"_(10|120)K/").map_err(invalid)?;
    let mut views = Views::default();
    for name in files {
        let bytes = read(zip, &name)?;
        let content = text(&bytes)?;
        let header = delimited(
            content
                .lines()
                .take(3)
                .collect::<Vec<_>>()
                .join("\n")
                .as_bytes(),
            '\t',
            false,
        )?;
        require(
            header.len() == 3
                && header[0]
                    .get(7)
                    .is_some_and(|v| v == "Transmittance Spectrum")
                && header[1].get(6).is_some_and(|v| v == "Wavenumber cm-1")
                && header[2].get(7).is_some_and(|v| v == "Ratio Data"),
            "Unexpected methanol ratio column headers",
        )?;
        let mut values: Vec<_> = delimited(after(content, 3)?.as_bytes(), '\t', false)?
            .into_iter()
            .filter_map(|row| {
                let a = row.get(6).cloned().unwrap_or_default();
                let x = row.get(7).cloned().unwrap_or_default();
                (!a.is_empty() || !x.is_empty()).then_some((a, x))
            })
            .collect();
        let (end_axis, end_value) = values
            .pop()
            .ok_or_else(|| invalid("Missing methanol ratio data"))?;
        require(
            end_axis.is_empty() && number(&end_value)? == 0.0,
            "Unexpected methanol ratio padding",
        )?;
        let (axis, x): (Row, Row) = values.into_iter().unzip();
        let occurrence = temperature
            .captures(&name)
            .ok_or_else(|| invalid("Missing methanol archive temperature"))?;
        let t = &occurrence[1];
        let native_stem = stem(&name)?;
        let temp = if native_stem.contains(&format!("_{t}K")) {
            t.to_owned()
        } else {
            String::new()
        };
        let series = name
            .split('/')
            .next()
            .and_then(|folder| folder.rsplit_once('_').map(|pair| pair.0))
            .ok_or_else(|| invalid("Missing methanol series name"))?;
        let sample = native_stem
            .split('_')
            .next()
            .ok_or_else(|| invalid("Missing methanol sample ID"))?;
        let fields = vec![sample.into(), series.into(), temp];
        views.add("ratio", axis, x, name, fields)?;
    }
    views.finish(descriptor, &["sample_id", "series"])
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    if descriptor["tier"] != "public" || descriptor["id"] != id {
        return Err(invalid("Expected the declared public dataset"));
    }
    if id == "coal_multiangle" {
        return coal(files, descriptor);
    }
    let mut zip = archive(files)?;
    if let Some((_, count)) = MIR.iter().find(|&&(name, _)| id == name) {
        return museum_mir(&mut zip, *count, descriptor);
    }
    match id {
        "vasa_salts_1" => museum_raman(&mut zip, true, descriptor),
        "vasa_salts_2" => museum_raman(&mut zip, false, descriptor),
        "montesinho" => plants(&mut zip, descriptor),
        "liquid_atr" => liquids(&mut zip, descriptor),
        "graphene_bias" => graphene(&mut zip, descriptor),
        "semiconductor_means" => chips(&mut zip, descriptor),
        "mineral_vtir" => minerals(&mut zip, descriptor),
        "methanol_ices" => methanol(&mut zip, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

const ICA: [&str; 4] = ["Fcad", "Vad", "Aad", "Mad"];
const XRF: [&str; 8] = [
    "SiO2",
    "Al2O3",
    "Fe2O3",
    "K2O",
    "MgO",
    "Na2O",
    "CaO",
    "Substrate",
];
const GEOMETRY: [&str; 7] = [
    "Light source angles/Degree",
    "Light source distance/dm",
    "Detection angles/Degree",
    "Detection distance/dm",
    "Detection azimuth angles/Degree",
    "Granularity/mm",
    "Wavelength/nm",
];
type Records = HashMap<String, HashMap<String, String>>;

fn material_key(name: &str) -> String {
    name.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("- ", "-")
}

fn coal_assays(bytes: &[u8], fields: &[&str]) -> Result<Records> {
    let rows = delimited(bytes, ',', true)?;
    let header = rows
        .first()
        .ok_or_else(|| invalid("Missing coal assay header"))?;
    require(
        header
            .iter()
            .map(String::as_str)
            .eq(std::iter::once("Type").chain(fields.iter().copied())),
        "Unexpected coal assay columns",
    )?;
    let mut measurements = HashMap::new();
    for row in rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
    {
        require(row.len() == header.len(), "Unexpected coal assay row width")?;
        let key = material_key(&row[0]);
        let values = fields
            .iter()
            .zip(&row[1..])
            .filter(|(_, value)| value.trim() != "-")
            .map(|(&key, value)| {
                number(value)?;
                Ok((key.to_owned(), value.clone()))
            })
            .collect::<Result<HashMap<_, _>>>()?;
        require(
            !key.is_empty() && measurements.insert(key, values).is_none(),
            "Ambiguous coal assay key",
        )?;
    }
    Ok(measurements)
}

fn confirmed_assay(
    declaration: Option<&String>,
    assay: Option<&HashMap<String, String>>,
    fields: &[&str],
) -> Result<Row> {
    let Some((declaration, assay)) = declaration.zip(assay) else {
        return Ok(vec![String::new(); fields.len()]);
    };
    let mut declared = HashMap::new();
    for item in declaration.split(';') {
        let parts: Vec<_> = item.split_whitespace().collect();
        let [key, value] = parts.as_slice() else {
            return Err(invalid("Unexpected coal assay declaration"));
        };
        let value = value
            .strip_suffix('%')
            .ok_or_else(|| invalid("Missing assay percentage unit"))?;
        require(
            declared
                .insert(key.to_ascii_lowercase(), number(value)?)
                .is_none(),
            "Duplicate declared coal assay field",
        )?;
    }
    let mut matched = Vec::new();
    for &field in fields {
        let value = match (declared.get(&field.to_ascii_lowercase()), assay.get(field)) {
            (Some(&declared), Some(value)) => {
                // A disagreement in any confirmed field invalidates this entire assay.
                if number(value)? != declared {
                    return Ok(vec![String::new(); fields.len()]);
                }
                value.clone()
            }
            _ => String::new(),
        };
        matched.push(value);
    }
    Ok(matched)
}

fn coal(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let [file] = files else {
        return Err(invalid("Expected the coal spectroscopy archive"));
    };
    require(
        file.name == "Spectroscopy dataset.tgz" && file.bytes.len() <= 110_000_000,
        "Unexpected coal archive",
    )?;
    let decoder = flate2::read::GzDecoder::new(file.bytes.as_slice());
    let mut archive = tar::Archive::new(decoder);
    let (mut docs, mut curves, mut assays) = (HashMap::new(), Vec::new(), HashMap::new());
    let mut unique = HashSet::new();
    let mut total = 0;
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let parts: Vec<_> = path
            .iter()
            .map(|part| {
                part.to_str()
                    .ok_or_else(|| invalid("Non-UTF-8 coal archive path"))
            })
            .collect::<Result<_>>()?;
        total += entry.size();
        require(
            parts.first() == Some(&"Spectroscopy dataset")
                && parts.len() <= 3
                && unique.insert(path.clone())
                && unique.len() <= 100
                && entry.size() <= 10_000_000
                && total <= 190_000_000
                && !parts
                    .iter()
                    .any(|part| matches!(*part, "" | "." | "..") || part.contains(['\\', ':'])),
            "Invalid coal archive member",
        )?;
        let kind = entry.header().entry_type();
        if kind.is_dir() && parts.len() <= 2 && entry.size() == 0 {
            continue;
        }
        require(
            kind.is_file() && parts.len() == 3,
            "Invalid coal member type",
        )?;
        let folder = parts[1];
        let name = parts[2];
        if (folder == "Picture" && name.ends_with(".jpg"))
            || (folder == "Analysis" && name == "XRD.csv")
        {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        match folder {
            "Documentation" if name.ends_with(".txt") && bytes.len() <= 8192 => {
                let lines = text(&bytes)?;
                let mut fields = HashMap::new();
                for line in lines.lines() {
                    let (key, value) = line
                        .split_once(':')
                        .ok_or_else(|| invalid("Invalid coal documentation field"))?;
                    require(
                        fields
                            .insert(key.to_owned(), value.trim().to_owned())
                            .is_none(),
                        "Duplicate coal documentation field",
                    )?;
                }
                docs.insert(stem(name)?.to_owned(), fields);
            }
            "Analysis" if matches!(name, "ICA.csv" | "XRF.csv") && bytes.len() <= 16384 => {
                let columns = if name == "ICA.csv" {
                    ICA.as_slice()
                } else {
                    XRF.as_slice()
                };
                assays.insert(stem(name)?.to_owned(), coal_assays(&bytes, columns)?);
            }
            "Spectrum" if name.ends_with(".csv") => curves.push((stem(name)?.to_owned(), bytes)),
            _ => return Err(invalid("Unknown member of the coal spectroscopy archive")),
        }
    }
    require(
        !docs.is_empty()
            && curves.len() == docs.len()
            && curves.iter().all(|(name, _)| docs.contains_key(name)),
        "Unmatched coal spectrum documentation",
    )?;
    let xrf = assays
        .get("XRF")
        .ok_or_else(|| invalid("Missing coal XRF assay"))?;
    let ica = assays
        .get("ICA")
        .ok_or_else(|| invalid("Missing coal ICA assay"))?;
    let mut keys = HashSet::new();
    let mut ica_keys = HashSet::new();
    for doc in docs.values() {
        let key = material_key(
            doc.get("Type")
                .ok_or_else(|| invalid("Missing documented material type"))?,
        );
        require(
            keys.insert(key.clone()),
            "Duplicate documented material type",
        )?;
        if doc.contains_key("ICA") {
            ica_keys.insert(key);
        }
    }
    require(
        keys.len() == xrf.len()
            && xrf.keys().all(|key| keys.contains(key))
            && ica_keys.len() == ica.len()
            && ica.keys().all(|key| ica_keys.contains(key)),
        "Unmatched coal assay inventories",
    )?;
    let mut shared_axis = Vec::new();
    let mut series = Vec::new();
    for (name, bytes) in curves {
        let rows = delimited(&bytes, ',', false)?;
        let headers = rows
            .get(..7)
            .ok_or_else(|| invalid("Missing coal geometry headers"))?;
        let width = headers[0].len();
        require(
            width > 1
                && headers
                    .iter()
                    .zip(GEOMETRY)
                    .all(|(row, label)| row.len() == width && row[0] == label)
                && headers[6][1..].iter().all(String::is_empty)
                && rows.len() == 1507
                && rows[7..]
                    .iter()
                    .all(|row| row.len() == width && !row.iter().any(String::is_empty)),
            "Unexpected coal geometry or spectral matrix",
        )?;
        let axis = rows[7..]
            .iter()
            .map(|row| number(&row[0]))
            .collect::<Result<Vec<_>>>()?;
        if shared_axis.is_empty() {
            shared_axis = axis;
        } else {
            require(
                shared_axis == axis,
                "Coal spectra use distinct wavelength axes",
            )?;
        }
        let doc = &docs[&name];
        let material = &doc["Type"];
        let key = material_key(material);
        require(
            material_key(if name == "0.3 coking coal" {
                "1/3 coking coal"
            } else {
                &name
            }) == key,
            "Contradictory coal sample name",
        )?;
        let get = |field| {
            doc.get(field)
                .cloned()
                .ok_or_else(|| invalid(format!("Missing coal documentation field {field}")))
        };
        let base = get("Base type")?;
        let producer = get("Producer")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let spectrograph = get("Spectrograph")?;
        let mut target = vec![base];
        target.extend(confirmed_assay(doc.get("ICA"), ica.get(&key), &ICA)?);
        target.extend(confirmed_assay(doc.get("XRF"), xrf.get(&key), &XRF)?);
        for column in 1..width {
            let id = format!("{name}|column_{}", column + 1);
            for geometry in &headers[..5] {
                number(&geometry[column])?;
            }
            let mut labels = vec![name.clone()];
            labels.extend(headers[..6].iter().map(|row| row[column].clone()));
            labels.extend([material.clone(), producer.clone(), spectrograph.clone()]);
            labels.extend_from_slice(&target);
            series.push((
                id,
                rows[7..].iter().map(|row| row[column].clone()).collect(),
                labels,
            ));
        }
    }
    let axis = shared_axis.iter().map(f64::to_string).collect::<Row>();
    let mut output = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "light_deg",
            "light_dm",
            "detector_deg",
            "detector_dm",
            "azimuth_deg",
            "granularity",
            "material_type",
            "producer",
            "spectrograph",
        ]),
    )?;
    output.add(descriptor, "reflectance", &axis, "", series, Ok)?;
    output.finish()
}

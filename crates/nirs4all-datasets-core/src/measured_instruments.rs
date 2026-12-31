// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original projections for the excipient Raman and AFM polymer archives.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use nirs4all_formats::{open_bytes, AxisKind, SpectralArray};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{file, invalid, number, require, strings, Projection};
use crate::{Error, Result};

type Row = Vec<String>;
type Observations = Vec<(String, Row, Row)>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(id, "excipient_raman" | "afm_polymers")
}

fn numeric(values: &[f64]) -> Row {
    values.iter().map(f64::to_string).collect()
}

fn default_trace(name: &str, bytes: &[u8]) -> Result<(String, SpectralArray)> {
    let mut records = open_bytes(name, bytes).map_err(invalid)?;
    require(records.len() == 1, "Expected one native excipient spectrum")?;
    records
        .pop()
        .unwrap()
        .signals
        .into_iter()
        .next()
        .ok_or_else(|| invalid("Missing native excipient signal"))
}

struct Excipient {
    label: String,
    category: String,
    ft_axis: Vec<f64>,
    ft_signal: Vec<f64>,
    lf_signal: Vec<f64>,
}

fn excipients(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, strings(&["sample_id"]))?;
    let mut reference = HashMap::<usize, Excipient>::new();
    let mut grids: Vec<(Vec<f64>, Observations)> = Vec::new();
    let mut ft_axis = Vec::new();
    let mut ft_observations = Vec::new();
    let mut lf_observations = Vec::new();
    for (position, filename) in [
        "FT-Raman.zip",
        "FT-Raman_spc_file_format.zip",
        "LF-785.zip",
        "LF-785_spc_file_format.zip",
    ]
    .into_iter()
    .enumerate()
    {
        let mut zip = archive(&file(files, filename)?.bytes)?;
        let mut entries: Vec<_> = members(&mut zip, |name| !name.ends_with('/'))?
            .into_iter()
            .collect();
        entries.sort_by_key(|(_, index)| *index);
        let mut seen = HashSet::new();
        for (name, index) in entries {
            let (label, system) = stem(&name)?
                .rsplit_once('_')
                .ok_or_else(|| invalid("Missing Raman acquisition system"))?;
            let key = label
                .split('_')
                .next()
                .ok_or_else(|| invalid("Missing excipient number"))?
                .parse::<usize>()
                .map_err(invalid)?;
            let category = Path::new(&name)
                .parent()
                .and_then(Path::file_name)
                .and_then(|value| value.to_str())
                .and_then(|name| name.split_once('_'))
                .map(|(_, category)| category)
                .ok_or_else(|| invalid("Missing excipient category"))?;
            require(
                system == if position < 2 { "FT-Raman" } else { "LF-785" },
                "Mismatched excipient system",
            )?;
            require(
                (1..=75).contains(&key) && seen.insert(key),
                "Duplicate or unknown excipient number",
            )?;
            let (kind, trace) = default_trace(&name, &member(&mut zip, index)?)?;
            let labels = vec![label.to_owned(), category.to_owned()];
            if position == 0 {
                require(kind == "raman", "Unexpected FT-Raman native signal")?;
                if ft_axis.is_empty() {
                    ft_axis = trace.axis.values.clone();
                }
                require(
                    trace.axis.values == ft_axis,
                    "FT-Raman uses distinct native axes",
                )?;
                ft_observations.push((label.into(), numeric(&trace.values), labels));
                reference.insert(
                    key,
                    Excipient {
                        label: label.into(),
                        category: category.into(),
                        ft_axis: trace.axis.values,
                        ft_signal: trace.values,
                        lf_signal: Vec::new(),
                    },
                );
                continue;
            }
            let author = reference
                .get_mut(&key)
                .ok_or_else(|| invalid("Missing paired FT-Raman spectrum"))?;
            require(
                label == author.label && category == author.category,
                "Mismatched excipient label or category",
            )?;
            match position {
                1 => {
                    require(
                        trace.values == author.ft_signal
                            && trace.axis.values.len() == author.ft_axis.len()
                            && trace
                                .axis
                                .values
                                .iter()
                                .zip(&author.ft_axis)
                                .all(|(&left, &right)| (left - right).abs() <= 1e-8),
                        "FT-Raman SPC and native export differ",
                    )?;
                }
                2 => {
                    require(
                        kind == "raw_counts"
                            && trace.axis.kind == AxisKind::Index
                            && trace.axis.unit == "index"
                            && trace.values.len() == 1340
                            && trace
                                .axis
                                .values
                                .iter()
                                .copied()
                                .eq((0..1340).map(f64::from)),
                        "Unexpected WinSpec LF-785 signal layout",
                    )?;
                    lf_observations.push((label.into(), numeric(&trace.values), labels));
                    author.lf_signal = trace.values;
                }
                3 => {
                    require(
                        trace.values.len() == 1340
                            && author.lf_signal.len() == 1340
                            && trace.values.first() == author.lf_signal.last()
                            && trace.values.last() == author.lf_signal.first(),
                        "LF-785 SPE and SPC endpoints differ",
                    )?;
                    let observation = (label.into(), numeric(&trace.values), labels);
                    if let Some((_, rows)) = grids
                        .iter_mut()
                        .find(|(axis, _)| *axis == trace.axis.values)
                    {
                        rows.push(observation);
                    } else {
                        grids.push((trace.axis.values, vec![observation]));
                    }
                }
                _ => unreachable!(),
            }
        }
        require(seen.len() == 75, "Incomplete excipient source coverage")?;
    }
    projection.add(
        descriptor,
        "ft_raman",
        &numeric(&ft_axis),
        "",
        ft_observations,
        Ok,
    )?;
    // This dataset names the uncalibrated detector channels from one, in native order.
    let pixels: Row = (1..=1340).map(|pixel| pixel.to_string()).collect();
    projection.add(descriptor, "lf_pixel", &pixels, "", lf_observations, Ok)?;
    require(grids.len() == 2, "Unexpected LF-785 SPC grid inventory")?;
    for (axis, observations) in grids {
        let source = match observations.len() {
            51 => "lf_spc_1",
            24 => "lf_spc_2",
            _ => return Err(invalid("Unexpected LF-785 SPC grid population")),
        };
        projection.add(descriptor, source, &numeric(&axis), "", observations, Ok)?;
    }
    projection.finish()
}

fn atr(file: &BrowserFile) -> Result<(Row, Row)> {
    let text = std::str::from_utf8(&file.bytes).map_err(invalid)?;
    let data = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join("\t"))
        .collect::<Vec<_>>()
        .join("\n");
    let rows = read_delimited_records(data.as_bytes(), '\t', false, None).map_err(invalid)?;
    rows.into_iter()
        .map(|row| {
            let [axis, value] =
                <[String; 2]>::try_from(row).map_err(|_| invalid("Unexpected ATR text row"))?;
            require(
                number(&axis).is_ok() && number(&value).is_ok(),
                "Nonfinite ATR source reading",
            )?;
            Ok((axis, value))
        })
        .collect::<Result<Vec<_>>>()
        .map(|rows| rows.into_iter().unzip())
}

fn afm(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "location_x",
            "location_y",
            "coaverages",
            "polymer_family",
        ]),
    )?;
    // Curated family annotations are specific to the measurement. The mt
    // AFM observations have no family assignment in the reference edition.
    for (material, family, axz, text) in [
        (
            "hifax",
            "PP_rTPO",
            "01_08_21_TPO_Hifax_full.axz",
            "Hifax.txt",
        ),
        (
            "exxon",
            "LLDPE",
            "11_08_21_LLDPE_CaCO3_ExxonMobil_images and spectra.axz",
            "ExxonMobil_CaCO3_LLDPE.txt",
        ),
        (
            "hh",
            "recycled_PP_PE",
            "18_08_21_PreZero_06HH06T10_images and spectra.axz",
            "06HH06T10 Pre zero.0.txt",
        ),
        (
            "mt",
            "recycled_PP_PE",
            "27_08_21_PreZero_06MTO5C15_images and spectra.axz",
            "06MT05C15 Pre zero.2.txt",
        ),
    ] {
        let (axis, values) = atr(file(files, text)?)?;
        let atr_name = format!("atr_{material}");
        out.add(
            descriptor,
            &atr_name,
            &axis,
            "",
            [(
                atr_name.clone(),
                values,
                strings(&[material, "", "", "", family]),
            )],
            Ok,
        )?;
        let file = file(files, axz)?;
        let records = open_bytes(&file.name, &file.bytes).map_err(invalid)?;
        let axis = records
            .first()
            .and_then(|record| record.signals.get("tap_ir_amp"))
            .ok_or_else(|| invalid("Missing AFM-IR signal"))?
            .axis
            .clone();
        require(axis.unit == "cm-1", "Unexpected AFM-IR axis unit")?;
        out.add(
            descriptor,
            &format!("afm_{material}"),
            &numeric(&axis.values),
            "",
            records,
            |record| {
                let signal = record
                    .signals
                    .get("tap_ir_amp")
                    .ok_or_else(|| invalid("Missing AFM-IR Tap IR Amp signal"))?;
                require(
                    signal.axis == axis && signal.unit.as_deref() == Some("mV"),
                    "Unexpected AFM-IR measurement axis or unit",
                )?;
                let label = record
                    .metadata
                    .get("label")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("Missing AFM-IR record label"))?;
                let coordinate = |field: &str| {
                    record
                        .metadata
                        .get(field)
                        .and_then(Value::as_f64)
                        .filter(|value| value.is_finite())
                        .ok_or_else(|| invalid(format!("Missing or nonfinite AFM-IR {field}")))
                };
                let coaverages = record
                    .metadata
                    .get("coaverages")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| invalid("Missing AFM-IR CoAverages"))?;
                require(!label.trim().is_empty(), "Blank AFM-IR record label")?;
                let metadata = vec![
                    material.into(),
                    coordinate("location_x")?.to_string(),
                    coordinate("location_y")?.to_string(),
                    coaverages.to_string(),
                    if material == "mt" {
                        String::new()
                    } else {
                        family.to_string()
                    },
                ];
                Ok((
                    format!("{material}|{label}"),
                    numeric(&signal.values),
                    metadata,
                ))
            },
        )?;
    }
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
        "excipient_raman" => excipients(files, descriptor),
        "afm_polymers" => afm(files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

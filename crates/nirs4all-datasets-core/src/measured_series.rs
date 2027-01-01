// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original-source projections for pinned measurement series.

use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Read, Seek};
use std::path::{Component, Path};

use nirs4all_formats::open_bytes;
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Row = Vec<String>;
type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

#[derive(Clone, Copy)]
enum Recipe {
    Mineral,
    Fibre,
    Fluorescence,
    Tablets,
    Coffee,
    Nanosheets,
    Leaves,
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "al_substituted_iron_oxides" => Self::Mineral,
            "bath_hollow_core_raman" => Self::Fibre,
            "bath_shifted_excitation" => Self::Fluorescence,
            "fortified_milk_tablets" => Self::Tablets,
            "huila_dry_coffee_mir" => Self::Coffee,
            "mos2_gold_raman" => Self::Nanosheets,
            "tuebingen_apple_leaves" => Self::Leaves,
            _ => return None,
        })
    }
}

pub(crate) fn supports(id: &str) -> bool {
    Recipe::for_id(id).is_some()
}

pub(crate) fn archive(bytes: &[u8]) -> Result<Archive<'_>> {
    ZipArchive::new(Cursor::new(bytes)).map_err(invalid)
}

pub(crate) fn members<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    include: impl Fn(&str) -> bool,
) -> Result<BTreeMap<String, usize>> {
    let mut files = BTreeMap::new();
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(invalid)?;
        let name = entry.name().map_err(invalid)?.into_owned();
        if !include(&name) {
            continue;
        }
        let path = Path::new(&name);
        require(
            entry.is_file()
                && !entry.is_symlink()
                && !name.contains(['\\', ':'])
                && path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))),
            "Invalid series archive member",
        )?;
        require(
            files.insert(name, index).is_none(),
            "Duplicate series archive member",
        )?;
    }
    Ok(files)
}

pub(crate) fn member<R: Read + Seek>(zip: &mut ZipArchive<R>, index: usize) -> Result<Vec<u8>> {
    let mut entry = zip.by_index(index).map_err(invalid)?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).map_err(invalid)?;
    require(
        bytes.len() as u64 == entry.size(),
        "Invalid series archive member length",
    )?;
    Ok(bytes)
}

fn named(zip: &mut Archive<'_>, name: &str) -> Result<Vec<u8>> {
    let entries = members(zip, |entry| entry == name)?;
    let index = entries
        .get(name)
        .ok_or_else(|| invalid(format!("Missing archive member {name:?}")))?;
    member(zip, *index)
}

pub(crate) fn stem(name: &str) -> Result<&str> {
    Path::new(name)
        .file_stem()
        .and_then(|part| part.to_str())
        .ok_or_else(|| invalid(format!("Invalid native stem {name:?}")))
}

fn transposed(rows: &[Row], column: usize) -> Row {
    rows.iter().map(|row| row[column].clone()).collect()
}

fn tablets(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let file = file(files, "h52wy69bss-v3.zip")?;
    let mut source = archive(&file.bytes)?;
    let info = named(&mut source, "data/734b desc.txt")?;
    let info = std::str::from_utf8(&info).map_err(invalid)?;
    require(
        info.contains("Each row is one sample") && info.contains("cm-1"),
        "Unrecognized tablet layout",
    )?;
    let bytes = named(&mut source, "data/734b.csv")?;
    let rows = read_delimited_records(&bytes, ',', true, None).map_err(invalid)?;
    let (header, rows) = table(&rows)?;
    require(
        header.len() == 2090
            && header
                .iter()
                .zip(250..2340)
                .all(|(label, value)| label == &value.to_string()),
        "Unrecognized tablet spectral axis",
    )?;
    let mut projection = Projection::new(descriptor, strings(&["workbook_row"]))?;
    projection.add(
        descriptor,
        "Milk tablets",
        header,
        "",
        rows.iter().enumerate(),
        |(idx, row)| {
            let source_row = idx + 2;
            Ok((
                format!("row_{source_row}"),
                row.clone(),
                vec![source_row.to_string()],
            ))
        },
    )?;
    projection.finish()
}

fn optical(files: &[BrowserFile], descriptor: &Value, leaves: bool) -> Result<Vec<BrowserFile>> {
    let name = if leaves {
        "SR-3500-raw.zip"
    } else {
        "684bwg68w2-v1.zip"
    };
    let nested;
    let mut zipped = archive(&file(files, name)?.bytes)?;
    if !leaves {
        let contents = members(&mut zipped, |entry| {
            entry.to_ascii_lowercase().ends_with(".zip")
        })?;
        require(contents.len() == 1, "Expected one native mineral archive")?;
        nested = member(&mut zipped, *contents.values().next().unwrap())?;
        zipped = archive(&nested)?;
    }
    let extension = if leaves { ".sed" } else { ".asd" };
    let traces = members(&mut zipped, |entry| {
        entry.to_ascii_lowercase().ends_with(extension)
    })?;
    let mut exports = if leaves {
        Some(archive(&file(files, "SR-3500-preprocessed.zip")?.bytes)?)
    } else {
        None
    };
    let export_members = if let Some(exports) = &mut exports {
        members(exports, |entry| entry.ends_with(".txt"))?
    } else {
        BTreeMap::new()
    };

    let axis: Row = (350..=2500)
        .map(|wavelength| wavelength.to_string())
        .collect();
    let mut dates = HashMap::new();
    let metadata = if leaves {
        strings(&["session_date", "export_equal"])
    } else {
        strings(&["substitution_code"])
    };
    let mut projection = Projection::new(descriptor, metadata)?;
    projection.add(
        descriptor,
        if leaves {
            "Leaf reflectance"
        } else {
            "Minerals"
        },
        &axis,
        "",
        traces,
        |(name, index)| {
            let bytes = member(&mut zipped, index)?;
            let filename = Path::new(&name)
                .file_name()
                .and_then(|part| part.to_str())
                .ok_or_else(|| invalid("Missing optical filename"))?;
            let mut records = open_bytes(filename, &bytes).map_err(invalid)?;
            require(records.len() == 1, "Expected one decoded optical record")?;
            let channel = records[0]
                .signals
                .remove(if leaves {
                    "reflect__0_1"
                } else {
                    "reflectance"
                })
                .ok_or_else(|| invalid("Missing native reflectance channel"))?;
            require(
                channel.dims == ["x"]
                    && channel.axis.unit == "nm"
                    && channel.axis.values.len() == 2151
                    && channel
                        .axis
                        .values
                        .iter()
                        .copied()
                        .eq((350..=2500).map(f64::from)),
                "Optical coordinates differ from the original profile",
            )?;
            let key = stem(&name)?.to_owned();
            let labels = if let Some(exports) = &mut exports {
                let exported = export_members
                    .get(&format!("{key}.txt"))
                    .ok_or_else(|| invalid("Missing corresponding preprocessed leaf file"))?;
                let exported = member(exports, *exported)?;
                let text = std::str::from_utf8(&exported).map_err(invalid)?;
                let mut equal = true;
                let mut count = 0;
                for line in text.lines().filter(|line| !line.trim().is_empty()) {
                    let cells = line.split_whitespace().collect::<Vec<_>>();
                    require(
                        cells.len() == 2
                            && count < 2151
                            && number(cells[0])? == (350 + count) as f64,
                        "Invalid paired leaf coordinates",
                    )?;
                    equal &= number(cells[1])? == channel.values[count];
                    count += 1;
                }
                require(count == 2151, "Incomplete paired leaf export")?;
                let date = key
                    .get(..8)
                    .ok_or_else(|| invalid("Missing date in leaf trace ID"))?;
                require(
                    date.bytes().all(|digit| digit.is_ascii_digit()),
                    "Invalid leaf session date",
                )?;
                *dates.entry(date.to_owned()).or_insert(0) += 1;
                strings(&[date, if equal { "yes" } else { "no" }])
            } else {
                let parent = Path::new(&name)
                    .parent()
                    .and_then(Path::file_name)
                    .and_then(|part| part.to_str())
                    .ok_or_else(|| invalid("Missing mineral family"))?;
                let mineral = match parent {
                    "Al-Fhy" => "ferrihydrite",
                    "Al-Gth" => "goethite",
                    _ => return Err(invalid("Unknown mineral family")),
                };
                let code = key
                    .split('-')
                    .nth(1)
                    .filter(|code| !code.is_empty())
                    .ok_or_else(|| invalid("Missing mineral substitution code"))?;
                strings(&[code, mineral])
            };
            let values = channel
                .values
                .into_iter()
                .map(|value| {
                    if value.is_nan() {
                        String::new()
                    } else {
                        value.to_string()
                    }
                })
                .collect();
            Ok((key, values, labels))
        },
    )?;
    if leaves {
        require(
            dates.len() == 37 && dates.values().all(|count| *count == 30),
            "Incomplete leaf observation sessions",
        )?;
    }
    projection.finish()
}

fn fibre(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut source = archive(&file(files, "dataset.zip")?.bytes)?;
    let mut projection = Projection::new(descriptor, strings(&["figure"]))?;
    for figure in 4..=11 {
        let block = format!("Figure {figure}");
        let stem_name = format!("dataset/figure {figure}/fig{figure}");
        let (axis, traces): (_, Vec<(String, Row)>) = if figure == 7 {
            let name = "dataset/figure 7/ethyleneglycolv2.xlsx";
            let book = BrowserFile {
                name: name.into(),
                bytes: named(&mut source, name)?,
            };
            let data = sheet(&book, Some("Data"), None)?;
            let (_, rows) = table(&data)?;
            require(
                rows.first().is_some_and(|row| row.len() >= 2),
                "Missing fibre Raman channels",
            )?;
            (
                transposed(rows, 0),
                vec![("ethyleneglycolv2".into(), transposed(rows, 1))],
            )
        } else {
            let axis_name = format!("{stem_name}x.txt");
            let vector = |bytes: Vec<u8>| -> Result<Row> {
                let text = std::str::from_utf8(&bytes).map_err(invalid)?;
                let rows = text
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .collect::<Vec<_>>();
                require(
                    rows.iter().all(|line| line.split_whitespace().count() == 1),
                    "Expected one native value per Raman text row",
                )?;
                Ok(rows
                    .into_iter()
                    .map(|line| line.trim().to_owned())
                    .collect())
            };
            let axis = vector(named(&mut source, &axis_name)?)?;
            let traces = members(&mut source, |entry| {
                entry.starts_with(&stem_name) && entry.ends_with(".txt") && entry != axis_name
            })?;
            let traces = traces
                .into_iter()
                .map(|(name, index)| {
                    Ok((
                        stem(&name)?.to_owned(),
                        vector(member(&mut source, index)?)?,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            (axis, traces)
        };
        projection.add(descriptor, &block, &axis, "", traces, |(key, signal)| {
            let material = match key.as_str() {
                "fig5HCF" | "fig5solidcore" => "pMBA on gold",
                "fig6y" | "ethyleneglycolv2" | "fig8y" => "Ethylene glycol",
                "fig9y" | "fig10porcinefat" | "fig11nofibre" | "fig11throughfibre" => "Porcine fat",
                "fig10porcinemeat" => "Porcine meat",
                "fig4yHCF" | "fig4ysolidcore" | "fig6back" | "fig8back" | "fig9back"
                | "fig11back" | "fig5solidcore1sec" => "",
                _ => return Err(invalid(format!("Unexpected native fibre trace {key:?}"))),
            };
            Ok((key, signal, vec![figure.to_string(), material.to_owned()]))
        })?;
    }
    projection.finish()
}

fn nanosheets(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let names = [
        (
            "file_9c5f8eeb10254c70a4d529d6.xlsx",
            "Raman_MoS2_MoS2@Au",
            None,
        ),
        (
            "Fig 6a_SUPP S4b_Raman_Synthetic miR-9-3p_Cy5.5.xlsx",
            "Synthetic indistinguishable labels",
            Some("synthetic_nominal_nmolar"),
        ),
        (
            "Fig 7a_SUPP S4d_Raman_Cellular miR-210-3p_Cy3.xlsx",
            "Cellular miR-210-3p_Cy3",
            Some("cellular_mir210_nominal_nmolar"),
        ),
        (
            "Fig 8a_SUPP S4c_Raman_Cellular miR-9-3p_Cy5.5.xlsx",
            "Cellular miR-9-3p_Cy5.5",
            Some("cellular_mir9_nominal_nmolar"),
        ),
        (
            "SUPP S2_Raman_MoS2@Au_Cy3_Cy5.5 controls.xlsx",
            "MoS2@Au_Cy3_Cy5.5 controls",
            None,
        ),
    ];
    let synthetic_other = sheet(
        file(files, "Fig5a_SUPP S4a_Raman_Synthetic miR-210-3p_Cy3.xlsx")?,
        None,
        None,
    )?;
    let targets = descriptor["variables"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["role"] == "target")
        .map(|v| {
            v["name"]
                .as_str()
                .ok_or_else(|| invalid("Missing nanosheet target name"))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut projection =
        Projection::new(descriptor, strings(&["series_name", "native_condition"]))?;
    for (filename, name, response) in names {
        let data = sheet(file(files, filename)?, None, None)?;
        if name == "Synthetic indistinguishable labels" {
            require(
                data == synthetic_other,
                "Nominal synthetic Raman tables differ",
            )?;
        }
        let (header, rows) = table(&data)?;
        require(
            header[0].contains("Raman shift"),
            "Missing native nanosheet axis",
        )?;
        let axis = transposed(rows, 0);
        projection.add(
            descriptor,
            name,
            &axis,
            "",
            header.iter().enumerate().skip(1),
            |(idx, label)| {
                let mut annotation = strings(&[name, label]);
                let dose = match response {
                    Some(_) if label != "Blank" => {
                        let text = label
                            .strip_suffix(" nM")
                            .ok_or_else(|| invalid("Expected a native nanosheet nM label"))?;
                        require(number(text)? >= 0.0, "Invalid native dose")?;
                        text
                    }
                    _ => "",
                };
                annotation.extend(targets.iter().map(|target| {
                    if response == Some(*target) {
                        dose.to_owned()
                    } else {
                        String::new()
                    }
                }));
                Ok((format!("{name}_{label}"), transposed(rows, idx), annotation))
            },
        )?;
    }
    projection.finish()
}

fn fluorescence(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut source = archive(&file(files, "data.zip")?.bytes)?;
    let books = members(&mut source, |entry| entry.ends_with(".xlsx"))?;
    let mut by_figure = BTreeMap::new();
    for (name, index) in books {
        let figure = stem(&name)?.to_owned();
        if figure == "figure_5" {
            continue;
        }
        let bytes = member(&mut source, index)?;
        require(
            by_figure
                .insert(figure, BrowserFile { name, bytes })
                .is_none(),
            "Duplicate excitation workbook",
        )?;
    }
    let declarations = descriptor["sources"]
        .as_array()
        .ok_or_else(|| invalid("Missing excitation source declarations"))?;
    let mut axes = BTreeMap::new();
    let mut traces = BTreeMap::new();
    for declaration in declarations {
        let block = declaration["name"]
            .as_str()
            .ok_or_else(|| invalid("Missing excitation source name"))?;
        let (figure, name) = block
            .split_once(' ')
            .ok_or_else(|| invalid("Invalid excitation source name"))?;
        let book = by_figure
            .get(figure)
            .ok_or_else(|| invalid("Missing excitation workbook"))?;
        let rows = sheet(book, Some(name), None)?;
        let (axis, values): (_, Vec<(String, Row)>) = if name == "raw data" {
            require(
                rows.len() > 2 && rows.iter().all(|row| row.len() >= 5),
                "Invalid paired excitation sheet",
            )?;
            require(
                rows[2..].iter().all(|row| {
                    let left = row[0].parse::<f64>();
                    left.is_ok() && left == row[3].parse::<f64>()
                }),
                "Native excitation coordinate pair differs",
            )?;
            (
                transposed(&rows[2..], 0),
                [1, 4]
                    .into_iter()
                    .map(|column| {
                        (
                            format!(
                                "{block}_{}",
                                rows[0][column]
                                    .parse::<f64>()
                                    .map(|v| v.to_string())
                                    .unwrap_or_else(|_| rows[0][column].clone())
                            ),
                            transposed(&rows[2..], column),
                        )
                    })
                    .collect(),
            )
        } else {
            let start = usize::from(rows[0][0].parse::<f64>().is_err());
            require(
                rows.len() > start && rows[start..].iter().all(|row| row.len() >= 2),
                "Invalid excitation sheet",
            )?;
            (
                transposed(&rows[start..], 0),
                vec![(block.to_owned(), transposed(&rows[start..], 1))],
            )
        };
        axes.insert(block, axis);
        traces.insert(block, values);
    }
    let equal = |a: &[String], b: &[String]| -> Result<bool> {
        if a.len() != b.len() {
            return Ok(false);
        }
        for (u, v) in a.iter().zip(b) {
            if number(u)? != number(v)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    for (illustration, reference) in [
        ("figure_4 a", "figure_7b 785.1980 nm"),
        ("figure_4 b", "figure_7b 785.844 nm"),
    ] {
        let a = axes
            .get(illustration)
            .ok_or_else(|| invalid("Missing original illustration"))?;
        let b = axes
            .get(reference)
            .ok_or_else(|| invalid("Missing original reference"))?;
        require(
            equal(a, b)? && equal(&traces[illustration][0].1, &traces[reference][0].1)?,
            "Excitation illustrations do not reproduce the source reference",
        )?;
    }
    let mut projection = Projection::new(descriptor, strings(&["figure", "source_sheet"]))?;
    for (block, traces) in traces {
        let (figure, name) = block.split_once(' ').unwrap();
        let material = match (figure, name) {
            (
                "figure_4" | "figure_6" | "figure_7a" | "figure_7b" | "figure_7c" | "figure_7d"
                | "figure_8",
                _,
            ) => "Sesame oil",
            ("figure_9", "raw data") => "Cryptocyanine in ethanol",
            ("figure_9", "pure ethanol") => "Ethanol",
            ("figure_10", _) => "Human lung tissue",
            _ => return Err(invalid("Unexpected excitation source block")),
        };
        projection.add(
            descriptor,
            block,
            &axes[block],
            "",
            traces,
            |(key, signal)| Ok((key, signal, strings(&[figure, name, material]))),
        )?;
    }
    projection.finish()
}

fn coffee(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let spectra = file(files, "Mid_InfraredSpectraCoffee.xlsx")?;
    let book = nirs4all_formats::decode_xlsx_cells(
        &spectra.bytes,
        &spectra.name,
        nirs4all_formats::XlsxDecodeLimits::unlimited(),
    )
    .map_err(invalid)?;
    let [green, parchment, redundant] = book.sheets.as_slice() else {
        return Err(invalid("Unexpected coffee workbook sheets"));
    };
    let assays = file(files, "InitialCharacterizationCoffee.xlsx")?;
    let characterization = sheet(assays, None, None)?;
    let (header, references) = table(&characterization)?;
    let columns = fields(header, &["Type", "Samples", "Replicates"])?;
    require(header.len() >= 5, "Missing coffee reference fields")?;
    let keys_integer = |text: &str| -> Result<u64> {
        let value = number(text)?;
        require(
            value.fract() == 0.0 && (1.0..=9.0).contains(&value),
            "Invalid coffee lot or repeat key",
        )?;
        Ok(value as u64)
    };
    let mut metadata = HashMap::new();
    let (mut form, mut lot) = ("", 0);
    for row in references {
        if !row[columns[0]].is_empty() {
            form = row[columns[0]].trim();
        }
        if !row[columns[1]].is_empty() {
            lot = keys_integer(&row[columns[1]])?;
        }
        let name = match form {
            "Green coffee" => "Green",
            "Parchment" => "Parchment",
            _ => continue,
        };
        let rep = keys_integer(&row[columns[2]])?;
        number(&row[3])?;
        number(&row[4])?;
        require(
            (1..=9).contains(&lot)
                && (1..=3).contains(&rep)
                && metadata
                    .insert((name, lot, rep), [&row[3], &row[4]])
                    .is_none(),
            "Invalid or duplicate original coffee reference key",
        )?;
    }
    require(metadata.len() == 54, "Incomplete coffee reference coverage")?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "sample_number", "repeat_number", "coffee_form"]),
    )?;
    let mut observed = Vec::new();
    for (name, source) in [("Green", green), ("Parchment", parchment)] {
        let rows = sheet(spectra, Some(&source.name), Some((902, 28)))?;
        let axis = transposed(&rows[2..], 0);
        let mut lot = 0;
        projection.add(descriptor, name, &axis, "", 1..28, |column| {
            if !rows[0][column].is_empty() {
                lot = keys_integer(&rows[0][column])?;
            }
            let rep = keys_integer(&rows[1][column])?;
            require(
                lot == (column as u64 - 1) / 3 + 1 && rep == (column as u64 - 1) % 3 + 1,
                "Invalid coffee reading order or key",
            )?;
            let [wet, activity] = metadata
                .get(&(name, lot, rep))
                .ok_or_else(|| invalid("Missing coffee reference observation"))?;
            let signal = transposed(&rows[2..], column);
            observed.push(signal.clone());
            let mut annotation = vec![
                format!("{name}_{lot}"),
                lot.to_string(),
                rep.to_string(),
                name.into(),
            ];
            let targets = descriptor["variables"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|v| v["role"] == "target");
            for variable in targets {
                annotation.push(match variable["name"].as_str() {
                    Some("moisture_wb") => (*wet).clone(),
                    Some("water_activity") => (*activity).clone(),
                    _ => return Err(invalid("Unknown dry coffee target declaration")),
                });
            }
            Ok((format!("{name}_{lot}_{rep}"), signal, annotation))
        })?;
    }
    let summary = sheet(spectra, Some(&redundant.name), Some((55, 901)))?;
    for (index, row) in summary[1..].iter().enumerate() {
        let expected = &observed[(index + 27) % 54];
        for (left, right) in row[1..].iter().zip(expected) {
            require(
                number(left)? == number(right)?,
                "Redundant coffee matrix differs",
            )?;
        }
    }
    projection.finish()
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match Recipe::for_id(id).ok_or_else(|| Error::UnknownDataset(id.into()))? {
        Recipe::Mineral => optical(files, descriptor, false),
        Recipe::Leaves => optical(files, descriptor, true),
        Recipe::Fibre => fibre(files, descriptor),
        Recipe::Fluorescence => fluorescence(files, descriptor),
        Recipe::Tablets => tablets(files, descriptor),
        Recipe::Coffee => coffee(files, descriptor),
        Recipe::Nanosheets => nanosheets(files, descriptor),
    }
}

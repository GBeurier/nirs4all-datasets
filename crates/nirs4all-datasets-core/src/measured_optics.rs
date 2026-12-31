// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native original projections for the Wave 4 archive and workbook spectra.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;

use nirs4all_formats::{decode_xlsx_cells, open_bytes, XlsxCellValue, XlsxDecodeLimits};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use regex::Regex;
use serde_json::Value;
use zip::ZipArchive;

use crate::browser::BrowserFile;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{
    fields, file, invalid, number, require, sheet, strings, table, Projection,
};
use crate::{Error, Result};

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
type Row = Vec<String>;
type Rows = Vec<Row>;
type Series = (
    &'static str,
    &'static str,
    &'static str,
    Option<char>,
    usize,
    usize,
);
const SERIES: [Series; 6] = [
    (
        "daly_fuels",
        "FTIR-ATR-spectra-OSU-LBNL.zip",
        r"^[^/]+\.CSV$",
        Some(','),
        0,
        248,
    ),
    (
        "ganoderma_ftir",
        "Data.zip",
        r"^Data/FTIR/[1-8] no[12]\.csv$",
        Some(';'),
        2,
        16,
    ),
    (
        "easylift_raman",
        "Jackson_Osborne_and_Gwinnett_2021.zip",
        r"^3\. Raman/data/.+\.csv$",
        Some(','),
        0,
        4,
    ),
    (
        "oxide_raman",
        "Data.zip",
        r"^Data/Raman/.+\.txt$",
        None,
        1,
        4,
    ),
    (
        "ingv_kaolinite",
        "spectra.zip",
        r"^SAMPLE_1/.+\.txt$",
        None,
        1,
        8,
    ),
    (
        "alberts_ir",
        "Experimental Data.zip",
        r"^Experimental Data/MAA-\d+/MAA-\d+[ -]IR\.csv$",
        Some(';'),
        2,
        16,
    ),
];

pub(crate) fn supports(id: &str) -> bool {
    SERIES.iter().any(|series| series.0 == id)
        || matches!(
            id,
            "pigment_qcl"
                | "rdc_ftir"
                | "wood_weathering"
                | "snow_field"
                | "chitin_laccase_ftir"
                | "eeocm_pellets"
                | "igneous_rock_reff"
                | "soil_oxidation"
        )
}

fn csv(bytes: &[u8]) -> Result<Rows> {
    read_delimited_records(bytes, ',', true, None).map_err(invalid)
}

fn named(zip: &mut Archive<'_>, needle: &str) -> Result<Vec<u8>> {
    let records = members(zip, |name| {
        !name.ends_with('/') && !name.starts_with("__MACOSX/") && name.contains(needle)
    })?;
    require(
        records.len() == 1,
        &format!("Expected one archive member matching {needle:?}"),
    )?;
    member(zip, *records.values().next().unwrap())
}

fn two(bytes: &[u8], skip: usize, delim: Option<char>) -> Result<(Row, Row)> {
    let mut text = std::str::from_utf8(bytes)
        .map_err(invalid)?
        .trim_start_matches('\u{feff}');
    for _ in 0..skip {
        text = text
            .split_once('\n')
            .ok_or_else(|| invalid("Incomplete spectrum header"))?
            .1;
    }
    let rows = if let Some(delimiter) = delim {
        read_delimited_records(text.as_bytes(), delimiter, false, None).map_err(invalid)?
    } else {
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split_whitespace().map(str::to_owned).collect())
            .collect()
    };
    rows.into_iter()
        .map(|row| match <[String; 2]>::try_from(row) {
            Ok([axis, signal]) => Ok((axis, signal)),
            Err(_) => Err(invalid("Expected two spectrum columns")),
        })
        .collect::<Result<Vec<_>>>()
        .map(|rows| rows.into_iter().unzip())
}

fn transposed(rows: &[Row], column: usize) -> Row {
    rows.iter().map(|row| row[column].clone()).collect()
}

fn book(file: &BrowserFile) -> Result<nirs4all_formats::DecodedWorkbook> {
    decode_xlsx_cells(&file.bytes, &file.name, XlsxDecodeLimits::unlimited()).map_err(invalid)
}

fn cells(sheet: &nirs4all_formats::DecodedSheet) -> Result<Rows> {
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
            _ => {
                return Err(invalid(format!(
                    "Unexpected workbook cell in {}",
                    sheet.name
                )))
            }
        };
        let (row, column) = cell.position;
        rows[row as usize][column as usize] = token.clone();
    }
    Ok(rows)
}

fn grouped_series(id: &str, files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let &(_, filename, pattern, delimiter, skip, count) = SERIES
        .iter()
        .find(|series| series.0 == id)
        .ok_or_else(|| invalid("Missing spectrum series declaration"))?;
    let mut zip = archive(&file(files, filename)?.bytes)?;
    let pattern = Regex::new(pattern).map_err(invalid)?;
    let items = members(&mut zip, |name| pattern.is_match(name))?;
    require(
        items.len() == count,
        "Unexpected number of original spectra",
    )?;
    let reference = match id {
        "alberts_ir" => {
            let workbook = BrowserFile {
                name: "Reference.xlsx".into(),
                bytes: named(&mut zip, "Experimental Data/Reference.xlsx")?,
            };
            Some(sheet(&workbook, None, None)?)
        }
        "ingv_kaolinite" => Some(csv(&file(files, "metadata.csv")?.bytes)?),
        _ => None,
    };
    let metadata: &[&str] = match id {
        "daly_fuels" => &["sample_id", "member"],
        "ganoderma_ftir" => &["member", "variant", "replicate"],
        "ingv_kaolinite" => &["sample_id", "member", "acquisition_date", "mode", "site"],
        "alberts_ir" => &["sample_id", "member", "smiles", "formula"],
        _ => &["member"],
    };
    let mut labels = HashMap::new();
    if let Some(rows) = &reference {
        let (header, data) = table(rows)?;
        let expected = if id == "alberts_ir" {
            vec!["ID", "Name", "Smiles", "Chemical Formula"]
        } else {
            vec![
                "spectrum_file",
                "sample_name",
                "acquisition_date",
                "measurement_mode",
                "location",
                "n_bands",
            ]
        };
        let columns = fields(header, &expected)?;
        for row in data {
            require(
                labels
                    .insert(
                        row[columns[0]].clone(),
                        columns[1..]
                            .iter()
                            .map(|&column| row[column].clone())
                            .collect::<Row>(),
                    )
                    .is_none(),
                "Duplicate source reference key",
            )?;
        }
    }
    let mut grouped = Vec::<(Vec<u64>, Row, Vec<(String, Row, Row)>)>::new();
    let mut used = HashSet::new();
    let replicate = Regex::new(r"-REP\d+$").map_err(invalid)?;
    for (name, index) in items {
        let key = stem(&name)?;
        let mut bytes = member(&mut zip, index)?;
        let metadata = match id {
            "daly_fuels" => {
                let sample = replicate.replace(key, "").into_owned();
                vec![sample.clone(), name.clone(), sample]
            }
            "ganoderma_ftir" => {
                bytes
                    .iter_mut()
                    .filter(|byte| **byte == b',')
                    .for_each(|byte| *byte = b'.');
                let code = usize::from(key.as_bytes()[0] - b'1');
                let fungus = ["G. lingzhi", "G. sessile"][code / 4];
                let lignin = ["0", "0.5"][(code / 2) % 2];
                let post = ["none", "glycerol"][code % 2];
                vec![
                    name.clone(),
                    key[..1].into(),
                    key[key.len() - 1..].into(),
                    fungus.into(),
                    lignin.into(),
                    post.into(),
                ]
            }
            "ingv_kaolinite" => {
                let renamed = name
                    .rsplit('/')
                    .next()
                    .unwrap_or(&name)
                    .replace(".mn.", "_mn.");
                let evidence = labels
                    .get(&renamed)
                    .ok_or_else(|| invalid("Missing Kaolinite reference metadata"))?;
                require(
                    number(&evidence[4])? == 2151.0,
                    "Unexpected Kaolinite reference width",
                )?;
                used.insert(renamed);
                let code = key
                    .as_bytes()
                    .get(14)
                    .ok_or_else(|| invalid("Missing Kaolinite specimen code"))?;
                let needle = format!("spc_{}_kaolinite.mn", char::from(*code));
                require(
                    bytes
                        .windows(needle.len())
                        .any(|part| part == needle.as_bytes()),
                    "Kaolinite header disagrees with specimen",
                )?;
                let marker = b"Wavelength";
                let anchor = bytes
                    .windows(marker.len())
                    .rposition(|part| part == marker)
                    .ok_or_else(|| invalid("Missing Kaolinite wavelength header"))?;
                bytes.drain(..anchor);
                bytes
                    .iter_mut()
                    .filter(|byte| **byte == b',')
                    .for_each(|byte| *byte = b'.');
                vec![
                    evidence[0].clone(),
                    name.clone(),
                    evidence[1].clone(),
                    evidence[2].clone(),
                    evidence[3].clone(),
                ]
            }
            "alberts_ir" => {
                let ident = name
                    .rsplit('/')
                    .nth(1)
                    .ok_or_else(|| invalid("Missing compound directory"))?;
                require(
                    key.starts_with(ident),
                    "Mismatched Albert compound identifier",
                )?;
                let reference = labels
                    .get(ident)
                    .ok_or_else(|| invalid("Unknown Albert compound"))?;
                used.insert(ident.to_owned());
                vec![
                    ident.into(),
                    name.clone(),
                    reference[1].clone(),
                    reference[2].clone(),
                    reference[0].clone(),
                ]
            }
            _ => vec![name.clone(), key.into()],
        };
        let (axis, values) = two(&bytes, skip, delimiter)?;
        let numeric = axis
            .iter()
            .map(|value| number(value))
            .collect::<Result<Vec<_>>>()?;
        if id == "ingv_kaolinite" {
            require(
                numeric.iter().copied().eq((350..=2500).map(f64::from)),
                "Unexpected Kaolinite wavelength grid",
            )?;
        }
        let fingerprint = numeric
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>();
        if let Some((_, _, observations)) =
            grouped.iter_mut().find(|(grid, _, _)| *grid == fingerprint)
        {
            observations.push((key.into(), values, metadata));
        } else {
            grouped.push((fingerprint, axis, vec![(key.into(), values, metadata)]));
        }
    }
    require(used.len() == labels.len(), "Unused source reference keys")?;
    require(
        descriptor["sources"]
            .as_array()
            .is_some_and(|s| s.len() == grouped.len()),
        "Unexpected exact-axis groups",
    )?;
    let mut projection = Projection::new(descriptor, strings(metadata))?;
    for (index, (_, axis, observations)) in grouped.into_iter().enumerate() {
        projection.add(
            descriptor,
            &format!("grid_{}", index + 1),
            &axis,
            "",
            observations,
            Ok,
        )?;
    }
    projection.finish()
}

fn pigment(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "QCL_IR_spectral_libraries_pigments.zip")?.bytes)?;
    let mut projection = Projection::new(
        descriptor,
        strings(&["sample_id", "color", "count", "statistic"]),
    )?;
    let mut inventory = HashSet::new();
    for name in ["native", "firstderivative", "secondderivative"] {
        let rows = csv(&named(&mut zip, &format!("pigments_{name}"))?)?;
        let (header, data) = table(&rows)?;
        let indices = fields(&header[..4], &["identifier", "color", "count", "statistic"])?;
        let ids: HashSet<_> = data.iter().map(|row| row[indices[0]].clone()).collect();
        require(
            ids.len() == data.len() && data.iter().all(|row| row[indices[3]] == "average"),
            "Unexpected pigment identifiers or statistic",
        )?;
        if inventory.is_empty() {
            inventory = ids;
        } else {
            require(
                inventory == ids,
                "Pigment variants have different observation keys",
            )?;
        }
        projection.add(descriptor, name, &header[4..], "", data, |row| {
            let id = &row[indices[0]];
            let labels = vec![
                format!("pigment_{id}"),
                row[indices[1]].clone(),
                row[indices[2]].clone(),
                row[indices[3]].clone(),
                id.clone(),
            ];
            Ok((format!("{name}_{id}"), row[4..].to_vec(), labels))
        })?;
    }
    projection.finish()
}

fn catalysis(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "fastscan_2DIR_RDC_dimer_data.zip")?.bytes)?;
    let mut projection = Projection::new(descriptor, Vec::new())?;
    for (name, part) in [
        ("rdc", "FTIR_RDC_irradiation"),
        ("dimer", "FTIR_RhCl_dimer"),
    ] {
        let rows = csv(&named(&mut zip, part)?)?;
        let (header, data) = table(&rows)?;
        require(
            header
                .first()
                .is_some_and(|label| label == "wavenumber_cm1"),
            "Missing catalytic FTIR axis",
        )?;
        let axis = transposed(data, 0);
        projection.add(descriptor, name, &axis, "", 1..header.len(), |column| {
            Ok((
                header[column].clone(),
                transposed(data, column),
                vec![header[column].clone()],
            ))
        })?;
    }
    projection.finish()
}

fn weathering(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "PDST_GAWNSPLS_data_and_codes.zip")?.bytes)?;
    let mut projection = Projection::new(descriptor, strings(&["wavenumber"]))?;
    for coating in ["PC", "SFC"] {
        let mut baseline = Vec::new();
        for watts in [60, 120] {
            let key = format!("{coating}_{watts}W");
            let rows = csv(&named(&mut zip, &format!("/01_data/{key}.csv"))?)?;
            let (header, data) = table(&rows)?;
            let columns = fields(&header[..2], &["time", "wavenumber"])?;
            let (time_column, wavenumber_column) = (columns[0], columns[1]);
            let (initial, nonzero): (Vec<_>, Vec<_>) = data.iter().partition(|row| {
                row[time_column]
                    .parse::<f64>()
                    .is_ok_and(|value| value == 0.0)
            });
            if watts == 60 {
                baseline = initial.into_iter().cloned().collect();
            } else {
                require(
                    baseline.iter().eq(initial),
                    "Coating variants do not share the declared original baseline",
                )?;
            }
            let selected: Vec<_> = if watts == 60 {
                data.iter().collect()
            } else {
                nonzero
            };
            projection.add(
                descriptor,
                &key.to_ascii_lowercase(),
                &header[2..],
                "",
                selected,
                |row| {
                    let time = number(&row[time_column])?;
                    require(
                        time.fract() == 0.0,
                        "Nonintegral weathering time in observation key",
                    )?;
                    let irradiance = if time == 0.0 {
                        String::new()
                    } else {
                        watts.to_string()
                    };
                    Ok((
                        format!("{key}_{}_{time}", row[wavenumber_column]),
                        row[2..].to_vec(),
                        vec![
                            row[wavenumber_column].clone(),
                            row[time_column].clone(),
                            coating.into(),
                            irradiance,
                        ],
                    ))
                },
            )?;
        }
    }
    projection.finish()
}

fn snow(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    const META: &[&str] = &[
        "Lat",
        "Lon",
        "Date",
        "Hours",
        "Minutes",
        "TargetType",
        "SoilTemp",
        "GrainType",
        "SnowWater",
        "Impurities",
        "LandCover",
    ];
    const TARGET: &[&str] = &[
        "cloudiness",
        "SnowDepth",
        "SnowTemp5cm",
        "SnowTempHalf",
        "AirTemp",
        "GrainSize",
        "SnowPatch",
    ];
    let mut zip = archive(&file(files, "reflectance_spectra_field_2010_2011.zip")?.bytes)?;
    let means = csv(&named(&mut zip, "_average.csv")?)?;
    let stdev = csv(&named(&mut zip, "_standard_deviation.csv")?)?;
    let (columns, data) = table(&means)?;
    let (sd_columns, sd) = table(&stdev)?;
    let axis = transposed(data, 0);
    require(
        columns[0] == "Wavelength" && columns == sd_columns && axis == transposed(sd, 0),
        "Snow averages and standard deviations differ in axis or observation IDs",
    )?;
    let reference = csv(&named(&mut zip, "_measurement_site_characteristics.csv")?)?;
    let (header, rows) = table(&reference)?;
    let index = fields(header, &["ID", "Date", "TargetType"])?;
    let label_columns = fields(
        header,
        &META.iter().chain(TARGET).copied().collect::<Vec<_>>(),
    )?;
    let lookup: HashMap<_, _> = rows
        .iter()
        .map(|row| (row[index[0]].as_str(), row))
        .collect();
    require(
        lookup.len() == rows.len() && rows.len() + 1 == columns.len(),
        "Unexpected snow reference coverage",
    )?;
    let mut group = [Vec::new(), Vec::new()];
    for (column, id) in columns.iter().enumerate().skip(1) {
        let row = lookup
            .get(id.as_str())
            .ok_or_else(|| invalid("Missing snow site observation"))?;
        require(
            id.get(..8) == Some(row[index[1]].as_str()),
            "Snow observation date disagrees with identifier",
        )?;
        let (block, surface) = match row[index[2]].as_str() {
            "1" => (0, "snow"),
            "2" => (0, "snow_trunk_shadow"),
            "3" => (0, "snow_branch_shadow"),
            "4" => (1, "open_ground"),
            "5" => (1, "lichen"),
            "7" => (1, "moss"),
            _ => return Err(invalid("Unknown snow surface code")),
        };
        let mut labels: Row = label_columns
            .iter()
            .map(|&column| {
                if row[column].parse::<f64>().is_ok_and(|value| value == -99.0) {
                    String::new()
                } else {
                    row[column].clone()
                }
            })
            .collect();
        labels.push(surface.into());
        group[block].push((id.clone(), transposed(data, column), labels));
    }
    let mut projection = Projection::new(descriptor, strings(META))?;
    for (name, observations) in ["snow", "bare"].into_iter().zip(group) {
        projection.add(descriptor, name, &axis, "", observations, Ok)?;
    }
    projection.finish()
}

fn native(name: &str, bytes: &[u8]) -> Result<(String, Vec<f64>, Vec<f64>)> {
    let mut records = open_bytes(name, bytes).map_err(invalid)?;
    require(records.len() == 1, "Expected one native spectral record")?;
    let record = records.pop().unwrap();
    let (name, signal) = record
        .signals
        .into_iter()
        .next()
        .ok_or_else(|| invalid("Missing native spectral signal"))?;
    Ok((name, signal.axis.values, signal.values))
}

fn numeric_text(values: &[f64]) -> Row {
    values
        .iter()
        .map(|value| {
            if value.is_nan() {
                String::new()
            } else {
                value.to_string()
            }
        })
        .collect()
}

fn membranes(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut projection = Projection::new(descriptor, Vec::new())?;
    let mut axis = Vec::new();
    let mut observations = Vec::new();
    for name in ["Chit-LAC.dpt", "Chit.dpt"] {
        let (_, wavelengths, spectra) = native(name, &file(files, name)?.bytes)?;
        if axis.is_empty() {
            axis = wavelengths;
        } else {
            require(wavelengths == axis, "Membrane spectra have different axes")?;
        }
        let key = stem(name)?.to_owned();
        observations.push((key.clone(), numeric_text(&spectra), vec![key]));
    }
    projection.add(
        descriptor,
        "ftir",
        &numeric_text(&axis),
        "",
        observations,
        Ok,
    )?;
    projection.finish()
}

fn pellets(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "EEOCM_Raw _FTIR_GC-MS.zip")?.bytes)?;
    let rows = sheet(
        file(files, "EEOCM_FTIR_peaks.xlsx")?,
        Some("Spectra"),
        Some((7469, 5)),
    )?;
    let mut groups = BTreeMap::<String, (Vec<f64>, Vec<(String, Row, Row)>)>::new();
    let pattern =
        Regex::new(r"^EEOCM_FTIR_rep([12])_(raw_%T|processed_Abs)\.SPA$").map_err(invalid)?;
    let entries = members(&mut zip, |name| name.ends_with(".SPA"))?;
    require(entries.len() == 4, "Missing pellet replicate")?;
    let mut entries = entries.into_iter().collect::<Vec<_>>();
    entries.sort_by_key(|(_, index)| *index);
    for (name, index) in entries {
        let captures = pattern
            .captures(&name)
            .ok_or_else(|| invalid("Unexpected pellet native acquisition name"))?;
        let (kind, axis, spectra) = native(&name, &member(&mut zip, index)?)?;
        let raw = &captures[2] == "raw_%T";
        require(
            kind == if raw { "transmittance" } else { "absorbance" },
            "Unexpected pellet native signal kind",
        )?;
        let rep = captures[1].parse::<usize>().map_err(invalid)?;
        let column = rep + if raw { 0 } else { 2 };
        let tolerance = if raw { 0.000051 } else { 0.00000051 };
        require(
            axis.len() == rows.len() - 1 && spectra.len() == axis.len(),
            "Unexpected pellet native array dimensions",
        )?;
        for ((&wavelength, &value), row) in axis.iter().zip(&spectra).zip(&rows[1..]) {
            require(
                (number(&row[0])? - wavelength).abs() <= 0.00005
                    && (number(&row[column])? - value).abs() <= tolerance,
                "Pellet native record disagrees with its tabular replicate",
            )?;
        }
        let (previous, observations) = groups
            .entry(kind)
            .or_insert_with(|| (axis.clone(), Vec::new()));
        require(
            *previous == axis,
            "Pellet replicates use different native axes",
        )?;
        observations.push((
            format!("pellet_{rep}"),
            numeric_text(&spectra),
            vec!["EEOCM".into(), format!("rep_{rep}")],
        ));
    }
    let mut projection = Projection::new(descriptor, strings(&["sample_id", "replicate"]))?;
    for (kind, (axis, observations)) in groups {
        projection.add(
            descriptor,
            &kind,
            &numeric_text(&axis),
            "",
            observations,
            Ok,
        )?;
    }
    projection.finish()
}

fn rocks(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut axis = Vec::new();
    let mut observations = Vec::new();
    for (filename, unpolished) in [("FIgure_5.xlsx", false), ("Figure_S2.xlsx", true)] {
        let decoded = book(file(files, filename)?)?;
        for sheet in &decoded.sheets {
            let rows = cells(sheet)?;
            require(
                rows.len() == 2053
                    && rows[0].len() >= 5
                    && rows[0][0].contains('μ')
                    && rows[0][1].contains("REFF"),
                "Unexpected igneous rock workbook headings",
            )?;
            let grid = rows[2..]
                .iter()
                .map(|row| number(&row[0]).map(|value| value * 1000.0))
                .collect::<Result<Vec<_>>>()?;
            if axis.is_empty() {
                axis = grid;
            } else {
                require(
                    axis == grid,
                    "Igneous rock spectra have different wavelength axes",
                )?;
            }
            for column in 1..5 {
                let (rock, prep) = if unpolished {
                    (rows[1][column].to_lowercase(), "unpolished".into())
                } else {
                    (sheet.name.clone(), rows[1][column].clone())
                };
                observations.push((
                    format!("{rock}_{prep}"),
                    transposed(&rows[2..], column),
                    vec![rock, prep],
                ));
            }
        }
    }
    let mut projection = Projection::new(descriptor, Vec::new())?;
    projection.add(
        descriptor,
        "reff",
        &numeric_text(&axis),
        "",
        observations,
        Ok,
    )?;
    projection.finish()
}

fn soils(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    const META: &[&str] = &[
        "Soil",
        "Sample_unique",
        "Sample_nr",
        "rep",
        "Treatment",
        "Thermal_temp_degree",
        "Thermal_duration_min",
        "chemical_oxidant",
        "chemical_comment",
        "thermal_sample_g",
        "thermal_sample_ash_g",
        "TOC_residue_pc",
        "ID",
        "material_ID",
        "mineral",
        "unique_name",
        "type",
        "Replicate",
    ];
    const TARGET: &[&str] = &[
        "TOC_bulk_pc",
        "TIC_bulk_pc",
        "thermal_LOI_pc",
        "TC_IRMS_pc",
        "TIC_IRMS",
        "TOC_IRMS_pc",
    ];
    type Values = HashMap<String, String>;
    let rows = csv(&file(files, "dat_soil_OM_removal.csv")?.bytes)?;
    let (header, data) = table(&rows)?;
    let indices = fields(
        header,
        &[
            "Soil",
            "Sample_nr",
            "Sample_unique",
            "TOC_bulk_pc",
            "TIC_bulk_pc",
        ],
    )?;
    let mut bulk = HashMap::<String, Values>::new();
    let mut treated = HashMap::new();
    for row in data {
        let soil = row[indices[0]].clone();
        let sample = row[indices[1]].clone();
        let bulk_labels = [0, 2, 3, 4]
            .into_iter()
            .map(|pos| {
                let index = indices[pos];
                (header[index].clone(), row[index].clone())
            })
            .collect();
        if let Some(previous) = bulk.insert(soil, bulk_labels) {
            require(
                previous == bulk[&row[indices[0]]],
                "Conflicting bulk soil assays",
            )?;
        }
        let labels = header
            .iter()
            .cloned()
            .zip(row.iter().cloned())
            .map(|(key, value)| {
                let value = if key == "Treatment" {
                    value.trim().into()
                } else {
                    value
                };
                (key, value)
            })
            .collect::<Values>();
        require(
            treated.insert(sample, labels).is_none(),
            "Duplicate soil treatment key",
        )?;
    }
    require(bulk.len() == 6, "Unexpected number of bulk soils")?;
    let mut projection = Projection::new(
        descriptor,
        [vec!["sample_id".into()], strings(META)].concat(),
    )?;
    let labels = |sample: &str, values: &Values| -> Row {
        std::iter::once(sample.to_owned())
            .chain(
                META.iter()
                    .chain(TARGET)
                    .map(|name| values.get(*name).cloned().unwrap_or_default()),
            )
            .collect()
    };
    let mut zip = archive(&file(files, "spectra.zip")?.bytes)?;
    let specifications = [
        ("bulk", "soil_bulk_spc", 1),
        ("treated", "treatment_soil_spc", 1),
        ("reference_minerals", "reference_minerals_spc", 5),
        ("spiking", "spiking_spc", 3),
    ];
    for (name, query, first_band) in specifications {
        let rows = csv(&named(&mut zip, query)?)?;
        let (header, data) = table(&rows)?;
        let native_indices = fields(
            &header[..first_band],
            if first_band == 1 {
                &["ID"]
            } else {
                &["ID", "material_ID"]
            },
        )?;
        if name == "bulk" || name == "treated" {
            require(
                data.len()
                    == if name == "bulk" {
                        bulk.len()
                    } else {
                        treated.len()
                    },
                "Incomplete soil treatment coverage",
            )?;
        }
        projection.add(descriptor, name, &header[first_band..], "", data, |row| {
            let native_id = &row[native_indices[0]];
            let (id, metadata) = match name {
                "bulk" => {
                    let soil = native_id.replace(' ', "_");
                    let reference = bulk
                        .get(&soil)
                        .ok_or_else(|| invalid("Unknown bulk soil assay key"))?;
                    (format!("bulk_{soil}"), labels(&soil, reference))
                }
                "treated" => {
                    let reference = treated
                        .get(native_id)
                        .ok_or_else(|| invalid("Unknown treated soil assay key"))?;
                    (
                        format!("treated_{native_id}"),
                        labels(&reference["Soil"], reference),
                    )
                }
                _ => {
                    let raw = header[..first_band]
                        .iter()
                        .cloned()
                        .zip(row.iter().take(first_band).cloned())
                        .collect::<Values>();
                    (
                        format!("{name}_{native_id}"),
                        labels(&format!("{name}_{}", row[native_indices[1]]), &raw),
                    )
                }
            };
            Ok((id, row[first_band..].to_vec(), metadata))
        })?;
    }
    let mut zip = archive(&file(files, "R_code_spectral_subtraction.zip")?.bytes)?;
    let rows = csv(&named(&mut zip, "/data/spc_data_all.csv")?)?;
    let (header, data) = table(&rows)?;
    require(
        header[..2] == ["ID", "Replicate"],
        "Unexpected soil replicate identifiers",
    )?;
    let mut paired = HashSet::new();
    projection.add(
        descriptor,
        "replicates",
        &header[2..],
        "spc.",
        data,
        |row| {
            let lookup = &row[0];
            let rep = &row[1];
            let (tag, reference) = match (bulk.get(lookup), treated.get(lookup)) {
                (Some(reference), None) => ("bulk", reference),
                (None, Some(reference)) => ("treated", reference),
                _ => return Err(invalid("Ambiguous soil replicate link")),
            };
            paired.insert(lookup.clone());
            let mut metadata = labels(&reference["Soil"], reference);
            let index = META.iter().position(|name| *name == "Replicate").unwrap() + 1;
            metadata[index] = rep.clone();
            metadata[META.iter().position(|name| *name == "ID").unwrap() + 1] = lookup.clone();
            Ok((
                format!("rep_{tag}_{lookup}_{rep}"),
                row[2..].to_vec(),
                metadata,
            ))
        },
    )?;
    require(
        paired.len() == bulk.len() + treated.len(),
        "Unused soil replicate references",
    )?;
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
        "pigment_qcl" => pigment(files, descriptor),
        "rdc_ftir" => catalysis(files, descriptor),
        "wood_weathering" => weathering(files, descriptor),
        "snow_field" => snow(files, descriptor),
        "soil_oxidation" => soils(files, descriptor),
        "chitin_laccase_ftir" => membranes(files, descriptor),
        "eeocm_pellets" => pellets(files, descriptor),
        "igneous_rock_reff" => rocks(files, descriptor),
        other if supports(other) => grouped_series(other, files, descriptor),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

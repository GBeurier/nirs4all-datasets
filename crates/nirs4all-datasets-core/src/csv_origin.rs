// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Projections of pinned, single-file measured origins to IO's standard tables.

use std::collections::{HashMap, HashSet};

use csv::{Writer, WriterBuilder};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::{Error, Result};

type Record = Vec<String>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Recipe {
    Aerosol,
    Blueberry,
    Lichen,
    Hsdos,
    Pressed,
    Metabeau,
    Led,
    Trays,
    Oils,
}

impl Recipe {
    fn for_id(id: &str) -> Option<Self> {
        Some(match id {
            "aerosol_deposition" => Self::Aerosol,
            "blueberry_taste_linksquare" => Self::Blueberry,
            "boreal_lichens" => Self::Lichen,
            "hsdos" => Self::Hsdos,
            "pressed_soil_means" => Self::Pressed,
            "metabeau_single_berry" => Self::Metabeau,
            "led_soils" => Self::Led,
            "grape_trays_specim" => Self::Trays,
            "grappe_raman_oils" => Self::Oils,
            _ => return None,
        })
    }

    fn delimiter(self) -> char {
        match self {
            Self::Metabeau | Self::Led | Self::Trays | Self::Oils => ';',
            _ => ',',
        }
    }

    fn axis(self, label: &str) -> Result<f64> {
        let coordinate = match self {
            Self::Blueberry => label.strip_prefix('X'),
            Self::Lichen => label.strip_prefix("wl"),
            Self::Hsdos => label.strip_prefix("SPC."),
            Self::Metabeau => label.strip_prefix("NIRS."),
            Self::Led => label
                .strip_prefix("R_")
                .and_then(|s| s.strip_suffix("nm [%]")),
            Self::Trays => label.strip_prefix("x."),
            _ => Some(label),
        }
        .ok_or_else(|| refuse(format!("Invalid original spectral header {label:?}")))?;
        number(&coordinate.replace(',', "."))
    }
}

pub(crate) fn supports(id: &str) -> bool {
    Recipe::for_id(id).is_some()
}

fn refuse(message: impl Into<String>) -> Error {
    Error::NotFetchable(message.into())
}

fn require(condition: bool, message: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(refuse(message))
    }
}

fn number(text: &str) -> Result<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| refuse(format!("Invalid finite number {text:?}")))
}

fn default_missing(cell: &str) -> bool {
    matches!(
        cell,
        "" | "#N/A"
            | "#N/A N/A"
            | "#NA"
            | "-1.#IND"
            | "-1.#QNAN"
            | "-NaN"
            | "-nan"
            | "1.#IND"
            | "1.#QNAN"
            | "<NA>"
            | "N/A"
            | "NA"
            | "NULL"
            | "NaN"
            | "None"
            | "n/a"
            | "nan"
            | "null"
    )
}

fn csv_records(recipe: Recipe, text: &str) -> Result<(Record, Vec<Record>)> {
    // The audited aerosol and lichen origins put comments on dedicated lines.
    let filtered;
    let input = match recipe {
        Recipe::Aerosol | Recipe::Lichen => {
            filtered = text
                .split_inclusive('\n')
                .filter(|line| !line.starts_with('#'))
                .collect::<String>();
            &filtered
        }
        _ => text,
    };
    let mut records = read_delimited_records(input.as_bytes(), recipe.delimiter(), true, None)
        .map_err(|error| refuse(error.to_string()))?
        .into_iter();
    let mut header = records
        .next()
        .ok_or_else(|| refuse("Missing original CSV header"))?;
    if matches!(recipe, Recipe::Aerosol | Recipe::Blueberry) {
        header
            .iter_mut()
            .for_each(|field| *field = field.trim().into());
    }
    let rows: Vec<_> = records
        .filter(|record| record.len() != 1 || !record[0].is_empty())
        .collect();
    require(
        header.iter().collect::<HashSet<_>>().len() == header.len()
            && rows.iter().all(|row| row.len() == header.len()),
        "Original CSV header is ambiguous or a row has a different width",
    )?;
    Ok((header, rows))
}

struct Labels {
    columns: Record,
    rows: Vec<Record>,
    spectral_start: usize,
}

const BLUEBERRY: [&str; 5] = [
    "Sample_number",
    "Measuring_side",
    "Taste_character",
    "Device_number",
    "Replicate_number",
];
const METABEAU: [&str; 19] = [
    "ID",
    "sample",
    "berry",
    "sample_ID",
    "year",
    "daf",
    "expert_stage",
    "selection",
    "rna",
    "berry_volume",
    "hplc_glucose",
    "hplc_fructose",
    "hplc_tartaric",
    "hplc_malic",
    "hplc_shikimic",
    "hplc_sum_GF",
    "hplc_ratio_MT",
    "hplc_ratio_GF",
    "hplc_K",
];

fn blueberry_labels(header: &[String], rows: &[Record]) -> Result<Vec<Record>> {
    require(
        header.starts_with(&BLUEBERRY.map(String::from)),
        "Unexpected blueberry measurement schema",
    )?;
    let mut groups = HashMap::new();
    let mut values: [HashSet<&str>; 5] = std::array::from_fn(|_| HashSet::new());
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        let [fruit, side, taste, device, replicate] = &row[..5] else {
            unreachable!()
        };
        for ((seen, cell), upper) in values.iter_mut().zip(row).zip([50, 3, 4, 3, 3]) {
            require(
                cell.parse::<usize>()
                    .is_ok_and(|value| value > 0 && value <= upper && value.to_string() == *cell),
                "Unexpected blueberry sample, side, taste, device or replicate",
            )?;
            seen.insert(cell);
        }
        let sample = format!("{device}:{fruit}");
        let observation = format!("{sample}:{side}:{replicate}");
        let face = match side.as_str() {
            "1" => "top",
            "2" => "bottom",
            _ => "side",
        };
        let class = match taste.as_str() {
            "1" => "sweet",
            "2" => "neutral",
            "3" => "lightly sour",
            _ => "sour",
        };
        let (expected, count) = groups.entry(sample.clone()).or_insert((class, 0));
        require(*expected == class, "Conflicting blueberry taste labels")?;
        *count += 1;
        let mut labels = vec![observation.clone(), sample];
        labels.extend_from_slice(&row[..5]);
        labels.extend([observation, face.into(), class.into()]);
        output.push(labels);
    }
    require(
        groups.len() == 150
            && groups.values().all(|(_, count)| *count == 9)
            && values.iter().map(HashSet::len).eq([50, 3, 4, 3, 3]),
        "Incomplete blueberry groups",
    )?;
    Ok(output)
}

fn lichen_labels(header: &[String], rows: &[Record]) -> Result<Vec<Record>> {
    require(
        header.first().is_some_and(|name| name == "Lichen_sample"),
        "Missing lichen sample header",
    )?;
    let mut pairs = HashMap::new();
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        let mut fields = row[0].rsplitn(3, '_');
        let (Some(repeat), Some(state), Some(taxon)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return Err(refuse("Invalid lichen identifier"));
        };
        require(
            !repeat.is_empty()
                && repeat.bytes().all(|b| b.is_ascii_digit())
                && !taxon.is_empty()
                && matches!(state, "fresh" | "dry"),
            "Invalid lichen identifier",
        )?;
        let sample = format!("{taxon}_{repeat}");
        *pairs.entry(sample.clone()).or_insert(0_u8) |= if state == "fresh" { 1 } else { 2 };
        output.push(vec![
            row[0].clone(),
            sample,
            taxon.into(),
            state.into(),
            repeat.into(),
        ]);
    }
    require(
        pairs.values().all(|&pair| pair == 3),
        "Unpaired lichen identifiers",
    )?;
    Ok(output)
}

fn metabeau_labels(header: &[String], rows: &[Record]) -> Result<Vec<Record>> {
    require(
        header.starts_with(&METABEAU.map(String::from)),
        "Unexpected MetabEAU analytical schema",
    )?;
    let mut ids = HashSet::new();
    let mut berry_codes = HashSet::new();
    let mut stages = HashSet::new();
    let mut missing = 0;
    let mut selected = 0;
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        require(
            row[1] == format!("{}_{}", row[3], row[4]) && ids.insert(&row[0]),
            "Invalid MetabEAU sample code",
        )?;
        berry_codes.insert(&row[3]);
        stages.insert((row[4].as_str(), row[6].as_str()));
        missing += usize::from(row[9] == "NA");
        selected += usize::from(row[7] == "Y");
        let assay = row[10..19]
            .iter()
            .map(|value| number(value))
            .collect::<Result<Vec<_>>>()?;
        let [glucose, fructose, tartaric, malic, _, sum, ratio_mt, ratio_gf, _] = assay[..] else {
            unreachable!()
        };
        require(
            (sum - glucose - fructose).abs() <= 0.100001
                && (ratio_gf - glucose / fructose).abs() <= 5e-8
                && (ratio_mt - malic / tartaric).abs() <= 0.051,
            "Inconsistent MetabEAU analytical references",
        )?;
        let mut labels = vec![row[1].clone(), row[1].clone()];
        labels.extend_from_slice(&row[..19]);
        labels.push(row[9].clone());
        if row[9] == "NA" {
            labels[11].clear();
        } else {
            number(&row[9])?;
        }
        output.push(labels);
    }
    let expected_stages = [
        ("2018", "L5"),
        ("2018", "S6"),
        ("2018", "S7"),
        ("2018", "R8"),
        ("2018", "R9"),
        ("2018", "R10"),
        ("2018", "Sh11"),
        ("2019", "G1"),
        ("2019", "G2"),
        ("2019", "G3"),
        ("2019", "L4"),
    ];
    require(
        berry_codes.len() == 139
            && missing == 8
            && selected == 125
            && stages == HashSet::from(expected_stages),
        "Unexpected MetabEAU stages, selection flags or berry masks",
    )?;
    Ok(output)
}

fn oil_labels(rows: &[Record]) -> Result<Vec<Record>> {
    let mut groups = HashMap::<_, (usize, HashSet<&str>)>::new();
    let mut starts = Vec::with_capacity(rows.len());
    for row in rows {
        let day = row[1]
            .parse::<i64>()
            .map_err(|_| refuse("Invalid Raman oil observation day"))?;
        let repeat = row[2]
            .get(1..)
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or_else(|| refuse("Invalid Raman oil replicate"))?;
        let start = day
            .checked_sub(repeat)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| refuse("Invalid Raman oil series start"))?;
        starts.push(start);
        let (count, replicates) = groups.entry((&row[0], start)).or_default();
        *count += 1;
        replicates.insert(&row[2]);
    }
    let incomplete: HashSet<_> = groups
        .iter()
        .filter(|(_, (count, replicates))| *count != 5 || replicates.len() != 5)
        .map(|(&(date, _), _)| date)
        .collect();
    let mut missing = 0;
    let mut output = Vec::with_capacity(rows.len());
    for (row, start) in rows.iter().zip(starts) {
        let observation = format!("{}:{}", row[0], row[1]);
        let group = if incomplete.contains(&row[0]) {
            missing += 1;
            String::new()
        } else {
            format!("{}:{start}", row[0])
        };
        let fraction = row[3].strip_suffix('%').unwrap_or(&row[3]);
        number(fraction)?;
        let mut labels = vec![observation.clone()];
        labels.extend_from_slice(&row[..9]);
        labels.extend([fraction.into(), group, observation]);
        output.push(labels);
    }
    require(missing == 30, "Unexpected Raman oil grouping")?;
    Ok(output)
}

fn row_labels(recipe: Recipe, header: &[String], rows: &[Record]) -> Result<Labels> {
    let start = match recipe {
        Recipe::Blueberry | Recipe::Led => 5,
        Recipe::Lichen | Recipe::Pressed => 1,
        Recipe::Metabeau => 19,
        Recipe::Hsdos => 15,
        Recipe::Trays => 3,
        Recipe::Oils => 9,
        Recipe::Aerosol => unreachable!(),
    };
    require(header.len() > start, "Missing original spectral columns")?;
    let (columns, rows) = match recipe {
        Recipe::Blueberry => {
            let columns = ["observation_id", "sample_id"]
                .into_iter()
                .chain(BLUEBERRY)
                .chain(["reading", "face", "taste"])
                .map(String::from)
                .collect();
            (columns, blueberry_labels(header, rows)?)
        }
        Recipe::Lichen => (
            [
                "observation_id",
                "sample_id",
                "taxon",
                "condition",
                "number",
            ]
            .map(String::from)
            .to_vec(),
            lichen_labels(header, rows)?,
        ),
        Recipe::Metabeau => {
            let mut fields = METABEAU;
            fields[3] = "berry_sample_code";
            (
                ["observation_id", "sample_id"]
                    .into_iter()
                    .chain(fields)
                    .chain(["berry_volume_raw"])
                    .map(String::from)
                    .collect(),
                metabeau_labels(header, rows)?,
            )
        }
        Recipe::Hsdos => {
            let key = header[..start]
                .iter()
                .position(|name| name == "SAMPLE_TDR_ID")
                .ok_or_else(|| refuse("Missing soil profile identifier column"))?;
            let mut columns = vec!["observation_id".into(), "sample_id".into()];
            columns.extend_from_slice(&header[..start]);
            columns.push("profile_key".into());
            let mut output = Vec::with_capacity(rows.len());
            for row in rows {
                let id = &row[key];
                require(!default_missing(id), "Missing soil observation identifier")?;
                let profile = id
                    .rsplit_once('/')
                    .map_or(id.as_str(), |(prefix, _)| prefix);
                let mut labels = vec![id.clone(), id.clone()];
                labels.extend(row[..start].iter().map(|cell| {
                    if default_missing(cell) {
                        String::new()
                    } else {
                        cell.clone()
                    }
                }));
                labels.push(profile.into());
                output.push(labels);
            }
            (columns, output)
        }
        Recipe::Pressed => {
            require(
                header[0] == "sample_id",
                "Missing pressed-soil identifier column",
            )?;
            (
                vec!["observation_id".into()],
                rows.iter().map(|row| vec![row[0].clone()]).collect(),
            )
        }
        Recipe::Led => (
            [
                "observation_id",
                "sample_id",
                "No",
                "soil_type",
                "dish",
                "particle_size_mm",
                "moisture_pct",
            ]
            .map(String::from)
            .to_vec(),
            rows.iter()
                .map(|row| {
                    let mut labels = vec![row[0].clone(), format!("{}-{}", row[1], row[2])];
                    labels.extend_from_slice(&row[..start]);
                    labels
                })
                .collect(),
        ),
        Recipe::Trays => (
            ["observation_id", "tray_index", "cultivar", "sugar"]
                .map(String::from)
                .to_vec(),
            rows.iter()
                .map(|row| {
                    number(&row[2])?;
                    Ok(vec![
                        row[0].clone(),
                        row[0].clone(),
                        row[1].clone(),
                        row[2].clone(),
                    ])
                })
                .collect::<Result<_>>()?,
        ),
        Recipe::Oils => (
            [
                "observation_id",
                "date",
                "obs_day",
                "replicate",
                "evoo_raw",
                "sunflower_raw",
                "integration_ms",
                "scans",
                "power_mw",
                "series_type",
                "evoo",
                "mixture_group",
                "reading",
            ]
            .map(String::from)
            .to_vec(),
            oil_labels(rows)?,
        ),
        Recipe::Aerosol => unreachable!(),
    };
    Ok(Labels {
        columns,
        rows,
        spectral_start: start,
    })
}

fn transpose_aerosol(
    text: &str,
    header: Record,
    rows: Vec<Record>,
) -> Result<(Vec<f64>, Vec<Record>, Labels)> {
    require(
        header.first().is_some_and(|name| name == "Wavenumbers"),
        "Missing aerosol wavenumber header",
    )?;
    let mut doses = HashMap::new();
    for comment in text.lines().take_while(|line| line.starts_with('#')) {
        if let Some((key, value)) = comment[1..].split_once('=') {
            number(value)?;
            require(
                doses.insert(key.trim(), value.trim()).is_none(),
                "Duplicate aerosol thickness key",
            )?;
        }
    }
    require(
        doses.len() + 1 == header.len(),
        "Unexpected aerosol thickness keys",
    )?;
    let labels: Vec<Record> = header[1..]
        .iter()
        .map(|id| {
            let thickness = doses
                .get(id.as_str())
                .ok_or_else(|| refuse("Missing aerosol thickness key"))?;
            Ok(vec![id.clone(), id.clone(), (*thickness).into()])
        })
        .collect::<Result<_>>()?;
    let mut axis = Vec::with_capacity(rows.len());
    let mut signals = vec![Vec::with_capacity(rows.len()); labels.len()];
    for row in rows {
        let mut cells = row.into_iter();
        axis.push(number(&cells.next().expect("checked CSV row width"))?);
        for (signal, cell) in signals.iter_mut().zip(cells) {
            signal.push(cell);
        }
    }
    let columns = ["observation_id", "sample_id", "thickness_cm"]
        .map(String::from)
        .to_vec();
    Ok((
        axis,
        signals,
        Labels {
            columns,
            rows: labels,
            spectral_start: 0,
        },
    ))
}

fn writer() -> Writer<Vec<u8>> {
    WriterBuilder::new().delimiter(b';').from_writer(Vec::new())
}

fn write(
    writer: &mut Writer<Vec<u8>>,
    cells: impl IntoIterator<Item = impl AsRef<[u8]>>,
) -> Result<()> {
    writer
        .write_record(cells)
        .map_err(|error| refuse(error.to_string()))
}

fn finish(writer: Writer<Vec<u8>>, name: &str) -> Result<BrowserFile> {
    let bytes = writer
        .into_inner()
        .map_err(|error| refuse(error.to_string()))?;
    Ok(BrowserFile {
        name: name.into(),
        bytes,
    })
}

fn axis_matches(source: &Value, axis: &[f64]) -> bool {
    let (Some(first), Some(last)) = (axis.first(), axis.last()) else {
        return false;
    };
    let ascending = first < last;
    let close = |label: &str, value: f64| {
        source[label]
            .as_f64()
            .is_some_and(|expected| (expected - value).abs() <= 1e-8 * value.abs().max(1.0))
    };
    axis.windows(2).all(|pair| {
        if ascending {
            pair[0] < pair[1]
        } else {
            pair[0] > pair[1]
        }
    }) && close("axis_min", first.min(*last))
        && close("axis_max", first.max(*last))
}

fn project_tables(
    recipe: Recipe,
    source: &Value,
    descriptor: &Value,
    axis: Vec<f64>,
    rows: Vec<Record>,
    labels: Labels,
) -> Result<Vec<BrowserFile>> {
    require(
        source["n_variables"].as_u64() == Some(axis.len() as u64)
            && source["n_observations"].as_u64() == Some(rows.len() as u64)
            && labels.rows.len() == rows.len()
            && axis_matches(source, &axis),
        "Original measured dimensions or spectral axis differ from the descriptor",
    )?;
    let ordinal = match recipe {
        Recipe::Blueberry => Some(1),
        Recipe::Lichen | Recipe::Hsdos | Recipe::Metabeau => Some(350),
        _ => None,
    };
    if let Some(start) = ordinal {
        require(
            axis.iter()
                .enumerate()
                .all(|(index, &value)| value == (start + index) as f64),
            "Unexpected integer spectral grid",
        )?;
    }
    require(
        (descriptor["ids"]["sample_id_available"] == true)
            == labels.columns.iter().any(|name| name == "sample_id"),
        "Original sample identity differs from the descriptor",
    )?;
    let variables = descriptor["variables"]
        .as_array()
        .ok_or_else(|| refuse("Missing descriptor variables"))?;
    let mut targets = vec![0];
    for variable in variables {
        let name = variable["name"]
            .as_str()
            .ok_or_else(|| refuse("Missing descriptor variable name"))?;
        let column = labels
            .columns
            .iter()
            .position(|column| column == name)
            .ok_or_else(|| refuse(format!("Missing original variable {name:?}")))?;
        if variable["role"] == "target" {
            require(
                column != 0 && labels.columns[column] != "sample_id",
                "Identity cannot be a measured target",
            )?;
            targets.push(column);
        }
    }
    let metadata: Vec<_> = (0..labels.columns.len())
        .filter(|index| *index == 0 || !targets.contains(index))
        .collect();
    let mut x = writer();
    let mut m = writer();
    let mut y = writer();
    let axis_headers: Vec<_> = axis
        .iter()
        .map(|coordinate| format!("{coordinate:?}"))
        .collect();
    write(
        &mut x,
        std::iter::once("observation_id").chain(axis_headers.iter().map(String::as_str)),
    )?;
    write(&mut m, metadata.iter().map(|&index| &labels.columns[index]))?;
    if targets.len() > 1 {
        write(&mut y, targets.iter().map(|&index| &labels.columns[index]))?;
    }
    let mut observations = HashSet::with_capacity(labels.rows.len());
    let full_spectra = matches!(recipe, Recipe::Blueberry | Recipe::Metabeau);
    for (row, label) in rows.into_iter().zip(&labels.rows) {
        require(
            !label[0].trim().is_empty()
                && observations.insert(&label[0])
                && (descriptor["ids"]["sample_id_available"] != true
                    || !label[1].trim().is_empty()),
            "Missing or duplicate measured identity",
        )?;
        let mut cells = Vec::with_capacity(axis.len() + 1);
        cells.push(label[0].as_str());
        let mut finite = 0;
        for cell in &row[labels.spectral_start..] {
            let cell = cell.trim();
            if cell.is_empty()
                || cell.eq_ignore_ascii_case("nan")
                || (recipe == Recipe::Hsdos && default_missing(cell))
            {
                cells.push("");
            } else {
                number(cell)?;
                finite += 1;
                cells.push(cell);
            }
        }
        require(
            finite > 0 && (!full_spectra || finite == axis.len()),
            "Missing measured spectral values",
        )?;
        write(&mut x, cells)?;
        write(&mut m, metadata.iter().map(|&index| &label[index]))?;
        if targets.len() > 1 {
            write(&mut y, targets.iter().map(|&index| &label[index]))?;
        }
    }
    let mut files = vec![finish(x, "X.csv")?, finish(m, "M.csv")?];
    if targets.len() > 1 {
        files.push(finish(y, "Y.csv")?);
    }
    Ok(files)
}

pub(crate) fn project(id: &str, bytes: &[u8], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let recipe = Recipe::for_id(id)
        .ok_or_else(|| refuse(format!("No native measured CSV recipe for {id}")))?;
    let source = match descriptor["sources"].as_array().map(Vec::as_slice) {
        Some([source]) if source["source_id"] == "X" => source,
        _ => {
            return Err(refuse(
                "Measured CSV recipe requires the declared single X source",
            ))
        }
    };
    let text = std::str::from_utf8(bytes).map_err(|error| {
        refuse(format!(
            "Invalid UTF-8 in the measured origin of {id}: {error}"
        ))
    })?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (header, rows) = csv_records(recipe, text)?;
    let (axis, rows, labels) = if recipe == Recipe::Aerosol {
        transpose_aerosol(text, header, rows)?
    } else {
        let labels = row_labels(recipe, &header, &rows)?;
        let axis = header[labels.spectral_start..]
            .iter()
            .map(|name| recipe.axis(name))
            .collect::<Result<_>>()?;
        (axis, rows, labels)
    };
    project_tables(recipe, source, descriptor, axis, rows, labels)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn transpose_aerosol_and_join_thickness_by_original_header() {
        let descriptor = json!({
            "sources":[{"source_id":"X","n_variables":2,"n_observations":2,"axis_min":100,"axis_max":200}],
            "ids":{"sample_id_available":true},
            "variables":[{"name":"thickness_cm","role":"target"}]
        });
        let files = project(
            "aerosol_deposition",
            b"# B = 0.4\n# A = 0.3\nWavenumbers, A, B\n200,1,2\n100,3,4\n",
            &descriptor,
        )
        .unwrap();
        assert_eq!(
            files[0].bytes,
            b"observation_id;200.0;100.0\nA;1;3\nB;2;4\n"
        );
        assert_eq!(files[1].bytes, b"observation_id;sample_id\nA;A\nB;B\n");
        assert_eq!(
            files[2].bytes,
            b"observation_id;thickness_cm\nA;0.3\nB;0.4\n"
        );
    }

    #[test]
    fn paired_lichen_scans_keep_distinct_observations_and_shared_samples() {
        let descriptor = json!({
            "sources":[{"source_id":"X","n_variables":2,"n_observations":2,"axis_min":350,"axis_max":351}],
            "ids":{"sample_id_available":true},
            "variables":[{"name":"taxon","role":"target"},{"name":"condition","role":"target"},{"name":"number","role":"metadata"}]
        });
        let input = b"# Description\nLichen_sample,wl350,wl351\nA_b_dry_03,,2\nA_b_fresh_03,3,4\n";
        let files = project("boreal_lichens", input, &descriptor).unwrap();
        assert_eq!(
            files[1].bytes,
            b"observation_id;sample_id;number\nA_b_dry_03;A_b_03;03\nA_b_fresh_03;A_b_03;03\n"
        );
        assert_eq!(
            files[2].bytes,
            b"observation_id;taxon;condition\nA_b_dry_03;A_b;dry\nA_b_fresh_03;A_b;fresh\n"
        );
        assert!(project(
            "boreal_lichens",
            b"Lichen_sample,wl350,wl351\nA_dry_03,1,2\n",
            &descriptor
        )
        .is_err());
    }
}

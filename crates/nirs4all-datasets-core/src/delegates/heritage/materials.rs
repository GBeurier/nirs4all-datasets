// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use crate::delegates::unrar;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::{Field, Row};
use regex::Regex;

mod rampi_names;

pub(super) fn oxidation(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut grids = Grids::default();
    let mut duplicates = HashMap::new();
    let mut ids = HashSet::new();
    let flow_re = Regex::new(r"^CO2 signal with KBr (30|100) ml-min$").map_err(invalid)?;
    let temp_re = Regex::new(r"^(?:CO adsorption at )?(\d+)oC$").map_err(invalid)?;
    let period_re = Regex::new(r"^([0-9.]+)s$").map_err(invalid)?;
    for BrowserFile { name, bytes } in unrar(&files[0])? {
        if !name.ends_with(".txt") {
            check(bytes.is_empty(), "Unexpected gold-titania archive file")?;
            continue;
        }
        let components: Vec<_> = name.split('/').collect();
        let filename = stem(&name)?;
        let mut sample = name.as_str();
        let mut temp = String::new();
        let mut period = String::new();
        let mut flow = String::new();
        let mode = if components.get(1) == Some(&"CO2 signal") {
            let captures = flow_re
                .captures(filename)
                .ok_or_else(|| invalid("Unknown gold-titania flow label"))?;
            flow = number(&captures[1])?.to_string();
            "KBr"
        } else {
            let mode = components.get(2).copied().unwrap_or_default();
            check(
                matches!(mode, "CO adsorption" | "CO oxidation"),
                "Unknown gold-titania experiment",
            )?;
            match components.get(1).copied() {
                Some("different temperature") => {
                    let captures = temp_re
                        .captures(filename)
                        .ok_or_else(|| invalid("Unknown gold-titania temperature label"))?;
                    temp = number(&captures[1])?.to_string();
                }
                Some("different time 50oC") => {
                    let captures = period_re
                        .captures(filename)
                        .ok_or_else(|| invalid("Unknown gold-titania period label"))?;
                    temp = "50".into();
                    let duration = number(&captures[1])?;
                    if mode == "CO adsorption" && matches!(duration, 6.42 | 13.0) {
                        check(
                            duplicates
                                .insert(duration.to_bits(), digest(&bytes))
                                .is_none(),
                            "Repeated ambiguous modulation source",
                        )?;
                        sample = "adsorption_ambiguous_pair";
                    } else {
                        period = duration.to_string();
                    }
                }
                _ => return Err(invalid("Unknown gold-titania series")),
            }
            mode
        };
        let table = numeric_text(&bytes, None)?;
        check(
            matches!(table.len(), 1245 | 1323)
                && table[0].first() == Some(&3998.761971)
                && table.iter().all(|row| row.len() == table[0].len()),
            "Unexpected gold-titania matrix",
        )?;
        let axis = numeric_col(&table, 0)?;
        for col in 1..table[0].len() {
            let id = format!("{name}|c{}", col + 1);
            check(
                ids.insert(id.clone()),
                "Repeated gold-titania observation ID",
            )?;
            grids.push(
                &axis,
                numeric_col(&table, col)?,
                vec![
                    id,
                    sample.into(),
                    name.clone(),
                    (col + 1).to_string(),
                    mode.into(),
                    temp.clone(),
                    period.clone(),
                    flow.clone(),
                ],
            );
        }
    }
    check(
        ids.len() == 1597
            && duplicates.len() == 2
            && duplicates.get(&6.42_f64.to_bits()) == duplicates.get(&13.0_f64.to_bits()),
        "Changed gold-titania coverage or ambiguous pair",
    )?;
    grids.finish(
        "ir",
        false,
        &[
            "observation_id",
            "sample_id",
            "member",
            "source_column",
            "experiment",
            "temperature_c",
            "modulation_period_s",
            "flow_ml_min",
        ],
        Some("temperature_c"),
    )
}

pub(super) fn sorption(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 2)?;
    let mut spectra = Vec::new();
    for BrowserFile { name, bytes } in unrar(&files[0])? {
        match name.as_str() {
            "Alluvial soil_ATR FTIR.csv" => {
                let table = records(&bytes, b';')?;
                let (head, rows) = csv_head(&table)?;
                check(
                    head.iter().eq(["Wavenumber", "Intensity"]) && rows.len() == 1906,
                    "Changed soil ATR table",
                )?;
                let values = |col| {
                    rows.iter()
                        .map(|row| number(&csv_cell(row, col)?.replace(',', ".")))
                        .collect::<Result<Vec<_>>>()
                };
                spectra.push(("soil".to_owned(), values(0)?, values(1)?));
            }
            "Microplastics_PE, PS, PET_ATR FTIR.xlsx" => {
                let table = first_sheet(&mut workbook(&bytes)?)?;
                let (height, _) = dimensions(&table);
                check(height == 1910, "Changed microplastic ATR height")?;
                for col in [0, 3, 6] {
                    check(
                        label(&table, 3, col) == "Wavenumber"
                            && label(&table, 3, col + 1) == "Intensity",
                        "Changed microplastic ATR headers",
                    )?;
                    spectra.push((
                        label(&table, 2, col).to_owned(),
                        column(&table, 4..height, col)?,
                        column(&table, 4..height, col + 1)?,
                    ));
                }
            }
            _ => {}
        }
    }
    check(
        spectra.len() == 4
            && spectra
                .iter()
                .map(|(key, _, _)| key.as_str())
                .collect::<HashSet<_>>()
                == HashSet::from(["soil", "PE", "PS", "PET"]),
        "Changed sorption material set",
    )?;
    let table = sheet(&mut workbook(&files[1].bytes)?, "CA")?;
    let (_, width) = dimensions(&table);
    let mut grids = Grids::default();
    for (key, axis, signal) in spectra {
        let name = match key.as_str() {
            "soil" => "soil",
            "PE" => "PE MPs",
            "PS" => "PS MPs",
            "PET" => "PET MPs",
            _ => return Err(invalid("Unknown sorption material")),
        };
        let columns: Vec<_> = (0..width)
            .filter(|&col| label(&table, 2, col) == name)
            .collect();
        check(
            columns.len() == 1,
            "Missing or ambiguous contact angle column",
        )?;
        let col = columns[0];
        check(
            label(&table, 3, col + 1) == "CA mean [°]"
                && column(&table, 4..12, col)?
                    .iter()
                    .copied()
                    .eq((1..=8).map(f64::from)),
            "Changed contact angle references",
        )?;
        let angles = column(&table, 4..12, col + 1)?;
        check(finite(&angles), "Missing contact angle measurement")?;
        let mean = angles.iter().sum::<f64>() / 8.0;
        grids.push(
            &axis,
            signal,
            vec![key.clone(), key, "8".into(), mean.to_string()],
        );
    }
    grids.finish(
        "atr",
        false,
        &[
            "observation_id",
            "sample_id",
            "angle_replicates",
            "water_contact_angle_deg",
        ],
        Some("water_contact_angle_deg"),
    )
}

pub(super) fn calcium(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const ROOT: &str = "polymorph_pipeline/publication_data/";
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let annotated = names(&archive, |name| {
        name.starts_with(&format!("{ROOT}raman_metadata/")) && name.ends_with(".txt")
    });
    let annotated = annotated
        .iter()
        .map(|name| stem(name))
        .collect::<Result<HashSet<_>>>()?;
    let data = member(&mut archive, &format!("{ROOT}raman_data.parquet"))?;
    let reader = SerializedFileReader::new(bytes::Bytes::from(data)).map_err(invalid)?;
    let mut grids = Grids::default();
    let mut seen = HashSet::new();
    let mut available = HashSet::new();
    let mut classes = HashSet::new();
    let mut acquisitions = HashSet::new();
    for row in reader.get_row_iter(None).map_err(invalid)? {
        let row = row.map_err(invalid)?;
        let id = parquet_string(&row, "spectrum_id")?;
        check(seen.insert(id.to_owned()), "Duplicate calcium spectrum ID")?;
        let axis = parquet_field(&row, "wavenumber_cm")?;
        let signal = parquet_field(&row, "intensity_counts")?;
        check(
            matches!(axis, Field::Null) == matches!(signal, Field::Null),
            "Inconsistent calcium spectral missingness",
        )?;
        if matches!(axis, Field::Null) {
            continue;
        }
        available.insert(id.to_owned());
        let axis = parquet_vector(axis)?;
        let signal = parquet_vector(signal)?;
        check(axis.len() == 1024, "Changed calcium Raman axis length")?;
        let set = parquet_string(&row, "set")?;
        let channel = parquet_string(&row, "channel")?;
        let group = format!("{set}_{channel}");
        let class = parquet_string(&row, "polymorph")?;
        acquisitions.insert(group.clone());
        classes.insert(class.to_owned());
        grids.push(
            &axis,
            signal,
            vec![
                id.into(),
                group,
                set.into(),
                channel.into(),
                parquet_valuestring(parquet_field(&row, "x_px")?)?,
                parquet_valuestring(parquet_field(&row, "y_px")?)?,
                class.into(),
            ],
        );
    }
    check(
        seen.len() == 550
            && available.len() == 86
            && available.iter().map(String::as_str).collect::<HashSet<_>>() == annotated,
        "Changed calcium annotated coverage",
    )?;
    check(
        classes.iter().map(String::as_str).collect::<HashSet<_>>()
            == HashSet::from(["calcite", "early_vaterite", "late_vaterite"])
            && acquisitions
                .iter()
                .map(String::as_str)
                .collect::<HashSet<_>>()
                == HashSet::from(["set2_c3", "set2_c6", "set4_c8", "set5_c8"]),
        "Changed calcium polymorph classes or acquisitions",
    )?;
    grids.finish(
        "raman",
        false,
        &[
            "observation_id",
            "sample_id",
            "acquisition_set",
            "channel",
            "x_px",
            "y_px",
            "polymorph",
        ],
        Some("polymorph"),
    )
}

fn parquet_field<'a>(row: &'a Row, name: &str) -> Result<&'a Field> {
    row.get_column_iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, value)| value)
        .ok_or_else(|| invalid(format!("Missing Parquet column {name}")))
}

fn parquet_string<'a>(row: &'a Row, name: &str) -> Result<&'a str> {
    match parquet_field(row, name)? {
        Field::Str(value) => Ok(value),
        _ => Err(invalid(format!("Expected Parquet text column {name}"))),
    }
}

fn parquet_number(value: &Field) -> Result<f64> {
    match value {
        Field::Float(value) => Ok(f64::from(*value)),
        Field::Double(value) => Ok(*value),
        Field::Int(value) => Ok(f64::from(*value)),
        Field::Long(value) => Ok(*value as f64),
        Field::UInt(value) => Ok(f64::from(*value)),
        _ => Err(invalid("Expected numeric Parquet value")),
    }
}

fn parquet_valuestring(value: &Field) -> Result<String> {
    match value {
        Field::Null => Ok(String::new()),
        Field::Long(value) => Ok(value.to_string()),
        _ => Ok(parquet_number(value)?.to_string()),
    }
}

fn parquet_vector(value: &Field) -> Result<Vec<f64>> {
    match value {
        Field::ListInternal(list) => list.elements().iter().map(parquet_number).collect(),
        _ => Err(invalid("Expected a Parquet spectral list")),
    }
}

fn json_label(value: &serde_json::Value) -> Result<String> {
    match value {
        serde_json::Value::String(value) => Ok(value.clone()),
        serde_json::Value::Number(value) => Ok(value.to_string()),
        serde_json::Value::Null => Ok(String::new()),
        _ => Err(invalid("Unexpected Formats scalar metadata type")),
    }
}

pub(super) fn aramo(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut block = Spectra::new((350..=2500).map(f64::from).collect());
    let pattern = Regex::new(r"^(MIN|SUP)\d+$").map_err(invalid)?;
    for BrowserFile { name, bytes } in unrar(&files[0])? {
        if !name.ends_with(".asd") {
            check(bytes.is_empty(), "Unexpected Aramo archive member")?;
            continue;
        }
        let id = stem(&name)?;
        let capture = pattern
            .captures(id)
            .ok_or_else(|| invalid("Unexpected Aramo identifier"))?;
        let filename = name.rsplit('/').next().unwrap_or_default();
        let mut records = nirs4all_formats::open_bytes(filename, &bytes).map_err(invalid)?;
        check(records.len() == 1, "Expected one Aramo ASD spectrum")?;
        let record = &mut records[0];
        let signal = record
            .signals
            .remove("reflectance")
            .ok_or_else(|| invalid("Missing Aramo reflectance"))?;
        let meta = record
            .metadata
            .get("asd")
            .ok_or_else(|| invalid("Missing Aramo ASD metadata"))?;
        check(
            signal.axis.unit == "nm"
                && signal.axis.values == block.axis
                && meta["data_type"] == "reflectance"
                && meta["channels"] == 2151,
            "Unexpected Aramo reflectance axis or scale",
        )?;
        check(
            meta["secondary_blocks"].as_array().is_some_and(|blocks| {
                blocks
                    .iter()
                    .any(|block| block["kind"] == "reference_spectrum" && block["channels"] == 2151)
            }),
            "Missing Aramo reference spectrum",
        )?;
        let origin = if &capture[1] == "MIN" {
            "underground_mine"
        } else {
            "surface"
        };
        block.push(
            signal.values,
            vec![
                id.into(),
                id.into(),
                name,
                json_label(&meta["acquisition_time"]["local"])?,
                json_label(&meta["instrument_number"])?,
                json_label(&meta["sample_count"])?,
                json_label(&meta["comments"])?,
                origin.into(),
            ],
        );
    }
    check(block.x.len() == 904, "Changed Aramo observation count")?;
    Ok(vec![block.finish(
        "vnir_swir",
        &[
            "observation_id",
            "sample_id",
            "member",
            "acquisition_time",
            "instrument_number",
            "scans",
            "source_comment",
            "origin",
        ],
        Some("origin"),
    )?])
}

pub(super) fn nanohelix(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const PREFIX: &str = "532nm_Linear Pol Raman/";
    const SUFFIX: &str = "_Average_Acq1.txt";
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let members = names(&archive, |key| {
        key.starts_with(PREFIX) && key.ends_with(SUFFIX)
    });
    check(members.len() == 42, "Changed crystal violet dataset extent")?;
    let rows = records(
        &member(
            &mut archive,
            &format!("{PREFIX}Peak Heights Crystal Violet_532nm.csv"),
        )?,
        b',',
    )?;
    check(
        rows.len() >= 8 && rows[6].get(2) == Some("Power (mW)"),
        "Missing crystal violet laser power header",
    )?;
    let mut power = HashMap::new();
    for col in 2..9 {
        let level = number(csv_cell(&rows[5], col)?)?;
        let mw = number(csv_cell(&rows[7], col)?)?;
        check(
            power.insert(level.to_bits(), mw).is_none(),
            "Duplicate crystal violet filter setting",
        )?;
    }
    let mut grids = Grids::default();
    for member_name in members {
        let key = member_name.trim_end_matches(SUFFIX);
        let (folder, map_name) = key
            .rsplit_once('/')
            .ok_or_else(|| invalid("Missing crystal violet map name"))?;
        let info = latin1(&member(&mut archive, &format!("{folder}/Metadata.txt"))?);
        let pattern = Regex::new(&format!(
            r"(?im)^{}:.*?532 nm ([0-9.]+)% power",
            regex::escape(map_name)
        ))
        .map_err(invalid)?;
        let mut levels = pattern.captures_iter(&info);
        let level = number(
            &levels
                .next()
                .ok_or_else(|| invalid("Missing crystal violet filter setting"))?[1],
        )?;
        check(
            levels.next().is_none(),
            "Ambiguous crystal violet filter setting",
        )?;
        let mw = power
            .get(&level.to_bits())
            .ok_or_else(|| invalid("Unknown crystal violet laser power"))?;
        let raw = member(&mut archive, &format!("{key}.wdf"))?;
        let records =
            nirs4all_formats::open_bytes(format!("{map_name}.wdf"), &raw).map_err(invalid)?;
        check(records.len() == 25, "Missing WDF map pixels")?;
        let reference = numeric_text(&member(&mut archive, &member_name)?, None)?;
        check(
            reference.len() == 1001 && reference.iter().all(|row| row.len() == 2),
            "Invalid crystal violet mean export",
        )?;
        let coords = numeric_col(&reference, 0)?;
        let mut mean = vec![0.0; 1001];
        let mut pixels = HashSet::new();
        for mut record in records {
            let signal = record
                .signals
                .remove("raw_counts")
                .ok_or_else(|| invalid("Missing WDF counts"))?;
            check(
                signal.axis.unit == "cm-1"
                    && signal.shape == [1001]
                    && signal
                        .axis
                        .values
                        .iter()
                        .zip(&coords)
                        .all(|(a, b)| (a - b).abs() <= 5.1e-7),
                "WDF and crystal violet text grids differ",
            )?;
            let index = |name| {
                record
                    .metadata
                    .get(name)
                    .and_then(serde_json::Value::as_u64)
                    .filter(|&v| v < 5)
                    .ok_or_else(|| invalid("Invalid WDF map index"))
            };
            let x = index("map_x_index")?;
            let y = index("map_y_index")?;
            check(pixels.insert((x, y)), "Duplicate WDF map pixel")?;
            for (sum, value) in mean.iter_mut().zip(&signal.values) {
                *sum += value;
            }
            grids.push(
                &signal.axis.values,
                signal.values,
                vec![
                    format!("{key}|x{x}y{y}"),
                    folder.rsplit('/').next().unwrap_or_default().into(),
                    map_name.into(),
                    x.to_string(),
                    y.to_string(),
                    level.to_string(),
                    mw.to_string(),
                ],
            );
        }
        check(
            mean.iter()
                .zip(&reference)
                .all(|(sum, row)| (sum / 25.0 - row[1]).abs() <= 1e-6 + 1e-7 * row[1].abs()),
            "WDF pixel mean differs from crystal violet export",
        )?;
    }
    grids.finish(
        "sers",
        false,
        &[
            "observation_id",
            "sample_id",
            "native_map",
            "map_x_index",
            "map_y_index",
            "nd_filter_pct",
            "power_mw",
        ],
        Some("power_mw"),
    )
}

pub(super) fn rampi(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 36)?;
    let first = records(&files[0].bytes, b',')?;
    let second = records(&files[1].bytes, b',')?;
    check(
        first.len() == 35
            && first.len() == second.len()
            && first
                .iter()
                .zip(&second)
                .all(|(a, b)| a.len() >= 7 && b.len() == 7 && a.iter().take(7).eq(b.iter())),
        "Rampi map reference tables differ",
    )?;
    let mut metadata = HashMap::new();
    for row in &first[1..] {
        let key = csv_cell(row, 0)?.trim();
        let key = key.strip_prefix("Map_").unwrap_or(key);
        let pixels: usize = csv_cell(row, 4)?.parse().map_err(invalid)?;
        check(
            metadata.insert(key, pixels).is_none(),
            "Duplicate Rampi map reference",
        )?;
    }
    let mut grids = Grids::default();
    for file in &files[2..] {
        let sha = digest(&file.bytes);
        let key = rampi_names::MAP_NAMES
            .iter()
            .find(|(expected, _)| *expected == sha)
            .ok_or_else(|| invalid("Unknown Rampi assignment resource"))?
            .1;
        let count = metadata
            .remove(key)
            .ok_or_else(|| invalid("Missing or duplicate Rampi map assignment"))?;
        let table = records(&file.bytes, b',')?;
        let (head, rows) = csv_head(&table)?;
        check(
            head.len() == 1018 && head.get(0) == Some("assignment") && rows.len() == count,
            "Changed Rampi assignment extent",
        )?;
        let axis = head
            .iter()
            .skip(1)
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        check(
            axis.windows(2).all(|pair| pair[0] > pair[1]),
            "Unexpected Rampi Raman axis order",
        )?;
        for (i, row) in rows.iter().enumerate() {
            let label = csv_cell(row, 0)?;
            check(
                !missing(label) && row.len() == head.len(),
                "Missing Rampi annotation or signal",
            )?;
            let source_row = i + 2;
            grids.push(
                &axis,
                row.iter().skip(1).map(number).collect::<Result<_>>()?,
                vec![
                    format!("{key}|r{source_row}"),
                    format!("Map_{key}"),
                    source_row.to_string(),
                    label.into(),
                ],
            );
        }
    }
    check(metadata.is_empty(), "Incomplete Rampi map assignments")?;
    grids.finish(
        "raman",
        true,
        &["observation_id", "sample_id", "source_row", "assignment"],
        Some("assignment"),
    )
}

struct FitSpectrum {
    title: String,
    axis: Vec<f64>,
    signal: Vec<f64>,
}

fn parse_fit(text: &str) -> Result<FitSpectrum> {
    let count = Regex::new(r"(?m)^M=(\d+)\s*$").map_err(invalid)?;
    let title = Regex::new(r"(?m)^title = '([^']+)'\s*$").map_err(invalid)?;
    let entry = Regex::new(r"(?m)^X\[(\d+)\]=([^,\r\n]+), Y\[(\d+)\]=([^,\r\n]+), S\[(\d+)\]=[^,\r\n]+, A\[(\d+)\]=[01]\s*$").map_err(invalid)?;
    let counts = count.captures_iter(text).collect::<Vec<_>>();
    let titles = title.captures_iter(text).collect::<Vec<_>>();
    check(
        counts.len() == 1 && titles.len() == 1,
        "Missing or ambiguous Fityk count or title",
    )?;
    let count: usize = counts[0][1].parse().map_err(invalid)?;
    check(
        matches!(count, 715 | 716),
        "Unexpected Fityk spectral extent",
    )?;
    let mut axis = Vec::with_capacity(count);
    let mut signal = Vec::with_capacity(count);
    for matching in entry.captures_iter(text) {
        let index = &matching[1];
        if [&matching[3], &matching[5], &matching[6]]
            .iter()
            .any(|&value| value != index)
        {
            continue;
        }
        check(
            index.parse::<usize>().map_err(invalid)? == axis.len(),
            "Unexpected Fityk array index",
        )?;
        axis.push(number(&matching[2])?);
        signal.push(number(&matching[4])?);
    }
    check(axis.len() == count, "Incomplete Fityk spectral array")?;
    Ok(FitSpectrum {
        title: titles[0][1].to_owned(),
        axis,
        signal,
    })
}

pub(super) fn fityk(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let peak_names = names(&archive, |name| name.ends_with(".peaks"));
    let peaks = peak_names
        .iter()
        .map(|name| stem(name).map(|value| value.strip_suffix("-fingerprint").unwrap_or(value)))
        .collect::<Result<HashSet<_>>>()?;
    let members = names(&archive, |name| name.ends_with(".fit"));
    let mut seen = HashSet::new();
    let mut spectra = Vec::new();
    for path in &members {
        let key = stem(path)?;
        check(seen.insert(key), "Repeated Fityk spectrum name")?;
        spectra.push((key, parse_fit(&latin1(&member(&mut archive, path)?))?));
    }
    let mut expected = peaks.clone();
    expected.insert("spermicide");
    check(
        peaks.len() == 63 && seen == expected,
        "Changed Fityk native spectrum coverage",
    )?;
    let get = |key| {
        spectra
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, fit)| fit)
            .ok_or_else(|| invalid("Missing Fityk duplicate"))
    };
    let duplicate = get("spermicide")?;
    let retained = get("spermidine")?;
    check(
        duplicate.title == retained.title
            && duplicate.axis == retained.axis
            && duplicate.signal == retained.signal,
        "Changed Fityk duplicate",
    )?;
    let mut grids = Grids::default();
    for (key, fit) in spectra.into_iter().filter(|(key, _)| *key != "spermicide") {
        grids.push(
            &fit.axis,
            fit.signal,
            vec![key.into(), key.into(), fit.title],
        );
    }
    grids.finish(
        "sers",
        false,
        &["observation_id", "sample_id", "native_title"],
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fityk_reads_signed_values_and_checks_matching_array_indices() {
        let mut text = String::from("M=715\ntitle = 'Sample'\n");
        for index in 0..715 {
            text.push_str(&format!(
                "X[{index}]={}, Y[{index}]=-0.125, S[{index}]=0, A[{index}]=1\n",
                715 - index
            ));
        }
        let fit = parse_fit(&text).unwrap();
        assert_eq!(fit.title, "Sample");
        assert_eq!(fit.axis[714], 1.0);
        assert_eq!(fit.signal[0], -0.125);
        assert!(parse_fit(&text.replacen("S[0]", "S[1]", 1)).is_err());
    }
}

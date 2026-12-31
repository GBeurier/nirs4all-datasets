// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::*;
use csv::{ByteRecord, ReaderBuilder};
use regex::Regex;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

fn csv_missing(text: &str) -> bool {
    matches!(
        text,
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

pub(in crate::delegates) fn csv_number(bytes: &[u8]) -> Result<f64> {
    let text = std::str::from_utf8(bytes).map_err(invalid)?;
    if csv_missing(text) {
        Ok(f64::NAN)
    } else {
        number(text)
    }
}

fn csv_field(bytes: &[u8]) -> String {
    let field = latin1(bytes);
    if csv_missing(&field) {
        String::new()
    } else {
        field
    }
}

fn csv_column(headers: &ByteRecord, name: &str) -> Result<usize> {
    headers
        .iter()
        .position(|v| v == name.as_bytes())
        .ok_or_else(|| invalid(format!("Missing original column {name}")))
}

pub(in crate::delegates) fn load_numeric(
    input: impl Read,
    skip: usize,
    delimiter: Option<char>,
    pair_columns: Option<[usize; 2]>,
) -> Result<Vec<Vec<f64>>> {
    let mut columns: Vec<Vec<f64>> = Vec::new();
    let mut input = BufReader::new(input);
    let mut buffer = Vec::new();
    let mut position = 0;
    while input.read_until(b'\n', &mut buffer).map_err(invalid)? != 0 {
        if position >= skip {
            let line = buffer
                .split(|&byte| byte == b'#')
                .next()
                .unwrap_or_default();
            let line = std::str::from_utf8(line)
                .map_err(invalid)?
                .trim_start_matches('\u{feff}')
                .trim();
            if !line.is_empty() {
                let mut values: Vec<&str> = match delimiter {
                    Some(delimiter) => line.split(delimiter).collect(),
                    None => line.split_whitespace().collect(),
                };
                if let Some([a, b]) = pair_columns {
                    let x = *values
                        .get(a)
                        .ok_or_else(|| invalid("Missing original axis column"))?;
                    let y = *values
                        .get(b)
                        .ok_or_else(|| invalid("Missing original signal column"))?;
                    values = vec![x, y];
                }
                if columns.is_empty() {
                    columns.resize_with(values.len(), Vec::new);
                }
                if values.len() != columns.len() {
                    return Err(invalid("Inconsistent original numeric table width"));
                }
                for (column, value) in columns.iter_mut().zip(values) {
                    column.push(number(value)?);
                }
            }
        }
        buffer.clear();
        position += 1;
    }
    Ok(columns)
}

pub(in crate::delegates) fn read_pair(
    input: impl Read,
    skip: usize,
    delimiter: Option<char>,
) -> Result<(Vec<f64>, Vec<f64>)> {
    pair(load_numeric(input, skip, delimiter, None)?)
}

fn pair(columns: Vec<Vec<f64>>) -> Result<(Vec<f64>, Vec<f64>)> {
    let [axis, spectrum] = <[Vec<f64>; 2]>::try_from(columns)
        .map_err(|_| invalid("Expected two original spectral columns"))?;
    Ok((axis, spectrum))
}

pub(super) fn two_series(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut grids = Grids::new(&["series", "folder"], &[]);
    for series in 1..=2 {
        let mut zip = archive(file(files, series - 1)?)?;
        let mut folders = HashMap::new();
        for index in 0..zip.len() {
            let name = entry_name(&zip, index)?;
            if name.ends_with(".csv") {
                let folder = name
                    .rsplit_once('/')
                    .map_or("", |(folder, _)| folder)
                    .to_string();
                let next = folders.len() + 1;
                let folder = *folders.entry(folder).or_insert(next);
                let (axis, y) = read_pair(zip.by_index(index).map_err(invalid)?, 2, Some(';'))?;
                grids.add(
                    axis,
                    y,
                    [series.to_string(), folder.to_string()],
                    Some(format!("set{series}_{folder}")),
                );
            }
        }
        if folders.is_empty() {
            return Err(invalid(
                "Missing original CSV spectra in infrared series archive",
            ));
        }
    }
    grids.finish()
}

pub(super) fn column_series(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut reader = ReaderBuilder::new().from_reader(file.bytes.as_slice());
    let headers = reader.headers().map_err(invalid)?;
    let labels: Vec<_> = headers
        .iter()
        .skip(1)
        .map(|column| column.split('_').next().unwrap_or_default().to_string())
        .collect();
    let mut x = vec![Vec::new(); labels.len()];
    let mut axis = Vec::new();
    for row in reader.byte_records() {
        let row = row.map_err(invalid)?;
        axis.push(csv_number(&row[0])?);
        for (signal, value) in x.iter_mut().zip(row.iter().skip(1)) {
            signal.push(csv_number(value)?);
        }
    }
    Ok(vec![make_block(
        axis,
        x,
        vec![("series".into(), labels)],
        None,
        None,
        &["series"],
    )?])
}

pub(super) fn leaf_fractions(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let mut grids = Grids::new(&["species", "fraction"], &["species"]);
    for index in 0..zip.len() {
        let path = entry_name(&zip, index)?;
        if path.ends_with(".csv") {
            let path = Path::new(path.as_ref());
            let stem = path
                .file_stem()
                .and_then(|v| v.to_str())
                .ok_or_else(|| invalid("Missing species filename"))?;
            let species = stem
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            let fraction = path
                .parent()
                .and_then(Path::file_name)
                .and_then(|v| v.to_str())
                .unwrap_or_default()
                .to_string();
            let (axis, y) = read_pair(zip.by_index(index).map_err(invalid)?, 5, Some(','))?;
            grids.add(axis, y, [species, fraction], None);
        }
    }
    grids.finish()
}

pub(super) fn film_profiles(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let mut grids = Grids::new(&[], &[]);
    for index in 0..zip.len() {
        if entry_name(&zip, index)?
            .to_ascii_lowercase()
            .ends_with(".dpt")
        {
            let (axis, y) = read_pair(zip.by_index(index).map_err(invalid)?, 0, Some(','))?;
            grids.add(axis, y, [], None);
        }
    }
    grids.finish()
}

pub(super) fn time_series(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let pattern = Regex::new(r"^([+-]?[\d.]+)min_([\d.]+)K$").map_err(invalid)?;
    files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let mut columns = load_numeric(file.bytes.as_slice(), 0, None, None)?.into_iter();
            let axis = columns
                .next()
                .ok_or_else(|| invalid("Missing experiment axis"))?;
            let x: Vec<_> = columns.collect();
            let bytes = file
                .bytes
                .split(|&byte| byte == b'\n')
                .next()
                .unwrap_or_default();
            let header = std::str::from_utf8(bytes).map_err(invalid)?;
            let mut codes: Vec<_> = header
                .trim()
                .split('\t')
                .skip(1)
                .map(str::to_string)
                .collect();
            if codes.len() != x.len() {
                codes = vec![String::new(); x.len()];
            }
            let mut minutes = Vec::with_capacity(codes.len());
            let mut kelvin = Vec::with_capacity(codes.len());
            for code in &codes {
                let labels = pattern.captures(code.trim());
                match labels {
                    Some(labels) => {
                        minutes.push(number(&labels[1])?.to_string());
                        kelvin.push(number(&labels[2])?.to_string());
                    }
                    None => {
                        minutes.push(String::new());
                        kelvin.push(String::new());
                    }
                }
            }
            let samples = vec![format!("exp{index}"); x.len()];
            make_block(
                axis,
                x,
                vec![
                    ("minutes".into(), minutes),
                    ("kelvin".into(), kelvin),
                    ("code".into(), codes),
                ],
                Some(samples),
                None,
                &["minutes", "kelvin"],
            )
        })
        .collect()
}

pub(super) fn plant_series(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut grids = Grids::new(&["plant"], &["plant"]);
    for file in files {
        let plant = file
            .name
            .split_once("_OL_")
            .and_then(|(_, value)| value.split('_').next())
            .ok_or_else(|| invalid("Missing botanical series name"))?;
        let (axis, y) = pair(load_numeric(
            file.bytes.as_slice(),
            7,
            Some(','),
            Some([2, 3]),
        )?)?;
        grids.add(axis, y, [plant.into()], None);
    }
    grids.finish()
}

struct MicroplasticInfo {
    identity: String,
    mode: String,
    well: String,
}

pub(super) fn microplastic_database(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let metadata = one_member(&zip, "/Metadata_raw.csv")?;
    let spectra = one_member(&zip, "/CleanedSpectra_raw.csv")?;
    let mut labels = HashMap::new();
    {
        let mut reader = ReaderBuilder::new().from_reader(zip.by_index(metadata).map_err(invalid)?);
        let header = reader.byte_headers().map_err(invalid)?;
        let key = csv_column(header, "SpectrumID")?;
        let identity = csv_column(header, "SpectrumIdentity")?;
        let mode = csv_column(header, "SpectralCollectionMode")?;
        let well = csv_column(header, "cell_plate_id")?;
        let mut row = ByteRecord::new();
        while reader.read_byte_record(&mut row).map_err(invalid)? {
            let label = MicroplasticInfo {
                identity: csv_field(&row[identity]),
                mode: csv_field(&row[mode]),
                well: csv_field(&row[well]),
            };
            let key = row[key].to_vec();
            if key.is_empty() || labels.insert(key, label).is_some() {
                return Err(invalid(
                    "Missing or repeated original spectrum metadata key",
                ));
            }
        }
    }
    let mut reader = ReaderBuilder::new().from_reader(zip.by_index(spectra).map_err(invalid)?);
    let header = reader.byte_headers().map_err(invalid)?;
    let key = csv_column(header, "SpectrumID")?;
    let coordinate = csv_column(header, "Wavelength")?;
    let absorbance = csv_column(header, "Absorbance")?;
    let mut grids = Grids::new(&["identity", "mode"], &[]);
    let mut current = Vec::new();
    let mut axis = Vec::new();
    let mut y = Vec::new();
    let mut row = ByteRecord::new();
    while reader.read_byte_record(&mut row).map_err(invalid)? {
        if row[key].is_empty() {
            return Err(invalid("Missing original spectrum identifier"));
        }
        if row[key] != current[..] {
            if !current.is_empty() {
                bind_microplastic(
                    &mut grids,
                    &mut labels,
                    &current,
                    std::mem::take(&mut axis),
                    std::mem::take(&mut y),
                )?;
            }
            current = row[key].to_vec();
        }
        axis.push(csv_number(&row[coordinate])?);
        y.push(csv_number(&row[absorbance])?);
    }
    if !current.is_empty() {
        bind_microplastic(&mut grids, &mut labels, &current, axis, y)?;
    }
    grids.finish()
}

fn bind_microplastic(
    grids: &mut Grids<'_>,
    labels: &mut HashMap<Vec<u8>, MicroplasticInfo>,
    key: &[u8],
    axis: Vec<f64>,
    y: Vec<f64>,
) -> Result<()> {
    let info = labels
        .remove(key)
        .ok_or_else(|| invalid("Spectrum identifier lacks unique aligned metadata"))?;
    grids.add(axis, y, [info.identity, info.mode], Some(info.well));
    Ok(())
}

pub(super) fn cross_sections(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let mut grids = Grids::new(
        &["gas", "temperature", "pressure"],
        &["gas", "temperature", "pressure"],
    );
    for index in 0..zip.len() {
        if !entry_name(&zip, index)?.ends_with(".txt") {
            continue;
        }
        let payload = member(&mut zip, index)?;
        let header = latin1(&payload[..payload.len().min(1200)]);
        let position = header
            .lines()
            .position(|line| line.contains("Cross Section [m2/mol]"))
            .ok_or_else(|| invalid("Missing cross-section column header"))?;
        let field = |key| {
            header
                .lines()
                .find(|line| line.contains(key))
                .and_then(|line| line.split_whitespace().last())
                .ok_or_else(|| {
                    invalid(format!("Missing original cross-section header field {key}"))
                })
        };
        let gas = field("Species Name")?.to_string();
        let temperature = number(field("Temperature [K]")?)?.to_string();
        let pressure = number(field("Pressure [atm]")?)?.to_string();
        let (axis, y) = read_pair(payload.as_slice(), position + 1, None)?;
        grids.add(axis, y, [gas, temperature, pressure], None);
    }
    grids.finish()
}

pub(super) fn microscan(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let index = one_member(&zip, "MICROSCAN_database.csv")?;
    let mut reader = ReaderBuilder::new().from_reader(zip.by_index(index).map_err(invalid)?);
    let header = reader.byte_headers().map_err(invalid)?;
    let axis = header
        .iter()
        .skip(4)
        .map(csv_number)
        .collect::<Result<Vec<_>>>()?;
    let mut metadata: Columns = header
        .iter()
        .skip(1)
        .take(3)
        .map(|field| (latin1(field), Vec::new()))
        .collect();
    let mut x = Vec::new();
    let mut row = ByteRecord::new();
    while reader.read_byte_record(&mut row).map_err(invalid)? {
        for ((_, column), field) in metadata.iter_mut().zip(row.iter().skip(1)) {
            column.push(csv_field(field));
        }
        x.push(
            row.iter()
                .skip(4)
                .map(csv_number)
                .collect::<Result<Vec<_>>>()?,
        );
    }
    Ok(vec![make_block(axis, x, metadata, None, None, &[])?])
}

pub(super) fn specimens(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let mut grids = Grids::new(&["category"], &["category"]);
    for index in 0..zip.len() {
        let name = entry_name(&zip, index)?;
        let lower = name.to_ascii_lowercase();
        let ext = if lower.ends_with(".jdx") {
            "jdx"
        } else if lower.ends_with(".dx") {
            "dx"
        } else {
            continue;
        };
        if name.contains("__MACOSX") {
            continue;
        }
        let mut payload = member(&mut zip, index)?;
        let header = latin1(&payload[..payload.len().min(3000)]);
        let get = |wanted| {
            header
                .lines()
                .filter_map(|line| {
                    let (key, value) = line.strip_prefix("##")?.split_once('=')?;
                    (key.trim() == wanted).then_some(value.trim())
                })
                .next_back()
        };
        let sample = get("SAMPLE IDENTIFIER")
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("record_{index}"));
        let category = get("SPECTRAL DATABASE CATEGORY")
            .unwrap_or_default()
            .to_string();
        let tag = b"##JCAMP_DX=";
        if let Some(position) = payload.windows(tag.len()).position(|field| field == tag) {
            payload[position + "##JCAMP".len()] = b'-';
        }
        let records =
            nirs4all_formats::open_bytes(format!("spectrum.{ext}"), &payload).map_err(invalid)?;
        let [record] = <[_; 1]>::try_from(records)
            .map_err(|_| invalid("Expected one native JCAMP spectrum"))?;
        let signal = record
            .signals
            .into_values()
            .next()
            .ok_or_else(|| invalid("Missing native JCAMP signal"))?;
        grids.add(signal.axis.values, signal.values, [category], Some(sample));
    }
    grids.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_fixture(entries: &[(&str, &[u8])]) -> BrowserFile {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(data).unwrap();
        }
        BrowserFile {
            name: "test.zip".into(),
            bytes: zip.finish().unwrap().into_inner(),
        }
    }

    #[test]
    fn two_series_preserves_grid_order_and_local_folders() {
        let first = zip_fixture(&[
            ("b/first.csv", b"description\naxis;abs\n5;0.2\n4;0.3\n"),
            ("a/second.csv", b"description\naxis;abs\n2;0.2\n1;0.3\n"),
            ("b/third.csv", b"description\naxis;abs\n5;0.6\n4;0.7\n"),
        ]);
        let second = zip_fixture(&[("a/fourth.csv", b"description\naxis;abs\n5;0.8\n4;0.9\n")]);
        let result = project("s0412", &[first, second]).unwrap();
        assert_eq!(result[0].axis, [5.0, 4.0]);
        assert_eq!(result[0].x[1], [0.6, 0.7]);
        assert_eq!(result[0].metadata[0].1, ["X1:r1", "X1:r2", "X1:r3"]);
        assert_eq!(result[0].metadata[1].1, ["set1_1", "set1_1", "set2_1"]);
        assert_eq!(result[1].metadata[1].1, ["set1_2"]);
    }

    #[test]
    fn incomplete_experiment_header_masks_every_condition() {
        let f = BrowserFile {
            name: "example.txt".into(),
            bytes: b"# axis\t-10min_300K\n1 8 9\n2 5 6\n".to_vec(),
        };
        let result = project("s0448", &[f]).unwrap();
        assert_eq!(result[0].x, [vec![8.0, 5.0], vec![9.0, 6.0]]);
        assert_eq!(result[0].targets[0].1, ["", ""]);
        assert_eq!(result[0].targets[1].1, ["", ""]);
        assert_eq!(result[0].metadata[1].1, ["exp0", "exp0"]);
    }

    #[test]
    fn spectrum_metadata_is_bound_by_key_and_reopened_runs_are_refused() {
        let meta = concat!(
            "SpectrumID,SpectrumIdentity,SpectralCollectionMode,cell_plate_id\n",
            "B,two,ATR,p1\n",
            "A,one,transmission,p2\n",
        )
        .as_bytes();
        let names = ["dataset/Metadata_raw.csv", "dataset/CleanedSpectra_raw.csv"];
        let valid = zip_fixture(&[
            (names[0], meta),
            (
                names[1],
                b"SpectrumID,Wavelength,Absorbance\nA,5,0.5\nA,4,0.7\nB,5,0.6\nB,4,0.8",
            ),
        ]);
        let result = microplastic_database(&valid).unwrap();
        assert_eq!(result[0].metadata[1].1, ["p2", "p1"]);
        assert_eq!(result[0].metadata[2].1, ["one", "two"]);
        let inconsistent = zip_fixture(&[
            (names[0], meta),
            (
                names[1],
                b"SpectrumID,Wavelength,Absorbance\nA,4,0.5\nB,4,0.6\nA,5,0.7",
            ),
        ]);
        assert!(microplastic_database(&inconsistent).is_err());
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native food and aqueous measurements, retaining source acquisition grain.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;

use nirs4all_formats::{open_bytes, read_arrays, ArrayValues};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use nirs4all_io_core::spec::enums::Cardinality;
use regex::Regex;
use serde_json::Value;

use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::measured_series::{archive, member, members, stem};
use crate::measured_simple::{
    fields, file, invalid, join_reference, number, require, sheet, strings, table, Projection,
};
use crate::Result;

type Row = Vec<String>;
type SpectralRow = (String, Row, Row);
type Index = BTreeMap<String, usize>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "apple_ssc_mpa"
            | "shrimp_freshness_hsi"
            | "skim_milk_temperature_atr"
            | "guo_food_oils_raman"
            | "water_ions_nominal_raman"
            | "chicken_myopathy_hsi"
    )
}

pub(crate) fn project(
    id: &str,
    files: &[BrowserFile],
    descriptor: &Value,
) -> Result<Vec<BrowserFile>> {
    match id {
        "shrimp_freshness_hsi" => shrimp(files, descriptor),
        "guo_food_oils_raman" => oil(files, descriptor),
        "water_ions_nominal_raman" => aqueous(files, descriptor),
        "chicken_myopathy_hsi" => chicken(files, descriptor),
        "apple_ssc_mpa" => apple(files, descriptor),
        "skim_milk_temperature_atr" => milk(files, descriptor),
        _ => Err(invalid("Unknown native product recipe")),
    }
}

fn csv(bytes: &[u8], delimiter: char, header: bool) -> Result<Vec<Row>> {
    read_delimited_records(bytes, delimiter, header, None).map_err(invalid)
}
fn get(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, index: &Index, name: &str) -> Result<Vec<u8>> {
    member(
        zip,
        *index
            .get(name)
            .ok_or_else(|| invalid(format!("Missing original member {name}")))?,
    )
}
fn add(
    project: &mut Projection,
    descriptor: &Value,
    source: &str,
    axis: &[String],
    rows: Vec<SpectralRow>,
) -> Result<()> {
    project.add(descriptor, source, axis, "", rows, Ok)
}
fn values(row: &[String]) -> Result<Vec<f64>> {
    row.iter().map(|value| number(value)).collect()
}
fn column(rows: &[Row], index: usize) -> Row {
    rows.iter().map(|row| row[index].clone()).collect()
}
fn missing(value: &str) -> bool {
    matches!(value.trim(), "" | "NA" | "N/A" | "NaN" | "nan")
}

fn shrimp(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "codes_data.zip")?.bytes)?;
    let names = members(&mut zip, |name| name == "codes_data/data/Meanspectra.csv")?;
    let grid = csv(
        &get(&mut zip, &names, "codes_data/data/Meanspectra.csv")?,
        ',',
        true,
    )?;
    let (head, data) = table(&grid)?;
    require(
        head.len() == 448
            && data.len() == 256
            && head[..5].iter().map(String::as_str).eq([
                "sample no.",
                "dataset type",
                "Storage day",
                "TVB-N",
                "Freshness label",
            ]),
        "Unexpected shrimp schema",
    )?;
    require(
        values(&head[5..])?
            .iter()
            .enumerate()
            .all(|(index, &value)| value == (index + 1) as f64),
        "Shrimp band indexes differ",
    )?;
    let mut rows = Vec::new();
    let mut days = HashMap::new();
    let mut assignments = HashMap::new();
    for (index, row) in data.iter().enumerate() {
        let expected = if index == 185 { 184 } else { index + 1 };
        require(
            number(&row[0])? == expected as f64,
            "Unexpected shrimp sample number",
        )?;
        let day = number(&row[2])?;
        require(
            (0.0..8.0).contains(&day) && day.fract() == 0.0,
            "Unexpected shrimp storage day",
        )?;
        *days.entry(day as u8).or_insert(0) += 1;
        *assignments
            .entry((row[1].as_str(), row[4].as_str()))
            .or_insert(0) += 1;
        let line = index + 2;
        let id = format!("mean:{line}");
        rows.push((
            id.clone(),
            row[5..].to_vec(),
            vec![
                expected.to_string(),
                row[1].clone(),
                day.to_string(),
                number(&row[3])?.to_string(),
                line.to_string(),
                id,
                row[4].clone(),
            ],
        ));
    }
    require(
        days.len() == 8
            && days.values().all(|&count| count == 32)
            && assignments
                == HashMap::from([
                    (("0", "0"), 70),
                    (("0", "1"), 58),
                    (("1", "0"), 69),
                    (("1", "1"), 59),
                ]),
        "Shrimp assignment populations differ",
    )?;
    let mut project = Projection::new(
        descriptor,
        strings(&[
            "sample_number",
            "partition_code",
            "storage_day",
            "tvb_n",
            "csv_row",
            "reading",
        ]),
    )?;
    add(
        &mut project,
        descriptor,
        "Shrimp mean spectra",
        &head[5..],
        rows,
    )?;
    project.finish()
}

fn oil(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut zip = archive(&file(files, "Oil_data.zip")?.bytes)?;
    let names = members(&mut zip, |name| {
        matches!(name, "Oil_data/spec.csv" | "Oil_data/metadata.csv")
    })?;
    let spec = csv(&get(&mut zip, &names, "Oil_data/spec.csv")?, ',', true)?;
    let metadata = csv(&get(&mut zip, &names, "Oil_data/metadata.csv")?, ',', true)?;
    let (axis, spec) = table(&spec)?;
    let (head, metadata) = table(&metadata)?;
    require(
        head.iter()
            .map(String::as_str)
            .eq(["batches", "labels", "category"])
            && spec.len() == 560
            && metadata.len() == 560
            && axis.len() == 916
            && values(axis)?
                .iter()
                .enumerate()
                .all(|(index, &value)| value == (353 + 3 * index) as f64),
        "Unexpected oil Raman inventory",
    )?;
    // The deposited Oil_Batch_CV notebook uses the same row permutation for both files.
    let mut classes = HashSet::new();
    let mut groups = HashMap::new();
    let mut categories = HashMap::new();
    let mut batches = HashMap::new();
    let mut rows = Vec::new();
    for (index, (scan, meta)) in spec.iter().zip(metadata).enumerate() {
        require(
            meta.iter().all(|value| !missing(value)),
            "Missing oil annotation",
        )?;
        require(
            batches
                .insert(&meta[0], &meta[2])
                .is_none_or(|old| old == &meta[2]),
            "Oil batch crosses the original partition",
        )?;
        classes.insert(&meta[1]);
        *groups.entry((&meta[0], &meta[1])).or_insert(0) += 1;
        *categories.entry(meta[2].as_str()).or_insert(0) += 1;
        let line = (index + 2).to_string();
        rows.push((
            line.clone(),
            scan.clone(),
            vec![line, meta[0].clone(), meta[2].clone(), meta[1].clone()],
        ));
    }
    require(
        classes.len() == 8
            && groups.len() == 56
            && groups.values().all(|&n| n == 10)
            && categories == HashMap::from([("train", 320), ("test", 240)]),
        "Unexpected oil label populations",
    )?;
    let mut project = Projection::new(
        descriptor,
        strings(&["source_row", "oil_batch", "oil_partition"]),
    )?;
    add(&mut project, descriptor, "Oil Raman spectra", axis, rows)?;
    project.finish()
}

fn aqueous(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let targets = ["nitrate", "nitrite", "sulphate"];
    let mut project = Projection::positional(
        descriptor,
        strings(&[
            "sample_id",
            "Spectra ID",
            "Counterions",
            "Mixture type",
            "Concentration ratio",
            "Replicate number",
        ]),
        &targets,
    )?;
    let spectra = csv(
        &file(files, "all_spectra_dataset_CSV.csv")?.bytes,
        ',',
        true,
    )?;
    let (head, data) = table(&spectra)?;
    let composition = csv(
        &file(files, "full_sample_composition_table_CSV.csv")?.bytes,
        ',',
        true,
    )?;
    let (chem_head, chem) = table(&composition)?;
    let chem_head = chem_head
        .iter()
        .map(|field| {
            let field = field.trim();
            if field.ends_with("[mg/L]") {
                field
                    .split_whitespace()
                    .next()
                    .unwrap_or(field)
                    .to_ascii_lowercase()
            } else {
                field.into()
            }
        })
        .collect::<Row>();
    let spectral_xlsx = sheet(file(files, "all_spectra_dataset.xlsx")?, None, None)?;
    require(
        head.len() == 1023
            && data.len() == 694
            && spectral_xlsx.len() == 695
            && spectral_xlsx[0].len() == 1023
            && head[0] == "Spectra ID"
            && head[1020..] == ["Nitrate", "Nitrite", "Sulphate"],
        "Unexpected aqueous ion matrix",
    )?;
    require(
        values(&head[1..1020])? == values(&spectral_xlsx[0][1..1020])?,
        "Aqueous Raman grids disagree",
    )?;
    let mut references = strings(&[
        "Counterions",
        "Mixture type",
        "Concentration ratio",
        "Replicate number",
    ]);
    references.extend(strings(&targets));
    let joined = join_reference(
        &["Spectra ID"],
        &references,
        head,
        data,
        &chem_head,
        chem,
        Cardinality::OneToOne,
    )?;
    let labels = references
        .iter()
        .map(|label| joined.str_column(label))
        .collect::<Vec<_>>();
    let mut groups = HashSet::new();
    let mut replicas = HashSet::new();
    let mut ids = HashSet::new();
    let mut rows = Vec::new();
    for (index, (row, xlsx)) in data.iter().zip(&spectral_xlsx[1..]).enumerate() {
        require(
            number(&row[0])? == number(&xlsx[0])?
                && ids.insert(row[0].parse::<usize>().map_err(invalid)?),
            "Aqueous IDs disagree",
        )?;
        let concentrations = labels[4..]
            .iter()
            .map(|col| col[index].clone())
            .collect::<Row>();
        require(
            values(&row[1020..])? == values(&concentrations)?
                && values(&row[1020..])? == values(&xlsx[1020..])?,
            "Aqueous concentration references disagree",
        )?;
        let mut spectrum = Vec::new();
        for (a, b) in row[1..1020].iter().zip(&xlsx[1..1020]) {
            if missing(a) && missing(b) {
                spectrum.push(String::new());
            } else {
                require(number(a)? == number(b)?, "Aqueous spectral views disagree")?;
                spectrum.push(a.clone());
            }
        }
        let sample = concentrations.join(":");
        let replica = number(&labels[3][index])?;
        require(
            replica.fract() == 0.0 && replicas.insert((sample.clone(), replica as i64)),
            "Duplicate aqueous preparation replicate",
        )?;
        groups.insert(sample.clone());
        let mut meta = vec![sample, row[0].clone()];
        meta.extend(labels[..3].iter().map(|col| col[index].clone()));
        meta.push(replica.to_string());
        meta.extend(concentrations);
        rows.push((row[0].clone(), spectrum, meta));
    }
    require(
        groups.len() == 70 && ids == (0..694).collect(),
        "Unexpected aqueous preparation groups",
    )?;
    add(
        &mut project,
        descriptor,
        "Raman spectra of aqueous ion mixtures",
        &head[1..1020],
        rows,
    )?;
    project.finish()
}

fn chicken(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    let mut project = Projection::positional(
        descriptor,
        strings(&[
            "source_row",
            "roi_code",
            "storage_time",
            "WB",
            "SM",
            "reading",
            "chicken_group",
            "myopathy",
        ]),
        &[
            "wooden_breast_grade",
            "spaghetti_meat_grade",
            "storage_stage",
            "roi_myopathy",
        ],
    )?;
    let waveform = csv(&file(files, "HSI_wavelength.txt")?.bytes, '\t', false)?;
    require(
        waveform.len() == 1 && waveform[0].len() == 301 && waveform[0][0] == "wavelength",
        "Unexpected chicken wavelength original",
    )?;
    let axis = &waveform[0][1..];
    let expected = values(axis)?;
    let grid = csv(&file(files, "absorvance_spectra.csv")?.bytes, ',', true)?;
    let (head, storage) = table(&grid)?;
    require(
        head.len() == 305
            && (head[0].is_empty() || head[0] == "Unnamed: 0")
            && head[1..5] == ["ID", "Time", "WB", "SM"]
            && values(&head[5..])? == expected,
        "Unexpected chicken absorbance table",
    )?;
    let roi = csv(&file(files, "hsi_roimod.txt")?.bytes, '\t', true)?;
    let (head, roi) = table(&roi)?;
    require(
        head.len() == 302 && head[..2] == ["MIOP", "ID"] && values(&head[2..])? == expected,
        "Unexpected chicken ROI matrix",
    )?;
    let workbook = sheet(file(files, "additional_spectra.xlsx")?, Some("Hoja1"), None)?;
    let addon = csv(&file(files, "additional_spectra.txt")?.bytes, '\t', false)?;
    require(
        workbook.len() == 8
            && workbook[0].len() == 304
            && workbook[1][..4] == ["ID", "Time", "WB", "SM"]
            && values(&workbook[0][4..])? == expected
            && addon.len() == 6,
        "Unexpected chicken supplement worksheet",
    )?;
    for (a, b) in workbook[2..].iter().zip(&addon) {
        require(
            a[..4] == b[..4] && values(&a[4..])? == values(&b[4..])?,
            "Original chicken supplement files disagree",
        )?;
    }
    let prefix = Regex::new(r"^P?(\d+)").map_err(invalid)?;
    let group = |label: &str, mode: &str| -> Result<String> {
        let code = prefix
            .captures(label)
            .ok_or_else(|| invalid("Missing original chicken group"))?;
        Ok(format!("{mode}-{}", &code[1]))
    };
    for (source, view, data) in [
        ("Source-labelled absorbance", "Absorbance", storage),
        ("ROI spectra", "ROI", roi),
        ("Additional ROI spectra", "Additional", addon.as_slice()),
    ] {
        let mut rows = Vec::new();
        for row in data {
            let (key, spectrum, metadata) = if view == "ROI" {
                let code = &row[1];
                let id = format!("ROI:{code}");
                let mut labels = vec![String::new(); 12];
                labels[1] = code.clone();
                labels[5] = id.clone();
                labels[6] = group(code, "ROI")?;
                labels[7] = row[0].clone();
                labels[11] = row[0].clone();
                (id, row[2..].to_vec(), labels)
            } else {
                let offset = usize::from(view == "Absorbance");
                let code = &row[offset];
                let time = &row[offset + 1];
                let wb = &row[offset + 2];
                let sm = &row[offset + 3];
                let source_row = if offset == 1 {
                    row[0].clone()
                } else {
                    String::new()
                };
                let key = format!("{view}:{}", if offset == 1 { &source_row } else { code });
                (
                    key.clone(),
                    row[offset + 4..].to_vec(),
                    vec![
                        source_row,
                        code.clone(),
                        time.clone(),
                        wb.clone(),
                        sm.clone(),
                        key,
                        group(code, "Storage")?,
                        String::new(),
                        wb.clone(),
                        sm.clone(),
                        time.clone(),
                        String::new(),
                    ],
                )
            };
            rows.push((key, spectrum, metadata));
        }
        add(&mut project, descriptor, source, axis, rows)?;
    }
    project.finish()
}

fn apple(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    const ROOT: &str = "NIR spectral dataset and soluble solids content of/";
    let mut zip = archive(&file(files, "bbhnwymkx7-v1.zip")?.bytes)?;
    let names = members(&mut zip, |name| {
        name.ends_with(".mat")
            || name.ends_with(".xlsx")
            || name.ends_with(".0")
            || name.ends_with(".csv")
    })?;
    let maps = [".0", ".csv"].map(|suffix| {
        names
            .keys()
            .filter(|name| name.ends_with(suffix))
            .map(|name| Ok((stem(name)?, name.as_str())))
            .collect::<Result<HashMap<_, _>>>()
    });
    let [opus, csv_names] = maps;
    let opus = opus?;
    let csv_names = csv_names?;
    require(
        opus.len() == 240 && csv_names.len() == 240,
        "Unexpected apple2 native file inventory",
    )?;
    let mut project = Projection::new(
        descriptor,
        strings(&[
            "sample_id",
            "reading",
            "reading_code",
            "acquired",
            "matrix_row",
            "unkeyed_ssc",
        ]),
    )?;
    for (folder, source, n, width) in [
        ("apple2", "Apple 2 absorbance", 240, 8296),
        ("apple1", "Apple 1 matrix", 381, 1037),
    ] {
        let matrix_path = format!("{ROOT}{folder}/apple.mat");
        let matrix = read_arrays(
            Path::new("apple.mat"),
            &get(&mut zip, &names, &matrix_path)?,
            u64::MAX,
        )
        .map_err(invalid)?;
        let array = matrix
            .arrays
            .iter()
            .find(|array| array.name == "apple")
            .ok_or_else(|| invalid("Missing native apple matrix"))?;
        let ArrayValues::Numbers(matrix) = array.values.as_ref().map_err(invalid)? else {
            return Err(invalid("Expected numeric apple matrix"));
        };
        require(
            array.shape == [n, width] && matrix.values.len() == n * width,
            "Unexpected apple matrix dimensions",
        )?;
        let label = BrowserFile {
            name: "applessc.xlsx".into(),
            bytes: get(&mut zip, &names, &format!("{ROOT}{folder}/applessc.xlsx"))?,
        };
        let labels = sheet(&label, None, Some((n as u64, 1)))?;
        let mut rows = Vec::new();
        let mut axis = Row::new();
        if folder == "apple1" {
            axis = (1..=width).map(|point| point.to_string()).collect();
            for (index, (scan, assay)) in matrix.values.chunks_exact(width).zip(labels).enumerate()
            {
                let line = (index + 1).to_string();
                let id = format!("apple1:{line}");
                rows.push((
                    id.clone(),
                    scan.iter().map(f64::to_string).collect(),
                    vec![
                        String::new(),
                        id,
                        String::new(),
                        String::new(),
                        line,
                        number(&assay[0])?.to_string(),
                        String::new(),
                    ],
                ));
            }
        } else {
            let workbook = BrowserFile {
                name: "苹果SSC.xlsx".into(),
                bytes: get(&mut zip, &names, &format!("{ROOT}apple2/苹果SSC.xlsx"))?,
            };
            let references = sheet(&workbook, None, Some((3, 121)))?;
            require(
                references[1][0] == "n0" && references[2][0] == "n1",
                "Unexpected original SSC side labels",
            )?;
            for (index, (scan, assay)) in matrix.values.chunks_exact(width).zip(labels).enumerate()
            {
                let fruit = index / 2 + 1;
                let side = index % 2;
                let code = format!("{fruit:03}");
                let key = format!("{code}n{side}");
                require(
                    references[0][fruit] == code
                        && number(&references[side + 1][fruit])? == number(&assay[0])?,
                    "Apple SSC original keys or values disagree",
                )?;
                let name = opus
                    .get(key.as_str())
                    .ok_or_else(|| invalid("Missing original apple OPUS acquisition"))?;
                let mut records =
                    open_bytes(name, &get(&mut zip, &names, name)?).map_err(invalid)?;
                require(records.len() == 1, "Expected one native apple OPUS record")?;
                let mut record = records.remove(0);
                let signal = record
                    .signals
                    .remove("absorbance")
                    .ok_or_else(|| invalid("Missing original apple absorbance channel"))?;
                let params = &record.metadata["bruker_opus_signal_params"];
                let absorption = &params["absorbance"]["parameters"];
                require(
                    signal.axis.unit == "cm-1"
                        && signal.axis.values.len() == width
                        && signal.values.len() == width
                        && params["reference_spectrum"]["parameters"]["NPT"].as_f64()
                            == Some(8302.0)
                        && absorption["NPT"].as_f64() == Some(8296.0)
                        && record.metadata["bruker_opus_params"]["block_20_instrument_parameters"]
                            ["parameters"]["INS"]
                            == "MPA",
                    "Unexpected original apple OPUS settings",
                )?;
                let date = absorption["DAT"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing apple OPUS acquisition date"))?;
                let time = absorption["TIM"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing apple OPUS acquisition time"))?;
                let name = csv_names
                    .get(key.as_str())
                    .ok_or_else(|| invalid("Missing original apple CSV acquisition"))?;
                let mut trace = csv(&get(&mut zip, &names, name)?, ',', false)?;
                if trace
                    .last()
                    .is_some_and(|row| row.iter().all(|v| v.trim().is_empty()))
                {
                    trace.pop();
                }
                require(
                    trace.len() == width && trace.iter().all(|row| row.len() >= 2),
                    "Unexpected apple CSV acquisition dimensions",
                )?;
                let grid = column(&trace, 0);
                let coords = values(&grid)?;
                if axis.is_empty() {
                    axis = grid;
                } else {
                    require(values(&axis)? == coords, "Apple CSV grids disagree")?;
                }
                for ((value, &mat), &opus) in trace.iter().zip(scan).zip(signal.values.iter().rev())
                {
                    require(
                        number(&value[1])? == mat && (mat - opus).abs() <= 6e-15,
                        "Apple CSV, OPUS and MAT signal disagree",
                    )?;
                }
                require(
                    coords
                        .iter()
                        .zip(signal.axis.values.iter().rev())
                        .all(|(a, b)| (a - b).abs() <= 6e-11),
                    "Apple OPUS and CSV axes disagree",
                )?;
                rows.push((
                    key.clone(),
                    scan.iter().map(f64::to_string).collect(),
                    vec![
                        format!("apple2:{code}"),
                        key,
                        format!("n{side}"),
                        format!("{date} {time}"),
                        String::new(),
                        String::new(),
                        number(&assay[0])?.to_string(),
                    ],
                ));
            }
        }
        add(&mut project, descriptor, source, &axis, rows)?;
    }
    project.finish()
}

struct MilkTable {
    head: Row,
    rows: Vec<Row>,
}
impl MilkTable {
    fn decode(bytes: &[u8]) -> Result<Self> {
        let grid = csv(bytes, ',', true)?;
        let (head, rows) = table(&grid)?;
        Ok(Self {
            head: head.clone(),
            rows: rows.to_vec(),
        })
    }
    fn field(&self, name: &str) -> Result<usize> {
        Ok(fields(&self.head, &[name])?[0])
    }
}

fn milk(files: &[BrowserFile], descriptor: &Value) -> Result<Vec<BrowserFile>> {
    const ROOT: &str = "Measurement_Paper1_Repository_CORRECTED/";
    const MANIFEST: &str = "12_Manifest_and_Logs/FILE_MANIFEST_SHA256.csv";
    let manifest = file(files, "Measurement_FILE_MANIFEST_SHA256.csv")?;
    let archive_file = file(files, "Measurement_Paper1_Repository_CORRECTED.zip")?;
    let mut zip = archive(&archive_file.bytes)?;
    let selected = members(&mut zip, |name| !name.ends_with('/'))?;
    require(
        selected.len() == 182
            && get(&mut zip, &selected, &format!("{ROOT}{MANIFEST}"))? == manifest.bytes,
        "Milk author archive and manifest disagree",
    )?;
    let inv = MilkTable::decode(&manifest.bytes)?;
    let cols = fields(&inv.head, &["relative_path", "size_bytes", "sha256"])?;
    let mut filenames = HashSet::new();
    for row in &inv.rows {
        let name = format!("{ROOT}{}", row[cols[0]]);
        let data = get(&mut zip, &selected, &name)?;
        require(
            filenames.insert(name)
                && row[cols[1]].parse::<usize>().ok() == Some(data.len())
                && sha256_hex_bytes(&data) == row[cols[2]],
            "Milk archive member integrity differs",
        )?;
    }
    require(
        filenames.len() == 181,
        "Milk archive manifest coverage differs",
    )?;
    let pattern =
        Regex::new(r"/(Calibration|Fixed|Warming)Spectra_\d+_.*_LONG\.csv$").map_err(invalid)?;
    let mut matrices = HashMap::<(String, bool), MilkTable>::new();
    let mut windows = Vec::new();
    for name in selected.keys().filter(|name| pattern.is_match(name)) {
        let data = MilkTable::decode(&get(&mut zip, &selected, name)?)?;
        let units = data.field("wavenumber_units")?;
        let signal = data.field("absorbance_units")?;
        require(
            data.rows
                .iter()
                .all(|row| row[units] == "cm^-1" && row[signal] == "AU"),
            "Unexpected milk spectral units",
        )?;
        let condition = data
            .head
            .iter()
            .position(|name| name == "condition")
            .map_or_else(|| "calibration".into(), |col| data.rows[0][col].clone());
        let separate = name.contains("FixedSpectra_") && name.contains("_PhosCov_");
        if name.contains("_FullMIR_") || separate {
            require(
                matrices.insert((condition, separate), data).is_none(),
                "Duplicate milk source matrix",
            )?;
        } else {
            windows.push((condition, data));
        }
    }
    require(
        matrices.len() == 6 && windows.len() == 23,
        "Unexpected original milk source inventory",
    )?;
    for (condition, window) in windows {
        let inner = matrices
            .get(&(condition.clone(), false))
            .ok_or_else(|| invalid("Milk subwindow has no full-grid source"))?;
        let key = if condition == "calibration" {
            "sample_id"
        } else {
            "source_scan_label"
        };
        let coords = |table: &MilkTable| -> Result<HashSet<(String, u64, u64)>> {
            let cols = fields(&table.head, &[key, "wavenumber_cm_1", "absorbance_AU"])?;
            table
                .rows
                .iter()
                .map(|row| {
                    Ok((
                        row[cols[0]].clone(),
                        number(&row[cols[1]])?.to_bits(),
                        number(&row[cols[2]])?.to_bits(),
                    ))
                })
                .collect()
        };
        let actual = coords(&window)?;
        let full = coords(inner)?;
        require(
            actual.len() == window.rows.len()
                && full.len() == inner.rows.len()
                && actual.is_subset(&full),
            "Milk subwindow does not match reported full grid",
        )?;
    }
    let calibration = MilkTable::decode(&get(
        &mut zip,
        &selected,
        &format!("{ROOT}01_Calibration/Calibration_Formulations_and_Kjeldahl.csv"),
    )?)?;
    let warming = MilkTable::decode(&get(
        &mut zip,
        &selected,
        &format!(
            "{ROOT}02_Raw_Spectra/LowSolids_Warming_Raw_ATR_MIR_FullRange_2_5_8_11_14_17_20C.csv"
        ),
    )?)?;
    let vars = descriptor["variables"]
        .as_array()
        .ok_or_else(|| invalid("Missing milk variable declarations"))?;
    let mut metadata = strings(&["sample_id"]);
    metadata.extend(
        vars.iter()
            .filter(|item| item["role"] == "metadata")
            .filter_map(|item| item["name"].as_str().map(str::to_owned)),
    );
    let mut project = Projection::new(descriptor, metadata.clone())?;
    let mut comparator = None;
    for (name, conditions, separate, width, count) in [
        (
            "Skim milk calibration",
            &["calibration"][..],
            false,
            1654,
            8,
        ),
        (
            "Skim milk fixed TS0506",
            &["Refrigerated", "Ambient"][..],
            false,
            1656,
            6,
        ),
        (
            "Skim milk fixed TS0486",
            &["Refrigerated", "Ambient"][..],
            true,
            20,
            6,
        ),
        (
            "Skim milk warming",
            &["passive_warming"][..],
            false,
            1654,
            7,
        ),
    ] {
        let mut axis = Row::new();
        let mut rows = Vec::new();
        let mut validated_cal = HashSet::new();
        for &condition in conditions {
            let original = matrices
                .get(&(condition.into(), separate))
                .ok_or_else(|| invalid("Missing declared milk experiment"))?;
            let cols = fields(
                &original.head,
                &["source_column_1based", "wavenumber_cm_1", "absorbance_AU"],
            )?;
            require(original.rows.len() % width == 0, "Irregular milk scan grid")?;
            for chunk in original.rows.chunks_exact(width) {
                let index = rows.len();
                let native = column(chunk, cols[1]);
                if axis.is_empty() {
                    axis = native;
                } else {
                    require(
                        values(&axis)? == values(&native)?,
                        "Original milk axes differ",
                    )?;
                }
                let get = |field: &str| {
                    original
                        .head
                        .iter()
                        .position(|key| key == field)
                        .map_or("", |col| chunk[0][col].as_str())
                };
                for (col, row) in chunk.iter().enumerate() {
                    require(
                        row[cols[0]].parse::<usize>().ok() == Some(col + 1),
                        "Milk source channel order differs",
                    )?;
                    for field in &metadata {
                        if let Some(at) = original.head.iter().position(|name| name == field) {
                            require(
                                row[at] == chunk[0][at],
                                "Milk scan metadata changes within one acquisition",
                            )?;
                        }
                    }
                }
                let (sample, id, assay) = match condition {
                    "calibration" => {
                        require(
                            get("kjeldahl_method_code") == "PROT010201"
                                && number(get("nitrogen_to_protein_factor"))? == 6.38,
                            "Unexpected milk Kjeldahl method",
                        )?;
                        let sample = get("sample_id");
                        let protein = number(get("kjeldahl_protein_percent"))?;
                        let found = calibration
                            .rows
                            .iter()
                            .filter(|row| {
                                calibration.head.iter().zip(*row).all(|(field, value)| {
                                    let source = get(&field.to_lowercase());
                                    source == value
                                        || number(source)
                                            .ok()
                                            .zip(number(value).ok())
                                            .is_some_and(|(a, b)| a == b)
                                })
                            })
                            .count();
                        require(
                            found == 1 && validated_cal.insert(sample),
                            "Milk calibration reference linkage differs",
                        )?;
                        if sample == "S2W" {
                            comparator = Some(protein);
                        }
                        (sample, get("instrument_row_label"), protein.to_string())
                    }
                    _ => {
                        require(
                            get("nominal_formulation_id") == "S2W"
                                && number(get("powder_to_water_ratio_percent"))? == 5.06
                                && Some(number(get(
                                    "formulation_associated_protein_comparator_percent",
                                ))?) == comparator
                                && get("kjeldahl_protein_percent").is_empty(),
                            "Unexpected milk formulation comparator",
                        )?;
                        if condition == "passive_warming" {
                            let milestones = [2, 5, 8, 11, 14, 17, 20];
                            let t = *milestones
                                .get(index)
                                .ok_or_else(|| invalid("Unexpected milk warming spectrum"))?;
                            require(
                                number(get("scan_temperature_C"))? == f64::from(t)
                                    && number(get("sequential_scan_number"))? == (index + 1) as f64,
                                "Milk warming order differs",
                            )?;
                            let column = warming.field(&format!("Absorbance_{t}C_AU"))?;
                            let x_col = warming.field("Wavenumber_cm_1")?;
                            require(
                                warming.rows.len() == width,
                                "Milk warming tabular original differs in width",
                            )?;
                            for (a, b) in chunk.iter().zip(&warming.rows) {
                                require(
                                    (number(&a[cols[1]])? - number(&b[x_col])?).abs() <= 1e-10
                                        && (number(&a[cols[2]])? - number(&b[column])?).abs()
                                            <= 1e-10,
                                    "Milk warming tabular original differs",
                                )?;
                            }
                            (
                                get("physical_preparation_id"),
                                get("source_scan_label"),
                                String::new(),
                            )
                        } else {
                            let temp = if condition == "Refrigerated" {
                                4.1
                            } else {
                                20.7
                            };
                            let family = if separate { "TS0486" } else { "TS0506" };
                            require(
                                number(get("condition_temperature_C"))? == temp
                                    && number(get("technical_scan_number"))?
                                        == (index % 3 + 1) as f64
                                    && get("source_scan_family") == family
                                    && number(get("equilibration_minutes"))? == 60.0,
                                "Unexpected milk fixed acquisition",
                            )?;
                            ("fixed_preparation", get("source_scan_label"), String::new())
                        }
                    }
                };
                let mut labels = vec![sample.into()];
                labels.extend(metadata[1..].iter().map(|field| get(field).to_owned()));
                labels.push(assay);
                rows.push((id.into(), column(chunk, cols[2]), labels));
            }
        }
        require(rows.len() == count, "Milk source acquisition count differs")?;
        if name == "Skim milk calibration" {
            require(
                validated_cal
                    == HashSet::from(["S1W", "S2W", "S3W", "S4W", "S5W", "S6W", "S7W", "S9W"]),
                "Unexpected milk calibration sample keys",
            )?;
        }
        add(&mut project, descriptor, name, &axis, rows)?;
    }
    project.finish()
}

#[test]
fn positional_produce_targets_refuse_a_swapped_descriptor() {
    for id in ["water_ions_nominal_raman", "chicken_myopathy_hsi"] {
        crate::measured_simple::assert_target_order_is_checked(
            &crate::browser::metadata()["datasets"][id]["descriptor"],
            |descriptor| project(id, &[], descriptor),
        );
    }
}

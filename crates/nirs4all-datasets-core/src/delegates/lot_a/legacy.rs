// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;

pub(super) fn sieved(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut book = workbook(&files[0].bytes)?;
    let expected: Vec<_> = (1..=6).map(|view| format!("DA{view}")).collect();
    check(
        book.sheet_names() == expected,
        "Unexpected Specim sieve workbook sheets",
    )?;
    let mut out = Vec::new();
    for (view, name) in expected.into_iter().enumerate() {
        let table = sheet(&mut book, &name)?;
        let (height, width) = dimensions(&table);
        check(
            (height, width) == (199, 426)
                && label(&table, 0, 0)
                    .split_whitespace()
                    .eq(["sample", "wavelength"]),
            "Unexpected Specim sieve workbook layout",
        )?;
        let view = view + 1;
        let axis = column(&table, 1..height, 0)?;
        check(
            axis.windows(2).all(|pair| pair[0] < pair[1]),
            "Unexpected Specim wavelength order",
        )?;
        let mut block = Rows::new(
            &name,
            axis,
            &["observation_id", "sample_id", "series", "sieve_mm"],
        );
        for col in 1..width {
            check(
                scalar(&table, 0, col)? == col as f64,
                "Unexpected Specim sieve sample identity",
            )?;
            block.push(
                column(&table, 1..height, col)?,
                vec![
                    format!("X{view}:X{view}:row:{col}"),
                    col.to_string(),
                    name.clone(),
                    format!("0.{view}"),
                ],
            )?;
        }
        out.push(block.finish(&["sieve_mm"])?);
    }
    Ok(out)
}

fn utf16(raw: &[u8]) -> Result<String> {
    let chunks = raw.chunks_exact(2);
    check(
        chunks.remainder().is_empty() && raw.len() >= 2,
        "Invalid UTF-16 table",
    )?;
    let little = match &raw[..2] {
        [0xff, 0xfe] => true,
        [0xfe, 0xff] => false,
        _ => return Err(invalid("Missing UTF-16 byte-order mark")),
    };
    let chars = chunks.skip(1).map(|pair| {
        let bytes = [pair[0], pair[1]];
        if little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        }
    });
    char::decode_utf16(chars)
        .collect::<std::result::Result<_, _>>()
        .map_err(invalid)
}

pub(super) fn aqueous(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const FIELDS: [&str; 9] = [
        "Glucose (mM)",
        "Lactate (mM)",
        "Acetaminophen (mM)",
        "Caffeine (mM)",
        "Ethanol (mM)",
        "Temperature (C)",
        "Kuvette",
        "Day",
        "Run",
    ];
    count(files, 2)?;
    let axis: Vec<_> = (800..5000).map(|label| f64::from(label) / 2.0).collect();
    let fields = [
        vec!["observation_id"],
        FIELDS.to_vec(),
        vec!["partition", "group_id"],
    ]
    .concat();
    let mut block = Rows::new("X", axis, &fields);
    for (name, partition, expected) in [
        ("CalibrationData.txt", "calibration", 273),
        ("ValidationData.txt", "validation", 120),
    ] {
        let data = utf16(&file(files, name)?.bytes)?;
        let table = records(data.as_bytes(), b'\t')?;
        let (header, rows) = csv_head(&table)?;
        check(
            header.len() >= 4209
                && rows.len() == expected
                && header.iter().take(9).map(str::trim).eq(FIELDS),
            "Unexpected solution concentration columns",
        )?;
        let wavenumbers = header
            .iter()
            .skip(9)
            .take(4200)
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        check(
            wavenumbers == block.axis,
            "Unexpected aqueous solution spectral axis",
        )?;
        for row in rows {
            check(
                row.len() == header.len()
                    && row.iter().skip(4209).all(|value| value.trim().is_empty()),
                "Unexpected trailing aqueous solution cells",
            )?;
            let mut labels = vec![format!("X1:row:{}", block.x.len() + 1)];
            labels.extend(row.iter().take(9).map(|value| value.trim().to_owned()));
            labels.push(partition.into());
            labels.push(format!("run:{}", csv_cell(row, 8)?.trim()));
            block.push(
                row.iter()
                    .skip(9)
                    .take(4200)
                    .map(numeric_or_na)
                    .collect::<Result<_>>()?,
                labels,
            )?;
        }
    }
    Ok(vec![block.finish(&FIELDS[..5])?])
}

pub(super) fn silicon(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let table = records(&files[0].bytes, b'\t')?;
    let (header, rows) = csv_head(&table)?;
    check(
        header.len() == 2153
            && header.get(2151) == Some("Si")
            && header.get(2152) == Some("Sample"),
        "Unexpected silicon reference table header",
    )?;
    for (index, column) in header.iter().take(2151).enumerate() {
        check(
            column == format!("X{}", 350 + index),
            "Changed silicon dataset wavelength",
        )?;
    }
    let mut block = Rows::new(
        "X",
        (350..=2500).map(f64::from).collect(),
        &["observation_id", "sample_id", "Si", "Sample"],
    );
    let mut samples = HashSet::new();
    for (i, row) in rows.iter().enumerate() {
        check(
            row.len() == header.len(),
            "Unexpected silicon spectral row width",
        )?;
        let sample = csv_cell(row, 2152)?;
        check(
            !sample.is_empty() && samples.insert(sample),
            "Repeated or empty silicon sample ID",
        )?;
        block.push(
            row.iter()
                .take(2151)
                .map(numeric_or_na)
                .collect::<Result<_>>()?,
            vec![
                format!("X1:row:{}", i + 1),
                sample.into(),
                number(csv_cell(row, 2151)?)?.to_string(),
                sample.into(),
            ],
        )?;
    }
    Ok(vec![block.finish(&["Si"])?])
}

pub(super) fn transfer(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 4)?;
    let inventory = file(files, "List_of_organic_sample_names_and_spectra_codes.xlsx")?;
    let table = first_sheet(&mut workbook(&inventory.bytes)?)?;
    let (height, width) = dimensions(&table);
    check(
        (height, width) == (128, 8) && label(&table, 0, 3) == "Spectra code",
        "Unexpected transfer instrument inventory",
    )?;
    let cells = [0, 1, 2, 4, 5, 6, 7];
    let fields = [
        vec!["observation_id", "sample_id"],
        cells.iter().map(|&k| label(&table, 0, k).trim()).collect(),
    ]
    .concat();
    let mut metadata = HashMap::new();
    for i in 1..height {
        let id = sheet_value(&table, i, 3)?;
        let labels = cells
            .iter()
            .map(|&col| sheet_value(&table, i, col).map(|value| value.trim().to_owned()))
            .collect::<Result<Vec<_>>>()?;
        check(
            !id.is_empty()
                && labels[4..]
                    .iter()
                    .all(|value| matches!(value.as_str(), "A" | "NA"))
                && metadata.insert(id, labels).is_none(),
            "Unexpected transfer inventory codes",
        )?;
    }
    let mut out = Vec::new();
    let mut supports = Vec::new();
    for (i, (name, availability)) in [
        ("FOSS-NIRSystem5000_nm_absorbance_spectra.tabular", 5),
        (
            "ThermoScientific-ANTARIS-II_cm-1_absorbance_spectra.tabular",
            6,
        ),
        ("Buchi-NIRFlexN500_cm-1_reflectance_spectra.tabular", 4),
    ]
    .into_iter()
    .enumerate()
    {
        let release = records(&file(files, name)?.bytes, b'\t')?;
        let (header, rows) = csv_head(&release)?;
        check(
            header.get(0) == Some("spectra code"),
            "Unexpected transfer spectral code header",
        )?;
        let view = i + 1;
        let axis = header
            .iter()
            .skip(1)
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        check(
            axis.windows(2).all(|pair| pair[0] < pair[1]),
            "Changed transfer instrument axis order",
        )?;
        let mut block = Rows::new(format!("X{view}"), axis, &fields);
        let mut support = HashSet::new();
        for (index, row) in rows.iter().enumerate() {
            let id = csv_cell(row, 0)?;
            let reference = metadata
                .get(id)
                .ok_or_else(|| invalid("Unknown spectral code in transfer instrument file"))?;
            check(
                reference[availability] == "A" && support.insert(id.to_owned()),
                "Unexpected or duplicate transfer instrument spectrum",
            )?;
            let mut labels = vec![format!("X{view}:X{view}:row:{}", index + 1), id.into()];
            labels.extend(reference.iter().cloned());
            block.push(
                row.iter()
                    .skip(1)
                    .map(numeric_or_na)
                    .collect::<Result<_>>()?,
                labels,
            )?;
        }
        check(
            metadata
                .iter()
                .filter(|(_, row)| row[availability] == "A")
                .count()
                == support.len(),
            "Missing transfer instrument spectrum",
        )?;
        supports.push(support);
        out.push(block.finish(&["Sample nature"])?);
    }
    check(
        supports[0]
            .iter()
            .filter(|id| supports[1].contains(*id) && supports[2].contains(*id))
            .count()
            == 61,
        "Changed common instrument support",
    )?;
    Ok(out)
}

fn original_name(name: &str) -> &str {
    name.split_once("__").map_or(name, |(_, original)| original)
}

pub(super) fn sers(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const FIELDS: [&str; 6] = [
        "species",
        "strain",
        "strain_label_in_raw_file",
        "raw_file_number",
        "acquisition_order",
        "export_index",
    ];
    count(files, 118)?;
    let processed = files
        .iter()
        .find(|file| original_name(&file.name) == "sers_spectra_preprocessed.csv")
        .ok_or_else(|| invalid("Missing SERS processed table"))?;
    let table = records(&processed.bytes, b',')?;
    let (header, rows) = csv_head(&table)?;
    check(
        header.len() == 1221 && rows.len() == 117 && header.iter().take(6).eq(FIELDS),
        "Changed SERS paired spectral table",
    )?;
    let group = |species: &str, strain: &str| format!("{}_{}", species.replace(". ", "_"), strain);
    let keys = rows
        .iter()
        .map(|row| Ok(group(csv_cell(row, 0)?, csv_cell(row, 1)?)))
        .collect::<Result<Vec<_>>>()?;
    let groups: std::collections::BTreeSet<_> = keys.iter().map(String::as_str).collect();
    check(
        groups.len() == 9
            && rows
                .iter()
                .map(|row| row.get(0))
                .collect::<HashSet<_>>()
                .len()
                == 3,
        "Changed SERS species or strain coverage",
    )?;
    let mut mapping = HashMap::new();
    // The pinned origin inventory follows lexical source subdirectory order. Its
    // resource digest disambiguates numeric filenames repeated across strains.
    let originals: Vec<_> = files
        .iter()
        .filter(|file| original_name(&file.name).ends_with(".txt"))
        .collect();
    check(originals.len() == 117, "Missing SERS original spectra")?;
    for (label, group_files) in groups.into_iter().zip(originals.chunks_exact(13)) {
        for file in group_files {
            let filename = original_name(&file.name);
            let index = filename
                .strip_suffix(".txt")
                .ok_or_else(|| invalid("Missing SERS raw file number"))?;
            check(
                mapping.insert((label, index), file).is_none(),
                "Repeated SERS resource key",
            )?;
        }
    }
    let fields = [vec!["observation_id", "sample_id"], FIELDS.to_vec()].concat();
    let mut raw_block: Option<Rows> = None;
    let mut processed_block = Rows::new(
        "X2",
        header.iter().skip(6).map(number).collect::<Result<_>>()?,
        &fields,
    );
    check(
        processed_block
            .axis
            .windows(2)
            .all(|pair| pair[0] < pair[1]),
        "Changed SERS processed axis order",
    )?;
    let mut scans: HashMap<_, (HashSet<u32>, HashSet<u32>)> = HashMap::new();
    for (row, label) in rows.iter().zip(&keys) {
        let species = csv_cell(row, 0)?;
        let strain = csv_cell(row, 1)?;
        let number = csv_cell(row, 3)?;
        let file = mapping
            .remove(&(label.as_str(), number))
            .ok_or_else(|| invalid("Missing SERS spectra by strain and raw file number"))?;
        let table = numeric_text(&file.bytes, None)?;
        check(
            table.len() == 1024 && table.iter().all(|pair| pair.len() == 2),
            "Unexpected native SERS spectral extent",
        )?;
        let axis = numeric_col(&table, 0)?;
        let raw_block = raw_block.get_or_insert_with(|| Rows::new("X1", axis.clone(), &fields));
        check(raw_block.axis == axis, "Different original SERS axes")?;
        let raw_rank: u32 = csv_cell(row, 4)?.parse().map_err(invalid)?;
        let processed_rank: u32 = csv_cell(row, 5)?.parse().map_err(invalid)?;
        let (raw_ranks, processed_ranks) = scans.entry(label).or_default();
        check(
            (1..=13).contains(&raw_rank)
                && (1..=13).contains(&processed_rank)
                && raw_ranks.insert(raw_rank)
                && processed_ranks.insert(processed_rank),
            "Changed within-strain SERS ordering",
        )?;
        let sample = serde_json::to_string(&[species, strain]).map_err(invalid)?;
        let observation = serde_json::to_string(&[species, strain, number]).map_err(invalid)?;
        for (view, output, curve) in [
            (1, raw_block, numeric_col(&table, 1)?),
            (
                2,
                &mut processed_block,
                row.iter()
                    .skip(6)
                    .map(numeric_or_na)
                    .collect::<Result<_>>()?,
            ),
        ] {
            let mut labels = vec![format!("X{view}:{observation}"), sample.clone()];
            labels.extend(row.iter().take(6).map(str::to_owned));
            output.push(curve, labels)?;
        }
    }
    check(
        mapping.is_empty()
            && scans
                .values()
                .all(|ranks| ranks.0.len() == 13 && ranks.1.len() == 13),
        "Incomplete SERS source coverage",
    )?;
    Ok(vec![
        raw_block
            .ok_or_else(|| invalid("Missing original strain spectra"))?
            .finish(&["species"])?,
        processed_block.finish(&["species"])?,
    ])
}

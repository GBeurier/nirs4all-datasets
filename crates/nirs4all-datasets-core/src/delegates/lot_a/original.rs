// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;

pub(super) fn spectrofood(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let rows = records(&files[0].bytes, b',')?;
    let rows: Vec<_> = rows
        .iter()
        .filter(|row| row.iter().any(|value| !missing(value)))
        .collect();
    let mut groups = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if csv_cell(row, 1)?
            .to_ascii_lowercase()
            .contains("dry matter")
        {
            groups.push(index);
        }
    }
    check(
        groups.len() == 4 && groups[0] == 0,
        "Unexpected SpectroFood product sections",
    )?;
    groups.push(rows.len());
    let mut result = Vec::new();
    let mut profiles = HashMap::new();
    for (section, pair) in groups.windows(2).enumerate() {
        let header = rows[pair[0]];
        let data = &rows[pair[0] + 1..pair[1]];
        let product = csv_cell(header, 0)?;
        let axis = header
            .iter()
            .skip(2)
            .filter(|value| !missing(value))
            .map(number)
            .collect::<Result<Vec<_>>>()?;
        let mut block = Rows::new(
            product,
            axis,
            &[
                "observation_id",
                "product",
                "dry_matter",
                "split_group",
                "profile_across_views",
            ],
        );
        let axis_key = bits(&block.axis);
        for row in data {
            let stop = 2 + block.axis.len();
            check(
                row.len() >= stop && row.iter().skip(stop).all(missing),
                "Unexpected SpectroFood feature extent",
            )?;
            let x = row
                .iter()
                .skip(2)
                .take(block.axis.len())
                .map(numeric_or_na)
                .collect::<Result<Vec<_>>>()?;
            let next_group = profiles.len() + 1;
            let (group, origin) = profiles
                .entry((axis_key.clone(), bits(&x)))
                .or_insert((next_group, section));
            check(
                *origin == section,
                "Unexpected duplicate SpectroFood profile across views",
            )?;
            block.push(
                x,
                vec![
                    format!("X{}:{}", section + 1, csv_cell(row, 0)?),
                    product.into(),
                    number(csv_cell(row, 1)?)?.to_string(),
                    group.to_string(),
                    "false".into(),
                ],
            )?;
        }
        result.push(block.finish(&["dry_matter"])?);
    }
    check(
        profiles.len() == 1021,
        "Changed SpectroFood profile coverage",
    )?;
    Ok(result)
}

fn soil_key(row: &csv::StringRecord, columns: [usize; 3]) -> Result<[&str; 3]> {
    Ok([
        csv_cell(row, columns[0])?,
        csv_cell(row, columns[1])?,
        csv_cell(row, columns[2])?,
    ])
}

pub(super) fn soil_2019(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let context_name = unique_member(&mut archive, |name| {
        basename(name) == "ukceh_cs201819_soil_vis-nir.csv"
    })?;
    let context = records(&member(&mut archive, &context_name)?, b',')?;
    let (meta_head, meta) = csv_head(&context)?;
    let meta_keys = [
        csv_col(meta_head, "SQ_ID")?,
        csv_col(meta_head, "PLOT_ID")?,
        csv_col(meta_head, "YEAR")?,
    ];
    let equipment = csv_col(meta_head, "EQ_ID")?;
    let remaining: Vec<_> = meta_head
        .iter()
        .enumerate()
        .filter(|(index, _)| !meta_keys.contains(index))
        .collect();
    let mut fields = vec!["observation_id", "sample_id", "SQ_ID", "PLOT", "YEAR"];
    fields.extend(remaining.iter().map(|(_, label)| *label));
    let mut out = Vec::new();
    for (block_index, (code, instrument)) in [("foss", "FOSS_D2500"), ("asd", "ASD AGRICSPEC")]
        .into_iter()
        .enumerate()
    {
        let suffix = format!("_spectra_{code}.csv");
        let source = unique_member(&mut archive, |filename| filename.ends_with(&suffix))?;
        let data = records(&member(&mut archive, &source)?, b',')?;
        let (header, rows) = csv_head(&data)?;
        check(
            header
                .iter()
                .take(3)
                .map(str::trim)
                .eq(["SQ_ID", "PLOT", "YEAR"]),
            "Changed soil spectra key columns",
        )?;
        let axis = header
            .iter()
            .skip(3)
            .map(|name| number(&name.trim().replace('_', ".")))
            .collect::<Result<_>>()?;
        let mut lookup = HashMap::new();
        for row in meta {
            if csv_cell(row, equipment)?.trim() == instrument {
                lookup
                    .entry(soil_key(row, meta_keys)?)
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(row));
            }
        }
        let mut occurrences = HashMap::new();
        for row in rows {
            *occurrences
                .entry(soil_key(row, [0, 1, 2])?)
                .or_insert(0_u32) += 1;
        }
        let mut block = Rows::new(code, axis, &fields);
        for (index, row) in rows.iter().enumerate() {
            let keys = soil_key(row, [0, 1, 2])?;
            let mut labels = vec![
                format!("X{}:row_{}", block_index + 1, index + 1),
                keys.join("/"),
            ];
            labels.extend(keys.map(str::to_owned));
            let matching = if occurrences[&keys] == 1 {
                lookup.get(&keys).copied().flatten()
            } else {
                None
            };
            for &(col, _) in &remaining {
                labels.push(
                    matching
                        .and_then(|m| m.get(col))
                        .filter(|value| !missing(value))
                        .unwrap_or_default()
                        .into(),
                );
            }
            block.push(
                row.iter()
                    .skip(3)
                    .map(numeric_or_na)
                    .collect::<Result<_>>()?,
                labels,
            )?;
        }
        out.push(block.finish(&[])?);
    }
    Ok(out)
}

pub(super) fn wallis(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 7)?;
    let index = text(&file(files, "PANGAEA.873219")?.bytes)?;
    let trim_prefix = regex::Regex::new(r"(?i)^.*?\.xls_").map_err(invalid)?;
    let substrate = regex::Regex::new(r"(?i)^Sub[s]?trate ").map_err(invalid)?;
    let normalize = |value: &str| trim_prefix.replace(value.trim(), "").into_owned();
    let mut out = Vec::new();
    for (j, name) in [
        "Regatta_Island.zip",
        "Snake_Island.zip",
        "Wallamba.zip",
        "Wallis_Island.zip",
        "Wallis_Lake_2008-05.zip",
        "Wallis_Lake_terr_2008-09.zip",
    ]
    .into_iter()
    .enumerate()
    {
        check(
            index.contains(&format!(
                "https://store.pangaea.de/Projects/CSIRO-RemoteSensing/{name}"
            )),
            "Missing Wallis Lake linked archive",
        )?;
        let mut archive = zip(file(files, name)?)?;
        let source = unique_member(&mut archive, |filename| {
            filename.ends_with("_rawdata.xlsx") && !filename.contains("representative")
        })?;
        let spec_bytes = member(&mut archive, &source)?;
        let meta_bytes = member(
            &mut archive,
            &source.replace("rawdata.xlsx", "metadata.xlsx"),
        )?;
        let spectra = first_sheet(&mut workbook(&spec_bytes)?)?;
        let meta = first_sheet(&mut workbook(&meta_bytes)?)?;
        let (height, width) = dimensions(&spectra);
        let (meta_height, meta_width) = dimensions(&meta);
        check(
            label(&spectra, 0, 0).contains("[nm]"),
            "Unknown Wallis Lake spectral units",
        )?;
        let substrates: Vec<_> = (0..meta_width)
            .filter(|&col| substrate.is_match(label(&meta, 0, col)))
            .collect();
        check(
            substrates.len() == 1,
            "Missing or ambiguous Wallis Lake substrate column",
        )?;
        let mut lookup = HashMap::new();
        for row in 1..meta_height {
            let key = normalize(&sheet_value(&meta, row, 0)?);
            check(
                !key.is_empty() && lookup.insert(key, row).is_none(),
                "Ambiguous Wallis Lake reference spectrum key",
            )?;
        }
        let source_name = format!("X{}", j + 1);
        let mut block = Rows::new(
            &source_name,
            column(&spectra, 1..height, 0)?,
            &["observation_id", "sample_id", "substrate", "site"],
        );
        let mut keys = HashSet::new();
        for col in 1..width {
            let key = normalize(&sheet_value(&spectra, 0, col)?);
            check(
                !key.is_empty() && keys.insert(key.clone()),
                "Ambiguous Wallis Lake source spectrum key",
            )?;
            let (class, site) = match lookup.get(&key) {
                Some(&row) => (
                    sheet_value(&meta, row, substrates[0])?,
                    sheet_value(&meta, row, 2)?,
                ),
                None => (String::new(), String::new()),
            };
            let site = if missing(&site) {
                format!("unlinked:{name}")
            } else {
                site
            };
            block.push(
                column(&spectra, 1..height, col)?,
                vec![format!("{source_name}:r{col}"), site.clone(), class, site],
            )?;
        }
        out.push(block.finish(&["substrate"])?);
    }
    Ok(out)
}

pub(super) fn photo_catalyst(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let rows = records(&files[0].bytes, b';')?;
    let (head, data) = csv_head(&rows)?;
    let data = data
        .get(1..)
        .ok_or_else(|| invalid("Missing catalyst units or measurements"))?;
    let values = |col| {
        data.iter()
            .map(|row| number(&csv_cell(row, col)?.replace(',', ".")))
            .collect::<Result<Vec<_>>>()
    };
    let mut block = Rows::new("X", values(0)?, &["observation_id", "component"]);
    for (col, title) in head.iter().enumerate().skip(1) {
        block.push(values(col)?, vec![format!("row_{col}"), title.into()])?;
    }
    Ok(vec![block.finish(&[])?])
}

pub(super) fn pollen(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 3)?;
    let spectra = numeric_text(&file(files, "ZHTS.dat")?.bytes, Some(','))?;
    let axis = numeric_text(&file(files, "wavenumbers.txt")?.bytes, None)?;
    let axis = numeric_col(&axis, 0)?;
    let labels: Vec<_> = text(&file(files, "samples.txt")?.bytes)?.lines().collect();
    check(
        spectra.len() == 438
            && labels.len() == 438
            && labels.iter().collect::<HashSet<_>>().len() == labels.len()
            && axis.len() == 3629
            && axis.windows(2).all(|pair| pair[0] >= pair[1]),
        "Unexpected pollen measurements or companion labels",
    )?;
    let mut block = Rows::new(
        "X",
        (0..axis.len()).map(|i| i as f64).collect(),
        &["observation_id"],
    );
    for (i, spectrum) in spectra.into_iter().enumerate() {
        block.push(spectrum, vec![format!("row_{}", i + 1)])?;
    }
    Ok(vec![block.finish(&[])?])
}

pub(super) fn soil_2007(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let data_name = unique_member(&mut archive, |name| basename(name) == "MIR_raw_data.csv")?;
    let axes_name = unique_member(&mut archive, |name| basename(name) == "MIR_wavenumbers.csv")?;
    let data = records(&member(&mut archive, &data_name)?, b',')?;
    let axes = records(&member(&mut archive, &axes_name)?, b',')?;
    let (head, data) = csv_head(&data)?;
    let (axis_head, axes) = csv_head(&axes)?;
    check(
        head.iter()
            .take(3)
            .eq(["SQUARE_ID", "PLOT_ID", "SINGLE_SCAN"]),
        "Changed soil MIR identifiers",
    )?;
    let key = csv_col(axis_head, "REFLECTANCE_ID")?;
    let value = csv_col(axis_head, "WAVENUMBER")?;
    let mut lookup = HashMap::new();
    for row in axes {
        check(
            lookup
                .insert(csv_cell(row, key)?, number(csv_cell(row, value)?)?)
                .is_none(),
            "Repeated soil MIR band key",
        )?;
    }
    let axis = head
        .iter()
        .skip(3)
        .map(|key| {
            lookup
                .remove(key)
                .ok_or_else(|| invalid(format!("Missing soil MIR band {key}")))
        })
        .collect::<Result<Vec<_>>>()?;
    check(lookup.is_empty(), "Unused soil MIR band key")?;
    let mut block = Rows::new(
        "X",
        axis,
        &[
            "observation_id",
            "sample_id",
            "SQUARE_ID",
            "PLOT_ID",
            "SINGLE_SCAN",
        ],
    );
    for (i, row) in data.iter().enumerate() {
        let a = csv_cell(row, 0)?;
        let b = csv_cell(row, 1)?;
        block.push(
            row.iter()
                .skip(3)
                .map(numeric_or_na)
                .collect::<Result<_>>()?,
            vec![
                format!("row_{}", i + 1),
                format!("{a}/{b}"),
                a.into(),
                b.into(),
                csv_cell(row, 2)?.into(),
            ],
        )?;
    }
    Ok(vec![block.finish(&[])?])
}

pub(super) fn methanol(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let mut out = Vec::new();
    for suffix in [".csv", ".spa"] {
        let mut groups = HashMap::new();
        let mut blocks: Vec<Rows> = Vec::new();
        for i in 0..archive.len() {
            let name = {
                let item = archive.by_index(i).map_err(invalid)?;
                if item.is_dir()
                    || !item
                        .name()
                        .map_err(invalid)?
                        .to_ascii_lowercase()
                        .ends_with(suffix)
                {
                    continue;
                }
                item.name().map_err(invalid)?.into_owned()
            };
            let data = member(&mut archive, &name)?;
            let (axis, values) = if suffix == ".csv" {
                let rows = numeric_text(&data, Some(','))?;
                check(
                    rows.iter().all(|row| row.len() == 2),
                    "Unexpected legacy Raman table width",
                )?;
                (numeric_col(&rows, 0)?, numeric_col(&rows, 1)?)
            } else {
                let mut records =
                    nirs4all_formats::open_bytes("spectrum.spa", &data).map_err(invalid)?;
                check(
                    records.len() == 1 && records[0].signals.len() == 1,
                    "Expected one SPA spectrum",
                )?;
                let spectrum = std::mem::take(&mut records[0].signals)
                    .into_values()
                    .next()
                    .unwrap();
                check(
                    spectrum.is_1d() && spectrum.axis.unit == "cm-1",
                    "Unexpected SPA spectral axis",
                )?;
                (spectrum.axis.values, spectrum.values)
            };
            let position = *groups.entry(bits(&axis)).or_insert_with(|| {
                let j = blocks.len();
                blocks.push(Rows::new(
                    suffix[1..].to_uppercase(),
                    axis,
                    &["observation_id"],
                ));
                j
            });
            let observation = format!("X{}:{i}", out.len() + position + 1);
            blocks[position].push(values, vec![observation])?;
        }
        for mut block in blocks {
            let n = block.x.len();
            block
                .cols
                .push(("methanol_nominal".into(), vec![String::new(); n]));
            block
                .cols
                .push(("mtx_nominal".into(), vec![String::new(); n]));
            out.push(block.finish(&["methanol_nominal", "mtx_nominal"])?);
        }
    }
    for (code, sheet_names) in [("S2", &["660nm", "785nm"][..]), ("S6", &["Raw Data"][..])] {
        let prefix = format!("Data {code} ");
        let name = unique_member(&mut archive, |name| {
            basename(name).starts_with(&prefix) && name.ends_with(".xlsx")
        })?;
        let xlsx = member(&mut archive, &name)?;
        let mut book = workbook(&xlsx)?;
        for sheet_name in sheet_names {
            let table = sheet(&mut book, sheet_name)?;
            let (height, width) = dimensions(&table);
            let axis = column(&table, 1..height, 0)?;
            check(
                axis.windows(2).all(|pair| pair[1] - pair[0] == 2.0),
                "Changed supplementary Raman grid",
            )?;
            let mut block = Rows::new(
                format!("{code}_{sheet_name}"),
                axis,
                &[
                    "observation_id",
                    "sheet_name",
                    "workbook",
                    "source_column",
                    "native_header",
                    "methanol_nominal",
                    "mtx_nominal",
                ],
            );
            let mut levels = HashMap::new();
            for col in 1..width {
                let value = scalar(&table, 0, col)?;
                *levels.entry(value.to_bits()).or_insert(0) += 1;
                let methanol = if code == "S2" {
                    value.to_string()
                } else {
                    String::new()
                };
                let mtx = if code == "S6" && value <= 75.0 {
                    value.to_string()
                } else {
                    String::new()
                };
                block.push(
                    column(&table, 1..height, col)?,
                    vec![
                        format!("X{}:row_{col}", out.len() + 1),
                        (*sheet_name).into(),
                        code.into(),
                        (col + 1).to_string(),
                        value.to_string(),
                        methanol,
                        mtx,
                    ],
                )?;
            }
            let expected: HashMap<_, _> = if code == "S2" {
                [0.0_f64, 0.1, 0.25, 0.5, 1.0, 5.0, 10.0, 20.0, 40.0]
                    .into_iter()
                    .map(|value| (value.to_bits(), 4))
                    .collect()
            } else {
                [
                    (0.0_f64, 3),
                    (5.0, 4),
                    (10.0, 4),
                    (25.0, 4),
                    (50.0, 4),
                    (75.0, 4),
                    (100.0, 4),
                ]
                .into_iter()
                .map(|(value, n)| (value.to_bits(), n))
                .collect()
            };
            check(
                levels == expected,
                "Changed supplementary Raman formulation controls",
            )?;
            out.push(block.finish(&["methanol_nominal", "mtx_nominal"])?);
        }
    }
    Ok(out)
}

pub(super) fn plastics(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let table = records(&files[0].bytes, b',')?;
    let (head, rows) = csv_head(&table)?;
    check(
        head.iter().take(3).eq(["plastic", "supplier", "sampleid"]),
        "Changed plastic reference columns",
    )?;
    let mut block = Rows::new(
        "X",
        head.iter().skip(3).map(number).collect::<Result<_>>()?,
        &[
            "observation_id",
            "sample_id",
            "plastic",
            "supplier",
            "sampleid",
        ],
    );
    for (i, row) in rows.iter().enumerate() {
        let supplier = csv_cell(row, 1)?;
        let sample = csv_cell(row, 2)?;
        block.push(
            row.iter()
                .skip(3)
                .map(numeric_or_na)
                .collect::<Result<_>>()?,
            vec![
                format!("row_{}", i + 1),
                format!("{supplier}/{sample}"),
                csv_cell(row, 0)?.into(),
                supplier.into(),
                sample.into(),
            ],
        )?;
    }
    Ok(vec![block.finish(&["plastic"])?])
}

pub(super) fn raspi(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 3)?;
    let spectra = records(&file(files, "1018848")?.bytes, b',')?;
    let ref_table = records(&file(files, "RaSPI_metadata.csv")?.bytes, b',')?;
    let (head, rows) = csv_head(&spectra)?;
    let (ref_head, ref_rows) = csv_head(&ref_table)?;
    check(
        head.get(0) == Some("Spectrum ID") && ref_head.get(0) == Some("Spectra ID"),
        "Changed RaSPI sample key columns",
    )?;
    let mut lookup = HashMap::new();
    for row in ref_rows {
        check(
            lookup.insert(csv_cell(row, 0)?, row).is_none(),
            "Repeated RaSPI reference key",
        )?;
    }
    let mut occurrences = HashMap::new();
    for row in rows {
        *occurrences.entry(csv_cell(row, 0)?).or_insert(0_u32) += 1;
    }
    let mut fields = vec!["observation_id"];
    fields.extend(ref_head.iter().skip(1));
    fields.push("source_spectrum");
    let mut block = Rows::new(
        "X",
        head.iter().skip(1).map(number).collect::<Result<_>>()?,
        &fields,
    );
    for (i, row) in rows.iter().enumerate() {
        let key = csv_cell(row, 0)?;
        let mut labels = vec![format!("row_{}", i + 1)];
        let reference = if occurrences[key] == 1 {
            lookup.get(key).copied()
        } else {
            None
        };
        labels.extend((1..ref_head.len()).map(|col| {
            reference
                .and_then(|row| row.get(col))
                .filter(|value| !missing(value))
                .unwrap_or_default()
                .to_owned()
        }));
        labels.push(key.into());
        block.push(
            row.iter()
                .skip(1)
                .map(numeric_or_na)
                .collect::<Result<_>>()?,
            labels,
        )?;
    }
    Ok(vec![block.finish(&["Plastic Type"])?])
}

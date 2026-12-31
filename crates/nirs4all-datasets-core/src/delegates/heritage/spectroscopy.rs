// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use regex::Regex;

pub(super) fn hydrogel(files: &[BrowserFile]) -> Result<Vec<Block>> {
    const PREFIX: &str = "BATH-00400/FTIR/20160202_FTIR_";
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let raw = member(&mut archive, &format!("{PREFIX}FullSpectra_AllSamples.txt"))?;
    let (unit, data) = text(&raw)?
        .split_once('\n')
        .ok_or_else(|| invalid("Missing transmittance scale"))?;
    check(unit.contains("% T"), "Unknown transmittance scale")?;
    let table = records(data.as_bytes(), b'\t')?;
    let (head, rows) = csv_head(&table)?;
    let axis_col = csv_col(head, "cm-1")?;
    let formulations = [("AC", ""), ("L", "26"), ("ACLL", "26"), ("ACML", "109")];
    let retained = head
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            rows.iter()
                .any(|row| row.get(*index).is_some_and(|value| !missing(value)))
        })
        .collect::<Vec<_>>();
    check(
        rows.len() == 3401
            && retained.len() == 5
            && formulations
                .iter()
                .all(|(label, _)| retained.iter().any(|(_, name)| name == label)),
        "Different hydrogel formulations",
    )?;
    let axis = rows
        .iter()
        .map(|row| number(csv_cell(row, axis_col)?))
        .collect::<Result<Vec<_>>>()?;
    let axis_index: HashMap<_, _> = axis
        .iter()
        .enumerate()
        .map(|(index, value)| (value.to_bits(), index))
        .collect();
    check(
        axis_index.len() == axis.len(),
        "Repeated hydrogel axis coordinate",
    )?;
    let mut block = Spectra::new(axis);
    for (col, key) in retained.into_iter().filter(|(col, _)| *col != axis_col) {
        let mass = formulations
            .iter()
            .find(|(label, _)| *label == key)
            .ok_or_else(|| invalid("Unknown hydrogel formulation"))?
            .1;
        let raw = member(&mut archive, &format!("{PREFIX}FittedCurves_{key}.txt"))?;
        let (_, data) = text(&raw)?
            .split_once('\n')
            .ok_or_else(|| invalid("Missing curve header"))?;
        let reference = records(data.as_bytes(), b'\t')?;
        let (header, references) = csv_head(&reference)?;
        check(
            header.get(0) == Some("cm-1") && header.get(1) == Some("%T") && references.len() == 401,
            "Unexpected fitted curve interval",
        )?;
        let signal = rows
            .iter()
            .map(|row| number(csv_cell(row, col)?))
            .collect::<Result<Vec<_>>>()?;
        let mut seen = HashSet::new();
        for row in references {
            let coord = number(csv_cell(row, 0)?)?.to_bits();
            let value = number(csv_cell(row, 1)?)?;
            check(
                seen.insert(coord)
                    && axis_index
                        .get(&coord)
                        .is_some_and(|&index| signal[index] == value),
                "Fityk input differs",
            )?;
        }
        block.push(signal, vec![key.to_owned(), key.to_owned(), mass.into()]);
    }
    Ok(vec![block.finish(
        "atr",
        &["observation_id", "formulation", "chitosan_kda"],
        Some("chitosan_kda"),
    )?])
}

/// The first record wins only when its duplicate spectra agree on all declared labels.
#[derive(Default)]
struct ReviewedDuplicates {
    seen: HashMap<(Vec<u64>, Vec<u64>), usize>,
    ordered: Vec<ReviewedSpectrum>,
}

struct ReviewedSpectrum {
    axis: Vec<f64>,
    signal: Vec<f64>,
    labels: Vec<String>,
    conflict: bool,
}

impl ReviewedDuplicates {
    fn add(
        &mut self,
        axis: &[f64],
        signal: Vec<f64>,
        labels: Vec<String>,
        compare: std::ops::Range<usize>,
    ) {
        let index = self
            .seen
            .entry((bits(axis), bits(&signal)))
            .or_insert(self.ordered.len());
        if let Some(first) = self.ordered.get_mut(*index) {
            first.conflict |= first.labels[compare.clone()] != labels[compare];
        } else {
            self.ordered.push(ReviewedSpectrum {
                axis: axis.to_vec(),
                signal,
                labels,
                conflict: false,
            });
        }
    }

    fn grids(self) -> Grids {
        let mut grids = Grids::default();
        for row in self.ordered.into_iter().filter(|row| !row.conflict) {
            grids.push(&row.axis, row.signal, row.labels);
        }
        grids
    }
}

pub(super) fn interfaces(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let raw = member(&mut archive, "FTIR_spectrum/FTIR_spectra.xlsx")?;
    let mut book = workbook(&raw)?;
    let names = book.sheet_names().to_vec();
    check(names.len() == 10, "Different interface workbook")?;
    let metal_header = Regex::new(r"^Absorbance Unit \(([A-Za-z]+)\)$").map_err(invalid)?;
    let time_sheet = Regex::new(r"^Time_([A-Za-z]+) \(300 ℃\)$").map_err(invalid)?;
    let mut grouped = ReviewedDuplicates::default();
    for name in names {
        if matches!(name.as_str(), "Time_Pt (300 ℃)" | "Time_Pd (300 ℃)") {
            continue;
        }
        let table = sheet(&mut book, &name)?;
        let (height, width) = dimensions(&table);
        check(height == 1764, "Unexpected infrared grid")?;
        let mut starts: Vec<_> = (0..width)
            .filter(|&col| label(&table, 0, col) == "Wavelength (cm-1)")
            .collect();
        check(starts.first() == Some(&0), "Missing cm-1 header")?;
        starts.push(width);
        for pair in starts.windows(2) {
            let start = pair[0];
            let axis = column(&table, 2..height, start)?;
            for k in start + 1..pair[1] {
                let mut treatment = "unspecified";
                let (metal, temp, duration) = match name.as_str() {
                    "SAM_Au" => {
                        treatment = label(&table, 0, 1 + (k - 1) / 6 * 6);
                        let header = label(&table, 1, 1 + (k - 1) / 3 * 3);
                        ("Au".to_owned(), temperature(header, " ℃, 10 h")?, 600)
                    }
                    "Metals (540 ℃, 10 h)" => {
                        let metal = metal_header
                            .captures(label(&table, 0, start + 1))
                            .ok_or_else(|| invalid("Missing metal header"))?;
                        (metal[1].to_owned(), 540, 600)
                    }
                    "Temperature_Au (10 h)" => (
                        "Au".to_owned(),
                        temperature(label(&table, 1, start + 1), " ℃")?,
                        600,
                    ),
                    _ => {
                        let metal = time_sheet
                            .captures(&name)
                            .ok_or_else(|| invalid("Unknown interface sheet"))?;
                        let mut parts = label(&table, 1, start + 1).split_whitespace();
                        let minutes: u32 =
                            parts.next().unwrap_or_default().parse().map_err(invalid)?;
                        let multiplier = match (parts.next(), parts.next()) {
                            (Some("min"), None) => 1,
                            (Some("h"), None) => 60,
                            _ => return Err(invalid("Unknown interface duration unit")),
                        };
                        let duration = minutes
                            .checked_mul(multiplier)
                            .ok_or_else(|| invalid("Invalid interface duration"))?;
                        (metal[1].to_owned(), 300, duration)
                    }
                };
                grouped.add(
                    &axis,
                    column(&table, 2..height, k)?,
                    vec![
                        format!("{name}_{}", k + 1),
                        metal,
                        temp.to_string(),
                        duration.to_string(),
                        treatment.to_owned(),
                        name.clone(),
                        (k + 1).to_string(),
                    ],
                    1..5,
                );
            }
        }
    }
    let grids = grouped.grids();
    let mut counts = grids.counts();
    counts.sort_unstable();
    check(counts == [35, 75], "Unexpected usable interface count")?;
    grids.finish(
        "atr",
        true,
        &[
            "observation_id",
            "metal",
            "temperature_c",
            "duration_min",
            "surface",
            "sheet",
            "source_column",
        ],
        Some("temperature_c"),
    )
}

fn temperature(header: &str, suffix: &str) -> Result<u32> {
    header
        .strip_suffix(suffix)
        .ok_or_else(|| invalid("Missing interface temperature"))?
        .parse()
        .map_err(invalid)
}

pub(super) fn polyoxometalates(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let raw = member(&mut archive, "SI data.xlsx")?;
    let mut book = workbook(&raw)?;
    let mut grouped = ReviewedDuplicates::default();
    let mut baseline = None;
    let mut blocked = Vec::new();
    for k in 5..=13 {
        let name = format!("S{k}");
        let table = sheet(&mut book, &name)?;
        let (height, width) = dimensions(&table);
        for j in (0..width).filter(|&j| label(&table, 0, j) == "Sample") {
            check(
                label(&table, 1, j).trim() == "pH"
                    && label(&table, 2, j + 1).trim() == "Experimental intesity",
                "Changed Raman metadata",
            )?;
            check(
                matches!(
                    label(&table, 2, j),
                    "Raman shift [cm-1]" | "Raman shift [cm-1]+H2"
                ),
                "Missing Raman axis",
            )?;
            let kept: Vec<_> = (3..height)
                .filter(|&i| {
                    cell(&table, i, j) != &Data::Empty || cell(&table, i, j + 1) != &Data::Empty
                })
                .collect();
            if kept.len() != 501 {
                blocked.push((k, j));
                continue;
            }
            let axis = kept
                .iter()
                .map(|&i| scalar(&table, i, j))
                .collect::<Result<Vec<_>>>()?;
            let signal = kept
                .iter()
                .map(|&i| scalar(&table, i, j + 1))
                .collect::<Result<Vec<_>>>()?;
            check(
                baseline.get_or_insert_with(|| axis.clone()) == &axis,
                "Changed Raman shift scale",
            )?;
            grouped.add(
                &axis,
                signal,
                vec![
                    format!("{name}_c{}", j + 2),
                    name.clone(),
                    (j + 2).to_string(),
                    label(&table, 0, j + 1).to_owned(),
                    scalar(&table, 1, j + 1)?.to_string(),
                ],
                3..5,
            );
        }
    }
    check(
        blocked == [(5, 53), (7, 18), (7, 105), (9, 21), (9, 43)],
        "Changed list of incomplete or repeated axes",
    )?;
    let grids = grouped.grids();
    check(grids.counts() == [228], "Different Raman table coverage")?;
    grids.finish(
        "raman",
        false,
        &[
            "observation_id",
            "sheet",
            "source_column",
            "formulation",
            "ph",
        ],
        Some("ph"),
    )
}

pub(super) fn mxenes(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let raw = member(&mut archive, "Data/Raman/V2C.txt")?;
    let table = records(&raw, b'\t')?;
    let (head, rows) = csv_head(&table)?;
    for (col, name) in [
        (0, "cm-1"),
        (1, "V2C"),
        (2, "V2C-Rh"),
        (10, "cm-1"),
        (11, "Ti3C2-Rh"),
        (13, "cm-1"),
        (14, "Ti3C2"),
    ] {
        check(head.get(col) == Some(name), "Changed MXene Raman headers")?;
    }
    let mut grids = Grids::default();
    for (a, y, expected) in [
        (0, 1, None),
        (0, 2, Some("V2C-Rh.txt")),
        (10, 11, Some("Ti3C2-Rh.txt")),
        (13, 14, None),
    ] {
        let axis = rows
            .iter()
            .map(|row| number(csv_cell(row, a)?))
            .collect::<Result<Vec<_>>>()?;
        let signal = rows
            .iter()
            .map(|row| number(csv_cell(row, y)?))
            .collect::<Result<Vec<_>>>()?;
        if let Some(name) = expected {
            let pair = numeric_text(&member(&mut archive, &format!("Data/Raman/{name}"))?, None)?;
            check(
                pair.len() == axis.len()
                    && pair
                        .iter()
                        .zip(axis.iter().zip(&signal))
                        .all(|(row, (&x, &y))| row.as_slice() == [x, y]),
                "Individual MXene export differs",
            )?;
        }
        let label = csv_cell(head, y)?;
        let rhodium = if label.ends_with("-Rh") {
            "Rh"
        } else {
            "unmodified"
        };
        grids.push(
            &axis,
            signal,
            vec![format!("V2C.txt_c{}", y + 1), label.into(), rhodium.into()],
        );
    }
    for name in ["Ti3C2.txt", "Ti3C2 2.csv"] {
        let pair = numeric_text(
            &member(&mut archive, &format!("Data/Raman/{name}"))?,
            name.ends_with(".csv").then_some(','),
        )?;
        check(
            pair.iter().all(|row| row.len() == 2),
            "Invalid Ti3C2 Raman export",
        )?;
        grids.push(
            &numeric_col(&pair, 0)?,
            numeric_col(&pair, 1)?,
            vec![name.into(), "Ti3C2".into(), "unmodified".into()],
        );
    }
    check(grids.counts() == [3, 2, 1], "Different MXene series")?;
    grids.finish(
        "raman",
        true,
        &["observation_id", "material", "rhodium"],
        Some("rhodium"),
    )
}

pub(super) fn plastics(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let mut out = Vec::new();
    for (mode, bands, expected) in [("NIR", 151, 7502), ("LIF", 256, 7500)] {
        let folder = format!("/{mode}_DATA/");
        let members = names(&archive, |path| {
            path.contains(&folder) && path.ends_with(".xlsx")
        });
        check(members.len() == 30, "Missing plastic group")?;
        let mut block = Spectra::new((1..=bands).map(|k| k as f64).collect());
        let mut seen = HashSet::new();
        for name in members {
            let raw = member(&mut archive, &name)?;
            let table = first_sheet(&mut workbook(&raw)?)?;
            let (height, width) = dimensions(&table);
            let columns: Vec<_> = (0..width)
                .filter(|&j| (1..height).any(|i| cell(&table, i, j) != &Data::Empty))
                .collect();
            check(columns.len() == bands + 2, "Changed plastic channel count")?;
            check(
                label(&table, 0, columns[0]) == "塑料种类"
                    && label(&table, 0, columns[1]) == "颜色",
                "Changed plastic class headers",
            )?;
            for (j, &col) in columns[2..].iter().enumerate() {
                check(
                    label(&table, 0, col) == format!("通道{}", j + 1),
                    "Changed plastic channel label",
                )?;
            }
            let polymer = label(&table, 1, columns[0]);
            let colour = label(&table, 1, columns[1]);
            check(
                !polymer.is_empty()
                    && !colour.is_empty()
                    && name.contains(&format!("{polymer}_{colour}")),
                "Plastic label mismatch",
            )?;
            for i in 1..height {
                check(
                    label(&table, i, columns[0]) == polymer
                        && label(&table, i, columns[1]) == colour,
                    "Multiple labels in one plastics workbook",
                )?;
                let row = columns[2..]
                    .iter()
                    .map(|&col| scalar(&table, i, col))
                    .collect::<Result<Vec<_>>>()?;
                // The original table treats both signed zeros as the same numeric value.
                let key: Vec<_> = row
                    .iter()
                    .map(|&value| if value == 0.0 { 0 } else { value.to_bits() })
                    .collect();
                check(seen.insert(key), "Unexpected duplicate plastic spectrum")?;
                block.push(
                    row,
                    vec![
                        format!("{mode}_{polymer}_{colour}_{}", i + 1),
                        polymer.into(),
                        colour.into(),
                        (i + 1).to_string(),
                    ],
                );
            }
        }
        check(
            block.x.len() == expected,
            "Unexpected plastic observation count",
        )?;
        out.push(block.finish(
            mode.to_lowercase(),
            &["observation_id", "material", "colour", "source_row"],
            Some("material"),
        )?);
    }
    Ok(out)
}

pub(super) fn wood(files: &[BrowserFile]) -> Result<Vec<Block>> {
    // Sultan et al., Biomacromolecules (2026), Table 2, respectively whole wood and holocellulose.
    let acetyl = [
        ("Non-acetylated", ["0.44", "0.74"]),
        ("ND-acetylated", ["3.92", "1.85"]),
        ("SE-acetylated", ["4.54", "2.44"]),
        ("OD-acetylated", ["4.63", "3.57"]),
    ];
    const ROOT: &str = "Sultan_et_al_Biomacromolecules_Zenodo_Data_1_1/";
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let mut out = Vec::new();
    for (source, file, matrix) in [
        ("wood", "Wood ATR-FTIR", Some(0)),
        ("holocellulose", "Delignified wood ATR-FTIR", Some(1)),
        ("raman", "Mean Raman spectra", None),
    ] {
        let raw = member(&mut archive, &format!("{ROOT}{file}.xlsx"))?;
        let mut book = workbook(&raw)?;
        let mut grids = Grids::default();
        for name in book.sheet_names().to_vec() {
            let Some(code) = name.strip_suffix(" NLBC") else {
                continue;
            };
            let (region, treatment, heads, target) = match matrix {
                Some(index) => {
                    let mass = acetyl
                        .iter()
                        .find(|(key, _)| *key == code)
                        .ok_or_else(|| invalid("Unknown wood treatment"))?
                        .1[index];
                    (
                        source,
                        code,
                        ["Wavenumber (cm−1)", "Absorbance (a.u.)"],
                        mass,
                    )
                }
                None => {
                    let (region, treatment) = code
                        .split_once(' ')
                        .ok_or_else(|| invalid("Missing Raman region and treatment"))?;
                    check(
                        !region.is_empty() && !treatment.contains(' '),
                        "Invalid Raman region and treatment",
                    )?;
                    (
                        region,
                        treatment,
                        ["Raman shift (cm−1)", "Raman intensity (a.u.)"],
                        "",
                    )
                }
            };
            let table = sheet(&mut book, &name)?;
            let (height, width) = dimensions(&table);
            check(
                width == 2
                    && label(&table, 0, 0).replace('\u{a0}', " ") == heads[0]
                    && label(&table, 0, 1).replace('\u{a0}', " ") == heads[1],
                "Different wood header",
            )?;
            let axis = column(&table, 1..height, 0)?;
            grids.push(
                &axis,
                column(&table, 1..height, 1)?,
                vec![
                    format!("{region}_{treatment}"),
                    region.into(),
                    treatment.into(),
                    target.into(),
                ],
            );
        }
        for grid in grids.order {
            let name = format!("{source}_{}", grid.axis.len());
            out.push(grid.finish(
                name,
                &["observation_id", "region", "treatment", "acetyl_mmol_g"],
                Some("acetyl_mmol_g"),
            )?);
        }
    }
    check(
        out.iter().map(|block| block.x.len()).eq([4, 4, 8, 4]),
        "Changed wood coverage",
    )?;
    Ok(out)
}

pub(super) fn palladium(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 2)?;
    let mut out = Vec::new();
    for (file, (name, method, columns)) in files.iter().zip([
        ("dep", "deposition_precipitation", 13),
        ("photo", "photodeposition", 16),
    ]) {
        let table = numeric_text(&file.bytes, None)?;
        check(
            table.len() == 7466 && table.iter().all(|row| row.len() == columns + 1),
            "Unexpected catalyst file",
        )?;
        let mut block = Spectra::new(numeric_col(&table, 0)?);
        for i in 1..=columns {
            block.push(
                numeric_col(&table, i)?,
                vec![
                    format!("Pd_{name}_c{}", i + 1),
                    format!("Pd_{name}"),
                    method.into(),
                    (i + 1).to_string(),
                ],
            );
        }
        out.push(block.finish(
            name,
            &[
                "observation_id",
                "sample_id",
                "preparation",
                "source_column",
            ],
            Some("preparation"),
        )?);
    }
    Ok(out)
}

pub(super) fn epfl(files: &[BrowserFile]) -> Result<Vec<Block>> {
    use serde_json::Value;
    count(files, 3)?;
    let axis = (650..=4000).rev().map(f64::from).collect::<Vec<_>>();
    let mut block = Spectra::new(axis);
    let mut roots = HashSet::new();
    for file in files {
        let mut archive = zip(file)?;
        let json = names(&archive, |name| name.ends_with(".json"));
        check(json.len() == 1, "Expected one EPFL sample file")?;
        let root = json[0].split('/').next().unwrap_or_default();
        check(
            matches!(root, "2" | "3" | "5") && roots.insert(root.to_owned()),
            "Unverified or duplicate EPFL reference",
        )?;
        let spec: Value =
            serde_json::from_slice(&member(&mut archive, &json[0])?).map_err(invalid)?;
        let ir = spec["spectra"]["ir"]
            .as_array()
            .ok_or_else(|| invalid("Missing EPFL infrared entry"))?;
        check(ir.len() == 1, "Expected one EPFL infrared entry")?;
        let filename = ir[0]["jcamp"]["filename"]
            .as_str()
            .ok_or_else(|| invalid("Missing EPFL JCAMP filename"))?;
        let name = format!("{root}/{filename}");
        let data = member(&mut archive, &name)?;
        for expected in [
            "##OWNER= LNB",
            "##YUNITS= TRANSMITTANCE",
            "##SPECTROMETER/DATA SYSTEM= PERKIN-ELMER Spectrum Two IR",
        ] {
            check(
                data.windows(expected.len())
                    .any(|window| window == expected.as_bytes()),
                "Unexpected EPFL infrared source",
            )?;
        }
        let mut records = nirs4all_formats::open_bytes("sample.dx", &data).map_err(invalid)?;
        check(records.len() == 1, "Expected one JCAMP-DX spectrum")?;
        let signal = records[0]
            .signals
            .remove("signal")
            .ok_or_else(|| invalid("Missing JCAMP-DX signal"))?;
        check(
            signal.is_1d() && signal.axis.values == block.axis,
            "Unexpected EPFL infrared grid",
        )?;
        let formula = spec["general"]["mf"]
            .as_str()
            .ok_or_else(|| invalid("Missing EPFL formula"))?;
        let mass = &spec["general"]["mw"];
        let mass = mass
            .as_f64()
            .or_else(|| mass.as_str()?.parse().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(|| invalid("Missing EPFL molecular mass"))?;
        block.push(
            signal.values,
            vec![
                name,
                format!("epfl_{root}"),
                formula.into(),
                mass.to_string(),
            ],
        );
    }
    Ok(vec![block.finish(
        "ir",
        &["observation_id", "sample_id", "formula", "molar_mass_g_mol"],
        Some("molar_mass_g_mol"),
    )?])
}

fn frame<'a>(data: &'a [u8], offset: &mut usize) -> Result<&'a [u8]> {
    let header = data
        .get(*offset..)
        .and_then(|tail| tail.get(..5))
        .ok_or_else(|| invalid("Truncated OPJ frame"))?;
    let size = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
    let start = *offset + 5;
    let end = start
        .checked_add(size)
        .ok_or_else(|| invalid("Invalid OPJ frame size"))?;
    check(
        header[4] == b'\n' && end <= data.len() && (size == 0 || data.get(end) == Some(&b'\n')),
        "Invalid OPJ frame",
    )?;
    *offset = end + usize::from(size != 0);
    Ok(&data[start..end])
}

pub(super) fn rhenium(files: &[BrowserFile]) -> Result<Vec<Block>> {
    count(files, 1)?;
    let mut archive = zip(&files[0])?;
    let data = member(
        &mut archive,
        "Origin_files/Publication quality alloys_5.OPJ",
    )?;
    check(
        digest(&data) == "6ca583d259eb9048cb4bc1bea0e227fabab6e43259b4e66c166b693616fe4400",
        "Different Origin project",
    )?;
    let mut offset = data
        .iter()
        .position(|&value| value == b'\n')
        .ok_or_else(|| invalid("Missing Origin header"))?
        + 1;
    frame(&data, &mut offset)?;
    frame(&data, &mut offset)?;
    let mut columns = HashMap::new();
    for number in 1..=35u8 {
        let head = frame(&data, &mut offset)?;
        let body = frame(&data, &mut offset)?;
        frame(&data, &mut offset)?;
        if number < 25 || number == 29 {
            continue;
        }
        check(
            head.len() > 88 && body.len() % 10 == 0,
            "Invalid OPJ column",
        )?;
        let key = text(
            head[88..]
                .split(|&byte| byte == 0)
                .next()
                .unwrap_or_default(),
        )?;
        let length = u32::from_le_bytes(head[33..37].try_into().unwrap()) as usize;
        let skip = usize::from(key.starts_with("Book9_"));
        check(
            length == 1010 + skip && body.len() / 10 >= length,
            "Invalid OPJ column length",
        )?;
        let mut values = Vec::new();
        for (index, item) in body.as_chunks::<10>().0.iter().enumerate() {
            let kind = u16::from_le_bytes(item[..2].try_into().unwrap());
            let value = f64::from_le_bytes(item[2..].try_into().unwrap());
            check(
                if index < skip {
                    kind == 1
                } else {
                    kind == 0 && (index < length || value == -1.23456789e-300)
                },
                "Invalid OPJ text header or column padding",
            )?;
            if (skip..length).contains(&index) {
                values.push(value);
            }
        }
        columns.insert(number, (key, values));
    }
    let mut grids = Grids::default();
    // The pinned worksheet metadata names each Y column's corresponding X column.
    for (book, mut offset, labels, geometry) in [
        ("Book9", 634526, &["Alloy", "ReSe2"][..], "out_of_plane"),
        (
            "Book10",
            585815,
            &["Alloy", "ReSe2", "ReS2"][..],
            "in_plane",
        ),
    ] {
        for &label in labels {
            let xinfo = frame(&data, &mut offset)?;
            let comment = frame(&data, &mut offset)?;
            let yinfo = frame(&data, &mut offset)?;
            frame(&data, &mut offset)?;
            check(
                text(comment)?.trim_matches(['\r', '\n', '\0']) == label,
                "Changed OPJ column label",
            )?;
            check(
                xinfo.len() > 18
                    && yinfo.len() > 35
                    && xinfo[17] == 3
                    && yinfo[17] == 0
                    && yinfo[35] == xinfo[4],
                "Missing OPJ axis link",
            )?;
            let (xkey, axis) = columns
                .get(&xinfo[4])
                .ok_or_else(|| invalid("Missing OPJ X column"))?;
            let (ykey, signal) = columns
                .get(&yinfo[4])
                .ok_or_else(|| invalid("Missing OPJ Y column"))?;
            check(
                *xkey == format!("{book}_{}", char::from(xinfo[18]))
                    && *ykey == format!("{book}_{}", char::from(yinfo[18])),
                "Ambiguous OPJ column key",
            )?;
            grids.push(
                axis,
                signal.clone(),
                vec![
                    (*ykey).into(),
                    (*xkey).into(),
                    label.into(),
                    geometry.into(),
                ],
            );
        }
    }
    check(grids.counts() == [1, 1, 3], "Changed rhenium Raman axes")?;
    grids.finish(
        "raman",
        true,
        &["observation_id", "axis_column", "material", "geometry"],
        Some("material"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_frames_reject_malformed_terminators() {
        let mut offset = 0;
        assert_eq!(frame(b"\x02\0\0\0\nAB\n", &mut offset).unwrap(), b"AB");
        assert_eq!(offset, 8);
        assert!(frame(b"\x02\0\0\0\nAB", &mut 0).is_err());
    }

    #[test]
    fn ambiguous_duplicate_labels_exclude_the_whole_equivalence_class() {
        let mut rows = ReviewedDuplicates::default();
        rows.add(&[1., 2.], vec![3., 4.], vec!["a".into(), "ok".into()], 1..2);
        rows.add(
            &[1., 2.],
            vec![3., 4.],
            vec!["b".into(), "conflict".into()],
            1..2,
        );
        rows.add(&[1., 2.], vec![5., 6.], vec!["c".into(), "ok".into()], 1..2);
        rows.add(&[1., 2.], vec![5., 6.], vec!["d".into(), "ok".into()], 1..2);
        let grids = rows.grids();
        assert_eq!(grids.counts(), [1]);
        assert_eq!(grids.order[0].labels[0][0], "c");
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use nirs4all_formats::{read_arrays, ArrayValues, FileArray};

pub(super) fn bones(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(files[0].bytes.as_slice());
    let mut records = csv.records();
    let mut metadata: Vec<Column> = vec![];
    for _ in 0..8 {
        let row = records
            .next()
            .ok_or_else(|| invalid("Missing bone metadata"))?
            .map_err(invalid)?;
        let name = match &row[0] {
            "sample" => "sample_id",
            "bone type" => "bone_type",
            s => s,
        };
        metadata.push((name.into(), row.iter().skip(1).map(String::from).collect()));
    }
    let mut ids = vec![];
    let mut labels = HashMap::new();
    for (i, sample) in metadata[0].1.iter().enumerate() {
        let get = |j: usize| metadata[j].1[i].as_str();
        if sample.split('_').next() != Some(get(5)) || get(1) != "a.u." {
            return Err(invalid("Invalid bone identity"));
        }
        let traits = (get(6), get(7), get(4));
        if labels.insert(get(5), traits).is_some_and(|x| x != traits) {
            return Err(invalid("Conflicting animal metadata"));
        }
        ids.push(format!("{}_{sample}", get(2)));
    }
    let mut x = vec![vec![]; ids.len()];
    let mut axis = vec![];
    for row in records {
        let row = row.map_err(invalid)?;
        axis.push(number(&row[0])?);
        for (dst, v) in x.iter_mut().zip(row.iter().skip(1)) {
            dst.push(number(v)?)
        }
    }
    metadata.push(("observation_id".into(), ids));
    Ok(vec![block("bones", axis, x, metadata)?])
}

pub(super) fn urine(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let files = archive(&files[0])?;
    let mut refs = HashMap::new();
    for f in files.iter().filter(|f| f.name.ends_with(".xlsx")) {
        let t = worksheet(&mut book(f)?, 0)?;
        let (n, w) = count(&t)?;
        let ranges: &[(u32, Option<u32>, Option<u32>)] = match w {
            4 => &[(0, Some(3), None)],
            3 => &[],
            11 => &[(6, None, Some(10))],
            14 => &[(0, Some(3), Some(5)), (8, Some(10), Some(13))],
            _ => return Err(invalid(format!("Unexpected spiking sheet width {w}"))),
        };
        for &(start, b, g) in ranges {
            for r in 0..n {
                let key = label(cell(&t, r, start));
                let key = key.trim();
                if key.is_empty() {
                    continue;
                }
                let value = |c: Option<u32>| c.map(|i| label(cell(&t, r, i))).unwrap_or_default();
                if refs.insert(key.to_owned(), (value(b), value(g))).is_some() {
                    return Err(invalid("Duplicate spike reference"));
                }
            }
        }
    }
    let ppm = regex::Regex::new(r"_(\d+)ppm_").map_err(invalid)?;
    let (mut axis, mut x, mut labels) = (vec![], vec![], vec![]);
    for file in files
        .iter()
        .filter(|f| f.name.to_lowercase().ends_with(".csv"))
    {
        let key = stem(&file.name)?;
        let group = file
            .name
            .rsplit('/')
            .nth(1)
            .ok_or_else(|| invalid("Missing spike group"))?;
        let (mut b, mut g) = refs.remove(key).unwrap_or_default();
        if let Some(known) = ppm.captures(key) {
            if group == "Ur_BSA_A4 Repeat" {
                b = known[1].into()
            }
            let value = number(&known[1])?;
            if ![&b, &g].iter().any(|s| s.parse::<f64>() == Ok(value)) {
                b.clear();
                g.clear()
            }
        }
        let mut a = vec![];
        let mut y = vec![];
        for line in std::str::from_utf8(&file.bytes)
            .map_err(invalid)?
            .lines()
            .skip(2)
            .filter(|s| !s.trim().is_empty())
        {
            let (u, v) = line
                .split_once(',')
                .ok_or_else(|| invalid("Invalid urine pair"))?;
            a.push(number(u)?);
            y.push(number(v)?);
        }
        if !axis.is_empty() && axis != a {
            return Err(invalid("Different urine grid"));
        }
        axis = a;
        x.push(y);
        labels.push(vec![key.into(), group.into(), b, g]);
    }
    Ok(vec![block(
        "urine",
        axis,
        x,
        cols(
            &["observation_id", "sample_id", "bsa_ppm", "glucose_ppm"],
            labels,
        )?,
    )?])
}

fn mat(file: &BrowserFile) -> Result<Vec<FileArray>> {
    Ok(read_arrays(Path::new(&file.name), &file.bytes, 256 << 20)
        .map_err(invalid)?
        .arrays)
}
fn take(arrays: &mut Vec<FileArray>, key: &str) -> Result<ArrayValues> {
    let i = arrays
        .iter()
        .position(|a| a.name == key)
        .ok_or_else(|| invalid(format!("Missing MAT array {key}")))?;
    arrays.remove(i).values.map_err(invalid)
}
fn numbers(array: ArrayValues) -> Result<Vec<f64>> {
    match array {
        ArrayValues::Numbers(n) => Ok(n.values),
        _ => Err(invalid("Expected numeric matrix")),
    }
}
pub(super) fn nutrients(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut axis = vec![];
    let mut x = vec![];
    let mut labels: Vec<Vec<String>> = vec![];
    let mut seen = HashMap::new();
    for file in archive(&files[0])?
        .iter()
        .filter(|f| f.name.contains("/Raman_Raw_SpectraData/") && f.name.ends_with("_overtime.mat"))
    {
        let mut arrays = mat(file)?;
        let a = numbers(take(&mut arrays, "wavenumbersS")?)?;
        if a.is_empty() || (!axis.is_empty() && a != axis) {
            return Err(invalid("Inconsistent nutrient axes"));
        }
        axis = a;
        for array in arrays {
            let key = array.name;
            let (treatment, time) = key
                .split_once('_')
                .ok_or_else(|| invalid("Missing cell treatment"))?;
            let values = numbers(array.values.map_err(invalid)?)?;
            if values.len() % axis.len() != 0 {
                return Err(invalid("Invalid cell matrix width"));
            }
            for (i, row) in values.chunks(axis.len()).enumerate() {
                let code = format!("{key}_r{}", i + 1);
                let fingerprint = row.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                let j = *seen.entry(fingerprint).or_insert_with(|| {
                    labels.push(vec![
                        code.clone(),
                        key.clone(),
                        treatment.into(),
                        time.into(),
                        String::new(),
                    ]);
                    x.push(row.to_vec());
                    x.len() - 1
                });
                let entry = &mut labels[j];
                if entry[2] != treatment {
                    return Err(invalid("Repeated vector across media"));
                }
                if entry[3] != time {
                    entry[3].clear();
                    entry[1] = format!("{treatment}_ambiguous")
                }
                if !entry[4].is_empty() {
                    entry[4].push_str(" | ")
                }
                entry[4].push_str(&code);
            }
        }
    }
    Ok(vec![block(
        "cytoplasm",
        axis,
        x,
        cols(
            &[
                "observation_id",
                "sample_id",
                "treatment",
                "minutes",
                "origins",
            ],
            labels,
        )?,
    )?])
}
pub(super) fn immune(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut out: Vec<Block> = vec![];
    for (file, (name, width)) in files
        .iter()
        .zip([("processed", 1397), ("calibrated_overlap", 1401)])
    {
        let mut arrays = mat(file)?;
        let axis = numbers(take(&mut arrays, "wavenumber")?)?;
        let treatment = match take(&mut arrays, "treatment")? {
            ArrayValues::Texts(v) => v
                .into_iter()
                .map(|s| s.trim().to_owned())
                .collect::<Vec<_>>(),
            _ => return Err(invalid("Invalid immune treatment")),
        };
        if treatment.len() != 219
            || treatment.iter().any(|s| s != "PHA" && s != "U")
            || axis.iter().copied().ne((404..=1800).map(f64::from))
        {
            return Err(invalid("Unexpected immune treatment or axis"));
        }
        if !out.is_empty() && out[0].metadata[1].1 != treatment {
            return Err(invalid("Immune treatment order differs"));
        }
        // The two pinned releases were aligned at offset four by the reference
        // overlap audit. Do not extrapolate the four unreported shifts.
        let matrix = numbers(take(&mut arrays, "spectra")?)?;
        if matrix.len() != 219 * width {
            return Err(invalid("Invalid immune matrix"));
        }
        let x = matrix
            .chunks_exact(width)
            .map(|row| row[width - 1397..].to_vec())
            .collect();
        let ids = (1..=219).map(|n| format!("processed_{n}")).collect();
        out.push(block(
            name,
            axis,
            x,
            vec![
                ("observation_id".into(), ids),
                ("treatment".into(), treatment),
            ],
        )?);
    }
    Ok(out)
}

pub(super) fn serum(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let n = files.len();
    let mut raw: HashMap<_, _> = archive(&files[n - 1])?
        .into_iter()
        .map(|f| (f.name, f.bytes))
        .collect();
    let mut csv = csv::Reader::from_reader(files[n - 2].bytes.as_slice());
    let expected = csv
        .headers()
        .map_err(invalid)?
        .iter()
        .skip(4)
        .map(number)
        .collect::<Result<Vec<_>>>()?;
    let mut digests = HashSet::new();
    let (mut axis, mut x, mut labels) = (vec![], vec![], vec![]);
    for row in csv.records() {
        let row = row.map_err(invalid)?;
        let (date, batch, kind, code) = (&row[0], &row[1], &row[2], &row[3]);
        let key = format!("{date}_batch-{batch}_{kind}_{code}");
        let bytes = raw
            .remove(&format!("{key}.txt"))
            .ok_or_else(|| invalid("Serum key mismatch"))?;
        digests.insert(crate::hash::sha256_hex_bytes(&bytes));
        let mut grid = vec![];
        let mut values = vec![];
        for line in std::str::from_utf8(&bytes)
            .map_err(invalid)?
            .lines()
            .filter(|s| !s.trim().is_empty())
        {
            let mut parts = line.split_whitespace();
            grid.push(number(parts.next().unwrap_or_default())?);
            values.push(number(parts.next().unwrap_or_default())?);
        }
        if grid.len() != expected.len() || (!axis.is_empty() && axis != grid) {
            return Err(invalid("Serum axis mismatch"));
        }
        for (i, v) in values.iter().enumerate() {
            if (grid[i] - expected[i]).abs() > 0.050001
                || (*v - number(&row[i + 4])?).abs() > 0.500001
            {
                return Err(invalid("Serum export disagrees with original"));
            }
        }
        axis = grid;
        x.push(values);
        labels.push(vec![
            key,
            format!("{kind}_{code}"),
            kind.into(),
            format!("day_{date}"),
            batch.into(),
        ]);
    }
    if !raw.is_empty()
        || files[..n - 2]
            .iter()
            .any(|f| !digests.contains(&crate::hash::sha256_hex_bytes(&f.bytes)))
    {
        return Err(invalid("Unaccounted serum measurements"));
    }
    Ok(vec![block(
        "sers",
        axis,
        x,
        cols(
            &[
                "observation_id",
                "sample_id",
                "cohort",
                "acquisition",
                "substrate",
            ],
            labels,
        )?,
    )?])
}

pub(super) fn ev(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let re = regex::Regex::new(r"^(HEPG2|HEK293|EPI|PBS)( EV 60 deg)?_0?([123])(?:_.*)?$")
        .map_err(invalid)?;
    let mut out = vec![];
    for mode in ["atr", "absorbance"] {
        let (mut axis, mut x, mut rows) = (vec![], vec![], vec![]);
        for file in files {
            let key = stem(&file.name)?;
            let c = re.captures(key).ok_or_else(|| invalid("Unknown EV name"))?;
            if (&c[1] == "PBS") != (mode == "absorbance") {
                continue;
            }
            let mut records =
                nirs4all_formats::open_bytes("sample.0", &file.bytes).map_err(invalid)?;
            let [record] = records.as_mut_slice() else {
                return Err(invalid("Expected one OPUS record"));
            };
            let signal = record
                .signals
                .remove(mode)
                .ok_or_else(|| invalid("Missing OPUS signal"))?;
            if !axis.is_empty() && signal.axis.values != axis {
                return Err(invalid("Incompatible EV axes"));
            }
            axis = signal.axis.values;
            x.push(signal.values);
            rows.push(vec![
                key.into(),
                c[1].into(),
                if c.get(2).is_some() {
                    "60".into()
                } else {
                    "".into()
                },
                format!("rep_{}", &c[3]),
            ]);
        }
        out.push(block(
            mode,
            axis,
            x,
            cols(
                &[
                    "observation_id",
                    "source_group",
                    "tagged_temperature",
                    "read_code",
                ],
                rows,
            )?,
        )?);
    }
    Ok(out)
}

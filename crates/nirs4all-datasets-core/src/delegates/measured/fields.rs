// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use csv::{ReaderBuilder, StringRecord};
use std::collections::BTreeMap;

pub(super) fn wheat(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let t = worksheet(&mut book(&files[1])?, 0)?;
    let (n, w) = count(&t)?;
    let mut labels = vec![];
    let mut x = vec![];
    for c in 1..w {
        let key = label(cell(&t, 1, c));
        let field = label(cell(&t, 2, c));
        let reading = label(cell(&t, 3, c));
        let treatment = reading
            .rsplit_once('_')
            .ok_or_else(|| invalid("Invalid wheat reading"))?
            .0
            .to_owned();
        labels.push(vec![
            key.clone(),
            format!("{treatment}-{field}"),
            key,
            field,
            reading,
            treatment.clone(),
            label(cell(&t, 0, 0)),
            treatment,
        ]);
        x.push(values(&t, 4..n, c)?);
    }
    Ok(vec![block(
        "leaf",
        values(&t, 4..n, 0)?,
        x,
        cols(
            &[
                "observation_id",
                "sample_id",
                "log_number",
                "field_block",
                "reading",
                "treatment",
                "campaign",
                "nutrient_treatment",
            ],
            labels,
        )?,
    )?])
}

pub(super) fn tomato(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut lookup = HashMap::new();
    let mut trays = HashMap::new();
    let key = |r: &StringRecord| [0, 2, 4, 5].map(|i| r[i].to_owned());
    for row in ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(files[0].bytes.as_slice())
        .records()
    {
        let r = row.map_err(invalid)?;
        if trays
            .insert((r[4].to_string(), r[5].to_string()), r[3].to_string())
            .is_some_and(|t| t != r[3])
        {
            return Err(invalid("Ambiguous tomato tray"));
        }
        let value = match &r[10] {
            "" | "NaN" => String::new(),
            v => {
                let q = number(&v.replace(',', "."))?;
                if !(0.0..=1.0).contains(&q) {
                    return Err(invalid("Invalid quantum yield"));
                }
                q.to_string()
            }
        };
        if lookup.insert(key(&r), value).is_some() {
            return Err(invalid("Duplicate fluorescence acquisition"));
        }
    }
    let mut csv = ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(files[1].bytes.as_slice());
    let parse = |s: &str| number(&s.replace(',', "."));
    let axis = csv
        .headers()
        .map_err(invalid)?
        .iter()
        .skip(6)
        .map(parse)
        .collect::<Result<_>>()?;
    let mut labels = vec![];
    let mut x = vec![];
    let (mut paired, mut known) = (0, 0);
    for row in csv.records() {
        let r = row.map_err(invalid)?;
        let tray = trays
            .get(&(r[4].to_owned(), r[5].to_owned()))
            .ok_or_else(|| invalid("Unknown tomato position"))?;
        if &r[3].replace("Sly_", "Tray_") != tray {
            return Err(invalid("Incompatible tomato tray assignments"));
        }
        let mut fields = r.iter().take(6).map(String::from).collect::<Vec<_>>();
        let value = lookup.remove(&key(&r));
        paired += usize::from(value.is_some());
        known += usize::from(value.as_ref().is_some_and(|v| !v.is_empty()));
        fields.extend([
            tray.clone(),
            format!("{}-{}-{}", &r[4], &r[0], &r[2]),
            r[4].into(),
            value.unwrap_or_default(),
        ]);
        labels.push(fields);
        x.push(r.iter().skip(6).map(parse).collect::<Result<_>>()?);
    }
    if (paired, known) != (9826, 9451) {
        return Err(invalid("Unexpected tomato fluorescence coverage"));
    }
    Ok(vec![block(
        "canopy",
        axis,
        x,
        cols(
            &[
                "date",
                "clock",
                "round_order",
                "tray",
                "plant",
                "position",
                "fluorescence_tray",
                "observation_id",
                "sample_id",
                "qy_max",
            ],
            labels,
        )?,
    )?])
}

pub(super) fn locust(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut out = vec![];
    for (offset, title, start) in [(0, "phase", 5), (2, "transition", 7)] {
        let mut tables = Vec::new();
        for file in &files[offset..offset + 2] {
            let mut csv = csv::Reader::from_reader(file.bytes.as_slice());
            let axis = csv
                .headers()
                .map_err(invalid)?
                .iter()
                .skip(start)
                .map(number)
                .collect::<Result<Vec<_>>>()?;
            let rows = csv
                .records()
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(invalid)?;
            tables.push((axis, rows));
        }
        let (raw_axis, raw) = tables.remove(0);
        let (pp_axis, pp) = tables.remove(0);
        let mut paired = HashMap::new();
        for row in pp {
            if paired.insert(row[0].to_owned(), row).is_some() {
                return Err(invalid("Duplicate processed locust label"));
            }
        }
        let mut labels = vec![];
        let mut a = vec![];
        let mut b = vec![];
        for row in raw {
            let processed = paired
                .remove(&row[0])
                .ok_or_else(|| invalid("Unpaired locust label"))?;
            if (1..start).any(|i| !(offset == 2 && i == 3) && row[i] != processed[i]) {
                return Err(invalid("Inconsistent locust traits"));
            }
            let mut label = row.iter().take(start).map(String::from).collect::<Vec<_>>();
            if offset == 2 {
                label.push(processed[3].to_string())
            }
            labels.push(label);
            a.push(row.iter().skip(start).map(number).collect::<Result<_>>()?);
            b.push(
                processed
                    .iter()
                    .skip(start)
                    .map(number)
                    .collect::<Result<_>>()?,
            );
        }
        if !paired.is_empty() {
            return Err(invalid("Extra processed locust labels"));
        }
        let meta = cols(
            if offset == 0 {
                &["observation_id", "sample_id", "Sex", "Env", "Age"]
            } else {
                &[
                    "observation_id",
                    "sample_id",
                    "Cond",
                    "Rep",
                    "ED",
                    "ED1",
                    "ED2",
                    "Env",
                ]
            },
            labels,
        )?;
        out.push(block(&format!("{title}_raw"), raw_axis, a, meta.clone())?);
        out.push(block(&format!("{title}_processed"), pp_axis, b, meta)?);
    }
    Ok(out)
}

pub(super) fn rocks(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let assay = book(&files[2])?
        .worksheet_range("Sheet1")
        .map_err(invalid)?;
    let mut reference = HashMap::<(String, String), HashSet<u64>>::new();
    for (col, start, end) in [(1, 18, 23), (25, 40, 43), (45, 60, 63), (64, 81, 84)] {
        for r in 5..22 {
            let key = label(cell(&assay, r, col));
            if key.trim().is_empty() {
                continue;
            }
            for c in start..end {
                let field = label(cell(&assay, 3, c)).to_lowercase();
                let value = numeric(cell(&assay, r, c))?;
                if value.is_finite() {
                    reference
                        .entry((key.trim().into(), field))
                        .or_default()
                        .insert(value.to_bits());
                }
            }
        }
    }
    let mut spectra = book(&files[1])?;
    let (mut axis, mut x, mut rows) = (vec![], vec![], vec![]);
    let fields = [
        "observation_id",
        "sample_id",
        "site",
        "preparation",
        "illite",
        "smectite",
        "kaolinite",
        "chlorite",
        "vermiculite",
    ];
    for sheet in spectra.sheet_names() {
        let t = spectra.worksheet_range(&sheet).map_err(invalid)?;
        let (n, w) = count(&t)?;
        let a = values(&t, 1..n, 0)?;
        if !axis.is_empty() && axis != a {
            return Err(invalid("Inconsistent rock axes"));
        }
        axis = a;
        let site = sheet.split(" <").next().unwrap().trim_end_matches(" bulk");
        let fraction = if sheet.ends_with("bulk") {
            "bulk"
        } else {
            "under_2_um"
        };
        for c in 1..w {
            let key = label(cell(&t, 0, c)).trim().to_owned();
            let mut row = vec![
                format!("{key}_{fraction}"),
                key.clone(),
                site.into(),
                fraction.into(),
            ];
            for f in &fields[4..] {
                let found = reference
                    .get(&(key.clone(), f.to_string()))
                    .filter(|set| set.len() == 1)
                    .and_then(|set| set.iter().next());
                row.push(
                    found
                        .map(|v| f64::from_bits(*v).to_string())
                        .unwrap_or_default(),
                );
            }
            x.push(values(&t, 1..n, c)?);
            rows.push(row);
        }
    }
    Ok(vec![block("rocks", axis, x, cols(&fields, rows)?)?])
}

fn pangaea(file: &BrowserFile) -> Result<csv::Reader<&[u8]>> {
    let start = file
        .bytes
        .windows(3)
        .position(|w| w == b"*/\n")
        .ok_or_else(|| invalid("Missing PANGAEA header boundary"))?
        + 3;
    Ok(ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(&file.bytes[start..]))
}
pub(super) fn lena(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let files = archive(&files[0])?;
    let mut plots = HashMap::new();
    let details = files
        .iter()
        .find(|f| f.name.ends_with("_plot-details.tab"))
        .ok_or_else(|| invalid("Missing Lena plots"))?;
    for row in pangaea(details)?.records() {
        let r = row.map_err(invalid)?;
        plots.entry(r[5].to_owned()).or_insert(r);
    }
    let (mut axis, mut x, mut rows) = (vec![], vec![], vec![]);
    for file in files
        .iter()
        .filter(|f| f.name.ends_with("_ind-hypersp.tab"))
    {
        let mut table = BTreeMap::<u32, BTreeMap<u32, f64>>::new();
        let mut context = None;
        for r in pangaea(file)?.records() {
            let r = r.map_err(invalid)?;
            let identity = (r[3].to_owned(), r[2].to_owned(), r[5].to_owned());
            if context.as_ref().is_some_and(|v| v != &identity) {
                return Err(invalid("Mixed Lena plot identity"));
            }
            context = Some(identity);
            if table
                .entry(r[4].parse().map_err(invalid)?)
                .or_default()
                .insert(
                    r[1].parse().map_err(invalid)?,
                    if r[8].is_empty() {
                        f64::NAN
                    } else {
                        number(&r[8])?
                    },
                )
                .is_some()
            {
                return Err(invalid("Duplicate measurement coordinate"));
            }
        }
        let (site, roi, date) = context.ok_or_else(|| invalid("Missing Lena observations"))?;
        let plot = plots.get(&site).ok_or_else(|| invalid("Unknown plot"))?;
        if table.len().to_string() != plot[6] {
            return Err(invalid("Unexpected Lena measurement count"));
        }
        let group = format!("{:.6}_{:.6}", number(&plot[1])?, number(&plot[2])?);
        for (key, spectrum) in table {
            let grid = spectrum.keys().copied().map(f64::from).collect::<Vec<_>>();
            if !axis.is_empty() && axis != grid {
                return Err(invalid("Incomplete Lena grid"));
            }
            axis = grid;
            let mut row = plot.iter().map(String::from).collect::<Vec<_>>();
            row.extend([
                roi.clone(),
                date.clone(),
                key.to_string(),
                format!("{site}_{key}"),
                group.clone(),
            ]);
            rows.push(row);
            x.push(spectrum.into_values().collect());
        }
    }
    Ok(vec![block(
        "reflectance",
        axis,
        x,
        cols(
            &[
                "plot_id",
                "latitude",
                "longitude",
                "elevation",
                "event",
                "site",
                "n_reported",
                "start_time",
                "end_time",
                "air_temperature",
                "roi",
                "date",
                "measurement",
                "observation_id",
                "sample_id",
            ],
            rows,
        )?,
    )?])
}

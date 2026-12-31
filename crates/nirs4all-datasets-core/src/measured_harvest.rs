// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original harvest measurements with lot, replicate and exposure keys.
use crate::browser::BrowserFile;
use crate::measured_simple::{file, invalid, number, require, sheet, strings, table, Projection};
use crate::{Error, Result};
use nirs4all_io_core::materialize::loaders::read_delimited_records;
use serde_json::Value;
use std::collections::HashMap;
type Row = Vec<String>;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "coffee_parchment_atr" | "garlic_raman_pls" | "specialty_roast_atr"
    )
}
pub(crate) fn project(id: &str, files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    match id {
        "coffee_parchment_atr" => parchment(files, d),
        "specialty_roast_atr" => roasted(files, d),
        "garlic_raman_pls" => garlic(files, d),
        _ => Err(Error::UnknownDataset(id.into())),
    }
}

fn garlic(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let f = file(files, "Raman spectra for PLS analysis.dat")?;
    let rows = read_delimited_records(&f.bytes, '\t', true, None).map_err(invalid)?;
    let (h, data) = table(&rows)?;
    require(
        h.len() == 361 && h[0].is_empty() && h[360] == "Hour" && data.len() == 25,
        "Unexpected garlic exposure table",
    )?;
    let mut codes = HashMap::new();
    for hour in (0..=8).step_by(2) {
        for n in 1..=5 {
            let code = if hour == 0 {
                format!("C.GAR_{n}")
            } else {
                format!("E.GAR.{hour}_{n}")
            };
            codes.insert(code, hour.to_string());
        }
    }
    let mut out = Projection::new(d, strings(&["sample_id", "clove_code", "Hour"]))?;
    out.add(d, "Garlic Raman spectra", &h[1..360], "", data, |r| {
        let key = &r[0];
        let time = codes
            .remove(key)
            .ok_or_else(|| invalid("Invalid garlic clove or duplicate"))?;
        require(
            number(&r[360])? == number(&time)?,
            "Incorrect garlic exposure time",
        )?;
        Ok((
            key.clone(),
            r[1..360].to_vec(),
            strings(&[key, key, &time, &time]),
        ))
    })?;
    out.finish()
}

fn column(rows: &[Row], col: usize) -> Row {
    rows.iter().map(|r| r[col].replace(',', ".")).collect()
}

fn parchment(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let mut out = Projection::new(
        d,
        strings(&[
            "sample_id",
            "native_label",
            "fraction",
            "postharvest",
            "sample_number",
            "replicate",
            "reading",
        ]),
    )?;
    let mut common = Vec::new();
    for material in ["Green", "Parchment"] {
        for process in ["Wet-processed", "Semi-dry-processed"] {
            let name = format!("{material}, {process}");
            let filename = format!(
                "{material} {}_ATR-FTIR spectra.xlsx",
                process.replace("dry-", "dry ")
            );
            let rows = sheet(file(files, &filename)?, Some(&name), Some((901, 28)))?;
            let (h, data) = table(&rows)?;
            let axis = column(data, 0);
            let grid = axis.iter().map(|v| number(v)).collect::<Result<Vec<_>>>()?;
            require(
                h[0] == "Wavenumber (cm^-1)"
                    && grid[0] == 648.556784
                    && grid[899] == 3999.433499
                    && grid
                        .windows(2)
                        .all(|p| (p[1] - p[0] - 3.7273375).abs() <= 6e-7),
                "Unexpected coffee grid",
            )?;
            if common.is_empty() {
                common = grid;
            } else {
                require(common == grid, "Inconsistent coffee spectra")?;
            }
            out.add(d, &name, &axis, "", 1..28, |i| {
                let lot = ((i - 1) / 3 + 1).to_string();
                let rep = ((i - 1) % 3 + 1).to_string();
                let sample = format!("{name}:{lot}");
                let id = format!("{sample}:{rep}");
                require(
                    h[i] == format!("{process}_{lot}.{rep}"),
                    "Unexpected coffee sample key",
                )?;
                let metadata = strings(&[
                    &sample, &h[i], material, process, &lot, &rep, &id, process, material,
                ]);
                Ok((id, column(data, i), metadata))
            })?;
        }
    }
    out.finish()
}

fn roasted(files: &[BrowserFile], d: &Value) -> Result<Vec<BrowserFile>> {
    let assays = sheet(
        file(files, "Initial moisture content and water activity.xlsx")?,
        Some("Initial moisture-water activity"),
        Some((28, 4)),
    )?;
    let (header, data) = table(&assays)?;
    require(
        header
            == &[
                "Sample",
                "Moisture content (% wet basis)",
                "Moisture content (% dry basis)",
                "Water activity",
            ],
        "Invalid roast assays",
    )?;
    let mut references = HashMap::new();
    // Assays and scans share lots. Individual replicates have no crosswalk.
    for block in data.as_chunks::<3>().0 {
        let key = block[0][0].clone();
        require(
            !key.is_empty() && block[1..].iter().all(|r| r[0].is_empty()),
            "Invalid roast lot key",
        )?;
        let mut sums = [0.; 3];
        for row in block {
            let wet = number(&row[1])?;
            let dry = number(&row[2])?;
            let activity = number(&row[3])?;
            require(
                wet > 0.
                    && wet < 100.
                    && (0.0..=1.0).contains(&activity)
                    && (dry - 100. * wet / (100. - wet)).abs() <= 1e-8 + 1e-5 * dry.abs(),
                "Inconsistent roast assay",
            )?;
            for (sum, value) in sums.iter_mut().zip([wet, dry, activity]) {
                *sum += value;
            }
        }
        require(
            references
                .insert(key, sums.map(|sum| (sum / 3.).to_string()))
                .is_none(),
            "Duplicate roast lot",
        )?;
    }
    let rows = sheet(
        file(files, "Infrared spectra of specialty Coffee.xlsx")?,
        None,
        Some((902, 30)),
    )?;
    let data = &rows[2..];
    let mut out = Projection::new(
        d,
        strings(&["sample_id", "sample_number", "repeat_number", "sieve_um"]),
    )?;
    let mut lot = String::new();
    out.add(d, "Roasted", &column(data, 0), "", 1..28, |i| {
        if !rows[0][i].is_empty() {
            lot.clone_from(&rows[0][i]);
        }
        let rep = &rows[1][i];
        require(
            lot == ((i - 1) / 3 + 1).to_string() && *rep == ((i - 1) % 3 + 1).to_string(),
            "Invalid coffee lot or replicate",
        )?;
        let reference = references
            .get(&lot)
            .ok_or_else(|| invalid("Missing roast assay"))?;
        let mut fields = strings(&[&format!("Roasted_{lot}"), &lot, rep, "250"]);
        fields.extend_from_slice(reference);
        Ok((format!("Roasted_{lot}_{rep}"), column(data, i), fields))
    })?;
    out.finish()
}

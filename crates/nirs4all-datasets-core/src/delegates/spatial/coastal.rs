// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::collections::{BTreeMap, HashMap};

use calamine::{Data, Reader};
use regex::Regex;

use super::*;

fn zeta(source: &BrowserFile) -> Result<HashMap<u32, f64>> {
    let mut zip = archive(&source.bytes)?;
    let names = member_names(&zip)?;
    let pattern = Regex::new(r"^ZetaPotential\.001 S([0-9]+)\.csv$").expect("SurPASS filename");
    let mut points = HashMap::new();
    for name in names {
        let Some(parts) = pattern.captures(&name) else {
            continue;
        };
        let code = parts[1].parse::<u32>().map_err(invalid)?;
        let bytes = member(&mut zip, &name)?;
        let rows = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(bytes.as_slice())
            .records()
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(invalid)?;
        validate(
            rows.len() == 24 && rows[16].get(0) == Some("EndHeader"),
            "Unexpected SurPASS record",
        )?;
        let meta: HashMap<_, _> = rows[..16]
            .iter()
            .filter_map(|row| row.get(0).zip(row.get(1)))
            .collect();
        let experiment = meta.get("Experiment").copied().unwrap_or_default();
        validate(
            meta.get("Software") == Some(&"SurPASS 3")
                && meta.get("FileType") == Some(&"Zeta potential vs pH")
                && experiment.trim().to_ascii_uppercase() == format!("SAMPLE {code}")
                && meta.get("FinalMeasurementState") == Some(&"Completed")
                && rows[15].iter().step_by(2).eq(["IsoElectricPoint", "-"])
                && rows[17].iter().skip(1).take(2).eq(["pH", "ZetaPotential"])
                && rows[18].iter().skip(1).take(2).eq(["-", "V"]),
            "Unexpected SurPASS experiment and units",
        )?;
        let point = finite(meta.get("IsoElectricPoint").copied().unwrap_or_default())?;
        let values = rows[19..]
            .iter()
            .map(|row| {
                Ok([
                    finite(row.get(1).unwrap_or_default())?,
                    finite(row.get(2).unwrap_or_default())?,
                ])
            })
            .collect::<Result<Vec<_>>>()?;
        validate(
            values.iter().any(|value| value[0] <= point)
                && values.iter().any(|value| value[0] >= point)
                && values.iter().any(|value| value[1] < 0.)
                && values.iter().any(|value| value[1] > 0.),
            "No observed SurPASS zero crossing",
        )?;
        let workbook = member(&mut zip, &format!("{}xlsx", &name[..name.len() - 3]))?;
        let metadata = calamine::Xlsx::new(Cursor::new(workbook))
            .map_err(invalid)?
            .worksheet_range("Metadata")
            .map_err(invalid)?;
        let mut keys = HashSet::new();
        let mut recorded_experiment = None;
        let mut recorded_point = None;
        for row in metadata.rows() {
            if let Some(Data::String(key)) = row.first() {
                validate(
                    keys.insert(key.as_str()),
                    "Duplicate SurPASS metadata field",
                )?;
                if key == "Experiment" {
                    recorded_experiment = row.get(1).map(Data::to_string);
                } else if key == "IsoElectricPoint" && row.get(2) == Some(&Data::String("-".into()))
                {
                    recorded_point = row.get(1).map(Data::to_string);
                }
            }
        }
        validate(
            recorded_experiment.as_deref().map(str::trim) == Some(experiment.trim())
                && (finite(recorded_point.as_deref().unwrap_or_default())? - point).abs() < 1e-12
                && points.insert(code, point).is_none(),
            "Inconsistent SurPASS CSV and workbook",
        )?;
    }
    let mut codes: Vec<_> = points.keys().copied().collect();
    codes.sort_unstable();
    validate(
        codes == [3, 5, 6, 7, 9, 10, 11, 13, 14, 16, 17, 21, 22, 23],
        "Unexpected SurPASS sample set",
    )?;
    Ok(points)
}

fn table(bytes: &[u8], comma: bool) -> Result<Vec<[f64; 2]>> {
    let mut values = Vec::new();
    for line in bytes.split(|&byte| byte == b'\n') {
        let line = line.split(|&byte| byte == b'#').next().unwrap_or_default();
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let line = std::str::from_utf8(line).map_err(invalid)?;
        let pair: Vec<_> = if comma {
            line.split(',').collect()
        } else {
            line.split_ascii_whitespace().collect()
        };
        validate(pair.len() == 2, "Expected two original spectral fields")?;
        values.push([finite(pair[0])?, finite(pair[1])?]);
    }
    Ok(values)
}

type Spectra = (Vec<f64>, BTreeMap<u32, Vec<f64>>);

fn raman<'a>(files: impl IntoIterator<Item = &'a BrowserFile>) -> Result<Spectra> {
    let pattern = Regex::new(r"^S_(\d+)_(\d+)\.txt$").expect("Raman filename");
    let mut spectra = BTreeMap::new();
    let mut axis = Vec::new();
    for file in files {
        let parts = pattern
            .captures(&file.name)
            .ok_or_else(|| invalid("Unexpected Raman filename"))?;
        let code: u32 = parts[1].parse().map_err(invalid)?;
        let header: String = file.bytes.iter().map(|&byte| char::from(byte)).collect();
        let title = format!("#Title=\tS_{code}");
        validate(
            header
                .lines()
                .filter(|line| line.starts_with("#Title="))
                .eq([title.as_str()])
                && [
                    "#Sample=\tRaman",
                    "#Instrument=\tLabRAM HR Evol",
                    "#Range (cm-¹)=\t400...4000",
                    "#Laser=\t785nm_Edge",
                ]
                .iter()
                .all(|expected| header.lines().any(|line| line == *expected))
                && header.matches("#Base:Fit Sub=").count() == 1
                && (1..=5).contains(&header.matches("#Filter:Polynom=").count()),
            "Unexpected Raman source identity or processing",
        )?;
        let raw = table(&file.bytes, false)?;
        validate(raw.len() == 6703, "Unexpected Raman grid width")?;
        if axis.is_empty() {
            validate(
                raw[0][0] == 400.447
                    && raw[6702][0] == 3999.82
                    && raw[2564][0] == 2100.14
                    && raw[2565][0] == 2100.14
                    && raw
                        .windows(2)
                        .enumerate()
                        .filter(|(_, row)| row[0][0] >= row[1][0])
                        .map(|(index, _)| index)
                        .eq([2564]),
                "Unexpected Raman window boundary",
            )?;
            axis = raw.iter().map(|row| row[0]).collect();
        }
        validate(
            raw.iter().map(|row| row[0]).eq(axis.iter().copied()),
            "Different Raman grids",
        )?;
        let values = raw
            .iter()
            .filter(|row| row[0] != 2100.14)
            .map(|row| row[1])
            .collect();
        validate(
            spectra.insert(code, values).is_none(),
            "Repeated Raman specimen",
        )?;
    }
    validate(
        spectra.keys().copied().eq(1..=23),
        "Unexpected Raman specimen set",
    )?;
    axis.retain(|&coordinate| coordinate != 2100.14);
    Ok((axis, spectra))
}

fn ftir(file: &BrowserFile) -> Result<Spectra> {
    let mut zip = archive(&file.bytes)?;
    let names = member_names(&zip)?;
    validate(
        zip.len() == 25 && names.len() == 25,
        "Unexpected FTIR archive inventory",
    )?;
    let pattern = Regex::new(r"^S(\d+)(?:\.[01])?\.dpt$").expect("FTIR filename");
    let mut spectra = BTreeMap::new();
    let mut axis = Vec::new();
    for name in names.iter().filter(|name| !name.contains("_ABS.")) {
        let parts = pattern
            .captures(name)
            .ok_or_else(|| invalid("Unexpected FTIR filename"))?;
        let code: u32 = parts[1].parse().map_err(invalid)?;
        let raw = table(&member(&mut zip, name)?, true)?;
        validate(raw.len() == 1681, "Unexpected FTIR spectrum width")?;
        if axis.is_empty() {
            validate(
                raw[0][0] == 3996.81833
                    && raw[1680][0] == 548.09989
                    && raw.windows(2).all(|pair| pair[0][0] > pair[1][0]),
                "Unexpected FTIR grid",
            )?;
            axis = raw.iter().map(|row| row[0]).collect();
        }
        validate(
            raw.iter().map(|row| row[0]).eq(axis.iter().copied()),
            "Different FTIR grids",
        )?;
        if code != 2 {
            let derived = name.replace(&format!("S{code}."), &format!("S{code}_ABS."));
            let paired = table(&member(&mut zip, &derived)?, true)?;
            validate(
                paired.len() == raw.len()
                    && paired.iter().zip(&raw).all(|(pair, original)| {
                        (pair[0] - original[0]).abs() <= 1.01e-5
                            && (pair[1] - 10_f64.powf(-original[1])).abs() <= 5.1e-6
                    }),
                "Unrecognized paired FTIR transformation",
            )?;
        }
        validate(
            spectra
                .insert(code, raw.into_iter().map(|row| row[1]).collect())
                .is_none(),
            "Repeated FTIR specimen",
        )?;
    }
    validate(
        spectra
            .keys()
            .copied()
            .eq([2, 3, 5, 6, 7, 9, 10, 11, 14, 16, 17, 21, 23]),
        "Unexpected FTIR specimen set",
    )?;
    Ok((axis, spectra))
}

pub(super) fn read(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut files = files
        .iter()
        .map(|file| (file.name.as_str(), file))
        .collect::<HashMap<_, _>>();
    validate(files.len() == 25, "Repeated coastal debris resource")?;
    let measurements = files
        .remove("raw data of zeta potential")
        .ok_or_else(|| invalid("Missing SurPASS archive"))?;
    let infrared = files
        .remove("FTIR.zip")
        .ok_or_else(|| invalid("Missing FTIR archive"))?;
    let points = zeta(measurements)?;
    [
        ("raman", raman(files.into_values())?),
        ("ftir", ftir(infrared)?),
    ]
    .into_iter()
    .map(|(name, (axis, spectra))| {
        let mut profiles = HashSet::new();
        let rows = spectra
            .into_iter()
            .map(|(code, x)| {
                let key = x
                    .iter()
                    .map(|&value| if value == 0. { 0 } else { value.to_bits() })
                    .collect::<Vec<_>>();
                validate(profiles.insert(key), "Duplicate coastal debris spectrum")?;
                Ok(Row {
                    x,
                    fields: vec![
                        format!("S{code}"),
                        format!("S{code}"),
                        points
                            .get(&code)
                            .map_or_else(String::new, ToString::to_string),
                    ],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        make_block(
            name,
            axis,
            rows,
            &["observation_id", "sample_id"],
            &["isoelectric_ph"],
        )
    })
    .collect()
}

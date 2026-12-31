// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use fitsio_pure::bintable::{parse_binary_table_columns, read_binary_column_physical};
use fitsio_pure::hdu::{parse_fits, Hdu, HduInfo};
use fitsio_pure::image::{read_physical, Blank, Region};
use fitsio_pure::value::Value;
use flate2::read::MultiGzDecoder;
use regex::Regex;

use super::*;

fn header<'a>(hdu: &'a Hdu, name: &str) -> Option<&'a Value> {
    hdu.cards
        .iter()
        .find(|card| card.keyword_str() == name)?
        .value
        .as_ref()
}

fn text<'a>(hdu: &'a Hdu, name: &str) -> Result<&'a str> {
    match header(hdu, name) {
        Some(Value::String(value)) => Ok(value.trim_end()),
        _ => Err(invalid(format!("Missing FITS string {name}"))),
    }
}

fn number(hdu: &Hdu, name: &str) -> Result<f64> {
    match header(hdu, name) {
        Some(Value::Float(value)) => Ok(*value),
        Some(Value::Integer(value)) => Ok(*value as f64),
        _ => Err(invalid(format!("Missing FITS number {name}"))),
    }
}

pub(super) fn stars(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut photometry = archive(&files[0].bytes)?;
    let names = member_names(&photometry)?;
    let mag = Regex::new(r"(?m)^V *=[ ]*([.0-9]+)").expect("photometric magnitude");
    let mut magnitudes = HashMap::new();
    for name in names
        .iter()
        .filter(|name| name.ends_with(".dat") && !name.contains("__MACOSX"))
    {
        let bytes = member(&mut photometry, name)?;
        let note = String::from_utf8_lossy(&bytes);
        let mut values = mag.captures_iter(&note);
        let found = values
            .next()
            .ok_or_else(|| invalid("Missing SpeX magnitude"))?;
        validate(
            values.next().is_none() && magnitudes.insert(stem(name), finite(&found[1])?).is_none(),
            "Ambiguous SpeX magnitude",
        )?;
    }
    validate(magnitudes.len() == 40, "Unexpected SpeX photometry count")?;

    let mut spectra = archive(&files[1].bytes)?;
    let mut names = member_names(&spectra)?
        .into_iter()
        .filter(|name| name.ends_with(".fits") && !name.contains("__MACOSX"))
        .collect::<Vec<_>>();
    names.sort();
    validate(names.len() == 75, "Unexpected SpeX FITS count")?;
    let mut grids = GridGroups::new();
    for name in names {
        let data = member(&mut spectra, &name)?;
        let fits = parse_fits(&data).map_err(invalid)?;
        let table = fits
            .hdus
            .get(1)
            .ok_or_else(|| invalid("Missing SpeX table HDU"))?;
        let HduInfo::BinaryTable { tfields, .. } = table.info else {
            return Err(invalid("Expected the SpeX binary table"));
        };
        let columns = parse_binary_table_columns(&table.cards, tfields).map_err(invalid)?;
        validate(
            columns.len() >= 4
                && columns
                    .iter()
                    .take(4)
                    .map(|column| column.name.as_deref())
                    .eq(["WAVELENGTH", "FLUX", "SIGMA", "NPTS"].map(Some))
                && text(table, "TUNIT1")? == "Angstrom",
            "Unexpected SpeX column names or units",
        )?;
        let axis = read_binary_column_physical(&data, table, 0)
            .map_err(invalid)?
            .into_iter()
            .map(|value| value / 10.)
            .collect();
        let flux = read_binary_column_physical(&data, table, 1).map_err(invalid)?;
        let points = read_binary_column_physical(&data, table, 3).map_err(invalid)?;
        validate(
            points.len() == flux.len(),
            "Unaligned SpeX flux and support counts",
        )?;
        let x = flux
            .into_iter()
            .zip(points)
            .map(|(value, count)| if count > 0. { value } else { f64::NAN })
            .collect();
        let id = stem(&name);
        let mut parts = id.split('_');
        let sample = parts.next().unwrap_or_default();
        let mode = parts.next().ok_or_else(|| invalid("Missing SpeX mode"))?;
        let magnitude = magnitudes
            .get(sample)
            .ok_or_else(|| invalid("Missing SpeX star magnitude"))?;
        grids.push(
            axis,
            Row {
                x,
                fields: vec![id.into(), sample.into(), mode.into(), magnitude.to_string()],
            },
        );
    }
    grids.blocks(
        "spex",
        &["observation_id", "sample_id", "mode"],
        &["v_magnitude"],
    )
}

pub(super) fn standards(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut spectra = Vec::new();
    let mut types = HashMap::new();
    let tabs = Regex::new(r"\t+").expect("MAGOSS table fields");
    for file in files {
        let mut archive = tar::Archive::new(MultiGzDecoder::new(file.bytes.as_slice()));
        let mut notes = None;
        let mut sources = Vec::new();
        for entry in archive.entries().map_err(invalid)? {
            let mut item = entry.map_err(invalid)?;
            let name = item.path().map_err(invalid)?.to_string_lossy().into_owned();
            let mut bytes = Vec::new();
            if name.ends_with(".txt") {
                item.read_to_end(&mut bytes).map_err(invalid)?;
                let content = String::from_utf8(bytes).map_err(invalid)?;
                validate(
                    notes.replace(content).is_none(),
                    "Repeated MAGOSS annotation table",
                )?;
            } else if name.ends_with(".fits") {
                item.read_to_end(&mut bytes).map_err(invalid)?;
                sources.push((name, bytes));
            }
        }
        let notes = notes.ok_or_else(|| invalid("Missing MAGOSS annotation table"))?;
        let prefix = file.name.split('-').next().unwrap_or(&file.name);
        for (name, bytes) in sources {
            let fits = parse_fits(&bytes).map_err(invalid)?;
            let image = fits
                .hdus
                .first()
                .ok_or_else(|| invalid("Missing MAGOSS primary spectrum"))?;
            let increment = number(image, "CDELT1")?;
            validate(
                matches!(&image.info, HduInfo::Primary { naxes, .. } if naxes.len() == 1)
                    && text(image, "CTYPE1")? == "LINEAR"
                    && number(image, "DC-FLAG")? == 0.
                    && text(image, "WAT1_001")?
                        .to_ascii_lowercase()
                        .contains("angstrom")
                    && number(image, "CD1_1")? == increment,
                "Nonlinear or incompatible MAGOSS calibration",
            )?;
            let reference = number(image, "CRVAL1")?;
            let reference_pixel = number(image, "CRPIX1")?;
            let sample = text(image, "OBJECT")?.trim().to_string();
            let x = read_physical::<f64>(&bytes, image, &Region::Whole, Blank::NanIfScaled)
                .map_err(invalid)?;
            let axis = (0..x.len())
                .map(|index| (reference + (index as f64 + 1. - reference_pixel) * increment) / 10.)
                .collect();
            let mut annotations = notes
                .trim_start_matches('\u{feff}')
                .lines()
                .filter_map(|line| {
                    line.starts_with(&name)
                        .then(|| tabs.split(line).nth(2))
                        .flatten()
                        .map(str::trim)
                });
            if let Some(label) = annotations.next() {
                validate(
                    annotations.next().is_none(),
                    "Repeated MAGOSS spectral type",
                )?;
                validate(
                    types
                        .entry(sample.clone())
                        .or_insert_with(|| label.to_string())
                        == label,
                    "Conflicting MAGOSS spectral types",
                )?;
            }
            spectra.push((axis, x, format!("{prefix}-{name}"), sample));
        }
    }
    validate(
        types.len() == 42,
        "Unexpected MAGOSS spectral type coverage",
    )?;
    let mut grids = GridGroups::new();
    for (axis, x, id, sample) in spectra {
        let label = types
            .get(&sample)
            .ok_or_else(|| invalid("Missing MAGOSS spectral type"))?;
        grids.push(
            axis,
            Row {
                x,
                fields: vec![id, sample, label.clone()],
            },
        );
    }
    grids.blocks(
        "magoss",
        &["observation_id", "sample_id"],
        &["spectral_type"],
    )
}

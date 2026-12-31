// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::*;

pub(super) const REFERENCE_NAME: &str = "igrins-reference.json";
const REFERENCE_SHA256: &str = "8d3c126947b0a10c1780965434e2f6ebf1077f6d636504a70a777655a5ea35d3";

/// A local reference resource extracted from the reviewed stellar annotations.
/// It identifies the original Zenodo spectra and the published Ks photometry.
#[derive(Deserialize)]
struct Reference {
    stems: HashMap<String, String>,
    aliases: HashMap<String, String>,
    ks_magnitudes: HashMap<String, f64>,
}

fn singletons(rows: Vec<[f64; 2]>) -> Result<Vec<[f64; 2]>> {
    if rows.iter().flatten().any(|value| !value.is_finite())
        || rows.windows(2).any(|window| window[0][0] > window[1][0])
    {
        return Err(invalid("Invalid stellar wavelength or flux"));
    }
    Ok(rows
        .chunk_by(|a, b| a[0] == b[0])
        .filter_map(|group| (group.len() == 1).then_some(group[0]))
        .collect())
}

fn intersect(traces: &[Vec<[f64; 2]>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let mut support: Vec<_> = traces[0].iter().map(|row| row[0]).collect();
    for trace in &traces[1..] {
        let mut next = trace.iter().peekable();
        support.retain(|coordinate| {
            while next.peek().is_some_and(|row| row[0] < *coordinate) {
                next.next();
            }
            next.peek().is_some_and(|row| row[0] == *coordinate)
        });
    }
    let x = traces
        .iter()
        .map(|trace| {
            let mut selected = support.iter().peekable();
            trace
                .iter()
                .filter_map(|&[coordinate, value]| {
                    if selected.peek().is_some_and(|&&point| point == coordinate) {
                        selected.next();
                        Some(value)
                    } else {
                        None
                    }
                })
                .collect()
        })
        .collect();
    (support, x)
}

pub(super) fn read(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let source = files
        .iter()
        .find(|file| file.name == REFERENCE_NAME)
        .ok_or_else(|| invalid("Missing verified IGRINS stellar reference"))?;
    if hex::encode(Sha256::digest(&source.bytes)) != REFERENCE_SHA256 {
        return Err(invalid(
            "IGRINS stellar reference fingerprint differs from the reviewed edition",
        ));
    }
    let reference: Reference = serde_json::from_slice(&source.bytes).map_err(invalid)?;
    let mut seen = HashSet::new();
    let mut observation_ids = Vec::new();
    let mut sample_ids = Vec::new();
    let mut magnitudes = Vec::new();
    let mut traces = Vec::new();
    for file in files.iter().filter(|file| file.name != REFERENCE_NAME) {
        let digest = hex::encode(Sha256::digest(&file.bytes));
        let stem = reference
            .stems
            .get(&digest)
            .ok_or_else(|| invalid("Unrecognized original stellar spectrum"))?;
        if !seen.insert(digest) {
            return Err(invalid("Duplicate original stellar spectrum"));
        }
        let name = [" Ep1", " Ep2", " Ep3"]
            .iter()
            .find_map(|suffix| stem.strip_suffix(suffix))
            .unwrap_or(stem);
        let sample = reference.aliases.get(name).map_or(name, String::as_str);
        observation_ids.push(stem.clone());
        sample_ids.push(sample.to_string());
        magnitudes.push(
            reference
                .ks_magnitudes
                .get(sample)
                .map_or_else(String::new, ToString::to_string),
        );
        let rows = whitespace_rows::<2>(&file.bytes)
            .ok_or_else(|| invalid("Expected two stellar wavelength and flux columns"))?;
        traces.push(singletons(rows)?);
    }
    if traces.len() != 82
        || sample_ids.iter().collect::<HashSet<_>>().len() != 77
        || magnitudes.iter().filter(|value| !value.is_empty()).count() != 76
    {
        return Err(invalid("Unexpected IGRINS identity or magnitude coverage"));
    }
    let (support, x) = intersect(&traces);
    if support.len() != 1472 {
        return Err(invalid("Unexpected shared IGRINS wavelength support"));
    }
    // Preserve the published wavelength precision during the micrometre-to-nm conversion.
    let axis: Vec<_> = support
        .into_iter()
        .map(|wave| ((wave * 1000.) * 100.).round_ties_even() / 100.)
        .collect();
    if !increasing(&axis) {
        return Err(invalid(
            "Rounded IGRINS wavelengths are not strictly increasing",
        ));
    }
    Ok(vec![block(
        "igrins",
        axis,
        x,
        vec![
            ("observation_id".into(), observation_ids),
            ("sample_id".into(), sample_ids),
        ],
        vec![("ks_magnitude".into(), magnitudes)],
    )?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stellar_join_keeps_only_singleton_wavelengths_present_in_every_file() {
        let first =
            singletons(vec![[1., 10.], [2., 20.], [2., 21.], [3., 30.], [4., 40.]]).unwrap();
        let other = singletons(vec![[1., 11.], [2., 23.], [3., 31.], [5., 51.]]).unwrap();
        let (axis, traces) = intersect(&[first, other]);
        assert_eq!(axis, [1., 3.]);
        assert_eq!(traces, [vec![10., 30.], vec![11., 31.]]);
    }
}

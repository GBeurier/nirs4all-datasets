// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Pinned FTIR-Plastics matrices and the corresponding instrument exports.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Cursor, Read};

use csv::{ReaderBuilder, StringRecord};
use serde_json::Value;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::{check_dimensions, invalid, number, output, write_axis, writer};
use crate::browser::BrowserFile;
use crate::hash::sha256_hex_bytes;
use crate::Result;

pub(super) const ARCHIVE: &str = "FTIR-PLASTIC.zip";
const SHA256: &str = "c8a5a378efcff70e959cfe7af26d7e7131e2508043ee99675328e582aa7b8dd9";

const POLYMERS: [&str; 6] = ["PET", "HDPE", "PVC", "LDPE", "PP", "PS"];
const PER_POLYMER: usize = 500;
const OBSERVATIONS: usize = POLYMERS.len() * PER_POLYMER;
const INSTRUMENT_HEADER_LINES: usize = 15;

struct Observation {
    code: String,
    number: String,
    polymer: &'static str,
    key: usize,
    verified: bool,
}

struct Block {
    label: &'static str,
    spectra: BrowserFile,
    rows: Vec<Observation>,
}

struct Resolution {
    label: &'static str,
    setting: &'static str,
    source: &'static str,
    channels: usize,
    end: f64,
    distinct: usize,
    above_100: usize,
}

const START: f64 = 399.1927;
const RESOLUTIONS: [Resolution; 2] = [
    Resolution {
        label: "c4",
        setting: "4",
        source: "X1",
        channels: 3736,
        end: 4000.6045,
        distinct: 2649,
        above_100: 5_069_036,
    },
    Resolution {
        label: "c8",
        setting: "8",
        source: "X2",
        channels: 1869,
        end: 4001.5688,
        distinct: 2390,
        above_100: 2_576_694,
    },
];

/// Verify the pinned first Zenodo edition and project it into standard tables.
/// This is the authoring entry point before the embedded catalog is generated.
pub fn project_ftir_plastics(bytes: Vec<u8>) -> Result<Vec<BrowserFile>> {
    let digest = sha256_hex_bytes(&bytes);
    if digest != SHA256 {
        return Err(crate::Error::ChecksumMismatch {
            name: ARCHIVE.into(),
            expected: SHA256.into(),
            actual: digest,
        });
    }
    assemble(&BrowserFile {
        name: ARCHIVE.into(),
        bytes,
    })
}

pub(super) fn project(file: &BrowserFile, sources: &[Value]) -> Result<Vec<BrowserFile>> {
    for (source, resolution) in sources.iter().zip(&RESOLUTIONS) {
        check_dimensions(source, resolution.source, OBSERVATIONS, resolution.channels)?;
        if source["axis_unit"] != "cm-1"
            || source["signal_type"] != "transmittance%"
            || source["axis_min"].as_f64() != Some(START)
            || source["axis_max"].as_f64() != Some(resolution.end)
        {
            return Err(invalid("Unexpected FTIR-Plastics source declaration"));
        }
    }
    assemble(file)
}

fn assemble(file: &BrowserFile) -> Result<Vec<BrowserFile>> {
    let mut archive = ZipArchive::new(Cursor::new(&file.bytes)).map_err(invalid)?;
    // Both resolutions cover every polymer/sample code. A shared key is a
    // conservative grouping constraint. Physical sample identity is unavailable.
    let mut groups: Vec<_> = (0..OBSERVATIONS).collect();
    let blocks = [
        read_block(&mut archive, &RESOLUTIONS[0], &mut groups)?,
        read_block(&mut archive, &RESOLUTIONS[1], &mut groups)?,
    ];
    let mut m = writer();
    let mut y = writer();
    m.write_record([
        "observation_id",
        "original_observation_code",
        "source_sample_number",
        "technique",
        "scan_count",
        "resolution_cm_1",
        "profile_match",
        "group_id",
    ])
    .map_err(invalid)?;
    y.write_record(["observation_id", "polymer"])
        .map_err(invalid)?;
    let mut tables = Vec::new();
    for block in blocks {
        tables.push(block.spectra);
        let mut verified_groups = HashSet::new();
        for row in block.rows {
            let obs = format!("{}-{}", block.label, row.code);
            let resolution = &block.label[1..];
            let group = root(&mut groups, row.key);
            if row.verified {
                verified_groups.insert(group);
            }
            m.write_record([
                obs.as_str(),
                &row.code,
                &row.number,
                "FTIR",
                "32",
                resolution,
                if row.verified { "match" } else { "conflict" },
                &format!("g{:04}", group + 1),
            ])
            .map_err(invalid)?;
            y.write_record([obs.as_str(), if row.verified { row.polymer } else { "" }])
                .map_err(invalid)?;
        }
        if verified_groups.len() != 2046 {
            return Err(invalid("Unexpected FTIR-Plastics verified group support"));
        }
    }
    tables.push(output(m, "M.csv")?);
    tables.push(output(y, "Y.csv")?);
    Ok(tables)
}

fn read_block(
    archive: &mut ZipArchive<Cursor<&Vec<u8>>>,
    resolution: &Resolution,
    groups: &mut [usize],
) -> Result<Block> {
    let label = resolution.label;
    let channels = resolution.channels;
    let folder = format!("FTIR-PLASTIC-{label}");
    let mut parts = Vec::new();
    for polymer in POLYMERS {
        let mut bytes = Vec::new();
        archive
            .by_name(&format!("{folder}/{polymer}_{label}.zip"))
            .map_err(invalid)?
            .read_to_end(&mut bytes)
            .map_err(invalid)?;
        let part = ZipArchive::new(Cursor::new(bytes)).map_err(invalid)?;
        let names: HashSet<_> = part
            .file_names()
            .collect::<std::result::Result<_, _>>()
            .map_err(invalid)?;
        if part.len() != PER_POLYMER
            || !(1..=PER_POLYMER).all(|n| names.contains(format!("{polymer}{n}.csv").as_str()))
        {
            return Err(invalid(
                "Unexpected FTIR-Plastics individual file inventory",
            ));
        }
        parts.push(part);
    }

    let aggregate = archive
        .by_name(&format!("{folder}/FTIR_PLASTIC_{label}.csv"))
        .map_err(invalid)?;
    let mut csv = ReaderBuilder::new().from_reader(aggregate);
    let header = csv.headers().map_err(invalid)?;
    if header.len() != 6 + 2 * channels
        || !header
            .iter()
            .take(6)
            .eq(["IDE", "Polymer", "Technic", "Sample", "BR", "RST"])
    {
        return Err(invalid("Unexpected FTIR-Plastics aggregate fields"));
    }
    let mut x = writer();
    let mut rows = Vec::with_capacity(OBSERVATIONS);
    let mut keys = HashSet::new();
    let mut axis = Vec::new();
    let mut individual = HashSet::new();
    let mut agreement = HashMap::new();
    let mut conflicts = Vec::new();
    let mut high = 0;
    let mut record = StringRecord::new();
    while csv.read_record(&mut record).map_err(invalid)? {
        let (polymer_index, sample) = observation_key(&record, resolution.setting)?;
        let polymer = POLYMERS[polymer_index];
        let key = polymer_index * PER_POLYMER + sample - 1;
        if !keys.insert(key) {
            return Err(invalid("Repeated FTIR-Plastics aggregate key"));
        }
        if axis.is_empty() {
            let labels: Vec<_> = record
                .iter()
                .skip(6)
                .step_by(2)
                .map(str::to_owned)
                .collect();
            axis = labels
                .iter()
                .map(|value| number(value))
                .collect::<Result<_>>()?;
            if !axis.windows(2).all(|pair| pair[0] < pair[1])
                || Some(START) != axis.first().copied()
                || Some(resolution.end) != axis.last().copied()
            {
                return Err(invalid("Unexpected FTIR-Plastics wavenumber grid"));
            }
            write_axis(&mut x, &labels)?;
        }
        let name = format!("{polymer}{sample}.csv");
        let raw = parts[polymer_index].by_name(&name).map_err(invalid)?;
        let values = record.iter().skip(7).step_by(2);
        let mut projected = StringRecord::new();
        projected.push_field(&format!("{label}-{}", &record[0]));
        let measured = record
            .iter()
            .skip(6)
            .step_by(2)
            .zip(values)
            .map(|(coordinate, value)| {
                projected.push_field(value.trim());
                Ok((number(coordinate)?, number(value)?))
            });
        let comparison = compare_profile(raw, measured, &axis)?;
        high += comparison.above;
        let matrix = comparison.matrix;
        x.write_record(&projected).map_err(invalid)?;
        individual.insert((polymer_index, comparison.instrument));
        if comparison.differences != 0 {
            conflicts.push((polymer_index, matrix, comparison.last_only));
        }
        if let Some(&prior) = agreement.get(&matrix) {
            if prior / PER_POLYMER != polymer_index {
                return Err(invalid(
                    "Identical FTIR-Plastics profiles have conflicting classes",
                ));
            }
            unite(groups, key, prior);
        } else {
            agreement.insert(matrix, key);
        }
        rows.push(Observation {
            code: record[0].to_owned(),
            number: record[3].to_owned(),
            polymer,
            key,
            verified: comparison.differences == 0,
        });
    }
    if rows.len() != OBSERVATIONS
        || agreement.len() != resolution.distinct
        || high != resolution.above_100
        || conflicts.len() != 7
        || conflicts.iter().filter(|(_, _, last)| *last).count() != 1
        || conflicts
            .iter()
            .filter(|(polymer, hash, _)| individual.contains(&(*polymer, *hash)))
            .count()
            != 6
    {
        return Err(invalid(
            "FTIR-Plastics aggregate reconciliation differs from the verified edition",
        ));
    }
    Ok(Block {
        label,
        spectra: output(x, format!("{}.csv", resolution.source))?,
        rows,
    })
}

fn observation_key(record: &StringRecord, resolution: &str) -> Result<(usize, usize)> {
    let polymer_index = POLYMERS
        .iter()
        .position(|&polymer| polymer == &record[1])
        .ok_or_else(|| invalid("Unknown FTIR-Plastics polymer"))?;
    let sample = record[3]
        .parse::<usize>()
        .ok()
        .filter(|value| (1..=PER_POLYMER).contains(value))
        .ok_or_else(|| invalid("Invalid FTIR-Plastics sample number"))?;
    if record[0] != format!("{}FTIR{sample:03}", &record[1])
        || &record[2] != "FTIR"
        || &record[4] != "32"
        || &record[5] != resolution
    {
        return Err(invalid(
            "Unexpected FTIR-Plastics observation identity or modality",
        ));
    }
    Ok((polymer_index, sample))
}

struct Comparison {
    matrix: [u8; 32],
    instrument: [u8; 32],
    differences: usize,
    last_only: bool,
    above: usize,
}

fn compare_profile(
    raw: impl Read,
    measured: impl Iterator<Item = Result<(f64, f64)>>,
    axis: &[f64],
) -> Result<Comparison> {
    // The exported NPOINTS count includes the 15 metadata lines.
    let mut raw = BufReader::new(raw);
    let mut line = Vec::new();
    for _ in 0..INSTRUMENT_HEADER_LINES {
        line.clear();
        if raw.read_until(b'\n', &mut line).map_err(invalid)? == 0 {
            return Err(invalid("Missing FTIR-Plastics instrument header"));
        }
    }
    let count = std::str::from_utf8(&line)
        .ok()
        .and_then(|line| line.trim().strip_prefix("NPOINTS:,"))
        .and_then(|count| count.trim().parse::<usize>().ok());
    if count != Some(axis.len() + INSTRUMENT_HEADER_LINES) {
        return Err(invalid("Unexpected FTIR-Plastics NPOINTS"));
    }
    let mut csv = ReaderBuilder::new().has_headers(false).from_reader(raw);
    let mut row = StringRecord::new();
    let mut comparison = Comparison {
        matrix: [0; 32],
        instrument: [0; 32],
        differences: 0,
        last_only: false,
        above: 0,
    };
    let mut matrix = Sha256::new();
    let mut instrument = Sha256::new();
    for (index, (&reference, observed)) in axis.iter().zip(measured).enumerate() {
        let (coordinate, intensity) = observed?;
        if !csv.read_record(&mut row).map_err(invalid)?
            || row.len() != 2
            || coordinate != reference
            || number(&row[0])? != reference
        {
            return Err(invalid(
                "Instrument and aggregate FTIR-Plastics grids disagree",
            ));
        }
        let raw = number(&row[1])?;
        if raw != intensity {
            comparison.differences += 1;
            comparison.last_only = comparison.differences == 1 && index + 1 == axis.len();
        }
        comparison.above += usize::from(intensity > 100.0);
        matrix.update(intensity.to_le_bytes());
        instrument.update(raw.to_le_bytes());
    }
    if csv.read_record(&mut row).map_err(invalid)? {
        return Err(invalid("Unexpected extra FTIR-Plastics instrument points"));
    }
    comparison.matrix = matrix.finalize().into();
    comparison.instrument = instrument.finalize().into();
    Ok(comparison)
}

fn root(groups: &mut [usize], mut key: usize) -> usize {
    while groups[key] != key {
        groups[key] = groups[groups[key]];
        key = groups[key];
    }
    key
}

fn unite(groups: &mut [usize], first: usize, second: usize) {
    let first = root(groups, first);
    let second = root(groups, second);
    groups[first.max(second)] = first.min(second);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instrument_header_counts_lines_and_last_channel_remains_disputed() {
        let mut raw = "# metadata\n".repeat(14);
        raw.push_str("NPOINTS:,17\n399,98\n400,101.2\n");
        let axis = [399.0, 400.0];
        let exact = compare_profile(
            raw.as_bytes(),
            axis.into_iter().zip([98.0, 101.2]).map(Ok),
            &axis,
        )
        .unwrap();
        assert_eq!(exact.differences, 0);
        assert_eq!(exact.matrix, exact.instrument);
        assert_eq!(exact.above, 1);

        let conflict = compare_profile(
            raw.as_bytes(),
            axis.into_iter().zip([98.0, 101.3]).map(Ok),
            &axis,
        )
        .unwrap();
        assert_eq!(conflict.differences, 1);
        assert!(conflict.last_only);
        assert_ne!(conflict.matrix, conflict.instrument);
        assert_eq!(conflict.above, 1);
        assert!(compare_profile(
            raw.as_bytes(),
            [399.0, 401.0].into_iter().zip([98.0, 101.2]).map(Ok),
            &axis,
        )
        .is_err());
    }

    #[test]
    fn grouping_is_transitive_across_resolutions() {
        let mut groups = [0, 1, 2, 3];
        unite(&mut groups, 1, 2);
        unite(&mut groups, 2, 3);
        assert_eq!(root(&mut groups, 1), root(&mut groups, 3));
        assert_ne!(root(&mut groups, 0), root(&mut groups, 3));
    }

    #[test]
    fn authoring_refuses_unpinned_archive_bytes() {
        assert!(matches!(
            project_ftir_plastics(Vec::new()),
            Err(crate::Error::ChecksumMismatch { .. })
        ));
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native NIST NIR-SORT 2.0.1 projection, including the optical-pair audit.

use super::lot_c::{archive, entry_name, make_block, member, number, Columns};
use super::{invalid, Block, BrowserFile, Result};
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};

const TARGETS: [&str; 8] = [
    "cotton_pct",
    "polyester_pct",
    "synthetic_polyamides_pct",
    "acrylic_pct",
    "spandex_pct",
    "regenerated_cellulosics_pct",
    "natural_polyamides_pct",
    "fabric_weight_gsm",
];

const COMPONENTS: [(char, &str); 8] = [
    ('a', "Cotton"),
    ('b', "Polyester"),
    ('c', "Synthetic Polyamides"),
    ('d', "Acrylic"),
    ('e', "Spandex"),
    ('g', "Regenerated Cellulosics"),
    ('i', "Natural Polyamides"),
    ('x', "N/A"),
];

const DISTANCES: &[(&str, &str)] = &[
    ("3", "0.5"),
    ("4", "1"),
    ("5", "2"),
    ("6", "3"),
    ("7", "4"),
    ("8", "8"),
];
const MALFORMED_COMPONENT_KEY: &str = "D03_b050a038g12_00_01_N_07A.CSV";
const COUNT_EXPORTS: [&str; 2] = [
    "A44_a100x000x000_00_00_F_02A.csv",
    "A44_a100x000x000_00_00_F_03A.csv",
];
const CONFLICT: &str = "A03_a100x000x000_00_00_N_04R";

struct Sample {
    values: Vec<String>,
    targets: Vec<String>,
    family: String,
}

struct SpectralRow {
    sample: String,
    instrument: char,
    replicate: String,
    distance: &'static str,
    kind: char,
    archive: String,
    member: String,
    digest: String,
    key_adjustment: &'static str,
    x: Vec<f64>,
    pair: bool,
    optical: &'static str,
    quarantine: &'static str,
}

fn sample_table(file: &BrowserFile) -> Result<(Vec<String>, HashMap<String, Sample>)> {
    let pattern = Regex::new(r"^[ABCD][0-9]{2}_((?:[a-z][0-9]{3}){3})_([0-9]{2})_([0-9]{2})_$")
        .map_err(invalid)?;
    let mut reader = csv::Reader::from_reader(file.bytes.as_slice());
    let headers = reader.headers().map_err(invalid)?.clone();
    let index = |name| {
        headers
            .iter()
            .position(|v| v == name)
            .ok_or_else(|| invalid(format!("Missing original NIST field {name}")))
    };
    let key = index("Sample ID")?;
    let batch = index("Batch")?;
    let form = index("Form Factor")?;
    let class = index("Source Class")?;
    let weight = index("Approx. Fabric Weight (gsm)")?;
    let components = [
        index("Component 1")?,
        index("Component 2")?,
        index("Component 3")?,
    ];
    let parts = [
        index("Component 1 %")?,
        index("Component 2 %")?,
        index("Component 3 %")?,
    ];
    let normalized_headers = headers
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != key)
        .map(|(_, key)| key.into())
        .collect();
    let mut samples = HashMap::new();
    for row in reader.records() {
        let row = row.map_err(invalid)?;
        let sample = &row[key];
        let fields = pattern
            .captures(sample)
            .ok_or_else(|| invalid("Malformed original NIST specimen key"))?;
        let native_batch = fields[2].parse::<u32>().map_err(invalid)?;
        let meta_batch = row[batch].parse::<u32>().map_err(invalid)?;
        let native_form = match &fields[3] {
            "00" => "Woven",
            "01" => "Knit",
            "04" => "Fibers",
            _ => return Err(invalid("Unexpected original NIST form code")),
        };
        if native_batch != meta_batch || native_form != &row[form] {
            return Err(invalid("Original NIST specimen key and metadata disagree"));
        }
        let mut composition = [0; 7];
        for i in 0..3 {
            let item = &fields[1][i * 4..(i + 1) * 4];
            let letter = char::from(item.as_bytes()[0]);
            let (field, (_, expected)) = COMPONENTS
                .iter()
                .enumerate()
                .find(|(_, (code, _))| *code == letter)
                .ok_or_else(|| invalid("Unexpected original NIST textile component code"))?;
            let actual = row[parts[i]].parse::<u32>().map_err(invalid)?;
            if actual != item[1..].parse::<u32>().map_err(invalid)?
                || &row[components[i]] != *expected
            {
                return Err(invalid(
                    "Original NIST specimen composition differs by source",
                ));
            }
            if letter == 'x' {
                if actual != 0 {
                    return Err(invalid("Unexpected amount for an absent NIST component"));
                }
            } else {
                composition[field] += actual;
            }
        }
        if composition.iter().sum::<u32>() != 100 {
            return Err(invalid(
                "Original NIST nominal textile composition must total 100",
            ));
        }
        let mut targets: Vec<_> = composition.iter().map(u32::to_string).collect();
        targets.push(if row[weight].is_empty() {
            String::new()
        } else {
            number(&row[weight])?.to_string()
        });
        let family = if &row[class] == "Custom blend" || ["A07", "B09"].contains(&&sample[..3]) {
            "A07_B09_blends"
        } else {
            &sample[..3]
        };
        let values = row
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != key)
            .map(|(_, value)| value.into())
            .collect();
        let sample_data = Sample {
            values,
            targets,
            family: family.into(),
        };
        if samples.insert(sample.into(), sample_data).is_some() {
            return Err(invalid("Repeated original NIST sample key"));
        }
    }
    if samples.len() != 155 {
        return Err(invalid("Incomplete original NIST specimen table"));
    }
    Ok((normalized_headers, samples))
}

fn optics(records: &mut HashMap<String, SpectralRow>) -> Result<()> {
    let mut checks = HashMap::new();
    let mut absent = 0;
    let mut pair_count = 0;
    let mut quarantined = 0;
    for (obs, row) in records.iter() {
        let stem = &obs[..obs.len() - 1];
        let sibling = [stem, if row.kind == 'R' { "A" } else { "R" }].concat();
        let Some(sibling_row) = records.get(&sibling) else {
            absent += 1;
            continue;
        };
        if sibling_row.sample != row.sample || sibling_row.instrument != row.instrument {
            return Err(invalid(
                "NIST optical counterpart belongs to another specimen or instrument",
            ));
        }
        checks.entry(obs.clone()).or_insert(("", ""));
        if row.kind == 'A' && matches!(row.instrument, 'N' | 'Q') {
            pair_count += 1;
            if row.x.len() != sibling_row.x.len() {
                return Err(invalid("NIST optical counterpart shape mismatch"));
            }
            let consistent = row
                .x
                .iter()
                .zip(&sibling_row.x)
                .all(|(absorbance, reflectance)| {
                    (absorbance + (reflectance / 100.0).log10()).abs() <= 1e-5
                });
            if consistent {
                checks.insert(obs.clone(), ("ok", ""));
                checks.insert(sibling, ("ok", ""));
            } else {
                let duplicate_id = sibling.replacen("A03_", "A05_", 1);
                if sibling != CONFLICT
                    || records
                        .get(&duplicate_id)
                        .is_none_or(|other| other.x != sibling_row.x)
                {
                    return Err(invalid(
                        "Unexpected disagreement in original NIST optical pair",
                    ));
                }
                quarantined += 1;
                checks.insert(obs.clone(), ("disagreement", ""));
                checks.insert(
                    sibling,
                    (
                        "disagreement",
                        "A03_duplicate_of_A05_inconsistent_with_own_absorbance",
                    ),
                );
            }
        }
    }
    if (absent, pair_count, quarantined) != (27, 802, 1) {
        return Err(invalid(
            "Unexpected NIST counterpart or quarantine population",
        ));
    }
    for (id, (optical, quarantine)) in checks {
        let Some(row) = records.get_mut(&id) else {
            return Err(invalid("Missing inspected NIST optical pair record"));
        };
        row.pair = true;
        row.optical = optical;
        row.quarantine = quarantine;
    }
    Ok(())
}

pub(super) fn project(_id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let table = files
        .iter()
        .find(|file| file.name == "SampleInformation.csv")
        .ok_or_else(|| invalid("Missing original NIST SampleInformation table"))?;
    let (original_columns, samples) = sample_table(table)?;
    let member_pattern =
        Regex::new(r"^(.+_)([NFQS])_([0-9]{2})([AR])\.(csv|CSV)$").map_err(invalid)?;
    let mut records: HashMap<String, SpectralRow> = HashMap::new();
    let mut groups = BTreeMap::<(char, char), (Vec<f64>, Vec<String>)>::new();
    for file in files.iter().filter(|file| file.name.ends_with(".zip")) {
        let source_archive = file.name.replace("__", "/");
        let archive_fields: Vec<_> = source_archive.split('/').collect();
        let [_, _, source_instrument, kind, population, _] = archive_fields.as_slice() else {
            return Err(invalid("Malformed original NIST archive path"));
        };
        let kind = match *kind {
            "Absorbance" => 'A',
            "Reflectance" => 'R',
            _ => return Err(invalid("Unknown original NIST archive signal family")),
        };
        let mut zip = archive(file)?;
        for index in 0..zip.len() {
            let name = entry_name(&zip, index)?.into_owned();
            if name.contains('/') || name.contains('\\') {
                return Err(invalid("Unexpected path in original NIST spectrum archive"));
            }
            let adjusted = if name == MALFORMED_COMPONENT_KEY {
                name.replace("g12_", "g012_")
            } else {
                name.clone()
            };
            let fields = member_pattern
                .captures(&adjusted)
                .ok_or_else(|| invalid("Malformed original NIST member key"))?;
            let specimen = &fields[1];
            let instrument = char::from(fields[2].as_bytes()[0]);
            let rep = &fields[3];
            let rep_suffix = fields[4].as_bytes()[0];
            let count_export = kind == 'R' && COUNT_EXPORTS.contains(&name.as_str());
            if !samples.contains_key(specimen)
                || *population != format!("Source_{}", &specimen[..1])
                || (kind as u8 != rep_suffix && !count_export)
            {
                return Err(invalid("Original NIST archive and sample keys disagree"));
            }
            let expected_instrument = match instrument {
                'N' | 'Q' => "Benchtop_N",
                'F' => "Handheld_F",
                'S' => "Handheld_S",
                _ => return Err(invalid("Unexpected NIST acquisition instrument")),
            };
            if *source_instrument != expected_instrument {
                return Err(invalid(
                    "Original NIST archive and member instruments disagree",
                ));
            }
            let payload = member(&mut zip, index)?;
            if payload.len() > 200_000 {
                return Err(invalid("Unexpected original NIST spectrum size"));
            }
            let [mut spectrum] =
                <[_; 1]>::try_from(nirs4all_formats::open_bytes(&name, &payload).map_err(invalid)?)
                    .map_err(|_| invalid("Expected one native NIST spectrum"))?;
            let signal = spectrum
                .signals
                .remove("processed")
                .ok_or_else(|| invalid("Missing native NIST spectral signal"))?;
            let x = signal.values;
            let axis = signal.axis.values;
            if !axis.windows(2).all(|p| {
                if matches!(instrument, 'N' | 'Q') {
                    p[0] < p[1]
                } else {
                    p[0] > p[1]
                }
            }) || !axis.iter().chain(&x).all(|v| v.is_finite())
                || (count_export
                    && (!x.iter().all(|v| v.fract() == 0.0) || !x.iter().any(|v| *v > 100.0)))
            {
                return Err(invalid(
                    "Unexpected original NIST axis order, signal, or count export",
                ));
            }
            let obs = format!("{specimen}{instrument}_{rep}{kind}");
            let key_adjustment = if name == MALFORMED_COMPONENT_KEY {
                "D03_padded_component"
            } else if count_export {
                "A44_counts_in_reflectance_archive"
            } else {
                ""
            };
            let distance = if instrument == 'Q' {
                DISTANCES
                    .iter()
                    .find(|(code, _)| *code == &rep[..1])
                    .map(|(_, distance)| *distance)
                    .ok_or_else(|| invalid("Unexpected NIST standoff code"))?
            } else {
                ""
            };
            let replicate = if instrument == 'Q' { &rep[1..] } else { rep }
                .parse::<u8>()
                .map_err(invalid)?
                .to_string();
            let entry = groups
                .entry((instrument, kind))
                .or_insert_with(|| (axis.clone(), Vec::new()));
            if axis != entry.0 {
                return Err(invalid(
                    "Native NIST grid differs within an instrument/signal group",
                ));
            }
            entry.1.push(obs.clone());
            let record = SpectralRow {
                sample: specimen.into(),
                instrument,
                kind,
                replicate,
                distance,
                archive: source_archive.clone(),
                member: name,
                digest: crate::hash::sha256_hex_bytes(&payload),
                key_adjustment,
                x,
                pair: false,
                optical: "",
                quarantine: "",
            };
            if records.insert(obs, record).is_some() {
                return Err(invalid("Repeated original NIST observation key"));
            }
        }
    }
    let coverage: HashSet<_> = records
        .values()
        .map(|record| record.sample.as_str())
        .collect();
    let fabrics: HashSet<_> = coverage.iter().map(|specimen| &specimen[..3]).collect();
    let families: HashSet<_> = coverage
        .iter()
        .map(|&specimen| &samples[specimen].family)
        .collect();
    if (records.len(), coverage.len(), fabrics.len(), families.len()) != (4_241, 155, 113, 93) {
        return Err(invalid(
            "Unexpected original NIST observation or material coverage",
        ));
    }
    optics(&mut records)?;
    groups
        .into_iter()
        .enumerate()
        .map(|(index, ((instrument, kind), (axis, mut obs)))| {
            let fixed_columns = [
                "fabric_id",
                "group_id",
                "instrument",
                "replicate",
                "standoff_cm",
                "signal_code",
                "source_archive",
                "source_member",
                "member_sha256",
                "source_label_unconfirmed",
                "key_adjustment",
                "counterpart",
                "optical_check",
                "quarantine",
            ];
            let mut metadata: Columns = fixed_columns
                .into_iter()
                .map(str::to_string)
                .chain(original_columns.iter().cloned())
                .chain(std::iter::once("valid".into()))
                .chain(TARGETS.into_iter().map(str::to_string))
                .map(|key| (key, Vec::new()))
                .collect();
            let mut x = Vec::new();
            let mut specimen_ids = Vec::new();
            obs.sort();
            for observation in &obs {
                let row = records
                    .remove(observation)
                    .ok_or_else(|| invalid("Missing projected NIST observation"))?;
                let sample = &samples[&row.sample];
                let valid = row.quarantine.is_empty();
                let source_label_unconfirmed = if matches!(row.sample.as_bytes()[0], b'C' | b'D') {
                    "1"
                } else {
                    "0"
                };
                let values = [
                    &row.sample[..3],
                    &sample.family,
                    &row.instrument.to_string(),
                    &row.replicate,
                    row.distance,
                    &row.kind.to_string(),
                    &row.archive,
                    &row.member,
                    &row.digest,
                    source_label_unconfirmed,
                    row.key_adjustment,
                    if row.pair { "same_key" } else { "absent" },
                    row.optical,
                    row.quarantine,
                ];
                let fixed = values
                    .iter()
                    .map(|value| value.to_string())
                    .chain(sample.values.iter().cloned())
                    .chain(std::iter::once(if valid { "1".into() } else { "0".into() }));
                let targets =
                    sample
                        .targets
                        .iter()
                        .map(|v| if valid { v.clone() } else { String::new() });
                for ((_, column), value) in metadata.iter_mut().zip(fixed.chain(targets)) {
                    column.push(value);
                }
                x.push(row.x);
                specimen_ids.push(row.sample);
            }
            let prefix = format!("X{}:", index + 1);
            for id in &mut obs {
                id.insert_str(0, &prefix);
            }
            let mut block = make_block(axis, x, metadata, Some(specimen_ids), Some(obs), &TARGETS)?;
            block.name = format!("S0308/{instrument}{kind}");
            Ok(block)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(sample: &str, instrument: char, kind: char, value: f64) -> SpectralRow {
        SpectralRow {
            sample: sample.into(),
            instrument,
            replicate: "1".into(),
            distance: "",
            kind,
            archive: String::new(),
            member: String::new(),
            digest: String::new(),
            key_adjustment: "",
            x: vec![value],
            pair: false,
            optical: "",
            quarantine: "",
        }
    }

    #[test]
    fn optical_audit_keeps_absorbance_and_quarantines_only_conflicting_reflectance() {
        let mut records = HashMap::new();
        for index in 0..800 {
            let sample = format!("sample{index}_");
            records.insert(format!("{sample}N_01A"), signal(&sample, 'N', 'A', 1.0));
            records.insert(format!("{sample}N_01R"), signal(&sample, 'N', 'R', 10.0));
        }
        for index in 0..27 {
            let sample = format!("unpaired{index}_");
            records.insert(format!("{sample}F_01A"), signal(&sample, 'F', 'A', 1.0));
        }
        let absorbance = CONFLICT.trim_end_matches('R').to_string() + "A";
        let duplicate = CONFLICT.replacen("A03_", "A05_", 1);
        let duplicate_absorbance = duplicate.trim_end_matches('R').to_string() + "A";
        records.insert(absorbance.clone(), signal("original", 'N', 'A', 0.9));
        records.insert(CONFLICT.into(), signal("original", 'N', 'R', 10.0));
        records.insert(duplicate_absorbance, signal("other", 'N', 'A', 1.0));
        records.insert(duplicate.clone(), signal("other", 'N', 'R', 10.0));

        optics(&mut records).unwrap();
        assert_eq!(records[&absorbance].optical, "disagreement");
        assert!(records[&absorbance].quarantine.is_empty());
        assert!(!records[CONFLICT].quarantine.is_empty());
        assert!(records[&duplicate].quarantine.is_empty());
    }
}

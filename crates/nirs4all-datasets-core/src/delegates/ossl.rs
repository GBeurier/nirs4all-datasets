// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Local projections of the reviewed OSSL 1.3 collections.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::Read;

use csv::StringRecord;
use flate2::read::MultiGzDecoder;
use nirs4all_io_core::materialize::loaders::read_delimited_records;

use super::{invalid, Block, BrowserFile, Column, Result};

const LAYER: &str = "id.layer_local_c";
const SAMPLE: &str = "id.sample_local_c";
const SCAN: &str = "id.scan_local_c";
const CODE: &str = "dataset.code_ascii_txt";
const SITE_ID: &str = "id.dataset.site_ascii_txt";
const SITE_FILE: &str = "ossl_soilsite_v1.3.csv.gz";
const LAB_FILE: &str = "ossl_soillab_v1.3.csv.gz";

struct Collection {
    name: &'static str,
    modality: &'static str,
    quantity: &'static str,
    start: u32,
    end: u32,
    rows: usize,
    linked_site: usize,
    linked_reference: usize,
    legacy: bool,
}

fn collection(id: &str) -> Option<Collection> {
    let (name, modality, quantity, start, end, rows, linked_site, linked_reference, legacy) =
        match id.strip_prefix("new_dec26_").unwrap_or(id) {
            "s0036" => ("X", "visnir", "ref", 350, 2500, 1753, 1744, 1733, true),
            "s0039" => ("X", "nir", "ref", 1100, 2498, 407, 407, 407, true),
            "s0109" => ("S0109", "mir", "abs", 600, 4000, 1578, 1520, 1578, false),
            "s0110" => ("S0110", "mir", "abs", 600, 4000, 4131, 4131, 4131, false),
            "s0112" => ("KSSL", "mir", "abs", 600, 4000, 61502, 61502, 61454, false),
            "s0113" => ("X", "mir", "abs", 600, 4000, 665, 637, 637, true),
            _ => return None,
        };
    Some(Collection {
        name,
        modality,
        quantity,
        start,
        end,
        rows,
        linked_site,
        linked_reference,
        legacy,
    })
}

pub(super) fn supports(id: &str) -> bool {
    collection(id).is_some()
}

pub(super) fn project_source(id: &str, source: &str, files: &[BrowserFile]) -> Result<Block> {
    let spec = collection(id).ok_or_else(|| invalid("Unsupported OSSL collection"))?;
    let raw = input(files, &format!("ossl_{}_v1.3.csv.gz", spec.modality))?;
    let site = Table::read(input(files, SITE_FILE)?)?;
    let lab = Table::read(input(files, LAB_FILE)?)?;
    let site_by_layer = site.lookup(spec.legacy)?;
    let lab_by_layer = lab.lookup(false)?;
    if spec.name == "KSSL" {
        return kssl(
            &spec,
            source,
            raw,
            &site,
            &site_by_layer,
            &lab,
            &lab_by_layer,
        );
    }
    if source != "X" {
        return Err(invalid("Unexpected OSSL source ID"));
    }
    let spectra = Table::read(raw)?;
    let (spectral_offset, axis) = axis(&spec, spectra.header.iter().map(String::as_str))?;
    if spectra.rows.len() != spec.rows {
        return Err(invalid("Unexpected OSSL observation count"));
    }
    let mut metadata: Vec<Column> = spectra.header[..spectral_offset]
        .iter()
        .map(|name| (name.clone(), Vec::new()))
        .collect();
    let mut observations = Vec::new();
    let mut samples = Vec::new();
    let mut matches = Vec::new();
    let mut x = Vec::new();
    let mut sites = Vec::new();
    let mut references = Vec::new();
    let layer = spectra.field(LAYER)?;
    let scan = spectra
        .header
        .iter()
        .position(|name| matches!(name.as_str(), SCAN | "scan.id_local_c"));
    let sample = spectra.header.iter().position(|name| name == SAMPLE);
    for (index, row) in spectra.rows.iter().enumerate() {
        let observation = scan
            .map(|i| row[i].clone())
            .unwrap_or_else(|| format!("X1:row:{}", index + 1));
        let code = row[layer].as_str();
        let mut matched_site = site_by_layer.get(code).copied();
        let mut matched_lab = lab_by_layer.get(code).copied();
        let matched = matched_site.is_some() && matched_lab.is_some();
        if spec.legacy && !matched {
            matched_site = None;
            matched_lab = None;
        }
        let sample = sample.map_or(code, |i| row[i].as_str());
        samples.push(if missing(sample) {
            format!("unlinked:{observation}")
        } else {
            sample.to_owned()
        });
        observations.push(observation);
        matches.push(if matched { "true" } else { "false" }.to_owned());
        sites.push(matched_site);
        references.push(matched_lab);
        x.push(
            row[spectral_offset..]
                .iter()
                .map(|value| spectral_value(value))
                .collect::<Result<_>>()?,
        );
        for ((_, column), value) in metadata.iter_mut().zip(row) {
            column.push(value.clone());
        }
    }
    check_keys(observations.iter().map(String::as_str), "scan")?;
    metadata.push(("observation_id".into(), observations));
    metadata.push(("sample_id".into(), samples));

    let mut targets = lab.columns(&references, |name| name != LAYER);
    for (_, values) in &mut targets {
        for value in values {
            if missing(value) {
                value.clear();
            } else {
                spectral_value(value)?;
            }
        }
    }
    if sites.iter().flatten().count() != spec.linked_site
        || (0..spec.rows)
            .filter(|&i| targets.iter().any(|(_, values)| !values[i].is_empty()))
            .count()
            != spec.linked_reference
    {
        return Err(invalid(
            "OSSL companion coverage differs from the reviewed edition",
        ));
    }
    let mut site_columns = site.columns(&sites, |name| name != LAYER);
    if !spec.legacy {
        let provider = if spec.name == "S0109" { "CAF" } else { "GEMAS" };
        site.check_collection(provider)?;
        check_keys(
            spectra.rows.iter().map(|row| row[layer].as_str()),
            "spectral layer",
        )?;
        let uuid = site.field("id.layer_uuid_txt")?;
        check_keys(site.rows.iter().map(|row| row[uuid].as_str()), "site UUID")?;
        targets.retain(|(_, values)| values.iter().any(|v| !v.is_empty()));
        if targets.len() != if provider == "CAF" { 14 } else { 4 } {
            return Err(invalid("Unexpected OSSL laboratory target schema"));
        }
        for (_, values) in &mut site_columns {
            for value in values {
                if missing(value) {
                    value.clear();
                }
            }
        }
        site_columns.retain(|(_, values)| values.iter().any(|v| !v.is_empty()));
    }
    if spec.legacy {
        let mut keys = vec![spectra.rows.iter().map(|row| row[layer].as_str()).collect()];
        if spec.modality == "nir" {
            let site_field = site.field("site.id_src_txt")?;
            keys.push(
                sites
                    .iter()
                    .map(|site| site.map_or("", |row| row[site_field].as_str()))
                    .collect(),
            );
        }
        metadata.push(("group_id".into(), groups(&x, keys)));
        metadata.push(("layer_match".into(), matches));
    }
    metadata.extend(site_columns);
    Ok(Block {
        name: spec.name.into(),
        axis,
        x,
        metadata,
        targets,
    })
}

fn kssl(
    spec: &Collection,
    source: &str,
    raw: &BrowserFile,
    site: &Table,
    sites: &HashMap<&str, &[String]>,
    lab: &Table,
    labs: &HashMap<&str, &[String]>,
) -> Result<Block> {
    const CHUNK: usize = 5000;
    let chunk = source
        .strip_prefix('X')
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|chunk| (1..=spec.rows.div_ceil(CHUNK)).contains(chunk))
        .ok_or_else(|| invalid("Unknown KSSL source ID"))?;
    let selection = ((chunk - 1) * CHUNK)..(chunk * CHUNK).min(spec.rows);
    site.check_collection("KSSL")?;
    let grouping = site.field(SITE_ID)?;

    // The pinned scan archive is larger than a browser working set. Retain
    // spectra for the requested block and validate the cross-block layer keys
    // and site factorization in one pass through the compressed records.
    let mut reader = csv::Reader::from_reader(MultiGzDecoder::new(raw.bytes.as_slice()));
    let header = reader.headers().map_err(invalid)?.clone();
    let (offset, axis) = axis(spec, header.iter())?;
    if !header.iter().take(offset).eq([SCAN, SAMPLE, LAYER]) {
        return Err(invalid("Unexpected KSSL scan key columns"));
    }
    let mut values = StringRecord::new();
    let mut scan_ids = HashSet::new();
    let mut layers = HashSet::new();
    let mut groups = BTreeSet::new();
    let mut selected_sites = Vec::new();
    let mut selected_labs = Vec::new();
    let mut metadata: Vec<Column> = [SCAN, SAMPLE, LAYER, "observation_id", "sample_id"]
        .into_iter()
        .map(|key| (key.to_owned(), Vec::new()))
        .collect();
    let mut x = Vec::new();
    let mut index = 0;
    let mut linked_labs = 0;
    while reader.read_record(&mut values).map_err(invalid)? {
        let scan = &values[0];
        let sample = &values[1];
        let layer = &values[2];
        if [scan, sample, layer].into_iter().any(missing)
            || !scan_ids.insert(scan.to_owned())
            || !layers.insert(layer.to_owned())
        {
            return Err(invalid("Missing or repeated KSSL scan or layer key"));
        }
        let site = sites
            .get(layer)
            .copied()
            .ok_or_else(|| invalid("KSSL layer has no site"))?;
        let lab = labs.get(layer).copied();
        let group = site[grouping].as_str();
        if missing(group) {
            return Err(invalid("KSSL layer has no site group"));
        }
        groups.insert(group.parse::<u64>().map_err(invalid)?);
        linked_labs += usize::from(lab.is_some());
        if selection.contains(&index) {
            let observation = format!("{source}:{scan}");
            for ((_, column), value) in
                metadata
                    .iter_mut()
                    .zip([scan, sample, layer, observation.as_str(), sample])
            {
                column.push(value.to_owned());
            }
            selected_sites.push(Some(site));
            selected_labs.push(lab);
            x.push(
                values
                    .iter()
                    .skip(offset)
                    .map(spectral_value)
                    .collect::<Result<_>>()?,
            );
        }
        index += 1;
    }
    if index != spec.rows || linked_labs != spec.linked_reference || x.len() != selection.len() {
        return Err(invalid(
            "KSSL observation count or laboratory coverage differs from the reviewed edition",
        ));
    }
    let codes: HashMap<_, _> = groups
        .into_iter()
        .enumerate()
        .map(|(i, v)| (v, i + 1))
        .collect();
    metadata.push((
        "site_group".into(),
        selected_sites
            .iter()
            .map(|site| {
                codes[&site.expect("matched KSSL site")[grouping]
                    .parse::<u64>()
                    .expect("validated numeric site")]
                    .to_string()
            })
            .collect(),
    ));
    metadata.push((
        "lab_match".into(),
        selected_labs
            .iter()
            .map(|lab| if lab.is_some() { "true" } else { "false" }.to_owned())
            .collect(),
    ));
    for (name, mut values) in site.columns(&selected_sites, |name| {
        matches!(
            name,
            "layer.upper.depth_usda_cm" | "layer.lower.depth_usda_cm"
        )
    }) {
        for value in &mut values {
            if missing(value) {
                value.clear();
            }
        }
        metadata.push((name, values));
    }
    let mut targets = Vec::new();
    for (name, mut values) in lab.columns(&selected_labs, |name| name != LAYER) {
        for value in &mut values {
            if missing(value) {
                value.clear();
            } else if !name.ends_with("_class") {
                spectral_value(value)?;
            }
        }
        if name
            .split('_')
            .nth(1)
            .is_some_and(|method| method.starts_with("usda.a"))
        {
            targets.push((name, values));
        } else {
            metadata.push((name, values));
        }
    }
    if targets.len() != 43 {
        return Err(invalid("Unexpected KSSL laboratory target schema"));
    }
    Ok(Block {
        name: format!("chunk_{chunk}"),
        axis,
        x,
        metadata,
        targets,
    })
}

fn input<'a>(files: &'a [BrowserFile], name: &str) -> Result<&'a BrowserFile> {
    files
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| invalid(format!("Missing OSSL input {name}")))
}

fn axis<'a>(
    spec: &Collection,
    headings: impl Iterator<Item = &'a str> + Clone,
) -> Result<(usize, Vec<f64>)> {
    let prefix = format!("scan_{}.", spec.modality);
    let suffix = format!("_{}", spec.quantity);
    let offsets = headings
        .clone()
        .position(|name| name.starts_with(&prefix))
        .ok_or_else(|| invalid("Missing OSSL spectral columns"))?;
    let keys: Vec<_> = headings.clone().take(offsets).collect();
    if !keys.contains(&LAYER)
        || !keys.iter().all(|key| {
            matches!(
                *key,
                LAYER | SAMPLE | SCAN | "scan.id_local_c" | "id.scan.lab_src_txt"
            )
        })
    {
        return Err(invalid("Unexpected OSSL observation columns"));
    }
    let axis = headings
        .skip(offsets)
        .map(|name| {
            name.strip_prefix(&prefix)
                .and_then(|value| value.strip_suffix(&suffix))
                .and_then(|value| value.parse::<u32>().ok())
                .ok_or_else(|| invalid("Invalid OSSL band header"))
        })
        .collect::<Result<Vec<_>>>()?;
    if !axis.iter().copied().eq((spec.start..=spec.end).step_by(2)) {
        return Err(invalid("OSSL native axis differs from the reviewed grid"));
    }
    Ok((offsets, axis.into_iter().map(f64::from).collect()))
}

fn check_keys<'a>(keys: impl Iterator<Item = &'a str>, description: &str) -> Result<()> {
    let mut known = HashSet::new();
    if keys
        .into_iter()
        .any(|value| missing(value) || !known.insert(value))
    {
        return Err(invalid(format!(
            "Missing or repeated OSSL {description} key"
        )));
    }
    Ok(())
}

fn missing(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "na" | "#n/a" | "n/a" | "null" | "<na>" | "nan"
    )
}

fn spectral_value(value: &str) -> Result<f64> {
    match value.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ if missing(value) => Ok(f64::NAN),
        _ => Err(invalid("Invalid OSSL numeric value")),
    }
}

fn groups(x: &[Vec<f64>], keys: Vec<Vec<&str>>) -> Vec<String> {
    fn root(parent: &mut [usize], mut index: usize) -> usize {
        while parent[index] != index {
            parent[index] = parent[parent[index]];
            index = parent[index];
        }
        index
    }

    fn link<T: Eq + std::hash::Hash>(parent: &mut [usize], keys: impl Iterator<Item = (usize, T)>) {
        let mut previous = HashMap::new();
        for (index, key) in keys {
            let first = *previous.entry(key).or_insert(index);
            let representative = root(parent, first);
            let current = root(parent, index);
            parent[current] = representative;
        }
    }
    let mut parent: Vec<_> = (0..x.len()).collect();
    link(
        &mut parent,
        x.iter()
            .map(|row| row.iter().map(|n| n.to_bits()).collect::<Vec<_>>())
            .enumerate(),
    );
    for key in keys {
        // This is the reviewed split-group equivalence, including equal raw
        // tokens. The separate sample IDs above carry the identity semantics.
        link(&mut parent, key.into_iter().enumerate());
    }
    (0..x.len())
        .map(|i| format!("group_{}", root(&mut parent, i) + 1))
        .collect()
}

struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read(file: &BrowserFile) -> Result<Self> {
        let mut decoded = Vec::new();
        MultiGzDecoder::new(file.bytes.as_slice())
            .read_to_end(&mut decoded)
            .map_err(invalid)?;
        let text = std::str::from_utf8(&decoded).map_err(invalid)?;
        let mut records = read_delimited_records(
            text.trim_start_matches('\u{feff}').as_bytes(),
            ',',
            true,
            None,
        )
        .map_err(invalid)?
        .into_iter();
        let header = records
            .next()
            .ok_or_else(|| invalid("Missing OSSL table header"))?;
        let rows: Vec<_> = records.collect();
        if rows.is_empty()
            || header.iter().collect::<HashSet<_>>().len() != header.len()
            || rows.iter().any(|row| row.len() != header.len())
        {
            return Err(invalid("Invalid OSSL table shape or duplicate headings"));
        }
        Ok(Self { header, rows })
    }

    fn field(&self, name: &str) -> Result<usize> {
        self.header
            .iter()
            .position(|value| value == name)
            .ok_or_else(|| invalid(format!("Missing OSSL field {name}")))
    }

    fn check_collection(&self, code: &str) -> Result<()> {
        let column = self.field(CODE)?;
        if self.rows.iter().any(|row| row[column] != code) {
            return Err(invalid("Unexpected site collection"));
        }
        Ok(())
    }

    fn lookup(&self, allow_ambiguous: bool) -> Result<HashMap<&str, &[String]>> {
        let field = self.field(LAYER)?;
        let mut values = HashMap::new();
        let mut ambiguous = HashSet::new();
        for row in &self.rows {
            let key = row[field].as_str();
            if missing(key) {
                if allow_ambiguous {
                    continue;
                }
                return Err(invalid("Missing OSSL companion layer key"));
            }
            if values.insert(key, row.as_slice()).is_some() {
                if !allow_ambiguous {
                    return Err(invalid("Repeated OSSL companion layer key"));
                }
                ambiguous.insert(key);
            }
        }
        values.retain(|key, _| !ambiguous.contains(key));
        Ok(values)
    }

    fn columns(
        &self,
        matched: &[Option<&[String]>],
        include: impl Fn(&str) -> bool,
    ) -> Vec<Column> {
        self.header
            .iter()
            .enumerate()
            .filter(|(_, name)| include(name))
            .map(|(index, name)| {
                (
                    name.clone(),
                    matched
                        .iter()
                        .map(|row| row.map_or_else(String::new, |row| row[index].clone()))
                        .collect(),
                )
            })
            .collect()
    }
}

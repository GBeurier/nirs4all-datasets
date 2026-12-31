// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! OSSL 1.3. Preserve the native grid and join exact within-collection layer keys.
use super::{invalid, Block, BrowserFile, Column, Result};
use csv::StringRecord;
use flate2::read::MultiGzDecoder;
use std::collections::{HashMap, HashSet};

const LAYER: &str = "id.layer_local_c";
const SAMPLE: &str = "id.sample_local_c";
const SCAN: &str = "scan.id_local_c";
const CODE: &str = "dataset.code_ascii_txt";

fn layout(id: &str) -> Option<(&'static str, &'static str, &'static str, i32, i32, usize)> {
    Some(match id {
        "soil_ossl13_lf_bra_vswir" => ("LF_BRA", "visnir", "ref", 450, 2150, 0),
        "soil_ossl13_gpkor_nir" => ("GPKOR", "nir", "ref", 1400, 2500, 0),
        "soil_ossl13_hlf_can_mir" => ("HLF_CAN", "mir", "abs", 600, 4000, 12),
        "soil_ossl13_pf_nzl_mir" => ("PF_NZL", "mir", "abs", 4000, 600, 0),
        "soil_ossl13_ws_swind_mir" => ("WS_SWIND", "mir", "bc.abs", 600, 4000, 0),
        _ => return None,
    })
}
pub(super) fn supports(id: &str) -> bool {
    layout(id).is_some()
}

struct Table {
    columns: StringRecord,
    rows: Vec<StringRecord>,
}
impl Table {
    fn read(file: &BrowserFile) -> Result<Self> {
        let mut reader = csv::Reader::from_reader(MultiGzDecoder::new(file.bytes.as_slice()));
        let columns = reader.headers().map_err(invalid)?.clone();
        let rows = reader
            .records()
            .collect::<std::result::Result<_, _>>()
            .map_err(invalid)?;
        Ok(Self { columns, rows })
    }
    fn col(&self, key: &str) -> Result<usize> {
        self.columns
            .iter()
            .position(|k| k == key)
            .ok_or_else(|| invalid(format!("Missing OSSL field {key}")))
    }
    fn unique(&self, key: &str) -> Result<HashMap<&str, &StringRecord>> {
        let col = self.col(key)?;
        let mut map = HashMap::new();
        for row in &self.rows {
            if matches!(row[col].trim(), "" | "NA" | "#N/A") || map.insert(&row[col], row).is_some()
            {
                return Err(invalid(format!("Invalid or duplicate OSSL {key}")));
            }
        }
        Ok(map)
    }
}
pub(super) fn project(id: &str, files: &[BrowserFile]) -> Result<Vec<Block>> {
    let (code, kind, quantity, start, end, expected_missing) =
        layout(id).ok_or_else(|| invalid("Unknown soil collection"))?;
    let [x, lab, site] = files else {
        return Err(invalid("Expected OSSL spectra, lab and site tables"));
    };
    let spectra = Table::read(x)?;
    let lab = Table::read(lab)?;
    let mut site = Table::read(site)?;
    let layer = site.col(LAYER)?;
    let collection = site.col(CODE)?;
    if code == "PF_NZL" {
        let sample = site.col(SAMPLE)?;
        site.rows
            .retain(|row| !(&row[layer] == "NA" && &row[sample] == "S40920"));
    }
    let sites = site.unique(LAYER)?;
    let tests = lab.unique(LAYER)?;
    if !tests.keys().all(|k| sites.contains_key(k))
        || site.rows.iter().any(|r| &r[collection] != code)
    {
        return Err(invalid("OSSL collection mismatch"));
    }
    let mut keys = vec![LAYER];
    match code {
        "PF_NZL" => keys.push(SAMPLE),
        "WS_SWIND" => keys.push(SCAN),
        _ => (),
    }
    for key in &keys {
        spectra.unique(key)?;
    }
    let axis = (0..=start.abs_diff(end) / 2)
        .map(|i| f64::from(start + 2 * (i as i32) * (end - start).signum()))
        .collect::<Vec<_>>();
    let labels = axis
        .iter()
        .map(|n| format!("scan_{kind}.{n}_{quantity}"))
        .collect::<Vec<_>>();
    if spectra.columns.iter().ne(keys
        .iter()
        .copied()
        .chain(labels.iter().map(String::as_str)))
    {
        return Err(invalid("Unexpected OSSL spectral layout"));
    }
    let mut x = Vec::new();
    let mut pairs = Vec::new();
    let mut missing = 0;
    for row in &spectra.rows {
        let key = &row[0];
        let site_row = sites.get(key).copied();
        let test = tests.get(key).copied();
        if site_row.is_none() != test.is_none()
            || (code == "PF_NZL"
                && site_row.is_some_and(|r| r[site.col(SAMPLE).unwrap()] != row[1]))
        {
            return Err(invalid("OSSL layer and sample disagree"));
        }
        missing += usize::from(test.is_none());
        pairs.push((site_row, test));
        x.push(
            row.iter()
                .skip(keys.len())
                .map(|s| {
                    s.parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .ok_or_else(|| invalid("Invalid OSSL spectrum"))
                })
                .collect::<Result<Vec<_>>>()?,
        );
    }
    if missing != expected_missing {
        return Err(invalid("Unexpected unmatched OSSL layers"));
    }
    let mut metadata: Vec<Column> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| {
            (
                k.to_string(),
                spectra.rows.iter().map(|r| r[i].to_owned()).collect(),
            )
        })
        .collect();
    for (i, key) in site.columns.iter().enumerate() {
        if keys.contains(&key) {
            continue;
        }
        let values = pairs
            .iter()
            .map(|(row, _)| {
                if key == CODE {
                    code.to_string()
                } else {
                    row.map(|r| &r[i])
                        .filter(|x| *x != "NA")
                        .unwrap_or_default()
                        .into()
                }
            })
            .collect();
        metadata.push((key.into(), values));
    }
    metadata.push((
        "lab_match".into(),
        pairs
            .iter()
            .map(|(_, lab)| {
                if lab.is_some() {
                    "exact".into()
                } else {
                    "unmatched".into()
                }
            })
            .collect(),
    ));
    for (i, key) in lab.columns.iter().enumerate() {
        if key == LAYER {
            continue;
        }
        let values = pairs
            .iter()
            .map(|(_, row)| {
                row.map(|r| &r[i])
                    .filter(|x| *x != "NA")
                    .unwrap_or_default()
                    .into()
            })
            .collect();
        metadata.push((key.into(), values));
    }
    for (name, key) in [("sample_id", SAMPLE), ("observation_id", SCAN)] {
        let source = metadata
            .iter()
            .find(|c| c.0 == key)
            .unwrap_or_else(|| metadata.iter().find(|c| c.0 == LAYER).unwrap());
        let values = source
            .1
            .iter()
            .map(|s| format!("{code}:{s}"))
            .collect::<Vec<_>>();
        if values.iter().collect::<HashSet<_>>().len() != values.len() {
            return Err(invalid("Ambiguous OSSL identity"));
        }
        metadata.insert(0, (name.into(), values));
    }
    Ok(vec![Block {
        name: code.into(),
        x,
        axis,
        metadata,
        targets: vec![],
    }])
}

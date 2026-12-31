// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;

pub(super) fn soil(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut out = vec![];
    for (file, view) in files.iter().zip(["nir_pp", "nir_pe", "atr_pe", "atr_pp"]) {
        let mut csv = csv::Reader::from_reader(file.bytes.as_slice());
        let axis = csv
            .headers()
            .map_err(invalid)?
            .iter()
            .skip(1)
            .map(number)
            .collect::<Result<_>>()?;
        let polymer = view[4..].to_uppercase();
        let mut x = vec![];
        let mut labels = vec![];
        let mut counts = HashMap::new();
        for (i, row) in csv.records().enumerate() {
            let row = row.map_err(invalid)?;
            let level = number(&row[0])?;
            let level_name = format!("{level:?}");
            *counts.entry(level_name.clone()).or_insert(0) += 1;
            let group = if level == 0. {
                "control".into()
            } else {
                format!("{view}-{level_name}")
            };
            let treatment = if level == 0. {
                "control".into()
            } else {
                polymer.clone()
            };
            labels.push(vec![
                format!("{view}-{}", i + 2),
                group,
                polymer.clone(),
                level_name.clone(),
                (i + 2).to_string(),
                level_name,
                treatment,
            ]);
            x.push(row.iter().skip(1).map(number).collect::<Result<_>>()?);
        }
        if counts.len() != 10 || counts.values().any(|&v| v != 30) {
            return Err(invalid("Unexpected soil level replication"));
        }
        out.push(block(
            view,
            axis,
            x,
            cols(
                &[
                    "observation_id",
                    "sample_id",
                    "polymer_series",
                    "source_level",
                    "source_row",
                    "native_polymer_level",
                    "polymer_treatment",
                ],
                labels,
            )?,
        )?);
    }
    Ok(out)
}

pub(super) fn particles(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let mut blocks: Vec<Block> = vec![];
    let shape = regex::Regex::new(r"(?:^|[^A-Za-z])(fiber|fibre|fragment|film)(?:$|[^A-Za-z])")
        .map_err(invalid)?;
    for file in archive(&files[0])?
        .into_iter()
        .filter(|f| f.name.ends_with(".csv"))
    {
        let id = stem(&file.name)?;
        let collection = file
            .name
            .split('/')
            .nth(1)
            .ok_or_else(|| invalid("Missing particle collection"))?;
        let class = shape
            .captures(id)
            .ok_or_else(|| invalid("Missing particle label"))?[1]
            .replace("fiber", "fibre");
        let mut csv = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(file.bytes.as_slice());
        let (mut axis, mut row) = (vec![], vec![]);
        for pair in csv.records() {
            let pair = pair.map_err(invalid)?;
            axis.push(number(&pair[0])?);
            row.push(number(&pair[1])?);
        }
        let values = vec![id.into(), file.name.clone(), collection.into(), class];
        if let Some(b) = blocks.iter_mut().find(|b| b.axis == axis) {
            b.x.push(row);
            for (col, v) in b.metadata.iter_mut().zip(values) {
                col.1.push(v)
            }
        } else {
            blocks.push(block(
                &format!("grid_{}", blocks.len() + 1),
                axis,
                vec![row],
                cols(
                    &["observation_id", "member", "collection", "particle_shape"],
                    vec![values],
                )?,
            )?);
        }
    }
    Ok(blocks)
}

/// The reference is a separate, privately held transcription of Fadda et al.,
/// Table 1, DOI 10.1186/s43591-025-00131-y. Never substitute nominal diameter.
pub(super) fn standards(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let data: HashMap<String, (f64, f64, String)> = serde_json::from_slice(&files[1].bytes)?;
    let mut out = vec![];
    for f in archive(&files[0])?
        .into_iter()
        .filter(|f| f.name.ends_with(".xlsx"))
    {
        let key = stem(&f.name)?;
        let (polymer, size) = key
            .split_once(' ')
            .ok_or_else(|| invalid("Missing polymer size"))?;
        let (diameter, pdi, identity) = data
            .get(key)
            .ok_or_else(|| invalid("Missing DLS reference"))?;
        if polymer != identity {
            return Err(invalid("Polymer identity differs from reference"));
        }
        let t = worksheet(&mut book(&f)?, 0)?;
        let n = count(&t)?.0;
        out.push(block(
            key,
            values(&t, 1..n, 0)?,
            vec![values(&t, 1..n, 1)?],
            cols(
                &[
                    "observation_id",
                    "polymer",
                    "nominal_size_nm",
                    "dls_hydrodynamic_diameter_nm",
                    "dls_pdi",
                    "polymer_identity",
                ],
                vec![vec![
                    key.into(),
                    polymer.into(),
                    size.into(),
                    diameter.to_string(),
                    pdi.to_string(),
                    identity.clone(),
                ]],
            )?,
        )?);
    }
    Ok(out)
}

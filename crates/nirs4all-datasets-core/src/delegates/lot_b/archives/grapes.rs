// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::workbooks::{sheet_table, workbook};
use super::super::*;
use calamine::Reader;
use std::path::Path;

struct GrapeReference {
    region: [String; 3],
    replicate: String,
    worksheet: String,
    population: &'static str,
    genotype: String,
}

type Inventory = HashMap<(String, i64), Option<GrapeReference>>;

fn lookup(files: &[BrowserFile]) -> Result<Inventory> {
    let plans: [(&str, &[(&str, &str)]); 4] = [
        (
            "feuilles_final.xlsx",
            &[
                ("CC279", "p279_leaves_2020"),
                ("Diallel-blocA", "blocA"),
                ("Diallel-blocB", "blocB"),
            ],
        ),
        (
            "feuille_2021.xlsx",
            &[
                ("CC279", "p279_leaves_2021"),
                ("Diallel_BlocA", "Diallel_Leaves_2021_BlocA"),
                ("Diallel_BlocB", "Diallel_Leaves_2021_BlocB"),
                ("Diallel_BlocBnouveau", "Diallel_Leaves_2021_BlocBnouveau"),
            ],
        ),
        (
            "bois_final.xlsx",
            &[
                ("CC279", "p279_wood_2020"),
                ("Diallel-blocA", "diallel_wood_2020"),
                ("Diallel-blocB", "diallel_wood_2020"),
            ],
        ),
        (
            "bois_2021.xlsx",
            &[
                ("CC279", "p279_wood_2021"),
                ("Diallel-blocA", "Diallele Bloc A 2021"),
                ("Diallel-blocB", "Diallele Bloc B 2021"),
                ("Diallel-blocB-2020", "Diallele_BlocB_nouveau"),
            ],
        ),
    ];
    let mut lookup = Inventory::new();
    for (name, sheets) in plans {
        let file = find_file(files, &format!("tableau manip NIRS-{name}"))?;
        let mut book = workbook(file)?;
        for &(sheet, folder) in sheets {
            let data = sheet_table(&book.worksheet_range(sheet).map_err(invalid)?, 0)?;
            let id = data.column("Id")?;
            let region = [
                data.column("Bloc")?,
                data.column("Rang")?,
                data.column("Plac").or_else(|_| data.column("Placette"))?,
            ];
            let replicate: Vec<_> = data
                .headers
                .iter()
                .enumerate()
                .filter(|(_, key)| key.starts_with("NIRS_"))
                .collect();
            if replicate.len() != 4 {
                return Err(invalid(
                    "Expected four original NIRS planning worksheet columns",
                ));
            }
            let population = if sheet == "CC279" { "CC279" } else { "Diallel" };
            for (replicate, label) in replicate {
                for row in &data.rows {
                    let Ok(scan) = number(&row[replicate]) else {
                        continue;
                    };
                    if scan.is_nan() {
                        continue;
                    }
                    if !scan.is_finite()
                        || scan.fract() != 0.0
                        || !(0.0..=(1u64 << 53) as f64).contains(&scan)
                    {
                        return Err(invalid(
                            "Unexpected non-integral original grape scan identifier",
                        ));
                    }
                    let data = (!missing(&row[id])).then(|| GrapeReference {
                        region: region.map(|column| row[column].clone()),
                        worksheet: format!("{name}/{sheet}"),
                        replicate: label.clone(),
                        population,
                        genotype: format!("{population}:{}", row[id].trim()),
                    });
                    lookup
                        .entry((folder.into(), scan as i64))
                        .and_modify(|mapped| *mapped = None)
                        .or_insert(data);
                }
            }
        }
    }
    Ok(lookup)
}

pub(in crate::delegates::lot_b) fn grapes(files: &[BrowserFile]) -> Result<Vec<Block>> {
    let lookup = lookup(files)?;
    let axis: Vec<_> = (350..=2500).map(f64::from).collect();
    let mut blocks = Vec::new();
    let mut matched = 0;
    for file in files.iter().filter(|file| file.name.ends_with(".zip")) {
        let mut zip = archive(file)?;
        let base = Path::new(&file.name)
            .file_name()
            .and_then(|path| path.to_str())
            .ok_or_else(|| invalid("Missing original grape archive name"))?;
        let campaign = base.trim_end_matches(".zip");
        let mut matrix = Vec::new();
        let mut metadata: Columns = [
            "asd_member",
            "folder",
            "scan",
            "Bloc",
            "Rang",
            "Plac",
            "replicate",
            "worksheet",
            "population",
            "genotype",
            "campaign",
            "group_id",
        ]
        .into_iter()
        .map(|name| (name.into(), Vec::new()))
        .collect();
        let mut seen = HashSet::new();
        for index in 0..zip.len() {
            let name = entry_name(&zip, index)?.into_owned();
            if !name.to_ascii_lowercase().ends_with(".asd") {
                continue;
            }
            let path = Path::new(&name);
            let folder = path
                .parent()
                .and_then(Path::file_name)
                .and_then(|part| part.to_str())
                .ok_or_else(|| invalid("Missing original grape scan folder"))?;
            let scan = path
                .file_stem()
                .and_then(|part| part.to_str())
                .and_then(|stem| stem.strip_prefix("Spectrum"))
                .ok_or_else(|| invalid("Missing original grape scan filename sequence"))?
                .parse::<i64>()
                .map_err(invalid)?;
            let key = (folder.to_string(), scan);
            if !seen.insert(key.clone()) {
                return Err(invalid("Ambiguous original grape archive scan key"));
            }
            let payload = member(&mut zip, index)?;
            if payload.len() >= 1_000_000 {
                return Err(invalid("Unexpected original ASD payload size"));
            }
            let base = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| invalid("Missing native ASD member filename"))?;
            let records = nirs4all_formats::open_bytes(base, &payload).map_err(invalid)?;
            let [mut record] = <[_; 1]>::try_from(records)
                .map_err(|_| invalid("Expected one native ASD record"))?;
            let raw = record
                .signals
                .remove("raw")
                .ok_or_else(|| invalid("Missing native ASD raw signal"))?;
            if record.signal_type != nirs4all_formats::SignalType::RawCounts
                || raw.axis.values != axis
            {
                return Err(invalid("Unexpected original grape ASD signal type or axis"));
            }
            matrix.push(raw.values);
            let mut fields = vec![name, key.0.clone(), scan.to_string()];
            let reference = lookup.get(&key).and_then(Option::as_ref);
            let group = if let Some(reference) = reference {
                matched += 1;
                fields.extend(reference.region.iter().cloned());
                fields.extend([
                    reference.replicate.clone(),
                    reference.worksheet.clone(),
                    reference.population.into(),
                    reference.genotype.clone(),
                ]);
                reference.genotype.as_str()
            } else {
                fields.extend(std::iter::repeat_n(String::new(), 7));
                "unlinked"
            };
            fields.extend([campaign.into(), group.into()]);
            for ((_, column), value) in metadata.iter_mut().zip(fields) {
                column.push(value);
            }
        }
        blocks.push(block(
            base,
            axis.clone(),
            matrix,
            metadata,
            None,
            &["genotype"],
        )?);
    }
    if matched != 30_153 {
        return Err(invalid("Unexpected original grape genotype join coverage"));
    }
    Ok(blocks)
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use super::super::*;
use regex::Regex;
use std::path::Path;

struct References {
    fields: Table,
    targets: Vec<String>,
}

fn references(
    zip: &mut super::super::super::lot_c::Archive<'_>,
) -> Result<HashMap<&'static str, Vec<References>>> {
    let details = [
        ("XRF_Major_elements_lab", "mineral", "xrf", 4),
        ("ICPMS_Trace_elements_lab", "mineral", "icp", 3),
        ("pXRF_in_situ", "mineral", "field_xrf", 6),
        ("XRD_lab", "mineral", "xrd", 8),
        ("AMD_lab", "water", "amd", 4),
        ("Dissolved_elements_traces_lab", "water", "dissolved", 3),
        (
            "Multiparameter_water_quality_in_situ",
            "water",
            "field_water",
            11,
        ),
    ];
    let sanitize = Regex::new(r"\W+").map_err(invalid)?;
    let censorship = Regex::new(r"^(?:<(?:DL|\d+(?:[.,]\d+)?)|-|)$").map_err(invalid)?;
    let mut groups = HashMap::<_, Vec<References>>::new();
    for (stem, kind, prefix, header) in details {
        let index = one_member(zip, &format!("/{stem}.csv"))?;
        let data = member(zip, index)?;
        let mut table = read_table(&data, b';', header, false, true)?;
        if prefix == "xrd" {
            table.rows.truncate(26);
        }
        if !table.headers[0].eq_ignore_ascii_case("sample_code") {
            return Err(invalid("Missing original geochemical sample code"));
        }
        let expected = if kind == "mineral" {
            (1..=27)
                .filter(|&i| i != 15)
                .map(|i| format!("STP{i}"))
                .collect::<HashSet<_>>()
        } else {
            (1..=9).map(|i| format!("WS{i}")).collect()
        };
        let observed: HashSet<_> = table.rows.iter().map(|row| row[0].clone()).collect();
        if observed.len() != table.rows.len()
            || !expected.is_subset(&observed)
            || (kind == "mineral" && expected != observed)
            || (kind == "water" && observed.len() != 18)
        {
            return Err(invalid("Unexpected original geochemical sample keys"));
        }
        table.rows.retain(|row| expected.contains(&row[0]));
        if prefix == "icp" {
            let units = table.column("Units")?;
            if !table.rows.iter().all(|row| row[units] == "ppm") {
                return Err(invalid(
                    "Unexpected original geochemical trace element unit",
                ));
            }
        }
        let mut fields = Table {
            headers: vec!["lab_code".into()],
            rows: table.rows.iter().map(|row| vec![row[0].clone()]).collect(),
        };
        let mut targets = Vec::new();
        let mut used = HashSet::new();
        for (k, label) in table.headers.iter().skip(1).enumerate() {
            let data = || table.rows.iter().map(|row| row[k + 1].as_str());
            if !data().any(|value| !value.is_empty()) || (label == "pH" && prefix == "amd") {
                continue;
            }
            let name = format!(
                "{prefix}_{}",
                sanitize.replace_all(label, "_").trim_matches('_')
            );
            if !used.insert(name.clone()) {
                return Err(invalid("Ambiguous original geochemical field name"));
            }
            let eligible = (prefix == "xrf" && k < 10)
                || (prefix == "icp" && (1..=53).contains(&k))
                || (prefix == "amd" && ((2..=13).contains(&k) || label == "DOC_[mg/l]"))
                || prefix == "dissolved";
            if !eligible {
                fields.headers.push(name);
                for (raw, row) in data().zip(&mut fields.rows) {
                    row.push(raw.into());
                }
                continue;
            }
            let unit = match prefix {
                "xrf" => "%",
                "icp" => "ppm",
                _ => label
                    .rsplit('[')
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches(']'),
            };
            if !matches!(unit, "%" | "ppm" | "mg/l" | "μg/l" | "μS/cm") {
                return Err(invalid(format!(
                    "Unexpected original geochemical unit {unit:?}"
                )));
            }
            let mut numbers = Vec::with_capacity(fields.rows.len());
            let mut masked = false;
            for raw in data() {
                if censorship.is_match(raw) {
                    masked = true;
                    numbers.push(String::new());
                } else {
                    if !number(raw)?.is_finite() {
                        return Err(invalid("Original geochemical value is nonfinite"));
                    }
                    numbers.push(raw.into());
                }
            }
            if masked {
                fields.headers.push(format!("{name}_native"));
                for (raw, row) in data().zip(&mut fields.rows) {
                    row.push(raw.into());
                }
            }
            if numbers.iter().any(|value| !value.is_empty()) {
                targets.push(name.clone());
                fields.headers.push(name);
                for (value, row) in numbers.into_iter().zip(&mut fields.rows) {
                    row.push(value);
                }
            }
        }
        groups
            .entry(kind)
            .or_default()
            .push(References { fields, targets });
    }
    Ok(groups)
}

pub(in crate::delegates::lot_b) fn drainage(file: &BrowserFile) -> Result<Vec<Block>> {
    let mut zip = archive(file)?;
    let codes = Regex::new(r"^(STP|WS)0+([1-9])").map_err(invalid)?;
    let chem = references(&mut zip)?;
    let mineral = one_member(&zip, "/pH_lab.csv")?;
    let water = one_member(&zip, "/AMD_lab.csv")?;
    let mineral = read_table(&member(&mut zip, mineral)?, b';', 2, false, false)?;
    let water = read_table(&member(&mut zip, water)?, b';', 4, false, false)?;
    let mut blocks = Vec::new();
    let mut new_targets = HashSet::new();
    let mut calibration = 0;
    for index in 0..zip.len() {
        let name = entry_name(&zip, index)?.into_owned();
        if !name.ends_with(".csv") || (!name.contains("VNIR") && !name.contains("LWIR")) {
            continue;
        }
        let data = member(&mut zip, index)?;
        let text = std::str::from_utf8(&data)
            .map_err(invalid)?
            .trim_start_matches('\u{feff}');
        let skip = text
            .lines()
            .position(|line| line.starts_with("Wave"))
            .ok_or_else(|| invalid("Missing original geochemistry spectral axis header"))?;
        let spectra = read_table(text.as_bytes(), b';', skip, false, false)?;
        let base = Path::new(&name)
            .file_name()
            .and_then(|path| path.to_str())
            .ok_or_else(|| invalid("Missing original geochemistry spectrum filename"))?;
        let kind = if base.starts_with("Water_") {
            "water"
        } else {
            "mineral"
        };
        let reference = if kind == "water" { &water } else { &mineral };
        let kept: Vec<_> = (0..spectra.headers.len())
            .filter(|&col| spectra.rows.iter().any(|row| !row[col].is_empty()))
            .collect();
        let scan_names: Vec<_> = kept
            .iter()
            .skip(1)
            .map(|&field| spectra.headers[field].clone())
            .collect();
        let sample_ids: Vec<_> = scan_names
            .iter()
            .map(|name| codes.replace(name, "${1}${2}").into_owned())
            .collect();
        if sample_ids.iter().collect::<HashSet<_>>().len() != sample_ids.len()
            || sample_ids.iter().any(String::is_empty)
        {
            return Err(invalid(
                "Missing or repeated original geochemistry measurement keys",
            ));
        }
        let ph_name = format!("{kind}_pH");
        let labels = reference.lookup(&[0])?;
        let ph = sample_ids
            .iter()
            .map(|code| {
                let value = labels
                    .get(&vec![code.as_str()])
                    .map_or("", |row| row[1].as_str());
                if value.is_empty() && code != "STP15" {
                    return Err(invalid("Unmatched original geochemistry pH"));
                }
                Ok(value.to_string())
            })
            .collect::<Result<_>>()?;
        let mut metadata = vec![
            ("scan_code".into(), scan_names),
            ("lab_code".into(), sample_ids.clone()),
            ("material".into(), vec![kind.into(); sample_ids.len()]),
            (ph_name.clone(), ph),
        ];
        let keys = Table {
            headers: vec!["lab_code".into()],
            rows: sample_ids.iter().map(|code| vec![code.clone()]).collect(),
        };
        let rows: Vec<_> = (0..keys.rows.len()).collect();
        let mut targets = vec![ph_name];
        for source in &chem[kind] {
            let labs = source.fields.lookup(&[0])?;
            if sample_ids.iter().any(|code| {
                !(labs.contains_key(&vec![code.as_str()])
                    || code == "STP15" && name.contains("insitu"))
            }) {
                return Err(invalid(
                    "Original geochemistry spectra do not match exact lab keys",
                ));
            }
            let columns: Vec<_> = (1..source.fields.headers.len()).collect();
            metadata.extend(join(
                &keys,
                &source.fields,
                &[0],
                &[0],
                &rows,
                &columns,
                false,
            )?);
            targets.extend(source.targets.iter().cloned());
            new_targets.extend(source.targets.iter().cloned());
        }
        let mut flagged = Vec::new();
        for (row, code) in sample_ids.iter().enumerate() {
            let is_calibration = code == "STP15";
            if is_calibration
                && metadata
                    .iter()
                    .any(|(name, values)| targets.contains(name) && !values[row].is_empty())
            {
                return Err(invalid(
                    "Image calibration profile has an unexpected geochemical target",
                ));
            }
            calibration += usize::from(is_calibration);
            flagged.push(is_calibration.to_string());
        }
        metadata.push(("image_calibration_only".into(), flagged));
        let axis_field = *kept
            .first()
            .ok_or_else(|| invalid("Missing original geochemistry axis"))?;
        let data: Vec<_> = spectra
            .rows
            .iter()
            .filter(|row| row.iter().any(|field| !field.is_empty()))
            .collect();
        let axis = data
            .iter()
            .map(|row| numeric(&row[axis_field]))
            .collect::<Result<_>>()?;
        let x = kept
            .iter()
            .skip(1)
            .map(|&field| data.iter().map(|row| numeric(&row[field])).collect())
            .collect::<Result<_>>()?;
        let declared: Vec<_> = targets.iter().map(String::as_str).collect();
        blocks.push(block(base, axis, x, metadata, Some(sample_ids), &declared)?);
    }
    if new_targets.len() != 81 || calibration != 1 {
        return Err(invalid(
            "Unexpected original geochemical target or calibration coverage",
        ));
    }
    Ok(blocks)
}

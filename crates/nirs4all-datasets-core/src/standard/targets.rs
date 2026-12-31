// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Project declared targets from verified standardized M/Y tables.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use crate::browser::metadata;
use crate::{Error, Result};

const OBSERVATION_ID: &str = "observation_id";

pub(super) fn select(
    id: &str,
    descriptor: &Value,
    x_keys: &[String],
    m: &[Vec<String>],
    y: &[Vec<String>],
) -> Result<(Vec<Vec<String>>, bool)> {
    let contract = &metadata()["standard_contracts"][id];
    project(
        id,
        descriptor,
        x_keys,
        m,
        y,
        contract["paired_targets"] == true,
    )
}

fn project(
    id: &str,
    descriptor: &Value,
    x_keys: &[String],
    m: &[Vec<String>],
    y: &[Vec<String>],
    declared_pairing: bool,
) -> Result<(Vec<Vec<String>>, bool)> {
    let targets: Vec<_> = descriptor["variables"]
        .as_array()
        .ok_or_else(|| refusal(id, "missing variable declarations"))?
        .iter()
        .filter(|variable| variable["role"] == "target")
        .collect();
    let mut header = vec![OBSERVATION_ID.to_string()];
    if targets.is_empty() {
        return Ok((vec![header], false));
    }

    let m_key = column(id, m, OBSERVATION_ID)?;
    let y_key = column(id, y, OBSERVATION_ID)?;
    let m_rows = keyed_rows(id, "M", m, m_key)?;
    let mut y_rows = keyed_rows(id, "Y", y, y_key)?;
    let row_pairing = y_key.is_none()
        && declared_pairing
        && m_key.is_some_and(|key| {
            y.len() == m.len()
                && m.len() == x_keys.len() + 1
                && m[1..]
                    .iter()
                    .zip(x_keys)
                    .all(|(row, x)| row.get(key) == Some(x))
        });
    if row_pairing {
        y_rows = m[1..]
            .iter()
            .zip(&y[1..])
            .map(|(row, target)| (row[m_key.unwrap()].as_str(), target))
            .collect();
    }

    let mut projection = Vec::new();
    let mut names = BTreeSet::from([OBSERVATION_ID]);
    let mut uses_m = false;
    let mut uses_y = false;
    for target in targets {
        let name = target["name"]
            .as_str()
            .ok_or_else(|| refusal(id, "target declaration has no name"))?;
        if !names.insert(name) {
            return Err(refusal(
                id,
                format!("conflicting target output name {name:?}"),
            ));
        }
        let y_column = target_column(id, y, target, name)?;
        let location = if let Some(index) = y_column.filter(|_| y_key.is_some() || row_pairing) {
            uses_y = true;
            (&y_rows, index)
        } else if let Some(index) = target_column(id, m, target, name)?.filter(|_| m_key.is_some())
        {
            uses_m = true;
            (&m_rows, index)
        } else if y_column.is_some() {
            return Err(refusal(id, format!(
                "target {name:?} has no observation ID and no verified M/X order under the declared Y/M pairing"
            )));
        } else {
            return Err(refusal(
                id,
                format!("declared target {name:?} has no keyed source column"),
            ));
        };
        header.push(name.to_string());
        projection.push((target, location));
    }

    // M and keyed Y can cover more than this source. Keep every observed key
    // for the IO join, while checking coverage for each contributing table.
    for (used, role, rows) in [(uses_m, "M", &m_rows), (uses_y, "Y", &y_rows)] {
        if used && x_keys.iter().any(|key| !rows.contains_key(key.as_str())) {
            return Err(refusal(
                id,
                format!("{role} targets do not cover the selected spectral observations"),
            ));
        }
    }
    let keys: BTreeSet<_> = projection
        .iter()
        .flat_map(|(_, (rows, _))| rows.keys().copied())
        .collect();
    let mut output = Vec::with_capacity(keys.len() + 1);
    output.push(header);
    for key in keys {
        let mut row = vec![key.to_string()];
        for (target, (rows, index)) in &projection {
            let value = match rows.get(key) {
                Some(raw) => raw
                    .get(*index)
                    .ok_or_else(|| refusal(id, "a target source row does not match its header"))?,
                None => {
                    row.push(String::new());
                    continue;
                }
            };
            row.push(normalize(id, target, key, value)?);
        }
        output.push(row);
    }
    Ok((output, uses_y && row_pairing))
}

fn target_column(
    id: &str,
    table: &[Vec<String>],
    target: &Value,
    name: &str,
) -> Result<Option<usize>> {
    let declared = column(id, table, name)?;
    if let Some(original) = target["original_name"]
        .as_str()
        .filter(|original| *original != name)
    {
        let source = column(id, table, original)?;
        if declared.is_some() && source.is_some() {
            return Err(refusal(
                id,
                format!("ambiguous columns for target {name:?} and its source alias {original:?}"),
            ));
        }
        return Ok(source.or(declared));
    }
    Ok(declared)
}

fn column(id: &str, table: &[Vec<String>], name: &str) -> Result<Option<usize>> {
    let Some(header) = table.first() else {
        return Ok(None);
    };
    let mut matches = header
        .iter()
        .enumerate()
        .filter(|(_, field)| *field == name);
    let first = matches.next().map(|(index, _)| index);
    if matches.next().is_some() {
        return Err(refusal(id, format!("duplicate column {name:?}")));
    }
    Ok(first)
}

fn keyed_rows<'a>(
    id: &str,
    role: &str,
    table: &'a [Vec<String>],
    index: Option<usize>,
) -> Result<HashMap<&'a str, &'a Vec<String>>> {
    let Some(index) = index else {
        return Ok(HashMap::new());
    };
    let mut keys = HashMap::with_capacity(table.len() - 1);
    for row in &table[1..] {
        let key = row
            .get(index)
            .filter(|key| !key.trim().is_empty())
            .ok_or_else(|| refusal(id, format!("{role} has an empty observation ID")))?;
        if keys.insert(key.as_str(), row).is_some() {
            return Err(refusal(
                id,
                format!("{role} has a duplicate observation ID"),
            ));
        }
    }
    Ok(keys)
}

fn normalize(id: &str, target: &Value, key: &str, value: &str) -> Result<String> {
    let text = value.trim();
    if text.is_empty()
        || target["missing_values"].as_array().is_some_and(|tokens| {
            let lower = text.to_lowercase();
            tokens
                .iter()
                .filter_map(Value::as_str)
                .any(|token| token.to_lowercase() == lower)
        })
    {
        return Ok(String::new());
    }
    if target["type"] != "numeric" {
        return Ok(value.to_string());
    }

    // The standardized exports use NA for empty numeric cells. The curation
    // vocabulary also recognizes the dash used by the forage reference table.
    if matches!(
        text.to_ascii_lowercase().as_str(),
        "na" | "nan"
            | "null"
            | "<na>"
            | "nat"
            | "n/a"
            | "nodata"
            | "no data"
            | "missing"
            | "unknown"
            | "not measured"
            | "not provided"
            | "not available"
            | "-"
            | "--"
    ) {
        return Ok(String::new());
    }
    let decimal = target["decimal_separator"].as_str().unwrap_or(",");
    let numeric = numeric_lexeme(text, decimal, target["thousands_separator"].as_str())
        .filter(|lexeme| lexeme.parse::<f64>().is_ok_and(f64::is_finite))
        .ok_or_else(|| {
            refusal(
                id,
                format!(
                    "invalid or censored numeric target {:?} for observation {key:?}",
                    target["name"].as_str().unwrap()
                ),
            )
        })?;
    if target["numeric_sentinels"]
        .as_array()
        .is_some_and(|sentinels| {
            let value = numeric.parse::<f64>().unwrap();
            sentinels
                .iter()
                .any(|sentinel| sentinel.as_f64() == Some(value))
        })
    {
        return Ok(String::new());
    }
    Ok(numeric.into_owned())
}

fn numeric_lexeme<'a>(
    value: &'a str,
    decimal: &str,
    thousands: Option<&str>,
) -> Option<Cow<'a, str>> {
    let mut text = Cow::Borrowed(value);
    if let Some(separator) = thousands {
        if separator == decimal || separator.is_empty() {
            return None;
        }
        let unsigned = value.trim_start_matches(['+', '-']);
        let mantissa = unsigned.split(['e', 'E']).next()?;
        let integer = mantissa.split(decimal).next()?;
        if integer.contains(separator) {
            let mut groups = integer.split(separator);
            let first = groups.next()?;
            if !(1..=3).contains(&first.len())
                || !first.bytes().all(|byte| byte.is_ascii_digit())
                || groups.any(|group| {
                    group.len() != 3 || !group.bytes().all(|byte| byte.is_ascii_digit())
                })
            {
                return None;
            }
        }
        let remainder = &unsigned[integer.len()..];
        if remainder.contains(separator) {
            return None;
        }
        text = Cow::Owned(value.replace(separator, ""));
    }
    if decimal != "." && text.contains(decimal) {
        if decimal.is_empty() || text.contains('.') {
            return None;
        }
        text = Cow::Owned(text.replace(decimal, "."));
    }
    Some(text)
}

fn refusal(id: &str, message: impl std::fmt::Display) -> Error {
    Error::NotFetchable(format!("{id}: {message}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::project;

    fn rows<const N: usize>(data: &[[&str; N]]) -> Vec<Vec<String>> {
        data.iter()
            .map(|row| row.iter().map(|cell| (*cell).into()).collect())
            .collect()
    }

    #[test]
    fn keyed_targets_keep_other_sources_and_project_declared_names_and_order() {
        let descriptor = json!({"variables": [
            {"name": "label", "role": "target", "type": "categorical"},
            {"name": "length_mm", "original_name": "length", "role": "target", "type": "numeric", "unit": "mm"},
            {"name": "aux", "role": "metadata"},
        ]});
        let y = rows(&[
            ["aux", "length", "observation_id", "label"],
            ["extra", "15,25", "other", "NA"],
            ["other", "3.5", "chosen", "treatment"],
        ]);
        assert_eq!(
            project("fixture", &descriptor, &["chosen".into()], &[], &y, false)
                .unwrap()
                .0,
            rows(&[
                ["observation_id", "label", "length_mm"],
                ["chosen", "treatment", "3.5"],
                ["other", "NA", "15.25"],
            ])
        );
    }

    #[test]
    fn keyless_targets_require_both_a_declared_pairing_and_exact_m_x_order() {
        let descriptor = json!({"variables": [{"name": "y", "role": "target", "type": "numeric"}]});
        let m = rows(&[["observation_id", "other"], ["b", "q"], ["a", "p"]]);
        let y = rows(&[["y"], ["10"], ["20"]]);
        let keys = ["b".into(), "a".into()];
        assert!(project("fixture", &descriptor, &keys, &m, &y, false).is_err());
        assert!(project(
            "fixture",
            &descriptor,
            &["a".into(), "b".into()],
            &m,
            &y,
            true
        )
        .is_err());
        assert!(project("fixture", &descriptor, &["a".into()], &m, &y, true).is_err());
        assert_eq!(
            project("fixture", &descriptor, &keys, &m, &y, true)
                .unwrap()
                .0,
            rows(&[["observation_id", "y"], ["a", "20"], ["b", "10"]])
        );
    }

    #[test]
    fn keyed_m_target_is_used_when_y_has_no_verified_keys() {
        let descriptor =
            json!({"variables": [{"name": "class", "role": "target", "type": "categorical"}]});
        let m = rows(&[["class", "observation_id"], ["A", "two"], ["B", "one"]]);
        let y = rows(&[["class"], ["unknown"], ["unknown"]]);
        let keys = ["one".into()];
        assert_eq!(
            project("fixture", &descriptor, &keys, &m, &y, false)
                .unwrap()
                .0,
            rows(&[["observation_id", "class"], ["one", "B"], ["two", "A"]])
        );
    }

    #[test]
    fn numeric_targets_preserve_precision_and_use_declared_dialect_and_sentinels() {
        let descriptor = json!({"variables": [
            {"name": "y", "role": "target", "type": "numeric", "decimal_separator": ",",
             "thousands_separator": ".", "numeric_sentinels": [-999.0], "missing_values": ["missing now"]},
        ]});
        let mut y = rows(&[
            ["observation_id", "y"],
            ["a", "1.023,456789012345"],
            ["b", "-999,0"],
            ["c", "MiSSing nOw"],
        ]);
        let keys = ["a".into(), "b".into(), "c".into()];
        assert_eq!(
            project("fixture", &descriptor, &keys, &[], &y, false)
                .unwrap()
                .0,
            rows(&[
                ["observation_id", "y"],
                ["a", "1023.456789012345"],
                ["b", ""],
                ["c", ""]
            ])
        );
        for malformed in ["<0,1", "3.14", "1.2,0", "inf"] {
            y[1][1] = malformed.into();
            assert!(project("fixture", &descriptor, &keys, &[], &y, false).is_err());
        }
    }

    #[test]
    fn keyed_target_without_selected_observation_refuses_even_if_other_tables_have_it() {
        let descriptor = json!({"variables": [
            {"name": "met", "role": "target", "type": "numeric"},
            {"name": "response", "role": "target", "type": "numeric"},
        ]});
        let m = rows(&[["observation_id", "met"], ["a", "1"]]);
        let y = rows(&[["observation_id", "response"], ["b", "2"]]);
        assert!(project("fixture", &descriptor, &["a".into()], &m, &y, false).is_err());
    }
}

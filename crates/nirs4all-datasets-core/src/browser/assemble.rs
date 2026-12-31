// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

use std::collections::{BTreeMap, HashMap};

use nirs4all_io_core::materialize::{
    assemble_in_memory, effective_params, AssembledDataset, InMemorySource, SourcePayload,
};
use nirs4all_io_core::spec::dataset_spec::{DatasetSpec, LoadingParams};
use nirs4all_io_core::spec::enums::PartitionBy;
use serde::Deserialize;
use serde_json::Value;

use super::BrowserPrepared;
use crate::{Error, Result};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordSet {
    source: String,
    #[serde(default, rename = "format")]
    _format: Option<String>,
    #[serde(default)]
    member: Option<Value>,
    records: Vec<Value>,
}

type Bindings = BTreeMap<String, Vec<(Option<Value>, Option<SourcePayload>)>>;

impl BrowserPrepared {
    /// Assemble prepared tabular bytes and decoded spectral records using IO.
    ///
    /// The spec refers to exact supplied logical names. A decoded record set
    /// with a `member` binds that member of its named source. Archives and
    /// other binary formats must be decoded by the relevant owner before
    /// supplying prepared inputs.
    ///
    /// The preparation receipt is separate from the assembled data. Retain
    /// `provenance` before consuming this value when the receipt is needed.
    pub fn assemble(self) -> Result<AssembledDataset> {
        if self
            .spec
            .get("schema")
            .is_some_and(|schema| !schema.is_null())
        {
            return Err(Error::InvalidArgument(
                "Prepared assembly requires an IO DatasetSpec".into(),
            ));
        }
        let spec = DatasetSpec::from_value(&self.spec)
            .map_err(|error| Error::InvalidArgument(error.to_string()))?;
        if spec
            .partitions
            .as_ref()
            .is_some_and(|partitions| partitions.by == Some(PartitionBy::IndexFile))
            || spec
                .folds
                .as_ref()
                .and_then(|folds| folds.file.as_deref())
                .is_some_and(|file| !file.is_empty())
        {
            return Err(Error::InvalidArgument(
                "Prepared assembly does not supply external partition or fold files".into(),
            ));
        }

        let mut bindings = Bindings::new();
        for source in &spec.sources {
            let params = effective_params(&spec.params, &source.params);
            declare(&mut bindings, &source.input, &params)?;
            for variation in &source.variations {
                let params = effective_params(&params, &variation.params);
                declare(&mut bindings, &variation.input, &params)?;
            }
        }
        if bindings.is_empty() {
            return Err(Error::InvalidArgument(
                "Prepared assembly requires at least one named input".into(),
            ));
        }

        for file in self.files {
            bind(
                &mut bindings,
                &file.name,
                None,
                SourcePayload::Bytes(file.bytes),
            )?;
        }
        for encoded in self.record_sets {
            let set: RecordSet = serde_json::from_value(encoded)?;
            bind(
                &mut bindings,
                &set.source,
                set.member.as_ref(),
                SourcePayload::Records(set.records),
            )?;
        }
        let sources = bindings
            .into_iter()
            .map(|(name, bindings)| {
                let mut payloads = bindings
                    .into_iter()
                    .map(|(member, payload)| {
                        let payload = payload.ok_or_else(|| {
                            Error::InvalidArgument(format!(
                                "Missing prepared input {}",
                                input_label(&name, member.as_ref())
                            ))
                        })?;
                        Ok((member, payload))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let payload = if payloads.len() == 1 && payloads[0].0.is_none() {
                    payloads.remove(0).1
                } else {
                    SourcePayload::Members(payloads)
                };
                Ok(InMemorySource { name, payload })
            })
            .collect::<Result<Vec<_>>>()?;
        assemble_in_memory(&spec, &sources, &HashMap::new(), None)
            .map_err(|error| Error::InvalidArgument(error.to_string()))
    }
}

fn declare(bindings: &mut Bindings, input: &Value, params: &LoadingParams) -> Result<()> {
    let inputs = input
        .as_array()
        .map_or_else(|| std::slice::from_ref(input), Vec::as_slice);
    if inputs.is_empty() {
        return Err(Error::InvalidArgument(
            "Prepared sources need explicit logical input names".into(),
        ));
    }
    let member = params
        .format
        .values
        .get("member")
        .filter(|value| !value.is_null());
    if let Some(member) = member {
        if member.as_u64().is_none() && member.as_str().is_none_or(|name| name.trim().is_empty()) {
            return Err(Error::InvalidArgument(
                "Prepared member selectors require a name or nonnegative index".into(),
            ));
        }
    }

    for input in inputs {
        let name = input
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| {
                Error::InvalidArgument("Prepared sources need explicit logical input names".into())
            })?;
        let slots = bindings.entry(name.to_owned()).or_default();
        if !slots.iter().any(|(key, _)| key.as_ref() == member) {
            slots.push((member.cloned(), None));
        }
    }
    Ok(())
}

fn bind(
    bindings: &mut Bindings,
    name: &str,
    member: Option<&Value>,
    payload: SourcePayload,
) -> Result<()> {
    let (_, slot) = bindings
        .get_mut(name)
        .and_then(|slots| slots.iter_mut().find(|(key, _)| key.as_ref() == member))
        .ok_or_else(|| {
            Error::InvalidArgument(format!(
                "Undeclared prepared input {}",
                input_label(name, member)
            ))
        })?;
    if slot.is_some() {
        return Err(Error::InvalidArgument(format!(
            "Duplicate prepared input {}",
            input_label(name, member)
        )));
    }
    *slot = Some(payload);
    Ok(())
}

fn input_label(name: &str, member: Option<&Value>) -> String {
    match member {
        Some(member) => format!("{name:?} member {member}"),
        None => format!("{name:?}"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::browser::BrowserFile;

    fn mixed() -> BrowserPrepared {
        let record = |id, signal, amount, site| {
            json!({
                "signals": {"processed": {"axis": {"values": [400, 402], "unit": "nm"}, "values": signal}},
                "targets": {"amount": amount},
                "metadata": {"sample": id, "site": site}
            })
        };
        BrowserPrepared {
            files: vec![BrowserFile {
                name: "reference.csv".into(),
                bytes: b"sample,year\n007,2011\n009,2022\n".to_vec(),
            }],
            record_sets: vec![json!({
                "source": "scans.zip",
                "member": "spectra/day1.dx",
                "records": [
                    record("009", [Some(-0.0), None], None, "north"),
                    record("007", [Some(1.0), Some(2.0)], Some(13), "south")
                ]
            })],
            spec: json!({
                "name": "local source",
                "sample_index": {"by": "id", "key": "sample"},
                "params": {"na": {"policy": "ignore"}, "keep_default_na": false},
                "sources": [
                    {
                        "id": "nir", "input": "scans.zip", "role": "mixed", "key": "sample",
                        "columns": [
                            {"role": "features", "select": ["400", "402"]},
                            {"role": "targets", "select": ["amount"]},
                            {"role": "metadata", "select": ["site"]}
                        ],
                        "params": {"format": {"member": "spectra/day1.dx", "signal": "processed"}}
                    },
                    {
                        "id": "reference", "input": "reference.csv", "kind": "lookup", "key": "sample",
                        "params": {"delimiter": ",", "has_header": true},
                        "columns": [{"role": "metadata", "select": ["year"]}],
                        "join": {"to": "nir", "on": "sample", "cardinality": "m:1"}
                    }
                ]
            }),
            provenance: json!({"access": "local_only"}),
        }
    }

    #[test]
    fn mixed_prepared_inputs_bind_decoded_members_and_join_by_sample() {
        let assembled = mixed().assemble().unwrap();
        let block = &assembled.blocks["train"];
        assert_eq!(block.feature_headers[0], ["400", "402"]);
        assert_eq!(block.header_units, ["nm"]);
        assert_eq!(block.x[0].data[0].to_bits(), (-0.0_f64).to_bits());
        assert_eq!(block.x[0].validity, [true, false, true, true]);
        assert_eq!(block.y_headers, ["amount"]);
        let targets = block.y.as_ref().unwrap();
        assert_eq!(targets.validity, [false, true]);
        assert_eq!(targets.data[1], 13.0);
        let metadata = block.metadata.as_ref().unwrap();
        assert_eq!(metadata.str_column("sample"), ["009", "007"]);
        assert_eq!(metadata.str_column("site"), ["north", "south"]);
        assert_eq!(metadata.numeric_column_f64("year"), [2022.0, 2011.0]);
    }

    #[test]
    fn bindings_refuse_undeclared_duplicate_missing_and_unsupported_inputs() {
        let mut undeclared = mixed();
        undeclared.files[0].name = "another/reference.csv".into();
        assert!(undeclared
            .assemble()
            .err()
            .unwrap()
            .to_string()
            .contains("Undeclared"));
        let mut duplicate = mixed();
        duplicate.record_sets.push(duplicate.record_sets[0].clone());
        assert!(duplicate
            .assemble()
            .err()
            .unwrap()
            .to_string()
            .contains("Duplicate"));
        let mut missing = mixed();
        missing.record_sets.clear();
        assert!(missing
            .assemble()
            .err()
            .unwrap()
            .to_string()
            .contains("Missing"));
        let mut raw_archive = mixed();
        raw_archive.record_sets.clear();
        raw_archive.files.push(BrowserFile {
            name: "scans.zip".into(),
            bytes: b"PK".to_vec(),
        });
        assert!(raw_archive.assemble().is_err());
        let mut other_profile = mixed();
        other_profile.spec["schema"] = json!("nirs4all.multimodal-import.v2");
        assert!(other_profile.assemble().is_err());
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Named catalog choices. Materialization and partition assignment belong to IO.
//! The lock binds the selected definition to the files actually supplied.

use nirs4all_io_core::{canonical_json, spec::dataset_spec::DatasetSpec};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

use crate::{
    browser::{metadata, BrowserPrepared},
    delegates,
    hash::sha256_hex_bytes,
    Error, Result,
};

const LOCK: &str = "nirs4all.datasets.lock.v1";

/// Optional selectors. Numbers are one-based in the order shown by [info].
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub version: Option<String>,
    pub source: Option<String>,
    pub view: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partition: Option<String>,
}

fn invalid(message: impl ToString) -> Error {
    Error::InvalidArgument(message.to_string())
}

fn digest(value: &Value) -> Result<String> {
    Ok(sha256_hex_bytes(
        canonical_json(value).map_err(invalid)?.as_bytes(),
    ))
}

fn definition(id: &str) -> Result<(&'static Value, bool)> {
    if let Some(entry) = metadata()["datasets"].get(id) {
        return Ok((&entry["descriptor"], false));
    }
    #[cfg(any(not(feature = "net"), target_os = "emscripten"))]
    if matches!(id, "cryptogam_mask_means" | "rewetspecs") {
        return Err(invalid("This dataset requires native file access"));
    }
    if let Some(d) = crate::browser::local_descriptor(id) {
        return Ok((d, false));
    }
    delegates::registry()
        .get(id)
        .map(|d| (d, true))
        .ok_or_else(|| Error::UnknownDataset(id.to_owned()))
}

fn available_partition(id: &str, name: &str) -> Option<Value> {
    static PARTITIONS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let recipes = PARTITIONS.get_or_init(|| {
        serde_json::from_str(include_str!("partitions.json")).expect("catalog IO partitions")
    });
    recipes.get(id)?.get(name).cloned()
}

// Only describe formats established by the recipe for this exact source.
fn provider_format(id: &str, source: &Value) -> Option<&'static str> {
    match (id, source["name"].as_str()) {
        ("excipient_raman", Some("ft_raman")) => Some("Bruker OPUS + SPC"),
        ("excipient_raman", Some("lf_pixel")) => Some("WinSpec SPE 2.2"),
        ("excipient_raman", Some("lf_spc_1" | "lf_spc_2")) => Some("SPC"),
        ("afm_polymers", Some(name)) if name.starts_with("afm_") => Some("Anasys AXZ"),
        ("afm_polymers", Some(name)) if name.starts_with("atr_") => Some("ATR text export"),
        ("enoki_powder_absorbance", _) => Some("XLSX + Unscrambler UNSB"),
        ("bssl_v002" | "wheat_don_nir", _) => Some("XLSX"),
        _ => None,
    }
}

/// Inspect the installed edition without contacting a provider. Documentary
/// splits are not selectable until the author assignments are available.
pub fn info(id: &str) -> Result<Value> {
    let (d, local) = definition(id)?;
    let version = if local {
        &d["version"]
    } else {
        &d["versions"]["content"]
    };
    let targets = if local {
        &d["targets"]
    } else {
        &d["variables"]
    };
    let targets: Vec<_> = targets
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| local || v["role"] == "target")
        .map(|v| json!({"name":v["name"],"type":v["type"],"unit":v["unit"]}))
        .collect();
    let mut views = vec![json!({"id":"measurements","index":1})];
    if !targets.is_empty() {
        views.push(json!({"id":"signals","index":2}));
    }
    let edition = crate::browser::local_editions().get(id);
    let inputs = if let Some(entry) = edition {
        let mut kinds = vec![];
        if crate::browser::local_originals(id, d["sources"][0]["source_id"].as_str().unwrap()) {
            kinds.push("originals");
        }
        kinds.push(if entry["canonical"] == true {
            "canonical"
        } else {
            "standard_tables"
        });
        kinds
    } else if local {
        vec!["originals"]
    } else if crate::browser::supports_originals(id) {
        vec!["originals", "standard_tables"]
    } else {
        vec!["standard_tables"]
    };
    let sources:Vec<_>=d["sources"].as_array().unwrap().iter().enumerate()
        .map(|(i,s)| {
            let standard = crate::standard::effective_source(id, s);
            let original = crate::curated_sources::plan(id, s["source_id"].as_str().unwrap_or_default()).transpose()?;
            let s = if let Some(plan) = &original {
                &plan["source"]
            } else if inputs == ["standard_tables"] {
                standard.as_ref()
            } else {
                s
            };
            let mut source = json!({
                "index":i+1, "id":s["source_id"],"name":s["name"],"modality":s["modality"],
                "observations":s["n_observations"],"variables":s["n_variables"],"axis_unit":s["axis_unit"]
            });
            // The primary values describe the preferred input. State both units
            // when the same selection has a different historical axis.
            if inputs.contains(&"standard_tables") && s["axis_unit"] != standard["axis_unit"] {
                source["axis_units_by_input"] = json!({
                    "originals": s["axis_unit"],
                    "standard_tables": standard["axis_unit"],
                });
            }
            if let Some(format) = provider_format(id, s) {
                source["provider_format"] = json!(format);
            }
            Ok(source)
        })
        .collect::<Result<_>>()?;
    let mut partitions = Vec::new();
    for split in d["splits"].as_array().into_iter().flatten() {
        let name = split["name"]
            .as_str()
            .ok_or_else(|| invalid("Unnamed catalog partition"))?;
        let Some(mapping) = available_partition(id, name) else {
            continue;
        };
        partitions.push(json!({"id":name,"index":partitions.len()+1,
            "origin":split["documented_origin"],"io":mapping}));
    }
    let mut choices = json!({"schema":"nirs4all.datasets.choices.v1","dataset_id":id,"inputs":inputs,
        "access":if local || edition.is_some() {json!("local_only")}else{metadata()["datasets"][id]["retrieval"]["routes"][0]["access"].clone()},
        "versions":[{"id":version,"index":1}],"sources":sources,"views":views,
        "default":{"version":version,"source":sources[0]["id"],"view":"measurements"}});
    if !local && edition.is_none() {
        choices["origin"] = json!(crate::browser::origin(&metadata()["datasets"][id]));
        if let Some(files) = metadata()["original_manifests"][id]["files"].as_array() {
            let total = files.iter().try_fold(0_u64, |total, file| {
                let size = file["size"].as_u64().filter(|&size| size > 0)?;
                total.checked_add(size)
            });
            if let Some(total) = total.filter(|&total| total > 0) {
                choices["download_bytes"] = json!(total);
            }
        }
    } else if let Some(url) = crate::browser::local_page(id) {
        choices["origin"] = json!(url);
    }
    if !targets.is_empty() {
        choices["targets"] = Value::Array(targets);
    }
    if !partitions.is_empty() {
        choices["partitions"] = Value::Array(partitions);
    }
    Ok(choices)
}

fn choose<'a>(list: &'a Value, selector: &Option<String>, kind: &str) -> Result<&'a Value> {
    let list = list.as_array().map(Vec::as_slice).unwrap_or_default();
    let kind = kind.trim_end_matches('s');
    let Some(value) = selector else {
        return list
            .first()
            .ok_or_else(|| invalid(format!("No {kind} defined")));
    };
    if let Some(item) = list.iter().find(|i| i["id"] == value.as_str()) {
        return Ok(item);
    }
    if let Ok(index) = value.strip_prefix('#').unwrap_or(value).parse::<usize>() {
        if let Some(item) = index.checked_sub(1).and_then(|i| list.get(i)) {
            return Ok(item);
        }
    }
    let mut named = list.iter().filter(|i| i["name"] == value.as_str());
    match (named.next(), named.next()) {
        (Some(item), None) => Ok(item),
        (Some(_), Some(_)) => Err(invalid(format!(
            "Ambiguous {kind} name {value:?}, select its ID"
        ))),
        _ => Err(invalid(format!(
            "unknown {kind} {value:?}, inspect the installed choices with n4ds info"
        ))),
    }
}

/// Resolve ephemeral numbers or labels to stable IDs before acquiring files.
pub fn resolve(id: &str, request: &Selection) -> Result<Selection> {
    let choices = info(id)?;
    let pick = |key: &str, arg: &Option<String>| -> Result<Option<String>> {
        let item = choose(&choices[key], arg, key)?;
        Ok(Some(
            item["id"]
                .as_str()
                .ok_or_else(|| invalid("Missing catalog ID"))?
                .to_owned(),
        ))
    };
    Ok(Selection {
        version: pick("versions", &request.version)?,
        source: pick("sources", &request.source)?,
        view: pick("views", &request.view)?,
        partition: if request.partition.is_some() {
            pick("partitions", &request.partition)?
        } else {
            None
        },
    })
}

/// Verify that a lock matches the installed dataset and engine before acquiring inputs.
pub fn resolve_locked(id: &str, lock: &Value) -> Result<Selection> {
    if lock["schema"] != LOCK {
        return Err(invalid(format!("Expected dataset lock schema {LOCK}")));
    }
    if lock["dataset_id"] != id {
        return Err(invalid(format!(
            "Dataset lock mismatch in dataset_id. Expected {id:?}, found {}",
            lock["dataset_id"]
        )));
    }
    let version = env!("CARGO_PKG_VERSION");
    if lock["datasets_version"] != version {
        return Err(invalid(format!(
            "Dataset lock mismatch in datasets_version. Lock requires {}, installed version is {version}. Use the matching version or generate a new lock",
            lock["datasets_version"]
        )));
    }
    let choice: Selection = serde_json::from_value(lock["selection"].clone())?;
    if choice != resolve(id, &choice)? {
        return Err(invalid("Lock requires resolved catalog IDs"));
    }
    Ok(choice)
}

/// Compare an expected lock to the one generated from the prepared input.
pub fn verify_lock(expected: &Value, actual: &Value) -> Result<()> {
    let expected = expected
        .as_object()
        .ok_or_else(|| invalid("Expected a dataset lock object"))?;
    let actual = actual
        .as_object()
        .ok_or_else(|| invalid("Expected a prepared dataset lock object"))?;
    let fields: BTreeSet<_> = expected.keys().chain(actual.keys()).collect();
    let differences: Vec<_> = fields
        .into_iter()
        .filter(|&key| expected.get(key) != actual.get(key))
        .map(String::as_str)
        .collect();
    if !differences.is_empty() {
        return Err(invalid(format!(
            "Dataset lock mismatch in fields {}",
            differences.join(", ")
        )));
    }
    Ok(())
}

/// Apply a validated selection to its prepared source. Only roles and the
/// declared partition change. The original measurements remain byte-identical.
pub fn configure(id: &str, request: &Selection, prepared: &mut BrowserPrepared) -> Result<Value> {
    if prepared.provenance.get("selection").is_some() {
        return Err(invalid("Prepared input already has a resolved view"));
    }
    let selected = resolve(id, request)?;
    let mut spec = prepared.spec.clone();
    if spec["name"] != id
        || spec["sources"][0]["id"] != json!(selected.source)
        || spec["sources"].as_array().map(Vec::len) != Some(1)
    {
        return Err(invalid(
            "Prepared input does not match the selected dataset and source",
        ));
    }
    let columns = spec["sources"][0]["columns"]
        .as_array_mut()
        .ok_or_else(|| invalid("Missing IO roles"))?;
    if selected.view.as_deref() == Some("signals") {
        for group in columns.iter_mut().filter(|c| c["role"] == "targets") {
            group["role"] = json!("ignore");
        }
    }
    if let Some(mapping) = selected
        .partition
        .as_deref()
        .and_then(|name| available_partition(id, name))
    {
        // A split label can be provenance, hence excluded from predictors. IO
        // needs it as metadata only when this partition is explicitly requested.
        let column = &mapping["column"];
        if prepared.provenance["excluded_metadata"]
            .as_array()
            .is_some_and(|fields| fields.contains(column))
        {
            for group in columns.iter_mut().filter(|c| c["role"] == "ignore") {
                if let Some(fields) = group["select"].as_array_mut() {
                    fields.retain(|field| field != column);
                }
            }
            columns.retain(|c| c["role"] != "ignore" || c["select"] != json!([]));
            if let Some(fields) = columns
                .iter_mut()
                .find(|c| c["role"] == "metadata")
                .and_then(|c| c["select"].as_array_mut())
            {
                fields.push(column.clone());
            }
        }
        if !columns.iter().any(|c| {
            c["role"] == "metadata"
                && c["select"]
                    .as_array()
                    .is_some_and(|fields| fields.contains(&mapping["column"]))
        }) {
            return Err(invalid(
                "This representation lacks the declared partition column",
            ));
        }
        spec["partitions"] = mapping;
    }
    DatasetSpec::from_value(&spec).map_err(invalid)?;
    let proof = &mut prepared.provenance;
    if let Some(fields) = proof
        .get_mut("excluded_metadata")
        .and_then(Value::as_array_mut)
    {
        let partition = &spec["partitions"]["column"];
        fields.retain(|field| field != partition);
    }
    let inputs: Vec<_> = proof["downloads"]
        .as_array()
        .ok_or_else(|| invalid("Missing input inventory"))?
        .iter()
        .map(|item| json!({"name":item["name"],"sha256":item["sha256"]}))
        .collect();
    let recipe_digest = if let Some(hash) = proof["recipe_sha256"].as_str() {
        hash.to_owned()
    } else {
        digest(
            &json!({"source":proof["declared_source"],"identity":proof["identity_policy"],"recipe":metadata()["table_recipes"].get(id),"profile":proof["profile"]}),
        )?
    };
    let lock = json!({"schema":LOCK,"dataset_id":id,"selection":selected,"inputs":inputs,
        "profile":proof["profile"],"datasets_version":env!("CARGO_PKG_VERSION"),"recipe_sha256":recipe_digest,
        "io_spec_sha256":digest(&spec)?,"csv_sha256":proof["csv_sha256"]});
    proof["recipe_sha256"] = json!(recipe_digest);
    proof["selection"] = json!(selected);
    proof["io_spec_sha256"] = lock["io_spec_sha256"].clone();
    prepared.spec = spec;
    Ok(lock)
}

#[cfg(feature = "net")]
pub(crate) fn prepare_selection(
    id: &str,
    options: &crate::table::TableOptions,
    http: &dyn crate::HttpClient,
) -> Result<(BrowserPrepared, Value)> {
    let request = Selection {
        source: options.source_id.clone(),
        version: options.version.clone(),
        view: options.view.clone(),
        partition: options.partition.clone(),
    };
    let expected = options
        .locked
        .as_deref()
        .map(|path| -> Result<Value> { Ok(serde_json::from_slice(&std::fs::read(path)?)?) })
        .transpose()?;
    let selected = if let Some(lock) = &expected {
        if request != Selection::default() {
            return Err(invalid("A dataset lock replaces all selectors"));
        }
        resolve_locked(id, lock)?
    } else {
        resolve(id, &request)?
    };
    let mut prepared =
        crate::table::prepare_source(id, selected.source.as_deref().unwrap(), options, http)?;
    let lock = configure(id, &selected, &mut prepared)?;
    if let Some(previous) = &expected {
        verify_lock(previous, &lock)?;
    }
    Ok((prepared, lock))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::BrowserFile;

    #[test]
    fn reports_axis_units_for_the_actual_input_edition() {
        let id = "ohpl_soil_nir";
        let info = info(id).unwrap();
        let source = &info["sources"][0];
        let units = &source["axis_units_by_input"];
        assert_eq!(units["originals"], "index");
        assert_eq!(units["standard_tables"], "nm");
        assert_eq!(
            units["standard_tables"],
            crate::standard::plan(id, "X").unwrap()["source"]["axis_unit"]
        );
        assert_eq!(source["axis_unit"], units["originals"]);
    }

    #[test]
    fn info_reports_the_complete_known_original_download_size() {
        assert_eq!(
            info("sugar_scans").unwrap()["download_bytes"],
            5_310_910_565_u64
        );
        assert_eq!(
            info("papaya_snapscan_patch_means").unwrap()["download_bytes"],
            2_501_263_913_u64,
        );
        assert!(info("canopy_treatment_2009_2016_to_cedar_ecosis")
            .unwrap()
            .get("download_bytes")
            .is_none());
    }

    #[test]
    fn lock_comparison_lists_only_the_fields_that_differ() {
        let expected = json!({"selection":{"source":"X"},"profile":"origin","inputs":[],
            "io_spec_sha256":"spec", "csv_sha256": "output"});
        verify_lock(&expected, &expected).unwrap();
        let mut actual = expected.clone();
        actual["csv_sha256"] = json!("updated output");
        actual.as_object_mut().unwrap().remove("inputs");
        actual["recipe_sha256"] = Value::Null;
        let error = verify_lock(&expected, &actual).unwrap_err().to_string();
        assert!(
            error.ends_with("csv_sha256, inputs, recipe_sha256"),
            "{error}"
        );
    }

    #[test]
    fn installed_catalog_resolves_stable_names_positions_and_defaults() {
        for id in metadata()["datasets"]
            .as_object()
            .unwrap()
            .keys()
            .chain(delegates::registry().as_object().unwrap().keys())
            .chain(crate::browser::local_editions().as_object().unwrap().keys())
        {
            #[cfg(any(not(feature = "net"), target_os = "emscripten"))]
            if matches!(id.as_str(), "cryptogam_mask_means" | "rewetspecs") {
                assert!(info(id).is_err());
                continue;
            }
            let selection =
                resolve(id, &Selection::default()).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(json!(selection), info(id).unwrap()["default"]);
            assert!(selection.version.is_some());
        }
        let id = "padua_butter_nir";
        let selected = |name: &str| {
            resolve(
                id,
                &Selection {
                    source: Some(name.into()),
                    ..Default::default()
                },
            )
        };
        assert_eq!(selected("Aurora").unwrap(), selected("#2").unwrap());
        assert_eq!(selected("2").unwrap().source.as_deref(), Some("X2"));
        assert!(selected("0").is_err());
        assert!(selected("#5").is_err());
        assert!(resolve(
            id,
            &Selection {
                partition: Some("original".into()),
                ..Default::default()
            }
        )
        .unwrap_err()
        .to_string()
        .contains("unknown partition"));
        let choices = info(id).unwrap();
        assert!(choices.get("partitions").is_none());
        assert!(choices["default"].get("partition").is_none());
        assert_eq!(
            info("rocha_ceot_2019").unwrap()["partitions"][0]["id"],
            "original"
        );
        assert!(resolve(
            id,
            &Selection {
                version: Some("0.0.0".into()),
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn all_partition_declarations_assemble_exact_blocks_and_refuse_unknown_rows() {
        let mappings: Value = serde_json::from_str(include_str!("partitions.json")).unwrap();
        for (id, mapping) in mappings.as_object().unwrap() {
            let d = &metadata()["datasets"][id]["descriptor"];
            let column = mapping["original"]["column"].as_str().unwrap();
            let labels = match column {
                "original_split" => vec![("calibration", "train"), ("prediction", "predict")],
                "source_split" => vec![("calibration", "train"), ("test", "test")],
                "partition_code" => vec![("0", "train"), ("1", "test")],
                "native_group" => vec![("train", "train"), ("val", "val"), ("test", "test")],
                "split_original" | "oil_partition" => vec![("train", "train"), ("test", "test")],
                _ => panic!("Missing reference membership fixture for {id}"),
            };
            // The oil split label is provenance in the installed descriptor.
            assert_eq!(
                crate::standard::excluded_metadata(d).contains(column),
                id == "guo_food_oils_raman",
                "{id}"
            );
            for (unknown, excluded) in [(false, false), (false, true), (true, false)] {
                let mut csv = format!("500,501,observation_id,sample_id,{column}\n");
                for (i, (value, _)) in labels.iter().enumerate() {
                    let tag = if unknown && i == 0 {
                        "unassigned"
                    } else {
                        value
                    };
                    csv.push_str(&format!("{i},1,o{i},s{i},{tag}\n"));
                }
                let mut prepared = BrowserPrepared {
                    files: vec![BrowserFile {
                        name: "sample.csv".into(),
                        bytes: csv.into_bytes(),
                    }],
                    record_sets: vec![],
                    provenance: json!({"downloads":[]}),
                    spec: json!({"name":id,"params":{"delimiter":",","has_header":true},
                        "sample_index":{"by":"id","key":"sample_id","observation_id":"observation_id"},
                        "sources":[{"input":"sample.csv","id":d["sources"][0]["source_id"],"role":"mixed",
                        "columns":[{"role":"features","select":["500","501"]},{"role":"metadata","select":["observation_id","sample_id",column]}]}]}),
                };
                if excluded {
                    crate::standard::ignore_metadata(&mut prepared.spec, &[column.to_owned()]);
                    prepared.provenance["excluded_metadata"] = json!([column]);
                }
                configure(
                    id,
                    &Selection {
                        partition: Some("original".into()),
                        ..Default::default()
                    },
                    &mut prepared,
                )
                .unwrap();
                if excluded {
                    assert_eq!(prepared.provenance["excluded_metadata"], json!([]));
                    assert_eq!(
                        prepared.spec["sources"][0]["columns"][1]["select"],
                        json!(["observation_id", "sample_id", column])
                    );
                }
                let result = prepared.assemble();
                if unknown {
                    assert!(result.is_err(), "{id}");
                    continue;
                }
                let dataset = result.unwrap_or_else(|e| panic!("{id}: {e}"));
                for (i, (_, block)) in labels.iter().enumerate() {
                    assert_eq!(dataset.blocks[*block].x[0].data, [i as f64, 1.], "{id}");
                }
            }
        }
    }

    #[test]
    fn io_replays_author_partition_without_inventing_fold_or_target() {
        let id = "rocha_ceot_2019";
        let file = |name: &str, data: &str| BrowserFile {
            name: name.into(),
            bytes: data.as_bytes().to_vec(),
        };
        let tables = [
            file(
                "X.csv",
                "observation_id;500;501.5\n0002;0.15;0.42\n0004;0.12;\n",
            ),
            file(
                "M.csv",
                "observation_id;measurement;split_original\n0004;0004;train\n0002;0002;test\n",
            ),
            file("Y.csv", "observation_id;brix\n0004;11.5\n0002;14.2\n"),
        ];
        for signals_only in [false, true] {
            let mut prepared =
                crate::standard::project(id, "X", &tables, json!({"downloads":[]})).unwrap();
            let selection = Selection {
                partition: Some("original".into()),
                view: signals_only.then(|| "signals".into()),
                ..Default::default()
            };
            let lock = configure(id, &selection, &mut prepared).unwrap();
            assert_eq!(lock["selection"]["partition"], "original");
            let dataset = prepared.assemble().unwrap();
            let train = &dataset.blocks["train"];
            let test = &dataset.blocks["test"];
            assert_eq!(train.x[0].n_rows, 1);
            assert_eq!(test.x[0].n_rows, 1);
            assert_eq!(
                train
                    .metadata
                    .as_ref()
                    .unwrap()
                    .str_column("observation_id"),
                ["0004"]
            );
            assert_eq!(
                test.metadata.as_ref().unwrap().str_column("observation_id"),
                ["0002"]
            );
            if signals_only {
                assert!(train.y.is_none() && test.y.is_none());
            } else {
                assert_eq!(train.y.as_ref().unwrap().data, [11.5]);
                assert_eq!(test.y.as_ref().unwrap().data, [14.2]);
            }
        }
    }

    #[cfg(feature = "net")]
    #[test]
    fn a_lock_replays_after_relocation_and_rejects_changed_unpinned_input_before_export() {
        use crate::{http::testing::MockHttp, table::TableOptions};
        let temp = tempfile::tempdir().unwrap();
        let input = temp.path().join("e244_multispec_raw_data.csv");
        let id = "canopy_treatment_2009_2016_to_cedar_ecosis";
        let data="Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note\ne244,Control,-0.0,0.2,,0.4,0.5,1,first\ne244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second\n";
        std::fs::write(&input, data).unwrap();
        let http = MockHttp::new(|_| panic!("local replay must never use the network"));
        let run = |dir: &str, lock: Option<&std::path::Path>| {
            let options = TableOptions {
                locked: lock.map(std::path::Path::to_path_buf),
                path: Some(input.clone()),
                output_dir: temp.path().join(dir),
                ..Default::default()
            };
            crate::table::export_table(id, &options, &http)
        };
        let report = run("a", None).unwrap();
        let lock = std::path::Path::new(report["lock"].as_str().unwrap());
        run("b", Some(lock)).unwrap();
        assert_eq!(
            std::fs::read(lock).unwrap(),
            std::fs::read(temp.path().join("b/dataset.lock.json")).unwrap()
        );
        std::fs::write(&input, data.replace("0.2,", "0.3,")).unwrap();
        assert!(run("c", Some(lock))
            .unwrap_err()
            .to_string()
            .contains("mismatch"));
        assert!(!temp.path().join("c").exists());
    }
}

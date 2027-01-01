// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use crate::browser::{
    browser_catalog, original_request, prepare_browser_dataset, resolve_browser_plan,
};

#[test]
fn local_inventory_matches_the_provider_edition_and_stays_out_of_public_downloads() {
    let index: Value =
        serde_json::from_str(include_str!("../../../../catalog/index.json")).unwrap();
    let public = browser_catalog();
    let ids = public["datasets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect::<HashSet<_>>();
    let entries = registry().as_object().unwrap();
    let (mut sources, mut inputs, mut partial) = (0, 0, 0);
    for (id, recipe) in entries {
        assert!(
            id == "mushroom_caps"
                || wood::supports(id)
                || reader(id).is_some()
                || (id == "rewetspecs"
                    && cfg!(any(not(feature = "net"), target_os = "emscripten"))),
            "No reader for {id}"
        );
        assert!(!ids.contains(id.as_str()));
        assert!(original_request(id).is_err());
        let item = &index["datasets"][id];
        assert_eq!(item["tier"], "public_origin", "{id}");
        let descriptor = &item["descriptor"];
        assert_eq!(descriptor["versions"]["content"], recipe["version"]);
        assert_eq!(descriptor["splits"], json!([]));
        assert_eq!(
            descriptor["ids"]["sample_id_available"], recipe["ids"]["sample_id_available"],
            "{id}"
        );
        let expected = descriptor["sources"].as_array().unwrap();
        let actual = recipe["sources"].as_array().unwrap();
        assert_eq!(expected.len(), actual.len());
        let mut keys = HashSet::new();
        for (src, canonical) in actual.iter().zip(expected) {
            assert!(keys.insert(src["source_id"].as_str().unwrap()));
            for (key, value) in src.as_object().unwrap() {
                // The descriptor serializes physical bounds as floats. A recipe
                // can spell an integral endpoint as 350 instead of 350.0.
                if matches!(key.as_str(), "axis_min" | "axis_max") && value.is_number() {
                    assert_eq!(value.as_f64(), canonical[key].as_f64(), "{id} {key}");
                } else {
                    assert_eq!(value, &canonical[key], "{id} {key}");
                }
            }
        }
        let targets = descriptor["variables"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["role"] == "target")
            .map(|v| &v["name"])
            .collect::<Vec<_>>();
        assert_eq!(
            targets,
            recipe["targets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| &v["name"])
                .collect::<Vec<_>>(),
            "{id}"
        );
        sources += actual.len();
        partial += usize::from(recipe["scope"] == "partial");
        let mut names = HashSet::new();
        for resource in recipe["resources"].as_array().unwrap() {
            for name in [resource["name"].as_str(), resource["catalog_name"].as_str()]
                .into_iter()
                .flatten()
            {
                assert!(
                    !name.is_empty() && !name.contains(['/', '\\']) && !matches!(name, "." | "..")
                );
                assert!(names.insert(name), "{id}: {name}");
            }
            assert!(resource["size"].as_u64().unwrap() > 0);
            let digest = resource["sha256"].as_str().unwrap();
            assert_eq!(hex::decode(digest).unwrap().len(), 32);
            inputs += 1;
        }
    }
    assert_eq!(
        (entries.len(), sources, inputs, partial),
        (156, 1442, 1195, 70)
    );
}

#[test]
fn local_plans_refuse_tampering_and_incomplete_inventories_before_decoding() {
    let id = "nir_atr_archive";
    assert!(resolve_browser_plan(id, "other").is_err());
    let mut plan = resolve_browser_plan(id, "X1").unwrap();
    assert_eq!(plan["access"], "local_only");
    assert!(prepare_browser_dataset(&plan, &[])
        .unwrap_err()
        .to_string()
        .contains("complete local"));
    plan["resources"] = json!([]);
    assert!(prepare_browser_dataset(&plan, &[])
        .unwrap_err()
        .to_string()
        .contains("modified"));
    let file = BrowserFile {
        name: "a".into(),
        bytes: vec![0],
    };
    let resources = [json!({"name":"a","size":1,"sha256":crate::hash::sha256_hex_bytes(&[1])})];
    assert!(matches!(
        verify(&[file], &resources),
        Err(Error::ChecksumMismatch { .. })
    ));
}

#[test]
fn masked_values_and_exact_identity_survive_the_io_projection() {
    let block = Block {
        name: "test".into(),
        axis: vec![550., 560.],
        x: vec![vec![2., f64::NAN], vec![3., 1.]],
        metadata: vec![
            ("observation_id".into(), vec!["001".into(), "01".into()]),
            ("sample_id".into(), vec!["A ".into(), "A".into()]),
        ],
        targets: vec![("moisture".into(), vec!["".into(), "20".into()])],
    };
    let descriptor =
        json!({"variables":[{"name":"moisture","role":"target","type":"numeric"}],"splits":[]});
    let tables = block.tables("X", &descriptor).unwrap();
    let contract = json!({"source":{"n_variables":2,"n_observations":2,"axis_unit":"nm","signal_type":"auto"},
        "identity":{"sample_status":"available","identity":"column","preserve_sample_tokens":true,"columns":["sample_id"],"target_review":["local_reader"]}});
    let result = crate::standard::project_with_contract(
        "example",
        "X",
        &tables,
        json!({}),
        &descriptor,
        &contract,
    )
    .unwrap();
    let mut reader = csv::Reader::from_reader(result.files[0].bytes.as_slice());
    let header = reader.headers().unwrap().clone();
    let column = |key: &str| header.iter().position(|v| v == key).unwrap();
    let rows = reader
        .records()
        .collect::<std::result::Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(&rows[0][column("sample_id")], "A ");
    assert_eq!(&rows[1][column("sample_id")], "A");
    assert_eq!(&rows[0][column("observation_id")], "001");
    assert_eq!(&rows[0][column("560")], "");
    assert_eq!(&rows[0][column("moisture")], "");
    assert_eq!(&rows[1][column("moisture")], "20");
}

#[test]
fn plans_distinguish_inventory_recipe_and_source() {
    let a = resolve_browser_plan("beehive_panels", "X1").unwrap();
    let b = resolve_browser_plan("beehive_panels", "X4").unwrap();
    assert_ne!(a["source_id"], b["source_id"]);
    assert_eq!(
        a["provenance"]["dataset_version"],
        b["provenance"]["dataset_version"]
    );
    assert_eq!(
        a["provenance"]["recipe_sha256"],
        b["provenance"]["recipe_sha256"]
    );
    assert_eq!(a["formats"]["envi"]["allow_bil_envi_alias"], true);
    for (_, entry) in registry().as_object().unwrap() {
        if let Some(envi) = entry["formats"].get("envi") {
            let _: nirs4all_formats::EnviSceneOptions =
                serde_json::from_value(envi.clone()).unwrap();
        }
    }
}

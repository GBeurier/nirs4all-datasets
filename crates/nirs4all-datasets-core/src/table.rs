// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native delivery of verified origin table profiles shared with WASM.
//! The returned CSV is an IO input. Its column roles and identity are in the spec.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;
use serde_json::{json, Value};

use crate::browser::{
    original_request, prepare_browser_dataset, resolve_browser_plan, BrowserFile, BrowserPrepared,
};
use crate::{Error, HttpClient, Result, RetrieveOptions};

/// The acquisition cache can use a sanitized basename. Prefer the author file
/// and never mask damage to an existing original with another copy.
fn local_name<'a>(local: &std::path::Path, resource: &'a Value) -> Result<&'a str> {
    let name = resource["name"].as_str().unwrap();
    let Some(staged) = resource["catalog_name"].as_str() else {
        return Ok(name);
    };
    if local.is_dir() {
        match local.join(name).symlink_metadata() {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(staged),
            Err(err) => Err(err.into()),
            Ok(_) => Ok(name),
        }
    } else if local.file_name().and_then(|n| n.to_str()) == Some(staged) {
        Ok(staged)
    } else {
        Ok(name)
    }
}

fn present(path: &std::path::Path) -> bool {
    !matches!(path.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

fn has_inventory(dir: &std::path::Path, resources: &Value) -> bool {
    resources.as_array().is_some_and(|items| {
        !items.is_empty()
            && items.iter().all(|r| {
                ["name", "relative_path"]
                    .iter()
                    .filter_map(|key| r[*key].as_str())
                    .any(|name| present(&dir.join(name)))
            })
    })
}

// Provider partitions can all be named 0000.parquet. Prefer the unique
// basename, or accept the publisher's folder layout from the pinned plan.
fn provider_path(local: &std::path::Path, input: &str, resource: &Value) -> Result<PathBuf> {
    let Some(relative) = resource["relative_path"].as_str() else {
        return crate::originals::original_path(local, input);
    };
    if !local.is_dir() || present(&local.join(input)) {
        return crate::originals::original_path(local, input);
    }
    let mut path = local.to_owned();
    for part in relative.split('/') {
        if matches!(part, "" | "." | "..") || part.contains(['\\', ':']) {
            return Err(Error::InvalidArgument("Invalid provider path".into()));
        }
        path.push(part);
        if path.is_symlink() {
            return Err(Error::InvalidArgument("Symlink in provider path".into()));
        }
    }
    crate::originals::original_path(&path, relative.rsplit('/').next().unwrap())
}

/// Inputs for one origin table. Local use performs no network access.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TableOptions {
    pub source_id: Option<String>,
    pub version: Option<String>,
    pub view: Option<String>,
    pub partition: Option<String>,
    pub locked: Option<PathBuf>,
    pub path: Option<PathBuf>,
    pub output_dir: PathBuf,
    #[serde(default)]
    pub retrieval: RetrieveOptions,
}

/// Acquire the declared original or use its local copy, then apply the same
/// source roles, key mapping and checks as the browser.
pub fn get_table(
    id: &str,
    options: &TableOptions,
    http: &dyn HttpClient,
) -> Result<BrowserPrepared> {
    Ok(crate::selection::prepare_selection(id, options, http)?.0)
}

pub(crate) fn prepare_source(
    id: &str,
    source_id: &str,
    options: &TableOptions,
    http: &dyn HttpClient,
) -> Result<BrowserPrepared> {
    if let Some(entry) = crate::browser::local_editions().get(id) {
        let hint = crate::browser::local_page(id).unwrap_or("the authorized source");
        let Some(local) = options.path.as_ref() else {
            return Err(Error::NotFetchable(format!(
                "{id}: obtain the files at {hint} and supply --path. See n4ds info {id}"
            )));
        };
        let canonical =
            local.join("dataset.json").is_file() || local.join("canonical/dataset.json").is_file();
        if entry["canonical"] == true
            && (entry.get("originals").is_none()
                || (canonical && !has_inventory(local, &entry["originals"]["resources"])))
        {
            return crate::standard::canonical::load(id, source_id, local);
        }
        if !crate::browser::local_originals(id, source_id) && !local.join("M.csv").is_file() {
            return Err(Error::NotFetchable(format!(
                "{id}: this edition needs the keyed tables listed by n4ds standard-plan {id}"
            )));
        }
    }
    if crate::delegates::contains(id) && options.path.is_none() {
        let hint = crate::browser::local_page(id).unwrap_or("the authorized source");
        return Err(Error::NotFetchable(format!(
            "{id}: supply authorized originals via path for local preparation. See {hint}"
        )));
    }
    // Prefer a complete provider inventory. Verification failure must surface
    // even if the same directory also contains an older curated edition.
    let origin = resolve_browser_plan(id, source_id);
    if let Some(directory) = options.path.as_ref().filter(|d| {
        !crate::delegates::contains(id)
            && d.is_dir()
            && d.join("M.csv").is_file()
            && !source_id.contains(['/', '\\'])
            && d.join(format!("{}.csv", source_id)).is_file()
            && !origin.as_ref().is_ok_and(|plan| {
                ["resources", "extracted_resources"]
                    .iter()
                    .any(|key| has_inventory(d, &plan[*key]))
            })
    }) {
        let standard = crate::standard::plan(id, source_id)?;
        let files = standard["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| {
                let name = file["name"].as_str().unwrap();
                let path = crate::originals::original_path(directory, name)?;
                Ok(BrowserFile {
                    name: name.into(),
                    bytes: fs::read(path)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        return crate::standard::prepare(id, source_id, &files);
    }
    let plan = origin?;
    let mut resources = plan["resources"].as_array().unwrap();
    if let (Some(local), Some(parts)) = (&options.path, plan["extracted_resources"].as_array()) {
        if local.is_dir() && !local.join(resources[0]["name"].as_str().unwrap()).exists()
            || local.is_file()
                && local.file_name().and_then(|n| n.to_str()) != resources[0]["name"].as_str()
        {
            resources = parts;
        }
    }
    let mut paths = Vec::with_capacity(resources.len());
    let mut transferred = Vec::new();
    if let Some(local) = &options.path {
        if resources.len() > 1 && !local.is_dir() {
            return Err(Error::InvalidArgument(format!(
                "{id}: path must be a directory containing all declared originals"
            )));
        }
        for resource in resources {
            let name = resource["name"].as_str().unwrap();
            let input = if plan["schema"] == crate::delegates::PROFILE {
                local_name(local, resource)?
            } else {
                name
            };
            paths.push(provider_path(local, input, resource)?);
        }
    } else {
        let mut request: crate::RetrieveRequest = serde_json::from_value(original_request(id)?)?;
        // A table can need only a subset of the publisher's inventory. Retain
        // manifest IDs so the same files share cache entries with originals().
        let required = resources
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        request.route.resources.retain(|file| {
            file.file_name
                .as_deref()
                .is_some_and(|name| required.contains(name))
        });
        // An empty request would enumerate the entire provider.
        if required.is_empty()
            || request.route.resources.len() != required.len()
            || request
                .route
                .resources
                .iter()
                .filter_map(|file| file.file_name.as_deref())
                .collect::<std::collections::BTreeSet<_>>()
                != required
        {
            return Err(Error::NotFetchable(format!(
                "{id}: missing or ambiguous originals for {source_id}"
            )));
        }
        let result = crate::originals::request_files(&request, &options.retrieval, http)?;
        for resource in resources {
            let name = resource["name"].as_str().unwrap();
            let item = request
                .route
                .resources
                .iter()
                .find(|item| item.file_name.as_deref() == Some(name))
                .and_then(|item| result.resources.iter().find(|status| status.id == item.id))
                .ok_or_else(|| {
                    Error::NotFetchable(format!("{id}: missing declared original {name:?}"))
                })?;
            let path = item.path.as_ref().ok_or_else(|| {
                Error::NotFetchable(
                    item.reason
                        .clone()
                        .unwrap_or_else(|| format!("{id}: missing original {name:?}")),
                )
            })?;
            paths.push(PathBuf::from(path));
            let digest = item.sha256.as_deref().ok_or_else(|| {
                Error::NotFetchable(format!("{id}: missing transfer digest for {name:?}"))
            })?;
            transferred.push((name, digest.to_owned()));
        }
    }
    let mut prepared = if matches!(
        id,
        "beef_protein_patties"
            | "cinnamon_adulteration"
            | "turmeric_wheat"
            | "papaya_snapscan_patch_means"
            | "cocoa_scenes"
            | "sugar_scans"
    ) {
        // Read the multi-GB archive directly through the verified file handle.
        // Papaya also supplies a small companion CSV with patch references.
        let (archive, companions) = paths
            .split_last()
            .ok_or_else(|| Error::InvalidArgument("Expected a provider ZIP".into()))?;
        let mut downloads = Vec::new();
        let mut reference = Vec::new();
        if let [csv] = companions {
            reference = fs::read(csv)?;
            downloads.push(crate::browser::verified_download(
                &resources[0],
                crate::hash::sha256_hex_bytes(&reference),
                reference.len() as u64,
            )?);
        }
        let mut file = fs::File::open(archive)?;
        let digest = crate::hash::sha256_hex_reader(&mut file)?;
        downloads.push(crate::browser::verified_download(
            &resources[companions.len()],
            digest,
            file.metadata()?.len(),
        )?);
        let mut zip = zip::ZipArchive::new(file).map_err(crate::measured_simple::invalid)?;
        let d = &plan["descriptor"];
        let tables = match id {
            "papaya_snapscan_patch_means" => {
                crate::measured_imaging::project_papaya_zip(&mut zip, &reference, d)?
            }
            "cocoa_scenes" => {
                crate::measured_imaging::project_cocoa_zip(&mut zip, d, Some(source_id))?
            }
            "sugar_scans" => crate::measured_scans::project_sugar_zip(&mut zip, d)?,
            _ => crate::measured_postharvest::project_zip(id, &mut zip, d)?,
        };
        let mut proof = plan["provenance"].clone();
        proof["downloads"] = json!(downloads);
        crate::standard::project(id, source_id, &tables, proof)?
    } else {
        let inputs = resources
            .iter()
            .zip(paths)
            .map(|(r, path)| {
                Ok(BrowserFile {
                    name: r["name"].as_str().unwrap().into(),
                    bytes: fs::read(path)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        prepare_browser_dataset(&plan, &inputs)?
    };
    verify_transfer_digests(&transferred, &prepared.provenance["downloads"])?;
    prepared.provenance["acquisition"] = json!(if options.path.is_some() {
        "local"
    } else {
        "origin"
    });
    Ok(prepared)
}

// Reuse the digests observed during preparation. The cache path may have been
// replaced since retrieval, even if the transfer itself completed successfully.
fn verify_transfer_digests(transferred: &[(&str, String)], downloads: &Value) -> Result<()> {
    for (name, expected) in transferred {
        let actual = downloads
            .as_array()
            .into_iter()
            .flatten()
            .find(|item| item["name"] == *name)
            .and_then(|item| item["sha256"].as_str())
            .ok_or_else(|| {
                Error::NotFetchable(format!("Missing preparation digest for {name:?}"))
            })?;
        if expected != actual {
            return Err(Error::ChecksumMismatch {
                name: (*name).into(),
                expected: expected.clone(),
                actual: actual.into(),
            });
        }
    }
    Ok(())
}

/// Write into a new directory only. Keep the spec relocatable beside its CSV.
pub fn export_table(id: &str, options: &TableOptions, http: &dyn HttpClient) -> Result<Value> {
    let dir = &options.output_dir;
    if dir.as_os_str().is_empty() || dir.exists() || dir.is_symlink() {
        return Err(Error::InvalidArgument(
            "output_dir must be a new directory".into(),
        ));
    }
    let parent = dir
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !parent.is_dir() {
        return Err(Error::InvalidArgument(format!(
            "output_dir parent must be an existing directory: {}",
            parent.display()
        )));
    }
    let (prepared, lock) = crate::selection::prepare_selection(id, options, http)?;
    let lock_path = dir.join("dataset.lock.json");
    let file = &prepared.files[0];
    let csv = dir.join(&file.name);
    let spec = dir.join("io.json");
    let provenance = dir.join("provenance.json");
    fs::create_dir(dir)?;
    let write = || -> Result<()> {
        fs::write(&lock_path, serde_json::to_vec_pretty(&lock)?)?;
        fs::write(&csv, &file.bytes)?;
        fs::write(&spec, serde_json::to_vec_pretty(&prepared.spec)?)?;
        fs::write(
            &provenance,
            serde_json::to_vec_pretty(&prepared.provenance)?,
        )?;
        Ok(())
    };
    if let Err(err) = write() {
        for path in [&csv, &spec, &provenance, &lock_path] {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(dir);
        return Err(err);
    }
    Ok(
        json!({"dataset_id":id, "csv":csv, "io_spec":spec, "provenance":provenance,"lock":lock_path,"selection":lock["selection"]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::browser_catalog;
    use crate::http::testing::{MockHttp, MockResponse};
    use crate::RetrieveRequest;
    const BUTTER: &str = "padua_butter_nir";

    #[test]
    fn online_table_only_requests_its_planned_files() {
        for id in ["forest_floor", "river_ice"] {
            let plan = resolve_browser_plan(id, "X1").unwrap();
            let files = plan["resources"].as_array().unwrap();
            let urls: Vec<_> = files
                .iter()
                .map(|file| file["url"].as_str().unwrap().to_string())
                .collect();
            assert!(
                urls.len()
                    < original_request(id).unwrap()["route"]["resources"]
                        .as_array()
                        .unwrap()
                        .len()
            );
            let http = MockHttp::new(move |call| {
                assert!(urls.contains(&call.url), "unplanned download {}", call.url);
                // Deliberately fail verification after recording each URL.
                MockResponse::ok(b"invalid fixture".to_vec())
            });
            let dir = tempfile::tempdir().unwrap();
            let opts = TableOptions {
                retrieval: RetrieveOptions {
                    cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                    ..Default::default()
                },
                ..Default::default()
            };
            assert!(prepare_source(id, "X1", &opts, &http).is_err());
            assert_eq!(http.call_count(), files.len());
        }
    }

    #[test]
    fn stale_lock_is_rejected_before_acquisition() {
        let dir = tempfile::tempdir().unwrap();
        let lock = dir.path().join("stale.json");
        fs::write(
            &lock,
            serde_json::to_vec(&json!({"schema":"nirs4all.datasets.lock.v1", "dataset_id":BUTTER,
                "datasets_version":"0.0.0", "selection":crate::selection::info(BUTTER).unwrap()["default"]}))
                .unwrap(),
        )
        .unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let options = TableOptions {
            locked: Some(lock),
            output_dir: dir.path().join("export"),
            ..Default::default()
        };
        let error = export_table(BUTTER, &options, &http)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("datasets_version") && error.contains("0.0.0"),
            "{error}"
        );
        assert_eq!(http.call_count(), 0);
        assert!(!options.output_dir.exists());
    }

    #[test]
    fn export_checks_the_output_parent_before_acquisition() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("missing");
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let options = TableOptions {
            output_dir: parent.join("export"),
            ..Default::default()
        };
        let error = export_table(BUTTER, &options, &http)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("output_dir parent") && error.contains("missing"),
            "{error}"
        );
        assert_eq!(http.call_count(), 0);
        assert!(!parent.exists());
    }

    #[test]
    fn transfer_digest_must_match_the_prepared_bytes() {
        let transferred = vec![("original.csv", "initial digest".into())];
        let downloads = json!([{"name":"original.csv", "sha256":"initial digest"}]);
        verify_transfer_digests(&transferred, &downloads).unwrap();
        let downloads = json!([{"name":"original.csv", "sha256":"replacement digest"}]);
        assert!(matches!(
            verify_transfer_digests(&transferred, &downloads),
            Err(Error::ChecksumMismatch {name, expected, actual})
                if name == "original.csv" && expected == "initial digest" && actual == "replacement digest"
        ));
    }

    #[test]
    fn publisher_partitions_take_precedence_over_a_canonical_copy() {
        let id = "new_dec26_s0525";
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let plan = resolve_browser_plan(id, "X").unwrap();
        let resources = &plan["resources"];
        assert_eq!(resources.as_array().unwrap().len(), 3);
        for item in resources.as_array().unwrap() {
            let path = dir.path().join(item["relative_path"].as_str().unwrap());
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"broken partition").unwrap();
            assert_eq!(
                provider_path(dir.path(), item["name"].as_str().unwrap(), item).unwrap(),
                path
            );
        }
        fs::write(dir.path().join("dataset.json"), b"{}").unwrap();
        let opts = TableOptions {
            path: Some(dir.path().into()),
            ..Default::default()
        };
        let err = prepare_source(id, "X", &opts, &http).unwrap_err();
        assert!(
            err.to_string()
                .contains("Unexpected size for train.parquet"),
            "{err}"
        );
        let flat = dir.path().join("train.parquet");
        fs::write(
            &flat,
            vec![0; resources[0]["size"].as_u64().unwrap() as usize],
        )
        .unwrap();
        assert_eq!(
            provider_path(dir.path(), "train.parquet", &resources[0]).unwrap(),
            flat
        );
        assert!(matches!(
            prepare_source(id, "X", &opts, &http),
            Err(Error::ChecksumMismatch { .. })
        ));
        assert_eq!(http.call_count(), 0);
    }

    #[test]
    fn local_origins_never_download_or_bypass_a_damaged_original() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let mut options = TableOptions {
            source_id: Some("X1".into()),
            path: None,
            output_dir: dir.path().join("export"),
            retrieval: Default::default(),
            ..Default::default()
        };
        let id = "nir_atr_archive";
        assert!(matches!(
            get_table(id, &options, &http),
            Err(Error::NotFetchable(_))
        ));
        let resource = json!({"name":"A B.csv","catalog_name":"A_B.csv"});
        fs::write(dir.path().join("A_B.csv"), b"copy").unwrap();
        assert_eq!(local_name(dir.path(), &resource).unwrap(), "A_B.csv");
        fs::write(dir.path().join("A B.csv"), b"corrupt").unwrap();
        assert_eq!(local_name(dir.path(), &resource).unwrap(), "A B.csv");
        for name in ["M.csv", "X1.csv"] {
            fs::write(dir.path().join(name), b"wrong edition").unwrap();
        }
        options.path = Some(dir.path().to_owned());
        assert!(export_table(id, &options, &http).is_err());
        assert!(!options.output_dir.exists());
        assert_eq!(http.call_count(), 0);
    }

    #[test]
    fn refused_download_reports_the_provider_page_without_retrying() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| MockResponse::status(401));
        let opts = TableOptions {
            source_id: Some("X".into()),
            path: None,
            output_dir: dir.path().join("export"),
            retrieval: RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                ..Default::default()
            },
            ..Default::default()
        };
        let error = export_table("dryad_guava_leaf_infestation_visnir_manual", &opts, &http)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("HTTP 401") && error.contains("https://doi.org/10.5061/dryad.tx95x6bbn")
        );
        assert_eq!(http.call_count(), 1);
        assert!(!opts.output_dir.exists());
    }

    #[test]
    fn a_damaged_standard_copy_never_falls_back_to_download() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let opts = TableOptions {
            source_id: Some("X1".into()),
            path: Some(dir.path().into()),
            output_dir: dir.path().join("export"),
            retrieval: Default::default(),
            ..Default::default()
        };
        for file in ["M.csv", "X1.csv", "Y.csv"] {
            fs::write(dir.path().join(file), b"corrupt").unwrap();
        }
        assert!(matches!(
            export_table(BUTTER, &opts, &http),
            Err(Error::ChecksumMismatch { .. })
        ));
        assert!(!opts.output_dir.exists());
        assert_eq!(http.call_count(), 0);
    }

    #[test]
    fn complete_provider_files_take_priority_over_a_curated_copy() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let opts = TableOptions {
            path: Some(dir.path().into()),
            ..Default::default()
        };
        let name = "Butter database.xlsx";
        for file in ["M.csv", "X1.csv", "Y.csv", name] {
            fs::write(dir.path().join(file), b"corrupt").unwrap();
        }
        let err = prepare_source(BUTTER, "X1", &opts, &http).unwrap_err();
        assert!(
            matches!(err, Error::ChecksumMismatch {name: ref bad, ..} if bad == name),
            "{err:?}"
        );
    }

    #[test]
    fn original_manifests_include_auxiliary_files_and_respect_manual_access() {
        let catalog = browser_catalog();
        let mut counts = (0, 0, 0);
        for entry in catalog["datasets"].as_array().unwrap() {
            if entry["access"] == "manual" {
                assert!(entry["original_request"].is_null());
                assert_eq!(entry["origin"], "https://doi.org/10.7910/DVN/YD34OX");
                assert!(original_request(entry["id"].as_str().unwrap()).is_err());
            }
            if entry["original_request"].is_null() {
                continue;
            }
            let req: RetrieveRequest =
                serde_json::from_value(entry["original_request"].clone()).unwrap();
            assert_eq!(entry["id"], req.dataset_id);
            assert_eq!(req.route.access, "open");
            counts.0 += 1;
            if !req.route.resources.is_empty()
                && req
                    .route
                    .resources
                    .iter()
                    .all(|r| r.sha256.is_some() && r.size.is_some())
            {
                counts.1 += 1;
                counts.2 += req.route.resources.len();
            }
            if req.dataset_id == "ecosis_cabo_2018_2019_leaf_level_spectra_v2_nirs" {
                assert_eq!(req.route.resources.len(), 2);
            }
        }
        assert_eq!(counts, (329, 252, 1093));
    }

    #[test]
    fn wrong_workbook_cannot_be_cached_or_exported() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| MockResponse::ok(b"not an XLSX"));
        let opts = TableOptions {
            source_id: Some("X1".into()),
            path: None,
            output_dir: dir.path().join("export"),
            retrieval: RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(export_table(BUTTER, &opts, &http).is_err());
        assert_eq!(http.call_count(), 1);
        assert!(!opts.output_dir.exists());
        assert!(!dir
            .path()
            .join(BUTTER)
            .join("raw/public-originals-v1/Butter database.xlsx")
            .exists());
    }
}

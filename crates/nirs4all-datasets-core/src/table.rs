// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native delivery of public origin table profiles shared with WASM.
//! The returned CSV is an IO input. Its column roles and identity are in the spec.

use std::{fs, path::PathBuf};

use serde::Deserialize;
use serde_json::{json, Value};

use crate::browser::{
    original_request, prepare_browser_dataset, resolve_browser_plan, BrowserFile, BrowserPrepared,
};
use crate::{Error, HttpClient, Result, RetrieveOptions};

/// Inputs for one public origin table. Local use performs no network access.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableOptions {
    pub source_id: String,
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
    if let Some(directory) = options.path.as_ref().filter(|d| {
        d.is_dir()
            && d.join("M.csv").is_file()
            && !options.source_id.contains(['/', '\\'])
            && d.join(format!("{}.csv", options.source_id)).is_file()
    }) {
        let standard = crate::standard::plan(id, &options.source_id)?;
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
        return crate::standard::prepare(id, &options.source_id, &files);
    }
    let plan = resolve_browser_plan(id, &options.source_id)?;
    let resources = plan["resources"].as_array().unwrap();
    let mut inputs = Vec::with_capacity(resources.len());
    if let Some(local) = &options.path {
        if resources.len() > 1 && !local.is_dir() {
            return Err(Error::InvalidArgument(format!(
                "{id}: path must be a directory containing all declared originals"
            )));
        }
        for resource in resources {
            let name = resource["name"].as_str().unwrap();
            let path = crate::originals::original_path(local, name)?;
            inputs.push(BrowserFile {
                name: name.into(),
                bytes: fs::read(path)?,
            });
        }
    } else {
        let request: crate::RetrieveRequest = serde_json::from_value(original_request(id)?)?;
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
            inputs.push(BrowserFile {
                name: name.into(),
                bytes: fs::read(path)?,
            });
        }
    }
    let mut prepared = prepare_browser_dataset(&plan, &inputs)?;
    prepared.provenance["acquisition"] = json!(if options.path.is_some() {
        "local"
    } else {
        "origin"
    });
    Ok(prepared)
}

/// Write into a new directory only. Keep the spec relocatable beside its CSV.
pub fn export_table(id: &str, options: &TableOptions, http: &dyn HttpClient) -> Result<Value> {
    let dir = &options.output_dir;
    if dir.exists() {
        return Err(Error::InvalidArgument(
            "output_dir must be a new directory".into(),
        ));
    }
    let prepared = get_table(id, options, http)?;
    let file = &prepared.files[0];
    let csv = dir.join(&file.name);
    let spec = dir.join("io.json");
    let provenance = dir.join("provenance.json");
    fs::create_dir(dir)?;
    let write = || -> Result<()> {
        fs::write(&csv, &file.bytes)?;
        fs::write(&spec, serde_json::to_vec_pretty(&prepared.spec)?)?;
        fs::write(
            &provenance,
            serde_json::to_vec_pretty(&prepared.provenance)?,
        )?;
        Ok(())
    };
    if let Err(err) = write() {
        for path in [&csv, &spec, &provenance] {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(dir);
        return Err(err);
    }
    Ok(json!({"dataset_id":id, "csv":csv, "io_spec":spec, "provenance":provenance}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::browser_catalog;
    use crate::http::testing::{MockHttp, MockResponse};
    use crate::RetrieveRequest;
    const BUTTER: &str = "padua_butter_nir";

    #[test]
    fn refused_download_reports_the_provider_page_without_retrying() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| MockResponse::status(401));
        let opts = TableOptions {
            source_id: "X".into(),
            path: None,
            output_dir: dir.path().join("export"),
            retrieval: RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                ..Default::default()
            },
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
            source_id: "X1".into(),
            path: Some(dir.path().into()),
            output_dir: dir.path().join("export"),
            retrieval: Default::default(),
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
        assert_eq!(counts, (327, 235, 1066));
    }

    #[test]
    fn wrong_workbook_cannot_be_cached_or_exported() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| MockResponse::ok(b"not an XLSX"));
        let opts = TableOptions {
            source_id: "X1".into(),
            path: None,
            output_dir: dir.path().join("export"),
            retrieval: RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                ..Default::default()
            },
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

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! The fetch orchestrator: download every canonical file of a [`Resolved`] dataset
//! into the cache, streaming with an incremental SHA-256 and an atomic rename, and
//! return a per-file status. Mirrors the Python `fetch_by_doi` / `fetch_private` it
//! replaces — including the token gate and the redirect-safe Dataverse download.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::cache::{default_cache_dir, safe_join};
use crate::download::{read_only_cache, Download, LockedDestination};
use crate::error::{Error, Result};
use crate::hash::sha256_hex_file;
use crate::http::HttpClient;
use crate::model::Resolved;
use crate::origins::{has_canonical_location, locate, FileLocation};

/// Options for [`fetch`] (the C ABI's `opts_json`).
#[derive(Clone, Default, Deserialize)]
pub struct FetchOptions {
    /// Cache root (defaults to the OS cache dir).
    #[serde(default)]
    pub cache_dir: Option<String>,
    /// Dataverse token for a protected hosted copy.
    #[serde(default)]
    pub token: Option<String>,
    /// Override the dataset's Dataverse instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// Per-request read timeout in seconds (used by the real client, not the seam).
    #[serde(default)]
    pub timeout_secs: Option<u64>,
}

impl std::fmt::Debug for FetchOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FetchOptions")
            .field("cache_dir", &self.cache_dir)
            .field("authenticated", &self.token.is_some())
            .field("timeout_secs", &self.timeout_secs)
            .finish_non_exhaustive()
    }
}

impl FetchOptions {
    /// Parse options from JSON (an empty/`null` string yields the defaults).
    pub fn from_json(opts_json: &str) -> Result<FetchOptions> {
        let t = opts_json.trim();
        if t.is_empty() || t == "null" {
            return Ok(FetchOptions::default());
        }
        Ok(serde_json::from_str(t)?)
    }
}

/// The outcome for one file.
#[derive(Debug, Clone, Serialize)]
pub struct FileStatus {
    /// Basename.
    pub name: String,
    /// Path relative to the dataset directory.
    pub relpath: String,
    /// Absolute path in the cache.
    pub path: String,
    /// `cached` (already present + verified) or `downloaded`.
    pub status: String,
}

/// The result of a fetch: the dataset directory + per-file statuses.
#[derive(Debug, Clone, Serialize)]
pub struct FetchResult {
    /// The dataset directory (`<cache>/<id>`); its `canonical/dataset.json` is loadable.
    pub dir: String,
    /// One entry per canonical file.
    pub files: Vec<FileStatus>,
}

/// Download (or reuse from cache) every canonical file of `resolved`.
pub fn fetch(
    resolved: &Resolved,
    opts: &FetchOptions,
    http: &dyn HttpClient,
) -> Result<FetchResult> {
    if resolved.files.is_empty() {
        return Err(Error::NotFetchable(
            "the index records no canonical files for this dataset".into(),
        ));
    }
    let cache_root = match &opts.cache_dir {
        Some(p) => std::path::PathBuf::from(p),
        None => default_cache_dir()?,
    };
    let dataset_dir = safe_join(&cache_root, &resolved.id)?;
    let instance = opts
        .instance
        .clone()
        .unwrap_or_else(|| resolved.instance.clone());

    // Validate the entire contract before making any request or cache change.
    let mut plans = Vec::with_capacity(resolved.files.len());
    for f in &resolved.files {
        plans.push((f, safe_join(&dataset_dir, &f.relpath)?));
    }

    let mut locations: Option<HashMap<String, FileLocation>> = None;
    let mut statuses = Vec::with_capacity(resolved.files.len());
    for (f, dest) in &plans {
        // A pre-populated read-only cache may not have writable lock files.
        // Allow a verified hit, but require the lock before any transfer.
        let locked = LockedDestination::acquire(&cache_root, dest);
        if (locked.is_ok() || locked.as_ref().is_err_and(read_only_cache))
            && dest.exists()
            && sha256_hex_file(dest).is_ok_and(|s| s.eq_ignore_ascii_case(&f.sha256))
        {
            statuses.push(FileStatus {
                name: f.name.clone(),
                relpath: f.relpath.clone(),
                path: dest.to_string_lossy().into_owned(),
                status: "cached".into(),
            });
            continue;
        }
        let locked = locked?;
        // Resolve once, on the first locked miss. A cached private dataset
        // remains available offline without sending or requiring credentials.
        let locations = match &locations {
            Some(locations) => locations,
            None => {
                if !has_canonical_location(resolved) {
                    return Err(Error::NotFetchable(
                        "no hosted canonical files are available. Provide a verified cache or use get or originals for supported original-source routes".into(),
                    ));
                }
                // The original provider may expose files openly even when
                // hosting the assembled copy requires authorization.
                let protected = match resolved.tier() {
                    crate::model::Tier::PublicOrigin => resolved.doi.is_some(),
                    tier => tier.needs_token(),
                };
                if protected && opts.token.is_none() {
                    return Err(Error::TokenRequired(format!(
                        "{:?} is tier {:?}: a Dataverse token is required to fetch it (pass a token, set NIRS4ALL_DATAVERSE_TOKEN, or configure ~/.config/nirs4all-datasets/config.toml).",
                        resolved.id, resolved.tier
                    )));
                }
                locations.insert(locate(resolved, &instance, opts.token.as_deref(), http)?)
            }
        };
        let loc = locations.get(&f.relpath).ok_or_else(|| {
            Error::NotFetchable(format!("no download location for {}", f.relpath))
        })?;
        Download {
            url: &loc.url,
            token: loc.token.as_deref(),
            name: &f.name,
            dest: &locked,
            expected_sha: Some(&f.sha256),
            expected_size: Some(f.size),
        }
        .transfer(http, u64::MAX, &mut 0)?;
        statuses.push(FileStatus {
            name: f.name.clone(),
            relpath: f.relpath.clone(),
            path: dest.to_string_lossy().into_owned(),
            status: "downloaded".into(),
        });
    }

    Ok(FetchResult {
        dir: dataset_dir.to_string_lossy().into_owned(),
        files: statuses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::part_path;
    use crate::hash::sha256_hex_bytes;
    use crate::http::testing::{MockHttp, MockResponse};
    use crate::model::{FileContract, Origin, Resolved};

    fn resolved_with(
        files: Vec<FileContract>,
        doi: Option<&str>,
        tier: &str,
        origins: Vec<Origin>,
    ) -> Resolved {
        Resolved {
            id: "demo".into(),
            tier: tier.into(),
            instance: "https://dv.example".into(),
            doi: doi.map(str::to_string),
            dataset_version: Some("1.0".into()),
            files,
            origins,
            retrieval: serde_json::Value::Null,
            descriptor: serde_json::Value::Null,
        }
    }

    fn fc(
        name: &str,
        relpath: &str,
        dir: &str,
        body: &[u8],
        file_id: Option<i64>,
    ) -> (FileContract, Vec<u8>) {
        (
            FileContract {
                name: name.into(),
                relpath: relpath.into(),
                directory_label: dir.into(),
                sha256: sha256_hex_bytes(body),
                size: body.len() as u64,
                file_id,
            },
            body.to_vec(),
        )
    }

    #[test]
    fn fetches_public_dataverse_by_file_id_and_verifies() {
        let (f, body) = fc(
            "X.parquet",
            "canonical/sources/X.parquet",
            "canonical/sources",
            b"PARQUET-BYTES",
            Some(11),
        );
        let resolved = resolved_with(vec![f], Some("10.70112/ABC"), "public", vec![]);
        let body2 = body.clone();
        let http = MockHttp::new(move |call| {
            assert!(call.url.contains("/api/access/datafile/11"));
            MockResponse::ok(body2.clone())
        });
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            ..Default::default()
        };
        let res = fetch(&resolved, &opts, &http).unwrap();
        assert_eq!(res.files[0].status, "downloaded");
        let got = std::fs::read(dir.path().join("demo/canonical/sources/X.parquet")).unwrap();
        assert_eq!(got, body);
        // a second fetch is a cache hit (no new download)
        let res2 = fetch(&resolved, &opts, &http).unwrap();
        assert_eq!(res2.files[0].status, "cached");
    }

    #[test]
    fn debug_omits_keys_and_signed_urls() {
        let opts = FetchOptions {
            token: Some("example-key".into()),
            ..Default::default()
        };
        let location = FileLocation {
            url: "https://storage.example/file?sig=private".into(),
            token: opts.token.clone(),
        };
        let message = format!("{opts:?} {location:?}");
        assert!(!message.contains("example-key"));
        assert!(!message.contains("sig=private"));
    }

    #[test]
    fn private_download_does_not_replay_token_on_redirect() {
        let (f, body) = fc(
            "X.parquet",
            "canonical/sources/X.parquet",
            "canonical/sources",
            b"secret-bytes",
            Some(7),
        );
        let resolved = resolved_with(vec![f], Some("10.70112/PRIV"), "private", vec![]);
        let body2 = body.clone();
        let http = MockHttp::new(move |call| {
            if call.url.contains("/api/access/datafile/7") {
                assert_eq!(call.header("X-Dataverse-key"), Some("TKN"));
                assert!(
                    !call.follow_redirects,
                    "the token request must not auto-follow redirects"
                );
                MockResponse::redirect("https://s3.example/signed?token=storage")
            } else {
                // the storage redirect must NOT carry the Dataverse key
                assert!(call.url.starts_with("https://s3.example/"));
                assert_eq!(call.header("X-Dataverse-key"), None);
                MockResponse::ok(body2.clone())
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            token: Some("TKN".into()),
            ..Default::default()
        };
        let res = fetch(&resolved, &opts, &http).unwrap();
        assert_eq!(res.files[0].status, "downloaded");
        assert_eq!(
            std::fs::read(dir.path().join("demo/canonical/sources/X.parquet")).unwrap(),
            body
        );
    }

    #[test]
    fn protected_resume_uses_fresh_storage_url_without_replaying_key() {
        let (file, body) = fc("X", "canonical/X", "canonical", b"abcdef", Some(7));
        let resolved = resolved_with(vec![file], Some("10.70112/PRIV"), "private", vec![]);
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            token: Some("TKN".into()),
            ..Default::default()
        };
        let http = MockHttp::new(|call| {
            let resumed = call.range_start.is_some();
            let storage = if resumed {
                "https://storage.example/new"
            } else {
                "https://storage.example/old"
            };
            if call.url.contains("/api/access/datafile/7") {
                assert_eq!(call.header("X-Dataverse-key"), Some("TKN"));
                assert!(!call.follow_redirects);
                return MockResponse::redirect(storage);
            }
            assert_eq!(call.url, storage);
            assert_eq!(call.header("X-Dataverse-key"), None);
            if resumed {
                assert_eq!(call.range_start, Some(3));
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.content_range = Some("bytes 3-5/6".into());
                r
            } else {
                let mut r = MockResponse::ok(b"abc".to_vec());
                r.content_length = Some(6);
                r
            }
        });
        assert!(fetch(&resolved, &opts, &http).is_err());
        let dest = dir.path().join("demo/canonical/X");
        assert!(!dest.exists());
        assert_eq!(std::fs::read(part_path(&dest)).unwrap(), b"abc");
        fetch(&resolved, &opts, &http).unwrap();
        assert_eq!(http.call_count(), 4);
        assert_eq!(std::fs::read(&dest).unwrap(), body);
        assert!(!part_path(&dest).exists());
    }

    #[test]
    fn private_without_token_is_rejected_before_any_network() {
        let (f, _body) = fc(
            "X.parquet",
            "canonical/sources/X.parquet",
            "canonical/sources",
            b"x",
            Some(7),
        );
        let resolved = resolved_with(vec![f], Some("10.70112/PRIV"), "private", vec![]);
        let http = MockHttp::new(|_| panic!("no network must happen"));
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            ..Default::default()
        };
        let err = fetch(&resolved, &opts, &http).unwrap_err();
        assert!(matches!(err, Error::TokenRequired(_)));
        assert_eq!(http.call_count(), 0);
    }

    #[test]
    fn checksum_mismatch_is_rejected_and_leaves_no_file() {
        let f = FileContract {
            name: "X.parquet".into(),
            relpath: "canonical/sources/X.parquet".into(),
            directory_label: "canonical/sources".into(),
            sha256: "0".repeat(64),
            size: 3,
            file_id: Some(1),
        };
        let resolved = resolved_with(vec![f], Some("10.70112/ABC"), "public", vec![]);
        let http = MockHttp::new(|_| MockResponse::ok(b"abc".to_vec()));
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            ..Default::default()
        };
        let err = fetch(&resolved, &opts, &http).unwrap_err();
        assert!(matches!(err, Error::ChecksumMismatch { .. }));
        assert!(!dir.path().join("demo/canonical/sources/X.parquet").exists());
        assert!(!part_path(&dir.path().join("demo/canonical/sources/X.parquet")).exists());
    }

    #[test]
    fn fetches_from_open_zenodo_origin() {
        let (f, body) = fc(
            "X.parquet",
            "canonical/sources/X.parquet",
            "canonical/sources",
            b"zenodo-bytes",
            None,
        );
        let origins = vec![Origin {
            kind: "zenodo".into(),
            mode: "canonical".into(),
            locator: "10.5281/zenodo.42".into(),
            access: "open".into(),
        }];
        for tier in ["public", "public_origin"] {
            let resolved = resolved_with(vec![f.clone()], None, tier, origins.clone());
            let body2 = body.clone();
            let http = MockHttp::new(move |call| {
                if call.url == "https://zenodo.org/api/records/42" {
                    MockResponse::ok(br#"{"files":[{"key":"X.parquet","links":{"self":"https://zenodo.org/dl/X.parquet"}}]}"#.to_vec())
                } else {
                    assert_eq!(call.url, "https://zenodo.org/dl/X.parquet");
                    MockResponse::ok(body2.clone())
                }
            });
            let dir = tempfile::tempdir().unwrap();
            let opts = FetchOptions {
                cache_dir: Some(dir.path().to_string_lossy().into()),
                ..Default::default()
            };
            let res = fetch(&resolved, &opts, &http).unwrap();
            assert_eq!(res.files[0].status, "downloaded");
            assert_eq!(
                std::fs::read(dir.path().join("demo/canonical/sources/X.parquet")).unwrap(),
                body
            );
        }
    }

    #[test]
    fn unhosted_private_contract_refuses_cache_miss_before_token_check() {
        let (f, body) = fc(
            "X.parquet",
            "canonical/sources/X.parquet",
            "canonical/sources",
            b"x",
            None,
        );
        let origins = vec![Origin {
            kind: "url".into(),
            mode: "raw".into(),
            locator: "https://vendor/".into(),
            access: "manual".into(),
        }];
        let resolved = resolved_with(vec![f], None, "private", origins);
        let http = MockHttp::new(|_| panic!("no network must happen"));
        let dir = tempfile::tempdir().unwrap();
        let opts = FetchOptions {
            cache_dir: Some(dir.path().to_string_lossy().into()),
            ..Default::default()
        };
        for token in [None, Some("token".to_string())] {
            let opts = FetchOptions {
                token,
                ..opts.clone()
            };
            assert!(matches!(
                fetch(&resolved, &opts, &http),
                Err(Error::NotFetchable(_))
            ));
        }

        let file = dir.path().join("demo/canonical/sources/X.parquet");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, body).unwrap();
        let report = fetch(&resolved, &opts, &http).unwrap();
        assert_eq!(report.files[0].status, "cached");
        assert_eq!(http.call_count(), 0);
    }
}

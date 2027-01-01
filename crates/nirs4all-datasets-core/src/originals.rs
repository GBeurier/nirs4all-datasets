// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Original files only. A local path never contacts the provider or mutates the cache.

use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    browser::original_request, hash::sha256_hex_file, retrieve_raw, Error, HttpClient,
    ResourceStatus, Result, RetrieveOptions, RetrieveRequest, RetrieveResult,
};

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct OriginalOptions {
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub retrieval: RetrieveOptions,
}

pub(crate) fn original_path(local: &Path, name: &str) -> Result<PathBuf> {
    let path = if local.is_dir() {
        local.join(name)
    } else {
        local.to_owned()
    };
    if path.file_name().and_then(|n| n.to_str()) != Some(name)
        || path.is_symlink()
        || !path.is_file()
    {
        return Err(Error::InvalidArgument(format!(
            "Expected original file {name}"
        )));
    }
    Ok(path)
}

/// Preserve the provider error and point to the official page for manual access.
pub(crate) fn request_files(
    request: &RetrieveRequest,
    opts: &RetrieveOptions,
    http: &dyn HttpClient,
) -> Result<RetrieveResult> {
    let guidance = || {
        let entry = &crate::browser::metadata()["datasets"][&request.dataset_id];
        let page = crate::browser::origin(entry);
        let local = if request.route.resources.is_empty() {
            ""
        } else {
            " Supply an authorized copy via path for offline preparation."
        };
        format!(". Check provider access at {page}.{local}")
    };
    let mut result = retrieve_raw(request, opts, http).map_err(|error| match error {
        Error::Http(message) => Error::Http(format!("{message}{}", guidance())),
        error => error,
    })?;
    for status in &mut result.resources {
        if let Some(reason) = status
            .reason
            .as_mut()
            .filter(|reason| reason.starts_with("http: "))
        {
            reason.push_str(&guidance());
        }
    }
    Ok(result)
}

/// Return per-resource paths and observed hashes. Verification requires a pinned
/// digest for every file. An unknown provider inventory cannot be checked offline.
pub fn originals(
    id: &str,
    opts: &OriginalOptions,
    http: &dyn HttpClient,
) -> Result<RetrieveResult> {
    let request = match original_request(id) {
        Err(Error::UnknownDataset(_))
            if crate::browser::local_descriptor(id).is_some() || crate::delegates::contains(id) =>
        {
            let choices = crate::selection::info(id)?;
            let hint = if choices["inputs"]
                .as_array()
                .is_some_and(|inputs| inputs.iter().any(|kind| kind == "originals"))
            {
                format!("See n4ds origin-plan {id} for the required files and n4ds get {id} --path for preparation")
            } else {
                format!("See n4ds info {id} for supported inputs")
            };
            return Err(Error::NotFetchable(format!("{id} is local-only. {hint}")));
        }
        result => result?,
    };
    let req: RetrieveRequest = serde_json::from_value(request)?;
    let Some(local) = &opts.path else {
        return request_files(&req, &opts.retrieval, http);
    };
    if req.route.resources.is_empty() {
        return Err(Error::NotFetchable(format!(
            "{id}: no declared inventory for offline verification"
        )));
    }
    let mut resources = Vec::new();
    for file in req.route.resources {
        let name = file
            .file_name
            .ok_or_else(|| Error::InvalidArgument("missing original filename".into()))?;
        let path = original_path(local, &name)?;
        let bytes = fs::metadata(&path)?.len();
        let digest = sha256_hex_file(&path)?;
        if let Some(expected) = &file.sha256 {
            if &digest != expected {
                return Err(Error::ChecksumMismatch {
                    name,
                    expected: expected.clone(),
                    actual: digest,
                });
            }
        }
        if file.size.is_some_and(|size| size != bytes) {
            return Err(Error::NotFetchable(format!(
                "{name}: original size mismatch"
            )));
        }
        let verified = file.sha256.is_some();
        resources.push(ResourceStatus {
            id: file.id,
            path: Some(path.to_string_lossy().into_owned()),
            status: if verified {
                "local"
            } else {
                "local_unverified"
            }
            .into(),
            verified,
            sha256: Some(digest),
            bytes: Some(bytes),
            extracted: vec![],
            reason: None,
        });
    }
    let dir = if local.is_dir() {
        local.as_path()
    } else {
        local.parent().unwrap_or(Path::new("."))
    };
    Ok(RetrieveResult {
        dir: dir.to_string_lossy().into_owned(),
        ok: true,
        verified: resources.iter().all(|r| r.verified),
        route_id: req.route.id,
        resources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::testing::MockHttp;

    #[test]
    fn local_only_originals_point_to_the_origin_plan() {
        let dir = tempfile::tempdir().unwrap();
        let http = MockHttp::new(|_| panic!("unexpected network request"));
        let options = OriginalOptions {
            path: Some(dir.path().into()),
            ..Default::default()
        };
        let error = originals("corn_eigenvector_nir", &options, &http).unwrap_err();
        assert!(matches!(error, Error::NotFetchable(message)
            if message.contains("n4ds origin-plan corn_eigenvector_nir")));
        assert!(matches!(
            originals("unknown-dataset", &options, &http),
            Err(Error::UnknownDataset(_))
        ));
        assert_eq!(http.call_count(), 0);
    }
}

// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Raw-resource retrieval engine.
//!
//! This is deliberately narrower than canonical [`crate::fetch`]: it retrieves raw
//! origin resources into a cache and reports what happened. It does not claim that
//! the resulting dataset is byte-identical to the canonical manifest; callers must
//! run a canonicalization layer (`nirs4all-io`, `nirs4all-formats`, or a recipe)
//! before exposing a dataset object.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cache::{default_cache_dir, safe_join};
use crate::download::{is_web_page, read_only_cache, Download, LockedDestination};
use crate::error::{Error, Result};
use crate::hash::sha256_hex_file;
use crate::http::HttpClient;
mod mendeley;

use crate::origins::{ckan, dataverse, figshare, zenodo};

const DEFAULT_MAX_TOTAL_BYTES: u64 = 1_000_000_000;

/// Raw-retrieval request accepted by the C/Python ABI.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetrieveRequest {
    /// Dataset id; used only to namespace the cache.
    pub dataset_id: String,
    /// Retrieval route, usually copied from `descriptor.retrieval.routes[]`.
    pub route: RetrievalRoute,
}

/// Options for raw-resource retrieval.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RetrieveOptions {
    /// Cache root. Defaults to the same OS cache root as canonical fetch.
    #[serde(default)]
    pub cache_dir: Option<String>,
    /// Per-request timeout, interpreted by the concrete HTTP client.
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    /// Safety cap for the total downloaded bytes in this call.
    #[serde(default)]
    pub max_total_bytes: Option<u64>,
}

impl RetrieveOptions {
    /// Parse options from JSON; empty/null means defaults.
    pub fn from_json(s: &str) -> Result<RetrieveOptions> {
        if s.trim().is_empty() {
            Ok(RetrieveOptions::default())
        } else {
            Ok(serde_json::from_str(s)?)
        }
    }
}

/// One retrieval route.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetrievalRoute {
    pub id: String,
    #[serde(default)]
    pub access: String,
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub provider: String,
    pub locator: String,
    #[serde(default)]
    pub landing_url: Option<String>,
    #[serde(default)]
    pub api_url: Option<String>,
    #[serde(default)]
    pub max_total_bytes: Option<u64>,
    #[serde(default)]
    pub resources: Vec<RetrievalResource>,
}

/// One retrievable resource.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetrievalResource {
    pub id: String,
    #[serde(default)]
    pub role: String,
    #[serde(default = "default_true")]
    pub required: bool,
    pub selector: RetrievalSelector,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub unpack: RetrievalUnpack,
}

/// Provider-specific selector.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetrievalSelector {
    pub kind: String,
    pub value: String,
}

/// Archive extraction instruction.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RetrievalUnpack {
    #[serde(default)]
    pub archive: bool,
    #[serde(default)]
    pub members: Vec<String>,
}

/// Result returned by raw retrieval.
#[derive(Debug, Clone, Serialize)]
pub struct RetrieveResult {
    pub dir: String,
    pub ok: bool,
    pub verified: bool,
    pub route_id: String,
    pub resources: Vec<ResourceStatus>,
}

/// One resource's status.
#[derive(Debug, Clone, Serialize)]
pub struct ResourceStatus {
    pub id: String,
    pub path: Option<String>,
    pub status: String,
    pub verified: bool,
    pub sha256: Option<String>,
    pub bytes: Option<u64>,
    pub extracted: Vec<String>,
    pub reason: Option<String>,
}

/// Retrieve raw resources for one route.
pub fn retrieve_raw(
    request: &RetrieveRequest,
    opts: &RetrieveOptions,
    http: &dyn HttpClient,
) -> Result<RetrieveResult> {
    if request.dataset_id.trim().is_empty() {
        return Err(Error::InvalidArgument(
            "retrieve request dataset_id must be non-empty".into(),
        ));
    }
    let route = &request.route;
    if route.method != "raw_retrieve" {
        return Err(Error::NotFetchable(format!(
            "route {:?} has method {:?}; expected 'raw_retrieve'",
            route.id, route.method
        )));
    }
    if route.access != "open" && !route.access.is_empty() {
        return Err(Error::NotFetchable(format!(
            "route {:?} is not open (access={:?})",
            route.id, route.access
        )));
    }

    let cache_root = match &opts.cache_dir {
        Some(p) => PathBuf::from(p),
        None => default_cache_dir()?,
    };
    let route_dir = route_cache_dir(&cache_root, &request.dataset_id, &route.id)?;
    fs::create_dir_all(&route_dir)?;

    let limit = opts
        .max_total_bytes
        .or(route.max_total_bytes)
        .unwrap_or(DEFAULT_MAX_TOTAL_BYTES);
    let mut total = 0_u64;
    let mut statuses = Vec::new();
    let mut all_ok = true;
    let mut all_verified = true;

    let resources = if route.resources.is_empty() {
        match resources_from_route(route, http) {
            Ok(resources) => resources,
            Err(err) => {
                return Ok(RetrieveResult {
                    dir: route_dir.to_string_lossy().into_owned(),
                    ok: false,
                    verified: false,
                    route_id: route.id.clone(),
                    resources: vec![ResourceStatus {
                        id: "resource".into(),
                        path: None,
                        status: "failed".into(),
                        verified: false,
                        sha256: None,
                        bytes: None,
                        extracted: Vec::new(),
                        reason: Some(err.to_string()),
                    }],
                });
            }
        }
    } else {
        route.resources.clone()
    };

    let inventory = std::cell::OnceCell::new();
    let mut names = CacheNames::default();
    for resource in &resources {
        let resolve = || {
            if route.provider == "mendeley" && !route.resources.is_empty() {
                let files = inventory
                    .get_or_init(|| mendeley::inventory(route, http))
                    .as_ref()
                    // Callers add provider guidance to HTTP failures only.
                    .map_err(|error| match error {
                        Error::Http(message) => Error::Http(message.clone()),
                        error => Error::NotFetchable(error.to_string()),
                    })?;
                mendeley::resolve(files, resource)
            } else {
                Ok((resource_url(route, resource, http)?, resource.size))
            }
        };
        let status = names.claim(route, resource).and_then(|_| {
            retrieve_one(
                &cache_root,
                &route_dir,
                resolve,
                resource,
                http,
                limit,
                &mut total,
            )
        });
        match status {
            Ok(status) => {
                all_ok &= matches!(
                    status.status.as_str(),
                    "cached" | "cached_unverified" | "downloaded" | "downloaded_unverified"
                );
                all_verified &= status.verified;
                statuses.push(status);
            }
            Err(err) => {
                if resource.required {
                    all_ok = false;
                }
                all_verified = false;
                statuses.push(ResourceStatus {
                    id: resource.id.clone(),
                    path: None,
                    status: "failed".into(),
                    verified: false,
                    sha256: None,
                    bytes: None,
                    extracted: Vec::new(),
                    reason: Some(err.to_string()),
                });
            }
        }
    }

    Ok(RetrieveResult {
        dir: route_dir.to_string_lossy().into_owned(),
        ok: all_ok,
        verified: all_verified,
        route_id: route.id.clone(),
        resources: statuses,
    })
}

pub(crate) fn route_cache_dir(
    cache_root: &Path,
    dataset_id: &str,
    route_id: &str,
) -> Result<PathBuf> {
    let dataset_dir = safe_join(cache_root, dataset_id)?;
    safe_join(&dataset_dir.join("raw"), &safe_segment(route_id))
}

fn retrieve_one(
    cache_root: &Path,
    route_dir: &Path,
    resolve: impl Fn() -> Result<(String, Option<u64>)>,
    resource: &RetrievalResource,
    http: &dyn HttpClient,
    limit: u64,
    total: &mut u64,
) -> Result<ResourceStatus> {
    // A named, digest-pinned cache entry is independently verifiable. Resolve
    // its provider only on a miss, including for versioned Mendeley inventories.
    let resolved = if resource.sha256.is_some()
        && resource
            .file_name
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    {
        None
    } else {
        Some(resolve()?)
    };
    let file_name = resource_file_name(resource, resolved.as_ref().map_or("", |(url, _)| url));
    let size = resolved.as_ref().map_or(resource.size, |(_, size)| *size);
    let dest = safe_join(route_dir, &file_name)?;
    // A replacement may change both the ZIP name and its extracted tree.
    // Preparation holds the same route lock while it reads that pair.
    let _archive_guard = wants_archive(resource)
        .then(|| LockedDestination::acquire(cache_root, route_dir))
        .transpose()?;
    let locked = LockedDestination::acquire(cache_root, &dest);
    let expected = resource.sha256.as_ref().map(|s| s.to_lowercase());

    // Read-only cache hits need no writes, and publication is an atomic rename,
    // so an existing file is complete. Unpinned hits still report unverified.
    // Extraction, resume and publication always require a held lock, including
    // on an already cached archive.
    let read_only = !wants_archive(resource) && locked.as_ref().is_err_and(read_only_cache);
    if dest.exists() && (locked.is_ok() || read_only) {
        let meta = fs::metadata(&dest)?;
        let actual = sha256_hex_file(&dest)?;
        if size.map(|size| size == meta.len()).unwrap_or(true)
            && expected
                .as_ref()
                .map_or(!is_web_page(&dest, &file_name)?, |s| s == &actual)
        {
            let extracted = extract_if_requested(route_dir, resource, &dest)?;
            return Ok(ResourceStatus {
                id: resource.id.clone(),
                path: Some(dest.to_string_lossy().into_owned()),
                status: if expected.is_some() {
                    "cached"
                } else {
                    "cached_unverified"
                }
                .into(),
                verified: expected.is_some(),
                sha256: Some(actual),
                bytes: Some(meta.len()),
                extracted,
                reason: None,
            });
        }
    }

    let locked = locked?;
    let (url, size) = match resolved {
        Some(value) => value,
        None => resolve()?,
    };
    let (bytes, actual) = Download {
        url: &url,
        token: None,
        name: &file_name,
        dest: &locked,
        expected_sha: expected.as_deref(),
        expected_size: size,
    }
    .transfer(http, limit, total)?;

    let extracted = extract_if_requested(route_dir, resource, &dest)?;
    Ok(ResourceStatus {
        id: resource.id.clone(),
        path: Some(dest.to_string_lossy().into_owned()),
        status: if expected.is_some() {
            "downloaded"
        } else {
            "downloaded_unverified"
        }
        .into(),
        verified: expected.is_some(),
        sha256: Some(actual),
        bytes: Some(bytes),
        extracted,
        reason: None,
    })
}

fn resource_url(
    route: &RetrievalRoute,
    resource: &RetrievalResource,
    http: &dyn HttpClient,
) -> Result<String> {
    match resource.selector.kind.as_str() {
        "direct_url" => Ok(resource.selector.value.clone()),
        "api_file_name" => lookup_named_resource(route, resource, http, &resource.selector.value),
        "zenodo_key" if route.provider == "zenodo" => {
            lookup_named_resource(route, resource, http, &resource.selector.value)
        }
        "figshare_file_id" if route.provider == "figshare" => {
            let id = resource.selector.value.parse::<i64>().map_err(|_| {
                Error::InvalidArgument(format!(
                    "figshare_file_id selector for resource {:?} must be an integer",
                    resource.id
                ))
            })?;
            figshare::list_file_records(http, &route.locator)?
                .into_iter()
                .find(|f| f.id == id)
                .map(|f| f.url)
                .ok_or_else(|| {
                    Error::NotFetchable(format!(
                        "figshare article {:?} has no file id {} for resource {:?}",
                        route.locator, id, resource.id
                    ))
                })
        }
        "dataverse_file_id" if route.provider == "dataverse" => {
            let id = resource.selector.value.parse::<i64>().map_err(|_| {
                Error::InvalidArgument(format!(
                    "dataverse_file_id selector for resource {:?} must be an integer",
                    resource.id
                ))
            })?;
            Ok(dataverse::access_url(&dataverse_instance(route, http)?, id))
        }
        "archive_member" | "doi" => Err(Error::NotFetchable(format!(
            "selector kind {:?} for resource {:?} needs a higher-level archive/DOI route",
            resource.selector.kind, resource.id
        ))),
        _ if route.provider == "url" && route.locator.starts_with("http") => {
            Ok(route.locator.clone())
        }
        _ => Err(Error::NotFetchable(format!(
            "unsupported selector kind {:?} for resource {:?}",
            resource.selector.kind, resource.id
        ))),
    }
}

fn lookup_named_resource(
    route: &RetrievalRoute,
    resource: &RetrievalResource,
    http: &dyn HttpClient,
    name: &str,
) -> Result<String> {
    let by_name = match route.provider.as_str() {
        "zenodo" => zenodo::list_files(http, &route.locator),
        "figshare" => figshare::list_files(http, &route.locator),
        "dataverse" => dataverse::list_files_by_doi(http, &route.locator),
        "ckan" => ckan::list_files(http, &route.locator),
        provider => Err(Error::NotFetchable(format!(
            "provider {provider:?} does not support named resource lookup"
        ))),
    }?;
    let url = if route.provider == "dataverse" {
        dataverse::file_url(&by_name, "", name)
    } else {
        by_name.get(name)
    };
    url.cloned().ok_or_else(|| {
        Error::NotFetchable(format!(
            "provider {:?} locator {:?} has no resource named {:?} for {:?}",
            route.provider, route.locator, name, resource.id
        ))
    })
}

fn dataverse_instance(route: &RetrievalRoute, http: &dyn HttpClient) -> Result<String> {
    for value in [&route.api_url, &route.landing_url] {
        if let Some(url) = value.as_deref().filter(|u| u.starts_with("http")) {
            if let Some(instance) = scheme_host(url) {
                return Ok(instance);
            }
        }
    }
    if route.locator.starts_with("http") {
        if let Some(instance) = scheme_host(&route.locator) {
            return Ok(instance);
        }
    }
    dataverse::instance_from_doi(http, &route.locator)
}

fn scheme_host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let host = rest.split('/').next()?;
    if host.is_empty() {
        None
    } else {
        Some(format!("{scheme}://{host}"))
    }
}

/// Cache file names claimed by the resources of one route. Two different
/// originals under one name would return the same bytes for both resource IDs.
#[derive(Default)]
pub(crate) struct CacheNames<'a>(std::collections::HashMap<String, &'a RetrievalResource>);

impl<'a> CacheNames<'a> {
    /// The name used by both acquisition and preparation, known without a request.
    pub(crate) fn claim(
        &mut self,
        route: &RetrievalRoute,
        resource: &'a RetrievalResource,
    ) -> Result<String> {
        let url = if resource.selector.kind == "direct_url" {
            &resource.selector.value
        } else {
            &route.locator
        };
        let name = resource_file_name(resource, url);
        let first = *self.0.entry(name.clone()).or_insert(resource);
        let same_selector = first.selector.kind == resource.selector.kind
            && first.selector.value == resource.selector.value;
        let same_digest = first.sha256.is_some() && first.sha256 == resource.sha256;
        if same_selector || same_digest {
            Ok(name)
        } else {
            Err(Error::NotFetchable(format!(
                "Resources {:?} and {:?} are different originals named {name:?}",
                first.id, resource.id
            )))
        }
    }
}

fn resource_file_name(resource: &RetrievalResource, url: &str) -> String {
    if let Some(name) = &resource.file_name {
        if !name.trim().is_empty() {
            return name.trim().to_string();
        }
    }
    // Provider download URLs can share a basename (Zenodo ends with `/content`).
    let selector = resource.selector.value.trim();
    if !selector.is_empty()
        && matches!(
            resource.selector.kind.as_str(),
            "api_file_name" | "zenodo_key" | "figshare_file_id" | "dataverse_file_id"
        )
    {
        return selector.to_string();
    }
    let clean_url = url.split(['?', '#']).next().unwrap_or(url);
    let name = clean_url.rsplit('/').next().unwrap_or("").trim();
    if !name.is_empty() {
        name.to_string()
    } else {
        resource.id.clone()
    }
}

fn resources_from_route(
    route: &RetrievalRoute,
    http: &dyn HttpClient,
) -> Result<Vec<RetrievalResource>> {
    if route.provider == "mendeley" {
        return mendeley::enumerate(route, http);
    }
    if route.provider == "url" {
        return Ok(vec![resource_from_url(
            "resource".into(),
            route.locator.clone(),
            None,
        )]);
    }

    let by_name = match route.provider.as_str() {
        "zenodo" => zenodo::list_files(http, &route.locator),
        "figshare" => figshare::list_files(http, &route.locator),
        "dataverse" => dataverse::list_files_by_doi(http, &route.locator),
        "ckan" => ckan::list_files(http, &route.locator),
        provider => Err(Error::NotFetchable(format!(
            "provider {provider:?} cannot enumerate route resources"
        ))),
    }?;
    if by_name.is_empty() {
        return Err(Error::NotFetchable(format!(
            "provider {:?} locator {:?} exposed no files",
            route.provider, route.locator
        )));
    }
    let mut files: Vec<_> = by_name.into_iter().collect();
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(files
        .into_iter()
        .map(|(name, url)| resource_from_url(path_resource_id(&name), url, Some(name)))
        .collect())
}

/// Stable across listing order, insertions and cache roots. Hash the whole
/// relative path including folders and extension, before any filename escaping.
pub(crate) fn path_resource_id(relative: &str) -> String {
    format!(
        "resource_{}",
        crate::hash::sha256_hex_bytes(relative.as_bytes())
    )
}

fn resource_from_url(id: String, url: String, file_name: Option<String>) -> RetrievalResource {
    let format = file_name
        .as_deref()
        .and_then(format_from_name)
        .unwrap_or("unknown")
        .to_string();
    RetrievalResource {
        id,
        role: "raw".into(),
        required: true,
        selector: RetrievalSelector {
            kind: "direct_url".into(),
            value: url,
        },
        file_name,
        format: Some(format),
        sha256: None,
        size: None,
        unpack: RetrievalUnpack::default(),
    }
}

fn format_from_name(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    for (suffix, format) in [
        (".csv.gz", "csv_gz"),
        (".csv", "csv"),
        (".xlsx", "xlsx"),
        (".xls", "xlsx"),
        (".zip", "zip"),
        (".mat", "mat"),
        (".rda", "rda"),
        (".sqlite", "sqlite"),
        (".db", "sqlite"),
        (".spc", "spc"),
        (".parquet", "parquet"),
        (".json", "json"),
        (".txt", "txt"),
    ] {
        if lower.ends_with(suffix) {
            return Some(format);
        }
    }
    None
}

fn default_true() -> bool {
    true
}

pub(crate) fn wants_archive(resource: &RetrievalResource) -> bool {
    resource.unpack.archive || resource.format.as_deref() == Some("zip")
}

fn extract_if_requested(
    route_dir: &Path,
    resource: &RetrievalResource,
    archive_path: &Path,
) -> Result<Vec<String>> {
    if !wants_archive(resource) {
        return Ok(Vec::new());
    }
    let file = fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| {
        Error::InvalidArgument(format!(
            "could not read ZIP archive {}: {e}",
            archive_path.display()
        ))
    })?;
    let parent = route_dir.join("extracted");
    let extract_dir = safe_join(&parent, &safe_segment(&resource.id))?;
    fs::create_dir_all(&parent)?;
    // Populate a fresh directory under the download lock. A new edition can
    // drop or rename members, and a failed extraction must not mix editions.
    // Discovered routes scan every file below route_dir. Keep incomplete
    // extractions outside that tree even if the process is interrupted.
    let staging = tempfile::Builder::new()
        .prefix(".n4ds-extract-")
        .tempdir_in(
            route_dir
                .parent()
                .ok_or_else(|| Error::InvalidArgument("Missing raw cache parent".into()))?,
        )?;
    let next = staging.path().join("next");
    fs::create_dir(&next)?;
    let mut wanted: std::collections::BTreeSet<&str> =
        resource.unpack.members.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| {
            Error::InvalidArgument(format!("could not inspect ZIP member {i}: {e}"))
        })?;
        if file.is_dir() {
            continue;
        }
        let name = file
            .name()
            .map_err(|e| Error::InvalidArgument(format!("could not decode ZIP member {i}: {e}")))?
            .into_owned();
        if !resource.unpack.members.is_empty() && !wanted.remove(name.as_str()) {
            continue;
        }
        let dest = safe_join(&next, &name)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = fs::File::create_new(&dest)?;
        io::copy(&mut file, &mut writer)?;
        out.push(
            safe_join(&extract_dir, &name)?
                .to_string_lossy()
                .into_owned(),
        );
    }
    if !wanted.is_empty() {
        return Err(Error::NotFetchable(format!(
            "Missing requested ZIP members {wanted:?}"
        )));
    }
    let previous = staging.path().join("previous");
    if extract_dir.try_exists()? {
        fs::rename(&extract_dir, &previous)?;
    }
    if let Err(error) = fs::rename(&next, &extract_dir) {
        if previous.exists() && fs::rename(&previous, &extract_dir).is_err() {
            // Leave the previous extraction recoverable if the rollback fails.
            let _ = staging.keep();
        }
        return Err(error.into());
    }
    Ok(out)
}

pub(crate) fn safe_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "route".into()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::sha256_hex_bytes;
    use crate::http::testing::{MockHttp, MockResponse};

    #[test]
    fn misspelled_byte_limits_are_rejected() {
        let err = RetrieveOptions::from_json(r#"{"max_total_byte":1}"#).unwrap_err();
        assert!(err.to_string().contains("max_total_byte"));
    }

    #[test]
    fn retrieves_direct_url_with_checksum() {
        let body = b"raw bytes";
        let sha = sha256_hex_bytes(body);
        let dir = tempfile::tempdir().unwrap();
        let req = RetrieveRequest {
            dataset_id: "demo".into(),
            route: RetrievalRoute {
                id: "official".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "url".into(),
                locator: "https://example.test/raw.csv".into(),
                landing_url: None,
                api_url: None,
                max_total_bytes: None,
                resources: vec![RetrievalResource {
                    id: "spectra".into(),
                    role: "spectra".into(),
                    required: true,
                    selector: RetrievalSelector {
                        kind: "direct_url".into(),
                        value: "https://example.test/raw.csv".into(),
                    },
                    file_name: Some("raw.csv".into()),
                    format: Some("csv".into()),
                    sha256: Some(sha.clone()),
                    size: None,
                    unpack: RetrievalUnpack::default(),
                }],
            },
        };
        let http = MockHttp::new(move |_| MockResponse::ok(body.to_vec()));
        let res = retrieve_raw(
            &req,
            &RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                timeout_secs: None,
                max_total_bytes: None,
            },
            &http,
        )
        .unwrap();
        assert!(res.ok);
        assert!(res.verified);
        assert_eq!(res.resources[0].status, "downloaded");
        assert_eq!(res.resources[0].sha256.as_deref(), Some(sha.as_str()));
    }

    #[test]
    fn resolves_zenodo_key_before_download() {
        let dir = tempfile::tempdir().unwrap();
        let req = RetrieveRequest {
            dataset_id: "demo".into(),
            route: RetrievalRoute {
                id: "zenodo_raw".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "zenodo".into(),
                locator: "10.5281/zenodo.123".into(),
                landing_url: None,
                api_url: None,
                max_total_bytes: None,
                resources: vec![RetrievalResource {
                    id: "archive".into(),
                    role: "archive".into(),
                    required: true,
                    selector: RetrievalSelector {
                        kind: "zenodo_key".into(),
                        value: "demo.zip".into(),
                    },
                    file_name: Some("demo.zip".into()),
                    format: Some("unknown".into()),
                    sha256: None,
                    size: None,
                    unpack: RetrievalUnpack::default(),
                }],
            },
        };
        let http = MockHttp::new(|call| {
            if call.url.contains("/api/records/123") {
                MockResponse::ok(
                    br#"{"files":[{"key":"demo.zip","links":{"self":"https://zenodo.example/files/demo.zip"}}]}"#.to_vec(),
                )
            } else {
                MockResponse::ok(b"zip bytes".to_vec())
            }
        });
        let res = retrieve_raw(
            &req,
            &RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                timeout_secs: None,
                max_total_bytes: None,
            },
            &http,
        )
        .unwrap();
        assert!(res.ok);
        assert!(!res.verified);
        assert_eq!(res.resources[0].status, "downloaded_unverified");
        assert_eq!(http.call_count(), 2);
    }

    #[test]
    fn enumerates_provider_route_when_resources_are_empty() {
        let dir = tempfile::tempdir().unwrap();
        let req = RetrieveRequest {
            dataset_id: "demo".into(),
            route: RetrievalRoute {
                id: "zenodo_all".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "zenodo".into(),
                locator: "https://zenodo.org/records/123".into(),
                landing_url: None,
                api_url: None,
                max_total_bytes: None,
                resources: Vec::new(),
            },
        };
        let http = MockHttp::new(|call| {
            if call.url.contains("/api/records/123") {
                MockResponse::ok(
                    br#"{"files":[{"key":"demo.csv","links":{"self":"https://zenodo.example/files/demo.csv"}}]}"#.to_vec(),
                )
            } else {
                MockResponse::ok(b"a,b\n1,2\n".to_vec())
            }
        });
        let res = retrieve_raw(
            &req,
            &RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                timeout_secs: None,
                max_total_bytes: None,
            },
            &http,
        )
        .unwrap();
        assert!(res.ok);
        assert_eq!(res.resources[0].id, path_resource_id("demo.csv"));
        assert!(res.resources[0]
            .path
            .as_deref()
            .unwrap()
            .ends_with("demo.csv"));
    }

    #[test]
    fn archive_replacement_never_merges_editions_or_publishes_partial_results() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let stored = dir.path().join("data.zip");
        let mut resource = request_for_test(None, None).route.resources.remove(0);
        resource.format = Some("zip".into());
        let write = |name| {
            let mut writer = zip::ZipWriter::new(fs::File::create(&stored).unwrap());
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"a;b\n1;2\n").unwrap();
            writer.finish().unwrap();
        };
        write("old.csv");
        let first = extract_if_requested(dir.path(), &resource, &stored).unwrap();
        write("new.csv");
        resource.unpack.members = vec!["new.csv".into(), "absent.csv".into()];
        assert!(extract_if_requested(dir.path(), &resource, &stored).is_err());
        let old = Path::new(&first[0]);
        assert!(old.is_file());
        assert!(!old.with_file_name("new.csv").exists());
        resource.unpack.members.clear();
        let second = extract_if_requested(dir.path(), &resource, &stored).unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(Path::new(&second[0]), old.with_file_name("new.csv"));
        assert!(!old.exists());
    }

    #[test]
    fn dataverse_paths_and_archive_ids_survive_inventory_reordering() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let opts = options_for_test(&dir);
        let mut req = request_for_test(None, None);
        req.route.resources.clear();
        req.route.provider = "dataverse".into();
        req.route.locator = "10.0000/demo".into();
        let inventory = |reverse| {
            MockHttp::new(move |call| {
                if call.url.starts_with("https://doi.org/") {
                    return MockResponse::redirect("https://dv.test/dataset.xhtml");
                }
                if call.url.contains("/versions/") {
                    let mut files = vec![
                        serde_json::json!({"directoryLabel": "a", "dataFile": {"filename": "data.zip", "id": 12}}),
                        serde_json::json!({"directoryLabel": "b", "dataFile": {"filename": "data.zip", "id": 34}}),
                    ];
                    if reverse {
                        files.reverse();
                    }
                    return MockResponse::ok(serde_json::to_vec(&files).unwrap());
                }
                let id = call.url.rsplit('/').next().unwrap();
                let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
                writer
                    .start_file("data.csv", zip::write::SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(id.as_bytes()).unwrap();
                MockResponse::ok(writer.finish().unwrap().into_inner())
            })
        };
        let a = retrieve_raw(&req, &opts, &inventory(false)).unwrap();
        let b = retrieve_raw(&req, &opts, &inventory(true)).unwrap();
        assert!(a.ok && b.ok);
        assert_eq!(a.resources.len(), 2);
        assert_eq!(b.resources.len(), 2);
        for (i, (name, contents)) in [("a/data.zip", "12"), ("b/data.zip", "34")]
            .iter()
            .enumerate()
        {
            let first = &a.resources[i];
            assert_eq!(first.id, path_resource_id(name));
            assert_eq!(b.resources[i].id, first.id);
            assert_eq!(b.resources[i].extracted, first.extracted);
            assert!(Path::new(first.path.as_ref().unwrap()).ends_with(*name));
            assert_eq!(fs::read_to_string(&first.extracted[0]).unwrap(), *contents);
        }
    }

    #[test]
    fn named_pinned_cache_hits_do_not_require_provider_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let opts = options_for_test(&dir);
        let mut request = request_for_test(Some(3), Some(sha256_hex_bytes(b"abc")));
        let cache = dir.path().join("resume_test/raw/official");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("raw.csv"), b"abc").unwrap();
        request.route.resources[0].selector = RetrievalSelector {
            kind: "api_file_name".into(),
            value: "raw.csv".into(),
        };
        let offline = MockHttp::new(|_| panic!("unexpected provider request"));
        for (provider, locator) in [
            ("mendeley", "https://data.mendeley.com/datasets/abc/1"),
            ("figshare", "10.6084/m9.figshare.123.v2"),
            ("zenodo", "10.5281/zenodo.123"),
        ] {
            request.route.provider = provider.into();
            request.route.locator = locator.into();
            let result = retrieve_raw(&request, &opts, &offline).unwrap();
            assert!(result.ok && result.verified);
            assert_eq!(result.resources[0].status, "cached");
        }
        fs::write(cache.join("raw.csv"), b"bad").unwrap();
        let provider = MockHttp::new(|_| MockResponse::status(503));
        assert!(!retrieve_raw(&request, &opts, &provider).unwrap().ok);
        assert_eq!(provider.call_count(), 1);
    }

    #[cfg(feature = "prepare")]
    #[test]
    fn unnamed_provider_files_keep_distinct_cache_names_through_preparation() {
        let dir = tempfile::tempdir().unwrap();
        let mut request = request_for_test(None, None);
        request.route.provider = "zenodo".into();
        request.route.locator = "10.5281/zenodo.123".into();
        let mut resource = request.route.resources.remove(0);
        resource.file_name = None;
        for name in ["a.csv", "b.csv"] {
            resource.id = name.replace('.', "_");
            resource.selector = RetrievalSelector {
                kind: "zenodo_key".into(),
                value: name.into(),
            };
            request.route.resources.push(resource.clone());
        }
        let http = MockHttp::new(|call| {
            if call.url.ends_with("/a.csv/content") {
                MockResponse::ok(b"a;b\n1;2\n".to_vec())
            } else if call.url.ends_with("/b.csv/content") {
                MockResponse::ok(b"a;b\n3;4\n5;6\n".to_vec())
            } else {
                MockResponse::ok(
                    br#"{"files":[
                    {"key":"a.csv","links":{"self":"https://zenodo.test/files/a.csv/content"}},
                    {"key":"b.csv","links":{"self":"https://zenodo.test/files/b.csv/content"}}
                ]}"#
                    .to_vec(),
                )
            }
        });
        let opts = options_for_test(&dir);
        let result = retrieve_raw(&request, &opts, &http).unwrap();
        assert!(result.ok);
        assert_ne!(result.resources[0].path, result.resources[1].path);
        let prepared = crate::prepare_raw(
            &request,
            &crate::PrepareOptions {
                cache_dir: opts.cache_dir.clone(),
            },
        )
        .unwrap();
        assert!(prepared.ok);
        assert_eq!(prepared.resources[0].n_rows, Some(1));
        assert_eq!(prepared.resources[1].n_rows, Some(2));
    }

    #[cfg(feature = "prepare")]
    #[test]
    fn different_originals_never_share_a_cached_file() {
        let dir = tempfile::tempdir().unwrap();
        let opts = options_for_test(&dir);
        let mut request = request_for_test(None, None);
        let mut other = request.route.resources[0].clone();
        other.id = "other".into();
        other.selector.value = "https://example.test/other/raw.csv".into();
        request.route.resources.push(other);
        let http = MockHttp::new(|_| MockResponse::ok(b"a;b\n1;2\n".to_vec()));
        let result = retrieve_raw(&request, &opts, &http).unwrap();
        assert!(!result.ok);
        assert_eq!(result.resources[0].status, "downloaded_unverified");
        assert_eq!(result.resources[1].status, "failed");
        assert!(result.resources[1].path.is_none());
        assert_eq!(http.call_count(), 1);
        let opts = crate::PrepareOptions {
            cache_dir: opts.cache_dir,
        };
        assert!(crate::prepare_raw(&request, &opts).is_err());
        request.route.resources[1].required = false;
        let prepared = crate::prepare_raw(&request, &opts).unwrap();
        assert!(prepared.ok);
        assert_eq!(prepared.resources.len(), 1);
    }

    #[test]
    fn mendeley_inventory_failures_remain_http_errors() {
        let dir = tempfile::tempdir().unwrap();
        let mut request = request_for_test(None, None);
        request.route.provider = "mendeley".into();
        request.route.locator = "https://data.mendeley.com/datasets/abc/1".into();
        request.route.resources[0].selector.kind = "api_file_name".into();
        let http = MockHttp::new(|_| MockResponse::status(403));
        let result = retrieve_raw(&request, &options_for_test(&dir), &http).unwrap();
        assert!(!result.ok);
        let reason = result.resources[0].reason.as_deref().unwrap();
        assert!(reason.starts_with("http: Mendeley"), "{reason}");
    }

    #[test]
    fn retrieves_ckan_route_by_enumerating_package_show() {
        let dir = tempfile::tempdir().unwrap();
        let req = RetrieveRequest {
            dataset_id: "ecosis_demo".into(),
            route: RetrievalRoute {
                id: "origin_001".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "ckan".into(),
                locator: "https://data.ecosis.org/dataset/3d-lma-leaf-level-spectra".into(),
                landing_url: Some(
                    "https://data.ecosis.org/dataset/3d-lma-leaf-level-spectra".into(),
                ),
                api_url: Some(
                    "https://data.ecosis.org/api/3/action/package_show?id=3d-lma-leaf-level-spectra"
                        .into(),
                ),
                max_total_bytes: None,
                resources: Vec::new(),
            },
        };
        let http = MockHttp::new(|call| {
            if call.url.contains("/api/3/action/package_show") {
                MockResponse::ok(
                    br#"{"success":true,"result":{"resources":[
                        {"name":"spectra.csv","url":"https://data.ecosis.org/dataset/p/resource/a/download/spectra.csv"}
                    ]}}"#
                        .to_vec(),
                )
            } else {
                MockResponse::ok(b"wave,refl\n400,0.1\n".to_vec())
            }
        });
        let res = retrieve_raw(
            &req,
            &RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                timeout_secs: None,
                max_total_bytes: None,
            },
            &http,
        )
        .unwrap();
        assert!(res.ok);
        assert!(!res.verified); // raw retrieval: no canonical SHA-256 to check against
        assert_eq!(res.resources.len(), 1);
        assert!(res.resources[0]
            .path
            .as_deref()
            .unwrap()
            .ends_with("spectra.csv"));
        assert_eq!(http.call_count(), 2); // package_show + one download
    }

    #[test]
    fn rejects_size_guard_and_removes_part() {
        let dir = tempfile::tempdir().unwrap();
        let req = RetrieveRequest {
            dataset_id: "demo".into(),
            route: RetrievalRoute {
                id: "official".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "url".into(),
                locator: "https://example.test/raw.csv".into(),
                landing_url: None,
                api_url: None,
                max_total_bytes: Some(2),
                resources: Vec::new(),
            },
        };
        let http = MockHttp::new(|_| MockResponse::ok(b"too large".to_vec()));
        let res = retrieve_raw(
            &req,
            &RetrieveOptions {
                cache_dir: Some(dir.path().to_string_lossy().into_owned()),
                timeout_secs: None,
                max_total_bytes: None,
            },
            &http,
        )
        .unwrap();
        assert!(!res.ok);
        assert_eq!(res.resources[0].status, "failed");
        assert!(!dir.path().join("demo/raw/official/raw.csv.part").exists());
    }

    fn request_for_test(size: Option<u64>, sha256: Option<String>) -> RetrieveRequest {
        RetrieveRequest {
            dataset_id: "resume_test".into(),
            route: RetrievalRoute {
                id: "official".into(),
                access: "open".into(),
                method: "raw_retrieve".into(),
                provider: "url".into(),
                locator: "https://example.test/raw.csv".into(),
                landing_url: None,
                api_url: None,
                max_total_bytes: None,
                resources: vec![RetrievalResource {
                    id: "raw".into(),
                    role: "raw".into(),
                    required: true,
                    selector: RetrievalSelector {
                        kind: "direct_url".into(),
                        value: "https://example.test/raw.csv".into(),
                    },
                    file_name: Some("raw.csv".into()),
                    format: None,
                    sha256,
                    size,
                    unpack: RetrievalUnpack::default(),
                }],
            },
        }
    }

    fn options_for_test(dir: &tempfile::TempDir) -> RetrieveOptions {
        RetrieveOptions {
            cache_dir: Some(dir.path().to_string_lossy().into_owned()),
            ..Default::default()
        }
    }

    #[cfg(not(target_os = "emscripten"))]
    #[test]
    fn cached_files_remain_available_without_a_writable_lock() {
        const BODY: &[u8] = b"mock data";
        for pinned in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let opts = options_for_test(&dir);
            let request = request_for_test(None, pinned.then(|| sha256_hex_bytes(BODY)));
            let origin = MockHttp::new(|_| MockResponse::ok(BODY.to_vec()));
            assert!(retrieve_raw(&request, &opts, &origin).unwrap().ok);
            let lock = dir
                .path()
                .join(".n4ds-locks/resume_test/raw/official/raw.csv.lock");
            let mut permissions = fs::metadata(&lock).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(&lock, permissions).unwrap();

            let offline = MockHttp::new(|_| panic!("a cached file needs no request"));
            let result = retrieve_raw(&request, &opts, &offline).unwrap();
            assert!(result.ok, "{:?}", result.resources[0].reason);
            assert_eq!(result.verified, pinned);
            let suffix = if pinned { "" } else { "_unverified" };
            assert_eq!(result.resources[0].status, format!("cached{suffix}"));
        }
    }

    #[cfg(not(target_os = "emscripten"))]
    #[test]
    fn concurrent_retrieval_rechecks_the_published_file_under_lock() {
        use std::sync::mpsc::{channel, Sender};
        use std::time::Duration;

        const BODY: &[u8] = b"mock data";
        const TIMEOUT: Duration = Duration::from_secs(10);
        struct PausedHttp(Sender<Sender<()>>);
        struct Body(Option<Sender<Sender<()>>>, io::Cursor<&'static [u8]>);
        impl io::Read for Body {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if let Some(ready) = self.0.take() {
                    // The writer has created the partial and has not written a byte.
                    let (resume, wait) = channel();
                    ready.send(resume).unwrap();
                    wait.recv_timeout(TIMEOUT).unwrap();
                }
                self.1.read(buf)
            }
        }
        impl HttpClient for PausedHttp {
            fn get(
                &self,
                _: &str,
                _: &[(String, String)],
                _: bool,
                _: Option<u64>,
            ) -> Result<crate::http::HttpResponse> {
                Ok(crate::http::HttpResponse {
                    status: 200,
                    location: None,
                    etag: None,
                    content_length: Some(BODY.len() as u64),
                    content_range: None,
                    body: Box::new(Body(Some(self.0.clone()), io::Cursor::new(BODY))),
                })
            }
        }

        for pinned in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let opts = options_for_test(&dir);
            let digest = sha256_hex_bytes(BODY);
            let request = request_for_test(Some(BODY.len() as u64), pinned.then(|| digest.clone()));
            let route = dir.path().join("resume_test/raw/official");
            let (ready, wait) = channel();
            let first = PausedHttp(ready);
            let second = MockHttp::new(|_| panic!("the second request must reuse the cache"));
            let (started, waiting) = channel();
            std::thread::scope(|scope| {
                let a = scope.spawn(|| retrieve_raw(&request, &opts, &first).unwrap());
                let resume = wait.recv_timeout(TIMEOUT).unwrap();
                assert_eq!(fs::metadata(route.join("raw.csv.part")).unwrap().len(), 0);
                assert_eq!(route.join("raw.csv.part.json").exists(), pinned);
                let b = scope.spawn(|| {
                    let lock = fs::File::options()
                        .read(true)
                        .write(true)
                        .open(
                            dir.path()
                                .join(".n4ds-locks/resume_test/raw/official/raw.csv.lock"),
                        )
                        .unwrap();
                    assert!(matches!(lock.try_lock(), Err(fs::TryLockError::WouldBlock)));
                    started.send(()).unwrap();
                    retrieve_raw(&request, &opts, &second).unwrap()
                });
                waiting.recv_timeout(TIMEOUT).unwrap();
                resume.send(()).unwrap();
                for (result, status) in [
                    (a.join().unwrap(), "downloaded"),
                    (b.join().unwrap(), "cached"),
                ] {
                    assert!(result.ok);
                    assert_eq!(result.verified, pinned);
                    let file = &result.resources[0];
                    let suffix = if pinned { "" } else { "_unverified" };
                    assert_eq!(file.status, format!("{status}{suffix}"));
                    assert_eq!(file.sha256.as_ref(), Some(&digest));
                    assert_eq!(file.bytes, Some(BODY.len() as u64));
                    assert_eq!(fs::read(file.path.as_ref().unwrap()).unwrap(), BODY);
                }
                assert!(!route.join("raw.csv.part").exists());
                assert!(!route.join("raw.csv.part.json").exists());
            });
        }
    }

    fn partial_response(body: &[u8]) -> MockResponse {
        let mut r = MockResponse::ok(body.to_vec());
        r.etag = Some("\"v1\"".into());
        r.content_length = Some(6);
        r
    }

    #[test]
    fn resumes_truncated_response_with_strong_etag_and_range() {
        let dir = tempfile::tempdir().unwrap();
        let request = request_for_test(Some(6), None);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |call| {
            assert_eq!(call.header("Accept-Encoding"), Some("identity"));
            if calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                assert_eq!(call.range_start, None);
                partial_response(b"abc")
            } else {
                assert_eq!(call.range_start, Some(3));
                assert_eq!(call.header("If-Range"), Some("\"v1\""));
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.etag = Some("\"v1\"".into());
                r.content_range = Some("bytes 3-5/6".into());
                r
            }
        });
        let opts = options_for_test(&dir);
        assert!(!retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert!(dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
        assert!(retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert_eq!(
            fs::read(dir.path().join("resume_test/raw/official/raw.csv")).unwrap(),
            b"abcdef"
        );
    }

    #[test]
    fn server_ignoring_range_restarts_without_appending() {
        let dir = tempfile::tempdir().unwrap();
        let request = request_for_test(Some(6), None);
        let count = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |call| {
            if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                partial_response(b"abc")
            } else {
                assert_eq!(call.range_start, Some(3));
                MockResponse::ok(b"ABCDEF".to_vec())
            }
        });
        let opts = options_for_test(&dir);
        assert!(!retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert!(retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert_eq!(
            fs::read(dir.path().join("resume_test/raw/official/raw.csv")).unwrap(),
            b"ABCDEF"
        );
    }

    #[test]
    fn rejects_wrong_content_range_and_clears_partial() {
        let dir = tempfile::tempdir().unwrap();
        let request = request_for_test(Some(6), None);
        let count = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |_| {
            if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                partial_response(b"abc")
            } else {
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.etag = Some("\"v1\"".into());
                r.content_range = Some("bytes 2-4/6".into());
                r
            }
        });
        let opts = options_for_test(&dir);
        assert!(!retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert!(!retrieve_raw(&request, &opts, &http).unwrap().ok);
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
        assert!(!dir.path().join("resume_test/raw/official/raw.csv").exists());
    }

    #[test]
    fn rejects_unpinned_truncation_checksum_and_size_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let opts = options_for_test(&dir);
        let req = request_for_test(Some(6), None);
        let http = MockHttp::new(|_| {
            let mut r = MockResponse::ok(b"abc".to_vec());
            r.content_length = Some(6);
            r
        });
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
        let req = request_for_test(Some(5), None);
        assert!(
            !retrieve_raw(
                &req,
                &opts,
                &MockHttp::new(|_| MockResponse::ok(b"abcdef".to_vec()))
            )
            .unwrap()
            .ok
        );
        let req = request_for_test(Some(6), Some(sha256_hex_bytes(b"ABCDEF")));
        assert!(
            !retrieve_raw(
                &req,
                &opts,
                &MockHttp::new(|_| MockResponse::ok(b"abcdef".to_vec()))
            )
            .unwrap()
            .ok
        );
        assert!(!dir.path().join("resume_test/raw/official/raw.csv").exists());
    }

    #[test]
    fn a_login_page_is_not_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("resume_test/raw/official/raw.csv");
        let opts = options_for_test(&dir);
        let req = request_for_test(None, None);
        let page = b"\n<!DOCTYPE html>\n<html><title>Login</title></html>";
        let login = MockHttp::new(|_| MockResponse::ok(page.to_vec()));
        let answer = retrieve_raw(&req, &opts, &login).unwrap();
        assert!(!answer.ok);
        let reason = answer.resources[0].reason.as_deref().unwrap();
        assert!(reason.contains("web page instead of raw.csv"), "{reason}");
        assert!(!path.exists());

        // A page that an earlier release kept as the file is downloaded again.
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, page).unwrap();
        let open = MockHttp::new(|_| MockResponse::ok(b"400,401\n1,2\n".to_vec()));
        assert!(retrieve_raw(&req, &opts, &open).unwrap().ok);
        assert_eq!(fs::read(&path).unwrap(), b"400,401\n1,2\n");
    }

    #[test]
    fn rejects_invalid_existing_cache_length() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("resume_test/raw/official/raw.csv");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"bad").unwrap();
        let req = request_for_test(Some(6), None);
        let http = MockHttp::new(|_| MockResponse::ok(b"abcdef".to_vec()));
        assert!(
            retrieve_raw(&req, &options_for_test(&dir), &http)
                .unwrap()
                .ok
        );
        assert_eq!(fs::read(path).unwrap(), b"abcdef");
        assert_eq!(http.call_count(), 1);
    }

    #[test]
    fn reconnect_charges_only_the_bytes_kept_after_resume_or_restart() {
        struct BrokenReader(bool);
        impl io::Read for BrokenReader {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.0 {
                    return Err(io::Error::new(
                        io::ErrorKind::ConnectionReset,
                        "interrupted",
                    ));
                }
                self.0 = true;
                buf[..3].copy_from_slice(b"abc");
                Ok(3)
            }
        }
        struct InterruptedHttp {
            calls: std::sync::Mutex<usize>,
            range_status: u16,
        }
        impl HttpClient for InterruptedHttp {
            fn get(
                &self,
                _url: &str,
                headers: &[(String, String)],
                _follow: bool,
                range: Option<u64>,
            ) -> Result<crate::http::HttpResponse> {
                let mut count = self.calls.lock().unwrap();
                *count += 1;
                if *count == 1 {
                    assert_eq!(range, None);
                    return Ok(crate::http::HttpResponse {
                        status: 200,
                        location: None,
                        etag: Some("\"v1\"".into()),
                        content_length: Some(6),
                        content_range: None,
                        body: Box::new(BrokenReader(false)),
                    });
                }
                if *count == 2 {
                    assert_eq!(range, Some(3));
                    assert!(headers
                        .iter()
                        .any(|(k, v)| k == "If-Range" && v == "\"v1\""));
                    if self.range_status != 200 {
                        return Ok(crate::http::HttpResponse {
                            status: self.range_status,
                            location: None,
                            etag: Some("\"v1\"".into()),
                            content_length: Some(3),
                            content_range: Some("bytes 3-5/6".into()),
                            body: Box::new(io::Cursor::new(b"def")),
                        });
                    }
                } else {
                    assert_eq!(range, None);
                    assert_eq!(self.range_status, 416);
                }
                Ok(crate::http::HttpResponse {
                    status: 200,
                    location: None,
                    etag: None,
                    content_length: Some(6),
                    content_range: None,
                    body: Box::new(io::Cursor::new(b"ABCDEF")),
                })
            }
        }
        let req = request_for_test(Some(6), None);
        for range_status in [206, 200, 416] {
            let dir = tempfile::tempdir().unwrap();
            let http = InterruptedHttp {
                calls: std::sync::Mutex::new(0),
                range_status,
            };
            let mut total = 2; // An earlier resource consumed two bytes.
            let status = retrieve_one(
                dir.path(),
                dir.path(),
                || Ok((req.route.locator.clone(), req.route.resources[0].size)),
                &req.route.resources[0],
                &http,
                8,
                &mut total,
            )
            .unwrap();
            assert_eq!(total, 8);
            assert_eq!(
                *http.calls.lock().unwrap(),
                if range_status == 416 { 3 } else { 2 }
            );
            let expected = if range_status == 206 {
                b"abcdef"
            } else {
                b"ABCDEF"
            };
            assert_eq!(fs::read(status.path.unwrap()).unwrap(), expected);
        }
    }

    #[test]
    fn resumed_size_limit_removes_partial_and_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let req = request_for_test(Some(6), None);
        let count = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |_| {
            if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                partial_response(b"abc")
            } else {
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.etag = Some("\"v1\"".into());
                r.content_range = Some("bytes 3-5/6".into());
                r
            }
        });
        let mut opts = options_for_test(&dir);
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        opts.max_total_bytes = Some(4);
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part.json")
            .exists());
    }

    #[test]
    fn accepts_complete_unknown_length_response_as_unverified() {
        let dir = tempfile::tempdir().unwrap();
        let req = request_for_test(None, None);
        let http = MockHttp::new(|_| {
            let mut r = MockResponse::ok(b"complete chunked body".to_vec());
            r.content_length = None;
            r
        });
        let result = retrieve_raw(&req, &options_for_test(&dir), &http).unwrap();
        assert!(result.ok);
        assert!(!result.verified);
        assert_eq!(result.resources[0].status, "downloaded_unverified");
        assert_eq!(
            fs::read(dir.path().join("resume_test/raw/official/raw.csv")).unwrap(),
            b"complete chunked body"
        );
    }

    #[test]
    fn sha_pin_allows_resume_without_etag() {
        let dir = tempfile::tempdir().unwrap();
        let req = request_for_test(Some(6), Some(sha256_hex_bytes(b"abcdef")));
        let count = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |call| {
            if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                let mut r = MockResponse::ok(b"abc".to_vec());
                r.content_length = Some(6);
                r.etag = Some("W/\"weak\"".into());
                r
            } else {
                assert_eq!(call.range_start, Some(3));
                assert_eq!(call.header("If-Range"), None);
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.content_range = Some("bytes 3-5/6".into());
                r
            }
        });
        let opts = options_for_test(&dir);
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        let result = retrieve_raw(&req, &opts, &http).unwrap();
        assert!(result.ok);
        assert!(result.verified);
    }

    #[test]
    fn weak_etag_without_sha_does_not_retain_partial() {
        let dir = tempfile::tempdir().unwrap();
        let req = request_for_test(Some(6), None);
        let http = MockHttp::new(|_| {
            let mut r = partial_response(b"abc");
            r.etag = Some("W/\"weak\"".into());
            r
        });
        assert!(
            !retrieve_raw(&req, &options_for_test(&dir), &http)
                .unwrap()
                .ok
        );
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
    }

    #[test]
    fn changed_etag_cannot_append_to_old_partial() {
        let dir = tempfile::tempdir().unwrap();
        let req = request_for_test(Some(6), None);
        let count = std::sync::atomic::AtomicUsize::new(0);
        let http = MockHttp::new(move |_| {
            if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                partial_response(b"abc")
            } else {
                let mut r = MockResponse::ok(b"def".to_vec());
                r.status = 206;
                r.etag = Some("\"v2\"".into());
                r.content_range = Some("bytes 3-5/6".into());
                r
            }
        });
        let opts = options_for_test(&dir);
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        assert!(!retrieve_raw(&req, &opts, &http).unwrap().ok);
        assert!(!dir
            .path()
            .join("resume_test/raw/official/raw.csv.part")
            .exists());
        assert!(!dir.path().join("resume_test/raw/official/raw.csv").exists());
    }
}

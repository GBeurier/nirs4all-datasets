// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Resolve a versioned Mendeley public inventory once, before transferring files.

use super::{resource_from_url, Error, HttpClient, Result, RetrievalResource, RetrievalRoute};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

fn entries(http: &dyn HttpClient, url: &str, key: &str) -> Result<Vec<Value>> {
    let resp = http.get(url, &[], true, None)?;
    if !resp.is_success() {
        return Err(Error::Http(format!("Mendeley {key}: HTTP {}", resp.status)));
    }
    let body: Value = serde_json::from_str(&resp.text()?)?;
    let values = if body.is_array() {
        &body
    } else {
        body.get(key).unwrap_or(&body["data"])
    };
    values
        .as_array()
        .cloned()
        .ok_or_else(|| Error::NotFetchable(format!("Missing Mendeley {key}")))
}

pub(super) fn resolve(
    route: &RetrievalRoute,
    http: &dyn HttpClient,
) -> Result<Vec<RetrievalResource>> {
    let invalid =
        || Error::NotFetchable("Invalid Mendeley dataset version or file inventory".into());
    let (dataset, version) = route
        .locator
        .strip_prefix("https://data.mendeley.com/datasets/")
        .and_then(|v| v.split_once('/'))
        .ok_or_else(invalid)?;
    if dataset.is_empty()
        || !dataset.bytes().all(|b| b.is_ascii_alphanumeric())
        || version.is_empty()
        || !version.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(invalid());
    }
    let root = format!("https://data.mendeley.com/public-api/datasets/{dataset}");
    let mut folders = vec!["root".to_string()];
    for folder in entries(http, &format!("{root}/folders/{version}"), "folders")? {
        let id = folder["id"].as_str().ok_or_else(invalid)?;
        if id.is_empty()
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(invalid());
        }
        folders.push(id.into());
    }
    let mut seen = HashSet::new();
    let mut inventory = BTreeMap::new();
    for folder in folders {
        let mut offset = 0;
        loop {
            let url = format!(
                "{root}/files?folder_id={folder}&version={version}&$start={offset}&$limit=1000"
            );
            let files = entries(http, &url, "files")?;
            let n = files.len();
            let before = seen.len();
            for f in files {
                let details = &f["content_details"];
                let Some(url) = f["download_url"]
                    .as_str()
                    .or_else(|| details["download_url"].as_str())
                else {
                    continue;
                };
                if !seen.insert(url.to_owned()) {
                    continue;
                }
                let name = f["filename"].as_str().ok_or_else(invalid)?;
                let size = f["size"].as_u64().or_else(|| details["size"].as_u64());
                if !url.starts_with("https://")
                    || matches!(name, "" | "." | "..")
                    || name.contains(['/', '\\'])
                    || inventory
                        .insert(name.to_owned(), (url.to_owned(), size))
                        .is_some()
                {
                    return Err(invalid());
                }
            }
            if n < 1000 {
                break;
            }
            if seen.len() == before {
                return Err(invalid());
            }
            offset += 1000;
        }
    }
    if inventory.is_empty() {
        return Err(invalid());
    }
    if route.resources.is_empty() {
        return Ok(inventory
            .into_iter()
            .enumerate()
            .map(|(i, (name, (url, size)))| {
                let mut item = resource_from_url(format!("original_{}", i + 1), url, Some(name));
                item.size = size;
                item
            })
            .collect());
    }
    route
        .resources
        .iter()
        .map(|r| {
            if r.selector.kind != "api_file_name" {
                return Err(invalid());
            }
            let (url, size) = inventory.get(&r.selector.value).ok_or_else(|| {
                Error::NotFetchable(format!("Missing Mendeley file {:?}", r.selector.value))
            })?;
            let mut item = r.clone();
            item.size = item.size.or(*size);
            item.selector.kind = "direct_url".into();
            item.selector.value = url.clone();
            Ok(item)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::testing::{MockHttp, MockResponse};

    #[test]
    fn folders_and_root_share_one_versioned_inventory() {
        let http = MockHttp::new(|call| {
            if call.url.ends_with("/folders/6") {
                MockResponse::ok(br#"{"folders":[{"id":"abc"}]}"#)
            } else if call.url.contains("folder_id=root&version=6") {
                MockResponse::ok(br#"{"data":[]}"#)
            } else if call.url.contains("folder_id=abc&version=6") {
                MockResponse::ok(br#"[{"filename":"raw.csv","content_details":{"download_url":"https://example.test/data","size":42}}]"#)
            } else {
                panic!("unexpected request")
            }
        });
        let mut route:RetrievalRoute=serde_json::from_value(serde_json::json!({"id":"example","provider":"mendeley","locator":"https://data.mendeley.com/datasets/cp2hdhkys3/6","resources":[{"id":"csv","selector":{"kind":"api_file_name","value":"raw.csv"}}]})).unwrap();
        let data = resolve(&route, &http).unwrap();
        assert_eq!(data[0].size, Some(42));
        assert_eq!(data[0].selector.value, "https://example.test/data");
        assert_eq!(http.call_count(), 3);
        route.resources[0].selector.value = "missing.csv".into();
        assert!(resolve(&route, &http).is_err());
    }
}

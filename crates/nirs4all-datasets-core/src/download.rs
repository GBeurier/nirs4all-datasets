// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! Native transfer shared by canonical acquisition and raw origin recipes.
//! Only a strong validator or a pinned digest permits reusing a partial file.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::cache::part_path;
use crate::error::{Error, Result};
use crate::hash::{sha256_hex_bytes, HashingWriter};
use crate::http::{HttpClient, HttpResponse};

/// An origin that asks to log in answers 200 with its login page.
pub(super) fn is_web_page(path: &Path, file_name: &str) -> Result<bool> {
    let name = file_name.to_ascii_lowercase();
    if [".htm", ".html", ".xhtml"]
        .iter()
        .any(|e| name.ends_with(e))
    {
        return Ok(false);
    }
    let mut start = Vec::new();
    fs::File::open(path)?.take(512).read_to_end(&mut start)?;
    let text = String::from_utf8_lossy(&start).to_ascii_lowercase();
    let text = text.trim_start_matches('\u{feff}').trim_start();
    Ok(text.starts_with("<!doctype html") || text.starts_with("<html"))
}

#[derive(Debug, Serialize, Deserialize)]
struct PartialDownload {
    url_hash: String,
    etag: Option<String>,
    sha256: Option<String>,
    expected_size: Option<u64>,
    representation_size: Option<u64>,
}

fn sidecar_path(part: &Path) -> PathBuf {
    let mut name = part.as_os_str().to_os_string();
    name.push(".json");
    PathBuf::from(name)
}

fn remove_partial(part: &Path, sidecar: &Path) {
    let _ = fs::remove_file(part);
    let _ = fs::remove_file(sidecar);
}

fn is_strong_etag(tag: &str) -> bool {
    tag.starts_with('"') && tag.ends_with('"') && tag.len() >= 2
}

fn parse_content_range(value: &str) -> Option<(u64, u64, u64)> {
    let value = value.strip_prefix("bytes ")?;
    let (range, total) = value.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start: u64 = start.parse().ok()?;
    let end: u64 = end.parse().ok()?;
    let total: u64 = total.parse().ok()?;
    if start > end || end >= total {
        return None;
    }
    Some((start, end, total))
}

pub(super) struct Download<'a> {
    pub url: &'a str,
    pub token: Option<&'a str>,
    pub dest: &'a Path,
    pub name: &'a str,
    pub expected_sha: Option<&'a str>,
    pub expected_size: Option<u64>,
}

impl Download<'_> {
    fn request(
        &self,
        http: &dyn HttpClient,
        offset: u64,
        etag: Option<&str>,
    ) -> Result<HttpResponse> {
        let range = (offset > 0).then_some(offset);
        let mut headers = vec![("Accept-Encoding".to_string(), "identity".to_string())];
        if let Some(tag) = etag {
            headers.push(("If-Range".into(), tag.into()));
        }
        if let Some(token) = self.token {
            // Reacquire signed storage URLs from the original endpoint on resume.
            // Neither automatic redirects nor storage requests may carry the key.
            headers.push(("X-Dataverse-key".into(), token.into()));
            let response = http.get(self.url, &headers, false, range)?;
            if !response.is_redirect() {
                return Ok(response);
            }
            headers.pop();
            let location = response.location.ok_or_else(|| {
                Error::Http(format!(
                    "download {} redirected without a Location header",
                    self.name
                ))
            })?;
            return http.get(&location, &headers, true, range);
        }
        http.get(self.url, &headers, true, range)
    }

    /// Download under a shared byte budget. Reuse an interrupted transfer on
    /// disk, and reconnect twice on transient read failures within this call.
    pub fn transfer(
        &self,
        http: &dyn HttpClient,
        limit: u64,
        total: &mut u64,
    ) -> Result<(u64, String)> {
        if let Some(parent) = self.dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = part_path(self.dest);
        let sidecar = sidecar_path(&tmp);
        let expected = self.expected_sha.map(str::to_ascii_lowercase);
        let url_hash = sha256_hex_bytes(self.url.as_bytes());
        let mut saved = fs::read(&sidecar)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<PartialDownload>(&bytes).ok())
            .filter(|s| {
                s.url_hash == url_hash
                    && s.sha256 == expected
                    && s.expected_size == self.expected_size
                    && (s.etag.as_deref().is_some_and(is_strong_etag) || expected.is_some())
            });
        let mut offset = fs::symlink_metadata(&tmp)
            .ok()
            .filter(|m| m.is_file())
            .map_or(0, |m| m.len());
        let mut retries = 0;
        loop {
            if offset == 0 || saved.is_none() {
                remove_partial(&tmp, &sidecar);
                offset = 0;
                saved = None;
            }
            let remaining = limit.saturating_sub(*total);
            // On a reconnect the accepted prefix is already charged to this call.
            let charged = if retries == 0 { 0 } else { offset };
            if self.expected_size.unwrap_or(offset).saturating_sub(charged) > remaining {
                remove_partial(&tmp, &sidecar);
                return Err(byte_limit(limit));
            }
            let etag = saved.as_ref().and_then(|s| s.etag.as_deref());
            let response = self.request(http, offset, etag)?;
            if offset > 0 && response.status == 416 {
                // A stale local prefix must not trap subsequent calls in a 416 loop.
                saved = None;
                continue;
            }
            if !matches!(response.status, 200 | 206) {
                return Err(Error::Http(format!(
                    "download {} failed: HTTP {}",
                    self.name, response.status
                )));
            }
            if response.status == 200 && offset > 0 {
                // Range ignored or If-Range no longer matched. Never append a full body.
                remove_partial(&tmp, &sidecar);
                offset = 0;
            }
            let representation_size = match checked_length(&response, offset, saved.as_ref()) {
                Ok(length) => length,
                Err(err) => {
                    remove_partial(&tmp, &sidecar);
                    return Err(err);
                }
            };
            if let (Some(expected), Some(actual)) = (self.expected_size, representation_size) {
                if expected != actual {
                    remove_partial(&tmp, &sidecar);
                    return Err(Error::Http(format!(
                        "download {} has length {actual}, expected {expected}",
                        self.name
                    )));
                }
            }
            let promised = self.expected_size.or(representation_size);
            let extra = if retries == 0 { offset } else { 0 };
            if extra > remaining
                || promised.is_some_and(|n| n.saturating_sub(offset) > remaining - extra)
            {
                remove_partial(&tmp, &sidecar);
                return Err(byte_limit(limit));
            }
            *total += extra;
            let tag = response.etag.filter(|tag| is_strong_etag(tag));
            let can_resume = tag.is_some() || expected.is_some();
            if can_resume {
                let partial = PartialDownload {
                    url_hash: url_hash.clone(),
                    etag: tag,
                    sha256: expected.clone(),
                    expected_size: self.expected_size,
                    representation_size,
                };
                fs::write(&sidecar, serde_json::to_vec(&partial)?)?;
                saved = Some(partial);
            }
            let mut writer = if offset == 0 {
                HashingWriter::new(fs::File::create_new(&tmp)?)
            } else {
                let file = fs::OpenOptions::new().read(true).write(true).open(&tmp)?;
                HashingWriter::resume(file, offset)?
            };
            let mut body = response.body;
            let copied = copy_limited(&mut body, &mut writer, limit, total);
            let (file, actual, bytes) = writer.finish();
            if let Err(err) = copied {
                drop(file);
                if can_resume && retries < 2 && matches!(&err, Error::Io(e) if transient(e.kind()))
                {
                    drop(body);
                    std::thread::sleep(Duration::from_secs(1 << retries));
                    retries += 1;
                    offset = bytes;
                    continue;
                }
                if !can_resume || matches!(err, Error::NotFetchable(_)) {
                    remove_partial(&tmp, &sidecar);
                }
                return Err(err);
            }
            file.sync_all()?;
            drop(file);
            if promised.is_some_and(|n| bytes != n) {
                if !can_resume || promised.is_some_and(|n| bytes >= n) {
                    remove_partial(&tmp, &sidecar);
                }
                return Err(Error::Http(format!(
                    "download {} ended at {bytes} bytes, expected {promised:?}",
                    self.name
                )));
            }
            if let Some(expected) = &expected {
                if actual != *expected {
                    remove_partial(&tmp, &sidecar);
                    return Err(Error::ChecksumMismatch {
                        name: self.name.into(),
                        expected: expected.clone(),
                        actual,
                    });
                }
            } else if is_web_page(&tmp, self.name)? {
                remove_partial(&tmp, &sidecar);
                return Err(Error::NotFetchable(format!(
                    "the origin answered with a web page instead of {}, it may ask to log in",
                    self.name
                )));
            }
            fs::rename(&tmp, self.dest)?;
            let _ = fs::remove_file(&sidecar);
            return Ok((bytes, actual));
        }
    }
}

fn checked_length(
    response: &HttpResponse,
    offset: u64,
    saved: Option<&PartialDownload>,
) -> Result<Option<u64>> {
    if response.status == 200 {
        return Ok(response.content_length);
    }
    let Some(previous) = saved.filter(|_| offset > 0) else {
        return Err(Error::Http(
            "unexpected partial response for a full request".into(),
        ));
    };
    let Some((start, end, length)) = response
        .content_range
        .as_deref()
        .and_then(parse_content_range)
    else {
        return Err(Error::Http(
            "invalid Content-Range in resumed response".into(),
        ));
    };
    if start != offset
        || end + 1 != length
        || response
            .content_length
            .is_some_and(|n| n != end - start + 1)
    {
        return Err(Error::Http(
            "resumed response has an incorrect Content-Range".into(),
        ));
    }
    if previous.etag.is_some() && response.etag != previous.etag {
        return Err(Error::Http(
            "resumed response changed or omitted its ETag".into(),
        ));
    }
    if previous.representation_size.is_some_and(|n| n != length) {
        return Err(Error::Http(
            "resumed response changed its total length".into(),
        ));
    }
    Ok(Some(length))
}

fn transient(kind: io::ErrorKind) -> bool {
    matches!(
        kind,
        io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::TimedOut
            | io::ErrorKind::UnexpectedEof
            | io::ErrorKind::WouldBlock
    )
}

fn byte_limit(limit: u64) -> Error {
    Error::NotFetchable(format!(
        "download exceeds the configured byte limit ({limit} bytes)"
    ))
}

fn copy_limited<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    limit: u64,
    total: &mut u64,
) -> Result<()> {
    let mut buf = vec![0_u8; 1 << 20];
    loop {
        // At the boundary, read one extra byte to distinguish EOF from a body
        // that exceeds its allowance, without buffering a full excess chunk.
        let remaining = limit - *total;
        let capacity = remaining.min(buf.len() as u64 - 1) as usize + 1;
        let n = match reader.read(&mut buf[..capacity]) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if n == 0 {
            return Ok(());
        }
        if n as u64 > remaining {
            *total = limit;
            return Err(byte_limit(limit));
        }
        writer.write_all(&buf[..n])?;
        *total += n as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::testing::{MockHttp, MockResponse};

    #[test]
    fn known_size_is_checked_before_network_and_unknown_length_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("raw");
        let mut job = Download {
            url: "https://example.test/data",
            token: None,
            dest: &dest,
            name: "raw",
            expected_sha: None,
            expected_size: Some(5),
        };
        let http = MockHttp::new(|_| {
            let mut r = MockResponse::ok(b"abcde".to_vec());
            r.content_length = None;
            r
        });
        let mut total = 2;
        assert!(job.transfer(&http, 6, &mut total).is_err());
        assert_eq!(http.call_count(), 0);
        job.expected_size = None;
        assert!(job.transfer(&http, 6, &mut total).is_err());
        assert_eq!(total, 6);
        assert!(!dest.exists() && !part_path(&dest).exists());
    }

    #[test]
    fn stale_range_restarts_once_without_appending() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("raw");
        let digest = sha256_hex_bytes(b"abcdef");
        let job = Download {
            url: "https://example.test/data",
            token: None,
            dest: &dest,
            name: "raw",
            expected_sha: Some(&digest),
            expected_size: Some(6),
        };
        let first = MockHttp::new(|_| {
            let mut r = MockResponse::ok(b"abc".to_vec());
            r.content_length = Some(6);
            r
        });
        assert!(job.transfer(&first, 6, &mut 0).is_err());
        let next = MockHttp::new(|request| {
            if let Some(start) = request.range_start {
                assert_eq!(start, 3);
                MockResponse::status(416)
            } else {
                MockResponse::ok(b"abcdef".to_vec())
            }
        });
        assert_eq!(job.transfer(&next, 6, &mut 0).unwrap(), (6, digest.clone()));
        assert_eq!(next.call_count(), 2);
        assert_eq!(fs::read(dest).unwrap(), b"abcdef");
    }

    #[test]
    fn a_denied_resume_does_not_consume_a_different_identity() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("protected");
        let job = Download {
            url: "https://example.test/data",
            token: Some("example-key"),
            dest: &dest,
            name: "protected",
            expected_sha: None,
            expected_size: Some(6),
        };
        let http = MockHttp::new(|call| {
            assert_eq!(call.header("X-Dataverse-key"), Some("example-key"));
            MockResponse::status(403)
        });
        let error = job.transfer(&http, 6, &mut 0).unwrap_err().to_string();
        assert_eq!(http.call_count(), 1);
        assert!(error.contains("403") && !error.contains("example-key"));
        assert!(!dest.exists() && !part_path(&dest).exists());
    }
}

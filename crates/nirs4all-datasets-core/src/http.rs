// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
//! The HTTP seam. All network I/O goes through [`HttpClient`] so the resolvers and
//! the fetch orchestration are unit-tested against an injected fake — exactly as the
//! Python suite injects a fake `requests.Session`. The real implementation
//! ([`UreqClient`], behind the default `net` feature) is a thin blocking ureq wrapper
//! using rustls (no system OpenSSL, so it cross-compiles and packages cleanly).

use std::io::Read;

use crate::error::Result;

/// One HTTP response: status, an optional `Location` header (for redirect handling),
/// and the body as a streaming reader (never buffered whole in memory here).
pub struct HttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// The `Location` header, if present (used to follow a redirect manually).
    pub location: Option<String>,
    /// Strong or weak entity tag supplied by the origin.
    pub etag: Option<String>,
    /// Length of this response body, if supplied.
    pub content_length: Option<u64>,
    /// The Content-Range header, if supplied.
    pub content_range: Option<String>,
    /// The response body as a reader.
    pub body: Box<dyn Read + Send>,
}

impl HttpResponse {
    /// Whether the status is 2xx.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Whether the status is a 3xx redirect.
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }

    /// Read the whole body into a string (for small JSON API responses).
    pub fn text(self) -> Result<String> {
        let mut s = String::new();
        let mut body = self.body;
        body.read_to_string(&mut s)?;
        Ok(s)
    }
}

/// A blocking HTTP GET seam.
pub trait HttpClient {
    /// Perform a GET.
    ///
    /// * `headers` — extra request headers (e.g. `X-Dataverse-key`).
    /// * `follow_redirects` — when `false`, a 3xx is returned as-is (status +
    ///   `Location`) so the caller can decide whether to replay auth on the redirect.
    /// * `range_start` — when set, request `Range: bytes=<start>-` (resume support).
    fn get(
        &self,
        url: &str,
        headers: &[(String, String)],
        follow_redirects: bool,
        range_start: Option<u64>,
    ) -> Result<HttpResponse>;
}

// ---------------------------------------------------------------------------
// Real client (ureq + rustls), behind the default `net` feature.
// ---------------------------------------------------------------------------
#[cfg(all(feature = "net", not(target_os = "emscripten")))]
mod ureq_client {
    use std::time::Duration;

    use super::{HttpClient, HttpResponse};
    use crate::error::{Error, Result};

    /// A blocking [`HttpClient`] backed by ureq (rustls TLS).
    pub struct UreqClient {
        follow: ureq::Agent,
        no_follow: ureq::Agent,
    }

    impl UreqClient {
        /// Build a client with the given per-request read/connect timeout (seconds).
        pub fn new(timeout_secs: u64) -> Self {
            let secs = timeout_secs.max(1);
            let build = |redirects: u32| {
                ureq::AgentBuilder::new()
                    .redirects(redirects)
                    .timeout_connect(Duration::from_secs(30))
                    .timeout_read(Duration::from_secs(secs))
                    .user_agent(concat!(
                        "nirs4all-datasets-core/",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .build()
            };
            UreqClient {
                follow: build(10),
                no_follow: build(0),
            }
        }
    }

    impl Default for UreqClient {
        fn default() -> Self {
            UreqClient::new(300)
        }
    }

    /// Honor short explicit waits. A longer wait, date or unreadable value is a
    /// reason to stop, never to send another request before the specified time.
    fn retry_delay(status: u16, retry_after: Option<&str>, attempt: u32) -> Option<Duration> {
        if attempt >= 2 || !matches!(status, 408 | 429 | 500 | 502 | 503 | 504) {
            return None;
        }
        let seconds = match retry_after {
            Some(raw) => raw.trim().parse::<u64>().ok()?,
            None if status == 429 => 30,
            None => 1 << attempt,
        };
        (seconds <= 60).then_some(Duration::from_secs(seconds))
    }

    fn send(req: ureq::Request) -> Result<ureq::Response> {
        use ureq::ErrorKind::{ConnectionFailed, Dns, Io};
        let mut attempt = 0;
        loop {
            let delay = match req.clone().call() {
                Ok(response) => return Ok(response),
                Err(ureq::Error::Status(status, response)) => {
                    let Some(delay) = retry_delay(status, response.header("Retry-After"), attempt)
                    else {
                        return Ok(response);
                    };
                    delay
                }
                Err(ureq::Error::Transport(t)) => {
                    if attempt >= 2 || !matches!(t.kind(), ConnectionFailed | Dns | Io) {
                        // Transport::Display may contain a signed URL including its query.
                        return Err(Error::Http(format!("transport: {}", t.kind())));
                    }
                    Duration::from_secs(1 << attempt)
                }
            };
            std::thread::sleep(delay);
            attempt += 1;
        }
    }

    #[cfg(test)]
    #[test]
    fn bounded_retries_obey_rate_limits_and_never_replay_access_denials() {
        assert_eq!(retry_delay(503, None, 1), Some(Duration::from_secs(2)));
        assert_eq!(retry_delay(503, None, 2), None);
        assert_eq!(retry_delay(429, None, 0), Some(Duration::from_secs(30)));
        assert_eq!(
            retry_delay(429, Some("12"), 0),
            Some(Duration::from_secs(12))
        );
        assert_eq!(retry_delay(429, Some("120"), 0), None);
        assert_eq!(
            retry_delay(429, Some("Sun, 06 Nov 2033 08:49:37 GMT"), 0),
            None
        );
        for status in [400, 401, 403, 404, 416] {
            assert_eq!(retry_delay(status, Some("0"), 0), None);
        }
    }

    fn allows_dataverse_key(request: &ureq::Request) -> bool {
        request.request_url().is_ok_and(|parsed| {
            let url = parsed.as_url();
            url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
                && (parsed.scheme() == "https"
                    || (parsed.scheme() == "http"
                        && parsed
                            .host()
                            .trim_matches(['[', ']'])
                            .parse::<std::net::IpAddr>()
                            .is_ok_and(|ip| ip.is_loopback())))
        })
    }

    #[test]
    fn dataverse_credentials_require_https_or_loopback() {
        for url in [
            "https://dv.example/api",
            "http://127.0.0.1:8080",
            "http://[::1]:8080/",
        ] {
            assert!(allows_dataverse_key(&ureq::get(url)));
        }
        for url in [
            "http://dv.example",
            "https://user:password@dv.example",
            "invalid",
        ] {
            assert!(!allows_dataverse_key(&ureq::get(url)));
        }
    }

    impl HttpClient for UreqClient {
        fn get(
            &self,
            url: &str,
            headers: &[(String, String)],
            follow_redirects: bool,
            range_start: Option<u64>,
        ) -> Result<HttpResponse> {
            let has_key = headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("X-Dataverse-key"));
            let agent = if follow_redirects && !has_key {
                &self.follow
            } else {
                &self.no_follow
            };
            let mut req = agent.get(url);
            if has_key && !allows_dataverse_key(&req) {
                return Err(Error::Http(
                    "Dataverse credentials require HTTPS or a loopback IP and no URL credentials"
                        .into(),
                ));
            }
            for (k, v) in headers {
                req = req.set(k, v);
            }
            if let Some(start) = range_start {
                req = req.set("Range", &format!("bytes={start}-"));
            }
            let resp = send(req)?;
            let status = resp.status();
            let location = resp.header("Location").map(str::to_string);
            let etag = resp.header("ETag").map(str::to_string);
            let content_length = resp.header("Content-Length").and_then(|s| s.parse().ok());
            let content_range = resp.header("Content-Range").map(str::to_string);
            Ok(HttpResponse {
                status,
                location,
                etag,
                content_length,
                content_range,
                body: Box::new(resp.into_reader()),
            })
        }
    }
}

// A blocking socket client cannot run on WebR's browser event loop. Retain the
// acquisition/cache contracts and fail before attempting a request; callers may
// stage authenticated bytes with the host transport, then verify/prepare locally.
#[cfg(all(feature = "net", target_os = "emscripten"))]
mod ureq_client {
    use super::{HttpClient, HttpResponse};
    use crate::error::{Error, Result};

    /// Network-unavailable client for WebR; never sends requests or credentials.
    #[derive(Default)]
    pub struct UreqClient;

    impl UreqClient {
        /// Keep the native constructor contract; WebR has no socket timeout.
        pub fn new(_timeout_secs: u64) -> Self {
            Self
        }
    }

    impl HttpClient for UreqClient {
        fn get(
            &self,
            _url: &str,
            _headers: &[(String, String)],
            _follow_redirects: bool,
            _range_start: Option<u64>,
        ) -> Result<HttpResponse> {
            Err(Error::Http(
                "blocking HTTP is unavailable in WebR; stage files with the host transport, then verify or prepare them locally".into(),
            ))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn refuses_network_without_echoing_credentials() {
            let error = UreqClient::new(1)
                .get(
                    "https://example.invalid/?token=private-query",
                    &[("X-Dataverse-key".into(), "private-header".into())],
                    true,
                    Some(1),
                )
                .err()
                .expect("WebR must refuse native HTTP");
            let message = error.to_string();
            assert!(message.contains("blocking HTTP is unavailable in WebR"));
            assert!(!message.contains("private-query"));
            assert!(!message.contains("private-header"));
        }
    }
}

#[cfg(feature = "net")]
pub use ureq_client::UreqClient;

// ---------------------------------------------------------------------------
// Test double (no network), shared by the resolver + fetch tests.
// ---------------------------------------------------------------------------
#[cfg(test)]
pub(crate) mod testing {
    use std::io::Cursor;
    use std::sync::Mutex;

    use super::{HttpClient, HttpResponse};
    use crate::error::Result;

    /// A recorded request.
    #[derive(Clone, Debug)]
    pub struct MockCall {
        pub url: String,
        pub headers: Vec<(String, String)>,
        pub follow_redirects: bool,
        pub range_start: Option<u64>,
    }

    impl MockCall {
        /// The value of a request header, if set.
        pub fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str())
        }
    }

    /// A canned response (status + optional Location + body bytes).
    pub struct MockResponse {
        pub status: u16,
        pub location: Option<String>,
        pub body: Vec<u8>,
        pub etag: Option<String>,
        pub content_length: Option<u64>,
        pub content_range: Option<String>,
    }

    impl MockResponse {
        pub fn ok(body: impl Into<Vec<u8>>) -> MockResponse {
            let body = body.into();
            MockResponse {
                status: 200,
                location: None,
                content_length: Some(body.len() as u64),
                etag: None,
                content_range: None,
                body,
            }
        }
        pub fn redirect(location: &str) -> MockResponse {
            MockResponse {
                status: 303,
                location: Some(location.to_string()),
                body: Vec::new(),
                etag: None,
                content_length: Some(0),
                content_range: None,
            }
        }
        pub fn status(code: u16) -> MockResponse {
            MockResponse {
                status: code,
                location: None,
                body: Vec::new(),
                etag: None,
                content_length: Some(0),
                content_range: None,
            }
        }
    }

    /// A fake [`HttpClient`]: a handler closure maps each call to a response, and
    /// every call is recorded for assertions.
    pub struct MockHttp {
        handler: Box<dyn Fn(&MockCall) -> MockResponse + Send + Sync>,
        pub calls: Mutex<Vec<MockCall>>,
    }

    impl MockHttp {
        pub fn new(handler: impl Fn(&MockCall) -> MockResponse + Send + Sync + 'static) -> Self {
            MockHttp {
                handler: Box::new(handler),
                calls: Mutex::new(Vec::new()),
            }
        }

        pub fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }
    }

    impl HttpClient for MockHttp {
        fn get(
            &self,
            url: &str,
            headers: &[(String, String)],
            follow_redirects: bool,
            range_start: Option<u64>,
        ) -> Result<HttpResponse> {
            let call = MockCall {
                url: url.to_string(),
                headers: headers.to_vec(),
                follow_redirects,
                range_start,
            };
            self.calls.lock().unwrap().push(call.clone());
            let r = (self.handler)(&call);
            Ok(HttpResponse {
                status: r.status,
                location: r.location,
                etag: r.etag,
                content_length: r.content_length,
                content_range: r.content_range,
                body: Box::new(Cursor::new(r.body)),
            })
        }
    }
}

//! HTTP access for the capture tool (§11.7 bot-control row).
//!
//! Every request carries the generic [`CLIENT`] string: no owner or project
//! details, never a browser identity. Redirects are not followed (a redirect
//! would leave the inventoried endpoint); a 403 is reported as such and never
//! retried with another client string.

use std::time::Duration;

/// The registered generic tool client string.
pub const CLIENT: &str = "frr-archive/0.1";

/// Largest body the tool reads in one response.
const BODY_LIMIT: u64 = 4 << 30;

/// One HTTP response, body included.
#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub last_modified: Option<String>,
    pub etag: Option<String>,
    pub content_type: Option<String>,
    pub location: Option<String>,
    pub body: Vec<u8>,
}

/// A request that produced no HTTP response (DNS, connect, TLS, timeout).
#[derive(Debug, Clone)]
pub struct NetError(pub String);

/// A blocking HTTP client bound to [`CLIENT`].
pub struct Http {
    agent: ureq::Agent,
}

impl Default for Http {
    fn default() -> Self {
        Self::new(Duration::from_secs(300))
    }
}

impl Http {
    pub fn new(timeout: Duration) -> Self {
        let config = ureq::Agent::config_builder()
            .user_agent(CLIENT)
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(timeout))
            .build();
        Self {
            agent: config.into(),
        }
    }

    /// GET `url`; any HTTP status is a [`Response`].
    pub fn get(&self, url: &str) -> Result<Response, NetError> {
        let mut resp = self
            .agent
            .get(url)
            .call()
            .map_err(|e| NetError(e.to_string()))?;
        let header = |name: &str| {
            resp.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        let (last_modified, etag, content_type, location) = (
            header("last-modified"),
            header("etag"),
            header("content-type"),
            header("location"),
        );
        let status = resp.status().as_u16();
        let body = resp
            .body_mut()
            .with_config()
            .limit(BODY_LIMIT)
            .read_to_vec()
            .map_err(|e| NetError(format!("reading the body of {url}: {e}")))?;
        Ok(Response {
            status,
            last_modified,
            etag,
            content_type,
            location,
            body,
        })
    }
}

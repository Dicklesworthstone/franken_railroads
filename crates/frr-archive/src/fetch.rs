//! HTTP access for the capture tool (§11.7 bot-control row).
//!
//! Every request carries the generic [`CLIENT`] string: no owner or project
//! details, never a browser identity. Redirects are not followed (a redirect
//! would leave the inventoried endpoint); a 403 is reported as such and never
//! retried with another client string.

use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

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

/// A 200 response whose body was streamed to a file.
#[derive(Debug, Clone)]
pub struct FileResponse {
    pub status: u16,
    pub last_modified: Option<String>,
    pub etag: Option<String>,
    pub content_type: Option<String>,
    pub bytes: u64,
    pub sha256: String,
}

/// What [`Http::get_to_file`] got: the body on disk, or a non-200
/// response (body in memory, nothing written).
#[derive(Debug, Clone)]
pub enum Streamed {
    File(FileResponse),
    Status(Response),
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
        self.get_timeout(url, None)
    }

    /// [`Http::get`] with its own whole-request timeout (a Socrata
    /// `count(*)` over 18.7M rows outlasts the default).
    pub fn get_timeout(&self, url: &str, timeout: Option<Duration>) -> Result<Response, NetError> {
        let req = self.agent.get(url);
        let req = match timeout {
            Some(t) => req.config().timeout_global(Some(t)).build(),
            None => req,
        };
        let mut resp = req.call().map_err(|e| NetError(e.to_string()))?;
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

    /// GET `url` with `timeout` for the whole request; a 200 body is
    /// streamed to the new file `dest` (synced) while it is hashed and each
    /// chunk is passed to `sink`, so a body of any size is never held in
    /// memory. Any other status is returned in memory and `dest` is not
    /// created. A failure mid-body is a [`NetError`]; the partial `dest`
    /// stays for the caller to report.
    pub fn get_to_file(
        &self,
        url: &str,
        dest: &Path,
        timeout: Duration,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<Streamed, NetError> {
        let mut resp = self
            .agent
            .get(url)
            .config()
            .timeout_global(Some(timeout))
            .build()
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
        if status != 200 {
            let body = resp
                .body_mut()
                .with_config()
                .limit(BODY_LIMIT)
                .read_to_vec()
                .map_err(|e| NetError(format!("reading the body of {url}: {e}")))?;
            return Ok(Streamed::Status(Response {
                status,
                last_modified,
                etag,
                content_type,
                location,
                body,
            }));
        }
        let io =
            |e: std::io::Error| NetError(format!("streaming {url} to {}: {e}", dest.display()));
        let mut file = std::fs::File::create_new(dest).map_err(io)?;
        let mut reader = resp.body_mut().with_config().limit(u64::MAX).reader();
        let (mut hasher, mut bytes, mut buf) = (Sha256::new(), 0u64, vec![0u8; 1 << 20]);
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| NetError(format!("reading the body of {url}: {e}")))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            sink(&buf[..n]);
            file.write_all(&buf[..n]).map_err(io)?;
            bytes += n as u64;
        }
        file.sync_all().map_err(io)?;
        Ok(Streamed::File(FileResponse {
            status,
            last_modified,
            etag,
            content_type,
            bytes,
            sha256: hex(&hasher.finalize()),
        }))
    }
}

fn hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

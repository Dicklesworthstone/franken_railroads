//! HTTP access for the capture tool (§11.7 bot-control row).
//!
//! Every request carries the generic [`CLIENT`] string: no owner or project
//! details, never a browser identity. The transport never follows a redirect
//! (a redirect would leave the inventoried endpoint); the capture tool follows
//! one only for the few targets it names (`capture::REDIRECT_TARGETS`,
//! BD-0009.3), hop by hop, recording each hop without its query. A 403 is
//! reported as such and never retried with another client string.

use std::io::{self, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};
use std::time::Duration;

/// The registered generic tool client string.
pub const CLIENT: &str = "frr-archive/0.1";

/// A redirect target as it may be recorded: its query and fragment dropped.
/// A redirect to signed storage carries an expiring credential in the query
/// (for example `Signature=`, `Expires=`), and a reason lands in the
/// committed manifest and in manual-request notes.
pub fn recordable_location(location: &str) -> String {
    match location.find(['?', '#']) {
        Some(i) => format!("{} (query omitted)", &location[..i]),
        None => location.to_string(),
    }
}

/// Largest body admitted as complete. At most one additional byte is read
/// and retained to distinguish a body at the limit from an oversized body.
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
    /// A failed or bounded body read retains the received prefix and HTTP
    /// metadata. Callers must not admit such a response as a complete file.
    pub body_error: Option<String>,
}

impl Response {
    fn read_body(mut self, reader: impl Read, limit: u64) -> Self {
        let result = reader
            .take(limit.saturating_add(1))
            .read_to_end(&mut self.body);
        self.body_error = match result {
            Err(error) => Some(format!("reading the response body: {error}")),
            Ok(_) if self.body.len() as u64 > limit => Some(format!(
                "response body exceeds the {limit}-byte limit; received prefix retained"
            )),
            Ok(_) => None,
        };
        self
    }
}

/// An observed 200 response streamed to an exclusive staging file. The hash
/// and size describe exactly the bytes successfully written, even on failure.
#[derive(Debug, Clone)]
pub struct FileResponse {
    pub status: u16,
    pub last_modified: Option<String>,
    pub etag: Option<String>,
    pub content_type: Option<String>,
    pub bytes: u64,
    pub sha256: String,
    pub body_error: Option<String>,
    pub storage_error: Option<io::ErrorKind>,
    /// False when opening the exclusive destination failed before any write.
    pub file_created: bool,
}

/// The body on disk, or a non-200 response retained in memory.
#[derive(Debug, Clone)]
pub enum Streamed {
    File(FileResponse),
    Status(Response),
}

impl FileResponse {
    fn from_response(response: Response) -> Self {
        Self {
            status: response.status,
            last_modified: response.last_modified,
            etag: response.etag,
            content_type: response.content_type,
            bytes: 0,
            sha256: hex(&Sha256::digest([])),
            body_error: response.body_error,
            storage_error: None,
            file_created: false,
        }
    }

    fn write_body(
        mut self,
        mut reader: impl Read,
        writer: &mut impl Write,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Self {
        let (mut hasher, mut buffer) = (Sha256::new(), vec![0; 1 << 20]);
        'body: loop {
            let count = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    self.body_error = Some(format!("reading the response body: {error}"));
                    break;
                }
            };
            let mut written = 0;
            while written < count {
                match writer.write(&buffer[written..count]) {
                    Ok(0) => {
                        self.storage_error = Some(io::ErrorKind::WriteZero);
                        self.body_error =
                            Some("staging the response body: write returned zero".into());
                        break 'body;
                    }
                    Ok(size) => {
                        let bytes = &buffer[written..written + size];
                        // A partial write contributes only its successful prefix.
                        hasher.update(bytes);
                        self.bytes += size as u64;
                        sink(bytes);
                        written += size;
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        self.storage_error = Some(error.kind());
                        self.body_error = Some(format!("staging the response body: {error}"));
                        break 'body;
                    }
                }
            }
        }
        self.sha256 = hex(&hasher.finalize());
        self
    }
}

fn stream_to_file(
    response: Response,
    reader: impl Read,
    destination: &Path,
    sink: &mut dyn FnMut(&[u8]),
) -> FileResponse {
    let mut result = FileResponse::from_response(response);
    let mut file = match std::fs::File::create_new(destination) {
        Ok(file) => file,
        Err(error) => {
            result.body_error = Some(format!(
                "opening {} for response staging: {error}",
                destination.display()
            ));
            result.storage_error = Some(error.kind());
            return result;
        }
    };
    result.file_created = true;
    result = result.write_body(reader, &mut file, sink);
    if let Err(error) = file.sync_all() {
        result.storage_error = Some(error.kind());
        let prior = result
            .body_error
            .take()
            .map_or(String::new(), |prior| format!("{prior}; "));
        result.body_error = Some(format!("{prior}syncing {}: {error}", destination.display()));
    }
    result
}

fn hex(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A request that produced no HTTP response (DNS, connect, TLS, or timeout
/// before response headers). Body-read failures belong to [`Response`].
#[derive(Debug, Clone)]
pub struct NetError(pub String);

/// The acquisition seam for production HTTP and offline scripted responses.
pub trait Transport {
    fn get(&self, url: &str) -> Result<Response, NetError>;

    fn get_timeout(&self, url: &str, _timeout: Option<Duration>) -> Result<Response, NetError> {
        self.get(url)
    }

    /// The default serves offline transports; production HTTP overrides it
    /// so an export is never first collected in memory.
    fn get_to_file(
        &self,
        url: &str,
        destination: &Path,
        _timeout: Duration,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<Streamed, NetError> {
        let mut response = self.get(url)?;
        if response.status != 200 {
            return Ok(Streamed::Status(response));
        }
        let body = std::mem::take(&mut response.body);
        Ok(Streamed::File(stream_to_file(
            response,
            body.as_slice(),
            destination,
            sink,
        )))
    }
}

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

    /// GET `url`; once headers are received, preserve that HTTP response
    /// even if its body subsequently times out, truncates, or exceeds a limit.
    pub fn get(&self, url: &str) -> Result<Response, NetError> {
        self.get_timeout(url, None)
    }

    /// Override the whole-request timeout for long-running publisher queries.
    pub fn get_timeout(&self, url: &str, timeout: Option<Duration>) -> Result<Response, NetError> {
        let request = self.agent.get(url);
        let mut resp = match timeout {
            Some(timeout) => request
                .config()
                .timeout_global(Some(timeout))
                .build()
                .call(),
            None => request.call(),
        }
        .map_err(|error| NetError(error.to_string()))?;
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
        let response = Response {
            status,
            last_modified,
            etag,
            content_type,
            location,
            body: Vec::new(),
            body_error: None,
        };
        // as_reader exposes the underlying read error without discarding
        // bytes already read. The explicit Take bounds this otherwise
        // unbounded API while retaining its overflow-detection byte.
        Ok(response.read_body(resp.body_mut().as_reader(), BODY_LIMIT))
    }

    /// Stream an export directly to disk with bounded working memory. An
    /// interrupted body remains a File response with its observed HTTP status,
    /// exact staged prefix and error; it never masquerades as response-less.
    pub fn get_to_file(
        &self,
        url: &str,
        destination: &Path,
        timeout: Duration,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<Streamed, NetError> {
        let mut response = self
            .agent
            .get(url)
            .config()
            .timeout_global(Some(timeout))
            .build()
            .call()
            .map_err(|error| NetError(error.to_string()))?;
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        };
        let metadata = Response {
            status: response.status().as_u16(),
            last_modified: header("last-modified"),
            etag: header("etag"),
            content_type: header("content-type"),
            location: header("location"),
            body: Vec::new(),
            body_error: None,
        };
        if metadata.status != 200 {
            return Ok(Streamed::Status(
                metadata.read_body(response.body_mut().as_reader(), BODY_LIMIT),
            ));
        }
        Ok(Streamed::File(stream_to_file(
            metadata,
            response.body_mut().as_reader(),
            destination,
            sink,
        )))
    }
}

impl Transport for Http {
    fn get(&self, url: &str) -> Result<Response, NetError> {
        Http::get(self, url)
    }

    fn get_timeout(&self, url: &str, timeout: Option<Duration>) -> Result<Response, NetError> {
        Http::get_timeout(self, url, timeout)
    }

    fn get_to_file(
        &self,
        url: &str,
        destination: &Path,
        timeout: Duration,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<Streamed, NetError> {
        Http::get_to_file(self, url, destination, timeout, sink)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn recordable_location_drops_the_query() {
        assert_eq!(
            super::recordable_location("https://s3.invalid/a/b.xlsx?Expires=1&Signature=abc"),
            "https://s3.invalid/a/b.xlsx (query omitted)"
        );
        assert_eq!(
            super::recordable_location("https://x.invalid/p#frag"),
            "https://x.invalid/p (query omitted)"
        );
        assert_eq!(
            super::recordable_location("https://x.invalid/p"),
            "https://x.invalid/p"
        );
    }

    use super::*;
    use std::io::{self, Cursor};

    struct PrefixThenError {
        prefix: Cursor<Vec<u8>>,
        kind: io::ErrorKind,
    }

    impl Read for PrefixThenError {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if buffer.is_empty() {
                return Ok(0);
            }
            let count = self.prefix.read(buffer)?;
            if count == 0 {
                Err(io::Error::new(self.kind, "fixture transfer interrupted"))
            } else {
                Ok(count)
            }
        }
    }

    fn response(status: u16) -> Response {
        Response {
            status,
            last_modified: Some("Mon, 30 Nov 2026 00:00:00 GMT".into()),
            etag: Some("\"observed-version\"".into()),
            content_type: Some("text/csv".into()),
            location: None,
            body: Vec::new(),
            body_error: None,
        }
    }

    #[test]
    fn interrupted_body_keeps_prefix_and_observed_http_metadata() {
        for status in [200, 403] {
            let result = response(status).read_body(
                PrefixThenError {
                    prefix: Cursor::new(b"week,value\n2026-11-30,".to_vec()),
                    kind: io::ErrorKind::TimedOut,
                },
                1024,
            );
            eprintln!(
                "status {status}, retained {} bytes: {:?}",
                result.body.len(),
                result.body_error
            );
            assert_eq!(
                result.status, status,
                "an observed 403 must not become a response-less network error"
            );
            assert_eq!(result.body, b"week,value\n2026-11-30,");
            assert_eq!(result.etag.as_deref(), Some("\"observed-version\""));
            assert!(
                result
                    .body_error
                    .as_deref()
                    .is_some_and(|error| error.contains("fixture transfer interrupted"))
            );
        }
    }

    #[test]
    fn failure_before_body_bytes_still_keeps_observed_status() {
        let result = response(403).read_body(
            PrefixThenError {
                prefix: Cursor::new(Vec::new()),
                kind: io::ErrorKind::UnexpectedEof,
            },
            1024,
        );
        assert_eq!(result.status, 403);
        assert!(result.body.is_empty());
        assert!(result.body_error.is_some());
    }

    #[test]
    fn body_limit_retains_detection_byte_and_stops_reading() {
        let mut reader = Cursor::new(b"abcdefgh".to_vec());
        let result = response(200).read_body(&mut reader, 4);
        assert_eq!(
            result.body, b"abcde",
            "every byte actually received is retained"
        );
        assert_eq!(reader.position(), 5, "the remaining source was not read");
        assert!(
            result
                .body_error
                .as_deref()
                .is_some_and(|error| error.contains("4-byte limit"))
        );
    }

    #[test]
    fn complete_body_at_limit_and_empty_body_are_not_partial() {
        for bytes in [b"abcd".as_slice(), b""] {
            let result = response(200).read_body(bytes, 4);
            assert_eq!(result.body, bytes);
            assert!(result.body_error.is_none());
        }
    }

    #[test]
    fn streamed_interruption_keeps_exact_prefix_hash_and_observed_status() {
        let mut written = Vec::new();
        let mut observed = Vec::new();
        let result = FileResponse::from_response(response(200)).write_body(
            PrefixThenError {
                prefix: Cursor::new(b"week,value\n2026-11-30,".to_vec()),
                kind: io::ErrorKind::UnexpectedEof,
            },
            &mut written,
            &mut |bytes| observed.extend_from_slice(bytes),
        );
        assert_eq!(written, b"week,value\n2026-11-30,");
        assert_eq!(observed, written);
        assert_eq!(result.status, 200);
        assert_eq!(result.bytes, written.len() as u64);
        assert_eq!(result.sha256, crate::sha256_hex(&written));
        assert!(result.body_error.is_some());
        assert!(result.storage_error.is_none());
    }

    #[test]
    fn streamed_partial_write_hashes_only_persisted_prefix_and_identifies_full_storage() {
        struct FullAfterPrefix(Vec<u8>);
        impl Write for FullAfterPrefix {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.0.len() == 3 {
                    return Err(io::Error::from(io::ErrorKind::StorageFull));
                }
                let count = bytes.len().min(3 - self.0.len());
                self.0.extend_from_slice(&bytes[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut writer = FullAfterPrefix(Vec::new());
        let mut observed = Vec::new();
        let result = FileResponse::from_response(response(200)).write_body(
            b"abcdefgh".as_slice(),
            &mut writer,
            &mut |bytes| observed.extend_from_slice(bytes),
        );
        assert_eq!(writer.0, b"abc");
        assert_eq!(
            observed, b"abc",
            "the observer must not count bytes that failed to stage"
        );
        assert_eq!(result.bytes, 3);
        assert_eq!(result.sha256, crate::sha256_hex(b"abc"));
        assert_eq!(result.storage_error, Some(io::ErrorKind::StorageFull));
        assert!(result.body_error.is_some());
    }
}

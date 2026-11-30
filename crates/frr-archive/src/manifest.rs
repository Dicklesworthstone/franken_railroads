//! The Week-0 capture manifest `archive/week0_manifest.jsonl` (BD-0007.2).
//!
//! Append-only JSON Lines, one row per captured target or per `Lost`
//! disposition, hash-chained: each row's `prev` is `sha256:` of the previous
//! row's canonical bytes (the first row's `prev` is [`GENESIS`]). Rows are
//! canonical JSON (keys sorted, UTF-8, no insignificant whitespace), so the
//! chain is reproducible on any platform.
//!
//! Field names mirror BD-0025's `Snapshot`, `Retrieval`, `BlobRef` and
//! `UpstreamMeta`, so BD-0026's adoption is a field-for-field mapping;
//! [`acquisition_disposition`] is the disposition contract.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

/// `prev` of the first row.
pub const GENESIS: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// How the bytes were obtained (BD-0025 `Retrieval`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Retrieval {
    Automated {
        client: String,
        http_status: u16,
    },
    Manual {
        operator_role: String,
        attestation: String,
    },
    Archive {
        origin: String,
    },
}

/// One stored blob (BD-0025 `BlobRef`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlobRef {
    pub sha256: String,
    pub bytes: u64,
    pub media_type: String,
}

/// Upstream version metadata recorded beside the bytes (BD-0025 `UpstreamMeta`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Upstream {
    Http {
        last_modified: Option<String>,
        etag: Option<String>,
    },
    Socrata {
        rows_updated_at_before: Option<i64>,
        rows_updated_at_after: Option<i64>,
        metadata_rows: Option<u64>,
        observed_rows: u64,
    },
    /// An Opendatasoft dataset (the STB Open Data Portal): `data_processed`
    /// before and after the export, and its `records_count` against the rows
    /// the export held.
    Opendatasoft {
        data_processed_before: Option<String>,
        data_processed_after: Option<String>,
        metadata_rows: Option<u64>,
        observed_rows: u64,
    },
    ArcGis {
        data_last_edit_before: Option<i64>,
        data_last_edit_after: Option<i64>,
        supports_historic_moment: bool,
        object_ids: u64,
    },
    Absent,
}

/// The row's disposition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disposition {
    /// Dry run only; never adopted.
    Planned,
    Captured {
        pinned_cut: Option<String>,
    },
    CapturedUnpinned,
    Partial {
        reason: String,
    },
    Lost {
        expected_title: String,
        reason: String,
        /// UTC milliseconds of the final capture attempt.
        last_attempt: i64,
        expected_support: String,
    },
}

/// BD-0025's `AcquisitionDisposition`, as BD-0026 adopts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquisitionDisposition {
    Complete {
        pinned_cut: Option<String>,
    },
    CompleteUnpinned,
    Partial {
        reason: String,
    },
    Failed {
        reason: String,
        expected_title: String,
        last_attempt: i64,
        expected_support: String,
    },
}

/// The disposition contract with BD-0026; `Planned` is not adoptable.
pub fn acquisition_disposition(d: &Disposition) -> Option<AcquisitionDisposition> {
    match d {
        Disposition::Planned => None,
        Disposition::Captured { pinned_cut } => Some(AcquisitionDisposition::Complete {
            pinned_cut: pinned_cut.clone(),
        }),
        Disposition::CapturedUnpinned => Some(AcquisitionDisposition::CompleteUnpinned),
        Disposition::Partial { reason } => Some(AcquisitionDisposition::Partial {
            reason: reason.clone(),
        }),
        Disposition::Lost {
            expected_title,
            reason,
            last_attempt,
            expected_support,
        } => Some(AcquisitionDisposition::Failed {
            reason: reason.clone(),
            expected_title: expected_title.clone(),
            last_attempt: *last_attempt,
            expected_support: expected_support.clone(),
        }),
    }
}

/// Where the second authorized copy of a blob lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondCopy {
    pub sha256: String,
    pub location: String,
}

/// One manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub target_id: String,
    pub src: String,
    pub role: String,
    pub expected_title: String,
    /// The title the publisher listing showed at retrieval, if a listing was given.
    pub listed_title: Option<String>,
    pub endpoint: String,
    /// UTC milliseconds; a custody event only. `None` on a `Planned` row.
    pub retrieved_at: Option<i64>,
    pub retrieval: Option<Retrieval>,
    pub blobs: Vec<BlobRef>,
    pub upstream: Upstream,
    pub published: Option<String>,
    pub observed_coverage: Option<String>,
    pub schema_observed: Option<Vec<String>>,
    pub disposition: Disposition,
    pub second_copy: Vec<SecondCopy>,
    pub inventory_digest: String,
    /// `sha256:` of the canonical bytes of the earlier row this one revises.
    pub revision_of: Option<String>,
    pub prev: String,
}

/// Canonical bytes of a row: sorted keys, no whitespace.
pub fn canonical(row: &Row) -> String {
    let value = serde_json::to_value(row).expect("a row always serializes");
    serde_json::to_string(&value).expect("a JSON value always serializes")
}

/// `sha256:` of a row's canonical bytes.
pub fn row_hash(row: &Row) -> String {
    format!("sha256:{}", crate::sha256_hex(canonical(row).as_bytes()))
}

/// Why a manifest operation failed.
#[derive(Debug)]
pub enum ManifestError {
    Io(std::io::Error),
    /// The chain head moved since the caller read it (exit 6).
    Conflict {
        expected: String,
        found: String,
    },
    /// A row does not parse, or the chain is broken at `line` (exit 8).
    Integrity {
        line: usize,
        reason: String,
    },
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "manifest I/O: {e}"),
            Self::Conflict { expected, found } => {
                write!(f, "manifest head moved: expected {expected}, found {found}")
            }
            Self::Integrity { line, reason } => {
                write!(f, "manifest integrity at line {line}: {reason}")
            }
        }
    }
}

impl From<std::io::Error> for ManifestError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Parse every row; a line that does not parse is an integrity failure.
pub fn read_rows(path: &Path) -> Result<Vec<Row>, ManifestError> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    parse_rows(&text)
}

fn parse_rows(text: &str) -> Result<Vec<Row>, ManifestError> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            serde_json::from_str(l).map_err(|e| ManifestError::Integrity {
                line: i + 1,
                reason: format!("row does not parse: {e}"),
            })
        })
        .collect()
}

/// The chain head: the last row's hash, or [`GENESIS`] for an empty manifest.
pub fn head(rows: &[Row]) -> String {
    rows.last().map_or_else(|| GENESIS.to_string(), row_hash)
}

/// Verify the hash chain and the per-row rules; returns the row count.
pub fn verify_chain(rows: &[Row]) -> Result<usize, ManifestError> {
    let mut prev = GENESIS.to_string();
    for (i, r) in rows.iter().enumerate() {
        if r.prev != prev {
            return Err(ManifestError::Integrity {
                line: i + 1,
                reason: format!("prev {} does not match the previous row {prev}", r.prev),
            });
        }
        if let Err(reason) = validate_row(r) {
            return Err(ManifestError::Integrity {
                line: i + 1,
                reason,
            });
        }
        prev = row_hash(r);
    }
    Ok(rows.len())
}

/// Per-row rules: a `Lost` row carries its four fields; a captured row has
/// bytes, a retrieval, a time and one second copy per blob.
pub fn validate_row(r: &Row) -> Result<(), String> {
    match &r.disposition {
        Disposition::Lost {
            expected_title,
            reason,
            last_attempt,
            expected_support,
        } => {
            if expected_title.trim().is_empty()
                || reason.trim().is_empty()
                || expected_support.trim().is_empty()
            {
                return Err(format!(
                    "{}: a Lost row needs expected_title, reason and expected_support",
                    r.target_id
                ));
            }
            if *last_attempt <= 0 {
                return Err(format!("{}: a Lost row needs last_attempt", r.target_id));
            }
            if !r.blobs.is_empty() {
                return Err(format!("{}: a Lost row holds no bytes", r.target_id));
            }
        }
        Disposition::Planned => {
            if !r.blobs.is_empty() || r.retrieval.is_some() {
                return Err(format!("{}: a Planned row holds no bytes", r.target_id));
            }
        }
        Disposition::Captured { .. }
        | Disposition::CapturedUnpinned
        | Disposition::Partial { .. } => {
            if r.blobs.is_empty() || r.retrieval.is_none() || r.retrieved_at.is_none() {
                return Err(format!(
                    "{}: a captured row needs blobs, a retrieval and retrieved_at",
                    r.target_id
                ));
            }
            let copies: Vec<&str> = r.second_copy.iter().map(|c| c.sha256.as_str()).collect();
            if r.blobs.iter().any(|b| !copies.contains(&b.sha256.as_str())) {
                return Err(format!("{}: every blob needs a second copy", r.target_id));
            }
        }
    }
    Ok(())
}

/// Append `row` (with `prev` set to `expected_head`) under an exclusive lock
/// on the manifest. If the head moved since the caller read it, nothing is
/// written and the result is [`ManifestError::Conflict`].
pub fn append(path: &Path, expected_head: &str, row: &Row) -> Result<String, ManifestError> {
    append_batch(path, expected_head, std::slice::from_ref(row))
}

/// Append `rows` in order under one lock and one sync, chaining each row's
/// `prev` to the one before; the same head check as [`append`]. Returns the
/// new chain head.
pub fn append_batch(
    path: &Path,
    expected_head: &str,
    rows: &[Row],
) -> Result<String, ManifestError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut f: File = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    f.lock()?;
    let result = (|| {
        let (last, ends_with_newline) = last_line(&mut f)?;
        let found = match last {
            None => GENESIS.to_string(),
            Some(line) => {
                let r: Row = serde_json::from_str(&line).map_err(|e| ManifestError::Integrity {
                    line: 0,
                    reason: format!("the last row does not parse: {e}"),
                })?;
                row_hash(&r)
            }
        };
        if found != expected_head {
            return Err(ManifestError::Conflict {
                expected: expected_head.to_string(),
                found,
            });
        }
        let mut buf = Vec::new();
        if !ends_with_newline {
            buf.push(b'\n');
        }
        let mut head = expected_head.to_string();
        for row in rows {
            let mut r = row.clone();
            r.prev = head;
            let line = canonical(&r);
            head = format!("sha256:{}", crate::sha256_hex(line.as_bytes()));
            buf.extend_from_slice(line.as_bytes());
            buf.push(b'\n');
        }
        f.write_all(&buf)?;
        f.sync_data()?;
        Ok(head)
    })();
    let _ = f.unlock();
    result
}

/// The last non-empty line of the file (read from the end in growing
/// windows) and whether the file ends with a newline (true when empty).
fn last_line(f: &mut File) -> Result<(Option<String>, bool), ManifestError> {
    let len = f.seek(SeekFrom::End(0))?;
    if len == 0 {
        return Ok((None, true));
    }
    let mut window: u64 = 64 * 1024;
    loop {
        let start = len.saturating_sub(window);
        f.seek(SeekFrom::Start(start))?;
        let mut buf = Vec::with_capacity(usize::try_from(len - start).unwrap_or(0));
        f.read_to_end(&mut buf)?;
        let ends_with_newline = buf.last() == Some(&b'\n');
        let trimmed = buf.trim_ascii_end();
        if trimmed.is_empty() && start == 0 {
            return Ok((None, true));
        }
        if let Some(pos) = trimmed.iter().rposition(|&b| b == b'\n') {
            let line = String::from_utf8_lossy(&trimmed[pos + 1..]).into_owned();
            return Ok((Some(line), ends_with_newline));
        }
        if start == 0 {
            return Ok((
                Some(String::from_utf8_lossy(trimmed).into_owned()),
                ends_with_newline,
            ));
        }
        window *= 4;
    }
}

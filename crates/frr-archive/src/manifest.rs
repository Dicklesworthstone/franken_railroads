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

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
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
    /// An automated retrieval that reached the bytes through the endpoint's
    /// redirect chain (BD-0009.3, a target on
    /// [`crate::capture::REDIRECT_TARGETS`]). `via` lists each hop as
    /// `<status> <target>`, the target with its query and fragment omitted:
    /// a signed, expiring query is a credential and is never recorded.
    Redirected {
        client: String,
        http_status: u16,
        via: Vec<String>,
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
    /// A provisional inventory placeholder (an endpoint or series not yet
    /// resolved when the inventory was frozen) whose file was later
    /// inventoried and captured under other targets (BD-0009). It holds no
    /// bytes: `by` names the resolving targets, each of which must itself
    /// hold a captured row, and `reason` the evidence for the resolution.
    Superseded {
        by: Vec<String>,
        reason: String,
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

/// The disposition contract with BD-0026; `Planned` is not adoptable, and
/// neither is `Superseded`: its resolving targets carry the acquisitions.
pub fn acquisition_disposition(d: &Disposition) -> Option<AcquisitionDisposition> {
    match d {
        Disposition::Planned | Disposition::Superseded { .. } => None,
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
    refuse_alias(path)?;
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    file.lock_shared()?;
    let mut text = String::new();
    read_text(&mut file, &mut text)?;
    parse_rows(&text)
}

fn refuse_alias(path: &Path) -> Result<(), ManifestError> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => Err(ManifestError::Integrity {
            line: 0,
            reason: "the manifest must be a regular file, not a symlink or directory".into(),
        }),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn parse_rows(text: &str) -> Result<Vec<Row>, ManifestError> {
    if !text.is_empty() && !text.ends_with('\n') {
        return Err(ManifestError::Integrity {
            line: text.lines().count(),
            reason: "manifest ends with an incomplete row (missing newline)".into(),
        });
    }
    let mut rows = Vec::new();
    for (i, line) in text.split_terminator('\n').enumerate() {
        let row: Row = serde_json::from_str(line).map_err(|e| ManifestError::Integrity {
            line: i + 1,
            reason: format!("row does not parse: {e}"),
        })?;
        if canonical(&row) != line {
            return Err(ManifestError::Integrity {
                line: i + 1,
                reason: "row bytes are not canonical JSON".into(),
            });
        }
        rows.push(row);
    }
    verify_chain(&rows)?;
    Ok(rows)
}

/// The chain head: the last row's hash, or [`GENESIS`] for an empty manifest.
pub fn head(rows: &[Row]) -> String {
    rows.last().map_or_else(|| GENESIS.to_string(), row_hash)
}

/// Verify the hash chain and the per-row rules; returns the row count.
pub fn verify_chain(rows: &[Row]) -> Result<usize, ManifestError> {
    let mut prev = GENESIS.to_string();
    let mut previous_hashes = BTreeSet::new();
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
        if r.revision_of
            .as_ref()
            .is_some_and(|h| !previous_hashes.contains(h))
        {
            return Err(ManifestError::Integrity {
                line: i + 1,
                reason: "revision_of does not name an earlier acquisition in this manifest".into(),
            });
        }
        prev = row_hash(r);
        previous_hashes.insert(prev.clone());
    }
    Ok(rows.len())
}

/// Per-row rules: a `Lost` row carries its four fields; a captured row has
/// bytes, a retrieval, a time and one second copy per blob.
pub fn validate_row(r: &Row) -> Result<(), String> {
    if [
        &r.target_id,
        &r.src,
        &r.role,
        &r.expected_title,
        &r.endpoint,
    ]
    .iter()
    .any(|s| s.trim().is_empty())
    {
        return Err("a manifest row needs its target identity and expected title".into());
    }
    if !is_digest(&r.inventory_digest)
        || !is_digest(&r.prev)
        || r.revision_of.as_ref().is_some_and(|h| !is_digest(h))
    {
        return Err(format!(
            "{}: malformed inventory or chain digest",
            r.target_id
        ));
    }
    for b in &r.blobs {
        if !is_sha256(&b.sha256) || b.media_type.trim().is_empty() {
            return Err(format!("{}: malformed blob reference", r.target_id));
        }
    }
    let mut blobs: Vec<_> = r.blobs.iter().map(|b| b.sha256.as_str()).collect();
    let mut copies: Vec<_> = r.second_copy.iter().map(|c| c.sha256.as_str()).collect();
    blobs.sort_unstable();
    copies.sort_unstable();
    if blobs != copies
        || r.second_copy.iter().any(|c| {
            c.location.trim().is_empty() || !c.location.ends_with(&format!("/{}", c.sha256))
        })
    {
        return Err(format!(
            "{}: every blob needs one matching second-copy reference",
            r.target_id
        ));
    }
    if let Some(retrieval) = &r.retrieval {
        let valid = match retrieval {
            Retrieval::Automated {
                client,
                http_status,
            } => !client.trim().is_empty() && (100..600).contains(http_status),
            Retrieval::Manual {
                operator_role,
                attestation,
            } => !operator_role.trim().is_empty() && !attestation.trim().is_empty(),
            Retrieval::Archive { origin } => !origin.trim().is_empty(),
            Retrieval::Redirected {
                client,
                http_status,
                via,
            } => {
                !client.trim().is_empty()
                    && (100..600).contains(http_status)
                    && !via.is_empty()
                    && via.iter().all(|h| !h.contains(['?', '#']))
            }
        };
        if !valid {
            return Err(format!("{}: incomplete retrieval evidence", r.target_id));
        }
    }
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
        Disposition::Superseded { by, reason } => {
            let mut seen = std::collections::BTreeSet::new();
            if by.is_empty()
                || reason.trim().is_empty()
                || by
                    .iter()
                    .any(|b| b.trim().is_empty() || *b == r.target_id || !seen.insert(b))
            {
                return Err(format!(
                    "{}: a Superseded row needs a reason and distinct resolving targets other than itself",
                    r.target_id
                ));
            }
            if !r.blobs.is_empty()
                || !r.second_copy.is_empty()
                || r.retrieval.is_some()
                || r.retrieved_at.is_some()
                || r.upstream != Upstream::Absent
            {
                return Err(format!("{}: a Superseded row holds no bytes", r.target_id));
            }
        }
        Disposition::Planned => {
            if !r.blobs.is_empty()
                || r.retrieval.is_some()
                || r.retrieved_at.is_some()
                || r.upstream != Upstream::Absent
                || r.published.is_some()
                || r.observed_coverage.is_some()
                || r.schema_observed.is_some()
            {
                return Err(format!("{}: a Planned row holds no bytes", r.target_id));
            }
        }
        Disposition::Captured { .. }
        | Disposition::CapturedUnpinned
        | Disposition::Partial { .. } => {
            if r.blobs.is_empty() || r.retrieval.is_none() || r.retrieved_at.is_none_or(|t| t <= 0)
            {
                return Err(format!(
                    "{}: a captured row needs blobs, a retrieval and retrieved_at",
                    r.target_id
                ));
            }
            if matches!(&r.disposition, Disposition::Partial { reason } if reason.trim().is_empty())
            {
                return Err(format!("{}: Partial needs a reason", r.target_id));
            }
            if !matches!(r.disposition, Disposition::Partial { .. })
                && matches!(r.retrieval, Some(Retrieval::Automated { http_status, .. } | Retrieval::Redirected { http_status, .. }) if !(200..300).contains(&http_status))
            {
                return Err(format!(
                    "{}: a complete capture needs a successful HTTP response",
                    r.target_id
                ));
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
    // Validate the complete proposed batch before opening or changing the file.
    for (i, row) in rows.iter().enumerate() {
        let mut row = row.clone();
        row.prev = expected_head.to_string();
        validate_row(&row).map_err(|reason| ManifestError::Integrity {
            line: i + 1,
            reason,
        })?;
    }
    refuse_alias(path)?;
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mut f: File = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    f.lock()?;
    let mut text = String::new();
    read_text(&mut f, &mut text)?;
    let existing = parse_rows(&text)?;
    let found = head(&existing);
    if found != expected_head {
        return Err(ManifestError::Conflict {
            expected: expected_head.to_string(),
            found,
        });
    }
    let mut previous_hashes: BTreeSet<String> = existing.iter().map(row_hash).collect();
    let mut buf = Vec::new();
    let mut new_head = found;
    for (i, row) in rows.iter().enumerate() {
        if row
            .revision_of
            .as_ref()
            .is_some_and(|h| !previous_hashes.contains(h))
        {
            return Err(ManifestError::Integrity {
                line: existing.len() + i + 1,
                reason: "revision_of does not name an earlier acquisition in this manifest".into(),
            });
        }
        let mut row = row.clone();
        row.prev = new_head;
        let line = canonical(&row);
        new_head = row_hash(&row);
        previous_hashes.insert(new_head.clone());
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
    f.write_all(&buf)?;
    f.sync_all()?;
    #[cfg(unix)]
    File::open(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?
    .sync_all()?;
    Ok(new_head)
}

pub fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn is_digest(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(is_sha256)
}

fn read_text(file: &mut File, text: &mut String) -> Result<(), ManifestError> {
    file.read_to_string(text).map(|_| ()).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            ManifestError::Integrity {
                line: 0,
                reason: format!("manifest is not UTF-8: {e}"),
            }
        } else {
            ManifestError::Io(e)
        }
    })
}

//! `frr-archive adopt` (BD-0007.4): bring raw captures taken outside the
//! snapshot tool into the same store, second copy and hash-chained manifest,
//! with their original custody and no byte rewritten.
//!
//! Input is a raw directory and its capture log (JSON Lines), one row per
//! acquisition:
//!
//! ```json
//! {"url": "<endpoint>", "retrieved_at": "YYYY-MM-DDTHH:MM:SSZ",
//!  "files": [{"path": "<relative to the raw dir>", "sha256": "<hex>"}],
//!  "http_status": 200, "title": "<as listed>", "note": "<provenance>",
//!  "target_ids": ["<id>", ...]}
//! ```
//!
//! Rules:
//! - a row maps to the inventory target whose `endpoint` equals its `url`;
//!   when several targets share that endpoint the row must name them in
//!   `target_ids` (one row each, blobs shared), otherwise it is refused;
//!   a row that maps to none, and a file no row names, are listed unmapped
//!   and get no manifest row (never silently dropped);
//! - logged paths must be relative regular files beneath the raw directory,
//!   without parent components or symlinks; discovery never follows links;
//! - every file is hashed; a file whose bytes differ from its logged sha256
//!   is refused and recorded (exit 8), never repaired;
//! - `retrieved_at` is the logged time, never the adoption time, and
//!   `retrieval` is `Archive{origin}`;
//! - a `.headers` file (an HTTP response head) is kept as a `message/http`
//!   blob of its row and supplies `Last-Modified`/`ETag`;
//! - re-adopting the same log appends nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::capture::{
    self, EXIT_INTEGRITY, EXIT_IO, EXIT_OK, EXIT_REFUSED, EXIT_USAGE, Got, Note, Report,
};
use crate::inventory::{Inventory, Target};
use crate::manifest::{self, Disposition, Retrieval, Upstream};
use crate::store;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogFile {
    pub path: String,
    #[serde(default)]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogRow {
    pub url: String,
    pub retrieved_at: String,
    pub files: Vec<LogFile>,
    #[serde(default)]
    pub http_status: Option<u16>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    /// Required when several inventory targets share `url`: the targets this
    /// one acquisition answers (each gets its own row; the blobs are shared).
    #[serde(default)]
    pub target_ids: Option<Vec<String>>,
}

pub struct AdoptOptions {
    pub raw_dir: PathBuf,
    pub log: PathBuf,
    pub origin: String,
    pub out: PathBuf,
    pub second_copy: PathBuf,
    pub second_copy_label: String,
    pub manifest: PathBuf,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AdoptedBlob {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
    pub media_type: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Adopted {
    pub target_id: String,
    pub retrieved_at: String,
    pub blobs: Vec<AdoptedBlob>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Unmapped {
    pub paths: Vec<String>,
    pub url: Option<String>,
    pub reason: String,
}

/// The adoption report (BD-0007.4's receipt body).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdoptReport {
    pub inventory_digest: String,
    pub origin: String,
    pub adopted_at: String,
    pub log_rows: usize,
    pub files_seen: usize,
    pub adopted: Vec<Adopted>,
    pub already_adopted: Vec<String>,
    pub unmapped: Vec<Unmapped>,
    pub refused: Vec<Note>,
    pub hash_mismatches: Vec<Note>,
    pub rows_written: usize,
    pub io_errors: Vec<String>,
    pub integrity_failures: Vec<String>,
    pub exit: u8,
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::path);
    for e in entries {
        let p = e.path();
        // DirEntry::file_type does not follow symlinks. Keep links and special
        // files visible in the unmapped report, but never recurse through them.
        if e.file_type()?.is_dir() {
            files_under(&p, base, out)?;
        } else {
            let rel = p.strip_prefix(base).unwrap_or(&p);
            out.push(rel.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

fn raw_path_error(reason: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!("raw capture path {reason}"),
    )
}

/// Read a regular file below the canonical raw root. Reject traversal before
/// resolving it, then inspect every component without following symlinks.
/// Inputs must remain unchanged during adoption.
fn read_raw_file(raw_root: &Path, relative: &str) -> std::io::Result<Vec<u8>> {
    let path = Path::new(relative);
    if relative.is_empty()
        || path.components().any(|part| {
            matches!(
                part,
                Component::Prefix(_) | Component::RootDir | Component::ParentDir
            )
        })
    {
        return Err(raw_path_error(
            "must be relative and contain no '..' components",
        ));
    }
    let mut resolved = raw_root.to_path_buf();
    for part in path.components() {
        if let Component::Normal(name) = part {
            resolved.push(name);
            if fs::symlink_metadata(&resolved)?.file_type().is_symlink() {
                return Err(raw_path_error("contains a symbolic link"));
            }
        }
    }
    // Refuse directories, sockets, devices and FIFOs before opening them.
    let expected = fs::symlink_metadata(&resolved)?;
    if !expected.is_file() {
        return Err(raw_path_error("is not a regular file"));
    }
    let canonical = resolved.canonicalize()?;
    if !canonical.starts_with(raw_root) {
        return Err(raw_path_error("escapes the raw directory"));
    }
    let mut file = fs::File::open(&canonical)?;
    let opened = file.metadata()?;
    if !opened.is_file() {
        return Err(raw_path_error("is not a regular file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (expected.dev(), expected.ino()) != (opened.dev(), opened.ino()) {
            return Err(raw_path_error("changed while it was being opened"));
        }
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// `Last-Modified` and `ETag` from an HTTP response head.
fn upstream_from_headers(bytes: &[u8]) -> Upstream {
    let text = String::from_utf8_lossy(bytes);
    let header = |name: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case(name)
                .then(|| v.trim().to_string())
        })
    };
    Upstream::Http {
        last_modified: header("last-modified"),
        etag: header("etag"),
    }
}

pub fn adopt(inv: &Inventory, opt: &AdoptOptions, now: i64) -> AdoptReport {
    let mut r = AdoptReport {
        inventory_digest: inv.inventory.digest.clone(),
        origin: opt.origin.clone(),
        adopted_at: crate::time::format_utc(now),
        ..AdoptReport::default()
    };
    r.exit = adopt_inner(inv, opt, &mut r);
    r
}

fn adopt_inner(inv: &Inventory, opt: &AdoptOptions, r: &mut AdoptReport) -> u8 {
    let mut cap = Report::default();
    if let Err(code) = capture::check_inventory(inv, &mut cap) {
        r.integrity_failures.extend(cap.integrity_failures);
        r.refused.extend(cap.refused);
        return code;
    }
    if opt.origin.trim().is_empty() {
        r.refused.push(Note {
            target_id: String::new(),
            reason: "--origin is required".to_string(),
        });
        return EXIT_USAGE;
    }
    match store::distinct_roots(&opt.out, &opt.second_copy) {
        Ok(true) => {}
        Ok(false) => {
            r.refused.push(Note {
                target_id: String::new(),
                reason: "the second copy must be an independent root (not the primary, not nested)"
                    .to_string(),
            });
            return EXIT_USAGE;
        }
        Err(e) => {
            r.io_errors.push(format!("archive roots: {e}"));
            return EXIT_IO;
        }
    }
    let log_text = match fs::read_to_string(&opt.log) {
        Ok(t) => t,
        Err(e) => {
            r.io_errors
                .push(format!("capture log {}: {e}", opt.log.display()));
            return EXIT_IO;
        }
    };
    let mut rows = Vec::new();
    for (i, line) in log_text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        match serde_json::from_str::<LogRow>(line) {
            Ok(row) => rows.push(row),
            Err(e) => {
                r.refused.push(Note {
                    target_id: String::new(),
                    reason: format!("capture log line {}: {e}", i + 1),
                });
                return EXIT_REFUSED;
            }
        }
    }
    r.log_rows = rows.len();

    let raw_root = match opt.raw_dir.canonicalize() {
        Ok(path) => path,
        Err(e) => {
            r.io_errors
                .push(format!("raw dir {}: {e}", opt.raw_dir.display()));
            return EXIT_IO;
        }
    };
    let mut on_disk = Vec::new();
    if let Err(e) = files_under(&raw_root, &raw_root, &mut on_disk) {
        r.io_errors
            .push(format!("raw dir {}: {e}", opt.raw_dir.display()));
        return EXIT_IO;
    }
    let log_rel = opt.log.canonicalize().ok().and_then(|l| {
        l.strip_prefix(&raw_root)
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
    });
    on_disk.retain(|p| Some(p) != log_rel.as_ref());
    r.files_seen = on_disk.len();
    let named: BTreeSet<&str> = rows
        .iter()
        .flat_map(|row| row.files.iter().map(|f| f.path.as_str()))
        .collect();
    for p in on_disk.iter().filter(|p| !named.contains(p.as_str())) {
        r.unmapped.push(Unmapped {
            paths: vec![p.clone()],
            url: None,
            reason: "no capture-log row names this file".to_string(),
        });
    }

    let existing = match manifest::read_rows(&opt.manifest) {
        Ok(x) => x,
        Err(e) => {
            r.integrity_failures.push(e.to_string());
            return EXIT_INTEGRITY;
        }
    };
    let mut head = manifest::head(&existing);
    let mut service_heads: BTreeMap<_, _> = existing
        .iter()
        .filter(|row| {
            crate::service::is_service(row)
                && matches!(
                    row.disposition,
                    Disposition::Captured { .. } | Disposition::CapturedUnpinned
                )
        })
        .map(|row| {
            (
                row.target_id.clone(),
                (manifest::row_hash(row), row.blobs.clone()),
            )
        })
        .collect();
    let mut worst = EXIT_OK;

    for row in &rows {
        let paths: Vec<String> = row.files.iter().map(|f| f.path.clone()).collect();
        let candidates: Vec<&Target> = inv
            .target
            .iter()
            .filter(|t| t.endpoint == row.url)
            .collect();
        if candidates.is_empty() {
            r.unmapped.push(Unmapped {
                paths,
                url: Some(row.url.clone()),
                reason: "the url is not an endpoint of the frozen inventory".to_string(),
            });
            continue;
        }
        let ids = |ts: &[&Target]| {
            ts.iter()
                .map(|t| t.target_id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let targets: Vec<&Target> = match &row.target_ids {
            Some(want) => {
                let picked: Vec<&Target> = candidates
                    .iter()
                    .copied()
                    .filter(|t| want.contains(&t.target_id))
                    .collect();
                if want.is_empty() || picked.len() != want.len() {
                    r.refused.push(Note {
                        target_id: want.join(", "),
                        reason: format!(
                            "target_ids must name targets with endpoint {}; candidates: {}",
                            row.url,
                            ids(&candidates)
                        ),
                    });
                    worst = worst.max(EXIT_REFUSED);
                    continue;
                }
                picked
            }
            None if candidates.len() > 1 => {
                r.refused.push(Note {
                    target_id: ids(&candidates),
                    reason: format!(
                        "{} is the endpoint of several targets; name them in target_ids",
                        row.url
                    ),
                });
                worst = worst.max(EXIT_REFUSED);
                continue;
            }
            None => candidates,
        };
        let label = ids(&targets);
        let Some(retrieved_at) = crate::time::parse_utc(&row.retrieved_at) else {
            r.refused.push(Note {
                target_id: label.clone(),
                reason: format!(
                    "retrieved_at {:?} is not YYYY-MM-DDTHH:MM:SSZ",
                    row.retrieved_at
                ),
            });
            worst = worst.max(EXIT_REFUSED);
            continue;
        };
        if row.files.is_empty() {
            r.refused.push(Note {
                target_id: label.clone(),
                reason: "a capture-log row names no file".to_string(),
            });
            worst = worst.max(EXIT_REFUSED);
            continue;
        }
        let mut blobs = Vec::new();
        let mut adopted_blobs = Vec::new();
        let mut upstream = Upstream::Absent;
        let mut ok = true;
        for f in &row.files {
            let bytes = match read_raw_file(&raw_root, &f.path) {
                Ok(b) => b,
                Err(e) => {
                    r.refused.push(Note {
                        target_id: label.clone(),
                        reason: format!("{}: {e}", f.path),
                    });
                    worst = worst.max(EXIT_REFUSED);
                    ok = false;
                    break;
                }
            };
            let hex = crate::sha256_hex(&bytes);
            if let Some(want) = &f.sha256
                && !want.eq_ignore_ascii_case(&hex)
            {
                r.hash_mismatches.push(Note {
                    target_id: label.clone(),
                    reason: format!("{}: bytes hash {hex}, the capture log says {want}", f.path),
                });
                worst = worst.max(EXIT_INTEGRITY);
                ok = false;
                break;
            }
            let media = if f.path.ends_with(".headers") {
                upstream = upstream_from_headers(&bytes);
                "message/http".to_string()
            } else {
                capture::media_type(&f.path, None)
            };
            adopted_blobs.push(AdoptedBlob {
                path: f.path.clone(),
                sha256: hex,
                bytes: bytes.len() as u64,
                media_type: media.clone(),
            });
            blobs.push((bytes, media));
        }
        if !ok {
            continue;
        }
        let shas: Vec<&str> = adopted_blobs.iter().map(|b| b.sha256.as_str()).collect();
        let (schema_observed, observed_coverage) = blobs
            .first()
            .map(|(b, m)| capture::observe_blob(&row.files[0].path, m, b))
            .unwrap_or_default();
        for t in &targets {
            let already = existing.iter().any(|e| {
                e.target_id == t.target_id
                    && matches!(e.retrieval, Some(Retrieval::Archive { .. }))
                    && e.retrieved_at == Some(retrieved_at)
                    && e.blobs
                        .iter()
                        .map(|b| b.sha256.as_str())
                        .collect::<Vec<_>>()
                        == shas
            });
            if already {
                r.already_adopted.push(t.target_id.clone());
                continue;
            }
            let got = Got {
                blobs: blobs.clone(),
                staged: Vec::new(),
                retrieval: Retrieval::Archive {
                    origin: opt.origin.clone(),
                },
                retrieved_at,
                upstream: upstream.clone(),
                disposition: Disposition::Captured { pinned_cut: None },
                schema_observed: schema_observed.clone(),
                observed_coverage: observed_coverage.clone(),
            };
            let mut mrow = capture::base_row(t, &inv.inventory.digest, row.title.as_ref());
            if let Err(code) = capture::store_and_fill(
                &mut mrow,
                t,
                got,
                &opt.out,
                &opt.second_copy,
                &opt.second_copy_label,
                &mut cap,
            ) {
                r.io_errors.append(&mut cap.io_errors);
                r.integrity_failures.append(&mut cap.integrity_failures);
                return code;
            }
            // Use the same per-target revision chain as a fresh recapture.
            // Earlier rows in this adoption may themselves be the parent.
            if crate::service::is_service(&mrow)
                && let Some((digest, blobs)) = service_heads.get(&mrow.target_id)
                && blobs != &mrow.blobs
            {
                mrow.revision_of = Some(digest.clone());
            }
            if let Err(code) = capture::append(&opt.manifest, &mut head, &mrow, &mut cap) {
                r.io_errors.append(&mut cap.io_errors);
                r.integrity_failures.append(&mut cap.integrity_failures);
                return code;
            }
            if crate::service::is_service(&mrow) {
                // Use the committed head even if another target was
                // appended between acquisitions.
                service_heads.insert(mrow.target_id, (head.clone(), mrow.blobs));
            }
            r.rows_written += 1;
            r.adopted.push(Adopted {
                target_id: t.target_id.clone(),
                retrieved_at: crate::time::format_utc(retrieved_at),
                blobs: adopted_blobs.clone(),
            });
        }
    }
    worst
}

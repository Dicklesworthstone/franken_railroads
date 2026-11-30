//! `frr-archive capture` (BD-0007.2): capture inventoried targets into the
//! content-addressed raw store, write the second authorized copy, and append
//! one hash-chained manifest row per capture or `Lost` disposition.
//!
//! Rules:
//! - only inventoried endpoints, and URLs under them, are fetched;
//! - HTTP 403 means the target awaits `ManualAcquisition`: a request note is
//!   left in the inbox and no other client string is tried;
//! - a target still not captured at or after `lost_after` gets a `Lost` row;
//! - identical bytes keep one blob and get another row; different bytes for
//!   an already captured target are a revision (`revision_of`);
//! - a moved chain head is a conflict, retried after re-reading, never
//!   written over.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::fetch::{CLIENT, Http, Response, Streamed};
use crate::inventory::{AccessMode, Inventory, Target};
use crate::manifest::{
    self, BlobRef, Disposition, ManifestError, Retrieval, Row, SecondCopy, Upstream,
};
use crate::observe;
use crate::store::{self, Put};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_REFUSED: u8 = 3;
pub const EXIT_ENV: u8 = 4;
pub const EXIT_IO: u8 = 5;
pub const EXIT_CONFLICT: u8 = 6;
pub const EXIT_INTEGRITY: u8 = 8;

/// Default `--second-copy-label`.
pub const DEFAULT_SECOND_COPY_LABEL: &str = "second-copy";

/// Default `lost_after`: the EP 724 consolidated workbook is discontinued
/// after 2026-12-31.
pub const DEFAULT_LOST_AFTER: &str = "2027-01-01T00:00:00Z";

/// What one capture run does.
pub struct Options {
    pub out: PathBuf,
    pub second_copy: Option<PathBuf>,
    /// Names the second-copy root in manifest `second_copy.location`.
    pub second_copy_label: String,
    pub manifest: PathBuf,
    pub inbox: PathBuf,
    pub dry_run: bool,
    pub targets: Option<BTreeSet<String>>,
    /// Capture in this order (from `--targets-file`); else inventory order.
    pub order: Option<Vec<String>>,
    /// Stop the run after this many consecutive HTTP failures (non-200
    /// responses, 403s and network errors); 0 never stops.
    pub max_consecutive_failures: usize,
    pub url: Option<String>,
    /// Endpoint -> title as shown in a listing capture given with `--listing`.
    pub listed_titles: BTreeMap<String, String>,
    pub lost_after_ms: i64,
    pub recapture: bool,
    pub delay: Duration,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Note {
    pub target_id: String,
    pub reason: String,
}

/// `report.json`: what e2e predicates read.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    pub inventory_digest: String,
    pub inventory_rows: usize,
    pub selected: usize,
    pub rows_written: usize,
    pub planned: usize,
    pub captured: usize,
    pub captured_unpinned: usize,
    pub partial: usize,
    pub lost: usize,
    pub revisions: usize,
    pub blobs_written: usize,
    pub blobs_deduplicated: usize,
    pub already_captured: usize,
    pub http_requests: usize,
    pub network_errors: usize,
    pub awaiting_manual: Vec<Note>,
    pub failed_attempts: Vec<Note>,
    pub refused: Vec<Note>,
    pub retry_scheduled: Vec<String>,
    /// Why the run stopped before its last target, if it did.
    pub stopped_early: Option<String>,
    /// Selected targets the run never reached.
    pub not_attempted: usize,
    /// Data rows written without an observed coverage (no date column or
    /// date cell in the bytes, or a format the tool does not read).
    pub coverage_unobserved: Vec<String>,
    /// Rows whose inventory evidence names a listing capture but which were
    /// written without a listed title (run without `--listing`, or the
    /// listing no longer shows the endpoint).
    pub listed_title_missing: Vec<String>,
    pub conflicts: usize,
    pub integrity_failures: Vec<String>,
    pub io_errors: Vec<String>,
    pub exit: u8,
}

/// The bytes and metadata of one successful acquisition, before storage.
/// A body streamed to a staging file under the archive root, filed by
/// `store_and_fill` after the in-memory blobs.
pub(crate) struct Staged {
    pub(crate) path: PathBuf,
    pub(crate) sha256: String,
    pub(crate) bytes: u64,
    pub(crate) media: String,
}

/// Longest a streamed bulk export may take (an 18.7M-row Socrata CSV).
const EXPORT_TIMEOUT: Duration = Duration::from_secs(6 * 3600);

pub(crate) struct Got {
    pub(crate) blobs: Vec<(Vec<u8>, String)>,
    pub(crate) staged: Vec<Staged>,
    pub(crate) retrieval: Retrieval,
    pub(crate) retrieved_at: i64,
    pub(crate) upstream: Upstream,
    pub(crate) disposition: Disposition,
    pub(crate) schema_observed: Option<Vec<String>>,
    pub(crate) observed_coverage: Option<String>,
}

enum Outcome {
    Got(Box<Got>),
    AwaitingManual(String),
    Failed { reason: String },
    Refused(String),
}

fn got(g: Got) -> Outcome {
    Outcome::Got(Box::new(g))
}

/// Media type of a blob from the response header or the file extension.
pub(crate) fn media_type(name: &str, header: Option<&str>) -> String {
    if let Some(h) = header
        .and_then(|h| h.split(';').next())
        .map(str::trim)
        .filter(|h| !h.is_empty() && *h != "application/octet-stream")
    {
        return h.to_string();
    }
    let ext = name
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xls" => "application/vnd.ms-excel",
        "pdf" => "application/pdf",
        "csv" => "text/csv",
        "json" => "application/json",
        "htm" | "html" => "text/html",
        _ => "application/octet-stream",
    }
    .to_string()
}

/// `schema_observed` and `observed_coverage` for one blob: CSV column names
/// and date range; xlsx sheet names and the range over its date cells.
pub(crate) fn observe_blob(
    name: &str,
    media: &str,
    bytes: &[u8],
) -> (Option<Vec<String>>, Option<String>) {
    if media == "text/csv" {
        let o = observe::observe_csv(bytes);
        (Some(o.header), o.coverage)
    } else if observe::is_xlsx(media, name) {
        match observe::observe_xlsx(bytes) {
            Some(o) => (Some(o.sheets), o.coverage),
            None => (None, None),
        }
    } else {
        (None, None)
    }
}

struct Ctx<'a> {
    http: &'a Http,
    /// Archive root (staging for streamed bodies).
    out: &'a Path,
    report: &'a mut Report,
    now: &'a dyn Fn() -> i64,
}

impl Ctx<'_> {
    fn get(&mut self, url: &str) -> Result<Response, String> {
        self.report.http_requests += 1;
        self.http.get(url).map_err(|e| {
            self.report.network_errors += 1;
            e.0
        })
    }
}

/// Map a non-200 response to an outcome.
fn not_ok(r: &Response, url: &str) -> Outcome {
    if r.status == 403 {
        return Outcome::AwaitingManual(format!("HTTP 403 at {url}"));
    }
    let loc = r
        .location
        .as_deref()
        .map(|l| format!(" (Location: {l})"))
        .unwrap_or_default();
    Outcome::Failed {
        reason: format!("HTTP {} at {url}{loc}", r.status),
    }
}

fn http_file(ctx: &mut Ctx<'_>, t: &Target, portal: bool) -> Outcome {
    let r = match ctx.get(&t.endpoint) {
        Ok(r) => r,
        Err(e) => return Outcome::Failed { reason: e },
    };
    if r.status != 200 {
        return not_ok(&r, &t.endpoint);
    }
    let name = t.endpoint.split(['?', '#']).next().unwrap_or_default();
    let media = media_type(name, r.content_type.as_deref());
    let (schema_observed, observed_coverage) = observe_blob(name, &media, &r.body);
    got(Got {
        staged: Vec::new(),
        blobs: vec![(r.body, media)],
        retrieval: Retrieval::Automated {
            client: CLIENT.to_string(),
            http_status: r.status,
        },
        retrieved_at: (ctx.now)(),
        upstream: Upstream::Http {
            last_modified: r.last_modified,
            etag: r.etag,
        },
        disposition: if portal {
            Disposition::Partial {
                reason: "Portal method captures the landing page only until BD-0009.1 resolves the series API (OPEN-SRC-1)"
                    .to_string(),
            }
        } else {
            Disposition::Captured { pinned_cut: None }
        },
        schema_observed,
        observed_coverage,
    })
}

fn json_body(r: &Response, what: &str) -> Result<Value, String> {
    serde_json::from_slice(&r.body).map_err(|e| format!("{what} is not JSON: {e}"))
}

fn soda_rows_updated_at(meta: &Value) -> Option<i64> {
    meta.get("rowsUpdatedAt").and_then(Value::as_i64)
}

fn fetch_ok(ctx: &mut Ctx<'_>, url: &str) -> Result<Response, Outcome> {
    let r = ctx.get(url).map_err(|e| Outcome::Failed { reason: e })?;
    if r.status == 200 {
        Ok(r)
    } else {
        Err(not_ok(&r, url))
    }
}

fn soda(ctx: &mut Ctx<'_>, t: &Target, dataset: &str) -> Outcome {
    let host = t.endpoint.trim_end_matches('/');
    let meta_url = format!("{host}/api/views/{dataset}.json");
    let count_url = format!("{host}/resource/{dataset}.json?$select=count(*)");
    // The classic bulk export path; confirmed against agtransport.usda.gov
    // in BD-0009.2 (App. J gives the v3 export path only for SRC-US-021).
    let export_url = format!("{host}/api/views/{dataset}/rows.csv?accessType=DOWNLOAD");
    let meta1 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    ctx.report.http_requests += 1;
    let count = match ctx.http.get_timeout(&count_url, Some(EXPORT_TIMEOUT)) {
        Ok(r) if r.status == 200 => r,
        Ok(r) => return not_ok(&r, &count_url),
        Err(e) => {
            ctx.report.network_errors += 1;
            return Outcome::Failed { reason: e.0 };
        }
    };
    // The export is streamed to disk (hashed and observed as it arrives):
    // the PUWS mirror is 18.7M rows, too large to hold in memory.
    let staging = match store::staging_path(ctx.out, &t.target_id) {
        Ok(p) => p,
        Err(e) => {
            return Outcome::Failed {
                reason: format!("staging the export: {e}"),
            };
        }
    };
    let mut obs = observe::CsvObserver::default();
    ctx.report.http_requests += 1;
    let export = match ctx
        .http
        .get_to_file(&export_url, &staging, EXPORT_TIMEOUT, &mut |c| obs.feed(c))
    {
        Ok(Streamed::File(f)) => f,
        Ok(Streamed::Status(r)) => return not_ok(&r, &export_url),
        Err(e) => {
            ctx.report.network_errors += 1;
            return Outcome::Failed { reason: e.0 };
        }
    };
    let left = |reason: String| Outcome::Failed {
        reason: format!(
            "{reason}; the streamed export is left at {}",
            staging.display()
        ),
    };
    let meta2 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(Outcome::Failed { reason }) => return left(reason),
        Err(o) => return o,
    };
    let (m1, m2, c) = match (
        json_body(&meta1, "metadata"),
        json_body(&meta2, "metadata"),
        json_body(&count, "row count"),
    ) {
        (Ok(a), Ok(b), Ok(c)) => (a, b, c),
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => return left(e),
    };
    let metadata_rows = c
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_object)
        .and_then(|o| o.values().next())
        .and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| v.as_u64())
        });
    let csv = obs.finish();
    let observed_rows = csv.records;
    let (before, after) = (soda_rows_updated_at(&m1), soda_rows_updated_at(&m2));
    let disposition = if before != after {
        ctx.report.retry_scheduled.push(t.target_id.clone());
        Disposition::Partial {
            reason: "dataset updated during export".to_string(),
        }
    } else if metadata_rows != Some(observed_rows) {
        Disposition::Partial {
            reason: format!("observed {observed_rows} rows, metadata reports {metadata_rows:?}"),
        }
    } else {
        Disposition::Captured {
            pinned_cut: before.map(|b| format!("rowsUpdatedAt={b}")),
        }
    };
    got(Got {
        blobs: vec![(meta1.body, "application/json".to_string())],
        staged: vec![Staged {
            path: staging,
            sha256: export.sha256,
            bytes: export.bytes,
            media: "text/csv".to_string(),
        }],
        retrieval: Retrieval::Automated {
            client: CLIENT.to_string(),
            http_status: export.status,
        },
        retrieved_at: (ctx.now)(),
        upstream: Upstream::Socrata {
            rows_updated_at_before: before,
            rows_updated_at_after: after,
            metadata_rows,
            observed_rows,
        },
        disposition,
        schema_observed: Some(csv.header),
        observed_coverage: csv.coverage,
    })
}

/// The Opendatasoft explore API path that names one dataset; a `Portal`
/// target whose endpoint contains it is captured as a full export
/// (BD-0009.1's OPEN-SRC-1 probe found the STB portal is Opendatasoft).
pub const ODS_DATASETS: &str = "/api/explore/v2.1/catalog/datasets/";

fn ods_meta(meta: &Value) -> (Option<String>, Option<u64>) {
    let d = meta.get("metas").and_then(|m| m.get("default"));
    (
        d.and_then(|d| d.get("data_processed"))
            .and_then(Value::as_str)
            .map(str::to_string),
        d.and_then(|d| d.get("records_count"))
            .and_then(Value::as_u64),
    )
}

/// One `Portal` dataset: its metadata, the whole dataset as a streamed CSV
/// export (comma-delimited, no BOM), and its metadata again. Captured when
/// `data_processed` did not move and the export holds `records_count`
/// rows; otherwise `Partial` (a moved stamp also schedules a retry).
fn portal_ods(ctx: &mut Ctx<'_>, t: &Target) -> Outcome {
    let meta_url = t.endpoint.trim_end_matches('/').to_string();
    let export_url = format!("{meta_url}/exports/csv?delimiter=%2C&with_bom=false");
    let meta1 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let staging = match store::staging_path(ctx.out, &t.target_id) {
        Ok(p) => p,
        Err(e) => {
            return Outcome::Failed {
                reason: format!("staging the export: {e}"),
            };
        }
    };
    let mut obs = observe::CsvObserver::default();
    ctx.report.http_requests += 1;
    let export = match ctx
        .http
        .get_to_file(&export_url, &staging, EXPORT_TIMEOUT, &mut |c| obs.feed(c))
    {
        Ok(Streamed::File(f)) => f,
        Ok(Streamed::Status(r)) => return not_ok(&r, &export_url),
        Err(e) => {
            ctx.report.network_errors += 1;
            return Outcome::Failed { reason: e.0 };
        }
    };
    let left = |reason: String| Outcome::Failed {
        reason: format!(
            "{reason}; the streamed export is left at {}",
            staging.display()
        ),
    };
    let meta2 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(Outcome::Failed { reason }) => return left(reason),
        Err(o) => return o,
    };
    let (m1, m2) = match (json_body(&meta1, "metadata"), json_body(&meta2, "metadata")) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return left(e),
    };
    let ((before, metadata_rows), (after, _)) = (ods_meta(&m1), ods_meta(&m2));
    let csv = obs.finish();
    let observed_rows = csv.records;
    let disposition = if before != after {
        ctx.report.retry_scheduled.push(t.target_id.clone());
        Disposition::Partial {
            reason: "dataset updated during export".to_string(),
        }
    } else if metadata_rows != Some(observed_rows) {
        Disposition::Partial {
            reason: format!("observed {observed_rows} rows, metadata reports {metadata_rows:?}"),
        }
    } else {
        Disposition::Captured {
            pinned_cut: before.as_ref().map(|b| format!("data_processed={b}")),
        }
    };
    got(Got {
        blobs: vec![(meta1.body, "application/json".to_string())],
        staged: vec![Staged {
            path: staging,
            sha256: export.sha256,
            bytes: export.bytes,
            media: "text/csv".to_string(),
        }],
        retrieval: Retrieval::Automated {
            client: CLIENT.to_string(),
            http_status: export.status,
        },
        retrieved_at: (ctx.now)(),
        upstream: Upstream::Opendatasoft {
            data_processed_before: before,
            data_processed_after: after,
            metadata_rows,
            observed_rows,
        },
        disposition,
        schema_observed: Some(csv.header),
        observed_coverage: csv.coverage,
    })
}

fn arcgis_meta(meta: &Value) -> (Option<u64>, bool, Option<i64>, String) {
    let max = meta.get("maxRecordCount").and_then(Value::as_u64);
    let hm = meta
        .get("supportsQueryWithHistoricMoment")
        .or_else(|| {
            meta.get("advancedQueryCapabilities")
                .and_then(|a| a.get("supportsQueryWithHistoricMoment"))
        })
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let edit = meta
        .get("editingInfo")
        .and_then(|e| e.get("dataLastEditDate"))
        .and_then(Value::as_i64);
    let oid = meta
        .get("objectIdField")
        .and_then(Value::as_str)
        .unwrap_or("OBJECTID")
        .to_string();
    (max, hm, edit, oid)
}

fn arcgis(ctx: &mut Ctx<'_>, t: &Target, page_size: u32) -> Outcome {
    let layer = t.endpoint.trim_end_matches('/');
    let meta_url = format!("{layer}?f=json");
    let cut = (ctx.now)();
    let mut fetch = |url: &str| -> Result<Response, Outcome> {
        let r = ctx.get(url).map_err(|e| Outcome::Failed { reason: e })?;
        if r.status == 200 {
            Ok(r)
        } else {
            Err(not_ok(&r, url))
        }
    };
    let meta1 = match fetch(&meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let ids_resp = match fetch(&format!(
        "{layer}/query?where=1%3D1&returnIdsOnly=true&f=json"
    )) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let (m1, ids_json) = match (
        json_body(&meta1, "layer metadata"),
        json_body(&ids_resp, "object IDs"),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Outcome::Failed { reason: e },
    };
    let (max, historic, edit_before, oid_field) = arcgis_meta(&m1);
    let oid_field = ids_json
        .get("objectIdFieldName")
        .and_then(Value::as_str)
        .map_or(oid_field, str::to_string);
    let mut ids: Vec<i64> = ids_json
        .get("objectIds")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default();
    ids.sort_unstable();
    let total = ids.len();
    ids.dedup();
    let mut problem = (ids.len() != total)
        .then(|| format!("{} duplicate object IDs in the ID list", total - ids.len()));
    let chunk = usize::try_from(
        max.map_or(u64::from(page_size), |m| m.min(u64::from(page_size)))
            .max(1),
    )
    .unwrap_or(1);
    let moment = if historic {
        format!("&historicMoment={cut}")
    } else {
        String::new()
    };
    let mut blobs = vec![
        (meta1.body, "application/json".to_string()),
        (ids_resp.body, "application/json".to_string()),
    ];
    // Each chunk is the OBJECTID range spanning the next `chunk` sorted IDs
    // (a GET listing 2,000 IDs is refused by ArcGIS Online with HTTP 400, as
    // the first live NARN read showed); the exact-set check below still
    // compares the features returned with the IDs that range must hold.
    for part in ids.chunks(chunk) {
        let (lo, hi) = (part[0], part[part.len() - 1]);
        let r = match fetch(&format!(
            "{layer}/query?where={oid_field}%3E%3D{lo}%20AND%20{oid_field}%3C%3D{hi}&outFields=*&orderByFields={oid_field}&f=json{moment}"
        )) {
            Ok(r) => r,
            Err(o) => return o,
        };
        let body = match json_body(&r, "feature chunk") {
            Ok(b) => b,
            Err(e) => return Outcome::Failed { reason: e },
        };
        let got: Vec<i64> = body
            .get("features")
            .and_then(Value::as_array)
            .map(|f| {
                f.iter()
                    .filter_map(|x| {
                        x.get("attributes")
                            .and_then(|a| a.get(&oid_field))
                            .and_then(Value::as_i64)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let got_set: BTreeSet<i64> = got.iter().copied().collect();
        let want: BTreeSet<i64> = part.iter().copied().collect();
        if problem.is_none() && (got.len() != part.len() || got_set != want) {
            let missing = want.difference(&got_set).count();
            let extra = got_set.difference(&want).count();
            let dups = got.len() - got_set.len();
            problem = Some(format!(
                "chunk starting at ID {}: {missing} missing, {extra} unexpected, {dups} duplicated",
                part[0]
            ));
        }
        blobs.push((r.body, "application/json".to_string()));
    }
    let meta2 = match fetch(&meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let edit_after = json_body(&meta2, "layer metadata")
        .ok()
        .and_then(|m| arcgis_meta(&m).2);
    let disposition = if let Some(p) = problem {
        Disposition::Partial { reason: p }
    } else if edit_before != edit_after {
        Disposition::Partial {
            reason: "layer edited during the read (dataLastEditDate moved)".to_string(),
        }
    } else if historic {
        Disposition::Captured {
            pinned_cut: Some(format!("historicMoment={cut}")),
        }
    } else {
        Disposition::CapturedUnpinned
    };
    got(Got {
        blobs,
        staged: Vec::new(),
        retrieval: Retrieval::Automated {
            client: CLIENT.to_string(),
            http_status: 200,
        },
        retrieved_at: cut,
        upstream: Upstream::ArcGis {
            data_last_edit_before: edit_before,
            data_last_edit_after: edit_after,
            supports_historic_moment: historic,
            object_ids: ids.len() as u64,
        },
        disposition,
        schema_observed: None,
        observed_coverage: None,
    })
}

/// `<inbox>/<SRC-ID>/<target_id>/`: the drop for one target.
pub fn drop_dir(inbox: &Path, t: &Target) -> PathBuf {
    inbox.join(&t.src).join(&t.target_id)
}

fn manual(dir: &Path) -> Outcome {
    let att: Value =
        match fs::read(dir.join("attestation.json")).map(|b| serde_json::from_slice(&b)) {
            Ok(Ok(v)) => v,
            Ok(Err(e)) => {
                return Outcome::Refused(format!("manual drop attestation.json is not JSON: {e}"));
            }
            Err(_) => return Outcome::Refused("manual drop without attestation.json".to_string()),
        };
    let field = |k: &str| {
        att.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    };
    let (Some(role), Some(attestation)) = (field("operator_role"), field("attestation")) else {
        return Outcome::Refused("manual drop without operator_role or attestation".to_string());
    };
    let Some(retrieved_at) = field("retrieved_at").and_then(crate::time::parse_utc) else {
        return Outcome::Refused(
            "manual drop without a valid retrieved_at (YYYY-MM-DDTHH:MM:SSZ)".to_string(),
        );
    };
    let mut files: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.file_name().is_some_and(|n| n != "attestation.json"))
            .collect(),
        Err(e) => return Outcome::Refused(format!("cannot read the drop: {e}")),
    };
    files.sort();
    if files.is_empty() {
        return Outcome::Refused("manual drop holds no file".to_string());
    }
    let (mut blobs, mut schema_observed, mut observed_coverage) = (Vec::new(), None, None);
    for f in &files {
        let name = f.to_string_lossy();
        match fs::read(f) {
            Ok(b) => {
                let media = media_type(&name, None);
                let (schema, coverage) = observe_blob(&name, &media, &b);
                schema_observed = schema_observed.or(schema);
                observed_coverage = observed_coverage.or(coverage);
                blobs.push((b, media));
            }
            Err(e) => return Outcome::Refused(format!("cannot read {}: {e}", f.display())),
        }
    }
    got(Got {
        blobs,
        staged: Vec::new(),
        retrieval: Retrieval::Manual {
            operator_role: role.to_string(),
            attestation: attestation.to_string(),
        },
        retrieved_at,
        upstream: Upstream::Absent,
        disposition: Disposition::Captured { pinned_cut: None },
        schema_observed,
        observed_coverage,
    })
}

pub(crate) fn base_row(t: &Target, inventory_digest: &str, listed: Option<&String>) -> Row {
    Row {
        target_id: t.target_id.clone(),
        src: t.src.clone(),
        role: format!("{:?}", t.role),
        expected_title: t.expected_title.clone(),
        listed_title: listed.cloned(),
        endpoint: t.endpoint.clone(),
        retrieved_at: None,
        retrieval: None,
        blobs: Vec::new(),
        upstream: Upstream::Absent,
        published: None,
        observed_coverage: None,
        schema_observed: None,
        disposition: Disposition::Planned,
        second_copy: Vec::new(),
        inventory_digest: inventory_digest.to_string(),
        revision_of: None,
        prev: String::new(),
    }
}

pub(crate) fn append(
    path: &Path,
    head: &mut String,
    row: &Row,
    report: &mut Report,
) -> Result<(), u8> {
    append_retrying(path, head, row, report, 5)
}

/// Append `row` expecting `head`; on a moved head, re-read and retry up to
/// `attempts` times in all, then give up with exit 6. `head` is updated to
/// the new chain head.
pub fn append_retrying(
    path: &Path,
    head: &mut String,
    row: &Row,
    report: &mut Report,
    attempts: usize,
) -> Result<(), u8> {
    for _ in 0..attempts {
        match manifest::append(path, head, row) {
            Ok(h) => {
                *head = h;
                report.rows_written += 1;
                return Ok(());
            }
            Err(ManifestError::Conflict { found, .. }) => {
                report.conflicts += 1;
                *head = found;
            }
            Err(ManifestError::Io(e)) => {
                report.io_errors.push(format!("manifest append: {e}"));
                return Err(EXIT_IO);
            }
            Err(e @ ManifestError::Integrity { .. }) => {
                report.integrity_failures.push(e.to_string());
                return Err(EXIT_INTEGRITY);
            }
        }
    }
    Err(EXIT_CONFLICT)
}

/// Validate the inventory the run answers to: digest and unique IDs.
pub(crate) fn check_inventory(inv: &Inventory, report: &mut Report) -> Result<(), u8> {
    let want = crate::inventory::digest(&inv.target);
    if inv.inventory.digest != want {
        report.integrity_failures.push(format!(
            "inventory digest {} != recomputed {want}",
            inv.inventory.digest
        ));
        return Err(EXIT_INTEGRITY);
    }
    let mut seen = BTreeSet::new();
    for t in &inv.target {
        if !seen.insert(t.target_id.as_str()) {
            report.refused.push(Note {
                target_id: t.target_id.clone(),
                reason: "duplicate target_id in the inventory".to_string(),
            });
        }
    }
    if report.refused.is_empty() {
        Ok(())
    } else {
        Err(EXIT_REFUSED)
    }
}

/// Run one capture. The returned report carries the exit code.
pub fn run(inv: &Inventory, opt: &Options, http: &Http, now: &dyn Fn() -> i64) -> Report {
    let mut report = Report {
        inventory_digest: inv.inventory.digest.clone(),
        inventory_rows: inv.target.len(),
        ..Report::default()
    };
    let exit = run_inner(inv, opt, http, now, &mut report);
    report.exit = exit;
    report
}

fn run_inner(
    inv: &Inventory,
    opt: &Options,
    http: &Http,
    now: &dyn Fn() -> i64,
    report: &mut Report,
) -> u8 {
    if let Err(code) = check_inventory(inv, report) {
        return code;
    }
    let mut selected: Vec<&Target> = inv
        .target
        .iter()
        .filter(|t| {
            opt.targets
                .as_ref()
                .is_none_or(|s| s.contains(&t.target_id))
        })
        .collect();
    if let Some(order) = &opt.order {
        let pos: BTreeMap<&str, usize> = order
            .iter()
            .enumerate()
            .map(|(i, id)| (id.as_str(), i))
            .collect();
        selected.sort_by_key(|t| pos.get(t.target_id.as_str()).copied().unwrap_or(usize::MAX));
    }
    if let Some(url) = &opt.url {
        selected.retain(|t| &t.endpoint == url);
        if selected.is_empty() {
            report.refused.push(Note {
                target_id: String::new(),
                reason: format!("{url} is not an endpoint of the frozen inventory"),
            });
            return EXIT_REFUSED;
        }
    }
    if let Some(ids) = &opt.targets {
        let known: BTreeSet<&str> = inv.target.iter().map(|t| t.target_id.as_str()).collect();
        if let Some(missing) = ids.iter().find(|i| !known.contains(i.as_str())) {
            report.refused.push(Note {
                target_id: missing.clone(),
                reason: "not a target of the frozen inventory".to_string(),
            });
            return EXIT_REFUSED;
        }
    }
    // Roots are prepared (and created) only for a selection that will run:
    // a refused URL or target ID leaves no archive directories behind.
    if !opt.dry_run {
        let Some(second) = &opt.second_copy else {
            report.refused.push(Note {
                target_id: String::new(),
                reason: "--second-copy is required for a capture".to_string(),
            });
            return EXIT_USAGE;
        };
        match store::distinct_roots(&opt.out, second) {
            Ok(true) => {}
            Ok(false) => {
                report.refused.push(Note {
                    target_id: String::new(),
                    reason:
                        "the second copy must be an independent root (not the primary, not nested)"
                            .to_string(),
                });
                return EXIT_USAGE;
            }
            Err(e) => {
                report.io_errors.push(format!("archive roots: {e}"));
                return EXIT_IO;
            }
        }
    }
    report.selected = selected.len();

    let existing = match manifest::read_rows(&opt.manifest) {
        Ok(r) => r,
        Err(e) => {
            report.integrity_failures.push(e.to_string());
            return EXIT_INTEGRITY;
        }
    };
    let mut head = manifest::head(&existing);

    if opt.dry_run {
        let planned: Vec<Row> = selected
            .iter()
            .map(|t| base_row(t, &inv.inventory.digest, opt.listed_titles.get(&t.endpoint)))
            .collect();
        return match manifest::append_batch(&opt.manifest, &head, &planned) {
            Ok(_) => {
                report.rows_written += planned.len();
                report.planned += planned.len();
                EXIT_OK
            }
            Err(ManifestError::Conflict { .. }) => {
                report.conflicts += 1;
                EXIT_CONFLICT
            }
            Err(ManifestError::Io(e)) => {
                report.io_errors.push(format!("manifest append: {e}"));
                EXIT_IO
            }
            Err(e @ ManifestError::Integrity { .. }) => {
                report.integrity_failures.push(e.to_string());
                EXIT_INTEGRITY
            }
        };
    }

    let mut last_capture: BTreeMap<&str, &Row> = BTreeMap::new();
    let mut lost: BTreeSet<&str> = BTreeSet::new();
    for r in &existing {
        match r.disposition {
            Disposition::Captured { .. } | Disposition::CapturedUnpinned => {
                last_capture.insert(r.target_id.as_str(), r);
            }
            Disposition::Lost { .. } => {
                lost.insert(r.target_id.as_str());
            }
            _ => {}
        }
    }
    let second = opt.second_copy.clone().expect("checked above");
    let mut ctx = Ctx {
        http,
        out: &opt.out,
        report,
        now,
    };
    let mut first_network = true;
    let mut worst = EXIT_OK;

    let total = selected.len();
    let mut consecutive = 0usize;
    for (i, t) in selected.into_iter().enumerate() {
        if opt.max_consecutive_failures > 0 && consecutive >= opt.max_consecutive_failures {
            ctx.report.stopped_early = Some(format!(
                "{consecutive} consecutive HTTP failures; stopped so as not to keep requesting from a refusing server"
            ));
            ctx.report.not_attempted = total - i;
            break;
        }
        if lost.contains(t.target_id.as_str()) {
            continue;
        }
        let previous = last_capture.get(t.target_id.as_str()).copied();
        if previous.is_some() && !opt.recapture {
            ctx.report.already_captured += 1;
            continue;
        }
        let drop = drop_dir(&opt.inbox, t);
        let outcome = if drop.is_dir() {
            manual(&drop)
        } else {
            let network = !matches!(t.method, AccessMode::ManualAcquisition { .. });
            if network && !first_network && !opt.delay.is_zero() {
                std::thread::sleep(opt.delay);
            }
            first_network &= !network;
            match &t.method {
                AccessMode::HttpFile => http_file(&mut ctx, t, false),
                AccessMode::Portal if t.endpoint.contains(ODS_DATASETS) => portal_ods(&mut ctx, t),
                AccessMode::Portal => http_file(&mut ctx, t, true),
                AccessMode::Soda { dataset } => soda(&mut ctx, t, dataset),
                AccessMode::ArcGisRest { page_size } => arcgis(&mut ctx, t, *page_size),
                AccessMode::ManualAcquisition { instructions } => {
                    Outcome::AwaitingManual(instructions.clone())
                }
            }
        };
        match &outcome {
            Outcome::Got(_) => consecutive = 0,
            Outcome::Failed { .. } => consecutive += 1,
            Outcome::AwaitingManual(r) if r.starts_with("HTTP ") => consecutive += 1,
            _ => {}
        }
        let mut row = base_row(t, &inv.inventory.digest, opt.listed_titles.get(&t.endpoint));
        match outcome {
            Outcome::Got(g) => {
                if let Err(code) = store_and_fill(
                    &mut row,
                    *g,
                    &opt.out,
                    &second,
                    &opt.second_copy_label,
                    ctx.report,
                ) {
                    worst = worst.max(code);
                    continue;
                }
                if let Some(prev) = previous {
                    let old: Vec<&str> = prev.blobs.iter().map(|b| b.sha256.as_str()).collect();
                    let new: Vec<&str> = row.blobs.iter().map(|b| b.sha256.as_str()).collect();
                    if old != new {
                        row.revision_of = Some(manifest::row_hash(prev));
                        ctx.report.revisions += 1;
                    }
                }
                match &row.disposition {
                    Disposition::Captured { .. } => ctx.report.captured += 1,
                    Disposition::CapturedUnpinned => ctx.report.captured_unpinned += 1,
                    Disposition::Partial { .. } => ctx.report.partial += 1,
                    _ => {}
                }
                if row.role == "Data" && row.observed_coverage.is_none() {
                    ctx.report.coverage_unobserved.push(t.target_id.clone());
                }
                mark_known_gap(&mut row, t);
                if row.listed_title.is_none() && t.listing_evidence.contains("#sha256:") {
                    ctx.report.listed_title_missing.push(t.target_id.clone());
                }
            }
            Outcome::Refused(reason) => {
                ctx.report.refused.push(Note {
                    target_id: t.target_id.clone(),
                    reason,
                });
                worst = worst.max(EXIT_REFUSED);
                continue;
            }
            Outcome::AwaitingManual(reason) | Outcome::Failed { reason, .. }
                if (ctx.now)() >= opt.lost_after_ms =>
            {
                row.disposition = Disposition::Lost {
                    expected_title: t.expected_title.clone(),
                    reason,
                    last_attempt: (ctx.now)(),
                    expected_support: t.expected_support.clone(),
                };
                ctx.report.lost += 1;
            }
            Outcome::AwaitingManual(reason) => {
                leave_request(&opt.inbox, t, &reason, (ctx.now)(), ctx.report);
                ctx.report.awaiting_manual.push(Note {
                    target_id: t.target_id.clone(),
                    reason,
                });
                continue;
            }
            Outcome::Failed { reason, .. } => {
                ctx.report.failed_attempts.push(Note {
                    target_id: t.target_id.clone(),
                    reason,
                });
                continue;
            }
        }
        if let Err(code) = append(&opt.manifest, &mut head, &row, ctx.report) {
            return code;
        }
    }
    if !ctx.report.integrity_failures.is_empty() {
        return EXIT_INTEGRITY;
    }
    if !ctx.report.io_errors.is_empty() {
        return EXIT_IO;
    }
    if worst != EXIT_OK {
        return worst;
    }
    if ctx.report.stopped_early.is_some() {
        return EXIT_ENV;
    }
    if ctx.report.http_requests > 0 && ctx.report.network_errors == ctx.report.http_requests {
        return EXIT_ENV;
    }
    EXIT_OK
}

/// `<label>:store/open/raw/<sha256>`: where a blob sits under the second-copy
/// root, named by a label rather than an absolute path, so committed
/// manifests carry no host paths.
pub fn second_copy_location(label: &str, hex: &str) -> String {
    format!("{label}:store/open/raw/{hex}")
}

/// Write every blob to the primary and the second root, re-hash the second
/// copy, and fill the row.
pub(crate) fn store_and_fill(
    row: &mut Row,
    got: Got,
    out: &Path,
    second: &Path,
    second_label: &str,
    report: &mut Report,
) -> Result<(), u8> {
    for (bytes, media) in &got.blobs {
        let (hex, put) = store::put(out, bytes).map_err(|e| {
            report
                .io_errors
                .push(format!("{}: primary store: {e}", row.target_id));
            EXIT_IO
        })?;
        match put {
            Put::Written => report.blobs_written += 1,
            Put::Deduplicated => report.blobs_deduplicated += 1,
        }
        store::put(second, bytes).map_err(|e| {
            report
                .io_errors
                .push(format!("{}: second copy: {e}", row.target_id));
            EXIT_IO
        })?;
        match store::rehash(second, &hex) {
            Ok(true) => {}
            Ok(false) | Err(_) => {
                report.integrity_failures.push(format!(
                    "{}: second copy of {hex} does not re-hash",
                    row.target_id
                ));
                return Err(EXIT_INTEGRITY);
            }
        }
        row.blobs.push(BlobRef {
            sha256: hex.clone(),
            bytes: bytes.len() as u64,
            media_type: media.clone(),
        });
        row.second_copy.push(SecondCopy {
            sha256: hex.clone(),
            location: second_copy_location(second_label, &hex),
        });
    }
    for st in &got.staged {
        let put = store::file_staged(out, &st.path, &st.sha256).map_err(|e| {
            report
                .io_errors
                .push(format!("{}: primary store: {e}", row.target_id));
            EXIT_IO
        })?;
        match put {
            Put::Written => report.blobs_written += 1,
            Put::Deduplicated => report.blobs_deduplicated += 1,
        }
        store::copy_blob(out, second, &st.sha256).map_err(|e| {
            report
                .io_errors
                .push(format!("{}: second copy: {e}", row.target_id));
            EXIT_IO
        })?;
        if !matches!(store::rehash(second, &st.sha256), Ok(true)) {
            report.integrity_failures.push(format!(
                "{}: second copy of {} does not re-hash",
                row.target_id, st.sha256
            ));
            return Err(EXIT_INTEGRITY);
        }
        row.blobs.push(BlobRef {
            sha256: st.sha256.clone(),
            bytes: st.bytes,
            media_type: st.media.clone(),
        });
        row.second_copy.push(SecondCopy {
            sha256: st.sha256.clone(),
            location: second_copy_location(second_label, &st.sha256),
        });
    }
    row.retrieved_at = Some(got.retrieved_at);
    row.retrieval = Some(got.retrieval);
    row.upstream = got.upstream;
    row.disposition = got.disposition;
    row.schema_observed = got.schema_observed;
    row.observed_coverage = got.observed_coverage;
    Ok(())
}

/// A target whose inventory row records a known gap (the CSXT outage week)
/// keeps its bytes as `Captured`, but its `observed_coverage` says partial
/// with the stated cause, so a partial week never reads as complete.
pub(crate) fn mark_known_gap(row: &mut Row, t: &Target) {
    if let Some(gap) = &t.known_gap {
        let seen = row
            .observed_coverage
            .take()
            .unwrap_or_else(|| "coverage unobserved".to_string());
        row.observed_coverage = Some(format!("{seen}; partial: {gap}"));
    }
}

/// Leave `<inbox>/<SRC-ID>/REQUEST-<target_id>.json` for a human; an
/// existing request is kept as it is.
fn leave_request(inbox: &Path, t: &Target, reason: &str, now: i64, report: &mut Report) {
    let dir = inbox.join(&t.src);
    let path = dir.join(format!("REQUEST-{}.json", t.target_id));
    if path.exists() {
        return;
    }
    let note = serde_json::json!({
        "target_id": t.target_id,
        "endpoint": t.endpoint,
        "expected_title": t.expected_title,
        "reason": reason,
        "requested_at": crate::time::format_utc(now),
        "instructions": format!(
            "Download the endpoint in a browser into {}/ with an attestation.json holding operator_role, attestation and retrieved_at (UTC). Do not bypass any access control.",
            drop_dir(inbox, t).display()
        ),
    });
    if let Err(e) = fs::create_dir_all(&dir).and_then(|()| fs::write(&path, format!("{note:#}\n")))
    {
        report
            .io_errors
            .push(format!("manual request note {}: {e}", path.display()));
    }
}

/// `manifest verify`: chain, per-row rules, and blob re-hash in both roots.
#[derive(Debug, Clone, Default, Serialize)]
pub struct VerifyReport {
    pub rows: usize,
    pub chain_ok: bool,
    pub blobs_total: usize,
    pub blobs_rehash_ok: usize,
    pub second_copy_ok: usize,
    pub rows_by_status: BTreeMap<String, usize>,
    pub failures: Vec<String>,
    pub exit: u8,
}

pub fn verify(
    manifest_path: &Path,
    store_root: Option<&Path>,
    second: Option<&Path>,
) -> VerifyReport {
    let mut v = VerifyReport::default();
    let rows = match manifest::read_rows(manifest_path) {
        Ok(r) => r,
        Err(e) => {
            v.failures.push(e.to_string());
            v.exit = EXIT_INTEGRITY;
            return v;
        }
    };
    v.rows = rows.len();
    match manifest::verify_chain(&rows) {
        Ok(_) => v.chain_ok = true,
        Err(e) => v.failures.push(e.to_string()),
    }
    for r in &rows {
        let status = match &r.disposition {
            Disposition::Planned => "Planned",
            Disposition::Captured { .. } => "Captured",
            Disposition::CapturedUnpinned => "CapturedUnpinned",
            Disposition::Partial { .. } => "Partial",
            Disposition::Lost { .. } => "Lost",
        };
        *v.rows_by_status.entry(status.to_string()).or_default() += 1;
        for b in &r.blobs {
            v.blobs_total += 1;
            if let Some(root) = store_root {
                match store::rehash(root, &b.sha256) {
                    Ok(true) => v.blobs_rehash_ok += 1,
                    _ => v.failures.push(format!(
                        "{}: blob {} does not re-hash in {}",
                        r.target_id,
                        b.sha256,
                        root.display()
                    )),
                }
            }
            if let Some(root) = second {
                match store::rehash(root, &b.sha256) {
                    Ok(true) => v.second_copy_ok += 1,
                    _ => v.failures.push(format!(
                        "{}: second copy {} does not re-hash",
                        r.target_id, b.sha256
                    )),
                }
            }
        }
    }
    v.exit = if v.failures.is_empty() {
        EXIT_OK
    } else {
        EXIT_INTEGRITY
    };
    v
}

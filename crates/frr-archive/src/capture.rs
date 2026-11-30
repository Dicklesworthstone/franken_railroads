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
    meta.get("rowsUpdatedAt")
        .and_then(Value::as_i64)
        .filter(|time| *time >= 0)
}

fn soda_count(value: &Value) -> Option<u64> {
    let rows = value.as_array()?;
    if rows.len() != 1 {
        return None;
    }
    let fields = rows[0].as_object()?;
    if fields.len() != 1 {
        return None;
    }
    let count = fields.get("count")?;
    count.as_u64().or_else(|| count.as_str()?.parse().ok())
}

fn soda_disposition(
    dataset: &str,
    before_meta: &Value,
    after_meta: &Value,
    before_count: Option<u64>,
    after_count: Option<u64>,
    observed_rows: u64,
    has_header: bool,
) -> Disposition {
    let before = soda_rows_updated_at(before_meta);
    let after = soda_rows_updated_at(after_meta);
    let reason = if before_meta.get("id").and_then(Value::as_str) != Some(dataset)
        || after_meta.get("id").and_then(Value::as_str) != Some(dataset)
    {
        Some("metadata does not identify the inventoried dataset".to_string())
    } else if before.is_none() || after.is_none() {
        Some("metadata is missing a valid rowsUpdatedAt before or after export".to_string())
    } else if before != after {
        Some("dataset updated during export".to_string())
    } else if !has_header {
        Some("CSV export has no header".to_string())
    } else if before_count.is_none() || after_count.is_none() {
        Some("row count is missing or invalid before or after export".to_string())
    } else if before_count != after_count {
        Some(format!(
            "row count changed during export: before {before_count:?}, after {after_count:?}"
        ))
    } else if before_count != Some(observed_rows) {
        Some(format!(
            "observed {observed_rows} rows, metadata reports {before_count:?}"
        ))
    } else {
        None
    };
    match reason {
        Some(reason) => Disposition::Partial { reason },
        None => Disposition::Captured {
            pinned_cut: before.map(|time| format!("rowsUpdatedAt={time}")),
        },
    }
}

fn soda_urls(t: &Target, dataset: &str) -> (String, String, String) {
    let host = t.endpoint.trim_end_matches('/');
    (
        format!("{host}/api/views/{dataset}.json"),
        format!("{host}/resource/{dataset}.json?$select=count(*)"),
        // Full public SODA3 exports require no credentials.
        // https://support.socrata.com/hc/en-us/articles/43491231777047-Using-the-SODA3-API
        format!("{host}/api/v3/views/{dataset}/export.csv"),
    )
}

fn fetch_ok(ctx: &mut Ctx<'_>, url: &str) -> Result<Response, Outcome> {
    let r = ctx.get(url).map_err(|e| Outcome::Failed { reason: e })?;
    if r.status == 200 {
        Ok(r)
    } else {
        Err(not_ok(&r, url))
    }
}

// A full census of a large dataset needs the export timeout too.
fn soda_count_fetch(ctx: &mut Ctx<'_>, url: &str) -> Result<Response, Outcome> {
    ctx.report.http_requests += 1;
    match ctx.http.get_timeout(url, Some(EXPORT_TIMEOUT)) {
        Ok(response) if response.status == 200 => Ok(response),
        Ok(response) => Err(not_ok(&response, url)),
        Err(error) => {
            ctx.report.network_errors += 1;
            Err(Outcome::Failed { reason: error.0 })
        }
    }
}

fn soda(ctx: &mut Ctx<'_>, t: &Target, dataset: &str) -> Outcome {
    let (meta_url, count_url, export_url) = soda_urls(t, dataset);
    let meta1 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let count1 = match soda_count_fetch(ctx, &count_url) {
        Ok(r) => r,
        Err(o) => return o,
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
    let count2 = match soda_count_fetch(ctx, &count_url) {
        Ok(r) => r,
        Err(Outcome::Failed { reason }) => return left(reason),
        Err(o) => return o,
    };
    let meta2 = match fetch_ok(ctx, &meta_url) {
        Ok(r) => r,
        Err(Outcome::Failed { reason }) => return left(reason),
        Err(o) => return o,
    };
    let (m1, m2, c1, c2) = match (
        json_body(&meta1, "metadata before export"),
        json_body(&meta2, "metadata after export"),
        json_body(&count1, "row count before export"),
        json_body(&count2, "row count after export"),
    ) {
        (Ok(a), Ok(b), Ok(c), Ok(d)) => (a, b, c, d),
        (Err(e), _, _, _) | (_, Err(e), _, _) | (_, _, Err(e), _) | (_, _, _, Err(e)) => {
            return left(e);
        }
    };
    let metadata_rows = soda_count(&c1);
    let after_rows = soda_count(&c2);
    let csv = obs.finish();
    let observed_rows = csv.records;
    let (before, after) = (soda_rows_updated_at(&m1), soda_rows_updated_at(&m2));
    let disposition = soda_disposition(
        dataset,
        &m1,
        &m2,
        metadata_rows,
        after_rows,
        observed_rows,
        !csv.header.is_empty(),
    );
    if matches!(&disposition, Disposition::Partial { reason }
        if reason == "dataset updated during export")
    {
        ctx.report.retry_scheduled.push(t.target_id.clone());
    }
    got(Got {
        // Preserve the before/after metadata and census; the CSV stays on disk.
        blobs: vec![
            (meta1.body, "application/json".to_string()),
            (count1.body, "application/json".to_string()),
            (count2.body, "application/json".to_string()),
            (meta2.body, "application/json".to_string()),
        ],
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

fn ods_disposition(
    before: Option<&str>,
    after: Option<&str>,
    before_count: Option<u64>,
    after_count: Option<u64>,
    observed_rows: u64,
) -> Disposition {
    let reason = if before.is_none_or(|stamp| stamp.trim().is_empty())
        || after.is_none_or(|stamp| stamp.trim().is_empty())
    {
        Some("metadata is missing data_processed before or after export".to_string())
    } else if before != after {
        Some("dataset updated during export".to_string())
    } else if before_count.is_none() || after_count.is_none() {
        Some("metadata is missing records_count before or after export".to_string())
    } else if before_count != after_count {
        Some(format!(
            "row count changed during export: before {before_count:?}, after {after_count:?}"
        ))
    } else if before_count != Some(observed_rows) {
        Some(format!(
            "observed {observed_rows} rows, metadata reports {before_count:?}"
        ))
    } else {
        None
    };
    match reason {
        Some(reason) => Disposition::Partial { reason },
        None => Disposition::Captured {
            pinned_cut: before.map(|stamp| format!("data_processed={stamp}")),
        },
    }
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
    let ((before, metadata_rows), (after, after_rows)) = (ods_meta(&m1), ods_meta(&m2));
    let csv = obs.finish();
    let observed_rows = csv.records;
    let disposition = ods_disposition(
        before.as_deref(),
        after.as_deref(),
        metadata_rows,
        after_rows,
        observed_rows,
    );
    if matches!(&disposition, Disposition::Partial { reason }
        if reason == "dataset updated during export")
    {
        ctx.report.retry_scheduled.push(t.target_id.clone());
    }
    got(Got {
        blobs: vec![
            (meta1.body, "application/json".to_string()),
            (meta2.body, "application/json".to_string()),
        ],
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
        .pointer("/archivingInfo/supportsQueryWithHistoricMoment")
        .and_then(Value::as_bool)
        .or_else(|| {
            meta.get("supportsQueryWithHistoricMoment")
                .and_then(Value::as_bool)
        })
        .or_else(|| {
            meta.pointer("/advancedQueryCapabilities/supportsQueryWithHistoricMoment")
                .and_then(Value::as_bool)
        })
        .unwrap_or(false);
    let edit = meta
        .get("editingInfo")
        .and_then(|e| e.get("dataLastEditDate"))
        .and_then(Value::as_i64)
        .filter(|time| *time >= 0);
    let oid = meta
        .get("objectIdField")
        .and_then(Value::as_str)
        .filter(|field| !field.is_empty())
        .unwrap_or("OBJECTID")
        .to_string();
    (max, hm, edit, oid)
}

fn arcgis_response_problem(body: &Value, what: &str) -> Option<String> {
    if !body.is_object() {
        return Some(format!("{what} is not a JSON object"));
    }
    if let Some(error) = body.get("error").filter(|error| !error.is_null()) {
        return Some(format!("{what} contains an ArcGIS service error: {error}"));
    }
    match body.get("exceededTransferLimit") {
        None | Some(Value::Bool(false)) => None,
        Some(Value::Bool(true)) => Some(format!("{what} exceeded the transfer limit")),
        Some(_) => Some(format!("{what} has an invalid exceededTransferLimit flag")),
    }
}

fn arcgis_object_ids(body: &Value) -> Result<Vec<i64>, String> {
    if let Some(reason) = arcgis_response_problem(body, "object ID response") {
        return Err(reason);
    }
    let values = body
        .get("objectIds")
        .and_then(Value::as_array)
        .ok_or_else(|| "object ID response is missing an objectIds array".to_string())?;
    let mut ids: Vec<i64> = values
        .iter()
        .map(Value::as_i64)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| "objectIds contains a non-integer ID".to_string())?;
    ids.sort_unstable();
    let total = ids.len();
    ids.dedup();
    if total != ids.len() {
        return Err(format!(
            "{} duplicate object IDs in the ID list",
            total - ids.len()
        ));
    }
    Ok(ids)
}

fn arcgis_query(layer: &str, query: &str, historic_moment: Option<i64>) -> String {
    let mut url = format!("{layer}/query?{query}");
    if let Some(cut) = historic_moment {
        url.push_str(&format!("&historicMoment={cut}"));
    }
    url
}

fn arcgis_chunk_problem(body: &Value, part: &[i64], oid_field: &str) -> Option<String> {
    let first = part.first().copied().unwrap_or_default();
    let prefix = format!("chunk starting at ID {first}");
    if let Some(reason) = arcgis_response_problem(body, &prefix) {
        return Some(reason);
    }
    let Some(features) = body.get("features").and_then(Value::as_array) else {
        return Some(format!("{prefix}: missing features array"));
    };
    let Some(got): Option<Vec<i64>> = features
        .iter()
        .map(|feature| feature.get("attributes")?.get(oid_field)?.as_i64())
        .collect()
    else {
        return Some(format!(
            "{prefix}: feature is missing an integer {oid_field}"
        ));
    };
    let got_set: BTreeSet<i64> = got.iter().copied().collect();
    let want: BTreeSet<i64> = part.iter().copied().collect();
    if got.len() != part.len() || got_set != want {
        let missing = want.difference(&got_set).count();
        let extra = got_set.difference(&want).count();
        let dups = got.len() - got_set.len();
        return Some(format!(
            "{prefix}: {missing} missing, {extra} unexpected, {dups} duplicated"
        ));
    }
    None
}

fn arcgis_disposition(
    problem: Option<String>,
    edit_before: Option<i64>,
    edit_after: Option<i64>,
    historic: bool,
    cut: i64,
) -> Disposition {
    if let Some(reason) = problem {
        Disposition::Partial { reason }
    } else if edit_before.is_none() || edit_after.is_none() {
        Disposition::Partial {
            reason: "layer metadata is missing dataLastEditDate before or after the read"
                .to_string(),
        }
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
    }
}

fn arcgis(ctx: &mut Ctx<'_>, t: &Target, page_size: u32) -> Outcome {
    let cut = (ctx.now)();
    let outcome = arcgis_with_fetch(t, page_size, cut, &mut |url| {
        let response = ctx.get(url).map_err(|reason| Outcome::Failed { reason })?;
        if response.status == 200 {
            Ok(response)
        } else {
            Err(not_ok(&response, url))
        }
    });
    // A mixed-release read is not admitted, and the layer is read again.
    if let Outcome::Got(g) = &outcome
        && let Upstream::ArcGis {
            data_last_edit_before: Some(before),
            data_last_edit_after: Some(after),
            ..
        } = &g.upstream
        && before != after
    {
        ctx.report.retry_scheduled.push(t.target_id.clone());
    }
    outcome
}

fn arcgis_with_fetch(
    t: &Target,
    page_size: u32,
    cut: i64,
    fetch: &mut impl FnMut(&str) -> Result<Response, Outcome>,
) -> Outcome {
    let layer = t.endpoint.trim_end_matches('/');
    let meta_url = format!("{layer}?f=json");
    let meta1 = match fetch(&meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let m1 = match json_body(&meta1, "layer metadata") {
        Ok(meta) => meta,
        Err(reason) => return Outcome::Failed { reason },
    };
    let (max, historic, edit_before, oid_field) = arcgis_meta(&m1);
    let historic_moment = historic.then_some(cut);
    // The ID universe must be enumerated at the same cut as every chunk.
    let ids_resp = match fetch(&arcgis_query(
        layer,
        "where=1%3D1&returnIdsOnly=true&f=json",
        historic_moment,
    )) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let ids_json = match json_body(&ids_resp, "object IDs") {
        Ok(ids) => ids,
        Err(reason) => return Outcome::Failed { reason },
    };
    let oid_field = ids_json
        .get("objectIdFieldName")
        .and_then(Value::as_str)
        .filter(|field| !field.is_empty())
        .map_or(oid_field, str::to_string);
    let mut problem = arcgis_response_problem(&m1, "layer metadata before the read");
    if max.is_none_or(|limit| limit == 0) {
        problem.get_or_insert_with(|| {
            "layer metadata is missing a positive maxRecordCount".to_string()
        });
    }
    let ids = match arcgis_object_ids(&ids_json) {
        Ok(ids) => ids,
        Err(reason) => {
            problem.get_or_insert(reason);
            Vec::new()
        }
    };
    let chunk = usize::try_from(
        max.map_or(u64::from(page_size), |m| m.min(u64::from(page_size)))
            .clamp(1, 2000),
    )
    .unwrap_or(1);
    let mut blobs = vec![
        (meta1.body, "application/json".to_string()),
        (ids_resp.body, "application/json".to_string()),
    ];
    // Each chunk asks for the OBJECTID range spanning the next `chunk` sorted
    // IDs: ArcGIS Online answered HTTP 400 to a GET listing 2,000 object IDs
    // on the first live NARN read (2026-11-30, 40f294d). The exact-set check
    // still compares the returned features with the IDs the range must hold.
    for part in ids.chunks(chunk) {
        let (lo, hi) = (part[0], part[part.len() - 1]);
        let url = arcgis_query(
            layer,
            &format!(
                "where={oid_field}%3E%3D{lo}%20AND%20{oid_field}%3C%3D{hi}&outFields=*&orderByFields={oid_field}&f=json"
            ),
            historic_moment,
        );
        let response = match fetch(&url) {
            Ok(r) => r,
            Err(o) => return o,
        };
        let body = match json_body(&response, "feature chunk") {
            Ok(body) => body,
            Err(reason) => return Outcome::Failed { reason },
        };
        if problem.is_none() {
            problem = arcgis_chunk_problem(&body, part, &oid_field);
        }
        blobs.push((response.body, "application/json".to_string()));
    }
    let meta2 = match fetch(&meta_url) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let edit_after = match json_body(&meta2, "layer metadata after the read") {
        Ok(meta) => {
            if problem.is_none() {
                problem = arcgis_response_problem(&meta, "layer metadata after the read");
            }
            arcgis_meta(&meta).2
        }
        Err(reason) => {
            problem.get_or_insert(reason);
            None
        }
    };
    blobs.push((meta2.body, "application/json".to_string()));
    let disposition = arcgis_disposition(problem, edit_before, edit_after, historic, cut);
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

/// `manifest replicate`: every manifest blob copied (or found) in a second
/// root on another device, each copy re-hashed before it counts.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ReplicateReport {
    pub rows: usize,
    pub blobs_total: usize,
    pub blobs_replicated: usize,
    pub failures: Vec<String>,
    pub exit: u8,
}

/// Copy every blob the manifest names from `store_root` to `to`, which must
/// be an independent device. Existing copies are re-hashed, never replaced;
/// a primary blob that no longer re-hashes is reported and not copied.
pub fn replicate(manifest_path: &Path, store_root: &Path, to: &Path) -> ReplicateReport {
    let mut v = ReplicateReport::default();
    let rows = match manifest::read_rows(manifest_path) {
        Ok(r) => r,
        Err(e) => {
            v.failures.push(e.to_string());
            v.exit = EXIT_INTEGRITY;
            return v;
        }
    };
    v.rows = rows.len();
    match store::distinct_roots(store_root, to) {
        Ok(true) => {}
        Ok(false) => {
            v.failures.push(format!(
                "{} is not an independent device from {}",
                to.display(),
                store_root.display()
            ));
            v.exit = EXIT_USAGE;
            return v;
        }
        Err(e) => {
            v.failures.push(format!("archive roots: {e}"));
            v.exit = EXIT_IO;
            return v;
        }
    }
    let mut seen = BTreeSet::new();
    for r in &rows {
        for b in &r.blobs {
            if !seen.insert(b.sha256.as_str()) {
                continue;
            }
            v.blobs_total += 1;
            let done = store::copy_blob(store_root, to, &b.sha256)
                .and_then(|()| store::rehash(to, &b.sha256));
            match done {
                Ok(true) => v.blobs_replicated += 1,
                Ok(false) => v.failures.push(format!(
                    "{}: copy of {} does not re-hash",
                    r.target_id, b.sha256
                )),
                Err(e) => v
                    .failures
                    .push(format!("{}: blob {}: {e}", r.target_id, b.sha256)),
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
    // A second copy on the primary's own device is not independent custody.
    if let (Some(primary), Some(copy)) = (store_root, second) {
        match store::verify_distinct_roots(primary, copy) {
            Ok(true) => {}
            Ok(false) => v.failures.push(format!(
                "second copy {} is not an independent device from {}",
                copy.display(),
                primary.display()
            )),
            Err(e) => v.failures.push(format!("archive roots: {e}")),
        }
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

#[cfg(test)]
mod adapter_integrity_tests {
    use super::*;
    use serde_json::json;
    use std::collections::VecDeque;

    fn target(method: AccessMode) -> Target {
        Target {
            target_id: "adapter-fixture".to_string(),
            src: "SRC-NA-001".to_string(),
            class: crate::appj::TargetClass::SameWeekLowerUrgency,
            role: crate::inventory::Role::Data,
            expected_title: "offline adapter fixture".to_string(),
            endpoint: "https://fixture.invalid/layer".to_string(),
            method,
            expected_support: "fixture only".to_string(),
            listing_evidence: "offline fixture".to_string(),
            known_gap: None,
            revision_of: None,
            publisher_note: None,
            provisional: false,
        }
    }

    fn response(bytes: Vec<u8>) -> Response {
        Response {
            status: 200,
            last_modified: None,
            etag: None,
            content_type: None,
            location: None,
            body: bytes,
        }
    }

    fn json_response(value: Value) -> Response {
        response(serde_json::to_vec(&value).unwrap())
    }

    fn metadata(historic: bool) -> Value {
        json!({
            "maxRecordCount": 2,
            "objectIdField": "OBJECTID",
            "archivingInfo": {"supportsQueryWithHistoricMoment": historic},
            "editingInfo": {"dataLastEditDate": 100}
        })
    }

    fn features(ids: &[i64]) -> Value {
        json!({"features": ids.iter()
            .map(|id| json!({"attributes": {"OBJECTID": id}}))
            .collect::<Vec<_>>()})
    }

    fn arcgis_case(
        before: Value,
        ids: Value,
        chunks: Vec<Value>,
        after: Value,
    ) -> (Got, Vec<String>) {
        let mut responses = VecDeque::from([json_response(before), json_response(ids)]);
        responses.extend(chunks.into_iter().map(json_response));
        responses.push_back(json_response(after));
        let mut seen = Vec::new();
        let outcome = arcgis_with_fetch(
            &target(AccessMode::ArcGisRest { page_size: 2 }),
            2,
            1_796_000_000_000,
            &mut |url| {
                seen.push(url.to_string());
                Ok(responses
                    .pop_front()
                    .expect("adapter made an undeclared request"))
            },
        );
        assert!(
            responses.is_empty(),
            "adapter must consume the declared protocol"
        );
        let Outcome::Got(got) = outcome else {
            panic!("fixture should yield a complete or partial acquisition");
        };
        (*got, seen)
    }

    fn assert_partial(disposition: &Disposition, context: &str) {
        assert!(
            matches!(disposition, Disposition::Partial { .. }),
            "{context} must not claim complete capture: {disposition:?}"
        );
    }

    #[test]
    fn arcgis_historic_enumeration_and_chunks_share_documented_cut() {
        for historic in [false, true] {
            let (got, requests) = arcgis_case(
                metadata(historic),
                json!({"objectIdFieldName": "OBJECTID", "objectIds": [1, 2, 3]}),
                vec![features(&[1, 2]), features(&[3])],
                metadata(historic),
            );
            assert_eq!(
                got.blobs.len(),
                5,
                "both metadata snapshots, IDs and two chunks are retained"
            );
            assert_eq!(
                serde_json::from_slice::<Value>(&got.blobs.last().unwrap().0).unwrap(),
                metadata(historic),
                "the post-acquisition metadata must survive as raw provenance"
            );
            let queries: Vec<_> = requests
                .iter()
                .filter(|url| url.contains("/query?"))
                .collect();
            assert_eq!(queries.len(), 3, "one enumeration and two bounded chunks");
            assert!(queries[0].contains("returnIdsOnly=true"));
            for url in queries {
                assert_eq!(
                    url.ends_with("&historicMoment=1796000000000"),
                    historic,
                    "every query must share the declared cut: {url}"
                );
            }
            if historic {
                assert_eq!(
                    got.disposition,
                    Disposition::Captured {
                        pinned_cut: Some("historicMoment=1796000000000".to_string()),
                    }
                );
            } else {
                assert_eq!(got.disposition, Disposition::CapturedUnpinned);
            }
        }
        eprintln!(
            "checked documented archivingInfo and identical cut on ID enumeration and every chunk"
        );
    }

    #[test]
    fn arcgis_rejects_missing_invalid_and_duplicate_object_ids() {
        for ids in [
            json!({}),
            json!({"objectIds": null}),
            json!({"objectIds": "1,2"}),
            json!({"objectIds": [1, "2"]}),
            json!({"objectIds": [1, 2.5]}),
            json!({"objectIds": [1, 1]}),
        ] {
            let (got, requests) =
                arcgis_case(metadata(false), ids.clone(), Vec::new(), metadata(false));
            assert_partial(&got.disposition, &format!("ID payload {ids}"));
            assert_eq!(
                requests.len(),
                3,
                "invalid ID universe must not produce feature queries"
            );
        }
        let (empty, _) = arcgis_case(
            metadata(false),
            json!({"objectIds": []}),
            Vec::new(),
            metadata(false),
        );
        assert_eq!(
            empty.disposition,
            Disposition::CapturedUnpinned,
            "an explicitly empty valid layer differs from an absent ID list"
        );
        eprintln!(
            "missing, malformed, fractional and duplicate IDs refused; explicit empty layer accepted"
        );
    }

    #[test]
    fn arcgis_service_errors_and_transfer_limits_are_partial() {
        for ids in [
            json!({"error": {"code": 400, "message": "query failed"}}),
            json!({"objectIds": [], "exceededTransferLimit": true}),
            json!({"objectIds": [], "exceededTransferLimit": "true"}),
        ] {
            let (got, _) = arcgis_case(metadata(false), ids.clone(), Vec::new(), metadata(false));
            assert_partial(&got.disposition, &format!("ID response {ids}"));
        }
        for chunk in [
            json!({"error": {"code": 400, "message": "query failed"}}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}], "exceededTransferLimit": true}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}], "exceededTransferLimit": "true"}),
        ] {
            let (got, _) = arcgis_case(
                metadata(false),
                json!({"objectIds": [1]}),
                vec![chunk.clone()],
                metadata(false),
            );
            assert_partial(&got.disposition, &format!("chunk response {chunk}"));
        }
        eprintln!(
            "HTTP-200 service errors and transfer-limit flags never count as complete layers"
        );
    }

    #[test]
    fn arcgis_requires_edit_times_before_and_after_even_for_historic_queries() {
        for historic in [false, true] {
            for missing in [0, 1, 2] {
                let mut before = metadata(historic);
                let mut after = metadata(historic);
                if missing != 1 {
                    before["editingInfo"] = json!({});
                }
                if missing != 0 {
                    after["editingInfo"] = json!({});
                }
                let (got, _) = arcgis_case(
                    before,
                    json!({"objectIds": [1]}),
                    vec![features(&[1])],
                    after,
                );
                assert_partial(&got.disposition, "missing dataLastEditDate");
            }
        }
        for invalid in [json!("100"), json!(-1), json!(1.5)] {
            let mut meta = metadata(false);
            meta["editingInfo"]["dataLastEditDate"] = invalid;
            let (got, _) = arcgis_case(meta.clone(), json!({"objectIds": []}), Vec::new(), meta);
            assert_partial(&got.disposition, "invalid dataLastEditDate");
        }
        eprintln!(
            "both actual nonnegative millisecond edit times required; missing equals missing cannot pass"
        );
    }

    #[test]
    fn arcgis_feature_identity_check_does_not_filter_malformed_features() {
        for body in [
            json!({}),
            json!({"features": null}),
            json!({"features": [{"attributes": {"OBJECTID": 1}}, {}]}),
            json!({"features": [{"attributes": {"OBJECTID": "1"}}]}),
            features(&[1, 1]),
            features(&[1, 2]),
            features(&[]),
        ] {
            let problem = arcgis_chunk_problem(&body, &[1], "OBJECTID");
            assert!(
                problem.is_some(),
                "malformed or non-exact feature set must fail: {body}"
            );
        }
        assert!(arcgis_chunk_problem(&features(&[1]), &[1], "OBJECTID").is_none());
        eprintln!("checked all features, including malformed extras, duplicates and missing IDs");
    }

    #[test]
    fn arcgis_requires_a_declared_positive_record_limit() {
        for limit in [
            None,
            Some(json!(null)),
            Some(json!(0)),
            Some(json!(-1)),
            Some(json!("2")),
        ] {
            let mut before = metadata(false);
            if let Some(limit) = limit {
                before["maxRecordCount"] = limit;
            } else {
                before.as_object_mut().unwrap().remove("maxRecordCount");
            }
            let (got, _) = arcgis_case(
                before,
                json!({"objectIds": [1]}),
                vec![features(&[1])],
                metadata(false),
            );
            assert_partial(
                &got.disposition,
                "missing or invalid publisher record limit",
            );
        }
        eprintln!(
            "missing, zero, negative and nonnumeric publisher record limits cannot certify bounded capture"
        );
    }

    fn soda_integrity_case(
        before: Value,
        before_count: Value,
        bytes: &[u8],
        after_count: Value,
        after: Value,
    ) -> (Disposition, observe::CsvObservation) {
        let mut observer = observe::CsvObserver::default();
        for chunk in bytes.chunks(3) {
            observer.feed(chunk);
        }
        let csv = observer.finish();
        let disposition = soda_disposition(
            "ds1",
            &before,
            &after,
            soda_count(&before_count),
            soda_count(&after_count),
            csv.records,
            !csv.header.is_empty(),
        );
        (disposition, csv)
    }

    #[test]
    fn soda_requires_real_version_metadata_and_dataset_identity() {
        let valid = json!({"id": "ds1", "rowsUpdatedAt": 100});
        for invalid in [
            json!({"id": "ds1"}),
            json!({"id": "ds1", "rowsUpdatedAt": null}),
            json!({"id": "ds1", "rowsUpdatedAt": "100"}),
            json!({"id": "ds1", "rowsUpdatedAt": -1}),
            json!({"id": "wrong", "rowsUpdatedAt": 100}),
            json!({"rowsUpdatedAt": 100}),
        ] {
            for (before, after) in [
                (invalid.clone(), valid.clone()),
                (valid.clone(), invalid.clone()),
                (invalid.clone(), invalid.clone()),
            ] {
                let (disposition, _) = soda_integrity_case(
                    before,
                    json!([{"count": "1"}]),
                    b"week\n2026-11-30\n",
                    json!([{"count": "1"}]),
                    after,
                );
                assert_partial(&disposition, "missing/invalid version or dataset metadata");
            }
        }
        eprintln!(
            "Socrata cannot call missing, malformed or wrong-dataset version metadata a stable cut"
        );
    }

    #[test]
    fn soda_checks_counts_on_both_sides_of_the_export() {
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        for (before, after) in [(1, 2), (2, 1), (2, 2)] {
            let (disposition, _) = soda_integrity_case(
                metadata.clone(),
                json!([{"count": before}]),
                b"week\n2026-11-30\n",
                json!([{"count": after}]),
                metadata.clone(),
            );
            assert_partial(
                &disposition,
                "changed census or census mismatch with streamed rows",
            );
        }
        let (valid, _) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "1"}]),
            b"week\n2026-11-30\n",
            json!([{"count": "1"}]),
            metadata,
        );
        assert!(matches!(valid, Disposition::Captured { .. }));
        eprintln!(
            "both census snapshots must agree with the streaming row count at a stable version"
        );
    }

    #[test]
    fn soda_rejects_missing_or_ambiguous_counts_and_headerless_exports() {
        for invalid in [
            json!([]),
            json!([{}]),
            json!([{"unexpected": "0"}]),
            json!([{"count": "0"}, {"count": "0"}]),
            json!([{"count": "0", "unexpected": "1"}]),
            json!([{"count": -1}]),
            json!([{"count": 1.5}]),
        ] {
            assert_eq!(soda_count(&invalid), None, "invalid census: {invalid}");
            let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
            let (disposition, _) = soda_integrity_case(
                metadata.clone(),
                json!([{"count": "0"}]),
                b"week\n",
                invalid,
                metadata,
            );
            assert_partial(&disposition, "invalid post-export census");
        }
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        let (disposition, _) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "0"}]),
            b"",
            json!([{"count": "0"}]),
            metadata,
        );
        assert_partial(&disposition, "headerless export");
        eprintln!(
            "invalid/ambiguous census responses and an empty body cannot pass as zero-row exports"
        );
    }

    #[test]
    fn soda_valid_cut_retains_observations_and_mutation_is_partial() {
        let metadata = json!({"id": "ds1", "rowsUpdatedAt": 100});
        let (valid, observed) = soda_integrity_case(
            metadata.clone(),
            json!([{"count": "1"}]),
            b"week,comment\n2026-11-30,\"line one\nline two\"\n",
            json!([{"count": 1}]),
            metadata.clone(),
        );
        assert_eq!(
            valid,
            Disposition::Captured {
                pinned_cut: Some("rowsUpdatedAt=100".to_string()),
            }
        );
        assert_eq!(
            observed.header,
            vec!["week".to_string(), "comment".to_string()]
        );
        assert_eq!(
            observed.coverage.as_deref(),
            Some("2026-11-30..2026-11-30 (week)")
        );
        let (moving, _) = soda_integrity_case(
            metadata,
            json!([{"count": "1"}]),
            b"week\n2026-11-30\n",
            json!([{"count": "1"}]),
            json!({"id": "ds1", "rowsUpdatedAt": 101}),
        );
        assert_eq!(
            moving,
            Disposition::Partial {
                reason: "dataset updated during export".to_string(),
            }
        );
        eprintln!(
            "stable chunk-fed multiline CSV preserves schema/coverage; moved version remains Partial"
        );
    }

    #[test]
    fn soda_public_export_url_and_403_manual_disposition() {
        let mut t = target(AccessMode::Soda {
            dataset: "ds1".to_string(),
        });
        t.endpoint = "https://fixture.invalid/".to_string();
        let (metadata, count, export) = soda_urls(&t, "ds1");
        assert_eq!(metadata, "https://fixture.invalid/api/views/ds1.json");
        assert_eq!(
            count,
            "https://fixture.invalid/resource/ds1.json?$select=count(*)"
        );
        assert_eq!(
            export,
            "https://fixture.invalid/api/v3/views/ds1/export.csv"
        );
        let mut forbidden = response(b"forbidden".to_vec());
        forbidden.status = 403;
        assert!(matches!(
            not_ok(&forbidden, &export),
            Outcome::AwaitingManual(_)
        ));
        eprintln!(
            "SODA3 full public export path and HTTP-403 manual disposition checked without network"
        );
    }

    #[test]
    fn ods_requires_before_after_versions_and_counts() {
        let stamp = "2026-11-20T01:00:38+00:00";
        for (before, after, first, last) in [
            (None, None, Some(1), Some(1)),
            (Some(stamp), None, Some(1), Some(1)),
            (None, Some(stamp), Some(1), Some(1)),
            (Some(""), Some(""), Some(1), Some(1)),
            (Some(stamp), Some(stamp), None, Some(1)),
            (Some(stamp), Some(stamp), Some(1), None),
            (Some(stamp), Some(stamp), Some(1), Some(2)),
            (Some(stamp), Some(stamp), Some(2), Some(2)),
            (
                Some(stamp),
                Some("2026-11-20T01:01:38+00:00"),
                Some(1),
                Some(1),
            ),
        ] {
            assert_partial(
                &ods_disposition(before, after, first, last, 1),
                "Opendatasoft missing/changing version or census",
            );
        }
        assert_eq!(
            ods_disposition(Some(stamp), Some(stamp), Some(1), Some(1), 1),
            Disposition::Captured {
                pinned_cut: Some(format!("data_processed={stamp}"))
            },
        );
        eprintln!(
            "ODS requires two actual version stamps and matching before/after/observed counts"
        );
    }
}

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
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use crate::fetch::{CLIENT, Response, Streamed, Transport};
use crate::inventory::{AccessMode, Inventory, Target};
use crate::manifest::{
    self, BlobRef, Disposition, ManifestError, Retrieval, Row, SecondCopy, Upstream,
};
use crate::observe;
use crate::store::{self, Put};

mod acquisition;
mod portal;
use acquisition::{arcgis, soda};
use portal::portal_ods;

/// Opendatasoft explore dataset path registered by the portal probe.
pub const ODS_DATASETS: &str = "/api/explore/v2.1/catalog/datasets/";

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
    /// Selected placeholders skipped because a `Superseded` row resolves them.
    pub superseded: usize,
    pub http_requests: usize,
    pub network_errors: usize,
    pub awaiting_manual: Vec<Note>,
    pub failed_attempts: Vec<Note>,
    pub refused: Vec<Note>,
    pub retry_scheduled: Vec<String>,
    pub retries_attempted: usize,
    pub retries_recovered: Vec<String>,
    pub manifest_head: Option<String>,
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
    pub storage_full: bool,
    pub exit: u8,
}

/// The bytes and metadata of one successful acquisition, before storage.
pub(crate) struct Staged {
    pub(crate) path: PathBuf,
    pub(crate) sha256: String,
    pub(crate) bytes: u64,
    pub(crate) media: String,
}

pub(super) const EXPORT_TIMEOUT: Duration = Duration::from_secs(6 * 3600);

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
    http: &'a dyn Transport,
    out: &'a Path,
    report: &'a mut Report,
    now: &'a dyn Fn() -> i64,
    manual_refusal: Option<String>,
    delay: Duration,
    last_request: Option<Instant>,
}

impl Ctx<'_> {
    fn before_request(&mut self) {
        if let Some(last) = self.last_request {
            let wait = self.delay.saturating_sub(last.elapsed());
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
        }
        self.last_request = Some(Instant::now());
        self.report.http_requests += 1;
    }

    fn get(&mut self, url: &str) -> Result<Response, String> {
        self.get_timeout(url, None)
    }

    fn get_timeout(&mut self, url: &str, timeout: Option<Duration>) -> Result<Response, String> {
        self.before_request();
        let response = self.http.get_timeout(url, timeout).map_err(|e| {
            self.report.network_errors += 1;
            e.0
        })?;
        if response.status == 403 {
            self.manual_refusal = Some(format!("HTTP 403 at {url}"));
        }
        if response.body_error.is_some() {
            self.report.network_errors += 1;
        }
        Ok(response)
    }

    fn get_to_file(
        &mut self,
        url: &str,
        dest: &Path,
        timeout: Duration,
        sink: &mut dyn FnMut(&[u8]),
    ) -> Result<Streamed, String> {
        self.before_request();
        let response = self
            .http
            .get_to_file(url, dest, timeout, sink)
            .map_err(|e| {
                self.report.network_errors += 1;
                e.0
            })?;
        let (status, body_error, storage_error) = match &response {
            Streamed::File(file) => (file.status, file.body_error.as_ref(), file.storage_error),
            Streamed::Status(response) => (response.status, response.body_error.as_ref(), None),
        };
        if status == 403 {
            self.manual_refusal = Some(format!("HTTP 403 at {url}"));
        }
        if let Some(kind) = storage_error {
            self.report.storage_full |= kind == std::io::ErrorKind::StorageFull;
            self.report.io_errors.push(format!(
                "streaming {url}: {kind:?}: {}",
                body_error.map_or("storage failure", String::as_str)
            ));
        } else if body_error.is_some() {
            self.report.network_errors += 1;
        }
        Ok(response)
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
        .map(|l| format!(" (Location: {})", crate::fetch::recordable_location(l)))
        .unwrap_or_default();
    Outcome::Failed {
        reason: format!("HTTP {} at {url}{loc}", r.status),
    }
}

/// Targets whose public endpoint reaches its file only through redirects
/// (BD-0009.3): the NARN data-dictionary DOIs answer 302 to an ArcGIS item's
/// data URL, which answers 302 to signed, expiring storage. Only these follow
/// their chain; for every other target a redirect stays a failure, since it
/// would leave the inventoried endpoint.
pub const REDIRECT_TARGETS: [&str; 4] = [
    "na001-dictionary",
    "na001-dictionary-item",
    "na002-dictionary-item",
    "na002-dictionary-licence",
];

/// Most redirects followed from one endpoint.
pub const MAX_HOPS: usize = 3;

fn scheme(url: &str) -> Option<String> {
    url.split_once("://").map(|(s, _)| s.to_ascii_lowercase())
}

/// A redirect target as it may be recorded: credentials, query and fragment
/// dropped.
fn recordable_hop(url: &str) -> String {
    let bare = match url.split_once("://") {
        Some((s, rest)) => {
            let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
            let host = rest[..end].rsplit('@').next().unwrap_or("");
            format!("{s}://{host}{}", &rest[end..])
        }
        None => url.to_string(),
    };
    crate::fetch::recordable_location(&bare)
}

/// GET `t`'s endpoint and, for a [`REDIRECT_TARGETS`] entry, follow its
/// redirect chain. Each hop must be an absolute URL with the endpoint's
/// scheme and no credentials. Returns the final response, the hops as
/// recorded (`<status> <target>`, query omitted) and the final URL as it may
/// be recorded. A hop's URL appears in an error or a 403 note only with its
/// query omitted.
fn get_following(
    ctx: &mut Ctx<'_>,
    t: &Target,
) -> Result<(Response, Vec<String>, String), Outcome> {
    let follow = REDIRECT_TARGETS.contains(&t.target_id.as_str());
    let (mut url, mut via) = (t.endpoint.clone(), Vec::new());
    loop {
        let shown = if via.is_empty() {
            url.clone()
        } else {
            recordable_hop(&url)
        };
        let r = match ctx.get(&url) {
            Ok(r) => r,
            Err(e) => {
                return Err(Outcome::Failed {
                    reason: e.replace(&url, &shown),
                });
            }
        };
        if let Some(m) = ctx.manual_refusal.as_mut() {
            *m = m.replace(&url, &shown);
        }
        let next = match (&r.location, r.status) {
            (Some(l), 301 | 302 | 303 | 307 | 308) if follow => l.clone(),
            _ => return Ok((r, via, shown)),
        };
        let target = recordable_hop(&next);
        let credentials = next.split_once("://").is_some_and(|(_, rest)| {
            rest.split(['/', '?', '#'])
                .next()
                .unwrap_or("")
                .contains('@')
        });
        if via.len() == MAX_HOPS || scheme(&next) != scheme(&t.endpoint) || credentials {
            return Err(Outcome::Failed {
                reason: format!(
                    "HTTP {} at {shown}: redirect to {target} not followed (at most {MAX_HOPS} hops, to an absolute \
                     URL with the endpoint's scheme and no credentials)",
                    r.status
                ),
            });
        }
        via.push(format!("{} {target}", r.status));
        url = next;
    }
}

fn http_file(ctx: &mut Ctx<'_>, t: &Target, portal: bool) -> Outcome {
    let (r, via, shown) = match get_following(ctx, t) {
        Ok(x) => x,
        Err(o) => return o,
    };
    if r.status != 200 && (r.body_error.is_none() || r.body.is_empty()) {
        return not_ok(&r, &shown);
    }
    if r.body.is_empty()
        && let Some(reason) = r.body_error.clone()
    {
        return Outcome::Failed { reason };
    }
    let body_error = r.body_error.clone();
    let name = t.endpoint.split(['?', '#']).next().unwrap_or_default();
    let media = media_type(name, r.content_type.as_deref());
    let (schema_observed, observed_coverage) = observe_blob(name, &media, &r.body);
    got(Got {
        staged: Vec::new(),
        blobs: vec![(r.body, media)],
        retrieval: if via.is_empty() {
            Retrieval::Automated {
                client: CLIENT.to_string(),
                http_status: r.status,
            }
        } else {
            Retrieval::Redirected {
                client: CLIENT.to_string(),
                http_status: r.status,
                via,
            }
        },
        retrieved_at: (ctx.now)(),
        upstream: Upstream::Http {
            last_modified: r.last_modified,
            etag: r.etag,
        },
        disposition: if let Some(reason) = body_error {
            Disposition::Partial { reason }
        } else if portal {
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
                report.manifest_head = Some(head.clone());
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
    if inv.inventory.schema != crate::inventory::SCHEMA {
        report.refused.push(Note {
            target_id: String::new(),
            reason: "unsupported inventory schema".into(),
        });
        return Err(EXIT_REFUSED);
    }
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
        if !safe_component(&t.target_id) || !safe_component(&t.src) {
            report.refused.push(Note {
                target_id: t.target_id.clone(),
                reason: "target and source IDs must be safe file-name components".into(),
            });
        }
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
pub fn run(inv: &Inventory, opt: &Options, http: &dyn Transport, now: &dyn Fn() -> i64) -> Report {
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
    http: &dyn Transport,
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
    // Preserve selection preflight: refused targets do not prepare archive roots.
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
                        "the second copy must be on an independent volume (not the primary device or an alias)"
                            .to_string(),
                });
                return EXIT_USAGE;
            }
            Err(e) => return store_error(report, "", "archive roots", e),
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
    report.manifest_head = Some(head.clone());

    if opt.dry_run {
        let planned: Vec<Row> = selected
            .iter()
            .map(|t| base_row(t, &inv.inventory.digest, opt.listed_titles.get(&t.endpoint)))
            .collect();
        return match manifest::append_batch(&opt.manifest, &head, &planned) {
            Ok(head) => {
                report.manifest_head = Some(head);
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
    let mut superseded: BTreeSet<&str> = BTreeSet::new();
    for r in &existing {
        match r.disposition {
            Disposition::Captured { .. } | Disposition::CapturedUnpinned => {
                last_capture.insert(r.target_id.as_str(), r);
            }
            Disposition::Lost { .. } => {
                lost.insert(r.target_id.as_str());
            }
            Disposition::Superseded { .. } => {
                superseded.insert(r.target_id.as_str());
            }
            _ => {}
        }
    }
    let second = opt.second_copy.clone().expect("checked above");
    let mut blocked = match manual_blocks(&opt.inbox, inv) {
        Ok(blocked) => blocked,
        Err(e) => {
            report
                .integrity_failures
                .push(format!("manual request evidence: {e}"));
            return EXIT_INTEGRITY;
        }
    };
    // A retained refusal also remains authoritative if its separate request
    // note could not be published or was subsequently moved. The inventory's
    // original target supplies the dataset key used by any endpoint aliases.
    for row in &existing {
        if matches!(
            &row.retrieval,
            Some(Retrieval::Automated {
                http_status: 403,
                ..
            })
        ) && let Some(target) = inv
            .target
            .iter()
            .find(|t| t.target_id == row.target_id && t.endpoint == row.endpoint)
        {
            blocked.entry(acquisition_key(target)).or_insert_with(|| {
                format!(
                    "HTTP 403 retained in acquisition {}",
                    manifest::row_hash(row)
                )
            });
        }
    }
    let mut ctx = Ctx {
        http,
        out: &opt.out,
        report,
        now,
        manual_refusal: None,
        delay: opt.delay,
        last_request: None,
    };
    let mut worst = EXIT_OK;

    let total = selected.len();
    let mut consecutive = 0usize;
    'targets: for (i, t) in selected.into_iter().enumerate() {
        if opt.max_consecutive_failures > 0 && consecutive >= opt.max_consecutive_failures {
            ctx.report.stopped_early = Some(format!(
                "{consecutive} consecutive HTTP failures; stopped so as not to keep requesting from a refusing server"
            ));
            ctx.report.not_attempted = total - i;
            break;
        }
        if lost.contains(t.target_id.as_str()) && !drop_dir(&opt.inbox, t).is_dir() {
            continue;
        }
        // A resolved placeholder has nothing of its own to fetch, even with
        // --recapture: its resolving targets carry the bytes.
        if superseded.contains(t.target_id.as_str()) {
            ctx.report.superseded += 1;
            continue;
        }
        let previous = last_capture.get(t.target_id.as_str()).copied();
        if previous.is_some() && !opt.recapture {
            ctx.report.already_captured += 1;
            continue;
        }
        let key = acquisition_key(t);
        let mut attempt = 0;
        loop {
            ctx.manual_refusal = None;
            let retry_before = ctx.report.retry_scheduled.len();
            let network_before = ctx.report.network_errors;
            let drop = drop_dir(&opt.inbox, t);
            let outcome = if drop.is_dir() {
                let mut outcome = manual(&drop);
                if (matches!(
                    t.method,
                    AccessMode::Soda { .. } | AccessMode::ArcGisRest { .. }
                ) || (matches!(t.method, AccessMode::Portal)
                    && t.endpoint.contains(ODS_DATASETS)))
                    && let Outcome::Got(g) = &mut outcome
                {
                    g.disposition = Disposition::Partial { reason: "manual bulk drop retained without verified row counts or object-ID extent".into() };
                }
                outcome
            } else if let Some(reason) = blocked.get(&key) {
                Outcome::AwaitingManual(reason.clone())
            } else {
                match &t.method {
                    AccessMode::HttpFile => http_file(&mut ctx, t, false),
                    AccessMode::Portal if t.endpoint.contains(ODS_DATASETS) => {
                        portal_ods(&mut ctx, t)
                    }
                    AccessMode::Portal => http_file(&mut ctx, t, true),
                    AccessMode::Soda { dataset } => soda(&mut ctx, t, dataset),
                    AccessMode::ArcGisRest { page_size } => arcgis(&mut ctx, t, *page_size),
                    AccessMode::ManualAcquisition { instructions } => {
                        Outcome::AwaitingManual(instructions.clone())
                    }
                }
            };
            let retry = ctx.report.retry_scheduled.len() > retry_before;
            if let Some(reason) = ctx.manual_refusal.take() {
                // Persist the refusal before another target, another attempt, or a restart.
                leave_request(&opt.inbox, t, &reason, (ctx.now)(), ctx.report);
                blocked.insert(key.clone(), reason.clone());
                if matches!(&outcome, Outcome::Got(_)) {
                    ctx.report.awaiting_manual.push(Note {
                        target_id: t.target_id.clone(),
                        reason,
                    });
                }
                if !ctx.report.io_errors.is_empty() && !matches!(&outcome, Outcome::Got(_)) {
                    return if ctx.report.storage_full {
                        EXIT_ENV
                    } else {
                        EXIT_IO
                    };
                }
            }
            match &outcome {
                Outcome::Got(g)
                    if ctx.report.network_errors > network_before
                        || matches!(g.retrieval, Retrieval::Automated { http_status, .. } | Retrieval::Redirected { http_status, .. } if http_status != 200) =>
                {
                    consecutive += 1
                }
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
                        t,
                        *g,
                        &opt.out,
                        &second,
                        &opt.second_copy_label,
                        ctx.report,
                    ) {
                        ctx.report.not_attempted = total - i - 1;
                        return code;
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
                    continue 'targets;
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
                    if !ctx.report.io_errors.is_empty() {
                        return if ctx.report.storage_full {
                            EXIT_ENV
                        } else {
                            EXIT_IO
                        };
                    }
                    continue 'targets;
                }
                Outcome::Failed { reason, .. } => {
                    ctx.report.failed_attempts.push(Note {
                        target_id: t.target_id.clone(),
                        reason,
                    });
                    if !ctx.report.io_errors.is_empty() {
                        return if ctx.report.storage_full {
                            EXIT_ENV
                        } else {
                            EXIT_IO
                        };
                    }
                    continue 'targets;
                }
            }
            if let Err(code) = append(&opt.manifest, &mut head, &row, ctx.report) {
                return code;
            }
            if attempt > 0
                && matches!(
                    row.disposition,
                    Disposition::Captured { .. } | Disposition::CapturedUnpinned
                )
            {
                ctx.report.retries_recovered.push(t.target_id.clone());
            }
            if !ctx.report.io_errors.is_empty() {
                return if ctx.report.storage_full {
                    EXIT_ENV
                } else {
                    EXIT_IO
                };
            }
            if retry && attempt == 0 && !blocked.contains_key(&key) {
                attempt += 1;
                ctx.report.retries_attempted += 1;
                continue;
            }
            break;
        }
    }
    if !ctx.report.integrity_failures.is_empty() {
        return EXIT_INTEGRITY;
    }
    if !ctx.report.io_errors.is_empty() {
        return if ctx.report.storage_full {
            EXIT_ENV
        } else {
            EXIT_IO
        };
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

/// Preserve all received blobs in primary custody before copying any of them
/// to the second root. A failed secondary must not discard later buffered
/// response bodies. Fill a publishable row only after all copies re-hash.
pub(crate) fn store_and_fill(
    row: &mut Row,
    target: &Target,
    got: Got,
    out: &Path,
    second: &Path,
    second_label: &str,
    report: &mut Report,
) -> Result<(), u8> {
    for (bytes, media) in &got.blobs {
        let (hex, put) = store::put(out, bytes)
            .map_err(|e| store_error(report, &row.target_id, "primary store", e))?;
        match put {
            Put::Written => report.blobs_written += 1,
            Put::Deduplicated => report.blobs_deduplicated += 1,
        }
        row.blobs.push(BlobRef {
            sha256: hex,
            bytes: bytes.len() as u64,
            media_type: media.clone(),
        });
    }
    for st in &got.staged {
        if !matches!(store::sha256_file(&st.path), Ok((ref hash, bytes)) if hash == &st.sha256 && bytes == st.bytes)
        {
            report.integrity_failures.push(format!(
                "{}: staged bytes disagree with their acquisition receipt",
                row.target_id
            ));
            return Err(EXIT_INTEGRITY);
        }
        let put = store::file_staged(out, &st.path, &st.sha256)
            .map_err(|e| store_error(report, &row.target_id, "primary streamed store", e))?;
        match put {
            Put::Written => report.blobs_written += 1,
            Put::Deduplicated => report.blobs_deduplicated += 1,
        }
        row.blobs.push(BlobRef {
            sha256: st.sha256.clone(),
            bytes: st.bytes,
            media_type: st.media.clone(),
        });
    }
    for blob in &row.blobs {
        store::copy_blob(out, second, &blob.sha256)
            .map_err(|e| store_error(report, &row.target_id, "second copy", e))?;
        if !matches!(
            store::rehash_sized(second, &blob.sha256, blob.bytes),
            Ok(true)
        ) {
            report
                .integrity_failures
                .push(format!("{}: second copy does not re-hash", row.target_id));
            return Err(EXIT_INTEGRITY);
        }
        row.second_copy.push(SecondCopy {
            sha256: blob.sha256.clone(),
            location: second_copy_location(second_label, &blob.sha256),
        });
    }
    row.retrieved_at = Some(got.retrieved_at);
    row.retrieval = Some(got.retrieval);
    row.upstream = got.upstream;
    row.disposition = got.disposition;
    row.schema_observed = got.schema_observed;
    // This boundary is shared by HTTP, manual acquisition and adoption.
    // Service periods are a property of the stored rows, never the first
    // date-looking column or an unconditional inventory annotation.
    row.observed_coverage = if crate::service::is_service(row) {
        let bytes = got
            .blobs
            .iter()
            .find(|(_, media)| media == "text/csv")
            .map(|(bytes, _)| bytes.as_slice());
        let observation = match row.disposition {
            Disposition::Captured { .. } | Disposition::CapturedUnpinned => {
                observe_service(&row.blobs, bytes).for_target(target)
            }
            _ => crate::service::Periods::unknown(crate::service::Problem::MissingCapture),
        };
        Some(observation.coverage())
    } else {
        got.observed_coverage
    };
    Ok(())
}

/// Also used by the read-only local observer. Ambiguous payloads have no
/// supported interpretation, but their raw custody evidence is still kept.
pub fn observe_service(blobs: &[BlobRef], bytes: Option<&[u8]>) -> crate::service::Periods {
    use crate::service::{Periods, Problem, observe_blob};
    match (crate::service::payload(blobs), bytes) {
        (Ok(blob), Some(bytes)) => observe_blob(blob, bytes),
        (Ok(_), None) => Periods::unknown(Problem::Unavailable),
        (Err(problem), _) => Periods::unknown(problem),
    }
}

fn store_error(report: &mut Report, target_id: &str, context: &str, error: std::io::Error) -> u8 {
    let message = format!("{target_id}: {context}: {error}");
    match error.kind() {
        std::io::ErrorKind::InvalidData => {
            report.integrity_failures.push(message);
            EXIT_INTEGRITY
        }
        std::io::ErrorKind::InvalidInput => {
            report.refused.push(Note {
                target_id: target_id.into(),
                reason: message,
            });
            EXIT_REFUSED
        }
        std::io::ErrorKind::StorageFull => {
            report.io_errors.push(message);
            report.storage_full = true;
            EXIT_ENV
        }
        _ => {
            report.io_errors.push(message);
            EXIT_IO
        }
    }
}

/// A target whose inventory row records a known gap (the CSXT outage week)
/// keeps its bytes as `Captured`, but its `observed_coverage` says partial
/// with the stated cause, so a partial week never reads as complete.
pub(crate) fn mark_known_gap(row: &mut Row, t: &Target) {
    if crate::service::is_service(row) {
        // The periods above already resolved the EP 787 notice. EP 724
        // retains its own, separate filing-date interpretation below.
        return;
    }
    if let Some(gap) = &t.known_gap {
        let seen = row
            .observed_coverage
            .take()
            .unwrap_or_else(|| "coverage unobserved".to_string());
        row.observed_coverage = Some(format!("{seen}; partial: {gap}"));
    }
}

fn safe_component(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

fn acquisition_key(t: &Target) -> (String, Option<String>) {
    (
        t.endpoint.clone(),
        match &t.method {
            AccessMode::Soda { dataset } => Some(dataset.clone()),
            _ => None,
        },
    )
}

/// Read durable HTTP refusals, including notes written by older tool versions.
fn manual_blocks(
    inbox: &Path,
    inv: &Inventory,
) -> Result<BTreeMap<(String, Option<String>), String>, String> {
    let mut blocks = BTreeMap::new();
    let sources: BTreeSet<_> = inv.target.iter().map(|t| t.src.as_str()).collect();
    for source in sources {
        let entries = match fs::read_dir(inbox.join(source)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
        };
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("REQUEST-") || !name.ends_with(".json") {
                continue;
            }
            let note: Value =
                serde_json::from_slice(&fs::read(entry.path()).map_err(|e| e.to_string())?)
                    .map_err(|e| format!("{}: {e}", entry.path().display()))?;
            let reason = note
                .get("reason")
                .and_then(Value::as_str)
                .ok_or("request note has no reason")?;
            if !reason.starts_with("HTTP 403") {
                continue;
            }
            let endpoint = note
                .get("endpoint")
                .and_then(Value::as_str)
                .ok_or("request note has no endpoint")?;
            let dataset = note
                .get("dataset")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| {
                    let id = note.get("target_id").and_then(Value::as_str)?;
                    inv.target
                        .iter()
                        .find(|t| t.target_id == id)
                        .and_then(|t| acquisition_key(t).1)
                });
            blocks.insert((endpoint.to_string(), dataset), reason.to_string());
        }
    }
    Ok(blocks)
}

/// Publish a durable manual request without truncating an existing note.
fn leave_request(inbox: &Path, t: &Target, reason: &str, now: i64, report: &mut Report) {
    let dir = inbox.join(&t.src);
    let path = dir.join(format!("REQUEST-{}.json", t.target_id));
    let note = serde_json::json!({
        "target_id": t.target_id, "endpoint": t.endpoint,
        "dataset": acquisition_key(t).1,
        "expected_title": t.expected_title, "reason": reason,
        "requested_at": crate::time::format_utc(now),
        "instructions": format!("Download the endpoint in a browser into {}/ with an attestation.json holding operator_role, attestation and retrieved_at (UTC). Do not bypass any access control.", drop_dir(inbox, t).display()),
    });
    let result = (|| -> std::io::Result<()> {
        fs::create_dir_all(&dir)?;
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let old: Value =
                    serde_json::from_slice(&fs::read(&path)?).map_err(std::io::Error::other)?;
                let same_reason =
                    old.get("reason")
                        .and_then(Value::as_str)
                        .is_some_and(|old_reason| {
                            old_reason == reason
                                || (old_reason.starts_with("HTTP 403")
                                    && reason.starts_with("HTTP 403"))
                        });
                if old.get("endpoint") == note.get("endpoint")
                    && old.get("dataset") == note.get("dataset")
                    && same_reason
                {
                    return Ok(());
                }
                let key = serde_json::json!([t.endpoint, acquisition_key(t).1, reason]);
                let hash = crate::sha256_hex(key.to_string().as_bytes());
                let extra = dir.join(format!("REQUEST-{}-{hash}.json", t.target_id));
                match fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(extra)
                {
                    Ok(file) => file,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        file.write_all(format!("{note:#}\n").as_bytes())?;
        file.sync_all()?;
        #[cfg(unix)]
        fs::File::open(&dir)?.sync_all()?;
        Ok(())
    })();
    if let Err(e) = result {
        report.storage_full |= e.kind() == std::io::ErrorKind::StorageFull;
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
    /// Rows in the manifest copy retained beside the replica (BD-0010's
    /// "independently retained manifest"); 0 when it was not written.
    pub retained_rows: usize,
    pub failures: Vec<String>,
    pub exit: u8,
}

/// Retain the first `rows` lines of the manifest bytes as `<to>/<name>`. An
/// existing retained copy is only ever extended: it must be a prefix of the
/// new bytes, or it is kept and the replication fails.
fn retain_manifest(
    manifest_path: &Path,
    bytes: &[u8],
    rows: usize,
    to: &Path,
) -> Result<usize, String> {
    let mut end = 0;
    let mut kept = 0;
    for (i, b) in bytes.iter().enumerate() {
        if kept == rows {
            break;
        }
        if *b == b'\n' {
            kept += 1;
            end = i + 1;
        }
    }
    let body = &bytes[..end];
    let name = manifest_path
        .file_name()
        .ok_or_else(|| format!("{} has no file name", manifest_path.display()))?;
    let dest = to.join(name);
    match fs::read(&dest) {
        Ok(old) if !body.starts_with(&old) => {
            return Err(format!(
                "retained manifest {} is not a prefix of the manifest; kept as it was",
                dest.display()
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("retained manifest {}: {e}", dest.display())),
    }
    let tmp = to.join(format!(
        ".{}.partial-{}",
        name.to_string_lossy(),
        std::process::id()
    ));
    let written = fs::File::create_new(&tmp)
        .and_then(|mut f| {
            f.write_all(body)?;
            f.sync_all()
        })
        .and_then(|()| fs::rename(&tmp, &dest))
        .and_then(|()| fs::File::open(to)?.sync_all());
    written.map_err(|e| format!("retained manifest {}: {e}", dest.display()))?;
    Ok(kept)
}

/// Copy every blob the manifest names from `store_root` to `to`, which must
/// be an independent device. Existing copies are re-hashed, never replaced;
/// a primary blob that no longer re-hashes is reported and not copied.
pub fn replicate(manifest_path: &Path, store_root: &Path, to: &Path) -> ReplicateReport {
    let mut v = ReplicateReport::default();
    // The bytes are read before the rows, so the retained copy never holds a
    // row whose blobs this run did not replicate.
    let bytes = match fs::read(manifest_path) {
        Ok(b) => b,
        Err(e) => {
            v.failures.push(format!("{}: {e}", manifest_path.display()));
            v.exit = EXIT_IO;
            return v;
        }
    };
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
    if v.failures.is_empty() {
        match retain_manifest(manifest_path, &bytes, rows.len(), to) {
            Ok(n) => v.retained_rows = n,
            Err(e) => v.failures.push(e),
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
    pub head: String,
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
    verify_with_head(manifest_path, store_root, second, None)
}

/// Compare against a separately retained head to detect suffix replacement
/// or truncation, which a self-contained hash chain cannot detect by itself.
pub fn verify_with_head(
    manifest_path: &Path,
    store_root: Option<&Path>,
    second: Option<&Path>,
    expected_head: Option<&str>,
) -> VerifyReport {
    let mut v = VerifyReport::default();
    if !manifest_path.is_file() {
        v.failures.push(format!(
            "manifest does not exist: {}",
            manifest_path.display()
        ));
        v.exit = EXIT_INTEGRITY;
        return v;
    }
    if let Some(second) = second {
        match store_root.map(|primary| store::verify_distinct_roots(primary, second)) {
            Some(Ok(true)) => {}
            Some(Err(e)) => v.failures.push(format!("independent second copy: {e}")),
            _ => v.failures.push(
                "second copy is not an independent device; verification requires primary and secondary roots on distinct filesystem devices"
                    .into(),
            ),
        }
    }
    let rows = match manifest::read_rows(manifest_path) {
        Ok(r) => r,
        Err(e) => {
            v.failures.push(e.to_string());
            v.exit = EXIT_INTEGRITY;
            return v;
        }
    };
    v.rows = rows.len();
    v.head = manifest::head(&rows);
    if expected_head.is_some_and(|head| head != v.head) {
        v.failures.push(format!(
            "retained head {} differs from manifest head {}",
            expected_head.unwrap_or_default(),
            v.head
        ));
    }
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
            Disposition::Superseded { .. } => "Superseded",
        };
        *v.rows_by_status.entry(status.to_string()).or_default() += 1;
        for b in &r.blobs {
            v.blobs_total += 1;
            if let Some(root) = store_root {
                match store::rehash_sized(root, &b.sha256, b.bytes) {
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
                match store::rehash_sized(root, &b.sha256, b.bytes) {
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

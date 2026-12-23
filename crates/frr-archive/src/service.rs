//! EP 787 (SRC-US-054) reporting periods. A notice on a listing is a lead.
//! Its unit of application is one reporter's actual seven-day observation.
//! The inventory and manifest remain verbatim, including old contradictions.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::inventory::{self, Inventory, Role, Target};
use crate::listing::CSXT_GAP;
use crate::manifest::{self, Disposition, Row};
use crate::time::{format_utc, parse_utc};
use crate::{observe, sha256_hex, store};

pub const SOURCE: &str = "SRC-US-054";
const DAY: i64 = 86_400_000;
const WEEK: i64 = 7 * DAY;
const AFFECTED: (&str, &str, &str) = ("CSXT", "2026-10-24", "2026-10-30");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ValueKind {
    Number,
    Blank,
    Malformed,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub measure: String,
    pub sub_measure: String,
    /// Preserve publisher precision and spellings, including empty fields.
    pub raw: String,
    pub kind: ValueKind,
}

fn reading(measure: &str, sub: &str, raw: &str) -> Reading {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let v = raw.trim();
    let kind = if v.is_empty() {
        ValueKind::Blank
    } else if digits(v)
        || v.split_once('.')
            .is_some_and(|(a, b)| digits(a) && digits(b))
    {
        ValueKind::Number
    } else {
        ValueKind::Malformed
    };
    Reading {
        measure: measure.into(),
        sub_measure: sub.into(),
        raw: raw.into(),
        kind,
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Observation {
    /// One-based logical data record after the header, independent of CSV newlines.
    pub record: u64,
    /// Publisher's compilation or wide-format line number.
    pub line: String,
    pub reporter: String,
    pub start: String,
    pub end: String,
    pub amended: Option<bool>,
    pub readings: Vec<Reading>,
    /// An amendment alone is never proof of recovery.
    pub outage: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Problem {
    UnsupportedLayout,
    MalformedCsv,
    NoRows,
    RowWidth,
    InvalidLine,
    InvalidReporter,
    InvalidSeries,
    InvalidDate,
    InvalidWeek,
    InvalidAmendment,
    InvalidMeasure,
    MalformedValue,
    MissingReporter,
    MissingWeek,
    MissingCapture,
    Unavailable,
    WrongMedia,
    AmbiguousBlobs,
    LengthMismatch,
    DigestMismatch,
    IdentityMismatch,
    RevisionMismatch,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub record: Option<u64>,
    pub problem: Problem,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Hole {
    pub reporter: String,
    pub start: String,
    pub end: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Periods {
    /// Extrema describe only the rows present. They never determine the warning.
    pub first_start: Option<String>,
    pub last_end: Option<String>,
    pub rows: Vec<Observation>,
    pub holes: Vec<Hole>,
    pub unresolved: Vec<Issue>,
}

impl Periods {
    pub(crate) fn unknown(problem: Problem) -> Self {
        Self {
            first_start: None,
            last_end: None,
            rows: vec![],
            holes: vec![],
            unresolved: vec![Issue {
                record: None,
                problem,
            }],
        }
    }

    pub fn partial_rows(&self) -> usize {
        self.rows.iter().filter(|r| r.outage.is_some()).count()
    }

    /// A named candidate without any observations for that carrier is
    /// unresolved. A different carrier cannot disprove a publisher notice.
    pub(crate) fn for_target(mut self, target: &Target) -> Self {
        if target.known_gap.as_deref() == Some(CSXT_GAP)
            && self.unresolved.is_empty()
            && !self.rows.iter().any(|r| r.reporter == AFFECTED.0)
        {
            self.unresolved.push(Issue {
                record: None,
                problem: Problem::MissingReporter,
            });
        }
        self
    }

    /// This is also the observed_coverage of a new acquisition. Never ascribe
    /// the CSXT warning to the whole file, even if all its rows are CSXT.
    pub fn coverage(&self) -> String {
        let mut text = match (&self.first_start, &self.last_end) {
            (Some(a), Some(b)) => format!(
                "{a}..{b} (inclusive reporting periods, {} rows)",
                self.rows.len()
            ),
            _ => "no supported reporting period".into(),
        };
        let partial = self.partial_rows();
        if partial != 0 {
            text.push_str(&format!(
                "; partial: {CSXT_GAP} Affected rows: {partial} (CSXT 2026-10-24..2026-10-30)."
            ));
        }
        if let Some(issue) = self.unresolved.first() {
            text.push_str(&format!(
                "; unresolved: {:?} ({} issues)",
                issue.problem,
                self.unresolved.len()
            ));
        }
        text
    }
}

// Closed publisher shapes. Match column names, not offsets or the URL. Keep
// each carrier's distinct set of wide submeasures, including repeated dates.
struct Layout {
    width: usize,
    agency: usize,
    form: usize,
    reporter: usize,
    start: usize,
    end: usize,
    line: usize,
    frequency: usize,
    amended: Option<usize>,
    values: Values,
}

enum Values {
    Long {
        measure: usize,
        sub: usize,
        value: usize,
    },
    Wide(Vec<(usize, String, String)>),
}

const OETA: &str = "percentage_manifest_delivered_24_hours";
const ISP: &str = "percentage_successful_local_planned_service";

impl Layout {
    fn parse(header: &[String]) -> Option<Self> {
        let col = |name: &str| header.iter().position(|h| h == name);
        if header.iter().any(|h| h.is_empty())
            || header.iter().collect::<BTreeSet<_>>().len() != header.len()
        {
            return None;
        }
        let (line, values) = match (
            col("pk_compilation_line_number"),
            col("wide_format_line_number"),
        ) {
            (Some(line), None) if !header.iter().any(|h| h.contains("_percentage_")) => (
                line,
                Values::Long {
                    measure: col("measure_name_abbreviation")?,
                    sub: col("sub_measure")?,
                    value: col("fact_value")?,
                },
            ),
            (None, Some(line)) if col("fact_value").is_none() => {
                let mut columns = vec![];
                for (i, h) in header.iter().enumerate() {
                    if let Some((sub, kind)) = h.rsplit_once("_percentage_") {
                        let name = format!("percentage_{kind}");
                        if !matches!(name.as_str(), OETA | ISP) || sub.is_empty() {
                            return None;
                        }
                        columns.push((i, name, sub.to_string()));
                    }
                }
                if columns.is_empty() {
                    return None;
                }
                (line, Values::Wide(columns))
            }
            _ => return None,
        };
        Some(Self {
            agency: col("agency_name_abbreviation")?,
            form: col("omb_control_number")?,
            width: header.len(),
            reporter: col("railroad_aar_reporting_mark")?,
            start: col("report_period_start_date")?,
            end: col("report_period_end_date")?,
            frequency: col("report_collection_frequency")?,
            line,
            values,
            amended: col("report_amended_boolean"),
        })
    }

    fn row(&self, record: u64, cells: &[String]) -> Result<(i64, Observation), Problem> {
        if cells.len() != self.width {
            return Err(Problem::RowWidth);
        }
        if cells[self.agency] != "STB"
            || !matches!(cells[self.form].as_str(), "2140-0044" | "2140-0046")
        {
            return Err(Problem::InvalidSeries);
        }
        if cells[self.form] == "2140-0046" && self.amended.is_none() {
            return Err(Problem::InvalidAmendment);
        }
        let line = &cells[self.line];
        if !line.parse::<u64>().is_ok_and(|n| n > 0) {
            return Err(Problem::InvalidLine);
        }
        let reporter = &cells[self.reporter];
        if reporter.is_empty() || !reporter.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Problem::InvalidReporter);
        }
        let (start, end) = (&cells[self.start], &cells[self.end]);
        let midnight = |s: &str| parse_utc(&format!("{s}T00:00:00Z")).ok_or(Problem::InvalidDate);
        let (a, b) = (midnight(start)?, midnight(end)?);
        // Both published forms use Saturday to Friday. Epoch day 0 was Thursday.
        if cells[self.frequency] != "weekly"
            || b - a != 6 * DAY
            || a.div_euclid(DAY).rem_euclid(7) != 2
        {
            return Err(Problem::InvalidWeek);
        }
        let amended = match self.amended.map(|i| cells[i].as_str()) {
            None => None,
            Some("0") => Some(false),
            Some("1") => Some(true),
            _ => return Err(Problem::InvalidAmendment),
        };
        let readings = match &self.values {
            Values::Long {
                measure,
                sub,
                value,
            } => {
                if !matches!(cells[*measure].as_str(), OETA | ISP) || cells[*sub].trim().is_empty()
                {
                    return Err(Problem::InvalidMeasure);
                }
                vec![reading(&cells[*measure], &cells[*sub], &cells[*value])]
            }
            Values::Wide(columns) => columns
                .iter()
                .map(|(i, name, sub)| reading(name, sub, &cells[*i]))
                .collect(),
        };
        let affected = (reporter.as_str(), start.as_str(), end.as_str()) == AFFECTED;
        Ok((
            a,
            Observation {
                record,
                line: line.clone(),
                reporter: reporter.clone(),
                start: start.clone(),
                end: end.clone(),
                amended,
                readings,
                outage: affected.then_some(CSXT_GAP),
            },
        ))
    }
}

/// The CSV observer shared by new captures (including adopted files) and
/// read-only historical interpretation. Its caller selects SRC-US-054 Data.
pub fn observe_csv(bytes: &[u8]) -> Periods {
    let mut layout = None;
    let mut rows = Vec::new();
    let mut unresolved = Vec::new();
    let mut starts = BTreeMap::<String, BTreeSet<i64>>::new();
    let framed = observe::checked_csv(bytes, |record, cells| {
        if record == 0 {
            layout = Layout::parse(cells);
        } else if let Some(l) = &layout {
            match l.row(record, cells) {
                Ok((start, row)) => {
                    if row.readings.iter().any(|r| r.kind == ValueKind::Malformed) {
                        unresolved.push(Issue {
                            record: Some(record),
                            problem: Problem::MalformedValue,
                        });
                    }
                    starts
                        .entry(row.reporter.clone())
                        .or_default()
                        .insert(start);
                    rows.push(row);
                }
                Err(problem) => unresolved.push(Issue {
                    record: Some(record),
                    problem,
                }),
            }
        }
    });
    if !framed {
        return Periods::unknown(Problem::MalformedCsv);
    }
    if layout.is_none() {
        return Periods::unknown(Problem::UnsupportedLayout);
    }
    if rows.is_empty() && unresolved.is_empty() {
        return Periods::unknown(Problem::NoRows);
    }

    // Work per reporter. A BNSF row cannot fill a missing CSXT week.
    let mut holes = vec![];
    let date = |ms| format_utc(ms)[..10].to_string();
    for (reporter, weeks) in &starts {
        for (&a, &b) in weeks.iter().zip(weeks.iter().skip(1)) {
            if b - a > WEEK {
                holes.push(Hole {
                    reporter: reporter.clone(),
                    start: date(a + WEEK),
                    end: date(b - DAY),
                });
                unresolved.push(Issue {
                    record: None,
                    problem: Problem::MissingWeek,
                });
            }
        }
    }
    // An aggregate may end on the incident week for another carrier, with
    // no following CSXT observation to expose an interior hole. The same
    // applies at the leading edge. Do not invent an out-of-range week on
    // the basis of the file name or the listing's publication date.
    let (mark, from, through) = AFFECTED;
    if starts.contains_key(mark)
        && rows.iter().any(|r| r.start == from)
        && !rows.iter().any(|r| r.outage.is_some())
        && !holes
            .iter()
            .any(|h| h.reporter == mark && h.start.as_str() <= from && h.end.as_str() >= through)
    {
        holes.push(Hole {
            reporter: mark.into(),
            start: from.into(),
            end: through.into(),
        });
        unresolved.push(Issue {
            record: None,
            problem: Problem::MissingWeek,
        });
    }
    Periods {
        first_start: rows.iter().map(|r| &r.start).min().cloned(),
        last_end: rows.iter().map(|r| &r.end).max().cloned(),
        rows,
        holes,
        unresolved,
    }
}

/// What differs between the recorded outage annotation and observed support.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum Comparison {
    Agrees,
    OutOfPeriod,
    UnrecordedOutage,
    Unresolved,
}

#[derive(Debug, Serialize)]
pub struct TargetView {
    pub target_revision_of: Option<String>,
    pub listing_notice: Option<String>,
    pub manifest_line: Option<usize>,
    pub row_digest: Option<String>,
    pub revision_of: Option<String>,
    pub capture_inventory: Option<String>,
    pub blobs: Vec<manifest::BlobRef>,
    pub recorded_coverage: Option<String>,
    pub comparison: Comparison,
    pub effective_coverage: String,
    pub periods: Periods,
}

impl TargetView {
    pub(crate) fn cell(&self) -> String {
        let reason = match self.comparison {
            Comparison::Agrees => "notice checked against reporter and reporting week",
            Comparison::OutOfPeriod => "recorded outage outside observed CSXT periods",
            Comparison::UnrecordedOutage => "affected CSXT week absent from recorded warning",
            Comparison::Unresolved => {
                "notice applicability unresolved for missing or invalid evidence"
            }
        };
        let mut text = format!(
            "Recorded: {}. Effective: {}. {}. Row {}",
            self.recorded_coverage.as_deref().unwrap_or("unobserved"),
            self.effective_coverage,
            reason,
            self.row_digest.as_deref().unwrap_or("unavailable")
        );
        if let Some(parent) = &self.revision_of {
            text.push_str(&format!(", revises row {parent}"));
        }
        if let Some(parent) = &self.target_revision_of {
            text.push_str(&format!(", revises target {parent}"));
        }
        text
    }
}

/// The map key and the manifest row digest bind every logical record to its
/// target and acquisition. Target revisions and byte revisions are distinct.
#[derive(Debug, Serialize)]
pub struct View {
    pub inventory_digest: String,
    pub manifest_head: String,
    pub manifest_sha256: String,
    pub targets: BTreeMap<String, TargetView>,
}

impl View {
    pub fn resolved(&self) -> bool {
        !self.targets.is_empty()
            && self
                .targets
                .values()
                .all(|t| t.periods.unresolved.is_empty())
    }
}

pub fn is_service(row: &Row) -> bool {
    row.src == SOURCE && row.role == "Data"
}

/// The adoption path can retain an HTTP response head next to the CSV.
/// It is custody evidence, never a second observation or an alternative
/// payload. Multiple bodies cannot be resolved by whichever came first.
pub(crate) fn payload(blobs: &[manifest::BlobRef]) -> Result<&manifest::BlobRef, Problem> {
    let mut bodies = blobs.iter().filter(|b| b.media_type != "message/http");
    let blob = bodies.next().ok_or(Problem::WrongMedia)?;
    if bodies.next().is_some() {
        return Err(Problem::AmbiguousBlobs);
    }
    if blob.media_type != "text/csv" {
        return Err(Problem::WrongMedia);
    }
    Ok(blob)
}

/// New observations are issued only for a single CSV with verified bytes.
pub fn observe_blob(blob: &manifest::BlobRef, bytes: &[u8]) -> Periods {
    if blob.media_type != "text/csv" {
        return Periods::unknown(Problem::WrongMedia);
    }
    if bytes.len() as u64 != blob.bytes {
        return Periods::unknown(Problem::LengthMismatch);
    }
    if sha256_hex(bytes) != blob.sha256 {
        return Periods::unknown(Problem::DigestMismatch);
    }
    observe_csv(bytes)
}

fn read_periods(
    root: &Path,
    target: &Target,
    row: &Row,
    prefix: &[Row],
) -> Result<Periods, Problem> {
    if !matches!(
        row.disposition,
        Disposition::Captured { .. } | Disposition::CapturedUnpinned
    ) {
        return Err(Problem::MissingCapture);
    }
    // The global chain proves ordering, but revision_of may name *any*
    // earlier row there. A later valid link must not conceal a substitution
    // farther back in the same target's acquisition history.
    let mut previous: Option<&Row> = None;
    for acquisition in prefix.iter().chain([row]).filter(|r| {
        r.target_id == target.target_id
            && matches!(
                r.disposition,
                Disposition::Captured { .. } | Disposition::CapturedUnpinned
            )
    }) {
        if !is_service(acquisition)
            || acquisition.endpoint != target.endpoint
            || acquisition.expected_title != target.expected_title
        {
            return Err(Problem::IdentityMismatch);
        }
        let valid = match &acquisition.revision_of {
            Some(revision) => previous.is_some_and(|r| manifest::row_hash(r) == *revision),
            None => previous.is_none_or(|r| r.blobs == acquisition.blobs),
        };
        if !valid {
            return Err(Problem::RevisionMismatch);
        }
        previous = Some(acquisition);
    }
    let blob = payload(&row.blobs)?;
    // Reuse the store's component, regular-file and lock checks. Re-verify
    // the actual buffer below in case the path changed after that check.
    for evidence in &row.blobs {
        let ok = store::rehash_sized(root, &evidence.sha256, evidence.bytes)
            .map_err(|_| Problem::Unavailable)?;
        if !ok {
            let path = store::blob_path(root, &evidence.sha256);
            return Err(
                if std::fs::metadata(path).is_ok_and(|m| m.len() != evidence.bytes) {
                    Problem::LengthMismatch
                } else {
                    Problem::DigestMismatch
                },
            );
        }
    }
    let bytes =
        std::fs::read(store::blob_path(root, &blob.sha256)).map_err(|_| Problem::Unavailable)?;
    Ok(observe_blob(blob, &bytes).for_target(target))
}

/// Select a manifest prefix by chain head. The dates in observations and
/// retrieval timestamps do not define an acquisition order.
pub fn at_head<'a>(rows: &'a [Row], head: &str) -> Result<&'a [Row], String> {
    if head == manifest::GENESIS {
        return Ok(&rows[..0]);
    }
    if manifest::head(rows) == head {
        return Ok(rows);
    }
    rows.iter()
        .position(|r| r.prev == head)
        .filter(|&i| i > 0 && manifest::row_hash(&rows[i - 1]) == head)
        .map(|i| &rows[..i])
        .ok_or_else(|| format!("unknown manifest head {head}"))
}

/// Reconstruct the canonical file hash from the *same* validated rows we
/// interpret, including the final newline. No second open of a moving log.
pub fn manifest_sha256(rows: &[Row]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for row in rows {
        hash.update(manifest::canonical(row).as_bytes());
        hash.update(b"\n");
    }
    format!("sha256:{:x}", hash.finalize())
}

/// Read the effective coverage at this exact cut. Preserve unknown results
/// per target so BD-0011 can still render a negative disposition.
pub fn project(inv: &Inventory, rows: &[Row], root: &Path) -> Result<View, String> {
    if inventory::digest(&inv.target) != inv.inventory.digest {
        return Err("inventory digest mismatch".into());
    }
    manifest::verify_chain(rows).map_err(|e| e.to_string())?;
    let mut targets = BTreeMap::new();
    for t in inv
        .target
        .iter()
        .filter(|t| t.src == SOURCE && t.role == Role::Data)
    {
        let index = rows
            .iter()
            .rposition(|r| r.target_id == t.target_id && r.disposition != Disposition::Planned);
        let row = index.map(|i| &rows[i]);
        let periods = index
            .ok_or(Problem::MissingCapture)
            .and_then(|i| read_periods(root, t, &rows[i], &rows[..i]))
            .unwrap_or_else(Periods::unknown);
        let recorded_coverage = row.and_then(|r| r.observed_coverage.clone());
        let recorded = recorded_coverage.as_deref().is_some_and(|s| {
            s.contains("; partial: ") && s.contains("CSXT") && s.contains("2026-10-27")
        });
        let comparison = match (recorded, periods.partial_rows() > 0) {
            _ if !periods.unresolved.is_empty() => Comparison::Unresolved,
            (true, false) => Comparison::OutOfPeriod,
            (false, true) => Comparison::UnrecordedOutage,
            _ => Comparison::Agrees,
        };
        let view = TargetView {
            target_revision_of: t.revision_of.clone(),
            listing_notice: t.known_gap.clone(),
            manifest_line: index.map(|i| i + 1),
            row_digest: row.map(manifest::row_hash),
            revision_of: row.and_then(|r| r.revision_of.clone()),
            capture_inventory: row.map(|r| r.inventory_digest.clone()),
            blobs: row.map(|r| r.blobs.clone()).unwrap_or_default(),
            recorded_coverage,
            comparison,
            effective_coverage: periods.coverage(),
            periods,
        };
        if targets.insert(t.target_id.clone(), view).is_some() {
            return Err(format!("duplicate service target {}", t.target_id));
        }
    }
    Ok(View {
        inventory_digest: inv.inventory.digest.clone(),
        manifest_head: manifest::head(rows),
        manifest_sha256: manifest_sha256(rows),
        targets,
    })
}

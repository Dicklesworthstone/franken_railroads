//! Independent comparison of a registered filing with a pinned NARN release.
//! A candidate role does not establish a right, a corporate identity, or a
//! cause for a numeric discrepancy. All distances here are exact miles.
mod admitted;
mod compare;
mod mapping;
pub use admitted::{FilingPin, ParityRead, ParityResult, ReadFault};

use crate::{
    coverage::{self, Attribution, Ceiling, CoverageReport},
    parity::NarnProjector,
};
use frr_core::{
    ContentHash,
    quantity::{QuantityFault, Rational},
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    CanonicalTable,
    narn::{NarnArc, NarnNode},
    r1::{self, FiledLine, Filing},
};
use frr_net_schema::{
    ClaimId, Ledger, ProjectionRequest, ReleaseId, SourceKey, SourceMeasureRange,
};
use std::collections::{BTreeMap, BTreeSet};

pub const READ_SCOPE: &str = "net.rights";

#[derive(Debug)]
pub enum Fault {
    Filing,
    FiledArithmetic(r1::Arithmetic),
    UnregisteredRespondent,
    Unpaired,
    AmbiguousVintage,
    Coverage(coverage::CoverageFault),
    UnboundCoverage,
    Source,
    Mapping,
    Arithmetic,
}
impl From<QuantityFault> for Fault {
    fn from(_: QuantityFault) -> Self {
        Self::Arithmetic
    }
}
impl From<coverage::CoverageFault> for Fault {
    fn from(err: coverage::CoverageFault) -> Self {
        Self::Coverage(err)
    }
}

/// A dated reporting relationship, not a legal alias. Empty `arcs` means
/// the filing's evidence covers that mark as a whole. Several eligible
/// respondents on one arc leave attribution unresolved.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Binding {
    pub mark: String,
    pub respondent: String,
    pub from: CivilDate,
    pub until: CivilDate,
    pub arcs: BTreeSet<SourceKey>,
    pub evidence: ClaimId,
}

pub struct Roster {
    pub respondent: String,
    pub year_end: CivilDate,
    pub revision: ContentHash,
    pub authority: ClaimId,
    pub bindings: Vec<Binding>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    pub fraction: Rational,
    pub evidence: ClaimId,
}

#[derive(Clone, Debug)]
pub struct OneRoad {
    pub representative: SourceKey,
    pub parallel: SourceKey,
    pub evidence: ClaimId,
}

#[derive(Default)]
pub struct Allocation {
    pub joint: BTreeMap<SourceKey, Share>,
    pub multiple_tracks: Vec<OneRoad>,
}

pub struct Request<'a> {
    pub filing: &'a CanonicalTable<FiledLine>,
    pub roster: &'a Roster,
    pub allocation: &'a Allocation,
}

/// The same carrier inputs used by BD-0039. Resolve every use against
/// current permissions, even if the caller previously read this vintage.
pub struct Release<'a> {
    pub projector: &'a NarnProjector<'a>,
    pub ledger: &'a Ledger,
    pub request: &'a ProjectionRequest,
    pub assignments: &'a [Attribution],
}

/// A measurement without source admission, including offline controls.
/// This type cannot set the admitted NARN flag on a report.
pub struct Observed<'a> {
    pub release: &'a ReleaseId,
    pub capture: [UtcMillis; 2],
    pub lines: &'a CanonicalTable<NarnArc>,
    pub nodes: &'a CanonicalTable<NarnNode>,
    pub coverage: &'a CoverageReport,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    System,
    IncludedCanada,
    State(String),
    AllStates,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address {
    pub area: Area,
    pub line: u16,
    pub column: char,
}
impl Address {
    pub fn schedule(&self) -> u16 {
        match self.area {
            Area::System | Area::IncludedCanada => 700,
            _ => 702,
        }
    }
    pub fn threshold(&self) -> bool {
        match self.area {
            Area::System => self.line == 11 && self.column == 'c',
            Area::State(_) => self.column == 'b',
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    RoleAmbiguity,
    OperatingClass,
    MainTracks,
    OutsideScope,
    VintageGap,
    UnavailableCoverage,
    ParallelRepresentation,
    RespondentAttribution,
    StateAssignment,
    JointShare,
    Unexplained,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub arc: u32,
    pub state: Option<String>,
    pub class: Class,
    pub miles: Rational,
    pub evidence: Option<ClaimId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    BlankFiling,
    NoSourceField,
    JointAllocation,
    MissingTrackCount,
    NoStateAssignment,
    Geography,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    WithinTarget,
    Fail,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub filed: Option<u64>,
    pub mapped: Rational,
    pub unavailable: Rational,
    /// Supported mileage minus the filed value. Retained even when a
    /// supported cause is found for part or all of the difference.
    pub difference: Option<Rational>,
    pub unexplained: Option<Rational>,
    pub classes: BTreeSet<Class>,
    pub unsupported: Option<Unsupported>,
    /// Only 700 system 11(c) and 702 state (b) are thresholded.
    pub threshold: Option<Verdict>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub filing: Filing,
    pub authority: ClaimId,
    /// Reporting population and exact allocations used at fiscal close.
    /// A corrected binding or proportion changes the report even if all
    /// system mileages happen to agree.
    pub bindings: BTreeSet<Binding>,
    pub joint: BTreeMap<SourceKey, Share>,
    pub release: ReleaseId,
    pub capture: [UtcMillis; 2],
    pub vintage_gap_ms: i64,
    pub admitted_narn: bool,
    pub identities: usize,
    pub cells: BTreeMap<Address, Cell>,
    pub diagnostics: Vec<Diagnostic>,
    pub excluded: BTreeMap<String, usize>,
    pub unavailable: Vec<(SourceKey, SourceMeasureRange)>,
    pub absolute_state_miles: Rational,
    pub verdict: Verdict,
}

impl Report {
    pub const LABEL: &'static str = "R-1 mileage parity";
}

fn close(request: &Request<'_>) -> Result<(UtcMillis, usize), Fault> {
    // No source comparison, not even release selection, precedes this.
    let arithmetic = r1::check(request.filing).map_err(|_| Fault::Filing)?;
    if !arithmetic.agrees() {
        return Err(Fault::FiledArithmetic(arithmetic));
    }
    let filing = &request.filing.rows[0].filing;
    let roster = request.roster;
    let end = roster.year_end;
    if filing.source != "SRC-US-032"
        || filing.respondent != roster.respondent
        || filing.revision != roster.revision
        || filing.fiscal_year_end != format!("{:04}-12-31", end.year())
        || end.month() != 12
        || end.day() != 31
        || !roster
            .bindings
            .iter()
            .any(|b| b.respondent == roster.respondent && b.from <= end && end < b.until)
        || roster.bindings.iter().any(|b| {
            b.from >= b.until || b.mark.trim().is_empty() || b.respondent.trim().is_empty()
        })
    {
        return Err(Fault::UnregisteredRespondent);
    }
    let next = end.year().checked_add(1).ok_or(Fault::Arithmetic)?;
    let first = CivilDate::new(next, 1, 1)
        .and_then(|d| d.start_of_day())
        .map_err(|_| Fault::Arithmetic)?;
    Ok((first, arithmetic.checked))
}

/// Earliest complete capture wholly after the reporting period. A capture
/// straddling midnight is not evidence of a post-close observation.
pub fn pair(
    first: UtcMillis,
    captures: impl IntoIterator<Item = [UtcMillis; 2]>,
) -> Result<usize, Fault> {
    let mut best = None;
    let mut tie = false;
    for (index, interval) in captures.into_iter().enumerate() {
        if interval[0] > interval[1] {
            return Err(Fault::Source);
        }
        if interval[0] < first {
            continue;
        }
        match best {
            Some((prior, _)) if prior == interval => tie = true,
            Some((prior, _)) if prior < interval => {}
            _ => {
                best = Some((interval, index));
                tie = false;
            }
        }
    }
    if tie {
        return Err(Fault::AmbiguousVintage);
    }
    best.map(|(_, index)| index).ok_or(Fault::Unpaired)
}

/// Live pairing uses authorized, admitted members and the coverage
/// producer's source intervals. This establishes no admission for the filing.
pub fn project(request: &Request<'_>, releases: &[Release<'_>]) -> Result<Report, Fault> {
    measure(request, releases).map(|m| m.report)
}

// Retain the result of the actual pairing and measurement. Looking the
// release up again by the lines snapshot would lose the nodes admission
// and the ledger version under which the residuals were measured.
struct Measurement<'a> {
    report: Report,
    selected: &'a Release<'a>,
    projection: frr_net_schema::ProjectionReceipt,
}

fn measure<'a>(
    request: &Request<'_>,
    releases: &'a [Release<'a>],
) -> Result<Measurement<'a>, Fault> {
    let (first, count) = close(request)?;
    let mut eligible = Vec::new();
    for candidate in releases {
        let p = candidate.projector;
        p.authorize_record(candidate.request)
            .map_err(coverage::CoverageFault::Projection)?;
        let support = p
            .pin
            .resolve_for(&p.carrier, candidate.request, READ_SCOPE)?;
        if support.ceiling != Ceiling::Mixed {
            eligible.push((
                candidate,
                p.pin.receipt.capture_interval.map(UtcMillis::new),
            ));
        }
    }
    let (selected, capture) = eligible[pair(first, eligible.iter().map(|row| row.1))?];
    let report = coverage::project(
        &selected.projector.carrier,
        selected.ledger,
        selected.request,
        &selected.projector.pin,
        &[],
        selected.assignments,
    )?;
    let network = Observed {
        release: selected.projector.carrier.lines,
        capture,
        lines: selected.projector.pin.lines,
        nodes: selected.projector.pin.nodes,
        coverage: &report,
    };
    let compared = compare::report(request, &network, first, count, true)?;
    Ok(Measurement {
        report: compared,
        selected,
        projection: report.projection.ok_or(Fault::UnboundCoverage)?,
    })
}

pub fn observed(request: &Request<'_>, network: &Observed<'_>) -> Result<Report, Fault> {
    let (first, count) = close(request)?;
    pair(first, [network.capture])?;
    compare::report(request, network, first, count, false)
}

/// Rebuild a diagnostic carrier directly from the two pinned Open tables.
/// Use the real country reducer for its unavailable intervals. This path
/// has no access to the release-selection or admission mechanisms.
pub struct Excerpt<'a> {
    pub lines: (&'a ReleaseId, &'a CanonicalTable<NarnArc>),
    pub nodes: (&'a ReleaseId, &'a CanonicalTable<NarnNode>),
    pub capture: [UtcMillis; 2],
    pub assignments: &'a [Attribution],
}

impl Excerpt<'_> {
    pub fn compare(&self, request: &Request<'_>) -> Result<Report, Fault> {
        let (first, count) = close(request)?;
        pair(first, [self.capture])?;
        let (release, lines) = self.lines;
        let (points, nodes) = self.nodes;
        if release.source.as_str() != "SRC-NA-001"
            || points.source.as_str() != "SRC-NA-002"
            || !lines.verify()
            || !nodes.verify()
        {
            return Err(Fault::Source);
        }
        let (arcs, vertices) =
            crate::narn::sources(&lines.rows, &nodes.rows).map_err(|_| Fault::Source)?;
        let carrier = crate::carrier::build(
            frr_core::lane::LicenceLane::Open,
            release,
            points,
            &arcs,
            &vertices,
        )
        .map_err(|_| Fault::Source)?;
        let (geodesic, _) = crate::narn::lengths(&lines.rows).map_err(|_| Fault::Source)?;
        let coverage = coverage::Captured {
            lines: release,
            nodes: points,
            arcs: &arcs,
            carrier: &carrier,
            geodesic: &geodesic,
        }
        .observe(&[], self.assignments)?;
        let input = Observed {
            release,
            capture: self.capture,
            lines,
            nodes,
            coverage: &coverage,
        };
        compare::report(request, &input, first, count, false)
    }
}

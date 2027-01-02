//! S2 release-pair lineage (BD-0038). Source keys annotate the geometric
//! correspondence graph. They never decide which track to follow.
//!
//! The pure analysis entry point accepts measured test surveys. The live
//! adapter instead reopens both Waybill pins for this use on each replay.
//! Neither entry point promotes a new head, assigns a role, or revises the
//! original claims. The receipt retains their versioned support.
mod carrier;
mod correspondence;
mod geometry;
mod metrics;
mod receipt;
/// Root-last publication by the trusted Open writer.
pub mod store;
mod transfer;

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{AttestationRef, TimeBound, ValidWindow};
use frr_core::{
    ContentHash,
    gauge_wire::encode_civil_instant,
    ids::ClaimId,
    lane::LicenceLane,
    time::{OperatingCalendar, PinnedZoneRules, UtcMillis, witness::RecordStamp},
};
use frr_net_schema::{
    AnchorId, FirstKnown, Ledger, LineageEvent, LineageEvidence, LinkId, LinkShape, LinkVersionRef,
    NetTime, Orientation, ReleaseId, TwinVersion, ValidBasis, ValidSpan,
};
use frr_src::{
    admission::ReleaseSetId,
    cut::{Audience, AvailabilityEvidence, AvailabilityWitness},
};

pub use carrier::Replay;
pub use correspondence::{Alternative, Component, Disposition, Review, Selection};
pub use metrics::{Holdout, Judgement, Metrics, Rate};
pub use receipt::ReplayReceipt;
pub use transfer::{Balance, ClaimTransfer, Outcome, SupportMap};

pub(crate) const READ_SCOPE: &str = "net.replay";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Access,
    Lane,
    UseDenied,
    Release,
    Archive,
    Geometry,
    Duplicate(LinkId),
    InvalidSupport(ClaimId),
    Holdout,
    Attestation,
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChainageInterval {
    pub start: u64,
    pub end: u64,
}
impl ChainageInterval {
    fn length(self) -> u64 {
        self.end - self.start
    }
    fn intersect(self, other: Self) -> Option<Self> {
        let (start, end) = (self.start.max(other.start), self.end.min(other.end));
        (start < end).then_some(Self { start, end })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station {
    pub at_mm: u64,
    pub xyz_mm: [i64; 3],
}

/// One ordered A1 measure range. Nodes name its native arc, even when
/// only part of that arc appears here. Missing TRACKS stays unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurveySection {
    pub key: u32,
    pub nodes: [u32; 2],
    pub territory: String,
    pub net: Option<String>,
    pub tracks: Option<u32>,
    pub end_mm: u64,
}

#[derive(Debug)]
pub struct SurveyFootprint {
    version: LinkVersionRef,
    shape: LinkShape,
    sections: Vec<SurveySection>,
    path: Vec<Station>,
}

impl SurveyFootprint {
    pub fn new(
        version: LinkVersionRef,
        shape: LinkShape,
        sections: Vec<SurveySection>,
        path: &[Station],
    ) -> Result<Self, Fault> {
        let path = geometry::prepare(path)?;
        let last = path[path.len() - 1];
        if sections.last().map(|s| s.end_mm) != Some(last.at_mm)
            || sections
                .iter()
                .any(|s| s.end_mm == 0 || s.territory.trim().is_empty())
            || sections.windows(2).any(|w| w[0].end_mm >= w[1].end_mm)
            || matches!(shape,LinkShape::Open{from,to} if from==to)
            || matches!(shape, LinkShape::Closed { .. }) && path[0].xyz_mm != last.xyz_mm
        {
            return Err(Fault::Geometry);
        }
        Ok(Self {
            version,
            shape,
            sections,
            path,
        })
    }
    pub fn version(&self) -> LinkVersionRef {
        self.version
    }
    pub fn sections(&self) -> &[SurveySection] {
        &self.sections
    }
    pub fn path(&self) -> &[Station] {
        &self.path
    }
    fn full(&self) -> ChainageInterval {
        ChainageInterval {
            start: 0,
            end: self.path[self.path.len() - 1].at_mm,
        }
    }
    fn shape_is_loop(&self) -> bool {
        matches!(self.shape, LinkShape::Closed { .. })
    }
    fn ends(&self) -> [AnchorId; 2] {
        match self.shape {
            LinkShape::Open { from, to } => [from, to],
            LinkShape::Closed { at, .. } => [at, at],
        }
    }
    fn ranges(&self) -> impl Iterator<Item = (ChainageInterval, &SurveySection)> {
        self.sections.iter().scan(0, |start, s| {
            let r = ChainageInterval {
                start: *start,
                end: s.end_mm,
            };
            *start = r.end;
            Some((r, s))
        })
    }
}

#[derive(Debug)]
pub struct Survey {
    lines: ReleaseId,
    set: ReleaseSetId,
    retrieved: UtcMillis,
    links: BTreeMap<LinkId, SurveyFootprint>,
    keys: BTreeSet<u32>,
    incidence: BTreeMap<AnchorId, usize>,
}

impl Survey {
    pub fn new(
        lines: ReleaseId,
        set: ReleaseSetId,
        retrieved: UtcMillis,
        links: impl IntoIterator<Item = SurveyFootprint>,
    ) -> Result<Self, Fault> {
        let mut result = Self {
            lines,
            set,
            retrieved,
            links: BTreeMap::new(),
            keys: BTreeSet::new(),
            incidence: BTreeMap::new(),
        };
        let mut ids = BTreeMap::new();
        for link in links {
            for s in &link.sections {
                let attributes = (s.nodes, s.territory.clone(), s.net.clone(), s.tracks);
                if ids.entry(s.key).or_insert_with(|| attributes.clone()) != &attributes {
                    return Err(Fault::Release);
                }
                result.keys.insert(s.key);
            }
            for node in link.ends() {
                *result.incidence.entry(node).or_default() += 1;
            }
            let id = link.version.link;
            if result.links.insert(id, link).is_some() {
                return Err(Fault::Duplicate(id));
            }
        }
        if result.links.is_empty() {
            return Err(Fault::Release);
        }
        Ok(result)
    }
    pub fn links(&self) -> &BTreeMap<LinkId, SurveyFootprint> {
        &self.links
    }
    pub fn release_set(&self) -> ReleaseSetId {
        self.set
    }
    pub fn lines(&self) -> &ReleaseId {
        &self.lines
    }
}

/// A public, dated archive capture, resolved against the supplied pinned
/// calendar. A catalog edit stamp or a retrieval today cannot stand in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    witness: AvailabilityWitness,
    available: UtcMillis,
    origin: String,
    captured: UtcMillis,
}
impl Archive {
    pub fn new(
        witness: AvailabilityWitness,
        rules: &PinnedZoneRules,
        calendar: &OperatingCalendar,
    ) -> Result<Self, Fault> {
        let available = witness
            .available_by
            .resolve(rules, calendar)
            .map_err(|_| Fault::Archive)?;
        let AvailabilityEvidence::ArchiveCapture {
            origin,
            captured_at,
        } = &witness.evidence
        else {
            return Err(Fault::Archive);
        };
        if witness.audience != Audience::Public
            || origin.trim().is_empty()
            || *captured_at > available
        {
            return Err(Fault::Archive);
        }
        Ok(Self {
            available,
            origin: origin.clone(),
            captured: *captured_at,
            witness,
        })
    }
    pub fn witness(&self) -> &AvailabilityWitness {
        &self.witness
    }
}

pub struct Evidence<'a> {
    pub archive: &'a Archive,
    /// A3 authorities for all claims and lineage carried into this replay,
    /// resolved at the record cut, including on recovery.
    pub validity: crate::valid_time::Evidence<'a>,
    pub recorded: RecordStamp,
    pub holdout: Option<(&'a Holdout, ContentHash)>,
    pub selections: &'a [Selection],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub old: LinkVersionRef,
    pub new: LinkVersionRef,
    pub source: ChainageInterval,
    pub target: ChainageInterval,
    pub direction: Orientation,
    /// Ordered breakpoints [old mm, new mm]. Interpolate once, on the
    /// original measure, so adjacent spans choose identical boundaries.
    pub knots: Vec<[u64; 2]>,
    pub residual_mm: i128,
    pub evidence: LineageEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineageReport {
    pub before: TwinVersion,
    /// The head a writer may install. Pending diagnostics retain the
    /// predecessor, even if some other components already matched.
    pub after: TwinVersion,
    pending_commitment: Option<ContentHash>,
    pub old: ReleaseSetId,
    pub new: ReleaseSetId,
    pub time: NetTime,
    pub archive: Archive,
    pub components: Vec<Component>,
    pub counts: BTreeMap<Disposition, usize>,
    pub human_queue: Vec<Review>,
    pub events: Vec<LineageEvent>,
    pub assignments: BTreeMap<LinkId, Vec<Assignment>>,
    pub balances: BTreeMap<LinkId, Balance>,
    pub uncovered: BTreeMap<LinkId, Vec<ChainageInterval>>,
    pub target_uncovered: BTreeMap<LinkId, Vec<ChainageInterval>>,
    pub transfers: BTreeMap<ClaimId, ClaimTransfer>,
    pub orphans: usize,
    pub overall: Metrics,
    pub territories: BTreeMap<String, Metrics>,
    pub holdout: Option<ContentHash>,
}

impl LineageReport {
    /// Pending old support cannot be promoted even on a claim-free link.
    pub fn pending(&self) -> bool {
        self.orphans != 0 || !self.human_queue.is_empty()
    }
}

fn observation(a: &Survey, b: &Survey, e: &Evidence<'_>) -> Result<NetTime, Fault> {
    if a.lines.snapshot == b.lines.snapshot || a.set == b.set {
        return Err(Fault::Release);
    }
    if e.archive.witness.snapshot != a.lines.snapshot
        || e.archive.available > a.retrieved
        || e.archive.available > b.retrieved
        || a.retrieved.max(b.retrieved) > e.recorded.first_known_at()
    {
        return Err(Fault::Archive);
    }
    Ok(NetTime {
        valid: ValidSpan {
            window: ValidWindow::new(TimeBound::Open, TimeBound::Open)
                .map_err(|_| Fault::Archive)?,
            start_basis: ValidBasis::Unknown,
            end_basis: ValidBasis::Unknown,
        },
        first_known: FirstKnown {
            last_without: Some(a.lines.clone()),
            first_with: b.lines.clone(),
            retrieved_at: b.retrieved,
            reconstructed: true,
        },
        published: b.lines.published,
        recorded: e.recorded,
    })
}

/// Deterministic S2 analysis over versioned stationing. This entry point
/// never attests to a real release. Use Replay::replay at the live boundary.
pub fn analyse(
    ledger: &Ledger,
    a: &Survey,
    b: &Survey,
    e: &Evidence<'_>,
) -> Result<(Ledger, LineageReport), Fault> {
    check_ledger(ledger, &b.lines, e.recorded.first_known_at(), e, false)?;
    analyse_checked(ledger, a, b, e)
}

fn analyse_checked(
    ledger: &Ledger,
    a: &Survey,
    b: &Survey,
    e: &Evidence<'_>,
) -> Result<(Ledger, LineageReport), Fault> {
    let time = observation(a, b, e)?;
    if let Some((sample, digest)) = e.holdout {
        sample.verify(a, b, digest)?;
    }
    let before = ledger.version();
    let mut report = LineageReport {
        before,
        after: before,
        pending_commitment: None,
        old: a.set,
        new: b.set,
        time,
        archive: e.archive.clone(),
        components: Vec::new(),
        counts: BTreeMap::new(),
        human_queue: Vec::new(),
        events: Vec::new(),
        assignments: BTreeMap::new(),
        balances: BTreeMap::new(),
        uncovered: BTreeMap::new(),
        target_uncovered: BTreeMap::new(),
        transfers: BTreeMap::new(),
        orphans: 0,
        overall: Metrics::measure(&a.keys, &b.keys),
        territories: BTreeMap::new(),
        holdout: e.holdout.map(|(_, digest)| digest),
    };
    correspondence::resolve(&mut report, a, b, e.selections)?;
    transfer::transfer(&mut report, ledger, a, b)?;
    metrics::score(&mut report, a, b, e.holdout.map(|(s, _)| s));
    let root = commitment(ledger, a, b, &report)?;
    if report.pending() {
        // A release pair advances as one ledger transition. Keep proposed
        // events and their inputs in the report, but consume no snapshot
        // and append no event until every affected support is accounted for.
        report.pending_commitment = Some(root);
        return Ok((ledger.clone(), report));
    }
    let seq = before.seq.checked_add(1).ok_or(Fault::Overflow)?;
    report.after = TwinVersion { seq, root };
    let mut next = ledger.clone();
    next.lineage_mut().extend_from_slice(&report.events);
    next.set_version(report.after);
    Ok((next, report))
}

/// This replay carries the entire immutable predecessor into its root.
/// Filtering out an ineligible parent after hashing it would still read
/// the excluded record. Check the full set before projecting any claim.
fn check_ledger(
    ledger: &Ledger,
    target: &ReleaseId,
    as_of: UtcMillis,
    evidence: &Evidence<'_>,
    published: bool,
) -> Result<(), Fault> {
    use frr_net_schema::Admissibility;
    let recorded = evidence.recorded.first_known_at();
    let cutoff = as_of.min(recorded);
    let late =
        |t: &NetTime| t.recorded.first_known_at() > cutoff || t.first_known.retrieved_at > cutoff;
    for c in ledger.claims_map().values() {
        crate::ceiling::within_ceiling(LicenceLane::Open, c.taint()).map_err(|_| Fault::Lane)?;
        match c.admissibility {
            Admissibility::Admitted(LicenceLane::Open) => (),
            Admissibility::Admitted(_) => return Err(Fault::Lane),
            _ => return Err(Fault::Release),
        }
        if late(&c.time) || c.evidence == frr_claim::EvidenceClass::Synthetic {
            return Err(Fault::Release);
        }
    }
    for ev in ledger.lineage() {
        if matches!(ev.evidence, LineageEvidence::Attested { session_lane, .. }
            if session_lane != LicenceLane::Open)
        {
            return Err(Fault::Lane);
        }
        // The writer may have recorded its *output* after the input cut.
        // That exception applies only when reopening that exact release,
        // never to its source bytes or to earlier events or claims.
        if ev.release.snapshot == target.snapshot {
            if !published
                || &ev.release != target
                || &ev.time.first_known.first_with != target
                || ev.time.first_known.retrieved_at > cutoff
                || ev.time.recorded.first_known_at() > recorded
            {
                return Err(Fault::Release);
            }
        } else if late(&ev.time) {
            return Err(Fault::Release);
        }
    }
    crate::ledger::audit(ledger, evidence.validity).map_err(|_| Fault::Release)
}

/// The root chains the prior head, release and geometry inputs, decisions
/// and measured outcomes. Frame variable-length fields, order all maps,
/// and digest each claim separately to avoid a second encoded ledger.
struct Wire(Vec<u8>);
impl Wire {
    fn n(&mut self, n: usize) {
        self.0.extend((n as u64).to_be_bytes());
    }
    fn block(&mut self, s: &[u8]) {
        self.n(s.len());
        self.0.extend(s);
    }
    fn hash(&mut self, b: &[u8]) {
        self.0.extend(ContentHash::hash(b).as_bytes());
    }
    fn version(&mut self, r: LinkVersionRef) {
        self.0.extend(r.link.to_bytes());
        self.0.extend(r.geometry_version.digest().as_bytes());
    }
    fn ranges(&mut self, rs: &[ChainageInterval]) {
        self.n(rs.len());
        for r in rs {
            self.0.extend(r.start.to_be_bytes());
            self.0.extend(r.end.to_be_bytes());
        }
    }
    fn metrics(&mut self, m: &Metrics) {
        for r in [m.persistence, m.jaccard, m.precision] {
            self.0.extend(r.numerator.to_be_bytes());
            self.0.extend(r.denominator.to_be_bytes());
        }
        self.0.extend(m.labelled_links.to_be_bytes());
        self.0.extend(m.missed_matches.to_be_bytes());
        self.0.push(u8::from(m.kill_net_2));
    }
    fn survey(&mut self, s: &Survey) {
        self.0.extend(s.set.0.as_bytes());
        self.block(&s.lines.canonical_bytes());
        self.0.extend(s.retrieved.get().to_be_bytes());
        self.n(s.links.len());
        for line in s.links.values() {
            self.version(line.version);
            for end in line.ends() {
                self.0.extend(end.to_bytes());
            }
            self.0.push(match line.shape {
                LinkShape::Open { .. } => 0,
                LinkShape::Closed {
                    orientation: Orientation::Canonical,
                    ..
                } => 1,
                LinkShape::Closed {
                    orientation: Orientation::Reversed,
                    ..
                } => 2,
            });
            self.n(line.sections.len());
            for s in &line.sections {
                self.0.extend(s.key.to_be_bytes());
                for n in s.nodes {
                    self.0.extend(n.to_be_bytes());
                }
                self.block(s.territory.as_bytes());
                self.0.push(u8::from(s.net.is_some()));
                if let Some(net) = &s.net {
                    self.block(net.as_bytes())
                }
                self.0.push(u8::from(s.tracks.is_some()));
                if let Some(n) = s.tracks {
                    self.0.extend(n.to_be_bytes());
                }
                self.0.extend(s.end_mm.to_be_bytes());
            }
            self.n(line.path.len());
            for p in &line.path {
                self.0.extend(p.at_mm.to_be_bytes());
                for v in p.xyz_mm {
                    self.0.extend(v.to_be_bytes());
                }
            }
        }
    }
}

fn commitment(
    old: &Ledger,
    a: &Survey,
    b: &Survey,
    r: &LineageReport,
) -> Result<ContentHash, Fault> {
    let mut w = Wire(b"frr.net.replay.v1\0".to_vec());
    w.block(&r.before.canonical_bytes());
    w.block(&r.time.canonical_bytes());
    w.block(r.archive.origin.as_bytes());
    w.0.extend(r.archive.captured.get().to_be_bytes());
    w.block(&encode_civil_instant(&r.archive.witness.available_by).map_err(|_| Fault::Archive)?);
    w.0.extend(r.archive.available.get().to_be_bytes());
    for s in [a, b] {
        w.survey(s);
    }
    w.n(old.claims_map().len());
    for claim in old.claims_map().values() {
        w.hash(&claim.canonical_bytes());
    }
    for events in [old.lineage(), r.events.as_slice()] {
        w.n(events.len());
        for e in events {
            w.hash(&e.canonical_bytes());
        }
    }
    decisions(&mut w, r);
    Ok(ContentHash::hash(&w.0))
}

fn decisions(w: &mut Wire, r: &LineageReport) {
    w.n(r.components.len());
    for c in &r.components {
        for ids in [&c.old, &c.new] {
            w.n(ids.len());
            for id in ids {
                w.0.extend(id.to_bytes());
            }
        }
        w.n(c.dispositions.len());
        for d in &c.dispositions {
            w.0.push(d.tag());
        }
    }
    w.n(r.counts.len());
    for (d, n) in &r.counts {
        w.0.push(d.tag());
        w.n(*n);
    }
    w.0.push(u8::from(r.holdout.is_some()));
    if let Some(d) = r.holdout {
        w.0.extend(d.as_bytes());
    }
    w.metrics(&r.overall);
    w.n(r.territories.len());
    for (name, scores) in &r.territories {
        w.block(name.as_bytes());
        w.metrics(scores);
    }
    for gaps in [&r.uncovered, &r.target_uncovered] {
        w.n(gaps.len());
        for (id, ranges) in gaps {
            w.0.extend(id.to_bytes());
            w.ranges(ranges);
        }
    }
    w.hash(&r.queue_bytes());
    assignments(w, r);
}

fn write_queue(w: &mut Wire, r: &LineageReport) {
    w.n(r.human_queue.len());
    for q in &r.human_queue {
        for ids in [&q.old, &q.new] {
            w.n(ids.len());
            for id in ids {
                w.0.extend(id.to_bytes());
            }
        }
        w.n(q.alternatives.len());
        for x in &q.alternatives {
            w.0.extend(x.old.to_bytes());
            w.0.extend(x.new.to_bytes());
            w.ranges(&x.source);
            w.ranges(&x.target);
            w.0.extend(x.distance_mm.unwrap_or(u32::MAX).to_be_bytes());
            w.0.extend(x.old_milli.to_be_bytes());
            w.0.extend(x.new_milli.to_be_bytes());
            w.0.extend([u8::from(x.same_key), u8::from(x.same_nodes)]);
            w.0.push(match x.direction {
                None => 0,
                Some(Orientation::Canonical) => 1,
                Some(Orientation::Reversed) => 2,
            });
        }
    }
}

fn assignments(w: &mut Wire, r: &LineageReport) {
    w.n(r.assignments.len());
    for (id, maps) in &r.assignments {
        w.0.extend(id.to_bytes());
        w.n(maps.len());
        for m in maps {
            w.version(m.old);
            w.version(m.new);
            w.ranges(&[m.source, m.target]);
            w.0.extend(m.residual_mm.to_be_bytes());
            w.n(m.knots.len());
            for k in m.knots.iter().flatten() {
                w.0.extend(k.to_be_bytes());
            }
        }
        let v = &r.balances[id];
        w.0.extend(v.old_mm.to_be_bytes());
        w.0.extend(v.new_mm.to_be_bytes());
        w.0.push(u8::from(v.resurvey));
        for sum in [v.old_track_mm, v.new_track_mm] {
            w.0.push(u8::from(sum.is_some()));
            if let Some(value) = sum {
                w.0.extend(value.to_be_bytes());
            }
        }
    }
    w.n(r.orphans);
    w.n(r.transfers.len());
    for (id, t) in &r.transfers {
        w.0.extend(id.to_bytes());
        w.0.push(match t.outcome {
            Outcome::Mapped => 0,
            Outcome::Retired => 1,
            Outcome::Queued => 2,
            Outcome::Unbound => 3,
            Outcome::Collapsed => 4,
        });
        w.0.push(u8::from(t.extensive_held));
        w.n(t.maps.len());
        for m in &t.maps {
            match m {
                SupportMap::Point { source, target, .. } => {
                    w.0.push(0);
                    w.hash(&source.canonical_bytes());
                    w.hash(&target.canonical_bytes());
                }
                SupportMap::Span { source, target, .. } => {
                    w.0.push(1);
                    w.hash(&source.canonical_bytes());
                    w.hash(&target.canonical_bytes());
                }
            }
        }
    }
}

//! BD-0039. Account for the source support of the meso projection, including
//! missing intervals. Coverage, release admission, raw-row parity and dated
//! traversability answer different questions. This module never opens a gate.
use std::collections::{BTreeMap, BTreeSet};

use frr_claim::InformationCut;
use frr_core::quantity::Mm;
use frr_ingest::{
    Interpretation, Parser,
    narn::{self, NarnLinesParser, NarnNodesParser},
    narn_set::{Coherence, CoherenceReceipt},
};
use frr_net_schema::{
    CarrierCoverage, Footprint, Graph, Jurisdiction, Ledger, Level, LinkId, NativeKey, NetClass,
    NetSelection, ProjectionReceipt, ProjectionRequest, ReleaseId, SchemaError, SourceKey,
    ViewMode,
};
use frr_src::admission::{AdmissionReceipt, MemberRole, ReadGate, ReadRefusal, ReleaseSetManifest};

use crate::{
    admitted::AdmittedInputs,
    carrier::{self, Carrier, SourceArc},
    geodesy::LengthCheck,
    project::{CarrierProjector, ProjectFault},
};

// rch treats directories called "coverage" as generated reports.
#[path = "coverage_residual.rs"]
mod residual;
pub use residual::{Attribution, Residual, RespondentState};

use Jurisdiction::{Ca, Mx, Us};
pub const COUNTRIES: [Jurisdiction; 3] = [Us, Ca, Mx];
pub const NET_CLASSES: [&str; 10] = ["M", "S", "Y", "O", "I", "X", "A", "R", "T", "Unconfirmed"];

pub fn country_code(country: Jurisdiction) -> &'static str {
    match country {
        Us => "US",
        Ca => "CA",
        Mx => "MX",
    }
}

pub(crate) fn country(code: &str) -> Result<Jurisdiction, CoverageFault> {
    COUNTRIES
        .into_iter()
        .find(|c| country_code(*c) == code)
        .ok_or_else(|| CoverageFault::Country(code.to_owned()))
}

// Keep a single catch-all bin even when an undocumented code and NULL coexist.
fn class(code: &str) -> &'static str {
    match NetClass::from_narn_code(code) {
        NetClass::Main => "M",
        NetClass::PassingSiding => "S",
        NetClass::Yard => "Y",
        NetClass::MinorIndustrialLead => "O",
        NetClass::MajorIndustrialLead => "I",
        NetClass::OutOfService => "X",
        NetClass::Abandoned => "A",
        NetClass::AbandonedRemoved => "R",
        NetClass::Trail => "T",
        NetClass::Unconfirmed(_) => "Unconfirmed",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverageFault {
    Country(String),
    DuplicateArc(u32),
    UnknownArc(u32),
    MissingLength(u32),
    InvalidMeasures(LinkId),
    InvalidParent,
    InvalidAttribution,
    Overflow,
    UnsupportedProjection,
    Read(MemberRole, ReadRefusal),
    ReleaseMismatch,
    ProjectionMismatch,
    Projection(ProjectFault),
    Schema(SchemaError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSupport {
    pub use_scope: &'static str,
    pub manifest: ReleaseSetManifest,
    pub admitted: AdmittedInputs,
    pub coherence: Coherence,
    pub ceiling: Ceiling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ceiling {
    Coherent,
    /// §11.4 discovery scope. Certifies only the captured source intervals.
    M0ExactPin,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NarnParity {
    Unavailable,
    Pass,
    Fail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NoSourceArcs,
    Uncovered,
    ZeroLengthLink,
    GeodesicMiles,
    MixedRelease,
    /// A passing non-US country is also omitted in the US-only scope.
    PeerFailed(Jurisdiction),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail { reasons: Vec<Failure> },
}

/// Scope implied by coverage alone. Admission and parity must still be
/// checked independently by GATE-NET-CARRIER.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    UsOnly,
    Blocked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageDisposition {
    Included,
    Blocking,
    Omitted {
        country: Jurisdiction,
        reasons: Vec<Failure>,
        fallback: Scope,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountryCoverageRow {
    pub country: Jurisdiction,
    pub lines: ReleaseId,
    pub nodes: ReleaseId,
    /// None for excerpt diagnostics. Never infer a manifest from a snapshot.
    pub support: Option<ReleaseSupport>,
    pub provisional_identity: bool,
    pub coverage: CarrierCoverage,
    pub by_net: BTreeMap<&'static str, CarrierCoverage>,
    pub lengths: LengthCheck,
    pub geodesic_mm: u64,
    pub zero_length_links: u64,
    pub parity: NarnParity,
    pub verdict: Verdict,
    pub disposition: CoverageDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageReport {
    pub rows: BTreeMap<Jurisdiction, CountryCoverageRow>,
    pub coverage_scope: Scope,
    pub projection: Option<ProjectionReceipt>,
    pub residuals: BTreeMap<RespondentState, Residual>,
}

/// A second parent recorded on existing projected links. Its source
/// measures are independent of the distances along those links.
pub struct ParentArc {
    pub key: SourceKey,
    pub country: Jurisdiction,
    pub net: String,
    pub length: Mm,
    pub footprints: Vec<(LinkId, Footprint)>,
}

/// A captured carrier, not an admission. Only [project] supplies a projection
/// receipt and release support.
pub struct Captured<'a> {
    pub lines: &'a ReleaseId,
    pub nodes: &'a ReleaseId,
    pub arcs: &'a [SourceArc],
    pub carrier: &'a Carrier,
    pub geodesic: &'a BTreeMap<u32, Mm>,
}

fn add(a: &mut u64, b: u64) -> Result<(), CoverageFault> {
    *a = a.checked_add(b).ok_or(CoverageFault::Overflow)?;
    Ok(())
}

fn empty(lines: &ReleaseId) -> CarrierCoverage {
    CarrierCoverage {
        source_arc_mm: 0,
        covered_mm: 0,
        uncovered: vec![],
        overlaps: vec![],
        by_parent: BTreeMap::from([(lines.source.clone(), (0, 0))]),
        routed_mm: 0,
        closed_components: 0,
        self_loops: 0,
        parallel_pairs: 0,
    }
}

impl CountryCoverageRow {
    fn new(c: Jurisdiction, input: &Captured<'_>, support: Option<&ReleaseSupport>) -> Self {
        Self {
            country: c,
            lines: input.lines.clone(),
            nodes: input.nodes.clone(),
            support: support.cloned(),
            provisional_identity: c == Mx,
            coverage: empty(input.lines),
            by_net: NET_CLASSES
                .into_iter()
                .map(|k| (k, empty(input.lines)))
                .collect(),
            lengths: LengthCheck::default(),
            geodesic_mm: 0,
            zero_length_links: 0,
            // Only NarnProjector::coverage can add an authorized source
            // replay. A complete union alone has no raw attribute evidence.
            parity: NarnParity::Unavailable,
            verdict: Verdict::Pass,
            disposition: CoverageDisposition::Included,
        }
    }

    /// Re-evaluate the measured carrier independently of any parity verdict.
    pub fn coverage_verdict(&self) -> Verdict {
        let mut reasons = Vec::new();
        if self.lengths.arcs == 0 {
            reasons.push(Failure::NoSourceArcs);
        }
        if self.coverage.covered_mm != self.coverage.source_arc_mm
            || !self.coverage.uncovered.is_empty()
        {
            reasons.push(Failure::Uncovered);
        }
        if !self.lengths.passes() {
            reasons.push(Failure::GeodesicMiles);
        }
        if self.zero_length_links > 0 {
            reasons.push(Failure::ZeroLengthLink);
        }
        if self
            .support
            .as_ref()
            .is_some_and(|s| s.ceiling == Ceiling::Mixed)
        {
            reasons.push(Failure::MixedRelease);
        }
        if reasons.is_empty() {
            Verdict::Pass
        } else {
            Verdict::Fail { reasons }
        }
    }
}

fn dispositions(rows: &mut BTreeMap<Jurisdiction, CountryCoverageRow>) -> Scope {
    let blocked = rows[&Us].verdict != Verdict::Pass;
    let failed = [Ca, Mx]
        .into_iter()
        .find(|c| rows[c].verdict != Verdict::Pass);
    for (&c, row) in rows {
        row.disposition = match (c, &row.verdict, failed) {
            (Us, Verdict::Fail { .. }, _) => CoverageDisposition::Blocking,
            (Us, _, _) | (_, _, None) => CoverageDisposition::Included,
            (_, verdict, Some(peer)) => CoverageDisposition::Omitted {
                country: c,
                reasons: match verdict {
                    Verdict::Fail { reasons } => reasons.clone(),
                    Verdict::Pass => vec![Failure::PeerFailed(peer)],
                },
                fallback: Scope::UsOnly,
            },
        };
    }
    if blocked {
        if cfg!(feature = "mut-country-us-fallback") {
            eprintln!("MUTANT_ACTIVATED: mut-country-us-fallback (US failure downgraded)");
            return Scope::UsOnly;
        }
        Scope::Blocked
    } else if failed.is_some() {
        Scope::UsOnly
    } else {
        Scope::All
    }
}

// Attribute each source interval to its NET bin once, then aggregate the bins.
// Routed length remains zero on this coverage graph. In particular, two parent
// footprints on one link are not two traversals of the link.
fn merge(total: &mut CarrierCoverage, part: &CarrierCoverage) -> Result<(), CoverageFault> {
    add(&mut total.source_arc_mm, part.source_arc_mm)?;
    add(&mut total.covered_mm, part.covered_mm)?;
    add(&mut total.routed_mm, part.routed_mm)?;
    total.uncovered.extend_from_slice(&part.uncovered);
    total.overlaps.extend_from_slice(&part.overlaps);
    for (source, &(length, covered)) in &part.by_parent {
        let entry = total.by_parent.entry(source.clone()).or_default();
        add(&mut entry.0, length)?;
        add(&mut entry.1, covered)?;
    }
    for (count, n) in [
        (&mut total.closed_components, part.closed_components),
        (&mut total.self_loops, part.self_loops),
        (&mut total.parallel_pairs, part.parallel_pairs),
    ] {
        *count = count.checked_add(n).ok_or(CoverageFault::Overflow)?;
    }
    Ok(())
}

type Rows = BTreeMap<Jurisdiction, CountryCoverageRow>;

fn bin<'a>(rows: &'a mut Rows, c: Jurisdiction, net: &str) -> &'a mut CarrierCoverage {
    rows.get_mut(&c)
        .expect("enrolled country")
        .by_net
        .get_mut(class(net))
        .expect("NET class")
}

fn census(rows: &mut Rows, carrier: &Carrier) -> Result<(), CoverageFault> {
    let counts = &carrier.census;
    for (which, map) in [
        (0, &counts.closed_components),
        (1, &counts.self_loops),
        (2, &counts.parallel_pairs),
    ] {
        for ((code, k), &n) in map {
            let b = bin(rows, country(code)?, k);
            let slot = match which {
                0 => &mut b.closed_components,
                1 => &mut b.self_loops,
                _ => &mut b.parallel_pairs,
            };
            *slot = slot
                .checked_add(u32::try_from(n).map_err(|_| CoverageFault::Overflow)?)
                .ok_or(CoverageFault::Overflow)?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct LinkSupport {
    length: u64,
    countries: BTreeSet<Jurisdiction>,
}

fn parent_lengths(
    rows: &mut Rows,
    links: &BTreeMap<LinkId, LinkSupport>,
    parents: &[ParentArc],
) -> Result<(), CoverageFault> {
    let mut seen = BTreeSet::new();
    for parent in parents {
        if !seen.insert(&parent.key)
            || parent.length.get() == 0
            || parent.key.release.source == rows[&parent.country].lines.source
            || !matches!(
                (parent.country, &parent.key.key),
                (Ca, NativeKey::NrwnNid(_)) | (Mx, NativeKey::AttrapiFeature(_))
            )
        {
            return Err(CoverageFault::InvalidParent);
        }
        let mut spans = Vec::new();
        for (id, fp) in &parent.footprints {
            let link = links.get(id).ok_or(CoverageFault::InvalidParent)?;
            if fp.key != parent.key
                || !link.countries.contains(&parent.country)
                || fp.s0 >= fp.s1
                || fp.s1.get() > link.length
                || fp.source_range.from >= fp.source_range.to
                || fp.source_range.to > parent.length
            {
                return Err(CoverageFault::InvalidParent);
            }
            spans.push((fp.source_range.from.get(), fp.source_range.to.get()));
        }
        let mut covered = 0;
        carrier::sweep(parent.length.get(), &spans, |range, depth| {
            if depth > 0 {
                covered += range.length().get();
            }
        })
        .map_err(CoverageFault::Schema)?;
        // The M0 denominator is the NARN inventory. Report NRWN and ATTRAPI
        // under their own parents without extending that denominator.
        let totals = bin(rows, parent.country, &parent.net)
            .by_parent
            .entry(parent.key.release.source.clone())
            .or_default();
        add(&mut totals.0, parent.length.get())?;
        add(&mut totals.1, covered)?;
    }
    Ok(())
}

impl Captured<'_> {
    /// Measure the carrier without conferring admission, parity or a release.
    pub fn observe(
        &self,
        parents: &[ParentArc],
        assignments: &[Attribution],
    ) -> Result<CoverageReport, CoverageFault> {
        self.measure(None, None, parents, assignments)
    }

    fn measure(
        &self,
        graph: Option<&Graph>,
        support: Option<&ReleaseSupport>,
        parents: &[ParentArc],
        assignments: &[Attribution],
    ) -> Result<CoverageReport, CoverageFault> {
        let mut rows: Rows = COUNTRIES
            .into_iter()
            .map(|c| (c, CountryCoverageRow::new(c, self, support)))
            .collect();
        let mut inventory = BTreeMap::new();
        for arc in self.arcs {
            let c = country(&arc.country)?;
            if inventory.insert(arc.key, (arc, c, Vec::new())).is_some() {
                return Err(CoverageFault::DuplicateArc(arc.key));
            }
        }
        let mut links = BTreeMap::new();
        for link in &self.carrier.links {
            if graph.is_some_and(|g| g.edges().binary_search_by_key(&link.id, |e| e.0).is_err()) {
                continue;
            }
            if link.arcs.is_empty() || link.arcs.len() != link.measures.len() {
                return Err(CoverageFault::InvalidMeasures(link.id));
            }
            let mut support = LinkSupport::default();
            for (&(key, _), range) in link.arcs.iter().zip(&link.measures) {
                let (arc, c, parts) = inventory
                    .get_mut(&key)
                    .ok_or(CoverageFault::UnknownArc(key))?;
                if range.from > range.to || range.to > arc.length {
                    return Err(CoverageFault::InvalidMeasures(link.id));
                }
                add(&mut support.length, range.to.get() - range.from.get())?;
                support.countries.insert(*c);
                parts.push((range.from.get(), range.to.get()));
            }
            if support.length == 0 {
                for c in &support.countries {
                    rows.get_mut(c).expect("enrolled").zero_length_links += 1;
                }
            }
            if !parents.is_empty() && links.insert(link.id, support).is_some() {
                return Err(CoverageFault::InvalidMeasures(link.id));
            }
        }
        for (&key, (arc, c, parts)) in &inventory {
            let row = rows.get_mut(c).expect("enrolled");
            let measured = *self
                .geodesic
                .get(&key)
                .ok_or(CoverageFault::MissingLength(key))?;
            row.lengths.add(measured, arc.length);
            add(&mut row.geodesic_mm, measured.get())?;
            let b = bin(&mut rows, *c, arc.net.as_deref().unwrap_or_default());
            let source = || SourceKey {
                release: self.lines.clone(),
                key: NativeKey::FraArc(key),
            };
            let length = arc.length.get();
            add(&mut b.source_arc_mm, length)?;
            let mut covered = 0;
            let mut spans = parts.as_slice();
            let raw = [(0, length)];
            if cfg!(feature = "mut-country-raw-rows") {
                if spans != raw {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-country-raw-rows (read raw rows instead of projected links)"
                    );
                }
                spans = &raw;
            }
            carrier::sweep(length, spans, |range, depth| {
                if depth == 0 {
                    b.uncovered.push((source(), range));
                } else {
                    covered += range.length().get();
                    if depth > 1 {
                        b.overlaps
                            .push((source(), range, u8::try_from(depth).unwrap_or(u8::MAX)));
                    }
                }
            })
            .map_err(CoverageFault::Schema)?;
            if cfg!(feature = "mut-country-sum-footprints")
                && covered < spans.iter().map(|(a, z)| z - a).sum::<u64>()
            {
                eprintln!("MUTANT_ACTIVATED: mut-country-sum-footprints (duplicate offsets gap)");
                covered = spans.iter().map(|(a, z)| z - a).sum();
            }
            add(&mut b.covered_mm, covered)?;
            let totals = b
                .by_parent
                .get_mut(&self.lines.source)
                .expect("lines source");
            add(&mut totals.0, length)?;
            add(&mut totals.1, covered)?;
        }
        census(&mut rows, self.carrier)?;
        parent_lengths(&mut rows, &links, parents)?;
        for row in rows.values_mut() {
            for part in row.by_net.values() {
                merge(&mut row.coverage, part)?;
            }
            row.coverage.uncovered.sort();
            row.coverage.overlaps.sort();
            row.verdict = row.coverage_verdict();
        }
        let coverage_scope = dispositions(&mut rows);
        let residuals = residual::tabulate(&rows, assignments, |k| {
            inventory.get(&k).map(|(arc, c, _)| (*c, arc.length))
        })?;
        Ok(CoverageReport {
            rows,
            coverage_scope,
            projection: None,
            residuals,
        })
    }
}

/// HYPOTHESIS: the coverage read uses the registered verb as its use scope.
/// An admission for a different use on the same snapshot cannot authorize it.
pub const READ_SCOPE: &str = "net.coverage";

/// Exact canonical members behind a BD-0036 projection. The caller supplies
/// the gate resolved for this release and both member paths. Re-authorize
/// before touching the tables, then check the registered interpretation.
pub struct ReleasePin<'a> {
    pub gate: &'a ReadGate,
    pub lines_path: &'a str,
    pub nodes_path: &'a str,
    pub manifest: &'a ReleaseSetManifest,
    pub receipt: &'a CoherenceReceipt,
    pub lines: &'a frr_ingest::CanonicalTable<frr_ingest::narn::NarnArc>,
    pub nodes: &'a frr_ingest::CanonicalTable<frr_ingest::narn::NarnNode>,
}

impl ReleasePin<'_> {
    /// The live authority check shared by full resolution and reads
    /// through a borrowed, already validated immutable projection.
    pub(crate) fn authorize_members(
        &self,
        p: &CarrierProjector<'_>,
        request: &ProjectionRequest,
        scope: &'static str,
    ) -> Result<[&AdmissionReceipt; 2], CoverageFault> {
        // Resolve the cut and authorize both members for this use before
        // inspecting either table. SourceRelease is a selector, never a grant.
        if !matches!(request.as_of.information(), InformationCut::TwinRecord) {
            return Err(CoverageFault::Projection(ProjectFault::Read(
                crate::ledger::ReadFault::InformationCut,
            )));
        }
        crate::ceiling::within_ceiling(request.lane_ceiling, &p.carrier_taint)
            .map_err(|fault| CoverageFault::Projection(ProjectFault::Ceiling(fault)))?;
        let read = |role, path: &str, snapshot| {
            let member = self
                .manifest
                .members
                .get(&role)
                .ok_or(CoverageFault::ReleaseMismatch)?;
            self.gate
                .read_member(path, snapshot, scope, *member)
                .map_err(|e| CoverageFault::Read(role, e))
        };
        let lines = read(MemberRole::NarnLines, self.lines_path, p.lines.snapshot)?;
        let nodes = read(MemberRole::NarnNodes, self.nodes_path, p.nodes.snapshot)?;
        let cutoff = request.as_of.cutoff();
        if lines.anchor().first_known_at() > cutoff
            || nodes.anchor().first_known_at() > cutoff
            || self.receipt.lines.retrieved_at_ms > cutoff.get()
            || self.receipt.nodes.retrieved_at_ms > cutoff.get()
        {
            return Err(CoverageFault::ReleaseMismatch);
        }
        Ok([lines, nodes])
    }

    pub(crate) fn resolve_for(
        &self,
        p: &CarrierProjector<'_>,
        request: &ProjectionRequest,
        scope: &'static str,
    ) -> Result<ReleaseSupport, CoverageFault> {
        let [lines, nodes] = self.authorize_members(p, request, scope)?;
        let admitted = p.admitted;
        let m = self.manifest;
        let r = self.receipt;
        if !r.verify()
            || r.manifest(m.expected_predecessor, m.expected_roster) != *m
            || admitted.release_set != m.id()
            || admitted.coherence.0 != m.coherence.0
            || admitted.members.len() != 2
            || m.members.len() != 2
            || !self.lines.verify()
            || !self.nodes.verify()
            || r.lines.table != self.lines.digest.0.to_string()
            || r.lines.rows != self.lines.rows.len() as u64
            || r.nodes.table != self.nodes.digest.0.to_string()
            || r.nodes.rows != self.nodes.rows.len() as u64
        {
            return Err(CoverageFault::ReleaseMismatch);
        }
        for (role, receipt, release, evidence, interpretation) in [
            (
                MemberRole::NarnLines,
                lines,
                p.lines,
                &r.lines,
                Interpretation {
                    snapshot: p.lines.snapshot,
                    parser: NarnLinesParser.version(),
                    schema: narn::lines_schema(),
                    canonical: self.lines.digest,
                },
            ),
            (
                MemberRole::NarnNodes,
                nodes,
                p.nodes,
                &r.nodes,
                Interpretation {
                    snapshot: p.nodes.snapshot,
                    parser: NarnNodesParser.version(),
                    schema: narn::nodes_schema(),
                    canonical: self.nodes.digest,
                },
            ),
        ] {
            let member = admitted
                .members
                .get(&role)
                .ok_or(CoverageFault::ReleaseMismatch)?;
            if m.members.get(&role) != Some(&member.admission)
                || member.admission.0.to_string() != evidence.admission
                || member.snapshot != Some(release.snapshot)
                || release.snapshot.0.to_string() != evidence.snapshot
                || release.source != interpretation.schema.source
                || member.admission != receipt.id()
                || member.interpretation != receipt.interpretation()
                || member.interpretation != interpretation.id()
                || release
                    .data_edit
                    .is_some_and(|d| d.get() != evidence.data_last_edit_ms)
            {
                return Err(CoverageFault::ReleaseMismatch);
            }
        }
        let (arcs, nodes) = crate::narn::sources(&self.lines.rows, &self.nodes.rows)
            .map_err(|_| CoverageFault::ReleaseMismatch)?;
        if arcs != p.arcs
            || crate::narn::lengths(&self.lines.rows)
                .map_err(|_| CoverageFault::ReleaseMismatch)?
                .0
                != *p.geodesic
        {
            return Err(CoverageFault::ReleaseMismatch);
        }
        p.arcs
            .iter()
            .try_fold(0u64, |a, b| a.checked_add(b.length.get()))
            .ok_or(CoverageFault::Overflow)?;
        let (carrier, parts) = match request.level {
            Level::Meso => (p.carrier, p.arcs),
            Level::Macro if carrier::macro_arcs(p.arcs) == p.macro_arcs => {
                (p.macro_carrier, p.macro_arcs)
            }
            Level::Macro => return Err(CoverageFault::ReleaseMismatch),
            Level::Micro => return Err(CoverageFault::UnsupportedProjection),
        };
        if !carrier.matches_release(
            p.lines,
            p.nodes,
            parts,
            &nodes,
            matches!(request.selection, NetSelection::ValidAt { .. }),
        ) {
            return Err(CoverageFault::ReleaseMismatch);
        }
        Ok(ReleaseSupport {
            use_scope: scope,
            manifest: m.clone(),
            admitted: admitted.clone(),
            coherence: r.coherence.clone(),
            ceiling: match &r.coherence {
                Coherence::Coherent { .. } => Ceiling::Coherent,
                Coherence::StructuralOnly => Ceiling::M0ExactPin,
                Coherence::Mixed { .. } => Ceiling::Mixed,
            },
        })
    }
}

/// Produce the three carrier rows for one exact read of the enrolled set.
/// Refuse macro, dated or partial requests instead of silently widening them.
/// Intersect source footprints with the graph the projector actually returned
/// and require the partition to reproduce its aggregate receipt.
pub fn project(
    projector: &CarrierProjector<'_>,
    ledger: &Ledger,
    request: &ProjectionRequest,
    pin: &ReleasePin<'_>,
    parents: &[ParentArc],
    assignments: &[Attribution],
) -> Result<CoverageReport, CoverageFault> {
    let mut codes: Vec<_> = request.region.0.split(',').collect();
    codes.sort_unstable();
    if request.level != Level::Meso
        || !matches!(request.mode, ViewMode::Record)
        || !matches!(request.selection, NetSelection::AsKnown)
        || codes != ["CA", "MX", "US"]
    {
        return Err(CoverageFault::UnsupportedProjection);
    }
    let support = pin.resolve_for(projector, request, READ_SCOPE)?;
    let (graph, receipt) = projector
        .record(ledger, request, Some(pin))
        .map_err(CoverageFault::Projection)?
        .into_parts();
    let input = Captured {
        lines: projector.lines,
        nodes: projector.nodes,
        carrier: projector.carrier,
        arcs: projector.arcs,
        geodesic: projector.geodesic,
    };
    let mut report = input.measure(Some(&graph), Some(&support), parents, assignments)?;
    let mut all = empty(projector.lines);
    for row in report.rows.values() {
        merge(&mut all, &row.coverage)?;
    }
    all.uncovered.sort();
    all.overlaps.sort();
    all.by_parent.retain(|k, _| k == &projector.lines.source);
    if all != receipt.coverage
        || receipt.coherence != support.admitted.coherence
        || receipt.admitted_inputs != support.admitted.digest()
        || receipt.snapshots != [projector.lines.snapshot, projector.nodes.snapshot]
    {
        return Err(CoverageFault::ProjectionMismatch);
    }
    report.projection = Some(receipt);
    Ok(report)
}

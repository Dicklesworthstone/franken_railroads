//! The projector (BD-0036 scope 4; plan §12.5). This first slice covers
//! `Level::Macro`, `ViewMode::Record` and `NetSelection::AsKnown` over a
//! built carrier, and refuses every other level, mode and selection.
//!
//! The graph holds the selected links as edges between their end anchors. It
//! carries no spans: a span names a geometry version, and the carrier mints
//! none yet. A link is selected when any of its source arcs lies in a country
//! the request's region names. HYPOTHESIS: the plan's `Region` is Train
//! Sheet's (§15) and has no grammar yet, so this slice reads it as
//! comma-separated two-letter country codes and refuses anything else.
//!
//! The record view reads the ledger's current claims (twin-record cut) on the
//! requested attributes whose subject is an anchor, span or point of the
//! graph. A `Synthetic` claim never enters the record view (PO-NET-5).
//! `Realized<T>` has no conversion into a claim, so a synthetic claim is the
//! only way a realization could reach the ledger.
//!
//! The receipt's `admitted_inputs` and `coherence` come from the release-set
//! manifest through [`AdmittedInputs`]; a carrier whose lines or nodes snapshot
//! is not the admitted member's is refused (test 15). Receipt fields with no
//! producer in this crate are the caller's inputs and
//! are never invented here: the resolved evidence cut (§6.3), the carrier
//! inputs' taint and the staleness report. `attestations` and `linkage` are
//! empty because this slice reads no attestation and links no point objects
//! (A5).
//!
//! The plan's `Projector::project` returns §31's `Refusal` envelope. That
//! envelope names a binding rule and a tick interval the projector does not
//! have, so this returns a typed [`ProjectFault`]. The surface wraps
//! [`ProjectFault::code`].

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{ContentHash, key::Sha256, lane::Taint, quantity::Mm, refusal::RefusalCode};
use frr_net_schema::{
    ConservationReport, Counts, Determinism, EvidenceClass, EvidenceColour, EvidenceCutId, Graph,
    Ledger, Level, LinkId, LinkShape, NetClaim, NetSelection, ProjectionReceipt, ProjectionRequest,
    Region, ReleaseId, SchemaError, Staleness, Subject, TopologyLineage, ViewMode,
};
use frr_src::admission::MemberRole;

use crate::{
    admitted::AdmittedInputs,
    carrier::{self, Carrier, Census, SourceArc},
    ceiling::{CeilingRefusal, within_ceiling},
    geodesy::LengthCheck,
    ledger::{LedgerStore, ReadFault},
};

const MERKLE_TAG: &[u8] = b"frr.net.projection_merkle.v1\0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFault {
    /// A level, view mode, selection or region this slice does not project.
    Unsupported(&'static str),
    /// A selected arc has no geodesic length (step 6).
    MissingLength(u32),
    /// The manifest does not admit the carrier's input for this role: the
    /// member is absent, or its admission binds another snapshot.
    Unadmitted(MemberRole),
    /// The read set's lane exceeds the request's ceiling.
    Ceiling(CeilingRefusal),
    /// The ledger refused the request's information cut.
    Read(ReadFault),
    Schema(SchemaError),
}

impl ProjectFault {
    /// The registered refusal code, where one is registered. Only the lane
    /// ceiling has one (RC-330); the others await registration.
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Ceiling(refusal) => refusal.code(),
            _ => None,
        }
    }
}

impl From<SchemaError> for ProjectFault {
    fn from(fault: SchemaError) -> Self {
        Self::Schema(fault)
    }
}

pub trait Projector {
    fn project(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault>;
}

/// A built carrier and the receipt inputs this crate does not produce.
#[derive(Clone, Debug)]
pub struct CarrierProjector<'a> {
    pub carrier: &'a Carrier,
    /// The source arcs the carrier was built from.
    pub arcs: &'a [SourceArc],
    /// Step 6's geodesic length of each arc, by `FRAARCID`.
    pub geodesic: &'a BTreeMap<u32, Mm>,
    pub lines: &'a ReleaseId,
    pub nodes: &'a ReleaseId,
    /// The BD-0032.2 manifest's members, resolved against their admissions.
    pub admitted: &'a AdmittedInputs,
    /// The §6.3 cut the caller resolved for the request before any read.
    pub cut: EvidenceCutId,
    /// The carrier inputs' own taint.
    pub carrier_taint: Taint,
    pub staleness: Staleness,
}

fn countries(region: &Region) -> Result<BTreeSet<&str>, ProjectFault> {
    let codes: BTreeSet<&str> = region.0.split(',').collect();
    let country = |code: &&str| code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase());
    if codes.iter().all(country) {
        Ok(codes)
    } else {
        Err(ProjectFault::Unsupported("region"))
    }
}

impl Projector for CarrierProjector<'_> {
    fn project(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        if !matches!(req.level, Level::Macro) {
            return Err(ProjectFault::Unsupported("level"));
        }
        if !matches!(req.mode, ViewMode::Record) {
            return Err(ProjectFault::Unsupported("view mode"));
        }
        if !matches!(req.selection, NetSelection::AsKnown) {
            return Err(ProjectFault::Unsupported("selection"));
        }
        for (role, release) in [
            (MemberRole::NarnLines, self.lines),
            (MemberRole::NarnNodes, self.nodes),
        ] {
            let member = self.admitted.members.get(&role);
            if member.and_then(|m| m.snapshot) != Some(release.snapshot) {
                return Err(ProjectFault::Unadmitted(role));
            }
        }
        let countries = countries(&req.region)?;
        let arcs: Vec<SourceArc> = self
            .arcs
            .iter()
            .filter(|a| countries.contains(a.country.as_str()))
            .cloned()
            .collect();
        let keys: BTreeSet<u32> = arcs.iter().map(|a| a.key).collect();

        let mut anchors = BTreeSet::new();
        let mut edges = Vec::new();
        for link in &self.carrier.links {
            if !link.arcs.iter().any(|(key, _)| keys.contains(key)) {
                continue;
            }
            let (from, to) = match link.shape {
                LinkShape::Open { from, to } => (from, to),
                LinkShape::Closed { at, .. } => (at, at),
            };
            anchors.extend([from, to]);
            edges.push((link.id, from, to));
        }
        let graph = Graph::new(
            Level::Macro,
            anchors.into_iter().collect(),
            edges,
            Vec::new(),
        )?;

        let links: BTreeSet<LinkId> = graph.edges().iter().map(|e| e.0).collect();
        let on_graph = |subject: &Subject| match subject {
            Subject::Anchor(anchor) => graph.anchors().binary_search(anchor).is_ok(),
            Subject::Span(span) => links.contains(&span.link().link),
            Subject::Point(point) => links.contains(&point.link.link),
            _ => false,
        };
        let read: Vec<&NetClaim> = ledger
            .current(&req.as_of)
            .map_err(ProjectFault::Read)?
            .into_iter()
            .filter(|c| {
                req.attrs.0.contains(&c.attr)
                    && c.evidence != EvidenceClass::Synthetic
                    && on_graph(&c.subject)
            })
            .collect();
        let taint = read
            .iter()
            .fold(self.carrier_taint.clone(), |t, c| t.join(c.taint()));
        within_ceiling(req.lane_ceiling, &taint).map_err(ProjectFault::Ceiling)?;

        let keep = |map: &BTreeMap<(String, String), u64>| -> BTreeMap<(String, String), u64> {
            map.iter()
                .filter(|((country, _), _)| countries.contains(country.as_str()))
                .map(|(k, v)| (k.clone(), *v))
                .collect()
        };
        let census = Census {
            closed_components: keep(&self.carrier.census.closed_components),
            self_loops: keep(&self.carrier.census.self_loops),
            parallel_pairs: keep(&self.carrier.census.parallel_pairs),
        };
        let footprints = self.carrier.footprints(&arcs);
        let coverage = carrier::coverage(self.lines, &arcs, &footprints, &census)?;
        let mut lengths = LengthCheck::default();
        for arc in &arcs {
            let geodesic = self
                .geodesic
                .get(&arc.key)
                .ok_or(ProjectFault::MissingLength(arc.key))?;
            lengths.add(*geodesic, arc.length);
        }
        // HYPOTHESIS: the receipt has no length-check field, so a failing
        // step 6 check fails conservation.
        let unexplained = coverage.source_arc_mm.saturating_sub(coverage.covered_mm);
        let conservation = ConservationReport {
            source_mm: coverage.source_arc_mm,
            projected_mm: coverage.covered_mm,
            unexplained_mm: unexplained,
            within_tolerance: unexplained == 0 && lengths.passes(),
        };

        // HYPOTHESIS: the plan fixes no tree shape; this is a flat digest
        // over the graph and each read claim in id order.
        let mut merkle = MERKLE_TAG.to_vec();
        merkle.extend_from_slice(graph.digest().as_bytes());
        for claim in &read {
            merkle.extend_from_slice(ContentHash::hash(&claim.canonical_bytes()).as_bytes());
        }
        let snapshots = vec![self.lines.snapshot, self.nodes.snapshot];
        let receipt = ProjectionReceipt {
            request: Sha256(*ContentHash::hash(&req.canonical_bytes()).as_bytes()),
            twin_version: ledger.version(),
            snapshots: snapshots.clone(),
            recipes: read
                .iter()
                .filter_map(|c| c.provenance.transformation())
                .collect(),
            evidence_cut: self.cut,
            admitted_inputs: self.admitted.digest(),
            attestations: Vec::new(),
            merkle_root: Sha256(*ContentHash::hash(&merkle).as_bytes()),
            taint,
            color_floor: read
                .iter()
                .map(|c| c.color())
                .min_by_key(|c| c.rank())
                .unwrap_or(EvidenceColour::Unrated),
            staleness: self.staleness.clone(),
            counts: Counts {
                anchors: graph.anchors().len() as u64,
                links: graph.edges().len() as u64,
                claims: read.len() as u64,
                refused: 0,
            },
            coverage,
            conservation,
            det: Determinism::D0,
            linkage: Vec::new(),
            topology_lineage: TopologyLineage::RealAdjacency { snapshots },
            coherence: self.admitted.coherence,
        };
        Ok((graph, receipt))
    }
}

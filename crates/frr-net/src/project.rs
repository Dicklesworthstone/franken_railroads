//! The projector (BD-0036 scope 4; plan §12.5). This slice covers
//! `Level::Meso` and `Level::Macro`, `ViewMode::Record`, and
//! `NetSelection::AsKnown` and `ValidAt` over a built carrier, and refuses
//! every other level, mode and selection. Exact release replay additionally
//! requires the scoped admissions and source mirror in [`crate::parity`].
//!
//! `ValidAt { t }` reads the same current claims, then keeps those whose
//! valid window holds at `t` (§6.3 membership, [`valid_at`]). A claim
//! inactive at `t` is left out. One whose membership is unresolved, for
//! instance an end bound known only to a range containing `t`, or
//! conflicted, is withheld and counted in `counts.refused`. The caller
//! resolves `t` ([`ValidAtInputs`]); a request without that resolution, or
//! with one for another instant, is refused. The graph is the carrier's at
//! every instant: links carry no dated lifecycle yet.
//!
//! Meso is the full carrier (§12.6 A9: "carrier links"). Macro is the carrier
//! built over [`carrier::macro_arcs`], the main lines and major industrial
//! leads, so its links run between major junctions, terminals and borders;
//! its coverage and conservation are over that subset's arcs. Anchor IDs are
//! one formula over the nodes release, so a macro anchor is the meso anchor
//! of the same node.
//!
//! The graph holds the selected links as edges between their end anchors.
//! The record graph carries no spans. Dated projections additionally measure
//! coverage from their partition of the versioned corridor on each link.
//! A link is selected when any of its source arcs lies in a country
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
//! inputs' taint and the staleness report. No point inventory is read on
//! the carrier-only path. Its four denominators count zero observations
//! and have no precision audit. [`crate::linkage`] measures the admitted
//! inventories separately and binds their scopes to the projected record.
//!
//! [`CarrierProjector::try_project`] returns a typed [`ProjectFault`]. The
//! schema's [`Projector`] trait surfaces each fault as its registered §31
//! refusal ([`ProjectFault::refusal`]):
//! - the lane ceiling is RC-330;
//! - an ineligible cut, or an input outside the admitted manifest, is RC-250;
//! - inconsistent caller inputs are RC-543;
//! - a level, mode, selection or region this slice does not serve is RC-620
//!   ("Claim projection refused for the requested scope or surface").
//!   HYPOTHESIS: RC-620 is a Gym-family row; the catalogue has no Roadbed
//!   projection row.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use frr_claim::{EvidenceRead, Membership, claim::registered_refusal_by_code, valid_at};
use frr_core::{
    ContentHash,
    key::Sha256,
    lane::Taint,
    quantity::Mm,
    refusal::{Refusal, RefusalCode},
    time::{CivilInstant, UtcMillis},
};
use frr_net_schema::{
    ConservationReport, Counts, Determinism, EvidenceColour, EvidenceCutId, Graph, Ledger, Level,
    LinkId, LinkShape, NetClaim, NetSelection, ProjectionReceipt, ProjectionRequest, Projector,
    Region, ReleaseId, SchemaError, Staleness, Subject, TopologyLineage, ViewMode,
};
use frr_src::admission::MemberRole;

use crate::{
    admitted::AdmittedInputs,
    carrier::{self, Carrier, Census, SourceArc},
    ceiling::{CeilingRefusal, ReadSetFault, read_set},
    coverage::ReleasePin,
    facility::{self, FacilityBinding, RecordProjection},
    geodesy::LengthCheck,
    ledger::{LedgerStore, ReadFault},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFault {
    /// A level, view mode, selection or region this slice does not project.
    Unsupported(&'static str),
    /// A `ValidAt` request without the caller's resolution of its instant,
    /// or with a resolution of another instant.
    UnresolvedInstant,
    /// A selected arc has no geodesic length (step 6).
    MissingLength(u32),
    /// Two distinct source witnesses would share the same facility ID.
    FacilityCollision(frr_net_schema::FacilityId),
    /// The manifest does not admit the carrier's input for this role: the
    /// member is absent, or its admission binds another snapshot.
    Unadmitted(MemberRole),
    /// Principal no longer authorized for this request.
    AccessDenied,
    /// The current admission does not authorize this member for this use.
    UseDenied(MemberRole),
    /// The resolved pin, member interpretation or cut does not match the read.
    ReleaseMismatch,
    /// The read set's lane exceeds the request's ceiling.
    Ceiling(CeilingRefusal),
    /// The ledger refused the request's information cut.
    Read(ReadFault),
    Schema(SchemaError),
}

impl ProjectFault {
    /// The registered code and the rule that binds it.
    fn row(&self) -> (u16, &'static str) {
        match self {
            Self::Ceiling(_) => (330, "NL-11"),
            Self::Read(_) | Self::Unadmitted(_) | Self::ReleaseMismatch => (250, "§6.3"),
            Self::AccessDenied => (302, "§12.5"),
            Self::UseDenied(_) => (306, "OD-01"),
            Self::MissingLength(_) | Self::Schema(_) | Self::FacilityCollision(_) => (543, "§12.6"),
            Self::UnresolvedInstant => (543, "§32.4"),
            Self::Unsupported(_) => (620, "§12.5"),
        }
    }

    pub fn code(&self) -> RefusalCode {
        RefusalCode::from_registered(self.row().0).expect("an active catalogue row")
    }

    /// The §31 refusal envelope this fault surfaces as.
    pub fn refusal(&self) -> Box<Refusal> {
        let (code, rule) = self.row();
        registered_refusal_by_code(code, format!("{self:?}"), rule)
    }
}

impl From<SchemaError> for ProjectFault {
    fn from(fault: SchemaError) -> Self {
        Self::Schema(fault)
    }
}

/// A built carrier and the receipt inputs this crate does not produce.
#[derive(Clone, Debug)]
pub struct CarrierProjector<'a> {
    /// The full carrier, served as `Level::Meso`.
    pub carrier: &'a Carrier,
    /// The source arcs the carrier was built from.
    pub arcs: &'a [SourceArc],
    /// The carrier over [`carrier::macro_arcs`], served as `Level::Macro`.
    pub macro_carrier: &'a Carrier,
    /// The source arcs the macro carrier was built from.
    pub macro_arcs: &'a [SourceArc],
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
    /// The caller's resolution of a `NetSelection::ValidAt` instant. `None`
    /// serves `AsKnown` only.
    pub valid_at: Option<ValidAtInputs<'a>>,
}

/// The caller's inputs for a `NetSelection::ValidAt` request: the instant it
/// resolved under its pinned zone rules and operating calendar (§32.4), and
/// the reader that resolves bounded window ends (§6.3). The projector does not
/// resolve civil time itself: an ambiguous or nonexistent local time has no
/// registered refusal yet (`PendingRegistryReview`).
#[derive(Clone, Copy)]
pub struct ValidAtInputs<'a> {
    /// The request's instant, as resolved.
    pub instant: &'a CivilInstant,
    pub at: UtcMillis,
    pub evidence: &'a dyn EvidenceRead,
    /// Authorities resolved at this same cut for the claims being read.
    /// A valid civil instant alone cannot establish an instrument's force.
    pub validity: crate::valid_time::Evidence<'a>,
}

impl ValidAtInputs<'_> {
    pub(crate) fn check_times<'c>(
        self,
        claims: impl IntoIterator<Item = &'c NetClaim>,
    ) -> Result<(), ProjectFault> {
        for claim in claims {
            crate::valid_time::lint(&claim.time.valid, self.validity)
                .map_err(|_| ProjectFault::ReleaseMismatch)?;
        }
        Ok(())
    }
}

impl fmt::Debug for ValidAtInputs<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValidAtInputs")
            .field("instant", self.instant)
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

pub(crate) fn countries(region: &Region) -> Result<BTreeSet<&str>, ProjectFault> {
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
    ) -> Result<(Graph, ProjectionReceipt), Box<Refusal>> {
        self.try_project(ledger, req)
            .map_err(|fault| fault.refusal())
    }
}

/// The graph and evidence actually read by one projection. Source replay
/// includes its feature root and reads no interpreted ledger attributes.
pub(crate) struct Projected<'a> {
    pub graph: Graph,
    pub carrier: &'a Carrier,
    pub arcs: &'a [SourceArc],
    /// A dated projection must account for exactly the emitted spans, even
    /// if a faulty partition silently drops all of them.
    pub span_table: Option<frr_ingest::TableDigest>,
    pub read: Vec<&'a NetClaim>,
    pub refused: u64,
    pub feature_root: Option<ContentHash>,
    pub facility_root: Option<ContentHash>,
    pub taint: Taint,
}

/// The requested physical support, before evaluating temporal claims.
pub(crate) struct Selected<'a> {
    pub carrier: &'a Carrier,
    pub arcs: Vec<SourceArc>,
    pub graph: Graph,
    pub dated: Option<ValidAtInputs<'a>>,
}

/// The graph and read claims in ID order. Keep this identical for receipt
/// production and warm validation, including optional replay and site roots.
fn projection_root(
    graph: &Graph,
    feature: Option<(ContentHash, &ReleaseId, &ReleaseId)>,
    facilities: Option<ContentHash>,
    read: &[&NetClaim],
) -> Sha256 {
    frr_net_schema::opening::projection_root(
        graph.digest(),
        feature,
        facilities,
        read.iter()
            .map(|claim| ContentHash::hash(&claim.canonical_bytes())),
    )
}

impl CarrierProjector<'_> {
    pub(crate) fn authorized_claims<'a>(
        &self,
        ledger: &'a Ledger,
        req: &ProjectionRequest,
        graph: &Graph,
        facilities: &BTreeMap<frr_net_schema::FacilityId, FacilityBinding>,
    ) -> Result<(Vec<&'a NetClaim>, Taint), ProjectFault> {
        let has_link = |id| graph.edges().binary_search_by_key(&id, |e| e.0).is_ok();
        let on_graph = |subject: &Subject| match subject {
            Subject::Anchor(anchor) => graph.anchors().binary_search(anchor).is_ok(),
            Subject::Span(span) => has_link(span.link().link),
            Subject::Point(point) => has_link(point.link.link),
            Subject::Facility(id) => facilities.contains_key(id),
            _ => false,
        };
        let read: Vec<&NetClaim> = ledger
            .current(&req.as_of)
            .map_err(ProjectFault::Read)?
            .into_iter()
            .filter(|c| req.attrs.0.contains(&c.attr) && on_graph(&c.subject))
            .collect();
        // Deciding membership reads a claim even if its window is inactive
        // or unresolved. Never expose that decision below its lane.
        let taint = read_set(
            ledger,
            read.iter().copied(),
            req.lane_ceiling,
            self.carrier_taint.clone(),
        )
        .map_err(|fault| match fault {
            ReadSetFault::Ceiling(c) => ProjectFault::Ceiling(c),
            ReadSetFault::Incomplete => ProjectFault::ReleaseMismatch,
        })?;
        Ok((read, taint))
    }

    /// The schema can load a version and claims independently. A matching
    /// TwinVersion alone cannot authorize or identify the cached read set.
    pub(crate) fn current_record(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        cached: &RecordProjection,
    ) -> Result<bool, ProjectFault> {
        let (read, taint) =
            self.authorized_claims(ledger, req, &cached.graph, &cached.facilities)?;
        Ok(taint == cached.receipt.taint
            && projection_root(
                &cached.graph,
                None,
                facility::digest(&cached.facilities),
                &read,
            ) == cached.receipt.merkle_root)
    }

    /// Project, reporting a refusal as its typed fault.
    pub fn try_project(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        self.record(ledger, req, None)
            .map(RecordProjection::into_parts)
    }

    pub(crate) fn select(&self, req: &ProjectionRequest) -> Result<Selected<'_>, ProjectFault> {
        let (carrier, source_arcs) = match req.level {
            Level::Meso => (self.carrier, self.arcs),
            Level::Macro => (self.macro_carrier, self.macro_arcs),
            Level::Micro => return Err(ProjectFault::Unsupported("level")),
        };
        if !matches!(req.mode, ViewMode::Record) {
            return Err(ProjectFault::Unsupported("view mode"));
        }
        let dated = match &req.selection {
            NetSelection::AsKnown => None,
            NetSelection::ValidAt { t } => match self.valid_at {
                Some(inputs) if inputs.instant == t => Some(inputs),
                _ => return Err(ProjectFault::UnresolvedInstant),
            },
            NetSelection::SourceRelease(_) => return Err(ProjectFault::Unsupported("selection")),
        };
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
        let arcs: Vec<SourceArc> = source_arcs
            .iter()
            .filter(|a| countries.contains(a.country.as_str()))
            .cloned()
            .collect();
        let keys: BTreeSet<u32> = arcs.iter().map(|a| a.key).collect();

        let mut anchors = BTreeSet::new();
        let mut edges = Vec::new();
        for link in &carrier.links {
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
        let graph = Graph::new(req.level, anchors.into_iter().collect(), edges, Vec::new())?;
        Ok(Selected {
            carrier,
            arcs,
            graph,
            dated,
        })
    }

    /// Only an already authorized release read supplies the original tables.
    pub(crate) fn record(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        pin: Option<&ReleasePin<'_>>,
    ) -> Result<RecordProjection, ProjectFault> {
        let Selected {
            carrier,
            arcs,
            graph,
            dated,
        } = self.select(req)?;
        let facilities = match pin {
            Some(pin) => {
                let links: BTreeSet<LinkId> = graph.edges().iter().map(|e| e.0).collect();
                facility::on_graph(pin, self, carrier, &arcs, &links)?
            }
            None => BTreeMap::new(),
        };
        let (read, taint) = self.authorized_claims(ledger, req, &graph, &facilities)?;
        if let Some(inputs) = dated {
            inputs.check_times(read.iter().copied())?;
        }
        // `ValidAt` keeps the claims whose window holds at the instant. An
        // unresolved or conflicted membership is withheld and counted refused.
        let mut refused: u64 = 0;
        let read: Vec<&NetClaim> = match dated {
            None => read,
            Some(inputs) => read
                .into_iter()
                .filter(|c| {
                    let windows = [c.time.valid.window];
                    match valid_at(&windows, inputs.at, req.as_of.anchor(), inputs.evidence) {
                        Membership::Holds => true,
                        Membership::Inactive => false,
                        Membership::Unresolved | Membership::Conflicted => {
                            refused += 1;
                            false
                        }
                    }
                })
                .collect(),
        };
        let (graph, receipt) = self.finish(
            ledger,
            req,
            Projected {
                graph,
                carrier,
                arcs: &arcs,
                span_table: None,
                read,
                refused,
                feature_root: None,
                facility_root: facility::digest(&facilities),
                taint,
            },
        )?;
        Ok(RecordProjection {
            graph,
            receipt,
            facilities,
        })
    }

    pub(crate) fn finish(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        projection: Projected<'_>,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        let Projected {
            graph,
            carrier,
            arcs,
            span_table,
            read,
            refused,
            feature_root,
            facility_root,
            taint,
        } = projection;
        let countries = countries(&req.region)?;

        let keep = |map: &BTreeMap<(String, String), u64>| -> BTreeMap<(String, String), u64> {
            map.iter()
                .filter(|((country, _), _)| countries.contains(country.as_str()))
                .map(|(k, v)| (k.clone(), *v))
                .collect()
        };
        let census = Census {
            closed_components: keep(&carrier.census.closed_components),
            self_loops: keep(&carrier.census.self_loops),
            parallel_pairs: keep(&carrier.census.parallel_pairs),
        };
        let footprints = match span_table {
            Some(table) => {
                // The Meso link version covers its entire chain. Resolve
                // stations in that frame, then require every emitted piece
                // to belong to the requested country selection.
                let parts = carrier.span_footprints(self.arcs, table, graph.spans())?;
                if arcs.len() != self.arcs.len() {
                    let selected: BTreeSet<_> = arcs.iter().map(|a| a.key).collect();
                    if parts.iter().any(|(key, _, _)| !selected.contains(key)) {
                        return Err(ProjectFault::ReleaseMismatch);
                    }
                }
                parts
            }
            None if graph.spans().is_empty() => carrier.footprints(arcs),
            None => return Err(ProjectFault::ReleaseMismatch),
        };
        let coverage = carrier::coverage(self.lines, arcs, &footprints, &census)?;
        let mut lengths = LengthCheck::default();
        for arc in arcs {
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
        let merkle_root = projection_root(
            &graph,
            feature_root.map(|root| (root, self.lines, self.nodes)),
            facility_root,
            &read,
        );
        let snapshots = vec![self.lines.snapshot, self.nodes.snapshot];
        #[cfg(not(feature = "mut-net-drop-coherence"))]
        let coherence = self.admitted.coherence;
        #[cfg(feature = "mut-net-drop-coherence")]
        let coherence = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-net-drop-coherence (receipt names no coherence receipt)"
            );
            frr_net_schema::CoherenceReceiptRef::new(ContentHash::hash(b""))
        };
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
            merkle_root,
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
                refused,
            },
            coverage,
            conservation,
            det: Determinism::D0,
            linkage: crate::linkage::unobserved(),
            topology_lineage: TopologyLineage::RealAdjacency { snapshots },
            coherence,
        };
        Ok((graph, receipt))
    }
}

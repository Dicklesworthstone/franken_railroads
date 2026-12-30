//! Admitted, physical traversal at a resolved civil instant (BD-0036 A3).
//!
//! HYPOTHESIS: corridor claims under `physical_use` name exact physical
//! states. InService supports use. OutOfService, Removed, UnderConstruction
//! or Trail preclude it. Legal events, NET codes, rights and mere incidence
//! never assert physical service. Ended assertions give no current support.
//! Geometry versions bind the admitted line table and ordered intervals.
//! These versions do not authorize migrating a claim to a new alignment.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{Membership, valid_at};
use frr_core::{
    ContentHash, key::Sha256, lane::LicenceLane, quantity::Mm, time::SourceArtifactRef,
};
use frr_ingest::{
    CommittedSnapshots,
    narn_set::{self, Traversal},
};
use frr_net_schema::{
    AttrKey, ClaimId, ClaimValue, GeometryVersionId, Graph, Ledger, Level, LinkId, LinkVersionRef,
    NetClaim, NetValue, ProjectionReceipt, ProjectionRequest, SpanRef, Subject, TrackSlot,
};

use crate::{
    carrier,
    ceiling::within_ceiling,
    ledger::LedgerStore,
    narn,
    parity::NarnProjector,
    project::{ProjectFault, Projected, Selected, ValidAtInputs},
    traversal::{self, DatedTraversal, Gap, TURN, Traversability, Turn},
};

pub const PHYSICAL_USE: &str = "physical_use";

/// Preserve unavailable and unresolved intervals alongside usable track.
/// The graph is for inspection. A route also needs the decisions and rights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedProjection {
    graph: Graph,
    receipt: ProjectionReceipt,
    connections: DatedTraversal,
    availability: Vec<Traversability>,
}

impl DatedProjection {
    pub fn graph(&self) -> &Graph {
        &self.graph
    }
    pub fn receipt(&self) -> &ProjectionReceipt {
        &self.receipt
    }
    pub fn connections(&self) -> &DatedTraversal {
        &self.connections
    }

    pub fn spans(&self) -> impl ExactSizeIterator<Item = (SpanRef, Traversability)> + '_ {
        self.graph
            .spans()
            .iter()
            .copied()
            .zip(self.availability.iter().copied())
    }

    /// A whole-link transfer needs affirmative support for both complete
    /// links and their connection. This confers no legal operating right.
    pub fn physically_open(&self, turn: Turn) -> bool {
        if self.connections.turns.get(&turn) != Some(&Traversability::Traversable) {
            return false;
        }
        let spans = self.graph.spans();
        [turn.a, turn.b].into_iter().all(|id| {
            let start = spans.partition_point(|s| s.link().link < id);
            let end = spans.partition_point(|s| s.link().link <= id);
            start < end
                && self.availability[start..end]
                    .iter()
                    .all(|&s| s == Traversability::Traversable)
        })
    }
}

fn state_tag(state: Traversability) -> u8 {
    match state {
        Traversability::Traversable => 0,
        Traversability::Unavailable => 1,
        Traversability::Unresolved(Gap::NoTurnEvidence) => 2,
        Traversability::Unresolved(Gap::UnverifiedJoin) => 3,
        Traversability::Unresolved(Gap::Lifecycle) => 4,
        Traversability::Unresolved(Gap::NoSpanEvidence) => 5,
    }
}

fn dated_root(
    original: Sha256,
    inputs: ValidAtInputs<'_>,
    connections: &DatedTraversal,
    availability: &[Traversability],
) -> Sha256 {
    let mut b = b"frr.net.dated.v1\0".to_vec();
    b.extend(original.0);
    b.extend(inputs.at.get().to_be_bytes());
    b.extend(connections.coherence.0.as_bytes());
    b.extend((connections.turns.len() as u64).to_be_bytes());
    for (turn, state) in &connections.turns {
        b.extend(turn.at.to_bytes());
        b.extend(turn.a.to_bytes());
        b.extend(turn.b.to_bytes());
        b.push(state_tag(*state));
    }
    b.extend(availability.iter().copied().map(state_tag));
    Sha256(ContentHash::hash(&b).to_bytes())
}

/// The raw sources of *both* admissions, in the same identity space as
/// Waybill provenance. A partial inventory can never prove independence.
fn member_sources(
    p: &NarnProjector<'_>,
    snapshots: &CommittedSnapshots,
) -> Result<BTreeSet<SourceArtifactRef>, ProjectFault> {
    let mut sources = BTreeSet::new();
    for release in [p.carrier.lines, p.carrier.nodes] {
        let Some(snapshot) = snapshots.snapshot(release.snapshot) else {
            return Ok(BTreeSet::new());
        };
        let m = snapshot.manifest();
        if !snapshot.verify() || m.source != release.source || m.lane != LicenceLane::Open {
            return Err(ProjectFault::ReleaseMismatch);
        }
        sources.extend(
            m.raw
                .iter()
                .map(|b| SourceArtifactRef::from_digest(b.digest())),
        );
    }
    Ok(sources)
}

fn corridor(
    link: LinkVersionRef,
    start: Mm,
    end: Mm,
    length: Mm,
    closed: bool,
) -> Result<SpanRef, ProjectFault> {
    Ok(if closed {
        // Except for the full loop, the seam is encoded as zero.
        let end = if start != Mm::ZERO && end == length {
            Mm::ZERO
        } else {
            end
        };
        SpanRef::circular(link, start, end, length, TrackSlot::Corridor)?
    } else {
        SpanRef::linear(link, start, end, TrackSlot::Corridor)?
    })
}

/// One sweep per link. Coincident starts and ends apply together so
/// touching half-open spans never conflict, even at the seam of a loop.
#[derive(Default)]
struct PhysicalCounts {
    open: i64,
    closed: i64,
    unknown: i64,
    dependent: i64,
}

impl PhysicalCounts {
    fn add(&mut self, state: Traversability, delta: i64) {
        let slot = match state {
            Traversability::Traversable => &mut self.open,
            Traversability::Unavailable => &mut self.closed,
            Traversability::Unresolved(Gap::UnverifiedJoin) => &mut self.dependent,
            Traversability::Unresolved(_) => &mut self.unknown,
        };
        *slot += delta;
    }

    fn state(&self) -> Traversability {
        if self.unknown > 0 || (self.open > 0 && self.closed > 0) {
            Traversability::Unresolved(Gap::Lifecycle)
        } else if self.open > 0 {
            Traversability::Traversable
        } else if self.closed > 0 {
            Traversability::Unavailable
        } else if self.dependent > 0 {
            Traversability::Unresolved(Gap::UnverifiedJoin)
        } else {
            Traversability::Unresolved(Gap::NoSpanEvidence)
        }
    }
}

fn physical(claim: &NetClaim, membership: Membership) -> Option<Traversability> {
    let unresolved = Traversability::Unresolved(Gap::Lifecycle);
    match membership {
        Membership::Inactive => return None,
        Membership::Conflicted | Membership::Unresolved => return Some(unresolved),
        Membership::Holds => {}
    }
    let ClaimValue::Exact(NetValue::Text(state)) = &claim.value else {
        return Some(unresolved);
    };
    Some(match state.as_str() {
        "InService" => Traversability::Traversable,
        "UnderConstruction" | "OutOfService" | "Removed" | "Trail" => Traversability::Unavailable,
        _ => unresolved,
    })
}

fn identified_corridors(
    p: &NarnProjector<'_>,
    selected: &Selected<'_>,
) -> Result<BTreeMap<LinkId, SpanRef>, ProjectFault> {
    let ids: BTreeSet<_> = selected.arcs.iter().map(|a| a.key).collect();
    let mut out = BTreeMap::new();
    for l in &selected.carrier.links {
        let Ok(i) = selected.graph.edges().binary_search_by_key(&l.id, |e| e.0) else {
            continue;
        };
        let (_, a, b) = selected.graph.edges()[i];
        if l.arcs.iter().any(|(key, _)| !ids.contains(key)) {
            return Err(ProjectFault::Unsupported("incomplete cross-border link"));
        }
        let mut bytes = b"frr.net.narn.geometry.v1\0".to_vec();
        bytes.extend(p.pin.lines.digest.0.as_bytes());
        bytes.extend(l.id.to_bytes());
        let mut length = 0u64;
        for ((arc, forward), measure) in l.arcs.iter().zip(&l.measures) {
            bytes.extend(arc.to_be_bytes());
            bytes.push(u8::from(*forward));
            bytes.extend(measure.from.get().to_be_bytes());
            bytes.extend(measure.to.get().to_be_bytes());
            length = length
                .checked_add(measure.length().get())
                .ok_or(ProjectFault::ReleaseMismatch)?;
        }
        let reference = LinkVersionRef {
            link: l.id,
            geometry_version: GeometryVersionId::new(ContentHash::hash(&bytes)),
        };
        let length = Mm::new(length);
        out.insert(l.id, corridor(reference, Mm::ZERO, length, length, a == b)?);
    }
    Ok(out)
}

type Current<'a> = BTreeMap<ClaimId, &'a NetClaim>;

/// Read the provenance closure, including external subjects used to decide
/// independence. No other claim's body is included in the output receipt.
fn lineage<'a>(
    ledger: &'a Ledger,
    req: &ProjectionRequest,
    selected: &[&'a NetClaim],
) -> Result<Current<'a>, ProjectFault> {
    let mut all = BTreeMap::new();
    for claim in ledger.current(&req.as_of).map_err(ProjectFault::Read)? {
        if all.insert(claim.id, claim).is_some() {
            return Err(ProjectFault::ReleaseMismatch);
        }
    }
    let mut read = BTreeMap::new();
    let mut stack = selected.to_vec();
    while let Some(c) = stack.pop() {
        if read.insert(c.id, c).is_none() {
            stack.extend(
                c.provenance
                    .parents()
                    .iter()
                    .filter_map(|id| all.get(id).copied()),
            );
        }
    }
    Ok(read)
}

struct DatedEvidence<'a> {
    verdict: Traversal,
    current: Current<'a>,
    sources: BTreeSet<SourceArtifactRef>,
    inputs: ValidAtInputs<'a>,
    request: &'a ProjectionRequest,
}

impl DatedEvidence<'_> {
    fn membership(&self, windows: &[frr_net_schema::ValidWindow]) -> Membership {
        valid_at(
            windows,
            self.inputs.at,
            self.request.as_of.anchor(),
            self.inputs.evidence,
        )
    }

    fn partition(
        &self,
        selected: &[&NetClaim],
        ranges: &BTreeMap<LinkId, SpanRef>,
    ) -> Result<(Vec<SpanRef>, Vec<Traversability>), ProjectFault> {
        let mut indexed = BTreeMap::<LinkId, BTreeMap<Mm, PhysicalCounts>>::new();
        for &claim in selected {
            let Subject::Span(span) = claim.subject else {
                continue;
            };
            if claim.attr.as_str() != PHYSICAL_USE || span.track() != TrackSlot::Corridor {
                continue;
            }
            let Some(full) = ranges.get(&span.link().link) else {
                continue;
            };
            if full.link() != span.link() {
                // The old alignment remains inspectable, never transposed.
                continue;
            }
            if span.start().period() != full.start().period()
                || span.start().offset() >= full.length()
                || span.end().offset() > full.length()
            {
                return Err(ProjectFault::ReleaseMismatch);
            }
            let state = if self.verdict == Traversal::NeedsIndependentSupport
                && !traversal::independent(claim, &self.current, &self.sources)
            {
                Traversability::Unresolved(Gap::UnverifiedJoin)
            } else {
                let Some(state) = physical(claim, self.membership(&[claim.time.valid.window]))
                else {
                    continue;
                };
                state
            };
            let events = indexed.entry(span.link().link).or_default();
            let from = span.start().offset();
            let to = span.end().offset();
            events.entry(from).or_default().add(state, 1);
            events.entry(to).or_default().add(state, -1);
            if from > to {
                events.entry(Mm::ZERO).or_default().add(state, 1);
                events.entry(full.length()).or_default().add(state, -1);
            }
        }
        let mut spans = vec![];
        let mut states = vec![];
        for (id, full) in ranges {
            let Some(events) = indexed.get_mut(id) else {
                spans.push(*full);
                states.push(Traversability::Unresolved(Gap::NoSpanEvidence));
                continue;
            };
            events.entry(full.length()).or_default();
            let closed = full.start().period().is_some();
            let mut from = Mm::ZERO;
            let mut active = PhysicalCounts::default();
            for (&to, delta) in events.iter() {
                if from < to {
                    spans.push(corridor(full.link(), from, to, full.length(), closed)?);
                    states.push(active.state());
                }
                active.open += delta.open;
                active.closed += delta.closed;
                active.unknown += delta.unknown;
                active.dependent += delta.dependent;
                from = to;
            }
        }
        Ok((spans, states))
    }
}

impl NarnProjector<'_> {
    /// D0 physical view. Request Record, Meso, ValidAt and exactly the
    /// attributes returned by [`Self::traversal_attributes`]. An empty
    /// ledger gives the pinned spans to which evidence can be attached.
    /// Only the original A1 carrier is eligible for this path.
    pub fn dated(
        &self,
        ledger: &Ledger,
        req: &ProjectionRequest,
        snapshots: &CommittedSnapshots,
    ) -> Result<DatedProjection, ProjectFault> {
        self.authorize_record(req)?;
        if req.level != Level::Meso || req.attrs.0 != Self::traversal_attributes() {
            return Err(ProjectFault::Unsupported(
                "expected meso physical traversal attributes",
            ));
        }
        let verdict = narn_set::traversal(self.pin.receipt);
        if verdict == Traversal::Excluded {
            return Err(ProjectFault::ReleaseMismatch);
        }
        let p = &self.carrier;
        let selected = p.select(req)?;
        let inputs = selected.dated.ok_or(ProjectFault::UnresolvedInstant)?;
        // Coverage can diagnose a missing link. Routing must never operate
        // on a substituted topology under the same release-set receipt.
        let (_, nodes) = narn::sources(&self.pin.lines.rows, &self.pin.nodes.rows)
            .map_err(|_| ProjectFault::ReleaseMismatch)?;
        let original = carrier::build(LicenceLane::Open, p.lines, p.nodes, p.arcs, &nodes)
            .map_err(|_| ProjectFault::ReleaseMismatch)?;
        if &original != selected.carrier {
            return Err(ProjectFault::ReleaseMismatch);
        }
        let ranges = identified_corridors(self, &selected)?;
        let (claims, mut taint) =
            p.authorized_claims(ledger, req, &selected.graph, &BTreeMap::new())?;
        let current = lineage(ledger, req, &claims)?;
        for c in current.values() {
            taint = taint.join(c.taint());
        }
        within_ceiling(req.lane_ceiling, &taint).map_err(ProjectFault::Ceiling)?;
        let support = DatedEvidence {
            verdict,
            current,
            inputs,
            request: req,
            sources: if verdict == Traversal::NeedsIndependentSupport {
                member_sources(self, snapshots)?
            } else {
                BTreeSet::new()
            },
        };
        let turns = traversal::decisions(
            selected.graph.edges().iter().copied(),
            &support.current,
            verdict,
            &support.sources,
            |windows| support.membership(windows),
        );
        let connections = DatedTraversal {
            coherence: p.admitted.coherence,
            verdict,
            turns,
        };
        let (spans, availability) = support.partition(&claims, &ranges)?;
        let graph = Graph::new(
            req.level,
            selected.graph.anchors().to_vec(),
            selected.graph.edges().to_vec(),
            spans,
        )?;
        let refused = availability
            .iter()
            .chain(connections.turns.values())
            .filter(|state| matches!(state, Traversability::Unresolved(_)))
            .count() as u64;
        let (graph, mut receipt) = p.finish(
            ledger,
            req,
            Projected {
                graph,
                carrier: selected.carrier,
                arcs: &selected.arcs,
                read: support.current.into_values().collect(),
                refused,
                feature_root: None,
                facility_root: None,
                taint,
            },
        )?;
        if !receipt.conservation.within_tolerance || !receipt.coverage.overlaps.is_empty() {
            return Err(ProjectFault::ReleaseMismatch);
        }
        // Disjoint corridor partition. Count each physically usable
        // interval once, independent of track multiplicity and turn count.
        receipt.coverage.routed_mm = graph
            .spans()
            .iter()
            .zip(&availability)
            .filter(|(_, s)| **s == Traversability::Traversable)
            .try_fold(0u64, |sum, (span, _)| sum.checked_add(span.length().get()))
            .ok_or(ProjectFault::ReleaseMismatch)?;
        receipt.merkle_root = dated_root(receipt.merkle_root, inputs, &connections, &availability);
        Ok(DatedProjection {
            graph,
            receipt,
            connections,
            availability,
        })
    }

    /// The read scope includes both positive and adverse physical evidence.
    pub fn traversal_attributes() -> BTreeSet<AttrKey> {
        [TURN, PHYSICAL_USE]
            .map(|a| AttrKey::new(a).expect("nonempty attribute"))
            .into()
    }
}

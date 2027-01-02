//! Search enrolled operating legs at one evidence cut. Physical support,
//! legal scope and the change of custody are separate predicates.
mod connectivity;
mod record;
mod rules;
mod search;
pub use connectivity::Connectivity;
pub use record::{ReadFault, RecordAnswer, RightsRead};

use super::{
    Cut, When,
    graph::{Fault, Grant, Register, Rule, Site},
};
use crate::{
    ledger::LedgerStore,
    traversal::{Traversability, Turn},
};
use frr_claim::Membership;
use frr_core::{
    ContentHash,
    key::Sha256,
    lane::{LicenceLane, Taint},
};
use frr_net_schema::{
    AnchorId, ClaimId, ClaimValue, FacilityId, Graph, InterchangeId, Ledger, LinkId,
    LinkVersionRef, Measure, NetValue, PartyId, PointRef, RightId, SpanRef, Subject, TrackSlot,
    rights::{DirectedSpan, EndpointPair, OperatingAction, TravelDirection},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Request {
    /// The party offering the initial service. In a haulage agreement
    /// the physical operator may be a different party.
    pub carrier: PartyId,
    /// A case-specific order cannot be read through the carrier's identity.
    pub shipper: Option<PartyId>,
    pub endpoints: EndpointPair,
    pub traffic: String,
    pub action: OperatingAction,
    pub budget: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Record(Sha256),
    Control,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Supported,
    OutsideScope,
    Unresolved,
    Conflicted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Predicate {
    EndpointMapping,
    ShipmentEndpoints,
    LegEndpoints,
    Validity,
    PhysicalSpan,
    PhysicalTurn,
    Holder,
    Authority,
    Traffic,
    Direction,
    Local,
    PassageLength,
    Custody,
    HandoffScope,
    CanadianHoldingPlace,
    CanadianRadius,
    CanadianOrder,
    CanadianZone,
    Border,
    Budget,
    Continuation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub leg: usize,
    pub right: Option<RightId>,
    pub predicate: Predicate,
    pub state: Permission,
    pub evidence: BTreeSet<ClaimId>,
    pub repair: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub right: RightId,
    pub operator: PartyId,
    pub commercial: Option<PartyId>,
    pub route: Vec<DirectedSpan>,
    pub from_to: EndpointPair,
    pub when: When,
    pub rule: Option<Rule>,
    pub instrument: Option<frr_net_schema::InstrumentRef>,
    pub evidence: ClaimId,
    pub handoff: Option<InterchangeId>,
    pub handoff_evidence: BTreeSet<ClaimId>,
    /// Measurements for the confirmed change of custody into this leg.
    pub interswitching: Vec<super::canada::Witness>,
    pub restrictions: Vec<frr_net_schema::Restriction>,
    pub endpoint_constraints: Vec<frr_net_schema::rights::EndpointConstraint>,
    pub passage_length: Option<frr_core::quantity::Mm>,
    pub haulage_cost_owner: Option<PartyId>,
}

/// A physically possible transfer between declared legs. This does
/// not attest to a custody change or manufacture an InterchangeId.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Adjacency {
    pub facility: FacilityId,
    pub from: RightId,
    pub to: RightId,
    pub evidence: [ClaimId; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub origin: Origin,
    pub permission: Permission,
    pub legs: Vec<Leg>,
    /// Physically reachable declared legs, including those failing a
    /// commercial, local service or handoff predicate.
    pub physical: BTreeMap<RightId, Vec<DirectedSpan>>,
    pub connectivity: Connectivity,
    pub adjacency: BTreeSet<Adjacency>,
    pub physical_examined: usize,
    pub handoffs: BTreeSet<InterchangeId>,
    pub findings: Vec<Finding>,
    pub examined: usize,
    pub exhausted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stop {
    Junction(AnchorId),
    Interior(LinkVersionRef, Measure, TrackSlot),
}

struct Track {
    first: AnchorId,
    last: AnchorId,
    length: u64,
    spans: Vec<(SpanRef, Traversability)>,
}

impl Track {
    fn stop(&self, link: LinkVersionRef, point: Measure, slot: TrackSlot) -> Option<Stop> {
        let span = self.spans.first()?.0;
        let offset = point.offset().get();
        if link != span.link()
            || point.period() != span.start().period()
            || offset > self.length
            || !self.spans.iter().any(|&(part, _)| {
                // A stop can touch either end of an enrolled interval,
                // including the seam of a circular link, but never a gap.
                part.track() == slot
                    && intervals(part).into_iter().any(|(lo, hi)| {
                        lo < hi
                            && ((lo..=hi).contains(&offset)
                                || (offset == 0 && point.period().is_some() && hi == self.length))
                    })
            })
        {
            return None;
        }
        Some(if offset == 0 {
            Stop::Junction(self.first)
        } else if offset == self.length {
            Stop::Junction(self.last)
        } else {
            Stop::Interior(link, point, slot)
        })
    }

    fn supports(&self, span: SpanRef) -> Result<(), Permission> {
        if self.stop(span.link(), span.start(), span.track()).is_none()
            || self.stop(span.link(), span.end(), span.track()).is_none()
        {
            return Err(Permission::Unresolved);
        }
        let mut pieces = Vec::new();
        let mut unknown = false;
        for &(part, state) in &self.spans {
            // Corridor support alone cannot establish use of a
            // particular siding, industry lead or numbered track.
            if part.track() != span.track() {
                continue;
            }
            for (a, b) in intervals(span) {
                for (x, y) in intervals(part) {
                    let common = b.min(y).saturating_sub(a.max(x));
                    if common == 0 {
                        continue;
                    }
                    match state {
                        Traversability::Unavailable => return Err(Permission::OutsideScope),
                        Traversability::Unresolved(_) => unknown = true,
                        Traversability::Traversable => {}
                    }
                    pieces.push((a.max(x), b.min(y)));
                }
            }
        }
        pieces.sort_unstable();
        let (mut covered, mut until) = (0, 0);
        for (a, b) in pieces {
            covered += b.saturating_sub(a.max(until));
            until = until.max(b);
        }
        if unknown || covered != span.length().get() {
            return Err(Permission::Unresolved);
        }
        Ok(())
    }
}

fn intervals(span: SpanRef) -> [(u64, u64); 2] {
    let start = span.start().offset().get();
    let end = span.end().offset().get();
    if let Some(period) = span.start().period()
        && start > end
    {
        [(start, period.get()), (0, end)]
    } else {
        [(start, end), (0, 0)]
    }
}

fn endpoints(step: DirectedSpan) -> (Measure, Measure) {
    let s = step.span;
    match step.direction {
        TravelDirection::Increasing => (s.start(), s.end()),
        TravelDirection::Decreasing => (s.end(), s.start()),
    }
}

pub struct RightsView<'a> {
    origin: Origin,
    cut: Cut<'a>,
    registry: &'a Register,
    tracks: BTreeMap<LinkId, Track>,
    incident: BTreeMap<AnchorId, Vec<LinkId>>,
    turns: BTreeMap<Turn, Traversability>,
    starts: BTreeMap<Stop, BTreeMap<PartyId, Vec<RightId>>>,
    validity: BTreeMap<RightId, Membership>,
    changes: BTreeMap<Stop, Vec<InterchangeId>>,
}

impl Site {
    pub fn digest(self) -> ContentHash {
        let mut data = b"frr.net.rights.facility.v1\0".to_vec();
        data.extend(self.at.canonical_bytes());
        data.push(self.country.code());
        ContentHash::hash(&data)
    }
}

/// Run a set of counterfactual service requests on the same declared
/// topology and clock. No release, access token or ledger can enter here.
pub fn controls<const N: usize>(
    graph: &Graph,
    turns: &BTreeSet<Turn>,
    registry: &Register,
    cutoff: frr_core::time::UtcMillis,
    when: When,
    requests: [Request; N],
) -> Result<[Answer; N], Fault> {
    use frr_claim::{AsOf, FixtureEvidence, InformationCut};
    let anchor = frr_core::ids::AnchorRef::from_digest(graph.digest());
    let as_of = AsOf::new(anchor, cutoff, InformationCut::TwinRecord, None);
    let evidence = FixtureEvidence::new();
    let cut = Cut::record(&as_of, when, &evidence).ok_or(Fault::Clock)?;
    let view = RightsView::control(graph, turns, registry, cut)?;
    Ok(requests.map(|request| view.query(&request)))
}

impl<'a> RightsView<'a> {
    /// Exercise the same search on declared fixture topology. Nothing in
    /// a control can assert a record projection or create an admission.
    pub fn control(
        graph: &Graph,
        turns: &BTreeSet<Turn>,
        registry: &'a Register,
        cut: Cut<'a>,
    ) -> Result<Self, Fault> {
        Self::index(
            Origin::Control,
            graph,
            &BTreeMap::new(),
            graph
                .spans()
                .iter()
                .copied()
                .map(|s| (s, Traversability::Traversable)),
            turns
                .iter()
                .copied()
                .map(|t| (t, Traversability::Traversable))
                .collect(),
            registry,
            cut,
        )
    }

    fn index(
        origin: Origin,
        graph: &Graph,
        partial_lengths: &BTreeMap<LinkId, frr_core::quantity::Mm>,
        spans: impl Iterator<Item = (SpanRef, Traversability)>,
        turns: BTreeMap<Turn, Traversability>,
        registry: &'a Register,
        cut: Cut<'a>,
    ) -> Result<Self, Fault> {
        let mut tracks: BTreeMap<_, _> = graph
            .edges()
            .iter()
            .map(|&(link, first, last)| {
                (
                    link,
                    Track {
                        first,
                        last,
                        // A regional cutoff inside a link is not its far anchor.
                        length: partial_lengths.get(&link).map_or(0, |mm| mm.get()),
                        spans: vec![],
                    },
                )
            })
            .collect();
        for (span, state) in spans {
            let track = tracks.get_mut(&span.link().link).ok_or(Fault::Physical)?;
            if track
                .spans
                .first()
                .is_some_and(|s| s.0.link() != span.link())
            {
                return Err(Fault::Physical);
            }
            track.length = track
                .length
                .max(span.start().period().unwrap_or(span.end().offset()).get());
            track.spans.push((span, state));
        }
        let mut incident: BTreeMap<AnchorId, Vec<LinkId>> = BTreeMap::new();
        for (&id, t) in &tracks {
            incident.entry(t.first).or_default().push(id);
            if t.first != t.last {
                incident.entry(t.last).or_default().push(id)
            }
        }
        let mut out = Self {
            origin,
            registry,
            cut,
            tracks,
            incident,
            turns,
            starts: BTreeMap::new(),
            validity: BTreeMap::new(),
            changes: BTreeMap::new(),
        };
        for g in registry.rights() {
            let Some(op) = &g.operation else { continue };
            let right = &g.right;
            out.validity.insert(right.id, cut.at(&right.time));
            // If a grant still names an old geometry, expose the gap
            // at its known origin rather than silently dropping it.
            let Some(stop) = out
                .station(op.route[0], true)
                .or_else(|| out.site(op.from_to.origin))
            else {
                continue;
            };
            out.starts
                .entry(stop)
                .or_default()
                .entry(right.holder)
                .or_default()
                .push(right.id);
        }
        for (&id, item) in &registry.handoffs {
            if let Some(place) = out.point(item.at) {
                out.changes.entry(place).or_default().push(id);
            }
        }
        Ok(out)
    }
    fn point(&self, p: PointRef) -> Option<Stop> {
        self.tracks.get(&p.link.link)?.stop(p.link, p.s, p.track)
    }
    fn site(&self, id: FacilityId) -> Option<Stop> {
        self.point(self.registry.sites.get(&id)?.at)
    }
    fn station(&self, step: DirectedSpan, entry: bool) -> Option<Stop> {
        let (a, b) = endpoints(step);
        let link = step.span.link();
        self.tracks
            .get(&link.link)?
            .stop(link, if entry { a } else { b }, step.span.track())
    }
    pub fn query(&self, request: &Request) -> Answer {
        let mut answer = search::find(self, request);
        answer.connectivity = self.connectivity(request, &mut answer);
        if answer.connectivity == Connectivity::BudgetLimited && !answer.exhausted {
            answer.exhausted = true;
            answer.unresolved(0, Predicate::Budget);
        }
        answer
    }
}

// Press the full record path through the same eligibility, supersession,
// parent and taint checks. A reference to a merely present claim is not
// enough to mint a positive permission.
fn verify(
    ledger: &Ledger,
    registry: &Register,
    cut: Cut<'_>,
    validity: crate::valid_time::Evidence<'_>,
) -> Result<(BTreeSet<ClaimId>, Taint), Fault> {
    use frr_net_schema::{HandoffStatus, KnowledgeState};
    let current: BTreeMap<_, _> = ledger
        .current(cut.as_of)
        .map_err(|_| Fault::Ledger)?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let mut read = BTreeSet::new();
    let mut lookup = |id: ClaimId| {
        let c = current.get(&id).copied().ok_or(Fault::Ledger)?;
        if !matches!(c.state(), KnowledgeState::Identified(_)) || !cut.known(&c.time) {
            return Err(Fault::Evidence);
        }
        read.insert(id);
        Ok(c)
    };
    for grant in registry.rights() {
        let c = lookup(grant.evidence)?;
        if c.subject != Subject::Right(grant.right.id)
            || c.attr.as_str() != "right"
            || c.value != ClaimValue::Exact(NetValue::Hash(grant.digest()))
            || c.time != grant.right.time
        {
            return Err(Fault::Evidence);
        }
        if let Some(Rule::Determination(id)) = grant.basis.rule() {
            let basis = lookup(id)?;
            if basis.subject != c.subject
                || basis.attr.as_str() != "right_determination"
                || basis.value
                    != ClaimValue::Exact(NetValue::Hash(ContentHash::hash(
                        &grant.right.canonical_bytes(),
                    )))
                || cut.at(&basis.time) != Membership::Holds
            {
                return Err(Fault::Evidence);
            }
        }
    }
    for (&id, site) in &registry.sites {
        let c = lookup(site.evidence)?;
        if c.subject != Subject::Facility(id)
            || c.attr.as_str() != "facility_binding"
            || c.value != ClaimValue::Exact(NetValue::Hash(site.digest()))
            || cut.at(&c.time) != Membership::Holds
        {
            return Err(Fault::Evidence);
        }
    }
    for handoff in registry.handoffs.values() {
        let c = lookup(handoff.basis)?;
        if c.subject != Subject::Facility(handoff.facility)
            || c.attr.as_str() != "interchange"
            || c.value
                != ClaimValue::Exact(NetValue::Hash(ContentHash::hash(
                    &handoff.canonical_bytes(),
                )))
            || cut.at(&c.time) != Membership::Holds
        {
            return Err(Fault::Evidence);
        }
        let mut ids = match &handoff.status {
            HandoffStatus::Candidate { adjacency } => vec![*adjacency],
            HandoffStatus::Confirmed {
                custody_change,
                evidence,
                ..
            } => {
                let mut ids = evidence.clone();
                ids.push(*custody_change);
                ids
            }
        };
        ids.extend(handoff.ca_interchange);
        for id in ids {
            if cut.at(&lookup(id)?.time) != Membership::Holds {
                return Err(Fault::Evidence);
            }
        }
    }
    for proof in registry.switching.values() {
        let binding = lookup(proof.evidence)?;
        if binding.subject != Subject::Right(proof.right)
            || binding.attr.as_str() != "interswitching"
            || binding.value != ClaimValue::Exact(NetValue::Hash(proof.digest()))
            || binding.time != proof.time
        {
            return Err(Fault::Evidence);
        }
        for id in proof.evidence() {
            if id != proof.evidence && cut.at(&lookup(id)?.time) != Membership::Holds {
                return Err(Fault::Evidence);
            }
        }
        if let Some(order) = &proof.order {
            let c = lookup(order.evidence)?;
            if c.subject != Subject::Party(order.shipper)
                || c.attr.as_str() != "deeming_order"
                || c.time.valid != order.valid
            {
                return Err(Fault::Evidence);
            }
            if let Rule::Determination(id) = order.rule {
                lookup(id)?;
            }
        }
    }
    for b in registry.borders.values() {
        let c = lookup(b.evidence[0])?;
        if c.attr.as_str() != "border_crossing"
            || c.subject != Subject::Anchor(b.anchor)
            || c.value != ClaimValue::Exact(NetValue::Hash(ContentHash::hash(&b.canonical_bytes())))
        {
            return Err(Fault::Evidence);
        }
        for &id in &b.evidence {
            if cut.at(&lookup(id)?.time) != Membership::Holds {
                return Err(Fault::Evidence);
            }
        }
    }
    // Ledger admission checks supersession, not acyclicity of evidence
    // parents. Traverse iteratively so even a long dependency chain is safe.
    let mut stack: Vec<_> = read.into_iter().map(|id| (id, false)).collect();
    let mut active = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut taint = Taint::default();
    while let Some((id, leaving)) = stack.pop() {
        if leaving {
            active.remove(&id);
            seen.insert(id);
            continue;
        }
        if seen.contains(&id) {
            continue;
        }
        if !active.insert(id) {
            return Err(Fault::Evidence);
        }
        let c = current.get(&id).ok_or(Fault::Ledger)?;
        if c.admissibility != frr_net_schema::Admissibility::Admitted(LicenceLane::Open)
            || !cut.known(&c.time)
        {
            return Err(Fault::Evidence);
        }
        crate::ceiling::within_ceiling(LicenceLane::Open, c.taint())
            .map_err(|_| Fault::Evidence)?;
        crate::valid_time::lint(&c.time.valid, validity).map_err(|_| Fault::Evidence)?;
        taint = taint.join(c.taint());
        stack.push((id, true));
        stack.extend(c.provenance.parents().iter().map(|&parent| (parent, false)));
    }
    Ok((seen, taint))
}

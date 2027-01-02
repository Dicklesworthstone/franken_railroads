//! Typed right and interchange enrollment. A commercial holder, actual
//! operator and property role need not be the same party.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::{ContentHash, key::LawVersionId, quantity::Mm};
use frr_ingest::narn::NarnArc;
use frr_net_schema::{
    BorderCrossing, BorderCrossingId, ClaimId, FacilityId, HandoffStatus, Interchange,
    InterchangeId, Jurisdiction, NetTime, PartyId, PointRef, ReportingMark, Right, RightId,
    RightKind, Role, RoleSet, SpanRef, TrScope,
    rights::{DirectedSpan, EndpointConstraint, EndpointPair, TravelDirection},
};

use super::{
    Cut,
    parties::{Parties, Resolution},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Law(LawVersionId, frr_net_schema::ScopedRuleReceiptRef),
    Determination(ClaimId),
}

impl Rule {
    pub(super) fn encode(self, data: &mut Vec<u8>) {
        match self {
            Self::Law(id, receipt) => {
                data.push(1);
                data.extend(id.to_bytes());
                data.extend(receipt.0.0);
            }
            Self::Determination(id) => {
                data.push(2);
                data.extend(id.to_bytes());
            }
        }
    }
}

/// A candidate assertion is never a permission. A remedy, petition,
/// historical authority or repealed rule cannot establish operative scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    Narn,
    NamedOperator,
    Instrument(Rule),
    Contract(Rule),
    Order11102c(Rule),
    Part1144(Rule),
    VacatedPart1145,
    Ep788Repeal,
    Petition,
}

impl Basis {
    pub fn rule(self) -> Option<Rule> {
        match self {
            Self::Instrument(r) | Self::Contract(r) | Self::Order11102c(r) | Self::Part1144(r) => {
                Some(r)
            }
            _ => None,
        }
    }
}

/// The endpoint named in an instrument is bound independently from the
/// physical position. Two facilities can have the same track access point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub at: PointRef,
    pub country: Jurisdiction,
    pub evidence: ClaimId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub from_to: EndpointPair,
    pub route: Vec<DirectedSpan>,
    pub commercial: Option<PartyId>,
    pub endpoints: Vec<EndpointConstraint>,
    /// Exact product set and ordered length from an art. 36 passage.
    /// Scope without those measurements cannot stand in for a title.
    pub passage_length: Option<Mm>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub right: Right,
    pub basis: Basis,
    pub evidence: ClaimId,
    pub operation: Option<Operation>,
}

fn endpoints(bytes: &mut Vec<u8>, pair: EndpointPair) {
    bytes.extend(pair.origin.to_bytes());
    bytes.extend(pair.destination.to_bytes());
}

impl Grant {
    /// The ledger binds the right *and* the declared service. Reusing a
    /// right id cannot switch the operator, destination, rule or route.
    pub fn digest(&self) -> ContentHash {
        let mut data = b"frr.net.rights.grant.v1\0".to_vec();
        data.extend(self.right.canonical_bytes());
        data.push(match self.basis {
            Basis::Narn => 0,
            Basis::NamedOperator => 1,
            Basis::Instrument(_) => 2,
            Basis::Contract(_) => 3,
            Basis::Order11102c(_) => 4,
            Basis::Part1144(_) => 5,
            Basis::VacatedPart1145 => 6,
            Basis::Ep788Repeal => 7,
            Basis::Petition => 8,
        });
        match self.basis.rule() {
            Some(rule) => rule.encode(&mut data),
            None => data.push(0),
        }
        if let Some(op) = &self.operation {
            data.push(1);
            endpoints(&mut data, op.from_to);
            if let Some(id) = op.commercial {
                data.push(1);
                data.extend(id.to_bytes());
            } else {
                data.push(0)
            }
            data.extend((op.route.len() as u64).to_be_bytes());
            for step in &op.route {
                data.extend(step.span.canonical_bytes());
                data.push(u8::from(step.direction == TravelDirection::Increasing));
            }
            data.extend((op.endpoints.len() as u64).to_be_bytes());
            for e in &op.endpoints {
                data.push(u8::from(e.basis == frr_net_schema::EndpointBasis::Shipment));
                endpoints(&mut data, e.endpoints);
            }
            if let Some(length) = op.passage_length {
                data.push(1);
                data.extend(length.get().to_be_bytes());
            } else {
                data.push(0)
            }
        } else {
            data.push(0)
        }
        ContentHash::hash(&data)
    }

    /// In a haulage agreement the grantor moves the holder's freight.
    /// The same holder exercises trackage rights with its own crew.
    pub fn operator(&self) -> Option<PartyId> {
        self.operation.as_ref()?;
        match self.right.kind {
            RightKind::Haulage => self.right.grantor,
            _ => Some(self.right.holder),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Duplicate,
    Unenrolled,
    Authority,
    Route,
    Scope,
    Evidence,
    Ledger,
    Physical,
    Clock,
}

#[derive(Clone, Default)]
pub struct Register {
    pub(super) grants: BTreeMap<RightId, Grant>,
    pub(super) sites: BTreeMap<FacilityId, Site>,
    pub(super) handoffs: BTreeMap<InterchangeId, Interchange>,
    pub(super) borders: BTreeMap<BorderCrossingId, BorderCrossing>,
    pub(super) switching: BTreeMap<(RightId, InterchangeId), super::canada::Assessment>,
}

fn insert<K: Ord, V>(map: &mut BTreeMap<K, V>, key: K, value: V) -> Result<(), Fault> {
    let std::collections::btree_map::Entry::Vacant(entry) = map.entry(key) else {
        return Err(Fault::Duplicate);
    };
    entry.insert(value);
    Ok(())
}

fn check_authority(grant: &Grant) -> Result<(), Fault> {
    let right = &grant.right;
    let instrumented = right.instrument.is_some() && grant.basis.rule().is_some();
    let valid = match &right.kind {
        RightKind::Role(RoleSet::AnyOf(roles)) => {
            !roles.is_empty()
                && roles
                    .iter()
                    .all(|r| matches!(r, Role::Own | Role::Maintain | Role::Dispatch))
                && grant.operation.is_none()
        }
        RightKind::Role(RoleSet::Known(roles)) => {
            !roles.is_empty()
                && (instrumented
                    || (grant.basis == Basis::NamedOperator
                        && roles == &BTreeSet::from([Role::Operate])))
        }
        RightKind::TrackageRights {
            scope: TrScope::Unspecified,
        } => (grant.operation.is_none() && grant.basis == Basis::Narn) || instrumented,
        RightKind::ReciprocalSwitching => {
            instrumented
                && matches!(
                    grant.basis,
                    Basis::Contract(_) | Basis::Order11102c(_) | Basis::Part1144(_)
                )
        }
        RightKind::Haulage => instrumented && right.grantor.is_some_and(|p| p != right.holder),
        _ => instrumented,
    };
    if !valid {
        return Err(Fault::Authority);
    }
    if right.scope.is_empty() {
        return Err(Fault::Scope);
    }
    if let Some(op) = &grant.operation {
        let allowed = match &right.kind {
            RightKind::Role(RoleSet::Known(roles)) => roles.contains(&Role::Operate),
            RightKind::TrackageRights { scope } => *scope != TrScope::Unspecified,
            RightKind::Haulage
            | RightKind::Concession
            | RightKind::Assignment
            | RightKind::ReciprocalSwitching
            | RightKind::Interswitching => true,
            _ => false,
        };
        if !allowed
            || op.route.is_empty()
            || op.route.iter().any(|s| !right.scope.contains(&s.span))
        {
            return Err(Fault::Scope);
        }
        if right.kind == RightKind::Haulage && op.commercial != Some(right.holder) {
            return Err(Fault::Authority);
        }
    }
    Ok(())
}

impl Register {
    /// The prior holder's grant is never searched on behalf of a
    /// successor. Enroll a separately evidenced, scoped grant, retaining
    /// the predecessor for historical cuts.
    pub fn transfer(&mut self, prior: RightId, next: Grant) -> Result<(), Fault> {
        let old = self.right(prior).ok_or(Fault::Unenrolled)?;
        if old.right.holder == next.right.holder
            || old.right.kind != next.right.kind
            || next.right.instrument.is_none()
            || next.basis.rule().is_none()
            || next.evidence == old.evidence
            || next
                .right
                .scope
                .iter()
                .any(|s| !old.right.scope.contains(s))
        {
            return Err(Fault::Authority);
        }
        self.grant(next)
    }

    pub fn site(&mut self, id: FacilityId, binding: Site) -> Result<(), Fault> {
        insert(&mut self.sites, id, binding)
    }
    pub fn grant(&mut self, value: Grant) -> Result<(), Fault> {
        check_authority(&value)?;
        insert(&mut self.grants, value.right.id, value)
    }
    pub fn right(&self, id: RightId) -> Option<&Grant> {
        self.grants.get(&id)
    }
    pub fn rights(&self) -> impl Iterator<Item = &Grant> {
        self.grants.values()
    }
    pub fn handoff(&mut self, at: Interchange) -> Result<(), Fault> {
        if at.parties.len() < 2 {
            return Err(Fault::Scope);
        }
        if let HandoffStatus::Confirmed {
            parties,
            evidence,
            scope,
            ..
        } = &at.status
            && (parties != &at.parties || evidence.is_empty() || scope.is_empty())
        {
            return Err(Fault::Evidence);
        }
        insert(&mut self.handoffs, at.id, at)
    }
    pub fn interswitching(&mut self, proof: super::canada::Assessment) -> Result<(), Fault> {
        let grant = self.right(proof.right).ok_or(Fault::Unenrolled)?;
        if grant.right.kind != RightKind::Interswitching || grant.operation.is_none() {
            return Err(Fault::Scope);
        }
        if !self.handoffs.contains_key(&proof.interchange) || !self.sites.contains_key(&proof.point)
        {
            return Err(Fault::Unenrolled);
        }
        insert(&mut self.switching, (proof.right, proof.interchange), proof)
    }
    pub fn border(&mut self, at: BorderCrossing) -> Result<(), Fault> {
        if at.jurisdictions.0 == at.jurisdictions.1 || at.evidence.is_empty() {
            return Err(Fault::Evidence);
        }
        insert(&mut self.borders, at.id, at)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unassigned {
    pub arc: i64,
    pub mark: ReportingMark,
    pub resolution: Resolution,
    pub evidence: BTreeSet<ClaimId>,
}

#[derive(Default)]
pub struct Candidates {
    pub rights: Vec<Grant>,
    pub unresolved: Vec<Unassigned>,
}

impl Candidates {
    /// NARN does not specify a property title, an operating role, the
    /// scope of trackage rights or authority to serve an industry.
    pub fn observe(
        &mut self,
        parties: &Parties,
        cut: Cut<'_>,
        arc: &NarnArc,
        span: SpanRef,
        time: &NetTime,
        claim: ClaimId,
    ) -> Result<(), Fault> {
        let namespace = &time.first_known.first_with;
        if namespace.source.as_str() != "SRC-NA-001"
            || !cut.known(time)
            || matches!(
                cut.at(time),
                frr_claim::Membership::Inactive | frr_claim::Membership::Conflicted
            )
        {
            return Err(Fault::Evidence);
        }
        for (marks, trackage) in [(&arc.owner_candidates, false), (&arc.trackage_rights, true)] {
            let mut holders = BTreeSet::new();
            for name in marks.iter().collect::<BTreeSet<_>>() {
                let mark = ReportingMark(name.clone());
                let found = parties.resolve(namespace, &mark, cut);
                let Resolution::Known(holder) = found.resolution else {
                    self.unresolved.push(Unassigned {
                        arc: arc.arc,
                        mark,
                        resolution: found.resolution,
                        evidence: found.evidence,
                    });
                    continue;
                };
                if !holders.insert(holder) {
                    continue;
                }
                let kind = if trackage {
                    RightKind::TrackageRights {
                        scope: TrScope::Unspecified,
                    }
                } else {
                    RightKind::Role(RoleSet::AnyOf(BTreeSet::from([
                        Role::Own,
                        Role::Maintain,
                        Role::Dispatch,
                    ])))
                };
                let mut bytes = b"frr.net.role.v1\0".to_vec();
                bytes.extend(namespace.canonical_bytes());
                bytes.extend(arc.arc.to_be_bytes());
                bytes.extend(span.canonical_bytes());
                bytes.extend(holder.to_bytes());
                bytes.push(u8::from(trackage));
                let hash = ContentHash::hash(&bytes);
                let id = RightId::new(u128::from_be_bytes(
                    hash.as_bytes()[..16].try_into().expect("half digest"),
                ));
                let right = Right {
                    id,
                    holder,
                    grantor: None,
                    kind,
                    scope: vec![span],
                    time: time.clone(),
                    instrument: None,
                    restrictions: vec![],
                };
                self.rights.push(Grant {
                    right,
                    basis: Basis::Narn,
                    evidence: claim,
                    operation: None,
                });
            }
        }
        Ok(())
    }
}

/// Bind each source role to its own span, even when a link crosses an
/// ownership boundary. Re-read both admissions before looking at rows.
pub fn from_narn(
    network: &crate::parity::NarnProjector<'_>,
    request: &frr_net_schema::ProjectionRequest,
    parties: &Parties,
    cut: Cut<'_>,
    observations: &BTreeMap<u32, (NetTime, ClaimId)>,
) -> Result<Candidates, Fault> {
    use frr_net_schema::{Level, LinkShape, TrackSlot};
    if &request.as_of != cut.as_of || request.level != Level::Meso {
        return Err(Fault::Clock);
    }
    network
        .authorize_record(request)
        .map_err(|_| Fault::Evidence)?;
    let support = network
        .pin
        .resolve_for(&network.carrier, request, super::parity::READ_SCOPE)
        .map_err(|_| Fault::Evidence)?;
    if support.ceiling == crate::coverage::Ceiling::Mixed {
        return Err(Fault::Evidence);
    }
    let selected = network
        .carrier
        .select(request)
        .map_err(|_| Fault::Physical)?;
    let arcs: BTreeMap<_, _> = network.pin.lines.rows.iter().map(|a| (a.arc, a)).collect();
    let mut out = Candidates::default();
    for l in &selected.carrier.links {
        if selected
            .graph
            .edges()
            .binary_search_by_key(&l.id, |e| e.0)
            .is_err()
        {
            continue;
        }
        let (version, len) =
            crate::carrier::link_version(l, network.pin.lines.digest).ok_or(Fault::Physical)?;
        let mut start = Mm::ZERO;
        for (&(n, _), range) in l.arcs.iter().zip(&l.measures) {
            let a = arcs.get(&i64::from(n)).ok_or(Fault::Physical)?;
            let (time, claim) = observations.get(&n).ok_or(Fault::Evidence)?;
            if &time.first_known.first_with != network.carrier.lines {
                return Err(Fault::Evidence);
            }
            let end = start
                .checked_add(range.length())
                .map_err(|_| Fault::Physical)?;
            let span = match l.shape {
                LinkShape::Open { .. } => SpanRef::linear(version, start, end, TrackSlot::Corridor),
                LinkShape::Closed { .. } => SpanRef::circular(
                    version,
                    start,
                    if start != Mm::ZERO && end == len {
                        Mm::ZERO
                    } else {
                        end
                    },
                    len,
                    TrackSlot::Corridor,
                ),
            }
            .map_err(|_| Fault::Physical)?;
            out.observe(parties, cut, a, span, time, *claim)?;
            start = end;
        }
        if start != len {
            return Err(Fault::Physical);
        }
    }
    Ok(out)
}

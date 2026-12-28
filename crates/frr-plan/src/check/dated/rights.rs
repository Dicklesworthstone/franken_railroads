//! Admission against a frozen M1 operating-leg projection. No public
//! claim, ownership inference or implicit interchange agreement is made.
use super::DatedRuns;
use crate::schema::{ClaimSource, NodeRef, ResourceClaim, ResourceRef, ServiceRun};
use frr_claim::{EvidenceRead, HalfOpenCivil, Membership, TimeBound, covers};
use frr_core::{
    Digest,
    ids::{AnchorRef, EvidenceCutId},
    key::{EntityKey, RailroadId, SegId},
    time::{ScenarioEpoch, TickInterval},
};
use frr_net_schema::{
    EndpointBasis, FacilityId, PointRef, Restriction, ValidBasis, ValidSpan,
    rights::{
        AdmissionRequest, DirectedSpan, EndpointPair, OperatingAction, OperatingLeg,
        OperatingLegId, RightsPredicate, TravelDirection,
    },
};

/// The independent operating request is deliberately separate from the
/// permission. Replaying the instrument as its own request proves nothing.
#[derive(Clone, Copy, Debug)]
pub struct Endpoint {
    pub stop: NodeRef,
    pub facility: FacilityId,
    pub point: PointRef,
}

#[derive(Clone, Copy, Debug)]
pub struct Assigned {
    pub operator: RailroadId,
    pub key: EntityKey,
}

#[derive(Debug, Clone)]
pub struct Traversal {
    pub segment: SegId,
    pub span: DirectedSpan,
    pub window: TickInterval,
    pub carrier: RailroadId,
    pub commercial: Option<RailroadId>,
    pub crew: Assigned,
    pub power: Assigned,
    pub traffic: String,
    pub action: OperatingAction,
    pub leg: OperatingLeg,
    /// Position of this span in the issued operating leg.
    pub position: usize,
    pub validity: ValidSpan,
    pub restrictions: Vec<Restriction>,
}

/// Ordered service trace and independently bound freight endpoints.
#[derive(Debug, Clone)]
pub struct RunRights {
    pub run: ServiceRun,
    pub origin: Endpoint,
    pub destination: Endpoint,
    pub shipment: Option<(Endpoint, Endpoint)>,
    /// Number of route spans passed on reaching each authored stop.
    pub stop_positions: Vec<usize>,
    pub traversals: Vec<Traversal>,
}

#[derive(Clone, Copy)]
pub struct RightsCut<'a> {
    pub cut: EvidenceCutId,
    pub anchor: AnchorRef,
    pub evidence: &'a dyn EvidenceRead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predicate {
    Access(RightsPredicate),
    UnknownRun,
    Route,
    Time,
    StartBasis,
    EndBasis,
    Coverage(Membership),
    Assignment,
    OperatorChange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub run: ServiceRun,
    pub leg: Option<OperatingLegId>,
    pub span: Option<DirectedSpan>,
    pub predicate: Predicate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Debit {
    pub carrier: RailroadId,
    pub crew: ResourceClaim,
    pub power: ResourceClaim,
    pub leg: Digest,
    pub validity: Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunAdmission {
    pub run: ServiceRun,
    pub cut: EvidenceCutId,
    pub anchor: AnchorRef,
    pub scope: Digest,
    pub debits: Vec<Debit>,
}

impl RunRights {
    /// A leg digest identifies the issued permission. These are the
    /// independently checked route mappings and additional conditions.
    pub(super) fn scope_digest(&self) -> Digest {
        let mut bytes = b"frr.plan.operating-scope/v1\0".to_vec();
        bytes.push(u8::from(self.shipment.is_some()));
        let freight = self.shipment.into_iter().flat_map(|(a, b)| [a, b]);
        for p in [self.origin, self.destination].into_iter().chain(freight) {
            match p.stop {
                NodeRef::Yard(id) => {
                    bytes.push(0);
                    bytes.extend(id.to_bytes());
                }
                NodeRef::Interchange(id) => {
                    bytes.push(1);
                    bytes.extend(id.to_bytes());
                }
                NodeRef::Customer(id) => {
                    bytes.push(2);
                    bytes.extend(id.to_bytes());
                }
                NodeRef::Segment(id) => {
                    bytes.push(3);
                    bytes.extend(id.to_bytes());
                }
            }
            bytes.extend(p.facility.to_bytes());
            bytes.extend(p.point.canonical_bytes());
        }
        bytes.extend((self.stop_positions.len() as u64).to_be_bytes());
        for &position in &self.stop_positions {
            bytes.extend((position as u64).to_be_bytes());
        }
        for t in &self.traversals {
            bytes.extend(t.segment.to_bytes());
            bytes.extend((t.position as u64).to_be_bytes());
            bytes.extend(Restriction::scope_digest(&t.restrictions).to_bytes());
        }
        Digest::hash(&bytes)
    }

    fn fault(&self, i: usize, predicate: Predicate) -> Finding {
        let step = self.traversals.get(i);
        Finding {
            run: self.run,
            leg: step.map(|t| t.leg.spec().id),
            span: step.map(|t| t.span),
            predicate,
        }
    }

    fn relation(&self, basis: EndpointBasis) -> Option<(Endpoint, Endpoint)> {
        match basis {
            EndpointBasis::OperatingLeg => Some((self.origin, self.destination)),
            EndpointBasis::Shipment => self.shipment,
        }
    }

    fn check_restriction(
        &self,
        t: &Traversal,
        restriction: &Restriction,
    ) -> Result<(), RightsPredicate> {
        let local = match t.action {
            OperatingAction::Pickup => Some(self.origin),
            OperatingAction::Setout => Some(self.destination),
            _ => None,
        };
        match restriction {
            Restriction::TrafficClass { allowed } if !allowed.contains(&t.traffic) => {
                Err(RightsPredicate::Traffic)
            }
            Restriction::Direction { with_increasing_s }
                if *with_increasing_s != (t.span.direction == TravelDirection::Increasing) =>
            {
                Err(RightsPredicate::Direction)
            }
            Restriction::LocalServiceOnly { industries }
                if !local.is_some_and(|p| {
                    matches!(p.stop, NodeRef::Customer(_)) && industries.contains(&p.facility)
                }) =>
            {
                Err(RightsPredicate::LocalScope)
            }
            Restriction::InterchangeOnly { at }
                if t.action != OperatingAction::Interchange
                    || ![self.origin.stop, self.destination.stop]
                        .iter()
                        .any(|s| matches!(s,NodeRef::Interchange(id) if at.contains(id))) =>
            {
                Err(RightsPredicate::Action)
            }
            Restriction::EndpointRelation {
                basis,
                origin,
                destination,
            } => {
                let (from, to) = self
                    .relation(*basis)
                    .ok_or(RightsPredicate::EndpointMapping(*basis))?;
                if (from.point, to.point) != (*origin, *destination) {
                    return Err(RightsPredicate::EndpointRelation(*basis));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// M1 uses declared synthetic instruments. Observations and unknown ends
/// cannot be promoted to instruments by a caller. Gauge verifies any
/// unbounded witness against the same knowledge anchor as the input cut.
fn basis(bound: TimeBound, proof: ValidBasis, declaration: Digest) -> bool {
    matches!(proof, ValidBasis::Instrument(id) if id.digest() == declaration)
        && matches!(
            bound,
            TimeBound::Exact(_) | TimeBound::Between { .. } | TimeBound::Unbounded { .. }
        )
}

fn check_time(epoch: ScenarioEpoch, cut: RightsCut<'_>, t: &Traversal) -> Result<(), Predicate> {
    let declaration = t.leg.permission().spec().evidence.declaration;
    let v = t.validity;
    if !basis(v.window.start(), v.start_basis, declaration) {
        return Err(Predicate::StartBasis);
    }
    if !basis(v.window.end(), v.end_basis, declaration) {
        return Err(Predicate::EndBasis);
    }
    let from = epoch.at(t.window.start).map_err(|_| Predicate::Time)?;
    let to = epoch.at(t.window.end).map_err(|_| Predicate::Time)?;
    let leg = HalfOpenCivil::new(from, to).map_err(|_| Predicate::Time)?;
    match covers(&[v.window], leg, cut.anchor, cut.evidence) {
        Membership::Holds => Ok(()),
        other => Err(Predicate::Coverage(other)),
    }
}

fn admit(
    trace: &RunRights,
    t: &Traversal,
    epoch: ScenarioEpoch,
    cut: RightsCut<'_>,
) -> Result<Debit, Predicate> {
    let endpoints = |(from, to): (Endpoint, Endpoint)| EndpointPair {
        origin: from.facility,
        destination: to.facility,
    };
    let actual = t
        .leg
        .admit(AdmissionRequest {
            position: t.position,
            route: std::slice::from_ref(&t.span),
            operating_carrier: t.carrier,
            commercial_carrier: t.commercial,
            action: t.action,
            traffic: &t.traffic,
            window: t.window,
            epoch: epoch.id(),
            leg_endpoints: Some(endpoints((trace.origin, trace.destination))),
            shipment_endpoints: trace.shipment.map(endpoints),
        })
        .map_err(|f| Predicate::Access(f.predicate))?;
    check_time(epoch, cut, t)?;
    for rule in &t.restrictions {
        trace
            .check_restriction(t, rule)
            .map_err(Predicate::Access)?;
    }
    let carrier = actual.operating_carrier;
    if t.crew.operator != carrier
        || t.power.operator != carrier
        || t.crew.key.kind().code() != 8
        || t.power.key.kind().code() != 7
    {
        return Err(Predicate::Assignment);
    }
    let claim = |resource| ResourceClaim {
        resource,
        from: t.window.start,
        to: t.window.end,
        qty: 1,
        by: ClaimSource::Occurrence(trace.run),
    };
    Ok(Debit {
        carrier,
        crew: claim(ResourceRef::Employee(t.crew.key)),
        power: claim(ResourceRef::Power(t.power.key)),
        leg: t.leg.digest(),
        validity: Digest::hash(&t.validity.canonical_bytes()),
    })
}

fn at_end(point: PointRef, span: DirectedSpan, first: bool) -> bool {
    let start = (span.direction == TravelDirection::Increasing) == first;
    point.link == span.span.link()
        && point.track == span.span.track()
        && point.s
            == if start {
                span.span.start()
            } else {
                span.span.end()
            }
}

/// Validate the complete service trace before handing any one of its
/// carrying edges to a path search. Each debit names the operating run.
/// Both graph and execution errors retain the same owned diagnostic.
/// Allocate it once, only on the rejected edge.
pub fn check_rights(
    schedule: &DatedRuns<'_>,
    trace: &RunRights,
    cut: RightsCut<'_>,
) -> Result<RunAdmission, Box<Finding>> {
    let fault = |i, p| Box::new(trace.fault(i, p));
    let run = schedule
        .occurrence(trace.run)
        .ok_or_else(|| fault(0, Predicate::UnknownRun))?;
    let service = schedule.services[&trace.run.service];
    let steps = &trace.traversals;
    let positions = &trace.stop_positions;
    if steps.is_empty()
        || steps.len() != service.route.len()
        || positions.len() != run.stops.len()
        || positions.first() != Some(&0)
        || positions.last() != Some(&steps.len())
        || !positions.is_sorted()
    {
        return Err(fault(
            steps.len().min(service.route.len()).saturating_sub(1),
            Predicate::Route,
        ));
    }
    if service.stops.first().map(|s| s.at) != Some(trace.origin.stop)
        || service.stops.last().map(|s| s.at) != Some(trace.destination.stop)
        || !at_end(trace.origin.point, steps[0].span, true)
        || !at_end(trace.destination.point, steps[steps.len() - 1].span, false)
    {
        return Err(fault(0, Predicate::Access(RightsPredicate::LegEndpoints)));
    }
    let mut debits = Vec::with_capacity(steps.len());
    for (i, t) in steps.iter().enumerate() {
        if t.segment != service.route[i] {
            return Err(fault(i, Predicate::Route));
        }
        if i > 0 && t.window.start < steps[i - 1].window.start {
            return Err(fault(i, Predicate::Time));
        }
        let stop_index = positions.partition_point(|&p| p <= i) - 1;
        if t.window.start < run.stops[stop_index].departure()
            || t.window.end > run.stops[stop_index + 1].departure()
        {
            return Err(fault(i, Predicate::Time));
        }
        if i > 0
            && steps[i - 1].carrier != t.carrier
            && (positions[stop_index] != i
                || !matches!(service.stops[stop_index].at, NodeRef::Interchange(_))
                || ![steps[i - 1].action, t.action].contains(&OperatingAction::Interchange))
        {
            return Err(fault(i, Predicate::OperatorChange));
        }
        let debit = admit(trace, t, schedule.clock.calendar.epoch, cut).map_err(|p| fault(i, p))?;
        debits.push(debit);
    }
    Ok(RunAdmission {
        run: trace.run,
        cut: cut.cut,
        anchor: cut.anchor,
        scope: trace.scope_digest(),
        debits,
    })
}

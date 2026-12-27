//! Permissions for the scripted local. A shortest physical path is only a
//! candidate. Check the complete directed leg and its clearance window.
use super::{Identities, WorldError, invalid, root};
use crate::{GeneratedTopology, routes::PhysicalRoutes};
use frr_core::{
    ids::ClaimId,
    time::{ScenarioEpoch, Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, FacilityId, HandoffStatus, Interchange, InterchangeKind, Jurisdiction, Party,
    PointRef, RightId, SpanRef,
    rights::{
        AdmissionRequest, DirectedSpan, EndpointBasis, EndpointConstraint, EndpointPair, LegSpec,
        OperatingAction, OperatingLeg, OperatingLegId, OperatingPermission, OperatingRightKind,
        PermissionSpec, ScenarioRightsEvidence, TravelDirection,
    },
};

pub(super) const UNROUTABLE: &str = "route/disconnected";
pub(super) const UNAUTHORIZED: &str = "route/outside-operating-permission";
pub const TRAFFIC: &str = "synthetic-local-freight";

pub(super) fn parties(ids: &Identities) -> Vec<Party> {
    // A synthetic name belongs to the firm table. Timed public aliases and
    // published Right records would require a real source release.
    ids.parties
        .iter()
        .map(|&id| Party {
            id,
            country: Jurisdiction::Us,
            names: Vec::new(),
            marks: Vec::new(),
            relations: Vec::new(),
            legal_entity: None,
        })
        .collect()
}

pub(super) fn handoff(
    net: &GeneratedTopology,
    ids: &Identities,
) -> Result<Interchange, WorldError> {
    let link = net
        .links
        .iter()
        .find(|l| l.to == net.interchange)
        .ok_or_else(|| invalid(UNROUTABLE))?;
    let span = span(net, link.id)?;
    let at = PointRef::new(span.link(), span.end(), span.track(), None)
        .map_err(|_| invalid("invalid interchange measure"))?;
    let adjacency = ClaimId::from_digest(root(
        "frr.gen.junction/v1",
        (net.graph.digest(), at.canonical_bytes(), ids.parties),
    )?);
    Ok(Interchange {
        id: ids.interchange,
        facility: FacilityId::new(net.interchange.get()),
        at,
        parties: ids.parties.into_iter().collect(),
        kind: InterchangeKind::Junction,
        crossing: None,
        basis: adjacency,
        status: HandoffStatus::Candidate { adjacency },
        ca_interchange: None,
    })
}

pub(super) fn span(
    net: &GeneratedTopology,
    id: frr_net_schema::LinkId,
) -> Result<SpanRef, WorldError> {
    net.graph
        .spans()
        .iter()
        .find(|s| s.link().link == id)
        .copied()
        .ok_or_else(|| invalid("missing generated span"))
}

fn route(
    net: &GeneratedTopology,
    from: AnchorId,
    to: AnchorId,
) -> Result<Vec<DirectedSpan>, WorldError> {
    let path = PhysicalRoutes::from_topology(net, from)
        .and_then(|routes| routes.path_to(to))
        .ok_or_else(|| invalid(UNROUTABLE))?;
    let mut at = from;
    let mut route = Vec::new();
    for id in path.links {
        let &(_, a, b) = net
            .graph
            .edges()
            .iter()
            .find(|(link, _, _)| *link == id)
            .ok_or_else(|| invalid(UNROUTABLE))?;
        let (next, direction) = if at == a {
            (b, TravelDirection::Increasing)
        } else if at == b {
            (a, TravelDirection::Decreasing)
        } else {
            return Err(invalid(UNROUTABLE));
        };
        route.push(DirectedSpan {
            span: span(net, id)?,
            direction,
        });
        at = next;
    }
    if at != to || route.is_empty() {
        return Err(invalid(UNROUTABLE));
    }
    Ok(route)
}

pub(super) struct Local<'a> {
    pub net: &'a GeneratedTopology,
    pub ids: &'a Identities,
    pub epoch: ScenarioEpoch,
    pub valid: TickInterval,
    pub train_mm: u64,
}

/// HYPOTHESIS. The scripted local runs at 4 m/s.
pub const SPEED_MM_PER_S: u64 = 4_000;

pub(super) fn travel_ms(distance_mm: u64) -> u64 {
    distance_mm.div_ceil(SPEED_MM_PER_S / 1_000)
}

impl Local<'_> {
    pub fn leg(
        &self,
        from: AnchorId,
        to: AnchorId,
        start: Tick,
    ) -> Result<OperatingLeg, WorldError> {
        let action = if to == self.net.yard {
            OperatingAction::Transit
        } else if to == self.net.interchange {
            OperatingAction::Interchange
        } else {
            OperatingAction::Setout
        };
        self.authorize(from, to, start, action)
    }

    pub(super) fn authorize(
        &self,
        from: AnchorId,
        to: AnchorId,
        start: Tick,
        action: OperatingAction,
    ) -> Result<OperatingLeg, WorldError> {
        let route = route(self.net, from, to)?;
        let endpoints = EndpointPair {
            origin: FacilityId::new(from.get()),
            destination: FacilityId::new(to.get()),
        };
        let carrier = self.ids.railroad;
        let declaration = root(
            "frr.gen.operating-grant/v1",
            (
                self.net.digest(),
                self.epoch,
                self.valid,
                carrier,
                from.to_bytes(),
                to.to_bytes(),
                TRAFFIC,
            ),
        )?;
        let permission = OperatingPermission::new(PermissionSpec {
            id: RightId::new(to.get()),
            kind: OperatingRightKind::DirectOperation,
            operating_carrier: carrier,
            commercial_carrier: None,
            route: route.clone(),
            actions: [action].into(),
            traffic: [TRAFFIC.to_owned()].into(),
            valid: self.valid,
            endpoint_constraints: vec![EndpointConstraint {
                basis: EndpointBasis::OperatingLeg,
                endpoints,
            }],
            evidence: ScenarioRightsEvidence {
                declaration,
                epoch: self.epoch.id(),
            },
        })
        .map_err(|_| invalid("invalid scenario operating permission"))?;
        // HYPOTHESIS: plan at 4 m/s including the rear of the train. The
        // local can only be accepted if the full interval fits its grant.
        // Kernel departures round each full span and the final rear clearance
        // independently. The miniature topology has only a leg-level clock.
        let crossings = self.net.card == "gen:shortline/v1";
        let amount = |mm| if crossings { travel_ms(mm) } else { mm };
        let total = route
            .iter()
            .try_fold(amount(self.train_mm), |n, s| {
                n.checked_add(amount(s.span.length().get()))
            })
            .ok_or_else(|| invalid("service travel overflow"))?;
        let duration = if crossings { total } else { travel_ms(total) };
        let end = i64::try_from(duration)
            .ok()
            .and_then(|ms| start.get().checked_add(ms))
            .ok_or_else(|| invalid("service time overflow"))?;
        let window = TickInterval {
            start,
            end: Tick::new(end),
        };
        let leg = OperatingLeg::new(
            LegSpec {
                id: OperatingLegId::new(to.get()),
                operating_carrier: carrier,
                commercial_carrier: None,
                route: route.clone(),
                action,
                traffic: TRAFFIC.to_owned(),
                window,
                leg_endpoints: Some(endpoints),
                shipment_endpoints: None,
            },
            permission,
        )
        .map_err(|_| invalid("invalid local operating leg"))?;
        leg.admit(AdmissionRequest {
            position: 0,
            route: &route,
            operating_carrier: carrier,
            commercial_carrier: None,
            action,
            traffic: TRAFFIC,
            window,
            epoch: self.epoch.id(),
            leg_endpoints: Some(endpoints),
            shipment_endpoints: None,
        })
        .map_err(|_| invalid(UNAUTHORIZED))?;
        Ok(leg)
    }
}

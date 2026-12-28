#![cfg(test)]
use super::{
    dated::{Clock, DAY, Route, horizon, rail, run},
    entity, span,
};
use crate::{
    check::dated::{
        expand_runs,
        rights::{
            Assigned, Endpoint, Finding, Predicate, RunAdmission, RunRights, Traversal,
            check_rights,
        },
    },
    schema::*,
};
use frr_core::{
    Digest,
    key::{RailroadId, SegId, ShipperSiteId},
    time::{Tick, UtcMillis},
};
use frr_net_schema::{
    FacilityId, InstrumentRef, PointRef, Restriction, SpanRef, TimeBound, ValidBasis, ValidSpan,
    ValidWindow, rights::*,
};
use std::collections::BTreeSet;

fn directed(id: u128) -> DirectedSpan {
    let mut bytes = b"frr.net.span.v1\0".to_vec();
    bytes.extend(id.to_be_bytes());
    bytes.extend([4; 32]);
    bytes.push(0);
    bytes.extend(0_u64.to_be_bytes());
    bytes.extend(1000_u64.to_be_bytes());
    bytes.extend([1, 1]);
    DirectedSpan {
        span: SpanRef::from_bytes(&bytes).unwrap(),
        direction: TravelDirection::Increasing,
    }
}

pub(super) fn trace(
    clock: &Clock,
    b: &OperatingPlanBody,
    i: usize,
    operator: RailroadId,
) -> RunRights {
    let s = &b.services[i];
    let key = i as u128 + 1;
    let path = directed(key);
    let raw = path.span;
    let from = Endpoint {
        stop: s.stops[0].at,
        facility: FacilityId::new(key),
        point: PointRef::new(raw.link(), raw.start(), raw.track(), None).unwrap(),
    };
    let to = Endpoint {
        stop: s.stops[1].at,
        facility: FacilityId::new(key + 1),
        point: PointRef::new(raw.link(), raw.end(), raw.track(), None).unwrap(),
    };
    let declaration = Digest::hash(&key.to_be_bytes());
    let permission = PermissionSpec {
        id: RightId::new(key),
        kind: OperatingRightKind::DirectOperation,
        operating_carrier: operator,
        commercial_carrier: None,
        route: vec![path],
        actions: BTreeSet::from([
            OperatingAction::Transit,
            OperatingAction::Pickup,
            OperatingAction::Setout,
        ]),
        traffic: BTreeSet::from(["grain".to_string()]),
        valid: span(0, DAY),
        endpoint_constraints: vec![],
        evidence: ScenarioRightsEvidence {
            declaration,
            epoch: clock.epoch.id(),
        },
    };
    let spec = LegSpec {
        id: OperatingLegId::new(9 + key),
        operating_carrier: operator,
        commercial_carrier: None,
        route: vec![path],
        action: OperatingAction::Transit,
        traffic: "grain".into(),
        window: span(0, DAY),
        leg_endpoints: Some(EndpointPair {
            origin: from.facility,
            destination: to.facility,
        }),
        shipment_endpoints: None,
    };
    let leg = OperatingLeg::new(spec, OperatingPermission::new(permission).unwrap()).unwrap();
    let basis = ValidBasis::Instrument(InstrumentRef::new(declaration));
    let validity = ValidSpan {
        window: ValidWindow::new(
            TimeBound::Exact(clock.epoch.origin()),
            TimeBound::Exact(clock.epoch.at(Tick::new(DAY)).unwrap()),
        )
        .unwrap(),
        start_basis: basis,
        end_basis: basis,
    };
    let start = i64::from(s.stops[0].depart.get());
    let movement = Traversal {
        segment: SegId::new_checked(u32::try_from(key).unwrap()),
        span: path,
        window: span(start, start + 1),
        carrier: operator,
        commercial: None,
        crew: Assigned {
            operator,
            key: entity(8, key as u64),
        },
        power: Assigned {
            operator,
            key: entity(7, key as u64),
        },
        traffic: "grain".into(),
        action: OperatingAction::Transit,
        leg,
        position: 0,
        validity,
        restrictions: vec![],
    };
    RunRights {
        run: run(b, i),
        origin: from,
        destination: to,
        shipment: None,
        stop_positions: vec![0, 1],
        traversals: vec![movement],
    }
}

fn modify(t: &mut Traversal, f: impl FnOnce(&mut LegSpec, &mut PermissionSpec)) {
    let mut leg = t.leg.spec().clone();
    let mut grant = t.leg.permission().spec().clone();
    f(&mut leg, &mut grant);
    t.leg = OperatingLeg::new(leg, OperatingPermission::new(grant).unwrap()).unwrap();
}

pub(super) fn instrument(host: bool) -> Route {
    let mut c = Route::new(1);
    let operator = if host { rail(7) } else { rail(1) };
    c.rights[0] = trace(&c.clock, &c.body, 0, operator);
    let t = &mut c.rights[0].traversals[0];
    t.commercial = Some(rail(1));
    t.power.key = entity(7, u64::from(operator.get()));
    t.crew.key = entity(8, u64::from(operator.get()));
    modify(t, |leg, grant| {
        grant.kind = if host {
            OperatingRightKind::Haulage
        } else {
            OperatingRightKind::Trackage {
                scope: TrScope::Overhead,
            }
        };
        grant.commercial_carrier = Some(rail(1));
        leg.commercial_carrier = Some(rail(1));
    });
    c
}

pub(super) fn pickup(c: &mut Route) {
    let t = &mut c.rights[0].traversals[0];
    t.action = OperatingAction::Pickup;
    modify(t, |leg, _| leg.action = OperatingAction::Pickup);
}

pub(super) fn expire(c: &mut Route, delta: i64) {
    let t = &mut c.rights[0].traversals[0];
    let expiry = c.clock.epoch.origin().get() + t.window.start.get() + delta;
    t.validity.window = ValidWindow::new(
        TimeBound::Exact(c.clock.epoch.origin()),
        TimeBound::Exact(UtcMillis::new(expiry)),
    )
    .unwrap();
}

pub(super) fn check(c: &Route) -> Result<RunAdmission, Finding> {
    let pin = c.clock.pin(AmbiguityRule::Refuse);
    let schedule = expand_runs(&c.body, horizon(), &pin).unwrap();
    check_rights(&schedule, &c.rights[0], c.cut()).map_err(|finding| *finding)
}

pub(super) fn expect(c: &Route, want: Predicate) {
    let finding = check(c).unwrap_err();
    let t = &c.rights[0].traversals[0];
    assert_eq!(finding.run, c.rights[0].run);
    assert_eq!(finding.leg, Some(t.leg.spec().id));
    assert_eq!(finding.span, Some(t.span));
    assert_eq!(finding.predicate, want);
}

pub(super) fn local_industry(c: &mut Route) {
    let site = NodeRef::Customer(ShipperSiteId::new_checked(90));
    c.body.services[0].stops[0].at = site;
    c.rights[0].origin.stop = site;
    let id = c.rights[0].origin.facility;
    pickup(c);
    let t = &mut c.rights[0].traversals[0];
    modify(t, |_, grant| {
        grant.kind = OperatingRightKind::Trackage {
            scope: TrScope::Local,
        }
    });
    t.restrictions.push(Restriction::LocalServiceOnly {
        industries: BTreeSet::from([id]),
    });
}

use super::fixtures::*;
use frr_kernel::{authority::*, legal::*};
use frr_net_schema::rights::*;

#[test]
fn rights_continuation_and_expiry() {
    let mut w = world();
    let mut local = movement(&[10]);
    let mut leg = local.leg.spec().clone();
    let mut permission = local.leg.permission().spec().clone();
    permission.kind = OperatingRightKind::Trackage {
        scope: TrScope::Overhead,
    };
    leg.action = OperatingAction::Pickup;
    local.action = leg.action;
    local.leg = OperatingLeg::new(leg, OperatingPermission::new(permission).unwrap()).unwrap();
    let pickup = issue(&mut w, 1, local);
    let mut wrong = movement(&[11]);
    wrong.operating_carrier = carrier(9);
    let tenant = issue(&mut w, 2, wrong);
    let through = ask(&mut w, 3, &[10, 11]);
    let PrivateReason::Rights(f) = refused(&mut w, 8, &pickup) else {
        panic!("local move on an overhead right")
    };
    assert_eq!(
        (f.leg, f.predicate, f.capable_carrier),
        (OperatingLegId::new(2), RightsPredicate::LocalScope, None)
    );
    let PrivateReason::Rights(f) = refused(&mut w, 8, &tenant) else {
        panic!("wrong operator")
    };
    assert_eq!(
        (f.predicate, f.capable_carrier),
        (RightsPredicate::OperatingCarrier, Some(carrier(2)))
    );
    let skipped = AuthorityRequest {
        units: vec![u(11)],
        ..through.clone()
    };
    assert_eq!(refused(&mut w, 9, &skipped), PrivateReason::InvalidPath);
    let grant = w.reserve(at(10), &through).unwrap().id;
    w.enter(at(11), through.train, grant, u(10)).unwrap();
    let before = w.clone();
    let PrivateReason::Rights(f) = w.enter(at(500), through.train, grant, u(11)).unwrap_err()
    else {
        panic!("unrechecked expiry")
    };
    assert_eq!(f.predicate, RightsPredicate::Validity);
    assert_eq!(f.leg, OperatingLegId::new(2));
    assert_eq!(w, before);
    assert_eq!(
        w.physical().claim_state(grant, u(10)),
        Ok(ClaimState::Occupied)
    );
    assert_eq!(
        w.physical().claim_state(grant, u(11)),
        Ok(ClaimState::Reserved)
    );
    let train = w.view(at(500)).unwrap().train(through.train).unwrap();
    assert_eq!((train.next, train.position), (1, 1));
    eprintln!(
        "local denied, capable carrier only on operator mismatch, denied expired continuation {f:?}"
    );
}

#[test]
fn actual_route_action_and_traffic_are_checked_separately_from_the_leg() {
    for predicate in [
        RightsPredicate::Span,
        RightsPredicate::Direction,
        RightsPredicate::Action,
        RightsPredicate::Traffic,
    ] {
        let mut w = world();
        let mut m = movement(&[10, 11]);
        match predicate {
            RightsPredicate::Span => m.path[1].path[0].span = span(11, 1, LEN),
            RightsPredicate::Direction => m.path[1].path[0].direction = TravelDirection::Decreasing,
            RightsPredicate::Action => m.action = OperatingAction::Pickup,
            RightsPredicate::Traffic => m.traffic = "oil".into(),
            _ => unreachable!(),
        }
        let r = issue(&mut w, 1, m);
        let PrivateReason::Rights(f) = refused(&mut w, 2, &r) else {
            panic!("{predicate:?}")
        };
        assert_eq!(f.predicate, predicate);
    }
}

#[test]
fn ptc_limit_refused() {
    let mut w = world();
    let r = ask(&mut w, 1, &[10, 11]);
    let limit = |through| {
        Some(EnforcementLimit {
            through,
            expires: t(300),
        })
    };
    w.set_limit(at(2), r.train, limit(1)).unwrap();
    assert_eq!(refused(&mut w, 3, &r), PrivateReason::PtcLimit(u(11)));
    w.set_limit(at(4), r.train, limit(2)).unwrap();
    let g = w.reserve(at(5), &r).unwrap().id;
    w.enter(at(6), r.train, g, u(10)).unwrap();
    w.set_limit(at(7), r.train, limit(1)).unwrap();
    assert_eq!(
        w.enter(at(8), r.train, g, u(11)),
        Err(PrivateReason::PtcLimit(u(11)))
    );
    w.set_limit(at(9), r.train, limit(2)).unwrap();
    assert_eq!(
        w.enter(at(300), r.train, g, u(11)),
        Err(PrivateReason::PtcLimit(u(11)))
    );
    assert_eq!(w.physical().claim_state(g, u(10)), Ok(ClaimState::Occupied));
    eprintln!("PTC extended, then shortened, then expired at the half-open endpoint");
}

use super::fixtures::*;
use frr_core::service::EvidenceId;
use frr_kernel::{authority::*, legal::*};
use frr_mow::*;
use frr_net_schema::{
    Known, Tri,
    rights::{OperatingLeg, OperatingPermission},
};

fn order(id: u64, from: u64, to: u64, mask: u16, speed: u32) -> SlowOrder {
    SlowOrder {
        id: SlowOrderId::new(id).unwrap(),
        coverage: vec![span(10, from, to)],
        network_version: net(),
        effective_from: t(20),
        speed_cap_mm_per_s: speed,
        applies_to: MovementClassSet(mask),
        cause: RestrictionCause::Weather,
        clearing: ClearingRequirement::Elapsed(t(30)),
        basis: ClaimRef::from_digest(hash(4)),
    }
}

#[test]
fn restriction_min_cap_and_zero_refuses() {
    let mut w = world();
    let r = ask(&mut w, 1, &[10]);
    let a = w.apply_order(at(2), order(1, 0, LEN, 1, 11_176)).unwrap();
    let b = w.apply_order(at(3), order(1, 10, LEN, 1, 4_470)).unwrap();
    w.apply_order(at(4), order(3, 20, LEN, 2, 17_882)).unwrap();
    w.apply_order(at(5), order(4, 0, LEN, 2, 0)).unwrap();
    assert_ne!(a, b);
    let cap = |w: &AuthorityWorld, ms| set(w, ms, std::slice::from_ref(&r)).grants[0].caps[0].1;
    assert_eq!(cap(&w, 19), None);
    assert_eq!(cap(&w, 20), Some(4_470));
    assert_eq!(w.view(at(20)).unwrap().unit(u(10)).max_mm_s, None);
    let g = w.reserve(at(21), &r).unwrap().id;
    let mut stop = order(5, LEN - 1, LEN, 1, 0);
    stop.effective_from = t(23);
    let z = w.apply_order(at(22), stop).unwrap();
    assert_eq!(
        w.enter(at(23), r.train, g, u(10)),
        Err(PrivateReason::StopOrder(u(10)))
    );
    assert_eq!(w.physical().claim_state(g, u(10)), Ok(ClaimState::Reserved));
    w.clear_order(at(30), b, ClearBy::Elapsed).unwrap();
    assert_eq!(
        w.enter(at(31), r.train, g, u(10)),
        Err(PrivateReason::StopOrder(u(10)))
    );
    w.clear_order(at(32), z, ClearBy::Elapsed).unwrap();
    assert_eq!(
        w.enter(at(33), r.train, g, u(10)).unwrap().max_mm_s,
        Some(11_176)
    );
    let mut stopped = world();
    let req = ask(&mut stopped, 1, &[10]);
    stopped
        .apply_order(at(2), order(6, 0, LEN, u16::MAX, 0))
        .unwrap();
    assert_eq!(
        refused(&mut stopped, 20, &req),
        PrivateReason::StopOrder(u(10))
    );
    assert_eq!(stopped.view(at(20)).unwrap().unit(u(10)).max_mm_s, Some(0));
    eprintln!(
        "two revisions, class mismatch, minimum speed, late 1 mm incursion and independent clearance"
    );
}

#[test]
fn missing_mapping_cannot_shorten_a_protection_order() {
    let mut w = world();
    let before = w.clone();
    assert_eq!(
        w.apply_order(at(1), order(8, LEN - 1, LEN + 1, 1, 0)),
        Err(PrivateReason::Projection(ProjectionError::OutsideCoverage))
    );
    let mut job = window();
    job.affected_spans = vec![span(8, 0, LEN + 1)];
    assert_eq!(
        w.propose_work(at(1), job),
        Err(PrivateReason::Projection(ProjectionError::OutsideCoverage))
    );
    assert_eq!(w, before);
    eprintln!("one uncovered millimetre rejects the complete order and work proposal");
}

#[test]
fn a_partial_restriction_only_governs_the_intersected_measure() {
    let mut w = world();
    let mut m = movement(&[10]);
    m.path[0].path[0].span = span(10, 0, 1000);
    let mut leg = m.leg.spec().clone();
    leg.route.clone_from(&m.path[0].path);
    let mut p = m.leg.permission().spec().clone();
    p.route.clone_from(&leg.route);
    m.leg = OperatingLeg::new(leg, OperatingPermission::new(p).unwrap()).unwrap();
    let r = issue(&mut w, 1, m);
    w.apply_order(at(2), order(6, 1000, LEN, 1, 0)).unwrap();
    assert_eq!(
        set(&w, 20, std::slice::from_ref(&r)).grants[0].caps,
        [(u(10), None)]
    );
    let mut wrong = order(7, 0, 500, 1, 0);
    wrong.network_version.root = hash(99);
    assert_eq!(
        w.apply_order(at(3), wrong),
        Err(PrivateReason::Projection(ProjectionError::WrongVersion))
    );
    w.apply_order(at(4), order(8, 999, LEN, 1, 0)).unwrap();
    assert_eq!(refused(&mut w, 20, &r), PrivateReason::StopOrder(u(10)));
    eprintln!("1000 mm boundary touches, 999 mm intersects, other network root denied");
}

fn evidence() -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(1),
        version: 1,
    }
}
fn window() -> WorkWindow {
    WorkWindow {
        id: WindowId::new(55).unwrap(),
        scope: WorkScopeRef::new_checked(hash(9)),
        network_version: net(),
        affected_spans: vec![span(8, 300, 400)],
        requested: TickInterval::new(t(10), t(50)).unwrap(),
        minimum_work_ms: 10,
        setup_ms: 1,
        release_ms: 1,
        gang: GangRequirement {
            crafts: vec![(1, 2)],
            equipment: vec![2],
            qualification: vec![evidence()],
        },
        prerequisites: vec![],
        diversion: None,
    }
}
fn grant(job: &WorkWindow) -> Change {
    Change::Grant(GrantObservation {
        possession: SimPossessionRef(hash(51)),
        at: at(10),
        proposal: job.digest(),
        protection: evidence(),
        occupants: vec![],
        approach_locks: vec![],
        assigned: job.gang.clone(),
        met: vec![],
    })
}

#[test]
fn work_window_unit_not_grantable() {
    let mut w = world();
    let r = ask(&mut w, 1, &[8]);
    let crossing = ask(&mut w, 2, &[9]);
    let job = window();
    let id = job.id;
    w.propose_work(at(4), job.clone()).unwrap();
    assert_eq!(set(&w, 5, std::slice::from_ref(&r)).grants.len(), 1);
    let mut race = w.clone();
    race.reserve(at(6), &crossing).unwrap();
    let before = race.clone();
    assert!(race.commit_work(at(10), id, grant(&job)).is_err());
    assert_eq!(before, race);
    assert_eq!(race.work().state(id), Some(&WindowState::Proposed));
    w.commit_work(at(10), id, grant(&job)).unwrap();
    let permit = WorkPermit {
        window: id,
        possession: SimPossessionRef(hash(51)),
    };
    assert_eq!(refused(&mut w, 11, &r), PrivateReason::WorkWindow(u(8)));
    assert_eq!(
        refused(&mut w, 11, &crossing),
        PrivateReason::WorkWindow(u(9))
    );
    w.commit_work(at(12), id, Change::Start(permit.possession))
        .unwrap();
    assert_eq!(refused(&mut w, 51, &r), PrivateReason::WorkWindow(u(8)));
    assert_eq!(w.physical().possession_holder(u(8)), Some(id.0));
    let attempt = Attempt {
        permit,
        attempt: WorkAttemptId::new_checked(51),
        asset: AssetId::new_checked(8),
        installation: None,
        category: MowCategory::Rail,
        maintainer: MaintainerRef::new_checked(hash(2)),
        quantities: vec![WorkQuantity {
            kind: WorkQuantityKind::MaterialIssued,
            qty: Qty {
                amount: 1,
                unit: ITEMS,
            },
        }],
        at: at(52),
    };
    assert_eq!(w.attempt(attempt.clone()), Ok(Recorded::New));
    w.commit_work(
        at(53),
        id,
        Change::Release {
            possession: permit.possession,
            disposition: WorkDisposition::ZeroScope,
        },
    )
    .unwrap();
    assert_eq!(w.attempt(attempt), Ok(Recorded::Replay));
    let g = w.reserve(at(54), &r).unwrap().id;
    w.enter(at(55), r.train, g, u(8)).unwrap();
    eprintln!(
        "proposal grants no protection, conflict atomic, overrun protected until release and real train entry"
    );
}

#[test]
fn enforcement_fails_closed_on_degraded_unknown_or_stale_controls() {
    for (mode, expected) in [
        (0, ControlFault::Degraded),
        (1, ControlFault::Unresolved),
        (2, ControlFault::MissingDimension),
        (3, ControlFault::OutsideValidity),
    ] {
        let mut tracks = (1..=12).map(track).collect::<Vec<_>>();
        let c = &mut tracks[9].unit.control;
        let Known::Known(ref mut e) = c.enforcement.value else {
            panic!()
        };
        match mode {
            0 => e.ptc.operational = Tri::No,
            1 => e.ptc.installed = Tri::Unknown,
            2 => c.protection.value = Known::Unknown,
            _ => {
                c.authority.valid = frr_claim::ValidWindow::new(
                    frr_claim::TimeBound::Exact(frr_core::time::UtcMillis::new(0)),
                    frr_claim::TimeBound::Exact(frr_core::time::UtcMillis::new(499)),
                )
                .unwrap()
            }
        }
        let mut w = AuthorityWorld::new(rules(tracks));
        let r = ask(&mut w, 1, &[10]);
        assert_eq!(
            refused(&mut w, 3, &r),
            PrivateReason::Control(u(10), expected)
        );
    }
}

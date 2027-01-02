use super::fixtures::*;
use frr_core::key::SegId;
use frr_kernel::{authority::*, legal::*};
use std::collections::BTreeSet;

#[test]
fn capacity_and_conflict_sets() {
    let mut w = world();
    let a = ask(&mut w, 1, &[10]);
    let b = ask(&mut w, 2, &[10]);
    let c = ask(&mut w, 3, &[8]);
    let d = ask(&mut w, 4, &[9]);
    let first = w.reserve(at(10), &a).unwrap();
    w.enter(at(11), a.train, first.id, u(10)).unwrap();
    assert_eq!(refused(&mut w, 12, &b).truth_code().unwrap().raw(), 701);
    let before = w.clone();
    assert!(w.reserve_joint(at(13), &[c.clone(), d.clone()]).is_err());
    assert_eq!(w, before);
    let grant = w.reserve(at(13), &c).unwrap();
    assert_eq!(
        w.view(at(14)).unwrap().unit(u(9)).route_lock,
        Some(grant.id)
    );
    assert_eq!(refused(&mut w, 14, &d).truth_code().unwrap().raw(), 705);
    eprintln!("capacity one and overlapping interlocking transactions preserve the first train");
}

#[test]
fn capacity_k_yard_limit() {
    let mut w = world();
    let reqs = (1..=4).map(|n| ask(&mut w, n, &[6])).collect::<Vec<_>>();
    protect(&mut w,6,3);
    for (i, r) in reqs.iter().take(3).enumerate() {
        let n = 10 + i64::try_from(i).unwrap() * 2;
        let g = w.reserve(at(n), r).unwrap();
        w.enter(at(n + 1), r.train, g.id, u(6)).unwrap();
    }
    assert_eq!(
        w.view(at(18)).unwrap().unit(u(6)).occupants,
        [train(1), train(2), train(3)]
    );
    assert_eq!(
        refused(&mut w, 18, &reqs[3]).truth_code().unwrap().raw(),
        701
    );
    assert_eq!(w.view(at(18)).unwrap().unit(u(6)).intervals.len(),3);
    for r in &reqs[..3] {
        assert_eq!(w.separation().current(u(6),r.train).unwrap().witness().unwrap().holders.len(),2)
    }
    eprintln!("three witnessed occupants pass, the fourth exceeds capacity");
}

#[test]
fn length_vs_clear_length_rc704() {
    let mut w = world();
    let mut long = movement(&[7]);
    long.length_mm = 2_100_000;
    let r = issue(&mut w, 1, long);
    let mut fits = movement(&[7]);
    fits.length_mm = 2_000_000;
    let equal = issue(&mut w, 2, fits);
    let reason = refused(&mut w, 10, &r);
    assert_eq!(reason.truth_code().unwrap().raw(), 704);
    assert_eq!(reason.visible_length_code().unwrap().raw(), 401);
    w.reserve(at(10), &equal).unwrap();
    eprintln!("2100 m fails, exactly 2000 m fits");
}

#[test]
fn opposing_direction_rc702() {
    let mut w = world();
    let a = ask(&mut w, 1, &[1, 4]);
    let mut reverse = movement(&[3, 5]);
    reverse.path[0].direction = Direction::Reverse;
    let b = issue(&mut w, 2, reverse);
    let grant = w.reserve(at(10), &a).unwrap();
    assert_eq!(refused(&mut w, 11, &b).truth_code().unwrap().raw(), 702);
    w.release(at(12), a.train, grant.id, Release::CancelUnused)
        .unwrap();
    w.reserve(at(13), &b).unwrap();
    eprintln!("opposite entry remains held across disjoint slots until cancellation");
}

#[test]
fn direction_claims_two_holders() {
    let mut w = world();
    let a = ask(&mut w, 1, &[2, 4]);
    let b = ask(&mut w, 2, &[1, 4]);
    protect(&mut w,4,2);
    let pair = w.reserve_joint(at(10), &[a.clone(), b.clone()]).unwrap();
    let (x, y) = (pair[0].id, pair[1].id);
    let holders = |w: &AuthorityWorld| {
        w.physical()
            .traffic_segment(w.rules().segment(u(1)).unwrap())
            .unwrap()
            .direction_lock
    };
    assert_eq!(holders(&w).unwrap().holders, BTreeSet::from([x, y]));
    w.enter(at(11), a.train, x, u(2)).unwrap();
    assert_eq!(
        w.release(at(12), a.train, x, Release::Tail(u(2))),
        Err(PrivateReason::Physical(AuthorityError::HeadNotBeyond(u(2))))
    );
    w.enter(at(13), a.train, x, u(4)).unwrap();
    w.release(at(14), a.train, x, Release::Tail(u(2))).unwrap();
    assert_eq!(holders(&w).unwrap().holders, BTreeSet::from([y]));
    w.enter(at(15), b.train, y, u(1)).unwrap();
    w.enter(at(16), b.train, y, u(4)).unwrap();
    w.release(at(17), b.train, y, Release::Tail(u(1))).unwrap();
    assert!(holders(&w).is_none());
    assert_eq!(w.physical().holders(u(4)).collect::<Vec<_>>(), [x, y]);
    eprintln!("two eastbound holds, one, then none, both sidings still held");
}

#[test]
fn far_end_reservation_required_rc703() {
    let mut w = world();
    let r = ask(&mut w, 1, &[1, 2]);
    let mut pass = movement(&[1, 4]);
    pass.path[1].stand_clear = false;
    let b = issue(&mut w, 2, pass);
    for req in [r, b] {
        let reason = refused(&mut w, 5, &req);
        assert_eq!(reason.truth_code().unwrap().raw(), 703);
        assert_eq!(
            reason,
            PrivateReason::Physical(AuthorityError::MissingExit {
                segment: SegId::new_checked(1),
                unit: u(4)
            })
        );
    }
    eprintln!("absent exit and transit-only exit both fail");
}

#[test]
fn overlapping_routes_claim_the_same_diamond() {
    let tracks = (8..=11).map(track).collect();
    let lock = |a, b| RouteLock {
        interlocking: IlId(2),
        conflict_set: BTreeSet::from([u(a), u(b)]),
    };
    let rules = AuthorityRules::new(
        net(),
        OperatingClock {
            epoch: epoch(),
            tick_zero: frr_core::time::UtcMillis::new(0),
        },
        tracks,
        vec![],
        vec![lock(8, 9), lock(9, 10), lock(10, 11)],
    )
    .unwrap();
    let mut w = AuthorityWorld::new(rules);
    let first = ask(&mut w, 1, &[8]);
    let conflicting = ask(&mut w, 2, &[10]);
    let disjoint = ask(&mut w, 3, &[11]);
    let g = w.reserve(at(10), &first).unwrap().id;
    assert_eq!(w.view(at(10)).unwrap().unit(u(10)).route_lock, Some(g));
    assert_eq!(
        refused(&mut w, 11, &conflicting)
            .truth_code()
            .unwrap()
            .raw(),
        705
    );
    w.reserve(at(11), &disjoint).unwrap();
    eprintln!(
        "routes {{8,9}} and {{9,10}} conflict through 9, {{10,11}} remains compatible with {{8,9}}"
    );
}

#[test]
fn route_conflict_rc705() {
    let mut w = world();
    let a = ask(&mut w, 1, &[8]);
    let b = ask(&mut w, 2, &[9]);
    let g = w.reserve(at(10), &a).unwrap();
    assert_eq!(refused(&mut w, 11, &b).truth_code().unwrap().raw(), 705);
    w.enter(at(12), a.train, g.id, u(8)).unwrap();
    assert_eq!(refused(&mut w, 13, &b).truth_code().unwrap().raw(), 705);
    w.release(at(14), a.train, g.id, Release::Tail(u(8)))
        .unwrap();
    w.reserve(at(15), &b).unwrap();
    eprintln!("conflicting route blocked before and after head entry until tail clearance");
}

#[test]
fn one_transaction_last_track() {
    let mut w = world();
    let a = ask(&mut w, 1, &[7]);
    let b = ask(&mut w, 2, &[7]);
    let one = w.reserve(at(5), &a).unwrap();
    assert_eq!(refused(&mut w, 6, &b).truth_code().unwrap().raw(), 701);
    let row = w.view(at(6)).unwrap().unit(u(7));
    assert_eq!(row.reservation.unwrap().grant, one.id);
    assert_eq!(w.physical().holders(u(7)).count(), 1);
    eprintln!("two requests, one receiving track and one committed grant");
}

#[test]
fn joint_use_accumulating_check() {
    let mut w = world();
    let first = ask(&mut w, 1, &[7]);
    let second = ask(&mut w, 2, &[7]);
    let reqs = [first, second];
    let preview = set(&w, 10, &reqs);
    assert_eq!(preview.grants.len(), 2);
    let before = w.clone();
    assert_eq!(
        w.reserve_joint(at(10), &reqs),
        Err(PrivateReason::Physical(AuthorityError::Capacity(u(7))))
    );
    assert_eq!(before, w);
    for req in &reqs {
        let granted = w.clone().reserve(at(10), req).unwrap();
        assert_eq!(granted.id, preview.grants[0].reservation.unwrap().grant);
    }
    eprintln!(
        "two independent previews, atomic rollback including counter, either reservation alone succeeds"
    );
}

#[test]
fn release_only_own_claims() {
    let mut w = world();
    let a = ask(&mut w, 1, &[1, 4]);
    let b = ask(&mut w, 2, &[2, 4]);
    protect(&mut w,4,2);
    let x = w.reserve(at(10), &a).unwrap().id;
    let y = w.reserve(at(11), &b).unwrap().id;
    let before = w.clone();
    assert_eq!(
        w.release(at(12), b.train, x, Release::CancelUnused),
        Err(PrivateReason::Physical(AuthorityError::WrongTrain))
    );
    assert_eq!(before, w);
    w.release(at(13), a.train, x, Release::CancelUnused)
        .unwrap();
    assert_eq!(
        w.physical()
            .segment_holders(SegId::new_checked(1))
            .collect::<Vec<_>>(),
        [y]
    );
    assert_eq!(w.physical().holders(u(4)).collect::<Vec<_>>(), [y]);
    assert_eq!(
        w.view(at(14))
            .unwrap()
            .unit(u(4))
            .reservation
            .unwrap()
            .for_train,
        b.train
    );
    eprintln!("owner A cannot be cancelled by B and cannot free B's claims");
}

#[test]
fn expiry_releases_no_occupied_track() {
    let mut w = world();
    let a = ask(&mut w, 1, &[7]);
    let b = ask(&mut w, 2, &[10]);
    let x = w.reserve(at(4), &a).unwrap().id;
    let y = w.reserve(at(5), &b).unwrap().id;
    w.enter(at(6), a.train, x, u(7)).unwrap();
    assert_eq!(
        w.release(at(499), b.train, y, Release::ExpireUnused),
        Err(PrivateReason::NotExpired)
    );
    w.release(at(500), b.train, y, Release::ExpireUnused)
        .unwrap();
    assert_eq!(
        w.release(at(501), a.train, x, Release::ExpireUnused),
        Err(PrivateReason::Physical(AuthorityError::AlreadyEntered))
    );
    assert_eq!(w.physical().claim_state(x, u(7)), Ok(ClaimState::Occupied));
    w.release(at(502), a.train, x, Release::Tail(u(7))).unwrap();
    assert_eq!(w.physical().holders(u(7)).count(), 0);
    eprintln!("unused slot freed at deadline, occupied slot freed only on actual rear exit");
}

#[test]
fn cut_acquires_crew_engine_lead_and_receiving_space_together() {
    let mut w = world();
    let engine = key(7, 90);
    let crew = key(8, 91);
    let build = |n| {
        let mut m = movement(&[n, 6]);
        m.path[1].stand_clear = true;
        m.cut = Some(CutResources {
            engine: Some(engine),
            crew: BTreeSet::from([crew]),
            lead: Some(u(n)),
            receiving: Some(u(6)),
        });
        m
    };
    let a = issue(&mut w, 1, build(10));
    let b = issue(&mut w, 2, build(11));
    let mut wrong = build(12);
    wrong.path[1].stand_clear = false;
    let c = issue(&mut w, 3, wrong);
    assert_eq!(refused(&mut w, 9, &c), PrivateReason::MissingResource(u(6)));
    let x = w.reserve(at(10), &a).unwrap().id;
    assert_eq!(refused(&mut w, 11, &b), PrivateReason::ResourceClaim(crew));
    assert!(w.physical().holders(u(11)).next().is_none());
    for k in [engine, crew] {
        assert_eq!(w.view(at(11)).unwrap().equipment_holder(k), Some(x));
    }
    w.release(at(12), a.train, x, Release::CancelUnused)
        .unwrap();
    let y = w.reserve(at(13), &b).unwrap().id;
    assert_eq!(w.view(at(14)).unwrap().equipment_holder(engine), Some(y));
    eprintln!(
        "cut equipment, employees, lead and receiving capacity acquired and released together"
    );
}

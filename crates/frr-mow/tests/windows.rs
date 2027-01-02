pub mod support;
use MowRefusal::*;
use frr_core::refusal::{ExitCode, RetryClass};
use frr_degrade::{
    CardQuery, ConditionCellId, DegradationLaw, ExposureSlice, History, Regime, Timing,
};
use frr_mow::*;
use support::*;

#[test]
fn work_only_inside_possession() {
    let s = scenario();
    let id = s.id();
    let err = Err(NoPossession { window: id });
    for mut d in [s.proposed(), s.granted()] {
        let before = d.clone();
        eprintln!("reject attempt and completion in {:?}", d.state(id));
        assert_eq!(d.record_attempt(s.attempt()), err);
        assert_eq!(d.complete(s.completion(s.area())), err);
        assert_eq!(d, before);
        assert!(d.ledger().usage().is_empty());
    }
    let mut d = s.working();
    let mut a = s.attempt();
    a.permit.possession = SimPossessionRef(hash(999));
    assert_eq!(d.record_attempt(a), err);
    assert_eq!(d.complete(s.completion(s.area())), Err(MissingAttempt));
    assert_eq!(d.record_attempt(s.attempt()), Ok(Recorded::New));
    let c = s.completion(s.area());
    let work = c.intervention.work;
    assert_eq!(d.complete(c), Ok(Recorded::New));
    d.commit(
        id,
        ev(s.release_at),
        s.release(WorkDisposition::Completed(vec![work])),
    )
    .unwrap();
    let mut fresh = s.attempt();
    fresh.attempt = WorkAttemptId::new_checked(600);
    fresh.at = ev(s.release_at + 1);
    assert_eq!(d.record_attempt(fresh), err);
    assert_eq!(d.ledger().usage().len(), 2);
}

#[test]
fn no_possession_maps_to_rc420() {
    let r = NoPossession {
        window: scenario().id(),
    }
    .cab_row()
    .unwrap();
    eprintln!("registry {:?} {:?} {}", r.code, r.exit, r.meaning);
    assert_eq!(r.code.raw(), 420);
    assert_eq!(r.exit, Some(ExitCode::SAFETY_AUTH));
    assert_eq!(r.retry, RetryClass::Never);
    assert!(r.meaning.starts_with("Work without possession:"));
    assert!(WrongClearance.cab_row().is_none());
}

#[test]
fn window_transitions_closed() {
    use WindowState::*;
    let s = scenario();
    let possession = s.permit().possession;
    let witness = ScheduleConflictRef(hash(11));
    let states = [
        Proposed,
        Granted { possession },
        Working { possession },
        Released {
            disposition: WorkDisposition::ZeroScope,
        },
        Infeasible { witness },
    ];
    let legal = [(0, 1), (0, 4), (1, 0), (1, 2), (1, 4), (2, 3)];
    for (i, from) in states.iter().enumerate() {
        for (j, to) in states.iter().enumerate() {
            assert_eq!(
                from.permits(to),
                legal.contains(&(i, j)),
                "{from:?} -> {to:?}"
            );
        }
    }
    assert!(!states[1].permits(&Working {
        possession: SimPossessionRef(hash(212))
    }));
    let mut d = s.granted();
    d.commit(
        s.id(),
        ev(s.grant_at + 1),
        Change::Revoke {
            possession,
            conflict: None,
        },
    )
    .unwrap();
    assert_eq!(d.state(s.id()), Some(&Proposed));
    let mut grant = s.grant();
    grant.at = ev(s.grant_at + 2);
    assert_eq!(
        d.commit(s.id(), grant.at, Change::Grant(grant)),
        Err(DuplicateIdentity)
    );
    d.commit(s.id(), ev(s.grant_at + 3), Change::Infeasible(witness))
        .unwrap();
    assert_eq!(
        d.propose(ev(s.grant_at + 4), s.window()),
        Err(DuplicateIdentity)
    );
    let mut d = s.granted();
    d.commit(
        s.id(),
        ev(s.grant_at + 1),
        Change::Revoke {
            possession,
            conflict: Some(witness),
        },
    )
    .unwrap();
    assert_eq!(d.state(s.id()), Some(&states[4]));
    eprintln!("checked all 25 transition pairs, both revocations, key and grant reuse");
}

#[test]
fn stale_frontier_clearance_and_prerequisites_are_atomic() {
    let s = scenario();
    let mut d = s.proposed();
    let before = d.clone();
    for k in 0..7 {
        let mut g = s.grant();
        match k {
            0 => g.occupants.push(s.id().0),
            1 => g.approach_locks.push(s.id().0),
            2 => g.proposal = hash(0),
            3 => g.assigned.qualification.clear(),
            4 => g.met.clear(),
            5 => g.at = ev(s.end - s.minimum_ms),
            _ => g.at = ev(s.propose_at - 1),
        }
        let err = match k {
            0..=2 => NoClearance,
            3 | 4 => MissingPrerequisite,
            5 => InvalidSchedule,
            _ => NonForward,
        };
        assert_eq!(d.commit(s.id(), g.at, Change::Grant(g)), Err(err));
        assert_eq!(d, before);
    }
    let g = s.grant();
    d.commit(s.id(), g.at, Change::Grant(g)).unwrap();
    assert_eq!(
        d.commit(
            s.id(),
            ev(s.start_at - 1),
            Change::Start(s.permit().possession)
        ),
        Err(InvalidSchedule)
    );
    let mut altered = s.window();
    altered.gang.qualification.push(evidence(9));
    assert_ne!(altered.digest(), s.window().digest());
    eprintln!("late tail, approach lock, grant time and readiness cannot leak a grant");
}

#[test]
fn protection_cannot_assume_disjoint_tracks_or_epochs() {
    use frr_core::quantity::Mm;
    use frr_net_schema::{GeometryVersionId, TrackSlot};
    let s = scenario();
    let mut later = s.clone();
    later.window = 2;
    later.possession = 52;
    let length = Mm::new(s.length_mm);
    let linear = |l, slot| SpanRef::linear(l, Mm::ZERO, length, slot).unwrap();
    let mut old = link();
    old.geometry_version = GeometryVersionId::new(hash(202));
    let stale = linear(old, TrackSlot::Main(1));
    let ring = SpanRef::circular(link(), Mm::ZERO, length, length, TrackSlot::Main(1)).unwrap();
    let entire = linear(link(), TrackSlot::Corridor);
    let second = linear(link(), TrackSlot::Main(2));
    for (area, result) in [
        (stale, Err(WrongMapping)),
        (ring, Err(WrongMapping)),
        (entire, Err(OverlappingPossession)),
        (second, Ok(())),
        (span(s.length_mm, s.length_mm + 1), Ok(())),
    ] {
        let mut d = s.proposed();
        let mut proposal = later.window();
        proposal.affected_spans = vec![area];
        let mut g = later.grant();
        g.proposal = proposal.digest();
        g.at = ev(later.grant_at + 1);
        d.propose(ev(s.propose_at + 1), proposal).unwrap();
        let first = s.grant();
        d.commit(s.id(), first.at, Change::Grant(first)).unwrap();
        let before = d.clone();
        assert_eq!(
            d.commit(later.id(), g.at, Change::Grant(g)),
            result,
            "{area:?}"
        );
        if result.is_err() {
            assert_eq!(d, before);
        }
    }
    let mut orders = SlowOrders::default();
    let mut order = restriction(1, 0, 100, 1, 0);
    order.coverage = vec![entire];
    orders.apply(ev(1), order).unwrap();
    for area in [second, s.area()] {
        assert_eq!(
            orders.cap(ev(10), network(), area, MovementClassSet(1)),
            Ok(Some(0))
        );
    }
    assert_eq!(
        orders.cap(ev(10), network(), stale, MovementClassSet(1)),
        Err(WrongMapping)
    );
    let mut d = s.working();
    d.record_attempt(s.attempt()).unwrap();
    for area in [second, entire, stale, ring] {
        assert_eq!(d.complete(s.completion(area)), Err(InvalidScope));
    }
    d.complete(s.completion(s.area())).unwrap();
    eprintln!("same link, stale geometry, ring, corridor, Main 2 and touching half-open spans");
}

#[test]
fn overrun_keeps_protection() {
    let s = scenario();
    let mut later = s.clone();
    later.window = 2;
    later.possession = 52;
    later.start = s.end;
    later.grant_at = later.start;
    later.end = s.end + 100_000;
    let mut d = s.proposed();
    d.propose(ev(s.propose_at + 1), later.window()).unwrap();
    let g = s.grant();
    d.commit(s.id(), g.at, Change::Grant(g)).unwrap();
    d.commit(s.id(), ev(s.start_at), Change::Start(s.permit().possession))
        .unwrap();
    d.record_attempt(s.attempt()).unwrap();
    let mut c = s.completion(s.area());
    c.intervention.at = ev(s.end + 10);
    let work = c.intervention.work;
    let mut g = later.grant();
    assert_eq!(
        d.commit(later.id(), g.at, Change::Grant(g.clone())),
        Err(OverlappingPossession)
    );
    d.complete(c).unwrap();
    assert_eq!(
        d.state(s.id()).unwrap().protection(),
        Some(s.permit().possession)
    );
    let release = s.release(WorkDisposition::Completed(vec![work]));
    assert_eq!(
        d.commit(s.id(), ev(s.end + 11), release.clone()),
        Err(InvalidSchedule)
    );
    d.commit(s.id(), ev(s.end + 10 + s.release_ms), release)
        .unwrap();
    g.at = ev(s.end + 11 + s.release_ms);
    d.commit(later.id(), g.at, Change::Grant(g)).unwrap();
    eprintln!(
        "second window waited through overrun and release {:?}",
        d.state(later.id())
    );
}

#[test]
fn zero_scope_attempt_emits_usage() {
    let s = scenario();
    let mut d = s.working();
    let mut a = s.attempt();
    for (kind, amount) in [
        (WorkQuantityKind::MaterialIssued, 10),
        (WorkQuantityKind::MaterialReturned, 7),
        (WorkQuantityKind::MaterialLost, 3),
    ] {
        a.quantities.push(WorkQuantity {
            kind,
            qty: Qty {
                amount,
                unit: ITEMS,
            },
        });
    }
    let mut wrong = a.clone();
    wrong.quantities.last_mut().unwrap().qty.amount += 1;
    assert_eq!(d.record_attempt(wrong), Err(InvalidQuantity));
    assert_eq!(
        d.commit(
            s.id(),
            ev(s.release_at),
            s.release(WorkDisposition::ZeroScope)
        ),
        Err(WrongDisposition)
    );
    d.record_attempt(a.clone()).unwrap();
    d.commit(
        s.id(),
        ev(s.release_at),
        s.release(WorkDisposition::ZeroScope),
    )
    .unwrap();
    eprintln!("interrupted mobilization {:?}", d.ledger().usage());
    assert!(
        matches!(d.ledger().usage(),[UsageEvent::WorkAttempt{quantities,..}] if quantities==&a.quantities)
    );
}

#[test]
fn retry_dedupes_attempt_and_completion() {
    let s = scenario();
    let mut d = s.working();
    let a = s.attempt();
    let c = s.completion(s.area());
    let r = Retirement {
        permit: s.permit(),
        work: c.intervention.work,
        at: ev(s.complete_at + 1),
    };
    d.record_attempt(a.clone()).unwrap();
    d.complete(c.clone()).unwrap();
    d.retire(r).unwrap();
    d.commit(
        s.id(),
        ev(s.release_at),
        s.release(WorkDisposition::Completed(vec![r.work])),
    )
    .unwrap();
    let before = d.clone();
    assert_eq!(d.record_attempt(a.clone()), Ok(Recorded::Replay));
    assert_eq!(d.complete(c.clone()), Ok(Recorded::Replay));
    assert_eq!(d.retire(r), Ok(Recorded::Replay));
    let mut changed = a;
    changed.quantities[0].qty.amount += 1;
    assert_eq!(d.record_attempt(changed), Err(DuplicateIdentity));
    let mut changed = c;
    changed.coverage.clear();
    assert_eq!(d.complete(changed), Err(DuplicateIdentity));
    assert_eq!(d, before);
    let facts = d.ledger().usage();
    assert!(matches!(
        facts,
        [
            UsageEvent::WorkAttempt { .. },
            UsageEvent::WorkCompleted { .. },
            UsageEvent::Retirement { .. }
        ]
    ));
    assert_eq!(
        facts[0].digest().to_string(),
        "36a6aec384484d401969d3a9569f65f44730f933c901268e49f63ff86b95f43e"
    );
    assert_eq!(
        facts[1].digest().to_string(),
        "d9cb2be2fa06e3ed118af4347903d7d1cca475d07dbec47b374e072fba221c84"
    );
    eprintln!("three usage families, retries after release and a changed payload checked");
}

#[test]
fn completion_changes_only_its_scope() {
    let s = scenario();
    let mut d = s.working();
    d.record_attempt(s.attempt()).unwrap();
    let boundary = s.length_mm * 2 / 5;
    let completed = span(0, boundary);
    let other = span(boundary, s.length_mm);
    let c = s.completion(completed);
    let id = c.intervention.work;
    let mut inflated = c.clone();
    inflated.quantities[0].qty.amount += 1;
    assert_eq!(d.complete(inflated), Err(InvalidQuantity));
    let end = c.intervention.at;
    d.complete(c).unwrap();
    assert_eq!(
        d.commit(
            s.id(),
            ev(s.release_at),
            s.release(WorkDisposition::Completed(vec![id]))
        ),
        Err(WrongDisposition)
    );
    d.commit(
        s.id(),
        ev(s.release_at),
        s.release(WorkDisposition::Partial(vec![id])),
    )
    .unwrap();
    assert_eq!(
        d.ledger().effects(s.installed(), s.area(), end),
        Err(InvalidScope)
    );

    let p = prior();
    let q = CardQuery {
        version: p.card.version,
        asset: s.asset(),
        kind: p.kind(),
        installation: s.installed(),
        world: 9,
        scope: s.job(),
        regime: Regime::Reference,
        history: History::Original,
        timing: Timing::Uniform,
        drivers: p.card.drivers.iter().map(|a| (*a, 0)).collect(),
    };
    let law = p.load(&q, None).unwrap();
    let start = law.initial(ev(s.start_at), ConditionCellId(2)).unwrap();
    let x = ExposureSlice {
        installation: s.installed(),
        from: start.as_of,
        to: end,
        axes: vec![(p.card.drivers[0].quantity, 0)],
    };
    for (part, expected) in [(completed, 0), (other, 2)] {
        let effects = d.ledger().effects(s.installed(), part, end).unwrap();
        let step = law
            .advance(&start, &x, &effects, &law.successors(&start).unwrap())
            .unwrap();
        eprintln!("{} mm => {:?}", part.length().get(), step.next.cells);
        assert_eq!(
            step.next.cells,
            [(s.installed(), ConditionCellId(expected))]
        );
        assert_eq!(step.findings.len(), usize::from(expected == 0));
    }
}

fn restriction(id: u64, from: u64, to: u64, mask: u16, speed: u32) -> SlowOrder {
    SlowOrder {
        id: SlowOrderId::new(id).unwrap(),
        coverage: vec![span(from, to)],
        network_version: network(),
        effective_from: t(10),
        speed_cap_mm_per_s: speed,
        applies_to: MovementClassSet(mask),
        cause: RestrictionCause::Weather,
        clearing: ClearingRequirement::Elapsed(t(20)),
        basis: ClaimRef::from_digest(hash(33)),
    }
}

#[test]
fn slow_order_clears_only_named_revision() {
    let mut d = SlowOrders::default();
    let first = restriction(1, 0, 60, 1, 100);
    let a = d.apply(ev(1), first.clone()).unwrap();
    let b = d.apply(ev(2), restriction(2, 40, 100, 2, 200)).unwrap();
    let stop = d.apply(ev(3), restriction(1, 20, 50, 1, 0)).unwrap();
    assert_ne!(a, stop);
    let cap = |d: &SlowOrders, at, x, mask| {
        d.cap(ev(at), network(), span(x, x + 1), MovementClassSet(mask))
            .unwrap()
    };
    assert_eq!(cap(&d, 9, 40, 1), None);
    assert_eq!(cap(&d, 10, 40, 3), Some(0));
    assert_eq!(cap(&d, 10, 40, 2), Some(200));
    assert_eq!(cap(&d, 10, 60, 1), None);
    assert_eq!(d.clear(ev(19), a, ClearBy::Elapsed), Err(WrongClearance));
    let mut fake = a;
    fake.digest = b.digest;
    assert_eq!(d.clear(ev(20), fake, ClearBy::Elapsed), Err(StaleRevision));
    d.clear(ev(20), stop, ClearBy::Elapsed).unwrap();
    assert_eq!(cap(&d, 20, 40, 3), Some(100));
    d.clear(ev(21), a, ClearBy::Elapsed).unwrap();
    assert_eq!(cap(&d, 21, 39, 3), None);
    assert_eq!(cap(&d, 21, 40, 3), Some(200));
    assert_eq!(cap(&d, 21, 40, 1), None);
    assert_eq!(cap(&d, 21, 99, 2), Some(200));
    assert_eq!(cap(&d, 21, 100, 2), None);
    assert_eq!(cap(&d, 15, 40, 1), Some(0));
    assert_eq!(d.clear(ev(22), a, ClearBy::Elapsed), Err(StaleRevision));
    assert_eq!(
        d.history().find(|(r, _)| **r == b).unwrap().1.order,
        restriction(2, 40, 100, 2, 200)
    );
    eprintln!("scope, label, overlap, stop, history and stale clearance {a:?} {b:?} {stop:?}");
}

#[test]
fn repair_witness_cannot_clear_an_unworked_slice() {
    let s = scenario();
    let mut orders = SlowOrders::default();
    let mut narrow = restriction(5, 0, 100, 1, 100);
    narrow.clearing = ClearingRequirement::Repair { scope: s.job() };
    let mut broad = narrow.clone();
    broad.coverage = vec![s.area()];
    let a = orders.apply(ev(1), narrow).unwrap();
    let b = orders.apply(ev(2), broad).unwrap();
    let mut d = s.working();
    let c = s.completion(span(0, 100));
    let work = c.intervention.work;
    d.record_attempt(s.attempt()).unwrap();
    d.complete(c).unwrap();
    let proof = ClearBy::Repair {
        work,
        possessions: &d,
    };
    assert_eq!(
        orders.clear(ev(s.complete_at - 1), a, proof),
        Err(WrongClearance)
    );
    orders.clear(ev(s.complete_at + 1), a, proof).unwrap();
    assert_eq!(
        orders.clear(ev(s.complete_at + 2), b, proof),
        Err(WrongClearance)
    );
    eprintln!("realized repair cannot lift wider order {b:?}");
}

#[test]
fn proposal_and_order_keys_cannot_alias() {
    let w = WindowId::new(12).unwrap();
    let o = SlowOrderId::new(12).unwrap();
    assert_eq!(WindowId::from_bytes(&w.to_bytes()), Some(w));
    assert_eq!(SlowOrderId::from_bytes(&o.to_bytes()), Some(o));
    assert!(WindowId::from_bytes(&o.to_bytes()).is_none());
    assert!(SlowOrderId::from_bytes(&w.to_bytes()).is_none());
    let mut bytes = w.to_bytes();
    bytes[0] = 0;
    assert_eq!(WindowId::from_bytes(&bytes), None);
    eprintln!("distinct entity kinds even with the same serial");
}

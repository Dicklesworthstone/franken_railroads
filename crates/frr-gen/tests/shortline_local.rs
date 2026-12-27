//! BD-0082.1. The legal action set is obtained from real yard admission.
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    time::Tick,
};
use frr_gen::{
    LinkKind,
    generated::{
        generate_world,
        shortline::local::{Approach::*, Classified, LocalError},
    },
    world::{AnswerKey, Evaluator, Role},
};
use frr_yard::{
    YardEventKind,
    maneuver::{ManeuverRefusal::*, ManeuverStep, PathElem},
};

fn with_yard(seed: u64, inspect: impl FnOnce(Classified<'_>)) {
    with_answer(seed, |opening, _| inspect(opening));
}
fn with_answer(seed: u64, inspect: impl FnOnce(Classified<'_>, AnswerKey<'_>)) {
    let mut store = Evaluator::default();
    let built = generate_world(&mut store, "gen:shortline/v1", seed).unwrap();
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Heuristic,
            registry_head: Digest::hash(b"Shortline maneuver inspection"),
        },
        Role::Scorer,
    );
    let answer = store.open(&scorer, &built.sealed).unwrap();
    let t = answer.generated.unwrap();
    let setup = t.shortline_setup(answer.operating).unwrap();
    assert_eq!(setup.local.spurs.len(), 12);
    let mut sidings = 0;
    for (s, customer) in setup.local.spurs.iter().zip(&t.network.customers) {
        let link = t
            .network
            .links
            .iter()
            .find(|l| l.kind == LinkKind::CustomerSpur && l.to == *customer)
            .unwrap();
        assert_eq!(s.clear_mm, link.length.get());
        assert_eq!(
            s.facing,
            link.spur_approach == Some(frr_gen::SpurApproach::Facing)
        );
        assert!(!s.escape);
        if let Some(via) = s.runaround {
            sidings += 1;
            assert!(via.usable_mm >= 108_000);
        }
    }
    assert!(sidings > 0);
    assert_eq!(
        sidings,
        t.network
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::PassingSiding)
            .count()
    );
    let c4 = &setup.local.spurs[3];
    assert!(c4.facing && !c4.escape && c4.runaround.is_none());
    let opening = setup.classified(t).unwrap();
    assert_eq!(opening.cut().t, Tick::new(1_260_000));
    let mut staged = Vec::new();
    for block in &setup.blocks {
        let actual = opening
            .yard()
            .tracks
            .iter()
            .find(|r| r.track == block.classify.track)
            .unwrap();
        assert_eq!(actual.used_mm, 108_000);
        staged.extend_from_slice(&actual.cars);
    }
    assert_eq!(staged.len(), 12);
    for (&car, leg) in staged.iter().zip(&t.services) {
        assert!(
            t.orders
                .iter()
                .any(|o| o.value.car == car && o.value.destination == leg.value.destination)
        );
    }
    inspect(opening, answer);
}

#[test]
fn c4_no_witness_refused() {
    with_yard(42, |mut y| {
        let before = y.yard().clone();
        let c4 = y.c4_request(AsDrawn).unwrap();
        assert_eq!(c4.check(&y, None), Err(NoEscape { step: 0 }));
        assert_eq!(c4.check(&y, Some(&c4.plan)), Err(NoEscape { step: 1 }));
        assert!(!c4.legal(&y));
        assert_eq!(
            y.execute(&c4).unwrap_err(),
            LocalError::Maneuver(NoEscape { step: 1 })
        );
        assert_eq!(y.yard(), &before);
        let mut unpaid = y.c4_request(SplitAndDouble).unwrap();
        unpaid.plan.witness.work = y.c4_request(Reverse).unwrap().plan.witness.work;
        assert!(!unpaid.legal(&y));
        assert!(y.execute(&unpaid).is_err());
        assert_eq!(y.yard(), &before);
        eprintln!(
            "No order without a witness, no escape at step 1, no unpaid split or partial work"
        );
    });
}

#[test]
fn capacity_only_mutant_fails_c4() {
    with_yard(42, |y| {
        let c4 = y.c4_request(AsDrawn).unwrap();
        let ManeuverStep::Move { path, clear, .. } = &c4.plan.witness.steps[0] else {
            panic!("no entry move")
        };
        let rules = c4.rules();
        let cars = y
            .yard()
            .tracks
            .iter()
            .find(|r| r.track == rules.arriving.on)
            .unwrap();
        let length = cars.used_mm + rules.engines_mm[&rules.arriving.order[0]] + clear.foul_mm;
        let capacity = rules.sidings[&clear.track].clear_mm;
        let mutant = length <= capacity
            && path.last() == Some(&PathElem::Track(clear.track))
            && rules.routes.iter().any(|a| a.path == *path);
        assert!(mutant);
        assert!(!c4.legal(&y));
        eprintln!(
            "Capacity-only admitted a {length} mm formation and clearance on {capacity} mm of spur. The engine cannot withdraw."
        );
    });
}

#[test]
fn green_controls_pass() {
    with_yard(42, |y| {
        for (approach, moves, powered) in [
            (Reverse, 8, 115_000),
            (Trailing, 8, 115_000),
            (LongRunaround, 10, 135_000),
            (SecondEngine, 12, 165_000),
            (CustomerSwitcher, 8, 115_000),
            (SplitAndDouble, 14, 190_000),
        ] {
            let mut branch = y.clone();
            let request = branch.c4_request(approach).unwrap();
            assert!(request.legal(&branch), "{approach:?}");
            let done = branch.execute(&request).unwrap();
            assert_eq!(done.actions.len(), 6);
            assert_eq!(done.work.moves, moves);
            assert_eq!(done.work.engine_ms, Tick::new(powered));
            assert_eq!(done.work.crew_ms, [(1, Tick::new(powered))]);
            assert_eq!(done.returned.t.get() - done.departed.t.get(), powered);
            assert!(!request.legal(&branch), "stale request reused");
            let before_pickup = branch.yard().clone();
            assert!(branch.released_pickup(&done, done.departed.t).is_err());
            assert_eq!(branch.yard(), &before_pickup);
            let pickup = branch.released_pickup(&done, done.returned.t).unwrap();
            assert!(
                pickup
                    .actions
                    .iter()
                    .all(|(_, a)| a.action == YardEventKind::Pull)
            );
            assert_eq!(pickup.actions.len(), 6);
            assert_eq!(pickup.work.crew_ms, [(1, Tick::new(123_000))]);
            assert_eq!(pickup.work.engine_ms, Tick::new(115_000));
            for row in &y.yard().tracks {
                let after = branch
                    .yard()
                    .tracks
                    .iter()
                    .find(|t| t.track == row.track)
                    .unwrap();
                assert_eq!(after.cars, row.cars);
                assert_eq!(after.used_mm, row.used_mm);
            }
            eprintln!(
                "{approach:?} placed and recovered the ordered cut with {moves} spot moves, {powered} ms, six witnessed pulls"
            );
        }
        for (case, error) in [
            (
                ShortRunaround,
                RunaroundTooShort {
                    step: 0,
                    short_mm: 54_000,
                },
            ),
            (RunaroundOut, NoEscape { step: 0 }),
            (Trap, NoEscape { step: 1 }),
        ] {
            let r = y.c4_request(case).unwrap();
            assert_eq!(r.check(&y, Some(&r.plan)), Err(error), "{case:?}");
            assert!(!r.legal(&y));
        }
    });
}

#[test]
fn witnessed_deliveries_follow_the_generated_route() {
    for seed in [0, 42, 103] {
        with_yard(seed, |mut y| {
            let c4 = y.c4_request(AsDrawn).unwrap().calls()[0].customer;
            let result = y.deliver().unwrap();
            assert_eq!(result.trips.len(), 12);
            assert!(result.replanned.contains(&c4));
            assert!(
                result
                    .trips
                    .windows(2)
                    .all(|p| p[0].returned < p[1].departed)
            );
            let mut customers = std::collections::BTreeSet::new();
            for trip in result.trips {
                assert_eq!(trip.actions.len(), 1);
                let (at, call) = trip.actions[0];
                assert_eq!(call.action, YardEventKind::Spot);
                assert!(customers.insert(call.customer));
                assert!(trip.departed < at && at < trip.returned);
                assert!(
                    y.yard()
                        .tracks
                        .iter()
                        .any(|r| r.track == call.track && r.cars == [call.car])
                );
            }
            eprintln!(
                "seed {seed}: 12 actual single-car orders completed, {} facing approaches replanned including C4",
                result.replanned.len()
            );
        });
    }
}

#[test]
fn partner_exchange_needs_exact_release_connection_and_confirmation() {
    use frr_gen::world::{CarrierRegistry, RightsRealization};
    for seed in [0, 42, 103] {
        with_answer(seed, |mut y, answer| {
            let tables = answer.generated.unwrap();
            let setup = tables.shortline_setup(answer.operating).unwrap();
            let mut trips = y.deliver().unwrap().trips;
            let last = trips.last_mut().unwrap();
            let order = y.exchange_order(last, tables).unwrap();
            let car = last.actions[0].1.car;
            let before = y.yard().clone();
            let cut = y.cut();
            let time = last.actions[0].0;
            last.actions[0].0.t = Tick::new(time.t.get() - 1);
            assert!(y.placement(last).is_err());
            assert!(y.released_pickup(last, order.release).is_err());
            last.actions[0].0 = time;
            let mut early = order;
            early.release = Tick::new(order.release.get() - 1);
            let mut late = order;
            late.release = tables.services.last().unwrap().value.window.start;
            let mut wrong = order;
            wrong.receiver = tables.legs.last().unwrap().spec().operating_carrier;
            let mut expired = order;
            expired.confirmed =
                Tick::new(tables.services.last().unwrap().value.window.end.get() + 240_001);
            for bad in [early, late, wrong, expired] {
                assert!(y.exchange(&answer, last, bad).is_err(), "{bad:?}");
                assert_eq!(y.yard(), &before);
                assert_eq!(y.cut(), cut);
            }
            let missing = RightsRealization::default();
            let absent = AnswerKey {
                rights: &missing,
                ..answer
            };
            assert!(y.exchange(&absent, last, order).is_err());
            let unbound = CarrierRegistry::default();
            let absent = AnswerKey {
                carriers: &unbound,
                ..answer
            };
            assert!(y.exchange(&absent, last, order).is_err());
            assert_eq!(y.yard(), &before);
            assert_eq!(y.cut(), cut);
            let r = y.exchange(&answer, last, order).unwrap();
            assert_eq!(r.car, car);
            assert_eq!(r.pickup.actions[0].1.car, car);
            assert_eq!(r.pickup.actions[0].1.action, YardEventKind::Pull);
            assert_eq!(r.pickup.departed.t, order.release);
            assert!(r.pickup.returned.t <= tables.services.last().unwrap().value.window.start);
            assert!(
                r.offered < r.acknowledged
                    && r.acknowledged < r.delivered
                    && r.delivered < r.confirmed
            );
            assert_eq!(r.confirmed.t, order.confirmed);
            assert_eq!(r.to, setup.exchange.receiver);
            assert_ne!(r.from, r.to);
            assert_eq!(
                y.yard().custody_due(car, r.lineage),
                Some((r.attempt, r.confirmed))
            );
            assert!(
                y.yard()
                    .tracks
                    .iter()
                    .any(|tr| tr.track == setup.yard().spec.interchange[0].id && tr.cars == [car])
            );
            let after = y.yard().clone();
            assert!(y.exchange(&answer, last, order).is_err());
            assert_eq!(y.yard(), &after);
            eprintln!(
                "seed {seed}: held firm on amended placements, early release, missed boarding, expired receipt and missing grants. One confirmed custody obligation."
            );
        });
    }
}

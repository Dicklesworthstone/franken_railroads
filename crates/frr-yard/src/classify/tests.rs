#![cfg(test)]
use super::*;
use crate::fixture::test_support::{operations::*, *};

#[test]
fn subcut_commits_at_first_relevant_point() {
    let (yard, input) = pair(layout(true), true);
    let (pushing, out) = begin(yard, &input, order());
    let (key, first) = next(&out);
    assert_eq!(key.t, Tick::new(FIRST));
    assert!(
        matches!(first,YardEvent::SubcutDone{ref placed,..} if placed.as_slice()==[(car(1),track(3))])
    );
    assert!(!pushing.can_board(car(1), boarding()));
    let (mut yard, out) = transition(&pushing, &input, key, &first).unwrap();
    assert_eq!(out.cars.as_slice(), [(car(1), CarMove::ToTrack(track(3)))]);
    assert!(yard.can_board(car(1), boarding()));
    assert!(!yard.can_board(car(2), boarding()));
    let (finish, last) = next(&out);
    assert_eq!(finish.t, Tick::new(LAST));
    assert!(
        matches!(last,YardEvent::SortDone{ref placed,..} if placed.as_slice()==[(car(2),track(3))])
    );
    // A different lead and a dedicated trim server admit a genuine concurrent pull.
    let request = request(&mut yard, &[1], 9, TrackEnd::B);
    let start = yard.plan_pull(&input, at(FIRST + 1), request).unwrap();
    let (yard, moving) = transition(&yard, &input, at(FIRST + 1), &start).unwrap();
    assert_eq!(yard.tracks[yard.track_slot(track(3)).unwrap()].used_mm, 0);
    let (yard, _) = transition(&yard, &input, at(CUTOFF), &boarding().close()).unwrap();
    assert!(!yard.attempts(car(1))[0].missed);
    assert!(yard.attempts(car(2))[0].missed);
    let (yard, _) = transition(&yard, &input, finish, &last).unwrap();
    let (yard, _) = advance(&yard, &input, &moving);
    assert_eq!(
        yard.tracks[yard.track_slot(track(9)).unwrap()].cars,
        [car(1)]
    );
    assert_eq!(
        yard.tracks[yard.track_slot(track(3)).unwrap()].cars,
        [car(2)]
    );
    assert!(!yard.can_board(car(2), boarding()));
    assert_eq!(yard.attempts(car(1))[0].left, None);
    eprintln!(
        "09:55 placement and pull, close 10:00, 10:05 second car missed. No fabricated departure."
    );
}

#[test]
fn subcut_trace_not_backdated() {
    let (mut yard, input) = pair(layout(false), false);
    for (from, to) in [(597, 602), (599, 601)] {
        yard.add_outage(LeadOutage {
            lead: lead(1),
            from: Tick::new(from * MINUTE),
            to: Tick::new(to * MINUTE),
        })
        .unwrap();
    }
    let (yard, out) = begin(yard, &input, order());
    let (yard, out) = advance(&yard, &input, &out);
    assert!(
        matches!(out.obs.as_slice(),[YardObs::Sorted{car:c,modeled,committed,..}] if *c==car(1) && *modeled==Tick::new(FIRST) && *committed==at(FIRST))
    );
    assert_eq!(
        yard.tracks[yard.track_slot(track(1)).unwrap()].cars,
        [car(2)]
    );
    assert_eq!(
        yard.tracks[yard.track_slot(track(3)).unwrap()].cars,
        [car(1)]
    );
    assert!(!yard.lead_in_service(lead(1), Tick::new(CUTOFF)));
    assert!(yard.lead_in_service(lead(1), Tick::new(602 * MINUTE)));
    assert_eq!(next(&out).0.t, Tick::new(610 * MINUTE));
    let (yard, _) = advance(&yard, &input, &out);
    assert_eq!(
        yard.work_credits()
            .iter()
            .map(|c| c.service.get())
            .sum::<u64>(),
        1_200_000
    );
    eprintln!(
        "committed at 09:55, unavailable 09:57–10:02, second completion at 10:10, overlap charged only once"
    );
}

#[test]
fn subcut_fast_path() {
    let (yard, input) = pair(flat(), false);
    let (yard, out) = begin(yard, &input, order());
    let (end, ev) = next(&out);
    assert_eq!(end.t, Tick::new(START + 120_000));
    assert!(matches!(ev,YardEvent::SortDone{ref placed,..} if placed.len()==2));
    let (yard, out) = transition(&yard, &input, end, &ev).unwrap();
    assert!(out.schedule.is_empty() && yard.jobs.is_empty());
    assert_eq!(out.cars.len(), 2);
    assert_eq!(yard.work_credits().len(), 1);
    assert_eq!(yard.work_credits()[0].service.get(), 120_000);
    eprintln!("one SortStart, one SortDone on fx-flat-1, exact 2-car 1-cut cell");
}

#[test]
fn only_committed_cars_pullable() {
    let (yard, input) = pair(layout(true), true);
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, _) = advance(&yard, &input, &out);
    let order = request(&mut yard, &[2], 9, TrackEnd::B);
    let before = yard.clone();
    assert!(
        matches!(yard.plan_pull(&input,at(FIRST+1),order),Err(YardFault::BlockedCut{blocking,..}) if blocking==car(1))
    );
    assert_eq!(yard, before);
    eprintln!(
        "car 2 is still on the receiving track. A pull by the opposite lead cannot reach it."
    );
}

#[test]
fn token_superseded_revision() {
    let (yard, input) = pair(layout(false), true);
    let (yard, out) = begin(yard, &input, order());
    let (key, first) = next(&out);
    let (yard, out) = advance(&yard, &input, &out);
    let (old_key, old) = next(&out);
    let (duplicate, ignored) = transition(&yard, &input, key, &first).unwrap();
    assert_eq!(duplicate, yard);
    assert!(matches!(
        ignored.obs.as_slice(),
        [YardObs::AlreadyCommitted { .. }]
    ));
    assert_eq!(ignored.state, YardStateDelta::default());
    let (mut yard, _) = yard.interrupt_sort(at(FIRST + 1), cut(88)).unwrap();
    assert!(yard.jobs.is_empty() && yard.can_board(car(1), boarding()));
    let event = yard.plan_sort(order()).unwrap();
    let (resumed, next_out) = transition(&yard, &input, at(FIRST + 2), &event).unwrap();
    assert_eq!(resumed.jobs[0].revision, 1);
    let (unchanged, ignored) = transition(&resumed, &input, old_key, &old).unwrap();
    assert_eq!(unchanged, resumed);
    assert!(matches!(
        ignored.obs.as_slice(),
        [YardObs::Superseded { .. }]
    ));
    assert!(
        ignored.state.writes.is_empty() && ignored.cars.is_empty() && ignored.schedule.is_empty()
    );
    let (after, out) = advance(&resumed, &input, &next_out);
    assert_eq!(out.cars.as_slice(), [(car(2), CarMove::ToTrack(track(3)))]);
    assert_eq!(after.work_credits().len(), 2);
    eprintln!(
        "superseded suffix paid no work and released no new claim. Completed prefix survived replacement."
    );
}

#[test]
fn token_unissued() {
    let (yard, input) = pair(layout(false), true);
    let (yard, out) = begin(yard, &input, order());
    let (key, event) = next(&out);
    for (revision, step) in [(0, 1), (0, 99), (9, 0)] {
        let mut forged = event.clone();
        let YardEvent::SubcutDone { done, .. } = &mut forged else {
            panic!()
        };
        done.revision = revision;
        done.step = step;
        let token = *done;
        assert_eq!(
            transition(&yard, &input, key, &forged),
            Err(YardFault::UnissuedToken { token })
        );
    }
    let mut forged = event.clone();
    let YardEvent::SubcutDone { placed, .. } = &mut forged else {
        panic!()
    };
    placed[0].1 = track(6);
    assert_eq!(
        transition(&yard, &input, key, &forged),
        Err(YardFault::InvalidOrder(cut(88)))
    );
    assert_eq!(
        transition(&yard, &input, at(FIRST - 1), &event),
        Err(YardFault::InvalidTiming)
    );
    assert!(yard.work_credits().is_empty());
    eprintln!(
        "unissued future step, forged revision, substituted assignment and early commit rejected"
    );
}

#[test]
fn classify_to_dated_assignment() {
    let mut other = dated(7, 0, 2 * DEPART);
    other.purpose = AssignmentPurpose::Assemble;
    let (yard, input) = inspected(
        layout(false),
        &[(1, 20_000), (2, 22_000)],
        vec![dated(3, 0, LAST), dated(4, LAST, 2 * DEPART), other],
    );
    let (yard, out) = begin(yard, &input, order());
    let (yard, out) = advance(&yard, &input, &out);
    assert_eq!(out.cars.as_slice(), [(car(1), CarMove::ToTrack(track(3)))]);
    let (yard, out) = advance(&yard, &input, &out);
    assert_eq!(out.cars.as_slice(), [(car(2), CarMove::ToTrack(track(4)))]);
    assert!(
        yard.tracks[yard.track_slot(track(7)).unwrap()]
            .cars
            .is_empty()
    );
    eprintln!(
        "exact window boundary uses the new Classify assignment. Concurrent Assemble row ignored."
    );
}

#[test]
fn overflow_with_rule_and_cause() {
    for (assign, cause) in [
        (vec![], OverflowCause::Unassigned),
        (
            vec![dated(3, 0, 2 * DEPART)],
            OverflowCause::InsufficientLength(track(3)),
        ),
    ] {
        let mut spec = flat();
        spec.bowl[0].clear_mm = 19_999;
        let (mut yard, input) = inspected(spec, &[(1, 20_000)], assign);
        let mut o = order();
        o.overflow = Some((track(4), TrackEnd::A));
        let start = yard.plan_sort(o).unwrap();
        let (yard, out) = transition(&yard, &input, at(START), &start).unwrap();
        let (mut yard, out) = advance(&yard, &input, &out);
        assert_eq!(out.cars.as_slice(), [(car(1), CarMove::ToTrack(track(4)))]);
        assert_eq!(
            out.schedule.len(),
            if cause == OverflowCause::Unassigned {
                1
            } else {
                2
            }
        );
        let mut observed = vec![];
        for (tick, _, _, ev) in &out.schedule {
            let (after, signal) = transition(&yard, &input, at(tick.get()), ev).unwrap();
            assert!(signal.cars.is_empty());
            assert_eq!(
                transition(&after, &input, at(tick.get()), ev),
                Err(YardFault::InvalidState)
            );
            observed.extend(signal.obs);
            yard = after;
        }
        if cause != OverflowCause::Unassigned {
            assert_eq!(observed[0], YardObs::TrackFull { track: track(3) })
        }
        assert_eq!(
            observed.last(),
            Some(&YardObs::Overflowed {
                car: car(1),
                to: track(4),
                rule: OverflowRule::MultiStage,
                cause
            })
        );
        eprintln!("overflow retained on named track with cause {cause:?} and one move");
    }
}

#[test]
fn hump_times_follow_car_visits_and_access() {
    let build = || {
        let mut spec = hump();
        spec.sort = SortSpec::Hump {
            per_car: table(13_333),
            push_engines: 2,
            trim_leads: 2,
        };
        let (yard, input) = inspected(
            spec,
            &[(1, 20_000), (2, 22_000)],
            vec![dated(9, 0, 2 * DEPART)],
        );
        let mut o = order();
        o.from = TrackEnd::B;
        o.observe.push(Tick::new(START + 14_000));
        let (yard, out) = begin(yard, &input, o);
        assert_eq!(next(&out).0.t, Tick::new(START + 13_333));
        let (yard, out) = advance(&yard, &input, &out);
        assert_eq!(out.cars.as_slice(), [(car(2), CarMove::ToTrack(track(9)))]);
        assert_eq!(next(&out).0.t, Tick::new(START + 26_666));
        let (yard, _) = advance(&yard, &input, &out);
        assert_eq!(
            yard.tracks[yard.track_slot(track(9)).unwrap()].cars,
            [car(1), car(2)]
        );
        yard
    };
    assert_eq!(build(), build());
    eprintln!("hump per-car service and B-end order repeat exactly through a 14 s intervention");
}

#[test]
fn refused_overflow_keeps_every_car_on_the_source() {
    let mut spec = layout(false);
    spec.staging[0].clear_mm = 41_999;
    let (mut yard, input) = inspected(spec, &[(1, 20_000), (2, 22_000)], vec![]);
    let start = yard.plan_sort(order()).unwrap();
    let before = yard.clone();
    assert_eq!(
        transition(&yard, &input, at(START), &start),
        Err(YardFault::OverCapacity {
            track: track(13),
            by_mm: 1
        })
    );
    assert_eq!(yard, before);
    let i = yard.track_slot(track(13)).unwrap();
    yard.tracks[i].reserved_by = Some(grant(60));
    assert_eq!(
        transition(&yard, &input, at(START), &start),
        Err(YardFault::MissingClaim(track(13)))
    );
    assert_eq!(
        yard.tracks[yard.track_slot(track(1)).unwrap()].used_mm,
        42_000
    );
    assert!(yard.work_credits().is_empty() && yard.lead_available(lead(1), Tick::new(START)));
    eprintln!("one mm short vs reserved overflow distinguished without consuming the push");
}

#[test]
fn freed_classification_space_invalidates_planned_overflow() {
    let mut spec = layout(true);
    spec.bowl[0].clear_mm = 30_000;
    let (yard, input) = pair(spec, true);
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, out) = advance(&yard, &input, &out);
    let (key, stale) = next(&out);
    assert!(
        matches!(stale,YardEvent::SortDone{ref placed,..} if placed.as_slice()==[(car(2),track(13))])
    );
    let pull = request(&mut yard, &[1], 9, TrackEnd::B);
    let start = yard.plan_pull(&input, at(FIRST + 1), pull).unwrap();
    let (yard, moving) = transition(&yard, &input, at(FIRST + 1), &start).unwrap();
    let before = yard.clone();
    assert_eq!(
        transition(&yard, &input, key, &stale),
        Err(YardFault::StaleOverflow(track(3)))
    );
    assert_eq!(yard, before);
    assert_eq!(yard.work_credits().len(), 1);

    // Reissue at the intervention. A late delivery of the original event
    // cannot move the car or publish a false TrackFull.
    let (mut yard, _) = yard.interrupt_sort(at(FIRST + 2), cut(88)).unwrap();
    let start = yard.plan_sort(order()).unwrap();
    let (yard, pending) = transition(&yard, &input, at(FIRST + 3), &start).unwrap();
    let (yard, _) = transition(&yard, &input, at(CUTOFF), &boarding().close()).unwrap();
    let (yard, out) = transition(&yard, &input, key, &stale).unwrap();
    assert!(matches!(out.obs.as_slice(), [YardObs::Superseded { .. }]));
    assert!(out.schedule.is_empty());
    let (yard, _) = advance(&yard, &input, &moving);
    let (yard, out) = advance(&yard, &input, &pending);
    assert_eq!(out.cars.as_slice(), [(car(2), CarMove::ToTrack(track(3)))]);
    assert!(out.schedule.is_empty());
    assert_eq!(yard.tracks[yard.track_slot(track(13)).unwrap()].used_mm, 0);
    assert_eq!(
        yard.tracks[yard.track_slot(track(3)).unwrap()].used_mm,
        22_000
    );
    eprintln!("concurrent pull freed 20000 mm, new revision used it without a false overflow");
}

#[test]
fn released_assignment_invalidates_reserved_overflow() {
    let (mut yard, input) = inspected(layout(false), &[(1, 20_000)], vec![dated(3, 0, 2 * DEPART)]);
    let i = yard.track_slot(track(3)).unwrap();
    yard.tracks[i].reserved_by = Some(grant(68));
    let (mut yard, out) = begin(yard, &input, order());
    let (key, stale) = next(&out);
    let (placed, committed) = transition(&yard, &input, key, &stale).unwrap();
    let (at, overflow) = next(&committed);
    let (_, message) = transition(&placed, &input, at, &overflow).unwrap();
    assert!(
        matches!(message.obs.as_slice(), [YardObs::Overflowed { cause: OverflowCause::Reserved(t), .. }] if *t == track(3))
    );
    yard.tracks[i].reserved_by = None;
    assert_eq!(
        transition(&yard, &input, key, &stale),
        Err(YardFault::StaleOverflow(track(3)))
    );
    eprintln!("reserved overflow cause requires a live reservation at commitment");
}

#[test]
fn batching_preserves_order_dwell_and_paid_work() {
    for n in [3_i64, 7, 32, 33, 127, 128, 129] {
        let mut spec = layout(false);
        spec.receiving[0].clear_mm = 3_000_000;
        spec.bowl[0].clear_mm = 3_000_000;
        let cars: Vec<_> = (1..=u64::try_from(n).unwrap())
            .map(|i| (i, 20_000 + i))
            .collect();
        let (yard, input) = inspected(spec, &cars, vec![dated(3, 0, 2 * DEPART)]);
        let (batch, out) = begin(yard.clone(), &input, order());
        let (batch, out) = advance(&batch, &input, &out);
        assert!(out.schedule.is_empty());
        assert_eq!(batch.work_credits().len(), 1);
        assert_eq!(batch.work_credits()[0].service.get(), 1_200_000);
        let mut one = order();
        one.observe = (1..n)
            .map(|i| Tick::new(START + i * 1_200_000 / n))
            .collect();
        let (mut single, mut out) = begin(yard, &input, one);
        for (i, &(id, _)) in cars.iter().enumerate() {
            let t = START + (i64::try_from(i).unwrap() + 1) * 1_200_000 / n;
            assert_eq!(next(&out).0.t, Tick::new(t));
            (single, out) = advance(&single, &input, &out);
            assert_eq!(out.cars.as_slice(), [(car(id), CarMove::ToTrack(track(3)))]);
            assert_eq!(single.dwell(car(id)), batch.dwell(car(id)));
            let expected = Some(u64::try_from(LAST - t).unwrap());
            for end in [&single, &batch] {
                assert_eq!(end.unserved_ms(car(id), Tick::new(LAST)).unwrap(), expected);
            }
        }
        assert!(out.schedule.is_empty());
        assert_eq!(batch.tracks, single.tracks);
        let sorted: Vec<_> = cars.iter().rev().map(|&(n, _)| car(n)).collect();
        assert_eq!(
            batch.tracks[batch.track_slot(track(3)).unwrap()].cars,
            sorted
        );
        assert_eq!(single.work_credits().len(), cars.len());
        assert_eq!(
            single
                .work_credits()
                .iter()
                .map(|c| c.service.get())
                .sum::<u64>(),
            1_200_000
        );
        eprintln!(
            "{n} cars at A, one batch agrees with {n} placements on order, dwell, unserved demand and paid work"
        );
    }
}

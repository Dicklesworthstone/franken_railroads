#![cfg(test)]
use super::*;
use crate::fixture::test_support::{operations::*, *};

#[test]
fn ordered_access_buried_cut() {
    let (mut yard, input) = sorted(false);
    let buried = request(&mut yard, &[1], 9, TrackEnd::A);
    let before = yard.clone();
    assert_eq!(
        yard.plan_pull(&input, at(LAST), buried.clone()),
        Err(YardFault::BlockedCut {
            track: track(3),
            blocking: car(2)
        })
    );
    assert_eq!(yard, before);
    let wrong = request(&mut yard, &[1], 9, TrackEnd::B);
    assert_eq!(
        yard.plan_pull(&input, at(LAST), wrong),
        Err(YardFault::LeadUnavailable(lead(2)))
    );
    let rehandle = request(&mut yard, &[2], 13, TrackEnd::A);
    let (yard, end) = move_cut(yard, &input, rehandle, LAST);
    assert_eq!(
        yard.tracks[yard.track_slot(track(13)).unwrap()].cars,
        [car(2)]
    );
    assert_eq!(end.t, Tick::new(LAST + 600_000));
    let (yard, finish) = move_cut(yard, &input, buried, end.t.get());
    assert_eq!(
        yard.tracks[yard.track_slot(track(9)).unwrap()].cars,
        [car(1)]
    );
    assert_eq!(yard.work_credits().iter().map(|w| w.moves).sum::<u16>(), 2);
    assert_eq!(finish.t, Tick::new(LAST + 1_200_000));

    let (mut yard, input) = sorted(true);
    let opposite = request(&mut yard, &[1], 9, TrackEnd::B);
    let (yard, end) = move_cut(yard, &input, opposite, LAST);
    assert_eq!(
        yard.tracks[yard.track_slot(track(3)).unwrap()].cars,
        [car(2)]
    );
    assert_eq!(
        yard.tracks[yard.track_slot(track(9)).unwrap()].cars,
        [car(1)]
    );
    assert_eq!(yard.work_credits().iter().map(|w| w.moves).sum::<u16>(), 1);
    assert_eq!(end.t, Tick::new(LAST + 600_000));
    eprintln!("single end took two moves and 20 min. Opposite lead took one move and 10 min.");
}

#[test]
fn ordered_access_rechecked_at_start() {
    let (mut yard, input) = sorted(false);
    let order = request(&mut yard, &[2, 1], 9, TrackEnd::A);
    let mut stale = order.clone();
    stale.from[0].expected_order = cut_order(&[car(1), car(2)]);
    assert_eq!(
        yard.plan_pull(&input, at(LAST), stale),
        Err(YardFault::InvalidOrder(cut(2)))
    );
    let ev = yard.plan_pull(&input, at(LAST), order.clone()).unwrap();
    let i = yard.track_slot(track(3)).unwrap();
    let dst = yard.track_slot(track(9)).unwrap();
    let mut changed = yard.clone();
    changed.tracks[i].cars.reverse();
    let before = changed.clone();
    assert!(matches!(
        transition(&changed, &input, at(LAST + 20), &ev),
        Err(YardFault::BlockedCut { .. })
    ));
    assert_eq!(changed, before);
    let mut missing = yard.clone();
    missing.tracks[dst].reserved_by = Some(grant(500));
    assert_eq!(
        transition(&missing, &input, at(LAST + 20), &ev),
        Err(YardFault::MissingClaim(track(9)))
    );
    let mut forged = ev.clone();
    let YardEvent::PullStart { enter, .. } = &mut forged else {
        panic!()
    };
    *enter = TrackEnd::B;
    assert_eq!(
        transition(&yard, &input, at(LAST), &forged),
        Err(YardFault::MissingClaim(track(9)))
    );
    let (mut moving, out) = transition(&yard, &input, at(LAST + 20), &ev).unwrap();
    assert!(moving.tracks[i].cars.is_empty());
    assert!(moving.tracks[dst].cars.is_empty());
    assert_eq!(moving.tracks[dst].reserved_by, Some(order.grant));
    moving.tracks[dst].reserved_by = None;
    let (end, done) = next(&out);
    assert_eq!(
        transition(&moving, &input, end, &done),
        Err(YardFault::MissingClaim(track(9)))
    );
    assert_eq!(moving.work_credits().len(), 1);
    eprintln!(
        "order, insertion end, destination and claim loss all fail before a move can be credited"
    );
}

#[test]
fn boarding_closed_superseded_no_effect() {
    let (mut yard, input) = pair(flat(), true);
    yard.supersede_boarding(boarding()).unwrap();
    let mut newer = boarding();
    newer.outbound.version += 1;
    yard.register_boarding(newer, Tick::new(CUTOFF)).unwrap();
    let (after, out) = transition(&yard, &input, at(CUTOFF), &boarding().close()).unwrap();
    assert_eq!(after, yard);
    assert_eq!(out, YardOutputs::default());
    assert_eq!(after.boarding_closed_at(newer), None);
    let (after, _) = transition(&yard, &input, at(CUTOFF), &newer.close()).unwrap();
    assert_eq!(after.boarding_closed_at(newer), Some(at(CUTOFF)));
    eprintln!("old version's closure cannot shut a reissued occurrence");
}

#[test]
fn boarding_closed_once() {
    let (yard, input) = pair(flat(), true);
    let ev = boarding().close();
    assert_eq!(
        transition(&yard, &input, at(CUTOFF - 1), &ev),
        Err(YardFault::InvalidTiming)
    );
    let (yard, out) = transition(&yard, &input, at(CUTOFF), &ev).unwrap();
    assert_eq!(
        out.obs.as_slice(),
        [YardObs::BoardingClosed {
            outbound: run(42),
            stop: 1,
            block: block(12)
        }]
    );
    let (next, out) = transition(&yard, &input, at(CUTOFF + 1), &ev).unwrap();
    assert_eq!(yard, next);
    assert_eq!(out, YardOutputs::default());
    assert_eq!(yard.boarding_closed_at(boarding()), Some(at(CUTOFF)));
    eprintln!("one committed close, empty duplicate, no early close");
}

#[test]
fn same_tick_eligibility_depends_on_committed_order() {
    let (mut yard, input) = pair(layout(false), false);
    let op = Opportunity {
        cutoff: Tick::new(FIRST),
        ..opportunity()
    };
    yard.join_plan(car(1), Tick::new(START), Some(op)).unwrap();
    let (yard, out) = begin(yard, &input, order());
    let (first, done) = next(&out);
    let later = EventKey {
        oseq: first.oseq + 1,
        ..first
    };
    let (placed, _) = transition(&yard, &input, first, &done).unwrap();
    let (eligible, _) = transition(&placed, &input, later, &boarding().close()).unwrap();
    assert!(eligible.can_board(car(1), boarding()));
    let (closed, _) = transition(&yard, &input, first, &boarding().close()).unwrap();
    let (late, _) = transition(&closed, &input, later, &done).unwrap();
    assert!(!late.can_board(car(1), boarding()));
    assert!(late.attempts(car(1))[0].missed);
    eprintln!("reversing only the EventKey order at the cutoff reverses the outcome");
}

#[test]
fn conflicting_lead_and_full_destination_are_not_reservations() {
    let mut spec = layout(true);
    spec.leads[0].conflicts.push(lead(2));
    spec.leads[1].conflicts.push(lead(1));
    let (yard, input) = pair(spec, true);
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, _) = advance(&yard, &input, &out);
    let order = request(&mut yard, &[1], 9, TrackEnd::B);
    assert_eq!(
        yard.plan_pull(&input, at(FIRST), order),
        Err(YardFault::LeadUnavailable(lead(2)))
    );
    let mut spec = layout(false);
    spec.departure[0].clear_mm = 21_993;
    let (mut yard, input) = sorted_on(spec);
    let order = request(&mut yard, &[2], 9, TrackEnd::A);
    assert_eq!(
        yard.plan_pull(&input, at(LAST), order),
        Err(YardFault::OverCapacity {
            track: track(9),
            by_mm: 7
        })
    );
    eprintln!(
        "lead 1 owns the conflict during the active push. Seven millimeters of excess refused."
    );
}

#[test]
fn departure_cannot_be_promised_on_two_tracks() {
    let (mut yard, input) = sorted(true);
    let first = request(&mut yard, &[2], 9, TrackEnd::A);
    let mut other = request(&mut yard, &[1], 10, TrackEnd::A);
    let event = yard.plan_pull(&input, at(LAST), first).unwrap();
    assert_eq!(
        yard.plan_pull(&input, at(LAST), other.clone()),
        Err(YardFault::InvalidState)
    );
    let (mut moving, out) = transition(&yard, &input, at(LAST), &event).unwrap();
    assert_eq!(
        moving.plan_pull(&input, at(LAST + 1), other.clone()),
        Err(YardFault::InvalidState)
    );
    let (mut yard, _) = advance(&moving, &input, &out);
    assert_eq!(
        yard.plan_pull(&input, at(DEPART), other.clone()),
        Err(YardFault::InvalidState)
    );
    other.outbound = run(99);
    assert_eq!(
        yard.plan_pull(&input, at(DEPART), other),
        Err(YardFault::BoardingClosed(block(12)))
    );
    eprintln!("one live departure track at planning, in transit and after assembly");
}

#[test]
fn car_length_and_custody_survive_the_interval_between_tracks() {
    let (mut yard, input) = sorted(false);
    let pull = request(&mut yard, &[2], 9, TrackEnd::A);
    let mut stale = input.clone();
    stale.cars.get_mut(&car(2)).unwrap().length_mm -= 1;
    let before = yard.clone();
    assert_eq!(
        yard.plan_pull(&stale, at(LAST), pull.clone()),
        Err(YardFault::InvalidCar { car: car(2) })
    );
    assert_eq!(yard, before);
    let event = yard.plan_pull(&input, at(LAST), pull).unwrap();
    assert_eq!(
        transition(&yard, &stale, at(LAST), &event),
        Err(YardFault::InvalidCar { car: car(2) })
    );
    let (mut between, out) = transition(&yard, &input, at(LAST), &event).unwrap();
    assert_eq!(
        between.tracks[between.track_slot(track(3)).unwrap()].used_mm,
        20_000
    );
    assert!(!between.tracks.iter().any(|t| t.cars.contains(&car(2))));
    let duplicate = Inbound {
        run: run(62),
        consist: ConsistRevision {
            train: train(62),
            rev: 1,
            digest: Blake3::hash(&car(2).to_bytes()),
        },
        cars: vec![car(2)],
    };
    let before = between.clone();
    assert_eq!(
        between.offer(duplicate),
        Err(YardFault::InvalidCar { car: car(2) })
    );
    let (key, done) = next(&out);
    assert_eq!(
        transition(&between, &stale, key, &done),
        Err(YardFault::InvalidCar { car: car(2) })
    );
    assert_eq!(between, before);
    let (yard, _) = transition(&between, &input, key, &done).unwrap();
    assert_eq!(yard.tracks.iter().map(|t| t.used_mm).sum::<u64>(), 42_000);
    assert_eq!(yard.work_credits().len(), 2);
    eprintln!(
        "one millimeter drift refused at all three boundaries, no duplicate admission while in transit"
    );
}

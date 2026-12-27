#![cfg(test)]
use super::*;
use crate::fixture::test_support::*;

#[test]
fn valid_grant_assigns() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 8, &[(22, 19_000), (21, 16_500)]);
    let t = track(2);
    let expected = inputs.reserve(&mut yard, train, t, 404);
    let (offered, dp) =
        transition(&yard, &inputs, at(3), &YardEvent::InboundOffered { train }).unwrap();
    assert_eq!(offered, yard);
    assert_eq!(&dp.obs[..], &[YardObs::InboundOffered { train }]);
    assert_eq!(
        &dp.schedule[..],
        &[(at(3).t, Phase::Yard, at(3).target, expected.clone())]
    );
    let (next, out) = transition(&offered, &inputs, at(3), &expected).unwrap();
    assert_eq!(yard.tracks[1].reserved_by, Some(grant(404)));
    assert_eq!(
        next.tracks[1],
        TrackState {
            track: t,
            cars: vec![car(22), car(21)],
            used_mm: 35_500,
            reserved_by: None
        }
    );
    assert!(next.tracks[0].cars.is_empty());
    assert_eq!(
        &out.cars[..],
        &[
            (car(22), CarMove::ToTrack(t)),
            (car(21), CarMove::ToTrack(t))
        ]
    );
    assert_eq!(
        out.obs[0],
        YardObs::Received {
            train,
            track: t,
            grant: grant(404)
        }
    );
    assert_eq!(
        out.state.writes[0],
        YardWrite::Track {
            track: t,
            cars: 2,
            used_mm: 35_500
        }
    );
    let mut direct = YardOutputs::default();
    step(&yard, &inputs, at(3), &expected, &mut direct).unwrap();
    assert_eq!(direct, out);
    assert_eq!(
        transition(&next, &inputs, at(4), &expected).unwrap_err(),
        YardFault::MissingReservation { train }
    );
    eprintln!(
        "grant 404 consumed once on receiving 2. A-to-B cars [22,21], 35500 mm. No move on offer."
    );
}

#[test]
fn no_grant_holds_with_cause() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 6, &[(101, 15_000)]);
    let (offered, dp) =
        transition(&yard, &inputs, at(1), &YardEvent::InboundOffered { train }).unwrap();
    let hold = YardEvent::ReceivingFull { train };
    assert_eq!(
        &dp.schedule[..],
        &[(at(1).t, Phase::Yard, at(1).target, hold.clone())]
    );
    let (after, out) = transition(&offered, &inputs, at(1), &hold).unwrap();
    assert_eq!(after, yard);
    assert_eq!(
        &out.obs[..],
        &[YardObs::Held {
            train,
            cause: "awaiting scheduled clearance".into()
        }]
    );
    assert!(out.cars.is_empty() && out.schedule.is_empty() && out.state.writes.is_empty());
    assert_eq!(
        transition(
            &after,
            &inputs,
            at(1),
            &YardEvent::ReceivingAssigned {
                train,
                track: track(1)
            }
        )
        .unwrap_err(),
        YardFault::MissingReservation { train }
    );
    eprintln!(
        "train 6 remains on approach with clearance hold, even though both receiving tracks fit"
    );
}

#[test]
fn mismatched_grant_is_integrity_fault() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 4, &[(111, 15_000)]);
    let expected = inputs.reserve(&mut yard, train, track(1), 11);
    let wrong = YardEvent::ReceivingAssigned {
        train,
        track: track(2),
    };
    let err = Err(YardFault::MissingReservation { train });
    let mut out = YardOutputs::default();
    out.obs.push(YardObs::InboundOffered { train });
    let original = out.clone();
    assert_eq!(step(&yard, &inputs, at(15), &wrong, &mut out), err);
    yard.tracks[0].reserved_by = Some(grant(12));
    assert_eq!(step(&yard, &inputs, at(15), &expected, &mut out), err);
    yard.tracks[0].reserved_by = Some(grant(11));
    yard.tracks[1].reserved_by = Some(grant(11));
    assert_eq!(step(&yard, &inputs, at(15), &expected, &mut out), err);
    inputs.grants.insert((train, track(2)), grant(12));
    assert_eq!(step(&yard, &inputs, at(15), &expected, &mut out), err);
    assert_eq!(
        out, original,
        "a refused assignment published partial writes"
    );
    eprintln!(
        "wrong track, wrong grant, duplicate reservation and ambiguous assignments refused atomically"
    );
}

#[test]
fn short_track_hold_names_mm() {
    let mut layout = flat();
    layout.receiving[1].clear_mm = 480_000;
    let mut yard = state(layout);
    let mut inputs = Inputs::default();
    let rows: Vec<_> = (0..30).map(|i| (100 + i, 20_000)).collect();
    let first = inputs.add(&mut yard, 1, &rows);
    let rows: Vec<_> = (0..30).map(|i| (200 + i, 20_000)).collect();
    let second = inputs.add(&mut yard, 2, &rows);
    let permit = inputs.reserve(&mut yard, first, track(1), 25);
    let (mut active, out) = transition(&yard, &inputs, at(4), &permit).unwrap();
    assert_eq!(out.cars.len(), 30);
    assert_eq!(active.tracks[0].used_mm, 600_000);
    let (held, out) = transition(
        &active,
        &inputs,
        at(5),
        &YardEvent::ReceivingFull { train: second },
    )
    .unwrap();
    assert_eq!(held, active);
    assert!(out.cars.is_empty());
    assert_eq!(
        &out.obs[..],
        &[YardObs::Held {
            train: second,
            cause: "receiving track short by 120000 mm".into()
        }]
    );
    let permit = inputs.reserve(&mut active, second, track(2), 26);
    assert_eq!(
        transition(&active, &inputs, at(6), &permit).unwrap_err(),
        YardFault::OverCapacity {
            track: track(2),
            by_mm: 120_000
        }
    );
    assert_eq!(active.tracks[1].reserved_by, Some(grant(26)));
    eprintln!("train 1 exact fit. Train 2 short by 120000 mm, including on a bad committed grant");
}

#[test]
fn stale_consist_missing_facts_and_wrong_phase_fail_before_writes() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 9, &[(8, 11_500)]);
    let permit = inputs.reserve(&mut yard, train, track(2), 71);
    let mut key = at(60);
    for phase in [Phase::Grant, Phase::Crew] {
        key.phase = phase;
        assert_eq!(
            transition(&yard, &inputs, key, &permit).unwrap_err(),
            YardFault::WrongPhase(phase)
        );
    }
    let before = yard.clone();
    let mut stale = inputs.clone();
    stale.runs.values_mut().next().unwrap().rev += 1;
    assert_eq!(
        transition(&yard, &stale, at(60), &permit).unwrap_err(),
        YardFault::InvalidConsist { train }
    );
    inputs.cars.clear();
    assert_eq!(
        transition(&yard, &inputs, at(60), &permit).unwrap_err(),
        YardFault::InvalidCar { car: car(8) }
    );
    assert_eq!(yard, before);
    eprintln!("phase 4/6, stale revision and absent car facts leave the grant and snapshot intact");
}

#[test]
fn a_grant_cannot_validate_one_track_and_fill_its_duplicate() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 4, &[(111, 15_000)]);
    let permit = inputs.reserve(&mut yard, train, track(1), 11);
    let before = yard.clone();
    let mut alias = yard.tracks[0].clone();
    alias.reserved_by = None;
    alias.cars.push(car(222));
    alias.used_mm = 13_000;
    for slot in [0, 1] {
        let mut broken = before.clone();
        broken.tracks.insert(slot, alias.clone());
        let mut out = YardOutputs::default();
        assert_eq!(
            step(&broken, &inputs, at(15), &permit, &mut out),
            Err(YardFault::InvalidState)
        );
        assert_eq!(out, YardOutputs::default());
        assert_eq!(broken.tracks[slot], alias);
    }
    let wrong_role = YardEvent::ReceivingAssigned {
        train,
        track: yard.layout.bowl[0].id,
    };
    assert_eq!(
        transition(&yard, &inputs, at(15), &wrong_role).unwrap_err(),
        YardFault::MissingReservation { train }
    );
    let unknown = track(u32::MAX);
    let missing = YardEvent::ReceivingAssigned {
        train,
        track: unknown,
    };
    assert_eq!(
        transition(&yard, &inputs, at(15), &missing).unwrap_err(),
        YardFault::UnknownTrack(unknown)
    );
    yard.tracks.reverse();
    let (next, _) = transition(&yard, &inputs, at(15), &permit).unwrap();
    assert_eq!(next.tracks.last().unwrap().cars, [car(111)]);
    eprintln!("both duplicate orders refused, distinct track order preserves grant 11");
}

#[test]
fn concurrent_offers_cannot_share_cars_or_reuse_an_arrived_run() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let train = inputs.add(&mut yard, 1, &[(101, 11_000), (102, 12_000)]);
    let other = inputs.add(&mut yard, 2, &[(201, 13_000)]);
    let arrival = yard.approach[&train].clone();
    let mut duplicate = yard.approach.remove(&other).unwrap();
    yard.offer(arrival.clone()).unwrap();
    duplicate.cars.push(car(102));
    assert_eq!(
        yard.offer(duplicate.clone()),
        Err(YardFault::InvalidCar { car: car(102) })
    );
    duplicate.cars.pop();
    let permit = inputs.reserve(&mut yard, train, track(1), 14);
    let mut changed = yard.clone();
    changed.tracks[1].cars.push(car(101));
    changed.tracks[1].used_mm = 11_000;
    assert_eq!(
        transition(&changed, &inputs, at(15), &permit).unwrap_err(),
        YardFault::InvalidCar { car: car(101) }
    );
    let (mut arrived, _) = transition(&yard, &inputs, at(15), &permit).unwrap();
    let before = arrived.clone();
    let mut reused = duplicate.clone();
    reused.run = arrival.run;
    assert_eq!(
        arrived.offer(reused),
        Err(YardFault::InvalidConsist { train: other })
    );
    assert_eq!(arrived, before);
    arrived.offer(duplicate).unwrap();
    eprintln!(
        "exact retries, overlapping offers, moved cars and simultaneous ownership of one run checked"
    );
}

#[test]
fn opening_consist_uses_the_live_inspection_path() {
    let mut before = state(hump());
    let mut facts = Inputs::default();
    let train = facts.add(&mut before, 1, &[(15, 18_000), (3, 20_000)]);
    let row = OpeningTrain {
        track: track(1),
        inbound: before.approach[&train].clone(),
        lengths_mm: vec![18_000, 20_000],
    };
    let assigned = facts.reserve(&mut before, train, row.track, 401);
    let (live, output) = transition(&before, &facts, at(0), &assigned).unwrap();
    let (loaded, opening) = load_opening(
        hump(),
        9,
        0x1234_5678_90ab_cdef,
        0,
        at(0),
        std::slice::from_ref(&row),
    )
    .unwrap();
    assert_eq!(loaded, live);
    assert_eq!(opening.schedule, output.schedule);
    assert_eq!(opening.cars, output.cars);
    assert!(matches!(output.obs.first(), Some(YardObs::Received { .. })));
    assert_eq!(&opening.obs[..], &output.obs[1..]);
    let (key, event) = completion(&opening);
    let (next, _) = transition(&loaded, &facts, key, &event).unwrap();
    assert_eq!(
        next.queue(&Stage::AwaitSort).unwrap().front(),
        Some(&QueueItem::Train(train))
    );
    eprintln!(
        "opening order, lengths, visit clocks and inspection timing match a committed arrival, with no invented grant"
    );
}

#[test]
fn invalid_opening_rows_cannot_install_partial_occupancy() {
    let mut before = state(hump());
    let train = Inputs::default().add(&mut before, 1, &[(1, 18_000), (2, 18_000)]);
    let row = OpeningTrain {
        track: track(1),
        inbound: before.approach[&train].clone(),
        lengths_mm: vec![18_000; 2],
    };
    let reject = |rows: &[OpeningTrain]| load_opening(hump(), 1, 42, 0, at(0), rows).unwrap_err();
    let one = |r: &OpeningTrain| reject(std::slice::from_ref(r));
    assert_eq!(reject(&[row.clone(), row.clone()]), YardFault::InvalidState);
    let mut wrong = row.clone();
    wrong.inbound.cars.reverse();
    assert_eq!(one(&wrong), YardFault::InvalidConsist { train });
    for lengths_mm in [vec![1], vec![1, 0]] {
        assert_eq!(
            one(&OpeningTrain {
                lengths_mm,
                ..row.clone()
            }),
            YardFault::InvalidConsist { train }
        );
    }
    for (lengths_mm, fault) in [
        (
            vec![3_500_000, 1],
            YardFault::OverCapacity {
                track: row.track,
                by_mm: 1,
            },
        ),
        (vec![u64::MAX, 1], YardFault::LimitExceeded),
    ] {
        assert_eq!(
            one(&OpeningTrain {
                lengths_mm,
                ..row.clone()
            }),
            fault
        );
    }
    assert_eq!(
        one(&OpeningTrain {
            track: track(9),
            ..row.clone()
        }),
        YardFault::UnknownTrack(track(9))
    );
    assert!(load_opening(hump(), 1, 42, 0, at(0), &[row]).is_ok());
    eprintln!(
        "rejected duplicate tracks, changed car order, missing and invalid lengths, overfull and non-receiving slots"
    );
}

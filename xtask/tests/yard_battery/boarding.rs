//! §17.5. Get the occurrence and cutoff from the dated producer, then use
//! committed kernel keys to order the corresponding yard transitions.
use super::{classification::*, fixtures::yards, steps::*};
use frr_core::{
    quantity::DurationMs,
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::boarding::{
    BoardingDisposition, BoardingInput, BoardingReplay, BoardingRow, ReadinessOrder,
    ScheduledReadiness,
};
use frr_plan::check::connections::{
    CarReadiness, ConnectionFault, PickupStop, SameTickOrder, bind_dated_pickups, check_connection,
};
use frr_yard::*;

fn dated(yard: &FixtureYard) -> (ScenarioEpoch, BoardingRow) {
    let zone = ZoneRulesId::new("Fixture/Yard").unwrap();
    let rules = PinnedZoneRules::new(
        Blake3::hash(b"BD-0101 fixed UTC test clock"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(0),
                UtcMillis::new(30 * 86_400_000),
                0,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::EarlierOccurrence,
    );
    let boarding = book(42, CLOSE, LEAVE).boarding;
    let day = 4 + i64::from(boarding.outbound.date.get());
    let epoch = ScenarioEpoch::new(UtcMillis::new(day * 86_400_000), calendar.digest());
    let stops = bind_dated_pickups(
        boarding.outbound,
        &[
            PickupStop {
                departure: Tick::new(ARRIVAL),
                pickups: vec![],
                cutoffs: vec![],
            },
            PickupStop {
                departure: Tick::new(LEAVE),
                pickups: vec![block()],
                cutoffs: vec![(block(), Tick::new(CLOSE))],
            },
        ],
        CivilDate::from_unix_day(4).unwrap(),
        epoch,
        &rules,
        &calendar,
    )
    .unwrap();
    let row = BoardingRow {
        stop: stops[usize::from(boarding.stop)].clone(),
        block: block(),
        cars: order_of(yard).to_vec(),
        superseded_at: None,
    };
    let cutoff = row.stop.cutoff(block()).unwrap();
    for &car in &row.cars {
        let edge = |arrival, booked| {
            check_connection(
                &row.stop,
                row.boarding(),
                car,
                booked,
                CarReadiness::Transfer {
                    arrival: Tick::new(arrival),
                    standard: DurationMs::new(15 * MIN as u64),
                },
                None,
                None,
            )
        };
        assert_eq!(
            edge(580 * MIN, cutoff),
            Err(ConnectionFault::Missed {
                ready: Tick::new(595 * MIN),
                cutoff,
            })
        );
        assert_eq!(
            edge(580 * MIN, row.stop.departure()),
            Err(ConnectionFault::SubstitutedCutoff { expected: cutoff })
        );
        assert_eq!(edge(ARRIVAL, cutoff), Ok(Tick::new(ARRIVAL + 15 * MIN)));
    }
    (epoch, row)
}

struct Keys {
    ready: [EventKey; 2],
    close: EventKey,
}

fn ordered(yard: &FixtureYard, times: [i64; 2], before: [bool; 2]) -> Keys {
    let (epoch, row) = dated(yard);
    let boarding = row.boarding();
    let cutoff = row.stop.cutoff(block()).unwrap();
    let readiness = (0..2)
        .map(|i| ScheduledReadiness {
            boarding,
            car: row.cars[i],
            at: Tick::new(times[i]),
            order: if before[i] {
                ReadinessOrder::BeforeClose
            } else {
                ReadinessOrder::AfterClose
            },
        })
        .collect();
    let mut replay = BoardingReplay::new(BoardingInput {
        input: yard.digest,
        epoch,
        rows: vec![row.clone()],
        readiness,
    })
    .unwrap();
    let report = replay.run(10).unwrap();
    assert_eq!((report.closed, report.events, report.pending), (1, 3, 0));
    let close = replay.closures()[0].event;
    assert_eq!(close.t, cutoff);
    let ready = [0, 1].map(|i| {
        let car = row.cars[i];
        let event = replay.ready_event(boarding, car).unwrap();
        assert_eq!(event.t, Tick::new(times[i]));
        assert_eq!(event < close, before[i]);
        assert_ne!(event, close);
        let outcome = replay
            .outcomes()
            .iter()
            .find(|o| o.car == car)
            .copied()
            .unwrap();
        assert_eq!((outcome.boarding, outcome.close_event), (boarding, close));
        assert_eq!(outcome.ready_event, before[i].then_some(event));
        assert_eq!(
            outcome.disposition,
            if before[i] {
                BoardingDisposition::Boarded
            } else {
                BoardingDisposition::Missed
            }
        );
        if event.t == cutoff {
            let check = |proof| {
                check_connection(
                    &row.stop,
                    boarding,
                    car,
                    cutoff,
                    CarReadiness::ReadyAt(cutoff),
                    None,
                    proof,
                )
            };
            assert_eq!(check(None), Err(ConnectionFault::UnprovenOrder));
            let proof = SameTickOrder {
                car,
                boarding,
                ready_event: event,
                close_event: close,
            };
            assert_eq!(
                check(Some(proof)),
                if before[i] {
                    Ok(cutoff)
                } else {
                    Err(ConnectionFault::UnprovenOrder)
                }
            );
        }
        event
    });
    Keys { ready, close }
}

// A push is serial, with strictly positive service on both yards. Exercise
// the exact before/after tie on the scheduler first, then line each real
// subcut up with that cutoff in turn. Never backdate a physical placement.
fn replay(yard: &FixtureYard, service: [i64; 2], tie: usize, reverse: bool) -> Split {
    let start = CLOSE - service[tie];
    let mut before = [true, false];
    if reverse {
        before[tie] = !before[tie];
    }
    let keys = ordered(yard, service.map(|ms| start + ms), before);
    assert_eq!(keys.ready[tie].t, keys.close.t);
    let clock = EventKey {
        target: keys.close.target,
        ..at(start)
    };
    let mut x = booked_at(yard, service, clock, false);
    let mut sequence = [keys.ready[0], keys.ready[1], keys.close];
    sequence.sort();
    for key in sequence {
        if key == keys.close {
            x.close_at(key);
        } else {
            x.commit_at(usize::from(key == keys.ready[1]), key);
        }
    }
    for (i, k) in [x.first, x.last].into_iter().enumerate() {
        let attempt = Attempt {
            opportunity: x.booking,
            missed: !before[i],
            ready: before[i].then_some(keys.ready[i]),
            left: None,
        };
        assert_eq!(x.desk.state.attempts(k), [attempt]);
        assert_eq!(x.desk.state.can_board(k, x.booking.boarding), before[i]);
    }
    assert!(x.pending.schedule.is_empty());
    if !reverse {
        x.verify_split(keys.ready[0]);
    }
    x
}

fn rebook_and_leave(yard: &FixtureYard, mut x: Split) {
    let booked = x.desk.state.attempts(x.first)[0].clone();
    let missed = x.desk.state.attempts(x.last)[0].clone();
    let later = book(43, CLOSE + 120 * MIN, LEAVE + 120 * MIN);
    let mut begin = x.times[1] + 1;
    x.desk
        .state
        .join_plan(x.last, Tick::new(begin), Some(later))
        .unwrap();
    let d = &mut x.desk;
    assert_eq!(d.state.attempts(x.first), std::slice::from_ref(&booked));
    assert_eq!(&d.state.attempts(x.last)[0], &missed);
    assert!(!d.state.can_board(x.last, x.booking.boarding));
    assert!(d.state.can_board(x.last, later.boarding));
    let sorted = d.state.attempts(x.last)[1].ready.unwrap();
    assert_eq!(sorted.t, Tick::new(x.times[1]));
    assert!(sorted > d.state.boarding_closed_at(x.booking.boarding).unwrap());
    let (end, waiting) = if yard.spec.kind == YardKind::Flat {
        let stage = yard.spec.bowl[1].id;
        let move_last = d.pull_order(vec![x.last], stage.get(), TrackEnd::A, 99);
        begin = d.pull(move_last, begin) + 1;
        (TrackEnd::A, stage)
    } else {
        (TrackEnd::B, x.bowl)
    };
    let pull = d.pull_order(vec![x.first], x.dest.get(), end, 42);
    let done = d.pull(pull, begin);
    let first = d.depart(42, x.dest.get(), done.max(LEAVE) + 1);
    assert_eq!(first.len(), 1);
    assert!(first[0].dwell.balanced());
    assert_eq!(first[0].dwell.car, x.first);
    assert_eq!(first[0].attempts.len(), 1);
    let left = first[0].attempts[0].left.unwrap();
    assert!(left.t < later.cutoff);
    assert_eq!(
        first[0].attempts[0],
        Attempt {
            left: Some(left),
            ..booked
        }
    );

    assert_eq!(d.slot(waiting).cars, [x.last]);
    d.fire(at(later.cutoff.get()), later.boarding.close());
    let second = yard.spec.departure[1].id;
    let mut pull = d.pull_order(vec![x.last], second.get(), end, 43);
    pull.from[0].track = waiting;
    let done = d.pull(pull, later.cutoff.get() + 1);
    let last = d.depart(43, second.get(), done.max(later.departure.get()) + 1);
    assert_eq!(last.len(), 1);
    assert!(last[0].dwell.balanced());
    assert_eq!(last[0].dwell.car, x.last);
    let second_left = last[0].attempts[1].left.unwrap();
    assert_eq!(
        last[0].attempts,
        [
            missed,
            Attempt {
                opportunity: later,
                ready: Some(sorted),
                left: Some(second_left),
                missed: false,
            }
        ]
    );
    assert_eq!(d.inventory.last().unwrap().1, 0);
    eprintln!(
        "{} first boarded 42 at {left:?}, last missed 42 and left on 43 at {second_left:?}",
        yard.name
    );
}

#[test]
fn boarding_yard_half_same_tick_order_and_replan() {
    for yard in yards() {
        let keys = ordered(yard, [CLOSE; 2], [true, false]);
        assert!(keys.ready[0] < keys.close && keys.close < keys.ready[1]);
        let service = offsets(yard);
        for tie in 0..2 {
            let original = replay(yard, service, tie, false);
            let reversed = replay(yard, service, tie, true);
            assert_eq!(original.times, reversed.times);
            assert_eq!(
                original.desk.slot(original.bowl),
                reversed.desk.slot(reversed.bowl)
            );
            rebook_and_leave(yard, original);
        }
    }
}

//! §17.4 acceptance on the two shipped layouts. Only count events that the
//! public leaf actually handles. Follow its schedule, including the job tokens.
use super::*;
use crate::{
    brake::tests as brakes,
    fixture::test_support::{operations::*, *},
    interchange::tests as transfer,
    local::tests as industry,
};
use frr_core::service::EvidenceId;
use smallvec::smallvec;

#[derive(Default)]
struct Dispatch([bool; 25]);

impl Dispatch {
    fn send(
        &mut self,
        yard: &mut YardState,
        inputs: &Inputs,
        key: EventKey,
        event: &YardEvent,
    ) -> Box<YardOutputs> {
        let kind = event.kind();
        let mut out = Box::<YardOutputs>::default();
        assert_eq!(
            step(yard, inputs, key, event, &mut out),
            Ok(()),
            "{kind:?} at {key:?}"
        );
        // step publishes the leaf's writes. Advance the fixture with the same
        // transition so later jobs must consume the actual earlier state.
        let (after, committed) = transition(yard, inputs, key, event).unwrap();
        assert_eq!(*out, committed, "{kind:?} lost output");
        assert_ne!(*out, YardOutputs::default(), "{kind:?} did no work");
        let index = usize::from(event.canonical_index());
        assert_eq!(YardEventKind::ALL[index], kind);
        self.0[index] = true;
        eprintln!(
            "yard {:?} {kind:?} tick {} writes {} moves {} observations {} scheduled {}",
            yard.spec,
            key.t.get(),
            out.state.writes.len(),
            out.cars.len(),
            out.obs.len(),
            out.schedule.len()
        );
        *yard = after;
        out
    }

    fn complete(
        &mut self,
        yard: &mut YardState,
        input: &Inputs,
        scheduled: &YardOutputs,
    ) -> (EventKey, Box<YardOutputs>) {
        let (key, event) = next(scheduled);
        (key, self.send(yard, input, key, &event))
    }
}

#[test]
fn every_variant_has_a_handler() {
    let mut events = Dispatch::default();
    hump_visit(&mut events);
    overflow(&mut events);
    local_service(&mut events);
    interchange(&mut events);
    assert_eq!(YardEventKind::ALL.len(), events.0.len());
    for (kind, handled) in YardEventKind::ALL.iter().zip(events.0) {
        assert!(handled, "missing successful public step for {kind:?}");
    }
}

fn cars(yard: &YardState, id: u32) -> &[EntityKey] {
    &yard.tracks[yard.track_slot(track(id)).unwrap()].cars
}

const ARRIVE: i64 = 5;
const PULL: i64 = DEPART + MINUTE;

fn hump_visit(events: &mut Dispatch) {
    let mut yard = state(hump());
    yard.install_plan(classify_plan(vec![dated(9, 0, 2 * DEPART)]))
        .unwrap();
    let mut input = Inputs::default();
    let inbound = input.add(&mut yard, 1, &[(1, 20_000), (2, 22_000)]);
    let offer = YardEvent::InboundOffered { train: inbound };
    let offered = events.send(&mut yard, &input, at(0), &offer);
    let (_, held) = events.complete(&mut yard, &input, &offered);
    assert!(matches!(held.obs.as_slice(), [YardObs::Held { train, .. }] if *train == inbound));
    assert!(held.cars.is_empty() && cars(&yard, 1).is_empty());

    let assigned = input.reserve(&mut yard, inbound, track(1), 99);
    let offered = events.send(&mut yard, &input, at(ARRIVE), &offer);
    assert_eq!(next(&offered), (at(ARRIVE), assigned));
    let (_, received) = events.complete(&mut yard, &input, &offered);
    assert_eq!(cars(&yard, 1), [car(1), car(2)]);
    assert_eq!(
        yard.tracks[yard.track_slot(track(1)).unwrap()].reserved_by,
        None
    );
    let (inspected, ready) = events.complete(&mut yard, &input, &received);
    assert!((900_000..=1_800_000).contains(&(inspected.t.get() - ARRIVE)));
    assert!(
        matches!(ready.obs.as_slice(), [YardObs::Inspected { train, .. }] if *train == inbound)
    );

    for key in [car(1), car(2)] {
        yard.join_plan(key, Tick::new(START), Some(opportunity()))
            .unwrap();
    }
    // One car takes 12–24 seconds. An observation at 24 seconds forces
    // the first placement to commit separately for every possible draw.
    let start = yard
        .plan_sort(SortOrder {
            from: TrackEnd::B,
            overflow: None,
            observe: vec![Tick::new(START + 24_000)],
            ..order()
        })
        .unwrap();
    let sorting = events.send(&mut yard, &input, at(START), &start);
    let (first, subcut) = events.complete(&mut yard, &input, &sorting);
    assert_eq!(
        subcut.cars.as_slice(),
        [(car(2), CarMove::ToTrack(track(9)))]
    );
    assert_eq!(cars(&yard, 1), [car(1)]);
    let (last, sorted) = events.complete(&mut yard, &input, &subcut);
    assert_eq!(
        sorted.cars.as_slice(),
        [(car(1), CarMove::ToTrack(track(9)))]
    );
    assert_eq!(cars(&yard, 9), [car(1), car(2)]);
    assert!((12_000..=24_000).contains(&(first.t.get() - START)));
    assert!((12_000..=24_000).contains(&(last.t.get() - first.t.get())));

    let close = boarding().close();
    let closed = events.send(&mut yard, &input, at(CUTOFF), &close);
    assert_eq!(
        closed.obs.as_slice(),
        [YardObs::BoardingClosed {
            outbound: run(42),
            stop: 1,
            block: block(12)
        }]
    );
    assert_eq!(yard.boarding_closed_at(boarding()), Some(at(CUTOFF)));
    let mut duplicate = closed;
    step(&yard, &input, at(CUTOFF), &close, &mut duplicate).unwrap();
    assert_eq!(*duplicate, YardOutputs::default());
    for key in [car(1), car(2)] {
        assert!(yard.can_board(key, boarding()));
    }
    let assembled = assemble(events, &mut yard, &mut input);
    let visits = test_and_depart(events, yard, &input, assembled);
    assert_eq!(visits.len(), 2);
    for (visit, car, sorted) in [(&visits[0], car(1), last), (&visits[1], car(2), first)] {
        let dwell = &visit.dwell;
        assert_eq!(dwell.car, car);
        assert_eq!(dwell.arrive, Tick::new(ARRIVE));
        assert_eq!(visit.attempts.len(), 1);
        assert_eq!(visit.attempts[0].ready, Some(sorted));
        assert_eq!(visit.attempts[0].left.unwrap().t, dwell.depart);
        assert!(!visit.attempts[0].missed);
        assert!(dwell.balanced());
        let departure = dwell.depart.get();
        let tested = departure - 2;
        let stages = [
            (Stage::AwaitInspect, 0),
            (Stage::InboundInspect, inspected.t.get() - ARRIVE),
            (Stage::AwaitSort, START - inspected.t.get()),
            (Stage::Sort, sorted.t.get() - START),
            (Stage::BowlStructural, DEPART - sorted.t.get()),
            (
                Stage::BowlExcess {
                    cause: WaitCause::AwaitingCrew,
                },
                PULL - DEPART,
            ),
            (Stage::Assemble, assembled - PULL),
            (Stage::AwaitDeparture, 1),
            (Stage::DepartureTest, tested - assembled - 1),
            (Stage::AwaitDeparture, 2),
        ];
        assert_eq!(
            dwell.stages.as_slice(),
            stages.map(|(stage, ms)| (stage, Tick::new(ms)))
        );
        assert_eq!(
            dwell.stages.iter().map(|(_, t)| t.get()).sum::<i64>(),
            departure - ARRIVE
        );
        eprintln!(
            "{car:?} visit {} balanced through {departure} ms {:?}",
            dwell.visit, dwell.stages
        );
    }
}

fn assemble(events: &mut Dispatch, yard: &mut YardState, input: &mut Inputs) -> i64 {
    // Cut identities are in physical A-to-B order. Pull from B, enter A.
    let expected_order = yard.name_cut(cut(33), vec![car(1), car(2)]).unwrap();
    let dst = yard.track_slot(track(41)).unwrap();
    yard.tracks[dst].reserved_by = Some(grant(141));
    let order = PullOrder {
        from: smallvec![CutAccess {
            track: track(9),
            end: TrackEnd::B,
            cut: cut(33),
            expected_order
        }],
        to: track(41),
        enter: TrackEnd::A,
        lead: lead(2),
        grant: grant(141),
        outbound: run(42),
        stop: 1,
        securement: vec![],
        wait_cause: WaitCause::AwaitingCrew,
    };
    let pull = yard.plan_pull(input, at(PULL), order).unwrap();
    let moving = events.send(yard, input, at(PULL), &pull);
    assert!(cars(yard, 9).is_empty() && cars(yard, 41).is_empty());
    assert_eq!(yard.tracks[dst].reserved_by, Some(grant(141)));
    let (end, assembled) = events.complete(yard, input, &moving);
    assert!((240_000..=480_000).contains(&(end.t.get() - PULL)));
    assert_eq!(
        assembled.cars.as_slice(),
        [
            (car(2), CarMove::ToTrack(track(41))),
            (car(1), CarMove::ToTrack(track(41)))
        ]
    );
    assert_eq!(yard.tracks[dst].reserved_by, None);
    assert_eq!(cars(yard, 41), [car(1), car(2)]);
    input.runs.insert(
        run(42),
        ConsistRevision {
            train: train(42),
            rev: 1,
            digest: cut_order(cars(yard, 41)),
        },
    );
    end.t.get()
}

fn test_and_depart(
    events: &mut Dispatch,
    yard: YardState,
    input: &Inputs,
    assembled: i64,
) -> Vec<CompletedVisit> {
    let id = BrakeTestId(1);
    let (mut yard, testing) = yard
        .start_air_test(input, at(assembled + 1), run(42), id)
        .unwrap();
    let (key, completion) = next(&testing);
    let done = testing
        .state
        .writes
        .iter()
        .find_map(|write| match write {
            YardWrite::Job { token, .. } => *token,
            _ => None,
        })
        .expect("air test must issue a job token");
    let tested = input.runs[&run(42)];
    assert_eq!(
        completion,
        YardEvent::AirTestDone {
            outbound: run(42),
            done,
            tested,
            result: id
        }
    );
    assert!((600_000..=1_200_000).contains(&(key.t.get() - assembled - 1)));
    let record = BrakeTestRecord {
        id,
        kind: BrakeTestKind::Rule(brakes::rule()),
        scope: TestedScope::WholeConsist,
        result: TestResult::Pass,
        role: brakes::role(),
        location: yard.spec,
        key,
        evidence: EvidenceRef {
            id: EvidenceId::new(1),
            version: 1,
        },
        tested,
    };
    yard.supply_test(done, record.clone()).unwrap();
    let complete = events.send(&mut yard, input, key, &completion);
    assert_eq!(
        complete.obs.as_slice(),
        [YardObs::Tested { record: id, done }]
    );
    assert_eq!(yard.brake_test(id), Some(&record));
    let t = key.t.get() + 1;
    let ready = brakes::check(&mut yard, input, t, brakes::direct(1)).unwrap();
    let released = events.send(&mut yard, input, at(t), &ready);
    let release = BrakeReadinessId(5);
    assert_eq!(
        released.obs.as_slice(),
        [YardObs::Ready {
            outbound: run(42),
            release
        }]
    );
    assert!(released.cars.is_empty());
    assert_eq!(cars(&yard, 41), [car(1), car(2)]);
    let (after, out, visits) = yard.departed(input, at(t + 1), run(42), release).unwrap();
    assert!(cars(&after, 41).is_empty());
    assert_eq!(
        out.cars.as_slice(),
        [
            (car(1), CarMove::ToTrain(train(42))),
            (car(2), CarMove::ToTrain(train(42)))
        ]
    );
    visits
}

fn overflow(events: &mut Dispatch) {
    // The 90-car train fits receiving 1, but exceeds bowl 9 by one millimetre.
    let mut rows: Vec<_> = (1..=90).map(|id| (id, 20_000)).collect();
    rows[0].1 += 1;
    let (yard, input) = inspected(hump(), &rows, vec![dated(9, 0, 2 * DEPART)]);
    let (mut yard, sorting) = begin(
        yard,
        &input,
        SortOrder {
            from: TrackEnd::B,
            overflow: Some((track(10), TrackEnd::A)),
            ..order()
        },
    );
    let (_, sorted) = events.complete(&mut yard, &input, &sorting);
    assert_eq!(cars(&yard, 9), (2..=90).map(car).collect::<Vec<_>>());
    assert_eq!(cars(&yard, 10), [car(1)]);
    let mut observations = vec![];
    for (tick, phase, target, signal) in &sorted.schedule {
        let key = EventKey {
            phase: *phase,
            target: *target,
            ..at(tick.get())
        };
        let signal_out = events.send(&mut yard, &input, key, signal);
        assert!(signal_out.cars.is_empty());
        observations.extend(signal_out.obs);
        assert_eq!(
            transition(&yard, &input, key, signal),
            Err(YardFault::InvalidState)
        );
    }
    assert_eq!(
        observations,
        [
            YardObs::TrackFull { track: track(9) },
            YardObs::Overflowed {
                car: car(1),
                to: track(10),
                rule: OverflowRule::MultiStage,
                cause: OverflowCause::InsufficientLength(track(9))
            }
        ]
    );
}

fn local_service(events: &mut Dispatch) {
    let (mut yard, mut input) = sorted_on(flat());
    let depart = industry::prepare(&mut yard, &mut input, 51, LAST, 2, 50_000);
    for id in [2, 1] {
        industry::bind(&mut yard, 51, YardEventKind::Spot, id, 20, 8);
    }
    let notice = industry::notice(LAST + 45_000);
    yard.defer_spot(industry::plan(51), car(1), industry::slot(8), notice.cause)
        .unwrap();
    let started = events.send(&mut yard, &input, at(LAST), &depart);
    assert_eq!(
        started.obs.as_slice(),
        [YardObs::LocalStarted {
            job: JobId(51),
            plan: industry::plan(51)
        }]
    );
    let (at_spot, spot) = events.complete(&mut yard, &input, &started);
    assert_eq!(at_spot.t, Tick::new(LAST + 15_000));
    assert_eq!(
        spot.cars.as_slice(),
        [(car(2), CarMove::ToCustomer(industry::customer()))]
    );
    let (attempt, held) = events.complete(&mut yard, &input, &spot);
    assert_eq!(attempt.t, Tick::new(LAST + 30_000));
    assert!(held.cars.is_empty() && held.schedule.is_empty());
    assert_eq!(
        yard.deferred_spot(car(1), industry::slot(8)),
        Some((track(3), notice.cause, attempt.t))
    );
    let publish = yard.plan_notice(notice.clone()).unwrap();
    let before = yard.clone();
    let out = events.send(&mut yard, &input, at(notice.at.get()), &publish);
    assert_eq!(
        out.obs.as_slice(),
        [YardObs::PlacementNoticeIssued { notice: notice.id }]
    );
    assert!(out.cars.is_empty() && out.state.writes.is_empty());
    assert_eq!(yard.placement_notice(notice.id), Some(&notice));
    assert_eq!(yard.tracks, before.tracks);
    assert_eq!(yard.dwell(car(1)), before.dwell(car(1)));
    assert_eq!(cars(&yard, 3), [car(1)]);
    assert_eq!(cars(&yard, 20), [car(2)]);

    let t = LAST + MINUTE;
    yard.release_customer_car(car(2), track(20), Tick::new(t))
        .unwrap();
    let depart = industry::prepare(&mut yard, &mut input, 52, t, 2, 50_000);
    industry::bind(&mut yard, 52, YardEventKind::Pull, 2, 20, 9);
    let started = events.send(&mut yard, &input, at(t), &depart);
    let (at_pull, pull) = events.complete(&mut yard, &input, &started);
    assert_eq!(at_pull.t, Tick::new(t + 15_000));
    assert_eq!(pull.cars.as_slice(), [(car(2), CarMove::ToTrack(track(3)))]);
    assert_eq!(cars(&yard, 3), [car(1), car(2)]);
    assert!(cars(&yard, 20).is_empty());
    assert!(yard.dwell(car(2)).unwrap().balanced());
}

fn interchange(events: &mut Dispatch) {
    let (mut yard, input) = sorted_on(flat());
    let attempt = transfer::id(1);
    let cutoff = transfer::cutoff();
    let offer = transfer::prepare(&mut yard, 1, CustodyOn::ConfirmedReceipt);
    let offered = events.send(&mut yard, &input, at(LAST), &offer);
    assert!(offered.cars.is_empty());
    assert_eq!(
        yard.handoff_state(attempt),
        Some(&HandoffState::Offered {
            attempt,
            lineages: vec![transfer::line(2), transfer::line(1)],
            cutoff
        })
    );

    let mut refused = yard.clone();
    let cause = HandoffRefusal::ReceivingCapacity;
    let refusal = YardEvent::InterchangeRefused {
        attempt,
        cause: cause.clone(),
    };
    let out = events.send(&mut refused, &input, at(LAST + 1), &refusal);
    assert_eq!(
        refused.handoff_state(attempt),
        Some(&HandoffState::Refused {
            cause,
            at: Tick::new(LAST + 1)
        })
    );
    assert_eq!(refused.tracks, yard.tracks);
    assert!(out.cars.is_empty());

    let dst = yard.track_slot(track(11)).unwrap();
    yard.tracks[dst].reserved_by = Some(grant(88));
    let reservation = Some(grant(88));
    events.send(
        &mut yard,
        &input,
        at(LAST + 1),
        &transfer::ack(1, reservation),
    );
    assert_eq!(
        yard.handoff_state(attempt),
        Some(&HandoffState::Acknowledged {
            reservation,
            cutoff
        })
    );
    let mut expired = yard.clone();
    let late = at(cutoff.get() + 1);
    let out = events.send(
        &mut expired,
        &input,
        late,
        &YardEvent::InterchangeExpired { attempt },
    );
    assert_eq!(
        expired.handoff_state(attempt),
        Some(&HandoffState::Expired { at: late.t })
    );
    assert_eq!(expired.tracks[dst].reserved_by, None);
    assert_eq!(cars(&expired, 3), [car(2), car(1)]);
    assert!(out.cars.is_empty());

    let delivered = events.send(&mut yard, &input, at(LAST + 2), &transfer::delivery(1));
    assert_eq!(
        yard.handoff_state(attempt),
        Some(&HandoffState::Delivered {
            at: Tick::new(LAST + 2)
        })
    );
    assert_eq!(delivered.cars.len(), 2);
    assert!(cars(&yard, 3).is_empty());
    assert_eq!(cars(&yard, 11), [car(1), car(2)]);
    assert_eq!(yard.tracks[dst].reserved_by, None);
    assert_eq!(yard.custody_due(car(2), transfer::line(2)), None);
    let physical = yard.tracks.clone();
    let received = events.send(&mut yard, &input, at(LAST + 3), &transfer::receipt(1));
    assert_eq!(
        yard.handoff_state(attempt),
        Some(&HandoffState::Received {
            at: Tick::new(LAST + 3)
        })
    );
    assert!(received.cars.is_empty());
    for n in [1, 2] {
        assert_eq!(
            yard.custody_due(car(n), transfer::line(n)),
            Some((attempt, at(LAST + 3)))
        );
    }
    let filed = events.send(
        &mut yard,
        &input,
        at(LAST + 4),
        &transfer::document(1, 2, 2),
    );
    assert_eq!(
        yard.handoff_document(attempt, car(2), transfer::line(2), transfer::doc(2)),
        Some(at(LAST + 4))
    );
    assert!(filed.cars.is_empty() && filed.state.writes.is_empty());
    assert_eq!(yard.tracks, physical);
}

#[test]
fn late_sort_fault_preserves_caller_output() {
    let (yard, mut input) = inspected(
        hump(),
        &[(1, 20_000), (2, 22_000)],
        vec![dated(9, 0, 2 * DEPART)],
    );
    let (yard, mut out) = begin(
        yard,
        &input,
        SortOrder {
            from: TrackEnd::B,
            overflow: None,
            ..order()
        },
    );
    let (key, ev) = next(&out);
    assert!(
        matches!(&ev, YardEvent::SortDone { placed, .. } if placed.len() == 2 && placed[1].0 == car(1))
    );
    let before = out.clone();
    let state = yard.clone();
    // Car 2 would already have written a move when the second car fails.
    input.cars.get_mut(&car(1)).unwrap().gross_kg += 1;
    assert_eq!(
        step(&yard, &input, key, &ev, &mut out),
        Err(YardFault::InvalidCar { car: car(1) })
    );
    assert_eq!(yard, state);
    assert_eq!(out, before);
    input.cars.get_mut(&car(1)).unwrap().gross_kg -= 1;
    step(&yard, &input, key, &ev, &mut out).unwrap();
    assert_eq!(
        out.cars.as_slice(),
        [
            (car(2), CarMove::ToTrack(track(9))),
            (car(1), CarMove::ToTrack(track(9)))
        ]
    );
    eprintln!("stale second car leaves the scheduled job intact, retry emits exactly two moves");
}

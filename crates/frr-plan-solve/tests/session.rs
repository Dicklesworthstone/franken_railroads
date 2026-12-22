mod common;
mod freight;

use common::{at, car, movement};
use freight::{book, request};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{InterchangeId, RailroadId, YardId},
    quantity::DurationMs,
};
use frr_plan::check::itinerary::{Handoff, Transfer};
use frr_plan_solve::{
    booking::{BookingFault, BookingOutcome, SectionCapacity, sections},
    recovery::{MissReport, RecoveryFault, RecoveryOutcome},
    session::{FreightInput, FreightSession, ReleaseBatch, SessionDecision, SessionFault},
};

fn scenario() -> (FreightInput, Vec<ReleaseBatch>, Vec<MissReport>) {
    let movements = vec![
        movement(10, 1, 2, 100, 150, 101),
        movement(20, 2, 3, 180, 240, 101),
        movement(21, 2, 3, 240, 300, 101),
    ];
    let transfers = (1..=2)
        .map(|outbound| Transfer {
            inbound: 0,
            outbound,
            standard: DurationMs::new(5 * 60_000),
            handoff: None,
        })
        .collect::<Vec<_>>();
    let mut reference = book(movements.clone(), transfers.clone(), 1);
    let initial = request(1, 1, 3, 80, 0);
    reference.dispatch(&[initial], at(80)).unwrap();
    let active = &reference.active(car(1)).unwrap().trip;
    let report = MissReport {
        id: Digest::hash(b"session delivered miss"),
        car: car(1),
        shipment: active.shipment,
        promise: active.promise,
        replaces: active.digest(),
        missed_leg: 1,
        location: YardId::new(2),
        arrived_at: at(165),
        ready_at: at(171),
        observed_at: at(175),
        delivered_at: at(200),
    };
    let input = FreightInput {
        plan: movements[0].plan,
        cut: EvidenceCutId::from_digest(Digest::hash(b"frozen rolling freight inputs")),
        capacities: movements
            .iter()
            .flat_map(sections)
            .map(|section| SectionCapacity {
                section,
                capacity: 1,
            })
            .collect(),
        movements,
        transfers,
    };
    (
        input,
        vec![ReleaseBatch {
            at: at(80),
            requests: vec![initial],
        }],
        vec![report],
    )
}

fn session() -> FreightSession {
    let (input, releases, reports) = scenario();
    FreightSession::new(input, releases, reports).unwrap()
}

fn used(session: &FreightSession, symbol: u32) -> u32 {
    session
        .book()
        .utilization()
        .iter()
        .find(|(section, _)| section.run.service.get() == symbol)
        .unwrap()
        .1
        .booked
}

fn rehash(bytes: &mut [u8]) {
    let end = bytes.len() - 32;
    let hash = Digest::hash(&bytes[..end]);
    bytes[end..].copy_from_slice(hash.as_bytes());
}

#[test]
fn delivered_reports_precede_equal_tick_releases_and_keep_the_original_promise() {
    let (input, mut releases, reports) = scenario();
    let original = reports[0].replaces;
    let promise = reports[0].promise;
    releases.push(ReleaseBatch {
        at: at(200),
        requests: vec![request(9, 2, 3, 190, 0)],
    });
    let mut session = FreightSession::new(input, releases, reports).unwrap();
    session.advance_until(at(199)).unwrap();
    assert_eq!(
        session.book().active(car(1)).unwrap().trip.digest(),
        original
    );
    assert_eq!(
        session.book().reports().count(),
        0,
        "undelivered misses cannot change the book"
    );
    assert_eq!(session.pending(), 2);

    let decisions = session.advance_until(at(200)).unwrap();
    assert_eq!(decisions.len(), 2);
    assert!(matches!(decisions[0], SessionDecision::Report { .. }));
    let SessionDecision::Release { plan, .. } = &decisions[1] else {
        panic!("reports must precede the competing release at the same tick");
    };
    assert!(matches!(
        plan.bookings[0].outcome,
        BookingOutcome::Capacity { .. }
    ));
    let active = &session.book().active(car(1)).unwrap().trip;
    assert_eq!(active.revision, 1);
    assert_eq!(active.promise, promise);
    assert_eq!(active.planned_delivery, at(300));
    assert_eq!(
        session.book().history(car(1)).unwrap()[0].trip.digest(),
        original
    );
    assert_eq!(
        (used(&session, 10), used(&session, 20), used(&session, 21)),
        (1, 0, 1)
    );
    assert_eq!(session.book().reports().count(), 1);
    assert!(session.advance_until(at(200)).unwrap().is_empty());
    assert_eq!(
        session.book().history(car(1)).unwrap().len(),
        1,
        "reinspection cannot issue twice"
    );
}

#[test]
fn checkpoint_before_delivery_resumes_to_identical_history_capacity_and_bytes() {
    let (input, releases, reports) = scenario();
    let mut complete =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    complete.advance_until(at(300)).unwrap();
    let mut paused = FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    paused.advance_until(at(199)).unwrap();
    let bytes = paused.checkpoint();
    let mut restored = FreightSession::restore(input, releases, reports, &bytes).unwrap();
    assert_eq!(
        restored.checkpoint(),
        bytes,
        "pending events and horizon must round-trip exactly"
    );
    assert_eq!(restored.pending(), 1);
    assert_eq!(restored.horizon(), Some(at(199)));
    restored.advance_until(at(300)).unwrap();
    assert_eq!(restored.checkpoint(), complete.checkpoint());
    assert_eq!(restored.state_digest(), complete.state_digest());
    assert_eq!(restored.book().utilization(), complete.book().utilization());
    assert_eq!(restored.book().history(car(1)).unwrap().len(), 1);
    assert_eq!(restored.book().active(car(1)).unwrap().trip.revision, 1);
    assert_eq!(restored.book().reports().count(), 1);
}

#[test]
fn initial_and_completed_checkpoints_round_trip_without_special_state_trust() {
    let (input, releases, reports) = scenario();
    let mut running =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    for horizon in [None, Some(at(80)), Some(at(200)), Some(at(400))] {
        if let Some(until) = horizon {
            running.advance_until(until).unwrap();
        }
        let bytes = running.checkpoint();
        let restored =
            FreightSession::restore(input.clone(), releases.clone(), reports.clone(), &bytes)
                .unwrap();
        assert_eq!(
            restored.checkpoint(),
            bytes,
            "restore at {horizon:?} must replay the same state"
        );
    }
}

#[test]
fn same_tick_batches_merge_before_global_priority_dispatch() {
    let (mut input, _, _) = scenario();
    input.transfers.clear();
    let lower = request(8, 1, 2, 80, 5);
    let higher = request(9, 1, 2, 80, 0);
    let batches = vec![
        ReleaseBatch {
            at: at(80),
            requests: vec![lower],
        },
        ReleaseBatch {
            at: at(80),
            requests: vec![higher],
        },
    ];
    let mut forward = FreightSession::new(input.clone(), batches.clone(), vec![]).unwrap();
    let mut reverse =
        FreightSession::new(input.clone(), batches.into_iter().rev().collect(), vec![]).unwrap();
    let mut combined = FreightSession::new(
        input,
        vec![ReleaseBatch {
            at: at(80),
            requests: vec![lower, higher],
        }],
        vec![],
    )
    .unwrap();
    for session in [&mut forward, &mut reverse, &mut combined] {
        session.advance_until(at(80)).unwrap();
        assert!(
            session.book().active(car(9)).is_some(),
            "higher priority wins independent of batch order"
        );
        assert!(session.book().active(car(8)).is_none());
        assert_eq!(session.decisions().len(), 1);
    }
    assert_eq!(forward.checkpoint(), reverse.checkpoint());
    assert_eq!(forward.checkpoint(), combined.checkpoint());
}

#[test]
fn identical_reports_are_idempotent_and_conflicting_report_ids_refuse() {
    let (input, releases, reports) = scenario();
    let mut once = FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    let mut twice = FreightSession::new(
        input.clone(),
        releases.clone(),
        vec![reports[0], reports[0]],
    )
    .unwrap();
    once.advance_until(at(300)).unwrap();
    twice.advance_until(at(300)).unwrap();
    assert_eq!(
        once.checkpoint(),
        twice.checkpoint(),
        "redelivery must not create another replacement"
    );
    let mut conflicting = reports[0];
    conflicting.ready_at = at(172);
    assert_eq!(
        FreightSession::new(input, releases, vec![reports[0], conflicting]).unwrap_err(),
        SessionFault::ReportIdConflict(reports[0].id)
    );
}

#[test]
fn backwards_horizon_and_failed_advance_leave_checkpoint_unchanged() {
    let (input, releases, mut reports) = scenario();
    reports[0].replaces = Digest::hash(b"wrong active itinerary");
    let mut session = FreightSession::new(input, releases, reports.clone()).unwrap();
    let initial = session.checkpoint();
    assert!(matches!(
        session.advance_until(at(300)),
        Err(SessionFault::Recovery {
            cause: RecoveryFault::StaleItinerary { .. },
            ..
        })
    ));
    assert_eq!(
        session.checkpoint(),
        initial,
        "a malformed later report cannot partially commit earlier releases"
    );
    session.advance_until(at(199)).unwrap();
    let paused = session.checkpoint();
    assert_eq!(
        session.advance_until(at(100)).unwrap_err(),
        SessionFault::Backdated {
            previous: at(199),
            supplied: at(100)
        }
    );
    assert_eq!(session.checkpoint(), paused);
    assert!(session.advance_until(at(300)).is_err());
    assert_eq!(
        session.checkpoint(),
        paused,
        "an invalid report leaves the previous planning cut intact"
    );
}

#[test]
fn failed_recovery_retains_reservations_and_its_cached_outcome_after_restore() {
    let (input, mut releases, reports) = scenario();
    releases.push(ReleaseBatch {
        at: at(190),
        requests: vec![request(9, 2, 3, 190, 0)],
    });
    let mut running =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    running.advance_until(at(300)).unwrap();
    assert_eq!(
        running.book().active(car(1)).unwrap().trip.digest(),
        reports[0].replaces
    );
    assert!(running.book().history(car(1)).unwrap().is_empty());
    assert_eq!(
        (used(&running, 10), used(&running, 20), used(&running, 21)),
        (1, 1, 1)
    );
    assert!(matches!(
        running.book().reports().next().unwrap().outcome,
        RecoveryOutcome::Unchanged { .. }
    ));
    let checkpoint = running.checkpoint();
    let restored = FreightSession::restore(input, releases, reports, &checkpoint).unwrap();
    assert_eq!(restored.checkpoint(), checkpoint);
    let blocked = restored
        .book()
        .reports()
        .next()
        .unwrap()
        .blocked_space
        .as_ref()
        .unwrap();
    assert_eq!(
        blocked.owners[0].car,
        car(9),
        "restore retains the original decision's capacity explanation"
    );
}

#[test]
fn changed_graph_values_refuse_even_with_unchanged_caller_digest() {
    let (input, releases, reports) = scenario();
    let checkpoint = FreightSession::new(input.clone(), releases.clone(), reports.clone())
        .unwrap()
        .checkpoint();
    let mut variants = Vec::new();
    let mut changed = input.clone();
    changed.movements[0].arrival = at(149);
    variants.push(changed);
    let mut changed = input.clone();
    changed.movements[0].from = YardId::new(99);
    variants.push(changed);
    let mut changed = input.clone();
    changed.transfers[0].standard = DurationMs::new(1);
    variants.push(changed);
    let mut changed = input.clone();
    changed.capacities[0].capacity = 2;
    variants.push(changed);
    let mut changed = input.clone();
    changed.movements[1].board = movement(20, 2, 3, 181, 240, 101).board;
    variants.push(changed);
    for (index, changed) in variants.into_iter().enumerate() {
        assert_eq!(changed.plan.digest, input.plan.digest);
        assert_eq!(changed.cut, input.cut);
        assert_eq!(
            FreightSession::restore(changed, releases.clone(), reports.clone(), &checkpoint)
                .unwrap_err(),
            SessionFault::InputMismatch,
            "resolved graph mutation {index} must invalidate the checkpoint"
        );
    }
}

#[test]
fn pending_schedule_is_bound_to_approved_reports_and_releases() {
    let (input, releases, reports) = scenario();
    let mut running =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    running.advance_until(at(199)).unwrap();
    let checkpoint = running.checkpoint();
    let mut changed_reports = reports.clone();
    changed_reports[0].delivered_at = at(201);
    assert_eq!(
        FreightSession::restore(
            input.clone(),
            releases.clone(),
            changed_reports,
            &checkpoint
        )
        .unwrap_err(),
        SessionFault::InputMismatch
    );
    let mut changed_releases = releases.clone();
    changed_releases[0].requests[0].priority = 99;
    assert_eq!(
        FreightSession::restore(
            input.clone(),
            changed_releases,
            reports.clone(),
            &checkpoint
        )
        .unwrap_err(),
        SessionFault::InputMismatch
    );

    let mut forged = checkpoint.clone();
    let last_schedule_byte = forged.len() - 33;
    forged[last_schedule_byte] ^= 1;
    rehash(&mut forged);
    assert_eq!(
        FreightSession::restore(input, releases, reports, &forged).unwrap_err(),
        SessionFault::InputMismatch,
        "recomputing a checksum cannot authorize edited pending reports"
    );
}

#[test]
fn corrupted_recomputed_and_truncated_checkpoints_are_rejected() {
    let (input, releases, reports) = scenario();
    let mut running =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    running.advance_until(at(199)).unwrap();
    let original = running.checkpoint();
    for len in [0, 1, 31, 32, original.len() - 1] {
        assert_eq!(
            FreightSession::restore(
                input.clone(),
                releases.clone(),
                reports.clone(),
                &original[..len]
            )
            .unwrap_err(),
            SessionFault::InvalidCheckpoint
        );
    }
    let mut damaged = original.clone();
    damaged[0] ^= 1;
    assert_eq!(
        FreightSession::restore(input.clone(), releases.clone(), reports.clone(), &damaged)
            .unwrap_err(),
        SessionFault::InvalidCheckpoint
    );

    let mut forged = original;
    let state_offset = b"frr-plan-solve/session/v1\0".len() + 32 + 9 + 8;
    forged[state_offset] ^= 1;
    rehash(&mut forged);
    assert_eq!(
        FreightSession::restore(input, releases, reports, &forged).unwrap_err(),
        SessionFault::ReplayMismatch,
        "a plausible checksum cannot certify forged replay state"
    );
}

#[test]
fn duplicate_same_tick_car_is_rejected_before_any_booking() {
    let (input, mut releases, reports) = scenario();
    releases.push(releases[0].clone());
    assert_eq!(
        FreightSession::new(input, releases, reports).unwrap_err(),
        SessionFault::Booking {
            at: Some(at(80)),
            cause: BookingFault::DuplicateCar(car(1))
        }
    );
}

#[test]
fn capacity_row_order_is_canonical_but_movement_indices_remain_bound() {
    let (mut input, releases, reports) = scenario();
    let initial = session().checkpoint();
    input.capacities.reverse();
    let reordered = FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    assert_eq!(reordered.checkpoint(), initial);
    input.movements.swap(0, 1);
    assert_eq!(
        FreightSession::restore(input, releases, reports, &initial).unwrap_err(),
        SessionFault::InputMismatch,
        "movement order gives transfer indices their meaning"
    );
}

#[test]
fn second_miss_after_restore_keeps_the_original_inbound_handoff_anchor() {
    let (mut input, releases, mut reports) = scenario();
    let onward = movement(22, 2, 3, 300, 360, 202);
    input
        .capacities
        .extend(sections(&onward).map(|section| SectionCapacity {
            section,
            capacity: 1,
        }));
    input.movements.push(onward);
    input.transfers.push(Transfer {
        inbound: 0,
        outbound: 3,
        standard: DurationMs::new(5 * 60_000),
        handoff: Some(Handoff {
            interchange: InterchangeId::new_checked(77),
            from: RailroadId::new_checked(101),
            to: RailroadId::new_checked(202),
            eligible_at: at(155),
        }),
    });
    let mut reference = book(input.movements.clone(), input.transfers.clone(), 1);
    reference
        .dispatch(&releases[0].requests, releases[0].at)
        .unwrap();
    reference.recover(reports[0], at(200)).unwrap();
    reports.push(MissReport {
        id: Digest::hash(b"missed replacement at same yard"),
        replaces: reference.active(car(1)).unwrap().trip.digest(),
        missed_leg: 0,
        ready_at: at(231),
        observed_at: at(235),
        delivered_at: at(250),
        ..reports[0]
    });
    let mut running =
        FreightSession::new(input.clone(), releases.clone(), reports.clone()).unwrap();
    running.advance_until(at(200)).unwrap();
    let checkpoint = running.checkpoint();
    let mut restored = FreightSession::restore(input, releases, reports, &checkpoint).unwrap();
    let resumed = restored.advance_until(at(400)).unwrap();
    let SessionDecision::Report { decision, .. } = &resumed[0] else {
        panic!("the pending event is the second miss report");
    };
    let RecoveryOutcome::Replaced {
        opening_transfer,
        trip,
        ..
    } = &decision.outcome
    else {
        panic!("the later train has a valid handoff from the original inbound carrier");
    };
    assert_eq!(
        *opening_transfer,
        Some(2),
        "restore must retain the original inbound anchor, not invent a fresh release"
    );
    assert_eq!(trip.trip.revision, 2);
    assert_eq!(trip.trip.legs[0].run.service.get(), 22);
    assert_eq!(trip.trip.planned_delivery, at(360));
    assert_eq!(restored.book().history(car(1)).unwrap().len(), 2);
    assert_eq!(
        used(&restored, 10),
        1,
        "the actually traversed prefix remains reserved after two recoveries"
    );
    assert_eq!(used(&restored, 21), 0);
    running.advance_until(at(400)).unwrap();
    assert_eq!(running.checkpoint(), restored.checkpoint());
}

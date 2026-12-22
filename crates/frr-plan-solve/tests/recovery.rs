mod common;
mod freight;

use common::{at, car, movement};
use freight::{book, request};
use frr_core::{
    Digest,
    key::{InterchangeId, RailroadId, ShipmentId, YardId},
    quantity::DurationMs,
};
use frr_plan::{
    check::itinerary::{Handoff, Transfer},
    schema::ServicePromiseId,
};
use frr_plan_solve::{
    booking::{BookingFault, BookingOutcome, FreightBook, Section, SectionOwner},
    itinerary::Gap,
    recovery::{MissReport, RecoveryFault, RecoveryOutcome},
};

fn transfer(outbound: usize, to_carrier: u32) -> Transfer {
    Transfer {
        inbound: 0,
        outbound,
        standard: DurationMs::new(5 * 60_000),
        handoff: Some(Handoff {
            interchange: InterchangeId::new_checked(15),
            from: RailroadId::new_checked(101),
            to: RailroadId::new_checked(to_carrier),
            eligible_at: at(155),
        }),
    }
}

fn fixture(late_handoff: bool) -> FreightBook {
    let mut later = transfer(2, 202);
    if !late_handoff {
        later.handoff = None;
    }
    let mut book = book(
        vec![
            movement(10, 1, 2, 100, 150, 101),
            movement(20, 2, 3, 180, 240, 202),
            movement(21, 2, 3, 240, 300, 202),
        ],
        vec![transfer(1, 202), later],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    book
}

fn miss(book: &FreightBook) -> MissReport {
    let active = &book.active(car(1)).unwrap().trip;
    MissReport {
        id: Digest::hash(b"delivered miss"),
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
    }
}

fn used(book: &FreightBook, symbol: u32) -> u32 {
    book.utilization()
        .iter()
        .find(|(section, _)| section.run.service.get() == symbol)
        .unwrap()
        .1
        .booked
}

#[test]
fn delivered_miss_replaces_only_future_space_and_retains_identity_and_original_trip() {
    let mut book = fixture(true);
    let original = book.active(car(1)).unwrap().trip.clone();
    let report = miss(&book);
    let before = book.utilization().clone();
    assert_eq!(
        book.recover(report, at(199)).unwrap_err(),
        RecoveryFault::Undelivered {
            delivered: at(200),
            built_at: at(199)
        },
    );
    assert_eq!(book.utilization(), &before);
    assert_eq!(book.active(car(1)).unwrap().trip, original);
    assert!(book.reports().next().is_none());

    let decision = book.recover(report, at(200)).unwrap();
    let RecoveryOutcome::Replaced {
        previous,
        trip,
        opening_transfer,
    } = decision.outcome
    else {
        panic!("the later admitted express has room");
    };
    assert!(!decision.repeated);
    assert_eq!(previous, original.digest());
    assert_eq!(opening_transfer, Some(1));
    assert_eq!(trip.trip.revision, original.revision + 1);
    assert_eq!(trip.trip.shipment, original.shipment);
    assert_eq!(trip.trip.promise, original.promise);
    assert_eq!(trip.trip.legs.len(), 1);
    assert_eq!(trip.trip.legs[0].run.service.get(), 21);
    assert_eq!(trip.trip.planned_delivery, at(300));
    assert_eq!(book.history(car(1)).unwrap()[0].trip, original);
    assert_eq!(
        (used(&book, 10), used(&book, 20), used(&book, 21)),
        (1, 0, 1)
    );
    for (&section, usage) in book.utilization() {
        let expected = match section.run.service.get() {
            10 => vec![SectionOwner {
                car: car(1),
                active_itinerary: false,
                traversed_prefix: true,
            }],
            20 => vec![],
            21 => vec![SectionOwner {
                car: car(1),
                active_itinerary: true,
                traversed_prefix: false,
            }],
            _ => panic!("unknown service in fixture"),
        };
        let ownership = book.section_ownership(section).unwrap();
        assert_eq!(ownership.usage, *usage);
        assert_eq!(ownership.owners, expected);
    }
    let known = *book.utilization().keys().next().unwrap();
    let unknown = Section {
        from_stop: known.from_stop + 1,
        ..known
    };
    assert_eq!(
        book.section_ownership(unknown).unwrap_err(),
        BookingFault::MissingCapacity(unknown)
    );
}

#[test]
fn redelivery_is_idempotent_but_changed_payload_and_stale_replacement_are_refused() {
    let mut book = fixture(true);
    let report = miss(&book);
    let first = book.recover(report, at(200)).unwrap();
    let snapshot = book.utilization().clone();
    let active = book.active(car(1)).unwrap().trip.digest();
    let repeated = book.recover(report, at(201)).unwrap();
    assert!(repeated.repeated);
    assert!(matches!(
        (first.outcome, repeated.outcome),
        (RecoveryOutcome::Replaced { trip: a, .. }, RecoveryOutcome::Replaced { trip: b, .. })
            if a.trip == b.trip && a.receipt == b.receipt
    ));
    assert_eq!(book.utilization(), &snapshot);
    assert_eq!(book.history(car(1)).unwrap().len(), 1);
    assert_eq!(book.reports().count(), 1);

    let mut changed = report;
    changed.ready_at = at(172);
    assert_eq!(
        book.recover(changed, at(202)).unwrap_err(),
        RecoveryFault::ReportIdConflict(report.id),
    );
    let stale = MissReport {
        id: Digest::hash(b"stale issue"),
        ..report
    };
    assert_eq!(
        book.recover(stale, at(202)).unwrap_err(),
        RecoveryFault::StaleItinerary {
            expected: active,
            supplied: report.replaces
        },
    );
    assert_eq!(book.utilization(), &snapshot);
    assert_eq!(book.last_built_at(), Some(at(201)));
}

#[test]
fn failed_recovery_keeps_prior_reservations_and_caches_the_failed_attempt() {
    let mut book = fixture(true);
    book.dispatch(&[request(9, 2, 3, 190, 0)], at(190)).unwrap();
    let original = book.active(car(1)).unwrap().trip.clone();
    let report = miss(&book);
    let snapshot = book.utilization().clone();
    let failed = book.recover(report, at(200)).unwrap();
    assert!(matches!(
        failed.outcome,
        RecoveryOutcome::Unchanged { reason: BookingOutcome::Capacity { section }, .. }
            if section.run.service.get() == 21
    ));
    assert_eq!(book.active(car(1)).unwrap().trip, original);
    assert!(book.history(car(1)).unwrap().is_empty());
    assert_eq!(book.utilization(), &snapshot);
    assert_eq!(
        (used(&book, 10), used(&book, 20), used(&book, 21)),
        (1, 1, 1)
    );
    assert!(book.recover(report, at(201)).unwrap().repeated);
    assert_eq!(book.reports().count(), 1);
    assert_eq!(book.utilization(), &snapshot);
}

#[test]
fn recovery_at_intermediate_yard_cannot_drop_the_inbound_carrier_handoff() {
    let mut book = fixture(false);
    let report = miss(&book);
    let before = book.utilization().clone();
    let denied = book.recover(report, at(200)).unwrap();
    assert!(matches!(
        denied.outcome,
        RecoveryOutcome::Unchanged {
            reason: BookingOutcome::NoItinerary {
                first_gap: Gap::MissingHandoff { inbound, outbound }, ..
            }, ..
        } if inbound.service.get() == 10 && outbound.service.get() == 21
    ));
    assert_eq!(book.active(car(1)).unwrap().trip.digest(), report.replaces);
    assert_eq!(book.utilization(), &before);
}

#[test]
fn missing_a_replacement_first_leg_keeps_the_original_inbound_anchor() {
    let mut book = book(
        vec![
            movement(10, 1, 2, 100, 150, 101),
            movement(20, 2, 3, 180, 240, 202),
            movement(21, 2, 3, 240, 300, 202),
            movement(22, 2, 3, 300, 360, 303),
        ],
        vec![
            transfer(1, 202),
            transfer(2, 202),
            Transfer {
                handoff: None,
                ..transfer(3, 303)
            },
        ],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let first = miss(&book);
    book.recover(first, at(200)).unwrap();
    let next = MissReport {
        id: Digest::hash(b"missed replacement"),
        replaces: book.active(car(1)).unwrap().trip.digest(),
        missed_leg: 0,
        ready_at: at(231),
        observed_at: at(235),
        delivered_at: at(250),
        ..first
    };
    let changed_arrival = MissReport {
        arrived_at: at(164),
        ..next
    };
    assert_eq!(
        book.recover(changed_arrival, at(250)).unwrap_err(),
        RecoveryFault::ConflictingArrival {
            previous: at(165),
            supplied: at(164)
        },
    );
    let denied = book.recover(next, at(250)).unwrap();
    assert!(matches!(
        denied.outcome,
        RecoveryOutcome::Unchanged {
            reason: BookingOutcome::NoItinerary {
                first_gap: Gap::MissingHandoff { inbound, outbound }, ..
            }, ..
        } if inbound.service.get() == 10 && outbound.service.get() == 22
    ));
    assert_eq!(book.active(car(1)).unwrap().trip.digest(), next.replaces);
    assert_eq!(book.history(car(1)).unwrap().len(), 1);
    assert_eq!(
        (used(&book, 10), used(&book, 21), used(&book, 22)),
        (1, 1, 0)
    );
}

#[test]
fn recovery_uses_reported_arrival_and_the_pinned_processing_standard() {
    let mut book = book(
        vec![
            movement(10, 1, 2, 100, 150, 101),
            movement(20, 2, 3, 180, 240, 202),
            movement(21, 2, 3, 240, 300, 202),
        ],
        vec![
            transfer(1, 202),
            Transfer {
                standard: DurationMs::new(10 * 60_000),
                ..transfer(2, 202)
            },
        ],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let report = MissReport {
        arrived_at: at(220),
        ready_at: at(221),
        observed_at: at(222),
        delivered_at: at(225),
        ..miss(&book)
    };
    let original = book.active(car(1)).unwrap().trip.digest();
    let mut earlier = book.clone();
    let failed = book.recover(report, at(225)).unwrap();
    assert!(matches!(
        failed.outcome,
        RecoveryOutcome::Unchanged {
            reason: BookingOutcome::NoItinerary {
                first_gap: Gap::MissedBoarding { cutoff, .. }, ..
            }, ..
        } if cutoff == at(230)
    ));
    assert_eq!(book.active(car(1)).unwrap().trip.digest(), original);
    // One minute earlier passes; equality has no supplied ready-before-close proof.
    let report = MissReport {
        arrived_at: at(219),
        ..report
    };
    assert!(matches!(
        earlier.recover(report, at(225)).unwrap().outcome,
        RecoveryOutcome::Replaced { .. }
    ));
}

#[test]
fn equal_replacement_routes_with_different_delivered_facts_have_distinct_input_cuts() {
    let mut a = fixture(true);
    let mut b = a.clone();
    let report = miss(&a);
    a.recover(report, at(200)).unwrap();
    b.recover(
        MissReport {
            ready_at: at(172),
            ..report
        },
        at(200),
    )
    .unwrap();
    let first = a.active(car(1)).unwrap();
    let second = b.active(car(1)).unwrap();
    assert_eq!(first.trip, second.trip);
    assert_ne!(first.receipt.input, second.receipt.input);
}

#[test]
fn swapped_identity_or_impossible_report_clock_cannot_modify_a_booking() {
    let mut book = fixture(true);
    let report = miss(&book);
    let before = book.utilization().clone();
    let original = book.active(car(1)).unwrap().trip.clone();
    assert_eq!(
        book.recover(
            MissReport {
                shipment: ShipmentId::new_checked(77),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::WrongShipment,
    );
    assert_eq!(
        book.recover(
            MissReport {
                promise: ServicePromiseId(77),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::WrongPromise,
    );
    assert_eq!(
        book.recover(
            MissReport {
                location: YardId::new(99),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::WrongLocation {
            expected: YardId::new(2),
            supplied: YardId::new(99)
        },
    );
    assert_eq!(
        book.recover(
            MissReport {
                ready_at: at(201),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::InvalidChronology,
    );
    assert_eq!(
        book.recover(
            MissReport {
                ready_at: at(165),
                observed_at: at(169),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::MissBeforeCutoff {
            cutoff: at(170),
            observed: at(169)
        },
    );
    assert_eq!(
        book.recover(
            MissReport {
                arrived_at: at(99),
                ..report
            },
            at(200)
        )
        .unwrap_err(),
        RecoveryFault::InvalidChronology,
    );
    assert_eq!(book.active(car(1)).unwrap().trip, original);
    assert_eq!(book.utilization(), &before);
    assert!(book.reports().next().is_none());
    assert_eq!(book.last_built_at(), Some(at(80)));
}

#[test]
fn recovery_clock_cannot_precede_a_later_dispatch_batch() {
    let mut book = fixture(true);
    let report = miss(&book);
    book.dispatch(&[], at(201)).unwrap();
    let before = book.utilization().clone();
    assert_eq!(
        book.recover(report, at(200)).unwrap_err(),
        RecoveryFault::Booking(BookingFault::Backdated {
            previous: at(201),
            supplied: at(200)
        }),
    );
    assert_eq!(book.utilization(), &before);
    assert!(book.reports().next().is_none());
}

#[test]
fn second_recovery_retains_prefixes_from_both_previous_itineraries() {
    let mut book = book(
        vec![
            movement(10, 1, 2, 100, 150, 101),
            movement(20, 2, 3, 180, 240, 202),
            movement(21, 2, 4, 240, 300, 202),
            movement(30, 4, 3, 330, 390, 202),
            movement(31, 4, 3, 390, 450, 202),
        ],
        vec![
            transfer(1, 202),
            transfer(2, 202),
            Transfer {
                inbound: 2,
                handoff: None,
                ..transfer(3, 202)
            },
            Transfer {
                inbound: 2,
                handoff: None,
                ..transfer(4, 202)
            },
        ],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let first = miss(&book);
    book.recover(first, at(200)).unwrap();
    assert_eq!(book.active(car(1)).unwrap().trip.planned_delivery, at(390));
    let second = MissReport {
        id: Digest::hash(b"miss at the next yard"),
        replaces: book.active(car(1)).unwrap().trip.digest(),
        location: YardId::new(4),
        arrived_at: at(315),
        ready_at: at(321),
        observed_at: at(325),
        delivered_at: at(350),
        ..first
    };
    let result = book.recover(second, at(350)).unwrap();
    assert!(matches!(
        result.outcome,
        RecoveryOutcome::Replaced {
            opening_transfer: Some(3),
            ..
        }
    ));
    let active = &book.active(car(1)).unwrap().trip;
    assert_eq!(active.revision, 2);
    assert_eq!(active.planned_delivery, at(450));
    assert_eq!(active.promise, first.promise);
    assert_eq!(book.history(car(1)).unwrap().len(), 2);
    for symbol in [10, 21, 31] {
        assert_eq!(
            used(&book, symbol),
            1,
            "retained or replacement run {symbol}"
        );
    }
    for symbol in [20, 30] {
        assert_eq!(used(&book, symbol), 0, "replaced suffix run {symbol}");
    }
}

#[test]
fn repeated_capacity_denial_retains_its_original_owners_after_another_car_changes_trains() {
    let mut book = book(
        vec![
            movement(10, 1, 2, 100, 150, 101),
            movement(20, 2, 3, 180, 240, 202),
            movement(21, 2, 3, 240, 300, 202),
            movement(22, 2, 3, 280, 340, 202),
        ],
        // The inbound has a handoff to 20 and 21. Car 2 originates at the
        // junction, so it can board 22 without an inbound transfer.
        vec![transfer(1, 202), transfer(2, 202)],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    book.dispatch(&[request(2, 2, 3, 171, 0)], at(171)).unwrap();
    let first_miss = miss(&book);
    let denied = book.recover(first_miss, at(200)).unwrap();
    let frozen = denied.blocked_space.unwrap();
    assert_eq!(frozen.section.run.service.get(), 21);
    assert_eq!(frozen.usage.booked, 1);
    assert_eq!(
        frozen.owners,
        [SectionOwner {
            car: car(2),
            active_itinerary: true,
            traversed_prefix: false
        }]
    );

    let holder = &book.active(car(2)).unwrap().trip;
    let second_miss = MissReport {
        id: Digest::hash(b"holder missed its own original departure"),
        car: car(2),
        shipment: holder.shipment,
        promise: holder.promise,
        replaces: holder.digest(),
        missed_leg: 0,
        location: YardId::new(2),
        arrived_at: at(230),
        ready_at: at(231),
        observed_at: at(235),
        delivered_at: at(240),
    };
    let revised = book.recover(second_miss, at(240)).unwrap();
    assert!(matches!(revised.outcome, RecoveryOutcome::Replaced { .. }));
    assert!(
        book.section_ownership(frozen.section)
            .unwrap()
            .owners
            .is_empty()
    );
    let repeated = book.recover(first_miss, at(241)).unwrap();
    assert!(repeated.repeated);
    assert_eq!(repeated.blocked_space, Some(frozen));
}

#![cfg(test)]

use super::{BillingFault, Book, ChargeRevision, DeliveryEvidence};
use crate::{
    pricing::{ChargeCode, RateCard},
    quote::{Lane, Rfq, Terms},
    shipment::{Book as Shipments, CarRequest, ShipmentRecord},
};
use frr_core::{
    Digest,
    key::{
        EntityKey, EntityKindRegistry, EventKey, PartyId, Phase, RailroadId, RfqId, ShipperSiteId,
    },
    time::{Tick, TickInterval},
};
use std::collections::BTreeSet;

fn entity(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn event(at: i64, oseq: u64) -> EventKey {
    let desk = entity(6, 1);
    EventKey {
        t: Tick::new(at),
        round: 0,
        phase: Phase::Decision,
        target: desk,
        origin: desk,
        oseq,
    }
}

fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}

fn card() -> RateCard {
    serde_json::from_value(serde_json::json!({
        "linehaul": {"basis": "per_car", "cents": 1000},
        "fuel": {
            "applicability": "exempt",
            "weekly_mills": [3100, 3100],
            "strike_mills": 3000,
            "step_mills": 100,
            "basis": {"kind": "per_mile", "miles": 10, "cents_per_step": 2}
        },
        "accessorials": [{"kind": "switching", "units": 2, "cents_per_unit": 100}],
        "demurrage": {
            "serving_class": "class_iii",
            "notice_ms": 0,
            "free_hours": 1,
            "first_days": 1,
            "first_cents": 100,
            "later_cents": 200
        }
    }))
    .unwrap()
}

fn shipment(card: &RateCard, count: u16, seq: u64) -> ShipmentRecord {
    shipment_with_ask(card, count, count, seq)
}

fn shipment_with_ask(card: &RateCard, offered: u16, count: u16, seq: u64) -> ShipmentRecord {
    let mut book = Shipments::new(RailroadId::new_checked(3));
    let lane = Lane {
        site: ShipperSiteId::new_checked(7),
        origin: 1,
        destination: 2,
        car_type: 5,
    };
    let rfq = Rfq {
        id: RfqId::new_checked(8),
        shipper: PartyId::new_checked(99),
        lane,
        cars: offered,
        delivered_ms: Tick::new(1),
        reply_by_ms: Tick::new(4),
    };
    let quote = book
        .release_sim(
            rfq,
            Terms {
                valid: window(2, 10),
                order_window: window(3, 20),
                service_window: window(20, 60),
            },
            card,
            Tick::new(2),
        )
        .unwrap();
    book.accept(quote.id, rfq.shipper, Tick::new(3), count)
        .unwrap();
    book.order(
        rfq.shipper,
        CarRequest {
            id: 9,
            quote: quote.id,
            lane,
            count,
            window: window(20, 50),
        },
        event(5, seq),
    )
    .unwrap()
}

fn evidence(record: ShipmentRecord, car: u64, at: i64, seq: u64) -> DeliveryEvidence {
    DeliveryEvidence {
        shipment: record.order.shipment,
        car: entity(3, car),
        destination: record.quote.rfq.lane.destination,
        occurred_ms: Tick::new(at),
        recorded_by: event(at + 1, seq),
        source: Digest::hash(&seq.to_be_bytes()),
    }
}

#[test]
fn final_delivery_earns_the_frozen_components_once() {
    let card = card();
    let record = shipment(&card, 2, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10), entity(3, 11)]).unwrap();
    assert_eq!(book.active().count(), 0, "an order has earned nothing");
    let first_evidence = evidence(record, 10, 40, 2);
    assert_eq!(
        book.earn(first_evidence, Tick::new(40)),
        Err(BillingFault::FutureEvidence)
    );
    assert_eq!(
        book.history().count(),
        0,
        "future evidence changed the book"
    );
    let first = book.earn(first_evidence, Tick::new(41)).unwrap();
    let amounts: Vec<_> = first
        .charges
        .iter()
        .map(|charge| (charge.line.code, charge.line.amount_cents))
        .collect();
    assert_eq!(
        amounts,
        vec![(ChargeCode::Linehaul, 1000), (ChargeCode::Fuel, 20),],
        "delivery earns only carriage; handling and detention need their own facts"
    );
    assert_eq!(first.total_cents, 1020);
    assert_eq!(record.quote.per_car_cents, 1220);
    assert!(first.charges.iter().all(|charge| {
        charge.shipment == record.order.shipment
            && charge.carrier == record.quote.carrier
            && charge.payer == record.quote.rfq.shipper
            && charge.quote == record.quote.id
            && charge.instrument == record.quote.instrument
            && charge.revision == 0
            && charge.supersedes.is_none()
    }));
    let second = book
        .earn(evidence(record, 11, 43, 3), Tick::new(44))
        .unwrap();
    assert_eq!(second.total_cents, 1020);
    assert_eq!(book.active_total_cents(), 2040);
    assert_eq!(book.earn(first_evidence, Tick::new(100)), Ok(first));
    assert_eq!(
        book.history().count(),
        4,
        "lost acknowledgements do not rebill"
    );
    assert_eq!(book.active_total_cents(), 2040);
}

#[test]
fn wrong_scope_or_chronology_never_creates_a_partial_bill() {
    let card = card();
    let record = shipment(&card, 1, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    let good = evidence(record, 10, 40, 2);
    let invalid = [
        (
            DeliveryEvidence {
                shipment: frr_core::key::ShipmentId::new_checked(0),
                ..good
            },
            BillingFault::WrongShipment,
        ),
        (
            DeliveryEvidence {
                destination: 3,
                ..good
            },
            BillingFault::WrongDestination,
        ),
        (
            DeliveryEvidence {
                car: entity(3, 11),
                ..good
            },
            BillingFault::UnassignedCar(entity(3, 11)),
        ),
        (
            DeliveryEvidence {
                occurred_ms: Tick::new(4),
                ..good
            },
            BillingFault::InvalidChronology,
        ),
        (
            DeliveryEvidence {
                occurred_ms: Tick::new(42),
                ..good
            },
            BillingFault::InvalidChronology,
        ),
        (
            DeliveryEvidence {
                recorded_by: event(4, 2),
                ..good
            },
            BillingFault::InvalidChronology,
        ),
        (
            DeliveryEvidence {
                occurred_ms: record.ack.committed_by.t,
                recorded_by: record.ack.committed_by,
                ..good
            },
            BillingFault::InvalidChronology,
        ),
        (
            DeliveryEvidence {
                recorded_by: event(41, record.ack.committed_by.oseq),
                ..good
            },
            BillingFault::EvidenceConflict,
        ),
    ];
    for (candidate, fault) in invalid {
        assert_eq!(book.earn(candidate, Tick::new(50)), Err(fault));
        assert_eq!(book.active_total_cents(), 0);
        assert_eq!(book.history().count(), 0);
    }
    let late = evidence(record, 10, 200, 3);
    book.earn(late, Tick::new(201)).unwrap();
    assert_eq!(
        book.active_total_cents(),
        1020,
        "late actual delivery remains billable after the promised window"
    );
}

#[test]
fn assigned_roster_and_rate_card_cannot_expand_the_order() {
    let card = card();
    let record = shipment(&card, 2, 1);
    assert_eq!(
        Book::new(
            record,
            &card,
            &[entity(3, 10), entity(3, 11), entity(3, 12)]
        )
        .err(),
        Some(BillingFault::QuantityExceeded {
            ordered: 2,
            assigned: 3
        })
    );
    assert_eq!(
        Book::new(record, &card, &[entity(3, 10), entity(3, 10)]).err(),
        Some(BillingFault::DuplicateCar(entity(3, 10)))
    );
    assert_eq!(
        Book::new(record, &card, &[entity(2, 10)]).err(),
        Some(BillingFault::NotACar(entity(2, 10)))
    );
    let mut changed_card = card.clone();
    changed_card.linehaul = Some(crate::pricing::RateBasis::PerCar { cents: 1001 });
    assert_eq!(
        Book::new(record, &changed_card, &[entity(3, 10)]).err(),
        Some(BillingFault::InstrumentMismatch)
    );
    let mut changed_record = record;
    changed_record.order.shipment = frr_core::key::ShipmentId::new_checked(0);
    assert_eq!(
        Book::new(changed_record, &card, &[entity(3, 10)]).err(),
        Some(BillingFault::InvalidShipment)
    );
    changed_record = record;
    changed_record.quote.per_car_cents += 1;
    assert_eq!(
        Book::new(changed_record, &card, &[entity(3, 10)]).err(),
        Some(BillingFault::InvalidShipment),
        "editing the copied quote must not silently change the bill"
    );
    let mut partial = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    partial
        .earn(evidence(record, 10, 40, 2), Tick::new(41))
        .unwrap();
    assert_eq!(
        partial.earn(evidence(record, 11, 40, 3), Tick::new(41)),
        Err(BillingFault::UnassignedCar(entity(3, 11)))
    );
    assert_eq!(partial.active_total_cents(), 1020);
}

#[test]
fn acknowledgement_binds_quantity_windows_payer_and_origin() {
    let card = card();
    let record = shipment_with_ask(&card, 4, 2, 1);
    let assigned = [entity(3, 10), entity(3, 11)];
    let mut changed = record;
    changed.order.count = 3;
    assert_eq!(
        Book::new(changed, &card, &assigned).err(),
        Some(BillingFault::InvalidShipment),
        "an uncommitted share of the RFQ cannot expand the acknowledged order"
    );
    changed = record;
    changed.order.suitability = Some(frr_plan::schema::SuitabilityRulesRef(Digest::hash(
        b"unacknowledged",
    )));
    assert_eq!(
        Book::new(changed, &card, &assigned).err(),
        Some(BillingFault::InvalidShipment)
    );
    for window in [window(21, 50), window(20, 55)] {
        changed = record;
        changed.order.window = (window.start, window.end);
        assert_eq!(
            Book::new(changed, &card, &assigned).err(),
            Some(BillingFault::InvalidShipment),
            "the actual request window remains bound to its acknowledgement"
        );
    }
    let q = record.quote;
    changed = record;
    changed.quote = crate::quote::Quote::issue(
        q.carrier,
        Rfq {
            shipper: PartyId::new_checked(100),
            ..q.rfq
        },
        q.terms,
        q.instrument,
        q.per_car_cents,
        q.released_ms,
    )
    .unwrap();
    assert_eq!(
        Book::new(changed, &card, &assigned).err(),
        Some(BillingFault::InvalidShipment),
        "a valid different quote cannot substitute another payer on an old order"
    );
    changed = record;
    changed.ack.committed_by.oseq += 1;
    assert_eq!(
        Book::new(changed, &card, &assigned).err(),
        Some(BillingFault::InvalidShipment),
        "shipment identity remains bound to the original acknowledgment event"
    );
    changed = record;
    changed.ack.request += 1;
    assert_eq!(
        Book::new(changed, &card, &assigned).err(),
        Some(BillingFault::InvalidShipment)
    );
    assert!(Book::new(record, &card, &assigned).is_ok());
}

#[test]
fn changed_delivery_requires_an_explicit_complete_revision() {
    let card = card();
    let record = shipment(&card, 1, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    let original = evidence(record, 10, 40, 2);
    let correction = DeliveryEvidence {
        occurred_ms: Tick::new(39),
        recorded_by: event(50, 3),
        source: Digest::hash(b"corrected delivery evidence"),
        ..original
    };
    assert_eq!(
        book.correct(&[], correction, Tick::new(50)),
        Err(BillingFault::MissingOriginal)
    );
    let first = book.earn(original, Tick::new(41)).unwrap();
    assert_eq!(
        book.earn(correction, Tick::new(50)),
        Err(BillingFault::CorrectionRequired)
    );
    let references = first.references();
    for expected in [
        references[..1].to_vec(),
        vec![references[0]; references.len()],
        vec![
            references[0],
            ChargeRevision {
                charge: frr_core::key::ChargeId::new_checked(0),
                revision: 0,
            },
        ],
    ] {
        assert_eq!(
            book.correct(&expected, correction, Tick::new(50)),
            Err(BillingFault::IncompleteRevision)
        );
        assert_eq!(book.history().count(), 2, "failed bundle partly committed");
    }
    let mut reversed = references.clone();
    reversed.reverse();
    let fixed = book.correct(&reversed, correction, Tick::new(50)).unwrap();
    assert_eq!(fixed.revision, 1);
    for (old, new) in first.charges.iter().zip(&fixed.charges) {
        assert_eq!(
            old.charge, new.charge,
            "evidence correction re-keyed the charge"
        );
        assert_eq!(
            old.line, new.line,
            "evidence revision repriced frozen terms"
        );
        assert_eq!(new.supersedes, Some(old.reference()));
    }
    assert_eq!(book.active_total_cents(), 1020);
    assert_eq!(book.history().count(), 4);
    assert!(book.active().all(|charge| charge.revision == 1));
}

#[test]
fn retries_and_stale_corrections_never_reactivate_old_liabilities() {
    let card = card();
    let record = shipment(&card, 1, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    let original = evidence(record, 10, 40, 2);
    let first = book.earn(original, Tick::new(41)).unwrap();
    let split = DeliveryEvidence {
        recorded_by: event(50, 3),
        source: Digest::hash(b"same actual journey, two supporting legs"),
        ..original
    };
    let second = book
        .correct(&first.references(), split, Tick::new(50))
        .unwrap();
    let amended = DeliveryEvidence {
        occurred_ms: Tick::new(39),
        recorded_by: event(60, 4),
        source: Digest::hash(b"corrected two-leg actual journey"),
        ..split
    };
    let third = book
        .correct(&second.references(), amended, Tick::new(60))
        .unwrap();
    assert_eq!(book.earn(original, Tick::new(70)), Ok(first.clone()));
    assert_eq!(
        book.correct(&first.references(), split, Tick::new(70)),
        Ok(second)
    );
    assert_eq!(
        book.correct(&first.references(), amended, Tick::new(70)),
        Err(BillingFault::StaleRevision)
    );
    assert_eq!(
        book.correct(&third.references(), amended, Tick::new(70)),
        Err(BillingFault::UnchangedEvidence)
    );
    assert_eq!(book.history().count(), 6);
    assert!(book.active().all(|charge| charge.revision == 2));
    assert_eq!(book.active_total_cents(), 1020);
    let ids: BTreeSet<_> = book.history().map(|charge| charge.charge).collect();
    assert_eq!(
        ids.len(),
        2,
        "legs and evidence revisions created fresh originals"
    );
}

#[test]
fn one_evidence_event_cannot_be_rewritten_or_moved_backwards() {
    let card = card();
    let record = shipment(&card, 1, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    let original = evidence(record, 10, 40, 2);
    let first = book.earn(original, Tick::new(41)).unwrap();
    let conflicting = DeliveryEvidence {
        source: Digest::hash(b"changed payload under the same committed event"),
        ..original
    };
    assert_eq!(
        book.earn(conflicting, Tick::new(50)),
        Err(BillingFault::EvidenceConflict)
    );
    assert_eq!(
        book.correct(&first.references(), conflicting, Tick::new(50)),
        Err(BillingFault::EvidenceConflict)
    );
    let moved_event = DeliveryEvidence {
        recorded_by: event(50, original.recorded_by.oseq),
        ..conflicting
    };
    assert_eq!(
        book.correct(&first.references(), moved_event, Tick::new(50)),
        Err(BillingFault::EvidenceConflict),
        "a changed timestamp cannot reuse a committed origin sequence"
    );
    let old_event = DeliveryEvidence {
        recorded_by: event(40, 3),
        ..conflicting
    };
    assert_eq!(
        book.correct(&first.references(), old_event, Tick::new(50)),
        Err(BillingFault::InvalidChronology)
    );
    assert_eq!(book.history().count(), 2);
    assert_eq!(book.active_total_cents(), 1020);
}

#[test]
fn one_origin_sequence_has_one_envelope_across_all_cars() {
    let card = card();
    let record = shipment(&card, 2, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10), entity(3, 11)]).unwrap();
    let first = evidence(record, 10, 40, 2);
    book.earn(first, Tick::new(41)).unwrap();
    assert_eq!(
        book.earn(evidence(record, 11, 50, 2), Tick::new(51)),
        Err(BillingFault::EvidenceConflict),
        "another car cannot move a committed event to a different timestamp"
    );
    assert_eq!(book.history().count(), 2);
    let second = DeliveryEvidence {
        car: entity(3, 11),
        ..first
    };
    book.earn(second, Tick::new(51)).unwrap();
    assert_eq!(
        book.active_total_cents(),
        2040,
        "one unchanged train-completion event can support several cars"
    );
    assert_eq!(book.history().count(), 4);
    assert_eq!(
        book.earn(
            DeliveryEvidence {
                source: Digest::hash(b"changed second-car payload"),
                ..second
            },
            Tick::new(51)
        ),
        Err(BillingFault::EvidenceConflict)
    );
    assert_eq!(book.active_total_cents(), 2040);
}

#[test]
fn billing_is_deterministic_under_roster_and_delivery_order() {
    let card = card();
    let record = shipment(&card, 2, 1);
    let run = |reverse: bool| {
        let mut cars = vec![entity(3, 10), entity(3, 11)];
        let mut delivered = vec![evidence(record, 10, 40, 2), evidence(record, 11, 41, 3)];
        if reverse {
            cars.reverse();
            delivered.reverse();
        }
        let mut book = Book::new(record, &card, &cars).unwrap();
        for event in delivered {
            book.earn(event, Tick::new(50)).unwrap();
        }
        serde_json::to_vec(&book.active().collect::<Vec<_>>()).unwrap()
    };
    assert_eq!(run(false), run(true));
    let other = shipment(&card, 2, 2);
    let mut left = Book::new(record, &card, &[entity(3, 10)]).unwrap();
    let mut right = Book::new(other, &card, &[entity(3, 10)]).unwrap();
    left.earn(evidence(record, 10, 40, 3), Tick::new(50))
        .unwrap();
    right
        .earn(evidence(other, 10, 40, 4), Tick::new(50))
        .unwrap();
    let ids: BTreeSet<_> = left.active().map(|charge| charge.charge).collect();
    assert!(
        right.active().all(|charge| !ids.contains(&charge.charge)),
        "different acknowledged shipments shared a charge identity"
    );
}

#[test]
fn bill_totals_widen_before_combining_multiple_cars() {
    let card: RateCard = serde_json::from_value(serde_json::json!({
        "linehaul": {"basis": "per_car", "cents": u64::MAX}
    }))
    .unwrap();
    let record = shipment(&card, 2, 1);
    let mut book = Book::new(record, &card, &[entity(3, 10), entity(3, 11)]).unwrap();
    for car in [10, 11] {
        book.earn(evidence(record, car, 40, car), Tick::new(41))
            .unwrap();
    }
    assert_eq!(book.active_total_cents(), u128::from(u64::MAX) * 2);
}

#[test]
fn charge_ids_match_invoice_without_earning_unperformed_services() {
    use crate::{
        billing::{CompletedWork, Delivery, Detention, invoice},
        pricing::{GapReason, Service},
    };

    let card = card();
    let record = shipment(&card, 1, 1);
    let actual = evidence(record, 10, 40, 2);
    let mut book = Book::new(record, &card, &[actual.car]).unwrap();
    let earned = book.earn(actual, Tick::new(41)).unwrap();
    let delivery = Delivery {
        shipment: record.order.shipment,
        car: actual.car.serial(),
        revision: 0,
        itinerary: Digest::hash(b"committed through itinerary"),
        arrival: EventKey {
            t: actual.occurred_ms,
            phase: Phase::Movement,
            ..actual.recorded_by
        },
    };
    let base = invoice(&record, &card, delivery, &[], None, Tick::new(41)).unwrap();
    let from_book: Vec<_> = earned
        .charges
        .iter()
        .map(|charge| (charge.charge, charge.line))
        .collect();
    let from_invoice: Vec<_> = base
        .charges
        .iter()
        .map(|charge| (charge.charge, charge.line))
        .collect();
    assert_eq!(
        from_book, from_invoice,
        "both APIs must use the same serial-based base charge identities"
    );
    assert_eq!(earned.total_cents, 1020);
    assert_eq!(record.quote.per_car_cents, 1220);
    assert_eq!(base.charges.len(), 2);
    assert!(base.gaps.iter().any(|gap| {
        gap.code == ChargeCode::Switching && gap.reason == GapReason::MissingHandlingUnits
    }));

    let work = [CompletedWork {
        kind: Service::Switching,
        units: 2,
        at_ms: Tick::new(45),
    }];
    let future_work = invoice(&record, &card, delivery, &work, None, Tick::new(44)).unwrap();
    assert_eq!(future_work.charges, base.charges);
    let performed = invoice(&record, &card, delivery, &work, None, Tick::new(45)).unwrap();
    assert_eq!(performed.charges.len(), 3);
    assert!(performed.charges.iter().any(|charge| {
        charge.line.code == ChargeCode::Switching
            && charge.line.amount_cents == 200
            && charge.earned_ms == Tick::new(45)
    }));

    let detention = Some(Detention {
        placed_ms: Tick::new(50),
        released_ms: Tick::new(3_600_051),
    });
    let before_release = invoice(
        &record,
        &card,
        delivery,
        &work,
        detention,
        Tick::new(3_600_050),
    )
    .unwrap();
    assert_eq!(before_release.charges, performed.charges);
    let released = invoice(
        &record,
        &card,
        delivery,
        &work,
        detention,
        Tick::new(3_600_051),
    )
    .unwrap();
    assert_eq!(released.charges.len(), 4);
    assert!(released.charges.iter().any(|charge| {
        charge.line.code == ChargeCode::Demurrage && charge.line.amount_cents == 100
    }));
    assert_eq!(book.active_total_cents(), 1020);
    assert_eq!(book.active().count(), 2);
    assert!(
        book.active()
            .all(|charge| { matches!(charge.line.code, ChargeCode::Linehaul | ChargeCode::Fuel) })
    );
}

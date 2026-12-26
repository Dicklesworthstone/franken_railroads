#![cfg(test)]

use super::{
    AssignedCar, InstructionBook, InstructionFault, LoadingEvidence, ShippingInstructions,
};
use crate::{
    pricing::RateCard,
    quote::{Lane, Rfq, Terms},
    shipment::{Book, CarRequest, ShipmentRecord},
};
use frr_core::{
    Digest,
    key::{
        EntityKey, EntityKindRegistry, EventKey, PartyId, Phase, RailroadId, RfqId, ShipmentId,
        ShipperSiteId, YardId,
    },
    time::{Tick, TickInterval},
};
use frr_plan::schema::ServicePromiseId;

fn entity(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn event(at: i64, sequence: u64) -> EventKey {
    let desk = entity(6, 1);
    EventKey {
        t: Tick::new(at),
        round: 0,
        phase: Phase::Decision,
        origin: desk,
        target: desk,
        oseq: sequence,
    }
}

fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}

fn shipment(count: u16) -> ShipmentRecord {
    shipment_from(count, 20)
}

fn shipment_from(count: u16, start: i64) -> ShipmentRecord {
    let card: RateCard = serde_json::from_value(serde_json::json!({
        "linehaul": {"basis": "per_car", "cents": 1000}
    }))
    .unwrap();
    let mut book = Book::new(RailroadId::new_checked(3));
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
        cars: count,
        delivered_ms: Tick::new(1),
        reply_by_ms: Tick::new(4),
    };
    let quote = book
        .release_sim(
            rfq,
            Terms {
                valid: window(2, 10),
                order_window: window(3, 20),
                service_window: window(start, 60),
            },
            &card,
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
            window: window(start, 50),
        },
        event(5, 1),
    )
    .unwrap()
}

fn assignment(car: u64) -> AssignedCar {
    AssignedCar {
        car: entity(3, car),
        planned_supply_ms: Tick::new(20),
    }
}

fn instructions(record: ShipmentRecord, car: u64) -> ShippingInstructions {
    ShippingInstructions {
        shipment: record.order.shipment,
        order: record.ack.order,
        car: entity(3, car),
        destination: record.quote.rfq.lane.destination,
        payer: record.quote.rfq.shipper,
        load_kg: 90_000,
    }
}

fn evidence(record: ShipmentRecord, car: u64, sequence: u64) -> LoadingEvidence {
    LoadingEvidence {
        shipment: record.order.shipment,
        order: record.ack.order,
        car: entity(3, car),
        site: record.order.site,
        origin: record.quote.rfq.lane.origin,
        placed_ms: Tick::new(20),
        completed_ms: Tick::new(25),
        load_kg: 90_000,
        recorded_by: EventKey {
            phase: Phase::Observe,
            ..event(26, sequence)
        },
        source: Digest::hash(&sequence.to_be_bytes()),
    }
}

#[test]
fn supplied_loaded_car_produces_a_canonical_dispatch_release() {
    let record = shipment(3);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(record, &[assignment(11), assignment(10)]).unwrap();
    assert_eq!(book.loaded().len(), 0, "planned supply is not a release");
    assert!(book.get(entity(3, 10)).is_none());
    let loading = evidence(record, 10, 2);
    let first = book
        .instruct(
            party,
            instructions(record, 10),
            loading,
            event(27, 3),
            Tick::new(27),
        )
        .unwrap();
    let release = first.released(ServicePromiseId(41));
    assert_eq!(release.car, entity(3, 10));
    assert_eq!(release.shipment, record.order.shipment);
    assert_eq!(release.origin, YardId::new(1));
    assert_eq!(release.destination, YardId::new(2));
    assert_eq!(release.ready, Tick::new(25));
    assert_eq!(release.promise, ServicePromiseId(41));
    assert_eq!(first.shipment(), record.order.shipment);
    assert_eq!(first.order(), record.ack.order);
    assert_eq!(first.origin(), 1);
    assert_eq!(first.destination(), 2);
    assert_eq!(first.payer(), party);
    assert_eq!(first.load_kg(), 90_000);
    assert_eq!(first.ready_ms(), Tick::new(25));
    assert_eq!(first.released_ms(), Tick::new(27));
    assert_eq!(first.instructions_by(), event(27, 3));
    assert_eq!(first.loading(), loading);
    assert_eq!(book.get(first.car()), Some(&first));

    let second = book
        .instruct(
            party,
            instructions(record, 11),
            evidence(record, 11, 4),
            event(27, 5),
            Tick::new(27),
        )
        .unwrap();
    assert_eq!(
        book.loaded().copied().collect::<Vec<_>>(),
        vec![first, second]
    );
    let encoded = serde_json::to_value(first).unwrap();
    assert_eq!(
        encoded["identity"],
        serde_json::to_value(first.identity()).unwrap()
    );
    assert_eq!(encoded["loading"]["completed_ms"], 25);
    assert_eq!(
        book.loaded().len(),
        2,
        "partial supply cannot add the third ordered car"
    );
}

#[test]
fn lost_acknowledgement_retries_preserve_the_first_release_and_identity() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let first = book
        .instruct(party, instruction, loading, event(27, 3), Tick::new(27))
        .unwrap();
    for retry in [event(27, 3), event(28, 4), event(70, 5)] {
        assert_eq!(
            book.instruct(party, instruction, loading, retry, retry.t),
            Ok(first),
            "a retry after offer/order expiry must replay its original release"
        );
    }
    assert_eq!(book.loaded().len(), 1);
    assert_eq!(first.released_ms(), Tick::new(27));
    let mut replay = InstructionBook::new(record, &[assignment(10)]).unwrap();
    assert_eq!(
        replay.instruct(party, instruction, loading, event(27, 3), Tick::new(27)),
        Ok(first),
        "replaying the originating events changes no identity"
    );
    assert_eq!(
        book.instruct(party, instruction, loading, event(26, 6), Tick::new(26)),
        Err(InstructionFault::InvalidChronology)
    );
    assert_eq!(
        book.instruct(party, instruction, loading, event(28, 3), Tick::new(28)),
        Err(InstructionFault::EventConflict),
        "an origin sequence cannot acquire a different timestamp"
    );
}

#[test]
fn first_instructions_freeze_destination_payer_lading_and_loading_source() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let first = book
        .instruct(party, instruction, loading, event(27, 3), Tick::new(27))
        .unwrap();
    let changes = [
        (
            ShippingInstructions {
                destination: 3,
                ..instruction
            },
            loading,
        ),
        (
            ShippingInstructions {
                payer: PartyId::new_checked(98),
                ..instruction
            },
            loading,
        ),
        (
            ShippingInstructions {
                load_kg: 80_000,
                ..instruction
            },
            loading,
        ),
        (
            instruction,
            LoadingEvidence {
                source: Digest::hash(b"different actual source"),
                ..loading
            },
        ),
        (
            instruction,
            LoadingEvidence {
                completed_ms: Tick::new(24),
                ..loading
            },
        ),
    ];
    for (changed, fact) in changes {
        assert_eq!(
            book.instruct(party, changed, fact, event(28, 4), Tick::new(28)),
            Err(InstructionFault::InstructionConflict),
            "an amendment cannot silently replace an accepted instruction"
        );
        assert_eq!(book.get(first.car()), Some(&first));
    }
    assert_eq!(
        book.instruct(party, instruction, loading, event(28, 4), Tick::new(28)),
        Ok(first),
        "refused amendments must not consume the retry event"
    );
}

#[test]
fn constructor_rejects_forged_shipment_authority_and_acknowledgements() {
    let record = shipment(2);
    let mut changed = Vec::new();
    let mut row = record;
    row.order.count = 1;
    changed.push(row);
    let mut row = record;
    row.ack.shipment = ShipmentId::new_checked(1);
    changed.push(row);
    let mut row = record;
    row.order.id.0 = Digest::hash(b"different order");
    changed.push(row);
    let mut row = record;
    row.quote.instrument = Digest::hash(b"different rate");
    changed.push(row);
    let mut row = record;
    row.quote.rfq.shipper = PartyId::new_checked(98);
    changed.push(row);
    let mut row = record;
    row.ack.committed_by.oseq = 9;
    changed.push(row);
    let mut row = record;
    row.order.suitability = Some(frr_plan::schema::SuitabilityRulesRef(Digest::hash(
        b"changed rules",
    )));
    changed.push(row);
    let mut row = record;
    row.order.window = (Tick::new(20), Tick::new(61));
    changed.push(row);
    for forged in changed {
        assert_eq!(
            InstructionBook::new(forged, &[assignment(10)]).unwrap_err(),
            InstructionFault::InvalidShipment,
            "public record fields cannot change canonical authority or quantity"
        );
    }
}

#[test]
fn immutable_assignments_conserve_quantity_and_exact_car_identity() {
    let record = shipment(2);
    assert_eq!(
        InstructionBook::new(record, &[assignment(10), assignment(11), assignment(12)])
            .unwrap_err(),
        InstructionFault::QuantityExceeded {
            ordered: 2,
            assigned: 3
        }
    );
    assert_eq!(
        InstructionBook::new(record, &[assignment(10), assignment(10)]).unwrap_err(),
        InstructionFault::DuplicateCar(entity(3, 10))
    );
    let wrong = AssignedCar {
        car: entity(2, 10),
        ..assignment(10)
    };
    assert_eq!(
        InstructionBook::new(record, &[wrong]).unwrap_err(),
        InstructionFault::NotACar(wrong.car)
    );
    for at in [4, 19, 50] {
        assert_eq!(
            InstructionBook::new(
                record,
                &[AssignedCar {
                    planned_supply_ms: Tick::new(at),
                    ..assignment(10)
                }]
            )
            .unwrap_err(),
            InstructionFault::SupplyOutsideWindow(entity(3, 10))
        );
    }
    let mut empty = InstructionBook::new(record, &[]).unwrap();
    assert_eq!(
        empty.instruct(
            record.quote.rfq.shipper,
            instructions(record, 10),
            evidence(record, 10, 2),
            event(27, 3),
            Tick::new(27)
        ),
        Err(InstructionFault::UnassignedCar(entity(3, 10))),
        "unfilled orders cannot manufacture a loaded release"
    );
    assert_eq!(empty.loaded().len(), 0);
}

#[test]
fn wrong_sender_order_car_site_destination_payer_or_weight_never_releases() {
    let record = shipment(2);
    let party = record.quote.rfq.shipper;
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let mut suffix = *record.ack.order.as_bytes();
    suffix[31] ^= 1;
    let other_order = Digest::from_bytes(suffix);
    let cases = [
        (
            PartyId::new_checked(98),
            instruction,
            loading,
            InstructionFault::NoAuthority,
        ),
        (
            party,
            ShippingInstructions {
                shipment: ShipmentId::new_checked(1),
                ..instruction
            },
            loading,
            InstructionFault::WrongShipment,
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                shipment: ShipmentId::new_checked(1),
                ..loading
            },
            InstructionFault::WrongShipment,
        ),
        (
            party,
            ShippingInstructions {
                order: other_order,
                ..instruction
            },
            loading,
            InstructionFault::WrongOrder,
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                order: other_order,
                ..loading
            },
            InstructionFault::WrongOrder,
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                car: entity(3, 11),
                ..loading
            },
            InstructionFault::WrongCar,
        ),
        (
            party,
            instructions(record, 12),
            evidence(record, 12, 2),
            InstructionFault::UnassignedCar(entity(3, 12)),
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                site: ShipperSiteId::new_checked(8),
                ..loading
            },
            InstructionFault::WrongSite,
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                origin: 3,
                ..loading
            },
            InstructionFault::WrongOrigin,
        ),
        (
            party,
            ShippingInstructions {
                destination: 3,
                ..instruction
            },
            loading,
            InstructionFault::WrongDestination,
        ),
        (
            party,
            ShippingInstructions {
                payer: PartyId::new_checked(98),
                ..instruction
            },
            loading,
            InstructionFault::WrongPayer,
        ),
        (
            party,
            ShippingInstructions {
                load_kg: 0,
                ..instruction
            },
            loading,
            InstructionFault::InvalidWeight,
        ),
        (
            party,
            instruction,
            LoadingEvidence {
                load_kg: 0,
                ..loading
            },
            InstructionFault::InvalidWeight,
        ),
        (
            party,
            ShippingInstructions {
                load_kg: 80_000,
                ..instruction
            },
            loading,
            InstructionFault::WeightMismatch,
        ),
    ];
    let mut book = InstructionBook::new(record, &[assignment(10), assignment(11)]).unwrap();
    for (sender, proposed, fact, expected) in cases {
        assert_eq!(
            book.instruct(sender, proposed, fact, event(27, 3), Tick::new(27)),
            Err(expected)
        );
        assert_eq!(
            book.loaded().len(),
            0,
            "a refused scope check changed the book"
        );
    }
    book.instruct(party, instruction, loading, event(27, 3), Tick::new(27))
        .unwrap();
}

#[test]
fn actual_loading_and_delivered_evidence_must_causally_precede_release() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let cases = [
        (
            LoadingEvidence {
                placed_ms: Tick::new(19),
                ..loading
            },
            event(27, 3),
            Tick::new(27),
            InstructionFault::InvalidChronology,
        ),
        (
            LoadingEvidence {
                completed_ms: Tick::new(19),
                ..loading
            },
            event(27, 3),
            Tick::new(27),
            InstructionFault::InvalidChronology,
        ),
        (
            LoadingEvidence {
                recorded_by: event(24, 2),
                ..loading
            },
            event(27, 3),
            Tick::new(27),
            InstructionFault::InvalidChronology,
        ),
        (
            loading,
            event(25, 3),
            Tick::new(27),
            InstructionFault::InvalidChronology,
        ),
        (
            loading,
            event(26, 3),
            Tick::new(27),
            InstructionFault::InvalidChronology,
        ),
        (
            loading,
            event(27, 3),
            Tick::new(26),
            InstructionFault::FutureEvidence,
        ),
        (
            LoadingEvidence {
                recorded_by: event(28, 2),
                ..loading
            },
            event(27, 3),
            Tick::new(27),
            InstructionFault::FutureEvidence,
        ),
        (
            loading,
            EventKey {
                phase: Phase::Observe,
                ..event(27, 3)
            },
            Tick::new(27),
            InstructionFault::InvalidPhase,
        ),
    ];
    let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
    for (fact, at, horizon, expected) in cases {
        assert_eq!(
            book.instruct(party, instruction, fact, at, horizon),
            Err(expected)
        );
        assert_eq!(
            book.loaded().len(),
            0,
            "future or causally later evidence released a car"
        );
    }
    book.instruct(party, instruction, loading, event(27, 3), Tick::new(27))
        .unwrap();
}

#[test]
fn a_missing_loading_source_cannot_be_replaced_by_the_supply_plan() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
    assert_eq!(
        book.instruct(
            party,
            instruction,
            LoadingEvidence {
                source: Digest::from_bytes([0; 32]),
                ..loading
            },
            event(27, 3),
            Tick::new(27),
        ),
        Err(InstructionFault::MissingEvidence),
        "an assigned car and plausible timestamps are not loading evidence"
    );
    assert_eq!(book.loaded().len(), 0);
    let loaded = book
        .instruct(party, instruction, loading, event(27, 3), Tick::new(27))
        .unwrap();
    assert_eq!(loaded.loading().source, loading.source);
    assert_eq!(book.loaded().len(), 1);
}

#[test]
fn loading_and_initial_instructions_observe_half_open_authority_windows() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let instruction = instructions(record, 10);
    let loading = evidence(record, 10, 2);
    let mut early = InstructionBook::new(record, &[assignment(10)]).unwrap();
    let at_start = LoadingEvidence {
        completed_ms: Tick::new(20),
        recorded_by: EventKey {
            phase: Phase::Yard,
            ..event(20, 2)
        },
        ..loading
    };
    early
        .instruct(party, instruction, at_start, event(20, 3), Tick::new(20))
        .unwrap();
    for fact in [
        loading,
        LoadingEvidence {
            completed_ms: Tick::new(50),
            recorded_by: event(50, 2),
            ..loading
        },
        LoadingEvidence {
            placed_ms: Tick::new(50),
            completed_ms: Tick::new(50),
            recorded_by: event(50, 2),
            ..loading
        },
    ] {
        let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
        assert_eq!(
            book.instruct(party, instruction, fact, event(50, 3), Tick::new(50)),
            Err(InstructionFault::OutsideWindow),
            "endpoints of the accepted loading/release window are excluded"
        );
        assert_eq!(book.loaded().len(), 0);
    }
}

#[test]
fn event_envelopes_cannot_be_reused_across_cars_or_with_changed_content() {
    let record = shipment(2);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(record, &[assignment(10), assignment(11)]).unwrap();
    let first_loading = evidence(record, 10, 2);
    let first_event = event(27, 3);
    let first = book
        .instruct(
            party,
            instructions(record, 10),
            first_loading,
            first_event,
            first_event.t,
        )
        .unwrap();
    let second = instructions(record, 11);
    let second_loading = evidence(record, 11, 4);
    let cases = [
        (
            LoadingEvidence {
                recorded_by: first_loading.recorded_by,
                ..second_loading
            },
            event(27, 5),
        ),
        (second_loading, first_event),
        (
            LoadingEvidence {
                recorded_by: event(26, 2),
                ..second_loading
            },
            event(27, 5),
        ),
        (
            LoadingEvidence {
                recorded_by: event(26, 1),
                ..second_loading
            },
            event(27, 5),
        ),
        (second_loading, event(27, 1)),
        (second_loading, event(27, 4)),
    ];
    for (loading, at) in cases {
        assert_eq!(
            book.instruct(party, second, loading, at, at.t),
            Err(InstructionFault::EventConflict)
        );
        assert_eq!(book.loaded().copied().collect::<Vec<_>>(), vec![first]);
    }
    book.instruct(party, second, second_loading, event(27, 5), Tick::new(27))
        .unwrap();
}

#[test]
fn acknowledgement_event_is_never_reinterpreted_as_a_loading_fact() {
    let record = shipment_from(1, 5);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(
        record,
        &[AssignedCar {
            planned_supply_ms: Tick::new(5),
            ..assignment(10)
        }],
    )
    .unwrap();
    let loading = LoadingEvidence {
        placed_ms: Tick::new(5),
        completed_ms: Tick::new(5),
        recorded_by: record.ack.committed_by,
        ..evidence(record, 10, 2)
    };
    assert_eq!(
        book.instruct(
            party,
            instructions(record, 10),
            loading,
            event(6, 3),
            Tick::new(6)
        ),
        Err(InstructionFault::EventConflict),
        "an order acknowledgement proves no placement or loading"
    );
    assert_eq!(book.loaded().len(), 0);
}

#[test]
fn refused_instruction_does_not_partially_reserve_its_loading_event() {
    let record = shipment(3);
    let party = record.quote.rfq.shipper;
    let mut book =
        InstructionBook::new(record, &[assignment(10), assignment(11), assignment(12)]).unwrap();
    let loading = evidence(record, 11, 4);
    assert_eq!(
        book.instruct(
            party,
            instructions(record, 11),
            loading,
            event(27, 1),
            Tick::new(27)
        ),
        Err(InstructionFault::EventConflict)
    );
    let next = LoadingEvidence {
        car: entity(3, 12),
        ..loading
    };
    book.instruct(
        party,
        instructions(record, 12),
        next,
        event(27, 5),
        Tick::new(27),
    )
    .unwrap();
    assert!(book.get(entity(3, 11)).is_none());
    assert!(book.get(entity(3, 12)).is_some());
}

#[test]
fn one_delivered_message_can_carry_both_loading_facts_and_instructions() {
    let record = shipment(1);
    let party = record.quote.rfq.shipper;
    let mut book = InstructionBook::new(record, &[assignment(10)]).unwrap();
    let at = event(27, 2);
    let loading = LoadingEvidence {
        recorded_by: at,
        ..evidence(record, 10, 2)
    };
    let loaded = book
        .instruct(party, instructions(record, 10), loading, at, at.t)
        .unwrap();
    assert_eq!(loaded.loading().recorded_by, loaded.instructions_by());
    assert_eq!(book.loaded().len(), 1);
}

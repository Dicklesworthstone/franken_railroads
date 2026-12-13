#![cfg(test)]

use super::{
    Refusal,
    quote::{Lane, Quote, Rfq, Terms},
    shipment::{Book, CarRequest},
};
use frr_core::{
    key::{
        EntityKey, EntityKindRegistry, EventKey, PartyId, Phase, RailroadId, RfqId, ShipperSiteId,
    },
    time::{Tick, TickInterval},
};

fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}

fn tariff(cents: u64) -> crate::pricing::RateCard {
    serde_json::from_value(serde_json::json!({"linehaul":{"basis":"per_car","cents":cents}}))
        .unwrap()
}

fn offer() -> (Book, Quote, CarRequest) {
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
        cars: 3,
        delivered_ms: Tick::new(0),
        reply_by_ms: Tick::new(5),
    };
    let terms = Terms {
        valid: window(4, 10),
        order_window: window(7, 20),
        service_window: window(15, 30),
    };
    let q = book
        .release_sim(rfq, terms, &tariff(125_000), Tick::new(3))
        .unwrap();
    let request = CarRequest {
        id: 9,
        quote: q.id,
        lane,
        count: 1,
        window: window(17, 28),
    };
    (book, q, request)
}

fn event(at: i64, oseq: u64) -> EventKey {
    let desk = EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(6).unwrap(), 3)
        .unwrap();
    EventKey {
        t: Tick::new(at),
        phase: Phase::Decision,
        round: 0,
        origin: desk,
        target: desk,
        oseq,
    }
}

#[test]
fn quote_acceptance_window() {
    let (mut book, q, req) = offer();
    let party = q.rfq.shipper;
    assert_eq!(
        book.accept(q.id, PartyId::new_checked(98), Tick::new(5), 1),
        Err(Refusal::NoAuthority)
    );
    for t in [3, 10] {
        assert_eq!(
            book.accept(q.id, party, Tick::new(t), 1),
            Err(Refusal::QuoteExpired)
        );
    }
    assert_eq!(book.remaining(q.id), None);
    assert_eq!(
        book.order(party, req, event(11, 1)),
        Err(Refusal::NoAuthority)
    );
    let accepted = book.accept(q.id, party, Tick::new(4), 1).unwrap();
    assert_eq!(
        book.accept(q.id, party, Tick::new(9), 2),
        Err(Refusal::Conflict)
    );
    let record = book.order(party, req, event(11, 1)).unwrap();
    assert_eq!(record.order.shipment, record.ack.shipment);
    assert_eq!(record.order.id.0, record.ack.order);
    assert_eq!(book.accept(q.id, party, Tick::new(12), 1), Ok(accepted));
    assert_eq!(book.remaining(q.id), Some(0));
}

#[test]
fn shipment_id_replay_stable() {
    let run = || {
        let (mut book, q, req) = offer();
        let party = q.rfq.shipper;
        book.accept(q.id, party, Tick::new(9), 2).unwrap();
        let first = book.order(party, req, event(11, 1)).unwrap();
        assert_eq!(
            book.order(party, CarRequest { count: 2, ..req }, event(12, 2)),
            Err(Refusal::Conflict)
        );
        assert_eq!(book.order(party, req, event(13, 3)), Ok(first));
        assert_eq!(book.remaining(q.id), Some(1));
        let next = CarRequest { id: 10, ..req };
        assert_eq!(
            book.order(party, next, event(14, 1)),
            Err(Refusal::Conflict)
        );
        assert_eq!(book.remaining(q.id), Some(1));
        let second = book.order(party, next, event(14, 4)).unwrap();
        assert_ne!(first.ack.shipment, second.ack.shipment);
        assert_eq!(
            book.order(party, CarRequest { id: 11, ..req }, event(14, 5)),
            Err(Refusal::CapacityDeclined)
        );
        assert_eq!(book.order(party, req, event(31, 6)), Ok(first));
        assert_eq!(book.remaining(q.id), Some(0));
        (first, second)
    };
    assert_eq!(run(), run());
}

#[test]
fn failed_requests_leave_the_order_and_quantity_available() {
    let (mut book, q, req) = offer();
    let party = q.rfq.shipper;
    book.accept(q.id, party, Tick::new(8), 1).unwrap();
    assert_eq!(
        book.order(PartyId::new_checked(100), req, event(12, 1)),
        Err(Refusal::NoAuthority)
    );
    assert_eq!(
        book.order(party, req, event(7, 1)),
        Err(Refusal::NoAuthority)
    );
    assert_eq!(
        book.order(party, req, event(20, 1)),
        Err(Refusal::OutOfScope)
    );
    for bad in [
        CarRequest {
            lane: Lane {
                destination: 3,
                ..req.lane
            },
            ..req
        },
        CarRequest {
            window: window(18, 31),
            ..req
        },
        CarRequest { count: 0, ..req },
    ] {
        assert_eq!(
            book.order(party, bad, event(12, 1)),
            Err(Refusal::OutOfScope)
        );
    }
    assert_eq!(book.remaining(q.id), Some(1));
    book.order(party, req, event(12, 1)).unwrap();
    let reissued = book
        .release_sim(q.rfq, q.terms, &tariff(q.per_car_cents), q.released_ms)
        .unwrap();
    assert_eq!(reissued, q);
    assert_eq!(book.remaining(q.id), Some(0));
    let changed = book
        .release_sim(q.rfq, q.terms, &tariff(124_999), q.released_ms)
        .unwrap();
    assert_ne!(changed.id, q.id);
    assert_eq!(book.remaining(changed.id), None);
}

#[test]
fn rfq_to_quote_priced() {
    let (mut book, q, _) = offer();
    let mut card = tariff(110_000);
    card.escalator = Some(crate::pricing::IndexEscalator {
        base: 1000,
        current: 1032,
        excludes_fuel: true,
    });
    let offer = book
        .release_sim(q.rfq, q.terms, &card, q.released_ms)
        .unwrap();
    assert_eq!(offer.per_car_cents, 113_520);
    assert_eq!(offer.instrument, card.digest());
    card.linehaul = None;
    assert_eq!(
        book.release_sim(q.rfq, q.terms, &card, q.released_ms),
        Err(Refusal::PricingGap)
    );
    let expired = Terms {
        valid: window(3, 20),
        service_window: window(7, 10),
        ..q.terms
    };
    let offer = book
        .release_sim(q.rfq, expired, &tariff(100), q.released_ms)
        .unwrap();
    assert_eq!(
        book.accept(offer.id, q.rfq.shipper, Tick::new(10), 1),
        Err(Refusal::OutOfScope)
    );
}

#[test]
fn one_charge_per_car_and_service_across_reroutes() {
    use crate::billing::{CompletedWork, Delivery, Detention, invoice};
    use crate::pricing::{ChargeCode, Service};
    let (mut book, q, mut request) = offer();
    let mut card: crate::pricing::RateCard = serde_json::from_value(serde_json::json!({
      "linehaul":{"basis":"per_car","cents":50000},
      "accessorials":[{"kind":"lift","units":2,"cents_per_unit":99},
                       {"kind":"switching","units":1,"cents_per_unit":1500}],
      "demurrage":{"serving_class":"class_iii","notice_ms":0,"free_hours":0,
                   "first_days":4,"first_cents":5000,"later_cents":10000}
    }))
    .unwrap();
    let quote = book
        .release_sim(q.rfq, q.terms, &card, q.released_ms)
        .unwrap();
    card.accessorials.reverse();
    assert_eq!(card.digest(), quote.instrument);
    book.accept(quote.id, q.rfq.shipper, Tick::new(6), 1)
        .unwrap();
    request.quote = quote.id;
    let record = book.order(q.rfq.shipper, request, event(8, 1)).unwrap();
    let delivery = Delivery {
        shipment: record.ack.shipment,
        car: 7,
        revision: 0,
        itinerary: quote.instrument,
        arrival: event(30, 2),
    };
    let detention = Some(Detention {
        placed_ms: Tick::new(40),
        released_ms: Tick::new(60),
    });
    let work = [CompletedWork {
        kind: Service::Lift,
        units: 2,
        at_ms: Tick::new(50),
    }];
    let bill = |delivery, t| invoice(&record, &card, delivery, &work, detention, Tick::new(t));
    assert!(bill(delivery, 29).is_err());
    let early = bill(delivery, 30).unwrap();
    assert_eq!(early.charges.len(), 1);
    assert_eq!(early.gaps.len(), 2);
    let mut rerouted = delivery;
    rerouted.revision = 1;
    rerouted.itinerary = record.ack.order;
    rerouted.arrival = event(39, 3);
    let later = bill(rerouted, 60).unwrap();
    assert_eq!(early.charges[0].charge, later.charges[0].charge);
    assert_eq!(later.charges[0].earned_ms, Tick::new(39));
    assert_eq!(later.charges[1].line.amount_cents, 198);
    assert_eq!(later.charges[1].earned_ms, Tick::new(50));
    assert_eq!(later.gaps[0].code, ChargeCode::Switching);
    assert_eq!(later.charges[2].line.code, ChargeCode::Demurrage);
    assert_eq!(later.charges[2].earned_ms, Tick::new(60));
    assert_eq!(later, bill(rerouted, 60).unwrap());
    assert!(invoice(&record, &tariff(50_000), delivery, &[], None, Tick::new(40)).is_err());
}

//! Replay delivered commercial decisions before planning physical supply.
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, EventKey, PartyId, Phase, RailroadId},
    time::{Tick, TickInterval},
};
use frr_econ::{
    Refusal,
    pricing::RateCard,
    quote::{Quote, Rfq, Terms},
    shipment::{Book, CarRequest, ShipmentRecord},
};
use frr_plan_solve::empty::orders::CarOrderDemand;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Message {
    at_ms: Tick,
    sequence: u64,
    action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Release {
        offer: String,
        rfq: Rfq,
        terms: Terms,
        rate_card: Box<RateCard>,
    },
    Accept {
        offer: String,
        shipper: PartyId,
        cars: u16,
    },
    Order {
        offer: String,
        shipper: PartyId,
        request: u64,
        cars: u16,
        window: TickInterval,
        unfilled_penalty_cents: u64,
    },
}

pub(super) struct Prepared {
    pub outcomes: Vec<Value>,
    pub demands: Vec<CarOrderDemand>,
    pub shipments: BTreeMap<Digest, ShipmentRecord>,
}

pub(super) fn prepare(
    carrier: RailroadId,
    at: Tick,
    messages: &[Message],
) -> Result<Prepared, String> {
    let kind = EntityKindRegistry::built_in()
        .and_then(|r| r.kind(6))
        .map_err(|e| e.to_string())?;
    let desk = EntityKey::new_checked(kind, u64::from(carrier.get())).map_err(|e| e.to_string())?;
    let mut ordered: Vec<_> = messages.iter().collect();
    ordered.sort_by_key(|m| (m.at_ms, m.sequence));
    let mut sequences = BTreeSet::new();
    for m in &ordered {
        if m.at_ms > at || !sequences.insert(m.sequence) {
            return Err(
                "commercial messages must precede the planning cut and use unique sequences".into(),
            );
        }
    }
    let mut book = Book::new(carrier);
    let mut offers = BTreeMap::<String, Quote>::new();
    let mut orders = BTreeMap::<Digest, CarOrderDemand>::new();
    let mut shipments = BTreeMap::new();
    let mut outcomes = Vec::new();
    for m in ordered {
        let event = EventKey {
            t: m.at_ms,
            round: 0,
            phase: Phase::Decision,
            target: desk,
            origin: desk,
            oseq: m.sequence,
        };
        let result: Result<Value, Refusal> = match &m.action {
            Action::Release {
                offer,
                rfq,
                terms,
                rate_card,
            } => {
                if offer.trim().is_empty() || offers.contains_key(offer) {
                    return Err("offer names must be nonempty and unique".into());
                }
                book.release_sim(*rfq, *terms, rate_card, m.at_ms)
                    .map(|quote| {
                        offers.insert(offer.clone(), quote);
                        json!({
                            "kind": "release", "status": "released", "offer": offer,
                            "quote": quote.id, "instrument": quote.instrument,
                            "per_car_cents": quote.per_car_cents.to_string(),
                        })
                    })
            }
            Action::Accept {
                offer,
                shipper,
                cars,
            } => offers
                .get(offer)
                .ok_or(Refusal::NoAuthority)
                .and_then(|quote| book.accept(quote.id, *shipper, m.at_ms, *cars))
                .map(|accepted| {
                    json!({
                        "kind": "accept", "status": "accepted", "offer": offer,
                        "quote": accepted.offer, "shipper": accepted.shipper.get().to_string(),
                        "accepted_ms": accepted.accepted_ms, "cars_committed": accepted.cars_committed,
                        "order_window": accepted.order_window,
                        "service_window": accepted.service_window,
                    })
                }),
            Action::Order {
                offer,
                shipper,
                request,
                cars,
                window,
                unfilled_penalty_cents,
            } => {
                let record = offers
                    .get(offer)
                    .ok_or(Refusal::NoAuthority)
                    .and_then(|quote| {
                        book.order(
                            *shipper,
                            CarRequest {
                                id: *request,
                                quote: quote.id,
                                lane: quote.rfq.lane,
                                count: *cars,
                                window: *window,
                            },
                            event,
                        )
                    });
                match record {
                    Err(reason) => Err(reason),
                    Ok(record) => {
                        let demand = CarOrderDemand {
                            order: record.order,
                            unfilled_penalty: *unfilled_penalty_cents,
                        };
                        let repeated = if let Some(prior) = orders.get(&record.order.id.0) {
                            if *prior != demand {
                                return Err("retry changed the order's planning shortfall cost".into());
                            }
                            true
                        } else {
                            orders.insert(record.order.id.0, demand);
                            shipments.insert(record.order.id.0, record);
                            false
                        };
                        Ok(json!({
                            "kind": "order", "status": "acknowledged", "offer": offer,
                            "request": request.to_string(), "repeated": repeated,
                            "shipment": record.ack.shipment.get().to_string(),
                            "order": record.ack.order, "quote": record.quote.id,
                            "committed_by": record.ack.committed_by,
                            "remaining_authorized_cars": book.remaining(record.quote.id),
                        }))
                    }
                }
            }
        };
        let mut row =
            result.unwrap_or_else(|reason| json!({"status": "refused", "reason": reason}));
        let (kind, offer) = match &m.action {
            Action::Release { offer, .. } => ("release", offer),
            Action::Accept { offer, .. } => ("accept", offer),
            Action::Order { offer, request, .. } => {
                row["request"] = json!(request.to_string());
                ("order", offer)
            }
        };
        row["kind"] = json!(kind);
        row["offer"] = json!(offer);
        row["at_ms"] = json!(m.at_ms);
        row["sequence"] = json!(m.sequence.to_string());
        outcomes.push(row);
    }
    Ok(Prepared {
        outcomes,
        demands: orders.into_values().collect(),
        shipments,
    })
}

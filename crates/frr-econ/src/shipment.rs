//! One carrier's authoritative order book. An acknowledgement, allocation,
//! shipment and order are a single transition behind one exclusive borrow.
pub mod instructions;

use crate::{
    Refusal, identity,
    pricing::{RateCard, price_episode},
    quote::{Commitment, Lane, Quote, QuoteAcceptance, Rfq, Terms},
};
use frr_core::{
    Digest,
    key::{EventKey, PartyId, Phase, QuoteRef, RailroadId, ShipmentId},
    time::{Tick, TickInterval},
};
use frr_plan::schema::{CarOrder, OrderId};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CarRequest {
    pub id: u64,
    pub quote: QuoteRef,
    pub lane: Lane,
    pub count: u16,
    pub window: TickInterval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Acknowledgement {
    pub request: u64,
    pub request_digest: Digest,
    pub shipment: ShipmentId,
    pub order: Digest,
    pub committed_by: EventKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShipmentRecord {
    pub ack: Acknowledgement,
    pub order: CarOrder,
    pub quote: Quote,
}

pub struct Book {
    carrier: RailroadId,
    commitments: BTreeMap<QuoteRef, Commitment>,
    requests: BTreeMap<(PartyId, u64), ShipmentRecord>,
    shipments: BTreeSet<ShipmentId>,
    events: BTreeSet<(frr_core::key::EntityKey, u64)>,
}

impl Book {
    pub fn new(carrier: RailroadId) -> Self {
        Self {
            carrier,
            commitments: BTreeMap::new(),
            requests: BTreeMap::new(),
            shipments: BTreeSet::new(),
            events: BTreeSet::new(),
        }
    }

    /// Price and release a simulation offer. Re-delivery of the same
    /// instrument and terms cannot reset a commitment's remaining volume.
    pub fn release_sim(
        &mut self,
        rfq: Rfq,
        terms: Terms,
        card: &RateCard,
        released_ms: Tick,
    ) -> Result<Quote, Refusal> {
        let per_car_cents = price_episode(card, None)
            .total_cents
            .ok_or(Refusal::PricingGap)?;
        let instrument = card.digest();
        let quote = Quote::issue(
            self.carrier,
            rfq,
            terms,
            instrument,
            per_car_cents,
            released_ms,
        )?;
        self.commitments.entry(quote.id).or_insert(Commitment {
            quote,
            acceptance: None,
            remaining: 0,
        });
        Ok(quote)
    }

    pub fn accept(
        &mut self,
        offer: QuoteRef,
        sender: PartyId,
        at: Tick,
        cars: u16,
    ) -> Result<QuoteAcceptance, Refusal> {
        self.commitments
            .get_mut(&offer)
            .ok_or(Refusal::NoAuthority)?
            .accept(sender, at, cars)
    }

    pub fn remaining(&self, offer: QuoteRef) -> Option<u16> {
        let state = self.commitments.get(&offer)?;
        state.acceptance.map(|_| state.remaining)
    }

    pub fn order(
        &mut self,
        sender: PartyId,
        request: CarRequest,
        event: EventKey,
    ) -> Result<ShipmentRecord, Refusal> {
        let key = (sender, request.id);
        let digest = identity("frr-econ/request/v1", (self.carrier, sender, request));
        if let Some(record) = self.requests.get(&key) {
            return if record.ack.request_digest == digest && event >= record.ack.committed_by {
                Ok(*record)
            } else {
                Err(Refusal::Conflict)
            };
        }
        let state = self
            .commitments
            .get_mut(&request.quote)
            .ok_or(Refusal::NoAuthority)?;
        let accepted = state.acceptance.ok_or(Refusal::NoAuthority)?;
        if sender != accepted.shipper || event.t < accepted.accepted_ms {
            return Err(Refusal::NoAuthority);
        }
        if !accepted.order_window.contains(event.t)
            || request.lane != state.quote.rfq.lane
            || request.count == 0
            || request.window.is_empty()
            || request.window.start < accepted.service_window.start
            || request.window.end > accepted.service_window.end
            || request.window.end <= event.t
            || event.phase != Phase::Decision
        {
            return Err(Refusal::OutOfScope);
        }
        let remaining = state
            .remaining
            .checked_sub(request.count)
            .ok_or(Refusal::CapacityDeclined)?;
        let mut bytes = b"frr-econ/shipment/v1\0".to_vec();
        bytes.extend(self.carrier.to_bytes());
        bytes.extend(event.to_bytes());
        // The core wire ID is 64 bits. Reject collisions before any debit.
        let hash = Digest::hash(&bytes);
        let shipment = ShipmentId::new_checked(crate::short_id(hash));
        let seq = (event.origin, event.oseq);
        if self.shipments.contains(&shipment) || self.events.contains(&seq) {
            return Err(Refusal::Conflict);
        }
        let id = identity("frr-econ/order/v1", (shipment, digest));
        let record = ShipmentRecord {
            ack: Acknowledgement {
                request: request.id,
                request_digest: digest,
                shipment,
                order: id,
                committed_by: event,
            },
            order: CarOrder {
                id: OrderId(id),
                site: request.lane.site,
                shipment,
                car_type: request.lane.car_type,
                count: request.count,
                window: (request.window.start, request.window.end),
                suitability: None,
            },
            quote: state.quote,
        };
        state.remaining = remaining;
        self.shipments.insert(shipment);
        self.events.insert(seq);
        self.requests.insert(key, record);
        Ok(record)
    }
}

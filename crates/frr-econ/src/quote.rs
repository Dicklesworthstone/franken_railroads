//! Immutable simulation offers and single-use acceptance decisions.
use crate::{Refusal, identity};
use frr_core::{
    Digest,
    key::{PartyId, QuoteRef, RailroadId, RfqId, ShipperSiteId},
    time::{Tick, TickInterval},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lane {
    pub site: ShipperSiteId,
    pub origin: u32,
    pub destination: u32,
    pub car_type: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rfq {
    pub id: RfqId,
    pub shipper: PartyId,
    pub lane: Lane,
    pub cars: u16,
    pub delivered_ms: Tick,
    pub reply_by_ms: Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    pub valid: TickInterval,
    pub order_window: TickInterval,
    pub service_window: TickInterval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Quote {
    pub id: QuoteRef,
    pub carrier: RailroadId,
    pub rfq: Rfq,
    pub terms: Terms,
    pub instrument: Digest,
    pub per_car_cents: u64,
    pub released_ms: Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct QuoteAcceptance {
    pub offer: QuoteRef,
    pub shipper: PartyId,
    pub accepted_ms: Tick,
    pub cars_committed: u16,
    pub order_window: TickInterval,
    pub service_window: TickInterval,
}

pub(crate) struct Commitment {
    pub quote: Quote,
    pub acceptance: Option<QuoteAcceptance>,
    pub remaining: u16,
}

impl Commitment {
    pub(crate) fn accept(
        &mut self,
        shipper: PartyId,
        at: Tick,
        cars: u16,
    ) -> Result<QuoteAcceptance, Refusal> {
        let q = self.quote;
        if q.rfq.shipper != shipper || at < q.released_ms {
            return Err(Refusal::NoAuthority);
        }
        if let Some(prior) = self.acceptance {
            return if prior.cars_committed == cars && prior.accepted_ms <= at {
                Ok(prior)
            } else {
                Err(Refusal::Conflict)
            };
        }
        if !q.terms.valid.contains(at) {
            return Err(Refusal::QuoteExpired);
        }
        if cars == 0
            || cars > q.rfq.cars
            || at >= q.terms.order_window.end
            || at >= q.terms.service_window.end
        {
            return Err(Refusal::OutOfScope);
        }
        let acceptance = QuoteAcceptance {
            offer: q.id,
            shipper,
            accepted_ms: at,
            cars_committed: cars,
            order_window: q.terms.order_window,
            service_window: q.terms.service_window,
        };
        self.acceptance = Some(acceptance);
        self.remaining = cars;
        Ok(acceptance)
    }
}

impl Quote {
    pub(crate) fn issue(
        carrier: RailroadId,
        rfq: Rfq,
        terms: Terms,
        instrument: Digest,
        per_car_cents: u64,
        released_ms: Tick,
    ) -> Result<Self, Refusal> {
        if rfq.cars == 0
            || rfq.lane.origin == rfq.lane.destination
            || released_ms < rfq.delivered_ms
            || released_ms > rfq.reply_by_ms
            || released_ms >= terms.valid.end
            || terms.valid.is_empty()
            || terms.order_window.is_empty()
            || terms.service_window.is_empty()
            || terms.order_window.end <= released_ms.max(terms.valid.start)
            || terms.service_window.end
                <= terms
                    .order_window
                    .start
                    .max(released_ms)
                    .max(terms.valid.start)
        {
            return Err(Refusal::OutOfScope);
        }
        let id = QuoteRef::new_checked(identity(
            "frr-econ/offer/v1",
            (carrier, rfq, terms, instrument, per_car_cents, released_ms),
        ));
        Ok(Self {
            id,
            carrier,
            rfq,
            terms,
            instrument,
            per_car_cents,
            released_ms,
        })
    }
}

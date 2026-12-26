//! Keep once-only linehaul and fuel bills with explicit evidence revisions.
//!
//! A shipment's assigned cars, quote and rate card are fixed at construction.
//! The caller supplies committed simulation evidence; this module checks its
//! scope and chronology, but does not authenticate an external railroad. An
//! empty-car allocation, booked route or promised arrival is not delivery.
//!
//! Each car earns only its quoted linehaul and fuel at final delivery. Handling
//! and detention require their own actual evidence through [`super::invoice`];
//! this book never earns those terms just because they appeared on the quote.
//! The complete quote and rate card remain frozen and verified. Base charge
//! identities match `invoice`, so the two APIs name the same liabilities.
//! Late delivery can still earn the agreed carriage. Billing-path changes,
//! through-rate divisions, repricing and cash transfers are outside this book.

use crate::{
    identity,
    pricing::{ChargeCode, ChargeLine, RateCard, price_episode},
    quote::Quote,
    shipment::{CarRequest, ShipmentRecord},
};
use frr_core::{
    Digest,
    key::{ChargeId, EntityKey, EventKey, PartyId, Phase, QuoteRef, RailroadId, ShipmentId},
    time::Tick,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Evidence that an assigned car completed the quoted service at its final
/// destination. `source` identifies the committed evidence, including any
/// supporting movement legs. A correction is recorded by a later event, while
/// `occurred_ms` identifies the corrected actual delivery instant.
/// One recorded event may support several cars, but its envelope is immutable
/// across the entire book, not merely within each car's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DeliveryEvidence {
    pub shipment: ShipmentId,
    pub car: EntityKey,
    pub destination: u32,
    pub occurred_ms: Tick,
    pub recorded_by: EventKey,
    pub source: Digest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ChargeRevision {
    pub charge: ChargeId,
    pub revision: u16,
}

/// A quoted linehaul or fuel component. Its identity is independent of the evidence,
/// physical leg decomposition and evidence revision. `supersedes` identifies
/// the exact prior component revision, never a second original liability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CommercialTrigger {
    pub charge: ChargeId,
    pub shipment: ShipmentId,
    pub car: EntityKey,
    pub carrier: RailroadId,
    pub payer: PartyId,
    pub quote: QuoteRef,
    pub instrument: Digest,
    pub line: ChargeLine,
    pub evidence: DeliveryEvidence,
    pub revision: u16,
    pub supersedes: Option<ChargeRevision>,
}

impl CommercialTrigger {
    pub fn reference(&self) -> ChargeRevision {
        ChargeRevision {
            charge: self.charge,
            revision: self.revision,
        }
    }
}

/// Base components committed together for one car. `total_cents` includes
/// linehaul and fuel only. Consumers use active revisions for their balances;
/// history preserves the evidence it superseded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CarBill {
    pub car: EntityKey,
    pub revision: u16,
    pub evidence: DeliveryEvidence,
    pub charges: Vec<CommercialTrigger>,
    pub total_cents: u64,
}

impl CarBill {
    pub fn references(&self) -> Vec<ChargeRevision> {
        self.charges
            .iter()
            .map(CommercialTrigger::reference)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BillingFault {
    InvalidShipment,
    InstrumentMismatch,
    PricingGap,
    PriceMismatch,
    QuantityExceeded { ordered: u16, assigned: usize },
    NotACar(EntityKey),
    DuplicateCar(EntityKey),
    UnassignedCar(EntityKey),
    WrongShipment,
    WrongDestination,
    InvalidChronology,
    FutureEvidence,
    EvidenceConflict,
    CorrectionRequired,
    MissingOriginal,
    IncompleteRevision,
    StaleRevision,
    UnchangedEvidence,
    RevisionOverflow,
    ChargeCollision,
}

struct CarState {
    charges: BTreeMap<ChargeCode, ChargeId>,
    history: Vec<CarBill>,
}

pub struct Book {
    shipment: ShipmentRecord,
    lines: Vec<ChargeLine>,
    base_cents: u64,
    cars: BTreeMap<EntityKey, CarState>,
    events: BTreeMap<(EntityKey, u64), EventKey>,
}

impl Book {
    /// Bind a shipment returned by `shipment::Book::order` and its immutable
    /// assigned roster. A partially supplied order may have fewer assigned
    /// cars than requested; the remainder cannot earn charges in this book.
    pub fn new(
        shipment: ShipmentRecord,
        card: &RateCard,
        assigned: &[EntityKey],
    ) -> Result<Self, BillingFault> {
        let q = shipment.quote;
        let order = shipment.order;
        let request = CarRequest {
            id: shipment.ack.request,
            quote: q.id,
            lane: q.rfq.lane,
            count: order.count,
            window: order.window(),
        };
        let request_digest = identity("frr-econ/request/v1", (q.carrier, q.rfq.shipper, request));
        let order_digest = identity("frr-econ/order/v1", (order.shipment, request_digest));
        // Verify the minting owner's committed recipe. Public value fields
        // cannot change the acknowledged quantity, payer or windows silently.
        let mut origin = b"frr-econ/shipment/v1\0".to_vec();
        origin.extend(q.carrier.to_bytes());
        origin.extend(shipment.ack.committed_by.to_bytes());
        let shipment_digest = Digest::hash(&origin);
        if shipment.ack.shipment != order.shipment
            || shipment.ack.order != order.id.0
            || shipment.ack.request_digest != request_digest
            || shipment.ack.order != order_digest
            || shipment.ack.shipment.get() != crate::short_id(shipment_digest)
            || order.count == 0
            || order.count > q.rfq.cars
            || order.site != q.rfq.lane.site
            || order.car_type != q.rfq.lane.car_type
            || order.suitability.is_some()
            || order.window().is_empty()
            || order.window().start < q.terms.service_window.start
            || order.window().end > q.terms.service_window.end
            || order.window().end <= shipment.ack.committed_by.t
            || shipment.ack.committed_by.phase != Phase::Decision
            || !q.terms.order_window.contains(shipment.ack.committed_by.t)
            || shipment.ack.committed_by.t < q.released_ms
            || Quote::issue(
                q.carrier,
                q.rfq,
                q.terms,
                q.instrument,
                q.per_car_cents,
                q.released_ms,
            ) != Ok(q)
        {
            return Err(BillingFault::InvalidShipment);
        }
        if card.digest() != q.instrument {
            return Err(BillingFault::InstrumentMismatch);
        }
        let priced = price_episode(card, None);
        let total = priced.total_cents.ok_or(BillingFault::PricingGap)?;
        if total != q.per_car_cents {
            return Err(BillingFault::PriceMismatch);
        }
        let lines: Vec<_> = priced
            .lines
            .into_iter()
            .filter(|line| matches!(line.code, ChargeCode::Linehaul | ChargeCode::Fuel))
            .collect();
        let base_cents = lines
            .iter()
            .try_fold(0_u64, |sum, line| sum.checked_add(line.amount_cents))
            .ok_or(BillingFault::PricingGap)?;
        if assigned.len() > usize::from(order.count) {
            return Err(BillingFault::QuantityExceeded {
                ordered: order.count,
                assigned: assigned.len(),
            });
        }
        let mut cars = BTreeMap::new();
        let mut charge_ids = BTreeSet::new();
        for &car in assigned {
            if car.kind().code() != 3 {
                return Err(BillingFault::NotACar(car));
            }
            if cars.contains_key(&car) {
                return Err(BillingFault::DuplicateCar(car));
            }
            let mut charges = BTreeMap::new();
            for line in &lines {
                // The shared core key is 64 bits. Refuse any collision in
                // this book before committing a single component.
                let charge = super::charge_id(order.shipment, q.id, car.serial(), line.code);
                if !charge_ids.insert(charge) {
                    return Err(BillingFault::ChargeCollision);
                }
                charges.insert(line.code, charge);
            }
            cars.insert(
                car,
                CarState {
                    charges,
                    history: Vec::new(),
                },
            );
        }
        Ok(Self {
            shipment,
            lines,
            base_cents,
            cars,
            events: BTreeMap::from([(
                (
                    shipment.ack.committed_by.origin,
                    shipment.ack.committed_by.oseq,
                ),
                shipment.ack.committed_by,
            )]),
        })
    }

    /// Commit quoted linehaul and fuel atomically after actual delivery. An exact
    /// retry returns the original result, even after a later correction; it
    /// never makes the old revision active again. Different evidence requires
    /// `correct`, rather than creating a second original.
    pub fn earn(
        &mut self,
        evidence: DeliveryEvidence,
        as_of: Tick,
    ) -> Result<CarBill, BillingFault> {
        self.check_evidence(evidence, as_of)?;
        let state = &self.cars[&evidence.car];
        if let Some(first) = state.history.first() {
            if first.evidence == evidence {
                return Ok(first.clone());
            }
            return Err(BillingFault::CorrectionRequired);
        }
        let bill = self.bill(evidence, 0);
        self.cars
            .get_mut(&evidence.car)
            .expect("checked assigned car")
            .history
            .push(bill.clone());
        self.record_event(evidence.recorded_by);
        Ok(bill)
    }

    /// Replace the evidence for a car's complete linehaul/fuel bill. The caller
    /// must name every base component of the prior revision, with no duplicates. The
    /// frozen commercial obligation and amounts cannot change here. Lost-ack
    /// retries return the same committed successor; stale, changed requests
    /// cannot overwrite it. A refusal leaves the complete bundle unchanged.
    pub fn correct(
        &mut self,
        expected: &[ChargeRevision],
        evidence: DeliveryEvidence,
        as_of: Tick,
    ) -> Result<CarBill, BillingFault> {
        self.check_evidence(evidence, as_of)?;
        let state = &self.cars[&evidence.car];
        let current = state.history.last().ok_or(BillingFault::MissingOriginal)?;
        let expected_set: BTreeSet<_> = expected.iter().copied().collect();
        let revision = expected
            .first()
            .ok_or(BillingFault::IncompleteRevision)?
            .revision;
        if expected.len() != self.lines.len()
            || expected_set.len() != expected.len()
            || expected.iter().any(|item| item.revision != revision)
            || state
                .charges
                .values()
                .any(|&charge| !expected_set.contains(&ChargeRevision { charge, revision }))
        {
            return Err(BillingFault::IncompleteRevision);
        }
        let next = revision
            .checked_add(1)
            .ok_or(BillingFault::RevisionOverflow)?;
        if let Some(prior) = state.history.get(usize::from(next)) {
            return if prior.evidence == evidence {
                Ok(prior.clone())
            } else {
                Err(BillingFault::StaleRevision)
            };
        }
        if revision != current.revision {
            return Err(BillingFault::StaleRevision);
        }
        if evidence == current.evidence {
            return Err(BillingFault::UnchangedEvidence);
        }
        if evidence.recorded_by <= current.evidence.recorded_by {
            return Err(BillingFault::InvalidChronology);
        }
        let bill = self.bill(evidence, next);
        self.cars
            .get_mut(&evidence.car)
            .expect("checked assigned car")
            .history
            .push(bill.clone());
        self.record_event(evidence.recorded_by);
        Ok(bill)
    }

    pub fn active(&self) -> impl Iterator<Item = &CommercialTrigger> {
        self.cars
            .values()
            .filter_map(|state| state.history.last())
            .flat_map(|bill| &bill.charges)
    }

    pub fn history(&self) -> impl Iterator<Item = &CommercialTrigger> {
        self.cars
            .values()
            .flat_map(|state| &state.history)
            .flat_map(|bill| &bill.charges)
    }

    /// Sum active base components only. Widen first: a full u16-car order can
    /// exceed u64 USD cents. Handling and detention are outside this total.
    pub fn active_total_cents(&self) -> u128 {
        self.active()
            .map(|charge| u128::from(charge.line.amount_cents))
            .sum()
    }

    fn check_evidence(&self, evidence: DeliveryEvidence, as_of: Tick) -> Result<(), BillingFault> {
        let state = self
            .cars
            .get(&evidence.car)
            .ok_or(BillingFault::UnassignedCar(evidence.car))?;
        if evidence.shipment != self.shipment.order.shipment {
            return Err(BillingFault::WrongShipment);
        }
        if evidence.destination != self.shipment.quote.rfq.lane.destination {
            return Err(BillingFault::WrongDestination);
        }
        if evidence.occurred_ms < self.shipment.ack.committed_by.t
            || evidence.recorded_by <= self.shipment.ack.committed_by
            || evidence.occurred_ms > evidence.recorded_by.t
        {
            return Err(BillingFault::InvalidChronology);
        }
        if evidence.recorded_by.t > as_of {
            return Err(BillingFault::FutureEvidence);
        }
        if evidence.recorded_by.origin == self.shipment.ack.committed_by.origin
            && evidence.recorded_by.oseq == self.shipment.ack.committed_by.oseq
        {
            return Err(BillingFault::EvidenceConflict);
        }
        if self
            .events
            .get(&(evidence.recorded_by.origin, evidence.recorded_by.oseq))
            .is_some_and(|event| *event != evidence.recorded_by)
        {
            return Err(BillingFault::EvidenceConflict);
        }
        if state.history.iter().any(|prior| {
            prior.evidence.recorded_by.origin == evidence.recorded_by.origin
                && prior.evidence.recorded_by.oseq == evidence.recorded_by.oseq
                && prior.evidence != evidence
        }) {
            return Err(BillingFault::EvidenceConflict);
        }
        Ok(())
    }

    fn record_event(&mut self, event: EventKey) {
        self.events.insert((event.origin, event.oseq), event);
    }

    fn bill(&self, evidence: DeliveryEvidence, revision: u16) -> CarBill {
        let q = self.shipment.quote;
        let charges = self
            .lines
            .iter()
            .map(|&line| {
                let charge = self.cars[&evidence.car].charges[&line.code];
                CommercialTrigger {
                    charge,
                    shipment: self.shipment.order.shipment,
                    car: evidence.car,
                    carrier: q.carrier,
                    payer: q.rfq.shipper,
                    quote: q.id,
                    instrument: q.instrument,
                    line,
                    evidence,
                    revision,
                    supersedes: revision
                        .checked_sub(1)
                        .map(|revision| ChargeRevision { charge, revision }),
                }
            })
            .collect();
        CarBill {
            car: evidence.car,
            revision,
            evidence,
            charges,
            total_cents: self.base_cents,
        }
    }
}

#[cfg(test)]
mod tests;

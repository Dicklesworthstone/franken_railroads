//! Bind supplied cars to a shipment only after loading facts and instructions.
//!
//! Assignments are immutable plans, not proof that a car arrived or was loaded.
//! The caller supplies committed synthetic placement/loading evidence and the
//! authenticated shipper. This book checks their scope and causal order; it
//! neither authenticates an external railroad nor executes the empty journey.
//! The composing service owns cars across shipments and obtains assignments
//! from its checked allocation. This module does not depend on a solver.
//!
//! The supported billing path is the quoted through service, paid by the
//! shipper. Its destination, payer and lading freeze with the first accepted
//! instruction. Diversions and billing-path amendments need a separate,
//! evidenced revision mechanism and cannot silently alter this book.

use super::{CarRequest, ShipmentRecord};
use crate::{identity, quote::Quote};
use frr_core::{
    Digest,
    key::{EntityKey, EventKey, PartyId, Phase, ShipmentId, ShipperSiteId, YardId},
    time::Tick,
};
use frr_plan::{check::itinerary::ReleasedCar, schema::ServicePromiseId};
use serde::Serialize;
use std::collections::BTreeMap;

/// One named car in the checked supply plan. Earlier actual placement needs
/// a revised assignment; the planned tick alone never authorizes release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AssignedCar {
    pub car: EntityKey,
    pub planned_supply_ms: Tick,
}

/// Actual synthetic facts delivered to the carrier. `recorded_by` is the
/// event making the facts usable, not the predicted supply or completion.
/// `source` identifies their committed source, which the caller must retain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LoadingEvidence {
    pub shipment: ShipmentId,
    pub order: Digest,
    pub car: EntityKey,
    pub site: ShipperSiteId,
    pub origin: u32,
    pub placed_ms: Tick,
    pub completed_ms: Tick,
    pub load_kg: u64,
    pub recorded_by: EventKey,
    pub source: Digest,
}

/// The shipper's requested binding. Full order identity is retained; no order
/// hash is truncated into a local planner ID. Consignee authority is outside
/// this through-rate scope because the existing quote does not specify it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ShippingInstructions {
    pub shipment: ShipmentId,
    pub order: Digest,
    pub car: EntityKey,
    pub destination: u32,
    pub payer: PartyId,
    pub load_kg: u64,
}

/// An admitted, immutable loaded release. Construction is private so callers
/// can obtain a planning release only through the instruction checks below.
/// Its identity includes the first instruction event and remains unchanged
/// when that instruction is redelivered after a lost acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LoadedCar {
    identity: Digest,
    shipment: ShipmentId,
    order: Digest,
    car: EntityKey,
    origin: u32,
    destination: u32,
    payer: PartyId,
    load_kg: u64,
    ready_ms: Tick,
    released_ms: Tick,
    instructions_by: EventKey,
    loading: LoadingEvidence,
}

impl LoadedCar {
    pub fn identity(&self) -> Digest {
        self.identity
    }

    pub fn shipment(&self) -> ShipmentId {
        self.shipment
    }

    pub fn order(&self) -> Digest {
        self.order
    }

    pub fn car(&self) -> EntityKey {
        self.car
    }

    pub fn origin(&self) -> u32 {
        self.origin
    }

    pub fn destination(&self) -> u32 {
        self.destination
    }

    pub fn payer(&self) -> PartyId {
        self.payer
    }

    pub fn load_kg(&self) -> u64 {
        self.load_kg
    }

    pub fn ready_ms(&self) -> Tick {
        self.ready_ms
    }

    pub fn released_ms(&self) -> Tick {
        self.released_ms
    }

    pub fn instructions_by(&self) -> EventKey {
        self.instructions_by
    }

    pub fn loading(&self) -> LoadingEvidence {
        self.loading
    }

    /// Dispatch this request at `released_ms()`, never at the earlier loading
    /// completion. A promise is owned by the service planner, not the shipper.
    pub fn released(&self, promise: ServicePromiseId) -> ReleasedCar {
        ReleasedCar {
            car: self.car,
            shipment: self.shipment,
            origin: YardId::new(self.origin),
            destination: YardId::new(self.destination),
            ready: self.ready_ms,
            promise,
        }
    }

    fn matches(&self, instruction: ShippingInstructions, loading: LoadingEvidence) -> bool {
        self.shipment == instruction.shipment
            && self.order == instruction.order
            && self.car == instruction.car
            && self.destination == instruction.destination
            && self.payer == instruction.payer
            && self.load_kg == instruction.load_kg
            && self.loading == loading
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionFault {
    InvalidShipment,
    QuantityExceeded { ordered: u16, assigned: usize },
    NotACar(EntityKey),
    DuplicateCar(EntityKey),
    SupplyOutsideWindow(EntityKey),
    UnassignedCar(EntityKey),
    NoAuthority,
    WrongShipment,
    WrongOrder,
    WrongCar,
    WrongSite,
    WrongOrigin,
    WrongDestination,
    WrongPayer,
    InvalidWeight,
    WeightMismatch,
    MissingEvidence,
    InvalidChronology,
    FutureEvidence,
    OutsideWindow,
    InvalidPhase,
    EventConflict,
    InstructionConflict,
}

impl std::fmt::Display for InstructionFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shipping instructions: {self:?}")
    }
}
impl std::error::Error for InstructionFault {}

#[derive(Debug, Clone, Copy)]
struct EventBinding {
    event: EventKey,
    /// None reserves the order acknowledgement; it cannot be reused as a
    /// loading report or a new instruction, even with an identical envelope.
    car: Option<EntityKey>,
}

#[derive(Debug)]
pub struct InstructionBook {
    shipment: ShipmentRecord,
    assignments: BTreeMap<EntityKey, AssignedCar>,
    loaded: BTreeMap<EntityKey, LoadedCar>,
    events: BTreeMap<(EntityKey, u64), EventBinding>,
}

impl InstructionBook {
    /// Bind one canonical shipment and its immutable, possibly partial supply.
    /// The caller must obtain the record from `shipment::Book::order` and own
    /// these cars across shipments; canonical identity checks are not external
    /// authentication or a global inventory registry.
    pub fn new(
        shipment: ShipmentRecord,
        assignments: &[AssignedCar],
    ) -> Result<Self, InstructionFault> {
        validate_shipment(shipment)?;
        if assignments.len() > usize::from(shipment.order.count) {
            return Err(InstructionFault::QuantityExceeded {
                ordered: shipment.order.count,
                assigned: assignments.len(),
            });
        }
        let mut cars = BTreeMap::new();
        for &assignment in assignments {
            if assignment.car.kind().code() != 3 {
                return Err(InstructionFault::NotACar(assignment.car));
            }
            if cars.insert(assignment.car, assignment).is_some() {
                return Err(InstructionFault::DuplicateCar(assignment.car));
            }
            if assignment.planned_supply_ms < shipment.ack.committed_by.t
                || !shipment
                    .order
                    .window()
                    .contains(assignment.planned_supply_ms)
            {
                return Err(InstructionFault::SupplyOutsideWindow(assignment.car));
            }
        }
        let acknowledgement = shipment.ack.committed_by;
        Ok(Self {
            shipment,
            assignments: cars,
            loaded: BTreeMap::new(),
            events: BTreeMap::from([(
                event_id(acknowledgement),
                EventBinding {
                    event: acknowledgement,
                    car: None,
                },
            )]),
        })
    }

    /// Admit an actual loaded release atomically. An identical retry returns
    /// the first release even after the original window expires. Different
    /// lading, billing scope or evidence requires a revision, not another car
    /// debit or a silent edit. Failed admissions reserve no event or car.
    pub fn instruct(
        &mut self,
        sender: PartyId,
        instruction: ShippingInstructions,
        loading: LoadingEvidence,
        event: EventKey,
        as_of: Tick,
    ) -> Result<LoadedCar, InstructionFault> {
        if sender != self.shipment.quote.rfq.shipper {
            return Err(InstructionFault::NoAuthority);
        }
        if event.phase != Phase::Decision {
            return Err(InstructionFault::InvalidPhase);
        }
        if event.t > as_of || loading.recorded_by.t > as_of {
            return Err(InstructionFault::FutureEvidence);
        }
        if instruction.shipment != self.shipment.order.shipment
            || loading.shipment != self.shipment.order.shipment
        {
            return Err(InstructionFault::WrongShipment);
        }
        if instruction.order != self.shipment.ack.order || loading.order != self.shipment.ack.order
        {
            return Err(InstructionFault::WrongOrder);
        }
        if loading.car != instruction.car {
            return Err(InstructionFault::WrongCar);
        }
        if loading.source == Digest::from_bytes([0; 32]) {
            return Err(InstructionFault::MissingEvidence);
        }
        let car = instruction.car;
        let assignment = self
            .assignments
            .get(&car)
            .ok_or(InstructionFault::UnassignedCar(car))?;
        if let Some(&original) = self.loaded.get(&car) {
            if !original.matches(instruction, loading) {
                return Err(InstructionFault::InstructionConflict);
            }
            if event < original.instructions_by {
                return Err(InstructionFault::InvalidChronology);
            }
            self.check_event(event, car)?;
            self.record_event(event, car);
            return Ok(original);
        }

        let lane = self.shipment.quote.rfq.lane;
        if loading.site != self.shipment.order.site {
            return Err(InstructionFault::WrongSite);
        }
        if loading.origin != lane.origin {
            return Err(InstructionFault::WrongOrigin);
        }
        if instruction.destination != lane.destination {
            return Err(InstructionFault::WrongDestination);
        }
        if instruction.payer != sender {
            return Err(InstructionFault::WrongPayer);
        }
        if instruction.load_kg == 0 || loading.load_kg == 0 {
            return Err(InstructionFault::InvalidWeight);
        }
        if instruction.load_kg != loading.load_kg {
            return Err(InstructionFault::WeightMismatch);
        }
        let acknowledgement = self.shipment.ack.committed_by;
        if loading.placed_ms < assignment.planned_supply_ms
            || loading.placed_ms < acknowledgement.t
            || loading.completed_ms < loading.placed_ms
            || loading.recorded_by.t < loading.completed_ms
            || loading.recorded_by < acknowledgement
            || event < loading.recorded_by
        {
            return Err(InstructionFault::InvalidChronology);
        }
        let window = self.shipment.order.window();
        if !window.contains(loading.placed_ms)
            || !window.contains(loading.completed_ms)
            || !window.contains(event.t)
        {
            return Err(InstructionFault::OutsideWindow);
        }
        // One message may carry both facts and instructions for one car, but
        // an origin sequence can never be replayed with a different envelope.
        if event_id(loading.recorded_by) == event_id(event) && loading.recorded_by != event {
            return Err(InstructionFault::EventConflict);
        }
        self.check_event(loading.recorded_by, car)?;
        self.check_event(event, car)?;

        let loaded = LoadedCar {
            identity: identity(
                "frr-econ/shipping-instructions/v1",
                (instruction, loading, event),
            ),
            shipment: self.shipment.order.shipment,
            order: self.shipment.ack.order,
            car,
            origin: lane.origin,
            destination: lane.destination,
            payer: sender,
            load_kg: instruction.load_kg,
            ready_ms: loading.completed_ms,
            released_ms: event.t,
            instructions_by: event,
            loading,
        };
        self.record_event(loading.recorded_by, car);
        self.record_event(event, car);
        self.loaded.insert(car, loaded);
        Ok(loaded)
    }

    pub fn get(&self, car: EntityKey) -> Option<&LoadedCar> {
        self.loaded.get(&car)
    }

    /// One original binding per car, sorted by full car identity. Retries do
    /// not produce extra releases or change the frozen instruction identity.
    pub fn loaded(&self) -> impl ExactSizeIterator<Item = &LoadedCar> {
        self.loaded.values()
    }

    fn check_event(&self, event: EventKey, car: EntityKey) -> Result<(), InstructionFault> {
        if self
            .events
            .get(&event_id(event))
            .is_some_and(|old| old.event != event || old.car != Some(car))
        {
            return Err(InstructionFault::EventConflict);
        }
        Ok(())
    }

    fn record_event(&mut self, event: EventKey, car: EntityKey) {
        self.events.insert(
            event_id(event),
            EventBinding {
                event,
                car: Some(car),
            },
        );
    }
}

fn event_id(event: EventKey) -> (EntityKey, u64) {
    (event.origin, event.oseq)
}

/// Public value fields cannot silently relabel an acknowledgement's quantity,
/// authority or windows. Verify the minting owner's canonical recipes before
/// accepting any assigned inventory; the originating book owns acceptance.
fn validate_shipment(shipment: ShipmentRecord) -> Result<(), InstructionFault> {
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
    let mut origin = b"frr-econ/shipment/v1\0".to_vec();
    origin.extend(q.carrier.to_bytes());
    origin.extend(shipment.ack.committed_by.to_bytes());
    if shipment.ack.shipment != order.shipment
        || shipment.ack.order != order.id.0
        || shipment.ack.request_digest != request_digest
        || shipment.ack.order != order_digest
        || shipment.ack.shipment.get() != crate::short_id(Digest::hash(&origin))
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
        return Err(InstructionFault::InvalidShipment);
    }
    Ok(())
}

mod tests;

//! Car trip proposals and immutable operating-plan identities (§16.4).

use frr_core::{
    Digest,
    key::{BlockId, EntityKey, InterchangeId, ShipmentId, ShipperSiteId, YardId},
    service::{CustodyOn, PlanId, ServiceRun},
    time::{Tick, TickInterval},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderId(pub Digest);

/// A commercially authorized order. The shipment record owns the price and
/// payer, so a car desk cannot accidentally revise either in its trip plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarOrder {
    pub id: OrderId,
    pub site: ShipperSiteId,
    pub shipment: ShipmentId,
    pub car_type: u32,
    pub count: u16,
    pub window: TickInterval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanVersionRef {
    pub plan: PlanId,
    pub version: u32,
    pub digest: Digest,
}

/// The agreement revision that selects a physical interchange custody event.
/// A planned eligibility time is not evidence that this trigger has occurred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodyTrigger {
    pub interchange: InterchangeId,
    pub rule_version: u32,
    pub on: CustodyOn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripLeg {
    pub yard: YardId,
    pub run: ServiceRun,
    pub block: BlockId,
    pub board_at_stop: u16,
    pub cutoff: Tick,
    pub planned_depart: Tick,
    pub planned_arrive: Tick,
    /// Interchange at which this leg delivers to the next carrier.
    pub handoff: Option<InterchangeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServicePromiseId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripPlan {
    pub car: EntityKey,
    pub shipment: ShipmentId,
    pub legs: Vec<TripLeg>,
    pub planned_delivery: Tick,
    pub built_at: Tick,
    pub plan: PlanVersionRef,
    pub revision: u16,
    pub promise: ServicePromiseId,
}

impl TripPlan {
    /// Canonical v1 encoding. Service symbol and run day are already present
    /// in the dated ServiceRun. Evidence table indices do not enter the plan.
    pub fn digest(&self) -> Digest {
        let mut bytes = b"frr-plan/trip/v1\0".to_vec();
        bytes.extend(self.car.to_bytes());
        bytes.extend(self.shipment.to_bytes());
        bytes.extend(self.plan.plan.to_bytes());
        bytes.extend(self.plan.version.to_be_bytes());
        bytes.extend(self.plan.digest.to_bytes());
        bytes.extend(self.revision.to_be_bytes());
        bytes.extend(self.promise.0.to_be_bytes());
        bytes.extend(self.built_at.to_bytes());
        bytes.extend(self.planned_delivery.to_bytes());
        bytes.extend((self.legs.len() as u64).to_be_bytes());
        for leg in &self.legs {
            bytes.extend(leg.yard.to_bytes());
            bytes.extend(leg.run.to_bytes());
            bytes.extend(leg.block.to_bytes());
            bytes.extend(leg.board_at_stop.to_be_bytes());
            bytes.extend(leg.cutoff.to_bytes());
            bytes.extend(leg.planned_depart.to_bytes());
            bytes.extend(leg.planned_arrive.to_bytes());
            match leg.handoff {
                Some(id) => {
                    bytes.push(1);
                    bytes.extend(id.to_bytes());
                }
                None => bytes.push(0),
            }
        }
        Digest::hash(&bytes)
    }
}

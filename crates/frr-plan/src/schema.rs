//! Solver-free, integer-only operating plans and trip identities (§16.4).
//! A certificate is issued over the completed plan body. It never contributes
//! to the body digest that the checker and the execution engine exchange.

mod contract;
mod operations;
mod replay;
mod services;

pub use contract::*;
pub use operations::*;
pub use replay::*;
pub use services::*;

pub use frr_core::key::{BlockId, LeadId, TrackEnd, TrackId, YardId};
pub use frr_core::service::{
    BlockTrackAssignment, CustodyOn, HandoffState, IndustryStop, LocalService, WeekTime,
};
pub use frr_core::service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol};
use frr_core::{
    Digest,
    key::{EntityKey, InterchangeId, ShipmentId, ShipperSiteId},
    time::{Tick, TickInterval},
};
pub use frr_crew::CrewPlanRef;
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderId(pub Digest);

/// A commercially authorized order. The shipment record owns the price and
/// payer, so a car desk cannot accidentally revise either in its trip plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarOrder {
    pub id: OrderId,
    pub site: ShipperSiteId,
    pub shipment: ShipmentId,
    pub car_type: CarTypeId,
    pub count: u16,
    pub window: (Tick, Tick),
    /// None selects the M1 car-type rule. A named rule set needs its own evidence.
    pub suitability: Option<SuitabilityRulesRef>,
}

impl CarOrder {
    /// Preserve the half-open commercial window in acknowledgements and reports.
    pub fn window(&self) -> TickInterval {
        TickInterval {
            start: self.window.0,
            end: self.window.1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanVersionRef {
    pub plan: PlanId,
    pub version: u32,
    pub digest: PlanDigest,
}

/// The agreement revision that selects a physical interchange custody event.
/// A planned eligibility time is not evidence that this trigger has occurred.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustodyTrigger {
    pub interchange: InterchangeId,
    pub rule_version: u32,
    pub on: CustodyOn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TripLeg {
    pub yard: YardId,
    pub block: BlockId,
    pub service: ServiceSymbol,
    pub run_day: DayIndex,
    pub run: ServiceRun,
    pub board_at_stop: u16,
    pub cutoff: Tick,
    pub planned_depart: Tick,
    pub planned_arrive: Tick,
    /// Interchange at which this leg delivers to the next carrier.
    pub handoff: Option<InterchangeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServicePromiseId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
    /// The existing v1 execution identity uses the full dated ServiceRun.
    /// The redundant service and operating weekday are checked against the
    /// calendar witness at admission. Evidence indices never enter this digest.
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

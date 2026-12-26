//! Operating commitments, power, empty cars and resource continuity.
use super::{
    BlockId, CarTypeId, DayIndex, HandoffPoint, InterchangeId, LeadId, NodeRef, ServicePromiseId,
    ServiceRun, ServiceSymbol, ShipmentId, ShipperSiteId, Tick, TrackId, WeekTime, YardId,
};
pub use frr_core::service::OwnerClass;
use frr_core::{
    Blake3,
    key::{EntityKey, EventKey, PartyId, RailroadId},
};
pub use frr_crew::hos::LocRef;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

pub type EventRef = EventKey;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FuelPadId(pub u32);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommitmentRef(pub Blake3);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PositioningLegRef(pub Blake3);

/// Named capacity comes from the scenario registry. Physical resources
/// retain the same identifiers used in the yard and on the road.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ResourceRef {
    Employee(EntityKey),
    Power(EntityKey),
    Track(TrackId),
    Lead(LeadId),
    Registered(Blake3),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum NoItinerary {
    MissingConnection {
        at: YardId,
        after: Option<ServiceRun>,
        next_eligible: Option<(ServiceRun, Tick)>,
    },
    MissingHandoff {
        interchange: InterchangeId,
        next_eligible: Option<(ServiceRun, Tick)>,
    },
    CutoffPassed {
        block: BlockId,
        cutoff: Tick,
        next_eligible: Option<(ServiceRun, Tick)>,
    },
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServicePromise {
    pub id: ServicePromiseId,
    pub shipment: ShipmentId,
    pub recipient: PartyId,
    pub carrier: RailroadId,
    pub scope: PromiseScope,
    pub original: PromiseWindow,
    pub source: EventRef,
    pub amendments: Vec<PromiseAmendment>,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PromiseScope {
    CarrierLeg {
        from: HandoffPoint,
        to: HandoffPoint,
    },
    EndToEnd,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PromiseWindow {
    Eta(Tick),
    Window { from: Tick, to: Tick },
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromiseAmendment {
    pub cause: AmendmentCause,
    pub window: PromiseWindow,
    pub evidence: EventRef,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AmendmentCause {
    ShipperRequest,
    ShipperFailure,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyDistributionPolicy {
    pub pools: Vec<PoolRule>,
    pub horizon_days: u16,
    pub bucket_ms: Tick,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoolRule {
    pub owner: OwnerClass,
    pub car_types: Vec<CarTypeId>,
    pub may_serve: Vec<ShipperSiteId>,
    pub return_to: Option<NodeRef>,
    pub conditioning: Vec<ResourceRef>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerPlan {
    pub cycles: Vec<LocoCycle>,
    pub fueling: Vec<FuelStop>,
    pub shop: Vec<ShopWindow>,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocoCycle {
    pub consist: ConsistType,
    pub legs: Vec<(ServiceSymbol, DayIndex)>,
    pub sets: u16,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsistType {
    /// Registered locomotive class and count in one set.
    pub mix: SmallVec<[(u16, u8); 4]>,
    pub dp: bool,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FuelStop {
    pub service: ServiceSymbol,
    pub at: FuelPadId,
    pub min_ml_after: i64,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopWindow {
    pub shop: NodeRef,
    pub from: WeekTime,
    pub to: WeekTime,
    pub sets: u16,
}

/// Quantity is held for the half-open interval [from, to).
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceClaim {
    pub resource: ResourceRef,
    pub from: Tick,
    pub to: Tick,
    pub qty: u32,
    pub by: ClaimSource,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ClaimSource {
    Occurrence(ServiceRun),
    Commitment(CommitmentRef),
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimConflict {
    pub resource: ResourceRef,
    pub overlap: (Tick, Tick),
    pub contributors: Vec<ClaimSource>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceChain {
    pub resource: ResourceRef,
    /// Evidenced initial location and first availability.
    pub start: (LocRef, Tick),
    pub links: Vec<ChainLink>,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChainLink {
    pub from: ClaimSource,
    pub to: ClaimSource,
    pub positioning: Option<PositioningLegRef>,
    pub turnaround: Tick,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContinuityFailure {
    pub resource: ResourceRef,
    pub release_at: LocRef,
    pub next_start_at: LocRef,
    pub earliest_feasible_start: Option<Tick>,
    pub contributors: [ClaimSource; 2],
}

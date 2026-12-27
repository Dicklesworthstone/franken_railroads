//! A single disclosed belief cut or a single evaluator cut. No solver
//! model, credentials or second view are reachable from the checker.
use super::flow::{self, FlowFault, FlowModel, FlowReceipt};
use crate::schema::{
    ActivationPolicy, CarOrder, CarTypeId, CheckInputDigest, CheckViewRef, DayIndex, FuelPadId,
    NodeRef, OperatingPlanBody, PlanVersionRef, ResourceClaim, ResourceRef, ServiceSymbol, TrackId,
    TripPlan, WeekTime, YardId,
};
use frr_core::{
    Digest,
    key::{EntityKey, SegId, ShipperSiteId},
    time::{Tick, TickInterval},
};
use serde::{Serialize, Serializer};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum View {
    Belief { rev: CheckViewRef },
    Truth,
}

/// All facts are authoritative for this cut only. The producer supplies
/// the live incumbent and resolved activation independently of the draft.
#[derive(Clone, Debug, Serialize)]
pub struct CheckInput {
    pub world: Digest,
    pub view: View,
    pub checkpoint: Digest,
    pub incumbent: PlanVersionRef,
    pub frontier: Tick,
    pub activation_policy: ActivationPolicy,
    pub activation: Tick,
    pub services: Vec<ServiceFacts>,
    pub shop_bookings: Vec<ShopBooking>,
    pub commitments: Vec<CustomerCommitment>,
    pub handoffs: Vec<Delivery>,
    pub suitability: Vec<(CarTypeId, u16)>,
    pub assignments: Vec<Assignment>,
    pub traffic: Vec<Traffic>,
    pub active_trips: Vec<TripPlan>,
    pub flows: Vec<FlowSubmission>,
    pub supply: Vec<Supply>,
    pub claims: Vec<ResourceClaim>,
}

impl CheckInput {
    pub fn digest(&self) -> CheckInputDigest {
        CheckInputDigest(Digest::hash(
            &serde_json::to_vec(&("frr.plan.input/v1", self)).expect("ordered integer plan facts"),
        ))
    }

    pub(super) fn applies(&self, body: &OperatingPlanBody, view: View) -> bool {
        self.world == body.world
            && self.view == view
            && self.incumbent == body.expected_incumbent
            && self.activation_policy == body.activation
            && self.activation > self.frontier
            && (body.valid.0..body.valid.1).contains(&self.activation)
            && !matches!(body.activation, ActivationPolicy::AtTick(t) if t != self.activation)
    }
}

/// Physical limits and ordered vehicles for one declared service.
#[derive(Clone, Debug, Serialize)]
pub struct ServiceFacts {
    pub symbol: ServiceSymbol,
    pub train: EntityKey,
    pub clearances: Vec<Clearance>,
    pub consist: Vec<Vehicle>,
    pub route: Vec<RouteSegment>,
    /// Static segment scope of the applicable operating rights. The dated
    /// traversal and activity predicate belongs to the operating-leg checker.
    pub authorized: Vec<SegId>,
    pub covered_districts: Vec<u32>,
    pub duties: Vec<Duty>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub enum TrackUse {
    Meet,
    Departure(YardId),
    Receiving(YardId),
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Clearance {
    pub resource: EntityKey,
    pub track: TrackId,
    pub role: TrackUse,
    pub clear_mm: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum Position {
    Locomotive { class: u16 },
    Occupied,
    Ordinary,
    H1,
    H2,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Vehicle {
    pub key: EntityKey,
    pub position: Position,
    pub length_mm: u64,
    pub gross_kg: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteSegment {
    pub segment: SegId,
    pub length_mm: u64,
    pub classes: Vec<u16>,
    pub distributed_power: bool,
    pub pad_after: Option<FuelPadId>,
}

/// Calendar-resolved shop work for one declared reservation. The owner
/// resolves the local labels, since a service week is not a fixed offset
/// from the simulation epoch. Each set names the locomotives it takes out.
#[derive(Clone, Debug, Serialize)]
pub struct ShopBooking {
    pub declaration: crate::schema::ShopWindow,
    pub interval: TickInterval,
    pub sets: Vec<Vec<EntityKey>>,
}

/// An assignment's physical and elapsed-time limits. Shop reservations
/// are the dated unavailability of this particular locomotive.
#[derive(Clone, Debug, Serialize)]
pub struct Duty {
    pub locomotive: EntityKey,
    pub day: DayIndex,
    pub window: TickInterval,
    pub fuel_range_mm: u64,
    pub inspection_due: Tick,
    pub shop: Vec<TickInterval>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Assignment {
    pub car: EntityKey,
    pub car_type: CarTypeId,
    pub commodity: u16,
    pub order: CarOrder,
}

#[derive(Clone, Debug, Serialize)]
pub struct Traffic {
    pub car: EntityKey,
    pub car_type: CarTypeId,
    pub commodity: u16,
    pub destination: NodeRef,
    pub path: Vec<YardId>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Delivery {
    pub train: EntityKey,
    pub at: Tick,
    pub window: TickInterval,
    pub track: TrackId,
    pub clear_mm: u64,
    pub occupied_mm: u64,
    pub length_mm: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerCommitment {
    pub customer: EntityKey,
    pub site: ShipperSiteId,
    pub service: ServiceSymbol,
    pub days_per_week: u8,
    pub window: (WeekTime, WeekTime),
}

#[derive(Clone, Debug, Serialize)]
pub struct Supply {
    pub resource: ResourceRef,
    pub window: TickInterval,
    pub quantity: u32,
}

/// The owner supplies the complete network. The submitted digest and
/// allocation come from the solver and are never used to construct it.
#[derive(Clone, Debug, Serialize)]
pub struct FlowSubmission {
    #[serde(serialize_with = "model_id")]
    pub network: FlowModel,
    pub submitted_model: Digest,
    pub solver_status: String,
    pub flows: Vec<i64>,
    pub objective: i128,
    pub potentials: Option<Vec<i64>>,
}

fn model_id<S: Serializer>(network: &FlowModel, s: S) -> Result<S::Ok, S::Error> {
    network.digest().serialize(s)
}

impl FlowSubmission {
    pub fn certify(&self) -> Result<FlowReceipt, FlowFault> {
        flow::check_flow(
            &self.network,
            self.submitted_model,
            &self.flows,
            self.objective,
            self.potentials.as_deref(),
        )
    }
}

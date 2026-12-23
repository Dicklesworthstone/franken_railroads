//! A second sale of one reported empty. The first physical program must
//! drain before this bounded local pickup. Its roster, assignments, yard
//! anchor, crew releases, fuel and locomotive availability remain binding.
mod decision;
pub(crate) use decision::DeliveredSupply;
mod dispatch;
mod market;
mod resources;
mod view;

use super::*;
use crate::assign_car_orders::{Inventory, Reporter};
use frr_core::{
    key::{EventKey, PartyId, Phase, RailroadId, ShipperSiteId, YardId},
    quantity::{DurationMs, Kg},
    service::MechanicalDisposition,
};
use frr_econ::{
    billing::Detention,
    shipment::{ShipmentRecord, instructions::LoadedCar},
};
use frr_kernel::{
    movement::{CrewCoverage, CrewDutyJournal, MovementReplay},
    unloading::{EmptyRelease, ReloadJob, UnloadingReplay},
};
use frr_plan::{check::itinerary::CarryingLeg, schema::ServicePromiseId};
use frr_plan_solve::car_order::{CarAssignment, EmptyCar, OrderRequest, StockState};

pub(super) const SCHEMA: &str = "frr.boarding-recovery-snapshot/v4";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    pub(super) car: u64,
    site: ShipperSiteId,
    decision_ms: Tick,
    pub(super) decision_sequence: u64,
    retry_ms: Tick,
    pub(super) orders: Vec<Order>,
    loading_ms: u64,
    payload_kg: u64,
    service: String,
    train: u64,
    power_unit: u64,
    turnaround_ms: u64,
    crew_terms: Value,
    unloading: Work,
    updated_inventory: Option<Inventory>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Order {
    shipper: PartyId,
    request: u64,
    priority: u32,
    pub(super) promise: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Work {
    site: ShipperSiteId,
    setout_ms: u64,
    spot_ms: u64,
    unload_ms: u64,
    report_lag_ms: u64,
}

type Orders = BTreeMap<(PartyId, u64), ShipmentRecord>;

/// Only after committed loading and an accepted shipping instruction.
pub(super) struct Shipment {
    pub(super) key: (PartyId, u64),
    pub(super) loaded: LoadedCar,
    pub(super) assignment: Digest,
    pub(super) promise: u64,
    pub(super) itinerary: Digest,
    pub(super) revision: u16,
    pub(super) arrival: Option<EventKey>,
    pub(super) detention: Option<Detention>,
}

struct Booking {
    job: ReloadJob,
    facts: EmptyCar,
    assignment: CarAssignment,
    request: OrderRequest,
    movement: CarryingLeg,
    record: ShipmentRecord,
}

pub(super) struct Context<'a> {
    program: &'a Program,
    resolved: &'a commercial::Resolved,
    source: &'a unloading::Prepared,
    physical: &'a physical::Prepared,
    onward: &'a onward::Prepared,
    reporter: Reporter<'a>,
    input: Digest,
    at_decision: FreightSession,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    decision: Option<EventKey>,
    release: Option<EventKey>,
    assignment: Option<Digest>,
    loading: Option<Digest>,
    boarding: Option<Digest>,
    movement: Option<Digest>,
    destination: Option<Digest>,
    prefix: Digest,
}

pub(super) struct View {
    pub(super) saved: Saved,
    pub(super) report: Value,
    pub(super) pending: bool,
    pub(super) shipment: Option<Shipment>,
    pub(super) duties: Vec<CrewDutyJournal>,
    pub(super) coverage: Vec<CrewCoverage>,
    pub(super) fuel: Option<(fuel::Continuation, fuel::View)>,
    inventory: Option<Value>,
    car: u64,
}

fn digest(value: impl Serialize) -> Result<Digest, String> {
    serde_json::to_vec(&value)
        .map(|bytes| Digest::hash(&bytes))
        .map_err(|e| format!("return binding: {e}"))
}

impl<'a> Context<'a> {
    pub(super) fn prepare(
        scenario: &'a Scenario,
        reporter: Reporter<'a>,
        input: Digest,
        earlier: &input::Prepared,
        reports: &[MissReport],
        stages: (
            Option<&'a physical::Prepared>,
            Option<&'a onward::Prepared>,
            Option<&'a unloading::Prepared>,
        ),
    ) -> Result<Option<Self>, String> {
        let Some(program) = &scenario.returned else {
            return Ok(None);
        };
        let (Some(physical), Some(onward), Some(source)) = stages else {
            return Err(
                "returned pickup requires the physical onward and unloading history".into(),
            );
        };
        let resolved = scenario
            .resolved
            .as_ref()
            .ok_or("return has no commercial book")?;
        let mut at_decision = FreightSession::new(
            earlier.input.clone(),
            earlier.releases.clone(),
            reports.to_vec(),
        )
        .map_err(|e| format!("return planning inputs: {e:?}"))?;
        at_decision
            .advance_until(program.decision_ms)
            .map_err(|e| format!("return planning cut: {e:?}"))?;
        Ok(Some(Self {
            program,
            resolved,
            source,
            physical,
            onward,
            reporter,
            input,
            at_decision,
        }))
    }

    /// Replaying this bounded continuation from its authenticated upstream
    /// prefix checks even intermediate cuts (e.g. a car on the loading spot).
    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if self.advance(until)?.saved != *saved {
            return Err("return checkpoint differs from the committed cycle prefix".into());
        }
        Ok(())
    }
}

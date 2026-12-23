//! Fill named car orders with checked empty and loaded train reservations.
//! These are plans over supplied reports, never evidence of physical loading.
pub(crate) mod bundles;
pub(crate) mod interventions;
pub(crate) mod timing;
pub(crate) mod warning;

use crate::{
    dispatch_freight::{Capacity, CapacityTable, capacity_table, run_scenario_command},
    plan_trip::{DatedGraph, Timetable, gap_report, occurrence},
};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{EntityKey, EntityKindRegistry, ShipmentId, ShipperSiteId, YardId},
    quantity::DurationMs,
    service::MechanicalDisposition,
    time::Tick,
};
use frr_plan::schema::{PlanVersionRef, ServicePromiseId};
use frr_plan_solve::{
    booking::{Section, SectionUse},
    car_order::{
        CandidateRefusal, CarOrderBook, EmptyCar, OrderOutcome, OrderRequest, OrderResult,
        StockState,
    },
    itinerary::CheckedTrip,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::ExitCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    timetable: Timetable,
    capacities: Vec<Capacity>,
    inventory: Vec<Inventory>,
    batches: Vec<Batch>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Inventory {
    car: u64,
    car_type: u32,
    yard: u32,
    available_ms: i64,
    reported_ms: i64,
    stock: Stock,
    mechanical: Mechanical,
    may_serve: Vec<u64>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Stock {
    EmptyAvailable,
    Loaded,
    Assigned,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Mechanical {
    InService,
    Held,
    RepairOnly,
    Unresolved,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    at_ms: i64,
    orders: Vec<Order>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    id: u64,
    priority: u32,
    site: u64,
    shipment: u64,
    promise: u64,
    car_type: u32,
    count: u16,
    loading_yard: u32,
    destination: u32,
    window_start_ms: i64,
    window_end_ms: i64,
    loading_ms: u64,
    reported_ms: i64,
}

impl Inventory {
    pub(crate) fn facts(&self) -> Result<EmptyCar, String> {
        let kind = EntityKindRegistry::built_in()
            .and_then(|registry| registry.kind(3))
            .map_err(|error| error.to_string())?;
        Ok(EmptyCar {
            car: EntityKey::new_checked(kind, self.car).map_err(|error| error.to_string())?,
            car_type: self.car_type,
            yard: YardId::new(self.yard),
            available_at: Tick::new(self.available_ms),
            reported_at: Tick::new(self.reported_ms),
            stock: match self.stock {
                Stock::EmptyAvailable => StockState::EmptyAvailable,
                Stock::Loaded => StockState::Loaded,
                Stock::Assigned => StockState::Assigned,
            },
            mechanical: match self.mechanical {
                Mechanical::InService => MechanicalDisposition::InService,
                Mechanical::Held => MechanicalDisposition::Held,
                Mechanical::RepairOnly => MechanicalDisposition::RepairOnly,
                Mechanical::Unresolved => MechanicalDisposition::Unresolved,
            },
            may_serve: self
                .may_serve
                .iter()
                .copied()
                .map(ShipperSiteId::new_checked)
                .collect(),
        })
    }
}

impl Order {
    fn request(&self) -> OrderRequest {
        OrderRequest {
            id: self.id,
            priority: self.priority,
            site: ShipperSiteId::new_checked(self.site),
            shipment: ShipmentId::new_checked(self.shipment),
            promise: ServicePromiseId(self.promise),
            car_type: self.car_type,
            count: self.count,
            loading_yard: YardId::new(self.loading_yard),
            destination: YardId::new(self.destination),
            window: (
                Tick::new(self.window_start_ms),
                Tick::new(self.window_end_ms),
            ),
            loading_ms: DurationMs::new(self.loading_ms),
            reported_at: Tick::new(self.reported_ms),
        }
    }
}

pub(crate) struct Reporter<'a> {
    pub(crate) timetable: &'a Timetable,
    pub(crate) dated: &'a DatedGraph,
    pub(crate) capacities: &'a CapacityTable<'a>,
}

// Only the opt-in evaluator timestamps these boundaries. Ordinary
// submissions and assignments use an empty, statically dispatched observer.
#[derive(Clone, Copy)]
enum Stage {
    Parse,
    Prepare,
    Submit,
    Project,
}

impl Reporter<'_> {
    /// Use the same atomic submission and receipt for the observer and for a
    /// desk continuation. This report contains private candidate refusals.
    fn submit(&self, book: &mut CarOrderBook, batch: &Batch) -> Result<Value, String> {
        self.submit_observed(book, batch, &mut |_| {})
    }

    fn submit_observed(
        &self,
        book: &mut CarOrderBook,
        batch: &Batch,
        end: &mut impl FnMut(Stage),
    ) -> Result<Value, String> {
        let requests = batch.orders.iter().map(Order::request).collect::<Vec<_>>();
        let result = book
            .assign(&requests, Tick::new(batch.at_ms))
            .map_err(|error| format!("car orders at {}: {error:?}", batch.at_ms))?;
        end(Stage::Submit);
        let row = json!({
            "at_ms": batch.at_ms,
            "orders": result.orders.iter().map(|order| self.order(order)).collect::<Vec<_>>(),
            "utilization": self.utilization(&result.utilization),
        });
        end(Stage::Project);
        Ok(row)
    }

    fn section(&self, section: Section) -> Value {
        json!({
            "service": self.capacities.names[&section],
            "run": occurrence(section.run),
            "from_stop": section.from_stop,
        })
    }

    fn trip(&self, trip: &CheckedTrip) -> Value {
        json!({
            "legs": self.timetable.checked_legs(self.dated, trip),
            "delivery_ms": trip.trip.planned_delivery.get(),
            "itinerary_digest": trip.receipt.itinerary,
            "checked_path_digest": trip.receipt.checked_path,
        })
    }

    fn utilization(&self, usage: &BTreeMap<Section, SectionUse>) -> Vec<Value> {
        usage
            .iter()
            .map(|(&section, used)| {
                let mut row = self.section(section);
                row["capacity_cars"] = json!(used.capacity);
                row["booked_cars"] = json!(used.booked);
                row["available_cars"] = json!(used.capacity - used.booked);
                row
            })
            .collect()
    }

    fn refusal(&self, refusal: &CandidateRefusal) -> Value {
        match refusal {
            CandidateRefusal::Reserved { order } => json!({
                "reason": "reserved", "order": order.to_string(),
            }),
            CandidateRefusal::ReportUnavailable { reported_at } => json!({
                "reason": "report_unavailable", "reported_ms": reported_at.get(),
            }),
            CandidateRefusal::NotEmpty { stock } => json!({
                "reason": "not_empty", "stock": match stock {
                    StockState::EmptyAvailable => "empty_available",
                    StockState::Loaded => "loaded",
                    StockState::Assigned => "assigned",
                },
            }),
            CandidateRefusal::Mechanical { disposition } => json!({
                "reason": "mechanical", "disposition": match disposition {
                    MechanicalDisposition::InService => "in_service",
                    MechanicalDisposition::Held => "held",
                    MechanicalDisposition::RepairOnly => "repair_only",
                    MechanicalDisposition::Unresolved => "unresolved",
                },
            }),
            CandidateRefusal::CarType { required, actual } => json!({
                "reason": "car_type", "required": required, "actual": actual,
            }),
            CandidateRefusal::SiteNotPermitted { site } => json!({
                "reason": "site_not_permitted", "site": site.get().to_string(),
            }),
            CandidateRefusal::EmptyRoute {
                first_gap,
                reachable_movements,
            }
            | CandidateRefusal::LoadedRoute {
                first_gap,
                reachable_movements,
            } => json!({
                "reason": if matches!(refusal, CandidateRefusal::EmptyRoute { .. }) {
                    "empty_route"
                } else {
                    "loaded_route"
                },
                "first_gap": gap_report(*first_gap), "reachable_movements": reachable_movements,
            }),
            CandidateRefusal::EmptyCapacity { section }
            | CandidateRefusal::LoadedCapacity { section } => json!({
                "reason": if matches!(refusal, CandidateRefusal::EmptyCapacity { .. }) {
                    "empty_capacity"
                } else {
                    "loaded_capacity"
                },
                "full_section": self.section(*section),
            }),
            CandidateRefusal::LoadingWindow {
                earliest_start,
                required_ms,
                window,
            } => json!({
                "reason": "loading_window", "earliest_start_ms": earliest_start.get(),
                "required_ms": required_ms.get(),
                "window_start_ms": window.0.get(), "window_end_ms": window.1.get(),
            }),
        }
    }

    pub(crate) fn order(&self, result: &OrderResult) -> Value {
        let request = &result.request;
        let mut row = json!({
            "order": request.id.to_string(), "priority": request.priority,
            "site": request.site.get().to_string(),
            "shipment": request.shipment.get().to_string(),
            "promise": request.promise.0.to_string(),
            "car_type": request.car_type, "requested_cars": request.count,
            "loading_yard": request.loading_yard.get(), "destination": request.destination.get(),
            "window_start_ms": request.window.0.get(), "window_end_ms": request.window.1.get(),
            "evaluated_at_ms": result.evaluated_at.get(), "replayed": result.replayed,
        });
        match &result.outcome {
            OrderOutcome::AwaitingReport { reported_at } => {
                row["status"] = json!("awaiting_report");
                row["reported_ms"] = json!(reported_at.get());
            }
            OrderOutcome::Planned {
                assignments,
                unfilled,
                rejected,
            } => {
                row["status"] = json!("planned");
                row["assigned_cars"] = json!(assignments.len());
                row["unfilled_cars"] = json!(unfilled);
                row["assignments"] = json!(
                    assignments
                        .iter()
                        .map(|assignment| json!({
                            "car": assignment.car.serial().to_string(),
                            "supplied_ms": assignment.supplied_at.get(),
                            "loading_start_ms": assignment.loading_start.get(),
                            "loaded_ready_ms": assignment.loaded_ready.get(),
                            "empty": assignment.empty.as_ref().map(|trip| self.trip(trip)),
                            "loading_handoff": assignment.loading_handoff.map(|transfer| {
                                let inbound = &self.dated.movements[transfer.inbound];
                                let outbound = &self.dated.movements[transfer.outbound];
                                let handoff = transfer.handoff.expect("checked carrier change");
                                json!({
                                    "inbound_run": occurrence(inbound.board.run()),
                                    "outbound_run": occurrence(outbound.board.run()),
                                    "standard_ms": transfer.standard.get(),
                                    "interchange": handoff.interchange.get(),
                                    "from_carrier": handoff.from.get(),
                                    "to_carrier": handoff.to.get(),
                                    "eligible_ms": handoff.eligible_at.get(),
                                })
                            }),
                            "loaded": self.trip(&assignment.loaded),
                        }))
                        .collect::<Vec<_>>()
                );
                row["rejected"] = json!(
                    rejected
                        .iter()
                        .map(|rejection| {
                            let mut row = self.refusal(&rejection.reason);
                            row["car"] = json!(rejection.car.serial().to_string());
                            row
                        })
                        .collect::<Vec<_>>()
                );
            }
        }
        row
    }
}

fn open_book(
    scenario: &Scenario,
    plan: PlanVersionRef,
    dated: &DatedGraph,
    capacities: &CapacityTable<'_>,
    cut: EvidenceCutId,
) -> Result<CarOrderBook, String> {
    let inventory = scenario
        .inventory
        .iter()
        .map(Inventory::facts)
        .collect::<Result<Vec<_>, _>>()?;
    CarOrderBook::new(
        plan,
        cut,
        dated.movements.clone(),
        dated.transfers.clone(),
        capacities.issued.clone(),
        inventory,
    )
    .map_err(|error| format!("car orders: {error:?}"))
}

fn assign(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    assign_observed(bytes, |_| {})
}

fn assign_observed(bytes: &[u8], mut end: impl FnMut(Stage)) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if scenario.batches.is_empty() {
        return Err("at least one order batch is required".into());
    }
    end(Stage::Parse);
    let (plan, dated) = scenario.timetable.expand()?;
    let capacities = capacity_table(&scenario.timetable, &dated, &scenario.capacities)?;
    let cut = EvidenceCutId::from_digest(Digest::hash(bytes));
    let mut book = open_book(&scenario, plan, &dated, &capacities, cut)?;
    let reporter = Reporter {
        timetable: &scenario.timetable,
        dated: &dated,
        capacities: &capacities,
    };
    let mut batches = Vec::new();
    end(Stage::Prepare);
    for batch in &scenario.batches {
        batches.push(reporter.submit_observed(&mut book, batch, &mut end)?);
    }
    let mut requested = 0_u64;
    let mut assigned = 0_u64;
    let orders = book
        .results()
        .map(|result| {
            if let OrderOutcome::Planned { assignments, .. } = &result.outcome {
                requested += u64::from(result.request.count);
                assigned += assignments.len() as u64;
            }
            reporter.order(result)
        })
        .collect::<Vec<_>>();
    let complete = (
        json!({
            "schema": "frr.car-orders/v1", "status": "planned", "reality": "no-claim",
            "scope": "terminal_supply_and_loaded_itineraries",
            "input_digest": cut, "timetable_digest": plan.digest,
            "policy": "ascending_priority_then_order_id;earliest_feasible_supply_then_car",
            "suitability": "declared_site_permission_and_exact_car_type",
            "unique_order_count": orders.len(), "requested_cars": requested,
            "assigned_cars": assigned, "unfilled_cars": requested - assigned,
            "orders": orders, "batches": batches,
            "utilization": reporter.utilization(book.utilization()),
        }),
        ExitCode::SUCCESS,
    );
    end(Stage::Project);
    Ok(complete)
}

pub fn run(args: &[String]) -> ExitCode {
    run_scenario_command("assign-car-orders", args, assign)
}

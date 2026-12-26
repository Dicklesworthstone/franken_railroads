//! Compile one reported pool into shipper work and loaded releases.
//! The optimizer chooses the cars. Empty supply is either physically executed
//! or supplied as authored observations, independently of the planning buckets.
mod eligibility;
mod physical;

use super::*;
use crate::assign_car_orders::Inventory;
use crate::fulfill_orders::Pool;
use frr_core::{key::ShipperSiteId, quantity::DurationMs};
use frr_econ::shipment::instructions::{
    AssignedCar, InstructionBook, LoadingEvidence, ShippingInstructions,
};
use frr_gen::performance::{ShortlinePerformance, VehicleClass};
use frr_plan_solve::empty::{
    loading::{LoadingSite, MoveReport, execute},
    orders::{CarOrderDemand, ShortfallReason, bind_orders},
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(in crate::run_freight) struct Supply {
    pool: Pool,
    inventory: Option<Vec<Inventory>>,
    loading_sites: Vec<Site>,
    #[serde(default)]
    move_reports: Vec<Movement>,
    physical_moves: Option<physical::Program>,
    instructions: Vec<Instructions>,
    pub(in crate::run_freight) train: String,
    pub(in crate::run_freight) handling_ms: u64,
    pub(in crate::run_freight) report_lag_ms: u64,
    /// Delivery delay for loading-completion reports, separate from the
    /// boarding-miss report lag used during downstream service recovery.
    #[serde(default)]
    loading_report_lag_ms: u64,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Site {
    site: ShipperSiteId,
    spots: u16,
    spot_ms: u64,
    load_ms: u64,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Movement {
    movement: u64,
    departed_ms: Tick,
    arrived_ms: Tick,
}

/// Standing instruction for every filled car of one accepted request. The
/// simulated shipper issues it only after loading. One service promise can
/// cover multiple cars, always on the same shipment and with the same due date.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Instructions {
    shipper: PartyId,
    request: u64,
    payer: PartyId,
    destination: u32,
    unfilled_penalty_cents: u64,
    instruction_delay_ms: u64,
    promise: u64,
    priority: u32,
    promised_delivery_ms: Tick,
    load_kg: Option<u64>,
}

impl Supply {
    pub(super) fn compile(
        &self,
        out: &mut Resolved,
        epoch: ScenarioEpoch,
        source: Option<&super::super::physical::Scenario>,
        fuel_period_ends: &[Tick],
    ) -> Result<Vec<Load>, String> {
        if self.physical_moves.is_some() && !self.move_reports.is_empty() {
            return Err(
                "physical empty supply cannot override arrivals with authored move reports".into(),
            );
        }
        let cut = self.pool.planning_at_ms;
        let (mut graph, mut stock, sites) = self.pool.supply()?;
        out.pool = stock.iter().map(|c| c.car.serial()).collect();
        if let Some(reports) = &self.inventory {
            eligibility::screen(
                reports,
                &mut graph,
                &mut stock,
                out,
                cut,
                self.pool.car_type,
            )?;
        }
        let mut requests = BTreeMap::new();
        let mut demands = Vec::new();
        for row in &self.instructions {
            let record = out
                .records
                .get(&(row.shipper, row.request))
                .ok_or("supply instructions need an acknowledged request")?;
            if record.ack.committed_by.t > cut {
                return Err("supply planning precedes the order acknowledgement".into());
            }
            if row.payer != record.quote.rfq.shipper
                || row.destination != record.quote.rfq.lane.destination
                || !record
                    .quote
                    .terms
                    .service_window
                    .contains(row.promised_delivery_ms)
            {
                return Err(
                    "instructions differ from the accepted payer, destination or service window"
                        .into(),
                );
            }
            if requests.insert(record.ack.order, (row, record)).is_some() {
                return Err("repeated instructions for one order".into());
            }
            demands.push(CarOrderDemand {
                order: record.order,
                unfilled_penalty: row.unfilled_penalty_cents,
            });
        }
        if requests.len() != out.records.len() || requests.is_empty() {
            return Err("supply needs one instruction per acknowledged order".into());
        }
        let bound = bind_orders(
            &demands,
            &sites,
            self.pool.car_type,
            cut,
            &self.pool.policy(),
        )
        .map_err(|e| format!("supply binding: {e:?}"))?;
        for binding in bound.bindings().values() {
            let record = requests[&binding.order.id.0].1;
            if binding.yard.get() != record.quote.rfq.lane.origin {
                return Err("supply site yard differs from the accepted origin".into());
            }
        }
        let allocation = bound
            .allocate(&graph, &stock)
            .map_err(|e| format!("supply allocation: {e:?}"))?;
        let plan = allocation.plan();
        let mut books = BTreeMap::new();
        let mut orders = Vec::new();
        let mut unfilled = 0_u64;
        for row in bound
            .resolve(&allocation)
            .map_err(|e| format!("supply resolution: {e:?}"))?
        {
            let assigned: Vec<_> = row
                .cars
                .iter()
                .map(|c| AssignedCar {
                    car: c.car,
                    planned_supply_ms: c.at,
                })
                .collect();
            let record = requests[&row.order.id.0].1;
            let book = InstructionBook::new(*record, &assigned).map_err(|e| e.to_string())?;
            books.insert(row.order.id.0, book);
            unfilled += u64::from(row.unfilled);
            orders.push(json!({
                "order":row.order.id.0, "shipment":row.order.shipment.get().to_string(),
                "site":row.order.site,"yard":row.yard.get(),"requested":row.order.count,
                "unfilled":row.unfilled, "reason":row.reason.map(|reason| match reason {
                    ShortfallReason::NoBucketInHorizon => "no_bucket_in_horizon",
                    ShortfallReason::UnfilledByPlan => "unfilled_by_plan",
                }),
                "assignments":row.cars.iter().map(|c|json!({"car":c.car.serial().to_string(),
                    "planned_ms":c.at})).collect::<Vec<_>>()
            }));
        }
        let objective = plan
            .receipt
            .objective
            .checked_add(bound.outside_penalty())
            .ok_or("supply objective overflow")?;
        out.events.push((cut,json!({
            "kind":"empty_allocation","pool":graph.pool.to_string(),
            "binding":bound.binding_digest(),"model":plan.receipt.model,"flow":plan.receipt.witness,
            "planning_cost_cents":objective.to_string(),"orders":orders,"unfilled":unfilled,
            "movement_basis":if self.physical_moves.is_some(){"physical_replay"}else{"authored_reports"}
        })));

        let stations = self
            .loading_sites
            .iter()
            .map(|s| LoadingSite {
                site: s.site,
                spots: s.spots,
                spot_ms: s.spot_ms,
                load_ms: s.load_ms,
            })
            .collect::<Vec<_>>();
        let (mut reports, movement_source) = if let Some(program) = &self.physical_moves {
            let executed = program.execute(
                &bound,
                &allocation,
                &graph,
                source.ok_or("physical empty supply needs the loaded physical scenario")?,
                epoch,
                fuel_period_ends,
            )?;
            out.empty_supply_until = executed.cleared;
            out.empty_resources = executed.resources;
            out.events.extend(executed.events);
            (executed.reports, executed.source)
        } else {
            (
                self.move_reports
                    .iter()
                    .map(|m| MoveReport {
                        movement: m.movement,
                        departed: m.departed_ms,
                        arrived: m.arrived_ms,
                    })
                    .collect::<Vec<_>>(),
                None,
            )
        };
        reports.sort_unstable_by_key(|r| r.movement);
        let jobs = execute(&bound, &allocation, &stations, &reports).map_err(|e| e.to_string())?;
        let mut site_keys: Vec<_> = stations
            .iter()
            .map(|s| (s.site, s.spots, s.spot_ms, s.load_ms))
            .collect();
        site_keys.sort_unstable();
        let move_keys: Vec<_> = reports
            .iter()
            .map(|r| (r.movement, r.departed, r.arrived))
            .collect();
        let mut named_stock: Vec<_> = stock.iter().map(|c| (c.car, c.yard)).collect();
        named_stock.sort_unstable();
        let mut source_prefix = b"frr.run-freight/loading/v2\0".to_vec();
        serde_json::to_writer(
            &mut source_prefix,
            &(
                bound.binding_digest(),
                plan.receipt.model,
                plan.receipt.witness,
                site_keys,
                move_keys,
                named_stock,
                &allocation.named().movements,
                self.loading_report_lag_ms,
                (self.physical_moves.is_some(), movement_source),
            ),
        )
        .map_err(|e| format!("loading source inputs: {e}"))?;
        source_prefix.push(0);
        for report in &reports {
            if self.physical_moves.is_some() {
                continue;
            }
            let manifest = allocation.named().movements[&report.movement]
                .iter()
                .map(|car| car.serial().to_string())
                .collect::<Vec<_>>();
            for (at, kind) in [
                (report.departed, "empty_departure_report"),
                (report.arrived, "empty_arrival_report"),
            ] {
                out.events.push((
                    at,
                    json!({"kind":kind,"movement":report.movement,"cars":manifest,
                        "basis":"authored_report"}),
                ));
            }
        }
        // Use the same fixed lading as the synthetic physical roster.
        let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
        let kg = model
            .vehicle_mass_kg(VehicleClass::LoadedCar)
            .get()
            .checked_sub(model.vehicle_mass_kg(VehicleClass::EmptyCar).get())
            .ok_or("loaded mass below tare")?;
        let mut loads = Vec::with_capacity(jobs.len());
        for job in jobs {
            let (row, record) = requests[&job.order.id.0];
            let car = job.car.serial();
            let reported = job
                .ready
                .checked_add(DurationMs::new(self.loading_report_lag_ms))
                .map_err(|e| e.to_string())?;
            let released = reported
                .checked_add(DurationMs::new(row.instruction_delay_ms))
                .map_err(|e| e.to_string())?;
            // A car has one loading cycle in this pool. Its two local
            // events have distinct sequences even for a zero-delay reply.
            let recorded_by = EventKey {
                t: reported,
                round: 0,
                phase: Phase::Yard,
                origin: job.car,
                target: record.ack.committed_by.origin,
                oseq: 0,
            };
            let issued = EventKey {
                t: released,
                phase: Phase::Decision,
                oseq: 1,
                ..recorded_by
            };
            let mut source = source_prefix.clone();
            serde_json::to_writer(
                &mut source,
                &(
                    (
                        job.order.id.0,
                        job.order.shipment,
                        job.order.site,
                        job.order.car_type,
                        job.order.count,
                        job.order.window(),
                    ),
                    job.car,
                    job.planned,
                    job.available,
                    job.spot,
                    job.start,
                    job.placed,
                    job.ready,
                    reported,
                    kg,
                ),
            )
            .map_err(|e| format!("loading source job: {e}"))?;
            let loading = LoadingEvidence {
                shipment: job.order.shipment,
                order: job.order.id.0,
                car: job.car,
                site: job.order.site,
                origin: record.quote.rfq.lane.origin,
                placed_ms: job.placed,
                completed_ms: job.ready,
                load_kg: kg,
                recorded_by,
                source: Digest::hash(&source),
            };
            let instructions = ShippingInstructions {
                shipment: job.order.shipment,
                order: job.order.id.0,
                car: job.car,
                destination: row.destination,
                payer: row.payer,
                load_kg: row.load_kg.unwrap_or(kg),
            };
            let loaded = books
                .get_mut(&job.order.id.0)
                .ok_or("missing shipment instruction book")?
                .instruct(row.shipper, instructions, loading, issued, released)
                .map_err(|e| e.to_string())?;
            if out.loaded.insert(car, loaded).is_some() {
                return Err("one car cannot serve two shipment instructions".into());
            }
            for (at, kind) in [(job.start, "spot_started"), (job.placed, "placed")] {
                out.events.push((
                    at,
                    json!({"kind":kind,"car":car.to_string(),"order":record.ack.order,
                    "site":job.order.site,"spot":job.spot,"available_ms":job.available}),
                ));
            }
            out.events.push((
                reported,
                json!({"kind":"loaded","car":car.to_string(),"order":record.ack.order,
                    "site":job.order.site,"spot":job.spot,"available_ms":job.available,
                    "completed_ms":job.ready,"recorded_by":recorded_by,"source":loading.source}),
            ));
            out.events.push((
                released,
                json!({"kind":"shipping_instructions","car":car.to_string(),
                "shipment":job.order.shipment.get().to_string(),"order":record.ack.order,
                "destination":loaded.destination(),"payer":loaded.payer(),"promise":row.promise.to_string(),
                "load_kg":loaded.load_kg(),"release_id":loaded.identity(),"loading":loaded.loading(),
                "instructions_by":loaded.instructions_by(),"instruction":loaded}),
            ));
            loads.push(Load {
                shipper: row.shipper,
                request: row.request,
                car,
                promise: row.promise,
                priority: row.priority,
                ready_ms: loaded.ready_ms(),
                released_ms: loaded.released_ms(),
                promised_delivery_ms: row.promised_delivery_ms,
                work: Vec::new(),
                detention: None,
            });
        }
        Ok(loads)
    }
}

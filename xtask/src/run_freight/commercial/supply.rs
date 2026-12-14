//! Compile one reported pool into shipper work and loaded releases.
//! The optimizer chooses the cars. Authored empty movement observations
//! constrain actual availability, independently of the planning buckets.
use super::*;
use crate::fulfill_orders::Pool;
use frr_core::{key::ShipperSiteId, quantity::DurationMs};
use frr_plan_solve::empty::{
    loading::{LoadingSite, MoveReport, execute},
    orders::{CarOrderDemand, ShortfallReason, bind_orders},
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(in crate::run_freight) struct Supply {
    pool: Pool,
    loading_sites: Vec<Site>,
    move_reports: Vec<Movement>,
    instructions: Vec<Instructions>,
    pub(in crate::run_freight) train: String,
    pub(in crate::run_freight) handling_ms: u64,
    pub(in crate::run_freight) report_lag_ms: u64,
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
}

impl Supply {
    pub(super) fn compile(&self, out: &mut Resolved) -> Result<Vec<Load>, String> {
        let cut = self.pool.planning_at_ms;
        let (graph, stock, sites) = self.pool.supply()?;
        out.pool = stock.iter().map(|c| c.car.serial()).collect();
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
        let mut orders = Vec::new();
        let mut unfilled = 0_u64;
        for row in bound
            .resolve(&allocation)
            .map_err(|e| format!("supply resolution: {e:?}"))?
        {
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
            "planning_cost_cents":objective.to_string(),"orders":orders,"unfilled":unfilled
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
        let mut reports = self
            .move_reports
            .iter()
            .map(|m| MoveReport {
                movement: m.movement,
                departed: m.departed_ms,
                arrived: m.arrived_ms,
            })
            .collect::<Vec<_>>();
        reports.sort_unstable_by_key(|r| r.movement);
        let jobs = execute(&bound, &allocation, &stations, &reports).map_err(|e| e.to_string())?;
        for report in &reports {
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
                    json!({"kind":kind,"movement":report.movement,"cars":manifest}),
                ));
            }
        }
        let mut loads = Vec::with_capacity(jobs.len());
        for job in jobs {
            let (row, record) = requests[&job.order.id.0];
            let car = job.car.serial();
            let released = job
                .ready
                .checked_add(DurationMs::new(row.instruction_delay_ms))
                .map_err(|e| e.to_string())?;
            for (at, kind) in [
                (job.start, "spot_started"),
                (job.placed, "placed"),
                (job.ready, "loaded"),
            ] {
                out.events.push((
                    at,
                    json!({"kind":kind,"car":car.to_string(),"order":record.ack.order,
                    "site":job.order.site,"spot":job.spot,"available_ms":job.available}),
                ));
            }
            out.events.push((
                released,
                json!({"kind":"shipping_instructions","car":car.to_string(),
                "shipment":job.order.shipment.get().to_string(),"order":record.ack.order,
                "destination":row.destination,"payer":row.payer,"promise":row.promise.to_string()}),
            ));
            loads.push(Load {
                shipper: row.shipper,
                request: row.request,
                car,
                promise: row.promise,
                priority: row.priority,
                ready_ms: job.ready,
                released_ms: released,
                promised_delivery_ms: row.promised_delivery_ms,
                work: Vec::new(),
                detention: None,
            });
        }
        Ok(loads)
    }
}

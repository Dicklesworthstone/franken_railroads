//! Position one exchangeable pool of empty freight cars (BD-0097.1).
mod fleet;

use frr_core::{Digest, key::YardId, money::Currency};
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyOrder, EmptyPlan, EmptyYard, SolveFault,
    empties,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    num::NonZeroU64,
    process::ExitCode,
};

const USAGE: &str = "cargo xtask distribute-empties --scenario <scenario.json>";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    pool_id: u64,
    pool_name: String,
    currency: String,
    horizon_buckets: u32,
    bucket_ms: Option<NonZeroU64>,
    yards: Vec<Yard>,
    moves: Vec<Move>,
    orders: Vec<Order>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Yard {
    id: u32,
    name: String,
    initial_cars: u32,
    storage_capacity_cars: u32,
    holding_minor_per_car_bucket: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    id: u64,
    from: u32,
    to: u32,
    depart_bucket: u32,
    arrive_bucket: u32,
    capacity_cars: u32,
    move_minor_per_car: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    id: u64,
    yard: u32,
    first_bucket: u32,
    last_bucket: u32,
    requested_cars: u32,
    penalty_minor_per_unfilled_car: u64,
}

impl Scenario {
    fn inputs(&self) -> Result<EmptyInput, String> {
        if self.pool_name.trim().is_empty() || self.yards.iter().any(|y| y.name.trim().is_empty()) {
            return Err("pool and yard names must be nonempty".into());
        }
        let currency = match self.currency.as_str() {
            "USD" => Currency::Usd,
            "CAD" => Currency::Cad,
            "MXN" => Currency::Mxn,
            _ => return Err("currency must be USD, CAD or MXN".into()),
        };
        let yards = self
            .yards
            .iter()
            .map(|y| EmptyYard {
                yard: YardId::new(y.id),
                initial_cars: y.initial_cars,
                storage_capacity: y.storage_capacity_cars,
                holding_cost: y.holding_minor_per_car_bucket,
            })
            .collect();
        let moves = self
            .moves
            .iter()
            .map(|m| EmptyMove {
                id: m.id,
                from: YardId::new(m.from),
                to: YardId::new(m.to),
                depart: m.depart_bucket,
                arrive: m.arrive_bucket,
                capacity: m.capacity_cars,
                cost: m.move_minor_per_car,
            })
            .collect();
        let orders = self
            .orders
            .iter()
            .map(|o| EmptyOrder {
                id: o.id,
                yard: YardId::new(o.yard),
                first: o.first_bucket,
                last: o.last_bucket,
                count: o.requested_cars,
                unfilled_penalty: o.penalty_minor_per_unfilled_car,
            })
            .collect();
        Ok(EmptyInput {
            pool: self.pool_id,
            currency,
            yards,
            moves,
            orders,
        })
    }

    fn report(&self, plan: &EmptyPlan, input_digest: Digest) -> Value {
        let yards: BTreeMap<_, _> = self.yards.iter().map(|yard| (yard.id, yard)).collect();
        let slots: BTreeMap<_, _> = self.moves.iter().map(|slot| (slot.id, slot)).collect();
        let orders: BTreeMap<_, _> = self.orders.iter().map(|order| (order.id, order)).collect();
        let named_yard = |id: u32| json!({ "id": id, "name": yards[&id].name });

        let mut movements = Vec::new();
        for (&slot_id, &cars) in &plan.moved {
            if cars > 0 {
                let slot = slots[&slot_id];
                movements.push(json!({
                    "move_id": slot_id.to_string(),
                    "cars": cars,
                    "from": named_yard(slot.from),
                    "to": named_yard(slot.to),
                    "depart_bucket": slot.depart_bucket,
                    "arrive_bucket": slot.arrive_bucket,
                }));
            }
        }

        let mut deliveries = Vec::new();
        for (&(order_id, bucket), &cars) in &plan.filled {
            deliveries.push(json!({
                "order_id": order_id.to_string(),
                "yard": named_yard(orders[&order_id].yard),
                "bucket": bucket,
                "cars": cars,
            }));
        }

        let mut shortfalls = Vec::new();
        for (&order_id, &unfilled_cars) in &plan.unfilled {
            if unfilled_cars > 0 {
                shortfalls.push(json!({
                    "order_id": order_id.to_string(),
                    "yard": named_yard(orders[&order_id].yard),
                    "unfilled_cars": unfilled_cars,
                }));
            }
        }

        let mut closing_stock = Vec::new();
        for (&yard, &cars) in &plan.closing_stock {
            if cars > 0 {
                closing_stock.push(json!({ "yard": named_yard(yard.get()), "cars": cars }));
            }
        }

        let mut intervals_by_yard: BTreeMap<YardId, Vec<Value>> = BTreeMap::new();
        for hold in &plan.holds {
            let interval = json!({
                "start_bucket": hold.first,
                "end_bucket": hold.end,
                "cars": hold.cars,
            });
            intervals_by_yard
                .entry(hold.yard)
                .or_default()
                .push(interval);
        }
        let holds: Vec<_> = intervals_by_yard.into_iter().map(|(yard, intervals)| {
            json!({ "yard": named_yard(yard.get()), "intervals": intervals })
        }).collect();

        let initial_cars: u64 = self
            .yards
            .iter()
            .map(|yard| u64::from(yard.initial_cars))
            .sum();
        let requested_cars: u64 = self
            .orders
            .iter()
            .map(|order| u64::from(order.requested_cars))
            .sum();
        let delivered_cars: u64 = plan.filled.values().copied().map(u64::from).sum();
        let unfilled_cars: u64 = plan.unfilled.values().copied().map(u64::from).sum();
        let closing_cars: u64 = plan.closing_stock.values().copied().map(u64::from).sum();

        json!({
            "schema": "frr.empty-distribution/v1",
            "status": "planned",
            "reality": "no-claim",
            "pool": { "id": self.pool_id.to_string(), "name": self.pool_name },
            "currency": self.currency,
            "horizon_buckets": self.horizon_buckets,
            "bucket_ms": plan.bucket_ms,
            "input_digest": input_digest,
            "model_digest": plan.receipt.model,
            "flow_digest": plan.receipt.witness,
            "total_cost_minor": plan.receipt.objective.to_string(),
            "cost_minor": {
                "movement": plan.costs.movement.to_string(),
                "holding": plan.costs.holding.to_string(),
                "unfilled_orders": plan.costs.shortfall.to_string(),
            },
            "cars": {
                "initial": initial_cars,
                "closing": closing_cars,
                "requested": requested_cars,
                "delivered": delivered_cars,
                "unfilled": unfilled_cars,
            },
            "movements": movements,
            "deliveries": deliveries,
            "shortfalls": shortfalls,
            "closing_stock": closing_stock,
            "holds": holds,
        })
    }
}

fn distribute(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    #[derive(Deserialize)]
    struct Shape {
        pools: Option<serde::de::IgnoredAny>,
    }
    let shape: Shape = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if shape.pools.is_some() {
        return fleet::distribute(bytes);
    }
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let input = scenario.inputs()?;
    let digest = Digest::hash(bytes);
    let policy = EmptyDistributionPolicy {
        horizon_buckets: scenario.horizon_buckets,
        bucket_ms: scenario.bucket_ms,
    };
    match empties(&input, &policy) {
        Ok(plan) => Ok((scenario.report(&plan, digest), ExitCode::SUCCESS)),
        Err(SolveFault::Infeasible) => Ok((
            json!({
                "schema": "frr.empty-distribution/v1",
                "status": "infeasible",
                "input_digest": digest,
                "pool": { "id": scenario.pool_id.to_string(), "name": scenario.pool_name },
            }),
            ExitCode::from(3),
        )),
        Err(SolveFault::Checker(fault)) => Ok((
            json!({
                "schema": "frr.empty-distribution/v1",
                "status": "checker_failure",
                "input_digest": digest,
                "fault": format!("{fault:?}"),
            }),
            ExitCode::FAILURE,
        )),
        Err(fault) => Err(format!("empty distribution: {fault:?}")),
    }
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("distribute-empties: read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match distribute(&bytes) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("distribute-empties: {e}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(e) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("distribute-empties: write report: {e}");
        return ExitCode::FAILURE;
    }
    status
}

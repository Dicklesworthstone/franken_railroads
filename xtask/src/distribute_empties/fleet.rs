//! Multi-pool scenario adapter for the empty-car planner.
use super::{Move, Order, Scenario, Yard};
use frr_core::{Digest, key::YardId};
use frr_plan::check::consist_load::{CarSize, Load};
use frr_plan_solve::{
    empty::{EmptyDistributionPolicy, SolveFault},
    route::{RoutingFault, RoutingPool, SharedSlot, route_strata},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, num::NonZeroU64, process::ExitCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fleet {
    currency: String,
    horizon_buckets: u32,
    bucket_ms: Option<NonZeroU64>,
    shared_moves: Vec<Slot>,
    pools: Vec<Pool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    id: u64,
    from: u32,
    to: u32,
    depart_bucket: u32,
    arrive_bucket: u32,
    capacity_cars: u32,
    capacity_mm: u64,
    capacity_kg: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pool {
    pool_id: u64,
    pool_name: String,
    priority: u32,
    car_length_mm: NonZeroU64,
    car_gross_kg: NonZeroU64,
    yards: Vec<Yard>,
    eligible_moves: Vec<Offer>,
    orders: Vec<Order>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offer {
    move_id: u64,
    limit_cars: Option<u32>,
    move_minor_per_car: u64,
}

pub(super) fn distribute(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let fleet: Fleet = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let slots: Vec<_> = fleet
        .shared_moves
        .into_iter()
        .map(|s| SharedSlot {
            id: s.id,
            from: YardId::new(s.from),
            to: YardId::new(s.to),
            depart: s.depart_bucket,
            arrive: s.arrive_bucket,
            capacity: Load {
                cars: s.capacity_cars,
                length_mm: s.capacity_mm,
                gross_kg: s.capacity_kg,
            },
        })
        .collect();
    let by_id: BTreeMap<_, _> = slots.iter().map(|s| (s.id, s)).collect();
    let policy = EmptyDistributionPolicy {
        horizon_buckets: fleet.horizon_buckets,
        bucket_ms: fleet.bucket_ms,
    };
    let mut scenarios = BTreeMap::new();
    let mut pools = Vec::new();
    for p in fleet.pools {
        let moves = p
            .eligible_moves
            .into_iter()
            .map(|offer| {
                let slot = by_id
                    .get(&offer.move_id)
                    .ok_or_else(|| format!("unknown eligible move {}", offer.move_id))?;
                Ok(Move {
                    id: slot.id,
                    from: slot.from.get(),
                    to: slot.to.get(),
                    depart_bucket: slot.depart,
                    arrive_bucket: slot.arrive,
                    capacity_cars: offer.limit_cars.unwrap_or(slot.capacity.cars),
                    move_minor_per_car: offer.move_minor_per_car,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let scenario = Scenario {
            pool_id: p.pool_id,
            pool_name: p.pool_name,
            currency: fleet.currency.clone(),
            horizon_buckets: policy.horizon_buckets,
            bucket_ms: policy.bucket_ms,
            yards: p.yards,
            moves,
            orders: p.orders,
        };
        pools.push(RoutingPool {
            priority: p.priority,
            car: CarSize {
                length_mm: p.car_length_mm,
                gross_kg: p.car_gross_kg,
            },
            input: scenario.inputs()?,
        });
        scenarios.insert(p.pool_id, scenario);
    }
    let digest = Digest::hash(bytes);
    let schema = "frr.empty-routing/v1";
    let plan = match route_strata(&pools, &slots, &policy) {
        Ok(plan) => plan,
        Err(RoutingFault::Pool {
            pool,
            fault: SolveFault::Infeasible,
        }) => {
            return Ok((
                json!({
                    "schema":schema, "status":"infeasible_at_priority", "pool_id":pool.to_string(), "input_digest":digest
                }),
                ExitCode::from(3),
            ));
        }
        Err(
            fault @ (RoutingFault::Load(_)
            | RoutingFault::Pool {
                fault: SolveFault::Checker(_),
                ..
            }),
        ) => {
            return Ok((
                json!({
                    "schema":schema, "status":"checker_failure", "fault":format!("{fault:?}"), "input_digest":digest
                }),
                ExitCode::FAILURE,
            ));
        }
        Err(fault) => return Err(format!("pool routing: {fault:?}")),
    };
    let reports: Vec<_> = plan
        .pools
        .iter()
        .map(|(id, result)| scenarios[id].report(result, digest))
        .collect();
    let moves: Vec<_> = plan.used.iter().map(|(id, used)| {
        let cap = by_id[id].capacity;
        json!({"move_id":id.to_string(), "cars":used.cars, "length_mm":used.length_mm, "gross_kg":used.gross_kg,
            "capacity_cars":cap.cars, "capacity_mm":cap.length_mm, "capacity_kg":cap.gross_kg})
    }).collect();
    Ok((
        json!({"schema":schema, "status":"planned", "reality":"no-claim", "input_digest":digest,
        "policy":"ascending_priority_then_pool_id", "currency":fleet.currency, "total_cost_minor":plan.total_minor.to_string(),
        "pools":reports, "shared_moves":moves}),
        ExitCode::SUCCESS,
    ))
}

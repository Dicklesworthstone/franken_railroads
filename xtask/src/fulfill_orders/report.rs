//! Explicit planned supply, with commercial identity preserved at every join.
use super::{commercial::Prepared, input::Scenario};
use frr_core::Digest;
use frr_plan_solve::empty::{
    orders::{BoundOrders, OrderAllocation, OrderSupply, ShortfallReason},
    roster::EmptyCarEnding,
};
use serde_json::{Value, json};

pub(super) fn report(
    scenario: &Scenario,
    commercial: &Prepared,
    bound: &BoundOrders,
    allocation: &OrderAllocation,
    supplied: &[OrderSupply],
    input_digest: Digest,
) -> Result<Value, String> {
    let plan = allocation.plan();
    let named = allocation.named();
    let total = plan
        .receipt
        .objective
        .checked_add(bound.outside_penalty())
        .ok_or("total planning cost overflow")?;
    let mut filled = 0usize;
    let mut unfilled = 0u64;
    let assignments: Vec<_> = supplied
        .iter()
        .map(|s| {
            filled += s.cars.len();
            unfilled += u64::from(s.unfilled);
            let record = &commercial.shipments[&s.order.id.0];
            json!({
                "order": s.order.id.0, "shipment": s.order.shipment.get().to_string(),
                "quote": record.quote.id, "shipper": record.quote.rfq.shipper.get().to_string(),
                "site": s.order.site.get().to_string(), "yard": s.yard.get(),
                "car_type": s.order.car_type, "window": s.order.window,
                "requested_cars": s.order.count, "unfilled_cars": s.unfilled,
                "shortfall_reason": s.reason.map(|reason| match reason {
                    ShortfallReason::NoBucketInHorizon => "no_bucket_in_horizon",
                    ShortfallReason::UnfilledByPlan => "unfilled_by_minimum_cost_plan",
                }),
                "unfilled_planning_cost_cents": s.unfilled_cost.to_string(),
                "cars": s.cars.iter().map(|c| json!({
                    "car": c.car.serial().to_string(), "bucket": c.bucket,
                    "planned_supply_ms": c.at,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut journeys = Vec::new();
    for journey in &named.journeys {
        let mut legs = Vec::new();
        for leg in &journey.legs {
            legs.push(json!({
                "move_id": leg.movement.to_string(), "from": leg.from.get(), "to": leg.to.get(),
                "depart_ms": bound.tick_at(leg.depart_bucket).map_err(|e| format!("{e:?}"))?,
                "arrive_ms": bound.tick_at(leg.arrive_bucket).map_err(|e| format!("{e:?}"))?,
            }));
        }
        let ending = match journey.ending {
            EmptyCarEnding::Delivered {
                order,
                yard,
                bucket,
            } => json!({
                "kind": "assigned", "order": bound.bindings()[&order].order.id.0,
                "yard": yard.get(),
                "planned_supply_ms": bound.tick_at(bucket).map_err(|e| format!("{e:?}"))?,
            }),
            EmptyCarEnding::Stored { yard } => json!({"kind":"stored", "yard":yard.get()}),
        };
        journeys.push(json!({
            "car": journey.car.serial().to_string(), "origin": journey.origin.get(),
            "legs": legs, "ending": ending,
        }));
    }
    Ok(json!({
        "schema": "frr.commercial-empty-supply/v1", "status": "planned",
        "reality": "no-claim", "scope": "synthetic_accepted_orders_and_planned_empty_supply",
        "input_digest": input_digest, "binding_digest": bound.binding_digest(),
        "model_digest": plan.receipt.model, "flow_digest": plan.receipt.witness,
        "planning_at_ms": scenario.planning_at_ms, "bucket_ms": scenario.bucket_ms.get(),
        "horizon_buckets": scenario.horizon_buckets, "pool_id": scenario.pool_id.to_string(),
        "car_type": scenario.car_type, "currency": "USD",
        "accepted_orders": supplied.len(), "assigned_cars": filled, "unfilled_cars": unfilled,
        "initial_cars": named.journeys.len(),
        "commercial_decisions": commercial.outcomes,
        "total_planning_cost_cents": total.to_string(),
        "cost_cents": {
            "movement": plan.costs.movement.to_string(),
            "holding": plan.costs.holding.to_string(),
            "unfilled_in_grid": plan.costs.shortfall.to_string(),
            "outside_grid": bound.outside_penalty().to_string(),
        },
        "assignments": assignments, "car_journeys": journeys,
        "movement_manifests": named.movements.iter().map(|(id, cars)| json!({
            "move_id": id.to_string(),
            "cars": cars.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "closing_stock": named.closing_stock.iter().map(|(yard, cars)| json!({
            "yard": yard.get(),
            "cars": cars.iter().map(|c| c.serial().to_string()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    }))
}

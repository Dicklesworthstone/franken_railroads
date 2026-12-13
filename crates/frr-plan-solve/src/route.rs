//! Route multiple exchangeable empty-car pools on shared dated movement slots.
//! Each pool is optimized against the residual capacity after higher-priority
//! commitments. Yard storage is separately allotted to each pool.
use crate::empty::{EmptyDistributionPolicy, EmptyInput, EmptyPlan, SolveFault, empties};
use frr_core::key::YardId;
use frr_plan::check::consist_load::{CarSize, Load, LoadFault, check_loads};
use std::collections::BTreeMap;

pub struct RoutingPool {
    pub priority: u32,
    pub car: CarSize,
    /// Only eligible moves are supplied. The capacity on each offer is an
    /// additional pool-specific upper bound on that move.
    pub input: EmptyInput,
}

#[derive(Clone, Copy, Debug)]
pub struct SharedSlot {
    pub id: u64,
    pub from: YardId,
    pub to: YardId,
    pub depart: u32,
    pub arrive: u32,
    pub capacity: Load,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RoutingPlan {
    /// In commitment order, increasing (priority, pool id).
    pub pools: Vec<(u64, EmptyPlan)>,
    /// Independently recomputed loads, including unused slots.
    pub used: BTreeMap<u64, Load>,
    pub total_minor: i128,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RoutingFault {
    Invalid(&'static str),
    Pool { pool: u64, fault: SolveFault },
    Load(LoadFault),
    Overflow,
}

/// Costs are exact within each conditional single-pool model. The sum is
/// a feasible policy cost, without a joint optimality guarantee.
pub fn route_strata(
    pools: &[RoutingPool],
    slots: &[SharedSlot],
    policy: &EmptyDistributionPolicy,
) -> Result<RoutingPlan, RoutingFault> {
    let mut shared = BTreeMap::new();
    for slot in slots {
        if slot.depart >= slot.arrive || slot.arrive > policy.horizon_buckets {
            return Err(RoutingFault::Invalid("shared movement timing"));
        }
        if shared.insert(slot.id, slot).is_some() {
            return Err(RoutingFault::Invalid("duplicate shared movement"));
        }
    }
    let first = pools
        .first()
        .ok_or(RoutingFault::Invalid("no routing pools"))?;
    let mut sizes = BTreeMap::new();
    let mut order = Vec::with_capacity(pools.len());
    for pool in pools {
        if sizes.insert(pool.input.pool, pool.car).is_some() {
            return Err(RoutingFault::Invalid("duplicate routing pool"));
        }
        if pool.input.currency != first.input.currency {
            return Err(RoutingFault::Invalid("mixed routing currencies"));
        }
        order.push(pool);
    }
    order.sort_by_key(|p| (p.priority, p.input.pool));

    let capacities: BTreeMap<_, _> = shared
        .iter()
        .map(|(&id, slot)| (id, slot.capacity))
        .collect();
    let mut remaining = capacities.clone();
    let mut plans = Vec::with_capacity(order.len());
    let mut total_minor = 0i128;
    for pool in order {
        let mut input = pool.input.clone();
        let mm = pool.car.length_mm.get();
        let kg = pool.car.gross_kg.get();
        for offer in &mut input.moves {
            let slot = shared
                .get(&offer.id)
                .ok_or(RoutingFault::Invalid("unknown shared movement"))?;
            if (offer.from, offer.to, offer.depart, offer.arrive)
                != (slot.from, slot.to, slot.depart, slot.arrive)
            {
                return Err(RoutingFault::Invalid("inconsistent shared movement"));
            }
            let space = remaining[&offer.id];
            let max_cars = u64::from(space.cars)
                .min(space.length_mm / mm)
                .min(space.gross_kg / kg);
            offer.capacity = offer.capacity.min(max_cars as u32);
        }
        let plan = empties(&input, policy).map_err(|fault| RoutingFault::Pool {
            pool: input.pool,
            fault,
        })?;
        for (&id, &count) in &plan.moved {
            // Each independently verified integer flow is bounded by all three
            // residual limits above, and each move occurs only once per pool.
            let cap = remaining.get_mut(&id).expect("admitted shared slot");
            cap.cars -= count;
            cap.length_mm -= u64::from(count) * mm;
            cap.gross_kg -= u64::from(count) * kg;
        }
        total_minor = total_minor
            .checked_add(plan.receipt.objective)
            .ok_or(RoutingFault::Overflow)?;
        plans.push((input.pool, plan));
    }
    let allocations = plans.iter().flat_map(|(pool, plan)| {
        plan.moved
            .iter()
            .map(move |(&slot, &count)| (*pool, slot, count))
    });
    let used = check_loads(&capacities, &sizes, allocations).map_err(RoutingFault::Load)?;
    Ok(RoutingPlan {
        pools: plans,
        used,
        total_minor,
    })
}

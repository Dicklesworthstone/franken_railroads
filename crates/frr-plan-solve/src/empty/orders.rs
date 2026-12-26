//! Bind commercial car orders to one homogeneous pool's dated empty-car plan.
//!
//! The solver's numeric order IDs are local indices, never truncated shipment
//! or order hashes. The full identities and original half-open windows survive
//! in the binding and every resolved supply row. Supply is a plan, not evidence
//! of physical placement, loading, delivery or a billable occurrence.

use super::{
    EmptyDistributionPolicy, EmptyInput, EmptyOrder, EmptyPlan, SolveFault, empties,
    roster::{InitialEmptyCar, NamedEmptyPlan, RosterFault, assign_roster},
};
use frr_core::{
    Digest,
    key::{EntityKey, ShipperSiteId, YardId},
    time::Tick,
};
use frr_plan::schema::{CarOrder, OrderId};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU64,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarOrderDemand {
    pub order: CarOrder,
    /// Scenario-valued cost of leaving one car unfilled, in the pool's minor
    /// currency unit. It is not a price or a commercial penalty obligation.
    pub unfilled_penalty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiteYard {
    pub site: ShipperSiteId,
    pub yard: YardId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BucketWindow {
    pub first: u32,
    pub last: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderBinding {
    pub order: CarOrder,
    pub yard: YardId,
    /// Inclusive grid boundaries inside the original half-open order window.
    /// None means the order has no admissible boundary in this horizon.
    pub buckets: Option<BucketWindow>,
    pub unfilled_penalty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarSupply {
    pub car: EntityKey,
    pub bucket: u32,
    pub at: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortfallReason {
    NoBucketInHorizon,
    /// The minimum-cost plan left this quantity unfilled. This alone does not
    /// distinguish physical scarcity from a cheaper declared shortfall cost.
    UnfilledByPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderSupply {
    pub order: CarOrder,
    pub yard: YardId,
    pub cars: Vec<CarSupply>,
    pub unfilled: u16,
    pub reason: Option<ShortfallReason>,
    pub unfilled_cost: i128,
}

#[derive(Clone, Debug)]
pub struct BoundOrders {
    epoch: Tick,
    bucket_ms: u64,
    horizon: u32,
    orders: Vec<EmptyOrder>,
    bindings: BTreeMap<u64, OrderBinding>,
    outside_penalty: i128,
    digest: Digest,
}

/// A plan produced for one exact set of commercial obligations. Construction
/// and the binding tag are private: a structurally identical flow graph cannot
/// be relabelled with different shipments, sites or authority windows.
#[derive(Clone, Debug)]
pub struct OrderAllocation {
    binding_digest: Digest,
    aggregate: EmptyPlan,
    named: NamedEmptyPlan,
}

impl OrderAllocation {
    pub fn plan(&self) -> &EmptyPlan {
        &self.aggregate
    }

    pub fn named(&self) -> &NamedEmptyPlan {
        &self.named
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrderFault {
    InvalidPolicy(&'static str),
    ConflictingSite(ShipperSiteId),
    ConflictingOrder(OrderId),
    UnknownSite {
        order: OrderId,
        site: ShipperSiteId,
    },
    WrongCarType {
        order: OrderId,
        expected: u32,
        actual: u32,
    },
    InvalidOrder {
        order: OrderId,
        reason: &'static str,
    },
    UnknownPlannerOrder(u64),
    OutOfWindow {
        order: OrderId,
        bucket: u32,
    },
    InvalidPlan(&'static str),
    BindingMismatch {
        expected: Digest,
        actual: Digest,
    },
    NonCar(EntityKey),
    DuplicateCar(EntityKey),
    Solve(SolveFault),
    Roster(RosterFault),
    Overflow,
}

/// Resolve sites and exact tick windows without changing commercial authority.
/// Identical repeated orders collapse to one obligation; a changed payload or
/// planning cost under the same full OrderId is a conflict. Different orders
/// are sorted by the entire 256-bit ID before receiving local solver indices.
pub fn bind_orders(
    orders: &[CarOrderDemand],
    sites: &[SiteYard],
    car_type: u32,
    epoch: Tick,
    policy: &EmptyDistributionPolicy,
) -> Result<BoundOrders, OrderFault> {
    let bucket_ms = policy.bucket_ms.map_or(3_600_000, NonZeroU64::get);
    if policy.horizon_buckets == 0 {
        return Err(OrderFault::InvalidPolicy("empty planning horizon"));
    }
    let end = i128::from(epoch.get()) + i128::from(policy.horizon_buckets) * i128::from(bucket_ms);
    i64::try_from(end).map_err(|_| OrderFault::Overflow)?;

    let mut yards = BTreeMap::new();
    for site in sites {
        if let Some(prior) = yards.insert(site.site, site.yard)
            && prior != site.yard
        {
            return Err(OrderFault::ConflictingSite(site.site));
        }
    }
    let mut unique = BTreeMap::new();
    for demand in orders {
        if let Some(prior) = unique.insert(demand.order.id.0, *demand)
            && prior != *demand
        {
            return Err(OrderFault::ConflictingOrder(demand.order.id));
        }
    }
    let mut bound = BoundOrders {
        epoch,
        bucket_ms,
        horizon: policy.horizon_buckets,
        orders: Vec::new(),
        bindings: BTreeMap::new(),
        outside_penalty: 0,
        digest: Digest::from_bytes([0; 32]),
    };
    let mut bytes = b"frr-plan-solve/commercial-empty-orders/v1\0".to_vec();
    bytes.extend(epoch.to_bytes());
    bytes.extend(bucket_ms.to_be_bytes());
    bytes.extend(policy.horizon_buckets.to_be_bytes());
    bytes.extend(car_type.to_be_bytes());
    bytes.extend(
        u64::try_from(unique.len())
            .map_err(|_| OrderFault::Overflow)?
            .to_be_bytes(),
    );
    for (index, demand) in unique.into_values().enumerate() {
        let order = demand.order;
        if order.car_type != car_type {
            return Err(OrderFault::WrongCarType {
                order: order.id,
                expected: car_type,
                actual: order.car_type,
            });
        }
        if order.suitability.is_some() {
            return Err(OrderFault::InvalidOrder {
                order: order.id,
                reason: "car-type matching cannot attest a separate suitability rule",
            });
        }
        if order.count == 0 || order.window().is_empty() {
            return Err(OrderFault::InvalidOrder {
                order: order.id,
                reason: "empty quantity or window",
            });
        }
        // The underlying integer flow engine uses signed 64-bit unit costs.
        if demand.unfilled_penalty > i64::MAX as u64 {
            return Err(OrderFault::InvalidOrder {
                order: order.id,
                reason: "shortfall unit cost exceeds the flow engine range",
            });
        }
        let yard = *yards.get(&order.site).ok_or(OrderFault::UnknownSite {
            order: order.id,
            site: order.site,
        })?;
        let id = u64::try_from(index)
            .map_err(|_| OrderFault::Overflow)?
            .checked_add(1)
            .ok_or(OrderFault::Overflow)?;
        let width = i128::from(bucket_ms);
        let start = i128::from(order.window().start.get()) - i128::from(epoch.get());
        // Millisecond ticks are discrete: the last allowed tick is end - 1.
        // Widen before subtracting so i64::MIN and long windows stay exact.
        let end = i128::from(order.window().end.get()) - 1 - i128::from(epoch.get());
        let first = start.div_euclid(width) + i128::from(start.rem_euclid(width) != 0);
        let first = first.max(0);
        let last = end
            .div_euclid(width)
            .min(i128::from(policy.horizon_buckets));
        let buckets = if first <= last {
            let first = u32::try_from(first).map_err(|_| OrderFault::Overflow)?;
            let last = u32::try_from(last).map_err(|_| OrderFault::Overflow)?;
            bound.orders.push(EmptyOrder {
                id,
                yard,
                first,
                last,
                count: u32::from(order.count),
                unfilled_penalty: demand.unfilled_penalty,
            });
            Some(BucketWindow { first, last })
        } else {
            bound.outside_penalty = bound
                .outside_penalty
                .checked_add(i128::from(order.count) * i128::from(demand.unfilled_penalty))
                .ok_or(OrderFault::Overflow)?;
            None
        };
        bytes.extend(id.to_be_bytes());
        bytes.extend(order.id.0.to_bytes());
        bytes.extend(order.site.to_bytes());
        bytes.extend(order.shipment.to_bytes());
        bytes.extend(order.car_type.to_be_bytes());
        bytes.extend(order.count.to_be_bytes());
        bytes.extend(order.window().start.to_bytes());
        bytes.extend(order.window().end.to_bytes());
        bytes.extend(yard.to_bytes());
        bytes.extend(demand.unfilled_penalty.to_be_bytes());
        bound.bindings.insert(
            id,
            OrderBinding {
                order,
                yard,
                buckets,
                unfilled_penalty: demand.unfilled_penalty,
            },
        );
    }
    bound.digest = Digest::hash(&bytes);
    Ok(bound)
}

impl BoundOrders {
    /// Only orders with at least one legal bucket enter the flow graph.
    pub fn orders(&self) -> &[EmptyOrder] {
        &self.orders
    }

    /// Includes orders outside the grid, with their full original identities.
    pub fn bindings(&self) -> &BTreeMap<u64, OrderBinding> {
        &self.bindings
    }

    /// The exact authority-to-grid mapping, separate from the flow receipt.
    pub fn binding_digest(&self) -> Digest {
        self.digest
    }

    /// Add this constant to the solver objective. It accounts for every order
    /// that cannot enter the finite grid, without inventing a delivery boundary.
    pub fn outside_penalty(&self) -> i128 {
        self.outside_penalty
    }

    pub fn tick_at(&self, bucket: u32) -> Result<Tick, OrderFault> {
        if bucket > self.horizon {
            return Err(OrderFault::InvalidPlan("bucket exceeds planning horizon"));
        }
        let at = i128::from(self.epoch.get()) + i128::from(bucket) * i128::from(self.bucket_ms);
        i64::try_from(at)
            .map(Tick::new)
            .map_err(|_| OrderFault::Overflow)
    }

    /// Solve and name a supplied homogeneous pool for these exact orders.
    /// The supplied graph must not contain independently authored order rows.
    /// All source inputs are borrowed; the result owns its immutable allocation.
    pub fn allocate(
        &self,
        supply: &EmptyInput,
        cars: &[InitialEmptyCar],
    ) -> Result<OrderAllocation, OrderFault> {
        if !supply.orders.is_empty() {
            return Err(OrderFault::InvalidPlan(
                "supply already contains order rows",
            ));
        }
        let mut input = supply.clone();
        input.orders = self.orders.clone();
        let policy = EmptyDistributionPolicy {
            horizon_buckets: self.horizon,
            bucket_ms: NonZeroU64::new(self.bucket_ms),
        };
        let aggregate = empties(&input, &policy).map_err(OrderFault::Solve)?;
        let named = assign_roster(&input, &policy, &aggregate, cars).map_err(OrderFault::Roster)?;
        Ok(OrderAllocation {
            binding_digest: self.digest,
            aggregate,
            named,
        })
    }

    /// Join this allocation to its original commercial orders. This
    /// checks the order-side counts, identities and windows; `assign_roster`
    /// has already checked physical movement and stock flows during allocation.
    pub fn resolve(&self, allocation: &OrderAllocation) -> Result<Vec<OrderSupply>, OrderFault> {
        if allocation.binding_digest != self.digest {
            return Err(OrderFault::BindingMismatch {
                expected: self.digest,
                actual: allocation.binding_digest,
            });
        }
        let plan = &allocation.named;
        let eligible: BTreeSet<_> = self.orders.iter().map(|order| order.id).collect();
        if plan.unfilled.keys().copied().collect::<BTreeSet<_>>() != eligible {
            return Err(OrderFault::InvalidPlan("shortfall order set changed"));
        }
        let mut deliveries = BTreeMap::<u64, Vec<CarSupply>>::new();
        let mut used = BTreeSet::new();
        for (&(id, bucket), cars) in &plan.deliveries {
            let binding = self
                .bindings
                .get(&id)
                .filter(|binding| binding.buckets.is_some())
                .ok_or(OrderFault::UnknownPlannerOrder(id))?;
            let at = self.tick_at(bucket)?;
            if !binding.order.window().contains(at) {
                return Err(OrderFault::OutOfWindow {
                    order: binding.order.id,
                    bucket,
                });
            }
            for &car in cars {
                if car.kind().code() != 3 {
                    return Err(OrderFault::NonCar(car));
                }
                if !used.insert(car) {
                    return Err(OrderFault::DuplicateCar(car));
                }
                deliveries
                    .entry(id)
                    .or_default()
                    .push(CarSupply { car, bucket, at });
            }
        }
        let mut result = Vec::with_capacity(self.bindings.len());
        for (&id, binding) in &self.bindings {
            let mut cars = deliveries.remove(&id).unwrap_or_default();
            cars.sort_by_key(|supply| (supply.bucket, supply.car));
            let (unfilled, reason) = if binding.buckets.is_none() {
                (
                    binding.order.count,
                    Some(ShortfallReason::NoBucketInHorizon),
                )
            } else {
                let unfilled = plan.unfilled[&id];
                if u64::try_from(cars.len()).map_err(|_| OrderFault::Overflow)?
                    + u64::from(unfilled)
                    != u64::from(binding.order.count)
                {
                    return Err(OrderFault::InvalidPlan("order quantity is not conserved"));
                }
                let unfilled = u16::try_from(unfilled).map_err(|_| OrderFault::Overflow)?;
                (
                    unfilled,
                    (unfilled > 0).then_some(ShortfallReason::UnfilledByPlan),
                )
            };
            result.push(OrderSupply {
                order: binding.order,
                yard: binding.yard,
                cars,
                unfilled,
                reason,
                unfilled_cost: i128::from(unfilled) * i128::from(binding.unfilled_penalty),
            });
        }
        Ok(result)
    }
}

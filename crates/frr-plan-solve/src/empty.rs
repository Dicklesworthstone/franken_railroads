//! Empty-car positioning on dated movement slots for one exchangeable car pool.
//! The planning horizon ends at the last bucket boundary. An order accepts
//! cars at either end of its window. Each move's capacity is the residual
//! allotment for this pool, after shared train and block commitments.

pub mod loading;
pub mod orders;
pub mod roster;
mod shortest_path;

use frr_core::{Digest, key::YardId, money::Currency};
use frr_plan::check::flow::{FlowArc, FlowFault, FlowModel, FlowReceipt, FlowUnit, check_flow};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU64,
};

#[derive(Debug, Clone, Copy)]
pub struct EmptyDistributionPolicy {
    pub horizon_buckets: u32,
    /// Defaults to one hour.
    pub bucket_ms: Option<NonZeroU64>,
}
#[derive(Debug, Clone, Copy)]
pub struct EmptyYard {
    pub yard: YardId,
    pub initial_cars: u32,
    pub storage_capacity: u32,
    pub holding_cost: u32,
}
#[derive(Debug, Clone, Copy)]
pub struct EmptyMove {
    pub id: u64,
    pub from: YardId,
    pub to: YardId,
    pub depart: u32,
    pub arrive: u32,
    pub capacity: u32,
    pub cost: u64,
}
#[derive(Debug, Clone, Copy)]
pub struct EmptyOrder {
    pub id: u64,
    pub yard: YardId,
    pub first: u32,
    pub last: u32,
    pub count: u32,
    pub unfilled_penalty: u64,
}
#[derive(Debug, Clone)]
pub struct EmptyInput {
    pub pool: u64,
    pub currency: Currency,
    pub yards: Vec<EmptyYard>,
    pub moves: Vec<EmptyMove>,
    pub orders: Vec<EmptyOrder>,
}
/// Parked stock after arrivals, deliveries and departures at `first`.
/// Occupancy is constant on the half-open interval [first, end).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YardHold {
    pub yard: YardId,
    pub first: u32,
    pub end: u32,
    pub cars: u32,
}

/// Components of the checked objective, in the pool's declared minor currency unit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EmptyCosts {
    pub movement: i128,
    pub holding: i128,
    pub shortfall: i128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyPlan {
    pub bucket_ms: u64,
    /// Cars on each dated movement, including unused slots.
    pub moved: BTreeMap<u64, u32>,
    /// Positive deliveries keyed by (order id, bucket).
    pub filled: BTreeMap<(u64, u32), u32>,
    pub unfilled: BTreeMap<u64, u32>,
    pub closing_stock: BTreeMap<YardId, u32>,
    /// Nonempty storage intervals in yard and time order.
    pub holds: Vec<YardHold>,
    pub costs: EmptyCosts,
    pub receipt: FlowReceipt,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveFault {
    Invalid(&'static str),
    Infeasible,
    Overflow,
    Checker(FlowFault),
}

#[derive(Clone, Copy)]
enum Action {
    Hold { yard: YardId, first: u32, end: u32 },
    Move(u64),
    Deliver(u64, u32),
    Short(u64),
    Store(YardId),
}

struct Network {
    model: FlowModel,
    actions: Vec<Action>,
}

impl Network {
    fn arc(
        &mut self,
        from: usize,
        to: usize,
        count: u32,
        cost: u64,
        action: Action,
    ) -> Result<(), SolveFault> {
        let unit_cost = i64::try_from(cost).map_err(|_| SolveFault::Overflow)?;
        self.model.arcs.push(FlowArc {
            from,
            to,
            capacity: i64::from(count),
            unit_cost,
        });
        self.actions.push(action);
        Ok(())
    }
}

fn unique<K: Ord, V: Copy>(
    rows: &[V],
    key: impl Fn(&V) -> K,
    error: &'static str,
) -> Result<BTreeMap<K, V>, SolveFault> {
    let by_id: BTreeMap<_, _> = rows.iter().map(|row| (key(row), *row)).collect();
    if by_id.len() != rows.len() {
        return Err(SolveFault::Invalid(error));
    }
    Ok(by_id)
}

fn encode(input: &EmptyInput, horizon: u32, bucket_ms: u64) -> Result<Network, SolveFault> {
    if horizon == 0 {
        return Err(SolveFault::Invalid("empty planning horizon"));
    }
    u64::from(horizon)
        .checked_mul(bucket_ms)
        .ok_or(SolveFault::Overflow)?;
    let yards = unique(&input.yards, |y| y.yard, "duplicate yard")?;
    let moves = unique(&input.moves, |m| m.id, "duplicate movement slot")?;
    let orders = unique(&input.orders, |o| o.id, "duplicate order")?;
    let mut calendar: BTreeMap<_, _> = yards
        .keys()
        .map(|&id| (id, BTreeSet::from([0, horizon])))
        .collect();
    for m in moves.values() {
        if m.depart >= m.arrive || m.arrive > horizon {
            return Err(SolveFault::Invalid("movement timing"));
        }
        calendar
            .get_mut(&m.from)
            .ok_or(SolveFault::Invalid("unknown movement origin"))?
            .insert(m.depart);
        calendar
            .get_mut(&m.to)
            .ok_or(SolveFault::Invalid("unknown movement destination"))?
            .insert(m.arrive);
    }
    for o in orders.values() {
        if o.first > o.last || o.last > horizon {
            return Err(SolveFault::Invalid("order window"));
        }
        calendar
            .get_mut(&o.yard)
            .ok_or(SolveFault::Invalid("unknown order yard"))?
            .extend([o.first, o.last]);
    }

    // Compress consecutive buckets with identical opportunities at each yard.
    // Holding a car for k untouched buckets still consumes k buckets of cost.
    let mut nodes = BTreeMap::new();
    for (&yard, dates) in &calendar {
        for &date in dates {
            nodes.insert((yard, date), nodes.len());
        }
    }
    let reserve = nodes.len();
    let mut network = Network {
        model: FlowModel {
            context: Digest::from_bytes([0; 32]),
            unit: FlowUnit::Cars,
            currency: input.currency,
            demands: vec![0; reserve + 1],
            arcs: vec![],
        },
        actions: vec![],
    };
    // The graph digest binds capacities, costs, and supplies. The context also
    // binds which location, time and domain object each node/column denotes.
    let mut context = b"frr-plan-solve/empty-pool/v1\0".to_vec();
    context.extend(input.pool.to_be_bytes());
    context.extend(horizon.to_be_bytes());
    context.extend(bucket_ms.to_be_bytes());
    context.extend((yards.len() as u64).to_be_bytes());
    for (&yard, y) in &yards {
        context.extend(yard.to_bytes());
        let dates = &calendar[&yard];
        context.extend((dates.len() as u64).to_be_bytes());
        for &date in dates {
            context.extend(date.to_be_bytes());
        }
        network.model.demands[nodes[&(yard, 0)]] = -i64::from(y.initial_cars);
        network.model.demands[reserve] = network.model.demands[reserve]
            .checked_add(i64::from(y.initial_cars))
            .ok_or(SolveFault::Overflow)?;
        for (&a, &b) in dates.iter().zip(dates.iter().skip(1)) {
            network.arc(
                nodes[&(yard, a)],
                nodes[&(yard, b)],
                y.storage_capacity,
                u64::from(y.holding_cost) * u64::from(b - a),
                Action::Hold {
                    yard,
                    first: a,
                    end: b,
                },
            )?;
        }
        // All cars left over must fit on real storage at the end of the horizon.
        network.arc(
            nodes[&(yard, horizon)],
            reserve,
            y.storage_capacity,
            0,
            Action::Store(yard),
        )?;
    }
    context.extend((moves.len() as u64).to_be_bytes());
    for m in moves.values() {
        context.extend(m.id.to_be_bytes());
        network.arc(
            nodes[&(m.from, m.depart)],
            nodes[&(m.to, m.arrive)],
            m.capacity,
            m.cost,
            Action::Move(m.id),
        )?;
    }
    context.extend((orders.len() as u64).to_be_bytes());
    for o in orders.values() {
        context.extend(o.id.to_be_bytes());
        context.extend(o.yard.to_bytes());
        context.extend(o.first.to_be_bytes());
        context.extend(o.last.to_be_bytes());
        let destination = network.model.demands.len();
        network.model.demands.push(i64::from(o.count));
        network.model.demands[reserve] = network.model.demands[reserve]
            .checked_sub(i64::from(o.count))
            .ok_or(SolveFault::Overflow)?;
        for &date in calendar[&o.yard].range(o.first..=o.last) {
            network.arc(
                nodes[&(o.yard, date)],
                destination,
                o.count,
                0,
                Action::Deliver(o.id, date),
            )?;
        }
        // A shortfall pays a penalty directly into its order. It cannot re-enter
        // the physical graph, ride a movement or count as end-of-horizon stock.
        network.arc(
            reserve,
            destination,
            o.count,
            o.unfilled_penalty,
            Action::Short(o.id),
        )?;
    }
    network.model.context = Digest::hash(&context);
    Ok(network)
}

/// Position one pool of interchangeable cars at minimum cost. Infeasible
/// physical storage remains a failure even when all orders can take penalties.
pub fn empties(
    input: &EmptyInput,
    policy: &EmptyDistributionPolicy,
) -> Result<EmptyPlan, SolveFault> {
    let bucket_ms = policy.bucket_ms.map_or(3_600_000, NonZeroU64::get);
    let network = encode(input, policy.horizon_buckets, bucket_ms)?;
    let allocation = shortest_path::solve(&network.model)?;
    let flows = allocation.flows;
    let receipt = check_flow(
        &network.model,
        network.model.digest(),
        &flows,
        allocation.objective,
        allocation.potentials.as_deref(),
    )
    .map_err(SolveFault::Checker)?;
    let mut plan = EmptyPlan {
        bucket_ms,
        receipt,
        moved: BTreeMap::new(),
        filled: BTreeMap::new(),
        unfilled: BTreeMap::new(),
        closing_stock: BTreeMap::new(),
        holds: Vec::new(),
        costs: EmptyCosts::default(),
    };
    for ((action, arc), flow) in network
        .actions
        .into_iter()
        .zip(network.model.arcs)
        .zip(flows)
    {
        // Nonnegative contributions to an already checked i128 objective.
        let cost = i128::from(flow) * i128::from(arc.unit_cost);
        let cars = u32::try_from(flow).map_err(|_| SolveFault::Overflow)?;
        match action {
            Action::Hold { yard, first, end } => {
                plan.costs.holding += cost;
                if cars > 0 {
                    if let Some(last) = plan.holds.last_mut()
                        && last.yard == yard
                        && last.end == first
                        && last.cars == cars
                    {
                        last.end = end;
                    } else {
                        plan.holds.push(YardHold {
                            yard,
                            first,
                            end,
                            cars,
                        });
                    }
                }
            }
            Action::Move(id) => {
                plan.costs.movement += cost;
                plan.moved.insert(id, cars);
            }
            Action::Deliver(id, date) if cars != 0 => {
                plan.filled.insert((id, date), cars);
            }
            Action::Deliver(_, _) => {}
            Action::Short(id) => {
                plan.costs.shortfall += cost;
                plan.unfilled.insert(id, cars);
            }
            Action::Store(yard) => {
                plan.closing_stock.insert(yard, cars);
            }
        }
    }
    Ok(plan)
}

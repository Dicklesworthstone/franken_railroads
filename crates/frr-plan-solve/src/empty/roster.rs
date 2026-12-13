//! Name the physical cars behind one exchangeable pool's empty allocation.
//!
//! This is a planning artifact over the supplied initial roster. It does not
//! commit movements or certify car suitability. The caller must establish
//! that every named car belongs to this interchangeable, available pool.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::key::{EntityKey, YardId};
use frr_plan::check::flow::{FlowFault, FlowReceipt, check_flow};

use super::{
    Action, EmptyCosts, EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyPlan, SolveFault,
    YardHold, encode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialEmptyCar {
    pub car: EntityKey,
    pub yard: YardId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyCarLeg {
    pub movement: u64,
    pub from: YardId,
    pub to: YardId,
    pub depart_bucket: u32,
    pub arrive_bucket: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyCarEnding {
    Delivered {
        order: u64,
        yard: YardId,
        bucket: u32,
    },
    Stored {
        yard: YardId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyCarJourney {
    pub car: EntityKey,
    pub origin: YardId,
    pub legs: Vec<EmptyCarLeg>,
    pub ending: EmptyCarEnding,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedEmptyPlan {
    pub pool: u64,
    pub receipt: FlowReceipt,
    /// In car-identity order, including cars that never move.
    pub journeys: Vec<EmptyCarJourney>,
    /// Every supplied movement, including unused ones; cars are identity-sorted.
    pub movements: BTreeMap<u64, Vec<EntityKey>>,
    /// Positive deliveries, keyed by (order id, bucket).
    pub deliveries: BTreeMap<(u64, u32), Vec<EntityKey>>,
    /// Every supplied yard, including those with no remaining cars.
    pub closing_stock: BTreeMap<YardId, Vec<EntityKey>>,
    pub unfilled: BTreeMap<u64, u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterFault {
    Model(SolveFault),
    InvalidPlan(&'static str),
    Checker(FlowFault),
    NotCar(EntityKey),
    DuplicateCar(EntityKey),
    UnknownYard {
        car: EntityKey,
        yard: YardId,
    },
    InitialCount {
        yard: YardId,
        expected: u32,
        actual: usize,
    },
    InsufficientCars {
        yard: YardId,
        bucket: u32,
        required: u32,
        available: usize,
    },
}

struct Journey {
    origin: YardId,
    legs: Vec<EmptyCarLeg>,
    ending: Option<EmptyCarEnding>,
}

enum Event {
    Arrive(EmptyMove),
    Deliver {
        order: u64,
        yard: YardId,
        count: u32,
    },
    Depart(EmptyMove),
}

/// Decompose a checked aggregate allocation into conserved named-car journeys.
/// The plan's model, optimal flow, counts, holds and costs are independently
/// rechecked against the original input; its public receipt is not trusted.
///
/// At each bucket, arrivals occur first, then order deliveries, then departures.
/// Equal-time deliveries and departures use ascending order/movement IDs; each
/// takes the lowest available car identities. A delivered car cannot also depart.
/// All inputs are immutable and any failure returns no partial assignment.
pub fn assign_roster(
    input: &EmptyInput,
    policy: &EmptyDistributionPolicy,
    plan: &EmptyPlan,
    cars: &[InitialEmptyCar],
) -> Result<NamedEmptyPlan, RosterFault> {
    verify_plan(input, policy, plan)?;
    let mut stock: BTreeMap<_, BTreeSet<_>> = input
        .yards
        .iter()
        .map(|yard| (yard.yard, BTreeSet::new()))
        .collect();
    let mut journeys = BTreeMap::new();
    for car in cars {
        if car.car.kind().code() != 3 {
            return Err(RosterFault::NotCar(car.car));
        }
        if journeys
            .insert(
                car.car,
                Journey {
                    origin: car.yard,
                    legs: Vec::new(),
                    ending: None,
                },
            )
            .is_some()
        {
            return Err(RosterFault::DuplicateCar(car.car));
        }
        stock
            .get_mut(&car.yard)
            .ok_or(RosterFault::UnknownYard {
                car: car.car,
                yard: car.yard,
            })?
            .insert(car.car);
    }
    for yard in &input.yards {
        let actual = stock[&yard.yard].len();
        if u64::try_from(actual).ok() != Some(u64::from(yard.initial_cars)) {
            return Err(RosterFault::InitialCount {
                yard: yard.yard,
                expected: yard.initial_cars,
                actual,
            });
        }
    }

    let mut events = BTreeMap::new();
    let mut movements: BTreeMap<_, _> = input
        .moves
        .iter()
        .map(|slot| (slot.id, Vec::new()))
        .collect();
    for slot in &input.moves {
        if plan.moved[&slot.id] > 0 {
            events.insert((slot.depart, 2, slot.id), Event::Depart(*slot));
            events.insert((slot.arrive, 0, slot.id), Event::Arrive(*slot));
        }
    }
    let orders: BTreeMap<_, _> = input.orders.iter().map(|order| (order.id, order)).collect();
    for (&(order, bucket), &count) in &plan.filled {
        events.insert(
            (bucket, 1, order),
            Event::Deliver {
                order,
                yard: orders[&order].yard,
                count,
            },
        );
    }
    let mut deliveries = BTreeMap::new();
    for ((bucket, _, _), event) in events {
        match event {
            Event::Arrive(slot) => {
                let at = stock.get_mut(&slot.to).expect("checked movement endpoint");
                for &car in &movements[&slot.id] {
                    if !at.insert(car) {
                        return Err(RosterFault::InvalidPlan("car arrived twice"));
                    }
                }
            }
            Event::Deliver { order, yard, count } => {
                let selected = take_cars(&mut stock, yard, bucket, count)?;
                for car in &selected {
                    journeys.get_mut(car).expect("initial car identity").ending =
                        Some(EmptyCarEnding::Delivered {
                            order,
                            yard,
                            bucket,
                        });
                }
                deliveries.insert((order, bucket), selected);
            }
            Event::Depart(slot) => {
                let selected = take_cars(&mut stock, slot.from, bucket, plan.moved[&slot.id])?;
                for car in &selected {
                    journeys
                        .get_mut(car)
                        .expect("initial car identity")
                        .legs
                        .push(EmptyCarLeg {
                            movement: slot.id,
                            from: slot.from,
                            to: slot.to,
                            depart_bucket: slot.depart,
                            arrive_bucket: slot.arrive,
                        });
                }
                movements.insert(slot.id, selected);
            }
        }
    }

    let mut closing_stock = BTreeMap::new();
    for (yard, remaining) in stock {
        if u64::try_from(remaining.len()).ok() != Some(u64::from(plan.closing_stock[&yard])) {
            return Err(RosterFault::InvalidPlan("closing roster differs from flow"));
        }
        for car in &remaining {
            journeys.get_mut(car).expect("initial car identity").ending =
                Some(EmptyCarEnding::Stored { yard });
        }
        closing_stock.insert(yard, remaining.into_iter().collect());
    }
    let journeys = journeys
        .into_iter()
        .map(|(car, journey)| {
            Ok(EmptyCarJourney {
                car,
                origin: journey.origin,
                legs: journey.legs,
                ending: journey
                    .ending
                    .ok_or(RosterFault::InvalidPlan("car has no final disposition"))?,
            })
        })
        .collect::<Result<_, RosterFault>>()?;
    Ok(NamedEmptyPlan {
        pool: input.pool,
        receipt: plan.receipt,
        journeys,
        movements,
        deliveries,
        closing_stock,
        unfilled: plan.unfilled.clone(),
    })
}

fn take_cars(
    stock: &mut BTreeMap<YardId, BTreeSet<EntityKey>>,
    yard: YardId,
    bucket: u32,
    count: u32,
) -> Result<Vec<EntityKey>, RosterFault> {
    let at = stock.get_mut(&yard).expect("checked event endpoint");
    if (at.len() as u128) < u128::from(count) {
        return Err(RosterFault::InsufficientCars {
            yard,
            bucket,
            required: count,
            available: at.len(),
        });
    }
    Ok((0..count)
        .map(|_| at.pop_first().expect("checked complete car complement"))
        .collect())
}

/// Reconstruct exactly the encoded flow, then round-trip all public aggregates.
/// This also rejects unknown keys, zero deliveries, overlapping/partial holds,
/// altered cost components and a receipt transplanted from another allocation.
fn verify_plan(
    input: &EmptyInput,
    policy: &EmptyDistributionPolicy,
    plan: &EmptyPlan,
) -> Result<(), RosterFault> {
    let bucket_ms = policy.bucket_ms.map_or(3_600_000, |size| size.get());
    if plan.bucket_ms != bucket_ms {
        return Err(RosterFault::InvalidPlan("bucket size differs from policy"));
    }
    let network = encode(input, policy.horizon_buckets, bucket_ms).map_err(RosterFault::Model)?;
    let mut holds = BTreeMap::new();
    for hold in &plan.holds {
        if hold.first >= hold.end
            || hold.end > policy.horizon_buckets
            || hold.cars == 0
            || holds.insert((hold.yard, hold.first), *hold).is_some()
        {
            return Err(RosterFault::InvalidPlan("invalid hold interval"));
        }
    }
    let mut previous: Option<YardHold> = None;
    for hold in holds.values() {
        if previous.is_some_and(|last| last.yard == hold.yard && last.end > hold.first) {
            return Err(RosterFault::InvalidPlan("overlapping hold intervals"));
        }
        previous = Some(*hold);
    }
    let mut flows = Vec::with_capacity(network.actions.len());
    for action in &network.actions {
        let cars = match *action {
            Action::Hold { yard, first, end } => holds
                .range((yard, 0)..=(yard, first))
                .next_back()
                .filter(|(_, hold)| hold.end >= end)
                .map_or(0, |(_, hold)| hold.cars),
            Action::Move(id) => plan.moved.get(&id).copied().unwrap_or(0),
            Action::Deliver(id, date) => plan.filled.get(&(id, date)).copied().unwrap_or(0),
            Action::Short(id) => plan.unfilled.get(&id).copied().unwrap_or(0),
            Action::Store(yard) => plan.closing_stock.get(&yard).copied().unwrap_or(0),
        };
        flows.push(i64::from(cars));
    }
    let receipt = check_flow(
        &network.model,
        plan.receipt.model,
        &flows,
        plan.receipt.objective,
        None,
    )
    .map_err(RosterFault::Checker)?;
    let mut expected = EmptyPlan {
        bucket_ms,
        receipt,
        moved: BTreeMap::new(),
        filled: BTreeMap::new(),
        unfilled: BTreeMap::new(),
        closing_stock: BTreeMap::new(),
        holds: Vec::new(),
        costs: EmptyCosts::default(),
    };
    for ((action, arc), flow) in network.actions.iter().zip(&network.model.arcs).zip(flows) {
        // The independent checker has bounded each nonnegative flow and the
        // total nonnegative objective, so every component also fits in i128.
        let cars = flow as u32;
        let cost = i128::from(flow) * i128::from(arc.unit_cost);
        match *action {
            Action::Hold { yard, first, end } => {
                expected.costs.holding += cost;
                if cars > 0 {
                    if let Some(last) = expected.holds.last_mut()
                        && last.yard == yard
                        && last.end == first
                        && last.cars == cars
                    {
                        last.end = end;
                    } else {
                        expected.holds.push(YardHold {
                            yard,
                            first,
                            end,
                            cars,
                        });
                    }
                }
            }
            Action::Move(id) => {
                expected.costs.movement += cost;
                expected.moved.insert(id, cars);
            }
            Action::Deliver(id, date) if cars > 0 => {
                expected.filled.insert((id, date), cars);
            }
            Action::Deliver(_, _) => {}
            Action::Short(id) => {
                expected.costs.shortfall += cost;
                expected.unfilled.insert(id, cars);
            }
            Action::Store(yard) => {
                expected.closing_stock.insert(yard, cars);
            }
        }
    }
    if expected != *plan {
        return Err(RosterFault::InvalidPlan(
            "aggregates or receipt differ from checked flow",
        ));
    }
    Ok(())
}

use frr_core::{key::YardId, money::Currency};
use frr_plan_solve::empty::*;
use std::num::NonZeroU64;

fn yard(id: u32, initial_cars: u32, storage_capacity: u32, holding_cost: u32) -> EmptyYard {
    EmptyYard {
        yard: YardId::new(id),
        initial_cars,
        storage_capacity,
        holding_cost,
    }
}
fn slot(id: u64, from: u32, to: u32, capacity: u32, cost: u64) -> EmptyMove {
    EmptyMove {
        id,
        from: YardId::new(from),
        to: YardId::new(to),
        depart: 0,
        arrive: 1,
        capacity,
        cost,
    }
}
fn order(id: u64, at: u32, count: u32, penalty: u64) -> EmptyOrder {
    EmptyOrder {
        id,
        yard: YardId::new(at),
        first: 1,
        last: 1,
        count,
        unfilled_penalty: penalty,
    }
}
fn policy(horizon_buckets: u32) -> EmptyDistributionPolicy {
    EmptyDistributionPolicy {
        horizon_buckets,
        bucket_ms: None,
    }
}

#[test]
fn four_yards_reroute_a_greedy_allocation_and_bind_the_full_problem() {
    let mut input = EmptyInput {
        pool: 5,
        currency: Currency::Usd,
        yards: vec![
            yard(1, 1, 1, 0),
            yard(2, 1, 1, 0),
            yard(3, 0, 1, 0),
            yard(4, 0, 1, 0),
        ],
        moves: vec![
            slot(13, 1, 3, 1, 1),
            slot(14, 1, 4, 1, 2),
            slot(23, 2, 3, 1, 2),
            slot(24, 2, 4, 1, 90),
        ],
        orders: vec![order(3, 3, 1, 100), order(4, 4, 1, 100)],
    };
    let plan = empties(&input, &policy(2)).unwrap();
    assert_eq!(plan.receipt.objective, 4);
    assert_eq!(
        (
            plan.moved[&13],
            plan.moved[&14],
            plan.moved[&23],
            plan.moved[&24]
        ),
        (0, 1, 1, 0)
    );
    assert_eq!(plan.filled[&(3, 1)], 1);
    assert_eq!(plan.unfilled.values().sum::<u32>(), 0);
    assert_eq!(plan.closing_stock.values().sum::<u32>(), 0);
    input.yards.reverse();
    input.moves.reverse();
    input.orders.reverse();
    assert_eq!(empties(&input, &policy(2)).unwrap(), plan);
    input.pool += 1;
    assert_ne!(
        empties(&input, &policy(2)).unwrap().receipt.model,
        plan.receipt.model
    );
}

#[test]
fn sparse_horizon_preserves_holding_cost_delivery_windows_and_storage() {
    let end = 10_000_000;
    let mut m = slot(1, 1, 2, 2, 8);
    m.depart = 2;
    m.arrive = 4;
    let mut demand = order(8, 2, 3, 100);
    demand.first = 3;
    demand.last = 4;
    let input = EmptyInput {
        pool: 1,
        currency: Currency::Cad,
        yards: vec![yard(1, 3, 3, 1), yard(2, 0, 0, 9)],
        moves: vec![m],
        orders: vec![demand],
    };
    let plan = empties(&input, &policy(end)).unwrap();
    assert_eq!(plan.bucket_ms, 3_600_000);
    assert_eq!(plan.filled[&(8, 4)], 2);
    assert_eq!(plan.unfilled[&8], 1);
    assert_eq!(plan.closing_stock[&YardId::new(1)], 1);
    assert_eq!(plan.receipt.objective, i128::from(end) + 4 + 16 + 100);
    let mut late = input;
    late.orders[0].last = 3;
    let missed = empties(&late, &policy(end)).unwrap();
    assert!(missed.filled.is_empty());
    assert_eq!(missed.unfilled[&8], 3);
    assert_eq!(missed.moved[&1], 0);
}

#[test]
fn shortage_is_a_choice_but_surplus_cannot_disappear() {
    let mut input = EmptyInput {
        pool: 1,
        currency: Currency::Mxn,
        yards: vec![yard(1, 2, 2, 0), yard(2, 0, 1, 0)],
        moves: vec![slot(1, 1, 2, 2, 7)],
        orders: vec![order(4, 2, 2, 3)],
    };
    let plan = empties(&input, &policy(1)).unwrap();
    assert_eq!(plan.receipt.objective, 6);
    assert_eq!(plan.unfilled[&4], 2);
    assert_eq!(plan.closing_stock[&YardId::new(1)], 2);
    input.yards[0].storage_capacity = 0;
    input.orders.clear();
    assert_eq!(empties(&input, &policy(1)), Err(SolveFault::Infeasible));
}

#[test]
fn costs_are_wide_and_the_model_rejects_invalid_slots() {
    let mut input = EmptyInput {
        pool: 1,
        currency: Currency::Usd,
        yards: vec![yard(1, 0, 0, 0)],
        moves: vec![],
        orders: vec![order(7, 1, 2, i64::MAX as u64)],
    };
    let plan = empties(&input, &policy(1)).unwrap();
    assert_eq!(plan.receipt.objective, 2 * i128::from(i64::MAX));
    let explicit = EmptyDistributionPolicy {
        horizon_buckets: 1,
        bucket_ms: NonZeroU64::new(1),
    };
    assert_ne!(
        empties(&input, &explicit).unwrap().receipt.model,
        plan.receipt.model
    );
    input.orders[0].unfilled_penalty += 1;
    assert_eq!(empties(&input, &policy(1)), Err(SolveFault::Overflow));
    input.orders.clear();
    input.moves.push(slot(1, 1, 9, 2, 1));
    assert!(matches!(
        empties(&input, &policy(1)),
        Err(SolveFault::Invalid(_))
    ));
    input.moves[0].to = YardId::new(1);
    input.moves[0].arrive = 0;
    assert!(matches!(
        empties(&input, &policy(1)),
        Err(SolveFault::Invalid(_))
    ));
}

#[test]
fn holding_timeline_and_costs_explain_the_optimum() {
    let mut movement = slot(11, 1, 2, 2, 5);
    movement.depart = 2;
    movement.arrive = 3;
    let mut demand = order(7, 2, 3, 40);
    demand.first = 4;
    demand.last = 4;
    let mut unused = slot(12, 1, 2, 0, 1);
    unused.depart = 1;
    unused.arrive = 2;
    let input = EmptyInput {
        pool: 1,
        currency: Currency::Usd,
        yards: vec![yard(1, 3, 3, 3), yard(2, 0, 2, 7)],
        moves: vec![movement, unused],
        orders: vec![demand],
    };
    let plan = empties(&input, &policy(4)).unwrap();
    let hold = |id, first, end, cars| YardHold {
        yard: YardId::new(id),
        first,
        end,
        cars,
    };
    assert_eq!(
        plan.holds,
        [hold(1, 0, 2, 3), hold(1, 2, 4, 1), hold(2, 3, 4, 2)]
    );
    assert_eq!(
        plan.costs,
        EmptyCosts {
            movement: 10,
            holding: 38,
            shortfall: 40
        }
    );
    assert_eq!(plan.receipt.objective, 88);
}

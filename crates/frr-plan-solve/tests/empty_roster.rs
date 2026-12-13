use std::collections::BTreeSet;

use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, YardId},
    money::Currency,
};
use frr_plan::check::flow::FlowFault;
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyOrder, EmptyYard, YardHold, empties,
    roster::{
        EmptyCarEnding, EmptyCarLeg, InitialEmptyCar, NamedEmptyPlan, RosterFault, assign_roster,
    },
};

fn car(serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(3).unwrap(),
        serial,
    )
    .unwrap()
}

fn yard(id: u32, initial: u32, capacity: u32) -> EmptyYard {
    EmptyYard {
        yard: YardId::new(id),
        initial_cars: initial,
        storage_capacity: capacity,
        holding_cost: 1,
    }
}

fn movement(id: u64, from: u32, to: u32, depart: u32, arrive: u32, capacity: u32) -> EmptyMove {
    EmptyMove {
        id,
        from: YardId::new(from),
        to: YardId::new(to),
        depart,
        arrive,
        capacity,
        cost: 1,
    }
}

fn order(id: u64, at: u32, bucket: u32, count: u32) -> EmptyOrder {
    EmptyOrder {
        id,
        yard: YardId::new(at),
        first: bucket,
        last: bucket,
        count,
        unfilled_penalty: 100,
    }
}

fn fixture() -> (EmptyInput, EmptyDistributionPolicy, Vec<InitialEmptyCar>) {
    (
        EmptyInput {
            pool: 7,
            currency: Currency::Usd,
            yards: vec![yard(1, 3, 3), yard(2, 0, 2), yard(3, 0, 0)],
            moves: vec![
                movement(10, 1, 2, 1, 2, 2),
                movement(20, 2, 3, 2, 3, 1),
                movement(30, 2, 3, 3, 4, 0),
            ],
            orders: vec![order(1, 2, 2, 1), order(2, 3, 3, 2)],
        },
        EmptyDistributionPolicy {
            horizon_buckets: 4,
            bucket_ms: None,
        },
        [30, 10, 20]
            .map(|id| InitialEmptyCar {
                car: car(id),
                yard: YardId::new(1),
            })
            .to_vec(),
    )
}

fn assert_conserved(named: &NamedEmptyPlan, initial: &[InitialEmptyCar]) {
    let initial: BTreeSet<_> = initial.iter().map(|row| row.car).collect();
    let mut final_cars = BTreeSet::new();
    for ids in named
        .deliveries
        .values()
        .chain(named.closing_stock.values())
    {
        for &car in ids {
            assert!(
                final_cars.insert(car),
                "a car cannot have two final dispositions"
            );
        }
    }
    assert_eq!(final_cars, initial, "no car may be created or disappear");
    for journey in &named.journeys {
        let mut at = journey.origin;
        let mut ready = 0;
        for leg in &journey.legs {
            assert_eq!(
                leg.from, at,
                "a named car cannot change yards without a move"
            );
            assert!(
                leg.depart_bucket >= ready,
                "a car cannot depart before it arrives"
            );
            assert!(leg.arrive_bucket > leg.depart_bucket);
            assert!(named.movements[&leg.movement].contains(&journey.car));
            at = leg.to;
            ready = leg.arrive_bucket;
        }
        match journey.ending {
            EmptyCarEnding::Delivered {
                order,
                yard,
                bucket,
            } => {
                assert_eq!(yard, at);
                assert!(bucket >= ready);
                assert!(named.deliveries[&(order, bucket)].contains(&journey.car));
            }
            EmptyCarEnding::Stored { yard } => {
                assert_eq!(yard, at);
                assert!(named.closing_stock[&yard].contains(&journey.car));
            }
        }
    }
}

#[test]
fn transshipment_names_every_move_delivery_shortfall_and_closing_car() {
    let (input, policy, initial) = fixture();
    let aggregate = empties(&input, &policy).unwrap();
    let named = assign_roster(&input, &policy, &aggregate, &initial).unwrap();
    assert_eq!(named.pool, 7);
    assert_eq!(named.receipt, aggregate.receipt);
    assert_eq!(named.movements[&10], [car(10), car(20)]);
    assert_eq!(named.movements[&20], [car(20)]);
    assert!(
        named.movements[&30].is_empty(),
        "unused slots retain their identity"
    );
    assert_eq!(named.deliveries[&(1, 2)], [car(10)]);
    assert_eq!(named.deliveries[&(2, 3)], [car(20)]);
    assert_eq!(named.unfilled[&1], 0);
    assert_eq!(named.unfilled[&2], 1);
    assert_eq!(named.closing_stock[&YardId::new(1)], [car(30)]);
    assert!(named.closing_stock[&YardId::new(2)].is_empty());
    assert!(named.closing_stock[&YardId::new(3)].is_empty());
    assert_eq!(
        named.journeys.iter().map(|j| j.car).collect::<Vec<_>>(),
        [car(10), car(20), car(30)]
    );
    assert_eq!(
        named.journeys[1].legs,
        [
            EmptyCarLeg {
                movement: 10,
                from: YardId::new(1),
                to: YardId::new(2),
                depart_bucket: 1,
                arrive_bucket: 2,
            },
            EmptyCarLeg {
                movement: 20,
                from: YardId::new(2),
                to: YardId::new(3),
                depart_bucket: 2,
                arrive_bucket: 3,
            },
        ]
    );
    for (&id, cars) in &named.movements {
        assert_eq!(cars.len() as u32, aggregate.moved[&id]);
    }
    for (&key, cars) in &named.deliveries {
        assert_eq!(cars.len() as u32, aggregate.filled[&key]);
    }
    assert_conserved(&named, &initial);
    eprintln!(
        "reconciled three named cars, a same-tick transfer, both deliveries, one shortfall and all closing yards"
    );
}

#[test]
fn arrivals_precede_local_delivery_and_departure_without_reusing_a_car() {
    let input = EmptyInput {
        pool: 8,
        currency: Currency::Usd,
        yards: vec![yard(1, 1, 0), yard(2, 1, 1), yard(3, 0, 0)],
        moves: vec![movement(99, 1, 2, 0, 1, 1), movement(1, 2, 3, 1, 2, 1)],
        orders: vec![order(99, 2, 1, 1), order(1, 3, 2, 1)],
    };
    let policy = EmptyDistributionPolicy {
        horizon_buckets: 2,
        bucket_ms: None,
    };
    let initial = [
        InitialEmptyCar {
            car: car(1),
            yard: YardId::new(1),
        },
        InitialEmptyCar {
            car: car(2),
            yard: YardId::new(2),
        },
    ];
    let aggregate = empties(&input, &policy).unwrap();
    let named = assign_roster(&input, &policy, &aggregate, &initial).unwrap();
    assert_eq!(named.movements[&99], [car(1)]);
    assert_eq!(
        named.deliveries[&(99, 1)],
        [car(1)],
        "the arriving lower identity is eligible at the same bucket"
    );
    assert_eq!(
        named.movements[&1],
        [car(2)],
        "the car just delivered cannot also take the onward train"
    );
    assert_eq!(named.deliveries[&(1, 2)], [car(2)]);
    assert_conserved(&named, &initial);
    eprintln!(
        "same-tick operations follow arrival, delivery, departure even when IDs order differently"
    );
}

#[test]
fn shuffled_roster_and_model_tables_keep_identical_named_journeys() {
    let (mut input, policy, mut initial) = fixture();
    let aggregate = empties(&input, &policy).unwrap();
    let expected = assign_roster(&input, &policy, &aggregate, &initial).unwrap();
    input.yards.reverse();
    input.moves.reverse();
    input.orders.reverse();
    initial.reverse();
    let reordered = empties(&input, &policy).unwrap();
    assert_eq!(reordered, aggregate);
    assert_eq!(
        assign_roster(&input, &policy, &reordered, &initial).unwrap(),
        expected
    );
    eprintln!(
        "all input-table permutations preserve the exact aggregate witness and every named assignment"
    );
}

#[test]
fn initial_roster_requires_exact_counts_unique_car_identities_and_known_yards() {
    let (input, policy, initial) = fixture();
    let aggregate = empties(&input, &policy).unwrap();
    assert_eq!(
        assign_roster(&input, &policy, &aggregate, &initial[..2]),
        Err(RosterFault::InitialCount {
            yard: YardId::new(1),
            expected: 3,
            actual: 2
        })
    );
    let mut duplicate = initial.clone();
    duplicate[1].car = duplicate[0].car;
    duplicate[1].yard = YardId::new(2);
    assert_eq!(
        assign_roster(&input, &policy, &aggregate, &duplicate),
        Err(RosterFault::DuplicateCar(car(30)))
    );
    let mut wrong_yard = initial.clone();
    wrong_yard[0].yard = YardId::new(99);
    assert_eq!(
        assign_roster(&input, &policy, &aggregate, &wrong_yard),
        Err(RosterFault::UnknownYard {
            car: car(30),
            yard: YardId::new(99)
        })
    );
    let mut not_a_car = initial.clone();
    not_a_car[0].car =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(7).unwrap(), 30)
            .unwrap();
    assert_eq!(
        assign_roster(&input, &policy, &aggregate, &not_a_car),
        Err(RosterFault::NotCar(not_a_car[0].car))
    );
    let mut mislocated = initial.clone();
    mislocated[0].yard = YardId::new(2);
    assert!(matches!(
        assign_roster(&input, &policy, &aggregate, &mislocated),
        Err(RosterFault::InitialCount { .. })
    ));
    assert!(
        assign_roster(&input, &policy, &aggregate, &initial).is_ok(),
        "invalid attempts cannot mutate the original inputs"
    );
    eprintln!(
        "rejected missing cars, duplicate identities across yards, unknown yard, a locomotive key and wrong initial location"
    );
}

#[test]
fn forged_aggregates_and_transplanted_receipts_cannot_name_cars() {
    let (input, policy, initial) = fixture();
    let aggregate = empties(&input, &policy).unwrap();
    let mut mutants = Vec::new();
    let mut changed = aggregate.clone();
    changed.moved.insert(10, 3);
    mutants.push(("over-capacity movement", changed));
    let mut changed = aggregate.clone();
    changed.filled.insert((1, 2), 2);
    mutants.push(("duplicated order supply", changed));
    let mut changed = aggregate.clone();
    changed.filled.insert((99, 2), 1);
    mutants.push(("unknown delivery", changed));
    let mut changed = aggregate.clone();
    changed.filled.insert((1, 1), 0);
    mutants.push(("zero out-of-window delivery", changed));
    let mut changed = aggregate.clone();
    changed.moved.insert(999, 0);
    mutants.push(("unknown unused movement", changed));
    let mut changed = aggregate.clone();
    changed.unfilled.remove(&1);
    mutants.push(("omitted zero shortfall", changed));
    let mut changed = aggregate.clone();
    changed.closing_stock.insert(YardId::new(1), 0);
    mutants.push(("lost closing car", changed));
    let mut changed = aggregate.clone();
    changed.costs.movement += 1;
    mutants.push(("altered cost component", changed));
    let mut changed = aggregate.clone();
    changed.receipt.witness = Digest::hash(b"another allocation");
    mutants.push(("transplanted receipt", changed));
    let mut changed = aggregate.clone();
    changed.bucket_ms += 1;
    mutants.push(("changed bucket duration", changed));
    for (label, changed) in mutants {
        assert!(
            assign_roster(&input, &policy, &changed, &initial).is_err(),
            "accepted {label}"
        );
    }
    let mut other_pool = input.clone();
    other_pool.pool += 1;
    assert_eq!(
        assign_roster(&other_pool, &policy, &aggregate, &initial),
        Err(RosterFault::Checker(FlowFault::ModelMismatch))
    );
    eprintln!("rechecked all aggregate fields and refused a receipt from a different pool model");
}

#[test]
fn forged_storage_intervals_cannot_hide_missing_or_overlapping_stock() {
    let (input, policy, initial) = fixture();
    let aggregate = empties(&input, &policy).unwrap();
    assert!(!aggregate.holds.is_empty());
    let mut changed = aggregate.clone();
    changed.holds.push(changed.holds[0]);
    assert!(matches!(
        assign_roster(&input, &policy, &changed, &initial),
        Err(RosterFault::InvalidPlan(_))
    ));
    let mut changed = aggregate.clone();
    changed.holds[0].first += 1;
    assert!(assign_roster(&input, &policy, &changed, &initial).is_err());
    let mut changed = aggregate.clone();
    changed.holds.push(YardHold {
        yard: YardId::new(99),
        first: 0,
        end: 1,
        cars: 1,
    });
    assert!(assign_roster(&input, &policy, &changed, &initial).is_err());
    let mut changed = aggregate.clone();
    changed.holds[0].cars = 0;
    assert!(assign_roster(&input, &policy, &changed, &initial).is_err());
    eprintln!("refused duplicate, shortened, unknown-yard and zero-count storage intervals");
}

#[test]
fn empty_roster_and_pure_shortfall_remain_empty_without_phantom_cars() {
    let input = EmptyInput {
        pool: 9,
        currency: Currency::Cad,
        yards: vec![yard(1, 0, 0)],
        moves: vec![],
        orders: vec![order(1, 1, 1, 3)],
    };
    let policy = EmptyDistributionPolicy {
        horizon_buckets: 1,
        bucket_ms: None,
    };
    let aggregate = empties(&input, &policy).unwrap();
    let named = assign_roster(&input, &policy, &aggregate, &[]).unwrap();
    assert!(named.journeys.is_empty());
    assert!(named.deliveries.is_empty());
    assert!(named.movements.is_empty());
    assert!(named.closing_stock[&YardId::new(1)].is_empty());
    assert_eq!(named.unfilled[&1], 3);
    assert_conserved(&named, &[]);
    eprintln!("penalty arcs produce three unfilled cars and no physical car identities");
}

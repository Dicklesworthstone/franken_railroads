use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, ShipmentId, ShipperSiteId, YardId},
    money::Currency,
    time::Tick,
};
use frr_plan::schema::{CarOrder, OrderId};
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyYard,
    orders::{
        BoundOrders, BucketWindow, CarOrderDemand, OrderAllocation, OrderFault, ShortfallReason,
        SiteYard, bind_orders,
    },
    roster::{InitialEmptyCar, RosterFault},
};
use std::{collections::BTreeMap, num::NonZeroU64};

fn policy_for(horizon: u32, width: u64) -> EmptyDistributionPolicy {
    EmptyDistributionPolicy {
        horizon_buckets: horizon,
        bucket_ms: NonZeroU64::new(width),
    }
}

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn demand(id: u8, shipment: u64, site: u64, start: i64, end: i64, count: u16) -> CarOrderDemand {
    let mut digest = [0; 32];
    digest[31] = id;
    CarOrderDemand {
        order: CarOrder {
            id: OrderId(Digest::from_bytes(digest)),
            site: ShipperSiteId::new_checked(site),
            shipment: ShipmentId::new_checked(shipment),
            car_type: 7,
            count,
            window: (Tick::new(start), Tick::new(end)),
            suitability: None,
        },
        unfilled_penalty: 100,
    }
}

fn sites() -> [SiteYard; 2] {
    [
        SiteYard {
            site: ShipperSiteId::new_checked(10),
            yard: YardId::new(2),
        },
        SiteYard {
            site: ShipperSiteId::new_checked(20),
            yard: YardId::new(2),
        },
    ]
}

fn bind(orders: &[CarOrderDemand], epoch: i64, policy: &EmptyDistributionPolicy) -> BoundOrders {
    bind_orders(orders, &sites(), 7, Tick::new(epoch), policy).unwrap()
}

fn supply(count: u32) -> EmptyInput {
    EmptyInput {
        pool: 42,
        currency: Currency::Usd,
        yards: vec![
            EmptyYard {
                yard: YardId::new(1),
                initial_cars: count,
                storage_capacity: count,
                holding_cost: 1,
            },
            EmptyYard {
                yard: YardId::new(2),
                initial_cars: 0,
                storage_capacity: count,
                holding_cost: 1,
            },
        ],
        moves: vec![EmptyMove {
            id: 7,
            from: YardId::new(1),
            to: YardId::new(2),
            depart: 1,
            arrive: 2,
            capacity: count,
            cost: 10,
        }],
        orders: vec![],
    }
}

fn cars(count: u32) -> Vec<InitialEmptyCar> {
    (0..count)
        .rev()
        .map(|i| InitialEmptyCar {
            car: key(3, u64::from(i) + 100),
            yard: YardId::new(1),
        })
        .collect()
}

fn allocate(bound: &BoundOrders, count: u32) -> OrderAllocation {
    bound.allocate(&supply(count), &cars(count)).unwrap()
}

#[test]
fn full_commercial_ids_survive_named_supply_and_input_permutations() {
    let policy = policy_for(4, 5);
    let first = demand(1, 101, 10, 0, 10, 1);
    let second = demand(2, 202, 20, 0, 10, 2);
    assert_eq!(
        &first.order.id.0.as_bytes()[..8],
        &second.order.id.0.as_bytes()[..8],
        "this fixture kills truncating order hashes to a u64"
    );
    let bound = bind(&[second, first], -10, &policy);
    let permuted = bind_orders(
        &[first, second],
        &[sites()[1], sites()[0]],
        7,
        Tick::new(-10),
        &policy,
    )
    .unwrap();
    assert_eq!(bound.binding_digest(), permuted.binding_digest());
    assert_eq!(bound.bindings(), permuted.bindings());
    let allocation = allocate(&bound, 3);
    let resolved = bound.resolve(&allocation).unwrap();
    assert_eq!(resolved, permuted.resolve(&allocation).unwrap());
    assert_eq!(resolved[0].order, first.order);
    assert_eq!(resolved[1].order, second.order);
    assert_eq!(resolved[0].cars[0].car, key(3, 100));
    assert_eq!(
        resolved[1]
            .cars
            .iter()
            .map(|car| car.car)
            .collect::<Vec<_>>(),
        vec![key(3, 101), key(3, 102)]
    );
    for supplied in &resolved {
        assert_eq!(supplied.yard, YardId::new(2));
        assert_eq!(supplied.unfilled, 0);
        assert_eq!(supplied.reason, None);
        assert_eq!(supplied.unfilled_cost, 0);
        assert!(supplied.cars.iter().all(|car| car.at == Tick::new(0)));
    }
}

#[test]
fn an_exclusive_order_end_cannot_become_an_inclusive_bucket() {
    let policy = policy_for(3, 10);
    let first = demand(1, 101, 10, 111, 130, 1);
    let final_boundary = demand(2, 202, 20, 130, 131, 1);
    let bound = bind(&[first, final_boundary], 100, &policy);
    assert_eq!(
        bound.bindings()[&1].buckets,
        Some(BucketWindow { first: 2, last: 2 })
    );
    assert_eq!(
        bound.bindings()[&2].buckets,
        Some(BucketWindow { first: 3, last: 3 }),
        "the last horizon boundary is usable only when the original order covers it"
    );
    let allocation = allocate(&bound, 2);
    let resolved = bound.resolve(&allocation).unwrap();
    assert_eq!(resolved[0].cars[0].at, Tick::new(120));
    assert_eq!(resolved[1].cars[0].at, Tick::new(130));
    assert!(!allocation.named().deliveries.contains_key(&(1, 3)));
}

#[test]
fn orders_without_a_legal_grid_boundary_remain_explicit_shortfalls() {
    let policy = policy_for(3, 10);
    let orders = [
        demand(1, 101, 10, 105, 109, 1),
        demand(2, 202, 10, 131, 141, 2),
        demand(3, 303, 20, 80, 100, 3),
        demand(4, 404, 20, 90, 101, 1),
    ];
    let bound = bind(&orders, 100, &policy);
    assert_eq!(bound.orders().len(), 1);
    assert_eq!(bound.orders()[0].id, 4);
    assert_eq!(bound.outside_penalty(), 600);
    let allocation = allocate(&bound, 0);
    let objective = allocation.plan().receipt.objective;
    let supplied = bound.resolve(&allocation).unwrap();
    assert_eq!(supplied.len(), 4);
    for row in &supplied[..3] {
        assert!(row.cars.is_empty());
        assert_eq!(row.unfilled, row.order.count);
        assert_eq!(row.reason, Some(ShortfallReason::NoBucketInHorizon));
    }
    assert_eq!(supplied[3].reason, Some(ShortfallReason::UnfilledByPlan));
    assert_eq!(
        supplied.iter().map(|row| row.unfilled_cost).sum::<i128>(),
        objective + bound.outside_penalty()
    );
    assert!(
        !allocation.named().deliveries.contains_key(&(1, 1)),
        "an order between grid boundaries cannot be silently rounded outward"
    );
}

#[test]
fn grid_conversion_matches_direct_half_open_membership_across_negative_epochs() {
    for epoch in [-11, -1, 0, 9] {
        for width in [1, 3, 10] {
            let policy = policy_for(4, width);
            for start in -15..=15 {
                for duration in 1..=7 {
                    let order = demand(1, 101, 10, start, start + duration, 1);
                    let bound = bind(&[order], epoch, &policy);
                    let expected: Vec<_> = (0..=4)
                        .filter(|&bucket| {
                            order
                                .order
                                .window()
                                .contains(Tick::new(epoch + i64::from(bucket) * width as i64))
                        })
                        .collect();
                    let actual = bound.bindings()[&1].buckets;
                    assert_eq!(
                        actual,
                        expected
                            .first()
                            .zip(expected.last())
                            .map(|(&first, &last)| { BucketWindow { first, last } }),
                        "epoch={epoch} width={width} window={:?}",
                        order.order.window
                    );
                }
            }
        }
    }
}

#[test]
fn clock_arithmetic_covers_the_signed_tick_range_without_wrapping() {
    let policy = policy_for(1, u64::MAX);
    let whole = demand(1, 101, 10, i64::MIN, i64::MAX, 1);
    let last_tick = demand(2, 202, 20, i64::MAX - 1, i64::MAX, 1);
    let bound = bind(&[whole, last_tick], i64::MIN, &policy);
    assert_eq!(bound.tick_at(0).unwrap(), Tick::new(i64::MIN));
    assert_eq!(bound.tick_at(1).unwrap(), Tick::new(i64::MAX));
    assert_eq!(
        bound.bindings()[&1].buckets,
        Some(BucketWindow { first: 0, last: 0 })
    );
    assert_eq!(bound.bindings()[&2].buckets, None);
    assert!(bound.tick_at(2).is_err());

    let earlier_end = policy_for(1, u64::MAX - 1);
    let bound = bind(&[last_tick], i64::MIN, &earlier_end);
    assert_eq!(
        bound.bindings()[&1].buckets,
        Some(BucketWindow { first: 1, last: 1 })
    );
    assert_eq!(bound.tick_at(1).unwrap(), Tick::new(i64::MAX - 1));

    assert!(matches!(
        bind_orders(&[whole], &sites(), 7, Tick::new(0), &policy),
        Err(OrderFault::Overflow)
    ));
    assert!(matches!(
        bind_orders(
            &[whole],
            &sites(),
            7,
            Tick::new(i64::MIN),
            &policy_for(2, u64::MAX)
        ),
        Err(OrderFault::Overflow)
    ));
}

#[test]
fn retries_cannot_duplicate_or_rewrite_a_commercial_obligation() {
    let policy = policy_for(4, 10);
    let order = demand(1, 101, 10, 0, 31, 2);
    let once = bind(&[order], 0, &policy);
    let repeated = bind(&[order, order], 0, &policy);
    assert_eq!(repeated.orders().len(), 1);
    assert_eq!(repeated.binding_digest(), once.binding_digest());

    let mut variants = [order; 4];
    variants[0].order.count += 1;
    variants[1].order.shipment = ShipmentId::new_checked(999);
    variants[2].order.window.1 = Tick::new(32);
    variants[3].unfilled_penalty += 1;
    for changed in variants {
        assert!(matches!(
            bind_orders(&[order, changed], &sites(), 7, Tick::ZERO, &policy),
            Err(OrderFault::ConflictingOrder(id)) if id == order.order.id
        ));
        assert_ne!(
            once.binding_digest(),
            bind(&[changed], 0, &policy).binding_digest(),
            "the full binding must expose a changed commercial premise"
        );
    }
}

#[test]
fn missing_sites_wrong_pools_and_malformed_orders_are_not_supply() {
    let policy = policy_for(4, 10);
    let order = demand(1, 101, 10, 0, 31, 2);
    assert!(matches!(
        bind_orders(&[order], &[], 7, Tick::ZERO, &policy),
        Err(OrderFault::UnknownSite { .. })
    ));
    assert!(matches!(
        bind_orders(&[order], &sites(), 8, Tick::ZERO, &policy),
        Err(OrderFault::WrongCarType {
            expected: 8,
            actual: 7,
            ..
        })
    ));
    let mut collision = sites()[0];
    collision.yard = YardId::new(3);
    assert!(matches!(
        bind_orders(&[order], &[sites()[0], collision], 7, Tick::ZERO, &policy),
        Err(OrderFault::ConflictingSite(_))
    ));
    let mut variants = [order; 5];
    variants[0].order.count = 0;
    variants[1].order.window.1 = variants[1].order.window.0;
    variants[2].order.window.0 = Tick::new(100);
    variants[3].unfilled_penalty = u64::MAX;
    variants[4].order.suitability = Some(frr_plan::schema::SuitabilityRulesRef(Digest::hash(
        b"extra rules",
    )));
    for invalid in variants {
        assert!(matches!(
            bind_orders(&[invalid], &sites(), 7, Tick::ZERO, &policy),
            Err(OrderFault::InvalidOrder { .. })
        ));
    }
    assert!(matches!(
        bind_orders(&[order], &sites(), 7, Tick::ZERO, &policy_for(0, 10)),
        Err(OrderFault::InvalidPolicy(_))
    ));
}

#[test]
fn identical_flow_graphs_cannot_relabel_commercial_orders_or_customer_yards() {
    let policy = policy_for(4, 5);
    let a = demand(1, 101, 10, 10, 20, 1);
    let b = demand(2, 202, 20, 10, 20, 1);
    let bound_a = bind(&[a], 0, &policy);
    let bound_b = bind(&[b], 0, &policy);
    let allocation_a = allocate(&bound_a, 1);
    let allocation_b = allocate(&bound_b, 1);
    assert_eq!(allocation_a.plan(), allocation_b.plan());
    assert_eq!(allocation_a.named(), allocation_b.named());
    assert_eq!(
        bound_b.resolve(&allocation_a),
        Err(OrderFault::BindingMismatch {
            expected: bound_b.binding_digest(),
            actual: bound_a.binding_digest(),
        }),
        "local order index 1 and an identical graph cannot stand in for commercial identity"
    );
    assert_eq!(
        bound_a.resolve(&allocation_b),
        Err(OrderFault::BindingMismatch {
            expected: bound_a.binding_digest(),
            actual: bound_b.binding_digest(),
        })
    );
    let moved_site = SiteYard {
        site: a.order.site,
        yard: YardId::new(3),
    };
    let moved = bind_orders(&[a], &[moved_site], 7, Tick::ZERO, &policy).unwrap();
    assert!(matches!(
        moved.resolve(&allocation_a),
        Err(OrderFault::BindingMismatch { .. })
    ));
}

#[test]
fn allocation_owns_its_sources_and_refuses_foreign_orders_or_an_invalid_roster() {
    let policy = policy_for(4, 5);
    let bound = bind(&[demand(1, 101, 10, 10, 20, 1)], 0, &policy);
    let mut graph = supply(1);
    let mut roster = cars(1);
    let allocation = bound.allocate(&graph, &roster).unwrap();
    let expected_plan = allocation.plan().clone();
    let expected_named = allocation.named().clone();
    let expected_supply = bound.resolve(&allocation).unwrap();
    graph.pool += 1;
    graph.yards[0].initial_cars = 0;
    graph.moves.clear();
    roster[0].car = key(3, 999);
    assert_eq!(allocation.plan(), &expected_plan);
    assert_eq!(allocation.named(), &expected_named);
    assert_eq!(bound.resolve(&allocation).unwrap(), expected_supply);

    let mut foreign_orders = supply(1);
    foreign_orders.orders = bound.orders().to_vec();
    assert!(matches!(
        bound.allocate(&foreign_orders, &cars(1)),
        Err(OrderFault::InvalidPlan(_))
    ));
    assert!(matches!(
        bound.allocate(&supply(1), &[]),
        Err(OrderFault::Roster(RosterFault::InitialCount { .. }))
    ));
    let mut noncar = cars(1);
    noncar[0].car = key(7, 100);
    assert!(matches!(
        bound.allocate(&supply(1), &noncar),
        Err(OrderFault::Roster(RosterFault::NotCar(_)))
    ));
    assert!(bound.allocate(&supply(1), &cars(1)).is_ok());
}

#[test]
fn a_cheaper_shortfall_keeps_its_full_commercial_lineage() {
    let policy = policy_for(4, 5);
    let mut costly = demand(1, 101, 10, 10, 20, 1);
    costly.unfilled_penalty = 0;
    let bound = bind(&[costly], 0, &policy);
    let allocation = allocate(&bound, 1);
    let result = bound.resolve(&allocation).unwrap();
    assert_eq!(result[0].order, costly.order);
    assert!(result[0].cars.is_empty());
    assert_eq!(result[0].unfilled, 1);
    assert_eq!(result[0].reason, Some(ShortfallReason::UnfilledByPlan));
    assert_eq!(result[0].unfilled_cost, 0);
    assert_eq!(allocation.named().deliveries, BTreeMap::new());
}

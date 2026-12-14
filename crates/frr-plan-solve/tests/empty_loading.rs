use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, ShipmentId, ShipperSiteId, YardId},
    money::Currency,
    time::{Tick, TickInterval},
};
use frr_plan::schema::{CarOrder, OrderId};
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyMove, EmptyYard,
    loading::{LoadingFault, LoadingSite, MoveReport, execute},
    orders::{BoundOrders, CarOrderDemand, OrderAllocation, OrderFault, SiteYard, bind_orders},
    roster::InitialEmptyCar,
};
use std::num::NonZeroU64;

fn car(id: u64) -> EntityKey {
    let kind = EntityKindRegistry::built_in().unwrap().kind(3).unwrap();
    EntityKey::new_checked(kind, id).unwrap()
}

fn site(id: u64, spots: u16) -> LoadingSite {
    LoadingSite {
        site: ShipperSiteId::new_checked(id),
        spots,
        spot_ms: 3,
        load_ms: 7,
    }
}

fn demand(id: u8, site: u64, count: u16, end: i64) -> CarOrderDemand {
    let mut digest = [0; 32];
    digest[31] = id;
    CarOrderDemand {
        order: CarOrder {
            id: OrderId(Digest::from_bytes(digest)),
            site: ShipperSiteId::new_checked(site),
            shipment: ShipmentId::new_checked(u64::from(id)),
            car_type: 7,
            count,
            window: TickInterval::new(Tick::new(20), Tick::new(end)).unwrap(),
        },
        unfilled_penalty: 1_000,
    }
}

// Car 1 boards at the junction. Car 2 must first get there from origin.
// Car 3 starts at the serving yard. The two shippers have separate spots.
fn plan(orders: &[CarOrderDemand]) -> (BoundOrders, OrderAllocation) {
    let origin = YardId::new(1);
    let junction = YardId::new(2);
    let yard = YardId::new(3);
    let policy = EmptyDistributionPolicy {
        horizon_buckets: 4,
        bucket_ms: NonZeroU64::new(10),
    };
    let sites = [11, 12].map(|id| SiteYard {
        site: ShipperSiteId::new_checked(id),
        yard,
    });
    let bound = bind_orders(orders, &sites, 7, Tick::new(-10), &policy).unwrap();
    let stock = EmptyInput {
        pool: 42,
        currency: Currency::Usd,
        orders: vec![],
        yards: [origin, junction, yard]
            .into_iter()
            .map(|yard| EmptyYard {
                yard,
                initial_cars: 1,
                storage_capacity: 3,
                holding_cost: 1,
            })
            .collect(),
        moves: vec![
            EmptyMove {
                id: 10,
                from: origin,
                to: junction,
                depart: 0,
                arrive: 1,
                capacity: 1,
                cost: 10,
            },
            EmptyMove {
                id: 20,
                from: junction,
                to: yard,
                depart: 2,
                arrive: 3,
                capacity: 2,
                cost: 10,
            },
            EmptyMove {
                id: 30,
                from: origin,
                to: yard,
                depart: 1,
                arrive: 3,
                capacity: 1,
                cost: 2000,
            },
        ],
    };
    let cars = [(3, yard), (2, origin), (1, junction)]
        .map(|(id, yard)| InitialEmptyCar { car: car(id), yard });
    let allocated = bound.allocate(&stock, &cars).unwrap();
    (bound, allocated)
}

fn report(movement: u64, departure: i64, arrival: i64) -> MoveReport {
    MoveReport {
        movement,
        departed: Tick::new(departure),
        arrived: Tick::new(arrival),
    }
}

#[test]
fn local_car_goes_first_and_spots_remain_occupied_until_ready() {
    let order = demand(1, 11, 4, 90);
    let (bound, allocation) = plan(&[order]);
    let a = report(10, -10, 12);
    let b = report(20, 12, 25);
    let jobs = execute(&bound, &allocation, &[site(11, 2)], &[b, a]).unwrap();
    assert_eq!(bound.resolve(&allocation).unwrap()[0].unfilled, 1);
    assert_eq!(jobs.len(), 3, "no load for a shortfall");
    assert_eq!(allocation.named().movements[&20], [car(1), car(2)]);
    assert_eq!(
        jobs,
        execute(&bound, &allocation, &[site(11, 2)], &[a, b]).unwrap()
    );
    for (job, (id, at, spot, start)) in
        jobs.iter()
            .zip([(3, 20, 0, 20), (1, 25, 1, 25), (2, 25, 0, 30)])
    {
        assert_eq!(job.order, order.order);
        assert_eq!(job.car, car(id));
        assert_eq!(job.planned, Tick::new(20));
        assert_eq!(job.available, Tick::new(at));
        assert_eq!(job.spot, spot);
        assert_eq!(job.start, Tick::new(start));
        assert_eq!(job.placed, Tick::new(start + 3));
        assert_eq!(job.ready, Tick::new(start + 10));
    }
    let serial = execute(&bound, &allocation, &[site(11, 1)], &[a, b]).unwrap();
    assert_eq!(serial[2].ready, Tick::new(50));
}

#[test]
fn early_arrival_waits_for_supply_and_sites_are_independent() {
    let first = demand(1, 11, 1, 90);
    let second = demand(2, 11, 1, 90);
    let third = demand(3, 12, 1, 90);
    let (bound, allocation) = plan(&[third, second, first]);
    let moves = [report(10, -9, 1), report(20, 10, 18)];
    let jobs = execute(&bound, &allocation, &[site(12, 1), site(11, 1)], &moves).unwrap();
    assert_eq!(jobs.len(), 3);
    for (j, (demand, start)) in jobs.iter().zip([(first, 20), (second, 30), (third, 20)]) {
        assert_eq!(j.order, demand.order);
        assert_eq!(j.available, Tick::new(20));
        assert_eq!(j.start, Tick::new(start));
    }
}

#[test]
fn one_report_per_used_movement_and_every_connection_checked() {
    let (bound, allocation) = plan(&[demand(1, 11, 3, 90)]);
    let run = |reports: &[MoveReport]| execute(&bound, &allocation, &[site(11, 1)], reports);
    let a = report(10, -10, 11);
    let b = report(20, 11, 24);
    assert_eq!(run(&[b]), Err(LoadingFault::MissingReport(10)));
    assert_eq!(run(&[a]), Err(LoadingFault::MissingReport(20)));
    assert_eq!(run(&[a, b, b]), Err(LoadingFault::DuplicateReport(20)));
    assert_eq!(
        run(&[a, b, report(30, 0, 20)]),
        Err(LoadingFault::UnexpectedReport(30))
    );
    assert_eq!(
        run(&[a, b, report(99, 5, 6)]),
        Err(LoadingFault::UnexpectedReport(99))
    );
    assert_eq!(
        run(&[a, report(20, 11, 11)]),
        Err(LoadingFault::InvalidDuration(20))
    );
    assert!(matches!(
        run(&[report(10, -11, 0), b]),
        Err(LoadingFault::EarlyDeparture { movement: 10, .. })
    ));
    assert!(matches!(
        run(&[report(10, -10, 0), report(20, 9, 20)]),
        Err(LoadingFault::EarlyDeparture { movement: 20, .. })
    ));
    // Car 1 can make this departure. Car 2 misses by a single millisecond.
    assert_eq!(
        run(&[a, report(20, 10, 24)]),
        Err(LoadingFault::MissedConnection {
            car: car(2),
            movement: 20,
            arrived: Tick::new(11),
            departed: Tick::new(10)
        })
    );
    assert!(run(&[a, b]).is_ok(), "arrival at departure is sufficient");
}

#[test]
fn last_job_at_exclusive_end_rejects_the_entire_run() {
    let order = demand(1, 11, 3, 50);
    let (bound, allocation) = plan(&[order]);
    let moves = [report(10, -10, 0), report(20, 10, 20)];
    assert_eq!(
        execute(&bound, &allocation, &[site(11, 1)], &moves),
        Err(LoadingFault::OutsideWindow {
            order: order.order.id,
            car: car(3),
            ready: Tick::new(50),
            end: Tick::new(50)
        })
    );
    assert_eq!(
        execute(&bound, &allocation, &[site(11, 2)], &moves)
            .unwrap()
            .len(),
        3,
        "a failed run does not mutate the allocation"
    );
}

#[test]
fn site_constraints_binding_and_clock_are_checked() {
    let (bound, allocation) = plan(&[demand(1, 11, 1, 90)]);
    let load = |sites: &[LoadingSite]| execute(&bound, &allocation, sites, &[]);
    let row = site(11, 1);
    assert_eq!(load(&[]), Err(LoadingFault::MissingSite(row.site)));
    assert_eq!(
        load(&[row, row]),
        Err(LoadingFault::DuplicateSite(row.site))
    );
    for bad in [
        site(11, 0),
        LoadingSite { spot_ms: 0, ..row },
        LoadingSite { load_ms: 0, ..row },
    ] {
        assert_eq!(load(&[bad]), Err(LoadingFault::InvalidSite(row.site)));
    }
    for bad in [
        LoadingSite {
            spot_ms: u64::MAX,
            ..row
        },
        LoadingSite {
            load_ms: u64::MAX,
            ..row
        },
    ] {
        assert_eq!(load(&[bad]), Err(LoadingFault::Overflow(car(3))));
    }
    let (other, _) = plan(&[demand(2, 11, 1, 90)]);
    assert!(matches!(
        execute(&other, &allocation, &[row], &[]),
        Err(LoadingFault::Order(OrderFault::BindingMismatch { .. }))
    ));
    let mut off_grid = demand(1, 11, 2, 29);
    off_grid.order.window.start = Tick::new(21);
    let (bound, allocation) = plan(&[off_grid]);
    assert!(execute(&bound, &allocation, &[], &[]).unwrap().is_empty());
}

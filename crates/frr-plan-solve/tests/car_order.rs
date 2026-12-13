mod common;

use std::collections::BTreeMap;

use common::{at, car, movement};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{EntityKey, EntityKindRegistry, InterchangeId, ShipmentId, ShipperSiteId, YardId},
    quantity::DurationMs,
    service::{MechanicalDisposition, PlanId},
    time::Tick,
};
use frr_plan::{
    check::itinerary::{CarryingLeg, CheckInput, Handoff, ReleasedCar, Transfer, check_itinerary},
    schema::{PlanVersionRef, ServicePromiseId},
};
use frr_plan_solve::{
    booking::{Section, SectionCapacity, sections},
    car_order::{
        CandidateRefusal, CarAssignment, CarOrderBook, EmptyCar, OrderFault, OrderOutcome,
        OrderRequest, OrderResult, StockState,
    },
    itinerary::{Gap, SearchFault},
};

fn plan() -> PlanVersionRef {
    PlanVersionRef {
        plan: PlanId::new(7),
        version: 2,
        digest: Digest::hash(b"rolling freight"),
    }
}

fn cut() -> EvidenceCutId {
    EvidenceCutId::from_digest(Digest::hash(b"named-car order cut"))
}

fn stock(id: u64, yard: u32) -> EmptyCar {
    EmptyCar {
        car: car(id),
        car_type: 7,
        yard: YardId::new(yard),
        available_at: at(0),
        reported_at: at(0),
        stock: StockState::EmptyAvailable,
        mechanical: MechanicalDisposition::InService,
        may_serve: vec![ShipperSiteId::new_checked(10)],
    }
}

fn order(id: u64) -> OrderRequest {
    OrderRequest {
        id,
        priority: 0,
        site: ShipperSiteId::new_checked(10),
        shipment: ShipmentId::new_checked(1000 + id),
        promise: ServicePromiseId(2000 + id),
        car_type: 7,
        count: 1,
        loading_yard: YardId::new(2),
        destination: YardId::new(3),
        window: (at(100), at(140)),
        loading_ms: DurationMs::new(10 * 60_000),
        reported_at: at(0),
    }
}

fn movements() -> Vec<CarryingLeg> {
    vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(20, 2, 3, 160, 180, 101),
    ]
}

fn capacities(rows: &[CarryingLeg], capacity: u32) -> Vec<SectionCapacity> {
    rows.iter()
        .flat_map(sections)
        .map(|section| SectionCapacity { section, capacity })
        .collect()
}

fn book(rows: Vec<CarryingLeg>, inventory: Vec<EmptyCar>, capacity: u32) -> CarOrderBook {
    let caps = capacities(&rows, capacity);
    CarOrderBook::new(plan(), cut(), rows, vec![], caps, inventory).unwrap()
}

fn assignments(result: &OrderResult) -> &[CarAssignment] {
    match &result.outcome {
        OrderOutcome::Planned { assignments, .. } => assignments,
        other => panic!("expected evaluated order, got {other:?}"),
    }
}

fn refusals(result: &OrderResult) -> Vec<(EntityKey, CandidateRefusal)> {
    match &result.outcome {
        OrderOutcome::Planned { rejected, .. } => {
            rejected.iter().map(|r| (r.car, r.reason.clone())).collect()
        }
        other => panic!("expected evaluated order, got {other:?}"),
    }
}

#[test]
fn empty_supply_loading_and_loaded_route_are_checked_and_share_capacity() {
    let rows = movements();
    let inventory = stock(1, 1);
    let request = order(1);
    let mut book = book(rows.clone(), vec![inventory.clone()], 1);
    let result = book.assign(&[request], at(0)).unwrap();
    let assignment = &assignments(&result.orders[0])[0];
    assert_eq!(assignment.car, car(1));
    assert_eq!(assignment.supplied_at, at(80));
    assert_eq!(assignment.loading_start, at(100));
    assert_eq!(assignment.loaded_ready, at(110));
    assert_eq!(assignment.loaded.trip.planned_delivery, at(180));
    assert!(assignment.loading_handoff.is_none());
    assert_eq!(book.assigned_order(car(1)), Some(1));

    // Independently walk each path using original evidence, then reconstruct
    // occupancy from both paths rather than trusting the producer's ledger.
    let empty = assignment.empty.as_ref().unwrap();
    let mut counted = BTreeMap::<Section, u32>::new();
    for (trip, origin, destination, ready) in [
        (
            empty,
            inventory.yard,
            request.loading_yard,
            inventory.available_at,
        ),
        (
            &assignment.loaded,
            request.loading_yard,
            request.destination,
            assignment.loaded_ready,
        ),
    ] {
        let receipt = check_itinerary(
            &trip.trip,
            &CheckInput {
                cut: cut(),
                plan: plan(),
                release: ReleasedCar {
                    car: car(1),
                    shipment: request.shipment,
                    promise: request.promise,
                    origin,
                    destination,
                    ready,
                },
                movements: &rows,
                transfers: &[],
                carried: &[],
                ready_orders: &[],
                local: None,
            },
            &trip.witnesses,
        )
        .unwrap();
        assert_eq!(
            receipt, trip.receipt,
            "returned path must pass the independent checker"
        );
        for section in trip
            .witnesses
            .iter()
            .flat_map(|w| sections(&rows[w.movement]))
        {
            *counted.entry(section).or_default() += 1;
        }
    }
    assert_eq!(
        counted.len(),
        2,
        "empty and loaded train sections are both reserved"
    );
    for (section, usage) in &result.utilization {
        assert_eq!(usage.booked, counted.get(section).copied().unwrap_or(0));
        assert!(usage.booked <= usage.capacity);
    }
    eprintln!("checked both itineraries and reconstructed both section reservations");
}

#[test]
fn repair_only_nearest_car_is_skipped_for_a_suitable_empty() {
    let mut nearer = stock(1, 2);
    nearer.mechanical = MechanicalDisposition::RepairOnly;
    let mut book = book(movements(), vec![stock(2, 1), nearer], 1);
    let result = book.assign(&[order(1)], at(0)).unwrap();
    assert_eq!(assignments(&result.orders[0])[0].car, car(2));
    assert_eq!(
        refusals(&result.orders[0]),
        vec![(
            car(1),
            CandidateRefusal::Mechanical {
                disposition: MechanicalDisposition::RepairOnly,
            },
        )]
    );
    assert_eq!(book.assigned_order(car(1)), None);
}

#[test]
fn availability_requires_delivered_empty_mechanically_eligible_site_authorized_type() {
    let mut inventory: Vec<_> = (1..=8).map(|id| stock(id, 2)).collect();
    inventory[0].reported_at = at(1);
    inventory[1].stock = StockState::Loaded;
    inventory[2].stock = StockState::Assigned;
    inventory[3].mechanical = MechanicalDisposition::Held;
    inventory[4].mechanical = MechanicalDisposition::Unresolved;
    inventory[5].car_type = 99;
    inventory[6].may_serve.clear();
    let mut book = book(movements(), inventory, 8);
    let result = book.assign(&[order(1)], at(0)).unwrap();
    assert_eq!(assignments(&result.orders[0])[0].car, car(8));
    let r = refusals(&result.orders[0]);
    assert_eq!(r.len(), 7);
    assert!(matches!(r[0].1, CandidateRefusal::ReportUnavailable { .. }));
    assert!(matches!(
        r[1].1,
        CandidateRefusal::NotEmpty {
            stock: StockState::Loaded
        }
    ));
    assert!(matches!(
        r[2].1,
        CandidateRefusal::NotEmpty {
            stock: StockState::Assigned
        }
    ));
    assert!(matches!(
        r[3].1,
        CandidateRefusal::Mechanical {
            disposition: MechanicalDisposition::Held
        }
    ));
    assert!(matches!(
        r[4].1,
        CandidateRefusal::Mechanical {
            disposition: MechanicalDisposition::Unresolved
        }
    ));
    assert!(matches!(
        r[5].1,
        CandidateRefusal::CarType {
            required: 7,
            actual: 99
        }
    ));
    assert!(matches!(r[6].1, CandidateRefusal::SiteNotPermitted { .. }));
}

#[test]
fn future_order_is_deferred_without_sealing_a_retry_result() {
    let mut book = book(movements(), vec![stock(1, 2)], 1);
    let mut request = order(1);
    request.reported_at = at(10);
    let result = book.assign(&[request], at(0)).unwrap();
    assert!(matches!(
        result.orders[0].outcome,
        OrderOutcome::AwaitingReport { reported_at } if reported_at == at(10)
    ));
    assert!(book.result(1).is_none());
    assert!(book.utilization().values().all(|u| u.booked == 0));
    let delivered = book.assign(&[request], at(10)).unwrap();
    assert!(!delivered.orders[0].replayed);
    assert_eq!(assignments(&delivered.orders[0]).len(), 1);
}

#[test]
fn frozen_unfilled_outcome_replays_after_inventory_report_becomes_available() {
    let mut later = stock(1, 2);
    later.reported_at = at(10);
    let mut book = book(movements(), vec![later], 1);
    let first = book.assign(&[order(1)], at(0)).unwrap();
    assert!(assignments(&first.orders[0]).is_empty());
    let retry = book.assign(&[order(1)], at(10)).unwrap();
    assert!(retry.orders[0].replayed);
    assert_eq!(retry.orders[0].evaluated_at, at(0));
    assert!(assignments(&retry.orders[0]).is_empty());
    assert_eq!(
        book.last_built_at(),
        Some(at(0)),
        "pure replay does not advance the decision clock"
    );
    let new = book.assign(&[order(2)], at(10)).unwrap();
    assert_eq!(assignments(&new.orders[0])[0].car, car(1));
}

#[test]
fn identical_retries_replay_old_assignments_even_at_an_earlier_tick() {
    let mut book = book(movements(), vec![stock(1, 2)], 1);
    let original = book.assign(&[order(1)], at(20)).unwrap();
    let occupancy = book.utilization().clone();
    let digest = assignments(&original.orders[0])[0].loaded.receipt;
    let retry = book.assign(&[order(1)], at(0)).unwrap();
    assert!(retry.orders[0].replayed);
    assert_eq!(retry.orders[0].evaluated_at, at(20));
    assert_eq!(assignments(&retry.orders[0])[0].loaded.receipt, digest);
    assert_eq!(book.utilization(), &occupancy);
    assert_eq!(book.last_built_at(), Some(at(20)));
    assert_eq!(book.results().count(), 1);
}

#[test]
fn conflicting_retries_duplicates_and_backdated_new_orders_change_nothing() {
    let mut book = book(movements(), vec![stock(1, 2), stock(2, 2)], 2);
    book.assign(&[order(1)], at(20)).unwrap();
    let before = book.utilization().clone();
    let mut changed = order(1);
    changed.count = 2;
    assert_eq!(
        book.assign(&[order(2), changed], at(30)).unwrap_err(),
        OrderFault::OrderConflict(1)
    );
    assert_eq!(
        book.assign(&[order(2), order(2)], at(30)).unwrap_err(),
        OrderFault::DuplicateOrder(2)
    );
    assert_eq!(
        book.assign(&[order(1), order(2)], at(19)).unwrap_err(),
        OrderFault::Backdated {
            previous: at(20),
            supplied: at(19)
        }
    );
    assert_eq!(book.utilization(), &before);
    assert_eq!(book.assigned_order(car(2)), None);
    assert!(book.result(2).is_none());
    assert_eq!(book.last_built_at(), Some(at(20)));
}

#[test]
fn malformed_later_order_rolls_back_the_entire_batch() {
    let mut book = book(movements(), vec![stock(1, 2)], 1);
    let mut malformed = order(2);
    malformed.window.1 = malformed.window.0;
    assert!(matches!(
        book.assign(&[order(1), malformed], at(0)),
        Err(OrderFault::InvalidOrder { order: 2, .. })
    ));
    assert!(book.utilization().values().all(|u| u.booked == 0));
    assert!(book.result(1).is_none());
    assert_eq!(book.last_built_at(), None);
    for mutation in [0, 1] {
        let mut request = order(1);
        if mutation == 0 {
            request.count = 0;
        } else {
            request.destination = request.loading_yard;
        }
        assert!(matches!(
            book.assign(&[request], at(0)),
            Err(OrderFault::InvalidOrder { .. })
        ));
    }
}

#[test]
fn failed_loaded_leg_restores_empty_capacity_and_car_for_the_next_order() {
    let rows = vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(20, 2, 3, 95, 120, 101),
    ];
    let mut book = book(rows, vec![stock(1, 1)], 1);
    let mut fitting = order(2);
    fitting.window = (at(80), at(85));
    fitting.loading_ms = DurationMs::ZERO;
    let result = book.assign(&[fitting, order(1)], at(0)).unwrap();
    assert_eq!(result.orders[0].request.id, 1);
    assert!(assignments(&result.orders[0]).is_empty());
    assert!(matches!(
        refusals(&result.orders[0])[0].1,
        CandidateRefusal::LoadedRoute { .. }
    ));
    assert_eq!(assignments(&result.orders[1])[0].car, car(1));
    assert_eq!(book.assigned_order(car(1)), Some(2));
    assert!(book.utilization().values().all(|u| u.booked == 1));
}

#[test]
fn full_loaded_train_does_not_spend_a_positioning_slot() {
    let rows = movements();
    let mut caps = capacities(&rows, 1);
    caps[1].capacity = 0;
    let mut book = CarOrderBook::new(plan(), cut(), rows, vec![], caps, vec![stock(1, 1)]).unwrap();
    let result = book.assign(&[order(1)], at(0)).unwrap();
    assert!(matches!(
        refusals(&result.orders[0])[0].1,
        CandidateRefusal::LoadedCapacity { .. }
    ));
    assert!(book.utilization().values().all(|u| u.booked == 0));
    assert_eq!(book.assigned_order(car(1)), None);
}

#[test]
fn full_empty_train_and_missing_empty_route_are_distinct_refusals() {
    let rows = movements();
    let mut caps = capacities(&rows, 1);
    caps[0].capacity = 0;
    let mut book = CarOrderBook::new(
        plan(),
        cut(),
        rows,
        vec![],
        caps,
        vec![stock(1, 1), stock(2, 9)],
    )
    .unwrap();
    let result = book.assign(&[order(1)], at(0)).unwrap();
    let rejected = refusals(&result.orders[0]);
    assert!(matches!(
        rejected[0].1,
        CandidateRefusal::EmptyCapacity { .. }
    ));
    assert!(matches!(rejected[1].1, CandidateRefusal::EmptyRoute { .. }));
}

#[test]
fn partial_fill_reserves_each_car_once_across_successive_batches() {
    let mut book = book(movements(), vec![stock(2, 2), stock(1, 2)], 5);
    let mut large = order(1);
    large.count = 3;
    let first = book.assign(&[large], at(0)).unwrap();
    assert!(matches!(
        &first.orders[0].outcome,
        OrderOutcome::Planned { unfilled: 1, .. }
    ));
    assert_eq!(
        assignments(&first.orders[0])
            .iter()
            .map(|a| a.car)
            .collect::<Vec<_>>(),
        vec![car(1), car(2)]
    );
    let second = book.assign(&[order(2)], at(1)).unwrap();
    assert!(assignments(&second.orders[0]).is_empty());
    assert!(
        refusals(&second.orders[0])
            .iter()
            .all(|(_, r)| *r == CandidateRefusal::Reserved { order: 1 })
    );
    assert_eq!(
        book.utilization().values().map(|u| u.booked).sum::<u32>(),
        2
    );
}

#[test]
fn priority_then_order_id_and_supply_then_car_id_are_stable() {
    let mut a = stock(1, 2);
    a.available_at = at(20);
    let b = stock(2, 2);
    let c = stock(3, 2);
    let mut low = order(1);
    low.priority = 5;
    let high = order(2);
    let peer = order(3);
    let mut left = book(movements(), vec![a.clone(), b.clone(), c.clone()], 3);
    let mut reversed_rows = movements();
    reversed_rows.reverse();
    let mut right = book(reversed_rows, vec![c, b, a], 3);
    let l = left.assign(&[low, peer, high], at(0)).unwrap();
    let r = right.assign(&[high, peer, low], at(0)).unwrap();
    let summarize = |rows: &[OrderResult]| {
        rows.iter()
            .map(|row| {
                let a = &assignments(row)[0];
                (
                    row.request.id,
                    a.car,
                    a.empty.as_ref().map(|p| p.receipt),
                    a.loaded.receipt,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(summarize(&l.orders), summarize(&r.orders));
    assert_eq!(
        l.orders
            .iter()
            .map(|row| (row.request.id, assignments(row)[0].car))
            .collect::<Vec<_>>(),
        vec![(2, car(2)), (3, car(3)), (1, car(1))]
    );
}

#[test]
fn already_local_empty_waits_for_availability_without_inventing_a_train_leg() {
    let mut local = stock(1, 2);
    local.available_at = at(110);
    let mut book = book(movements(), vec![local], 1);
    let result = book.assign(&[order(1)], at(0)).unwrap();
    let a = &assignments(&result.orders[0])[0];
    assert!(a.empty.is_none());
    assert_eq!(a.supplied_at, at(110));
    assert_eq!(a.loaded_ready, at(120));
    assert_eq!(
        book.utilization().values().map(|u| u.booked).sum::<u32>(),
        1
    );
}

#[test]
fn loading_end_is_allowed_but_start_at_window_end_and_cutoff_equality_are_not() {
    for (available, finish, expected) in [(100, 110, true), (110, 110, false), (100, 150, false)] {
        let mut local = stock(1, 2);
        local.available_at = at(available);
        let mut request = order(1);
        request.window = (at(100), at(finish));
        request.loading_ms = DurationMs::new(u64::try_from(at(finish - 100).get()).unwrap());
        let mut book = book(movements(), vec![local], 1);
        let result = book.assign(&[request], at(0)).unwrap();
        assert_eq!(
            !assignments(&result.orders[0]).is_empty(),
            expected,
            "availability={available}, finish={finish}"
        );
        if available == 110 {
            assert!(matches!(
                refusals(&result.orders[0])[0].1,
                CandidateRefusal::LoadingWindow { .. }
            ));
        } else if finish == 150 {
            assert!(matches!(
                refusals(&result.orders[0])[0].1,
                CandidateRefusal::LoadedRoute {
                    first_gap: Gap::MissedBoarding { .. },
                    ..
                }
            ));
        }
    }
}

#[test]
fn huge_loading_duration_is_a_window_refusal_without_arithmetic_wrap() {
    let mut request = order(1);
    request.loading_ms = DurationMs::new(u64::MAX);
    request.window = (Tick::new(i64::MAX - 100), Tick::new(i64::MAX));
    let mut book = book(movements(), vec![stock(1, 2)], 1);
    let result = book.assign(&[request], at(0)).unwrap();
    assert!(matches!(
        refusals(&result.orders[0])[0].1,
        CandidateRefusal::LoadingWindow { .. }
    ));
    assert!(book.utilization().values().all(|u| u.booked == 0));
}

#[test]
fn loading_does_not_erase_a_required_carrier_handoff() {
    let rows = vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(20, 2, 3, 160, 180, 202),
    ];
    let mut without = book(rows.clone(), vec![stock(1, 1)], 1);
    let denied = without.assign(&[order(1)], at(0)).unwrap();
    assert!(matches!(
        refusals(&denied.orders[0])[0].1,
        CandidateRefusal::LoadedRoute {
            first_gap: Gap::MissingHandoff { .. },
            ..
        }
    ));
    assert!(without.utilization().values().all(|u| u.booked == 0));

    for (eligible, admitted) in [(140, true), (150, false)] {
        let transfer = Transfer {
            inbound: 0,
            outbound: 1,
            standard: DurationMs::new(10 * 60_000),
            handoff: Some(Handoff {
                interchange: InterchangeId::new_checked(9),
                from: rows[0].carrier,
                to: rows[1].carrier,
                eligible_at: at(eligible),
            }),
        };
        let mut book = CarOrderBook::new(
            plan(),
            cut(),
            rows.clone(),
            vec![transfer],
            capacities(&rows, 1),
            vec![stock(1, 1)],
        )
        .unwrap();
        let result = book.assign(&[order(1)], at(0)).unwrap();
        assert_eq!(!assignments(&result.orders[0]).is_empty(), admitted);
        if admitted {
            let witness = assignments(&result.orders[0])[0].loading_handoff.unwrap();
            assert_eq!(witness.inbound, 0);
            assert_eq!(witness.outbound, 1);
            assert_eq!(
                witness.handoff.unwrap().interchange,
                InterchangeId::new_checked(9)
            );
        } else {
            assert!(matches!(
                refusals(&result.orders[0])[0].1,
                CandidateRefusal::LoadedRoute {
                    first_gap: Gap::MissedBoarding { .. },
                    ..
                }
            ));
        }
    }
}

#[test]
fn infeasible_nearer_car_does_not_hide_a_farther_feasible_car() {
    let rows = vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(11, 4, 2, 50, 90, 202),
        movement(20, 2, 3, 160, 180, 202),
    ];
    let mut book = book(rows, vec![stock(1, 1), stock(2, 4)], 1);
    let result = book.assign(&[order(1)], at(0)).unwrap();
    assert_eq!(assignments(&result.orders[0])[0].car, car(2));
    assert!(matches!(
        refusals(&result.orders[0])[0].1,
        CandidateRefusal::LoadedRoute {
            first_gap: Gap::MissingHandoff { .. },
            ..
        }
    ));
    assert_eq!(book.assigned_order(car(1)), None);
}

#[test]
fn empty_movement_and_another_orders_loaded_movement_compete_for_the_same_section() {
    let mut book = book(movements(), vec![stock(1, 1), stock(2, 1)], 1);
    let first = book.assign(&[order(1)], at(0)).unwrap();
    assert_eq!(assignments(&first.orders[0])[0].car, car(1));
    let mut second = order(2);
    second.loading_yard = YardId::new(1);
    second.destination = YardId::new(2);
    second.window = (at(0), at(20));
    second.loading_ms = DurationMs::ZERO;
    let result = book.assign(&[second], at(0)).unwrap();
    assert!(assignments(&result.orders[0]).is_empty());
    let rejected = refusals(&result.orders[0]);
    assert_eq!(rejected[0].1, CandidateRefusal::Reserved { order: 1 });
    assert!(matches!(
        rejected[1].1,
        CandidateRefusal::LoadedCapacity { .. }
    ));
    assert!(book.utilization().values().all(|u| u.booked == 1));
}

#[test]
fn malformed_search_cannot_commit_capacity_or_an_order_result() {
    let mut rows = movements();
    rows.push(rows[0].clone());
    // One capacity row per section: the ambiguity is found by search after
    // the constructor has admitted the ordinary section ledger.
    let caps = capacities(&rows[..2], 2);
    let mut book = CarOrderBook::new(plan(), cut(), rows, vec![], caps, vec![stock(1, 2)]).unwrap();
    let err = book.assign(&[order(1)], at(0)).unwrap_err();
    assert!(matches!(
        err,
        OrderFault::Search(SearchFault::AmbiguousMovement { .. })
    ));
    assert!(book.utilization().values().all(|u| u.booked == 0));
    assert!(book.result(1).is_none());
}

#[test]
fn inventory_rejects_duplicate_identity_and_non_car_entity() {
    let rows = movements();
    assert_eq!(
        CarOrderBook::new(
            plan(),
            cut(),
            rows.clone(),
            vec![],
            capacities(&rows, 1),
            vec![stock(1, 1), stock(1, 2)],
        )
        .unwrap_err(),
        OrderFault::DuplicateCar(car(1))
    );
    let mut invalid = stock(1, 1);
    invalid.car =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(1).unwrap(), 1)
            .unwrap();
    assert_eq!(
        CarOrderBook::new(
            plan(),
            cut(),
            rows.clone(),
            vec![],
            capacities(&rows, 1),
            vec![invalid.clone()],
        )
        .unwrap_err(),
        OrderFault::WrongCarKind(invalid.car)
    );
}

#[test]
fn later_empty_arrival_can_make_the_same_car_feasible_without_an_invented_handoff() {
    let rows = vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(11, 1, 2, 50, 90, 202),
        movement(20, 2, 3, 160, 180, 202),
    ];
    let mut left = book(rows.clone(), vec![stock(1, 1)], 1);
    let mut reversed = rows.clone();
    reversed.reverse();
    let mut right = book(reversed, vec![stock(1, 1)], 1);
    let original = left.assign(&[order(1)], at(0)).unwrap();
    let permuted = right.assign(&[order(1)], at(0)).unwrap();
    let a = &assignments(&original.orders[0])[0];
    let b = &assignments(&permuted.orders[0])[0];
    assert_eq!(a.car, car(1));
    assert_eq!(a.supplied_at, at(90));
    assert_eq!(a.empty.as_ref().unwrap().trip.legs[0].run.service.get(), 11);
    assert_eq!(
        a.empty.as_ref().unwrap().receipt,
        b.empty.as_ref().unwrap().receipt
    );
    assert_eq!(a.loaded.receipt, b.loaded.receipt);
    assert!(a.loading_handoff.is_none());
    assert_eq!(
        left.utilization()[&sections(&rows[0]).next().unwrap()].booked,
        0
    );
    assert_eq!(
        left.utilization()[&sections(&rows[1]).next().unwrap()].booked,
        1
    );
    assert_eq!(
        left.utilization()[&sections(&rows[2]).next().unwrap()].booked,
        1
    );
    eprintln!(
        "later same-carrier empty arrival supplies the order; failed earlier trial spends no slot"
    );
}

#[test]
fn empty_route_may_pass_loading_yard_before_its_eligible_final_arrival() {
    let rows = vec![
        movement(10, 1, 2, 40, 60, 101),
        movement(11, 2, 4, 80, 90, 101),
        movement(12, 4, 2, 110, 120, 202),
        movement(20, 2, 3, 160, 180, 202),
    ];
    let transfers = vec![
        Transfer {
            inbound: 0,
            outbound: 1,
            standard: DurationMs::new(5 * 60_000),
            handoff: None,
        },
        Transfer {
            inbound: 1,
            outbound: 2,
            standard: DurationMs::new(5 * 60_000),
            handoff: Some(Handoff {
                interchange: InterchangeId::new_checked(9),
                from: rows[1].carrier,
                to: rows[2].carrier,
                eligible_at: at(95),
            }),
        },
    ];
    let mut book = CarOrderBook::new(
        plan(),
        cut(),
        rows.clone(),
        transfers.clone(),
        capacities(&rows, 1),
        vec![stock(1, 1)],
    )
    .unwrap();
    let result = book.assign(&[order(1)], at(0)).unwrap();
    let a = &assignments(&result.orders[0])[0];
    let empty = a.empty.as_ref().unwrap();
    assert_eq!(
        empty
            .trip
            .legs
            .iter()
            .map(|leg| leg.run.service.get())
            .collect::<Vec<_>>(),
        vec![10, 11, 12]
    );
    assert_eq!(a.supplied_at, at(120));
    assert_eq!(a.loaded_ready, at(130));
    assert!(a.loading_handoff.is_none());
    assert_eq!(
        check_itinerary(
            &empty.trip,
            &CheckInput {
                cut: cut(),
                plan: plan(),
                release: ReleasedCar {
                    car: car(1),
                    shipment: order(1).shipment,
                    promise: order(1).promise,
                    origin: YardId::new(1),
                    destination: YardId::new(2),
                    ready: at(0),
                },
                movements: &rows,
                transfers: &transfers,
                carried: &[],
                ready_orders: &[],
                local: None,
            },
            &empty.witnesses,
        )
        .unwrap(),
        empty.receipt
    );
    assert!(book.utilization().values().all(|u| u.booked == 1));
}

#[test]
fn equal_time_alternative_arrivals_use_canonical_service_order() {
    let rows = vec![
        movement(10, 1, 2, 40, 80, 101),
        movement(12, 1, 2, 50, 90, 202),
        movement(11, 1, 2, 50, 90, 202),
        movement(20, 2, 3, 160, 180, 202),
    ];
    let mut left = book(rows.clone(), vec![stock(1, 1)], 1);
    let mut reversed = rows;
    reversed.reverse();
    let mut right = book(reversed, vec![stock(1, 1)], 1);
    let a = left.assign(&[order(1)], at(0)).unwrap();
    let b = right.assign(&[order(1)], at(0)).unwrap();
    let empty_a = assignments(&a.orders[0])[0].empty.as_ref().unwrap();
    let empty_b = assignments(&b.orders[0])[0].empty.as_ref().unwrap();
    assert_eq!(empty_a.trip.legs[0].run.service.get(), 11);
    assert_eq!(empty_a.receipt, empty_b.receipt);
}

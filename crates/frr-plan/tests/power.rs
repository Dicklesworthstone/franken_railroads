use frr_core::{
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{DurationMs, Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_net_schema::AnchorId;
use frr_plan::power::{
    PowerAssignment, PowerDuty, PowerEntityKind, PowerFault, PowerPlan, PowerUnit, PowerUse,
    check_power,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}
fn train(serial: u64) -> EntityKey {
    key(2, serial)
}
fn loco(serial: u64) -> EntityKey {
    key(7, serial)
}

fn unit(serial: u64, at: u128, available_at: i64) -> PowerUnit {
    PowerUnit {
        locomotive: loco(serial),
        carrier: RailroadId::new_checked(101),
        at: AnchorId::new(at),
        available_at: Tick::new(available_at),
        serviceable: true,
        mass: Kg::new(180_000),
        length: Mm::new(20_000),
    }
}
fn duty(serial: u64, from: u128, to: u128, start: i64, end: i64, turn: u64) -> PowerDuty {
    PowerDuty {
        train: train(serial),
        carrier: RailroadId::new_checked(101),
        from: AnchorId::new(from),
        to: AnchorId::new(to),
        occupied: TickInterval {
            start: Tick::new(start),
            end: Tick::new(end),
        },
        locomotives: 1,
        powered: 1,
        turnaround: DurationMs::new(turn),
    }
}
fn assignment(serial: u64, locomotive: u64) -> PowerAssignment {
    PowerAssignment {
        train: train(serial),
        units: vec![PowerUse {
            locomotive: loco(locomotive),
            powered: true,
        }],
    }
}
fn round_trip() -> PowerPlan {
    PowerPlan {
        fleet: vec![unit(1, 1, 0)],
        duties: vec![duty(10, 1, 2, 100, 200, 20), duty(20, 2, 1, 220, 300, 0)],
        assignments: vec![assignment(10, 1), assignment(20, 1)],
    }
}

#[test]
fn one_physical_unit_runs_out_and_back_after_rear_clearance_and_turnaround() {
    let plan = round_trip();
    let checked = check_power(&plan).unwrap();
    assert_eq!(checked.predecessor(train(10), loco(1)), None);
    assert_eq!(checked.predecessor(train(20), loco(1)), Some(train(10)));
    assert_eq!(checked.unit(loco(1)), Some(&plan.fleet[0]));
    assert_eq!(checked.duty(train(20)), Some(&plan.duties[1]));
    assert_eq!(checked.assignment(train(10)), Some(&plan.assignments[0]));
    let totals = checked.totals(train(20)).unwrap();
    assert_eq!((totals.locomotives, totals.powered), (1, 1));
    assert_eq!((totals.mass.get(), totals.length.get()), (180_000, 20_000));
    assert_eq!(checked.fleet().len(), 1);
}

#[test]
fn unit_remains_unavailable_through_rear_clearance_and_turnaround() {
    let mut plan = round_trip();
    for start in [150, 200, 219] {
        plan.duties[1].occupied.start = Tick::new(start);
        assert_eq!(
            check_power(&plan).unwrap_err(),
            PowerFault::Unavailable {
                train: train(20),
                locomotive: loco(1),
                available_at: Tick::new(220),
                requested_at: Tick::new(start),
                previous: Some(train(10)),
            },
            "a head arrival or nonoverlapping train interval cannot erase turnaround",
        );
    }
    plan.duties[1].occupied.start = Tick::new(220);
    assert!(
        check_power(&plan).is_ok(),
        "equality at completed turnaround must work"
    );
    plan.duties[0].turnaround = DurationMs::ZERO;
    plan.duties[1].occupied.start = Tick::new(200);
    assert!(
        check_power(&plan).is_ok(),
        "half-open release precedes an equal-tick start"
    );
}

#[test]
fn initial_location_and_release_location_are_both_required() {
    let mut plan = round_trip();
    plan.fleet[0].at = AnchorId::new(9);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::WrongLocation {
            train: train(10),
            locomotive: loco(1),
            expected: AnchorId::new(1),
            actual: AnchorId::new(9),
            previous: None,
        },
    );
    plan.fleet[0].at = AnchorId::new(1);
    plan.duties[1].from = AnchorId::new(1);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::WrongLocation {
            train: train(20),
            locomotive: loco(1),
            expected: AnchorId::new(1),
            actual: AnchorId::new(2),
            previous: Some(train(10)),
        },
        "a long gap supplies no positioning movement",
    );
}

#[test]
fn initial_availability_cannot_be_replaced_by_the_first_departure_time() {
    let mut plan = round_trip();
    plan.fleet[0].available_at = Tick::new(101);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::Unavailable {
            train: train(10),
            locomotive: loco(1),
            available_at: Tick::new(101),
            requested_at: Tick::new(100),
            previous: None,
        },
    );
}

#[test]
fn overnight_return_uses_elapsed_ticks_and_exact_turnaround_boundary() {
    let day = 86_400_000;
    let mut plan = PowerPlan {
        fleet: vec![unit(1, 1, day - 10_000)],
        duties: vec![
            duty(10, 1, 2, day - 5_000, day - 1_000, 3_000),
            duty(20, 2, 1, day + 2_000, day + 10_000, 0),
        ],
        assignments: vec![assignment(10, 1), assignment(20, 1)],
    };
    assert!(
        check_power(&plan).is_ok(),
        "a calendar-day boundary does not reset the pool"
    );
    plan.duties[1].occupied.start = Tick::new(day + 1_999);
    assert!(matches!(
        check_power(&plan),
        Err(PowerFault::Unavailable { available_at, .. }) if available_at == Tick::new(day + 2_000)
    ));
}

#[test]
fn isolated_locomotive_still_contributes_mass_and_length() {
    let mut plan = round_trip();
    plan.fleet.push(unit(2, 1, 0));
    for duty in &mut plan.duties {
        duty.locomotives = 2;
    }
    for assignment in &mut plan.assignments {
        assignment.units.push(PowerUse {
            locomotive: loco(2),
            powered: false,
        });
    }
    let checked = check_power(&plan).unwrap();
    let totals = checked.totals(train(10)).unwrap();
    assert_eq!((totals.locomotives, totals.powered), (2, 1));
    assert_eq!((totals.mass.get(), totals.length.get()), (360_000, 40_000));
    plan.assignments[0].units[1].powered = true;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::PoweredCount {
            train: train(10),
            required: 1,
            assigned: 2
        },
        "power state must match the supplied operating makeup",
    );
}

#[test]
fn outer_table_permutations_keep_the_digest_but_physical_order_is_bound() {
    let mut plan = round_trip();
    plan.fleet.push(unit(2, 1, 0));
    for duty in &mut plan.duties {
        duty.locomotives = 2;
        duty.powered = 2;
    }
    for assignment in &mut plan.assignments {
        assignment.units.push(PowerUse {
            locomotive: loco(2),
            powered: true,
        });
    }
    let expected = check_power(&plan).unwrap();
    let mut reordered = plan.clone();
    reordered.fleet.reverse();
    reordered.duties.reverse();
    reordered.assignments.reverse();
    let actual = check_power(&reordered).unwrap();
    assert_eq!(actual.digest(), expected.digest());
    assert_eq!(actual.plan(), expected.plan());

    reordered.assignments[0].units.reverse();
    assert_ne!(
        check_power(&reordered).unwrap().digest(),
        expected.digest(),
        "locomotive order belongs to the physical allocation"
    );
    let mut changed = plan;
    changed.fleet[0].mass = Kg::new(180_001);
    assert_ne!(
        check_power(&changed).unwrap().digest(),
        expected.digest(),
        "a checkpoint cannot keep a receipt for a different physical unit"
    );
}

#[test]
fn foreign_duplicate_or_missing_allocations_are_refused() {
    let base = round_trip();
    let mut plan = base.clone();
    plan.assignments[0].units[0].locomotive = loco(99);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::UnknownUnit {
            train: train(10),
            locomotive: loco(99)
        }
    );

    plan = base.clone();
    plan.duties[0].locomotives = 2;
    plan.duties[0].powered = 2;
    let duplicate = plan.assignments[0].units[0];
    plan.assignments[0].units.push(duplicate);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::DuplicateUse {
            train: train(10),
            locomotive: loco(1)
        }
    );

    plan = base.clone();
    plan.assignments.pop();
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::MissingAssignment(train(20))
    );

    plan = base.clone();
    plan.assignments.push(assignment(99, 1));
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::UnknownDuty(train(99))
    );

    plan = base.clone();
    plan.assignments.push(assignment(10, 1));
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::DuplicateAssignment(train(10))
    );

    plan = base;
    plan.assignments[0].units.clear();
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::Count {
            train: train(10),
            required: 1,
            assigned: 0
        }
    );
}

#[test]
fn serviceability_operating_pool_and_runtime_kinds_are_enforced() {
    let base = round_trip();
    let mut plan = base.clone();
    plan.fleet[0].serviceable = false;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::Unserviceable {
            train: train(10),
            locomotive: loco(1)
        }
    );

    plan = base.clone();
    plan.duties[0].carrier = RailroadId::new_checked(202);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::WrongCarrier {
            train: train(10),
            locomotive: loco(1),
            expected: RailroadId::new_checked(202),
            actual: RailroadId::new_checked(101),
        }
    );

    plan = base.clone();
    plan.fleet[0].locomotive = key(3, 1);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::WrongKind {
            entity: key(3, 1),
            expected: PowerEntityKind::Locomotive,
        }
    );

    plan = base;
    plan.duties[0].train = key(3, 10);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::WrongKind {
            entity: key(3, 10),
            expected: PowerEntityKind::Train,
        }
    );
}

#[test]
fn malformed_fleet_duties_and_arithmetic_never_produce_an_allocation() {
    let base = round_trip();
    let mut plan = base.clone();
    plan.fleet.push(plan.fleet[0]);
    plan.fleet[0].mass = Kg::ZERO;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::DuplicateUnit(loco(1))
    );
    plan.fleet.reverse();
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::DuplicateUnit(loco(1)),
        "duplicate input disposition is independent of which duplicate is first"
    );

    plan = base.clone();
    plan.duties.push(plan.duties[0]);
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::DuplicateDuty(train(10))
    );

    plan = base.clone();
    plan.fleet[0].length = Mm::ZERO;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::InvalidUnit(loco(1))
    );

    plan = base.clone();
    plan.duties[0].occupied.end = plan.duties[0].occupied.start;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::InvalidDuty(train(10))
    );

    plan = base.clone();
    plan.duties[0].powered = 0;
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::InvalidDuty(train(10))
    );

    plan = base.clone();
    plan.duties[0].occupied = TickInterval {
        start: Tick::new(i64::MAX - 1),
        end: Tick::new(i64::MAX),
    };
    assert_eq!(
        check_power(&plan).unwrap_err(),
        PowerFault::TimeOverflow(train(10))
    );

    for overflow_mass in [true, false] {
        plan = base.clone();
        plan.duties.truncate(1);
        plan.assignments.truncate(1);
        plan.fleet.push(unit(2, 1, 0));
        plan.duties[0].locomotives = 2;
        plan.assignments[0].units.push(PowerUse {
            locomotive: loco(2),
            powered: false,
        });
        if overflow_mass {
            plan.fleet[0].mass = Kg::new(u64::MAX);
        } else {
            plan.fleet[0].length = Mm::new(u64::MAX);
        }
        assert_eq!(
            check_power(&plan).unwrap_err(),
            PowerFault::TotalsOverflow(train(10))
        );
    }
}

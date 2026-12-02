use frr_core::{
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{DurationMs, Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_net_schema::AnchorId;
use frr_plan::power::{PowerDuty, PowerEntityKind, PowerFault, PowerPlan, PowerUnit, check_power};
use frr_plan_solve::power::{PowerDispatch, PowerShortfall, assign_fifo};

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
fn admitted(fleet: &[PowerUnit], duties: &[PowerDuty], result: &PowerDispatch) -> PowerPlan {
    PowerPlan {
        fleet: fleet.to_vec(),
        duties: duties
            .iter()
            .filter(|d| result.assignments.iter().any(|a| a.train == d.train))
            .copied()
            .collect(),
        assignments: result.assignments.clone(),
    }
}

#[test]
fn longest_idle_then_identity_is_stable_under_outer_input_permutations() {
    let fleet = vec![unit(9, 1, 0), unit(1, 1, 5), unit(2, 1, 0)];
    let mut first = duty(10, 1, 2, 10, 100, 0);
    first.locomotives = 2;
    let duties = vec![first, duty(20, 1, 2, 11, 101, 0)];
    let expected = assign_fifo(&fleet, &duties).unwrap();
    assert!(expected.shortfalls.is_empty());
    assert_eq!(
        expected.assignments[0]
            .units
            .iter()
            .map(|u| (u.locomotive, u.powered))
            .collect::<Vec<_>>(),
        [(loco(2), true), (loco(9), false)],
        "longer idle units precede a lower identity that only recently became available",
    );
    assert_eq!(expected.assignments[1].units[0].locomotive, loco(1));
    let mut reordered_fleet = fleet.clone();
    let mut reordered_duties = duties.clone();
    reordered_fleet.reverse();
    reordered_duties.reverse();
    assert_eq!(
        assign_fifo(&reordered_fleet, &reordered_duties).unwrap(),
        expected
    );
    let checked = check_power(&admitted(&fleet, &duties, &expected)).unwrap();
    assert_eq!(
        checked.totals(train(10)).unwrap().mass.get(),
        360_000,
        "an isolated locomotive contributes its full physical mass"
    );
}

#[test]
fn held_wrong_carrier_wrong_location_and_future_units_do_not_fill_the_pool() {
    let mut fleet = vec![
        unit(1, 1, -100),
        unit(2, 1, -90),
        unit(3, 2, -80),
        unit(4, 1, 11),
        unit(5, 1, 0),
        unit(6, 1, 0),
    ];
    fleet[0].serviceable = false;
    fleet[1].carrier = RailroadId::new_checked(202);
    let mut request = duty(10, 1, 2, 10, 20, 0);
    request.locomotives = 2;
    request.powered = 2;
    let result = assign_fifo(&fleet, &[request]).unwrap();
    assert!(result.shortfalls.is_empty());
    assert_eq!(
        result.assignments[0]
            .units
            .iter()
            .map(|u| u.locomotive)
            .collect::<Vec<_>>(),
        [loco(5), loco(6)],
        "a numerically large roster does not make ineligible units available",
    );
}

#[test]
fn shortage_reserves_none_of_a_partial_complement_for_later_duties() {
    let fleet = vec![unit(1, 1, 0), unit(2, 2, 0)];
    let mut first = duty(10, 1, 2, 10, 100, 0);
    first.locomotives = 2;
    first.powered = 2;
    let duties = [first, duty(20, 1, 2, 11, 101, 0)];
    let result = assign_fifo(&fleet, &duties).unwrap();
    assert_eq!(
        result.shortfalls,
        [PowerShortfall {
            train: train(10),
            required: 2,
            eligible: 1
        }]
    );
    assert_eq!(result.assignments.len(), 1);
    assert_eq!(result.assignments[0].train, train(20));
    assert_eq!(
        result.assignments[0].units[0].locomotive,
        loco(1),
        "the first held duty must not strand the only eligible engine"
    );
    assert!(check_power(&admitted(&fleet, &duties, &result)).is_ok());
}

#[test]
fn overlapping_jobs_cannot_share_power_but_a_later_complete_turn_can_reuse_it() {
    let fleet = [unit(1, 1, 0)];
    let duties = [
        duty(10, 1, 1, 10, 100, 20),
        duty(20, 1, 1, 50, 150, 0),
        duty(30, 1, 2, 120, 200, 0),
    ];
    let result = assign_fifo(&fleet, &duties).unwrap();
    assert_eq!(
        result.shortfalls,
        [PowerShortfall {
            train: train(20),
            required: 1,
            eligible: 0
        }]
    );
    assert_eq!(
        result
            .assignments
            .iter()
            .map(|a| a.train)
            .collect::<Vec<_>>(),
        [train(10), train(30)]
    );
    let checked = check_power(&admitted(&fleet, &duties, &result)).unwrap();
    assert_eq!(checked.predecessor(train(30), loco(1)), Some(train(10)));
}

#[test]
fn same_tick_competition_uses_train_identity_not_input_order() {
    let fleet = [unit(1, 1, 0)];
    let duties = [duty(20, 1, 2, 10, 100, 0), duty(10, 1, 2, 10, 100, 0)];
    let a = assign_fifo(&fleet, &duties).unwrap();
    let b = assign_fifo(&fleet, &[duties[1], duties[0]]).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.assignments[0].train, train(10));
    assert_eq!(
        a.shortfalls,
        [PowerShortfall {
            train: train(20),
            required: 1,
            eligible: 0
        }]
    );
}

#[test]
fn an_overnight_return_requires_the_actual_destination_and_completed_turnaround() {
    let day = 86_400_000;
    let fleet = [unit(1, 1, day - 10_000)];
    let duties = [
        duty(10, 1, 2, day - 5_000, day - 1_000, 3_000),
        duty(20, 2, 1, day + 1_999, day + 10_000, 0),
        duty(30, 2, 1, day + 2_000, day + 10_001, 0),
    ];
    let result = assign_fifo(&fleet, &duties).unwrap();
    assert_eq!(
        result
            .assignments
            .iter()
            .map(|a| a.train)
            .collect::<Vec<_>>(),
        [train(10), train(30)]
    );
    assert_eq!(
        result.shortfalls,
        [PowerShortfall {
            train: train(20),
            required: 1,
            eligible: 0
        }]
    );
    let checked = check_power(&admitted(&fleet, &duties, &result)).unwrap();
    assert_eq!(checked.predecessor(train(30), loco(1)), Some(train(10)));

    let mut wrong_origin = duties;
    wrong_origin[2].from = AnchorId::new(1);
    let refused = assign_fifo(&fleet, &wrong_origin).unwrap();
    assert_eq!(
        refused.assignments.len(),
        1,
        "waiting never teleports an engine home"
    );
    assert_eq!(refused.shortfalls.len(), 2);
}

#[test]
fn malformed_later_input_cannot_return_a_partial_dispatch() {
    let fleet = [unit(1, 1, 0)];
    let mut duties = [duty(10, 1, 2, 10, 20, 0), duty(20, 2, 1, 30, 40, 0)];
    duties[1].occupied.end = Tick::new(29);
    assert_eq!(
        assign_fifo(&fleet, &duties).unwrap_err(),
        PowerFault::InvalidDuty(train(20))
    );

    let mut wrong_kind = fleet;
    wrong_kind[0].locomotive = key(3, 1);
    assert_eq!(
        assign_fifo(&wrong_kind, &[]).unwrap_err(),
        PowerFault::WrongKind {
            entity: key(3, 1),
            expected: PowerEntityKind::Locomotive,
        }
    );
    assert_eq!(
        assign_fifo(&[fleet[0], fleet[0]], &[]).unwrap_err(),
        PowerFault::DuplicateUnit(loco(1))
    );
}

#[test]
fn future_start_is_not_an_implicit_delay_of_a_held_job() {
    let fleet = [unit(1, 1, 20)];
    let duties = [duty(10, 1, 2, 19, 30, 0), duty(20, 1, 2, 20, 31, 0)];
    let result = assign_fifo(&fleet, &duties).unwrap();
    assert_eq!(
        result.shortfalls,
        [PowerShortfall {
            train: train(10),
            required: 1,
            eligible: 0
        }]
    );
    assert_eq!(result.assignments[0].train, train(20));
    assert_eq!(
        fleet[0].available_at,
        Tick::new(20),
        "the caller's initial evidence is immutable"
    );
}

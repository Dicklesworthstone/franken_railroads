use frr_core::{
    key::{EntityKey, EntityKindRegistry, RailroadId},
    quantity::{DurationMs, Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_net_schema::AnchorId;
use frr_plan::power::{
    PowerAssignment, PowerDuty, PowerFault, PowerPlan, PowerUnit, PowerUse, check_power,
};
use frr_plan_solve::power::PowerScheduler;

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
fn unit(serial: u64, at: u128, available: i64) -> PowerUnit {
    PowerUnit {
        locomotive: loco(serial),
        carrier: RailroadId::new_checked(1),
        at: AnchorId::new(at),
        available_at: Tick::new(available),
        serviceable: true,
        mass: Kg::new(180_000),
        length: Mm::new(20_000),
    }
}
fn duty(serial: u64, from: u128, to: u128, start: i64, end: i64, turn: u64) -> PowerDuty {
    PowerDuty {
        train: train(serial),
        carrier: RailroadId::new_checked(1),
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
fn assignment(duty: PowerDuty, units: &[u64]) -> PowerAssignment {
    PowerAssignment {
        train: duty.train,
        units: units
            .iter()
            .enumerate()
            .map(|(i, &id)| PowerUse {
                locomotive: loco(id),
                powered: i < duty.powered as usize,
            })
            .collect(),
    }
}
fn plan(fleet: Vec<PowerUnit>, jobs: &[(PowerDuty, &[u64])]) -> PowerPlan {
    PowerPlan {
        fleet,
        duties: jobs.iter().map(|(d, _)| *d).collect(),
        assignments: jobs
            .iter()
            .map(|(d, units)| assignment(*d, units))
            .collect(),
    }
}
fn at(mut duty: PowerDuty, start: i64) -> PowerDuty {
    let end = i128::from(start) + i128::from(duty.occupied.end.get())
        - i128::from(duty.occupied.start.get());
    duty.occupied = TickInterval {
        start: Tick::new(start),
        end: Tick::new(i64::try_from(end).unwrap()),
    };
    duty
}

#[test]
fn incoming_return_and_turnaround_delay_the_complete_complement() {
    let mut incoming = duty(10, 1, 2, 10, 100, 20);
    incoming.locomotives = 2;
    let mut scheduler = PowerScheduler::new(plan(
        vec![unit(2, 1, 0), unit(1, 1, 0)],
        &[(incoming, &[1, 2])],
    ))
    .unwrap();
    let mut request = duty(20, 2, 1, 50, 80, 7);
    request.locomotives = 2;
    let before = scheduler.plan().clone();
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::new(120)),
        "both named engines remain occupied until final clearance plus turnaround"
    );
    assert_eq!(
        scheduler.plan(),
        &before,
        "availability queries reserve nothing"
    );
    assert!(scheduler.reserve(at(request, 119), None).is_err());
    assert_eq!(
        scheduler.plan(),
        &before,
        "one tick early must leave all fixed jobs intact"
    );
    let assigned = scheduler.reserve(at(request, 120), None).unwrap();
    assert_eq!(assigned, assignment(request, &[1, 2]));
    let checked = check_power(scheduler.plan()).unwrap();
    assert_eq!(checked.predecessor(train(20), loco(1)), Some(train(10)));
    assert_eq!(checked.predecessor(train(20), loco(2)), Some(train(10)));
    assert_eq!(
        checked.duty(train(20)).unwrap().occupied.end,
        Tick::new(150)
    );
}

#[test]
fn insertion_before_a_fixed_job_honors_release_equality_and_successor_location() {
    let fixed = duty(10, 1, 2, 100, 200, 0);
    let original = plan(vec![unit(1, 1, 0)], &[(fixed, &[1])]);
    let mut scheduler = PowerScheduler::new(original.clone()).unwrap();
    let request = duty(20, 1, 1, 50, 90, 10);
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::new(50))
    );
    scheduler.reserve(request, None).unwrap();
    let checked = check_power(scheduler.plan()).unwrap();
    assert_eq!(
        checked.duty(train(10)),
        Some(&fixed),
        "the incoming commitment never moves"
    );
    assert_eq!(
        checked.predecessor(train(10), loco(1)),
        Some(train(20)),
        "the inserted terminal loop returns its engine exactly when the fixed job starts"
    );

    let mut displaced = request;
    displaced.to = AnchorId::new(3);
    let scheduler = PowerScheduler::new(original).unwrap();
    assert_eq!(
        scheduler.earliest(&displaced, None).unwrap(),
        None,
        "spare clock time is insufficient if the engine cannot reach the successor's origin"
    );
}

#[test]
fn traffic_delay_rechecks_the_future_reservation_instead_of_stealing_its_power() {
    let fixed = duty(10, 1, 2, 100, 200, 0);
    let mut scheduler = PowerScheduler::new(plan(vec![unit(1, 1, 0)], &[(fixed, &[1])])).unwrap();
    let request = duty(20, 1, 1, 10, 50, 10);
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::new(10))
    );
    let before = scheduler.plan().clone();
    assert_eq!(
        scheduler.earliest(&at(request, 51), None).unwrap(),
        None,
        "a traffic shift past the 50-tick insertion window cannot displace the 100-tick job"
    );
    assert!(scheduler.reserve(at(request, 51), None).is_err());
    assert_eq!(scheduler.plan(), &before);
    assert!(
        scheduler.reserve(at(request, 50), None).is_ok(),
        "the exact latest feasible departure is still admitted"
    );
}

#[test]
fn an_internal_gap_uses_both_preceding_arrival_and_following_departure() {
    let jobs = [
        (duty(10, 1, 2, 10, 20, 5), &[1][..]),
        (duty(30, 2, 3, 100, 120, 0), &[1][..]),
    ];
    let mut scheduler = PowerScheduler::new(plan(vec![unit(1, 1, 0)], &jobs)).unwrap();
    let request = duty(20, 2, 2, 1, 11, 2);
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::new(25)),
        "final fleet location at yard 3 must not hide the usable intermediate visit to yard 2"
    );
    scheduler.reserve(at(request, 25), None).unwrap();
    let checked = check_power(scheduler.plan()).unwrap();
    assert_eq!(checked.predecessor(train(20), loco(1)), Some(train(10)));
    assert_eq!(checked.predecessor(train(30), loco(1)), Some(train(20)));
}

#[test]
fn complement_search_intersects_windows_and_expires_disjoint_candidates() {
    let jobs = [
        (duty(10, 1, 2, 5, 10, 0), &[1][..]),
        (duty(20, 2, 1, 20, 25, 0), &[1][..]),
        (duty(30, 1, 2, 15, 20, 0), &[2][..]),
        (duty(40, 2, 1, 30, 35, 0), &[2][..]),
    ];
    let scheduler = PowerScheduler::new(plan(vec![unit(1, 1, 0), unit(2, 1, 5)], &jobs)).unwrap();
    let mut request = duty(50, 1, 1, 0, 3, 0);
    request.locomotives = 2;
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::new(35)),
        "unit 1's early window has expired when unit 2's first window starts; both return by 35"
    );
}

#[test]
fn incomplete_complement_reserves_no_units_and_waiting_never_teleports() {
    let mut scheduler = PowerScheduler::new(plan(vec![unit(1, 1, 0), unit(2, 2, 0)], &[])).unwrap();
    let mut request = duty(10, 1, 2, 10, 20, 0);
    request.locomotives = 2;
    let before = scheduler.plan().clone();
    assert_eq!(scheduler.earliest(&request, None).unwrap(), None);
    assert_eq!(
        scheduler.reserve(request, None).unwrap_err(),
        PowerFault::Count {
            train: train(10),
            required: 2,
            assigned: 1,
        }
    );
    assert_eq!(scheduler.plan(), &before);
    let later = duty(20, 1, 2, 11, 21, 0);
    assert_eq!(
        scheduler.reserve(later, None).unwrap(),
        assignment(later, &[1]),
        "the failed two-engine duty must not strand the one available engine"
    );
}

#[test]
fn fifo_uses_preceding_availability_and_filters_incompatible_successors() {
    let fixed = duty(10, 1, 2, 50, 70, 0);
    let mut scheduler = PowerScheduler::new(plan(
        vec![unit(1, 1, 5), unit(2, 1, 0), unit(9, 1, 0), unit(3, 1, 0)],
        &[(fixed, &[2])],
    ))
    .unwrap();
    let mut request = duty(20, 1, 3, 10, 30, 0);
    request.locomotives = 2;
    assert_eq!(
        scheduler.reserve(request, None).unwrap(),
        assignment(request, &[3, 9]),
        "unit 2 cannot leave its next job's origin; longer idle units beat lower ID 1"
    );
}

#[test]
fn named_assignment_keeps_order_isolation_and_identity_during_a_wait() {
    let mut scheduler = PowerScheduler::new(plan(
        vec![unit(1, 1, 0), unit(9, 1, 20), unit(3, 1, 0)],
        &[],
    ))
    .unwrap();
    let mut request = duty(10, 1, 2, 0, 10, 0);
    request.locomotives = 2;
    let explicit = PowerAssignment {
        train: request.train,
        units: vec![
            PowerUse {
                locomotive: loco(9),
                powered: false,
            },
            PowerUse {
                locomotive: loco(1),
                powered: true,
            },
        ],
    };
    assert_eq!(
        scheduler.earliest(&request, Some(&explicit)).unwrap(),
        Some(Tick::new(20)),
        "the spare engine 3 cannot silently replace the requested engine 9"
    );
    assert_eq!(
        scheduler.reserve(at(request, 20), Some(&explicit)).unwrap(),
        explicit
    );
    let checked = check_power(scheduler.plan()).unwrap();
    assert_eq!(checked.totals(train(10)).unwrap().mass, Kg::new(360_000));
    assert_eq!(checked.totals(train(10)).unwrap().powered, 1);
}

#[test]
fn invalid_named_units_are_errors_even_when_healthy_spares_exist() {
    let mut fleet = vec![unit(1, 1, 0), unit(2, 1, 0), unit(3, 1, 0)];
    fleet[0].serviceable = false;
    fleet[1].carrier = RailroadId::new_checked(2);
    let scheduler = PowerScheduler::new(plan(fleet, &[])).unwrap();
    let request = duty(10, 1, 2, 0, 10, 0);
    assert_eq!(
        scheduler
            .earliest(&request, Some(&assignment(request, &[1])))
            .unwrap_err(),
        PowerFault::Unserviceable {
            train: train(10),
            locomotive: loco(1)
        }
    );
    assert!(
        matches!(scheduler.earliest(&request, Some(&assignment(request, &[2]))),
        Err(PowerFault::WrongCarrier { locomotive, .. }) if locomotive == loco(2))
    );
    assert_eq!(
        scheduler
            .earliest(&request, Some(&assignment(request, &[99])))
            .unwrap_err(),
        PowerFault::UnknownUnit {
            train: train(10),
            locomotive: loco(99)
        }
    );
    assert_eq!(
        scheduler.earliest(&request, None).unwrap(),
        Some(Tick::ZERO),
        "automatic allocation may still choose the independently eligible spare"
    );
}

#[test]
fn malformed_or_reused_requests_do_not_mutate_the_calendar() {
    let mut scheduler = PowerScheduler::new(plan(vec![unit(1, 1, 0), unit(2, 1, 0)], &[])).unwrap();
    let mut request = duty(10, 1, 2, 0, 10, 0);
    request.locomotives = 2;
    let before = scheduler.plan().clone();
    assert_eq!(
        scheduler
            .reserve(request, Some(&assignment(request, &[1, 1])))
            .unwrap_err(),
        PowerFault::DuplicateUse {
            train: train(10),
            locomotive: loco(1)
        }
    );
    let mut wrong_power = assignment(request, &[1, 2]);
    wrong_power.units[1].powered = true;
    assert_eq!(
        scheduler.reserve(request, Some(&wrong_power)).unwrap_err(),
        PowerFault::PoweredCount {
            train: train(10),
            required: 1,
            assigned: 2
        }
    );
    let mut wrong_train = assignment(request, &[1, 2]);
    wrong_train.train = train(99);
    assert_eq!(
        scheduler
            .earliest(&request, Some(&wrong_train))
            .unwrap_err(),
        PowerFault::UnknownDuty(train(99))
    );
    assert_eq!(scheduler.plan(), &before);
    scheduler.reserve(request, None).unwrap();
    let committed = scheduler.plan().clone();
    assert_eq!(
        scheduler.earliest(&request, None).unwrap_err(),
        PowerFault::DuplicateDuty(train(10))
    );
    assert_eq!(
        scheduler.reserve(request, None).unwrap_err(),
        PowerFault::DuplicateDuty(train(10))
    );
    assert_eq!(scheduler.plan(), &committed);
}

#[test]
fn input_permutations_produce_the_same_wait_assignment_and_checked_plan() {
    let original = plan(
        vec![unit(9, 1, 0), unit(1, 1, 0), unit(2, 1, 0)],
        &[
            (duty(40, 1, 2, 10, 20, 2), &[1]),
            (duty(10, 2, 1, 30, 40, 3), &[1]),
        ],
    );
    let mut permuted = original.clone();
    permuted.fleet.reverse();
    permuted.duties.reverse();
    permuted.assignments.reverse();
    let mut a = PowerScheduler::new(original).unwrap();
    let mut b = PowerScheduler::new(permuted).unwrap();
    let mut request = duty(50, 1, 2, 15, 25, 0);
    request.locomotives = 3;
    assert_eq!(a.earliest(&request, None).unwrap(), Some(Tick::new(43)));
    assert_eq!(
        a.earliest(&request, None).unwrap(),
        b.earliest(&request, None).unwrap()
    );
    assert_eq!(
        a.reserve(at(request, 43), None).unwrap(),
        b.reserve(at(request, 43), None).unwrap()
    );
    assert_eq!(a.plan(), b.plan());
    assert_eq!(
        check_power(a.plan()).unwrap().digest(),
        check_power(b.plan()).unwrap().digest()
    );
}

#[test]
fn wide_intervals_and_timeline_exhaustion_do_not_wrap() {
    let mut scheduler = PowerScheduler::new(plan(vec![unit(1, 1, i64::MIN)], &[])).unwrap();
    let wide = duty(10, 1, 2, i64::MIN, i64::MAX, 0);
    assert_eq!(
        scheduler.earliest(&wide, None).unwrap(),
        Some(Tick::new(i64::MIN))
    );
    scheduler.reserve(wide, None).unwrap();
    assert_eq!(
        check_power(scheduler.plan()).unwrap().duty(train(10)),
        Some(&wide)
    );

    let late = PowerScheduler::new(plan(vec![unit(1, 1, i64::MAX - 1)], &[])).unwrap();
    let request = duty(20, 1, 2, 0, 2, 0);
    assert_eq!(
        late.earliest(&request, None).unwrap(),
        None,
        "a delayed traversal must not wrap beyond the last representable release tick"
    );
    let overflow = duty(30, 1, 2, i64::MAX - 2, i64::MAX, 1);
    assert_eq!(
        late.earliest(&overflow, None).unwrap_err(),
        PowerFault::TimeOverflow(train(30))
    );
    assert!(matches!(
        PowerScheduler::new(plan(vec![unit(1, 1, 0)], &[(overflow, &[1])])),
        Err(PowerFault::TimeOverflow(_))
    ));
}

#[test]
fn failed_independent_total_check_does_not_publish_the_assignment() {
    let mut first = unit(1, 1, 0);
    first.mass = Kg::new(u64::MAX);
    let mut scheduler = PowerScheduler::new(plan(vec![first, unit(2, 1, 0)], &[])).unwrap();
    let mut request = duty(10, 1, 2, 0, 10, 0);
    request.locomotives = 2;
    let before = scheduler.plan().clone();
    assert_eq!(
        scheduler.reserve(request, None).unwrap_err(),
        PowerFault::TotalsOverflow(train(10))
    );
    assert_eq!(
        scheduler.plan(),
        &before,
        "the independent checker must succeed before the new calendar replaces the old one"
    );
}

#[test]
fn earliest_matches_exhaustive_independent_admission_on_small_dated_chains() {
    let original = plan(
        vec![unit(1, 1, 0), unit(2, 2, 0)],
        &[
            (duty(10, 1, 2, 5, 10, 2), &[1]),
            (duty(20, 2, 1, 20, 25, 1), &[1]),
            (duty(30, 2, 1, 8, 14, 2), &[2]),
            (duty(40, 1, 2, 27, 31, 0), &[2]),
        ],
    );
    let scheduler = PowerScheduler::new(original.clone()).unwrap();
    let mut checked = 0;
    for from in 1..=2 {
        for to in 1..=2 {
            for start in [0, 7, 15, 29] {
                for duration in [1, 5, 11] {
                    for turn in [0, 3] {
                        for count in 1..=2 {
                            let mut request = duty(99, from, to, start, start + duration, turn);
                            request.locomotives = count;
                            let actual = scheduler.earliest(&request, None).unwrap();
                            // Enumerate every departure tick and every complete
                            // subset. The oracle uses only the independent
                            // checker, with no producer windows or helper state.
                            let expected = (start..=45)
                                .find(|&tick| {
                                    (1_u32..4).filter(|mask| mask.count_ones() == count).any(
                                        |mask| {
                                            let ids: Vec<_> = (1..=2)
                                                .filter(|id| mask & (1 << (id - 1)) != 0)
                                                .collect();
                                            let mut candidate = original.clone();
                                            candidate.duties.push(at(request, tick));
                                            candidate.assignments.push(assignment(request, &ids));
                                            check_power(&candidate).is_ok()
                                        },
                                    )
                                })
                                .map(Tick::new);
                            assert_eq!(
                                actual, expected,
                                "independent finite oracle disagrees for {request:?}"
                            );
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 192);
    eprintln!(
        "checked {checked} start/duration/turnaround/endpoint/complement cases against exhaustive plan admission"
    );
}

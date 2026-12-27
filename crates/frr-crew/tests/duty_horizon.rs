//! Synthetic millisecond examples exercise exact transitions without external laws.
use ActivityKind::*;
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use frr_crew::{
    hos::synthetic::*,
    plan::{advance_history, check_report_rest, synthetic::deadline},
};

fn employee(serial: u64) -> EmployeeRef {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(8).unwrap(),
        serial,
    )
    .unwrap()
}
fn regime() -> HosRegime {
    HosRegime {
        scenario: Digest::hash(b"duty test"),
        id: 1,
        version: 1,
        minimum_rest_ms: 10,
        max_tour_duty_ms: 20,
        rolling: None,
    }
}
fn record(a: i64, b: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        from: Tick::new(a),
        to: Tick::new(b),
        activity,
    }
}
fn rested(at: i64) -> DutyHistory {
    DutyHistory {
        employee: employee(1),
        basis: HistoryBasis::DeclaredRested {
            scenario: regime().scenario,
        },
        from: Tick::new(at),
        through: Tick::new(at),
        records: vec![],
    }
}
fn run(
    h: &DutyHistory,
    start: StartKind,
    suffix: Vec<ActivityRecord>,
    rules: &HosRegime,
) -> Result<EmployeeDeadlines, DutyFault> {
    deadline(h.employee, h, &DutyProposal { start, suffix }, rules)
}

#[test]
fn inclusive_movement_requires_the_actual_securement_and_mandatory_tail() {
    let mut h = rested(0);
    advance_history(&mut h, &[record(0, 5, YardOrLocalWork)]).unwrap();
    let suffix = vec![
        record(5, 14, Operating),
        record(14, 20, Securement),
        record(20, 31, DeadheadTowardRelease),
    ];
    let grant = run(&h, StartKind::Continue, suffix.clone(), &regime()).unwrap();
    assert_eq!(
        (grant.operating, grant.final_release),
        (Some(Tick::new(14)), Tick::new(31))
    );
    assert_eq!(grant.tour_duty_ms, 20);
    let mut over = suffix;
    over.push(record(31, 32, AdministrativeHandover));
    assert!(
        matches!(run(&h, StartKind::Continue, over, &regime()), Err(DutyFault::LimitExceeded {
        clause: Clause::TourDuty, at, used_ms: 21, limit_ms: 20 }) if at == Tick::new(32))
    );
    assert_eq!(
        run(
            &h,
            StartKind::Continue,
            vec![record(5, 12, Securement), record(12, 14, Operating)],
            &regime()
        ),
        Err(DutyFault::MissingSecurement)
    );
    assert!(matches!(
        check_report_rest(h.employee, &h, &regime()),
        Err(DutyFault::RestRequired { .. })
    ));
}

#[test]
fn interrupted_rest_limbo_and_regained_eligibility() {
    let mut h = rested(-60);
    advance_history(
        &mut h,
        &[
            record(-60, -29, Operating),
            record(-29, -20, Rest),
            record(-20, -19, CarrierContact),
            record(-19, -12, Rest),
            record(-12, -10, AwaitingAccommodation),
            record(-10, -1, Rest),
        ],
    )
    .unwrap();
    assert_eq!(
        check_report_rest(h.employee, &h, &regime()),
        Err(DutyFault::RestRequired {
            earliest_report: Some(Tick::ZERO)
        })
    );
    advance_history(&mut h, &[record(-1, 0, Rest)]).unwrap();
    let suffix = vec![
        record(0, 2, DeadheadToAssignment),
        record(2, 7, Operating),
        record(7, 9, Securement),
        record(9, 10, AwaitingRelief),
        record(10, 11, AwaitingTransport),
        record(11, 12, InterimRelease),
    ];
    let grant = run(&h, StartKind::Report, suffix, &regime()).unwrap();
    assert_eq!(grant.tour_duty_ms, 9);
    assert_eq!(grant.operating, Some(Tick::new(18)));
    assert_eq!(grant.final_release, Tick::new(23));
    assert_eq!(
        run(
            &h,
            StartKind::Continue,
            vec![record(0, 1, OtherMandatoryService)],
            &regime()
        ),
        Err(DutyFault::NoActiveTour)
    );
}

#[test]
fn typed_complete_history_prevents_unknown_time_becoming_rest_or_zero_duty() {
    let mut h = rested(-10);
    let suffix = vec![record(0, 1, OtherMandatoryService)];
    advance_history(&mut h, &[record(-10, 0, Rest)]).unwrap();
    h.basis = HistoryBasis::Missing;
    assert!(matches!(
        run(&h, StartKind::Report, suffix.clone(), &regime()),
        Err(DutyFault::HistoryMissing { .. })
    ));
    h.basis = HistoryBasis::DeclaredRested {
        scenario: Digest::hash(b"other"),
    };
    assert_eq!(
        run(&h, StartKind::Report, suffix.clone(), &regime()),
        Err(DutyFault::WrongScenario)
    );
    h.basis = HistoryBasis::Observed;
    let mut r = regime();
    r.rolling = Some(RollingCap {
        window_ms: 11,
        max_duty_ms: 9,
    });
    assert_eq!(
        run(&h, StartKind::Report, suffix.clone(), &r),
        Err(DutyFault::HistoryMissing {
            clause: Clause::RollingDuty
        })
    );
    r.rolling.as_mut().unwrap().window_ms = 10;
    assert!(run(&h, StartKind::Report, suffix, &r).is_ok());
    let before = h.clone();
    assert_eq!(
        advance_history(&mut h, &[record(0, 1, Rest), record(2, 3, Rest)]),
        Err(DutyFault::InvalidHistory)
    );
    assert_eq!(before, h);
    h.records[0].from = Tick::new(-9);
    assert_eq!(
        check_report_rest(h.employee, &h, &r),
        Err(DutyFault::InvalidHistory)
    );
}

#[test]
fn rolling_exposure_peaks_before_release_and_distinguishes_operation_and_release_horizons() {
    let h = rested(0);
    let mut r = regime();
    r.rolling = Some(RollingCap {
        window_ms: 6,
        max_duty_ms: 4,
    });
    let suffix = vec![
        record(0, 3, Operating),
        record(3, 4, Securement),
        record(4, 10, AwaitingTransport),
    ];
    let result = run(&h, StartKind::Report, suffix, &r).unwrap();
    assert_eq!(
        (result.operating, result.final_release),
        (Some(Tick::new(3)), Tick::new(14))
    );
    assert_eq!(result.rolling_peak_ms, Some(4));
    assert_eq!(result.operating_clauses, vec![Clause::RollingDuty]);
    let denied = vec![
        record(0, 4, Operating),
        record(4, 5, Securement),
        record(5, 20, AwaitingTransport),
    ];
    assert_eq!(
        run(&h, StartKind::Report, denied, &r),
        Err(DutyFault::LimitExceeded {
            clause: Clause::RollingDuty,
            at: Tick::new(5),
            used_ms: 5,
            limit_ms: 4
        })
    );
}

#[test]
fn exact_tied_limits_clock_edges_and_individual_history() {
    let mut r = regime();
    r.max_tour_duty_ms = 7;
    r.rolling = Some(RollingCap {
        window_ms: 10,
        max_duty_ms: 7,
    });
    let mut h = rested(-2);
    advance_history(&mut h, &[record(-2, 0, OtherMandatoryService)]).unwrap();
    let job = vec![record(0, 2, Operating), record(2, 3, Securement)];
    let a = run(&h, StartKind::Continue, job.clone(), &r).unwrap();
    let mut fresh = rested(0);
    fresh.employee = employee(2);
    let b = run(&fresh, StartKind::Report, job, &r).unwrap();
    assert_eq!(
        (a.operating, b.operating),
        (Some(Tick::new(4)), Some(Tick::new(6)))
    );
    assert_eq!(
        a.release_clauses,
        vec![Clause::TourDuty, Clause::RollingDuty]
    );
    let far = rested(i64::MAX - 5);
    let result = run(
        &far,
        StartKind::Report,
        vec![
            record(i64::MAX - 5, i64::MAX - 2, Operating),
            record(i64::MAX - 2, i64::MAX - 1, Securement),
        ],
        &regime(),
    )
    .unwrap();
    assert_eq!(
        (result.operating, result.final_release),
        (Some(Tick::new(i64::MAX - 1)), Tick::new(i64::MAX))
    );
    assert_eq!(result.operating_clauses, vec![Clause::ClockRange]);
    let mut huge = regime();
    huge.max_tour_duty_ms = u64::MAX;
    let full = run(
        &rested(i64::MIN),
        StartKind::Report,
        vec![record(i64::MIN, i64::MAX, OtherMandatoryService)],
        &huge,
    )
    .unwrap();
    assert_eq!(full.tour_duty_ms, u64::MAX);
    assert_eq!(
        full.release_clauses,
        vec![Clause::TourDuty, Clause::ClockRange]
    );
}

#[test]
fn exact_rolling_horizons_agree_with_tick_by_tick_enumeration() {
    // Independent discrete simulator. Prehistory has five arbitrary factual
    // duty bits; the proposal inserts actual securement after a variable wait.
    let mut r = regime();
    r.max_tour_duty_ms = 12;
    for mask in 0u32..32 {
        let history_bits: Vec<bool> = (0..5).map(|bit| mask & (1 << bit) != 0).collect();
        // One observed resting millisecond resets this tour; longer rolling
        // windows can still include previously accumulated duty.
        for window in [4usize, 7, 10] {
            for cap in 2..window {
                r.minimum_rest_ms = 1;
                r.rolling = Some(RollingCap {
                    window_ms: window as u64,
                    max_duty_ms: cap as u64,
                });
                let mut h = rested(-6);
                for (i, &bit) in history_bits.iter().enumerate() {
                    let at = i as i64 - 6;
                    advance_history(
                        &mut h,
                        &[record(
                            at,
                            at + 1,
                            if bit {
                                OtherMandatoryService
                            } else {
                                AwaitingTransport
                            },
                        )],
                    )
                    .unwrap();
                }
                advance_history(&mut h, &[record(-1, 0, Rest)]).unwrap();
                let suffix = vec![
                    record(0, 1, Operating),
                    record(1, 3, AwaitingRelief),
                    record(3, 4, Securement),
                    record(4, 6, AwaitingTransport),
                ];
                let valid = |op: usize, release: usize| {
                    let mut used = history_bits.clone();
                    used.push(false);
                    let start = used.len();
                    used.extend(std::iter::repeat_n(true, 1 + op));
                    used.extend([false, false, true, false, false]);
                    used.extend(std::iter::repeat_n(true, release));
                    2 + op + release <= 12
                        && (start..=used.len()).all(|end| {
                            used[end.saturating_sub(window)..end]
                                .iter()
                                .filter(|&&b| b)
                                .count()
                                <= cap
                        })
                };
                let result = run(&h, StartKind::Report, suffix, &r);
                if !valid(0, 0) {
                    assert!(matches!(
                        result,
                        Err(DutyFault::LimitExceeded {
                            clause: Clause::RollingDuty,
                            ..
                        })
                    ));
                    continue;
                }
                let d = result.unwrap();
                let op = (0..=12).take_while(|&x| valid(x, 0)).last().unwrap();
                let release = (0..=12).take_while(|&x| valid(0, x)).last().unwrap();
                assert_eq!(
                    (d.operating, d.final_release),
                    (
                        Some(Tick::new(1 + op as i64)),
                        Tick::new(6 + release as i64)
                    ),
                    "mask={mask}, window={window}, cap={cap}"
                );
            }
        }
    }
}

#[test]
fn missing_history_can_describe_an_undocumented_interval_without_becoming_malformed() {
    let mut h = rested(-20);
    h.basis = HistoryBasis::Missing;
    h.through = Tick::ZERO;
    assert_eq!(
        check_report_rest(h.employee, &h, &regime()),
        Err(DutyFault::HistoryMissing {
            clause: Clause::MinimumRest
        })
    );
    assert_eq!(advance_history(&mut h, &[]), Ok(()));
    let before = h.clone();
    assert!(matches!(
        advance_history(&mut h, &[record(0, 1, Rest)]),
        Err(DutyFault::HistoryMissing { .. })
    ));
    assert_eq!(h, before);
    h.from = Tick::new(1);
    assert_eq!(
        check_report_rest(h.employee, &h, &regime()),
        Err(DutyFault::InvalidHistory)
    );
}

#[test]
fn first_illegal_cut_wins_across_clauses_inside_a_long_record() {
    let h = rested(-5);
    let mut rules = regime();
    let proposed = vec![record(-5, 95, Operating), record(95, 98, Securement)];
    rules.max_tour_duty_ms = 12;
    rules.rolling = Some(RollingCap {
        window_ms: 20,
        max_duty_ms: 4,
    });
    assert_eq!(
        run(&h, StartKind::Report, proposed.clone(), &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::RollingDuty,
            at: Tick::ZERO,
            used_ms: 5,
            limit_ms: 4
        })
    );
    rules.max_tour_duty_ms = 3;
    assert_eq!(
        run(&h, StartKind::Report, proposed.clone(), &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::TourDuty,
            at: Tick::new(-1),
            used_ms: 4,
            limit_ms: 3
        })
    );
    rules.max_tour_duty_ms = 4;
    assert_eq!(
        run(&h, StartKind::Report, proposed, &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::TourDuty,
            at: Tick::ZERO,
            used_ms: 5,
            limit_ms: 4
        })
    );
}

#[test]
fn a_budget_exceeded_before_the_cut_reports_the_observed_balance_at_the_cut() {
    let mut h = rested(-9);
    advance_history(&mut h, &[record(-9, 0, YardOrLocalWork)]).unwrap();
    let mut rules = regime();
    rules.max_tour_duty_ms = 4;
    let wait = vec![record(0, 100, AwaitingTransport)];
    assert_eq!(
        run(&h, StartKind::Continue, wait.clone(), &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::TourDuty,
            at: Tick::ZERO,
            used_ms: 9,
            limit_ms: 4
        })
    );
    rules.max_tour_duty_ms = 100;
    rules.rolling = Some(RollingCap {
        window_ms: 7,
        max_duty_ms: 4,
    });
    assert_eq!(
        run(&h, StartKind::Continue, wait, &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::RollingDuty,
            at: Tick::ZERO,
            used_ms: 7,
            limit_ms: 4
        })
    );
}

#[test]
fn rolling_search_finds_the_first_hump_even_when_a_later_hump_is_higher() {
    let h = rested(0);
    let mut rules = regime();
    rules.max_tour_duty_ms = 50;
    rules.rolling = Some(RollingCap {
        window_ms: 8,
        max_duty_ms: 3,
    });
    let work = vec![
        record(0, 4, OtherMandatoryService),
        record(4, 24, AwaitingTransport),
        record(24, 34, Operating),
        record(34, 35, Securement),
    ];
    assert_eq!(
        run(&h, StartKind::Report, work, &rules),
        Err(DutyFault::LimitExceeded {
            clause: Clause::RollingDuty,
            at: Tick::new(4),
            used_ms: 4,
            limit_ms: 3
        })
    );
}

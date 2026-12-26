//! Due cuts are predictions about unchanged activity, never committed facts.
use ActivityKind::*;
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use frr_crew::{
    hos::synthetic::*,
    verify::{ActualDuty, next_due, verify},
};

fn data() -> (DutyHistory, HosRegime, ActualDuty) {
    let employee =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(8).unwrap(), 41)
            .unwrap();
    let scenario = Digest::hash(b"independent duty due scenario");
    (
        DutyHistory {
            employee,
            basis: HistoryBasis::DeclaredRested { scenario },
            from: Tick::ZERO,
            through: Tick::ZERO,
            records: Vec::new(),
        },
        HosRegime {
            scenario,
            id: 7,
            version: 3,
            minimum_rest_ms: 4,
            max_tour_duty_ms: 8,
            rolling: None,
        },
        ActualDuty {
            start: StartKind::Report,
            closed: Vec::new(),
            open: Some(Operating),
            through: Tick::ZERO,
        },
    )
}

fn record(from: i64, to: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    }
}

#[test]
fn first_illegal_tick_does_not_change_the_observed_facts() {
    let (history, regime, mut actual) = data();
    actual.closed.push(record(0, 5, Operating));
    actual.open = Some(Securement);
    actual.through = Tick::new(8);
    let before = (history.clone(), actual.clone());
    let observed = verify(history.employee, &history, &actual, &regime).unwrap();
    assert!(observed.violations.is_empty());
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(9))),
        "securement through the inclusive cap is legal; one more tick is due"
    );
    assert_eq!((&history, &actual), (&before.0, &before.1));
    assert_eq!(
        verify(history.employee, &history, &actual, &regime).unwrap(),
        observed,
        "predicting a due event must not turn future work into observed duty"
    );
    actual.closed.push(record(5, 8, Securement));
    actual.open = None;
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None),
        "an actual release at the inclusive cap cancels the possible overrun"
    );
}

#[test]
fn every_charged_open_activity_can_become_due() {
    let (history, regime, mut actual) = data();
    actual.through = Tick::new(2);
    for activity in [
        Operating,
        YardOrLocalWork,
        Securement,
        AdministrativeHandover,
        OtherMandatoryService,
        DeadheadToAssignment,
        CarrierContact,
    ] {
        actual.open = Some(activity);
        assert_eq!(
            next_due(history.employee, &history, &actual, &regime),
            Ok(Some(Tick::new(9))),
            "open {activity:?} must count toward the authored duty cap"
        );
    }
}

#[test]
fn uncharged_waiting_never_creates_future_duty_or_rolling_exposure() {
    let (history, mut regime, mut actual) = data();
    regime.rolling = Some(RollingCap {
        window_ms: 10,
        max_duty_ms: 8,
    });
    actual.closed.push(record(0, 8, Operating));
    actual.through = Tick::new(9);
    for activity in [
        AwaitingRelief,
        AwaitingTransport,
        DeadheadTowardRelease,
        AwaitingAccommodation,
        InterimRelease,
    ] {
        actual.open = Some(activity);
        assert_eq!(
            next_due(history.employee, &history, &actual, &regime),
            Ok(None),
            "{activity:?} cannot increase either count beyond its current cap"
        );
    }
}

#[test]
fn a_reported_clause_does_not_rearm_but_a_new_clause_still_has_a_due_cut() {
    let (history, mut regime, mut actual) = data();
    for (tour, window, rolling, first, second) in [(5, 20, 8, 6, 9), (12, 6, 4, 5, 13)] {
        regime.max_tour_duty_ms = tour;
        regime.rolling = Some(RollingCap {
            window_ms: window,
            max_duty_ms: rolling,
        });
        actual.through = Tick::ZERO;
        assert_eq!(
            next_due(history.employee, &history, &actual, &regime),
            Ok(Some(Tick::new(first))),
            "choose the earliest clause crossing, not the report's clause order"
        );
        actual.through = Tick::new(first);
        assert_eq!(
            next_due(history.employee, &history, &actual, &regime),
            Ok(Some(Tick::new(second))),
            "an existing violation must not hide the other clause's future crossing"
        );
        actual.through = Tick::new(second);
        assert_eq!(
            next_due(history.employee, &history, &actual, &regime),
            Ok(None),
            "continued violations must not produce an infinite alarm chain"
        );
    }
}

#[test]
fn tied_clauses_share_one_due_cut_and_do_not_repeat() {
    let (history, mut regime, mut actual) = data();
    regime.rolling = Some(RollingCap {
        window_ms: 10,
        max_duty_ms: 8,
    });
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(9)))
    );
    actual.through = Tick::new(9);
    let report = verify(history.employee, &history, &actual, &regime).unwrap();
    assert_eq!(report.violations.len(), 2);
    assert!(report.violations.iter().all(|v| v.at == actual.through));
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None)
    );
}

#[test]
fn prior_duty_aging_out_changes_the_rolling_crossing() {
    let (mut history, mut regime, mut actual) = data();
    history.from = Tick::new(-10);
    history.records = vec![record(-10, -6, Operating), record(-6, 0, Rest)];
    regime.max_tour_duty_ms = 50;
    regime.rolling = Some(RollingCap {
        window_ms: 10,
        max_duty_ms: 8,
    });
    actual.through = Tick::new(2);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(9))),
        "old duty leaves the window as new duty enters; current slack is not a countdown"
    );
    actual.through = Tick::new(8);
    assert!(
        verify(history.employee, &history, &actual, &regime)
            .unwrap()
            .violations
            .is_empty()
    );
    actual.through = Tick::new(9);
    let report = verify(history.employee, &history, &actual, &regime).unwrap();
    assert_eq!(report.violations.len(), 1);
    assert_eq!(report.violations[0].clause, Clause::RollingDuty);
    assert_eq!(report.violations[0].at, Tick::new(9));
}

#[test]
fn missing_history_preserves_future_positive_findings_without_certifying_a_clean_prefix() {
    let (mut history, mut regime, mut actual) = data();
    history.basis = HistoryBasis::Missing;
    history.from = Tick::new(-50);
    regime.rolling = Some(RollingCap {
        window_ms: 10,
        max_duty_ms: 6,
    });
    actual.through = Tick::new(5);
    let observed = verify(history.employee, &history, &actual, &regime).unwrap();
    assert_eq!(
        observed.incomplete_history,
        vec![Clause::MinimumRest, Clause::TourDuty, Clause::RollingDuty]
    );
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(7))),
        "seven observed duty ticks prove a rolling overrun without earlier history"
    );
    actual.through = Tick::new(7);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(9)))
    );
    actual.through = Tick::new(9);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None)
    );
    assert_eq!(
        verify(history.employee, &history, &actual, &regime)
            .unwrap()
            .incomplete_history,
        observed.incomplete_history,
        "no remaining alarm is not a clean compliance certificate"
    );
}

#[test]
fn a_start_finding_is_not_an_alarm_but_does_not_suppress_later_counted_work() {
    let (history, regime, mut actual) = data();
    actual.start = StartKind::Continue;
    assert_eq!(
        verify(history.employee, &history, &actual, &regime)
            .unwrap()
            .start,
        Err(DutyFault::NoActiveTour)
    );
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(9)))
    );
    actual.through = Tick::new(9);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None)
    );
}

#[test]
fn even_a_closed_or_uncharged_prefix_is_validated_before_returning_no_alarm() {
    let (history, regime, mut actual) = data();
    actual.open = None;
    actual.through = Tick::new(1);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Err(DutyFault::InvalidProposal),
        "a closed assignment cannot leave an undocumented gap"
    );
    actual.open = Some(AwaitingTransport);
    actual.closed.push(record(1, 2, Operating));
    actual.through = Tick::new(2);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Err(DutyFault::InvalidProposal)
    );
    actual.closed.clear();
    actual.open = None;
    actual.through = Tick::ZERO;
    let mut wrong_history = history.clone();
    wrong_history.basis = HistoryBasis::DeclaredRested {
        scenario: Digest::hash(b"foreign scenario"),
    };
    assert_eq!(
        next_due(history.employee, &wrong_history, &actual, &regime),
        Err(DutyFault::WrongScenario)
    );
    let mut invalid_regime = regime.clone();
    invalid_regime.max_tour_duty_ms = 0;
    assert_eq!(
        next_due(history.employee, &history, &actual, &invalid_regime),
        Err(DutyFault::InvalidRegime)
    );
}

#[test]
fn last_clock_tick_can_be_due_but_there_is_no_tick_beyond_it() {
    let (mut history, mut regime, mut actual) = data();
    history.from = Tick::new(i64::MAX - 3);
    history.through = history.from;
    regime.max_tour_duty_ms = 2;
    actual.through = Tick::new(i64::MAX - 1);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(i64::MAX)))
    );
    actual.through = Tick::new(i64::MAX);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None)
    );
    regime.max_tour_duty_ms = 3;
    actual.through = Tick::new(i64::MAX - 1);
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None),
        "the inclusive legal endpoint cannot overflow into a future alarm"
    );
}

#[test]
fn the_full_signed_clock_span_and_u64_caps_do_not_overflow() {
    let (mut history, mut regime, mut actual) = data();
    history.from = Tick::new(i64::MIN);
    history.through = history.from;
    actual.through = history.through;
    regime.max_tour_duty_ms = u64::MAX;
    regime.rolling = Some(RollingCap {
        window_ms: u64::MAX,
        max_duty_ms: u64::MAX,
    });
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(None),
        "even the full clock span cannot exceed u64::MAX duty ticks"
    );
    regime.max_tour_duty_ms = u64::MAX - 1;
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(i64::MAX))),
        "the last representable tick can prove the largest representable overrun"
    );
    regime.max_tour_duty_ms = u64::MAX;
    regime.rolling.as_mut().unwrap().max_duty_ms = u64::MAX - 1;
    assert_eq!(
        next_due(history.employee, &history, &actual, &regime),
        Ok(Some(Tick::new(i64::MAX))),
        "rolling integration also preserves the complete signed clock range"
    );
}

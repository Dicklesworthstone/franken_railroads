use ActivityKind::*;
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use frr_crew::{
    hos::synthetic::*,
    plan::synthetic::deadline,
    verify::{ActualDuty, DutyViolation, verify},
};

fn data() -> (DutyHistory, HosRegime) {
    let employee =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(8).unwrap(), 41)
            .unwrap();
    let scenario = Digest::hash(b"verification scenario");
    let history = DutyHistory {
        employee,
        basis: HistoryBasis::DeclaredRested { scenario },
        from: Tick::ZERO,
        through: Tick::ZERO,
        records: vec![],
    };
    let regime = HosRegime {
        scenario,
        id: 7,
        version: 3,
        minimum_rest_ms: 4,
        max_tour_duty_ms: 8,
        rolling: Some(RollingCap {
            window_ms: 10,
            max_duty_ms: 8,
        }),
    };
    (history, regime)
}
fn r(a: i64, b: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        from: Tick::new(a),
        to: Tick::new(b),
        activity,
    }
}

#[test]
fn an_open_overrun_is_visible_at_the_first_illegal_tick_and_matches_closed_replay() {
    let (h, rules) = data();
    let planned = DutyProposal {
        start: StartKind::Report,
        suffix: vec![r(0, 5, Operating), r(5, 8, Securement)],
    };
    let grant = deadline(h.employee, &h, &planned, &rules).unwrap();
    assert_eq!(grant.operating, Some(Tick::new(5)));
    let mut actual = ActualDuty {
        start: StartKind::Report,
        closed: vec![r(0, 5, Operating)],
        open: Some(Securement),
        through: Tick::new(8),
    };
    let control = verify(h.employee, &h, &actual, &rules).unwrap();
    assert_eq!(control.start, Ok(()));
    assert!(control.violations.is_empty());
    // Realized securement was two ticks longer than the admitted envelope.
    actual.through = Tick::new(10);
    let late = verify(h.employee, &h, &actual, &rules).unwrap();
    assert_eq!(
        late.violations,
        vec![
            DutyViolation {
                clause: Clause::TourDuty,
                at: Tick::new(9),
                used_ms: 9,
                limit_ms: 8
            },
            DutyViolation {
                clause: Clause::RollingDuty,
                at: Tick::new(9),
                used_ms: 9,
                limit_ms: 8
            }
        ]
    );
    actual.closed.push(r(5, 10, Securement));
    actual.open = None;
    assert_eq!(verify(h.employee, &h, &actual, &rules).unwrap(), late);
}

#[test]
fn same_input_deadlines_agree_on_last_legal_completions_and_adjacent_ticks() {
    let (h, mut rules) = data();
    rules.max_tour_duty_ms = 20;
    rules.rolling = Some(RollingCap {
        window_ms: 6,
        max_duty_ms: 4,
    });
    let candidate = |operate: i64, extra_release: i64| {
        let mut records = vec![
            r(0, operate, Operating),
            r(operate, operate + 1, Securement),
            r(operate + 1, operate + 7, DeadheadTowardRelease),
        ];
        if extra_release > 0 {
            records.push(r(
                operate + 7,
                operate + 7 + extra_release,
                AdministrativeHandover,
            ));
        }
        records
    };
    let proposal = DutyProposal {
        start: StartKind::Report,
        suffix: candidate(2, 0),
    };
    let grant = deadline(h.employee, &h, &proposal, &rules).unwrap();
    assert_eq!(
        (grant.operating, grant.final_release),
        (Some(Tick::new(3)), Tick::new(13))
    );
    for (operate, release, allowed) in [
        (2, 0, true),
        (3, 0, true),
        (4, 0, false),
        (2, 3, true),
        (2, 4, true),
        (2, 5, false),
    ] {
        let actual = ActualDuty {
            start: StartKind::Report,
            closed: candidate(operate, release),
            open: None,
            through: Tick::new(operate + 7 + release),
        };
        let v = verify(h.employee, &h, &actual, &rules).unwrap();
        assert_eq!((v.start.is_ok(), v.violations.is_empty()), (true, allowed));
        if !allowed {
            assert_eq!(v.violations[0].clause, Clause::RollingDuty);
        }
    }
}

#[test]
fn history_and_call_interruptions_are_independently_reconstructed_at_report() {
    let (mut h, mut rules) = data();
    rules.rolling = None;
    h.records = vec![
        r(0, 11, Operating),
        r(11, 14, Rest),
        r(14, 15, CarrierContact),
        r(15, 18, Rest),
    ];
    h.through = Tick::new(18);
    let mut audit = ActualDuty {
        start: StartKind::Report,
        closed: vec![],
        open: None,
        through: h.through,
    };
    let denied = verify(h.employee, &h, &audit, &rules).unwrap();
    assert_eq!(
        denied.start,
        Err(DutyFault::RestRequired {
            earliest_report: Some(Tick::new(19))
        })
    );
    h.records.push(r(18, 19, Rest));
    h.through = Tick::new(19);
    audit.open = Some(DeadheadToAssignment);
    audit.through = Tick::new(20);
    let regained = verify(h.employee, &h, &audit, &rules).unwrap();
    assert!(regained.start.is_ok() && regained.violations.is_empty());
    audit.open = None;
    assert_eq!(
        verify(h.employee, &h, &audit, &rules),
        Err(DutyFault::InvalidProposal)
    );
    h.basis = HistoryBasis::Missing;
    audit.open = Some(DeadheadToAssignment);
    let unknown = verify(h.employee, &h, &audit, &rules).unwrap();
    assert_eq!(
        unknown.incomplete_history,
        vec![Clause::MinimumRest, Clause::TourDuty]
    );
    assert!(!unknown.has_violation());
}

#[test]
fn missing_rolling_exposure_keeps_a_proved_tour_violation() {
    let (mut h, mut rules) = data();
    rules.max_tour_duty_ms = 3;
    h.basis = HistoryBasis::Observed;
    h.from = Tick::new(-4);
    h.records = vec![r(-4, 0, Rest)];
    let actual = ActualDuty {
        start: StartKind::Report,
        closed: vec![],
        open: Some(Operating),
        through: Tick::new(5),
    };
    let report = verify(h.employee, &h, &actual, &rules).unwrap();
    assert_eq!(report.start, Ok(()));
    assert_eq!(report.incomplete_history, vec![Clause::RollingDuty]);
    assert!(report.has_violation());
    assert_eq!(
        report.violations,
        vec![DutyViolation {
            clause: Clause::TourDuty,
            at: Tick::new(4),
            used_ms: 4,
            limit_ms: 3
        }]
    );
}

#[test]
fn open_service_alone_can_prove_an_overrun_despite_wholly_missing_prehistory() {
    let (mut h, rules) = data();
    h.basis = HistoryBasis::Missing;
    h.from = Tick::new(-50);
    let actual = ActualDuty {
        start: StartKind::Report,
        closed: vec![],
        open: Some(Operating),
        through: Tick::new(9),
    };
    let report = verify(h.employee, &h, &actual, &rules).unwrap();
    assert!(matches!(
        report.start,
        Err(DutyFault::HistoryMissing {
            clause: Clause::MinimumRest
        })
    ));
    assert_eq!(
        report.incomplete_history,
        vec![Clause::MinimumRest, Clause::TourDuty, Clause::RollingDuty]
    );
    assert_eq!(
        report
            .violations
            .iter()
            .map(|v| (v.clause, v.at))
            .collect::<Vec<_>>(),
        vec![
            (Clause::TourDuty, Tick::new(9)),
            (Clause::RollingDuty, Tick::new(9))
        ]
    );
    assert!(report.has_violation());
}

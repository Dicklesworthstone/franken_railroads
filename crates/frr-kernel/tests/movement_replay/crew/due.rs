use super::{guards, plan, single};
use crate::key;
use frr_core::time::Tick;
use frr_crew::hos::synthetic::{ActivityKind, ActivityRecord, Clause, RollingCap};
use frr_kernel::{
    Phase,
    movement::{CrewMovementPlan, MovementError, MovementReplay, ReplayOptions},
};

fn staggered_limits() -> CrewMovementPlan {
    let mut crew = plan();
    crew.regimes[0].rolling = Some(RollingCap {
        window_ms: 200,
        max_duty_ms: 50,
    });
    let mut actual = crew.employees.clone();
    for (employee, from) in actual.iter_mut().zip([-70, -68]) {
        employee.history.from = Tick::new(from);
        employee.history.records = vec![
            ActivityRecord {
                from: Tick::new(from),
                to: Tick::new(-21),
                activity: ActivityKind::OtherMandatoryService,
            },
            ActivityRecord {
                from: Tick::new(-21),
                to: Tick::new(-10),
                activity: ActivityKind::Rest,
            },
        ];
    }
    crew.actual_employees = Some(actual);
    crew
}

fn replay(crew: CrewMovementPlan) -> MovementReplay {
    MovementReplay::with_crew_duties(single(), ReplayOptions::default(), guards(crew)).unwrap()
}

#[test]
fn due_checks_commit_at_each_employees_first_illegal_tick_without_movement() {
    let mut replay = replay(staggered_limits());
    replay.run_until(Tick::new(-9), 100).unwrap();
    let reported = replay.crew_duty_journals().unwrap();
    assert_eq!(replay.report().events, 1);
    assert!(
        replay
            .crew_duty_audits()
            .unwrap()
            .unwrap()
            .iter()
            .all(|audit| !audit.report.has_violation())
    );

    for (at, employee, events) in [(-8, 1, 2), (-6, 2, 3)] {
        replay.run_until(Tick::new(at - 1), 100).unwrap();
        assert_eq!(replay.report().events, events - 1, "no early alarm at {at}");
        replay.run_until(Tick::new(at), 100).unwrap();
        let report = replay.report();
        let committed = report.frontier.unwrap();
        assert_eq!(committed.t, Tick::new(at));
        assert_eq!(committed.phase, Phase::Crew);
        assert_eq!(report.events, events);
        let audits = replay.crew_duty_audits().unwrap().unwrap();
        let finding = audits
            .iter()
            .find(|audit| audit.employee == key(8, employee) && audit.checked_by == Some(committed))
            .unwrap();
        assert_eq!(finding.report.through, Tick::new(at));
        assert_eq!(finding.report.violations.len(), 1);
        assert_eq!(finding.report.violations[0].clause, Clause::RollingDuty);
        assert_eq!(finding.report.violations[0].at, Tick::new(at));
        assert_eq!(finding.report.violations[0].used_ms, 51);
        assert_eq!(
            replay.crew_duty_journals().unwrap(),
            reported,
            "an alarm must not close work or manufacture future activity"
        );
        assert_eq!(replay.observations().len(), 0);
        assert_eq!(replay.usage().len(), 0);
        assert_eq!(report.distance_mm, 0);
    }
    replay.run_until(Tick::new(-1), 100).unwrap();
    assert_eq!(replay.report().events, 3, "ongoing violations do not rearm");
    assert_eq!(replay.crew_duty_audits().unwrap().unwrap().len(), 6);
    let before_entry = replay.checkpoint();
    assert!(matches!(
        replay.step(),
        Err(MovementError::CrewEntry { .. })
    ));
    assert_eq!(replay.checkpoint(), before_entry);
    eprintln!(
        "independent alarms record employees1/2 rolling overruns at -8/-6 before movement, retain open preparation, and preserve the actual entry refusal"
    );
}

#[test]
fn pending_and_committed_due_events_restore_with_identical_audits_and_trace() {
    let crew = staggered_limits();
    let mut full = replay(crew.clone());
    full.run_until(Tick::new(-1), 100).unwrap();
    let mut prefix = replay(crew.clone());
    for until in [-11, -10, -9, -8, -7, -6, -1] {
        prefix.run_until(Tick::new(until), 100).unwrap();
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_crew_duties(
            single(),
            ReplayOptions::default(),
            guards(crew.clone()),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.checkpoint(), checkpoint, "prefix at {until}");
        restored.run_until(Tick::new(-1), 100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            full.checkpoint(),
            "resume at {until}"
        );
        assert_eq!(restored.report(), full.report());
        assert_eq!(
            restored.crew_duty_journals().unwrap(),
            full.crew_duty_journals().unwrap()
        );
        assert_eq!(
            restored.crew_duty_audits().unwrap(),
            full.crew_duty_audits().unwrap()
        );
    }
    eprintln!(
        "pending alarms, committed findings and subsequent employee alarms survive every boundary checkpoint"
    );
}

#[test]
fn simultaneous_employee_and_regime_deadlines_share_one_due_transaction() {
    let mut crew = staggered_limits();
    let employees = crew.actual_employees.as_mut().unwrap();
    employees[1].history.from = employees[0].history.from;
    employees[1].history.records = employees[0].history.records.clone();
    let mut second_regime = crew.regimes[0].clone();
    second_regime.id = 2;
    crew.regimes.push(second_regime);
    let mut replay = replay(crew);
    replay.run_until(Tick::new(-8), 100).unwrap();
    assert_eq!(replay.report().events, 2, "one report and one due commit");
    let due = replay.report().frontier.unwrap();
    let audits = replay.crew_duty_audits().unwrap().unwrap();
    let findings: Vec<_> = audits
        .iter()
        .filter(|audit| audit.checked_by == Some(due))
        .collect();
    assert_eq!(findings.len(), 4);
    assert!(
        findings
            .iter()
            .all(|audit| audit.report.violations[0].at == Tick::new(-8))
    );
    replay.run_until(Tick::new(-1), 100).unwrap();
    assert_eq!(
        replay.report().events,
        2,
        "ties cannot create repeated alarms"
    );
    eprintln!("both employees and both regimes are independently audited by one shared due commit");
}

#[test]
fn a_new_regime_deadline_rearms_without_repeating_an_existing_finding() {
    let mut crew = staggered_limits();
    let employees = crew.actual_employees.as_mut().unwrap();
    employees[1].history.from = employees[0].history.from;
    employees[1].history.records = employees[0].history.records.clone();
    let mut second_regime = crew.regimes[0].clone();
    second_regime.id = 2;
    second_regime.rolling.as_mut().unwrap().max_duty_ms = 53;
    crew.regimes.push(second_regime);
    let mut replay = replay(crew);
    replay.run_until(Tick::new(-8), 100).unwrap();
    assert_eq!(replay.report().events, 2);
    replay.run_until(Tick::new(-6), 100).unwrap();
    assert_eq!(replay.report().events, 2);
    replay.run_until(Tick::new(-5), 100).unwrap();
    assert_eq!(replay.report().events, 3);
    let due = replay.report().frontier.unwrap();
    let audits = replay.crew_duty_audits().unwrap().unwrap();
    for audit in audits.iter().filter(|audit| audit.checked_by == Some(due)) {
        let expected = if audit.report.regime_id == 1 { -8 } else { -5 };
        assert_eq!(audit.report.violations[0].at, Tick::new(expected));
    }
    replay.run_until(Tick::new(-1), 100).unwrap();
    assert_eq!(replay.report().events, 3);
    eprintln!("an existing finding in one regime cannot hide another regime's later crossing");
}

#[test]
fn a_refused_boundary_does_not_publish_an_unreached_audit_horizon() {
    let mut crew = staggered_limits();
    for employee in crew.actual_employees.as_mut().unwrap() {
        employee.history.from = Tick::new(-62);
        employee.history.records[0].from = Tick::new(-62);
    }
    let mut replay = replay(crew);
    replay.run_until(Tick::new(-1), 100).unwrap();
    assert_eq!(replay.report().events, 1);
    assert!(
        replay
            .audit_crew_duties(Tick::new(-1))
            .unwrap()
            .iter()
            .all(|audit| !audit.report.has_violation())
    );
    let before = replay.checkpoint();
    assert!(matches!(
        replay.run_until(Tick::new(0), 100),
        Err(MovementError::CrewEntry { .. })
    ));
    assert_eq!(replay.checkpoint(), before);
    assert!(
        replay
            .crew_duty_audits()
            .unwrap()
            .unwrap()
            .iter()
            .all(|audit| audit.report.through == Tick::new(-10))
    );
    eprintln!("an entry refusal cannot publish an audit at a time the replay did not commit");
}

#[test]
fn an_actual_release_at_the_inclusive_limit_leaves_no_obsolete_alarm() {
    let mut crew = plan();
    crew.regimes[0].max_tour_duty_ms = 50;
    let mut replay = replay(crew);
    replay.run_until(Tick::new(500), 100).unwrap();
    let report = replay.report();
    assert_eq!(
        report.events, 11,
        "legal work creates no redundant alarm events"
    );
    assert_eq!(report.pending, 0);
    assert_eq!(report.frontier.unwrap().t, Tick::new(40));
    assert!(replay.step().unwrap().is_none());
    assert!(
        replay
            .crew_duty_audits()
            .unwrap()
            .unwrap()
            .iter()
            .all(|audit| !audit.report.has_violation())
    );
    assert!(
        replay
            .crew_duty_journals()
            .unwrap()
            .unwrap()
            .iter()
            .all(|journal| journal.released_by.unwrap().t == Tick::new(40))
    );
    eprintln!(
        "release exactly at the authored limit is legal and does not leave a later due event"
    );
}

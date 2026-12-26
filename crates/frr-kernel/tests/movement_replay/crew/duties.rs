use super::{guards, plan, single};
use crate::{key, script};
use frr_core::{
    key::RailroadId,
    service::AssignmentId,
    time::{Tick, TickInterval},
};
use frr_crew::hos::synthetic::{ActivityKind, ActivityRecord, Clause, RollingCap};
use frr_kernel::{
    Phase,
    movement::{
        CrewMovementPlan, MovementError, MovementReplay, MovementScript, MovementStage,
        ReplayOptions, RunStep, TrainCrewAssignment,
    },
};

fn replay() -> MovementReplay {
    MovementReplay::with_crew_duties(single(), ReplayOptions::default(), guards(plan())).unwrap()
}

#[test]
fn actual_duties_follow_report_entry_clearance_securement_handover_and_release() {
    let mut replay = replay();
    assert!(replay.crew_duty_journals().unwrap().unwrap().is_empty());
    for (at, closed, activity, released) in [
        (-11, 0, None, false),
        (-10, 0, Some(ActivityKind::OtherMandatoryService), false),
        (-1, 0, Some(ActivityKind::OtherMandatoryService), false),
        (0, 1, Some(ActivityKind::Operating), false),
        (34, 1, Some(ActivityKind::Operating), false),
        (35, 2, Some(ActivityKind::Securement), false),
        (37, 2, Some(ActivityKind::Securement), false),
        (38, 3, Some(ActivityKind::AdministrativeHandover), false),
        (39, 3, Some(ActivityKind::AdministrativeHandover), false),
        (40, 4, None, true),
    ] {
        replay.run_until(Tick::new(at), 100).unwrap();
        let journals = replay.crew_duty_journals().unwrap().unwrap();
        if at < -10 {
            assert!(
                journals.is_empty(),
                "no employee reports before its Crew transaction"
            );
            continue;
        }
        assert_eq!(journals.len(), 2);
        for journal in &journals {
            assert_eq!(journal.reported_by.t, Tick::new(-10));
            assert_eq!(journal.reported_by.phase, Phase::Crew);
            assert_eq!(journal.closed.len(), closed, "closed records at {at}");
            assert_eq!(journal.open.as_ref().map(|row| row.activity), activity);
            assert_eq!(journal.released_by.is_some(), released);
            assert_eq!(journal.history.through, Tick::new(-10));
            assert!(
                journal.history.records.is_empty(),
                "future proposal duties never enter factual history"
            );
            for row in &journal.closed {
                assert_eq!(row.record.from, row.opened_by.t);
                assert_eq!(row.record.to, row.closed_by.t);
                assert!(row.record.to <= Tick::new(at));
                assert!(row.opened_by < row.closed_by);
                assert_eq!(row.closed_by.phase, Phase::Crew);
            }
        }
        let audits = replay.audit_crew_duties(Tick::new(at)).unwrap();
        assert_eq!(audits.len(), 2);
        assert!(audits.iter().all(|row| !row.report.has_violation()));
        assert!(audits.iter().all(|row| row.report.through == Tick::new(at)));
        if at >= 35 {
            let clear = replay
                .observations()
                .find(|(_, row)| row.step == 1 && row.stage == MovementStage::RearClear)
                .unwrap()
                .0;
            let secure = journals[0]
                .closed
                .get(2)
                .map(|row| row.opened_by)
                .or_else(|| {
                    journals[0]
                        .open
                        .as_ref()
                        .filter(|row| row.activity == ActivityKind::Securement)
                        .map(|row| row.opened_by)
                });
            if let Some(secure) = secure {
                assert!(clear < secure);
            }
        }
    }
    assert_eq!(
        replay.report().events,
        11,
        "six physical and five actual Crew events"
    );
    assert_eq!(
        replay.observations().len(),
        6,
        "physical observations keep their original type"
    );
    assert_eq!(replay.usage().len(), 2);
    assert_eq!(replay.crew_duty_audits().unwrap().unwrap().len(), 10);
    assert!(
        replay
            .audit_crew_duties(Tick::new(100))
            .unwrap()
            .iter()
            .all(|row| row.report.through == Tick::new(40))
    );
    eprintln!(
        "actual report, movement, securement, handover and release commit on their own clocks for both employees"
    );
}

#[test]
fn zero_preparation_uses_guarded_same_tick_entry_without_inventing_an_earlier_report() {
    let mut crew = plan();
    crew.calls[0].job.duty.suffix.remove(0);
    for employee in &mut crew.employees {
        employee.rest_windows = vec![TickInterval::new(Tick::new(-10), Tick::new(0)).unwrap()];
    }
    let mut replay =
        MovementReplay::with_crew_duties(single(), ReplayOptions::default(), guards(crew)).unwrap();
    let entered = replay.step().unwrap().unwrap();
    assert_eq!(entered.phase, Phase::Movement);
    assert!(replay.crew_duty_journals().unwrap().unwrap().is_empty());
    let reported = replay.step().unwrap().unwrap();
    assert_eq!(reported.phase, Phase::Crew);
    assert_eq!(entered.t, reported.t);
    assert!(entered < reported);
    for journal in replay.crew_duty_journals().unwrap().unwrap() {
        assert_eq!(journal.reported_by, reported);
        assert_eq!(journal.open.unwrap().activity, ActivityKind::Operating);
        assert_eq!(
            journal.history.records.last().unwrap().activity,
            ActivityKind::Rest
        );
    }
    eprintln!(
        "zero-preparation report uses the actual Crew key after independently guarded movement"
    );
}

#[test]
fn future_entry_refusal_keeps_reported_preparation_but_commits_no_operating_duty() {
    let mut crew = plan();
    let mut actual = crew.employees.clone();
    actual[0]
        .mark_off
        .push(TickInterval::new(Tick::new(0), Tick::new(1)).unwrap());
    crew.actual_employees = Some(actual);
    let mut replay =
        MovementReplay::with_crew_duties(single(), ReplayOptions::default(), guards(crew)).unwrap();
    replay.run_until(Tick::new(-1), 100).unwrap();
    let before = replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(replay.checkpoint(), before);
        assert_eq!(replay.observations().len(), 0);
        for journal in replay.crew_duty_journals().unwrap().unwrap() {
            assert!(journal.closed.is_empty());
            assert!(journal.released_by.is_none());
            assert_eq!(
                journal.open.unwrap().activity,
                ActivityKind::OtherMandatoryService
            );
        }
    }
    eprintln!(
        "future actual-roster refusal does not erase prior preparation or fabricate entry/release"
    );
}

#[test]
fn actual_open_interval_audit_uses_independent_prior_history_and_a_drained_horizon() {
    let mut crew = plan();
    crew.regimes[0].rolling = Some(RollingCap {
        window_ms: 200,
        max_duty_ms: 50,
    });
    let mut actual = crew.employees.clone();
    for employee in &mut actual {
        employee.history.from = Tick::new(-70);
        employee.history.records = vec![
            ActivityRecord {
                from: Tick::new(-70),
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
    let mut replay =
        MovementReplay::with_crew_duties(single(), ReplayOptions::default(), guards(crew)).unwrap();
    assert!(
        replay.audit_crew_duties(Tick::new(-1)).is_err(),
        "queued report must commit first"
    );
    replay.run_until(Tick::new(-1), 100).unwrap();
    let before = replay.checkpoint();
    let audits = replay.audit_crew_duties(Tick::new(-1)).unwrap();
    assert_eq!(audits.len(), 2);
    for audit in audits {
        assert!(audit.report.start.is_ok());
        assert_eq!(audit.report.violations.len(), 1);
        assert_eq!(audit.report.violations[0].clause, Clause::RollingDuty);
        assert_eq!(audit.report.violations[0].at, Tick::new(-8));
        assert_eq!(audit.report.violations[0].used_ms, 51);
        assert!(audit.checked_by.is_none());
    }
    assert_eq!(
        replay.checkpoint(),
        before,
        "query audit does not mutate actual facts"
    );
    assert!(
        replay.audit_crew_duties(Tick::new(-11)).is_err(),
        "query cannot backdate committed facts"
    );
    assert!(
        replay.audit_crew_duties(Tick::new(0)).is_err(),
        "query cannot skip queued physical or Crew work"
    );
    assert!(matches!(
        replay.step(),
        Err(MovementError::CrewEntry { .. })
    ));
    eprintln!(
        "independent actual journal proves rolling violation during preparation, without importing proposed future work"
    );
}

fn reused_pair() -> (MovementScript, CrewMovementPlan, Vec<TrainCrewAssignment>) {
    let mut script = script();
    script.runs[1].railroad = RailroadId::new_checked(1);
    let back = |resource: usize, enter, exit, clear| {
        let track = &script.resources[resource];
        RunStep {
            unit: track.unit,
            from: track.to,
            to: track.from,
            enter: Tick::new(enter),
            exit: Tick::new(exit),
            clear: Tick::new(clear),
        }
    };
    script.runs[1].steps = vec![back(1, 60, 80, 85), back(0, 80, 90, 95)];
    let mut crew = plan();
    for employee in &mut crew.employees {
        employee.rest_windows = vec![TickInterval::new(Tick::new(40), Tick::new(50)).unwrap()];
    }
    let mut later = crew.calls[0].clone();
    later.train = script.runs[1].train;
    later.job.id.id = AssignmentId::new(2);
    later.job.origin = 3;
    later.job.destination = 1;
    later.job.call_at = Tick::new(45);
    for row in &mut later.job.duty.suffix {
        row.from = Tick::new(row.from.get() + 60);
        row.to = Tick::new(row.to.get() + 60);
    }
    crew.calls.push(later);
    let names = crew
        .calls
        .iter()
        .map(|call| TrainCrewAssignment {
            train: call.train,
            assignment: call.job.id,
            engineer: key(8, 1),
            conductor: key(8, 2),
        })
        .collect();
    (script, crew, names)
}

#[test]
fn reused_employee_history_contains_only_prior_committed_work_and_authored_rest() {
    let (script, crew, names) = reused_pair();
    let mut replay = MovementReplay::with_named_crew_duties(
        script,
        ReplayOptions::default(),
        guards(crew),
        names,
    )
    .unwrap();
    replay.run_until(Tick::new(49), 100).unwrap();
    let first = replay.crew_duty_journals().unwrap().unwrap();
    assert_eq!(first.len(), 2);
    assert!(
        first
            .iter()
            .all(|row| row.released_by.unwrap().t == Tick::new(40))
    );
    replay.run_until(Tick::new(50), 100).unwrap();
    let journals = replay.crew_duty_journals().unwrap().unwrap();
    assert_eq!(journals.len(), 4);
    for journal in &journals[2..] {
        assert_eq!(journal.report_terminal, 3);
        assert_eq!(journal.history.through, Tick::new(50));
        let prior = first
            .iter()
            .find(|row| row.employee == journal.employee)
            .unwrap();
        assert_eq!(
            &journal.history.records[..4],
            prior
                .closed
                .iter()
                .map(|row| row.record)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            journal.history.records[4],
            ActivityRecord {
                from: Tick::new(40),
                to: Tick::new(50),
                activity: ActivityKind::Rest
            }
        );
        assert!(journal.closed.is_empty());
        assert_eq!(
            journal.open.as_ref().unwrap().activity,
            ActivityKind::OtherMandatoryService
        );
        assert!(journal.released_by.is_none());
    }
    replay.run(100).unwrap();
    assert!(
        replay
            .audit_crew_duties(Tick::new(100))
            .unwrap()
            .iter()
            .all(|row| !row.report.has_violation())
    );
    eprintln!(
        "reused pair reports at its actual released terminal with prior work plus declared rest, never future duty"
    );
}

#[test]
fn every_actual_duty_prefix_restores_identically_and_execution_mode_is_bound() {
    let (script, crew, names) = reused_pair();
    let mut full = MovementReplay::with_named_crew_duties(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        names.clone(),
    )
    .unwrap();
    full.run(100).unwrap();
    let mut prefix = MovementReplay::with_named_crew_duties(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        names.clone(),
    )
    .unwrap();
    for count in 0..=full.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_named_crew_duties(
            script.clone(),
            ReplayOptions::default(),
            guards(crew.clone()),
            names.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(
            restored.crew_duty_journals().unwrap(),
            prefix.crew_duty_journals().unwrap(),
            "factual journal at prefix {count}"
        );
        assert_eq!(
            restored.crew_duty_audits().unwrap(),
            prefix.crew_duty_audits().unwrap()
        );
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            full.checkpoint(),
            "continuation from prefix {count}"
        );
        assert!(
            MovementReplay::restore_with_named_crews(
                script.clone(),
                ReplayOptions::default(),
                guards(crew.clone()),
                names.clone(),
                checkpoint.bytes(),
                checkpoint.digest(),
            )
            .is_err(),
            "ordinary entry-guard replay cannot reinterpret executed crew state"
        );
        prefix.step().unwrap();
    }
    let ordinary =
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(plan())).unwrap();
    assert!(ordinary.crew_duty_journals().unwrap().is_none());
    assert!(ordinary.crew_duty_audits().unwrap().is_none());
    eprintln!(
        "all named crew event prefixes, open intervals, factual history and audit rows restore byte-identically"
    );
}

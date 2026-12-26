use super::{guards, plan, single};
use crate::{key, script};
use frr_core::{
    key::RailroadId,
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::{
    hos::synthetic::{ActivityKind, ActivityRecord},
    roster::{Role, RosterRefusal},
};
use frr_kernel::movement::{
    CrewMovementPlan, MovementError, MovementReplay, MovementScript, ReplayGuards, ReplayOptions,
    TrainCrewAssignment,
};
use frr_net_schema::AnchorId;

fn assignment(train: u64, engineer: u64, conductor: u64) -> TrainCrewAssignment {
    TrainCrewAssignment {
        train: key(2, train),
        assignment: AssignmentRef {
            id: AssignmentId::new(train as u32),
            version: 1,
        },
        engineer: key(8, engineer),
        conductor: key(8, conductor),
    }
}

/// Two complete pairs at the same origin. The second pair is deliberately
/// later in board order, so re-running first-out would change the caller's plan.
fn with_spare_pair() -> CrewMovementPlan {
    let mut crew = plan();
    let spare = crew
        .employees
        .iter()
        .enumerate()
        .map(|(index, original)| {
            let mut employee = original.clone();
            employee.id = key(8, index as u64 + 3);
            employee.history.employee = employee.id;
            employee.board_rank = 10;
            employee
        })
        .collect::<Vec<_>>();
    crew.employees.extend(spare);
    crew
}

#[test]
fn preserves_selected_pair_even_when_an_earlier_pair_is_available() {
    let crew = with_spare_pair();
    let mut firstout =
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew.clone()))
            .unwrap();
    let mut named = MovementReplay::with_named_crews(
        single(),
        ReplayOptions::default(),
        guards(crew),
        vec![assignment(1, 3, 4)],
    )
    .unwrap();
    assert_eq!(firstout.crew_coverage()[0].engineer, key(8, 1));
    assert_eq!(named.crew_coverage()[0].engineer, key(8, 3));
    assert_eq!(named.crew_coverage()[0].conductor, key(8, 4));
    assert_eq!(named.crew_coverage()[0].release, Tick::new(40));
    firstout.run(100).unwrap();
    named.run(100).unwrap();
    assert_eq!(
        named.usage().collect::<Vec<_>>(),
        firstout.usage().collect::<Vec<_>>()
    );
    eprintln!("named crew 3/4 retained despite eligible first-out crew 1/2");
}

#[test]
fn named_rows_require_one_exact_job_per_train() {
    let named = assignment(1, 1, 2);
    let mut wrong_job = named;
    wrong_job.assignment.version = 2;
    for (case, rows) in [
        ("missing", vec![]),
        ("duplicate", vec![named, named]),
        ("foreign train", vec![assignment(2, 1, 2)]),
        ("wrong job version", vec![wrong_job]),
    ] {
        assert!(
            matches!(
                MovementReplay::with_named_crews(
                    single(),
                    ReplayOptions::default(),
                    guards(plan()),
                    rows,
                ),
                Err(MovementError::Script(_))
            ),
            "{case} named assignment must be refused"
        );
    }
    assert!(matches!(
        MovementReplay::with_named_crews(
            single(),
            ReplayOptions::default(),
            ReplayGuards::default(),
            vec![],
        ),
        Err(MovementError::Script(_))
    ));
    eprintln!("missing, duplicate, foreign and stale job assignments refused before replay");
}

#[test]
fn invalid_named_members_never_fall_back_to_another_pair() {
    let mut crew = with_spare_pair();
    crew.employees[2]
        .mark_off
        .push(TickInterval::new(Tick::new(0), Tick::new(1)).unwrap());
    assert!(matches!(
        MovementReplay::with_named_crews(
            single(),
            ReplayOptions::default(),
            guards(crew),
            vec![assignment(1, 3, 4)],
        ),
        Err(MovementError::CrewProposal {
            member: Some((Role::Engineer, employee)),
            reason: RosterRefusal::Unavailable { .. },
            ..
        }) if employee == key(8, 3)
    ));
    for (engineer, conductor) in [(99, 2), (1, 1), (2, 1)] {
        assert!(matches!(
            MovementReplay::with_named_crews(
                single(),
                ReplayOptions::default(),
                guards(with_spare_pair()),
                vec![assignment(1, engineer, conductor)],
            ),
            Err(MovementError::CrewProposal { .. })
        ));
    }
    eprintln!(
        "named availability, identity, distinct-role and qualification checks preserve selections"
    );
}

#[test]
fn actual_refusal_checks_only_selected_members_and_keeps_checkpoint() {
    let mut crew = with_spare_pair();
    let mut truth = crew.employees.clone();
    truth[2]
        .mark_off
        .push(TickInterval::new(Tick::new(0), Tick::new(1)).unwrap());
    crew.actual_employees = Some(truth);
    let mut replay = MovementReplay::with_named_crews(
        single(),
        ReplayOptions::default(),
        guards(crew),
        vec![assignment(1, 3, 4)],
    )
    .unwrap();
    let before = replay.checkpoint();
    assert_eq!(replay.crew_coverage()[0].engineer, key(8, 3));
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry {
                member: Some((Role::Engineer, employee)),
                reason: RosterRefusal::Unavailable { .. },
                ..
            }) if employee == key(8, 3)
        ));
        assert_eq!(replay.checkpoint().bytes(), before.bytes());
        assert_eq!(replay.usage().count(), 0);
        assert_eq!(replay.observations().count(), 0);
    }
    eprintln!("actual unavailability refuses selected engineer 3 without substituting engineer 1");
}

fn two_trains() -> (MovementScript, CrewMovementPlan, Vec<TrainCrewAssignment>) {
    let mut crew = with_spare_pair();
    for employee in &mut crew.employees {
        employee.operating_carriers = vec![RailroadId::new_checked(1), RailroadId::new_checked(2)];
    }
    for employee in &mut crew.employees[2..] {
        employee.terminal = 2;
        employee.rest_windows = vec![TickInterval::new(Tick::new(-10), Tick::new(200)).unwrap()];
    }
    let mut second = crew.calls[0].clone();
    second.train = key(2, 2);
    second.job.operating_carrier = RailroadId::new_checked(2);
    second.job.id.id = AssignmentId::new(2);
    second.job.origin = 2;
    second.job.destination = 1;
    second.job.call_at = Tick::new(5);
    second.job.duty.suffix = [
        (5, 15, ActivityKind::OtherMandatoryService),
        (15, 30, ActivityKind::Operating),
        (30, 33, ActivityKind::Securement),
        (33, 35, ActivityKind::AdministrativeHandover),
    ]
    .into_iter()
    .map(|(from, to, activity)| ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    })
    .collect();
    crew.calls.push(second);
    crew.terminals.insert(AnchorId::new(2), 2);
    (
        script(),
        crew,
        vec![assignment(1, 1, 2), assignment(2, 3, 4)],
    )
}

#[test]
fn named_jobs_cannot_double_book_members_or_substitute_the_free_pair() {
    let (input, crew, mut names) = two_trains();
    names[1] = assignment(2, 1, 2);
    assert!(matches!(
        MovementReplay::with_named_crews(
            input,
            ReplayOptions::default(),
            guards(crew),
            names,
        ),
        Err(MovementError::CrewProposal {
            train,
            member: Some((Role::Engineer, employee)),
            reason: RosterRefusal::Reserved { by, until, .. },
        }) if train == key(2, 2)
            && employee == key(8, 1)
            && by.id == AssignmentId::new(1)
            && until == Tick::new(40)
    ));
    eprintln!("overlapping named jobs refuse despite an unreserved complete alternative crew");
}

#[test]
fn named_checkpoint_canonicalizes_input_order_and_restores_all_entries() {
    let (mut input, mut crew, mut names) = two_trains();
    let mut replay = MovementReplay::with_named_crews(
        input.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        names.clone(),
    )
    .unwrap();
    replay.run(4).unwrap();
    let checkpoint = replay.checkpoint();
    input.runs.reverse();
    input.resources.reverse();
    crew.calls.reverse();
    crew.employees.reverse();
    names.reverse();
    let mut restored = MovementReplay::restore_with_named_crews(
        input,
        ReplayOptions::default(),
        guards(crew),
        names,
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert_eq!(restored.crew_coverage()[0].engineer, key(8, 1));
    assert_eq!(restored.crew_coverage()[1].engineer, key(8, 3));
    assert_eq!(replay.run(100).unwrap(), restored.run(100).unwrap());
    assert_eq!(replay.checkpoint().bytes(), restored.checkpoint().bytes());
    eprintln!("reordered named crew inputs restore identical physical continuation");
}

#[test]
fn named_checkpoint_binds_employee_choices_and_selection_mode() {
    let crew = with_spare_pair();
    let mut replay = MovementReplay::with_named_crews(
        single(),
        ReplayOptions::default(),
        guards(crew.clone()),
        vec![assignment(1, 1, 2)],
    )
    .unwrap();
    replay.run(2).unwrap();
    let checkpoint = replay.checkpoint();
    // Both complete pairs pass the roster. Only the issued choices may resume.
    assert!(
        MovementReplay::restore_with_named_crews(
            single(),
            ReplayOptions::default(),
            guards(crew.clone()),
            vec![assignment(1, 3, 4)],
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err()
    );
    assert!(
        MovementReplay::restore_with_guards(
            single(),
            ReplayOptions::default(),
            guards(crew),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err()
    );
    eprintln!("checkpoint rejects a different eligible pair and unnamed-policy substitution");
}

//! Crew authorization follows actual operation, including across checkpoint
//! continuation and an independently supplied entry roster.
use super::{guards, plan, single};
use crate::key;
use frr_core::key::RailroadId;
use frr_crew::roster::{Role, RosterRefusal};
use frr_kernel::movement::{
    CrewMovementPlan, MovementError, MovementReplay, MovementScript, ReplayOptions,
    TrainCrewAssignment,
};

fn tenant() -> (MovementScript, CrewMovementPlan, TrainCrewAssignment) {
    let mut script = single();
    script.runs[0].railroad = RailroadId::new_checked(2);
    let mut crew = plan();
    crew.calls[0].job.operating_carrier = script.runs[0].railroad;
    let later_pair = crew
        .employees
        .iter()
        .enumerate()
        .map(|(index, original)| {
            let mut employee = original.clone();
            employee.id = key(8, index as u64 + 3);
            employee.history.employee = employee.id;
            employee.board_rank = 10;
            employee.operating_carriers = vec![RailroadId::new_checked(2)];
            employee
        })
        .collect::<Vec<_>>();
    crew.employees.extend(later_pair);
    let assignment = TrainCrewAssignment {
        train: script.runs[0].train,
        assignment: crew.calls[0].job.id,
        engineer: key(8, 3),
        conductor: key(8, 4),
    };
    (script, crew, assignment)
}

#[test]
fn physical_operator_selects_its_authorized_board_and_rejects_wrong_named_members() {
    let (script, crew, assignment) = tenant();
    let mut replay = MovementReplay::with_guards(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
    )
    .unwrap();
    let selected = &replay.crew_coverage()[0];
    assert_eq!(selected.operating_carrier, RailroadId::new_checked(2));
    assert_eq!(
        (selected.engineer, selected.conductor),
        (key(8, 3), key(8, 4)),
        "earlier-ranked owner employees cannot crew the tenant-operated train"
    );
    replay.run(100).unwrap();
    assert!(
        replay
            .usage()
            .all(|(_, row)| row.railroad == RailroadId::new_checked(2))
    );

    let mut wrong_names = assignment;
    wrong_names.engineer = key(8, 1);
    wrong_names.conductor = key(8, 2);
    assert!(matches!(MovementReplay::with_named_crews(
        script.clone(), ReplayOptions::default(), guards(crew.clone()), vec![wrong_names],
    ), Err(MovementError::CrewProposal {
        member: Some((Role::Engineer, employee)),
        reason: RosterRefusal::OperatingCarrier { carrier, .. }, ..
    }) if employee == key(8, 1) && carrier == RailroadId::new_checked(2)));
    let mut wrong_job = crew;
    wrong_job.calls[0].job.operating_carrier = RailroadId::new_checked(1);
    assert!(matches!(
        MovementReplay::with_guards(script, ReplayOptions::default(), guards(wrong_job),),
        Err(MovementError::Script(
            "crew operating carrier differs from physical run"
        ))
    ));
    eprintln!(
        "the physical operator controls both first-out selection and exact named crew admission"
    );
}

#[test]
fn changed_actual_operator_authorization_refuses_without_substitution_or_partial_commit() {
    let (script, mut crew, assignment) = tenant();
    let mut truth = crew.employees.clone();
    truth[2].operating_carriers = vec![RailroadId::new_checked(1)];
    // A newly authorized spare exists in truth. The issued engineer is still
    // employee 3; the evaluator may not replace that employee with employee 1.
    truth[0].operating_carriers.push(RailroadId::new_checked(2));
    crew.actual_employees = Some(truth);
    let mut replay = MovementReplay::with_named_crews(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        vec![assignment],
    )
    .unwrap();
    let checkpoint = replay.checkpoint();
    let before = replay.report();
    for _ in 0..2 {
        assert!(matches!(replay.step(), Err(MovementError::CrewEntry {
            member: Some((Role::Engineer, employee)),
            reason: RosterRefusal::OperatingCarrier { carrier, .. }, ..
        }) if employee == key(8, 3) && carrier == RailroadId::new_checked(2)));
        assert_eq!(replay.checkpoint(), checkpoint);
        assert_eq!(replay.report(), before);
        assert_eq!(replay.observations().len(), 0);
        assert_eq!(replay.usage().len(), 0);
    }
    let mut restored = MovementReplay::restore_with_named_crews(
        script,
        ReplayOptions::default(),
        guards(crew),
        vec![assignment],
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert!(matches!(
        restored.step(),
        Err(MovementError::CrewEntry {
            reason: RosterRefusal::OperatingCarrier { .. },
            ..
        })
    ));
    assert_eq!(restored.checkpoint(), checkpoint);
    eprintln!(
        "entry rechecks the issued engineer's actual operator authorization atomically, including after restore"
    );
}

#[test]
fn operator_and_authorization_inputs_remain_bound_across_every_physical_prefix() {
    let (script, mut crew, assignment) = tenant();
    // Both operators can use the selected employees; changing operator below
    // remains independently admissible and must fail specifically at restore.
    for employee in &mut crew.employees[2..] {
        employee.operating_carriers.push(RailroadId::new_checked(1));
    }
    crew.actual_employees = Some(crew.employees.clone());
    let mut full = MovementReplay::with_named_crews(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        vec![assignment],
    )
    .unwrap();
    full.run(100).unwrap();
    let mut prefix = MovementReplay::with_named_crews(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        vec![assignment],
    )
    .unwrap();
    for count in 0..=full.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_named_crews(
            script.clone(),
            ReplayOptions::default(),
            guards(crew.clone()),
            vec![assignment],
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(restored.checkpoint(), checkpoint);
        assert_eq!(
            restored.crew_coverage()[0].operating_carrier,
            RailroadId::new_checked(2)
        );
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            full.checkpoint(),
            "operator-bound prefix {count}"
        );
        prefix.step().unwrap();
    }
    let checkpoint = full.checkpoint();
    for actual in [false, true] {
        let mut changed = crew.clone();
        let staff = if actual {
            changed.actual_employees.as_mut().unwrap()
        } else {
            &mut changed.employees
        };
        staff[0].operating_carriers.push(RailroadId::new_checked(3));
        assert!(
            MovementReplay::restore_with_named_crews(
                script.clone(),
                ReplayOptions::default(),
                guards(changed),
                vec![assignment],
                checkpoint.bytes(),
                checkpoint.digest(),
            )
            .is_err(),
            "changed unused operator authorization resumed an old physical prefix"
        );
    }
    let mut changed_script = script;
    changed_script.runs[0].railroad = RailroadId::new_checked(1);
    crew.calls[0].job.operating_carrier = RailroadId::new_checked(1);
    // Prove the new operation is valid on its own, before rejecting a resume
    // that would rewrite the old tenant-operated physical history.
    MovementReplay::with_named_crews(
        changed_script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        vec![assignment],
    )
    .unwrap();
    assert!(
        MovementReplay::restore_with_named_crews(
            changed_script,
            ReplayOptions::default(),
            guards(crew),
            vec![assignment],
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err()
    );
    eprintln!(
        "operator, selected crew and both authorization rosters are pinned through every replay prefix"
    );
}

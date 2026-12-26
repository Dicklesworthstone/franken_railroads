use super::{guards, plan, single};
use crate::key;
use frr_core::{
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::hos::synthetic::{ActivityKind, ActivityRecord};
use frr_kernel::{
    Phase,
    movement::{
        CrewMovementPlan, CrewRelief, MovementError, MovementReplay, MovementScript, MovementStage,
        ReplayOptions, TrainCrewAssignment,
    },
};
use frr_net_schema::AnchorId;

fn record(from: i64, to: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    }
}

pub(super) fn relief() -> (
    MovementScript,
    CrewMovementPlan,
    Vec<CrewRelief>,
    Vec<TrainCrewAssignment>,
) {
    let mut script = single();
    script.runs[0].steps[0].clear = Tick::new(35);
    script.runs[0].steps[1].enter = Tick::new(30);
    script.runs[0].steps[1].exit = Tick::new(50);
    script.runs[0].steps[1].clear = Tick::new(55);
    let mut crew = plan();
    crew.terminals.insert(AnchorId::new(2), 2);
    crew.calls[0].job.destination = 2;
    crew.calls[0].job.duty.suffix = vec![
        record(-10, 0, ActivityKind::OtherMandatoryService),
        record(0, 10, ActivityKind::Operating),
        record(10, 15, ActivityKind::Securement),
        record(15, 20, ActivityKind::AdministrativeHandover),
    ];
    let mut incoming = crew.calls[0].clone();
    incoming.job.id.id = AssignmentId::new(2);
    incoming.job.origin = 2;
    incoming.job.destination = 3;
    incoming.job.call_at = Tick::new(12);
    incoming.job.duty.suffix = vec![
        record(12, 20, ActivityKind::OtherMandatoryService),
        record(20, 55, ActivityKind::Operating),
        record(55, 58, ActivityKind::Securement),
        record(58, 60, ActivityKind::AdministrativeHandover),
    ];
    for mut employee in crew.employees.clone() {
        employee.id = key(8, employee.id.serial() + 2);
        employee.history.employee = employee.id;
        employee.terminal = 2;
        employee.rest_windows = vec![TickInterval::new(Tick::new(-10), Tick::new(12)).unwrap()];
        crew.employees.push(employee);
    }
    crew.calls.push(incoming);
    let change = CrewRelief {
        train: script.runs[0].train,
        after_step: 0,
        outgoing: crew.calls[0].job.id,
        incoming: crew.calls[1].job.id,
        at: Tick::new(20),
    };
    let names = crew
        .calls
        .iter()
        .enumerate()
        .map(|(i, call)| TrainCrewAssignment {
            train: call.train,
            assignment: call.job.id,
            engineer: key(8, 1 + 2 * i as u64),
            conductor: key(8, 2 + 2 * i as u64),
        })
        .collect();
    (script, crew, vec![change], names)
}

fn replay() -> MovementReplay {
    let (script, crew, changes, names) = relief();
    MovementReplay::with_crew_reliefs(
        script,
        ReplayOptions::default(),
        guards(crew),
        changes,
        Some(names),
    )
    .unwrap()
}

#[test]
fn handover_releases_outgoing_and_starts_incoming_atomically_on_the_occupied_train() {
    let mut replay = replay();
    replay.run_until(Tick::new(19), 100).unwrap();
    let before_roster = replay.roster().encode();
    let before_power = replay.power_state().unwrap();
    let before_usage: Vec<_> = replay.usage().collect();
    let before_movement: Vec<_> = replay.observations().collect();
    assert!(replay.crew_reliefs().unwrap().is_empty());
    let journals = replay.crew_duty_journals().unwrap().unwrap();
    assert_eq!(journals.len(), 4);
    assert!(journals.iter().all(|row| row.released_by.is_none()));
    let committed = replay.step().unwrap().unwrap();
    assert_eq!(committed.t, Tick::new(20));
    assert_eq!(committed.phase, Phase::Crew);
    assert_eq!(
        replay.roster().encode(),
        before_roster,
        "relief cannot replace cars or train identity"
    );
    assert_eq!(replay.power_state().unwrap(), before_power);
    assert_eq!(
        replay.usage().collect::<Vec<_>>(),
        before_usage,
        "handover does not move any equipment"
    );
    assert_eq!(replay.observations().collect::<Vec<_>>(), before_movement);
    assert!(
        !replay
            .observations()
            .any(|(_, row)| row.stage == MovementStage::RearClear),
        "approach track remains occupied at handover"
    );
    let events = replay.crew_reliefs().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].anchor, AnchorId::new(2));
    assert_eq!(events[0].train, key(2, 1));
    assert_eq!(events[0].committed_by, committed);
    for row in replay.crew_duty_journals().unwrap().unwrap() {
        if row.assignment.id.get() == 1 {
            assert_eq!(row.released_by, Some(committed));
            assert!(row.open.is_none());
            assert_eq!(row.closed.last().unwrap().closed_by, committed);
        } else {
            assert!(row.released_by.is_none());
            let open = row.open.unwrap();
            assert_eq!(open.opened_by, committed);
            assert_eq!(open.activity, ActivityKind::Operating);
        }
    }
    replay.run_until(Tick::new(30), 100).unwrap();
    assert!(
        replay
            .observations()
            .any(|(key, row)| key.t == Tick::new(30)
                && row.step == 1
                && row.stage == MovementStage::Enter)
    );
    assert!(
        !replay
            .observations()
            .any(|(_, row)| row.stage == MovementStage::RearClear)
    );
    replay.run(100).unwrap();
    assert_eq!(
        replay.arrivals().count(),
        2,
        "the same two cars reach their final destination once"
    );
    assert!(
        replay
            .audit_crew_duties(Tick::new(60))
            .unwrap()
            .iter()
            .all(|audit| !audit.report.has_violation())
    );
    eprintln!(
        "complete crew changes atomically while approach is occupied; train, cars, power and physical usage remain unchanged until actual movement"
    );
}

#[test]
fn relief_executes_a_journey_that_exceeds_one_whole_run_duty_budget() {
    let (script, _, _, _) = relief();
    let mut whole = plan();
    whole.calls[0].job.duty.suffix = vec![
        record(-10, 0, ActivityKind::OtherMandatoryService),
        record(0, 55, ActivityKind::Operating),
        record(55, 58, ActivityKind::Securement),
        record(58, 60, ActivityKind::AdministrativeHandover),
    ];
    assert!(matches!(
        MovementReplay::with_crew_duties(script, ReplayOptions::default(), guards(whole)),
        Err(MovementError::CrewHold { .. })
    ));
    let mut replay = replay();
    replay.run(100).unwrap();
    assert!(
        replay
            .crew_duty_journals()
            .unwrap()
            .unwrap()
            .iter()
            .all(|row| row.released_by.is_some())
    );
    eprintln!(
        "seventy milliseconds of whole-run duty exceed the sixty-millisecond cap, while both factual relieved duties remain legal"
    );
}

#[test]
fn unavailable_incoming_pair_cannot_release_the_outgoing_crew_or_take_its_train() {
    let (script, mut crew, changes, names) = relief();
    let mut actual = crew.employees.clone();
    actual[2]
        .mark_off
        .push(TickInterval::new(Tick::new(20), Tick::new(21)).unwrap());
    crew.actual_employees = Some(actual);
    let mut replay = MovementReplay::with_crew_reliefs(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        changes.clone(),
        Some(names.clone()),
    )
    .unwrap();
    replay.run_until(Tick::new(19), 100).unwrap();
    let checkpoint = replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(
            replay.checkpoint(),
            checkpoint,
            "failed relief must be wholly atomic"
        );
        assert!(replay.crew_reliefs().unwrap().is_empty());
        assert!(
            replay
                .crew_duty_journals()
                .unwrap()
                .unwrap()
                .iter()
                .all(|row| row.released_by.is_none())
        );
    }
    let mut restored = MovementReplay::restore_with_crew_reliefs(
        script,
        ReplayOptions::default(),
        guards(crew),
        changes,
        Some(names),
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert!(matches!(
        restored.step(),
        Err(MovementError::CrewEntry { .. })
    ));
    assert_eq!(restored.checkpoint(), checkpoint);
    eprintln!(
        "actual incoming mark-off preserves both waiting journals and the occupied train in fresh and resumed execution"
    );
}

#[test]
fn relief_rejects_an_unreachable_pair_incomplete_chain_or_handover_outside_the_dwell() {
    for at in [10, 30] {
        let (script, crew, mut changes, names) = relief();
        changes[0].at = Tick::new(at);
        assert!(
            MovementReplay::with_crew_reliefs(
                script,
                ReplayOptions::default(),
                guards(crew),
                changes,
                Some(names)
            )
            .is_err(),
            "handover at {at} cannot race arrival or departure"
        );
    }
    let (script, mut crew, changes, names) = relief();
    crew.employees[2].terminal = 1;
    assert!(matches!(
        MovementReplay::with_crew_reliefs(
            script,
            ReplayOptions::default(),
            guards(crew),
            changes,
            Some(names)
        ),
        Err(MovementError::CrewProposal { .. })
    ));
    let (script, crew, mut changes, names) = relief();
    changes[0].incoming = AssignmentRef {
        id: AssignmentId::new(99),
        version: 1,
    };
    assert!(
        MovementReplay::with_crew_reliefs(
            script,
            ReplayOptions::default(),
            guards(crew),
            changes,
            Some(names)
        )
        .is_err()
    );
    eprintln!(
        "relief cannot invent travel to its stop, omit a named assignment, or happen outside the actual stationary window"
    );
}

#[test]
fn every_relief_prefix_restores_exact_journals_handover_and_physical_events() {
    let (script, crew, changes, names) = relief();
    let mut full = replay();
    full.run(100).unwrap();
    let mut prefix = replay();
    for count in 0..=full.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_crew_reliefs(
            script.clone(),
            ReplayOptions::default(),
            guards(crew.clone()),
            changes.clone(),
            Some(names.clone()),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(
            restored.crew_reliefs().unwrap(),
            prefix.crew_reliefs().unwrap(),
            "handover prefix {count}"
        );
        assert_eq!(
            restored.crew_duty_journals().unwrap(),
            prefix.crew_duty_journals().unwrap(),
            "duty prefix {count}"
        );
        restored.run(100).unwrap();
        assert_eq!(
            restored.checkpoint(),
            full.checkpoint(),
            "relief continuation at prefix {count}"
        );
        let mut different = crew.clone();
        different.regimes[0].max_tour_duty_ms += 1;
        assert!(
            MovementReplay::restore_with_crew_reliefs(
                script.clone(),
                ReplayOptions::default(),
                guards(different),
                changes.clone(),
                Some(names.clone()),
                checkpoint.bytes(),
                checkpoint.digest()
            )
            .is_err(),
            "the handover's checked rule basis is checkpoint identity"
        );
        prefix.step().unwrap();
    }
    eprintln!(
        "every prefix before, during and after handover restores the exact named crews, occupancy, duties and continuation"
    );
}

use super::{guards, relief::relief};
use crate::key;
use frr_core::time::{Tick, TickInterval};
use frr_crew::hos::synthetic::{ActivityKind, ActivityRecord};
use frr_kernel::{
    Phase,
    movement::{
        CrewDutyProgram, CrewMovementPlan, CrewTransport, MovementError, MovementReplay,
        MovementScript, ReplayGuards, ReplayOptions, TrainCrewAssignment,
    },
};

fn fixture() -> (
    MovementScript,
    CrewMovementPlan,
    CrewDutyProgram,
    Vec<TrainCrewAssignment>,
) {
    let (script, mut crew, reliefs, names) = relief();
    let incoming = &mut crew.calls[1].job;
    incoming.origin = 4;
    incoming.call_at = Tick::new(2);
    incoming.duty.suffix.insert(
        0,
        ActivityRecord {
            from: Tick::new(2),
            to: Tick::new(12),
            activity: ActivityKind::DeadheadToAssignment,
        },
    );
    let transport = CrewTransport {
        train: script.runs[0].train,
        assignment: incoming.id,
        origin: 4,
        destination: 2,
        depart: Tick::new(2),
        arrive: Tick::new(12),
    };
    for employee in &mut crew.employees[2..] {
        employee.terminal = 4;
    }
    (
        script,
        crew,
        CrewDutyProgram {
            reliefs,
            transports: vec![transport],
            release_transports: Vec::new(),
        },
        names,
    )
}

fn replay() -> MovementReplay {
    let (script, crew, program, names) = fixture();
    MovementReplay::with_crew_program(
        script,
        ReplayOptions::default(),
        guards(crew),
        program,
        Some(names),
    )
    .unwrap()
}

#[test]
fn incoming_crew_travels_on_actual_duty_before_taking_over_the_same_occupied_train() {
    let mut replay = replay();
    replay.run_until(Tick::new(1), 100).unwrap();
    assert!(replay.crew_transports().unwrap().is_empty());
    let physical_before = replay.roster().encode();
    let movement_before: Vec<_> = replay.observations().collect();
    let usage_before: Vec<_> = replay.usage().collect();
    let departure = replay.step().unwrap().unwrap();
    assert_eq!(departure.t, Tick::new(2));
    assert_eq!(departure.phase, Phase::Crew);
    let travel = replay.crew_transports().unwrap();
    assert_eq!(travel.len(), 1);
    assert_eq!(travel[0].departed_by, departure);
    assert_eq!(travel[0].arrived_by, None);
    assert_eq!((travel[0].origin, travel[0].destination), (4, 2));
    assert_eq!(
        (travel[0].engineer, travel[0].conductor),
        (key(8, 3), key(8, 4))
    );
    assert_eq!(replay.roster().encode(), physical_before);
    assert_eq!(replay.observations().collect::<Vec<_>>(), movement_before);
    assert_eq!(replay.usage().collect::<Vec<_>>(), usage_before);
    for journal in replay.crew_duty_journals().unwrap().unwrap() {
        if journal.assignment.id.get() == 2 {
            assert_eq!(journal.report_terminal, 4);
            assert_eq!(journal.reported_by, departure);
            assert!(journal.closed.is_empty());
            let open = journal.open.unwrap();
            assert_eq!(open.activity, ActivityKind::DeadheadToAssignment);
            assert_eq!(open.from, Tick::new(2));
            assert!(journal.released_by.is_none());
        }
    }
    replay.run_until(Tick::new(11), 100).unwrap();
    assert_eq!(replay.crew_transports().unwrap()[0].arrived_by, None);
    let arrival = replay.step().unwrap().unwrap();
    assert_eq!(arrival.t, Tick::new(12));
    assert_eq!(
        replay.crew_transports().unwrap()[0].arrived_by,
        Some(arrival)
    );
    for journal in replay.crew_duty_journals().unwrap().unwrap() {
        if journal.assignment.id.get() == 2 {
            assert_eq!(journal.closed.len(), 1);
            let deadhead = &journal.closed[0];
            assert_eq!(deadhead.record.activity, ActivityKind::DeadheadToAssignment);
            assert_eq!(
                (deadhead.record.from, deadhead.record.to),
                (Tick::new(2), Tick::new(12))
            );
            assert_eq!(
                (deadhead.opened_by, deadhead.closed_by),
                (departure, arrival)
            );
            assert_eq!(
                journal.open.unwrap().activity,
                ActivityKind::OtherMandatoryService
            );
        }
    }
    replay.run_until(Tick::new(20), 100).unwrap();
    assert_eq!(replay.crew_reliefs().unwrap().len(), 1);
    replay.run(100).unwrap();
    assert_eq!(replay.arrivals().count(), 2);
    assert!(
        replay
            .audit_crew_duties(Tick::new(60))
            .unwrap()
            .iter()
            .all(|row| !row.report.has_violation())
    );

    let (script, crew, reliefs, names) = relief();
    let mut stationed = MovementReplay::with_crew_reliefs(
        script,
        ReplayOptions::default(),
        guards(crew),
        reliefs,
        Some(names),
    )
    .unwrap();
    stationed.run(100).unwrap();
    assert_eq!(replay.roster().encode(), stationed.roster().encode());
    assert_eq!(
        replay.observations().collect::<Vec<_>>(),
        stationed.observations().collect::<Vec<_>>()
    );
    assert_eq!(
        replay.usage().collect::<Vec<_>>(),
        stationed.usage().collect::<Vec<_>>()
    );
    assert_eq!(
        replay.power_state().unwrap(),
        stationed.power_state().unwrap()
    );
    eprintln!(
        "both incoming employees travel from their actual depot on duty, arrive before takeover, and leave the freight train, cars, power and track events unchanged"
    );
}

#[test]
fn transport_time_counts_against_the_complete_incoming_duty_budget() {
    let (script, mut crew, mut program, names) = fixture();
    // Preparation through final release consumes 48 ms, so twelve additional
    // milliseconds are admissible and thirteen are not under this 60 ms cap.
    program.transports[0].depart = Tick::new(-1);
    crew.calls[1].job.call_at = Tick::new(-1);
    crew.calls[1].job.duty.suffix[0].from = Tick::new(-1);
    assert!(matches!(
        MovementReplay::with_crew_program(
            script.clone(),
            ReplayOptions::default(),
            guards(crew.clone()),
            program.clone(),
            Some(names.clone())
        ),
        Err(MovementError::CrewProposal { .. })
    ));
    program.transports[0].depart = Tick::new(0);
    crew.calls[1].job.call_at = Tick::new(0);
    crew.calls[1].job.duty.suffix[0].from = Tick::new(0);
    let mut exact = MovementReplay::with_crew_program(
        script,
        ReplayOptions::default(),
        guards(crew),
        program,
        Some(names),
    )
    .unwrap();
    exact.run(100).unwrap();
    assert!(
        exact
            .audit_crew_duties(Tick::new(60))
            .unwrap()
            .iter()
            .all(|row| !row.report.has_violation())
    );
    eprintln!(
        "actual incoming deadhead is mandatory duty: exact full-tour cap passes, one additional millisecond is refused before execution"
    );
}

#[test]
fn unavailable_named_pair_cannot_start_transport_or_substitute_an_available_spare() {
    let (script, mut crew, program, names) = fixture();
    let mut actual = crew.employees.clone();
    actual[2]
        .mark_off
        .push(TickInterval::new(Tick::new(2), Tick::new(3)).unwrap());
    for employee in &crew.employees[2..] {
        let mut spare = employee.clone();
        spare.id = key(8, spare.id.serial() + 2);
        spare.history.employee = spare.id;
        actual.push(spare);
    }
    crew.actual_employees = Some(actual);
    let mut replay = MovementReplay::with_crew_program(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        program.clone(),
        Some(names.clone()),
    )
    .unwrap();
    replay.run_until(Tick::new(1), 100).unwrap();
    let checkpoint = replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(replay.checkpoint(), checkpoint);
        assert!(replay.crew_transports().unwrap().is_empty());
        assert_eq!(replay.crew_duty_journals().unwrap().unwrap().len(), 2);
    }
    let mut restored = MovementReplay::restore_with_crew_program(
        script,
        ReplayOptions::default(),
        guards(crew),
        program,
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
        "actual mark-off rejects the complete named crew before deadhead or any journal opens; truth-only spares never replace it, including after restore"
    );
}

#[test]
fn transport_cannot_invent_its_origin_destination_or_contiguous_positive_duty() {
    for mutation in 0..8 {
        let (script, mut crew, mut program, names) = fixture();
        match mutation {
            0 => program.transports[0].origin = 2,
            1 => program.transports[0].destination = 3,
            2 => program.transports[0].depart = Tick::new(12),
            3 => program.transports[0].arrive = Tick::new(20),
            4 => crew.calls[1].job.duty.suffix[0].activity = ActivityKind::Rest,
            5 => crew.calls[1].job.duty.suffix[1].from = Tick::new(13),
            6 => program.transports.push(program.transports[0]),
            7 => program.transports[0].assignment = crew.calls[0].job.id,
            _ => unreachable!(),
        }
        assert!(
            MovementReplay::with_crew_program(
                script,
                ReplayOptions::default(),
                guards(crew),
                program,
                Some(names)
            )
            .is_err(),
            "invalid transport mutant {mutation} must not be admitted"
        );
    }
    let (script, mut crew, program, names) = fixture();
    crew.employees[2].terminal = 2;
    assert!(matches!(
        MovementReplay::with_crew_program(
            script.clone(),
            ReplayOptions::default(),
            guards(crew),
            program.clone(),
            Some(names)
        ),
        Err(MovementError::CrewProposal { .. })
    ));
    assert!(
        MovementReplay::with_crew_program(
            script,
            ReplayOptions::default(),
            ReplayGuards::default(),
            program,
            None
        )
        .is_err(),
        "explicit transport cannot run without its crew facts"
    );
    eprintln!(
        "explicit transport binds depot location, relief anchor, positive travel, full duty and one incoming assignment; no teleportation or rest substitution is admitted"
    );
}

#[test]
fn every_transport_prefix_restores_exact_departure_arrival_journals_and_handover() {
    let (script, crew, program, names) = fixture();
    let mut full = replay();
    full.run(100).unwrap();
    let mut prefix = replay();
    for count in 0..=full.report().events {
        let checkpoint = prefix.checkpoint();
        let mut restored = MovementReplay::restore_with_crew_program(
            script.clone(),
            ReplayOptions::default(),
            guards(crew.clone()),
            program.clone(),
            Some(names.clone()),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(
            restored.crew_transports().unwrap(),
            prefix.crew_transports().unwrap(),
            "transport prefix {count}"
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
            "transport continuation {count}"
        );
        let mut changed = program.clone();
        let mut changed_crew = crew.clone();
        changed.transports[0].depart = Tick::new(1);
        changed_crew.calls[1].job.call_at = Tick::new(1);
        changed_crew.calls[1].job.duty.suffix[0].from = Tick::new(1);
        assert!(
            MovementReplay::restore_with_crew_program(
                script.clone(),
                ReplayOptions::default(),
                guards(changed_crew),
                changed,
                Some(names.clone()),
                checkpoint.bytes(),
                checkpoint.digest()
            )
            .is_err(),
            "different transport assumptions cannot restore prefix {count}"
        );
        prefix.step().unwrap();
    }
    eprintln!(
        "every departure, road travel, arrival, preparation and handover prefix restores exactly; different travel inputs cannot reuse a checkpoint"
    );
}

#[test]
fn empty_transport_program_preserves_existing_relief_checkpoint_identity() {
    let (script, crew, reliefs, names) = relief();
    let mut old = MovementReplay::with_crew_reliefs(
        script.clone(),
        ReplayOptions::default(),
        guards(crew.clone()),
        reliefs.clone(),
        Some(names.clone()),
    )
    .unwrap();
    let mut program = MovementReplay::with_crew_program(
        script,
        ReplayOptions::default(),
        guards(crew),
        CrewDutyProgram {
            reliefs,
            transports: Vec::new(),
            release_transports: Vec::new(),
        },
        Some(names),
    )
    .unwrap();
    old.run(100).unwrap();
    program.run(100).unwrap();
    assert_eq!(old.checkpoint(), program.checkpoint());
    assert!(program.crew_transports().unwrap().is_empty());
    eprintln!(
        "empty transport programs retain existing relief execution and canonical snapshot bytes"
    );
}

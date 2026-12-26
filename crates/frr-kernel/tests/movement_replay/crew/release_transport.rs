use super::{guards, plan, relief::relief, single};
use crate::{key, script};
use frr_core::{
    service::AssignmentId,
    time::{Tick, TickInterval},
};
use frr_crew::hos::synthetic::{ActivityKind, ActivityRecord};
use frr_kernel::{
    Phase,
    movement::{
        CrewDutyJournal, CrewDutyProgram, CrewMovementPlan, CrewReleaseTransport, CrewTransport,
        MovementError, MovementReplay, MovementScript, MovementStage, ReplayGuards, ReplayOptions,
        RunStep, TrainCrewAssignment,
    },
};

struct Fixture {
    script: MovementScript,
    crew: CrewMovementPlan,
    program: CrewDutyProgram,
    names: Vec<TrainCrewAssignment>,
}

impl Fixture {
    fn build(&self) -> Result<MovementReplay, MovementError> {
        MovementReplay::with_crew_program(
            self.script.clone(),
            ReplayOptions::default(),
            guards(self.crew.clone()),
            self.program.clone(),
            Some(self.names.clone()),
        )
    }
}

fn record(from: i64, to: i64, activity: ActivityKind) -> ActivityRecord {
    ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    }
}

fn attach_transport(
    fixture: &mut Fixture,
    assignment: usize,
    origin: u32,
    destination: u32,
    depart: i64,
    arrive: i64,
) {
    let call = &mut fixture.crew.calls[assignment];
    let ready = call.job.duty.suffix.last().unwrap().to.get();
    if ready < depart {
        call.job
            .duty
            .suffix
            .push(record(ready, depart, ActivityKind::AwaitingTransport));
    }
    call.job
        .duty
        .suffix
        .push(record(depart, arrive, ActivityKind::DeadheadTowardRelease));
    call.job.destination = destination;
    fixture
        .program
        .release_transports
        .push(CrewReleaseTransport {
            train: call.train,
            assignment: call.job.id,
            origin,
            destination,
            depart: Tick::new(depart),
            arrive: Tick::new(arrive),
        });
}

fn relieved(wait: bool) -> Fixture {
    let (script, crew, reliefs, names) = relief();
    let mut fixture = Fixture {
        script,
        crew,
        program: CrewDutyProgram {
            reliefs,
            ..CrewDutyProgram::default()
        },
        names,
    };
    attach_transport(&mut fixture, 0, 2, 1, if wait { 25 } else { 20 }, 70);
    fixture
}

fn final_route(wait: bool) -> Fixture {
    let crew = plan();
    let names = vec![TrainCrewAssignment {
        train: crew.calls[0].train,
        assignment: crew.calls[0].job.id,
        engineer: key(8, 1),
        conductor: key(8, 2),
    }];
    let mut fixture = Fixture {
        script: single(),
        crew,
        program: CrewDutyProgram::default(),
        names,
    };
    attach_transport(&mut fixture, 0, 3, 1, if wait { 45 } else { 40 }, 90);
    fixture
}

fn journal(replay: &MovementReplay, assignment: u32, employee: u64) -> CrewDutyJournal {
    replay
        .crew_duty_journals()
        .unwrap()
        .unwrap()
        .into_iter()
        .find(|row| row.assignment.id.get() == assignment && row.employee == key(8, employee))
        .unwrap()
}

fn clean_audit(replay: &MovementReplay, through: i64) {
    for audit in replay.audit_crew_duties(Tick::new(through)).unwrap() {
        assert!(audit.report.start.is_ok(), "{audit:?}");
        assert!(audit.report.violations.is_empty(), "{audit:?}");
        assert!(audit.report.incomplete_history.is_empty(), "{audit:?}");
    }
}

#[test]
fn relieved_pair_waits_and_travels_while_its_train_continues_with_the_incoming_pair() {
    let fixture = relieved(true);
    let mut replay = fixture.build().unwrap();
    replay.run_until(Tick::new(19), 100).unwrap();
    assert!(replay.crew_release_transports().unwrap().is_empty());
    let physical = replay.roster().encode();
    let power = replay.power_state().unwrap();
    let observations: Vec<_> = replay.observations().collect();
    let usage: Vec<_> = replay.usage().collect();
    let handover = replay.step().unwrap().unwrap();
    assert_eq!(handover.t, Tick::new(20));
    assert_eq!(handover.phase, Phase::Crew);
    assert_eq!(replay.crew_reliefs().unwrap()[0].committed_by, handover);
    assert!(replay.crew_release_transports().unwrap().is_empty());
    assert_eq!(replay.roster().encode(), physical);
    assert_eq!(replay.power_state().unwrap(), power);
    assert_eq!(replay.observations().collect::<Vec<_>>(), observations);
    assert_eq!(replay.usage().collect::<Vec<_>>(), usage);
    for employee in [1, 2] {
        let outgoing = journal(&replay, 1, employee);
        assert_eq!(outgoing.release_terminal, 1);
        assert!(outgoing.released_by.is_none());
        assert_eq!(outgoing.closed.len(), 4);
        assert_eq!(outgoing.closed[3].closed_by, handover);
        let open = outgoing.open.unwrap();
        assert_eq!(open.activity, ActivityKind::AwaitingTransport);
        assert_eq!(open.opened_by, handover);
        assert_eq!(open.from, Tick::new(20));
    }
    for employee in [3, 4] {
        let incoming = journal(&replay, 2, employee);
        assert!(incoming.released_by.is_none());
        let open = incoming.open.unwrap();
        assert_eq!(open.activity, ActivityKind::Operating);
        assert_eq!(open.opened_by, handover);
    }

    replay.run_until(Tick::new(24), 100).unwrap();
    assert!(replay.crew_release_transports().unwrap().is_empty());
    let departure = replay.step().unwrap().unwrap();
    assert_eq!(departure.t, Tick::new(25));
    assert_eq!(departure.phase, Phase::Crew);
    let travel = replay.crew_release_transports().unwrap();
    assert_eq!(travel.len(), 1);
    assert_eq!(travel[0].departed_by, departure);
    assert_eq!(travel[0].arrived_by, None);
    assert_eq!((travel[0].origin, travel[0].destination), (2, 1));
    assert_eq!(
        (travel[0].engineer, travel[0].conductor),
        (key(8, 1), key(8, 2))
    );
    assert!(replay.crew_transports().unwrap().is_empty());
    assert_eq!(replay.roster().encode(), physical);
    assert_eq!(replay.observations().collect::<Vec<_>>(), observations);
    assert_eq!(replay.usage().collect::<Vec<_>>(), usage);
    for employee in [1, 2] {
        let outgoing = journal(&replay, 1, employee);
        assert_eq!(
            outgoing.closed[4].record,
            record(20, 25, ActivityKind::AwaitingTransport)
        );
        assert_eq!(outgoing.closed[4].closed_by, departure);
        let open = outgoing.open.unwrap();
        assert_eq!(open.activity, ActivityKind::DeadheadTowardRelease);
        assert_eq!(open.opened_by, departure);
    }

    replay.run_until(Tick::new(30), 100).unwrap();
    assert!(replay.observations().any(|(event, row)| {
        event.t == Tick::new(30)
            && row.train == key(2, 1)
            && row.step == 1
            && row.stage == MovementStage::Enter
    }));
    assert!(journal(&replay, 1, 1).released_by.is_none());
    replay.run_until(Tick::new(69), 100).unwrap();
    assert_eq!(replay.arrivals().count(), 2);
    assert_eq!(journal(&replay, 2, 3).released_by.unwrap().t, Tick::new(60));
    assert!(journal(&replay, 1, 1).released_by.is_none());
    assert!(
        replay.crew_release_transports().unwrap()[0]
            .arrived_by
            .is_none()
    );
    clean_audit(&replay, 69);

    let arrival = replay.step().unwrap().unwrap();
    assert_eq!(arrival.t, Tick::new(70));
    assert_eq!(arrival.phase, Phase::Crew);
    assert_eq!(
        replay.crew_release_transports().unwrap()[0].arrived_by,
        Some(arrival)
    );
    for employee in [1, 2] {
        let outgoing = journal(&replay, 1, employee);
        assert_eq!(outgoing.released_by, Some(arrival));
        assert!(outgoing.open.is_none());
        assert_eq!(outgoing.closed.len(), 6);
        assert_eq!(
            outgoing.closed[5].record,
            record(25, 70, ActivityKind::DeadheadTowardRelease)
        );
        assert_eq!(outgoing.closed[5].opened_by, departure);
        assert_eq!(outgoing.closed[5].closed_by, arrival);
        assert!(
            outgoing
                .closed
                .iter()
                .all(|row| row.record.activity != ActivityKind::Rest)
        );
    }
    clean_audit(&replay, 70);

    let (script, crew, reliefs, names) = relief();
    let mut control = MovementReplay::with_crew_reliefs(
        script,
        ReplayOptions::default(),
        guards(crew),
        reliefs,
        Some(names),
    )
    .unwrap();
    control.run(100).unwrap();
    assert_eq!(replay.roster().encode(), control.roster().encode());
    assert_eq!(
        replay.power_state().unwrap(),
        control.power_state().unwrap()
    );
    assert_eq!(
        replay.observations().collect::<Vec<_>>(),
        control.observations().collect::<Vec<_>>()
    );
    assert_eq!(
        replay.usage().collect::<Vec<_>>(),
        control.usage().collect::<Vec<_>>()
    );
    eprintln!(
        "handover transfers control at 20, outgoing employees wait then travel until 70, incoming crew moves the conserved train and releases at 60; limbo is neither duty nor rest"
    );
}

#[test]
fn an_immediate_departure_is_part_of_the_same_handover_transaction() {
    let mut replay = relieved(false).build().unwrap();
    replay.run_until(Tick::new(19), 100).unwrap();
    let before = replay.report().events;
    let handover = replay.step().unwrap().unwrap();
    assert_eq!(handover.t, Tick::new(20));
    assert_eq!(replay.report().events, before + 1);
    assert_eq!(replay.crew_reliefs().unwrap()[0].committed_by, handover);
    assert_eq!(
        replay.crew_release_transports().unwrap()[0].departed_by,
        handover
    );
    for employee in [1, 2] {
        let outgoing = journal(&replay, 1, employee);
        assert!(outgoing.released_by.is_none());
        assert_eq!(outgoing.closed.len(), 4);
        let open = outgoing.open.unwrap();
        assert_eq!(open.activity, ActivityKind::DeadheadTowardRelease);
        assert_eq!(open.opened_by, handover);
    }
    replay.run(100).unwrap();
    for employee in [1, 2] {
        let outgoing = journal(&replay, 1, employee);
        assert_eq!(outgoing.closed.len(), 5);
        assert_eq!(
            outgoing.closed[4].record,
            record(20, 70, ActivityKind::DeadheadTowardRelease)
        );
        assert_eq!(outgoing.released_by.unwrap().t, Tick::new(70));
    }
    clean_audit(&replay, 70);
    eprintln!(
        "an immediate road departure shares the atomic handover key and creates no zero-length waiting interval or early release"
    );
}

#[test]
fn final_route_release_requires_actual_arrival_with_or_without_waiting() {
    for waiting in [false, true] {
        let fixture = final_route(waiting);
        let depart = fixture.program.release_transports[0].depart;
        let mut replay = fixture.build().unwrap();
        replay.run_until(Tick::new(39), 100).unwrap();
        assert_eq!(replay.arrivals().count(), 2);
        assert!(replay.crew_release_transports().unwrap().is_empty());
        let ready = replay.step().unwrap().unwrap();
        assert_eq!(ready.t, Tick::new(40));
        assert!(replay.crew_reliefs().unwrap().is_empty());
        for employee in [1, 2] {
            let row = journal(&replay, 1, employee);
            assert!(row.released_by.is_none());
            assert_eq!(row.release_terminal, 1);
            let expected = if waiting {
                ActivityKind::AwaitingTransport
            } else {
                ActivityKind::DeadheadTowardRelease
            };
            assert_eq!(row.open.unwrap().activity, expected);
        }
        replay.run_until(Tick::new(89), 100).unwrap();
        let travel = replay.crew_release_transports().unwrap();
        assert_eq!(travel.len(), 1);
        assert_eq!((travel[0].origin, travel[0].destination), (3, 1));
        assert_eq!(travel[0].departed_by.t, depart);
        assert!(travel[0].arrived_by.is_none());
        clean_audit(&replay, 89);
        let physical = replay.roster().encode();
        let observations: Vec<_> = replay.observations().collect();
        let usage: Vec<_> = replay.usage().collect();
        let arrival = replay.step().unwrap().unwrap();
        assert_eq!(arrival.t, Tick::new(90));
        assert_eq!(
            replay.crew_release_transports().unwrap()[0].arrived_by,
            Some(arrival)
        );
        for employee in [1, 2] {
            let row = journal(&replay, 1, employee);
            assert_eq!(row.released_by, Some(arrival));
            assert!(row.open.is_none());
            assert_eq!(row.closed.last().unwrap().closed_by, arrival);
        }
        assert_eq!(replay.roster().encode(), physical);
        assert_eq!(replay.observations().collect::<Vec<_>>(), observations);
        assert_eq!(replay.usage().collect::<Vec<_>>(), usage);
        clean_audit(&replay, 90);
        assert!(replay.step().unwrap().is_none());
    }
    eprintln!(
        "final-route securement and handover end at 40 but release waits for actual arrival 90, including direct departure and an explicit wait"
    );
}

#[test]
fn failed_handover_commits_neither_outgoing_transport_nor_release() {
    let mut fixture = relieved(false);
    let mut actual = fixture.crew.employees.clone();
    actual[2]
        .mark_off
        .push(TickInterval::new(Tick::new(20), Tick::new(21)).unwrap());
    fixture.crew.actual_employees = Some(actual);
    let mut replay = fixture.build().unwrap();
    replay.run_until(Tick::new(19), 100).unwrap();
    let checkpoint = replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(replay.checkpoint(), checkpoint);
        assert!(replay.crew_reliefs().unwrap().is_empty());
        assert!(replay.crew_release_transports().unwrap().is_empty());
        for employee in [1, 2] {
            let row = journal(&replay, 1, employee);
            assert!(row.released_by.is_none());
            assert_eq!(
                row.open.unwrap().activity,
                ActivityKind::AdministrativeHandover
            );
        }
    }
    let mut restored = MovementReplay::restore_with_crew_program(
        fixture.script,
        ReplayOptions::default(),
        guards(fixture.crew),
        fixture.program,
        Some(fixture.names),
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
        "incoming refusal leaves outgoing handover open and prevents both a same-tick road departure and final release, including after restore"
    );
}

#[test]
fn every_release_transport_prefix_restores_exactly_and_binds_the_journey() {
    for fixture in [relieved(true), relieved(false), final_route(true)] {
        let mut full = fixture.build().unwrap();
        full.run(100).unwrap();
        let mut prefix = fixture.build().unwrap();
        for completed in 0..=full.report().events {
            let checkpoint = prefix.checkpoint();
            let mut restored = MovementReplay::restore_with_crew_program(
                fixture.script.clone(),
                ReplayOptions::default(),
                guards(fixture.crew.clone()),
                fixture.program.clone(),
                Some(fixture.names.clone()),
                checkpoint.bytes(),
                checkpoint.digest(),
            )
            .unwrap();
            assert_eq!(restored.checkpoint(), checkpoint, "prefix {completed}");
            assert_eq!(
                restored.crew_release_transports().unwrap(),
                prefix.crew_release_transports().unwrap()
            );
            assert_eq!(
                restored.crew_duty_journals().unwrap(),
                prefix.crew_duty_journals().unwrap()
            );
            restored.run(100).unwrap();
            assert_eq!(
                restored.checkpoint(),
                full.checkpoint(),
                "continuation {completed}"
            );
            assert_eq!(restored.report(), full.report());
            assert_eq!(
                restored.crew_duty_audits().unwrap(),
                full.crew_duty_audits().unwrap()
            );
            let mut changed = fixture.program.clone();
            let mut crew = fixture.crew.clone();
            changed.release_transports[0].arrive =
                Tick::new(changed.release_transports[0].arrive.get() + 1);
            crew.calls[0].job.duty.suffix.last_mut().unwrap().to =
                changed.release_transports[0].arrive;
            assert!(
                MovementReplay::restore_with_crew_program(
                    fixture.script.clone(),
                    ReplayOptions::default(),
                    guards(crew),
                    changed,
                    Some(fixture.names.clone()),
                    checkpoint.bytes(),
                    checkpoint.digest(),
                )
                .is_err(),
                "different release travel cannot reuse prefix {completed}"
            );
            prefix.step().unwrap();
        }
    }
    eprintln!(
        "every waiting, immediate-departure and final-route prefix restores identical journals, travel events, audits and physical continuation; arrival assumptions are bound"
    );
}

#[test]
fn release_transport_rejects_wrong_endpoints_gaps_and_undeclared_limbo() {
    for mutation in 0..12 {
        let mut fixture = relieved(true);
        match mutation {
            0 => fixture.program.release_transports.clear(),
            1 => fixture.program.release_transports[0].origin = 3,
            2 => fixture.program.release_transports[0].destination = 3,
            3 => fixture.program.release_transports[0].depart = Tick::new(19),
            4 => fixture.program.release_transports[0].arrive = Tick::new(25),
            5 => fixture.crew.calls[0].job.duty.suffix[4].activity = ActivityKind::Rest,
            6 => fixture.crew.calls[0].job.duty.suffix[4].to = Tick::new(24),
            7 => {
                fixture.crew.calls[0].job.duty.suffix[5].activity =
                    ActivityKind::OtherMandatoryService;
            }
            8 => fixture
                .program
                .release_transports
                .push(fixture.program.release_transports[0]),
            9 => fixture.program.release_transports[0].assignment = fixture.crew.calls[1].job.id,
            10 => fixture.program.release_transports[0].train = key(2, 99),
            11 => fixture.crew.calls[0].job.duty.suffix[5].to = Tick::new(71),
            _ => unreachable!(),
        }
        assert!(
            fixture.build().is_err(),
            "release transport mutant {mutation} was admitted"
        );
    }
    let mut fixture = final_route(true);
    fixture.program.release_transports[0].origin = 2;
    assert!(
        fixture.build().is_err(),
        "final transport must start at the final physical anchor"
    );
    let fixture = relieved(true);
    assert!(
        MovementReplay::with_crew_program(
            fixture.script,
            ReplayOptions::default(),
            ReplayGuards::default(),
            fixture.program,
            None,
        )
        .is_err(),
        "release transport cannot manufacture missing crew facts"
    );
    eprintln!(
        "release journeys require matching assignments, physical endpoints, positive exact travel and contiguous limbo; undeclared travel and rest substitution are rejected"
    );
}

fn reused_pair(report: i64) -> Fixture {
    let mut script = script();
    script.runs[1].railroad = script.runs[0].railroad;
    let shift = report + 10;
    script.runs[1].steps = script.runs[0]
        .steps
        .iter()
        .map(|step| RunStep {
            unit: step.unit,
            from: step.from,
            to: step.to,
            enter: Tick::new(step.enter.get() + shift),
            exit: Tick::new(step.exit.get() + shift),
            clear: Tick::new(step.clear.get() + shift),
        })
        .collect();
    let mut crew = plan();
    for employee in &mut crew.employees {
        // The broad authored window deliberately includes road travel. It
        // cannot turn that committed activity into actual earned rest.
        employee.rest_windows = vec![TickInterval::new(Tick::new(40), Tick::new(200)).unwrap()];
    }
    let mut later = crew.calls[0].clone();
    later.train = script.runs[1].train;
    later.job.id.id = AssignmentId::new(2);
    later.job.call_at = Tick::new(report);
    for row in &mut later.job.duty.suffix {
        row.from = Tick::new(row.from.get() + shift);
        row.to = Tick::new(row.to.get() + shift);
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
    let mut fixture = Fixture {
        script,
        crew,
        program: CrewDutyProgram::default(),
        names,
    };
    attach_transport(&mut fixture, 0, 3, 1, 45, 70);
    fixture
}

#[test]
fn reused_pair_earns_rest_only_after_arrival_and_retains_actual_limbo_history() {
    for report in [69, 74] {
        assert!(
            matches!(
                reused_pair(report).build(),
                Err(MovementError::CrewProposal { .. })
            ),
            "call/report {report} must not borrow arrival 70 or count road travel as rest"
        );
    }
    let mut replay = reused_pair(75).build().unwrap();
    replay.run_until(Tick::new(69), 100).unwrap();
    assert_eq!(replay.crew_duty_journals().unwrap().unwrap().len(), 2);
    assert!(journal(&replay, 1, 1).released_by.is_none());
    replay.run_until(Tick::new(74), 100).unwrap();
    assert_eq!(replay.crew_duty_journals().unwrap().unwrap().len(), 2);
    for employee in [1, 2] {
        assert_eq!(
            journal(&replay, 1, employee).released_by.unwrap().t,
            Tick::new(70)
        );
    }
    replay.run_until(Tick::new(75), 100).unwrap();
    assert_eq!(replay.crew_duty_journals().unwrap().unwrap().len(), 4);
    for employee in [1, 2] {
        let prior = journal(&replay, 1, employee);
        let next = journal(&replay, 2, employee);
        assert_eq!(next.train, key(2, 2));
        assert_eq!(next.report_terminal, 1);
        assert_eq!(next.reported_by.t, Tick::new(75));
        assert_eq!(next.history.through, Tick::new(75));
        let mut expected = prior.history.records;
        expected.extend(prior.closed.iter().map(|row| row.record));
        expected.push(record(70, 75, ActivityKind::Rest));
        assert_eq!(next.history.records, expected);
        assert_eq!(
            next.history.records[4],
            record(40, 45, ActivityKind::AwaitingTransport)
        );
        assert_eq!(
            next.history.records[5],
            record(45, 70, ActivityKind::DeadheadTowardRelease)
        );
        assert!(next.closed.is_empty());
        assert_eq!(
            next.open.unwrap().activity,
            ActivityKind::OtherMandatoryService
        );
    }
    replay.run(100).unwrap();
    clean_audit(&replay, 125);
    eprintln!(
        "the original pair returns to terminal 1 at 70 and becomes callable after exactly five milliseconds of real rest; prior waiting/travel remain factual history"
    );
}

#[test]
fn incoming_and_release_transport_keep_distinct_actual_journeys() {
    let mut fixture = relieved(true);
    let incoming = &mut fixture.crew.calls[1].job;
    incoming.origin = 4;
    incoming.call_at = Tick::new(2);
    incoming
        .duty
        .suffix
        .insert(0, record(2, 12, ActivityKind::DeadheadToAssignment));
    fixture.program.transports.push(CrewTransport {
        train: fixture.script.runs[0].train,
        assignment: incoming.id,
        origin: 4,
        destination: 2,
        depart: Tick::new(2),
        arrive: Tick::new(12),
    });
    for employee in &mut fixture.crew.employees[2..] {
        employee.terminal = 4;
    }
    let mut replay = fixture.build().unwrap();
    replay.run_until(Tick::new(2), 100).unwrap();
    assert_eq!(replay.crew_transports().unwrap().len(), 1);
    assert!(replay.crew_release_transports().unwrap().is_empty());
    replay.run(100).unwrap();
    let incoming = replay.crew_transports().unwrap();
    let outgoing = replay.crew_release_transports().unwrap();
    assert_eq!(incoming.len(), 1);
    assert_eq!(outgoing.len(), 1);
    assert_eq!(incoming[0].assignment.id.get(), 2);
    assert_eq!(outgoing[0].assignment.id.get(), 1);
    assert_eq!((incoming[0].origin, incoming[0].destination), (4, 2));
    assert_eq!((outgoing[0].origin, outgoing[0].destination), (2, 1));
    assert_eq!(incoming[0].departed_by.t, Tick::new(2));
    assert_eq!(incoming[0].arrived_by.unwrap().t, Tick::new(12));
    assert_eq!(outgoing[0].departed_by.t, Tick::new(25));
    assert_eq!(outgoing[0].arrived_by.unwrap().t, Tick::new(70));
    assert_eq!(
        journal(&replay, 2, 3).closed[0].record,
        record(2, 12, ActivityKind::DeadheadToAssignment)
    );
    assert_eq!(
        journal(&replay, 1, 1).closed[5].record,
        record(25, 70, ActivityKind::DeadheadTowardRelease)
    );
    clean_audit(&replay, 70);
    eprintln!(
        "incoming deadhead from 4 to 2 and outgoing release travel from 2 to 1 retain separate assignments, employees, clocks, duty kinds and committed arrival facts"
    );
}

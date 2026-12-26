use super::{key, script};
use frr_core::{
    Digest,
    key::RailroadId,
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::{
    hos::synthetic::{
        ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime, StartKind,
    },
    roster::{Certification, CrewJob, Employee, Role, TerritoryQualification},
};
use frr_kernel::movement::{
    CrewDistrict, CrewMovementPlan, MovementError, MovementReplay, ReplayGuards, ReplayOptions,
    TrainCrewJob,
};
use frr_net_schema::AnchorId;

#[path = "crew/due.rs"]
mod due;
#[path = "crew/duties.rs"]
mod duties;
#[path = "crew/named.rs"]
mod named;
#[path = "crew/operators.rs"]
mod operators;
#[path = "crew/release_transport.rs"]
mod release_transport;
#[path = "crew/relief.rs"]
mod relief;
#[path = "crew/transport.rs"]
mod transport;

fn plan() -> CrewMovementPlan {
    let script = script();
    let scenario = Digest::hash(b"crew entry fixture");
    let valid = TickInterval::new(Tick::new(-100), Tick::new(200)).unwrap();
    let employees = [Role::Engineer, Role::Conductor]
        .into_iter()
        .enumerate()
        .map(|(i, role)| {
            let id = key(8, (i + 1) as u64);
            Employee {
                id,
                operating_carriers: vec![RailroadId::new_checked(1)],
                terminal: 1,
                board_rank: 0,
                certificates: vec![Certification {
                    role,
                    jurisdiction: 7,
                    valid,
                }],
                territories: vec![TerritoryQualification {
                    territory: 9,
                    valid,
                }],
                mark_off: vec![],
                rest_windows: vec![],
                history: DutyHistory {
                    employee: id,
                    basis: HistoryBasis::DeclaredRested { scenario },
                    from: Tick::new(-10),
                    through: Tick::new(-10),
                    records: vec![],
                },
            }
        })
        .collect();
    let record = |from, to, activity| ActivityRecord {
        from: Tick::new(from),
        to: Tick::new(to),
        activity,
    };
    let job = CrewJob {
        operating_carrier: RailroadId::new_checked(1),
        id: AssignmentRef {
            id: AssignmentId::new(1),
            version: 1,
        },
        origin: 1,
        destination: 3,
        territories: vec![9],
        jurisdictions: vec![7],
        call_at: Tick::new(-10),
        lead_ms: 0,
        duty: DutyProposal {
            start: StartKind::Report,
            suffix: vec![
                record(-10, 0, ActivityKind::OtherMandatoryService),
                record(0, 35, ActivityKind::Operating),
                record(35, 38, ActivityKind::Securement),
                record(38, 40, ActivityKind::AdministrativeHandover),
            ],
        },
    };
    CrewMovementPlan {
        employees,
        actual_employees: None,
        regimes: vec![HosRegime {
            scenario,
            id: 1,
            version: 1,
            minimum_rest_ms: 5,
            max_tour_duty_ms: 60,
            rolling: None,
        }],
        terminals: [(AnchorId::new(1), 1), (AnchorId::new(3), 3)].into(),
        districts: script
            .resources
            .iter()
            .map(|r| {
                (
                    r.unit,
                    CrewDistrict {
                        territory: 9,
                        jurisdiction: 7,
                    },
                )
            })
            .collect(),
        calls: vec![TrainCrewJob {
            train: script.runs[0].train,
            job,
        }],
    }
}
fn single() -> frr_kernel::movement::MovementScript {
    let mut input = script();
    input.runs.truncate(1);
    input
}
fn guards(plan: CrewMovementPlan) -> ReplayGuards {
    ReplayGuards {
        crews: Some(plan),
        ..ReplayGuards::default()
    }
}
#[test]
fn actual_named_refusal_leaves_authority_event_and_usage_unchanged() {
    let mut crew = plan();
    let mut truth = crew.employees.clone();
    truth[0]
        .mark_off
        .push(TickInterval::new(Tick::new(0), Tick::new(1)).unwrap());
    crew.actual_employees = Some(truth);
    let mut replay =
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew)).unwrap();
    assert_eq!(replay.crew_coverage()[0].engineer, key(8, 1));
    let before = replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(
            replay.step(),
            Err(MovementError::CrewEntry { .. })
        ));
        assert_eq!(replay.checkpoint().bytes(), before.bytes());
        assert_eq!(replay.usage().count(), 0);
        assert_eq!(replay.observations().count(), 0);
    }
}
#[test]
fn route_duty_and_districts_cover_all_occupied_units() {
    let mut crew = plan();
    crew.calls[0].job.duty.suffix[1].to = Tick::new(34);
    crew.calls[0].job.duty.suffix[2].from = Tick::new(34);
    assert!(matches!(
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew)),
        Err(MovementError::Script(_))
    ));
    let mut crew = plan();
    crew.districts.values_mut().last().unwrap().territory = 88;
    assert!(matches!(
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew)),
        Err(MovementError::Script(_))
    ));
}
#[test]
fn guarded_checkpoint_restores_all_entries_and_binds_unused_truth() {
    let mut crew = plan();
    crew.actual_employees = Some(crew.employees.clone());
    let mut replay =
        MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew.clone()))
            .unwrap();
    assert_eq!(replay.crew_coverage()[0].release, Tick::new(40));
    replay.run(2).unwrap();
    let checkpoint = replay.checkpoint();
    crew.employees.reverse();
    crew.actual_employees.as_mut().unwrap().reverse();
    let mut resume = MovementReplay::restore_with_guards(
        single(),
        ReplayOptions::default(),
        guards(crew.clone()),
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert_eq!(replay.run(100).unwrap(), resume.run(100).unwrap());
    crew.actual_employees.as_mut().unwrap()[0].board_rank = 99;
    assert!(
        MovementReplay::restore_with_guards(
            single(),
            ReplayOptions::default(),
            guards(crew),
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err()
    );
}

#[test]
fn named_entry_reports_the_first_proved_limit_across_both_employees() {
    use frr_crew::{
        hos::synthetic::{Clause, DutyFault, RollingCap},
        roster::RosterRefusal,
    };
    // The proposed pair is legal at exactly 50 ms. Earlier actual service is
    // still in the rolling window after both employees have earned fresh rest.
    for (conductor_prior, role, serial, first_tick) in
        [(9, Role::Conductor, 2, 32), (4, Role::Engineer, 1, 37)]
    {
        let mut crew = plan();
        crew.regimes[0].rolling = Some(RollingCap {
            window_ms: 200,
            max_duty_ms: 50,
        });
        let mut truth = crew.employees.clone();
        for (employee, prior) in truth.iter_mut().zip([4, conductor_prior]) {
            let from = Tick::new(-16 - prior);
            employee.history.from = from;
            employee.history.records = vec![
                ActivityRecord {
                    from,
                    to: Tick::new(-16),
                    activity: ActivityKind::OtherMandatoryService,
                },
                ActivityRecord {
                    from: Tick::new(-16),
                    to: Tick::new(-10),
                    activity: ActivityKind::Rest,
                },
            ];
        }
        crew.actual_employees = Some(truth);
        let mut replay =
            MovementReplay::with_guards(single(), ReplayOptions::default(), guards(crew)).unwrap();
        let before = replay.checkpoint();
        assert!(matches!(replay.step(),Err(MovementError::CrewEntry {
            member:Some((failed_role,employee)),
            reason:RosterRefusal::HosInRegime {fault:DutyFault::LimitExceeded {
                clause:Clause::RollingDuty,at,used_ms:51,limit_ms:50
            }, ..}, ..
        }) if (failed_role,employee,at)==(role,key(8,serial),Tick::new(first_tick))));
        assert_eq!(replay.checkpoint().bytes(), before.bytes());
    }
}

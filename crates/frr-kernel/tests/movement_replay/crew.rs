use super::{key, script};
use frr_core::{Digest, service::{AssignmentId, AssignmentRef}, time::{Tick, TickInterval}};
use frr_crew::{
    hos::{ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime, StartKind},
    roster::{Certification, CrewJob, Employee, Role, TerritoryQualification},
};
use frr_kernel::movement::{CrewDistrict, CrewMovementPlan, MovementError, MovementReplay, ReplayGuards, ReplayOptions, TrainCrewJob};
use frr_net_schema::AnchorId;

fn plan() -> CrewMovementPlan {
    let script = script();
    let scenario = Digest::hash(b"crew entry fixture");
    let valid = TickInterval::new(Tick::new(-100),Tick::new(200)).unwrap();
    let employees = [Role::Engineer,Role::Conductor].into_iter().enumerate().map(|(i,role)| {
        let id = key(8,(i+1) as u64);
        Employee {id, terminal:1, board_rank:0, certificates: vec![Certification {role, jurisdiction:7, valid}],
            territories:vec![TerritoryQualification {territory:9, valid}], mark_off:vec![],rest_windows:vec![],
            history:DutyHistory {employee:id,basis:HistoryBasis::DeclaredRested{scenario},from:Tick::new(-10),
                through:Tick::new(-10),records:vec![]}}
    }).collect();
    let record = |from,to,activity| ActivityRecord {from:Tick::new(from),to:Tick::new(to),activity};
    let job = CrewJob {id:AssignmentRef {id:AssignmentId::new(1),version:1},origin:1,destination:3,
        territories:vec![9],jurisdictions:vec![7],call_at:Tick::new(-10),lead_ms:0,
        duty:DutyProposal {start:StartKind::Report, suffix:vec![
            record(-10,0,ActivityKind::OtherMandatoryService),record(0,35,ActivityKind::Operating),
            record(35,38,ActivityKind::Securement), record(38,40,ActivityKind::AdministrativeHandover)]}};
    CrewMovementPlan {
        employees,actual_employees:None,
        regimes:vec![HosRegime {scenario,id:1,version:1,minimum_rest_ms:5,max_tour_duty_ms:60,rolling:None}],
        terminals:[(AnchorId::new(1),1),(AnchorId::new(3),3)].into(),
        districts:script.resources.iter().map(|r|(r.unit,CrewDistrict{territory:9,jurisdiction:7})).collect(),
        calls:vec![TrainCrewJob{train:script.runs[0].train,job}],
    }
}
fn single() -> frr_kernel::movement::MovementScript {
    let mut input = script();
    input.runs.truncate(1);
    input
}
fn guards(plan:CrewMovementPlan) -> ReplayGuards {
    ReplayGuards {equipment:None, crews:Some(plan)}
}
#[test]
fn actual_named_refusal_leaves_authority_event_and_usage_unchanged() {
    let mut crew = plan();
    let mut truth = crew.employees.clone();
    truth[0].mark_off.push(TickInterval::new(Tick::new(0),Tick::new(1)).unwrap());
    crew.actual_employees=Some(truth);
    let mut replay = MovementReplay::with_guards(single(), ReplayOptions::default(),guards(crew)).unwrap();
    assert_eq!(replay.crew_coverage()[0].engineer,key(8,1));
    let before=replay.checkpoint();
    for _ in 0..2 {
        assert!(matches!(replay.step(),Err(MovementError::CrewEntry{..})));
        assert_eq!(replay.checkpoint().bytes(),before.bytes());
        assert_eq!(replay.usage().count(),0);
        assert_eq!(replay.observations().count(),0);
    }
}
#[test]
fn route_duty_and_districts_cover_all_occupied_units() {
    let mut crew=plan();
    crew.calls[0].job.duty.suffix[1].to=Tick::new(34);
    crew.calls[0].job.duty.suffix[2].from=Tick::new(34);
    assert!(matches!(MovementReplay::with_guards(single(),ReplayOptions::default(),guards(crew)),Err(MovementError::Script(_))));
    let mut crew=plan();
    crew.districts.values_mut().last().unwrap().territory=88;
    assert!(matches!(MovementReplay::with_guards(single(),ReplayOptions::default(),guards(crew)),Err(MovementError::Script(_))));
}
#[test]
fn guarded_checkpoint_restores_all_entries_and_binds_unused_truth() {
    let mut crew=plan();
    crew.actual_employees=Some(crew.employees.clone());
    let mut replay=MovementReplay::with_guards(single(),ReplayOptions::default(),guards(crew.clone())).unwrap();
    assert_eq!(replay.crew_coverage()[0].release,Tick::new(40));
    replay.run(2).unwrap();
    let checkpoint=replay.checkpoint();
    crew.employees.reverse();
    crew.actual_employees.as_mut().unwrap().reverse();
    let mut resume=MovementReplay::restore_with_guards(single(),ReplayOptions::default(),guards(crew.clone()),checkpoint.bytes(),checkpoint.digest()).unwrap();
    assert_eq!(replay.run(100).unwrap(),resume.run(100).unwrap());
    crew.actual_employees.as_mut().unwrap()[0].board_rank=99;
    assert!(MovementReplay::restore_with_guards(single(),ReplayOptions::default(),guards(crew),checkpoint.bytes(),checkpoint.digest()).is_err());
}

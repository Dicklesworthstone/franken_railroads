pub mod support;
use frr_degrade::{ConditionCellId, Family};
use frr_mow::{desk::*, inspection::*, *};
use support::*;

#[test]
fn desk_cannot_clear_or_inspect() {
    let s = scenario();
    let w = s.window();
    let clear = Revision {
        source: SlowOrderId::new(1).unwrap(),
        digest: hash(9),
    };
    let report = InspectionEvent {
        id: InspectionId(1),
        target: InspectionTarget::Asset(s.asset()),
        method: InspectionMethod::Visual,
        actual_tick: t(5),
        delivered_at: Some(cut()),
        applicable_mapping: Some(MappingVersionId(1)),
        coverage: vec![SearchCoverage {
            span: s.area(),
            validity: SearchValidity::Valid,
        }],
        qualified_operator_record: Some(evidence(1)),
        instrument: ObservationModelRef(hash(3)),
        reports: vec![],
        evidence: vec![evidence(4)],
    };
    assert_eq!(DeskAction::Propose(&w).proposal(), Ok(&w));
    for action in [DeskAction::Clear(clear), DeskAction::Report(&report)] {
        assert_eq!(action.proposal(), Err(PolicyError::NonAgentEffect));
    }
    eprintln!("desk can submit only proposals, even for a complete-looking report");
}

#[test]
fn sealed_policy_runs_all_five_alternatives_on_real_transition_rows() {
    let s = scenario();
    for (band, available, choice) in [
        (0, true, Candidate::Inaction),
        (1, true, Candidate::InspectionOnly),
        (2, true, Candidate::SpotRepair),
        (3, true, Candidate::FullRenewal),
        (3, false, Candidate::Reschedule),
    ] {
        let mut report = s.report();
        report.opening = ConditionCellId(band);
        let r = propose(t(s.propose_at), &report, &s.window(), available).unwrap();
        assert_eq!(r.choice, choice);
        assert_eq!(r.policy, policy_digest());
        assert_eq!(r.prior, prior().card.version);
        assert_eq!(r.alternatives.len(), 5);
        assert_eq!(r.proposal.is_some(), available && band != 0);
        assert_eq!(
            r.forecast.weights.iter().map(|c| c.weight).sum::<u64>(),
            r.forecast.denominator
        );
        assert_eq!(
            propose(t(s.propose_at), &report, &s.window(), available),
            Ok(r.clone())
        );
        eprintln!(
            "band {band} crew {available} => {choice:?} {:?}",
            r.forecast
        );
    }
    let r = propose(t(s.end - 1), &s.report(), &s.window(), true).unwrap();
    assert_eq!(r.choice, Candidate::Reschedule);
    assert_eq!(r.preferred, Candidate::SpotRepair);
    assert!(r.proposal.is_none());
}

#[test]
fn actual_report_delivery_and_likelihood_change_the_recommendation() {
    let s = scenario();
    let mut r = s.report();
    r.opening = ConditionCellId(0);
    r.epoch.axes[0].1 = 30_000_000_000;
    r.delivered_at = t(1000);
    assert_eq!(
        propose(t(999), &r, &s.window(), true),
        Err(PolicyError::NotDelivered)
    );
    r.observed = Some(true);
    let positive = propose(t(1000), &r, &s.window(), true).unwrap();
    r.observed = Some(false);
    let negative = propose(t(1000), &r, &s.window(), true).unwrap();
    // The same exposure history can have two different posteriors.
    assert_ne!(positive.forecast, negative.forecast);
    assert_eq!(positive.choice, Candidate::InspectionOnly);
    assert!(positive.forecast.weights[1].weight > 0);
    assert!(negative.forecast.weights[1].weight > 0);
    let a =
        u128::from(positive.forecast.weights[1].weight) * u128::from(negative.forecast.denominator);
    let b =
        u128::from(negative.forecast.weights[1].weight) * u128::from(positive.forecast.denominator);
    assert!(a > b);
    r.epoch.axes[0].1 = 22_000_000_000;
    let neg = propose(t(1000), &r, &s.window(), true).unwrap();
    r.observed = Some(true);
    let pos = propose(t(1000), &r, &s.window(), true).unwrap();
    assert_eq!(neg.choice, Candidate::Inaction);
    assert_eq!(pos.choice, Candidate::InspectionOnly);
    r.coverage = vec![span(0, 1)];
    assert_eq!(
        propose(t(1000), &r, &s.window(), true),
        Err(PolicyError::WrongScope)
    );
    r.coverage = vec![s.area()];
    r.family = Family::Mechanical;
    assert!(matches!(
        propose(t(1000), &r, &s.window(), true),
        Err(PolicyError::Card(_))
    ));
    eprintln!("delivery boundary, driver load, posterior and scope checked");
}

#[test]
fn program_edges_must_be_acyclic_and_enforced() {
    let s = scenario();
    let mut second = s.clone();
    second.window = 2;
    second.possession = 52;
    let mut first = s.window();
    let mut next = second.window();
    next.prerequisites.push(WorkPrerequisite::Window(first.id));
    let mut program = s.program();
    program.windows.push(next.id);
    assert!(program.validate(&[first.clone(), next.clone()]).is_err());
    program.dependencies.push((first.id, next.id));
    program.validate(&[first.clone(), next.clone()]).unwrap();
    let mut d = s.proposed();
    d.propose(ev(2000), next.clone()).unwrap();
    let mut g = second.grant();
    g.proposal = next.digest();
    g.met = next.prerequisites.clone();
    assert_eq!(
        d.commit(next.id, g.at, Change::Grant(g)),
        Err(MowRefusal::MissingPrerequisite)
    );
    first.prerequisites.push(WorkPrerequisite::Window(next.id));
    program.dependencies.push((next.id, first.id));
    assert_eq!(
        program.validate(&[first, next]),
        Err(MowRefusal::InvalidSchedule)
    );
    eprintln!("declared DAG, grant predecessor and cycle plant checked");
}

#[test]
fn work_keys_are_core_values() {
    let s = scenario();
    let _: frr_core::key::MaintenanceProgramRef = s.program().id;
    let _: frr_core::key::MaintainerRef = s.attempt().maintainer;
    let _: frr_core::key::WorkAttemptId = s.attempt().attempt;
    let c = s.completion(s.area());
    let _: frr_core::key::CompletedWorkId = c.intervention.work;
    let InterventionSource::Program(schedule) = c.intervention.source else {
        panic!()
    };
    let _: frr_core::key::MowScheduleRef = schedule;
    let _: frr_assets::work::MowCategory = c.intervention.category;
    eprintln!("shared nominal identities type-checked at the consumer");
}

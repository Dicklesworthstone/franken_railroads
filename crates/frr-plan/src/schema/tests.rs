#![cfg(test)]

use super::*;
use fixtures::*;
use frr_core::{Blake3, quantity::MeasureUnitId};

mod fixtures;
mod source;

#[test]
fn canonical_roundtrip() {
    use frr_core::rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId};
    let values: Box<[i64]> = (0..QUANTILE_KNOTS as i64).map(|n| 30000 + n).collect();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&values, law).unwrap();
    let stop = IndustryStop {
        customer: ShipperSiteId::new_checked(9),
        tracks: vec![TrackId::new_checked(4)],
        capacity_mm: 310000,
        window: (weekly(590000000), weekly(36000000)),
        switch_time: IntQuantileTable::new(values, law, digest).unwrap(),
    };
    for policy in [
        ActivationPolicy::AtTick(Tick::new(5)),
        ActivationPolicy::AtServiceDayBoundary {
            date: ServiceDate::new(-4),
        },
        ActivationPolicy::OnRelease {
            condition: Digest::hash(b"release"),
        },
    ] {
        let mut inputs = body(policy);
        inputs.locals[0].stops.push(stop.clone());
        let mut plan = issued(inputs);
        plan.certificate.objective = Some(i128::MAX);
        plan.certificate.bound.as_mut().unwrap().value = i128::MIN;
        let mut bytes = plan.to_bytes();
        let decoded = OperatingPlan::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, plan);
        assert_eq!(decoded.to_bytes(), bytes);
        assert!(decoded.has_passing_check());
        eprintln!(
            "plan {policy:?} round-tripped {} bytes at {}",
            bytes.len(),
            plan.body.digest()
        );
        bytes.push(b' ');
        assert!(OperatingPlan::from_bytes(&bytes).is_err());
    }
    let mut invalid = serde_json::to_value(body(ActivationPolicy::AtTick(Tick::new(1)))).unwrap();
    invalid["services"][0]["days"] = serde_json::json!(128);
    assert!(serde_json::from_value::<OperatingPlanBody>(invalid.clone()).is_err());
    invalid["services"][0]["days"] = serde_json::json!(5);
    invalid["locals"][0] = serde_json::json!([0, 0]);
    assert!(serde_json::from_value::<OperatingPlanBody>(invalid).is_err());
    assert!(serde_json::from_str::<DayIndex>("7").is_err());
}

#[test]
fn plan_digest_covers_body() {
    let mut plan = issued(body(ActivationPolicy::AtTick(Tick::new(10))));
    let digest = plan.body.digest();
    assert_eq!(digest, Blake3::hash(&plan.body.to_bytes()));
    macro_rules! change {
        ($field:ident, $edit:expr) => {{
            let mut candidate = plan.clone();
            ($edit)(&mut candidate.body.$field);
            let new = candidate.body.digest();
            assert_ne!(new, digest, "unbound {}", stringify!($field));
            assert!(
                !candidate.has_passing_check(),
                "stale check on {}",
                stringify!($field)
            );
            eprintln!("changed {} -> {new}", stringify!($field));
        }};
    }
    change!(id, |x: &mut PlanId| *x = PlanId::new(11));
    change!(version, |x: &mut u32| *x += 1);
    change!(valid, |x: &mut (Tick, Tick)| x.1 = Tick::new(1000));
    change!(world, |x: &mut Blake3| *x = Digest::hash(b"another world"));
    change!(expected_incumbent, |x: &mut PlanVersionRef| x.version += 1);
    change!(activation, |x: &mut ActivationPolicy| *x =
        ActivationPolicy::AtTick(Tick::new(11)));
    change!(services, |x: &mut Vec<TrainService>| x[0].stops[0]
        .boarding_cutoffs[0]
        .1 =
        weekly(3000001));
    change!(blocking, |x: &mut BlockingPlan| x.blocks[0].min_cars += 1);
    change!(standards, |x: &mut Vec<ConnectionStandard>| x[0].min_ms =
        Tick::new(30000));
    change!(locals, |x: &mut Vec<LocalService>| x[0]
        .assignment
        .version += 1);
    change!(power, |x: &mut PowerPlan| x.fueling[0].min_ml_after += 1);
    change!(crew, |x: &mut Option<CrewPlanRef>| *x = None);
    change!(empty, |x: &mut EmptyDistributionPolicy| x.horizon_days += 1);

    let prior = plan.to_bytes();
    plan.certificate.objective = Some(-999999);
    assert_ne!(plan.to_bytes(), prior);
    assert_eq!(plan.body.digest(), digest);
    assert!(plan.has_passing_check());
}

#[test]
fn certificate_requires_check() {
    let mut plan = issued(body(ActivationPolicy::AtTick(Tick::new(10))));
    let mut cert = serde_json::to_value(&plan.certificate).unwrap();
    let fields = cert.as_object_mut().unwrap();
    assert!(fields.remove("check").is_some());
    let error = serde_json::from_value::<PlanCertificate>(cert).unwrap_err();
    assert!(error.to_string().contains("check"), "{error}");
    let mut encoded = serde_json::to_value(&plan).unwrap();
    encoded["certificate"]["check"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<OperatingPlan>(encoded).is_err());
    let violation = PlanViolation {
        constraint: ConstraintId::new(Digest::hash(b"track length")),
        objects: vec![ObjRef(Digest::hash(b"car"))],
        magnitude: -100,
        unit: UnitTag::new(MeasureUnitId::from_registered(11)),
        repair_hint: Some(RepairHint::Shift { by: Tick::new(5) }),
    };
    plan.certificate.check.violations.push(violation);
    assert!(!plan.has_passing_check());
    plan.certificate.check.passed = false;
    assert_eq!(OperatingPlan::from_bytes(&plan.to_bytes()).unwrap(), plan);
    eprintln!("missing/null checks refused, failed check preserves constraint diagnostics");
}

#[test]
fn oracle_refuses_unchecked() {
    // No table row at all. Validation has to happen before any lookup.
    let oracle = TestReplayOracle::default();
    let mut req = request();
    let mut stale = req.candidates[0].clone();
    stale.certificate.check.passed = false;
    req.candidates.push(stale);
    let expect_unchecked = |r: &ReplayRequest, p: &OperatingPlan| {
        assert_eq!(
            oracle.replay(r),
            Err(ReplayRefusal::Unchecked(p.body.reference()))
        );
    };
    expect_unchecked(&req, &req.candidates[1]);
    req = request();
    req.incumbent.certificate.check.passed = false;
    expect_unchecked(&req, &req.incumbent);

    let substitute = Digest::hash(b"stale");
    for mutation in 0..7 {
        let mut req = request();
        let p = &mut req.candidates[0];
        match mutation {
            0 => p.body.power.cycles[0].sets += 1,
            1 => p.certificate.plan = substitute,
            2 => p.certificate.check.plan = substitute,
            3 => p.certificate.check.world = substitute,
            4 => p.certificate.check.activation = Tick::new(9),
            5 => p.certificate.check.expected_incumbent.digest = substitute,
            _ => {
                p.body.expected_incumbent.digest = substitute;
                *p = issued(p.body.clone());
                assert!(p.has_passing_check());
            }
        }
        expect_unchecked(&req, &req.candidates[0]);
    }
    eprintln!("refused failed incumbent, unchecked second candidate and seven substitutions");
}

#[test]
fn oracle_refuses_world_mismatch() {
    let oracle = TestReplayOracle::default();
    let mut req = request();
    let expected: Blake3 = req.incumbent.body.world;
    let wrong = Digest::hash(b"unrelated world");
    req.world = wrong;
    assert_eq!(
        oracle.replay(&req),
        Err(ReplayRefusal::WorldMismatch { expected })
    );
    req.world = expected;
    let mut candidate = req.candidates[0].body.clone();
    candidate.world = wrong;
    req.candidates.push(issued(candidate));
    assert_eq!(
        oracle.replay(&req),
        Err(ReplayRefusal::WorldMismatch { expected })
    );
    eprintln!("request and second candidate must use incumbent world {expected}");
}

#[test]
fn oracle_budget_exhausted_no_partial() {
    let oracle = TestReplayOracle::fixtures();
    let mut req = request();
    let full = oracle.replay(&req).unwrap();
    assert_eq!(full, oracle.replay(&req).unwrap());
    assert_eq!(full.request, req.digest());
    assert_eq!(full.incumbent, req.incumbent.body.reference());
    assert_eq!(full.determinism, Determinism::D0);
    assert_eq!(full.trace, Digest::hash(b"synthetic paired trace"));
    let [(candidate, estimates, gap)] = full.per_candidate.as_slice() else {
        panic!("one comparison")
    };
    assert_eq!(*candidate, req.candidates[0].body.reference());
    assert_eq!(gap.worlds, 8);
    let [(kpi, estimate)] = estimates.as_slice() else {
        panic!("one KPI")
    };
    assert_eq!(
        (*kpi, estimate.mean_milli, estimate.worlds),
        (PlanKpi::ConnectionsMade, 125, 8)
    );
    for (max_events, until, completed_worlds) in [(12, 1000, 3), (28, 500, 3), (0, 1000, 0)] {
        req.budget = EventBudget {
            max_events,
            max_tick: Some(Tick::new(until)),
        };
        assert_ne!(req.digest(), full.request);
        assert_eq!(
            oracle.replay(&req),
            Err(ReplayRefusal::BudgetExhausted { completed_worlds })
        );
        eprintln!("event limit {max_events}, tick {until}: refused after {completed_worlds}/8");
    }
    let mut other = request();
    other.crn.0 += 1;
    assert_ne!(other.digest(), full.request);
}

#[test]
fn no_float_lint() {
    let objective: Option<i128> = request().incumbent.certificate.objective;
    assert_eq!(objective, Some(9500));
    assert_eq!(
        source::forbidden("type Price = crate::Money; struct T(Option<f64>, Vec<f32>);"),
        ["Money", "f64", "f32"],
    );
    source::scan_schema();
}

#[test]
fn compile_fail_world_identity_import() {
    assert!(!source::has_dep(source::PLAN, "frr-kernel"));
    for private in ["WorldIdentity", "TraceDigest", "DClass"] {
        let plant = format!("```compile_fail,E0432\n/// use frr_kernel::{private};\n/// ```");
        assert!(
            source::REPLAY.contains(&plant),
            "missing independent rustdoc case {plant}"
        );
        eprintln!("ReplayOracle rustdoc rejects frr_kernel::{private}");
    }
}

#[test]
fn service_values_reexported() {
    use std::any::TypeId;
    macro_rules! same {
        ($($name:ident),+) => { $(
            assert_eq!(TypeId::of::<$name>(), TypeId::of::<frr_core::service::$name>());
            eprintln!("shared {}", std::any::type_name::<$name>());
        )+ };
    }
    same!(
        PlanId,
        ServiceDate,
        ServiceRun,
        ServiceSymbol,
        LocalService,
        WeekTime,
        IndustryStop,
        BlockTrackAssignment,
        HandoffState,
        CustodyOn
    );
    let _: Option<frr_core::key::TrackEnd> = None::<TrackEnd>;
}

#[test]
fn stop_plan_cutoff_per_pickup() {
    let at = NodeRef::Yard(YardId::new_checked(1));
    let a = BlockId::new_checked(1);
    let b = BlockId::new_checked(2);
    let c = BlockId::new_checked(3);
    let work = vec![
        StopWork::PickUp(b),
        StopWork::SetOut(c),
        StopWork::PickUp(a),
    ];
    let cut = |block| (block, weekly(500));
    let make = |cutoffs| StopPlan::new(at, None, weekly(600), work.clone(), cutoffs);
    assert_eq!(make(vec![cut(a)]), Err(StopFault::MissingCutoff(b)));
    assert_eq!(
        make(vec![cut(a), cut(a)]),
        Err(StopFault::DuplicateCutoff(a))
    );
    assert_eq!(
        make(vec![cut(a), cut(c)]),
        Err(StopFault::UnexpectedCutoff(c))
    );
    let mut valid = make(vec![cut(a), cut(b)]).unwrap();
    valid.work.push(StopWork::PickUp(b));
    assert_eq!(valid.validate(), Err(StopFault::DuplicatePickup(b)));
    valid.work.pop();
    valid.boarding_cutoffs.pop();
    assert!(serde_json::from_slice::<StopPlan>(&serde_json::to_vec(&valid).unwrap()).is_err());
    eprintln!("pickup keys, duplicate keys, set-out exclusion and decoding all checked");
}

#[test]
fn crew_import_one_way() {
    assert!(source::has_dep(source::PLAN, "frr-crew"));
    assert!(!source::has_dep(source::CREW, "frr-plan"));
    assert!(source::has_dep(
        "[target.'cfg(unix)'.dev-dependencies]\nalias={package='frr-plan',path='.'}",
        "frr-plan"
    ));
    let _: Option<frr_crew::CrewPlanRef> = request().incumbent.body.crew;
    eprintln!("crew reference flows into the plan, no reverse declaration");
}

#[test]
fn claim_source_m1_variants() {
    let run = ServiceRun {
        plan: PlanId::new(7),
        version: 2,
        service: ServiceSymbol::new(1),
        date: ServiceDate::new(-1),
        section: 3,
    };
    let commitment = CommitmentRef(Digest::hash(b"active handoff"));
    for by in [
        ClaimSource::Occurrence(run),
        ClaimSource::Commitment(commitment),
    ] {
        let encoded = serde_json::to_vec(&by).unwrap();
        let decoded: ClaimSource = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(by, decoded);
        // Intentionally exhaustive. A new source requires its own admission rules.
        match decoded {
            ClaimSource::Occurrence(id) => assert_eq!(id, run),
            ClaimSource::Commitment(id) => assert_eq!(id, commitment),
        }
    }
    assert!(serde_json::from_str::<ClaimSource>(r#"{"Reservation":{}}"#).is_err());
    eprintln!("claimants limited to dated occurrences and incumbent commitments");
}

/// This test target links only the schema side of replay. Type equality
/// is checked at compile time, including names re-exported by a leaf.
#[test]
fn shared_types_single_owner() {
    macro_rules! same {
        ($owner:path, $exposed:path) => {
            let _: fn($owner) -> $owner = std::convert::identity::<$exposed>;
        };
    }
    same!(frr_core::key::EventKey, frr_crew::hos::EventKey);
    same!(frr_core::key::EntityKey, frr_crew::hos::EntityKey);
    same!(frr_core::key::SegId, frr_crew::hos::SegId);
    same!(frr_core::key::BlockId, super::BlockId);
    same!(frr_core::key::LeadId, super::LeadId);
    same!(frr_core::key::TrackId, super::TrackId);
    same!(frr_core::key::TrackEnd, super::TrackEnd);
    same!(frr_core::key::YardId, super::YardId);
    same!(frr_core::service::AssignmentRef, frr_crew::AssignmentRef);
    same!(frr_core::service::ServiceRun, super::ServiceRun);
    same!(frr_core::service::ServiceSymbol, super::ServiceSymbol);
    same!(frr_core::service::ServiceDate, super::ServiceDate);
    same!(frr_core::service::PlanId, super::PlanId);
    same!(frr_core::service::WeekTime, super::WeekTime);
    same!(
        frr_core::service::BlockTrackAssignment,
        super::BlockTrackAssignment
    );
    same!(frr_core::service::CustodyOn, super::CustodyOn);
    same!(frr_core::service::HandoffState, super::HandoffState);
    same!(frr_core::service::IndustryStop, super::IndustryStop);
    same!(frr_core::service::LocalService, super::LocalService);
    same!(frr_core::service::OwnerClass, super::OwnerClass);
    same!(frr_crew::CrewPlanRef, super::CrewPlanRef);
    same!(frr_crew::hos::LocRef, super::LocRef);
    same!(frr_net_schema::ConstraintId, super::ConstraintId);
    same!(frr_core::quantity::Determinism, super::Determinism);
    same!(frr_core::rng::StreamNamespace, super::StreamNamespace);
    same!(frr_core::time::EventBudget, super::EventBudget);
    same!(frr_core::Blake3, super::PlanDigest);
    same!(frr_core::quantity::ReportUnit, super::UnitTag);
    same!(
        frr_claim::scope::CalibrationStatus,
        super::CalibrationStatus
    );
    same!(frr_claim::scope::EvidenceColour, super::EvidenceColour);
    let oracle: &dyn ReplayOracle = &TestReplayOracle::fixtures();
    let req = request();
    let result = oracle.replay(&req).unwrap();
    assert_eq!(result.request, req.digest());
    assert_eq!(result.incumbent, req.incumbent.body.reference());
    assert_eq!(result.determinism, frr_core::quantity::Determinism::D0);
    eprintln!(
        "shared keys, service, crew and replay types compiled with the schema test oracle. Trace {:?}",
        result.trace
    );
}

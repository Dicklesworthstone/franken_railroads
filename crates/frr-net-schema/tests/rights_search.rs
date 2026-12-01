use std::collections::BTreeSet;

use frr_core::{
    ContentHash,
    ids::ScenarioEpochId,
    key::{RailroadId, Sha256, SnapshotId},
    quantity::Mm,
    time::{Tick, TickInterval},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
    rights::{
        DirectedSpan, EndpointBasis, EndpointConstraint, EndpointPair, FacilityId, LegSpec,
        OperatingAction, OperatingLeg, OperatingLegId, OperatingPermission, OperatingRightKind,
        PermissionSpec, PermissionState, RightId, RightsPredicate, ScenarioRightsEvidence, TrScope,
        TravelDirection,
        search::{SearchBudget, SearchFailure, SearchInputError, ServiceQuery, select_service},
    },
};

fn carrier(id: u32) -> RailroadId {
    RailroadId::new_checked(id)
}

fn epoch(id: u8) -> ScenarioEpochId {
    ScenarioEpochId::from_digest(ContentHash::from_bytes([id; 32]))
}

fn window(start: i64, end: i64) -> TickInterval {
    TickInterval::new(Tick::new(start), Tick::new(end)).unwrap()
}

fn endpoints(from: u128, to: u128) -> EndpointPair {
    EndpointPair {
        origin: FacilityId::new(from),
        destination: FacilityId::new(to),
    }
}

fn route(lengths: &[u64]) -> Vec<DirectedSpan> {
    let mut registry = LinkIdRegistry::default();
    lengths
        .iter()
        .enumerate()
        .map(|(i, &length)| {
            let row = u64::try_from(i).unwrap();
            let birth = LinkBirthKey::generated(
                SnapshotId(Sha256([61; 32])),
                AnchorId::new(u128::from(row)),
                AnchorId::new(u128::from(row) + 1),
                row,
                Mm::ZERO,
                Mm::new(length),
            )
            .unwrap();
            let link = registry.mint(&birth).unwrap();
            DirectedSpan {
                span: SpanRef::linear(
                    LinkVersionRef {
                        link,
                        geometry_version: GeometryVersionId::new(ContentHash::from_bytes([62; 32])),
                    },
                    Mm::ZERO,
                    Mm::new(length),
                    TrackSlot::Main(1),
                )
                .unwrap(),
                direction: TravelDirection::Increasing,
            }
        })
        .collect()
}

fn candidate(id: u128, lengths: &[u64], kind: OperatingRightKind) -> OperatingLeg {
    let route = route(lengths);
    let permission = OperatingPermission::new(PermissionSpec {
        id: RightId::new(1_000 + id),
        kind,
        operating_carrier: carrier(1),
        commercial_carrier: Some(carrier(1)),
        route: route.clone(),
        // Explicit pickup permission here leaves overhead-vs-local semantics
        // to the scoped right kind, rather than an unrelated action mismatch.
        actions: BTreeSet::from([OperatingAction::Transit, OperatingAction::Pickup]),
        traffic: BTreeSet::from(["grain".into()]),
        valid: window(0, 100),
        endpoint_constraints: vec![EndpointConstraint {
            basis: EndpointBasis::Shipment,
            endpoints: endpoints(10, 20),
        }],
        evidence: ScenarioRightsEvidence {
            declaration: ContentHash::from_bytes([63; 32]),
            epoch: epoch(64),
        },
    })
    .unwrap();
    OperatingLeg::new(
        LegSpec {
            id: OperatingLegId::new(id),
            operating_carrier: carrier(1),
            commercial_carrier: Some(carrier(1)),
            route,
            action: OperatingAction::Pickup,
            traffic: "grain".into(),
            window: window(10, 20),
            leg_endpoints: Some(endpoints(10, 20)),
            shipment_endpoints: Some(endpoints(10, 20)),
        },
        permission,
    )
    .unwrap()
}

fn local(id: u128, lengths: &[u64]) -> OperatingLeg {
    candidate(
        id,
        lengths,
        OperatingRightKind::Trackage {
            scope: TrScope::Local,
        },
    )
}

fn overhead(id: u128, lengths: &[u64]) -> OperatingLeg {
    candidate(
        id,
        lengths,
        OperatingRightKind::Trackage {
            scope: TrScope::Overhead,
        },
    )
}

fn query() -> ServiceQuery {
    ServiceQuery {
        operating_carrier: Some(carrier(1)),
        commercial_carrier: Some(carrier(1)),
        endpoints: endpoints(10, 20),
        action: OperatingAction::Pickup,
        traffic: "grain".into(),
        window: window(10, 20),
        epoch: epoch(64),
    }
}

fn budget(max_candidates: usize) -> SearchBudget {
    SearchBudget { max_candidates }
}

#[test]
fn longer_local_service_survives_shorter_overhead_refusal() {
    let short = overhead(1, &[5]);
    let long = local(2, &[7, 8]);
    let expected_digest = long.digest();
    let selected = select_service(&[long, short], &query(), budget(2)).unwrap();
    assert_eq!(
        selected.leg,
        OperatingLegId::new(2),
        "shortest admissible, not shortest physical candidate"
    );
    assert_eq!(selected.distance_mm, 15);
    assert_eq!(selected.search.examined, 2);
    assert_eq!(selected.search.findings.len(), 1);
    assert_eq!(selected.search.findings[0].leg, OperatingLegId::new(1));
    assert_eq!(
        selected.search.findings[0].predicate,
        RightsPredicate::LocalScope
    );
    assert_eq!(
        selected.search.findings[0].state,
        PermissionState::OutsideScope
    );
    assert_eq!(selected.search.scope.candidates[1].digest, expected_digest);
    assert!(selected.search.remaining().is_empty());
}

#[test]
fn rank_uses_span_distance_and_stable_leg_identity() {
    let split_short = local(30, &[3, 3, 4]);
    let tied_first = local(20, &[10]);
    let one_long = local(10, &[20]);
    let first = select_service(
        &[one_long.clone(), split_short.clone(), tied_first.clone()],
        &query(),
        budget(1),
    )
    .unwrap();
    let permuted =
        select_service(&[tied_first, one_long, split_short], &query(), budget(1)).unwrap();
    assert_eq!(
        first, permuted,
        "input order cannot alter result, scope, tie order or budget use"
    );
    assert_eq!(first.leg, OperatingLegId::new(20));
    assert_eq!(
        first.distance_mm, 10,
        "a one-span 20 mm route cannot beat a three-span 10 mm route"
    );
    assert_eq!(
        first
            .search
            .remaining()
            .iter()
            .map(|c| c.leg.get())
            .collect::<Vec<_>>(),
        vec![30, 10]
    );
}

#[test]
fn budget_exhaustion_preserves_failed_option_and_unexamined_repair() {
    let candidates = [local(2, &[15]), overhead(1, &[5])];
    let SearchFailure::BudgetExhausted(report) =
        select_service(&candidates, &query(), budget(1)).unwrap_err()
    else {
        panic!("a remaining option requires a budget-limited outcome")
    };
    assert_eq!(report.examined, 1);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].predicate, RightsPredicate::LocalScope);
    assert_eq!(report.remaining()[0].leg, OperatingLegId::new(2));
    assert_eq!(report.scope.query, query());
    assert_eq!(
        select_service(&candidates, &query(), budget(2))
            .unwrap()
            .leg,
        OperatingLegId::new(2)
    );
}

#[test]
fn exhausted_finite_set_preserves_unresolved_findings() {
    let unresolved = candidate(
        2,
        &[8],
        OperatingRightKind::Trackage {
            scope: TrScope::Unspecified,
        },
    );
    let SearchFailure::NoAdmittedCandidate(report) =
        select_service(&[unresolved, overhead(1, &[5])], &query(), budget(2)).unwrap_err()
    else {
        panic!("the complete supplied set was evaluated")
    };
    assert_eq!(report.examined, 2);
    assert_eq!(report.scope.candidates.len(), 2);
    assert_eq!(
        report.findings.iter().map(|f| f.state).collect::<Vec<_>>(),
        vec![PermissionState::OutsideScope, PermissionState::Unresolved]
    );
    assert!(report.remaining().is_empty());
}

#[test]
fn zero_budget_is_distinct_from_empty_candidate_scope() {
    let SearchFailure::BudgetExhausted(report) =
        select_service(&[local(1, &[5])], &query(), budget(0)).unwrap_err()
    else {
        panic!("zero attempts cannot prove an enrolled option unavailable")
    };
    assert_eq!(report.examined, 0);
    assert!(report.findings.is_empty());
    assert_eq!(report.remaining().len(), 1);
    let SearchFailure::NoAdmittedCandidate(empty) =
        select_service(&[], &query(), budget(0)).unwrap_err()
    else {
        panic!("there are no candidates to spend a budget on")
    };
    assert!(empty.scope.candidates.is_empty());
    assert_eq!(empty.examined, 0);
}

#[test]
fn subleg_cannot_satisfy_complete_requested_service() {
    let mut sub = local(1, &[5]);
    let mut spec = sub.spec().clone();
    spec.leg_endpoints = Some(endpoints(10, 15));
    sub = OperatingLeg::new(spec, sub.permission().clone()).unwrap();
    let selected = select_service(&[sub, local(2, &[15])], &query(), budget(2)).unwrap();
    assert_eq!(selected.leg, OperatingLegId::new(2));
    assert_eq!(
        selected.search.findings[0].predicate,
        RightsPredicate::LegEndpoints,
        "a declared sub-leg must not imply an unprovided connecting leg or handoff"
    );
}

#[test]
fn shipment_endpoints_are_checked_independently_of_leg_endpoints() {
    let original = local(1, &[5]);
    let mut spec = original.spec().clone();
    spec.shipment_endpoints = Some(endpoints(10, 30));
    let wrong_shipment = OperatingLeg::new(spec, original.permission().clone()).unwrap();
    let SearchFailure::NoAdmittedCandidate(report) =
        select_service(&[wrong_shipment], &query(), budget(1)).unwrap_err()
    else {
        panic!("request endpoints must not be replaced with witness endpoints")
    };
    assert_eq!(
        report.findings[0].predicate,
        RightsPredicate::ShipmentEndpoints
    );
}

#[test]
fn physical_route_can_select_host_haulage_or_tenant_trackage_by_actual_operator() {
    let base = local(1, &[10]);
    let mut permission = base.permission().spec().clone();
    permission.kind = OperatingRightKind::Haulage;
    permission.operating_carrier = carrier(2);
    permission.commercial_carrier = Some(carrier(1));
    let mut spec = base.spec().clone();
    spec.operating_carrier = carrier(2);
    let host = OperatingLeg::new(spec, OperatingPermission::new(permission).unwrap()).unwrap();
    let tenant = local(2, &[10]);
    assert_eq!(
        host.spec().route,
        tenant.spec().route,
        "physical path stays identical"
    );
    let candidates = [tenant, host];
    let mut any_operator = query();
    any_operator.operating_carrier = None;
    let haulage = select_service(&candidates, &any_operator, budget(2)).unwrap();
    assert_eq!(haulage.leg, OperatingLegId::new(1));
    assert_eq!(
        haulage.admitted.operating_carrier,
        carrier(2),
        "host physically supplies haulage"
    );
    assert_eq!(haulage.admitted.commercial_carrier, Some(carrier(1)));
    let trackage = select_service(&candidates, &query(), budget(2)).unwrap();
    assert_eq!(trackage.leg, OperatingLegId::new(2));
    assert_eq!(trackage.admitted.operating_carrier, carrier(1));
    assert_eq!(trackage.admitted.commercial_carrier, Some(carrier(1)));
    assert_eq!(
        trackage.search.findings[0].predicate,
        RightsPredicate::OperatingCarrier
    );
}

#[test]
fn every_query_predicate_is_forwarded_independently_of_candidate_witness() {
    let candidate = local(1, &[5]);
    let original = query();
    let mut cases = Vec::new();
    let mut q = original.clone();
    q.operating_carrier = Some(carrier(9));
    cases.push((q, RightsPredicate::OperatingCarrier));
    let mut q = original.clone();
    q.commercial_carrier = Some(carrier(9));
    cases.push((q, RightsPredicate::CommercialCarrier));
    let mut q = original.clone();
    q.action = OperatingAction::Transit;
    cases.push((q, RightsPredicate::Action));
    let mut q = original.clone();
    q.traffic = "coal".into();
    cases.push((q, RightsPredicate::Traffic));
    let mut q = original.clone();
    q.window = window(10, 21);
    cases.push((q, RightsPredicate::Validity));
    let mut q = original.clone();
    q.epoch = epoch(99);
    cases.push((q, RightsPredicate::Epoch));
    let mut q = original;
    q.endpoints = endpoints(10, 99);
    cases.push((q, RightsPredicate::LegEndpoints));
    for (query, expected) in cases {
        let SearchFailure::NoAdmittedCandidate(report) =
            select_service(std::slice::from_ref(&candidate), &query, budget(1)).unwrap_err()
        else {
            panic!("a query mismatch must be a retained scoped finding")
        };
        assert_eq!(
            report.findings[0].predicate, expected,
            "forwarded query {query:?}"
        );
        assert_eq!(report.scope.query, query);
    }
}

#[test]
fn duplicate_identity_is_rejected_before_any_budget_is_spent() {
    let a = local(1, &[5]);
    let b = local(1, &[10]);
    assert_ne!(a.digest(), b.digest());
    assert_eq!(
        select_service(&[a, b], &query(), budget(0)),
        Err(SearchFailure::InvalidInput(SearchInputError::DuplicateLeg(
            OperatingLegId::new(1)
        )))
    );
}

#[test]
fn distance_accumulation_is_wide_and_preserves_each_traversal() {
    let longest = local(1, &[u64::MAX, u64::MAX]);
    let shorter = local(2, &[u64::MAX]);
    let selected = select_service(&[longest, shorter], &query(), budget(1)).unwrap();
    assert_eq!(selected.leg, OperatingLegId::new(2));
    assert_eq!(selected.distance_mm, u128::from(u64::MAX));
    assert_eq!(
        selected.search.remaining()[0].distance_mm,
        u128::from(u64::MAX) * 2
    );
}

#[test]
fn malformed_query_does_not_become_a_scoped_absence() {
    let mut invalid = query();
    invalid.window = TickInterval {
        start: Tick::new(20),
        end: Tick::new(10),
    };
    assert_eq!(
        select_service(&[], &invalid, budget(0)),
        Err(SearchFailure::InvalidInput(SearchInputError::InvalidWindow))
    );
    invalid.window = window(10, 10);
    assert_eq!(
        select_service(&[], &invalid, budget(0)),
        Err(SearchFailure::InvalidInput(SearchInputError::InvalidWindow))
    );
    invalid.window = window(10, 20);
    invalid.traffic.clear();
    assert_eq!(
        select_service(&[], &invalid, budget(0)),
        Err(SearchFailure::InvalidInput(
            SearchInputError::InvalidTraffic
        ))
    );
    invalid.traffic = " grain".into();
    assert_eq!(
        select_service(&[], &invalid, budget(0)),
        Err(SearchFailure::InvalidInput(
            SearchInputError::InvalidTraffic
        ))
    );
}

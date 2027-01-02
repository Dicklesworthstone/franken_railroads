use super::{manifest::stub, railway::*};
use frr_net::{
    rights::{
        When,
        view::{Answer, Connectivity, Permission, Predicate},
    },
    schema::{
        EndpointBasis, FacilityId, InterchangeId, Jurisdiction, Restriction, RightId,
        rights::{
            OperatingAction::{Setout, Transit},
            TravelDirection,
        },
    },
};
use std::collections::BTreeSet;

fn us() -> Railway {
    Railway::new(Jurisdiction::Us)
}
fn rejected(answer: &Answer, why: Predicate, state: Permission) {
    assert!(answer.legs.is_empty());
    assert_eq!(answer.permission, state);
    assert!(
        answer
            .findings
            .iter()
            .any(|f| f.predicate == why && f.state == state && !f.repair.is_empty()),
        "{answer:?}"
    );
}
fn long(r: &mut Railway) {
    r.grant(2, 1, "us-first");
    r.grant(3, 2, "us-last");
}
fn confirmed(a: &Answer) {
    assert_eq!(a.permission, Permission::Supported);
    assert_eq!(a.legs.len(), 2);
    assert_eq!(a.legs[0].route, [directed(span(1))]);
    assert_eq!(a.legs[1].route, [directed(span(2))]);
    assert_eq!(a.legs[0].handoff, None);
    assert_eq!(a.legs[1].handoff, Some(InterchangeId::new_checked(2)));
    assert!(a.legs[1].handoff_evidence.contains(&proof("2 custody")));
    assert!(!a.legs[1].handoff_evidence.contains(&proof("2 connected")));
}

#[test]
fn rv_overhead_local_handoff() {
    let mut r = us();
    r.grant(1, 1, "us-short");
    let a = r.run(&freight(Transit), at(TEN));
    let b = r.run(&freight(Setout), at(TEN));
    assert_eq!(a.permission, Permission::Supported);
    assert_eq!(a.connectivity, Connectivity::Path(vec![directed(span(3))]));
    assert_eq!(a.connectivity, b.connectivity);
    assert_eq!(a.physical, b.physical);
    rejected(&b, Predicate::Local, Permission::OutsideScope);
    long(&mut r);
    r.change(1, 2, false, None);
    let adjacent = r.run(&freight(Setout), at(TEN));
    rejected(&adjacent, Predicate::Custody, Permission::Unresolved);
    assert_eq!(adjacent.adjacency.len(), 1);
    assert_eq!(
        adjacent.handoffs,
        BTreeSet::from([InterchangeId::new_checked(1)])
    );
    r.change(2, 2, true, None);
    let permitted = r.run(&freight(Setout), at(TEN));
    assert_eq!(permitted.handoffs.len(), 2);
    confirmed(&permitted);
}

#[test]
fn rv_diamond_no_handoff() {
    let mut r = us();
    r.grant(1, 1, "us-diamond");
    r.grant(2, 2, "us-short");
    let mut request = freight(Transit);
    request.endpoints = pair(4, 1);
    let result = r.run(&request, at(TEN));
    rejected(&result, Predicate::Continuation, Permission::Unresolved);
    assert_eq!(result.connectivity, Connectivity::Unresolved);
    assert!(result.handoffs.is_empty() && result.adjacency.is_empty());
    assert_eq!(result.physical.len(), 1);
    assert_eq!(result.physical[&RightId::new(1)], [directed(span(4))]);
}

fn mexico(name: &str) -> Railway {
    let mut r = Railway::new(Jurisdiction::Mx);
    r.grant(1, 1, name);
    r
}

#[test]
fn rv_paso_arrastre_swap() {
    let q = freight(Setout);
    let a = mexico("mx-paso").run(&q, at(TEN));
    let b = mexico("mx-arrastre").run(&q, at(TEN));
    for result in [&a, &b] {
        assert_eq!(result.permission, Permission::Supported);
        assert_eq!(result.legs.len(), 1);
        assert_eq!(result.legs[0].commercial, Some(q.carrier));
        assert_eq!(result.legs[0].from_to, q.endpoints);
    }
    let (paso, arrastre) = (&a.legs[0], &b.legs[0]);
    assert_eq!(paso.route, arrastre.route);
    assert_eq!(paso.operator, q.carrier);
    assert_eq!(arrastre.operator, party(2));
    assert_eq!(paso.haulage_cost_owner, None);
    assert_eq!(arrastre.haulage_cost_owner, Some(q.carrier));
    assert_ne!(paso.instrument, arrastre.instrument);
    assert_ne!(paso.rule, arrastre.rule);
}

#[test]
fn rv_short_overhead_vs_long_local() {
    let mut r = us();
    r.grant(1, 1, "us-short");
    long(&mut r);
    r.change(2, 2, true, None);
    let query = freight(Setout);
    let time = during(TEN, TEN + HOUR);
    let result = r.run(&query, time);
    confirmed(&result);
    let lengths = |answer: &Answer| {
        answer
            .legs
            .iter()
            .flat_map(|leg| &leg.route)
            .map(|d| d.span.length().get())
            .sum::<u64>()
    };
    let fast = r.run(&freight(Transit), time);
    assert_eq!(lengths(&fast), 17_000_000);
    assert_eq!(lengths(&result), 51_000_000);
    assert!(
        result
            .findings
            .iter()
            .any(|f| f.predicate == Predicate::Local && f.right == Some(RightId::new(1)))
    );
    let mut small = query;
    small.budget = 1;
    let capped = r.run(&small, time);
    assert!(capped.exhausted);
    rejected(&capped, Predicate::Budget, Permission::Unresolved);
}

#[test]
fn rv_handoff_removed_unresolved() {
    let mut r = us();
    r.grant(1, 1, "us-short");
    long(&mut r);
    let q = freight(Setout);
    let gap = r.run(&q, at(TEN));
    rejected(&gap, Predicate::Custody, Permission::Unresolved);
    let change = gap.adjacency.first().unwrap();
    assert_eq!(change.facility, FacilityId::new(2));
    assert!(gap.handoffs.is_empty());
    assert_eq!(
        change.evidence,
        [stub("us-first").claim(), stub("us-last").claim()]
    );
    r.change(2, 2, true, None);
    confirmed(&r.run(&q, at(TEN)));
}

#[test]
fn rv_expired_leg_named() {
    let mut r = us();
    r.grant(1, 1, "us-first");
    r.grant(2, 2, "us-expired");
    r.change(2, 2, true, None);
    let q = freight(Setout);
    // The negative receipt belongs to the expired request only.
    // Use the independently pinned active grant for the control.
    let mut active = us();
    long(&mut active);
    active.change(2, 2, true, None);
    let instant = during(TEN, TEN + 1);
    confirmed(&active.run(&q, instant));
    let result = r.run(&q, instant);
    rejected(&result, Predicate::Validity, Permission::OutsideScope);
    let expired = stub("us-expired");
    assert_eq!(expired.premise(), "outside");
    let failure = &result.findings[0];
    assert_eq!((failure.leg, failure.right), (1, Some(RightId::new(2))));
    assert_eq!(failure.evidence, BTreeSet::from([expired.claim()]));
}

#[test]
fn rv_validity_1000() {
    let mut r = us();
    r.grant(1, 1, "us-before");
    r.grant(2, 1, "us-after");
    let check = |when: When, id, key| {
        let a = r.run(&freight(Setout), when);
        assert_eq!(a.permission, Permission::Supported);
        assert_eq!(a.legs.len(), 1);
        assert_eq!(a.legs[0].right, RightId::new(id));
        assert_eq!(a.legs[0].rule, Some(stub(key).rule()));
        a
    };
    check(at(TEN - 1), 1, "us-before");
    check(during(TEN - HOUR, TEN), 1, "us-before");
    let edge = check(at(TEN), 2, "us-after");
    assert!(
        edge.findings
            .iter()
            .any(|f| f.right == Some(RightId::new(1)) && f.state == Permission::OutsideScope)
    );
    rejected(
        &r.run(&freight(Setout), during(TEN - 1, TEN + 1)),
        Predicate::Validity,
        Permission::OutsideScope,
    );
}

#[test]
fn rv_end_between_10_11_unresolved() {
    let mut r = us();
    r.grant(1, 1, "us-uncertain");
    let q = freight(Setout);
    let mut known = us();
    known.grant(1, 1, "us-before");
    assert_eq!(
        known.run(&q, during(TEN - HOUR, TEN)).permission,
        Permission::Supported
    );
    let leg = r.run(&q, during(TEN - 1, TEN + HOUR / 2));
    rejected(&leg, Predicate::Validity, Permission::Unresolved);
    assert_eq!(stub("us-uncertain").premise(), "end_time");
    rejected(
        &r.run(&q, at(TEN + HOUR)),
        Predicate::Validity,
        Permission::OutsideScope,
    );
}

#[test]
fn rv_destination_substitution() {
    // The producer's rights_record_rechecks_ledger_authority_and_entire_traversal
    // runs this same-address substitution through admitted test snapshots.
    let r = mexico("mx-paso");
    let mut q = freight(Setout);
    let time = during(TEN, TEN + HOUR);
    let yes = r.run(&q, time);
    assert_eq!(yes.permission, Permission::Supported);
    let witness = &yes.legs[0];
    assert_eq!(witness.route[0].direction, TravelDirection::Increasing);
    assert_eq!(witness.passage_length, Some(span(3).length()));
    assert!(witness.restrictions.contains(&Restriction::TrafficClass {
        allowed: vec![q.traffic.clone()]
    }));
    assert!(witness.restrictions.iter().any(|p| matches!(
        p,
        Restriction::EndpointRelation {
            basis: EndpointBasis::OperatingLeg,
            ..
        }
    )));
    assert!(
        witness
            .endpoint_constraints
            .iter()
            .any(|c| c.basis == EndpointBasis::Shipment && c.endpoints == q.endpoints)
    );
    q.endpoints.destination = FacilityId::new(5);
    let no = r.run(&q, time);
    assert_eq!(no.connectivity, yes.connectivity);
    assert_eq!(no.physical, yes.physical);
    rejected(&no, Predicate::LegEndpoints, Permission::OutsideScope);
    assert!(no.findings[0].evidence.contains(&stub("mx-paso").claim()));
}

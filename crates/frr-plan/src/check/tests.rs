#![cfg(test)]
use super::{
    flow::{FlowArc, FlowFault, FlowModel, FlowUnit},
    *,
};
use crate::schema::*;
use frr_core::{
    Digest,
    key::{EntityKey, ShipmentId, ShipperSiteId},
    time::{Tick, TickInterval},
};
mod fixtures;
use fixtures::*;

fn findings(body: &OperatingPlanBody, input: &CheckInput, family: Family) -> usize {
    let result = check(body, input, input.view);
    assert_eq!(result.fault, None);
    assert_eq!(result.passed, result.violations.is_empty());
    result
        .violations
        .iter()
        .filter(|v| v.constraint == family.constraint())
        .count()
}

#[test]
fn registry_drift() {
    let text = registry::CONSTRAINTS;
    assert_eq!(validate_constraints(text), Ok(13));
    let extra = format!(
        "{text}\n[[constraint]]\nid='orphan'\nfamily='Orphan'\ncheck='none'\ndata_owner='none'\n"
    );
    assert!(validate_constraints(&extra).unwrap_err().contains("orphan"));
    let (short, _) = text.rsplit_once("[[constraint]]").unwrap();
    assert!(validate_constraints(short).unwrap_err().contains("missing"));
    assert!(registry::parse(text, &Family::ALL[..12]).is_err());
    assert!(validate_constraints(&text.replace("family = \"Cars\"", "family = \"Crew\"")).is_err());
    eprintln!("orphan rule, unregistered checker, missing checker and swapped label rejected");
}

#[test]
fn registry_thirteen_rows() {
    let file: toml::Table = registry::CONSTRAINTS.parse().unwrap();
    let rows = file["constraint"].as_array().unwrap();
    assert_eq!(rows.len(), 13);
    for row in rows {
        for field in ["id", "family", "check", "data_owner"] {
            assert!(!row[field].as_str().unwrap().trim().is_empty());
        }
    }
    let keys: std::collections::BTreeSet<_> =
        Family::ALL.map(Family::constraint).into_iter().collect();
    assert_eq!(keys.len(), 13);
    eprintln!("13 distinct IDs, named checks and owners in §16.6");
}

#[test]
fn flow_cert_known_optimum() {
    let mut claim = flow();
    claim.solver_status = "unknown".into();
    let certified = claim.certify().unwrap();
    assert_eq!(certified.objective, 12);
    claim.potentials = Some(vec![0, 2, 3, 4]);
    assert_eq!(claim.certify(), Ok(certified));
    claim.potentials = Some(vec![0; 4]);
    assert!(matches!(claim.certify(), Err(FlowFault::ReducedCost(_))));
    eprintln!("four-node optimum 12 independent of solver status, both residual proofs agree");
}

#[test]
fn flow_cert_omitted_improving_column() {
    let mut claim = flow();
    claim.network.arcs.push(FlowArc {
        from: 0,
        to: 3,
        capacity: 3,
        unit_cost: 1,
    });
    assert_eq!(claim.certify(), Err(FlowFault::ModelMismatch));
    claim.submitted_model = claim.network.digest();
    assert_eq!(claim.certify(), Err(FlowFault::FlowCount));
    claim.flows.push(0);
    assert!(matches!(claim.certify(), Err(FlowFault::ImprovingCycle(_))));
    eprintln!(
        "omitted cheaper column detected as model mismatch, missing flow and residual improvement"
    );
}

#[test]
fn flow_cert_suboptimal_flow() {
    let mut claim = flow();
    claim.solver_status = "optimal".into();
    claim.flows = vec![0, 0, 3, 3];
    claim.objective = 21;
    let Err(FlowFault::ImprovingCycle(cycle)) = claim.certify() else {
        panic!("accepted cost 21")
    };
    assert_eq!(cycle.len(), 4);
    let saving: i64 = cycle
        .iter()
        .map(|s| claim.network.arcs[s.arc].unit_cost * if s.reverse { -1 } else { 1 })
        .sum();
    assert_eq!(saving, -3);
    let (body, mut input) = sample();
    input.flows.push(claim);
    assert_eq!(findings(&body, &input, Family::Conservation), 1);
    eprintln!("feasible, claimed optimal, rejected by residual cycle {cycle:?}");
}

#[test]
fn flow_cert_car_count_vs_mm() {
    let mut claim = flow();
    assert!(claim.certify().is_ok());
    claim.network.unit = FlowUnit::Millimetres;
    claim.network.demands = vec![-54_000, 0, 0, 54_000];
    for edge in &mut claim.network.arcs {
        edge.capacity = 53_999;
    }
    claim.submitted_model = claim.network.digest();
    claim.flows = vec![54_000, 54_000, 0, 0];
    claim.objective = 216_000;
    assert_eq!(claim.certify(), Err(FlowFault::Capacity { arc: 0 }));
    let (body, mut input) = sample();
    input.flows.push(claim);
    let r = check(&body, &input, View::Truth);
    assert_eq!(r.violations[0].magnitude, 1);
    assert_eq!(r.violations[0].unit.id().get(), 5633);
    eprintln!("three cars fit by count but exceed clear length by 1 mm");
}

#[test]
fn flow_cert_widened_objective() {
    let mut claim = flow();
    claim.network.arcs.truncate(2);
    claim.network.arcs[0].unit_cost = i64::MAX;
    claim.submitted_model = claim.network.digest();
    claim.flows.truncate(2);
    let exact = 3 * (i128::from(i64::MAX) + 2);
    assert_eq!(claim.certify(), Err(FlowFault::Objective { actual: exact }));
    claim.objective = exact;
    assert_eq!(claim.certify().unwrap().objective, exact);
    eprintln!("exact i128 objective {exact}");
}

#[test]
fn hazmat_positions() {
    let (body, mut input) = sample();
    let inspect = |i: &CheckInput| findings(&body, i, Family::HazmatPlacement);
    input.services[0].consist[5].position = Position::H1;
    assert_eq!(inspect(&input), 1);
    input.services[0].consist[5].position = Position::Ordinary;
    input.services[0].consist[6].position = Position::H1;
    assert!(check(&body, &input, View::Truth).passed);
    for (i, kind) in [
        (5, Position::H2),
        (7, Position::H2),
        (2, Position::Occupied),
    ] {
        input.services[0].consist[i].position = kind;
        assert_eq!(inspect(&input), 1);
        input.services[0].consist[i].position = Position::Ordinary;
    }
    input.services[0].consist.truncate(4);
    input.services[0].consist[3].position = Position::H1;
    assert_eq!(inspect(&input), 1);
    assert!(check(&body, &input, View::Truth).hazmat_refusal().is_none());
    input.view = View::Belief {
        rev: CheckViewRef(Digest::hash(b"delivered")),
    };
    assert_eq!(
        check(&body, &input, input.view)
            .hazmat_refusal()
            .unwrap()
            .raw(),
        405
    );
    eprintln!(
        "synthetic placement positions 5/6, both neighbors, occupied reset, short train, RC-405 on proposal only"
    );
}

#[test]
fn length_meet() {
    let (mut body, input) = sample();
    assert!(check(&body, &input, View::Truth).passed);
    body.services[0].max_length_mm += 1_000;
    let r = check(&body, &input, View::Truth);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].constraint, Family::TrainLength.constraint());
    assert_eq!(r.violations[0].magnitude, 1_000);
    eprintln!("2,000 m fits the siding, 2,001 m exceeds it by 1,000 mm");
}

#[test]
fn length_yard_tracks() {
    let (body, original) = sample();
    for slot in [0, 2] {
        let mut input = original.clone();
        input.services[0].clearances[slot].clear_mm = 1_999_999;
        assert_eq!(findings(&body, &input, Family::TrainLength), 1);
        input.services[0].clearances.remove(slot);
        assert_eq!(findings(&body, &input, Family::TrainLength), 1);
    }
    eprintln!("both departure and receiving tracks require evidence with sufficient length");
}

#[test]
fn locomotive_family() {
    let (mut body, input) = sample();
    let one = |change: fn(&mut ServiceFacts)| {
        let mut i = input.clone();
        change(&mut i.services[0]);
        assert_eq!(findings(&body, &i, Family::Locomotives), 1);
    };
    one(|s| s.route[0].classes = vec![7]);
    one(|s| s.route[1].distributed_power = false);
    one(|s| s.duties[0].fuel_range_mm = 44_999_999);
    one(|s| s.duties[0].inspection_due = Tick::new(4_999));
    one(|s| s.duties[0].shop = vec![span(4_999, 5_001)]);
    assert!(check(&body, &input, View::Truth).passed);
    body.power.fueling.clear();
    assert_eq!(findings(&body, &input, Family::Locomotives), 1);
    eprintln!(
        "class, DP, range, inspection and shop, adjacent windows pass, omitting the actual stop exhausts fuel"
    );
}

#[test]
fn cars_m1_suitability() {
    let (body, mut input) = sample();
    let order = CarOrder {
        id: OrderId(Digest::hash(b"one boxcar")),
        site: ShipperSiteId::new_checked(90),
        shipment: ShipmentId::new_checked(1),
        car_type: 22,
        count: 1,
        window: (Tick::ZERO, Tick::new(100)),
        suitability: None,
    };
    let car = input.services[0].consist[1].key;
    input.assignments.push(Assignment {
        car,
        car_type: 22,
        commodity: 10,
        order,
    });
    input.suitability.extend([(22, 11), (21, 10)]);
    assert_eq!(findings(&body, &input, Family::Cars), 1);
    input.suitability.push((22, 10));
    assert!(check(&body, &input, View::Truth).passed);
    input.assignments[0].order.suitability =
        Some(SuitabilityRulesRef(Digest::hash(b"conditioning")));
    assert_eq!(findings(&body, &input, Family::Cars), 1);
    input.assignments[0].order = order;
    input.assignments.push(Assignment {
        car: entity(3, 2),
        car_type: 22,
        commodity: 10,
        order,
    });
    assert_eq!(findings(&body, &input, Family::Cars), 1);
    eprintln!("M1 uses the exact commodity/type pair and respects named rules and order quantity");
}

#[test]
fn interchange_window() {
    let (body, mut input) = sample();
    let first = Delivery {
        train: entity(2, 1),
        at: Tick::new(70_000),
        window: span(100, 10_000),
        track: TrackId::new_checked(5),
        clear_mm: 200_000,
        occupied_mm: 36_000,
        length_mm: 164_000,
    };
    let mut second = first.clone();
    second.train = entity(2, 2);
    second.at = Tick::new(100);
    second.occupied_mm += 1;
    input.handoffs = vec![first, second];
    let r = check(&body, &input, View::Truth);
    assert_eq!(r.violations.len(), 2);
    assert_eq!(
        r.violations[0].repair_hint,
        Some(super::RepairHint::Shift {
            by: Tick::new(-60_001)
        })
    );
    assert_eq!(r.violations[1].magnitude, 1);
    assert_eq!(r.violations[1].unit.id().get(), 5633);
    input.handoffs[0].at = Tick::new(9_999);
    input.handoffs[1].occupied_mm -= 1;
    assert!(check(&body, &input, View::Truth).passed);
    input.handoffs[1].occupied_mm = u64::MAX;
    assert_eq!(
        check(&body, &input, View::Truth).fault,
        Some(CheckFault::MagnitudeOverflow)
    );
    eprintln!("one minute late, one mm over capacity, nearest valid tick, exact fit and overflow");
}

#[test]
fn customer_commitment() {
    let (mut body, mut input) = sample();
    body.locals.push(local());
    input.commitments.push(CustomerCommitment {
        customer: entity(10, 90),
        site: ShipperSiteId::new_checked(90),
        service: ServiceSymbol::new(3),
        days_per_week: 3,
        window: (week(1_000), week(3_000)),
    });
    assert_eq!(findings(&body, &input, Family::Customer), 1);
    input.commitments[0].days_per_week = 2;
    assert!(check(&body, &input, View::Truth).passed);
    input.commitments[0].window.0 = week(1_001);
    assert_eq!(findings(&body, &input, Family::Customer), 1);
    input.commitments[0].window.0 = week(604_799_999);
    assert!(check(&body, &input, View::Truth).passed);
    body.locals[0].stops[0].window.1 = week(3_001);
    assert_eq!(findings(&body, &input, Family::Customer), 1);
    eprintln!("two distinct service days, commitment of three, inclusive fit and week wrap");
}

#[test]
fn conservation_one_trip_plan() {
    let (body, mut input) = sample();
    let trip = TripPlan {
        car: entity(3, 1),
        shipment: ShipmentId::new_checked(4),
        legs: vec![],
        planned_delivery: Tick::new(4_000),
        built_at: input.frontier,
        plan: body.reference(),
        revision: 1,
        promise: ServicePromiseId(99),
    };
    input.active_trips.push(trip.clone());
    input.flows.push(flow());
    assert!(check(&body, &input, View::Truth).passed);
    input.active_trips.push(TripPlan {
        revision: 2,
        ..trip
    });
    input.flows[0].flows[0] -= 1;
    let receipt = check(&body, &input, View::Truth);
    assert_eq!(findings(&body, &input, Family::Conservation), 2);
    assert_eq!(receipt.violations[0].magnitude, 1);
    assert!(receipt.violations[0].objects.is_empty());
    assert_eq!(receipt.violations[1].objects, [entity(3, 1)]);
    eprintln!("both independent violations retained, unbalanced node and double-booked active car");
}

#[test]
fn blocking_selector_one_block() {
    let mut seed = 0x0409_6001_u32;
    let mut passed = 0;
    for case in 0..1_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let (mut body, mut input) = with_blocks();
        let choices = seed & 3;
        for (i, rule) in body.blocking.rules.iter_mut().enumerate() {
            if choices & (1 << i) == 0 {
                match (seed >> 4) % 3 {
                    0 => rule.traffic.commodity_groups[0] = 9,
                    1 => rule.traffic.car_types[0] = 77,
                    _ => rule.traffic.destinations[0] = NodeRef::Yard(YardId::new(9)),
                }
            }
        }
        let orphan = seed & 4 != 0;
        if orphan {
            body.blocking.carried_by.remove((seed as usize >> 8) & 1);
        }
        let extra_yard = seed & 0x1800 == 0;
        if extra_yard {
            input.traffic[0].path.push(YardId::new(2));
        }
        let expected = choices.count_ones() == 1 && !orphan && !extra_yard;
        let receipt = check(&body, &input, View::Truth);
        assert_eq!(
            receipt.passed, expected,
            "case {case}, bits {seed:x}, {receipt:?}"
        );
        assert!(
            receipt
                .violations
                .iter()
                .all(|v| v.constraint == Family::Blocking.constraint())
        );
        passed += usize::from(expected);
    }
    assert!((1..1000).contains(&passed));
    let (mut body, input) = with_blocks();
    body.blocking.rules.pop();
    assert!(check(&body, &input, View::Truth).passed);
    let mut incomplete = body.clone();
    incomplete.services[0].stops[1].work.remove(0);
    assert!(findings(&incomplete, &input, Family::Blocking) > 0);
    let mut incomplete = body.clone();
    incomplete.services[0].stops[0].boarding_cutoffs.remove(0);
    assert!(findings(&incomplete, &input, Family::Blocking) > 0);
    body.services[0].blocks[0].picked_up = NodeRef::Yard(YardId::new(2));
    assert!(findings(&body, &input, Family::Blocking) > 0);
    eprintln!(
        "{passed}/1000 valid draws, independent mask oracle checks carrier, destination, type, commodity and all yards"
    );
}

#[test]
fn views_belief_vs_truth() {
    let (body, mut belief) = sample();
    belief.view = View::Belief {
        rev: CheckViewRef(Digest::hash(b"reported")),
    };
    belief.services[0].clearances[1].clear_mm = 2_100_000;
    let pass = check(&body, &belief, belief.view);
    assert_eq!(pass.disposition(), Disposition::Passed);
    assert!(pass.for_publication(&body, &belief).is_none());
    let mut truth = belief.clone();
    truth.view = View::Truth;
    truth.services[0].clearances[1].clear_mm = 1_900_000;
    let result = check(&body, &truth, View::Truth);
    assert_eq!(result.disposition(), Disposition::InfeasibleOutcome);
    assert_eq!(result.violations[0].magnitude, 100_000);
    assert_eq!(
        check(&body, &truth, belief.view).fault,
        Some(CheckFault::StaleInput)
    );
    truth.view = belief.view;
    assert_eq!(
        check(&body, &truth, truth.view).disposition(),
        Disposition::ProposalRefusal
    );
    assert_eq!(check(&body, &belief, belief.view), pass);
    eprintln!("CF-02 proposal accepts 2100 m, evaluator records a 100 m shortfall on truth only");
}

#[test]
fn receipt_binding() {
    let (body, input) = sample();
    let issued = check(&body, &input, View::Truth);
    assert_eq!(
        issued.for_publication(&body, &input).unwrap().plan,
        body.digest()
    );
    let different = |b: &OperatingPlanBody, i: &CheckInput| {
        let other = check(b, i, i.view);
        assert!(other.passed, "{other:?}");
        assert_ne!(issued.digest(), other.digest());
        assert!(issued.for_publication(b, i).is_none());
        other
    };
    let mut b = body.clone();
    b.services[0].max_length_mm -= 1;
    different(&b, &input);
    let mut i = input.clone();
    i.view = View::Belief {
        rev: CheckViewRef(Digest::hash(b"rev1")),
    };
    let previous = different(&body, &i);
    i.view = View::Belief {
        rev: CheckViewRef(Digest::hash(b"rev2")),
    };
    assert_ne!(different(&body, &i).digest(), previous.digest());
    let (mut b, mut i) = sample();
    b.expected_incumbent.version += 1;
    assert_eq!(check(&b, &i, i.view).fault, Some(CheckFault::StaleInput));
    i.incumbent = b.expected_incumbent;
    different(&b, &i);
    let (mut b, mut i) = sample();
    i.activation = Tick::new(201);
    b.activation = ActivationPolicy::AtTick(i.activation);
    assert_eq!(check(&b, &i, i.view).fault, Some(CheckFault::StaleInput));
    i.activation_policy = b.activation;
    different(&b, &i);
    let mut i = input.clone();
    i.services[0].clearances[1].clear_mm += 1;
    different(&body, &i);
    i.services[0].clearances[1].clear_mm -= 2;
    let mut forged = check(&body, &i, i.view);
    assert!(!forged.passed);
    forged.passed = true;
    forged.violations.clear();
    assert!(forged.for_publication(&body, &i).is_none());
    i.frontier = i.activation;
    assert_eq!(check(&body, &i, i.view).fault, Some(CheckFault::StaleInput));
    eprintln!(
        "PO-PLAN-9 publication rechecked exact body, revision, incumbent, activation, input and forged success"
    );
}

#[test]
fn violation_order_deterministic() {
    let (body, mut input) = sample();
    let facts = &mut input.services[0];
    for (i, c) in facts.clearances.iter_mut().rev().enumerate() {
        c.clear_mm = 1_999_990 + u64::try_from(i).unwrap();
    }
    facts.consist[2].position = Position::H1;
    facts.consist[4].position = Position::H1;
    facts.consist.swap(2, 4);
    let receipt = check(&body, &input, input.view);
    assert_eq!(receipt.violations.len(), 5);
    assert!(receipt.violations.windows(2).all(
        |w| (w[0].constraint, w[0].objects.first()) <= (w[1].constraint, w[1].objects.first())
    ));
    let bytes = serde_json::to_vec(&receipt).unwrap();
    for _ in 0..100 {
        assert_eq!(
            serde_json::to_vec(&check(&body, &input, input.view)).unwrap(),
            bytes
        );
    }
    eprintln!("five findings, reverse car order, sorted keys, 100 byte-identical reruns");
}

#[test]
fn weekly_shop_work_reaches_the_assigned_engine() {
    let (mut body, mut input) = sample();
    let window = ShopWindow {
        shop: NodeRef::Yard(YardId::new(2)),
        from: week(5_000),
        to: week(6_000),
        sets: 1,
    };
    body.power.shop.push(window);
    assert_eq!(findings(&body, &input, Family::Locomotives), 1);
    input.shop_bookings.push(ShopBooking {
        declaration: window,
        interval: span(5_000, 6_000),
        sets: vec![vec![entity(7, 10)]],
    });
    assert!(check(&body, &input, View::Truth).passed);
    body.power.shop[0].from = week(4_999);
    input.shop_bookings[0].declaration = body.power.shop[0];
    input.shop_bookings[0].interval = span(4_999, 6_000);
    assert_eq!(findings(&body, &input, Family::Locomotives), 1);
    input.shop_bookings[0].sets[0][0] = entity(7, 11);
    assert!(check(&body, &input, View::Truth).passed);
    input.shop_bookings[0].sets.clear();
    assert_eq!(findings(&body, &input, Family::Locomotives), 1);
    eprintln!(
        "weekly shop declaration needs resolved sets, adjacent window passes, same-engine overlap fails"
    );
}

#[test]
fn incomplete_inputs_and_cross_family_findings() {
    let (mut body, mut input) = sample();
    let mut missing = input.clone();
    missing.services.clear();
    assert_eq!(findings(&body, &missing, Family::Rights), 1);
    body.services[0].max_gross_kg = 1_049_999;
    body.services[0]
        .crew_districts
        .push(frr_crew::hos::CrewDistrictId(7));
    input.services[0].authorized.pop();
    body.standards.push(ConnectionStandard {
        yard: YardId::new(1),
        inbound: ServiceSelector::Any,
        outbound: ServiceSelector::Any,
        min_ms: Tick::new(-1),
        basis: StandardBasis::Declared {
            why: "negative dwell".into(),
        },
    });
    let resource = ResourceRef::Power(entity(7, 10));
    input.supply.push(Supply {
        resource,
        window: span(100, 5_000),
        quantity: 1,
    });
    input.claims.push(ResourceClaim {
        resource,
        from: Tick::new(200),
        to: Tick::new(500),
        qty: 2,
        by: ClaimSource::Commitment(CommitmentRef(Digest::hash(b"power"))),
    });
    let result = check(&body, &input, View::Truth);
    let mut expected = vec![
        Family::Rights,
        Family::TonnageAndPower,
        Family::Connections,
        Family::Crew,
        Family::DatedResourceOccupancy,
    ]
    .into_iter()
    .map(Family::constraint)
    .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(
        result
            .violations
            .iter()
            .map(|v| v.constraint)
            .collect::<Vec<_>>(),
        expected
    );
    assert!(result.violations.iter().all(|v| v.magnitude == 1));
    eprintln!("every additional registry dispatch reaches the static service or resource guard");
}

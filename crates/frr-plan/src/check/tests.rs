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

mod dated;
mod rights;

use super::{
    connections::{ConnectionFault, ExpansionFault},
    dated::{DatedReceipt, GraphFault, ScheduleFault, rights::Predicate},
    itinerary::{ItineraryFault, LegFault},
};
use dated::{Clock, DAY, MIN, Route, at, block, body, horizon, label, rail};
use frr_core::time::CalendarFault;
use frr_net_schema::{EndpointBasis, FacilityId, Restriction, ValidBasis, rights::RightsPredicate};

fn expansion_fault(b: &OperatingPlanBody) -> ScheduleFault {
    let clock = Clock::new(false);
    let pin = clock.pin(AmbiguityRule::Refuse);
    expand_runs(b, horizon(), &pin)
        .err()
        .expect("invalid template must fail")
}

#[test]
fn expand_missing_pickup_cutoff() {
    let mut b = body(1);
    b.services[0].stops[0].boarding_cutoffs.clear();
    assert_eq!(
        expansion_fault(&b),
        ScheduleFault::Expansion(ExpansionFault::MissingCutoff {
            stop: 0,
            block: block(0)
        })
    );
    eprintln!("missing pickup row identifies stop zero and block one");
}
#[test]
fn expand_duplicate_pickup_cutoff() {
    let mut b = body(1);
    b.services[0].stops[0]
        .boarding_cutoffs
        .push((block(0), label(460)));
    assert_eq!(
        expansion_fault(&b),
        ScheduleFault::Expansion(ExpansionFault::DuplicateCutoff {
            stop: 0,
            block: block(0)
        })
    );
    eprintln!("two different cutoffs for one pickup are ambiguous");
}
#[test]
fn expand_cutoff_after_departure() {
    let mut b = body(1);
    b.services[0].stops[0].boarding_cutoffs[0].1 = week(480 * 60_000 + 1);
    assert_eq!(
        expansion_fault(&b),
        ScheduleFault::Expansion(ExpansionFault::AfterDeparture {
            stop: 0,
            block: block(0)
        })
    );
    eprintln!("one millisecond late cannot roll back a week");
}

#[test]
fn expand_week_rollover() {
    let mut b = body(1);
    let clock = Clock::new(false);
    let pin = clock.pin(AmbiguityRule::Refuse);
    let s = &mut b.services[0];
    s.days = 64;
    s.stops[0].depart = label(6 * 1440 + 1410);
    s.stops[0].boarding_cutoffs[0].1 = label(6 * 1440 + 1380);
    s.stops[1].depart = label(90);
    let runs = expand_runs(&b, span(7 * DAY, 7 * DAY + 1), &pin).unwrap();
    assert_eq!(runs.occurrences().len(), 1);
    let r = &runs.occurrences()[0];
    let issued = RunOccurrence::from(r);
    assert_eq!(
        issued.boarding_cutoffs,
        [(0, block(0), Tick::new(6 * DAY + 1380 * MIN))]
    );
    assert_eq!(r.stops[0].departure(), Tick::new(6 * DAY + 1410 * MIN));
    assert_eq!(r.stops[1].departure(), Tick::new(7 * DAY + 90 * MIN));
    assert_eq!(issued.run.date, ServiceDate::new(6));
    eprintln!("Sunday 23:00 and 23:30 retain Sunday service date into Monday 01:30");
}
#[test]
fn expand_dst_ambiguity() {
    let mut b = body(1);
    let clock = Clock::new(true);
    let s = &mut b.services[0];
    s.days = 64;
    s.stops[0].depart = label(6 * 1440 + 180);
    s.stops[0].boarding_cutoffs[0].1 = label(6 * 1440 + 90);
    s.stops[1].depart = label(6 * 1440 + 240);
    let range = span(6 * DAY, 7 * DAY);
    for (rule, minute) in [
        (AmbiguityRule::EarlierInstant, 90),
        (AmbiguityRule::LaterInstant, 150),
    ] {
        let pin = clock.pin(rule);
        let runs = expand_runs(&b, range, &pin).unwrap();
        let r = &runs.occurrences()[0];
        assert_eq!(
            r.stops[0].cutoff(block(0)),
            Some(Tick::new(6 * DAY + minute * MIN))
        );
        assert_eq!(r.calendar, clock.epoch.calendar_rules());
        assert_eq!(r.local_time_rule, rule);
    }
    let pin = clock.pin(AmbiguityRule::Refuse);
    assert_eq!(
        expand_runs(&b, range, &pin).err(),
        Some(ScheduleFault::Expansion(ExpansionFault::Calendar(
            CalendarFault::AmbiguousLocalTime
        )))
    );
    eprintln!("both occurrences of 01:30 resolved under their own policy, Refuse rejects");
}

fn walk(c: &Route) -> Result<DatedReceipt, ItineraryFault> {
    let graph = c.graph().unwrap();
    check_itinerary(&c.trip, &graph, &c.witnesses)
}
fn boarding_error(index: usize, error: ConnectionFault) -> ItineraryFault {
    ItineraryFault::Leg {
        index,
        cause: LegFault::Boarding(error),
    }
}

#[test]
fn connection_0940_refused() {
    let mut c = Route::new(2);
    c.arrivals[0] = at(580);
    // The proposal still claims 09:30. It cannot supply the graph's arrival.
    assert_eq!(
        walk(&c),
        Err(ItineraryFault::Leg {
            index: 0,
            cause: LegFault::WrongTimes
        })
    );
    c.trip.legs[0].planned_arrive = at(580);
    assert_eq!(
        walk(&c),
        Err(boarding_error(
            1,
            ConnectionFault::Missed {
                ready: at(595),
                cutoff: at(590)
            }
        ))
    );
    c.transfers[0].standard = frr_core::quantity::DurationMs::new(600_000);
    assert_eq!(c.graph().err(), Some(GraphFault::InvalidTransfer(0)));
    eprintln!("09:40 + 15 minutes misses 09:50 and shortening the published standard fails");
}
#[test]
fn connection_0930_passes() {
    let mut c = Route::new(2);
    assert_eq!(walk(&c).unwrap().runs.len(), 2);
    c.transfers[0].handoff.as_mut().unwrap().eligible_at = at(591);
    assert_eq!(
        walk(&c),
        Err(boarding_error(
            1,
            ConnectionFault::Missed {
                ready: at(591),
                cutoff: at(590)
            }
        ))
    );
    eprintln!("09:30 + 15 passes, later interline release at 09:51 blocks boarding");
}
#[test]
fn connection_equal_tick_witness() {
    let mut c = Route::new(2);
    c.arrivals[0] = at(575);
    c.trip.legs[0].planned_arrive = at(575);
    let unproven = Err(boarding_error(1, ConnectionFault::UnprovenOrder));
    assert_eq!(walk(&c), unproven);
    c.ordered();
    assert!(walk(&c).is_ok());
    c.orders[0].ready_event.oseq = 3;
    assert_eq!(walk(&c), unproven);
    c.orders[0].ready_event.oseq = 1;
    c.orders[0].car = entity(3, 19);
    assert_eq!(walk(&c), unproven);
    eprintln!("09:50 equality needs strict event order on the same car and boarding");
}
#[test]
fn connection_ready_car_evidence() {
    let mut c = Route::new(1);
    c.release.ready = at(471);
    assert_eq!(
        walk(&c),
        Err(boarding_error(
            0,
            ConnectionFault::Missed {
                ready: at(471),
                cutoff: at(470)
            }
        ))
    );
    eprintln!("evidenced ready at 07:51 misses the 07:50 pickup");
}

#[test]
fn itinerary_substituted_version() {
    let mut c = Route::new(1);
    c.trip.plan.digest = Digest::hash(b"replaced plan");
    assert_eq!(walk(&c), Err(ItineraryFault::WrongPlan));
    eprintln!("the same plan ID and version cannot stand for a different body");
}
#[test]
fn itinerary_changed_car_or_shipment() {
    let mut c = Route::new(1);
    c.trip.car = entity(3, 99);
    assert_eq!(walk(&c), Err(ItineraryFault::WrongRelease));
    c.trip.car = c.release.car;
    c.trip.shipment = ShipmentId::new_checked(123);
    assert_eq!(walk(&c), Err(ItineraryFault::WrongRelease));
    eprintln!("release binds car and shipment independently");
}
#[test]
fn itinerary_passed_cutoff() {
    let mut c = Route::new(1);
    c.trip.built_at = at(475);
    assert_eq!(
        walk(&c),
        Err(boarding_error(
            0,
            ConnectionFault::Missed {
                ready: at(475),
                cutoff: at(470)
            }
        ))
    );
    eprintln!("the fast train still at the platform is already closed");
}
#[test]
fn itinerary_substituted_cutoff() {
    let mut c = Route::new(2);
    let graph = c.graph().unwrap();
    c.trip.legs[1].cutoff = at(600);
    assert_eq!(
        check_itinerary(&c.trip, &graph, &c.witnesses),
        Err(boarding_error(
            1,
            ConnectionFault::SubstitutedCutoff { expected: at(590) }
        ))
    );
    c.trip.legs[1].cutoff = at(590);
    c.trip.legs[1].block = block(0);
    assert_eq!(
        check_itinerary(&c.trip, &graph, &c.witnesses),
        Err(ItineraryFault::Leg {
            index: 1,
            cause: LegFault::WrongBlock
        })
    );
    eprintln!("10:00 departure and another block both fail against frozen 09:50");
}

#[test]
fn itinerary_empty_legs() {
    let mut c = Route::new(0);
    assert_eq!(walk(&c), Err(ItineraryFault::NoLocalService));
    c.make_local();
    assert!(walk(&c).unwrap().runs.is_empty());
    let saved = c.local.unwrap();
    c.local.as_mut().unwrap().stop = 1;
    assert_eq!(c.graph().err(), Some(GraphFault::InvalidLocal));
    c.local = Some(saved);
    c.local.as_mut().unwrap().completion.window.1 = Tick::new(3_001);
    assert_eq!(c.graph().err(), Some(GraphFault::InvalidLocal));
    c.local = Some(saved);
    c.local.as_mut().unwrap().completion.to = YardId::new(3);
    assert_eq!(walk(&c), Err(ItineraryFault::WrongDestination));
    eprintln!(
        "only declared local pickup and delivery within the resolved industry window can replace train legs"
    );
}
#[test]
fn itinerary_interline_handoff() {
    let mut c = Route::new(2);
    let invalid = Err(ItineraryFault::Leg {
        index: 1,
        cause: LegFault::InvalidHandoff,
    });
    assert!(walk(&c).is_ok());
    c.transfers[0].handoff.as_mut().unwrap().to = rail(6);
    assert_eq!(walk(&c), invalid);
    c.transfers[0].handoff = None;
    assert_eq!(walk(&c), invalid);
    eprintln!("second carrier must match the authorized handoff and both operating rows");
}
#[test]
fn itinerary_earlier_version_leg() {
    let mut c = Route::new(2);
    c.retain();
    let receipt = walk(&c).unwrap();
    assert_eq!(receipt.runs[0].plan, c.prior.as_ref().unwrap().reference());
    assert_eq!(receipt.runs[1].plan, c.body.reference());
    c.witnesses[0].carry = None;
    assert_eq!(
        walk(&c),
        Err(ItineraryFault::Leg {
            index: 0,
            cause: LegFault::WrongVersion
        })
    );
    c.carry.as_mut().unwrap().issued_by.digest = Digest::hash(b"forged disposition");
    assert!(matches!(c.graph(), Err(GraphFault::InvalidCarry(_))));
    c.carry = None;
    assert!(matches!(c.graph(), Err(GraphFault::UnknownRun(_))));
    eprintln!("retained leg requires both indexed disposition and exact earlier body");
}

#[test]
fn itinerary_receipt_pins() {
    let mut c = Route::new(2);
    let original = walk(&c).unwrap();
    assert_eq!(original.checked.itinerary, c.trip.digest());
    assert_eq!(original.checked.issued_by, c.body.reference());
    assert_eq!(original.checked.input, c.cut);
    assert_eq!(walk(&c).unwrap(), original);
    c.trip.revision += 1;
    assert_ne!(walk(&c).unwrap().digest, original.digest);
    c.trip.revision -= 1;
    c.cut = dated::cut(2);
    assert_ne!(walk(&c).unwrap().digest, original.digest);
    c.cut = dated::cut(1);
    c.body.services[0].max_length_mm += 1;
    c.trip.plan = c.body.reference();
    let revised = walk(&c).unwrap();
    assert_eq!(
        revised.checked.issued_by.version,
        original.checked.issued_by.version
    );
    assert_ne!(
        revised.checked.issued_by.digest,
        original.checked.issued_by.digest
    );
    assert_ne!(revised.digest, original.digest);
    c.rights[0].traversals[0].power.key = entity(7, 9);
    assert_ne!(walk(&c).unwrap().digest, revised.digest);
    eprintln!("trip, cut, full issuer and operating resource proof change receipt independently");
}

#[test]
fn itinerary_linear_time() {
    for n in [10, 100, 1_000] {
        let c = Route::new(n);
        let graph = c.graph().unwrap();
        let result = check_itinerary(&c.trip, &graph, &c.witnesses).unwrap();
        assert_eq!(result.legs_visited, n as usize);
        assert_eq!(result.runs.len(), n as usize);
        assert_eq!(
            result.runs.last().unwrap().run,
            c.trip.legs.last().unwrap().run
        );
        eprintln!(
            "prepared graph, {n} legs, {} indexed proof visits",
            result.legs_visited
        );
    }
}

#[test]
fn rights_instruments() {
    for (host, id) in [(false, 1_u32), (true, 7)] {
        let mut c = rights::instrument(host);
        let graph = c.graph().unwrap();
        let [debit] = graph.admission(0).unwrap().debits.as_slice() else {
            panic!("one span, one debit")
        };
        assert_eq!(debit.carrier, rail(id));
        assert_eq!(
            debit.crew.resource,
            ResourceRef::Employee(entity(8, u64::from(id)))
        );
        assert_eq!(
            debit.power.resource,
            ResourceRef::Power(entity(7, u64::from(id)))
        );
        assert_eq!(debit.crew.by, ClaimSource::Occurrence(c.trip.legs[0].run));
        assert_eq!(debit.power.by, debit.crew.by);
        c.rights[0].traversals[0].power.operator = rail(99);
        rights::expect(&c, Predicate::Assignment);
    }
    let mut c = rights::instrument(false);
    rights::pickup(&mut c);
    rights::expect(&c, Predicate::Access(RightsPredicate::LocalScope));
    let mut c = rights::instrument(true);
    rights::expire(&mut c, -1);
    rights::expect(&c, Predicate::Coverage(frr_claim::Membership::Inactive));
    assert!(matches!(c.graph(), Err(GraphFault::Rights(_))));
    eprintln!(
        "trackage debits tenant 1, haulage debits host 7, overhead pickup and pre-entry expiry refused"
    );
}

#[test]
fn rights_at_traversal_tick() {
    let mut c = rights::instrument(false);
    rights::expire(&mut c, 0);
    rights::expect(&c, Predicate::Coverage(frr_claim::Membership::Inactive));
    rights::expire(&mut c, 1);
    assert!(rights::check(&c).is_ok());
    c.rights[0].traversals[0].window.end = Tick::new(at(480).get() + 2);
    rights::expect(&c, Predicate::Coverage(frr_claim::Membership::Inactive));
    c.rights[0].traversals[0].validity.end_basis = ValidBasis::Unknown;
    rights::expect(&c, Predicate::EndBasis);
    let mut c = rights::instrument(false);
    c.rights[0].traversals[0].validity.start_basis = ValidBasis::Unknown;
    rights::expect(&c, Predicate::StartBasis);
    c.rights[0].traversals[0].traffic = "coal".into();
    rights::expect(&c, Predicate::Access(RightsPredicate::Traffic));
    eprintln!(
        "the complete half-open traversal must have two evidenced bounds and the right traffic class"
    );
}

#[test]
fn rights_endpoint_relation() {
    let mut c = rights::instrument(false);
    rights::local_industry(&mut c);
    assert!(rights::check(&c).is_ok());
    c.rights[0].traversals[0].restrictions = vec![Restriction::LocalServiceOnly {
        industries: std::collections::BTreeSet::from([FacilityId::new(90)]),
    }];
    rights::expect(&c, Predicate::Access(RightsPredicate::LocalScope));
    let mut c = rights::instrument(true);
    let (a, b) = (c.rights[0].origin.point, c.rights[0].destination.point);
    let relation = |origin, destination| Restriction::EndpointRelation {
        basis: EndpointBasis::OperatingLeg,
        origin,
        destination,
    };
    c.rights[0].traversals[0].restrictions = vec![relation(a, b)];
    assert!(rights::check(&c).is_ok());
    c.rights[0].traversals[0].restrictions = vec![relation(b, a)];
    rights::expect(
        &c,
        Predicate::Access(RightsPredicate::EndpointRelation(
            EndpointBasis::OperatingLeg,
        )),
    );
    c.rights[0].origin.stop = NodeRef::Yard(YardId::new(5));
    rights::expect(&c, Predicate::Access(RightsPredicate::LegEndpoints));
    eprintln!(
        "industry and ordered endpoint tests use the service's own stop and facility mapping"
    );
}

#[test]
fn rights_shipment_and_operating_endpoints_are_independent() {
    use frr_net_schema::rights::{EndpointPair, OperatingLeg};

    let mut c = Route::new(2);
    let origin = c.rights[0].origin;
    let interchange = c.rights[0].destination;
    let destination = c.rights[1].destination;
    let relation = |basis, destination| Restriction::EndpointRelation {
        basis,
        origin: origin.point,
        destination,
    };
    let leg = relation(EndpointBasis::OperatingLeg, interchange.point);
    let freight = relation(EndpointBasis::Shipment, destination.point);
    c.rights[0].traversals[0].restrictions = vec![leg, freight];
    rights::expect(
        &c,
        Predicate::Access(RightsPredicate::EndpointMapping(EndpointBasis::Shipment)),
    );

    c.rights[0].shipment = Some((origin, destination));
    rights::expect(&c, Predicate::Access(RightsPredicate::ShipmentEndpoints));
    let t = &mut c.rights[0].traversals[0];
    let mut spec = t.leg.spec().clone();
    spec.shipment_endpoints = Some(EndpointPair {
        origin: origin.facility,
        destination: destination.facility,
    });
    t.leg = OperatingLeg::new(spec, t.leg.permission().clone()).unwrap();
    assert!(walk(&c).is_ok());

    for (index, basis, wrong) in [
        (0, EndpointBasis::OperatingLeg, destination.point),
        (1, EndpointBasis::Shipment, interchange.point),
    ] {
        let original = std::mem::replace(
            &mut c.rights[0].traversals[0].restrictions[index],
            relation(basis, wrong),
        );
        rights::expect(
            &c,
            Predicate::Access(RightsPredicate::EndpointRelation(basis)),
        );
        assert!(matches!(c.graph(), Err(GraphFault::Rights(_))));
        c.rights[0].traversals[0].restrictions[index] = original;
    }
    eprintln!("the first train ends at the interchange, the shipment continues to the second yard");
}

#[test]
fn contingent_run_carried() {
    let mut c = Route::new(2);
    let evidence = c.contingent();
    let a = walk(&c).unwrap();
    assert_eq!(a.runs[0].contingent, Some(evidence));
    assert_eq!(a.runs[1].contingent, None);
    let mut changed = evidence;
    changed.fallback = None;
    c.sections[0]
        .contingencies
        .as_mut()
        .unwrap()
        .insert(ServiceDate::new(0), changed);
    let b = walk(&c).unwrap();
    assert_eq!(a.checked, b.checked);
    assert_ne!(a.digest, b.digest);
    eprintln!(
        "release and fallback travel with the checked run, a changed fallback changes the proof"
    );
}

#[test]
fn rights_completed_before_delivery_and_bound_to_the_same_route() {
    let mut c = Route::new(1);
    let run = c.rights[0].run;
    let arrival = c.arrivals[0];
    c.rights[0].traversals[0].window.end = Tick::new(arrival.get() + 1);
    assert_eq!(c.graph().err(), Some(GraphFault::InvalidTiming(run)));
    c.rights[0].traversals[0].window.end = arrival;
    let issued = walk(&c).unwrap();
    c.rights[0].traversals[0]
        .restrictions
        .push(Restriction::Direction {
            with_increasing_s: true,
        });
    let restricted = walk(&c).unwrap();
    assert_eq!(issued.checked, restricted.checked);
    assert_ne!(issued.runs[0].authority, restricted.runs[0].authority);
    assert_ne!(issued.digest, restricted.digest);
    c.rights[0].traversals[0].restrictions = vec![Restriction::Direction {
        with_increasing_s: false,
    }];
    rights::expect(&c, Predicate::Access(RightsPredicate::Direction));
    eprintln!(
        "delivery at span clearance passes, one millisecond early fails, a changed operating condition changes the receipt"
    );
}

#[test]
fn whole_plan_checks_unoffered_runs_and_charges_each_train_once() {
    use super::dated::{DatedInput, ExecutionFault, Offer, TripEvidence};
    let (mut b, mut input) = with_blocks();
    b.blocking.rules[1].traffic.commodity_groups[0] = 11;
    b.services[0].route.truncate(1);
    input.services[0].route.truncate(1);
    input.services[0].authorized.truncate(1);
    let c = Route::new(1);
    let cut = c.cut();
    let pin = c.clock.pin(AmbiguityRule::Refuse);
    let schedule = expand_runs(&b, horizon(), &pin).unwrap();
    let run = dated::run(&b, 0);
    let mut trace = rights::trace(&c.clock, &b, 0, rail(1));
    let employee = entity(8, 1);
    let engine = entity(7, 10);
    trace.traversals[0].power.key = engine;
    trace.traversals[0].window = span(1_000, 4_000);
    for resource in [ResourceRef::Power(engine), ResourceRef::Employee(employee)] {
        input.supply.push(Supply {
            resource,
            window: horizon(),
            quantity: 1,
        });
    }
    let single = std::slice::from_ref(&trace);
    let verify = |facts: &CheckInput,
                  rows: &[super::dated::rights::RunRights],
                  trips: &[TripEvidence<'_>]| {
        check_execution(&schedule, facts, View::Truth, cut, rows, trips)
    };
    assert!(check(&b, &input, View::Truth).passed);
    assert_eq!(
        verify(&input, &[], &[]),
        Err(ExecutionFault::MissingRun(run))
    );
    assert_eq!(
        verify(&input, &[trace.clone(), trace.clone()], &[]),
        Err(ExecutionFault::DuplicateRun(run))
    );
    let mut wrong = trace.clone();
    wrong.traversals[0].power.key = entity(7, 19);
    assert_eq!(
        verify(&input, &[wrong], &[]),
        Err(ExecutionFault::Power(run))
    );
    let mut expired = trace.clone();
    expired.traversals[0].validity.end_basis = ValidBasis::Unknown;
    let expected = super::dated::rights::check_rights(&schedule, &expired, cut).unwrap_err();
    assert_eq!(expected.run, run);
    assert_eq!(expected.predicate, Predicate::EndBasis);
    assert_eq!(expected.leg, Some(expired.traversals[0].leg.spec().id));
    assert_eq!(expected.span, Some(expired.traversals[0].span));
    assert_eq!(
        verify(&input, &[expired], &[]),
        Err(ExecutionFault::Rights(expected))
    );
    eprintln!("execution retained the full missing end-basis refusal for {run:?}");
    assert_eq!(verify(&input, single, &[]).unwrap().runs.len(), 1);
    let offer = Offer {
        authority: &trace,
        rights: cut,
        retained: None,
        board: 0,
        set_out: 1,
        block: block(0),
        arrival: Tick::new(4_000),
    };
    let offers = [offer];
    let mut trips = Vec::new();
    for i in [1_u64, 2] {
        let mut release = c.release;
        release.car = entity(3, i);
        let mut trip = c.trip.clone();
        trip.plan = b.reference();
        trip.car = release.car;
        trip.planned_delivery = offer.arrival;
        let leg = &mut trip.legs[0];
        leg.run = run;
        leg.service = run.service;
        leg.cutoff = Tick::new(900);
        leg.planned_depart = Tick::new(1_000);
        leg.planned_arrive = offer.arrival;
        input.active_trips.push(trip);
        trips.push(TripEvidence {
            input: DatedInput {
                cut: cut.cut,
                anchor: cut.anchor,
                release,
                offers: &offers,
                transfers: &[],
                ready_orders: &[],
                local: None,
            },
            legs: &c.witnesses,
        });
    }
    assert_eq!(verify(&input, single, &[]), Err(ExecutionFault::TripCount));
    let receipt = verify(&input, single, &trips).unwrap();
    assert_eq!(receipt.runs[&run].debits.len(), 1);
    assert_eq!(receipt.itineraries.len(), 2);
    assert_ne!(receipt.itineraries[0].digest, receipt.itineraries[1].digest);
    let mut augmented = input.clone();
    for debit in &receipt.runs[&run].debits {
        augmented.claims.extend([debit.crew, debit.power]);
    }
    assert_eq!(receipt.plan.input, augmented.digest());
    trips[1].input.cut = dated::cut(2);
    assert_eq!(
        verify(&input, single, &trips),
        Err(ExecutionFault::WrongCut(1))
    );
    trips[1].input.cut = cut.cut;
    let mut other = trace.clone();
    other.traversals[0].crew.key = entity(8, 2);
    let swapped = [Offer {
        authority: &other,
        ..offer
    }];
    trips[1].input.offers = &swapped;
    assert_eq!(
        verify(&input, single, &trips),
        Err(ExecutionFault::DifferentAuthority { trip: 1, run })
    );
    trips[1].input.offers = &offers;
    input.active_trips[1].legs[0].cutoff = Tick::new(1_000);
    assert!(matches!(
        verify(&input, single, &trips),
        Err(ExecutionFault::Itinerary { trip: 1, .. })
    ));
    input.active_trips[1].legs[0].cutoff = Tick::new(900);
    input.claims.push(ResourceClaim {
        resource: ResourceRef::Power(engine),
        from: Tick::new(3_999),
        to: Tick::new(5_000),
        qty: 1,
        by: ClaimSource::Commitment(CommitmentRef(Digest::hash(b"retained engine"))),
    });
    assert!(
        matches!(verify(&input,single,&trips),Err(ExecutionFault::Plan(plan)) if plan.violations.iter().any(|v| v.constraint==Family::DatedResourceOccupancy.constraint()))
    );
    input.claims[0].from = Tick::new(4_000);
    assert!(verify(&input, single, &trips).is_ok());
    eprintln!(
        "one run even without cars, two trips with one crew and engine, 1 ms incumbent overlap fails and a touching boundary passes"
    );
}

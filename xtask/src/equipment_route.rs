//! Compare proposed freight-car consists and route envelopes in one authored scenario.
mod input;
pub(crate) use input::SpanSupport;

use frr_core::{Digest, key::ConsistRevision};
use frr_net_schema::{LinkId, SpanRef};
use frr_plan::check::equipment::{
    EquipmentFault, EquipmentIssue, MovementCondition, VehicleBasis, check_equipment_route,
};
use input::{Route, Scenario, Span};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "cargo xtask check-equipment-route --scenario <scenario.json>";

fn condition(value: MovementCondition) -> Value {
    match value {
        MovementCondition::MaximumSpeedMmS(maximum) => json!({"speed_limit_mm_s": maximum}),
        MovementCondition::SpecialMovement(id) => json!({"special_movement": id}),
        MovementCondition::HeavyCarSpacing {
            above_kg,
            minimum_gap_mm,
        } => json!({"heavy_car_spacing": {"above_kg": above_kg, "minimum_gap_mm": minimum_gap_mm}}),
    }
}

fn issue_report(issue: &EquipmentIssue) -> (&'static str, Value) {
    use EquipmentIssue::*;
    match issue {
        GrossMass {
            actual_kg,
            maximum_kg,
        } => (
            "refused",
            json!({"reason": "gross_mass", "actual_kg": actual_kg, "maximum_kg": maximum_kg}),
        ),
        AxleLoad {
            axle,
            actual_kg,
            maximum_kg,
        } => (
            "refused",
            json!({"reason": "axle_load", "axle_index": axle, "actual_kg": actual_kg, "maximum_kg": maximum_kg}),
        ),
        ClearanceExceeded { edge } => (
            "refused",
            json!({"reason": "clearance_exceeded", "profile_edge_index": edge}),
        ),
        Spacing {
            previous,
            actual_gap_mm,
            minimum_gap_mm,
        } => (
            "refused",
            json!({
                "reason": "heavy_car_spacing", "previous_consist_index": previous,
                "actual_gap_mm": actual_gap_mm, "minimum_gap_mm": minimum_gap_mm
            }),
        ),
        RequestedSpeed {
            requested_mm_s,
            maximum_mm_s,
        } => (
            "refused",
            json!({
                "reason": "speed_limit", "requested_mm_s": requested_mm_s, "maximum_mm_s": maximum_mm_s
            }),
        ),
        MissingSpecialMovement(id) => (
            "refused",
            json!({"reason": "missing_special_movement", "special_movement": id}),
        ),
        Closed => ("refused", json!({"reason": "closed"})),
        StructureRefused => ("refused", json!({"reason": "structure_refused"})),
        Insufficient(missing) => {
            use frr_plan::check::equipment::EvidenceGap;
            let reason = match missing {
                EvidenceGap::RatingMissing => "rating_missing",
                EvidenceGap::OutsideSupport => "outside_support",
                EvidenceGap::ConversionMissing => "conversion_missing",
                EvidenceGap::OpenFinding => "open_finding",
            };
            ("insufficient", json!({"reason": reason}))
        }
        EvidenceMissing => ("insufficient", json!({"reason": "evidence_missing"})),
        OutsideSupport => ("insufficient", json!({"reason": "outside_support"})),
        RatingExpired => ("insufficient", json!({"reason": "rating_expired"})),
        RestrictionsUnknown => ("insufficient", json!({"reason": "restrictions_unknown"})),
        ClearanceUnknown => ("insufficient", json!({"reason": "clearance_unknown"})),
        ConditionsMissing => ("insufficient", json!({"reason": "conditions_missing"})),
        InvalidTable => ("insufficient", json!({"reason": "invalid_rating_table"})),
        NoMatchingLength => ("insufficient", json!({"reason": "no_matching_length_row"})),
        EmptyRoute => ("refused", json!({"reason": "empty_route"})),
        EmptyConsist => ("refused", json!({"reason": "empty_consist"})),
        DuplicateVehicle => ("refused", json!({"reason": "duplicate_vehicle"})),
        InvalidConsist => ("refused", json!({"reason": "invalid_consist"})),
        InvalidRouteOrder => ("refused", json!({"reason": "invalid_route_order"})),
        InvalidVehicleBasis => ("insufficient", json!({"reason": "invalid_vehicle_basis"})),
        StaleBasis => ("insufficient", json!({"reason": "stale_basis"})),
    }
}

fn fault_report(
    name: &str,
    fault: EquipmentFault,
    cars: &[VehicleBasis],
    names: &BTreeMap<LinkId, &Span>,
) -> Value {
    let (status, mut detail) = issue_report(&fault.issue);
    if let Some(span) = fault
        .span
        .and_then(|reference| names.get(&reference.link().link))
    {
        detail["span"] = json!({"id": span.id, "name": span.name});
    }
    if let Some((index, car)) = fault
        .position
        .and_then(|index| cars.get(index).map(|car| (index, car)))
    {
        detail["vehicle"] = json!({
            "consist_index": index,
            "car": car.entity.serial().to_string(),
            "lading_revision": car.lading_revision,
        });
    }
    json!({"route": name, "status": status, "refusal_code": "RC-410", "issue": detail})
}

fn evaluate(
    scenario: &Scenario,
    route: &Route,
    network: &BTreeMap<u64, (&Span, SpanRef)>,
    consist: ConsistRevision,
    cars: &[VehicleBasis],
    input: Digest,
) -> Result<(bool, Value), String> {
    let mut current = scenario.origin;
    let mut previous: Option<[i64; 2]> = None;
    let mut names = BTreeMap::new();
    let mut spans = Vec::new();
    for passage in &route.passages {
        let &(span, reference) = network
            .get(&passage.span)
            .ok_or_else(|| format!("unknown span {}", passage.span))?;
        if span.from != current {
            return Err(format!(
                "span {} does not start at node {current}",
                span.name
            ));
        }
        if previous.is_some_and(|[enter, clear]| {
            passage.occupied_ms[0] < enter || passage.occupied_ms[1] < clear
        }) {
            return Err(format!("occupancy runs backwards at span {}", span.name));
        }
        if passage.speed_mm_s == 0 {
            return Err(format!("zero passage speed at span {}", span.name));
        }
        spans.push(span.at(reference, passage.occupied_ms, input)?);
        names.insert(reference.link().link, span);
        previous = Some(passage.occupied_ms);
        current = span.to;
    }
    if current != scenario.destination {
        return Err(format!(
            "route ends at node {current}, expected {}",
            scenario.destination
        ));
    }
    let receipt = match check_equipment_route(consist, cars, &spans, input) {
        Ok(receipt) => receipt,
        Err(fault) => return Ok((false, fault_report(&route.name, fault, cars, &names))),
    };
    let mut admissions = Vec::new();
    for (index, (admission, passage)) in
        receipt.admissions().iter().zip(&route.passages).enumerate()
    {
        if let Err(fault) = receipt.check_conditions(
            index,
            passage.speed_mm_s,
            &passage.granted_special_movements,
        ) {
            return Ok((false, fault_report(&route.name, fault, cars, &names)));
        }
        let span = names[&admission.span.link().link];
        let conditions: Vec<_> = admission
            .conditions
            .iter()
            .copied()
            .map(condition)
            .collect();
        admissions.push(json!({
            "span": {"id": span.id, "name": span.name},
            "occupied_ms": passage.occupied_ms,
            "speed_mm_s": passage.speed_mm_s,
            "rating_revision": admission.rating_revision,
            "restriction_revision": spans[index].restriction_revision,
            "conditions": conditions,
        }));
    }
    Ok((
        true,
        json!({"route": route.name, "status": "admitted", "spans": admissions}),
    ))
}

fn inspect(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let input = Digest::hash(bytes);
    let (consist, cars) = scenario.consist()?;
    let network = scenario.network()?;
    if scenario.routes.is_empty() {
        return Err("at least one candidate route is required".into());
    }
    let mut distinct = BTreeSet::new();
    let mut routes = Vec::new();
    let mut admitted = 0;
    for route in &scenario.routes {
        if route.name.trim().is_empty() || !distinct.insert(route.name.as_str()) {
            return Err(format!(
                "empty or duplicate candidate name {:?}",
                route.name
            ));
        }
        let (passes, report) = evaluate(&scenario, route, &network, consist, &cars, input)
            .map_err(|e| format!("candidate {}: {e}", route.name))?;
        if passes {
            admitted += 1;
        }
        routes.push(report);
    }
    let car_ids: Vec<_> = cars
        .iter()
        .map(|car| {
            json!({
                "car": car.entity.serial().to_string(), "lading_revision": car.lading_revision
            })
        })
        .collect();
    let status = if admitted > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(3)
    };
    Ok((
        json!({
            "schema": "frr.equipment-route/v1",
            "reality": "no-claim",
            "input_digest": input,
            "origin": scenario.origin,
            "destination": scenario.destination,
            "consist": {"train": scenario.train.to_string(), "revision": consist.rev, "digest": consist.digest, "cars": car_ids},
            "admitted": admitted,
            "routes": routes,
        }),
        status,
    ))
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("check-equipment-route: read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match inspect(&bytes) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("check-equipment-route: {err}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(err) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("check-equipment-route: write report: {err}");
        return ExitCode::FAILURE;
    }
    status
}

#[test]
fn structure_reports_separate_governing_refusals_from_evidence_gaps() {
    use frr_plan::check::equipment::EvidenceGap;
    let report = |issue| {
        fault_report(
            "bridge",
            EquipmentFault {
                span: None,
                position: None,
                issue,
            },
            &[],
            &BTreeMap::new(),
        )
    };
    let refusal = report(EquipmentIssue::StructureRefused);
    assert_eq!(refusal["status"], "refused");
    assert_eq!(refusal["issue"]["reason"], "structure_refused");
    for (gap, reason) in [
        (EvidenceGap::RatingMissing, "rating_missing"),
        (EvidenceGap::OutsideSupport, "outside_support"),
        (EvidenceGap::ConversionMissing, "conversion_missing"),
        (EvidenceGap::OpenFinding, "open_finding"),
    ] {
        let detail = report(EquipmentIssue::Insufficient(gap));
        assert_eq!(detail["status"], "insufficient", "{reason}");
        assert_eq!(detail["issue"]["reason"], reason);
        assert_eq!(detail["refusal_code"], "RC-410");
    }
    eprintln!("RC-410 preserves the governing refusal and four structure evidence gaps");
}

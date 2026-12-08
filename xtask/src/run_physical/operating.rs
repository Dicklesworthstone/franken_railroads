//! Declare finite synthetic transit rights for the generated physical runs.
//!
//! Facility identities below are scenario names for the actual route endpoints.
//! These declarations supply no public legal evidence or terminal switching
//! permission. Physical route generation and verification precede this adapter.

use frr_core::{
    ContentHash,
    ids::ScenarioEpochId,
    key::{EntityKey, RailroadId},
    time::TickInterval,
};
use frr_kernel::movement::{OperatingAssignment, OperatingPlan, TrackResource, TrainRun};
use frr_net_schema::rights::{
    DirectedSpan, EndpointBasis, EndpointConstraint, EndpointPair, FacilityId, LegSpec,
    OperatingAction, OperatingLeg, OperatingLegId, OperatingPermission, OperatingRightKind,
    PermissionSpec, RightId, ScenarioRightsEvidence, TrScope, TravelDirection,
    search::{SearchBudget, ServiceQuery, select_service},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Operation {
    Owner,
    Trackage,
    Haulage,
}

impl Operation {
    /// Select only the synthetic carrier pair actually declared by this mode.
    /// An omitted declaration retains owner operation; it never grants a
    /// second carrier transit rights just because a timetable names it.
    pub(crate) fn for_carrier(
        commercial: RailroadId,
        declared: Option<Self>,
    ) -> Result<Self, String> {
        if !matches!(commercial.get(), 1 | 2) {
            return Err(format!(
                "unsupported synthetic commercial carrier {}; declared rights cover carriers 1 and 2",
                commercial.get()
            ));
        }
        let operation = declared.unwrap_or(Self::Owner);
        if operation.carriers().1 != commercial {
            return Err(format!(
                "operation {} does not serve commercial carrier {}; carrier 1 requires owner and carrier 2 requires explicit trackage or haulage",
                operation.as_str(),
                commercial.get()
            ));
        }
        Ok(operation)
    }

    pub(super) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "owner" => Ok(Self::Owner),
            "trackage" => Ok(Self::Trackage),
            "haulage" => Ok(Self::Haulage),
            _ => Err("--operation expects owner, trackage, or haulage".into()),
        }
    }

    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Trackage => "trackage",
            Self::Haulage => "haulage",
        }
    }

    const fn index(self) -> u8 {
        match self {
            Self::Owner => 0,
            Self::Trackage => 1,
            Self::Haulage => 2,
        }
    }

    fn carriers(self) -> (RailroadId, RailroadId) {
        let owner = RailroadId::new_checked(1);
        let tenant = RailroadId::new_checked(2);
        match self {
            Self::Owner => (owner, owner),
            Self::Trackage => (tenant, tenant),
            Self::Haulage => (owner, tenant),
        }
    }

    /// The declared physical operator used to schedule crew and power before
    /// rights admission independently checks the complete resulting route.
    pub(crate) fn operating_carrier(self) -> RailroadId {
        self.carriers().0
    }

    const fn kind(self) -> OperatingRightKind {
        match self {
            Self::Owner => OperatingRightKind::DirectOperation,
            Self::Trackage => OperatingRightKind::Trackage {
                scope: TrScope::Overhead,
            },
            Self::Haulage => OperatingRightKind::Haulage,
        }
    }
}

fn declaration(
    topology: ContentHash,
    epoch: ScenarioEpochId,
    run: &TrainRun,
    route: &[DirectedSpan],
    mode: Operation,
    candidate: Operation,
) -> Result<ContentHash, String> {
    let mut bytes = b"frr.xtask.declared-operating-rights.v1\0".to_vec();
    bytes.extend_from_slice(topology.as_bytes());
    bytes.extend_from_slice(&epoch.to_bytes());
    bytes.extend_from_slice(&run.train.to_bytes());
    bytes.extend_from_slice(&[mode.index(), candidate.index()]);
    let count = u64::try_from(run.steps.len()).map_err(|_| "too many operating steps")?;
    bytes.extend_from_slice(&count.to_be_bytes());
    for (step, directed) in run.steps.iter().zip(route) {
        bytes.extend_from_slice(&step.unit.to_bytes());
        bytes.extend_from_slice(&step.from.to_bytes());
        bytes.extend_from_slice(&step.to.to_bytes());
        bytes.extend_from_slice(&step.enter.to_bytes());
        bytes.extend_from_slice(&step.exit.to_bytes());
        bytes.extend_from_slice(&step.clear.to_bytes());
        bytes.extend_from_slice(ContentHash::hash(&directed.span.canonical_bytes()).as_bytes());
        bytes.push(match directed.direction {
            TravelDirection::Increasing => 0,
            TravelDirection::Decreasing => 1,
        });
    }
    Ok(ContentHash::hash(&bytes))
}

pub(super) fn build(
    topology_digest: ContentHash,
    epoch: ScenarioEpochId,
    resources: &[TrackResource],
    runs: &mut [TrainRun],
    mode: Operation,
) -> Result<(OperatingPlan, Value), String> {
    let modes = runs.iter().map(|run| (run.train, mode)).collect();
    build_modes(
        topology_digest,
        epoch,
        resources,
        runs,
        &modes,
        mode.as_str(),
    )
}

/// Bind explicit per-train operations. Before selection, each run's railroad
/// denotes its declared commercial carrier; afterward it denotes the selected
/// physical operator. Nothing is changed until every declaration and route
/// passes the same independent rights selection used by the standalone runner.
pub(super) fn build_declared(
    topology_digest: ContentHash,
    epoch: ScenarioEpochId,
    resources: &[TrackResource],
    runs: &mut [TrainRun],
    declarations: &[(EntityKey, Operation)],
) -> Result<(OperatingPlan, Value), String> {
    let mut modes = BTreeMap::new();
    for &(train, operation) in declarations {
        if modes.insert(train, operation).is_some() {
            return Err("duplicate train operation declaration".into());
        }
    }
    let mut seen = BTreeSet::new();
    for run in runs.iter() {
        if !seen.insert(run.train) {
            return Err("duplicate train in operating plan".into());
        }
        let operation = modes
            .get(&run.train)
            .copied()
            .ok_or("physical run has no declared operation")?;
        Operation::for_carrier(run.railroad, Some(operation))?;
    }
    if seen.len() != modes.len() {
        return Err("operation declaration has no physical run".into());
    }
    build_modes(
        topology_digest,
        epoch,
        resources,
        runs,
        &modes,
        "per_service",
    )
}

fn build_modes(
    topology_digest: ContentHash,
    epoch: ScenarioEpochId,
    resources: &[TrackResource],
    runs: &mut [TrainRun],
    modes: &BTreeMap<EntityKey, Operation>,
    report_operation: &str,
) -> Result<(OperatingPlan, Value), String> {
    let mut by_unit = BTreeMap::new();
    for resource in resources {
        if by_unit.insert(resource.unit, resource).is_some() {
            return Err(format!(
                "duplicate operating resource {}",
                resource.unit.get()
            ));
        }
    }
    let mut assignments = Vec::with_capacity(runs.len());
    let mut operators = BTreeMap::new();
    let mut rows = BTreeMap::new();
    for run in runs.iter() {
        let mode = modes[&run.train];
        let (requested_operator, requested_commercial) = mode.carriers();
        if operators.contains_key(&run.train) {
            return Err("duplicate train in operating plan".into());
        }
        let first = run.steps.first().ok_or("operating run has no steps")?;
        let last = run.steps.last().ok_or("operating run has no steps")?;
        let window = TickInterval::new(first.enter, last.clear).map_err(|e| e.to_string())?;
        if window.is_empty() {
            return Err("operating run needs a finite nonempty transit window".into());
        }
        if run.steps.windows(2).any(|pair| pair[0].to != pair[1].from) {
            return Err("operating run has disconnected steps".into());
        }
        let route = run
            .steps
            .iter()
            .map(|step| {
                let resource = by_unit
                    .get(&step.unit)
                    .ok_or_else(|| format!("operating step has no resource {}", step.unit.get()))?;
                let direction = if step.from == resource.from && step.to == resource.to {
                    TravelDirection::Increasing
                } else if step.from == resource.to && step.to == resource.from {
                    TravelDirection::Decreasing
                } else {
                    return Err("operating step endpoints differ from its physical resource".into());
                };
                Ok(DirectedSpan {
                    span: resource.span,
                    direction,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let endpoints = EndpointPair {
            origin: FacilityId::new(first.from.get()),
            destination: FacilityId::new(last.to.get()),
        };
        let mut candidates = Vec::with_capacity(3);
        for candidate in [Operation::Owner, Operation::Trackage, Operation::Haulage] {
            let (operating_carrier, commercial_carrier) = candidate.carriers();
            let id = u128::from(run.train.raw()) * 4 + u128::from(candidate.index());
            let permission = OperatingPermission::new(PermissionSpec {
                id: RightId::new(id),
                kind: candidate.kind(),
                operating_carrier,
                commercial_carrier: Some(commercial_carrier),
                route: route.clone(),
                actions: BTreeSet::from([OperatingAction::Transit]),
                traffic: BTreeSet::from(["general_freight".into()]),
                valid: window,
                endpoint_constraints: vec![
                    EndpointConstraint {
                        basis: EndpointBasis::OperatingLeg,
                        endpoints,
                    },
                    EndpointConstraint {
                        basis: EndpointBasis::Shipment,
                        endpoints,
                    },
                ],
                evidence: ScenarioRightsEvidence {
                    declaration: declaration(topology_digest, epoch, run, &route, mode, candidate)?,
                    epoch,
                },
            })
            .map_err(|e| e.to_string())?;
            candidates.push(
                OperatingLeg::new(
                    LegSpec {
                        id: OperatingLegId::new(id),
                        operating_carrier,
                        commercial_carrier: Some(commercial_carrier),
                        route: route.clone(),
                        action: OperatingAction::Transit,
                        traffic: "general_freight".into(),
                        window,
                        leg_endpoints: Some(endpoints),
                        shipment_endpoints: Some(endpoints),
                    },
                    permission,
                )
                .map_err(|e| e.to_string())?,
            );
        }
        // The requested service comes from this mode and actual run endpoints,
        // independently of every candidate's permission and issued leg.
        let query = ServiceQuery {
            operating_carrier: Some(requested_operator),
            commercial_carrier: Some(requested_commercial),
            endpoints,
            action: OperatingAction::Transit,
            traffic: "general_freight".into(),
            window,
            epoch,
        };
        let selection = select_service(&candidates, &query, SearchBudget { max_candidates: 3 })
            .map_err(|e| format!("select operating service for {:016x}: {e}", run.train.raw()))?;
        let leg = candidates
            .into_iter()
            .find(|leg| leg.spec().id == selection.leg)
            .ok_or("selected operating leg is absent from candidates")?;
        rows.insert(run.train, json!({
            "train": format!("{:016x}", run.train.raw()),
            "operating_carrier": selection.admitted.operating_carrier.get(),
            "commercial_carrier": selection.admitted.commercial_carrier.map(|carrier| carrier.get()),
            "right_id": format!("{:032x}", selection.admitted.right.get()),
            "leg_id": format!("{:032x}", selection.leg.get()),
            "permission_digest": leg.permission().digest(),
            "leg_digest": leg.digest(),
            "evidence_digest": selection.admitted.evidence.declaration,
            "examined_candidates": selection.search.examined,
        }));
        operators.insert(run.train, selection.admitted.operating_carrier);
        assignments.push(OperatingAssignment {
            train: run.train,
            leg,
            commercial_carrier: query.commercial_carrier,
            action: query.action,
            traffic: query.traffic,
            leg_endpoints: Some(query.endpoints),
            shipment_endpoints: Some(query.endpoints),
        });
    }
    // Preserve the input runs if any later run fails selection or validation.
    for run in runs.iter_mut() {
        run.railroad = operators[&run.train];
    }
    assignments.sort_unstable_by_key(|assignment| assignment.train);
    Ok((
        OperatingPlan { assignments },
        json!({
            "basis": "declared_synthetic_rights",
            "operation": report_operation,
            "legs": rows.into_values().collect::<Vec<_>>(),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::{key::UnitId, time::Tick};
    use frr_kernel::movement::RunStep;

    fn fixture() -> (
        ContentHash,
        ScenarioEpochId,
        Vec<TrackResource>,
        Vec<TrainRun>,
    ) {
        let topology = frr_gen::generate_topology("shortline-mini/v1", 42).unwrap();
        let span = topology.graph.spans()[0];
        let (_, from, to) = *topology
            .graph
            .edges()
            .iter()
            .find(|(link, _, _)| *link == span.link().link)
            .unwrap();
        let unit = UnitId::new_checked(1);
        let resource = TrackResource {
            unit,
            span,
            from,
            to,
        };
        let runs = [(from, to), (to, from)]
            .into_iter()
            .enumerate()
            .map(|(i, (from, to))| TrainRun {
                train: crate::run_physical::key(2, i as u64 + 1).unwrap(),
                railroad: RailroadId::new_checked(77),
                steps: vec![RunStep {
                    unit,
                    from,
                    to,
                    enter: Tick::new(100),
                    exit: Tick::new(200),
                    clear: Tick::new(250),
                }],
            })
            .collect();
        (
            topology.digest(),
            ScenarioEpochId::from_digest(ContentHash::from_bytes([9; 32])),
            vec![resource],
            runs,
        )
    }

    #[test]
    fn operating_declaration_binds_real_direction_and_tail_clearance() {
        let (digest, epoch, resources, mut runs) = fixture();
        let (plan, report) =
            build(digest, epoch, &resources, &mut runs, Operation::Haulage).unwrap();
        assert!(
            runs.iter()
                .all(|run| run.railroad == RailroadId::new_checked(1))
        );
        assert_eq!(
            plan.assignments[0].leg.spec().route[0].direction,
            TravelDirection::Increasing
        );
        assert_eq!(
            plan.assignments[1].leg.spec().route[0].direction,
            TravelDirection::Decreasing
        );
        for assignment in &plan.assignments {
            assert_eq!(
                assignment.leg.permission().spec().valid,
                TickInterval::new(Tick::new(100), Tick::new(250)).unwrap()
            );
            assert_eq!(
                assignment.commercial_carrier,
                Some(RailroadId::new_checked(2))
            );
            assert_eq!(
                assignment.leg.permission().spec().actions,
                BTreeSet::from([OperatingAction::Transit])
            );
        }
        assert_eq!(report["basis"], "declared_synthetic_rights");
        assert_eq!(report["legs"][0]["examined_candidates"], 3);
        let (_, repeated) =
            build(digest, epoch, &resources, &mut runs, Operation::Haulage).unwrap();
        assert_eq!(
            report, repeated,
            "rebuilding must not hash the replaced placeholder carrier"
        );
    }

    #[test]
    fn failed_later_operating_run_preserves_every_input_carrier() {
        let (digest, epoch, resources, mut runs) = fixture();
        runs[1].steps[0].unit = UnitId::new_checked(999_999);
        let error = build(digest, epoch, &resources, &mut runs, Operation::Trackage).unwrap_err();
        assert!(error.contains("no resource"));
        assert!(
            runs.iter()
                .all(|run| run.railroad == RailroadId::new_checked(77)),
            "failure in the second run must not partially replace the first operator"
        );
    }

    #[test]
    fn declared_services_keep_owner_and_tenant_transit_identity_separate() {
        let (digest, epoch, resources, mut runs) = fixture();
        runs[0].railroad = RailroadId::new_checked(1);
        runs[1].railroad = RailroadId::new_checked(2);
        let initial = runs.clone();
        let declarations = [
            (runs[1].train, Operation::Trackage),
            (runs[0].train, Operation::Owner),
        ];
        let (plan, report) =
            build_declared(digest, epoch, &resources, &mut runs, &declarations).unwrap();
        assert_eq!(runs[0].railroad, RailroadId::new_checked(1));
        assert_eq!(runs[1].railroad, RailroadId::new_checked(2));
        for (assignment, carrier) in plan.assignments.iter().zip([1, 2]) {
            assert_eq!(
                assignment.commercial_carrier,
                Some(RailroadId::new_checked(carrier))
            );
            assert_eq!(
                assignment.leg.spec().operating_carrier,
                RailroadId::new_checked(carrier)
            );
            assert_eq!(
                assignment.leg.permission().spec().actions,
                BTreeSet::from([OperatingAction::Transit]),
                "a transit declaration cannot authorize terminal custody or switching"
            );
        }
        let mut repeated = initial;
        let (_, reversed) = build_declared(
            digest,
            epoch,
            &resources,
            &mut repeated,
            &[declarations[1], declarations[0]],
        )
        .unwrap();
        assert_eq!(
            report, reversed,
            "authored declaration order cannot select different rights"
        );
        eprintln!(
            "mixed owner and tenant services retain their own commercial/operator identities and transit-only permission"
        );
    }

    #[test]
    fn declared_haulage_keeps_the_tenant_commercial_carrier_and_owner_operator() {
        let (digest, epoch, resources, mut runs) = fixture();
        for run in &mut runs {
            run.railroad = RailroadId::new_checked(2);
        }
        let declarations = runs
            .iter()
            .map(|run| (run.train, Operation::Haulage))
            .collect::<Vec<_>>();
        let (plan, _) =
            build_declared(digest, epoch, &resources, &mut runs, &declarations).unwrap();
        assert!(
            runs.iter()
                .all(|run| run.railroad == RailroadId::new_checked(1))
        );
        assert!(plan.assignments.iter().all(|assignment| {
            assignment.commercial_carrier == Some(RailroadId::new_checked(2))
                && assignment.leg.spec().operating_carrier == RailroadId::new_checked(1)
                && assignment.leg.permission().spec().kind == OperatingRightKind::Haulage
        }));
        eprintln!(
            "explicit haulage separates the tenant's commercial service from the owner's physical operation"
        );
    }

    #[test]
    fn invalid_per_service_declarations_never_partially_change_carriers() {
        let (digest, epoch, resources, mut original) = fixture();
        original[0].railroad = RailroadId::new_checked(1);
        original[1].railroad = RailroadId::new_checked(2);
        let owner = (original[0].train, Operation::Owner);
        let tenant = (original[1].train, Operation::Trackage);
        let unknown = (crate::run_physical::key(2, 99).unwrap(), Operation::Owner);
        for declarations in [
            vec![owner],
            vec![owner, tenant, unknown],
            vec![owner, tenant, tenant],
            vec![owner, (tenant.0, Operation::Owner)],
        ] {
            let mut runs = original.clone();
            assert!(build_declared(digest, epoch, &resources, &mut runs, &declarations).is_err());
            assert_eq!(
                runs.iter().map(|run| run.railroad).collect::<Vec<_>>(),
                original.iter().map(|run| run.railroad).collect::<Vec<_>>(),
                "missing, extra, duplicate or incompatible rights must be atomic"
            );
        }
        let mut runs = original.clone();
        runs[1].steps[0].unit = UnitId::new_checked(999_999);
        assert!(build_declared(digest, epoch, &resources, &mut runs, &[owner, tenant]).is_err());
        assert_eq!(runs[0].railroad, original[0].railroad);
        assert_eq!(runs[1].railroad, original[1].railroad);
        assert!(Operation::for_carrier(RailroadId::new_checked(2), None).is_err());
        assert!(
            Operation::for_carrier(RailroadId::new_checked(3), Some(Operation::Trackage)).is_err()
        );
        assert_eq!(
            Operation::for_carrier(RailroadId::new_checked(1), None).unwrap(),
            Operation::Owner
        );
        eprintln!(
            "unsupported carriers and incomplete declarations cannot mint rights or partially rewrite operators"
        );
    }
}

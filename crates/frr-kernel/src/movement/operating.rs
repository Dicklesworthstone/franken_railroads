//! Bind declared operating legs to actual replay routes and entry events.
use super::{MovementError, MovementScript, RunStep, TrackResource, TrainRun, wire};
use crate::{EntityKey, Tick};
use frr_core::{ContentHash, ids::ScenarioEpochId, key::RailroadId, time::TickInterval};
use frr_net_schema::rights::{
    AdmissionRequest, DirectedSpan, EndpointPair, OperatingAction, OperatingLeg, PermissionState,
    RightsFinding, RightsPredicate, TravelDirection,
};
use std::collections::BTreeMap;

/// The requested service is separate from its issued witness. In particular,
/// changing the commercial carrier or a shipment endpoint cannot silently
/// change what the witness admits.
#[derive(Clone, Debug)]
pub struct OperatingAssignment {
    pub train: EntityKey,
    pub leg: OperatingLeg,
    pub commercial_carrier: Option<RailroadId>,
    pub action: OperatingAction,
    pub traffic: String,
    pub leg_endpoints: Option<EndpointPair>,
    pub shipment_endpoints: Option<EndpointPair>,
}

/// Exactly one complete issued leg per run. These are explicit scenario rights;
/// terminal yard permissions, uncertain civil-time claims and crew eligibility
/// remain separate admission inputs.
#[derive(Clone, Debug, Default)]
pub struct OperatingPlan {
    pub assignments: Vec<OperatingAssignment>,
}

impl OperatingAssignment {
    fn check(
        &self,
        run: &TrainRun,
        position: usize,
        route: &[DirectedSpan],
        window: TickInterval,
        epoch: ScenarioEpochId,
    ) -> Result<(), MovementError> {
        self.leg
            .admit(AdmissionRequest {
                position,
                route,
                operating_carrier: run.railroad,
                commercial_carrier: self.commercial_carrier,
                action: self.action,
                traffic: &self.traffic,
                window,
                epoch,
                leg_endpoints: self.leg_endpoints,
                shipment_endpoints: self.shipment_endpoints,
            })
            .map(|_| ())
            .map_err(MovementError::Rights)
    }

    fn continuation_error(&self) -> MovementError {
        MovementError::Rights(RightsFinding {
            leg: self.leg.spec().id,
            right: self.leg.permission().spec().id,
            predicate: RightsPredicate::Continuation,
            state: PermissionState::OutsideScope,
            capable_carrier: None,
            evidence: self.leg.permission().spec().evidence,
        })
    }
}

impl OperatingPlan {
    pub(super) fn bind(
        &mut self,
        script: &MovementScript,
        physical: ContentHash,
    ) -> Result<ContentHash, MovementError> {
        self.assignments
            .sort_unstable_by_key(|assignment| assignment.train);
        if self.assignments.len() != script.runs.len() {
            return Err(MovementError::Script(
                "one operating assignment required per run",
            ));
        }
        let resources: BTreeMap<_, _> = script
            .resources
            .iter()
            .map(|resource| (resource.unit, resource))
            .collect();
        let mut bytes = b"frr-kernel/operating-plan/v1\0".to_vec();
        bytes.extend_from_slice(physical.as_bytes());
        wire::write_len(&mut bytes, self.assignments.len());
        for (assignment, run) in self.assignments.iter().zip(&script.runs) {
            if assignment.train != run.train {
                return Err(MovementError::Script(
                    "duplicate, missing or foreign operating assignment",
                ));
            }
            let route = run
                .steps
                .iter()
                .map(|step| {
                    let resource = resources.get(&step.unit).ok_or(MovementError::Snapshot)?;
                    directed(resource, step)
                })
                .collect::<Result<Vec<_>, _>>()?;
            if route.len() != assignment.leg.spec().route.len() {
                return Err(assignment.continuation_error());
            }
            let first = run.steps.first().ok_or(MovementError::Snapshot)?;
            let last = run.steps.last().ok_or(MovementError::Snapshot)?;
            assignment.check(
                run,
                0,
                &route,
                TickInterval {
                    start: first.enter,
                    end: last.clear,
                },
                script.epoch.id(),
            )?;
            bytes.extend_from_slice(&assignment.train.to_bytes());
            wire::write_blob(&mut bytes, &assignment.leg.canonical_bytes());
            match assignment.commercial_carrier {
                None => bytes.push(0),
                Some(carrier) => {
                    bytes.push(1);
                    bytes.extend_from_slice(&carrier.to_bytes());
                }
            }
            bytes.push(match assignment.action {
                OperatingAction::Transit => 0,
                OperatingAction::Pickup => 1,
                OperatingAction::Setout => 2,
                OperatingAction::Interchange => 3,
            });
            wire::write_blob(&mut bytes, assignment.traffic.as_bytes());
            endpoints(&mut bytes, assignment.leg_endpoints);
            endpoints(&mut bytes, assignment.shipment_endpoints);
        }
        Ok(ContentHash::hash(&bytes))
    }

    pub(super) fn admit_entry(
        &self,
        run: &TrainRun,
        position: usize,
        resource: &TrackResource,
        step: &RunStep,
        at: Tick,
        epoch: ScenarioEpochId,
    ) -> Result<(), MovementError> {
        let assignment = self
            .assignments
            .binary_search_by_key(&run.train, |row| row.train)
            .map(|index| &self.assignments[index])
            .map_err(|_| MovementError::Snapshot)?;
        let route = [directed(resource, step)?];
        assignment.check(
            run,
            position,
            &route,
            TickInterval {
                start: at,
                end: step.clear,
            },
            epoch,
        )
    }
}

fn directed(resource: &TrackResource, step: &RunStep) -> Result<DirectedSpan, MovementError> {
    let direction = if step.from == resource.from && step.to == resource.to {
        TravelDirection::Increasing
    } else if step.from == resource.to && step.to == resource.from {
        TravelDirection::Decreasing
    } else {
        return Err(MovementError::Script(
            "operating movement endpoints differ from resource",
        ));
    };
    Ok(DirectedSpan {
        span: resource.span,
        direction,
    })
}

fn endpoints(bytes: &mut Vec<u8>, pair: Option<EndpointPair>) {
    match pair {
        None => bytes.push(0),
        Some(pair) => {
            bytes.push(1);
            bytes.extend_from_slice(&pair.origin.to_bytes());
            bytes.extend_from_slice(&pair.destination.to_bytes());
        }
    }
}

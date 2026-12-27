//! Check every published occurrence, including services that no proposed
//! car uses. The dated debits feed the same capacity sweep as surviving
//! commitments. A plan cannot supply just the successful search paths.
use super::{
    DatedGraph, DatedInput, DatedReceipt, DatedRuns, GraphFault, check_itinerary,
    rights::{Finding, RightsCut, RunAdmission, RunRights, check_rights},
};
use crate::{
    check::{
        self, CheckInput, CheckReceipt, Position, View,
        itinerary::{ItineraryFault, LegWitness},
    },
    schema::{ResourceRef, ServiceRun},
};
use frr_core::ids::{AnchorRef, EvidenceCutId};
use std::collections::BTreeMap;

/// One frozen release and row selection per active trip in the plan input.
/// The graph is built here against the plan being checked.
pub struct TripEvidence<'a> {
    pub input: DatedInput<'a>,
    pub legs: &'a [LegWitness],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionFault {
    StaleInput,
    MissingRun(ServiceRun),
    DuplicateRun(ServiceRun),
    UnknownRun(ServiceRun),
    Rights(Box<Finding>),
    Power(ServiceRun),
    TripCount,
    WrongCut(usize),
    Graph { trip: usize, cause: Box<GraphFault> },
    DifferentAuthority { trip: usize, run: ServiceRun },
    Itinerary { trip: usize, cause: ItineraryFault },
    Plan(Box<CheckReceipt>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedExecution {
    /// The input digest here includes the derived operating claims.
    pub plan: CheckReceipt,
    pub cut: EvidenceCutId,
    pub anchor: AnchorRef,
    pub runs: BTreeMap<ServiceRun, RunAdmission>,
    pub itineraries: Vec<DatedReceipt>,
}

/// Verify rights, connections and the static families at one cut. Supply
/// the independent claims (including surviving commitments) in `input`.
/// Claims for current operating legs are derived exactly once per run,
/// irrespective of how many cars board it. Crew law, continuity and
/// tonnage-table certification remain separate checks.
pub fn check_execution(
    schedule: &DatedRuns<'_>,
    input: &CheckInput,
    view: View,
    cut: RightsCut<'_>,
    traces: &[RunRights],
    trips: &[TripEvidence<'_>],
) -> Result<CheckedExecution, ExecutionFault> {
    if !input.applies(schedule.body, view) {
        return Err(ExecutionFault::StaleInput);
    }
    if trips.len() != input.active_trips.len() {
        return Err(ExecutionFault::TripCount);
    }
    let mut by_run = BTreeMap::new();
    for row in traces {
        if schedule.occurrence(row.run).is_none() {
            return Err(ExecutionFault::UnknownRun(row.run));
        }
        if by_run.insert(row.run, row).is_some() {
            return Err(ExecutionFault::DuplicateRun(row.run));
        }
    }
    let services: BTreeMap<_, _> = input.services.iter().map(|s| (s.symbol, s)).collect();
    let mut runs = BTreeMap::new();
    let mut augmented = input.clone();
    for occurrence in schedule.occurrences() {
        let run = occurrence.run;
        let row = by_run.get(&run).ok_or(ExecutionFault::MissingRun(run))?;
        let admission =
            check_rights(schedule, row, cut).map_err(|f| ExecutionFault::Rights(Box::new(f)))?;
        for debit in &admission.debits {
            if !services.get(&run.service).is_some_and(|s| {
                s.consist.iter().any(|v| {
                    matches!(v.position, Position::Locomotive { .. })
                        && ResourceRef::Power(v.key) == debit.power.resource
                })
            }) {
                return Err(ExecutionFault::Power(run));
            }
            augmented.claims.extend([debit.crew, debit.power]);
        }
        runs.insert(run, admission);
    }
    let mut itineraries = Vec::with_capacity(trips.len());
    for (index, (trip, proof)) in input.active_trips.iter().zip(trips).enumerate() {
        if proof.input.cut != cut.cut || proof.input.anchor != cut.anchor {
            return Err(ExecutionFault::WrongCut(index));
        }
        let graph =
            DatedGraph::build(schedule, &proof.input).map_err(|cause| ExecutionFault::Graph {
                trip: index,
                cause: Box::new(cause),
            })?;
        for (i, offer) in proof.input.offers.iter().enumerate() {
            let run = offer.authority.run;
            if offer.retained.is_none() && graph.admission(i) != runs.get(&run) {
                return Err(ExecutionFault::DifferentAuthority { trip: index, run });
            }
        }
        itineraries.push(
            check_itinerary(trip, &graph, proof.legs)
                .map_err(|cause| ExecutionFault::Itinerary { trip: index, cause })?,
        );
    }
    let plan = check::check(schedule.body, &augmented, view);
    if !plan.passed || plan.fault.is_some() {
        return Err(ExecutionFault::Plan(Box::new(plan)));
    }
    Ok(CheckedExecution {
        plan,
        cut: cut.cut,
        anchor: cut.anchor,
        runs,
        itineraries,
    })
}

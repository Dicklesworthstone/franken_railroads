//! The departure admission projection uses the same custody transition code.

use super::{runtime::HandoffStep, *};
use crate::{
    Phase,
    frontier::{ExternalRequest, Frontier, OriginCounter, assign_external},
    movement::{DepartureConsist, MovementError, MovementScript, OperatingPlan},
};

#[derive(Clone, Copy)]
enum ProjectEvent {
    Departure(usize),
    Arrival(usize),
    Switch(usize),
    Handoff(HandoffAttemptId, u32),
}

impl BoundInterchange {
    /// Replay every roster writer and real terminal boundary in exact key
    /// order before checking departure manifests. This projection publishes
    /// nothing; execution rechecks the same joins against committed facts.
    pub(crate) fn project_departures(
        &self,
        script: &MovementScript,
        switches: &[ScheduledSwitch],
        departures: &[DepartureConsist],
        operating: Option<&OperatingPlan>,
    ) -> Result<(), MovementError> {
        let mut counters = BTreeMap::new();
        let mut events = Vec::new();
        for (index, run) in script.runs.iter().enumerate() {
            let mut counter = OriginCounter::new(run.train);
            for (step_index, step) in run.steps.iter().enumerate() {
                for (phase, at, boundary) in [
                    (
                        Phase::Movement,
                        step.enter,
                        (step_index == 0).then_some(ProjectEvent::Departure(index)),
                    ),
                    (Phase::Movement, step.exit, None),
                    (
                        Phase::Release,
                        step.clear,
                        (step_index + 1 == run.steps.len()).then_some(ProjectEvent::Arrival(index)),
                    ),
                ] {
                    let key = assign_external(
                        &Frontier::EMPTY,
                        ExternalRequest {
                            t: at,
                            phase,
                            target: run.train,
                        },
                        &mut counter,
                    )?;
                    if let Some(boundary) = boundary {
                        events.push((key, boundary));
                    }
                }
            }
            counters.insert(run.train, counter);
        }
        for (index, cut) in switches.iter().enumerate() {
            let counter = counters
                .get_mut(&cut.work.train)
                .ok_or(MovementError::Snapshot)?;
            let key = assign_external(
                &Frontier::EMPTY,
                ExternalRequest {
                    t: cut.at,
                    phase: Phase::Yard,
                    target: cut.work.train,
                },
                counter,
            )?;
            events.push((key, ProjectEvent::Switch(index)));
        }
        for (&attempt, rows) in &self.schedule {
            for (index, event) in rows.iter().enumerate() {
                events.push((event.key, ProjectEvent::Handoff(attempt, index as u32)));
            }
        }
        events.sort_by_key(|row| row.0);
        let mut roster = script.roster.clone();
        let mut state = self.state.clone();
        let mut arrivals = BTreeMap::new();
        let mut cuts = Vec::new();
        for (key, event) in events {
            match event {
                ProjectEvent::Departure(index) => departures[index].verify(&roster)?,
                ProjectEvent::Arrival(index) => {
                    let run = &script.runs[index];
                    let consist = roster.consist(run.train).ok_or(MovementError::Snapshot)?;
                    let at = run.steps.last().ok_or(MovementError::Snapshot)?.to;
                    for &car in &consist.cars {
                        arrivals.insert(
                            (car, run.train),
                            CarArrival {
                                car,
                                train: run.train,
                                at,
                                committed_by: key,
                            },
                        );
                    }
                }
                ProjectEvent::Switch(index) => {
                    let cut = &switches[index];
                    let at = super::super::switches::anchor(script, cut)?;
                    let run = script
                        .runs
                        .iter()
                        .find(|run| run.train == cut.work.train)
                        .ok_or(MovementError::Snapshot)?;
                    let carrier = operating
                        .and_then(|plan| plan.assignments.iter().find(|row| row.train == run.train))
                        .and_then(|row| row.commercial_carrier)
                        .unwrap_or(run.railroad);
                    self.after_switch(&mut state, &cut.work, at, carrier, key)
                        .map_err(MovementError::Interchange)?;
                    roster.switch(&cut.work)?;
                    cuts.push(CutFact {
                        key,
                        at,
                        work: cut.work.clone(),
                    });
                }
                ProjectEvent::Handoff(attempt, index) => {
                    self.advance(
                        &mut state,
                        &mut roster,
                        HandoffStep {
                            attempt,
                            index,
                            key,
                        },
                        &arrivals,
                        &cuts,
                    )
                    .map_err(MovementError::Interchange)?;
                }
            }
        }
        Ok(())
    }
}

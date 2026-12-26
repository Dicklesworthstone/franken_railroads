//! Named crews for the complete physical freight script. Calls keep their
//! requested departure basis when track occupation or finite power delays the
//! actual movement.
mod automatic;
pub(super) mod phase;
mod relief;
mod schedule;
mod transport;
pub(super) use schedule::Dispatch;

use crate::dispatch_crews::input::{CallTerms, CrewRoster};
use frr_core::{
    Digest,
    key::{EntityKey, RailroadId},
    service::{AssignmentId, AssignmentRef},
    time::Tick,
};
use frr_crew::hos::synthetic::ActivityKind;
use frr_kernel::movement::{
    CrewDistrict, CrewMovementPlan, CrewReleaseTransport, CrewRelief, CrewTransport,
    MovementReplay, MovementScript, MovementStage, TrainCrewAssignment, TrainCrewJob,
    connection::YardAnchorBinding,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    version: u32,
    territory: u32,
    jurisdiction: u32,
    roster: CrewRoster,
    actual_roster: Option<CrewRoster>,
    calls: Vec<Call>,
    /// Commit actual employee duty transitions alongside the physical journey.
    #[serde(default)]
    execute_duties: bool,
    /// Incoming crews at explicit stops, optionally transported from a depot.
    #[serde(default)]
    reliefs: Vec<relief::Relief>,
    /// Try the whole duty first, then complete chains with the fewest handovers.
    #[serde(default)]
    relief_candidates: Vec<relief::Relief>,
    /// Retry unissued onward calls on a finite, scenario-authored time grid.
    #[serde(default)]
    wait_for_crew: Option<schedule::WaitPolicy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    train: u64,
    terms: CallTerms,
    /// The last crew on this train travels after its final train work.
    #[serde(default)]
    release_transport: Option<transport::ReleaseTransport>,
}

pub(super) fn execute_duties(card: Option<&Value>) -> Result<bool, String> {
    card.map(|card| {
        serde_json::from_value::<Card>(card.clone())
            .map(|card| card.execute_duties)
            .map_err(|e| format!("freight crew card: {e}"))
    })
    .transpose()
    .map(|enabled| enabled.unwrap_or(false))
}

pub(super) struct CrewBinding {
    pub(super) plan: CrewMovementPlan,
    pub(super) reliefs: Vec<CrewRelief>,
    pub(super) transports: Vec<CrewTransport>,
    pub(super) release_transports: Vec<CrewReleaseTransport>,
    pub(super) assignments: Option<Vec<TrainCrewAssignment>>,
}

pub(super) fn bind_with_reliefs(
    card: &Value,
    script: &MovementScript,
    yards: &[YardAnchorBinding],
    requested: &BTreeMap<EntityKey, Tick>,
    digest: Digest,
) -> Result<CrewBinding, String> {
    let card: Card =
        serde_json::from_value(card.clone()).map_err(|e| format!("freight crew card: {e}"))?;
    if card.wait_for_crew.is_some() {
        return Err("wait_for_crew requires physical onward services".into());
    }
    bind_program(card, script, yards, requested, digest)
}

fn bind_card(
    card: Card,
    script: &MovementScript,
    yards: &[YardAnchorBinding],
    requested: &BTreeMap<EntityKey, Tick>,
    digest: Digest,
) -> Result<CrewMovementPlan, String> {
    let binding = bind_program(card, script, yards, requested, digest)?;
    if !binding.reliefs.is_empty()
        || !binding.transports.is_empty()
        || !binding.release_transports.is_empty()
        || binding.assignments.is_some()
    {
        return Err("crew relief requires fixed calls and explicit stopped-head handovers".into());
    }
    Ok(binding.plan)
}

fn bind_program(
    card: Card,
    script: &MovementScript,
    yards: &[YardAnchorBinding],
    requested: &BTreeMap<EntityKey, Tick>,
    digest: Digest,
) -> Result<CrewBinding, String> {
    let automatic = !card.relief_candidates.is_empty();
    if card
        .calls
        .iter()
        .any(|call| call.release_transport.is_some())
        && (!card.execute_duties || card.wait_for_crew.is_some())
    {
        return Err(
            "crew release transport requires execute_duties:true and fixed calls without wait_for_crew"
                .into(),
        );
    }
    if (!card.reliefs.is_empty() || automatic)
        && (!card.execute_duties || card.wait_for_crew.is_some())
    {
        return Err(
            "crew relief requires execute_duties:true and fixed calls without wait_for_crew".into(),
        );
    }
    if automatic {
        automatic::validate(&card.calls, &card.reliefs, &card.relief_candidates)?;
    }
    let (employees, regimes) = card.roster.facts(digest)?;
    let actual_employees = card
        .actual_roster
        .map(|actual| {
            let (employees, actual_regimes) = actual.facts(digest)?;
            if actual_regimes != regimes {
                return Err(
                    "actual freight crew roster must use the same authored regimes".to_owned(),
                );
            }
            Ok(employees)
        })
        .transpose()?;
    let mut terminals: BTreeMap<_, _> = yards
        .iter()
        .map(|row| (row.anchor, row.yard.get()))
        .collect();
    if terminals.len() != yards.len() {
        return Err("freight crew terminals must map to distinct physical anchors".into());
    }
    relief::bind_terminals(&card.reliefs, script, &mut terminals)?;
    relief::bind_terminals(&card.relief_candidates, script, &mut terminals)?;
    let mut choices = Vec::new();
    let mut calls = Vec::new();
    let mut reliefs = Vec::new();
    let mut seen = BTreeSet::new();
    let mut admitted = 0;
    for call in &card.calls {
        let train = super::physical::key(2, call.train)?;
        if !seen.insert(train) {
            return Err(format!(
                "duplicate freight crew call for train {}",
                call.train
            ));
        }
        call.terms.validate()?;
        u32::try_from(call.train)
            .map_err(|_| "freight crew train identity exceeds assignment ID range")?;
        if let Some(transport) = &call.release_transport
            && (transport.to_terminal == 0 || transport.duration_ms == 0)
        {
            return Err(
                "crew release transport requires a nonzero destination and positive duration_ms"
                    .into(),
            );
        }
        let Some(run) = script.runs.iter().find(|run| run.train == train) else {
            if script.roster.is_forming(train) {
                continue;
            }
            return Err(format!(
                "unknown physical train {} in crew call",
                call.train
            ));
        };
        admitted += 1;
        let first = run.steps.first().ok_or("empty freight crew route")?;
        let last = run.steps.last().ok_or("empty freight crew route")?;
        let origin = *terminals
            .get(&first.from)
            .ok_or("freight crew origin has no planning-yard mapping")?;
        let destination = *terminals
            .get(&last.to)
            .ok_or("freight crew destination has no planning-yard mapping")?;
        let requested_depart = requested.get(&train).copied().unwrap_or(first.enter);
        let journey = relief::Journey {
            call,
            run,
            version: card.version,
            origin,
            destination,
            requested_departure: requested_depart,
        };
        let (jobs, handovers) = relief::jobs(journey, &card.reliefs)?;
        if automatic {
            choices.push(automatic::Choice {
                train,
                primary: automatic::Proposal {
                    calls: jobs,
                    reliefs: handovers,
                },
                alternatives: automatic::alternatives(journey, &card.relief_candidates)?,
            });
        } else {
            calls.extend(jobs);
            reliefs.extend(handovers);
        }
    }
    if admitted != script.runs.len() {
        return Err("freight crew card requires one call for every physical train".into());
    }
    let plan = CrewMovementPlan {
        employees,
        actual_employees,
        regimes,
        terminals,
        districts: script
            .resources
            .iter()
            .map(|resource| {
                (
                    resource.unit,
                    CrewDistrict {
                        territory: card.territory,
                        jurisdiction: card.jurisdiction,
                    },
                )
            })
            .collect(),
        calls,
    };
    let mut binding = if automatic {
        automatic::bind(plan, choices)?
    } else {
        CrewBinding {
            plan,
            reliefs,
            transports: Vec::new(),
            release_transports: Vec::new(),
            assignments: None,
        }
    };
    binding.transports = transport::selected(&binding.plan, script, &binding.reliefs)?;
    binding.release_transports =
        transport::selected_releases(&binding.plan, script, &binding.reliefs)?;
    Ok(binding)
}

/// Show issued calls and committed movement facts, never a future clearance or
/// release inferred from the compiler's privately resolved traffic schedule.
pub(super) fn report(
    replay: &MovementReplay,
    plan: &CrewMovementPlan,
    requested: &BTreeMap<EntityKey, Tick>,
    until: Tick,
) -> Result<Value, String> {
    let journals = replay
        .crew_duty_journals()
        .map_err(|e| format!("freight crew actual duties: {e}"))?;
    let mut coverage = Vec::new();
    for crew in replay.crew_coverage() {
        let call = plan
            .calls
            .iter()
            .find(|call| call.train == crew.train && call.job.id == crew.assignment)
            .ok_or("committed crew coverage has no issued call")?;
        if call.job.call_at > until {
            continue;
        }
        let report_at = call
            .job
            .duty
            .suffix
            .first()
            .ok_or("issued crew call has no duty interval")?
            .from;
        let requested_depart = if crew.first_step == 0 {
            requested
                .get(&crew.train)
                .copied()
                .unwrap_or(crew.operate_from)
        } else {
            crew.operate_from
        };
        let departure = replay.observations().find_map(|(event, row)| {
            (row.train == crew.train
                && row.step == crew.first_step
                && row.stage == MovementStage::Enter)
                .then_some(event)
        });
        let stop = replay.observations().find_map(|(event, row)| {
            (row.train == crew.train
                && row.step == crew.last_step
                && matches!(
                    row.stage,
                    MovementStage::HeadExit | MovementStage::RearClear
                )
                && event.t == crew.operate_until)
                .then_some((event, row.stage))
        });
        let clearance = stop
            .filter(|(_, stage)| *stage == MovementStage::RearClear)
            .map(|(event, _)| event);
        let elapsed = until.min(departure.map_or(until, |event| event.t));
        let wait = (i128::from(elapsed.get()) - i128::from(requested_depart.get())).max(0);
        let journal = journals.as_ref().and_then(|journals| {
            journals.iter().find(|journal| {
                journal.train == crew.train
                    && journal.assignment == crew.assignment
                    && journal.employee == crew.engineer
            })
        });
        let operating_start = journal.and_then(|journal| {
            journal
                .closed
                .iter()
                .find(|row| row.record.activity == ActivityKind::Operating)
                .map(|row| row.opened_by)
                .or_else(|| {
                    journal
                        .open
                        .as_ref()
                        .filter(|row| row.activity == ActivityKind::Operating)
                        .map(|row| row.opened_by)
                })
        });
        let release_event = journals.as_ref().and_then(|journals| {
            [crew.engineer, crew.conductor]
                .into_iter()
                .map(|employee| {
                    journals
                        .iter()
                        .find(|journal| {
                            journal.train == crew.train
                                && journal.assignment == crew.assignment
                                && journal.employee == employee
                        })?
                        .released_by
                })
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .max()
        });
        let release_ms = if journals.is_some() {
            release_event.map(|event| event.t.get())
        } else {
            clearance.map(|_| crew.release.get())
        };
        let status = if journals.is_some() {
            if release_event.is_some() {
                "released"
            } else {
                match journal.and_then(|journal| journal.open.as_ref()) {
                    Some(open) => match open.activity {
                        ActivityKind::Operating => "operating",
                        ActivityKind::DeadheadToAssignment => "travelling_to_relief",
                        ActivityKind::Securement => "securing",
                        ActivityKind::AdministrativeHandover => "administrative_handover",
                        ActivityKind::AwaitingTransport => "awaiting_transport",
                        ActivityKind::DeadheadTowardRelease => "travelling_toward_release",
                        _ => "awaiting_departure",
                    },
                    None => "called",
                }
            }
        } else if clearance.is_some() {
            "movement_complete"
        } else if departure.is_some() {
            "operating"
        } else if until < report_at {
            "called"
        } else {
            "awaiting_departure"
        };
        let mut row = json!({
            "train": crew.train.serial().to_string(),
            "assignment": crew.assignment.id.get(),
            "assignment_version": crew.assignment.version,
            "engineer": crew.engineer.serial().to_string(),
            "conductor": crew.conductor.serial().to_string(),
            "operating_carrier": crew.operating_carrier.get(),
            "called_ms": call.job.call_at.get(),
            "report_ms": report_at.get(),
            "requested_departure_ms": requested_depart.get(),
            "operate_from_ms": operating_start.or(departure).map(|event| event.t.get()),
            "operate_until_ms": stop.map(|(event, _)| event.t.get()),
            "release_ms": release_ms,
            "departure_wait_ms": wait.to_string(),
            "crew_wait_ms": "0",
            "power_wait_ms": "0",
            "traffic_wait_ms": wait.to_string(),
            "status": status,
            "departure_event": departure,
            "clearance_event": clearance,
        });
        if journals.is_some() {
            row["first_step"] = json!(crew.first_step);
            row["last_step"] = json!(crew.last_step);
            row["operating_start_event"] = json!(operating_start);
            row["operating_stop_event"] = json!(stop.map(|(event, _)| event));
            row["actual_report_ms"] = json!(journal.map(|journal| journal.reported_by.t.get()));
            row["report_event"] = json!(journal.map(|journal| journal.reported_by));
            row["release_event"] = json!(release_event);
        }
        coverage.push(row);
    }
    let mut report = json!({
        "basis": "declared_synthetic_crew_calls_and_committed_movement",
        "release_basis": "scheduled_securement_and_handover_end_not_actual_duty_journal",
        "as_of_ms": until.get(),
        "coverage": coverage,
    });
    if let Some(journals) = journals {
        report["basis"] = json!("declared_synthetic_crew_calls_and_committed_duty_and_movement");
        report["release_basis"] = json!("committed_crew_duty_release");
        report["actual_duties"] = json!(journals);
        if plan.calls.iter().any(|call| {
            call.job
                .duty
                .suffix
                .last()
                .is_some_and(|row| row.activity == ActivityKind::DeadheadTowardRelease)
        }) {
            report["release_transports"] = json!(
                replay
                    .crew_release_transports()
                    .map_err(|e| format!("freight crew release transport events: {e}"))?
            );
        }
        if plan.calls.iter().any(|call| {
            call.job
                .duty
                .suffix
                .first()
                .is_some_and(|row| row.activity == ActivityKind::DeadheadToAssignment)
        }) {
            report["transports"] = json!(
                replay
                    .crew_transports()
                    .map_err(|e| format!("freight crew transport events: {e}"))?
            );
        }
        report["reliefs"] = json!(
            replay
                .crew_reliefs()
                .map_err(|e| format!("freight crew relief events: {e}"))?
        );
        report["actual_duty_audits"] = json!(
            replay
                .audit_crew_duties(until)
                .map_err(|e| format!("freight crew duty audit: {e}"))?
        );
        report["committed_duty_audits"] = json!(
            replay
                .crew_duty_audits()
                .map_err(|e| format!("freight crew committed duty audits: {e}"))?
                .ok_or("freight crew execution has no committed audit state")?
        );
    }
    Ok(report)
}

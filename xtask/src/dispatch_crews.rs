//! Assign complete crews to dated timetable occurrences before priority freight dispatch.
pub(crate) mod input;
pub(crate) mod supply;

use crate::{
    dispatch_freight::{Scenario as Freight, booking_report, capacity_table, run_scenario_command},
    plan_trip::{DatedGraph, Timetable, occurrence},
};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    service::{AssignmentId, AssignmentRef, ServiceRun},
    time::Tick,
};
use frr_crew::roster::{CallOutcome, RosterRefusal};
use frr_plan_solve::{
    booking::{BookingFault, SectionCapacity, book_freight},
    itinerary::SearchFault,
};
use input::{CallTerms, CrewRoster};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    process::ExitCode,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    freight: Freight,
    crew: CrewRoster,
    calls: BTreeMap<String, CallTerms>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StaffingInput {
    pub crew: CrewRoster,
    pub calls: BTreeMap<String, CallTerms>,
}

pub(crate) struct Staffing {
    pub held: BTreeSet<ServiceRun>,
    pub calls: Vec<Value>,
}

impl Staffing {
    pub(crate) fn effective_capacity(&self, published: &[SectionCapacity]) -> Vec<SectionCapacity> {
        published
            .iter()
            .map(|row| SectionCapacity {
                section: row.section,
                capacity: if self.held.contains(&row.section.run) {
                    0
                } else {
                    row.capacity
                },
            })
            .collect()
    }
}

pub(crate) fn staff(
    input: StaffingInput,
    table: &Timetable,
    dated: &DatedGraph,
    digest: Digest,
) -> Result<Staffing, String> {
    let StaffingInput {
        crew: roster,
        calls: terms,
    } = input;
    let (mut board, regimes) = roster.build(digest)?;
    let services: BTreeSet<_> = table.service_sections().map(|(name, _)| name).collect();
    if let Some(unknown) = terms.keys().find(|s| !services.contains(s.as_str())) {
        return Err(format!("crew call names unknown service {unknown:?}"));
    }
    let mut jobs = Vec::new();
    for (index, (&run, name)) in dated.trains.iter().enumerate() {
        let terms = terms
            .get(name)
            .ok_or_else(|| format!("missing crew call for {name:?}"))?;
        let window = &dated.windows[&run];
        let id = u32::try_from(index + 1).map_err(|_| "too many crew calls")?;
        let assignment = AssignmentRef {
            id: AssignmentId::new(id),
            version: run.version,
        };
        let mut job = terms.job(
            assignment,
            window.origin,
            window.destination,
            window.departure,
            window.finish,
        )?;
        // This timetable-only adapter has no separate operating-leg override.
        // Physical execution binds its calls to the independently selected
        // operator instead, including the host of a haulage movement.
        job.operating_carrier = window.carrier;
        jobs.push((run, name, job));
    }
    jobs.sort_unstable_by_key(|(_, _, job)| (job.call_at, job.id));
    let mut held = BTreeSet::new();
    let mut calls = Vec::with_capacity(jobs.len());
    for (run, name, job) in jobs {
        let mut row = json!({
            "service": name,
            "run": occurrence(run),
            "assignment": job.id.id.get(),
            "operating_carrier": job.operating_carrier.get(),
            "call_ms": job.call_at.get(),
            "report_ms": job.duty.suffix[0].from.get(),
            "release_ms": job.duty.suffix.last().expect("positive securement").to.get(),
            "from": job.origin,
            "to": job.destination,
            "territories": job.territories,
            "jurisdictions": job.jurisdictions,
        });
        match board.assign(&job, &regimes).map_err(|e| e.to_string())? {
            CallOutcome::Call {
                engineer,
                conductor,
                deadlines,
            } => {
                row["status"] = json!("staffed");
                row["engineer"] = json!(engineer.serial().to_string());
                row["conductor"] = json!(conductor.serial().to_string());
                row["deadlines"] = json!(deadlines);
            }
            CallOutcome::Hold { rejections } => {
                row["status"] = json!("unstaffed");
                row["rejections"] = rejections
                    .into_iter()
                    .map(|candidate| {
                        json!({
                            "employee": candidate.employee.serial().to_string(),
                            "role": candidate.role,
                            "reason": candidate.reason.code(),
                            "detail": refusal_detail(&candidate.reason),
                        })
                    })
                    .collect();
                held.insert(run);
            }
        }
        calls.push(row);
    }
    Ok(Staffing { held, calls })
}

fn refusal_detail(reason: &RosterRefusal) -> Value {
    use RosterRefusal::*;
    match reason {
        Roster(error) => json!(error.to_string()),
        IncompleteCrew { missing } => json!({"missing_role": missing}),
        DuplicateMember(id) | DuplicateRole(id) | UnknownEmployee(id) => {
            json!({"employee": id.serial().to_string()})
        }
        MissingCertificate { jurisdiction, .. } | ExpiredCertificate { jurisdiction, .. } => {
            json!({"jurisdiction": jurisdiction})
        }
        Territory { territory, .. } => json!({"territory":territory}),
        OperatingCarrier { carrier, .. } => json!({"operating_carrier":carrier.get()}),
        Reserved { by, until, .. } => json!({"assignment":by.id.get(), "until_ms":until.get()}),
        WrongTerminal { at, needed, .. } => json!({"at":at,"needed":needed}),
        Unavailable { until, .. } => json!({"until_ms":until.get()}),
        CallLead { earliest_report } => json!({"earliest_report_ms":earliest_report.get()}),
        Hos(fault) => json!({"fault":fault}),
        HosInRegime {
            regime_id,
            regime_version,
            fault,
        } => json!({"regime_id":regime_id,"regime_version":regime_version,"fault":fault}),
    }
}

fn dispatch(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let Scenario {
        freight,
        crew,
        calls,
    } = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if freight.staffing.is_some() {
        return Err(
            "crew staffing was supplied both inside freight and in the crew scenario".into(),
        );
    }
    dispatch_staffed(freight, StaffingInput { crew, calls }, Digest::hash(bytes))
}

pub(crate) fn dispatch_staffed(
    freight: Freight,
    staffing: StaffingInput,
    digest: Digest,
) -> Result<(Value, ExitCode), String> {
    let cut = EvidenceCutId::from_digest(digest);
    let (plan, dated) = freight.timetable.expand()?;
    let published = capacity_table(&freight.timetable, &dated, &freight.capacities)?;
    let staffing = staff(staffing, &freight.timetable, &dated, digest)?;
    let effective = staffing.effective_capacity(&published.issued);
    let built_at = Tick::new(freight.built_at_ms);
    let requests = freight.requests()?;
    let supply = supply::ServiceSupply {
        dated: &dated,
        plan,
        cut,
        built_at,
        published: &published.issued,
        held: &staffing.held,
    };
    let result = book_freight(
        plan,
        cut,
        &dated.movements,
        &dated.transfers,
        &effective,
        &requests,
        built_at,
    )
    .and_then(|batch| {
        let mut report = booking_report(&freight, plan, cut, &dated, &published, &batch);
        supply.explain(&batch, &mut report)?;
        Ok(report)
    });
    match result {
        Ok(mut report) => {
            report["schema"] = json!("frr.crewed-freight/v1");
            report["staffed_runs"] = json!(staffing.calls.len() - staffing.held.len());
            report["unstaffed_runs"] = json!(staffing.held.len());
            report["crew_calls"] = json!(staffing.calls);
            Ok((report, ExitCode::SUCCESS))
        }
        Err(BookingFault::Search(SearchFault::Checker(fault))) => Ok((
            json!({
                "schema":"frr.crewed-freight/v1","status":"checker_failure","input_digest":cut,"fault":format!("{fault:?}")
            }),
            ExitCode::FAILURE,
        )),
        Err(fault) => Err(format!("freight booking: {fault:?}")),
    }
}

pub fn run(args: &[String]) -> ExitCode {
    run_scenario_command("dispatch-crews", args, dispatch)
}

//! Execute dated boarding closes and deliver their misses to the car planner.
//! Synthetic arrival/work inputs can be authored or executed by the shared
//! physical replay and a finite terminal handling queue.
pub(crate) mod bundles;
mod commercial;
pub(crate) use commercial::crew_pay::{Terms as CrewPayTerms, price_duties};
pub(crate) mod compare;
mod crews;
mod equipment;
mod fuel;
pub(crate) use fuel::{bind_replay_fuel, fuel_quantities};
mod input;
mod interchange;
mod maintenance;
pub(crate) use maintenance::{protect_replay, report as maintenance_report};
mod onward;
mod output;
mod performance;
mod physical;
mod power;
mod resources;
pub(crate) mod returned;
mod unloading;

use crate::{
    dispatch_freight::{Capacity, CapacityTable, capacity_table},
    gen_topology::write_report,
    plan_trip::{DatedGraph, Release, Timetable, gap_report, occurrence},
};
use frr_core::{Digest, ids::EvidenceCutId, key::EntityKey, time::Tick};
use frr_kernel::boarding::{BoardingDisposition, BoardingReplay};
use frr_plan_solve::{
    booking::{BookingOutcome, BookingRequest, FreightBook, Section},
    itinerary::CheckedTrip,
    recovery::{MissReport, RecoveryOutcome},
    session::{FreightInput, FreightSession, ReleaseBatch, SessionDecision},
};
use input::{Attempt, Promise, Scenario};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "cargo xtask run-freight --scenario <scenario.json> --until-ms <tick> [--checkpoint <file>] [--resume <file>]";
const SCHEMA: &str = "frr.boarding-recovery-snapshot/v3";

struct Options<'a> {
    scenario: &'a str,
    until: Tick,
    checkpoint: Option<&'a str>,
    resume: Option<&'a str>,
}
fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let (mut scenario, mut until, mut checkpoint, mut resume) = (None, None, None, None);
    let mut args = args.iter().map(String::as_str);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--scenario" if scenario.is_none() => scenario = Some(value),
            "--until-ms" if until.is_none() => {
                until = Some(Tick::new(
                    value
                        .parse()
                        .map_err(|_| "until-ms must be a signed 64-bit tick")?,
                ))
            }
            "--checkpoint" if checkpoint.is_none() => checkpoint = Some(value),
            "--resume" if resume.is_none() => resume = Some(value),
            _ => return Err(format!("unknown or repeated option {flag}")),
        }
    }
    let scenario = scenario.ok_or("missing --scenario")?;
    if let Some(output) = checkpoint {
        let input_path =
            std::fs::canonicalize(scenario).map_err(|e| format!("scenario path: {e}"))?;
        if Path::new(output) == Path::new(scenario)
            || std::fs::canonicalize(output).is_ok_and(|path| path == input_path)
        {
            return Err("checkpoint must not overwrite the scenario".into());
        }
    }
    Ok(Options {
        scenario,
        until: until.ok_or("missing --until-ms")?,
        checkpoint,
        resume,
    })
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    schema: String,
    input: Digest,
    until_ms: i64,
    boarding: Vec<u8>,
    boarding_digest: Digest,
    planning: Vec<u8>,
    physical: Option<physical::Saved>,
    onward: Option<onward::Saved>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unloading: Option<unloading::Saved>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    empty_resources: Option<resources::Saved>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    returned: Option<returned::Saved>,
}

/// Reports require both a committed close and actual committed readiness.
/// Preparing a future delivery never makes it available to the planner.
fn generated_reports(
    replay: &BoardingReplay,
    attempts: &[Attempt],
) -> Result<Vec<MissReport>, String> {
    let mut reports = Vec::new();
    for outcome in replay.outcomes() {
        if outcome.disposition != BoardingDisposition::Missed {
            continue;
        }
        let attempt = attempts
            .iter()
            .find(|a| a.car == outcome.car && a.boarding == outcome.boarding)
            .ok_or("committed outcome has no booked attempt")?;
        let Some(available) = attempt.ready else {
            // A held interchange car supplies no available-car report. Its
            // actual missed close remains visible without fabricating release.
            continue;
        };
        let ready = replay
            .ready_event(outcome.boarding, outcome.car)
            .ok_or("miss has no committed readiness fact")?;
        if ready.t != available {
            return Err("report readiness differs from its committed boarding event".into());
        }
        let observed = outcome.close_event.t.max(ready.t);
        let delivered = observed
            .checked_add(attempt.report_lag)
            .map_err(|e| e.to_string())?;
        let mut identity = b"frr.run-freight/boarding-miss/v1\0".to_vec();
        identity.extend_from_slice(replay.input_digest().as_bytes());
        identity.extend_from_slice(attempt.trip.receipt.itinerary.as_bytes());
        identity.extend_from_slice(&outcome.close_event.to_bytes());
        identity.extend_from_slice(&ready.to_bytes());
        identity.extend_from_slice(&attempt.car.to_bytes());
        reports.push(MissReport {
            id: Digest::hash(&identity),
            car: attempt.car,
            shipment: attempt.trip.trip.shipment,
            promise: attempt.trip.trip.promise,
            replaces: attempt.trip.receipt.itinerary,
            missed_leg: attempt.leg,
            location: attempt.trip.trip.legs[attempt.leg].yard,
            arrived_at: attempt.arrived,
            ready_at: available,
            observed_at: observed,
            delivered_at: delivered,
        });
    }
    reports.sort_by_key(|r| (r.delivered_at, r.id));
    Ok(reports)
}

fn execute(bytes: &[u8], options: &Options<'_>) -> Result<Value, String> {
    let scenario = Scenario::parse(bytes)?;
    execute_scenario(&scenario, Digest::hash(bytes), options)
}

fn execute_scenario(
    scenario: &Scenario,
    digest: Digest,
    options: &Options<'_>,
) -> Result<Value, String> {
    let table = &scenario.timetable;
    let (plan, dated) = table.expand()?;
    let capacities = capacity_table(table, &dated, &scenario.capacities)?;
    if let Some(physical) = &scenario.physical {
        physical.check_positioning_capacity(&dated, &capacities)?;
    }
    let mut physical = scenario
        .physical
        .as_ref()
        .map(|source| {
            source.prepare(
                table.epoch(),
                &dated,
                digest,
                &scenario
                    .commercial
                    .as_ref()
                    .map(commercial::Program::fuel_period_ends)
                    .unwrap_or_default(),
            )
        })
        .transpose()?;
    let prepared = scenario.prepare(digest, plan, &dated, &capacities, physical.as_ref())?;

    // Resolve the finite script to prepare its private delivery schedule.
    // The observable planning view only consumes the delivered prefix.
    let mut source =
        BoardingReplay::with_causes(prepared.boarding.clone(), prepared.causes.clone())
            .map_err(|e| format!("boarding inputs: {e:?}"))?;
    source
        .run(u64::MAX)
        .map_err(|e| format!("boarding execution: {e:?}"))?;
    let mut reports = generated_reports(&source, &prepared.attempts)?;
    let mut onward = if let Some(physical) = &physical {
        if physical.onward.is_empty() {
            None
        } else {
            // Resolve physical stages and their authenticated miss deliveries
            // together. The public session below consumes only the delivered
            // prefix, including misses discovered at later transfer yards.
            onward::prepare(physical, &prepared, &source, &reports, &dated, digest)?
        }
    } else {
        None
    };
    if let Some(source) = &onward {
        reports = source.reports.clone();
    }
    let unloading = scenario
        .unloading
        .as_ref()
        .map(|program| {
            unloading::prepare(
                program,
                scenario.demand()?,
                &prepared,
                &reports,
                &dated,
                physical
                    .as_mut()
                    .ok_or("unloading requires physical execution")?,
                onward.as_mut(),
            )
        })
        .transpose()?;
    let continuation = returned::Context::prepare(
        scenario,
        crate::assign_car_orders::Reporter {
            timetable: table,
            dated: &dated,
            capacities: &capacities,
        },
        digest,
        &prepared,
        &reports,
        (physical.as_ref(), onward.as_ref(), unloading.as_ref()),
    )?;
    let schema = if continuation.is_some() {
        returned::SCHEMA
    } else {
        SCHEMA
    };
    let pending_releases = prepared
        .releases
        .iter()
        .filter(|batch| batch.at > options.until)
        .count();
    let (mut boarding, mut session);
    let mut physical_saved = None;
    let mut onward_saved = None;
    let mut unloading_saved = None;
    if let Some(path) = options.resume {
        let saved: Saved = serde_json::from_slice(
            &std::fs::read(path).map_err(|e| format!("read checkpoint {path}: {e}"))?,
        )
        .map_err(|e| format!("invalid checkpoint: {e}"))?;
        if saved.schema != schema || saved.input != digest {
            return Err("checkpoint belongs to a different scenario or schema".into());
        }
        if options.until < Tick::new(saved.until_ms) {
            return Err("cannot resume to an earlier observation horizon".into());
        }
        boarding = BoardingReplay::restore_with_causes(
            prepared.boarding.clone(),
            prepared.causes.clone(),
            &saved.boarding,
            saved.boarding_digest,
        )
        .map_err(|e| format!("boarding checkpoint: {e:?}"))?;
        session = FreightSession::restore(
            prepared.input.clone(),
            prepared.releases.clone(),
            reports.clone(),
            &saved.planning,
        )
        .map_err(|e| format!("planning checkpoint: {e:?}"))?;
        if session.horizon() != Some(Tick::new(saved.until_ms)) {
            return Err("checkpoint horizons disagree".into());
        }
        let mut expected =
            BoardingReplay::with_causes(prepared.boarding.clone(), prepared.causes.clone())
                .map_err(|e| format!("boarding inputs: {e:?}"))?;
        expected
            .run_until(Tick::new(saved.until_ms), u64::MAX)
            .map_err(|e| format!("boarding checkpoint horizon: {e:?}"))?;
        if expected.checkpoint() != boarding.checkpoint() {
            return Err("boarding checkpoint is not the committed prefix at its horizon".into());
        }
        match (&physical, &saved.physical) {
            (Some(source), Some(snapshot)) => {
                source.verify_saved(snapshot, Tick::new(saved.until_ms))?
            }
            (None, None) => (),
            _ => return Err("checkpoint physical source disagrees with the scenario".into()),
        }
        match (
            scenario
                .resolved
                .as_ref()
                .and_then(|source| source.empty_resources.as_ref()),
            &saved.empty_resources,
        ) {
            (Some(source), Some(snapshot)) => {
                source.verify_saved(snapshot, Tick::new(saved.until_ms))?
            }
            (None, None) => (),
            _ => return Err("checkpoint empty resources disagree with the scenario".into()),
        }
        physical_saved = saved.physical;
        match (&onward, &saved.onward) {
            (Some(source), Some(snapshot)) => {
                source.verify_saved(snapshot, Tick::new(saved.until_ms))?
            }
            (None, None) => (),
            _ => return Err("checkpoint onward execution disagrees with the scenario".into()),
        }
        onward_saved = saved.onward;
        match (&unloading, &saved.unloading) {
            (Some(source), Some(snapshot)) => {
                source.verify_saved(snapshot, Tick::new(saved.until_ms))?
            }
            (None, None) => (),
            _ => return Err("checkpoint unloading disagrees with the scenario".into()),
        }
        unloading_saved = saved.unloading;
        match (&continuation, &saved.returned) {
            (Some(source), Some(snapshot)) => {
                source.verify_saved(snapshot, Tick::new(saved.until_ms))?
            }
            (None, None) => (),
            _ => return Err("checkpoint return differs from the scenario".into()),
        }
    } else {
        boarding = BoardingReplay::with_causes(prepared.boarding, prepared.causes)
            .map_err(|e| format!("boarding inputs: {e:?}"))?;
        session = FreightSession::new(prepared.input, prepared.releases, reports.clone())
            .map_err(|e| format!("planning inputs: {e:?}"))?;
    }
    boarding
        .run_until(options.until, u64::MAX)
        .map_err(|e| format!("boarding execution: {e:?}"))?;
    session
        .advance_until(options.until)
        .map_err(|e| format!("delivered recovery: {e:?}"))?;
    // A prior recovery can consume a later car's reservation. Never
    // execute a boarding compiled against a different original itinerary.
    input::check_observed_bookings(
        &prepared.attempts,
        &prepared.direct,
        &session,
        options.until,
    )?;
    let empty_view = scenario
        .resolved
        .as_ref()
        .and_then(|source| source.empty_resources.as_ref())
        .map(|source| source.advance(options.until))
        .transpose()?;
    let physical_view = physical
        .as_ref()
        .map(|source| source.advance(options.until, physical_saved.as_ref()))
        .transpose()?;
    let mut onward_view = onward
        .as_ref()
        .map(|source| {
            // Future requests must not disclose which physical cars will be
            // assigned, even in an otherwise empty location report.
            let visible = session
                .decisions()
                .iter()
                .filter_map(|decision| match decision {
                    SessionDecision::Release { plan, .. } => Some(&plan.bookings),
                    _ => None,
                })
                .flatten()
                .map(|b| {
                    let car = b.request.release.car;
                    (car, prepared.promises[&car])
                })
                .collect();
            source.advance(
                options.until,
                onward_saved.as_ref(),
                &boarding,
                &dated,
                &visible,
            )
        })
        .transpose()?;
    // A direct load shares the terminal and handling queue with connecting
    // freight. Its terminal arrival is observed on the pickup train itself.
    // Never earn on the private full replay or on an itinerary forecast.
    let mut final_legs = onward_view
        .as_mut()
        .map(|v| std::mem::take(&mut v.final_legs))
        .unwrap_or_default();
    for (trip, expected) in &prepared.direct {
        if trip.trip.built_at > options.until {
            continue;
        }
        let observed = physical_view
            .as_ref()
            .ok_or("direct freight needs a physical replay")?
            .arrivals
            .get(&(expected.train, expected.car));
        if observed != (expected.committed_by.t <= options.until).then_some(expected) {
            return Err("direct terminal arrival disagrees with physical replay".into());
        }
        if final_legs
            .insert(trip.receipt.itinerary, observed.map(|a| a.committed_by))
            .is_some()
        {
            return Err("duplicate physical coverage of direct itinerary".into());
        }
    }
    let unloading_view = unloading
        .as_ref()
        .map(|source| {
            source.advance(
                options.until,
                unloading_saved.as_ref(),
                &session,
                &final_legs,
            )
        })
        .transpose()?;
    let returned_view = continuation
        .as_ref()
        .map(|source| source.advance(options.until))
        .transpose()?;
    // A failed allocation must not publish a new checkpoint. Replaying the
    // same scenario and horizon reconstructs the same commercial prefix.
    // The onward replay includes the incoming trains. Pick one complete
    // physical prefix; adding both would charge those employees twice.
    let loaded_crews = if let Some(view) = &onward_view {
        view.crew_duties
            .as_deref()
            .map(|journals| commercial::crew_pay::Actual {
                journals,
                coverage: &view.crew_coverage,
            })
    } else {
        physical_view.as_ref().and_then(|view| {
            view.crew_duties
                .as_deref()
                .map(|journals| commercial::crew_pay::Actual {
                    journals,
                    coverage: &view.crew_coverage,
                })
        })
    };
    let mut journals = Vec::new();
    let mut coverage = Vec::new();
    let mut has_crews = false;
    if let Some(view) = &empty_view
        && let Some(empty) = &view.crew_duties
    {
        has_crews = true;
        journals.extend_from_slice(empty);
        coverage.extend_from_slice(&view.crew_coverage);
    }
    if let Some(actual) = loaded_crews {
        has_crews = true;
        journals.extend_from_slice(actual.journals);
        coverage.extend_from_slice(actual.coverage);
    }
    if let Some(next) = &returned_view {
        journals.extend_from_slice(&next.duties);
        coverage.extend_from_slice(&next.coverage);
    }
    let actual_crews = has_crews.then_some(commercial::crew_pay::Actual {
        journals: &journals,
        coverage: &coverage,
    });
    // The onward journal already includes incoming work. Use its complete
    // terminal prefix once, including when its legacy terminal report is empty.
    let actual_terminal_handling = if let Some(view) = &onward_view {
        Some(commercial::terminal_handling::Actual {
            starts: &view.terminal_starts,
            completions: &view.terminal_completions,
        })
    } else {
        physical_view
            .as_ref()
            .map(|view| commercial::terminal_handling::Actual {
                starts: &view.terminal_starts,
                completions: &view.terminal_completions,
            })
    };
    let mut actual_fuel = fuel::combine(
        empty_view.as_ref().and_then(|view| view.fuel.as_ref()),
        onward_view
            .as_ref()
            .and_then(|view| view.fuel.as_ref())
            .or_else(|| physical_view.as_ref().and_then(|view| view.fuel.as_ref())),
        scenario
            .resolved
            .as_ref()
            .and_then(|source| source.empty_resources.as_ref())
            .and_then(|source| source.fuel_prior.as_ref()),
        options.until,
    )?;
    let mut earlier_fuel = None;
    if let Some((prior, next)) = returned_view.as_ref().and_then(|v| v.fuel.as_ref()) {
        earlier_fuel = actual_fuel.as_ref().map(|stock| stock.report.clone());
        actual_fuel = fuel::combine(actual_fuel.as_ref(), Some(next), Some(prior), options.until)?;
        if let Some(fuel) = &mut actual_fuel {
            fuel.report["movement_scope"] = json!("empty_supply_incoming_onward_and_returned_car");
        }
    }
    let commercial = match (&scenario.resolved, &scenario.commercial) {
        (Some(resolved), Some(program)) => Some(
            resolved.report(
                program,
                &session,
                &dated,
                commercial::Actual {
                    physical: physical.as_ref(),
                    final_legs: Some(&final_legs),
                    crews: actual_crews,
                    terminal_handling: actual_terminal_handling,
                    fuel: actual_fuel.as_ref(),
                    detention: unloading_view.as_ref().map(|view| &view.detention),
                    returned: returned_view
                        .as_ref()
                        .and_then(|view| view.shipment.as_ref()),
                },
                options.until,
            )?,
        ),
        _ => None,
    };
    let checkpoint = boarding.checkpoint();
    let saved = Saved {
        schema: schema.into(),
        input: digest,
        until_ms: options.until.get(),
        boarding: checkpoint.bytes().to_vec(),
        boarding_digest: checkpoint.digest(),
        planning: session.checkpoint(),
        physical: physical_view.as_ref().map(|view| view.saved.clone()),
        onward: onward_view.as_ref().map(|view| view.saved.clone()),
        unloading: unloading_view.as_ref().map(|view| view.saved.clone()),
        empty_resources: empty_view.as_ref().map(|view| view.saved.clone()),
        returned: returned_view.as_ref().map(|view| view.saved.clone()),
    };
    let saved_bytes = serde_json::to_vec(&saved).map_err(|e| e.to_string())?;
    let mut report = output::report(output::Report {
        table,
        dated: &dated,
        capacities: &capacities,
        promises: &prepared.promises,
        boarding: &boarding,
        session: &session,
        reports: &reports,
        digest,
        timetable: plan.digest,
        until: options.until,
        checkpoint: Digest::hash(&saved_bytes),
        pending_releases,
    });
    report["terminal_service"] = performance::report(
        &session,
        &prepared.promises,
        Some(&final_legs),
        options.until,
    );
    if let Some(value) = commercial {
        if value["pending"] == true {
            report["status"] = json!("paused");
        }
        report["commercial"] = value;
    }
    if let Some(view) = empty_view {
        if view.pending != 0 {
            report["status"] = json!("paused");
        }
        report["empty_resources"] = view.report;
    }
    if let Some(view) = physical_view {
        report["scope"] =
            json!("synthetic_physical_arrival_terminal_handling_and_delivered_recovery");
        if view.pending != 0 {
            report["status"] = json!("paused");
        }
        report["physical"] = view.report;
    }
    if let Some(view) = onward_view {
        report["scope"] = json!("synthetic_physical_onward_carriage_and_delivered_recovery");
        report["boarded"] = json!(view.made);
        report["connections_made"] = json!(view.made);
        report["missed"] = json!(view.missed);
        if view.pending != 0 {
            report["status"] = json!("paused");
        }
        report["onward"] = view.report;
    }
    if let Some(view) = unloading_view {
        if view.pending {
            report["status"] = json!("paused");
        }
        report["unloading"] = view.report;
    }
    if let Some(view) = actual_fuel {
        if view.pending {
            report["status"] = json!("paused");
        }
        // One journey inventory is available at every horizon. At and after
        // handoff the loaded report also carries the complete actual history;
        // the empty report retains its own prefix for resource attribution.
        if report["onward"].get("fuel").is_some() {
            report["onward"]["fuel"] = earlier_fuel.unwrap_or_else(|| view.report.clone());
        } else if report["physical"].get("fuel").is_some() {
            report["physical"]["fuel"] = view.report.clone();
        }
        report["fuel"] = view.report;
    }
    if let Some(view) = returned_view {
        view.publish(&mut report)?;
    }
    if let Some(path) = options.checkpoint {
        write_report(Path::new(path), &saved_bytes)
            .map_err(|e| format!("write checkpoint {path}: {e}"))?;
    }
    Ok(report)
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let options = match parse(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("run-freight: {e}\n{USAGE}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let result = std::fs::read(options.scenario)
        .map_err(|e| e.to_string())
        .and_then(|bytes| execute(&bytes, &options));
    let report = match result {
        Ok(report) => report,
        Err(e) => {
            eprintln!("run-freight: {e}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut out = io::stdout().lock();
    if let Err(e) = serde_json::to_writer_pretty(&mut out, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(out))
    {
        eprintln!("run-freight: write report: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

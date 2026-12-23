//! Paired terminal arrivals, customer work and booked amounts.
mod customer;
mod money;

use super::*;
use frr_core::key::EventKey;
use std::fs;

const USAGE: &str = "cargo xtask compare-freight --baseline <scenario.json> (--candidate <scenario.json> | --add-server-at-yard <yard> | --add-spot-at-site <site>) --until-ms <tick>";

enum Candidate<'a> {
    File(&'a str),
    Expand(CapacityChange),
}

enum CapacityChange {
    HandlingServer(u32),
    UnloadingSpot(u64),
}

/// Invariant customer demand for a single released car in either arm.
#[derive(PartialEq, Eq)]
pub(super) struct Demand {
    pub released: i64,
    pub priority: u32,
    pub shipment: u64,
    pub promise: u64,
    pub origin: frr_core::key::YardId,
    pub destination: frr_core::key::YardId,
    pub ready: Tick,
    pub deadline: i64,
}

#[derive(Deserialize)]
struct Observation {
    car: String,
    shipment: String,
    promise: String,
    promised_delivery_ms: i64,
    status: String,
    arrival_event: Option<EventKey>,
}

struct Arm {
    scenario: Scenario,
    digest: Digest,
}

impl Arm {
    fn parse(path: &str, bytes: &[u8]) -> Result<Self, String> {
        let scenario = Scenario::parse(bytes).map_err(|error| format!("{path}: {error}"))?;
        if scenario.returned.is_some() {
            return Err("compare-freight requires single-cycle demand per named car".into());
        }
        Ok(Self {
            scenario,
            digest: Digest::hash(bytes),
        })
    }
}

// Apply the change to the authored input, before commercial resolution or
// physical preparation. Both runs get their own normal scenario digest.
fn expand(bytes: &[u8], change: CapacityChange) -> Result<(Vec<u8>, Value), String> {
    let (path, key, id, count, location, resource) = match change {
        CapacityChange::HandlingServer(yard) => (
            "/physical/yards",
            "yard",
            u64::from(yard),
            "servers",
            "physical yard",
            "handling server",
        ),
        CapacityChange::UnloadingSpot(site) => (
            "/unloading/sites",
            "site",
            site,
            "spots",
            "unloading site",
            "unloading spot",
        ),
    };
    let mut source: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let row = source
        .pointer_mut(path)
        .and_then(Value::as_array_mut)
        .and_then(|rows| rows.iter_mut().find(|row| row[key] == id))
        .ok_or_else(|| format!("unknown {location} {id}"))?;
    let before = row[count]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .ok_or_else(|| format!("invalid {resource} count"))?;
    let after = before
        .checked_add(1)
        .ok_or_else(|| format!("{resource} count overflow"))?;
    row[count] = json!(after);
    let bytes = serde_json::to_vec(&source).map_err(|e| e.to_string())?;
    let intervention = match change {
        CapacityChange::HandlingServer(yard) => json!({
            "kind": "add_handling_server", "yard": yard,
            "baseline_servers": before, "candidate_servers": after,
        }),
        CapacityChange::UnloadingSpot(site) => json!({
            "kind": "add_unloading_spot", "site": site,
            "baseline_spots": before, "candidate_spots": after,
        }),
    };
    Ok((bytes, intervention))
}

fn compare(baseline: &str, candidate: Candidate<'_>, until: Tick) -> Result<Value, String> {
    let read = |path: &str| fs::read(path).map_err(|error| format!("read {path}: {error}"));
    let bytes = read(baseline)?;
    let left = Arm::parse(baseline, &bytes)?;
    let (right, path, intervention) = match candidate {
        Candidate::File(path) => (Arm::parse(path, &read(path)?)?, path, None),
        Candidate::Expand(capacity) => {
            let (input, change) = expand(&bytes, capacity)?;
            let label = "expanded capacity";
            (Arm::parse(label, &input)?, label, Some(change))
        }
    };
    if left.scenario.timetable.epoch().id() != right.scenario.timetable.epoch().id() {
        return Err("comparison needs the same timetable epoch".into());
    }
    if left
        .scenario
        .physical
        .as_ref()
        .map(|source| source.geography())
        != right
            .scenario
            .physical
            .as_ref()
            .map(|source| source.geography())
    {
        return Err(
            "comparison needs the same physical world and yard-to-terminal mappings".into(),
        );
    }
    if left.scenario.commercial != right.scenario.commercial {
        return Err("comparison needs identical commercial demand and terms".into());
    }
    let demand = left.scenario.demand()?;
    let other = right.scenario.demand()?;
    if let Some(car) = demand
        .keys()
        .chain(other.keys())
        .find(|car| demand.get(*car) != other.get(*car))
    {
        return Err(format!(
            "comparison demand differs for car {}",
            car.serial()
        ));
    }
    let run = |arm: &Arm, path: &str| {
        execute_scenario(
            &arm.scenario,
            arm.digest,
            &Options {
                scenario: path,
                until,
                checkpoint: None,
                resume: None,
            },
        )
    };
    let baseline = run(&left, baseline).map_err(|e| format!("baseline: {e}"))?;
    let candidate = run(&right, path).map_err(|e| format!("candidate: {e}"))?;
    let rows = |report: &Value| -> Result<Vec<Observation>, String> {
        serde_json::from_value(report["terminal_service"]["cars"].clone())
            .map_err(|e| format!("invalid terminal observation: {e}"))
    };
    let left = rows(&baseline)?;
    let right = rows(&candidate)?;
    if left.len() != right.len() {
        return Err("paired execution observed different released cohorts".into());
    }
    let mut cars = Vec::with_capacity(left.len());
    let (mut earlier, mut same, mut later) = (0usize, 0usize, 0usize);
    let mut total = 0i128;
    // Both reports are sorted by car. Check business identities before pairing.
    for (a, b) in left.into_iter().zip(right) {
        if (&a.car, &a.shipment, &a.promise, a.promised_delivery_ms)
            != (&b.car, &b.shipment, &b.promise, b.promised_delivery_ms)
        {
            return Err("observed car, shipment or promise identities differ".into());
        }
        let delta = a
            .arrival_event
            .zip(b.arrival_event)
            .map(|(a, b)| i128::from(b.t.get()) - i128::from(a.t.get()));
        if let Some(delta) = delta {
            match delta.cmp(&0) {
                std::cmp::Ordering::Less => earlier += 1,
                std::cmp::Ordering::Equal => same += 1,
                std::cmp::Ordering::Greater => later += 1,
            }
            total = total
                .checked_add(delta)
                .ok_or("total terminal-arrival delta overflow")?;
        }
        cars.push(json!({
            "car": a.car, "shipment": a.shipment, "promise": a.promise,
            "promised_delivery_ms": a.promised_delivery_ms,
            "baseline": {"status": a.status, "arrival_event": a.arrival_event},
            "candidate": {"status": b.status, "arrival_event": b.arrival_event},
            "candidate_minus_baseline_ms": delta.map(|n| n.to_string()),
        }));
    }
    let pairs = earlier + same + later;
    let summary = |report: &Value| {
        json!({
            "input_digest": report["input_digest"], "status": report["status"],
            "counts": report["terminal_service"]["counts"]
        })
    };
    let mut comparison = json!({
        "schema": "frr.terminal-service-comparison/v1", "reality": "no-claim",
        "until_ms": until.get(), "released_cars": cars.len(),
        "baseline": summary(&baseline), "candidate": summary(&candidate),
        "both_arrived": pairs, "without_paired_arrival": cars.len() - pairs,
        "candidate_earlier": earlier, "unchanged_arrival": same, "candidate_later": later,
        "paired_total_delta_ms": (pairs != 0).then(|| total.to_string()),
    });
    if let Some(change) = intervention {
        comparison["intervention"] = change;
    }
    match (baseline.get("commercial"), candidate.get("commercial")) {
        (Some(a), Some(b)) => comparison["commercial"] = money::compare(a, b, until, &mut cars)?,
        (None, None) => (),
        _ => return Err("comparison missing one commercial report".into()),
    }
    if baseline.get("unloading").is_some() || candidate.get("unloading").is_some() {
        comparison["unloading"] = customer::compare(
            baseline.get("unloading"),
            candidate.get("unloading"),
            &mut cars,
        )?;
    }
    comparison["cars"] = Value::Array(cars);
    Ok(comparison)
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "-h" || flag == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let result = (|| {
        let (mut baseline, mut candidate, mut until) = (None, None, None);
        let mut args = args.iter().map(String::as_str);
        while let Some(flag) = args.next() {
            let value = args
                .next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| format!("missing value for {flag}"))?;
            match flag {
                "--baseline" if baseline.is_none() => baseline = Some(value),
                "--candidate" if candidate.is_none() => candidate = Some(Candidate::File(value)),
                "--add-server-at-yard" if candidate.is_none() => {
                    candidate = Some(Candidate::Expand(CapacityChange::HandlingServer(
                        value.parse().map_err(|_| "invalid --add-server-at-yard")?,
                    )))
                }
                "--add-spot-at-site" if candidate.is_none() => {
                    candidate = Some(Candidate::Expand(CapacityChange::UnloadingSpot(
                        value.parse().map_err(|_| "invalid --add-spot-at-site")?,
                    )))
                }
                "--until-ms" if until.is_none() => {
                    until = Some(Tick::new(value.parse().map_err(|_| "invalid --until-ms")?))
                }
                _ => return Err(format!("unknown or repeated option {flag}")),
            }
        }
        compare(
            baseline.ok_or("missing --baseline")?,
            candidate.ok_or("missing --candidate, --add-server-at-yard or --add-spot-at-site")?,
            until.ok_or("missing --until-ms")?,
        )
    })();
    match result {
        Ok(report) => {
            let mut out = io::stdout().lock();
            if let Err(error) = serde_json::to_writer_pretty(&mut out, &report)
                .map_err(io::Error::other)
                .and_then(|()| writeln!(out))
            {
                eprintln!("compare-freight: write report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("compare-freight: {error}\n{USAGE}");
            ExitCode::from(crate::EXIT_USAGE)
        }
    }
}

//! Book released cars against the capacity of dated synthetic train services.
use crate::plan_trip::{DatedGraph, Release, Timetable, gap_report, occurrence};
use frr_core::{Digest, ids::EvidenceCutId, time::Tick};
use frr_plan::schema::PlanVersionRef;
use frr_plan_solve::booking::{
    BookingFault, BookingOutcome, BookingPlan, BookingRequest, Section, SectionCapacity,
    book_freight,
};
use frr_plan_solve::itinerary::SearchFault;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    process::ExitCode,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scenario {
    pub(crate) timetable: Timetable,
    pub(crate) built_at_ms: i64,
    pub(crate) capacities: Vec<Capacity>,
    requests: Vec<Request>,
    pub(crate) staffing: Option<crate::dispatch_crews::StaffingInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    priority: u32,
    release: Release,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Capacity {
    service: String,
    service_day: Option<i32>,
    from_stop: Option<u16>,
    cars: u32,
}

pub(crate) struct CapacityTable<'a> {
    pub(crate) issued: Vec<SectionCapacity>,
    pub(crate) names: BTreeMap<Section, &'a str>,
}

pub(crate) fn capacity_table<'a>(
    timetable: &'a Timetable,
    dated: &DatedGraph,
    rows: &[Capacity],
) -> Result<CapacityTable<'a>, String> {
    let section_counts: BTreeMap<_, _> = timetable.service_sections().collect();
    let mut supplies = BTreeMap::new();
    let dates: BTreeSet<_> = dated
        .trains
        .iter()
        .map(|(run, name)| (name.as_str(), run.date.get()))
        .collect();
    for row in rows {
        let name = row.service.as_str();
        let count = section_counts
            .get(name)
            .ok_or_else(|| format!("capacity names unknown service {name:?}"))?;
        if row
            .from_stop
            .is_some_and(|stop| usize::from(stop) >= *count)
        {
            return Err(format!("capacity names absent section on service {name:?}"));
        }
        if let Some(day) = row.service_day
            && !dates.contains(&(name, day))
        {
            return Err(format!(
                "capacity overrides absent occurrence {name:?} on day {day}"
            ));
        }
        if supplies
            .insert((name, row.service_day, row.from_stop), row.cars)
            .is_some()
        {
            return Err(format!(
                "duplicate capacity for service {name:?}, day {:?}, stop {:?}",
                row.service_day, row.from_stop
            ));
        }
    }
    let mut issued = Vec::new();
    let mut names = BTreeMap::new();
    for (&run, train) in &dated.trains {
        let (name, count) = section_counts
            .get_key_value(train.as_str())
            .expect("known train");
        for stop in 0..*count {
            let from_stop = u16::try_from(stop).expect("validated calls");
            let day = run.date.get();
            // A dated change takes precedence over the ordinary weekly supply.
            let keys = [
                (Some(day), Some(from_stop)),
                (Some(day), None),
                (None, Some(from_stop)),
                (None, None),
            ];
            let capacity = keys
                .into_iter()
                .find_map(|(d, s)| supplies.get(&(*name, d, s)).copied())
                .ok_or_else(|| {
                    format!(
                        "missing capacity for service {name:?} on day {day}, section {from_stop}"
                    )
                })?;
            let section = Section { run, from_stop };
            names.insert(section, *name);
            issued.push(SectionCapacity { section, capacity });
        }
    }
    Ok(CapacityTable { issued, names })
}

impl Scenario {
    pub(crate) fn requests(&self) -> Result<Vec<BookingRequest>, String> {
        self.requests
            .iter()
            .map(|row| {
                Ok(BookingRequest {
                    priority: row.priority,
                    release: row.release.car_facts()?,
                })
            })
            .collect()
    }
}

fn dispatch(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let mut scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if let Some(staffing) = scenario.staffing.take() {
        return crate::dispatch_crews::dispatch_staffed(scenario, staffing, Digest::hash(bytes));
    }
    let (plan, dated) = scenario.timetable.expand()?;
    let capacities = capacity_table(&scenario.timetable, &dated, &scenario.capacities)?;
    let requests = scenario.requests()?;
    let cut = EvidenceCutId::from_digest(Digest::hash(bytes));
    let batch = match book_freight(
        plan,
        cut,
        &dated.movements,
        &dated.transfers,
        &capacities.issued,
        &requests,
        Tick::new(scenario.built_at_ms),
    ) {
        Ok(batch) => batch,
        Err(BookingFault::Search(SearchFault::Checker(fault))) => {
            return Ok((
                json!({
                    "schema": "frr.freight-booking/v1",
                    "status": "checker_failure",
                    "input_digest": cut,
                    "fault": format!("{fault:?}"),
                }),
                ExitCode::FAILURE,
            ));
        }
        Err(err) => return Err(format!("freight booking: {err:?}")),
    };

    Ok((
        booking_report(&scenario, plan, cut, &dated, &capacities, &batch),
        ExitCode::SUCCESS,
    ))
}

pub(crate) fn booking_report(
    scenario: &Scenario,
    plan: PlanVersionRef,
    cut: EvidenceCutId,
    dated: &DatedGraph,
    capacities: &CapacityTable<'_>,
    batch: &BookingPlan,
) -> Value {
    let section_report = |section: Section| {
        json!({
            "service": capacities.names[&section],
            "run": occurrence(section.run),
            "from_stop": section.from_stop,
        })
    };
    let mut decisions = Vec::with_capacity(batch.bookings.len());
    let mut accepted = 0usize;
    for decision in &batch.bookings {
        let release = decision.request.release;
        let mut row = json!({
            "priority": decision.request.priority,
            "car": release.car.serial().to_string(),
            "shipment": release.shipment.get().to_string(),
            "promise": release.promise.0.to_string(),
            "origin": release.origin.get(),
            "destination": release.destination.get(),
            "ready_ms": release.ready.get(),
        });
        match &decision.outcome {
            BookingOutcome::Booked(trip) => {
                accepted += 1;
                row["status"] = json!("booked");
                row["legs"] = json!(scenario.timetable.checked_legs(dated, trip));
                row["delivery_ms"] = json!(trip.trip.planned_delivery.get());
                row["itinerary_digest"] = json!(trip.receipt.itinerary);
                row["checked_path_digest"] = json!(trip.receipt.checked_path);
            }
            BookingOutcome::NoItinerary {
                first_gap,
                reachable_movements,
            } => {
                row["status"] = json!("no_itinerary");
                row["first_gap"] = gap_report(*first_gap);
                row["reachable_movements"] = json!(reachable_movements);
            }
            BookingOutcome::Capacity { section } => {
                row["status"] = json!("capacity_exhausted");
                row["full_section"] = section_report(*section);
            }
        }
        decisions.push(row);
    }
    let mut utilization = Vec::with_capacity(batch.utilization.len());
    for (section, usage) in &batch.utilization {
        let mut row = section_report(*section);
        row["capacity_cars"] = json!(usage.capacity);
        row["booked_cars"] = json!(usage.booked);
        row["available_cars"] = json!(usage.capacity - usage.booked);
        utilization.push(row);
    }
    json!({
        "schema": "frr.freight-booking/v1",
        "status": "completed",
        "reality": "no-claim",
        "plan": plan.plan.get(),
        "version": plan.version,
        "built_at_ms": scenario.built_at_ms,
        "input_digest": cut,
        "timetable_digest": plan.digest,
        "policy": "ascending_priority_then_car",
        "requested": batch.bookings.len(),
        "booked": accepted,
        "unserved": batch.bookings.len() - accepted,
        "bookings": decisions,
        "utilization": utilization,
    })
}

pub fn run(args: &[String]) -> ExitCode {
    run_scenario_command("dispatch-freight", args, dispatch)
}

/// Runs one scenario JSON document and returns the report and exit code.
pub(crate) type ScenarioDispatch = fn(&[u8]) -> Result<(Value, ExitCode), String>;

pub(crate) fn run_scenario_command(
    command: &str,
    args: &[String],
    dispatch: ScenarioDispatch,
) -> ExitCode {
    let usage = format!("cargo xtask {command} --scenario <scenario.json>");
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{usage}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{usage}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{usage}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("{command}: read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match dispatch(&bytes) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("{command}: {err}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(err) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("{command}: write report: {err}");
        return ExitCode::FAILURE;
    }
    status
}

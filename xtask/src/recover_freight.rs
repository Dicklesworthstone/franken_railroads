//! Replay delivered missed-connection reports against persistent freight bookings.
//! This is a finite synthetic planning scenario, not a physical kernel or gym run.
use crate::dispatch_freight::{Capacity, CapacityTable, capacity_table};
use crate::plan_trip::{DatedGraph, Release, Timetable, gap_report, occurrence};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{EntityKey, EntityKindRegistry, ShipmentId, YardId},
    time::Tick,
};
use frr_plan::schema::ServicePromiseId;
use frr_plan_solve::{
    booking::{BookingOutcome, BookingRequest, FreightBook, Section},
    itinerary::CheckedTrip,
    recovery::{MissReport, RecoveryOutcome},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "cargo xtask recover-freight --scenario <scenario.json>";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    timetable: Timetable,
    capacities: Vec<Capacity>,
    batches: Vec<Batch>,
    #[serde(default)]
    reports: Vec<Report>,
    until_ms: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    at_ms: i64,
    requests: Vec<Request>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    priority: u32,
    release: Release,
    /// The original synthetic customer promise; revisions never change it.
    promised_delivery_ms: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    id: String,
    car: u64,
    shipment: u64,
    promise: u64,
    replaces_revision: u16,
    missed_leg: usize,
    location: u32,
    arrived_ms: i64,
    ready_ms: i64,
    observed_ms: i64,
    delivered_ms: i64,
}

#[derive(Clone, Copy)]
struct Promise {
    shipment: u64,
    id: u64,
    due: i64,
}

fn car_key(serial: u64) -> Result<EntityKey, String> {
    let kind = EntityKindRegistry::built_in()
        .and_then(|registry| registry.kind(3))
        .map_err(|e| e.to_string())?;
    EntityKey::new_checked(kind, serial).map_err(|e| e.to_string())
}

fn section_report(capacities: &CapacityTable<'_>, section: Section) -> Value {
    json!({
        "service": capacities.names[&section],
        "run": occurrence(section.run),
        "from_stop": section.from_stop,
    })
}

fn trip_report(
    table: &Timetable,
    dated: &DatedGraph,
    trip: &CheckedTrip,
    promise: Promise,
) -> Value {
    json!({
        "car": trip.trip.car.serial().to_string(),
        "shipment": trip.trip.shipment.get().to_string(),
        "promise": trip.trip.promise.0.to_string(),
        "revision": trip.trip.revision,
        "built_at_ms": trip.trip.built_at.get(),
        "promised_delivery_ms": promise.due,
        "planned_delivery_ms": trip.trip.planned_delivery.get(),
        "predicted_lateness_ms": (i128::from(trip.trip.planned_delivery.get())
            - i128::from(promise.due)).max(0).to_string(),
        "itinerary_digest": trip.receipt.itinerary,
        "evidence_cut": trip.receipt.input,
        "checked_path_digest": trip.receipt.checked_path,
        "legs": table.checked_legs(dated, trip),
    })
}

fn booking_report(
    table: &Timetable,
    dated: &DatedGraph,
    capacities: &CapacityTable<'_>,
    outcome: &BookingOutcome,
    promise: Promise,
) -> Value {
    match outcome {
        BookingOutcome::Booked(trip) => {
            json!({"status": "booked", "trip": trip_report(table, dated, trip, promise)})
        }
        BookingOutcome::NoItinerary { first_gap, reachable_movements } => json!({
            "status": "no_itinerary",
            "first_gap": gap_report(*first_gap),
            "reachable_movements": reachable_movements,
        }),
        BookingOutcome::Capacity { section } => json!({
            "status": "capacity_exhausted",
            "full_section": section_report(capacities, *section),
        }),
    }
}

fn replay(bytes: &[u8]) -> Result<Value, String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let table = &scenario.timetable;
    let (plan, dated) = table.expand()?;
    let capacities = capacity_table(table, &dated, &scenario.capacities)?;
    let cut = EvidenceCutId::from_digest(Digest::hash(bytes));
    let mut book = FreightBook::new(
        plan, cut, dated.movements.clone(), dated.transfers.clone(), capacities.issued.clone(),
    ).map_err(|e| format!("booking inputs: {e:?}"))?;

    // Merge same-tick batches before priority ordering. Input array order is
    // never an implicit dispatch preference.
    let mut batches = BTreeMap::<i64, Vec<BookingRequest>>::new();
    let mut promises = BTreeMap::<EntityKey, Promise>::new();
    let mut promise_bindings = BTreeMap::new();
    for batch in &scenario.batches {
        for request in &batch.requests {
            let release = request.release.car_facts()?;
            let promise = Promise {
                shipment: release.shipment.get(),
                id: release.promise.0,
                due: request.promised_delivery_ms,
            };
            if promises.insert(release.car, promise).is_some() {
                return Err(format!("car {} has multiple initial requests", release.car.serial()));
            }
            if let Some(old) = promise_bindings.insert(promise.id, (promise.shipment, promise.due))
                && old != (promise.shipment, promise.due)
            {
                return Err(format!("promise {} has conflicting shipment or deadline", promise.id));
            }
            batches.entry(batch.at_ms).or_default().push(BookingRequest {
                priority: request.priority, release,
            });
        }
    }
    let mut reports = BTreeMap::<i64, Vec<&Report>>::new();
    for report in &scenario.reports {
        if report.id.trim().is_empty() {
            return Err("miss report ID must not be blank".into());
        }
        if report.arrived_ms > report.ready_ms || report.ready_ms > report.observed_ms
            || report.observed_ms > report.delivered_ms
        {
            return Err(format!("miss report {:?} has reversed chronology", report.id));
        }
        car_key(report.car)?;
        reports.entry(report.delivered_ms).or_default().push(report);
    }
    for rows in reports.values_mut() {
        rows.sort_by(|a, b| (
            &a.id, a.car, a.shipment, a.promise, a.replaces_revision, a.missed_leg,
            a.location, a.arrived_ms, a.ready_ms, a.observed_ms,
        ).cmp(&(
            &b.id, b.car, b.shipment, b.promise, b.replaces_revision, b.missed_leg,
            b.location, b.arrived_ms, b.ready_ms, b.observed_ms,
        )));
    }

    let times: BTreeSet<_> = batches.keys().chain(reports.keys()).copied().collect();
    let mut events = Vec::new();
    let mut replacements = 0usize;
    let mut repeats = 0usize;
    let mut rejected = 0usize;
    for at in times.into_iter().take_while(|t| *t <= scenario.until_ms) {
        // Delivered reports precede new release batches at an equal tick.
        // This is a declared planning policy, not a physical event-order claim.
        for row in reports.get(&at).into_iter().flatten() {
            let car = car_key(row.car)?;
            let mut event = json!({
                "at_ms": at, "kind": "miss_report", "report": row.id,
                "car": row.car.to_string(), "replaces_revision": row.replaces_revision,
            });
            let old = book.active(car).filter(|t| t.trip.revision == row.replaces_revision)
                .or_else(|| book.history(car).unwrap_or(&[]).iter()
                    .find(|t| t.trip.revision == row.replaces_revision));
            if let Some(old) = old {
                let report = MissReport {
                    id: Digest::hash(row.id.as_bytes()),
                    car,
                    shipment: ShipmentId::new_checked(row.shipment),
                    promise: ServicePromiseId(row.promise),
                    replaces: old.receipt.itinerary,
                    missed_leg: row.missed_leg,
                    location: YardId::new(row.location),
                    arrived_at: Tick::new(row.arrived_ms),
                    ready_at: Tick::new(row.ready_ms),
                    observed_at: Tick::new(row.observed_ms),
                    delivered_at: Tick::new(row.delivered_ms),
                };
                match book.recover(report, Tick::new(at)) {
                    Ok(decision) => {
                        event["repeated"] = json!(decision.repeated);
                        repeats += usize::from(decision.repeated);
                        let promise = promises[&car];
                        match decision.outcome {
                            RecoveryOutcome::Replaced { previous, trip, opening_transfer } => {
                                replacements += usize::from(!decision.repeated);
                                event["status"] = json!("replaced");
                                event["previous_itinerary_digest"] = json!(previous);
                                event["trip"] = trip_report(table, &dated, &trip, promise);
                                event["opening_handoff"] = opening_transfer
                                    .and_then(|i| dated.transfers[i].handoff)
                                    .map(|h| json!({
                                        "interchange": h.interchange.get(),
                                        "from_carrier": h.from.get(),
                                        "to_carrier": h.to.get(),
                                        "eligible_ms": h.eligible_at.get(),
                                    })).unwrap_or(Value::Null);
                            }
                            RecoveryOutcome::Unchanged { active, reason } => {
                                event["status"] = json!("unchanged");
                                event["active_itinerary_digest"] = json!(active);
                                event["reason"] = booking_report(
                                    table, &dated, &capacities, &reason, promise,
                                );
                            }
                        }
                    }
                    Err(fault) => {
                        rejected += 1;
                        event["status"] = json!("refused");
                        event["fault"] = json!(format!("{fault:?}"));
                    }
                }
            } else {
                rejected += 1;
                event["status"] = json!("refused");
                event["fault"] = json!("unknown itinerary revision");
            }
            if let Some(active) = book.active(car) {
                event["active_revision"] = json!(active.trip.revision);
                event["active_itinerary_digest"] = json!(active.receipt.itinerary);
            }
            events.push(event);
        }
        if let Some(requests) = batches.get(&at) {
            let batch = book.dispatch(requests, Tick::new(at))
                .map_err(|e| format!("dispatch at {at}: {e:?}"))?;
            let decisions: Vec<_> = batch.bookings.iter().map(|decision| {
                let car = decision.request.release.car;
                let mut row = booking_report(
                    table, &dated, &capacities, &decision.outcome, promises[&car],
                );
                row["car"] = json!(car.serial().to_string());
                row["priority"] = json!(decision.request.priority);
                row
            }).collect();
            events.push(json!({"at_ms": at, "kind": "release_batch", "bookings": decisions}));
        }
    }
    let mut active = Vec::new();
    let mut history = Vec::new();
    for (&car, &promise) in &promises {
        if let Some(trip) = book.active(car) {
            active.push(trip_report(table, &dated, trip, promise));
        }
        for trip in book.history(car).unwrap_or(&[]) {
            history.push(trip_report(table, &dated, trip, promise));
        }
    }
    let utilization: Vec<_> = book.utilization().iter().map(|(&section, usage)| {
        let mut row = section_report(&capacities, section);
        row["capacity_cars"] = json!(usage.capacity);
        row["booked_cars"] = json!(usage.booked);
        row["available_cars"] = json!(usage.capacity - usage.booked);
        row
    }).collect();
    Ok(json!({
        "schema": "frr.freight-recovery/v1",
        "status": "completed",
        "reality": "no-claim",
        "scope": "finite_timetable_planning",
        "input_digest": cut,
        "timetable_digest": plan.digest,
        "until_ms": scenario.until_ms,
        "policy": "reports_before_releases; report_id; ascending_priority_then_car",
        "replacements": replacements,
        "repeated_reports": repeats,
        "refused_reports": rejected,
        "active": active,
        "history": history,
        "events": events,
        "utilization": utilization,
    }))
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
            eprintln!("recover-freight: read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match replay(&bytes) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("recover-freight: {err}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(err) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("recover-freight: write report: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

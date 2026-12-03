//! Observer report: committed boarding facts alongside delivered planning state.
use super::*;

fn trip(table: &Timetable, dated: &DatedGraph, trip: &CheckedTrip, promise: Promise) -> Value {
    json!({
        "car": trip.trip.car.serial().to_string(), "shipment": trip.trip.shipment.get().to_string(),
        "promise": trip.trip.promise.0.to_string(), "revision": trip.trip.revision,
        "built_at_ms": trip.trip.built_at.get(), "promised_delivery_ms": promise.due,
        "planned_delivery_ms": trip.trip.planned_delivery.get(),
        "predicted_lateness_ms": (i128::from(trip.trip.planned_delivery.get()) - i128::from(promise.due)).max(0).to_string(),
        "itinerary_digest": trip.receipt.itinerary, "checked_path_digest": trip.receipt.checked_path,
        "legs": table.checked_legs(dated, trip),
    })
}
fn section(capacities: &CapacityTable<'_>, section: Section) -> Value {
    json!({ "service": capacities.names[&section], "run": occurrence(section.run), "from_stop": section.from_stop })
}
fn booking(
    table: &Timetable,
    dated: &DatedGraph,
    capacities: &CapacityTable<'_>,
    outcome: &BookingOutcome,
    promise: Promise,
) -> Value {
    match outcome {
        BookingOutcome::Booked(t) => {
            json!({"status": "booked", "trip": trip(table, dated, t, promise)})
        }
        BookingOutcome::Capacity { section: s } => {
            json!({"status": "capacity_exhausted", "full_section": section(capacities, *s)})
        }
        BookingOutcome::NoItinerary {
            first_gap,
            reachable_movements,
        } => {
            json!({"status": "no_itinerary", "first_gap": gap_report(*first_gap), "reachable_movements": reachable_movements})
        }
    }
}

pub(super) struct Report<'a> {
    pub table: &'a Timetable,
    pub dated: &'a DatedGraph,
    pub capacities: &'a CapacityTable<'a>,
    pub promises: &'a BTreeMap<EntityKey, Promise>,
    pub boarding: &'a BoardingReplay,
    pub session: &'a FreightSession,
    pub reports: &'a [MissReport],
    pub digest: Digest,
    pub timetable: Digest,
    pub until: Tick,
    pub checkpoint: Digest,
    pub pending_releases: usize,
}

pub(super) fn report(view: Report<'_>) -> Value {
    let Report {
        table,
        dated,
        capacities,
        promises,
        boarding,
        session,
        reports,
        digest,
        timetable,
        until,
        checkpoint,
        pending_releases,
    } = view;
    let mut events = Vec::new();
    let mut replacements = 0;
    for decision in session.decisions() {
        match decision {
            SessionDecision::Release { at, plan: batch } => {
                let rows: Vec<_> = batch
                    .bookings
                    .iter()
                    .map(|b| {
                        let car = b.request.release.car;
                        let mut row = booking(table, dated, capacities, &b.outcome, promises[&car]);
                        row["car"] = json!(car.serial().to_string());
                        row
                    })
                    .collect();
                events.push(json!({"kind": "release_batch", "at_ms": at.get(), "bookings": rows}));
            }
            SessionDecision::Report { at, decision } => {
                let mut event = json!({"kind": "miss_report", "at_ms": at.get(), "report_id": decision.report.id,
                    "car": decision.report.car.serial().to_string(), "repeated": decision.repeated});
                let promise = promises[&decision.report.car];
                match &decision.outcome {
                    RecoveryOutcome::Replaced {
                        previous, trip: t, ..
                    } => {
                        replacements += usize::from(!decision.repeated);
                        event["status"] = json!("replaced");
                        event["previous_itinerary_digest"] = json!(previous);
                        event["trip"] = trip(table, dated, t, promise);
                    }
                    RecoveryOutcome::Unchanged { active, reason } => {
                        event["status"] = json!("unchanged");
                        event["active_itinerary_digest"] = json!(active);
                        event["reason"] = booking(table, dated, capacities, reason, promise);
                        if let Some(space) = &decision.blocked_space {
                            event["reservation_owners"] = space.owners.iter().map(|o| json!({
                                "car": o.car.serial().to_string(), "active_itinerary": o.active_itinerary,
                                "traversed_prefix": o.traversed_prefix,
                            })).collect();
                        }
                    }
                }
                events.push(event);
            }
        }
    }
    let mut active = Vec::new();
    let mut history = Vec::new();
    for (&car, &promise) in promises {
        if let Some(t) = session.book().active(car) {
            active.push(trip(table, dated, t, promise));
        }
        for t in session.book().history(car).unwrap_or(&[]) {
            history.push(trip(table, dated, t, promise));
        }
    }
    let utilization: Vec<_> = session
        .book()
        .utilization()
        .iter()
        .map(|(&s, usage)| {
            let mut row = section(capacities, s);
            row["capacity_cars"] = json!(usage.capacity);
            row["booked_cars"] = json!(usage.booked);
            row["available_cars"] = json!(usage.capacity - usage.booked);
            row
        })
        .collect();
    let outcomes: Vec<_> = boarding.outcomes().iter().map(|o| json!({
        "car": o.car.serial().to_string(), "run": occurrence(o.boarding.run), "stop": o.boarding.stop,
        "block": o.boarding.block.get(), "close_event": o.close_event, "ready_event": o.ready_event,
        "status": match o.disposition { BoardingDisposition::Boarded => "eligible", BoardingDisposition::Missed => "missed", BoardingDisposition::Superseded => "superseded" },
    })).collect();
    let facts: Vec<_> = boarding
        .readiness()
        .iter()
        .map(|r| {
            json!({
                "car": r.car.serial().to_string(), "run": occurrence(r.boarding.run),
                "stop": r.boarding.stop, "block": r.boarding.block.get(), "event": r.event,
            })
        })
        .collect();
    let r = boarding.report();
    // A private precomputed miss schedule must not reveal future outcomes via
    // a count before their physical readiness and cutoff have been observed.
    let pending_planning = pending_releases
        + reports
            .iter()
            .filter(|report| report.observed_at <= until && report.delivered_at > until)
            .count();
    json!({
        "schema": "frr.boarding-recovery/v2", "reality": "no-claim",
        "scope": "synthetic_boarding_execution_and_delivered_planning_recovery",
        "status": if r.pending == 0 && pending_planning == 0 { "completed" } else { "paused" },
        "input_digest": digest, "timetable_digest": timetable, "until_ms": until.get(),
        "boarding_trace": r.trace, "checkpoint_digest": checkpoint,
        "boarding_events": r.events, "pending_boarding_events": r.pending,
        "pending_planning_events": pending_planning, "eligible_at_cutoff": r.boarded,
        "boarded": 0, "connections_made": 0, "missed": r.missed,
        "replacements": replacements, "boarding_outcomes": outcomes, "committed_readiness": facts,
        "delivered_reports": reports.iter().filter(|r| r.delivered_at <= until).map(|r| json!({
            "id": r.id, "car": r.car.serial().to_string(), "missed_leg": r.missed_leg,
            "location": r.location.get(), "arrived_ms": r.arrived_at.get(), "ready_ms": r.ready_at.get(),
            "observed_ms": r.observed_at.get(), "delivered_ms": r.delivered_at.get(),
        })).collect::<Vec<_>>(),
        "active": active, "history": history, "utilization": utilization, "events": events,
    })
}

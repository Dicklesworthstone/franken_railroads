//! Compare the original promise to the physical destination-terminal event.
//! Release decisions define the denominator. Unexecuted legs and unbooked
//! requests remain visible, but supply no evidence of an arrival or its time.
use super::*;
use frr_kernel::EventKey;

#[derive(Default, Serialize)]
struct Counts {
    arrived_on_time: usize,
    arrived_late: usize,
    awaiting_arrival: usize,
    overdue_without_arrival: usize,
    outside_execution: usize,
}

pub(super) fn report(
    session: &FreightSession,
    promises: &BTreeMap<EntityKey, Promise>,
    final_legs: Option<&BTreeMap<Digest, Option<EventKey>>>,
    horizon: Tick,
) -> Value {
    let mut cars = BTreeMap::new();
    let mut counts = Counts::default();
    for decision in session.decisions() {
        let SessionDecision::Release { at, plan } = decision else {
            continue;
        };
        for booking in &plan.bookings {
            let release = booking.request.release;
            let promise = promises[&release.car];
            let original = match &booking.outcome {
                BookingOutcome::Booked(trip) => Some(&trip.trip),
                _ => None,
            };
            let active = session.book().active(release.car);
            let coverage = active.and_then(|trip| final_legs?.get(&trip.receipt.itinerary));
            let arrival = coverage.copied().flatten();
            let due = Tick::new(promise.due);
            let status = match coverage {
                Some(Some(event)) if event.t <= due => {
                    counts.arrived_on_time += 1;
                    "arrived_on_time"
                }
                Some(Some(_)) => {
                    counts.arrived_late += 1;
                    "arrived_late"
                }
                Some(None) if horizon > due => {
                    counts.overdue_without_arrival += 1;
                    "overdue_without_arrival"
                }
                Some(None) => {
                    counts.awaiting_arrival += 1;
                    "awaiting_arrival"
                }
                None => {
                    counts.outside_execution += 1;
                    "outside_execution"
                }
            };
            let late_by = |at: Tick| {
                (i128::from(at.get()) - i128::from(promise.due))
                    .max(0)
                    .to_string()
            };
            cars.insert(release.car, json!({
                "car": release.car.serial().to_string(), "shipment": promise.shipment.to_string(),
                "promise": promise.id.to_string(), "destination_yard": release.destination.get(),
                "released_ms": at.get(), "promised_delivery_ms": promise.due, "status": status,
                "original_planned_delivery_ms": original.map(|trip| trip.planned_delivery.get()),
                "current_planned_delivery_ms": active.map(|trip| trip.trip.planned_delivery.get()),
                "current_revision": active.map(|trip| trip.trip.revision),
                "arrival_event": arrival,
                "actual_lateness_ms": arrival.map(|event| late_by(event.t)),
                "overdue_as_of_ms": coverage.filter(|event| event.is_none() && horizon > due)
                    .map(|_| late_by(horizon)),
            }));
        }
    }
    json!({
        "scope": "released_cars_at_destination_terminal",
        "released_cars": cars.len(),
        "counts": counts,
        "cars": cars.into_values().collect::<Vec<_>>(),
    })
}

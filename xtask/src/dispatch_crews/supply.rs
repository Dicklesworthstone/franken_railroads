//! Attribute an unserved car at the point it was considered in dispatch priority order.
use crate::plan_trip::{DatedGraph, occurrence};
use frr_core::{ids::EvidenceCutId, service::ServiceRun, time::Tick};
use frr_plan::schema::PlanVersionRef;
use frr_plan_solve::{
    booking::{
        BookingFault, BookingOutcome, BookingPlan, Section, SectionCapacity, SectionUse,
        book_freight, sections,
    },
    itinerary::CheckedTrip,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn trip_sections(dated: &DatedGraph, trip: &CheckedTrip) -> BTreeSet<Section> {
    trip.witnesses
        .iter()
        .flat_map(|witness| sections(&dated.movements[witness.movement]))
        .collect()
}

pub(crate) fn explain_crew_witness(
    row: &mut Value,
    dated: &DatedGraph,
    held: &BTreeSet<ServiceRun>,
    trip: &CheckedTrip,
) {
    let missing = trip
        .trip
        .legs
        .iter()
        .map(|leg| leg.run)
        .filter(|run| held.contains(run))
        .collect::<BTreeSet<_>>();
    row["status"] = json!("crew_unavailable");
    row.as_object_mut()
        .expect("booking row")
        .remove("full_section");
    let services = trip
        .trip
        .legs
        .iter()
        .map(|leg| {
            json!({
                "run": occurrence(leg.run), "service": dated.trains[&leg.run],
            })
        })
        .collect::<Vec<_>>();
    row["if_crew_available"] = json!({
        "services": services,
        "delivery_ms": trip.trip.planned_delivery.get(),
        "checked_path_digest": trip.receipt.checked_path,
    });
    row["required_calls"] = missing
        .into_iter()
        .map(|run| {
            json!({
                "run":occurrence(run), "service":dated.trains[&run],
            })
        })
        .collect();
}

pub(crate) struct ServiceSupply<'a> {
    pub dated: &'a DatedGraph,
    pub plan: PlanVersionRef,
    pub cut: EvidenceCutId,
    pub built_at: Tick,
    pub published: &'a [SectionCapacity],
    pub held: &'a BTreeSet<ServiceRun>,
}

impl ServiceSupply<'_> {
    /// Restore only space removed by crew holds. Earlier successful bookings
    /// retain their actual routes, including any detours onto a relief service.
    pub(crate) fn explain_bookings(
        &self,
        batch: &BookingPlan,
        rows: &mut [Value],
        previous: Option<&BTreeMap<Section, SectionUse>>,
    ) -> Result<(), BookingFault> {
        let mut residual: BTreeMap<_, _> = self
            .published
            .iter()
            .map(|row| {
                let booked = previous.map_or(0, |prior| prior[&row.section].booked);
                (row.section, row.capacity - booked)
            })
            .collect();
        for (decision, row) in batch.bookings.iter().zip(rows) {
            match &decision.outcome {
                BookingOutcome::Booked(trip) => {
                    for section in trip_sections(self.dated, trip) {
                        *residual.get_mut(&section).expect("published section") -= 1;
                    }
                }
                BookingOutcome::Capacity { .. } if !self.held.is_empty() => {
                    let available = residual
                        .iter()
                        .map(|(&section, &capacity)| SectionCapacity { section, capacity })
                        .collect::<Vec<_>>();
                    let check = book_freight(
                        self.plan,
                        self.cut,
                        &self.dated.movements,
                        &self.dated.transfers,
                        &available,
                        &[decision.request],
                        self.built_at,
                    )?;
                    match &check.bookings[0].outcome {
                        BookingOutcome::Booked(trip) => {
                            explain_crew_witness(row, self.dated, self.held, trip);
                        }
                        BookingOutcome::Capacity { section } => {
                            row["full_section"] = json!({"service":self.dated.trains[&section.run],
                                "run":occurrence(section.run),"from_stop":section.from_stop});
                        }
                        BookingOutcome::NoItinerary { .. } => {
                            unreachable!("unchanged trip topology")
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub(crate) fn explain(
        &self,
        batch: &BookingPlan,
        report: &mut Value,
    ) -> Result<(), BookingFault> {
        self.explain_bookings(
            batch,
            report["bookings"].as_array_mut().expect("booking report"),
            None,
        )?;
        let published: BTreeMap<_, _> = self
            .published
            .iter()
            .map(|r| (r.section, r.capacity))
            .collect();
        let usage = report["utilization"]
            .as_array_mut()
            .expect("section report");
        for (row, section) in usage.iter_mut().zip(batch.utilization.keys()) {
            row["published_capacity_cars"] = json!(published[section]);
            row["staffed"] = json!(!self.held.contains(&section.run));
        }
        Ok(())
    }
}

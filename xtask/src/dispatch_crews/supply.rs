//! Attribute an unserved car at the point it was considered in dispatch priority order.
use crate::plan_trip::{DatedGraph, occurrence};
use frr_core::{ids::EvidenceCutId, service::ServiceRun, time::Tick};
use frr_plan::schema::PlanVersionRef;
use frr_plan_solve::{booking::{book_freight, BookingFault, BookingOutcome, BookingPlan, Section, SectionCapacity}, itinerary::CheckedTrip};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn trip_sections(dated: &DatedGraph, trip: &CheckedTrip) -> BTreeSet<Section> {
    trip.witnesses.iter().flat_map(|w| {
        let leg = &dated.movements[w.movement];
        (leg.board.stop()..leg.set_out.stop()).map(|from_stop| Section {run:leg.board.run(), from_stop})
    }).collect()
}

pub(super) struct ServiceSupply<'a> {
    pub dated: &'a DatedGraph,
    pub plan: PlanVersionRef,
    pub cut: EvidenceCutId,
    pub built_at: Tick,
    pub published: &'a [SectionCapacity],
    pub held: &'a BTreeSet<ServiceRun>,
}

impl ServiceSupply<'_> {
    /// Restore only space removed by crew holds. Earlier successful bookings
    /// retain their actual routes, including any detours onto the relief service.
    pub fn explain(&self, batch: &BookingPlan, report: &mut Value) -> Result<(), BookingFault> {
        let published: BTreeMap<_, _> = self.published.iter().map(|r| (r.section, r.capacity)).collect();
        let mut residual = published.clone();
        for (decision,row) in batch.bookings.iter().zip(report["bookings"].as_array_mut().expect("booking report")) {
            match &decision.outcome {
                BookingOutcome::Booked(trip) => {
                    for section in trip_sections(self.dated, trip) {
                        *residual.get_mut(&section).expect("published section") -= 1;
                    }
                }
                BookingOutcome::Capacity { .. } if !self.held.is_empty() => {
                    let available = residual.iter().map(|(&section,&capacity)| SectionCapacity{section,capacity}).collect::<Vec<_>>();
                    let check = book_freight(self.plan, self.cut, &self.dated.movements, &self.dated.transfers,
                        &available, &[decision.request], self.built_at)?;
                    match &check.bookings[0].outcome {
                        BookingOutcome::Booked(trip) => {
                            let missing = trip.trip.legs.iter().map(|leg|leg.run)
                                .filter(|run|self.held.contains(run)).collect::<BTreeSet<_>>();
                            row["status"] = json!("crew_unavailable");
                            row.as_object_mut().expect("booking row").remove("full_section");
                            let services = trip.trip.legs.iter().map(|leg| json!({
                                "run": occurrence(leg.run), "service": self.dated.trains[&leg.run],
                            })).collect::<Vec<_>>();
                            row["if_crew_available"] = json!({
                                "services": services,
                                "delivery_ms": trip.trip.planned_delivery.get(),
                                "checked_path_digest": trip.receipt.checked_path,
                            });
                            row["required_calls"] = missing.into_iter().map(|run| json!({
                                "run":occurrence(run), "service":self.dated.trains[&run],
                            })).collect();
                        }
                        BookingOutcome::Capacity {section} => {
                            row["full_section"] = json!({"service":self.dated.trains[&section.run],
                                "run":occurrence(section.run),"from_stop":section.from_stop});
                        }
                        BookingOutcome::NoItinerary { .. } => unreachable!("unchanged trip topology"),
                    }
                }
                _ => {}
            }
        }
        let usage = report["utilization"].as_array_mut().expect("section report");
        for (row, section) in usage.iter_mut().zip(batch.utilization.keys()) {
            row["published_capacity_cars"] = json!(published[section]);
            row["staffed"] = json!(!self.held.contains(&section.run));
        }
        Ok(())
    }
}

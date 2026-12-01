//! Priority dispatch of released cars against shared, dated train space.
//! A slot is occupied on every adjacent stop pair between boarding and set-out.
//! Distinct blocks and overlapping carrying legs on one train share those slots.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{ids::EvidenceCutId, key::EntityKey, service::ServiceRun, time::Tick};
use frr_plan::{
    check::itinerary::{CarryingLeg, CheckInput, ReleasedCar, Transfer},
    schema::PlanVersionRef,
};

use crate::itinerary::{CheckedTrip, Gap, SearchFault, earliest_available, earliest_itinerary};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Section {
    pub run: ServiceRun,
    /// Index of the first stop of this adjacent stop pair.
    pub from_stop: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct SectionCapacity {
    pub section: Section,
    pub capacity: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionUse {
    pub capacity: u32,
    pub booked: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct BookingRequest {
    /// Lower numbers dispatch first. Equal priority is ordered by car key.
    pub priority: u32,
    pub release: ReleasedCar,
}

#[derive(Debug)]
pub enum BookingOutcome {
    Booked(CheckedTrip),
    NoItinerary {
        first_gap: Gap,
        reachable_movements: usize,
    },
    /// No residual route exists. This is the first full section on the
    /// otherwise preferred itinerary, not necessarily a unique bottleneck.
    Capacity {
        section: Section,
    },
}

#[derive(Debug)]
pub struct BookingDecision {
    pub request: BookingRequest,
    pub outcome: BookingOutcome,
}

#[derive(Debug)]
pub struct BookingPlan {
    pub bookings: Vec<BookingDecision>,
    pub utilization: BTreeMap<Section, SectionUse>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BookingFault {
    DuplicateCar(EntityKey),
    DuplicateCapacity(Section),
    MissingCapacity(Section),
    Search(SearchFault),
}

fn sections(leg: &CarryingLeg) -> impl Iterator<Item = Section> {
    let run = leg.board.run();
    (leg.board.stop()..leg.set_out.stop()).map(move |from_stop| Section { run, from_stop })
}

/// Dispatch one whole car per request on the earliest remaining checked route.
/// Each accepted booking is final for lower-priority requests. A rejected trip
/// consumes no space, even when part of its route was available. This policy
/// orders commitments; it does not optimize total cars delivered.
pub fn book_freight(
    plan: PlanVersionRef,
    cut: EvidenceCutId,
    movements: &[CarryingLeg],
    transfers: &[Transfer],
    capacities: &[SectionCapacity],
    requests: &[BookingRequest],
    built_at: Tick,
) -> Result<BookingPlan, BookingFault> {
    let mut utilization = BTreeMap::new();
    for row in capacities {
        let usage = SectionUse {
            capacity: row.capacity,
            booked: 0,
        };
        if utilization.insert(row.section, usage).is_some() {
            return Err(BookingFault::DuplicateCapacity(row.section));
        }
    }
    for section in movements.iter().flat_map(sections) {
        if !utilization.contains_key(&section) {
            return Err(BookingFault::MissingCapacity(section));
        }
    }
    let mut order = requests.to_vec();
    order.sort_unstable_by_key(|r| (r.priority, r.release.car));
    let mut unique = BTreeSet::new();
    for request in &order {
        if !unique.insert(request.release.car) {
            return Err(BookingFault::DuplicateCar(request.release.car));
        }
    }
    let mut bookings = Vec::with_capacity(order.len());
    for request in order {
        let input = CheckInput {
            cut,
            plan,
            release: request.release,
            movements,
            transfers,
            carried: &[],
            ready_orders: &[],
            local: None,
        };
        let outcome = book_one(&input, built_at, &mut utilization).map_err(BookingFault::Search)?;
        bookings.push(BookingDecision { request, outcome });
    }
    Ok(BookingPlan {
        bookings,
        utilization,
    })
}

fn book_one(
    input: &CheckInput<'_>,
    built_at: Tick,
    utilization: &mut BTreeMap<Section, SectionUse>,
) -> Result<BookingOutcome, SearchFault> {
    let preferred = match earliest_itinerary(input, built_at, 0) {
        Ok(trip) => trip,
        Err(SearchFault::NoItinerary {
            first_gap,
            reachable_movements,
        }) => {
            return Ok(BookingOutcome::NoItinerary {
                first_gap,
                reachable_movements,
            });
        }
        Err(fault) => return Err(fault),
    };
    let full = |s: &Section| {
        let usage = &utilization[s];
        usage.booked == usage.capacity
    };
    let obstruction = preferred
        .witnesses
        .iter()
        .flat_map(|w| sections(&input.movements[w.movement]))
        .find(full);
    let trip = if let Some(section) = obstruction {
        match earliest_available(input, built_at, 0, |index| {
            !sections(&input.movements[index]).any(|s| full(&s))
        }) {
            Ok(alternative) => alternative,
            Err(SearchFault::NoItinerary { .. }) => {
                return Ok(BookingOutcome::Capacity { section });
            }
            Err(fault) => return Err(fault),
        }
    } else {
        preferred
    };
    // A car occupies at most one place on a given physical train section.
    let occupied: BTreeSet<_> = trip
        .witnesses
        .iter()
        .flat_map(|w| sections(&input.movements[w.movement]))
        .collect();
    for section in occupied {
        utilization
            .get_mut(&section)
            .expect("validated section supply")
            .booked += 1;
    }
    Ok(BookingOutcome::Booked(trip))
}

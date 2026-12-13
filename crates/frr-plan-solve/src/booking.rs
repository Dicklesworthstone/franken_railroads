//! Priority dispatch of released cars against shared, dated train space.
//! A slot is occupied on every adjacent stop pair between boarding and set-out.
//! Distinct blocks and overlapping carrying legs on one train share those slots.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Digest, ids::EvidenceCutId, key::EntityKey, service::ServiceRun, time::Tick};
use frr_plan::{
    check::itinerary::{CarryingLeg, CheckInput, ReleasedCar, Transfer},
    schema::PlanVersionRef,
};

use crate::{
    itinerary::{CheckedTrip, Gap, SearchFault, earliest_available_between},
    recovery::{ArrivalAnchor, RecoveryDecision},
};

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

/// One reserved place for a car on a dated adjacent stop pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionOwner {
    pub car: EntityKey,
    pub active_itinerary: bool,
    pub traversed_prefix: bool,
}

/// Owners are sorted by car identity. Their count agrees with the slot ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionOwnership {
    pub section: Section,
    pub usage: SectionUse,
    pub owners: Vec<SectionOwner>,
}

#[derive(Clone, Copy, Debug)]
pub struct BookingRequest {
    /// Lower numbers dispatch first. Equal priority is ordered by car key.
    pub priority: u32,
    pub release: ReleasedCar,
}

#[derive(Clone, Debug)]
pub enum BookingOutcome {
    Booked(Box<CheckedTrip>),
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

#[derive(Clone, Debug)]
pub struct BookingDecision {
    pub request: BookingRequest,
    pub outcome: BookingOutcome,
}

#[derive(Clone, Debug)]
pub struct BookingPlan {
    pub bookings: Vec<BookingDecision>,
    /// Cumulative use, including commitments from previous batches.
    pub utilization: BTreeMap<Section, SectionUse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BookingFault {
    DuplicateCar(EntityKey),
    AlreadyBooked(EntityKey),
    DuplicateCapacity(Section),
    MissingCapacity(Section),
    ReducedCapacity(Section),
    UnexpectedCapacity(Section),
    OwnerCountMismatch(Section),
    Backdated { previous: Tick, supplied: Tick },
    Search(SearchFault),
}

/// Adjacent physical sections occupied from boarding up to set-out, in travel order.
pub fn sections(leg: &CarryingLeg) -> impl Iterator<Item = Section> + use<> {
    let run = leg.board.run();
    (leg.board.stop()..leg.set_out.stop()).map(move |from_stop| Section { run, from_stop })
}

pub(crate) fn trip_sections(movements: &[CarryingLeg], trip: &CheckedTrip) -> BTreeSet<Section> {
    trip.witnesses
        .iter()
        .flat_map(|w| sections(&movements[w.movement]))
        .collect()
}

#[derive(Clone, Debug)]
pub(crate) struct CarBooking {
    pub original: BookingRequest,
    pub current: CheckedTrip,
    pub history: Vec<CheckedTrip>,
    /// Sections preceding a reported missed boarding stay booked, even when
    /// a replacement itinerary starts at a later yard.
    pub retained: BTreeSet<Section>,
    pub anchor: Option<ArrivalAnchor>,
}

/// In-memory commitments over one frozen dated graph. A later batch sees
/// earlier reservations. This is a planning book, not physical execution or
/// a kernel snapshot; report admission and persistence belong to its caller.
#[derive(Clone, Debug)]
pub struct FreightBook {
    pub(crate) plan: PlanVersionRef,
    pub(crate) cut: EvidenceCutId,
    pub(crate) movements: Vec<CarryingLeg>,
    pub(crate) transfers: Vec<Transfer>,
    pub(crate) utilization: BTreeMap<Section, SectionUse>,
    pub(crate) cars: BTreeMap<EntityKey, CarBooking>,
    pub(crate) last_built_at: Option<Tick>,
    pub(crate) reports: BTreeMap<Digest, RecoveryDecision>,
}

impl FreightBook {
    pub fn new(
        plan: PlanVersionRef,
        cut: EvidenceCutId,
        movements: Vec<CarryingLeg>,
        transfers: Vec<Transfer>,
        capacities: Vec<SectionCapacity>,
    ) -> Result<Self, BookingFault> {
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
        Ok(Self {
            plan,
            cut,
            movements,
            transfers,
            utilization,
            cars: BTreeMap::new(),
            last_built_at: None,
            reports: BTreeMap::new(),
        })
    }

    /// Create an independent planning view over precisely the same dated sections.
    /// Space may be restored for a counterfactual. Every existing reservation,
    /// traversed prefix, itinerary revision and delivered report remains in force.
    pub fn preview_with_restored_capacity(
        &self,
        capacities: &[SectionCapacity],
    ) -> Result<Self, BookingFault> {
        let mut seen = BTreeSet::new();
        for row in capacities {
            if !seen.insert(row.section) {
                return Err(BookingFault::DuplicateCapacity(row.section));
            }
            let current = self
                .utilization
                .get(&row.section)
                .ok_or(BookingFault::UnexpectedCapacity(row.section))?;
            if row.capacity < current.capacity {
                return Err(BookingFault::ReducedCapacity(row.section));
            }
        }
        if let Some(missing) = self
            .utilization
            .keys()
            .find(|section| !seen.contains(*section))
        {
            return Err(BookingFault::MissingCapacity(*missing));
        }
        let mut preview = self.clone();
        for row in capacities {
            preview
                .utilization
                .get_mut(&row.section)
                .expect("validated section")
                .capacity = row.capacity;
        }
        Ok(preview)
    }

    pub fn active(&self, car: EntityKey) -> Option<&CheckedTrip> {
        self.cars.get(&car).map(|booking| &booking.current)
    }

    /// Previously active, immutable itineraries in replacement order.
    pub fn history(&self, car: EntityKey) -> Option<&[CheckedTrip]> {
        self.cars
            .get(&car)
            .map(|booking| booking.history.as_slice())
    }

    pub fn utilization(&self) -> &BTreeMap<Section, SectionUse> {
        &self.utilization
    }

    /// All admitted recovery attempts, including attempts with no replacement.
    /// The iterator's order is report identity, not delivery time.
    pub fn reports(&self) -> impl Iterator<Item = &RecoveryDecision> {
        self.reports.values()
    }

    pub fn section_ownership(&self, section: Section) -> Result<SectionOwnership, BookingFault> {
        let usage = *self
            .utilization
            .get(&section)
            .ok_or(BookingFault::MissingCapacity(section))?;
        let mut owners = Vec::new();
        for (&car, booking) in &self.cars {
            let traversed_prefix = booking.retained.contains(&section);
            let active_itinerary = booking
                .current
                .witnesses
                .iter()
                .flat_map(|w| sections(&self.movements[w.movement]))
                .any(|used| used == section);
            if active_itinerary || traversed_prefix {
                owners.push(SectionOwner {
                    car,
                    active_itinerary,
                    traversed_prefix,
                });
            }
        }
        if u32::try_from(owners.len()).ok() != Some(usage.booked) {
            return Err(BookingFault::OwnerCountMismatch(section));
        }
        Ok(SectionOwnership {
            section,
            usage,
            owners,
        })
    }

    pub fn last_built_at(&self) -> Option<Tick> {
        self.last_built_at
    }

    pub(crate) fn check_clock(&self, built_at: Tick) -> Result<(), BookingFault> {
        if let Some(previous) = self.last_built_at
            && built_at < previous
        {
            return Err(BookingFault::Backdated {
                previous,
                supplied: built_at,
            });
        }
        Ok(())
    }

    /// Dispatch one whole car per request on the earliest remaining checked
    /// route. Bookings are final for lower-priority requests and future batches.
    /// A rejected trip spends no space. A malformed batch changes no state.
    /// This priority policy does not optimize the total number delivered.
    pub fn dispatch(
        &mut self,
        requests: &[BookingRequest],
        built_at: Tick,
    ) -> Result<BookingPlan, BookingFault> {
        self.check_clock(built_at)?;
        let mut order = requests.to_vec();
        order.sort_unstable_by_key(|r| (r.priority, r.release.car));
        let mut unique = BTreeSet::new();
        for request in &order {
            if !unique.insert(request.release.car) {
                return Err(BookingFault::DuplicateCar(request.release.car));
            }
            if self.cars.contains_key(&request.release.car) {
                return Err(BookingFault::AlreadyBooked(request.release.car));
            }
        }

        let mut utilization = self.utilization.clone();
        let mut bookings = Vec::with_capacity(order.len());
        for request in order {
            let input = CheckInput {
                cut: self.cut,
                plan: self.plan,
                release: request.release,
                movements: &self.movements,
                transfers: &self.transfers,
                carried: &[],
                ready_orders: &[],
                local: None,
            };
            let outcome = book_one(&input, built_at, 0, &mut utilization, |_| true)
                .map_err(BookingFault::Search)?;
            bookings.push(BookingDecision { request, outcome });
        }

        // Nothing above mutates the book. Search/checker faults therefore do
        // not leave earlier cars in this batch committed without a result.
        for decision in &bookings {
            if let BookingOutcome::Booked(trip) = &decision.outcome {
                self.cars.insert(
                    decision.request.release.car,
                    CarBooking {
                        original: decision.request,
                        current: (**trip).clone(),
                        history: Vec::new(),
                        retained: BTreeSet::new(),
                        anchor: None,
                    },
                );
            }
        }
        self.utilization = utilization.clone();
        self.last_built_at = Some(built_at);
        Ok(BookingPlan {
            bookings,
            utilization,
        })
    }
}

/// One-batch convenience API. Use FreightBook for successive dispatches and
/// delivered-miss recovery against existing commitments.
pub fn book_freight(
    plan: PlanVersionRef,
    cut: EvidenceCutId,
    movements: &[CarryingLeg],
    transfers: &[Transfer],
    capacities: &[SectionCapacity],
    requests: &[BookingRequest],
    built_at: Tick,
) -> Result<BookingPlan, BookingFault> {
    FreightBook::new(
        plan,
        cut,
        movements.to_vec(),
        transfers.to_vec(),
        capacities.to_vec(),
    )?
    .dispatch(requests, built_at)
}

pub(crate) fn book_one(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
    utilization: &mut BTreeMap<Section, SectionUse>,
    can_start: impl Fn(usize) -> bool,
) -> Result<BookingOutcome, SearchFault> {
    book_one_between(input, built_at, revision, utilization, can_start, |_| true)
}

/// Book a path whose initial and final carrying rows satisfy the caller's
/// constraints. Both the preferred and residual-capacity searches use those
/// same constraints; an unsuccessful attempt spends no section capacity.
pub(crate) fn book_one_between(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
    utilization: &mut BTreeMap<Section, SectionUse>,
    can_start: impl Fn(usize) -> bool,
    can_finish: impl Fn(usize) -> bool,
) -> Result<BookingOutcome, SearchFault> {
    let preferred = match earliest_available_between(
        input,
        built_at,
        revision,
        |_| true,
        &can_start,
        &can_finish,
    ) {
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
        match earliest_available_between(
            input,
            built_at,
            revision,
            |index| !sections(&input.movements[index]).any(|s| full(&s)),
            &can_start,
            &can_finish,
        ) {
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
    for section in trip_sections(input.movements, &trip) {
        utilization
            .get_mut(&section)
            .expect("validated section supply")
            .booked += 1;
    }
    Ok(BookingOutcome::Booked(Box::new(trip)))
}

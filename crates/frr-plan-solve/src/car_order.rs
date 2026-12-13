//! Named empty-car assignment with jointly reserved empty and loaded itineraries.
//!
//! This is a planning book over one immutable reported-inventory cut. It does
//! not assert that a car moved, was spotted, or finished loading. Suitability is
//! the M1 car-type rule plus explicit site permission and mechanical status.
//! Candidates rank by earliest feasible supply at the loading yard, then car
//! identity; no geographic distance or global order-fill optimum is claimed.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use frr_core::{
    ids::EvidenceCutId,
    key::{EntityKey, EntityKindRegistry, ShipmentId, ShipperSiteId, YardId},
    quantity::DurationMs,
    service::MechanicalDisposition,
    time::Tick,
};
use frr_plan::{
    check::{
        connections::{Boarding, CarReadiness, ConnectionFault, check_connection},
        itinerary::{CarryingLeg, CheckInput, ReleasedCar, Transfer},
    },
    schema::{PlanVersionRef, ServicePromiseId},
};

use crate::{
    booking::{
        BookingFault, BookingOutcome, FreightBook, Section, SectionCapacity, SectionUse, book_one_between,
    },
    itinerary::{CheckedTrip, Gap, SearchFault},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockState {
    EmptyAvailable,
    Loaded,
    Assigned,
}

/// Supplied inventory, never a truth-side lookup. All facts in a row become
/// usable together at reported_at; availability may be later than delivery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyCar {
    pub car: EntityKey,
    pub car_type: u32,
    pub yard: YardId,
    pub available_at: Tick,
    pub reported_at: Tick,
    pub stock: StockState,
    pub mechanical: MechanicalDisposition,
    /// Explicit authorization to serve these sites; an empty list allows none.
    pub may_serve: Vec<ShipperSiteId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderRequest {
    pub id: u64,
    pub priority: u32,
    pub site: ShipperSiteId,
    pub shipment: ShipmentId,
    pub promise: ServicePromiseId,
    pub car_type: u32,
    pub count: u16,
    pub loading_yard: YardId,
    pub destination: YardId,
    /// Loading starts inside this half-open interval and finishes by its end.
    pub window: (Tick, Tick),
    pub loading_ms: DurationMs,
    pub reported_at: Tick,
}

#[derive(Clone, Debug)]
pub struct CarAssignment {
    pub car: EntityKey,
    /// Absent only when the reported car is already at the loading yard.
    pub empty: Option<CheckedTrip>,
    pub supplied_at: Tick,
    pub loading_start: Tick,
    pub loaded_ready: Tick,
    /// Explicit carrier-change evidence between positioning and loaded legs.
    /// Loading does not silently transfer the car to a different carrier.
    pub loading_handoff: Option<Transfer>,
    pub loaded: CheckedTrip,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateRefusal {
    Reserved {
        order: u64,
    },
    ReportUnavailable {
        reported_at: Tick,
    },
    NotEmpty {
        stock: StockState,
    },
    Mechanical {
        disposition: MechanicalDisposition,
    },
    CarType {
        required: u32,
        actual: u32,
    },
    SiteNotPermitted {
        site: ShipperSiteId,
    },
    EmptyRoute {
        first_gap: Gap,
        reachable_movements: usize,
    },
    EmptyCapacity {
        section: Section,
    },
    LoadingWindow {
        earliest_start: Tick,
        required_ms: DurationMs,
        window: (Tick, Tick),
    },
    LoadedRoute {
        first_gap: Gap,
        reachable_movements: usize,
    },
    LoadedCapacity {
        section: Section,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateRejection {
    pub car: EntityKey,
    pub reason: CandidateRefusal,
}

#[derive(Clone, Debug)]
pub enum OrderOutcome {
    Planned {
        assignments: Vec<CarAssignment>,
        unfilled: u16,
        /// Rejected candidates in car order. Feasible but unselected cars are
        /// not refusals. Cars assigned to this order never appear here.
        rejected: Vec<CandidateRejection>,
    },
    /// Deferred without saving an idempotency result or consuming resources.
    AwaitingReport {
        reported_at: Tick,
    },
}

#[derive(Clone, Debug)]
pub struct OrderResult {
    pub request: OrderRequest,
    /// The original evaluation time, also retained when a request is replayed.
    pub evaluated_at: Tick,
    pub replayed: bool,
    pub outcome: OrderOutcome,
}

#[derive(Clone, Debug)]
pub struct OrderBatch {
    /// Increasing (priority, order id), independent of caller input order.
    pub orders: Vec<OrderResult>,
    pub utilization: BTreeMap<Section, SectionUse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrderFault {
    Registry,
    WrongCarKind(EntityKey),
    DuplicateCar(EntityKey),
    DuplicateOrder(u64),
    OrderConflict(u64),
    InvalidOrder {
        order: u64,
        reason: &'static str,
    },
    Backdated {
        previous: Tick,
        supplied: Tick,
    },
    Booking(BookingFault),
    Search(SearchFault),
}

impl std::fmt::Display for OrderFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "car-order assignment: {self:?}")
    }
}
impl std::error::Error for OrderFault {}

#[derive(Debug)]
struct Inputs {
    plan: PlanVersionRef,
    cut: EvidenceCutId,
    movements: Vec<CarryingLeg>,
    transfers: Vec<Transfer>,
    inventory: BTreeMap<EntityKey, EmptyCar>,
}

type Usage = BTreeMap<Section, SectionUse>;
type Candidate = Result<(CarAssignment, Usage), CandidateRefusal>;
type LoadingStarts = BTreeMap<usize, Option<Transfer>>;

/// Both halves of a car cycle reserve the same section ledger. A named car
/// remains assigned for this book's lifetime; planned delivery never releases
/// it into stock. A later observed empty release requires a new inventory cut.
#[derive(Clone, Debug)]
pub struct CarOrderBook {
    inputs: Arc<Inputs>,
    utilization: Usage,
    assigned: BTreeMap<EntityKey, u64>,
    results: BTreeMap<u64, OrderResult>,
    last_built_at: Option<Tick>,
}

impl CarOrderBook {
    pub fn new(
        plan: PlanVersionRef,
        cut: EvidenceCutId,
        movements: Vec<CarryingLeg>,
        transfers: Vec<Transfer>,
        capacities: Vec<SectionCapacity>,
        inventory: Vec<EmptyCar>,
    ) -> Result<Self, OrderFault> {
        let validated =
            FreightBook::new(plan, cut, movements.clone(), transfers.clone(), capacities)
                .map_err(OrderFault::Booking)?;
        let registry = EntityKindRegistry::built_in().map_err(|_| OrderFault::Registry)?;
        let car_kind = registry.kind(3).map_err(|_| OrderFault::Registry)?;
        let mut cars = BTreeMap::new();
        for mut row in inventory {
            if row.car.kind() != car_kind {
                return Err(OrderFault::WrongCarKind(row.car));
            }
            row.may_serve.sort_unstable();
            row.may_serve.dedup();
            let car = row.car;
            if cars.insert(car, row).is_some() {
                return Err(OrderFault::DuplicateCar(car));
            }
        }
        Ok(Self {
            inputs: Arc::new(Inputs {
                plan,
                cut,
                movements,
                transfers,
                inventory: cars,
            }),
            utilization: validated.utilization().clone(),
            assigned: BTreeMap::new(),
            results: BTreeMap::new(),
            last_built_at: None,
        })
    }

    pub fn utilization(&self) -> &BTreeMap<Section, SectionUse> {
        &self.utilization
    }

    pub fn assigned_order(&self, car: EntityKey) -> Option<u64> {
        self.assigned.get(&car).copied()
    }

    pub fn result(&self, order: u64) -> Option<&OrderResult> {
        self.results.get(&order)
    }

    /// Original results, including unfilled orders, in increasing order ID.
    pub fn results(&self) -> impl Iterator<Item = &OrderResult> {
        self.results.values()
    }

    pub fn last_built_at(&self) -> Option<Tick> {
        self.last_built_at
    }

    /// Evaluate a batch atomically, committing partial fills as explicit
    /// outcomes. Any malformed request or search/checker fault rolls back the
    /// entire batch. Same-ID retries must carry the identical request; they
    /// replay the original result and spend nothing, even at an older tick.
    /// New requests, including deferred ones, may not move the clock backward.
    pub fn assign(
        &mut self,
        requests: &[OrderRequest],
        built_at: Tick,
    ) -> Result<OrderBatch, OrderFault> {
        let mut seen = BTreeSet::new();
        let mut has_new = false;
        for request in requests {
            if !seen.insert(request.id) {
                return Err(OrderFault::DuplicateOrder(request.id));
            }
            if let Some(old) = self.results.get(&request.id) {
                if old.request != *request {
                    return Err(OrderFault::OrderConflict(request.id));
                }
            } else {
                validate_order(request)?;
                has_new = true;
            }
        }
        if has_new
            && let Some(previous) = self.last_built_at
            && built_at < previous
        {
            return Err(OrderFault::Backdated {
                previous,
                supplied: built_at,
            });
        }
        // Immutable timetable/inventory rows are shared; only commitment state
        // is copied. No error path below can publish a partial mutation.
        let mut staged = self.clone();
        let mut order = requests.to_vec();
        order.sort_unstable_by_key(|r| (r.priority, r.id));
        let mut orders = Vec::with_capacity(order.len());
        for request in order {
            if let Some(old) = staged.results.get(&request.id) {
                let mut result = old.clone();
                result.replayed = true;
                orders.push(result);
                continue;
            }
            let result = if request.reported_at > built_at {
                OrderResult {
                    request,
                    evaluated_at: built_at,
                    replayed: false,
                    outcome: OrderOutcome::AwaitingReport {
                        reported_at: request.reported_at,
                    },
                }
            } else {
                let result = staged.fill(request, built_at)?;
                staged.results.insert(request.id, result.clone());
                result
            };
            orders.push(result);
        }
        if has_new {
            staged.last_built_at = Some(built_at);
        }
        let batch = OrderBatch {
            orders,
            utilization: staged.utilization.clone(),
        };
        *self = staged;
        Ok(batch)
    }

    fn fill(&mut self, request: OrderRequest, built_at: Tick) -> Result<OrderResult, OrderFault> {
        let mut assignments = Vec::new();
        let mut rejected = BTreeMap::new();
        while assignments.len() < usize::from(request.count) {
            let mut best: Option<(CarAssignment, Usage)> = None;
            for row in self.inputs.inventory.values() {
                if self.assigned.get(&row.car) == Some(&request.id) {
                    continue;
                }
                // Retry against current residual space after every selection.
                // Only the final reason for a rejected candidate is retained.
                rejected.remove(&row.car);
                match self.candidate(row, &request, built_at)? {
                    Err(reason) => {
                        rejected.insert(row.car, reason);
                    }
                    Ok((assignment, usage)) => {
                        let rank = (assignment.supplied_at, assignment.car);
                        if best
                            .as_ref()
                            .is_none_or(|(old, _)| rank < (old.supplied_at, old.car))
                        {
                            best = Some((assignment, usage));
                        }
                    }
                }
            }
            let Some((assignment, usage)) = best else {
                break;
            };
            self.assigned.insert(assignment.car, request.id);
            rejected.remove(&assignment.car);
            self.utilization = usage;
            assignments.push(assignment);
        }
        Ok(OrderResult {
            request,
            evaluated_at: built_at,
            replayed: false,
            outcome: OrderOutcome::Planned {
                unfilled: request.count - assignments.len() as u16,
                assignments,
                rejected: rejected
                    .into_iter()
                    .map(|(car, reason)| CandidateRejection { car, reason })
                    .collect(),
            },
        })
    }

    fn candidate(
        &self,
        car: &EmptyCar,
        order: &OrderRequest,
        built_at: Tick,
    ) -> Result<Candidate, OrderFault> {
        if let Some(&order) = self.assigned.get(&car.car) {
            return Ok(Err(CandidateRefusal::Reserved { order }));
        }
        if car.reported_at > built_at {
            return Ok(Err(CandidateRefusal::ReportUnavailable {
                reported_at: car.reported_at,
            }));
        }
        if car.stock != StockState::EmptyAvailable {
            return Ok(Err(CandidateRefusal::NotEmpty { stock: car.stock }));
        }
        if car.mechanical != MechanicalDisposition::InService {
            return Ok(Err(CandidateRefusal::Mechanical {
                disposition: car.mechanical.clone(),
            }));
        }
        if car.car_type != order.car_type {
            return Ok(Err(CandidateRefusal::CarType {
                required: order.car_type,
                actual: car.car_type,
            }));
        }
        if car.may_serve.binary_search(&order.site).is_err() {
            return Ok(Err(CandidateRefusal::SiteNotPermitted { site: order.site }));
        }
        let release = ReleasedCar {
            car: car.car,
            shipment: order.shipment,
            origin: car.yard,
            destination: order.loading_yard,
            ready: car.available_at.max(built_at),
            promise: order.promise,
        };
        if car.yard == order.loading_yard {
            return self.finish_candidate(
                release,
                None,
                order,
                built_at,
                self.utilization.clone(),
            );
        }

        // Fast path: the earliest residual empty route often also has a
        // feasible loaded continuation. Keep its refusal if every alternative
        // fails, rather than reporting an unrelated unreachable arrival.
        let mut usage = self.utilization.clone();
        let empty = match self.book(release, built_at, &mut usage, |_| true, |_| true)? {
            BookingOutcome::Booked(trip) => *trip,
            BookingOutcome::NoItinerary {
                first_gap,
                reachable_movements,
            } => {
                return Ok(Err(CandidateRefusal::EmptyRoute {
                    first_gap,
                    reachable_movements,
                }));
            }
            BookingOutcome::Capacity { section } => {
                return Ok(Err(CandidateRefusal::EmptyCapacity { section }));
            }
        };
        let first_end = empty
            .witnesses
            .last()
            .expect("positioning has a carrying leg")
            .movement;
        let earliest_supply = empty.trip.planned_delivery;
        let first_failure = match self.finish_candidate(
            release,
            Some(empty),
            order,
            built_at,
            usage,
        )? {
            success @ Ok(_) => return Ok(success),
            Err(reason) => reason,
        };
        if matches!(&first_failure, CandidateRefusal::LoadingWindow { .. }) {
            // Later supply cannot make the same loading interval fit.
            return Ok(Err(first_failure));
        }

        // A later arrival on another carrier can succeed where the earliest
        // arrival lacks a handoff. Examine each other dated terminal movement;
        // search may pass through the loading yard before this final arrival.
        // Every trial starts from the same unmodified capacity ledger.
        let mut arrivals: Vec<_> = self
            .inputs
            .movements
            .iter()
            .enumerate()
            .filter(|(index, m)| {
                *index != first_end
                    && m.to == order.loading_yard
                    && m.arrival >= earliest_supply
                    && m.arrival < order.window.1
            })
            .map(|(index, m)| {
                (
                    (
                        m.arrival,
                        m.board.run(),
                        m.board.stop(),
                        m.block,
                        m.set_out.stop(),
                    ),
                    index,
                )
            })
            .collect();
        arrivals.sort_unstable_by_key(|(key, _)| *key);
        for (_, finish) in arrivals {
            let mut usage = self.utilization.clone();
            let outcome = self.book(
                release,
                built_at,
                &mut usage,
                |_| true,
                |index| index == finish,
            )?;
            let BookingOutcome::Booked(empty) = outcome else {
                continue;
            };
            if let Ok(candidate) =
                self.finish_candidate(release, Some(*empty), order, built_at, usage)?
            {
                return Ok(Ok(candidate));
            }
        }
        Ok(Err(first_failure))
    }

    fn finish_candidate(
        &self,
        release: ReleasedCar,
        empty: Option<CheckedTrip>,
        order: &OrderRequest,
        built_at: Tick,
        mut usage: Usage,
    ) -> Result<Candidate, OrderFault> {
        let supplied_at = empty
            .as_ref()
            .map_or(release.ready, |trip| trip.trip.planned_delivery);
        let loading_start = supplied_at.max(order.window.0);
        let end = i128::from(loading_start.get()) + i128::from(order.loading_ms.get());
        if loading_start >= order.window.1 || end > i128::from(order.window.1.get()) {
            return Ok(Err(CandidateRefusal::LoadingWindow {
                earliest_start: loading_start,
                required_ms: order.loading_ms,
                window: order.window,
            }));
        }
        // Nonnegative duration and an i64 window endpoint bound this conversion.
        let loaded_ready =
            Tick::new(i64::try_from(end).expect("loading finishes inside checked window"));
        let (starts, opening_gap) = self.loading_starts(empty.as_ref(), release.car, loaded_ready);
        let loaded = match self.book(
            ReleasedCar {
                origin: order.loading_yard,
                destination: order.destination,
                ready: loaded_ready,
                ..release
            },
            built_at,
            &mut usage,
            |i| starts.as_ref().is_none_or(|s| s.contains_key(&i)),
            |_| true,
        )? {
            BookingOutcome::Booked(trip) => *trip,
            BookingOutcome::NoItinerary {
                first_gap,
                reachable_movements,
            } => {
                return Ok(Err(CandidateRefusal::LoadedRoute {
                    first_gap: opening_gap.unwrap_or(first_gap),
                    reachable_movements,
                }));
            }
            BookingOutcome::Capacity { section } => {
                return Ok(Err(CandidateRefusal::LoadedCapacity { section }));
            }
        };
        let loading_handoff = starts.as_ref().and_then(|s| {
            loaded
                .witnesses
                .first()
                .and_then(|w| s.get(&w.movement).copied().flatten())
        });
        Ok(Ok((
            CarAssignment {
                car: release.car,
                empty,
                supplied_at,
                loading_start,
                loaded_ready,
                loading_handoff,
                loaded,
            },
            usage,
        )))
    }

    /// Carry the positioning leg's carrier across the loading boundary. A
    /// cross-carrier start requires a dated handoff and the same independent
    /// connection predicate used inside an itinerary. The returned transfer
    /// remains visible beside the two separately checked trip receipts. The
    /// declared loading interval covers site work on a same-carrier boundary;
    /// no additional ordinary transfer duration is inferred there.
    fn loading_starts(
        &self,
        empty: Option<&CheckedTrip>,
        car: EntityKey,
        loaded_ready: Tick,
    ) -> (Option<LoadingStarts>, Option<Gap>) {
        let Some(empty) = empty else {
            return (None, None);
        };
        let inbound_index = empty
            .witnesses
            .last()
            .expect("positioning has a carrying leg")
            .movement;
        let inbound = &self.inputs.movements[inbound_index];
        let mut starts = BTreeMap::new();
        let mut gaps = Vec::new();
        for (index, out) in self.inputs.movements.iter().enumerate() {
            if out.from != inbound.to {
                continue;
            }
            if out.carrier == inbound.carrier {
                starts.insert(index, None);
                continue;
            }
            let Some(cutoff) = out.board.cutoff(out.block) else {
                continue;
            };
            let mut transfers: Vec<_> = self
                .inputs
                .transfers
                .iter()
                .filter(|t| t.inbound == inbound_index && t.outbound == index)
                .filter_map(|t| {
                    t.handoff
                        .filter(|h| h.from == inbound.carrier && h.to == out.carrier)
                        .map(|h| (*t, h))
                })
                .collect();
            transfers.sort_by_key(|(t, h)| (h.interchange, h.eligible_at, t.standard));
            let mut missed = false;
            for (transfer, handoff) in transfers {
                match check_connection(
                    &out.board,
                    Boarding {
                        run: out.board.run(),
                        stop: out.board.stop(),
                        block: out.block,
                    },
                    car,
                    cutoff,
                    CarReadiness::Transfer {
                        arrival: empty.trip.planned_delivery,
                        standard: transfer.standard,
                    },
                    Some(loaded_ready.max(handoff.eligible_at)),
                    None,
                ) {
                    Ok(_) => {
                        starts.insert(index, Some(transfer));
                        break;
                    }
                    Err(ConnectionFault::Missed { .. } | ConnectionFault::UnprovenOrder) => {
                        missed = true;
                    }
                    Err(_) => {}
                }
            }
            if !starts.contains_key(&index) {
                let gap = if missed {
                    Gap::MissedBoarding {
                        run: out.board.run(),
                        stop: out.board.stop(),
                        block: out.block,
                        cutoff,
                    }
                } else {
                    Gap::MissingHandoff {
                        inbound: inbound.board.run(),
                        outbound: out.board.run(),
                    }
                };
                gaps.push((
                    (
                        out.board.run(),
                        out.board.stop(),
                        out.block,
                        out.set_out.stop(),
                    ),
                    gap,
                ));
            }
        }
        gaps.sort_by_key(|(key, _)| *key);
        (Some(starts), gaps.first().map(|(_, gap)| *gap))
    }

    fn book(
        &self,
        release: ReleasedCar,
        built_at: Tick,
        usage: &mut Usage,
        can_start: impl Fn(usize) -> bool,
        can_finish: impl Fn(usize) -> bool,
    ) -> Result<BookingOutcome, OrderFault> {
        book_one_between(
            &CheckInput {
                cut: self.inputs.cut,
                plan: self.inputs.plan,
                release,
                movements: &self.inputs.movements,
                transfers: &self.inputs.transfers,
                carried: &[],
                ready_orders: &[],
                local: None,
            },
            built_at,
            0,
            usage,
            can_start,
            can_finish,
        )
        .map_err(OrderFault::Search)
    }
}

fn validate_order(order: &OrderRequest) -> Result<(), OrderFault> {
    let reason = if order.count == 0 {
        "order must request at least one car"
    } else if order.window.0 >= order.window.1 {
        "loading window must be nonempty"
    } else if order.loading_yard == order.destination {
        "local loaded service requires a separate checked local-service witness"
    } else {
        return Ok(());
    };
    Err(OrderFault::InvalidOrder {
        order: order.id,
        reason,
    })
}

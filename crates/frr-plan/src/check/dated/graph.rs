//! Turn frozen run, release and right rows into the sole set of movements
//! considered by the dated producer. No movement supplies a boarding cutoff.
use super::{
    DatedRuns,
    rights::{self, RightsCut, RunAdmission, RunRights},
};
use crate::{
    check::{
        connections::{self, PickupStop, SameTickOrder},
        itinerary::{
            self, CarryDisposition, CarryingLeg, ItineraryFault, ItineraryReceipt, LegWitness,
            LocalCompletion, ReleasedCar, Transfer,
        },
    },
    schema::{
        BlockId, Contingency, DayIndex, NodeRef, PlanVersionRef, ServiceRun, ServiceSelector,
        StopWork, TrainService, TripPlan,
    },
};
use frr_core::{
    Digest,
    ids::{AnchorRef, EvidenceCutId},
    key::ShipperSiteId,
    time::Tick,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Retained<'a> {
    pub schedule: &'a DatedRuns<'a>,
    pub disposition: CarryDisposition,
}

/// One proposed carrying edge. Every time except the projected arrival
/// comes from the bound occurrence. A retained service needs its old plan.
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    pub authority: &'a RunRights,
    pub rights: RightsCut<'a>,
    pub retained: Option<Retained<'a>>,
    pub board: u16,
    pub set_out: u16,
    pub block: BlockId,
    pub arrival: Tick,
}

#[derive(Clone, Copy)]
pub struct LocalVisit {
    pub completion: LocalCompletion,
    pub site: ShipperSiteId,
    pub stop: usize,
}

pub struct DatedInput<'a> {
    pub cut: EvidenceCutId,
    pub anchor: AnchorRef,
    pub release: ReleasedCar,
    pub offers: &'a [Offer<'a>],
    pub transfers: &'a [Transfer],
    pub ready_orders: &'a [SameTickOrder],
    pub local: Option<LocalVisit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphFault {
    InconsistentCut(ServiceRun),
    UnknownRun(ServiceRun),
    InvalidCarry(ServiceRun),
    InvalidStanding(ServiceRun, BlockId),
    InvalidTiming(ServiceRun),
    DuplicateEdge(ServiceRun, BlockId),
    WrongOperator(ServiceRun),
    InvalidTransfer(usize),
    InvalidLocal,
    Rights(Box<rights::Finding>),
}

struct Source {
    admission: RunAdmission,
    calendar: Digest,
    contingency: Option<Contingency>,
    proof: Digest,
}

/// Prepared once per release, then borrowed without re-expanding services
/// or searching the network during the independent itinerary walk.
pub struct DatedGraph {
    plan: PlanVersionRef,
    cut: EvidenceCutId,
    anchor: AnchorRef,
    release: ReleasedCar,
    movements: Vec<CarryingLeg>,
    sources: Vec<Source>,
    transfers: Vec<Transfer>,
    carried: Vec<CarryDisposition>,
    ready_orders: Vec<SameTickOrder>,
    local: Option<LocalCompletion>,
}

fn matches(selector: ServiceSelector, s: &TrainService) -> bool {
    match selector {
        ServiceSelector::Any => true,
        ServiceSelector::Symbol(symbol) => s.symbol == symbol,
        ServiceSelector::Kind(kind) => s.kind == kind,
    }
}

impl DatedGraph {
    pub fn build(schedule: &DatedRuns<'_>, facts: &DatedInput<'_>) -> Result<Self, GraphFault> {
        let mut graph = Self {
            plan: schedule.plan,
            cut: facts.cut,
            anchor: facts.anchor,
            release: facts.release,
            movements: Vec::with_capacity(facts.offers.len()),
            sources: Vec::with_capacity(facts.offers.len()),
            transfers: facts.transfers.to_vec(),
            carried: Vec::new(),
            ready_orders: facts.ready_orders.to_vec(),
            local: facts
                .local
                .map(|visit| local(schedule, visit))
                .transpose()?,
        };
        let mut services = Vec::new();
        let mut seen = BTreeSet::new();
        for offer in facts.offers {
            let run = offer.authority.run;
            if !seen.insert((run, offer.board, offer.block, offer.set_out)) {
                return Err(GraphFault::DuplicateEdge(run, offer.block));
            }
            let source = match offer.retained {
                None => schedule,
                Some(Retained {
                    schedule: old,
                    disposition: d,
                }) => {
                    if d.issued_by != old.plan
                        || d.run != run
                        || old.plan.plan != schedule.plan.plan
                        || old.plan.version >= schedule.plan.version
                        || old.body.world != schedule.body.world
                        || old.clock.calendar.epoch != schedule.clock.calendar.epoch
                        || old.clock.calendar.service_date_origin
                            != schedule.clock.calendar.service_date_origin
                    {
                        return Err(GraphFault::InvalidCarry(run));
                    }
                    graph.carried.push(d);
                    old
                }
            };
            graph.add_movement(source, *offer)?;
            services.push(source.services[&run.service]);
        }
        for (index, t) in facts.transfers.iter().enumerate() {
            let bad = GraphFault::InvalidTransfer(index);
            let a = graph.movements.get(t.inbound).ok_or(bad.clone())?;
            let b = graph.movements.get(t.outbound).ok_or(bad.clone())?;
            let mut matched = false;
            for s in &schedule.body.standards {
                if s.yard == a.to
                    && matches(s.inbound, services[t.inbound])
                    && matches(s.outbound, services[t.outbound])
                {
                    matched = true;
                    if s.min_ms.get() < 0
                        || i128::from(t.standard.get()) < i128::from(s.min_ms.get())
                    {
                        return Err(bad);
                    }
                }
            }
            if !matched || a.to != b.from {
                return Err(bad);
            }
        }
        Ok(graph)
    }

    pub fn input(&self) -> itinerary::CheckInput<'_> {
        itinerary::CheckInput {
            cut: self.cut,
            plan: self.plan,
            release: self.release,
            movements: &self.movements,
            transfers: &self.transfers,
            carried: &self.carried,
            ready_orders: &self.ready_orders,
            local: self.local,
        }
    }

    pub fn admission(&self, movement: usize) -> Option<&RunAdmission> {
        self.sources.get(movement).map(|s| &s.admission)
    }

    fn add_movement(&mut self, schedule: &DatedRuns<'_>, o: Offer<'_>) -> Result<(), GraphFault> {
        let run = o.authority.run;
        let fail = || GraphFault::InvalidStanding(run, o.block);
        let row = schedule
            .occurrence(run)
            .ok_or(GraphFault::UnknownRun(run))?;
        if o.rights.cut != self.cut
            || o.rights.anchor != self.anchor
            || o.authority.shipment.is_some_and(|(a, b)| {
                a.stop != NodeRef::Yard(self.release.origin)
                    || b.stop != NodeRef::Yard(self.release.destination)
            })
        {
            return Err(GraphFault::InconsistentCut(run));
        }
        let service = schedule.services[&run.service];
        let (i, j) = (usize::from(o.board), usize::from(o.set_out));
        if i >= j || j >= service.stops.len() {
            return Err(fail());
        }
        let (start, end) = (&service.stops[i], &service.stops[j]);
        let (NodeRef::Yard(from), NodeRef::Yard(to)) = (start.at, end.at) else {
            return Err(fail());
        };
        if !start.work.contains(&StopWork::PickUp(o.block))
            || !end.work.contains(&StopWork::SetOut(o.block))
            || !service
                .blocks
                .iter()
                .any(|b| b.block == o.block && b.picked_up == start.at && b.set_out == end.at)
            || !schedule
                .body
                .blocking
                .carried_by
                .contains(&(o.block, run.service))
            || !schedule.body.blocking.blocks.iter().any(|b| {
                b.id == o.block && b.origin == from && b.to == crate::schema::BlockDest::Yard(to)
            })
        {
            return Err(fail());
        }
        let admission = rights::check_rights(schedule, o.authority, o.rights)
            .map_err(|f| GraphFault::Rights(Box::new(f)))?;
        let positions = &o.authority.stop_positions;
        let covered = &admission.debits[positions[i]..positions[j]];
        let first = covered.first().ok_or_else(fail)?;
        if covered.iter().any(|d| d.carrier != first.carrier) {
            return Err(GraphFault::WrongOperator(run));
        }
        let (board, set_out) = (&row.stops[i], &row.stops[j]);
        if o.arrival < board.departure()
            || o.arrival > set_out.departure()
            || covered.iter().any(|d| d.crew.to > o.arrival)
        {
            return Err(GraphFault::InvalidTiming(run));
        }
        self.movements.push(CarryingLeg {
            plan: row.issued_by,
            board: board.clone(),
            set_out: set_out.clone(),
            from,
            to,
            carrier: first.carrier,
            block: o.block,
            arrival: o.arrival,
        });
        let mut proof = b"frr.plan.dated-edge/v1\0".to_vec();
        proof.extend(run.to_bytes());
        proof.extend(row.calendar.to_bytes());
        proof.extend(o.authority.scope_digest().to_bytes());
        proof.extend(
            serde_json::to_vec(&(row.local_time_rule, row.contingent)).expect("dated rule"),
        );
        for d in &admission.debits {
            proof.extend(d.leg.to_bytes());
            proof.extend(d.validity.to_bytes());
            proof.extend(d.carrier.to_bytes());
            proof.extend(serde_json::to_vec(&(d.crew, d.power)).expect("operating claims"));
        }
        self.sources.push(Source {
            admission,
            calendar: row.calendar,
            contingency: row.contingent,
            proof: Digest::hash(&proof),
        });
        Ok(())
    }
}

/// A local-only move needs the published assignment, destination siding
/// and date. Reuse the pinned operating-day and rollover implementation
/// to resolve its duty start and the two industry-window labels.
fn local(schedule: &DatedRuns<'_>, visit: LocalVisit) -> Result<LocalCompletion, GraphFault> {
    let c = visit.completion;
    let run = c.service;
    let mut rows = schedule
        .body
        .locals
        .iter()
        .filter(|s| s.symbol == run.service);
    let service = rows.next().ok_or(GraphFault::InvalidLocal)?;
    let stop = service
        .stops
        .get(visit.stop)
        .ok_or(GraphFault::InvalidLocal)?;
    if rows.next().is_some()
        || run.section != 0
        || run.plan != schedule.plan.plan
        || run.version != schedule.plan.version
        || c.from != service.home
        || stop.customer != visit.site
        || stop.tracks.is_empty()
        || stop.capacity_mm == 0
        || service.max_cars == 0
        || stop.window.0 == stop.window.1
    {
        return Err(GraphFault::InvalidLocal);
    }
    let pin = &schedule.clock.calendar;
    let pattern = [service.on_duty, stop.window.0, stop.window.1].map(|departure| PickupStop {
        departure,
        pickups: vec![],
        cutoffs: vec![],
    });
    let rows = connections::expand_pickups(
        run,
        &pattern,
        pin.service_date_origin,
        pin.epoch,
        pin.rules,
        pin.calendar,
        schedule.clock.default_rule,
    )
    .map_err(|_| GraphFault::InvalidLocal)?;
    let DayIndex(day) = rows[0].run_day();
    if service.days.get() & (1 << day) == 0
        || c.window != (rows[1].departure(), rows[2].departure())
        || !schedule.horizon.contains(c.pickup)
        || !schedule.horizon.contains(c.delivered)
    {
        return Err(GraphFault::InvalidLocal);
    }
    Ok(c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckedRun {
    pub run: ServiceRun,
    pub plan: PlanVersionRef,
    pub calendar: Digest,
    pub contingent: Option<Contingency>,
    pub authority: Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedReceipt {
    pub checked: ItineraryReceipt,
    pub runs: Vec<CheckedRun>,
    /// Digest of the complete proposal, input cut, issuer and resolved
    /// execution witnesses. Movement indices never enter this identity.
    pub digest: Digest,
    pub legs_visited: usize,
}

/// Independent walk. Indices only address frozen graph rows. Construction
/// and sorting of a graph are never repeated in this predicate.
pub fn check_itinerary(
    trip: &TripPlan,
    graph: &DatedGraph,
    witnesses: &[LegWitness],
) -> Result<DatedReceipt, ItineraryFault> {
    let checked = itinerary::check_itinerary(trip, &graph.input(), witnesses)?;
    let mut bytes = b"frr.plan.dated-itinerary/v1\0".to_vec();
    bytes.extend(checked.input.to_bytes());
    bytes.extend(graph.anchor.to_bytes());
    bytes.extend(serde_json::to_vec(trip).expect("typed trip plan"));
    bytes.extend(checked.checked_path.to_bytes());
    bytes.extend(graph.release.ready.to_bytes());
    let mut runs = Vec::with_capacity(witnesses.len());
    let mut legs_visited = 0;
    for witness in witnesses {
        let source = &graph.sources[witness.movement];
        let movement = &graph.movements[witness.movement];
        bytes.extend(source.proof.to_bytes());
        if let Some(i) = witness.transfer {
            let t = graph.transfers[i];
            bytes.extend(t.standard.get().to_be_bytes());
            if let Some(h) = t.handoff {
                bytes.push(1);
                bytes.extend(h.interchange.to_bytes());
                bytes.extend(h.from.to_bytes());
                bytes.extend(h.to.to_bytes());
                bytes.extend(h.eligible_at.to_bytes());
            } else {
                bytes.push(0);
            }
        }
        if let Some(i) = witness.same_tick {
            let o = graph.ready_orders[i];
            bytes.push(1);
            bytes.extend(o.ready_event.to_bytes());
            bytes.extend(o.close_event.to_bytes());
        } else {
            bytes.push(0);
        }
        runs.push(CheckedRun {
            run: source.admission.run,
            plan: movement.plan,
            calendar: source.calendar,
            contingent: source.contingency,
            authority: source.proof,
        });
        legs_visited += 1;
    }
    Ok(DatedReceipt {
        checked,
        runs,
        digest: Digest::hash(&bytes),
        legs_visited,
    })
}

//! Earliest delivery on a finite, frozen graph of dated freight movements.
//! Each movement has a fixed destination, carrier and arrival tick. Once
//! reached, its future connections are independent of how the car got there.
//! This permits one visit per movement, including same-tick cycles.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{BlockId, InterchangeId, YardId},
    service::ServiceRun,
    time::Tick,
};
use frr_plan::{
    check::{
        connections::{Boarding, CarReadiness, ConnectionFault, check_connection},
        itinerary::{CheckInput, ItineraryFault, ItineraryReceipt, LegWitness, check_itinerary},
    },
    schema::{TripLeg, TripPlan},
};

#[derive(Debug, Clone)]
pub struct CheckedTrip {
    pub trip: TripPlan,
    pub witnesses: Vec<LegWitness>,
    pub receipt: ItineraryReceipt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gap {
    MissingConnection {
        yard: YardId,
        after: Option<ServiceRun>,
    },
    MissedBoarding {
        run: ServiceRun,
        stop: u16,
        block: BlockId,
        cutoff: Tick,
    },
    MissingHandoff {
        inbound: ServiceRun,
        outbound: ServiceRun,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchFault {
    NoItinerary {
        first_gap: Gap,
        reachable_movements: usize,
    },
    AmbiguousMovement {
        run: ServiceRun,
        stop: u16,
        block: BlockId,
    },
    Checker(ItineraryFault),
}

type MovementKey = (ServiceRun, u16, BlockId, u16);
type BoardingKey = (ServiceRun, u16, BlockId, Tick);

struct Node {
    key: MovementKey,
    carry: Option<usize>,
    order: Option<usize>,
    cutoff: Tick,
}

#[derive(Clone, Copy)]
struct Entry {
    movement: usize,
    transfer: Option<usize>,
    parent: Option<usize>,
}

/// The minimum delivery tick among trips supported by the supplied rows.
/// Equal deliveries follow lexicographic dated movement keys (occurrence,
/// boarding stop, block, set-out stop). An eligible local-only completion
/// wins an equal-time tie because its movement sequence is empty.
/// No predicted connection or handoff standard is invented by the search.
pub fn earliest_itinerary(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
) -> Result<CheckedTrip, SearchFault> {
    earliest_available(input, built_at, revision, |_| true)
}

/// Restrict usable movements without renumbering the frozen evidence rows.
pub(crate) fn earliest_available(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
    available: impl Fn(usize) -> bool,
) -> Result<CheckedTrip, SearchFault> {
    earliest_available_from(input, built_at, revision, available, |_| true)
}

/// Apply an additional predicate only to initial boardings. Recovery uses it
/// to retain the inbound carrier and connection evidence at a later yard.
pub(crate) fn earliest_available_from(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
    available: impl Fn(usize) -> bool,
    can_start: impl Fn(usize) -> bool,
) -> Result<CheckedTrip, SearchFault> {
    earliest_available_between(input, built_at, revision, available, can_start, |_| true)
}

/// Restrict the initial and final carrying movements without hiding rows that
/// may be needed as intermediate connections. Named-car supply uses the final
/// predicate to retain the inbound carrier at the subsequent loading boundary.
pub(crate) fn earliest_available_between(
    input: &CheckInput<'_>,
    built_at: Tick,
    revision: u16,
    available: impl Fn(usize) -> bool,
    can_start: impl Fn(usize) -> bool,
    can_finish: impl Fn(usize) -> bool,
) -> Result<CheckedTrip, SearchFault> {
    let release = input.release;
    let mut trip = TripPlan {
        car: release.car,
        shipment: release.shipment,
        legs: Vec::new(),
        planned_delivery: built_at,
        built_at,
        plan: input.plan,
        revision,
        promise: release.promise,
    };
    let local_receipt = input.local.and_then(|local| {
        trip.planned_delivery = local.delivered;
        check_itinerary(&trip, input, &[]).ok()
    });

    let mut orders: BTreeMap<BoardingKey, usize> = BTreeMap::new();
    for (index, order) in input.ready_orders.iter().enumerate() {
        if order.car == release.car
            && order.ready_event.t == order.close_event.t
            && order.ready_event < order.close_event
        {
            let b = order.boarding;
            orders
                .entry((b.run, b.stop, b.block, order.close_event.t))
                .or_insert(index);
        }
    }
    // A carried occurrence keeps its entire old issuing identity.
    let carries: BTreeMap<_, _> = input
        .carried
        .iter()
        .enumerate()
        .map(|(i, c)| {
            (
                (
                    c.run,
                    c.issued_by.plan,
                    c.issued_by.version,
                    c.issued_by.digest,
                ),
                i,
            )
        })
        .collect();
    let mut nodes = Vec::with_capacity(input.movements.len());
    let mut unique = BTreeSet::new();
    for m in input.movements {
        let run = m.board.run();
        let key = (run, m.board.stop(), m.block, m.set_out.stop());
        let node = m.board.cutoff(m.block).and_then(|cutoff| {
            if run != m.set_out.run()
                || m.board.stop() >= m.set_out.stop()
                || m.arrival < m.board.departure()
                || m.arrival > m.set_out.departure()
                || m.plan.plan != run.plan
                || m.plan.version != run.version
            {
                return None;
            }
            let carry = if m.plan == input.plan {
                None
            } else {
                if m.plan.plan != input.plan.plan || m.plan.version >= input.plan.version {
                    return None;
                }
                Some(*carries.get(&(run, m.plan.plan, m.plan.version, m.plan.digest))?)
            };
            let order = orders.get(&(run, m.board.stop(), m.block, cutoff)).copied();
            Some(Node {
                key,
                carry,
                order,
                cutoff,
            })
        });
        if node.is_some() && !unique.insert(key) {
            return Err(SearchFault::AmbiguousMovement {
                run,
                stop: m.board.stop(),
                block: m.block,
            });
        }
        nodes.push(node.filter(|_| available(nodes.len())));
    }

    let mut outgoing = vec![Vec::new(); nodes.len()];
    for (i, t) in input.transfers.iter().enumerate() {
        if nodes.get(t.inbound).is_some_and(Option::is_some)
            && nodes.get(t.outbound).is_some_and(Option::is_some)
        {
            outgoing[t.inbound].push(i);
        }
    }
    for row in &mut outgoing {
        row.sort_by_key(|&i| {
            let t = input.transfers[i];
            (
                nodes[t.outbound].as_ref().unwrap().key,
                t.handoff
                    .map(|h| (h.interchange, h.from, h.to, h.eligible_at)),
                t.standard,
            )
        });
    }

    let mut origin_gap = None;
    let mut starts: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            (input.movements[i].from == release.origin && can_start(i))
                .then(|| n.as_ref().map(|n| (n.key, i)))
                .flatten()
        })
        .collect();
    starts.sort_unstable();
    let mut stack = Vec::new();
    for (_, i) in starts {
        let node = nodes[i].as_ref().unwrap();
        if may_board(
            input,
            i,
            node,
            CarReadiness::ReadyAt(release.ready.max(built_at)),
            None,
            &mut origin_gap,
        ) {
            stack.push(Entry {
                movement: i,
                transfer: None,
                parent: None,
            });
        }
    }
    stack.reverse();
    let mut seen = vec![None; nodes.len()];
    let mut best = None;
    let mut earliest = local_receipt.as_ref().map(|_| trip.planned_delivery);
    let mut count = 0;
    // Prefer the first stranded, actually reached yard in stable search order.
    // A failed alternative does not strand the car at a yard it can leave.
    let mut stranded = None;
    let mut first_reached = None;
    while let Some(entry) = stack.pop() {
        let i = entry.movement;
        if seen[i].is_some() {
            continue;
        }
        seen[i] = Some(entry);
        count += 1;
        let m = &input.movements[i];
        if m.to == release.destination && can_finish(i) {
            if earliest.is_none_or(|t| m.arrival < t) {
                best = Some(i);
                earliest = Some(m.arrival);
            }
            continue;
        }
        let end_of_leg = Gap::MissingConnection {
            yard: m.to,
            after: Some(m.board.run()),
        };
        first_reached.get_or_insert(end_of_leg);
        let mut next = Vec::new();
        let mut blocked = None;
        let mut has_connection = false;
        for &j in &outgoing[i] {
            let t = input.transfers[j];
            let out = &input.movements[t.outbound];
            if m.to != out.from {
                continue;
            }
            let (handoff_ok, eligible) = match t.handoff {
                None if m.carrier == out.carrier => (true, None),
                Some(h)
                    if m.carrier != out.carrier && h.from == m.carrier && h.to == out.carrier =>
                {
                    (true, Some(h.eligible_at))
                }
                _ => (false, None),
            };
            let readiness = CarReadiness::Transfer {
                arrival: m.arrival,
                standard: t.standard,
            };
            if !may_board(
                input,
                t.outbound,
                nodes[t.outbound].as_ref().unwrap(),
                readiness,
                eligible,
                &mut blocked,
            ) {
                continue;
            }
            if !handoff_ok {
                // The transfer would meet the cutoff if the carrier supplied evidence.
                if !matches!(blocked, Some(Gap::MissingHandoff { .. })) {
                    blocked = Some(Gap::MissingHandoff {
                        inbound: m.board.run(),
                        outbound: out.board.run(),
                    });
                }
                continue;
            }
            has_connection = true;
            if seen[t.outbound].is_none() {
                next.push(Entry {
                    movement: t.outbound,
                    transfer: Some(j),
                    parent: Some(i),
                });
            }
        }
        if !has_connection {
            stranded.get_or_insert(blocked.unwrap_or(end_of_leg));
        }
        stack.extend(next.into_iter().rev());
    }

    let Some(mut index) = best else {
        return local_receipt
            .map(|receipt| CheckedTrip {
                trip,
                witnesses: vec![],
                receipt,
            })
            .ok_or(SearchFault::NoItinerary {
                // A reachable cycle can have no dead-end node. Anchor
                // its failure to the reached component.
                first_gap: stranded.or(first_reached).or(origin_gap).unwrap_or(
                    Gap::MissingConnection {
                        yard: release.origin,
                        after: None,
                    },
                ),
                reachable_movements: count,
            });
    };
    let mut witnesses = Vec::new();
    let mut handoff: Option<InterchangeId> = None;
    loop {
        let entry = seen[index].unwrap();
        let node = nodes[index].as_ref().unwrap();
        let m = &input.movements[index];
        trip.legs.push(TripLeg {
            yard: m.from,
            run: m.board.run(),
            block: m.block,
            service: m.board.run().service,
            run_day: m.board.run_day(),
            board_at_stop: m.board.stop(),
            cutoff: node.cutoff,
            planned_depart: m.board.departure(),
            planned_arrive: m.arrival,
            handoff,
        });
        witnesses.push(LegWitness {
            movement: index,
            transfer: entry.transfer,
            carry: node.carry,
            same_tick: node.order,
        });
        handoff = entry
            .transfer
            .and_then(|i| input.transfers[i].handoff.map(|h| h.interchange));
        match entry.parent {
            Some(parent) => index = parent,
            None => break,
        }
    }
    trip.legs.reverse();
    witnesses.reverse();
    trip.planned_delivery = earliest.unwrap();
    let receipt = check_itinerary(&trip, input, &witnesses).map_err(SearchFault::Checker)?;
    Ok(CheckedTrip {
        trip,
        witnesses,
        receipt,
    })
}

fn may_board(
    input: &CheckInput<'_>,
    i: usize,
    node: &Node,
    readiness: CarReadiness,
    handoff: Option<Tick>,
    gap: &mut Option<Gap>,
) -> bool {
    let m = &input.movements[i];
    let boarding = Boarding {
        run: m.board.run(),
        stop: m.board.stop(),
        block: m.block,
    };
    let order = node.order.map(|i| input.ready_orders[i]);
    match check_connection(
        &m.board,
        boarding,
        input.release.car,
        node.cutoff,
        readiness,
        handoff,
        order,
    ) {
        Ok(_) => true,
        Err(ConnectionFault::Missed { .. } | ConnectionFault::UnprovenOrder) => {
            // Of the failed departures here, retain the most recent cutoff,
            // or a timely transfer lacking a handoff if one exists.
            if gap.is_none()
                || matches!(gap, Some(Gap::MissedBoarding { cutoff, .. }) if *cutoff < node.cutoff)
            {
                *gap = Some(Gap::MissedBoarding {
                    run: boarding.run,
                    stop: boarding.stop,
                    block: boarding.block,
                    cutoff: node.cutoff,
                });
            }
            false
        }
        Err(_) => false,
    }
}

#[derive(Debug, Clone)]
pub struct DatedTrip {
    pub trip: CheckedTrip,
    pub receipt: frr_plan::check::dated::DatedReceipt,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DatedSearchFault {
    Schedule(frr_plan::check::dated::ScheduleFault),
    Graph(frr_plan::check::dated::GraphFault),
    Search(SearchFault),
}

/// Build the dated input from the issuing body, then search and recertify
/// against the exact same occurrences. Callers supply no synthetic cutoff
/// or departure to this entry point.
pub fn earliest_dated_itinerary(
    body: &frr_plan::schema::OperatingPlanBody,
    horizon: frr_core::time::TickInterval,
    pin: &frr_plan::check::dated::CalendarPin<'_>,
    input: &frr_plan::check::dated::DatedInput<'_>,
    built_at: Tick,
    revision: u16,
) -> Result<DatedTrip, DatedSearchFault> {
    use frr_plan::check::{self, dated::DatedGraph};
    let runs = check::expand_runs(body, horizon, pin).map_err(DatedSearchFault::Schedule)?;
    let graph = DatedGraph::build(&runs, input).map_err(DatedSearchFault::Graph)?;
    let trip =
        earliest_itinerary(&graph.input(), built_at, revision).map_err(DatedSearchFault::Search)?;
    let receipt = check::check_itinerary(&trip.trip, &graph, &trip.witnesses)
        .map_err(|e| DatedSearchFault::Search(SearchFault::Checker(e)))?;
    Ok(DatedTrip { trip, receipt })
}

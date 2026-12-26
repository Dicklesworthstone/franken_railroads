//! Independent itinerary predicate over a frozen, car-specific input cut (§16.7).
//! Each proposed leg selects rows by index; a mismatched row is a refusal.
//! The walk performs bounded work per leg plus the dated stop's pickup lookup.

use super::connections::{
    Boarding, CarReadiness, ConnectionFault, DatedStop, SameTickOrder, check_connection,
};
use crate::schema::{PlanVersionRef, ServicePromiseId, TripPlan};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{BlockId, EntityKey, InterchangeId, RailroadId, ShipmentId, YardId},
    quantity::DurationMs,
    service::ServiceRun,
    time::Tick,
};

#[derive(Debug, Clone, Copy)]
pub struct ReleasedCar {
    pub car: EntityKey,
    pub shipment: ShipmentId,
    pub origin: YardId,
    pub destination: YardId,
    pub ready: Tick,
    pub promise: ServicePromiseId,
}

/// Eligible operating-leg row for the released car. The boarding and set-out
/// stops come from the dated timetable. Arrival comes from the operating
/// projection, so a set-out may precede the stop's departure.
#[derive(Debug, Clone)]
pub struct CarryingLeg {
    pub plan: PlanVersionRef,
    pub board: DatedStop,
    pub set_out: DatedStop,
    pub from: YardId,
    pub to: YardId,
    pub carrier: RailroadId,
    pub block: BlockId,
    pub arrival: Tick,
}

#[derive(Debug, Clone, Copy)]
pub struct Handoff {
    pub interchange: InterchangeId,
    pub from: RailroadId,
    pub to: RailroadId,
    pub eligible_at: Tick,
}

/// Connection and handoff evidence scoped to the exact pair of carrying rows.
#[derive(Debug, Clone, Copy)]
pub struct Transfer {
    pub inbound: usize,
    pub outbound: usize,
    pub standard: DurationMs,
    pub handoff: Option<Handoff>,
}

#[derive(Debug, Clone, Copy)]
pub struct LocalCompletion {
    pub service: ServiceRun,
    pub from: YardId,
    pub to: YardId,
    pub window: (Tick, Tick),
    pub pickup: Tick,
    pub delivered: Tick,
}

#[derive(Debug, Clone, Copy)]
pub struct CarryDisposition {
    pub run: ServiceRun,
    pub issued_by: PlanVersionRef,
}

pub struct CheckInput<'a> {
    pub cut: EvidenceCutId,
    pub plan: PlanVersionRef,
    pub release: ReleasedCar,
    /// Frozen inputs selected for this release and cut by the caller.
    pub movements: &'a [CarryingLeg],
    pub transfers: &'a [Transfer],
    pub carried: &'a [CarryDisposition],
    pub ready_orders: &'a [SameTickOrder],
    pub local: Option<LocalCompletion>,
}

#[derive(Debug, Clone, Copy)]
pub struct LegWitness {
    pub movement: usize,
    pub transfer: Option<usize>,
    pub carry: Option<usize>,
    pub same_tick: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegFault {
    MissingMovement,
    WrongOccurrence,
    WrongStop,
    WrongBlock,
    WrongYard,
    WrongTimes,
    WrongVersion,
    MissingTransfer,
    WrongTransfer,
    InvalidHandoff,
    InvalidOrder,
    Boarding(ConnectionFault),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItineraryFault {
    WrongRelease,
    WrongPlan,
    WitnessCount,
    NoLocalService,
    InvalidLocalService,
    Leg { index: usize, cause: LegFault },
    WrongDestination,
    WrongDelivery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItineraryReceipt {
    /// Unchanged v1 identity of the proposed TripPlan.
    pub itinerary: Digest,
    /// Identity of the accepted proposal and resolved path, independent of the
    /// order of evidence rows. The evidence cut remains separately identified.
    pub checked_path: Digest,
    pub input: EvidenceCutId,
    pub issued_by: PlanVersionRef,
}

pub fn check_itinerary(
    trip: &TripPlan,
    input: &CheckInput<'_>,
    witnesses: &[LegWitness],
) -> Result<ItineraryReceipt, ItineraryFault> {
    let release = input.release;
    if trip.car != release.car
        || trip.shipment != release.shipment
        || trip.promise != release.promise
    {
        return Err(ItineraryFault::WrongRelease);
    }
    if trip.plan != input.plan {
        return Err(ItineraryFault::WrongPlan);
    }
    if trip.legs.len() != witnesses.len() {
        return Err(ItineraryFault::WitnessCount);
    }
    // Record resolved values, never evidence-table indices. The proposal digest
    // already covers run, boarding stop, block, cutoff, departure and arrival.
    let mut path = b"frr-plan/checked-path/v1\0".to_vec();
    path.extend(release.origin.to_bytes());
    path.extend(release.destination.to_bytes());
    path.extend((trip.legs.len() as u64).to_be_bytes());
    let mut yard = release.origin;
    let mut ready = release.ready.max(trip.built_at);
    let mut last: Option<(usize, RailroadId, Option<InterchangeId>)> = None;
    if trip.legs.is_empty() {
        let local = input.local.ok_or(ItineraryFault::NoLocalService)?;
        if local.service.plan != trip.plan.plan
            || local.service.version != trip.plan.version
            || local.from != yard
            || local.pickup < ready
            || local.pickup < local.window.0
            || local.pickup >= local.window.1
            || local.delivered < local.pickup
            || local.delivered >= local.window.1
        {
            return Err(ItineraryFault::InvalidLocalService);
        }
        path.extend(local.service.to_bytes());
        path.extend(local.from.to_bytes());
        path.extend(local.to.to_bytes());
        path.extend(local.window.0.to_bytes());
        path.extend(local.window.1.to_bytes());
        path.extend(local.pickup.to_bytes());
        path.extend(local.delivered.to_bytes());
        yard = local.to;
        ready = local.delivered;
    }
    for (index, (leg, w)) in trip.legs.iter().zip(witnesses).enumerate() {
        let fault = |cause| ItineraryFault::Leg { index, cause };
        let movement = input
            .movements
            .get(w.movement)
            .ok_or_else(|| fault(LegFault::MissingMovement))?;
        if leg.run != movement.board.run()
            || leg.run != movement.set_out.run()
            || leg.service != leg.run.service
            || leg.run_day != movement.board.run_day()
            || leg.run_day != movement.set_out.run_day()
        {
            return Err(fault(LegFault::WrongOccurrence));
        }
        if movement.plan.plan != leg.run.plan || movement.plan.version != leg.run.version {
            return Err(fault(LegFault::WrongVersion));
        }
        match w.carry {
            None if movement.plan == trip.plan => {}
            Some(i)
                if input
                    .carried
                    .get(i)
                    .is_some_and(|c| c.run == leg.run && c.issued_by == movement.plan)
                    && movement.plan.plan == trip.plan.plan
                    && movement.plan.version < trip.plan.version => {}
            _ => return Err(fault(LegFault::WrongVersion)),
        }
        if leg.board_at_stop != movement.board.stop()
            || leg.board_at_stop >= movement.set_out.stop()
        {
            return Err(fault(LegFault::WrongStop));
        }
        if leg.block != movement.block {
            return Err(fault(LegFault::WrongBlock));
        }
        if yard != leg.yard || yard != movement.from {
            return Err(fault(LegFault::WrongYard));
        }
        if leg.planned_depart != movement.board.departure()
            || leg.planned_arrive != movement.arrival
            || movement.arrival < leg.planned_depart
            || movement.arrival > movement.set_out.departure()
        {
            return Err(fault(LegFault::WrongTimes));
        }
        let (readiness, handoff_ready) = match (last, w.transfer) {
            (None, None) => (CarReadiness::ReadyAt(ready), None),
            (Some((prev, carrier, interchange)), Some(i)) => {
                let transfer = input
                    .transfers
                    .get(i)
                    .ok_or_else(|| fault(LegFault::MissingTransfer))?;
                if transfer.inbound != prev || transfer.outbound != w.movement {
                    return Err(fault(LegFault::WrongTransfer));
                }
                let handoff = match (transfer.handoff, interchange) {
                    (None, None) if carrier == movement.carrier => None,
                    (Some(h), Some(id))
                        if carrier != movement.carrier
                            && h.interchange == id
                            && h.from == carrier
                            && h.to == movement.carrier =>
                    {
                        Some(h.eligible_at)
                    }
                    _ => return Err(fault(LegFault::InvalidHandoff)),
                };
                (
                    CarReadiness::Transfer {
                        arrival: ready,
                        standard: transfer.standard,
                    },
                    handoff,
                )
            }
            _ => return Err(fault(LegFault::MissingTransfer)),
        };
        let order = w
            .same_tick
            .map(|i| {
                input
                    .ready_orders
                    .get(i)
                    .copied()
                    .ok_or_else(|| fault(LegFault::InvalidOrder))
            })
            .transpose()?;
        let boarding = Boarding {
            run: leg.run,
            stop: leg.board_at_stop,
            block: leg.block,
        };
        check_connection(
            &movement.board,
            boarding,
            trip.car,
            leg.cutoff,
            readiness,
            handoff_ready,
            order,
        )
        .map_err(|err| fault(LegFault::Boarding(err)))?;
        path.extend(movement.from.to_bytes());
        path.extend(movement.to.to_bytes());
        path.extend(movement.set_out.stop().to_be_bytes());
        path.extend(movement.set_out.departure().to_bytes());
        path.extend(movement.carrier.to_bytes());
        path.extend(movement.plan.plan.to_bytes());
        path.extend(movement.plan.version.to_be_bytes());
        path.extend(movement.plan.digest.to_bytes());
        yard = movement.to;
        ready = movement.arrival;
        last = Some((w.movement, movement.carrier, leg.handoff));
    }
    // A dangling handoff cannot stand for delivery at the destination.
    if last.is_some_and(|(_, _, handoff)| handoff.is_some()) {
        return Err(ItineraryFault::Leg {
            index: trip.legs.len() - 1,
            cause: LegFault::InvalidHandoff,
        });
    }
    if yard != release.destination {
        return Err(ItineraryFault::WrongDestination);
    }
    if ready != trip.planned_delivery {
        return Err(ItineraryFault::WrongDelivery);
    }
    let itinerary = trip.digest();
    path.extend(itinerary.to_bytes());
    Ok(ItineraryReceipt {
        itinerary,
        checked_path: Digest::hash(&path),
        input: input.cut,
        issued_by: trip.plan,
    })
}

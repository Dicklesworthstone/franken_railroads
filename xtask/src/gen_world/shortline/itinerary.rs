//! One checked through movement per released car. Each destination is
//! the real stop on the local, before its continuing interchange leg.
use super::{commerce::Booking, supply::Supply};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::EntityKey,
    time::{CivilDate, Tick},
};
use frr_gen::generated::{GeneratedTables, shortline::ShortlineSetup};
use frr_plan::{
    check::{
        connections::{DatedStop, PickupStop, bind_dated_pickups},
        itinerary::{CarryingLeg, CheckInput},
    },
    schema::{PlanVersionRef, ServicePromiseId},
};
use frr_plan_solve::itinerary::{CheckedTrip, Gap, SearchFault, earliest_itinerary};
use std::collections::BTreeMap;

fn stops(t: &GeneratedTables, s: &ShortlineSetup) -> Result<Vec<DatedStop>, String> {
    // These are already dated movements. On the fall transition a local
    // departure label can decrease between two consecutive stops.
    let mut schedule: Vec<_> = t
        .services
        .iter()
        .map(|r| PickupStop {
            departure: r.value.window.start,
            pickups: Vec::new(),
            cutoffs: Vec::new(),
        })
        .collect();
    if schedule.len() != s.local.spurs.len() + 1 {
        return Err("missing intermediate Shortline stop".into());
    }
    for b in &s.blocks {
        let block = b.assemble.block;
        let cutoff = b.assemble.cutoff().ok_or("missing departure cutoff")?;
        schedule[0].pickups.push(block);
        schedule[0].cutoffs.push((block, cutoff));
    }
    let origin = CivilDate::from_unix_day(0).map_err(|e| e.to_string())?;
    bind_dated_pickups(
        s.lead.service,
        &schedule,
        origin,
        s.epoch,
        &s.calendar.rules,
        &s.calendar.operating,
    )
    .map_err(|e| format!("invalid dated Shortline pickups: {e:?}"))
}

pub(super) struct Trips {
    pub plans: BTreeMap<EntityKey, CheckedTrip>,
    pub missed: BTreeMap<EntityKey, Gap>,
}

/// Preserve the exact reason for an unreachable appointment. A car with
/// a missed pickup cannot appear on the executable manifest.
pub(super) fn plan(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    orders: &[Booking],
    supply: &Supply,
    resources: Digest,
    as_of: Tick,
) -> Result<Trips, String> {
    let stops = stops(t, s)?;
    let plan = PlanVersionRef {
        plan: s.lead.service.plan,
        version: s.lead.service.version,
        digest: Digest::hash(
            &serde_json::to_vec(&(
                "frr.gen.shortline.trip-plan/v1",
                resources,
                &t.schedules,
                &t.services,
            ))
            .map_err(|e| e.to_string())?,
        ),
    };
    let mut plans = BTreeMap::new();
    let mut missed = BTreeMap::new();
    for booking in orders {
        let loaded = supply
            .loaded
            .get(&booking.car)
            .ok_or("missing loaded car")?;
        if loaded.released_ms() > as_of || loaded.shipment() != booking.record.order.shipment {
            return Err("trip lacks prior shipping instructions".into());
        }
        let release = loaded.released(ServicePromiseId(booking.request.id));
        let index = t
            .services
            .iter()
            .position(|row| row.value.destination == booking.site)
            .ok_or("no service to consignee")?;
        let through = t
            .services
            .get(..=index)
            .ok_or("wrong Shortline service index")?;
        let block = s
            .blocks
            .iter()
            .find(|b| b.cars.contains(&release.car))
            .ok_or("car not included in a dated block")?;
        let arrive = t.services[index].value.window.end;
        if through[0].value.origin != s.lead.start.target
            || through
                .windows(2)
                .any(|w| w[0].value.destination != w[1].value.origin)
            || through.iter().any(|row| row.value.train != s.lead.train)
            || arrive >= booking.due
            || booking.record.quote.carrier
                != t.legs.first().ok_or("no carrier")?.spec().operating_carrier
        {
            return Err("through operating path disagrees with shipment".into());
        }
        let movement = CarryingLeg {
            plan,
            board: stops[0].clone(),
            set_out: stops.get(index + 1).ok_or("no dated set-out")?.clone(),
            from: s.yard().spec.id,
            to: release.destination,
            carrier: booking.record.quote.carrier,
            block: block.assemble.block,
            arrival: arrive,
        };
        let input = CheckInput {
            cut: EvidenceCutId::from_digest(resources),
            plan,
            release,
            movements: std::slice::from_ref(&movement),
            transfers: &[],
            carried: &[],
            ready_orders: &[],
            local: None,
        };
        match earliest_itinerary(&input, as_of, 1) {
            Ok(trip) => {
                if trip.receipt.itinerary != trip.trip.digest()
                    || trip.trip.legs.len() != 1
                    || trip.trip.planned_delivery != arrive
                    || plans.insert(release.car, trip).is_some()
                {
                    return Err("duplicate or invalid checked Shortline itinerary".into());
                }
            }
            Err(SearchFault::NoItinerary {
                first_gap: gap @ Gap::MissedBoarding { .. },
                ..
            }) => {
                missed.insert(release.car, gap);
            }
            Err(e) => return Err(format!("Shortline itinerary: {e:?}")),
        }
    }
    if plans.len() + missed.len() != orders.len() {
        return Err("incomplete Shortline itinerary accounting".into());
    }
    Ok(Trips { plans, missed })
}

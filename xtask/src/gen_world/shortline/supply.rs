//! Resolve the customers' acknowledged appointments against a single
//! exchangeable pool. Check the resulting loaded roster against the real
//! carry-in cut instead of letting the planner rename an assigned car.
use super::commerce::Booking;
use frr_core::{
    Digest,
    key::{EntityKey, EventKey, Phase},
    time::Tick,
};
use frr_econ::shipment::instructions::{
    AssignedCar, InstructionBook, LoadedCar, LoadingEvidence, ShippingInstructions,
};
use frr_gen::generated::{GeneratedTables, shortline::ShortlineSetup};
use frr_plan::check::consist_load::{CarSize, Load, check_loads};
use frr_plan_solve::empty::{
    EmptyDistributionPolicy, EmptyInput, EmptyYard,
    loading::{self, LoadingJob, LoadingSite},
    orders::{CarOrderDemand, SiteYard, bind_orders},
    roster::InitialEmptyCar,
};
use std::{collections::BTreeMap, num::NonZeroU64};

pub(super) struct Supply {
    pub loaded: BTreeMap<EntityKey, LoadedCar>,
    pub consist: Load,
}

fn instruct(b: &Booking, job: LoadingJob, binding: Digest) -> Result<LoadedCar, String> {
    let order = b.record.order;
    let car = job.car;
    if job.order != order
        || job.car != b.car
        || job.ready >= Tick::ZERO
        || job.planned != b.request.window.start
        || b.request.window != order.window()
        || b.accepted.offer != b.request.quote
        || b.accepted.shipper != b.record.quote.rfq.shipper
        || b.accepted.cars_committed != b.request.count
        || b.record.ack.committed_by.t < b.accepted.accepted_ms
    {
        return Err("loaded car or order differs from Shortline booking".into());
    }
    let mut instructions = InstructionBook::new(
        b.record,
        &[AssignedCar {
            car,
            planned_supply_ms: job.planned,
        }],
    )
    .map_err(|e| format!("Shortline assignment: {e:?}"))?;
    let source = Digest::hash(
        &serde_json::to_vec(&(
            "frr.gen.shortline.loading/v1",
            binding,
            order,
            car,
            job.spot,
            job.planned,
            job.available,
            job.start,
            job.placed,
            job.ready,
            b.kg,
        ))
        .map_err(|e| e.to_string())?,
    );
    let recorded_by = EventKey {
        t: job.ready,
        phase: Phase::Yard,
        oseq: 2,
        ..b.record.ack.committed_by
    };
    let event = EventKey {
        phase: Phase::Decision,
        oseq: 3,
        ..recorded_by
    };
    let facts = LoadingEvidence {
        shipment: order.shipment,
        order: order.id.0,
        car,
        site: order.site,
        origin: b.request.lane.origin,
        placed_ms: job.placed,
        completed_ms: job.ready,
        load_kg: b.kg,
        recorded_by,
        source,
    };
    let requested = ShippingInstructions {
        shipment: order.shipment,
        order: order.id.0,
        car,
        destination: b.request.lane.destination,
        payer: b.accepted.shipper,
        load_kg: b.kg,
    };
    instructions
        .instruct(b.accepted.shipper, requested, facts, event, event.t)
        .map_err(|e| format!("Shortline loading: {e:?}"))
}

pub(super) fn allocate(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    orders: &[Booking],
) -> Result<Supply, String> {
    let terms = &s.intake;
    let yard = s.yard().spec.id;
    let count = u32::try_from(orders.len()).map_err(|_| "too many Shortline orders")?;
    let epoch = terms.slot(0, count).map_err(|e| e.to_string())?.end;
    let policy = EmptyDistributionPolicy {
        horizon_buckets: count,
        bucket_ms: NonZeroU64::new(u64::from(terms.slot_ms)),
    };
    let mut sites = Vec::new();
    let mut loads = Vec::new();
    let mut demand = Vec::new();
    for booking in orders {
        let site = booking.record.order.site;
        sites.push(SiteYard { site, yard });
        loads.push(LoadingSite {
            site,
            spots: 1,
            spot_ms: u64::from(terms.spot_ms),
            load_ms: u64::from(terms.load_ms),
        });
        demand.push(CarOrderDemand {
            order: booking.record.order,
            // DESIGN the forgone linehaul, not an earned ledger item.
            unfilled_penalty: booking.record.quote.per_car_cents,
        });
    }
    let bound = bind_orders(&demand, &sites, terms.car_type, epoch, &policy)
        .map_err(|e| format!("Shortline order binding: {e:?}"))?;
    let cars = t
        .vehicles
        .iter()
        .filter(|r| !r.value.locomotive)
        .map(|v| InitialEmptyCar { car: v.key, yard })
        .collect::<Vec<_>>();
    let pool = EmptyInput {
        pool: u64::from(terms.car_type),
        currency: s.currency,
        yards: vec![EmptyYard {
            yard,
            initial_cars: count,
            storage_capacity: terms.max_cars,
            holding_cost: 0,
        }],
        moves: vec![],
        orders: vec![],
    };
    let allocation = bound
        .allocate(&pool, &cars)
        .map_err(|e| format!("Shortline flow: {e:?}"))?;
    let jobs = loading::execute(&bound, &allocation, &loads, &[])
        .map_err(|e| format!("Shortline loading queue: {e:?}"))?;
    if jobs.len() != orders.len()
        || allocation.plan().costs.shortfall != 0
        || bound.outside_penalty() != 0
    {
        return Err("Shortline loaded roster has a shortfall".into());
    }
    let mut loaded = BTreeMap::new();
    let mut sizes = BTreeMap::new();
    for job in jobs {
        let b = orders
            .iter()
            .find(|b| b.record.order.id == job.order.id)
            .ok_or("orphan Shortline loading action")?;
        let release = instruct(b, job, bound.binding_digest())?;
        let car = release.car();
        let vehicle = t
            .vehicles
            .iter()
            .find(|v| v.key == car && !v.value.locomotive)
            .ok_or("missing Shortline vehicle")?;
        if vehicle.value.initial_resource != s.lead.resource
            || !s.lead.consist.contains(&car)
            || loaded.insert(car, release).is_some()
        {
            return Err("car missing from inbound cut or allocated twice".into());
        }
        // Each released car has its own gross weight even within one empty pool.
        sizes.insert(
            car.raw(),
            CarSize {
                length_mm: NonZeroU64::new(vehicle.value.length_mm).ok_or("zero car length")?,
                gross_kg: s
                    .local
                    .switching
                    .tare_kg
                    .checked_add(release.load_kg())
                    .and_then(NonZeroU64::new)
                    .ok_or("invalid released mass")?,
            },
        );
    }
    let slot = s.lead.train.raw();
    let capacity = Load {
        cars: terms.max_cars,
        length_mm: terms.max_consist_mm,
        gross_kg: terms.max_consist_kg,
    };
    let used = check_loads(
        &BTreeMap::from([(slot, capacity)]),
        &sizes,
        loaded.keys().map(|key| (key.raw(), slot, 1)),
    )
    .map_err(|e| format!("Shortline consist limit: {e:?}"))?;
    let consist = used[&slot];
    if consist.cars != count
        || s.blocks.iter().map(|b| b.length_mm).sum::<u64>() != consist.length_mm
    {
        return Err("loaded roster disagrees with the classified blocks".into());
    }
    Ok(Supply { loaded, consist })
}

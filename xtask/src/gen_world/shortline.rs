//! Score the synthetic Shortline inputs before gen-world can report a built card.
//! These consumers live outside the parser-free generator's dependency closure.
mod commerce;
mod desk;
mod duty;
mod itinerary;
mod local;
mod maintenance;
mod qualification;
mod routes;
pub(crate) use routes::line_speed;
mod supply;
mod treasury;
use frr_gen::generated::shortline::local::Approach;
#[cfg(test)]
mod tests;

use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    quantity::Mm,
    service::{AssignmentPurpose, TrackFormulation},
};
use frr_gen::{
    generated::{
        GeneratedTables, GeneratedWorld,
        shortline::{BlockWindow, ShortlineSetup},
    },
    world::{AnswerKey, Evaluator, Role},
};
use frr_plan::check::blocking_dated::{self, BlockingUsage, TrackLimits, TrackUse, YardLimits};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn blocking(
    t: &GeneratedTables,
    setup: &ShortlineSetup,
    blocks: &[BlockWindow],
) -> Result<BlockingUsage, String> {
    let [train] = t.schedules.as_slice() else {
        return Err("expected one local for dated assignments".into());
    };
    let mut limits = YardLimits::default();
    for track in setup
        .yard()
        .spec
        .bowl
        .iter()
        .chain(&setup.yard().spec.departure)
    {
        let limit = TrackLimits {
            clear_length: Mm::new(track.clear_mm),
            access: track.access.iter().copied().collect(),
            co_storage: BTreeSet::new(),
        };
        if limits.tracks.insert(track.id, limit).is_some() {
            return Err("duplicate Shortline track".into());
        }
    }
    let mut uses = Vec::new();
    let mut cars = BTreeSet::new();
    for block in blocks {
        let length = block
            .cars
            .iter()
            .try_fold(0u64, |sum, &key| {
                let vehicle = t
                    .vehicles
                    .iter()
                    .find(|v| v.key == key && !v.value.locomotive)?;
                cars.insert(key).then_some(())?;
                sum.checked_add(vehicle.value.length_mm)
            })
            .ok_or("unknown or repeated car in Shortline blocks")?;
        let (classify, assemble) = (&block.classify, &block.assemble);
        if length == 0
            || length != block.length_mm
            || classify.purpose != AssignmentPurpose::Classify
            || assemble.purpose != AssignmentPurpose::Assemble
            || classify.block != assemble.block
            || classify.to() > assemble.from()
            || assemble.to() > train.value.ready
            || limits
                .block_lengths
                .insert(classify.block, Mm::new(length))
                .is_some()
        {
            return Err("invalid dated Shortline block".into());
        }
        for row in [classify, assemble] {
            if row.cutoff().is_none() || row.lead != setup.lead.lead {
                return Err("missing block cutoff or foreign lead".into());
            }
            uses.push(TrackUse {
                assignment: row.clone(),
                enter: row.access,
                work: None,
            });
        }
    }
    if cars.is_empty()
        || cars.len() != t.orders.len()
        || t.orders.iter().any(|o| !cars.contains(&o.value.car))
    {
        return Err("Shortline blocks do not cover the car orders".into());
    }
    blocking_dated::check(&limits, &uses, TrackFormulation::Dated)
        .map_err(|e| format!("Shortline dated track check: {e:?}"))
}

fn visit<R>(
    store: &Evaluator,
    world: &GeneratedWorld,
    inspect: impl FnOnce(&GeneratedTables, &ShortlineSetup, &AnswerKey<'_>) -> Result<R, String>,
) -> Result<R, String> {
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Heuristic,
            registry_head: Digest::hash(b"frr.gen.shortline-operating-check/v1"),
        },
        Role::Scorer,
    );
    let answer = store
        .open(&scorer, &world.sealed)
        .map_err(|_| "no evaluator access to generated local")?;
    let tables = answer
        .generated
        .ok_or("missing generated Shortline tables")?;
    let setup = tables
        .shortline_setup(answer.operating)
        .map_err(|e| e.to_string())?;
    if world.report.table_digests.get("resources") != Some(&answer.operating.resources)
        || setup.yard_digest != world.report.yard_digest
    {
        return Err("Shortline report differs from sealed inputs".into());
    }
    let railroad = tables
        .legs
        .first()
        .ok_or("missing operating railroad")?
        .spec()
        .operating_carrier;
    let first = setup
        .intake
        .slot(0, tables.orders.len() as u32)
        .map_err(|e| e.to_string())?
        .start;
    let firm = tables
        .firms
        .iter()
        .find(|row| row.value.kind == "shortline")
        .ok_or("missing Shortline firm")?
        .value
        .id;
    for at in [first, setup.lead.start.t, setup.local.trial_depart] {
        if answer
            .carriers
            .resolve(railroad, at)
            .is_none_or(|r| r.firm != firm)
        {
            return Err("unbound Shortline carrier at booking or operation".into());
        }
    }
    inspect(tables, setup, &answer)
}

/// Use the same validated operating cut as the generated route checks.
/// The physics compiler never needs the evaluator's answer key.
pub(crate) fn timing_inputs<R>(
    store: &Evaluator,
    world: &GeneratedWorld,
    compile: impl FnOnce(&GeneratedTables, &ShortlineSetup) -> Result<R, String>,
) -> Result<R, String> {
    visit(store, world, |tables, setup, _| compile(tables, setup))
}

/// Only structural counts leave this scorer. Employee history, delayed
/// departure, private reserves and rate-card choices stay in the evaluator.
pub(super) fn check(store: &Evaluator, world: &GeneratedWorld) -> Result<Value, String> {
    visit(store, world, |tables, setup, answer| {
        let resources = answer.operating.resources;
        let occupation = blocking(tables, setup, &setup.blocks)?;
        let manifest=desk::Manifest::plan(tables,setup,resources)?;
        let opening = setup.classified(tables).map_err(|e| e.to_string())?;
        let service = manifest.operate(setup,answer,opening.clone())?;
        let (billed,statement)=manifest.close(setup,answer,&service)?;
        let mut control = opening;
        let request = control
            .c4_request(Approach::LongRunaround)
            .map_err(|e| format!("C4 qualification request: {e:?}"))?;
        let work = control
            .execute(&request)
            .map_err(|e| format!("C4 qualification: {e:?}"))?;
        let labour = local::switching(&manifest.crew, setup, &work, work.returned.t)?;
        if labour.moves != work.work.moves
            || !labour.pricing.pending.is_empty()
            || !labour.pricing.charges.iter().any(|row| {
                row.kind == "activity:switching"
                    && row.quantity_ms == labour.tour_ms
                    && row.cents > 0
            })
        {
            return Err("missing C4 switching charge".into());
        }
        control
            .released_pickup(&work, work.returned.t)
            .map_err(|e| format!("C4 pickup: {e:?}"))?;
        Ok(json!({
            "customers": tables.network.customers.len(),
            "priced_orders": manifest.bookings.len(),
            "loaded_cars": manifest.supply.consist.cars,
            "checked_trips": manifest.trips.plans.len(),
            "admitted_routes": manifest.routes.len(),
            "witnessed_spots": service.deliveries.trips.len(),
            "released_pulls": service.exchange.pickup.actions.len(),
            "confirmed_receipts":usize::from(service.yard.yard().custody_due(service.exchange.car, service.exchange.lineage).is_some()),
            "billed_deliveries":billed,
            "management_closes":statement.periods.len(),
            "blocks": setup.blocks.len(),
            "assigned_tracks": occupation.peak_length.len(),
            "declared_histories": manifest.crew.openings.len(),
            "assigned_engines": manifest.dispatch.power.units.len(),
            "maintained_tracks": service.maintained.len(),
        }))
    }).map_err(|_| "Shortline operating checks failed".to_owned())
}

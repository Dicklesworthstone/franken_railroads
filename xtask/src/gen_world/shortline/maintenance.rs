//! The first service crosses scheduled work on the road beyond the yard lead.
//! Bind the train that actually left classification and replay its grant,
//! possession, head entries and tail clearances on one kernel clock.
use super::{GeneratedTables, ShortlineSetup, desk::Manifest};
use frr_core::{
    Digest,
    key::UnitId,
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    generated::shortline::{LOCAL_TRAFFIC, SPEED_MM_PER_S, local::Classified},
    movement::corridor::Passage,
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{
        DepartureConsist, MovementError, MovementReplay, MovementScript, OperatingAssignment,
        OperatingPlan, PossessionStage, ReplayGuards, ReplayOptions, RunStep, ScheduledPossession,
        TrackResource, TrainRun,
    },
};
use frr_net_schema::{
    FacilityId,
    rights::{EndpointPair, OperatingAction},
};
use frr_plan::power::PowerPlan;

#[cfg(test)]
mod tests;

fn formation(
    s: &ShortlineSetup,
    t: &GeneratedTables,
    yard: &Classified<'_>,
    plan: &Manifest,
) -> Result<(EntityRoster, DepartureConsist), String> {
    let mut cars = Vec::new();
    for block in &s.blocks {
        let track = yard
            .yard()
            .tracks
            .iter()
            .find(|tr| tr.track == block.classify.track)
            .ok_or("absent classification track")?;
        if !track.cars.iter().eq(block.cars.iter().rev())
            || track.used_mm != block.length_mm
            || yard.cut().t > block.assemble.from()
        {
            return Err("assembly missed its classified cut".into());
        }
        for &key in &track.cars {
            let v = t
                .vehicles
                .iter()
                .find(|v| v.key == key && !v.value.locomotive)
                .ok_or("unregistered freight car")?;
            let load = plan
                .supply
                .loaded
                .get(&key)
                .ok_or("car not released by the shipper")?;
            cars.push(Car {
                key,
                tare: Kg::new(s.local.switching.tare_kg),
                load: Kg::new(load.load_kg()),
                length: Mm::new(v.value.length_mm),
            });
        }
    }
    let engine = plan.dispatch.engine;
    if cars.len() != plan.supply.loaded.len()
        || engine.locomotive != s.local.road_engine
        || engine.length.get() != s.local.engine_mm
        || engine.mass == Kg::ZERO
    {
        return Err("road consist differs from the assigned fleet".into());
    }
    let train = s.lead.train;
    let departure = DepartureConsist {
        train,
        cars: cars.iter().map(|car| car.key).collect(),
        car_mass: Kg::new(plan.supply.consist.gross_kg),
        car_length: Mm::new(plan.supply.consist.length_mm),
        locomotive_mass: engine.mass,
        locomotive_length: engine.length,
        speed_mm_per_s: SPEED_MM_PER_S,
    };
    let roster = EntityRoster::new(
        cars,
        [Consist {
            train,
            cars: departure.cars.clone(),
        }],
        [],
    )
    .map_err(|e| format!("Shortline road formation: {e:?}"))?;
    Ok((roster, departure))
}

fn track(
    s: &ShortlineSetup,
    t: &GeneratedTables,
    step: &Passage,
    origin: bool,
) -> Result<TrackResource, String> {
    let index = t
        .network
        .links
        .iter()
        .position(|l| l.id == step.span.link().link)
        .ok_or("absent road link")?;
    let link = t.network.links[index];
    let unit = *s.recovery.units.get(index).ok_or("missing road unit")?;
    let resource = t.resources.get(index).ok_or("missing road resource")?;
    let infra = t
        .infra
        .rows
        .iter()
        .find(|r| r.key == resource.key)
        .ok_or("missing track limits")?;
    let span = Digest::hash(&step.span.canonical_bytes());
    let row = &resource.value;
    if row.span != span
        || infra.value.span != span
        || row.capacity != 1
        || infra.value.length_mm != link.length.get()
        || u64::from(infra.value.speed_mm_per_s) < SPEED_MM_PER_S
        || row.occupied_by != origin.then_some(s.lead.train)
        || origin != (resource.key == s.lead.resource)
        || s.tracks.iter().any(|r| r.value.unit == unit)
    {
        return Err("unavailable road resource or stale infrastructure".into());
    }
    if span == s.recovery.protected {
        let mut assets = t.assets.iter().filter(|a| a.value.resource == resource.key);
        let asset = assets.next().ok_or("missing work installation")?;
        let mut conditions = t.condition_ppm.iter().filter(|c| c.key == asset.key);
        if assets.next().is_some()
            || asset.value.length_mm != link.length.get()
            || conditions.next().is_none_or(|c| c.value > 1_000_000)
            || conditions.next().is_some()
        {
            return Err("ambiguous installation or missing inspection state".into());
        }
    }
    Ok(TrackResource {
        unit,
        span: step.span,
        from: link.from,
        to: link.to,
    })
}

struct Program {
    script: MovementScript,
    options: ReplayOptions,
    guards: ReplayGuards,
}

impl Program {
    fn bind(self) -> Result<MovementReplay, MovementError> {
        MovementReplay::with_guards(self.script, self.options, self.guards)
    }
}

fn prepare(
    s: &ShortlineSetup,
    t: &GeneratedTables,
    yard: &Classified<'_>,
    plan: &Manifest,
    input: Digest,
) -> Result<Program, String> {
    let r = &s.recovery;
    let proposed = r.original(t, s).map_err(|e| e.to_string())?;
    let admission = r.verify(t, s).map_err(|e| e.to_string())?;
    let first = &admission.passages[0];
    let last = admission.passages.last().ok_or("no first road service")?;
    let leg = t.legs.first().ok_or("missing first road permission")?;
    let duty = plan.dispatch.duty;
    let service = t.services.first().ok_or("missing first service")?;
    let serves = |site, anchor| {
        t.sites
            .iter()
            .any(|r| r.key == site && r.value.anchor == anchor)
    };
    if !serves(service.value.origin, first.from.to_bytes())
        || !serves(service.value.destination, last.to.to_bytes())
        || first.from != t.network.yard
        || !t.network.customers.contains(&last.to)
        || proposed > r.disrupted
        || r.disrupted >= r.departure
        || duty.train != s.lead.train
        || duty.carrier != s.assignment.carrier
        || duty.occupied.start != r.departure
        || last.clear > duty.occupied.end
        || plan
            .job
            .suffix
            .first()
            .is_none_or(|job| job.from != r.departure)
    {
        return Err("local, crew or engine did not take the revised schedule".into());
    }
    let (roster, departure) = formation(s, t, yard, plan)?;
    let mut resources = Vec::new();
    let mut steps = Vec::new();
    for (i, p) in admission.passages.iter().enumerate() {
        let resource = track(s, t, p, i == 0)?;
        steps.push(RunStep {
            unit: resource.unit,
            from: p.from,
            to: p.to,
            enter: p.enter,
            exit: p.exit,
            clear: p.clear,
        });
        resources.push(resource);
    }
    let possession = ScheduledPossession {
        id: r.intervention,
        units: vec![steps[1].unit],
        requested: r.requested,
        grant_at: r.requested.start,
        work_start: r.work.start,
        work_complete: r.work.end,
        release_at: r.requested.end,
    };
    let assignment = OperatingAssignment {
        train: duty.train,
        leg: leg.clone(),
        commercial_carrier: None,
        action: OperatingAction::Setout,
        traffic: LOCAL_TRAFFIC.to_owned(),
        leg_endpoints: Some(EndpointPair {
            origin: FacilityId::new(first.from.get()),
            destination: FacilityId::new(last.to.get()),
        }),
        shipment_endpoints: None,
    };
    // This replay ends at the first spot. The full duty remains allocated
    // through the partner receipt and securement in the enclosing manifest.
    let mut section = duty;
    section.to = last.to;
    section.occupied.end = last.clear;
    let power = PowerPlan {
        fleet: vec![plan.dispatch.engine],
        duties: vec![section],
        assignments: vec![plan.dispatch.power.clone()],
    };
    Ok(Program {
        script: MovementScript {
            input,
            epoch: s.epoch,
            resources,
            roster,
            runs: vec![TrainRun {
                train: duty.train,
                railroad: duty.carrier,
                steps,
            }],
        },
        options: ReplayOptions {
            possessions: vec![possession],
            departures: Some(vec![departure]),
            operating_plan: Some(OperatingPlan {
                assignments: vec![assignment],
            }),
            ..ReplayOptions::default()
        },
        guards: ReplayGuards {
            power: Some(power),
            ..ReplayGuards::default()
        },
    })
}

fn failed(error: MovementError) -> String {
    format!("Shortline road work: {error:?}")
}

pub(super) fn execute(
    s: &ShortlineSetup,
    t: &GeneratedTables,
    yard: &Classified<'_>,
    plan: &Manifest,
    input: Digest,
) -> Result<Vec<UnitId>, String> {
    use PossessionStage::*;
    let program = prepare(s, t, yard, plan, input)?;
    let requested = program.options.possessions[0].clone();
    let end = program
        .guards
        .power
        .as_ref()
        .ok_or("missing road assignment")?
        .duties[0];
    let mut replay = program.bind().map_err(failed)?;
    let prefix = replay
        .run_until(Tick::new(requested.release_at.get() - 1), u64::MAX)
        .map_err(failed)?;
    let unit = requested.units[0];
    if prefix.pending == 0 || replay.possession_holder(unit).map_err(failed)? != Some(requested.id)
    {
        return Err("work lost protection before release".into());
    }
    let report = replay.run(u64::MAX).map_err(failed)?;
    let stages = replay
        .possession_events()
        .map(|e| (e.possession, e.stage, e.committed_by.t));
    let expected = [
        (Proposed, requested.requested.start),
        (Granted, requested.grant_at),
        (WorkStarted, requested.work_start),
        (WorkCompleted, requested.work_complete),
        (Released, requested.release_at),
    ];
    let power = replay
        .power_state()
        .map_err(failed)?
        .ok_or("lost road engine")?;
    let [engine] = power.as_slice() else {
        return Err("unexpected power complement".into());
    };
    if !stages.eq(expected.map(|(stage, at)| (&requested, stage, at)))
        || replay.possession_holder(unit).map_err(failed)?.is_some()
        || report.pending != 0
        || report.cars != plan.supply.loaded.len()
        || report.frontier.map(|f| f.t) != Some(end.occupied.end)
        || engine.locomotive != s.local.road_engine
        || engine.at != end.to
        || engine.train.is_some()
        || engine.last_train != Some(end.train)
    {
        return Err("work or first service did not finish".into());
    }
    Ok(requested.units)
}

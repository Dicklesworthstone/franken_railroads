//! Actual destination setout, finite customer work, and reported empty stock.
//! A checked itinerary supplies the destination, while its physical final
//! arrival supplies the work. No timetable prediction can release an empty.
use super::*;
use crate::assign_car_orders::Inventory;
use frr_core::{
    key::{EventKey, ShipperSiteId, YardId},
    quantity::DurationMs,
    service::MechanicalDisposition,
};
use frr_econ::billing::Detention;
use frr_kernel::{
    movement::MovementReplay,
    unloading::{UnloadingJob, UnloadingReplay, UnloadingSite},
};
use frr_plan_solve::car_order::EmptyCar;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    sites: Vec<Site>,
    jobs: Vec<Job>,
    /// Equipment facts frozen no later than the loaded release. Unloading
    /// cannot establish type, site permission, or mechanical clearance, and
    /// an older completion must never erase a newer inventory assignment.
    #[serde(default)]
    inventory: Vec<Inventory>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    site: ShipperSiteId,
    yard: u32,
    spots: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    car: u64,
    site: ShipperSiteId,
    setout_ms: u64,
    spot_ms: u64,
    unload_ms: u64,
    #[serde(default)]
    report_lag_ms: u64,
}

struct Binding {
    demand: compare::Demand,
    site: ShipperSiteId,
    itinerary: Option<Digest>,
}

pub(super) struct Prepared {
    source: MovementReplay,
    sites: Vec<UnloadingSite>,
    jobs: Vec<UnloadingJob>,
    bindings: BTreeMap<EntityKey, Binding>,
    inventory: BTreeMap<EntityKey, EmptyCar>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    bytes: Vec<u8>,
    digest: Digest,
}

pub(super) struct View {
    pub saved: Saved,
    pub report: Value,
    pub pending: bool,
    pub detention: BTreeMap<EntityKey, Option<Detention>>,
}

/// Compile privately after all connection recovery has settled. The updated
/// physical adapter remains responsible for executing its guarded prefix.
pub(super) fn prepare(
    program: &Program,
    demand: BTreeMap<EntityKey, compare::Demand>,
    input: &input::Prepared,
    reports: &[MissReport],
    dated: &DatedGraph,
    physical: &mut physical::Prepared,
    onward: Option<&mut onward::Prepared>,
) -> Result<Prepared, String> {
    if program.sites.is_empty() || program.jobs.is_empty() {
        return Err("unloading requires at least one site and car job".into());
    }
    let mut sites = Vec::new();
    let mut site_yards = BTreeMap::new();
    for site in &program.sites {
        let yard = YardId::new(site.yard);
        let anchor = physical
            .yards
            .iter()
            .find(|binding| binding.yard == yard)
            .ok_or("unloading site has no physical yard mapping")?
            .anchor;
        if site.spots == 0 || site_yards.insert(site.site, yard).is_some() {
            return Err("unloading site repeats an identity or has no spots".into());
        }
        sites.push(UnloadingSite {
            site: site.site,
            anchor,
            spots: site.spots,
        });
    }
    let mut planning = FreightSession::new(
        input.input.clone(),
        input.releases.clone(),
        reports.to_vec(),
    )
    .map_err(|e| format!("unloading planning inputs: {e:?}"))?;
    planning
        .advance_until(Tick::new(i64::MAX))
        .map_err(|e| format!("unloading planning: {e:?}"))?;
    let source = match onward.as_deref() {
        Some(onward) => onward.destination_source()?,
        None => physical.destination_source()?,
    };
    let mut jobs = Vec::new();
    let mut setouts = Vec::new();
    let mut bindings = BTreeMap::new();
    let mut demand = demand;
    for job in &program.jobs {
        let car = physical::key(3, job.car)?;
        let demand = demand
            .remove(&car)
            .ok_or("unloading car is repeated or has no loaded release")?;
        let yard = *site_yards
            .get(&job.site)
            .ok_or("unloading job names an unknown site")?;
        if yard != demand.destination {
            return Err("unloading site differs from the shipment destination".into());
        }
        if job.setout_ms == 0 || job.spot_ms == 0 || job.unload_ms == 0 {
            return Err("unloading setout, spotting and work durations must be positive".into());
        }
        let trip = planning.book().active(car);
        bindings.insert(
            car,
            Binding {
                demand,
                site: job.site,
                itinerary: trip.map(|trip| trip.receipt.itinerary),
            },
        );
        let Some(trip) = trip else {
            // Loaded orders denied space remain held, with no destination
            // work, empty release or equipment available for a second order.
            continue;
        };
        let movement = trip
            .witnesses
            .last()
            .and_then(|witness| dated.movements.get(witness.movement))
            .ok_or("unloading itinerary has no final carrying movement")?;
        if movement.to != yard {
            return Err("unloading itinerary ends at a different destination".into());
        }
        let segment = (
            movement.board.run(),
            movement.board.stop(),
            movement.set_out.stop(),
        );
        let mut train = physical.bindings.get(&segment).map(|binding| binding.train);
        for service in &physical.onward {
            let carrying = service.movement(dated)?;
            if (
                carrying.board.run(),
                carrying.board.stop(),
                carrying.set_out.stop(),
            ) == segment
                && train.replace(service.train()?).is_some()
            {
                return Err("unloading final service has ambiguous physical trains".into());
            }
        }
        let Some(train) = train else { continue };
        let Some(arrival) = source
            .arrivals()
            .find(|row| row.car == car && row.train == train)
        else {
            continue;
        };
        let site = sites
            .iter()
            .find(|site| site.site == job.site)
            .expect("checked site");
        if arrival.at != site.anchor || arrival.committed_by.t < trip.trip.built_at {
            return Err("unloading arrival does not execute the active itinerary".into());
        }
        setouts.push(physical::DestinationSetout {
            car,
            train,
            at: site.anchor,
            delay: DurationMs::new(job.setout_ms),
            custodian: movement.carrier,
        });
        jobs.push(UnloadingJob {
            car,
            train,
            site: job.site,
            spot_duration: DurationMs::new(job.spot_ms),
            unload_duration: DurationMs::new(job.unload_ms),
            report_delay: DurationMs::new(job.report_lag_ms),
        });
    }
    let mut inventory = BTreeMap::new();
    for row in &program.inventory {
        let facts = row.facts()?;
        let binding = bindings
            .get(&facts.car)
            .ok_or("unloading inventory car has no unloading job")?;
        if facts.reported_at > Tick::new(binding.demand.released) {
            return Err("unloading inventory must be frozen by the loaded release; a later stock report requires its own cycle".into());
        }
        if inventory.insert(facts.car, facts).is_some() {
            return Err("unloading inventory repeats a car or has no unloading job".into());
        }
    }
    let source = match onward {
        Some(onward) => onward.append_destination_setouts(&setouts)?,
        None => physical.append_destination_setouts(&setouts)?,
    };
    UnloadingReplay::new(&source, sites.clone(), jobs.clone())
        .map_err(|e| format!("unloading inputs: {e}"))?;
    Ok(Prepared {
        source,
        sites,
        jobs,
        bindings,
        inventory,
    })
}

impl Prepared {
    /// Resolve a delivered report against the original frozen equipment. The
    /// planner receives the yard of the actual delivery, never the pool yard.
    pub(super) fn reported_car(
        &self,
        release: frr_kernel::unloading::EmptyRelease,
    ) -> Result<Option<EmptyCar>, String> {
        let start = release.completion.placement.start;
        let car = start.arrival.car;
        let binding = self
            .bindings
            .get(&car)
            .ok_or("release has no destination")?;
        if binding.site != start.site {
            return Err("release names another customer site".into());
        }
        Ok(self.inventory.get(&car).cloned().map(|mut facts| {
            facts.yard = binding.demand.destination;
            facts.available_at = facts.available_at.max(release.completion.completed.t);
            facts.reported_at = facts.reported_at.max(release.reported.t);
            facts
        }))
    }

    pub(super) fn drained(&self, replay: &UnloadingReplay) -> bool {
        replay.completions().len() == self.jobs.len() && replay.report().busy == 0
    }

    pub(super) fn before(&self, decision: EventKey) -> Result<UnloadingReplay, String> {
        let mut replay = UnloadingReplay::new(&self.source, self.sites.clone(), self.jobs.clone())
            .map_err(|e| format!("return source: {e}"))?;
        while replay.next_event().is_some_and(|event| event < decision) {
            replay.step().map_err(|e| format!("return prefix: {e}"))?;
        }
        Ok(replay)
    }

    pub(super) fn state(
        &self,
        until: Tick,
        saved: Option<&Saved>,
    ) -> Result<UnloadingReplay, String> {
        let mut replay = match saved {
            Some(saved) => UnloadingReplay::restore(
                &self.source,
                self.sites.clone(),
                self.jobs.clone(),
                &saved.bytes,
                saved.digest,
            ),
            None => UnloadingReplay::new(&self.source, self.sites.clone(), self.jobs.clone()),
        }
        .map_err(|e| format!("unloading checkpoint: {e}"))?;
        replay
            .run_until(until, u64::MAX)
            .map_err(|e| format!("unloading execution: {e}"))?;
        Ok(replay)
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        let expected = self.state(until, None)?.checkpoint();
        if expected.bytes() != saved.bytes || expected.digest() != saved.digest {
            return Err(
                "unloading checkpoint is not the exact committed prefix at its horizon".into(),
            );
        }
        Ok(())
    }

    pub(super) fn advance(
        &self,
        until: Tick,
        saved: Option<&Saved>,
        session: &FreightSession,
        final_legs: &BTreeMap<Digest, Option<EventKey>>,
    ) -> Result<View, String> {
        let replay = self.state(until, saved)?;
        let mut cars = Vec::new();
        let mut inventory = Vec::new();
        let mut pending = false;
        let mut detention: BTreeMap<_, _> = self.bindings.keys().map(|&car| (car, None)).collect();
        for (&car, binding) in &self.bindings {
            if binding.demand.released > until.get() {
                pending = true;
                continue;
            }
            let active = session
                .book()
                .active(car)
                .map(|trip| trip.receipt.itinerary);
            let arrival = active.and_then(|trip| final_legs.get(&trip).copied().flatten());
            let start = replay.starts().iter().find(|row| row.arrival.car == car);
            let placement = replay
                .placements()
                .iter()
                .find(|row| row.start.arrival.car == car);
            let completion = replay
                .completions()
                .iter()
                .find(|row| row.placement.start.arrival.car == car);
            let release = replay
                .releases()
                .iter()
                .find(|row| row.completion.placement.start.arrival.car == car);
            if let Some(start) = start
                && (active != binding.itinerary || arrival != Some(start.arrival.committed_by))
            {
                return Err("unloading work has no observed final-leg delivery".into());
            }
            if let Some(completion) = completion {
                detention.insert(
                    car,
                    Some(Detention {
                        placed_ms: completion.placement.placed.t,
                        released_ms: completion.completed.t,
                    }),
                );
            }
            let status = if release.is_some() {
                "released_empty"
            } else if completion.is_some() {
                "empty_unreported"
            } else if placement.is_some() {
                "unloading"
            } else if start.is_some() {
                "spotting"
            } else if arrival.is_some() {
                "awaiting_customer_spot"
            } else {
                "awaiting_destination"
            };
            pending |= release.is_none();
            let physical = replay.car(car);
            cars.push(json!({
                "car":car.serial().to_string(), "site":binding.site,
                "yard":binding.demand.destination.get(),
                "shipment":binding.demand.shipment.to_string(), "promise":binding.demand.promise.to_string(),
                "status":status, "itinerary":active, "arrival_event":arrival,
                "train":start.map(|row| row.arrival.train.serial().to_string()),
                "custodian":start.map(|row| row.custodian.get()), "spot":start.map(|row| row.spot),
                "setout_event":start.map(|row| row.set_out), "started_event":start.map(|row| row.started),
                "placed_event":placement.map(|row| row.placed), "completed_event":completion.map(|row| row.completed),
                "reported_event":release.map(|row| row.reported),
                "tare_kg":physical.map(|row| row.tare.get()), "remaining_load_kg":physical.map(|row| row.load.get()),
                "unloaded_kg":completion.map(|row| row.unloaded_kg.get()),
                "release_to_empty_ms":completion.map(|row| (i128::from(row.completed.t.get()) - i128::from(binding.demand.released)).to_string()),
            }));
            if let Some(release) = release
                && let Some(facts) = self.reported_car(*release)?
            {
                if facts.reported_at <= until {
                    inventory.push(json!({
                        "car":car.serial(), "car_type":facts.car_type,
                        "yard":facts.yard.get(),
                        "available_ms":facts.available_at.get(),
                        "reported_ms":facts.reported_at.get(),
                        "stock":"empty_available",
                        "mechanical":match facts.mechanical {
                            MechanicalDisposition::InService => "in_service",
                            MechanicalDisposition::Held => "held",
                            MechanicalDisposition::RepairOnly => "repair_only",
                            MechanicalDisposition::Unresolved => "unresolved",
                        },
                        "may_serve":facts.may_serve.iter().map(|site| site.get()).collect::<Vec<_>>(),
                    }));
                } else {
                    pending = true;
                }
            }
        }
        let observed = replay.report();
        let checkpoint = replay.checkpoint();
        let saved = Saved {
            bytes: checkpoint.bytes().to_vec(),
            digest: checkpoint.digest(),
        };
        Ok(View {
            saved,
            pending,
            detention,
            report: json!({
                "scope":"synthetic_customer_spotting_unloading_and_reported_empty_inventory",
                "cycle_definition":"released_loaded_to_released_empty",
                "input_digest":replay.input_digest(), "trace":observed.trace,
                "committed_events":observed.events, "occupied_spots":observed.busy,
                "placed_cars":observed.placed, "unloaded_cars":observed.completed,
                "reported_empty_cars":observed.reported, "unloaded_kg":observed.unloaded_kg.to_string(),
                "pending":pending, "cars":cars, "inventory":inventory,
            }),
        })
    }
}

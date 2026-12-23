//! Finite customer spotting and unloading after actual terminal setouts.
//!
//! A committed arrival alone is insufficient: each admitted car must have
//! been set out at its declared facility and remain in that custody. The
//! bounded, off-network facility has a declared number of interchangeable
//! spots. Spotting and unloading occupy one spot; only the finish transaction
//! removes the payload. A later delivered release report makes the empty car
//! available to the next inventory cut. This adapter does not claim detailed
//! customer-track geometry or automatically clear mechanical restrictions.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, EventKey, Phase, RailroadId, ShipperSiteId},
    quantity::{DurationMs, Kg},
    time::Tick,
};
use frr_net_schema::AnchorId;

use crate::{
    KernelFault,
    entity::{Car, CarLocation, EntityError, EntityRoster},
    frontier::{Frontier, FrontierLimits},
    movement::{CarArrival, MovementReplay},
    scheduler::{Request, Scheduler, SchedulerConfig},
    snapshot::Checkpoint,
};

mod reload;
pub use reload::ReloadJob;
mod wire;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingSite {
    pub site: ShipperSiteId,
    pub anchor: AnchorId,
    pub spots: u16,
}

/// Durations are scenario declarations. The arrival and setout are always
/// derived from the committed source, never supplied as authored timestamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingJob {
    pub car: EntityKey,
    pub train: EntityKey,
    pub site: ShipperSiteId,
    pub spot_duration: DurationMs,
    pub unload_duration: DurationMs,
    pub report_delay: DurationMs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingStart {
    pub arrival: CarArrival,
    pub site: ShipperSiteId,
    pub custodian: RailroadId,
    pub spot: u16,
    pub set_out: EventKey,
    pub started: EventKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingPlacement {
    pub start: UnloadingStart,
    pub placed: EventKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnloadingCompletion {
    pub placement: UnloadingPlacement,
    pub completed: EventKey,
    pub unloaded_kg: Kg,
}

/// A delivered report of the real finish, suitable for a later inventory cut.
/// Reporting never changes mass or custody and never repeats the unload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyRelease {
    pub completion: UnloadingCompletion,
    pub reported: EventKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnloadingReport {
    pub events: u64,
    pub pending: usize,
    pub frontier: Option<EventKey>,
    pub started: usize,
    pub placed: usize,
    pub completed: usize,
    pub reported: usize,
    pub busy: usize,
    pub unloaded_kg: u128,
    pub trace: ContentHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnloadingError {
    SourcePending,
    DuplicateSite(ShipperSiteId),
    NoSpots(ShipperSiteId),
    UnknownSite(ShipperSiteId),
    DuplicateCar(EntityKey),
    MissingArrival {
        car: EntityKey,
        train: EntityKey,
    },
    AmbiguousArrival {
        car: EntityKey,
        train: EntityKey,
    },
    WrongSite {
        car: EntityKey,
        site: ShipperSiteId,
    },
    MissingSetout(EntityKey),
    LaterCarUse(EntityKey),
    CustodyChanged(EntityKey),
    EmptyCar(EntityKey),
    InvalidReload {
        car: EntityKey,
        reason: &'static str,
    },
    ZeroWork(EntityKey),
    Overflow,
    Snapshot,
    Roster(EntityError),
    Kernel(KernelFault),
}

impl std::fmt::Display for UnloadingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "customer unloading: {self:?}")
    }
}
impl std::error::Error for UnloadingError {}
impl From<KernelFault> for UnloadingError {
    fn from(value: KernelFault) -> Self {
        Self::Kernel(value)
    }
}
impl From<EntityError> for UnloadingError {
    fn from(value: EntityError) -> Self {
        Self::Roster(value)
    }
}

#[derive(Clone, Copy, Debug)]
struct Work {
    job: UnloadingJob,
    car: Car,
    arrival: CarArrival,
    set_out: EventKey,
    custodian: RailroadId,
    pool: usize,
    spot: u16,
    start: Tick,
    place: Tick,
    finish: Tick,
    report: Tick,
}

#[derive(Clone, Copy, Debug, Default)]
struct Progress {
    started: Option<EventKey>,
    placed: Option<EventKey>,
    completed: Option<EventKey>,
    reported: Option<EventKey>,
}

struct Pool {
    target: EntityKey,
    busy: Vec<Option<u32>>,
}

pub struct UnloadingReplay {
    scheduler: Scheduler<wire::Event>,
    binding: ContentHash,
    work: Vec<Work>,
    by_car: BTreeMap<EntityKey, usize>,
    pools: Vec<Pool>,
    roster: EntityRoster,
    progress: Vec<Progress>,
    starts: Vec<UnloadingStart>,
    placements: Vec<UnloadingPlacement>,
    completions: Vec<UnloadingCompletion>,
    releases: Vec<EmptyRelease>,
    reload: Option<reload::Reload>,
    events: u64,
}

impl UnloadingReplay {
    /// Admit a complete physical source and fixed customer work. A source with
    /// pending movement cannot establish that a car has stayed set out. An
    /// ordinary arrival, a predeparture setout or another car's custody fact
    /// cannot supply this work. Input table order is immaterial.
    pub fn new(
        source: &MovementReplay,
        mut sites: Vec<UnloadingSite>,
        jobs: Vec<UnloadingJob>,
    ) -> Result<Self, UnloadingError> {
        if source.report().pending != 0 {
            return Err(UnloadingError::SourcePending);
        }
        if jobs.len() > u32::MAX as usize {
            return Err(UnloadingError::Overflow);
        }
        sites.sort_unstable_by_key(|site| site.site);
        let mut by_site = BTreeMap::new();
        for (pool, site) in sites.iter().enumerate() {
            if by_site.insert(site.site, pool).is_some() {
                return Err(UnloadingError::DuplicateSite(site.site));
            }
            if site.spots == 0 {
                return Err(UnloadingError::NoSpots(site.site));
            }
        }
        let mut arrivals = BTreeMap::new();
        for arrival in source.arrivals() {
            if arrivals
                .insert((arrival.car, arrival.train), arrival)
                .is_some()
            {
                return Err(UnloadingError::AmbiguousArrival {
                    car: arrival.car,
                    train: arrival.train,
                });
            }
        }
        let switches: Vec<_> = source.committed_switches().collect();
        let mut seen = BTreeSet::new();
        let mut work = Vec::with_capacity(jobs.len());
        for job in jobs {
            if !seen.insert(job.car) {
                return Err(UnloadingError::DuplicateCar(job.car));
            }
            if job.spot_duration == DurationMs::ZERO || job.unload_duration == DurationMs::ZERO {
                return Err(UnloadingError::ZeroWork(job.car));
            }
            let pool = *by_site
                .get(&job.site)
                .ok_or(UnloadingError::UnknownSite(job.site))?;
            let arrival =
                *arrivals
                    .get(&(job.car, job.train))
                    .ok_or(UnloadingError::MissingArrival {
                        car: job.car,
                        train: job.train,
                    })?;
            if arrival.at != sites[pool].anchor {
                return Err(UnloadingError::WrongSite {
                    car: job.car,
                    site: job.site,
                });
            }
            let set_out = switches
                .iter()
                .filter(|visit| {
                    visit.work.train == job.train
                        && visit.at == arrival.at
                        && visit.committed_by > arrival.committed_by
                        && visit.work.set_out.contains(&job.car)
                })
                .max_by_key(|visit| visit.committed_by)
                .ok_or(UnloadingError::MissingSetout(job.car))?;
            if switches.iter().any(|visit| {
                visit.committed_by > set_out.committed_by
                    && (visit.work.pick_up.contains(&job.car)
                        || visit.work.set_out.contains(&job.car))
            }) {
                return Err(UnloadingError::LaterCarUse(job.car));
            }
            let custodian = set_out.work.custodian;
            if source.roster().location(job.car) != Some(CarLocation::External(custodian))
                || source.custody_transfers().any(|transfer| {
                    transfer.car == job.car && transfer.committed_by >= set_out.committed_by
                })
            {
                return Err(UnloadingError::CustodyChanged(job.car));
            }
            let car = *source
                .roster()
                .car(job.car)
                .ok_or(EntityError::UnknownCar(job.car))?;
            if car.load == Kg::ZERO {
                return Err(UnloadingError::EmptyCar(job.car));
            }
            // A switch also commits in Yard. This positive response delay
            // makes the independent facility event strictly later regardless
            // of the source's target, origin or superdense round.
            let start = set_out
                .committed_by
                .t
                .checked_add(DurationMs::new(1))
                .map_err(|_| UnloadingError::Overflow)?;
            work.push(Work {
                job,
                car,
                arrival,
                set_out: set_out.committed_by,
                custodian,
                pool,
                spot: 0,
                start,
                place: start,
                finish: start,
                report: start,
            });
        }
        work.sort_unstable_by_key(|row| (row.job.site, row.set_out, row.job.car));
        let mut available: Vec<Vec<Option<Tick>>> = sites
            .iter()
            .map(|site| vec![None; usize::from(site.spots)])
            .collect();
        for row in &mut work {
            let (spot, start) = available[row.pool]
                .iter()
                .enumerate()
                .map(|(spot, free)| (spot, free.map_or(row.start, |free| free.max(row.start))))
                .min_by_key(|&(spot, start)| (start, spot))
                .ok_or(UnloadingError::NoSpots(row.job.site))?;
            row.spot = u16::try_from(spot).map_err(|_| UnloadingError::Overflow)?;
            row.start = start;
            row.place = start
                .checked_add(row.job.spot_duration)
                .map_err(|_| UnloadingError::Overflow)?;
            row.finish = row
                .place
                .checked_add(row.job.unload_duration)
                .map_err(|_| UnloadingError::Overflow)?;
            row.report = row
                .finish
                .checked_add(row.job.report_delay)
                .map_err(|_| UnloadingError::Overflow)?;
            available[row.pool][spot] = Some(row.finish);
        }
        // A later pickup must inherit *all* locations and consists. Keep the
        // complete admitted roster private. Only job cars get observer rows.
        let roster = source.roster().clone();
        let binding = wire::input(source, &sites, &work);
        let config = SchedulerConfig::new(binding, source.epoch(), FrontierLimits::DEFAULT, [])?;
        let registry = EntityKindRegistry::built_in().map_err(|_| UnloadingError::Snapshot)?;
        let kind = registry.kind(1).map_err(|_| UnloadingError::Snapshot)?;
        let pools: Vec<Pool> = sites
            .iter()
            .map(|site| {
                Ok(Pool {
                    target: EntityKey::new_checked(kind, site.site.get())
                        .map_err(|_| UnloadingError::Overflow)?,
                    busy: vec![None; usize::from(site.spots)],
                })
            })
            .collect::<Result<_, UnloadingError>>()?;
        let progress = vec![Progress::default(); work.len()];
        let records = pools
            .iter()
            .map(|pool| (pool.target, wire::pool(&pool.busy)))
            .chain(work.iter().map(|row| {
                (
                    row.job.car,
                    wire::car(&row.car, row.custodian, Progress::default()),
                )
            }));
        let mut scheduler = Scheduler::new(config, records)?;
        let mut requests = vec![Vec::new(); pools.len()];
        for (index, row) in work.iter().enumerate() {
            let index = u32::try_from(index).map_err(|_| UnloadingError::Overflow)?;
            for (at, payload) in [
                (row.start, wire::Event::Start(index)),
                (row.place, wire::Event::Place(index)),
                (row.finish, wire::Event::Finish(index)),
                (row.report, wire::Event::Report(index)),
            ] {
                requests[row.pool].push(Request {
                    at,
                    phase: Phase::Yard,
                    target: pools[row.pool].target,
                    payload,
                });
            }
        }
        // One origin per facility preserves finish-before-next-start and
        // finish-before-zero-lag-report when those events share a tick.
        for (pool, requests) in pools.iter().zip(requests) {
            scheduler.enqueue(Frontier::EMPTY, pool.target, requests)?;
        }
        let by_car = work
            .iter()
            .enumerate()
            .map(|(index, row)| (row.job.car, index))
            .collect();
        Ok(Self {
            scheduler,
            binding,
            work,
            by_car,
            pools,
            roster,
            progress,
            starts: Vec::new(),
            placements: Vec::new(),
            completions: Vec::new(),
            releases: Vec::new(),
            reload: None,
            events: 0,
        })
    }

    pub fn step(&mut self) -> Result<Option<EventKey>, UnloadingError> {
        let Some((key, &event)) = self.scheduler.next() else {
            return Ok(None);
        };
        let index = event.index() as usize;
        let row = *self.work.get(index).ok_or(UnloadingError::Snapshot)?;
        let pool = &self.pools[row.pool];
        let mut progress = self.progress[index];
        let mut car = *self
            .roster
            .car(row.job.car)
            .ok_or(UnloadingError::Snapshot)?;
        if key.phase != Phase::Yard
            || key.target != pool.target
            || self.scheduler.record(pool.target) != Some(wire::pool(&pool.busy).as_slice())
            || self.scheduler.record(row.job.car)
                != Some(wire::car(&car, row.custodian, progress).as_slice())
        {
            return Err(UnloadingError::Snapshot);
        }
        let mut busy = pool.busy.clone();
        let occupant = &mut busy[usize::from(row.spot)];
        let mut start = None;
        let mut placement = None;
        let mut completion = None;
        let mut release = None;
        let mut reload = self.reload;
        match event {
            wire::Event::Start(_) => {
                if key.t != row.start
                    || key <= row.set_out
                    || occupant.is_some()
                    || progress.started.is_some()
                    || car.load != row.car.load
                {
                    return Err(UnloadingError::Snapshot);
                }
                *occupant = Some(event.index());
                progress.started = Some(key);
                start = Some(row.started(key));
            }
            wire::Event::Place(_) => {
                let started = progress.started.ok_or(UnloadingError::Snapshot)?;
                if key.t != row.place
                    || key <= started
                    || *occupant != Some(event.index())
                    || progress.placed.is_some()
                    || car.load != row.car.load
                {
                    return Err(UnloadingError::Snapshot);
                }
                progress.placed = Some(key);
                placement = Some(UnloadingPlacement {
                    start: row.started(started),
                    placed: key,
                });
            }
            wire::Event::Finish(_) => {
                let placed = progress.placed.ok_or(UnloadingError::Snapshot)?;
                if key.t != row.finish
                    || key <= placed
                    || *occupant != Some(event.index())
                    || progress.completed.is_some()
                {
                    return Err(UnloadingError::Snapshot);
                }
                car = self
                    .roster
                    .checked_unload(row.job.car, row.custodian, row.car.load)?;
                *occupant = None;
                progress.completed = Some(key);
                completion = Some(row.completed(progress)?);
            }
            wire::Event::Report(_) => {
                let completed = progress.completed.ok_or(UnloadingError::Snapshot)?;
                if key.t != row.report
                    || key <= completed
                    || progress.reported.is_some()
                    || car.load != Kg::ZERO
                {
                    return Err(UnloadingError::Snapshot);
                }
                progress.reported = Some(key);
                release = Some(EmptyRelease {
                    completion: row.completed(progress)?,
                    reported: key,
                });
            }
            wire::Event::ReloadPlace(_, binding) => {
                let work = reload.as_mut().ok_or(UnloadingError::Snapshot)?;
                if work.binding != binding
                    || work.job.car != row.job.car
                    || progress.reported != Some(work.job.release)
                    || key.t != work.job.placed_at
                    || key <= work.job.decision
                    || work.placed.is_some()
                    || occupant.is_some()
                    || car.load != Kg::ZERO
                {
                    return Err(UnloadingError::Snapshot);
                }
                *occupant = Some(event.index());
                work.placed = Some(key);
            }
            wire::Event::ReloadFinish(_, binding) => {
                let work = reload.as_mut().ok_or(UnloadingError::Snapshot)?;
                if work.binding != binding
                    || work.job.car != row.job.car
                    || key.t != work.job.ready_at
                    || key <= work.placed.ok_or(UnloadingError::Snapshot)?
                    || work.completed.is_some()
                    || *occupant != Some(event.index())
                {
                    return Err(UnloadingError::Snapshot);
                }
                car = self
                    .roster
                    .checked_reload(row.job.car, row.custodian, work.job.payload)?;
                *occupant = None;
                work.completed = Some(key);
            }
        }
        let events = self.events.checked_add(1).ok_or(UnloadingError::Overflow)?;
        let writes = BTreeMap::from([
            (pool.target, wire::pool(&busy)),
            (row.job.car, wire::car(&car, row.custodian, progress)),
        ]);
        let observation = wire::observation(event, &row, key);
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != event {
                    return Err(KernelFault::StaleBoundary);
                }
                for (&target, bytes) in &writes {
                    txn.write(target, bytes.clone());
                }
                txn.observe(observation.clone());
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq(writes
                    .iter()
                    .map(|(&target, bytes)| (target, bytes.as_slice())))
                    && txn.observations() == std::slice::from_ref(&observation)
                    && txn.scheduled().is_empty()
                    && txn.usage().is_empty()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        if completion.is_some() {
            // The same checked transition was prepared immediately above;
            // no roster mutation can occur between preparation and commit.
            self.roster
                .unload(row.job.car, row.custodian, row.car.load)
                .expect("prepared unloading transition");
        } else if matches!(event, wire::Event::ReloadFinish(..)) {
            self.roster
                .reload(row.job.car, row.custodian, car.load)
                .expect("prepared loading transition");
        }
        self.reload = reload;
        self.pools[row.pool].busy = busy;
        self.progress[index] = progress;
        if let Some(value) = start {
            self.starts.push(value);
        }
        if let Some(value) = placement {
            self.placements.push(value);
        }
        if let Some(value) = completion {
            self.completions.push(value);
        }
        if let Some(value) = release {
            self.releases.push(value);
        }
        self.events = events;
        Ok(committed)
    }

    pub fn next_event(&self) -> Option<EventKey> {
        self.scheduler.next().map(|(key, _)| key)
    }

    pub fn run(&mut self, max_events: u64) -> Result<UnloadingReport, UnloadingError> {
        self.run_bounded(None, max_events)
    }

    pub fn run_until(
        &mut self,
        until: Tick,
        max_events: u64,
    ) -> Result<UnloadingReport, UnloadingError> {
        self.run_bounded(Some(until), max_events)
    }

    fn run_bounded(
        &mut self,
        until: Option<Tick>,
        max_events: u64,
    ) -> Result<UnloadingReport, UnloadingError> {
        for _ in 0..max_events {
            if self
                .next_event()
                .is_none_or(|key| until.is_some_and(|until| key.t > until))
            {
                break;
            }
            self.step()?;
        }
        Ok(self.report())
    }

    pub fn report(&self) -> UnloadingReport {
        UnloadingReport {
            events: self.events,
            pending: self.scheduler.pending_len(),
            frontier: self.scheduler.frontier().last(),
            started: self.starts.len(),
            placed: self.placements.len(),
            completed: self.completions.len(),
            reported: self.releases.len(),
            busy: self
                .pools
                .iter()
                .flat_map(|pool| &pool.busy)
                .filter(|v| v.is_some())
                .count(),
            unloaded_kg: self
                .completions
                .iter()
                .map(|row| u128::from(row.unloaded_kg.get()))
                .sum(),
            trace: self.scheduler.trace(),
        }
    }

    pub fn starts(&self) -> &[UnloadingStart] {
        &self.starts
    }
    pub fn placements(&self) -> &[UnloadingPlacement] {
        &self.placements
    }
    pub fn completions(&self) -> &[UnloadingCompletion] {
        &self.completions
    }
    pub fn releases(&self) -> &[EmptyRelease] {
        &self.releases
    }

    /// No privately compiled future car state is visible before its first
    /// committed facility event. Payload remains aboard until actual finish.
    pub fn car(&self, car: EntityKey) -> Option<Car> {
        let &index = self.by_car.get(&car)?;
        self.progress[index].started?;
        self.roster.car(car).copied()
    }

    pub fn input_digest(&self) -> ContentHash {
        self.binding
    }
    pub fn checkpoint(&self) -> Checkpoint {
        self.scheduler.checkpoint()
    }

    /// Reconstruct all custody, mass and spot state from the actual source
    /// and replay. Neither persisted inventory nor success receipts are read.
    pub fn restore(
        source: &MovementReplay,
        sites: Vec<UnloadingSite>,
        jobs: Vec<UnloadingJob>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, UnloadingError> {
        Self::new(source, sites, jobs)?.restore_prefix(bytes, digest)
    }

    fn restore_prefix(mut self, bytes: &[u8], digest: ContentHash) -> Result<Self, UnloadingError> {
        let restored =
            Scheduler::<wire::Event>::restore(self.scheduler.config().clone(), bytes, digest)?;
        if let Some(frontier) = restored.frontier().last() {
            while self.next_event().is_some_and(|next| next <= frontier) {
                self.step()?;
            }
        }
        if self.checkpoint().bytes() != bytes {
            return Err(UnloadingError::Snapshot);
        }
        Ok(self)
    }
}

impl Work {
    fn started(&self, started: EventKey) -> UnloadingStart {
        UnloadingStart {
            arrival: self.arrival,
            site: self.job.site,
            custodian: self.custodian,
            spot: self.spot,
            set_out: self.set_out,
            started,
        }
    }

    fn completed(&self, progress: Progress) -> Result<UnloadingCompletion, UnloadingError> {
        Ok(UnloadingCompletion {
            placement: UnloadingPlacement {
                start: self.started(progress.started.ok_or(UnloadingError::Snapshot)?),
                placed: progress.placed.ok_or(UnloadingError::Snapshot)?,
            },
            completed: progress.completed.ok_or(UnloadingError::Snapshot)?,
            unloaded_kg: self.car.load,
        })
    }
}

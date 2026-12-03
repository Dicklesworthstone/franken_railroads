//! Executable finite terminal work over committed physical car arrivals.
//!
//! Each yard has a fixed pool of initially free, identical handling servers.
//! Jobs run without interruption in arrival-event/car FIFO order. Starting work
//! occupies a server; completion releases it and publishes a readiness fact.
//! This synthetic handling model has no receiving-track, custody, classification,
//! brake-compliance, shift or crew claim. It does not move a car off its train.

use std::collections::BTreeMap;

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, EventKey, Phase, YardId},
    quantity::DurationMs,
    time::{ScenarioEpoch, Tick},
};
use frr_net_schema::AnchorId;

use crate::{
    KernelFault,
    frontier::{Frontier, FrontierLimits},
    movement::{CarArrival, MovementReplay},
    scheduler::{Request, Scheduler, SchedulerConfig},
    snapshot::Checkpoint,
};

mod wire;

/// One independent handling pool at a physically identified terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalSpec {
    pub yard: YardId,
    pub anchor: AnchorId,
    pub servers: u16,
}

/// Required work for one actual car/train arrival. The source replay supplies
/// its arrival time and terminal; neither can be replaced with a prediction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalJob {
    pub car: EntityKey,
    pub train: EntityKey,
    pub yard: YardId,
    pub duration: DurationMs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalStart {
    pub arrival: CarArrival,
    pub yard: YardId,
    /// Zero-based server identity within this yard's fixed pool.
    pub server: u16,
    pub event: EventKey,
}

/// A completed handling job, with its physical cause and both work commits.
/// Queue and work durations sum exactly to completion minus physical arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalCompletion {
    pub arrival: CarArrival,
    pub yard: YardId,
    pub server: u16,
    pub started: EventKey,
    pub completed: EventKey,
    pub queued_ms: u64,
    pub work_ms: u64,
}

impl TerminalCompletion {
    pub fn ready_at(&self) -> Tick {
        self.completed.t
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalReport {
    pub events: u64,
    pub pending: usize,
    pub frontier: Option<EventKey>,
    pub started: usize,
    pub completed: usize,
    pub busy: usize,
    pub trace: ContentHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalError {
    DuplicateTerminal(YardId),
    NoServers(YardId),
    UnknownTerminal(YardId),
    DuplicateJob {
        car: EntityKey,
        train: EntityKey,
    },
    MissingArrival {
        car: EntityKey,
        train: EntityKey,
    },
    AmbiguousArrival {
        car: EntityKey,
        train: EntityKey,
    },
    WrongTerminal {
        car: EntityKey,
        yard: YardId,
        expected: AnchorId,
        supplied: AnchorId,
    },
    ZeroWork {
        car: EntityKey,
        train: EntityKey,
    },
    NoncausalStart {
        car: EntityKey,
        train: EntityKey,
    },
    Overflow,
    Snapshot,
    Kernel(KernelFault),
}

impl std::fmt::Display for TerminalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "terminal handling: {self:?}")
    }
}
impl std::error::Error for TerminalError {}
impl From<KernelFault> for TerminalError {
    fn from(value: KernelFault) -> Self {
        Self::Kernel(value)
    }
}

#[derive(Clone, Copy, Debug)]
struct Work {
    job: TerminalJob,
    arrival: CarArrival,
    pool: usize,
    server: u16,
    start: Tick,
    finish: Tick,
}

#[derive(Clone, Debug)]
struct Pool {
    target: EntityKey,
    busy: Vec<Option<u32>>,
}

/// A replay of finite, nonpreemptive jobs. Compilation selects deterministic
/// FIFO server assignments; every start and completion still checks the actual
/// occupied server and commits its state and observation atomically.
#[derive(Clone, Debug)]
pub struct TerminalReplay {
    scheduler: Scheduler<wire::Event>,
    binding: ContentHash,
    work: Vec<Work>,
    pools: Vec<Pool>,
    by_visit: BTreeMap<(EntityKey, EntityKey), usize>,
    started: Vec<Option<EventKey>>,
    completed: Vec<Option<usize>>,
    starts: Vec<TerminalStart>,
    completions: Vec<TerminalCompletion>,
    events: u64,
}

impl TerminalReplay {
    /// Only arrivals already committed in `source` may supply a job. A caller
    /// can privately resolve a finite physical script before advancing this
    /// replay to an observation horizon; future completions remain unpublished.
    pub fn new(
        source: &MovementReplay,
        mut terminals: Vec<TerminalSpec>,
        jobs: Vec<TerminalJob>,
    ) -> Result<Self, TerminalError> {
        terminals.sort_unstable_by_key(|row| row.yard);
        let mut by_yard = BTreeMap::new();
        for (index, terminal) in terminals.iter().enumerate() {
            if by_yard.insert(terminal.yard, index).is_some() {
                return Err(TerminalError::DuplicateTerminal(terminal.yard));
            }
            if terminal.servers == 0 {
                return Err(TerminalError::NoServers(terminal.yard));
            }
        }
        if jobs.len() > u32::MAX as usize {
            return Err(TerminalError::Overflow);
        }
        let mut arrivals = BTreeMap::new();
        for arrival in source.arrivals() {
            if arrivals
                .insert((arrival.car, arrival.train), arrival)
                .is_some()
            {
                return Err(TerminalError::AmbiguousArrival {
                    car: arrival.car,
                    train: arrival.train,
                });
            }
        }
        let mut work = Vec::with_capacity(jobs.len());
        let mut seen = BTreeMap::new();
        for job in jobs {
            if seen.insert((job.car, job.train), ()).is_some() {
                return Err(TerminalError::DuplicateJob {
                    car: job.car,
                    train: job.train,
                });
            }
            let &pool = by_yard
                .get(&job.yard)
                .ok_or(TerminalError::UnknownTerminal(job.yard))?;
            let arrival =
                *arrivals
                    .get(&(job.car, job.train))
                    .ok_or(TerminalError::MissingArrival {
                        car: job.car,
                        train: job.train,
                    })?;
            if arrival.at != terminals[pool].anchor {
                return Err(TerminalError::WrongTerminal {
                    car: job.car,
                    yard: job.yard,
                    expected: terminals[pool].anchor,
                    supplied: arrival.at,
                });
            }
            if job.duration == DurationMs::ZERO {
                return Err(TerminalError::ZeroWork {
                    car: job.car,
                    train: job.train,
                });
            }
            work.push(Work {
                job,
                arrival,
                pool,
                server: 0,
                start: arrival.committed_by.t,
                finish: arrival.committed_by.t,
            });
        }
        work.sort_unstable_by_key(|row| (row.job.yard, row.arrival.committed_by, row.job.car));
        let mut available: Vec<Vec<Option<Tick>>> = terminals
            .iter()
            .map(|row| vec![None; usize::from(row.servers)])
            .collect();
        for row in &mut work {
            let arrival = row.arrival.committed_by.t;
            let (server, start) = available[row.pool]
                .iter()
                .enumerate()
                .map(|(server, free)| (server, free.map_or(arrival, |free| free.max(arrival))))
                .min_by_key(|&(server, start)| (start, server))
                .ok_or(TerminalError::NoServers(row.job.yard))?;
            let finish = start
                .checked_add(row.job.duration)
                .map_err(|_| TerminalError::Overflow)?;
            row.server = u16::try_from(server).map_err(|_| TerminalError::Overflow)?;
            row.start = start;
            row.finish = finish;
            available[row.pool][server] = Some(finish);
        }

        let binding = wire::input(source, &terminals, &work);
        let config = SchedulerConfig::new(binding, source.epoch(), FrontierLimits::DEFAULT, [])?;
        let registry = EntityKindRegistry::built_in().map_err(|_| TerminalError::Snapshot)?;
        let kind = registry.kind(1).map_err(|_| TerminalError::Snapshot)?;
        let pools = terminals
            .iter()
            .map(|row| {
                Ok(Pool {
                    target: EntityKey::new_checked(kind, u64::from(row.yard.get()))
                        .map_err(|_| TerminalError::Overflow)?,
                    busy: vec![None; usize::from(row.servers)],
                })
            })
            .collect::<Result<Vec<_>, TerminalError>>()?;
        let mut scheduler = Scheduler::new(
            config,
            pools
                .iter()
                .map(|pool| (pool.target, wire::pool(&pool.busy))),
        )?;
        let mut requests = vec![Vec::new(); pools.len()];
        for (index, row) in work.iter().enumerate() {
            let index = u32::try_from(index).map_err(|_| TerminalError::Overflow)?;
            requests[row.pool].push((row.start, 1_u8, index, wire::Event::Start(index)));
            requests[row.pool].push((row.finish, 0_u8, index, wire::Event::Finish(index)));
        }
        for (pool, mut events) in pools.iter().zip(requests) {
            events.sort_unstable_by_key(|&(at, rank, index, _)| (at, rank, index));
            let events: Vec<_> = events
                .into_iter()
                .map(|(at, _, _, payload)| Request {
                    at,
                    phase: Phase::Yard,
                    target: pool.target,
                    payload,
                })
                .collect();
            let keys = scheduler.enqueue(Frontier::EMPTY, pool.target, events.clone())?;
            for (request, key) in events.iter().zip(keys) {
                if let wire::Event::Start(index) = request.payload {
                    let row = &work[index as usize];
                    if key <= row.arrival.committed_by {
                        return Err(TerminalError::NoncausalStart {
                            car: row.job.car,
                            train: row.job.train,
                        });
                    }
                }
            }
        }
        let by_visit = work
            .iter()
            .enumerate()
            .map(|(i, row)| ((row.job.car, row.job.train), i))
            .collect();
        let count = work.len();
        Ok(Self {
            scheduler,
            binding,
            work,
            pools,
            by_visit,
            started: vec![None; count],
            completed: vec![None; count],
            starts: Vec::new(),
            completions: Vec::new(),
            events: 0,
        })
    }

    /// Commit one resource transition. A failed check publishes no work and
    /// consumes neither the pending event nor the server's previous occupant.
    pub fn step(&mut self) -> Result<Option<EventKey>, TerminalError> {
        let Some((key, &event)) = self.scheduler.next() else {
            return Ok(None);
        };
        let index = event.index() as usize;
        let row = *self.work.get(index).ok_or(TerminalError::Snapshot)?;
        let pool = &self.pools[row.pool];
        if key.phase != Phase::Yard
            || key.target != pool.target
            || self.scheduler.record(pool.target) != Some(wire::pool(&pool.busy).as_slice())
        {
            return Err(TerminalError::Snapshot);
        }
        let mut busy = pool.busy.clone();
        let occupant = &mut busy[usize::from(row.server)];
        let mut start = None;
        let mut completion = None;
        match event {
            wire::Event::Start(_) => {
                if key.t != row.start
                    || key <= row.arrival.committed_by
                    || occupant.is_some()
                    || self.started[index].is_some()
                    || self.completed[index].is_some()
                {
                    return Err(TerminalError::Snapshot);
                }
                *occupant = Some(event.index());
                start = Some(TerminalStart {
                    arrival: row.arrival,
                    yard: row.job.yard,
                    server: row.server,
                    event: key,
                });
            }
            wire::Event::Finish(_) => {
                let started = self.started[index].ok_or(TerminalError::Snapshot)?;
                if key.t != row.finish
                    || key <= started
                    || *occupant != Some(event.index())
                    || self.completed[index].is_some()
                {
                    return Err(TerminalError::Snapshot);
                }
                *occupant = None;
                let queued_ms = u64::try_from(
                    i128::from(started.t.get()) - i128::from(row.arrival.committed_by.t.get()),
                )
                .map_err(|_| TerminalError::Overflow)?;
                completion = Some(TerminalCompletion {
                    arrival: row.arrival,
                    yard: row.job.yard,
                    server: row.server,
                    started,
                    completed: key,
                    queued_ms,
                    work_ms: row.job.duration.get(),
                });
            }
        }
        let events = self.events.checked_add(1).ok_or(TerminalError::Overflow)?;
        let state = wire::pool(&busy);
        let observation = wire::observation(event, &row, key, self.started[index]);
        let target = pool.target;
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != event {
                    return Err(KernelFault::StaleBoundary);
                }
                txn.write(target, state.clone());
                txn.observe(observation.clone());
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq([(target, state.as_slice())])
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
        self.pools[row.pool].busy = busy;
        if let Some(start) = start {
            self.started[index] = Some(key);
            self.starts.push(start);
        }
        if let Some(completion) = completion {
            self.completed[index] = Some(self.completions.len());
            self.completions.push(completion);
        }
        self.events = events;
        Ok(committed)
    }

    pub fn next_event(&self) -> Option<EventKey> {
        self.scheduler.next().map(|(key, _)| key)
    }

    pub fn run(&mut self, max_events: u64) -> Result<TerminalReport, TerminalError> {
        self.run_bounded(None, max_events)
    }

    /// Inclusive tick boundary. Only committed starts and completions appear
    /// in the public output slices, even when later work was already compiled.
    pub fn run_until(
        &mut self,
        until: Tick,
        max_events: u64,
    ) -> Result<TerminalReport, TerminalError> {
        self.run_bounded(Some(until), max_events)
    }

    fn run_bounded(
        &mut self,
        until: Option<Tick>,
        max_events: u64,
    ) -> Result<TerminalReport, TerminalError> {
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

    pub fn report(&self) -> TerminalReport {
        TerminalReport {
            events: self.events,
            pending: self.scheduler.pending_len(),
            frontier: self.scheduler.frontier().last(),
            started: self.starts.len(),
            completed: self.completions.len(),
            busy: self
                .pools
                .iter()
                .flat_map(|pool| &pool.busy)
                .filter(|busy| busy.is_some())
                .count(),
            trace: self.scheduler.trace(),
        }
    }

    pub fn starts(&self) -> &[TerminalStart] {
        &self.starts
    }
    pub fn completions(&self) -> &[TerminalCompletion] {
        &self.completions
    }

    pub fn completion(&self, car: EntityKey, train: EntityKey) -> Option<&TerminalCompletion> {
        let index = *self.by_visit.get(&(car, train))?;
        self.completed[index].map(|completed| &self.completions[completed])
    }

    pub fn epoch(&self) -> ScenarioEpoch {
        self.scheduler.config().epoch()
    }
    pub fn input_digest(&self) -> ContentHash {
        self.binding
    }
    pub fn checkpoint(&self) -> Checkpoint {
        self.scheduler.checkpoint()
    }

    /// Restore against the actual physical source and caller-approved work.
    /// Typed indexes and occupied servers are reconstructed, never trusted
    /// from persisted state; a rehashed edit must still match the real replay.
    pub fn restore(
        source: &MovementReplay,
        terminals: Vec<TerminalSpec>,
        jobs: Vec<TerminalJob>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, TerminalError> {
        let mut replay = Self::new(source, terminals, jobs)?;
        let restored =
            Scheduler::<wire::Event>::restore(replay.scheduler.config().clone(), bytes, digest)?;
        if let Some(frontier) = restored.frontier().last() {
            while replay.next_event().is_some_and(|next| next <= frontier) {
                replay.step()?;
            }
        }
        if replay.checkpoint().bytes() != bytes {
            return Err(TerminalError::Snapshot);
        }
        Ok(replay)
    }
}

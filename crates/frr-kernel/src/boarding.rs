//! Committed boarding closes over dated service cutoffs (BD-0111.2 slice).
//!
//! This bounded adapter executes supplied synthetic readiness facts. It does
//! not infer readiness from physical movement or implement the full yard.
//! Dated stops are the only cutoff source. Every readiness fact and close
//! receives a scheduler key; later readiness never repairs a committed miss.

use std::collections::BTreeMap;

use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::{Frontier, FrontierLimits, OriginCounter, assign_child},
    scheduler::{Payload, Request, Scheduler, SchedulerConfig},
    snapshot::Checkpoint,
};
use frr_core::{
    ContentHash,
    key::{BlockId, EntityKindRegistry},
    service::ServiceRun,
    time::ScenarioEpoch,
};
use frr_plan::check::connections::{
    Boarding, CarReadiness, ConnectionFault, DatedStop, SameTickOrder, check_connection,
};

mod wire;

type BoardingKey = (ServiceRun, u16, BlockId);

fn boarding_key(boarding: Boarding) -> BoardingKey {
    (boarding.run, boarding.stop, boarding.block)
}

fn readiness_round(cause: EventKey, ready: Tick) -> Result<u16, KernelFault> {
    let mut counter = OriginCounter::new(cause.origin);
    let assigned = assign_child(&cause, ready, Phase::Yard, cause.target, &mut counter)?;
    if assigned.round > FrontierLimits::DEFAULT.r_max {
        return Err(KernelFault::ZeroTimeCycle { tick: ready });
    }
    Ok(assigned.round)
}

/// One actual close for all booked cars on a dated pickup.
#[derive(Clone, Debug)]
pub struct BoardingRow {
    pub stop: DatedStop,
    pub block: BlockId,
    pub cars: Vec<EntityKey>,
    /// Occurrence cancellation. All rows for one run must agree. Only a
    /// cancellation committed before the close suppresses its decisions.
    pub superseded_at: Option<Tick>,
}

impl BoardingRow {
    pub fn boarding(&self) -> Boarding {
        Boarding {
            run: self.stop.run(),
            stop: self.stop.stop(),
            block: self.block,
        }
    }
}

/// Order of a supplied completion relative to closes at the same tick.
/// Both execute at Yard phase. Canonical sequence numbers establish the
/// actual committed order, rather than a timestamp-only eligibility test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReadinessOrder {
    BeforeClose,
    AfterClose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScheduledReadiness {
    pub boarding: Boarding,
    pub car: EntityKey,
    pub at: Tick,
    pub order: ReadinessOrder,
}

/// A committed upstream event whose effect cannot precede its cause. The
/// integrating adapter must authenticate this key against its source replay.
/// A completion at Yard phase needs a later round when readiness has the same
/// tick, regardless of an authored `BeforeClose` ordering preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadinessCause {
    pub boarding: Boarding,
    pub car: EntityKey,
    pub committed_by: EventKey,
}

#[derive(Clone, Debug)]
pub struct BoardingInput {
    /// Binding to the caller's scenario and admitted planning inputs.
    pub input: ContentHash,
    pub epoch: ScenarioEpoch,
    pub rows: Vec<BoardingRow>,
    pub readiness: Vec<ScheduledReadiness>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadinessFact {
    pub boarding: Boarding,
    pub car: EntityKey,
    pub event: EventKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardingClose {
    pub boarding: Boarding,
    pub event: EventKey,
    pub superseded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardingDisposition {
    Boarded,
    Missed,
    Superseded,
}

/// Immutable outcome at the close. No ready_event means that readiness for
/// this attempt had not committed when boarding closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardingOutcome {
    pub boarding: Boarding,
    pub car: EntityKey,
    pub close_event: EventKey,
    pub ready_event: Option<EventKey>,
    pub disposition: BoardingDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardingReport {
    pub events: u64,
    pub pending: usize,
    pub frontier: Option<EventKey>,
    pub closed: usize,
    pub boarded: usize,
    pub missed: usize,
    pub superseded: usize,
    pub trace: ContentHash,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BoardingError {
    DuplicateBoarding(Boarding),
    ConflictingStop {
        run: ServiceRun,
        stop: u16,
    },
    ConflictingSupersession(ServiceRun),
    MissingCutoff(Boarding),
    DuplicateCar {
        boarding: Boarding,
        car: EntityKey,
    },
    WrongCarKind(EntityKey),
    UnknownReadiness {
        boarding: Boarding,
        car: EntityKey,
    },
    DuplicateReadiness {
        boarding: Boarding,
        car: EntityKey,
    },
    UnknownCause {
        boarding: Boarding,
        car: EntityKey,
    },
    DuplicateCause {
        boarding: Boarding,
        car: EntityKey,
    },
    CauseAfterReadiness {
        car: EntityKey,
        cause: Tick,
        ready: Tick,
    },
    Connection(ConnectionFault),
    Kernel(KernelFault),
    Overflow,
    Snapshot,
}

impl std::fmt::Display for BoardingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "boarding execution: {self:?}")
    }
}
impl std::error::Error for BoardingError {}
impl From<KernelFault> for BoardingError {
    fn from(value: KernelFault) -> Self {
        Self::Kernel(value)
    }
}

#[derive(Clone, Debug, Default)]
struct RowState {
    /// Index of committed readiness outputs; rebuilt from the verified log.
    ready: BTreeMap<EntityKey, EventKey>,
    closed: Option<EventKey>,
    superseded: Option<EventKey>,
}

/// Every committed fact is in the scheduler checkpoint. Typed indexes are
/// reconstructed from its validated prefix. Readiness commits append one
/// fact and update one index entry; they do not copy the whole car roster.
#[derive(Clone, Debug)]
pub struct BoardingReplay {
    input: BoardingInput,
    binding: ContentHash,
    scheduler: Scheduler<wire::Event>,
    by_boarding: BTreeMap<BoardingKey, usize>,
    causes: BTreeMap<(BoardingKey, EntityKey), (EventKey, u16)>,
    targets: Vec<EntityKey>,
    state: Vec<RowState>,
    events: u64,
    readiness: Vec<ReadinessFact>,
    closures: Vec<BoardingClose>,
    outcomes: Vec<BoardingOutcome>,
}

impl BoardingReplay {
    pub fn new(input: BoardingInput) -> Result<Self, BoardingError> {
        Self::with_causes(input, Vec::new())
    }

    /// Use real upstream completion keys for physical readiness. Causes are
    /// optional for authored inputs, but each supplied cause must uniquely
    /// match a scheduled readiness and commit no later than its ready tick.
    /// Cutoff closes keep their original tick and initial round; readiness
    /// causally forced into a later round at that tick therefore misses.
    /// Nonzero-round readiness is activated locally at its tick and advances
    /// through real import events before becoming a committed readiness fact.
    pub fn with_causes(
        mut input: BoardingInput,
        mut causes: Vec<ReadinessCause>,
    ) -> Result<Self, BoardingError> {
        input.rows.sort_by_key(|row| boarding_key(row.boarding()));
        input
            .readiness
            .sort_by_key(|row| (boarding_key(row.boarding), row.car, row.at, row.order));
        let mut by_boarding = BTreeMap::new();
        let mut stops = BTreeMap::new();
        let mut supersessions = BTreeMap::new();
        for (index, row) in input.rows.iter_mut().enumerate() {
            let boarding = row.boarding();
            if row.stop.cutoff(row.block).is_none() {
                return Err(BoardingError::MissingCutoff(boarding));
            }
            if let Some(previous) = stops.insert((boarding.run, boarding.stop), row.stop.clone())
                && previous != row.stop
            {
                return Err(BoardingError::ConflictingStop {
                    run: boarding.run,
                    stop: boarding.stop,
                });
            }
            if let Some(previous) = supersessions.insert(boarding.run, row.superseded_at)
                && previous != row.superseded_at
            {
                return Err(BoardingError::ConflictingSupersession(boarding.run));
            }
            if by_boarding.insert(boarding_key(boarding), index).is_some() {
                return Err(BoardingError::DuplicateBoarding(boarding));
            }
            row.cars.sort_unstable();
            for (i, &car) in row.cars.iter().enumerate() {
                if car.kind().code() != 3 {
                    return Err(BoardingError::WrongCarKind(car));
                }
                if i > 0 && row.cars[i - 1] == car {
                    return Err(BoardingError::DuplicateCar { boarding, car });
                }
            }
        }
        let mut ready_by_row = vec![Vec::new(); input.rows.len()];
        let mut previous = None;
        for ready in &input.readiness {
            let identity = (boarding_key(ready.boarding), ready.car);
            let Some(&row) = by_boarding.get(&identity.0) else {
                return Err(BoardingError::UnknownReadiness {
                    boarding: ready.boarding,
                    car: ready.car,
                });
            };
            if input.rows[row].cars.binary_search(&ready.car).is_err() {
                return Err(BoardingError::UnknownReadiness {
                    boarding: ready.boarding,
                    car: ready.car,
                });
            }
            if previous == Some(identity) {
                return Err(BoardingError::DuplicateReadiness {
                    boarding: ready.boarding,
                    car: ready.car,
                });
            }
            previous = Some(identity);
            ready_by_row[row].push(*ready);
        }
        if input.rows.len() > u32::MAX as usize {
            return Err(BoardingError::Overflow);
        }
        causes.sort_unstable_by_key(|cause| (boarding_key(cause.boarding), cause.car));
        let ready_times: BTreeMap<_, _> = input
            .readiness
            .iter()
            .map(|ready| ((boarding_key(ready.boarding), ready.car), ready.at))
            .collect();
        let mut by_cause = BTreeMap::new();
        let registry = EntityKindRegistry::built_in()
            .map_err(|_| KernelFault::InvalidInput("entity registry"))?;
        for cause in &causes {
            let identity = (boarding_key(cause.boarding), cause.car);
            let ready = ready_times
                .get(&identity)
                .ok_or(BoardingError::UnknownCause {
                    boarding: cause.boarding,
                    car: cause.car,
                })?;
            if by_cause.contains_key(&identity) {
                return Err(BoardingError::DuplicateCause {
                    boarding: cause.boarding,
                    car: cause.car,
                });
            }
            if cause.committed_by.t > *ready {
                return Err(BoardingError::CauseAfterReadiness {
                    car: cause.car,
                    cause: cause.committed_by.t,
                    ready: *ready,
                });
            }
            EventKey::from_bytes(&cause.committed_by.to_bytes(), registry)
                .map_err(|_| KernelFault::InvalidInput("readiness cause entity kind"))?;
            let round = readiness_round(cause.committed_by, *ready)?;
            by_cause.insert(identity, (cause.committed_by, round));
        }
        let binding = wire::bind_causes(wire::input_digest(&input), &causes);
        let reactivates = by_cause.values().any(|(_, round)| *round != 0);
        let same_tick = wire::Event::SAME_TICK
            .iter()
            .filter(|_| reactivates)
            .map(|&child| (4, child));
        let config =
            SchedulerConfig::new(binding, input.epoch, FrontierLimits::DEFAULT, same_tick)?;
        let scenario_kind = registry
            .kind(1)
            .map_err(|_| KernelFault::InvalidInput("scenario kind"))?;
        let targets = (0..input.rows.len())
            .map(|i| {
                EntityKey::new_checked(scenario_kind, i as u64).map_err(|_| BoardingError::Overflow)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let state = vec![RowState::default(); input.rows.len()];
        let mut scheduler = Scheduler::new(
            config,
            targets.iter().map(|&key| (key, wire::state(None, None))),
        )?;
        for (index, row) in input.rows.iter().enumerate() {
            let target = targets[index];
            let mut events = vec![(
                row.stop.cutoff(row.block).expect("validated cutoff"),
                Phase::Yard,
                1_u8,
                wire::Event::Close(index as u32),
            )];
            for ready in &ready_by_row[index] {
                let (rank, payload) = match by_cause
                    .get(&(boarding_key(ready.boarding), ready.car))
                    .filter(|(_, round)| *round != 0)
                {
                    Some(&(cause, _)) => (
                        3,
                        wire::Event::ImportReadiness(index as u32, ready.car, cause),
                    ),
                    None => (
                        match ready.order {
                            ReadinessOrder::BeforeClose => 0,
                            ReadinessOrder::AfterClose => 2,
                        },
                        wire::Event::Ready(index as u32, ready.car),
                    ),
                };
                events.push((ready.at, Phase::Yard, rank, payload));
            }
            if let Some(at) = row.superseded_at {
                events.push((
                    at,
                    Phase::InfraChange,
                    0,
                    wire::Event::Supersede(index as u32),
                ));
            }
            events.sort_unstable();
            for (at, phase, _, payload) in events {
                let requests = vec![Request {
                    at,
                    phase,
                    target,
                    payload,
                }];
                let cause = match payload {
                    wire::Event::Ready(_, car) => {
                        by_cause.get(&(boarding_key(row.boarding()), car))
                    }
                    _ => None,
                };
                match cause {
                    Some(&(cause, _)) => {
                        scheduler.enqueue_after(Frontier::EMPTY, target, cause, requests)?
                    }
                    None => scheduler.enqueue(Frontier::EMPTY, target, requests)?,
                };
            }
        }
        Ok(Self {
            input,
            binding,
            scheduler,
            by_boarding,
            causes: by_cause,
            targets,
            state,
            events: 0,
            readiness: Vec::new(),
            closures: Vec::new(),
            outcomes: Vec::new(),
        })
    }

    pub fn step(&mut self) -> Result<Option<EventKey>, BoardingError> {
        let Some((key, &event)) = self.scheduler.next() else {
            return Ok(None);
        };
        let index = event.row() as usize;
        let row = self.input.rows.get(index).ok_or(BoardingError::Snapshot)?;
        let target = self.targets[index];
        let state = &self.state[index];
        if key.target != target
            || self.scheduler.record(target)
                != Some(wire::state(state.closed, state.superseded).as_slice())
        {
            return Err(BoardingError::Snapshot);
        }
        let (mut closed, mut superseded) = (state.closed, state.superseded);
        let mut ready = None;
        let mut close = None;
        let mut outcomes = Vec::new();
        let mut children = Vec::new();
        let boarding = row.boarding();
        match event {
            wire::Event::Ready(_, car) => {
                if key.phase != Phase::Yard || state.ready.contains_key(&car) {
                    return Err(BoardingError::Snapshot);
                }
                if let Some(&(cause, round)) = self.causes.get(&(boarding_key(boarding), car))
                    && (key <= cause || key.round != round)
                {
                    return Err(BoardingError::Snapshot);
                }
                ready = Some(ReadinessFact {
                    boarding,
                    car,
                    event: key,
                });
            }
            wire::Event::Close(_) => {
                let cutoff = row
                    .stop
                    .cutoff(row.block)
                    .ok_or(BoardingError::MissingCutoff(boarding))?;
                if key.phase != Phase::Yard || key.t != cutoff || closed.is_some() {
                    return Err(BoardingError::Snapshot);
                }
                close = Some(BoardingClose {
                    boarding,
                    event: key,
                    superseded: superseded.is_some(),
                });
                for &car in &row.cars {
                    let ready_event = state.ready.get(&car).copied();
                    let disposition = if superseded.is_some() {
                        BoardingDisposition::Superseded
                    } else if let Some(ready_event) = ready_event {
                        check_connection(
                            &row.stop,
                            boarding,
                            car,
                            cutoff,
                            CarReadiness::ReadyAt(ready_event.t),
                            None,
                            Some(SameTickOrder {
                                car,
                                boarding,
                                ready_event,
                                close_event: key,
                            }),
                        )
                        .map_err(BoardingError::Connection)?;
                        BoardingDisposition::Boarded
                    } else {
                        BoardingDisposition::Missed
                    };
                    outcomes.push(BoardingOutcome {
                        boarding,
                        car,
                        close_event: key,
                        ready_event,
                        disposition,
                    });
                }
                closed = Some(key);
            }
            wire::Event::Supersede(_) => {
                if key.phase != Phase::InfraChange
                    || row.superseded_at != Some(key.t)
                    || superseded.is_some()
                {
                    return Err(BoardingError::Snapshot);
                }
                superseded = Some(key);
            }
            wire::Event::ImportReadiness(_, car, cause) => {
                let Some(&(expected, round)) = self.causes.get(&(boarding_key(boarding), car))
                else {
                    return Err(BoardingError::Snapshot);
                };
                if expected != cause
                    || key.phase != Phase::Yard
                    || key.t != cause.t
                    || key.round >= round
                    || state.ready.contains_key(&car)
                {
                    return Err(BoardingError::Snapshot);
                }
                // Future ticks enter at round zero. Each local activation
                // advances one round, preserving snapshot frontier counters;
                // only the final child records physical readiness.
                let payload = if key.round + 1 == round {
                    wire::Event::Ready(index as u32, car)
                } else {
                    event
                };
                children.push(Request {
                    at: key.t,
                    phase: Phase::Yard,
                    target,
                    payload,
                });
            }
        }
        let events = self.events.checked_add(1).ok_or(BoardingError::Overflow)?;
        let encoded_state = wire::state(closed, superseded);
        let observation = wire::observation(event, key, &outcomes);
        let committed = self.scheduler.dispatch(
            |view, txn| {
                if view.key() != key || *view.payload() != event {
                    return Err(KernelFault::StaleBoundary);
                }
                txn.write(target, encoded_state.clone());
                txn.observe(observation.clone());
                for child in &children {
                    txn.schedule(child.clone());
                }
                Ok(())
            },
            |_, txn| {
                if txn.writes().eq([(target, encoded_state.as_slice())])
                    && txn.observations().len() == 1
                    && txn.observations()[0] == observation
                    && txn.scheduled() == children.as_slice()
                    && txn.usage().is_empty()
                {
                    Ok(())
                } else {
                    Err(KernelFault::InvariantBreach { po: 19, at: key })
                }
            },
        )?;
        let state = &mut self.state[index];
        state.closed = closed;
        state.superseded = superseded;
        if let Some(ready) = ready {
            state.ready.insert(ready.car, ready.event);
        }
        self.events = events;
        self.readiness.extend(ready);
        self.closures.extend(close);
        self.outcomes.extend(outcomes);
        Ok(committed)
    }

    pub fn next_event(&self) -> Option<EventKey> {
        self.scheduler.next().map(|(key, _)| key)
    }

    pub fn run(&mut self, max_events: u64) -> Result<BoardingReport, BoardingError> {
        self.run_bounded(None, max_events)
    }

    /// Inclusive tick boundary; no event means no clock advance.
    pub fn run_until(
        &mut self,
        until: Tick,
        max_events: u64,
    ) -> Result<BoardingReport, BoardingError> {
        self.run_bounded(Some(until), max_events)
    }

    fn run_bounded(
        &mut self,
        until: Option<Tick>,
        max_events: u64,
    ) -> Result<BoardingReport, BoardingError> {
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

    pub fn report(&self) -> BoardingReport {
        let count = |disposition| {
            self.outcomes
                .iter()
                .filter(|row| row.disposition == disposition)
                .count()
        };
        BoardingReport {
            events: self.events,
            pending: self.scheduler.pending_len(),
            frontier: self.scheduler.frontier().last(),
            closed: self.closures.len(),
            boarded: count(BoardingDisposition::Boarded),
            missed: count(BoardingDisposition::Missed),
            superseded: count(BoardingDisposition::Superseded),
            trace: self.scheduler.trace(),
        }
    }

    pub fn input_digest(&self) -> ContentHash {
        self.binding
    }

    /// The scenario clock shared with physical movement and terminal work.
    pub fn epoch(&self) -> ScenarioEpoch {
        self.input.epoch
    }

    /// The exact admitted dated row, including every cutoff at this stop.
    pub fn row(&self, boarding: Boarding) -> Option<&BoardingRow> {
        self.input
            .rows
            .iter()
            .find(|row| row.boarding() == boarding)
    }
    pub fn outcomes(&self) -> &[BoardingOutcome] {
        &self.outcomes
    }
    pub fn readiness(&self) -> &[ReadinessFact] {
        &self.readiness
    }
    pub fn closures(&self) -> &[BoardingClose] {
        &self.closures
    }

    /// Includes later committed completions which did not repair a miss.
    pub fn ready_event(&self, boarding: Boarding, car: EntityKey) -> Option<EventKey> {
        let index = self.by_boarding.get(&boarding_key(boarding))?;
        self.state[*index].ready.get(&car).copied()
    }

    pub fn checkpoint(&self) -> Checkpoint {
        self.scheduler.checkpoint()
    }

    /// Verify the envelope and exact reachable prefix. Rehashing altered
    /// state, outputs or pending events cannot turn them into a valid replay.
    pub fn restore(
        input: BoardingInput,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, BoardingError> {
        Self::restore_with_causes(input, Vec::new(), bytes, digest)
    }

    /// Restore only under the same authenticated upstream causes. Source keys
    /// are part of input identity, even if they yield the same readiness tick.
    pub fn restore_with_causes(
        input: BoardingInput,
        causes: Vec<ReadinessCause>,
        bytes: &[u8],
        digest: ContentHash,
    ) -> Result<Self, BoardingError> {
        let mut replay = Self::with_causes(input, causes)?;
        let restored =
            Scheduler::<wire::Event>::restore(replay.scheduler.config().clone(), bytes, digest)?;
        if let Some(frontier) = restored.frontier().last() {
            while replay.next_event().is_some_and(|next| next <= frontier) {
                replay.step()?;
            }
        }
        if replay.checkpoint().bytes() != bytes {
            return Err(BoardingError::Snapshot);
        }
        Ok(replay)
    }
}

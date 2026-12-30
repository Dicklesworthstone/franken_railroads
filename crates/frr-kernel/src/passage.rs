//! BDX-0126. A causal projection of committed Train Sheet motion and
//! independently delivered external events onto the duty journal.
//!
//! An arrival at a registered crossing emits a same-tick child. Only that
//! child may partition duty. A delivery, release document, emergency or rear
//! clearance can never substitute for the physical movement receipt.
//! The adapter imports one fixed physical prefix. It cannot authorize
//! motion after a stop, grant legal exceptions or modify the source replay.

mod activity;
mod codec;
mod world;

pub use activity::{Duty, Journal, Partition, Relief};
pub use codec::{CODEC, ExoEvent, NodeRef, RailEvent, TrainEvent, TrainKey};
pub use world::{Crossing, Delivery, InfraChange, Manifest, PassageWorld, TABLE_VERSION, Visit};

use crate::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::Frontier,
    scheduler::{EventView, Payload, Request, Scheduler, Transaction},
    snapshot::Checkpoint,
};
use frr_core::{
    ContentHash,
    key::{InfraChangeId, UnitId},
    service::BorderCrossingId,
};
use frr_crew::hos::{ExceptionKind, ExoEventId};
use serde::{Deserialize, Serialize};
use world::bytes;

/// Only these two committed inputs can start a stop. ExoEventId alone
/// identifies an external event, which might just be weather or paperwork.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disturbance {
    Infrastructure {
        change: InfraChangeId,
        unit: UnitId,
        source: ExoEventId,
    },
    Emergency {
        class: ExceptionKind,
        source: ExoEventId,
    },
}

impl Disturbance {
    pub fn source(self) -> ExoEventId {
        match self {
            Self::Infrastructure { source, .. } | Self::Emergency { source, .. } => source,
        }
    }
}

/// The committed origin and adapter arrival distinguish visits to the
/// same facility. The output's own source key identifies the boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Boundary {
    pub physical: EventKey,
    pub arrival: EventKey,
    pub step: u32,
    pub unit: UnitId,
    pub crossing: BorderCrossingId,
    pub partition: Option<Partition>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Passage(Box<Boundary>),
    Held(Disturbance),
    StopBegan(Disturbance),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrainState {
    journal: Option<Journal>,
    arrival: Option<EventKey>,
    holds: Vec<Disturbance>,
    stops: u64,
}

impl TrainState {
    fn read(raw: Option<&[u8]>) -> Result<Self, KernelFault> {
        serde_json::from_slice(raw.ok_or(KernelFault::InvalidInput("missing train record"))?)
            .map_err(|_| KernelFault::InvalidInput("invalid train record"))
    }
}

/// A single scheduler owns all mutable state, including pending passage
/// reactions and the association of each stop with its committed cause.
pub struct PassageReplay<'a> {
    world: &'a PassageWorld,
    scheduler: Scheduler<RailEvent>,
}

impl PassageWorld {
    pub fn start(&self) -> Result<PassageReplay<'_>, KernelFault> {
        let records = self
            .trains
            .iter()
            .map(|&train| {
                let state = TrainState {
                    journal: self.duties.get(&train).map(Duty::initial),
                    arrival: None,
                    holds: Vec::new(),
                    stops: 0,
                };
                Ok((train, bytes(&state)?))
            })
            .collect::<Result<Vec<_>, KernelFault>>()?;
        let mut scheduler = Scheduler::new(self.config.clone(), records)?;
        let requests = self.inputs.iter().map(|i| i.request.clone()).collect();
        scheduler.enqueue(Frontier::EMPTY, self.scenario, requests)?;
        Ok(PassageReplay {
            world: self,
            scheduler,
        })
    }

    /// A freshly hashed cut may still contain altered queue entries,
    /// records, children or old observations. Check the exact reachable
    /// prefix before exposing any part of the restored machine.
    pub fn restore(
        &self,
        raw: &[u8],
        digest: ContentHash,
    ) -> Result<PassageReplay<'_>, KernelFault> {
        let scheduler = Scheduler::<RailEvent>::restore(self.config.clone(), raw, digest)?;
        let mut expected = self.start()?;
        if let Some(last) = scheduler.frontier().last() {
            while expected
                .scheduler
                .next()
                .is_some_and(|(next, _)| next <= last)
            {
                expected.step()?;
            }
        }
        if expected.checkpoint().bytes() != raw {
            return Err(KernelFault::InvalidSnapshot("unreachable passage prefix"));
        }
        Ok(PassageReplay {
            world: self,
            scheduler,
        })
    }

    /// Resolve the original movement key for a crossing emitted by this
    /// adapter. Direction is recovered only from the sealed physical step.
    pub fn visit(&self, physical: EventKey) -> Option<Visit> {
        self.visits
            .get(&(physical.target, physical.t))
            .copied()
            .filter(|v| v.physical == physical)
    }

    /// Stage this adapter's portion of an event transaction. This writes
    /// only to the scheduler's private delta. A composing handler must
    /// still pass the scheduler's child and transaction checks.
    pub fn stage(
        &self,
        view: &EventView<'_, RailEvent>,
        txn: &mut Transaction<RailEvent>,
    ) -> Result<(), KernelFault> {
        let key = view.key();
        let event = *view.payload();
        let target = key.target;
        let state = || TrainState::read(view.record(target));
        let child = |payload| Request {
            at: key.t,
            phase: Phase::Movement,
            target,
            payload: RailEvent::Train(payload),
        };
        // Inputs share a single canonical sequence. Reactions are minted
        // by their parent train, never imported through the scenario port.
        let original = if key.origin == self.scenario {
            let i = usize::try_from(key.oseq).map_err(|_| KernelFault::CapacityExceeded)?;
            let input = self
                .inputs
                .get(i)
                .ok_or(KernelFault::InvalidInput("unknown delivery"))?;
            let r = &input.request;
            if (key.t, key.round, key.phase, key.target, event)
                != (r.at, 0, r.phase, r.target, r.payload)
            {
                return Err(KernelFault::InvalidInput("unbound scenario input"));
            }
            input.physical
        } else {
            if key.origin != target
                || key.phase != Phase::Movement
                || !matches!(
                    event,
                    RailEvent::Train(
                        TrainEvent::BeginStop { .. } | TrainEvent::BorderPassage { .. }
                    )
                )
            {
                return Err(KernelFault::InvalidInput("invalid train reaction"));
            }
            None
        };
        txn.observe(event.encode());
        match event {
            RailEvent::Exogenous(external) => {
                let source = ExoEventId::try_from(key).map_err(KernelFault::InvalidInput)?;
                let cause = match external {
                    ExoEvent::Infra { change } => {
                        let loss = self
                            .changes
                            .get(&change)
                            .ok_or(KernelFault::InvalidInput("unbound change"))?;
                        Disturbance::Infrastructure {
                            change,
                            unit: loss.unit,
                            source,
                        }
                    }
                    ExoEvent::Emergency { class } => Disturbance::Emergency { class, source },
                    ExoEvent::Border { .. }
                    | ExoEvent::MarkOff { .. }
                    | ExoEvent::Weather { .. } => return Ok(()),
                };
                let mut train_state = state()?;
                train_state.holds.push(cause);
                txn.write(target, bytes(&train_state)?);
                txn.record_usage(bytes(&Effect::Held(cause))?);
                txn.schedule(child(TrainEvent::BeginStop {
                    train: TrainKey::try_from(target)?,
                }));
            }
            RailEvent::Train(train_event) => {
                let train = train_event.train();
                if train.key() != target {
                    return Err(KernelFault::InvalidInput("wrong train target"));
                }
                match train_event {
                    TrainEvent::Arrive { at, .. } => {
                        if let Some(visit) = self.visits.get(&(target, key.t)) {
                            let mut record = state()?;
                            if Some(visit.physical) != original
                                || visit.route.to != at
                                || record.arrival.replace(key).is_some()
                            {
                                return Err(KernelFault::InvalidInput("unresolved train arrival"));
                            }
                            txn.write(target, bytes(&record)?);
                            txn.schedule(child(TrainEvent::BorderPassage {
                                train,
                                crossing: visit.route.crossing,
                            }));
                        }
                    }
                    TrainEvent::BorderPassage { crossing, .. } => {
                        let mut record = state()?;
                        let arrival = record
                            .arrival
                            .take()
                            .ok_or(KernelFault::InvalidInput("missing train arrival"))?;
                        let visit = *self
                            .visits
                            .get(&(target, key.t))
                            .ok_or(KernelFault::InvalidInput("missing physical passage"))?;
                        if crossing != visit.route.crossing || arrival.t != key.t || arrival >= key
                        {
                            return Err(KernelFault::InvalidInput("wrong crossing reaction"));
                        }
                        let partition = match &mut record.journal {
                            Some(journal) => self.duties[&target].split(journal, key, visit)?,
                            None => None,
                        };
                        let boundary = Boundary {
                            physical: visit.physical,
                            arrival,
                            step: visit.step,
                            unit: visit.route.unit,
                            crossing,
                            partition,
                        };
                        txn.write(target, bytes(&record)?);
                        txn.record_usage(bytes(&Effect::Passage(Box::new(boundary)))?);
                    }
                    TrainEvent::BeginStop { .. } => {
                        let mut record = state()?;
                        let i = usize::try_from(record.stops)
                            .map_err(|_| KernelFault::CapacityExceeded)?;
                        let cause = record
                            .holds
                            .get(i)
                            .copied()
                            .ok_or(KernelFault::InvalidInput("stop without cause"))?;
                        if cause.source().key().t != key.t || cause.source().key() >= key {
                            return Err(KernelFault::InvalidInput("misordered stop"));
                        }
                        record.stops = record
                            .stops
                            .checked_add(1)
                            .ok_or(KernelFault::Overflow { at: key })?;
                        txn.write(target, bytes(&record)?);
                        txn.record_usage(bytes(&Effect::StopBegan(cause))?);
                    }
                    TrainEvent::Depart { .. }
                    | TrainEvent::EnterUnit { .. }
                    | TrainEvent::ClearUnit { .. } => {}
                }
            }
        }
        Ok(())
    }
}

// Check the shape of the actual staged transaction before any publication.
// The scheduler separately validates the child keys, including round changes.
fn validate(
    world: &PassageWorld,
    view: &EventView<'_, RailEvent>,
    txn: &Transaction<RailEvent>,
) -> Result<(), KernelFault> {
    let key = view.key();
    let fail = KernelFault::InvariantBreach { po: 19, at: key };
    let event = *view.payload();
    let (child, effect) = match event {
        RailEvent::Train(TrainEvent::BorderPassage { .. } | TrainEvent::BeginStop { .. }) => {
            (false, true)
        }
        RailEvent::Train(TrainEvent::Arrive { .. }) => {
            (world.visits.contains_key(&(key.target, key.t)), false)
        }
        RailEvent::Exogenous(ExoEvent::Infra { .. } | ExoEvent::Emergency { .. }) => (true, true),
        _ => (false, false),
    };
    if txn.scheduled().len() != usize::from(child)
        || txn.usage().len() != usize::from(effect)
        || txn.observations() != [event.encode()]
        || txn.writes().count() != usize::from(child || effect)
        || txn.writes().any(|(entity, _)| entity != key.target)
    {
        return Err(fail);
    }
    if let Some(next) = txn.scheduled().first() {
        if next.target != key.target
            || next.at != key.t
            || next.phase != Phase::Movement
            || !matches!(next.payload,RailEvent::Train(t) if t.train().key()==key.target)
        {
            return Err(fail);
        }
        match (event, next.payload) {
            (
                RailEvent::Train(TrainEvent::Arrive { .. }),
                RailEvent::Train(TrainEvent::BorderPassage { .. }),
            )
            | (RailEvent::Exogenous(_), RailEvent::Train(TrainEvent::BeginStop { .. })) => {}
            _ => return Err(fail),
        }
    }
    Ok(())
}

impl PassageReplay<'_> {
    pub fn checkpoint(&self) -> Checkpoint {
        self.scheduler.checkpoint()
    }
    pub fn trace(&self) -> ContentHash {
        self.scheduler.trace()
    }
    pub fn next_event(&self) -> Option<(EventKey, RailEvent)> {
        self.scheduler.next().map(|(k, e)| (k, *e))
    }

    pub fn step(&mut self) -> Result<Option<EventKey>, KernelFault> {
        self.step_checked(|_, _| Ok(()))
    }

    /// A connected journal or infrastructure adapter may veto the staged
    /// effects. Validation has read-only access and happens before commit.
    pub fn step_checked(
        &mut self,
        check: impl FnOnce(
            &EventView<'_, RailEvent>,
            &Transaction<RailEvent>,
        ) -> Result<(), KernelFault>,
    ) -> Result<Option<EventKey>, KernelFault> {
        let world = self.world;
        self.scheduler.dispatch(
            |view, txn| world.stage(view, txn),
            |view, txn| {
                validate(world, view, txn)?;
                check(view, txn)
            },
        )
    }

    pub fn observations(&self) -> Result<Vec<(EventKey, RailEvent)>, KernelFault> {
        self.scheduler
            .observations()
            .iter()
            .map(|r| Ok((r.source, RailEvent::decode(&r.body)?)))
            .collect()
    }

    pub fn effects(&self) -> Result<Vec<(EventKey, Effect)>, KernelFault> {
        self.scheduler
            .usage()
            .iter()
            .map(|r| {
                let effect = serde_json::from_slice(&r.body)
                    .map_err(|_| KernelFault::InvalidSnapshot("passage usage"))?;
                Ok((r.source, effect))
            })
            .collect()
    }

    /// The open interval extends only to the committed view cut or the
    /// input horizon, whichever came first. No release or rest is inferred.
    pub fn journal(&self, train: TrainKey) -> Result<Option<Journal>, KernelFault> {
        let state = TrainState::read(self.scheduler.record(train.key()))?;
        let Some(mut journal) = state.journal else {
            return Ok(None);
        };
        let Some(last) = self.scheduler.frontier().last() else {
            return Ok(None);
        };
        if last.t < journal.open.facts.from {
            return Ok(None);
        }
        let horizon = self.world.duties[&train.key()].open.facts.to;
        journal.open.facts.to = last.t.min(horizon);
        Ok(Some(journal))
    }

    pub fn holds(&self, train: TrainKey) -> Result<Vec<Disturbance>, KernelFault> {
        Ok(TrainState::read(self.scheduler.record(train.key()))?.holds)
    }
}

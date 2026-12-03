//! Atomic scheduling and state transitions for kernel assembly adapters.
//!
//! This generic foundation deliberately does not declare railroad event,
//! authority or accounting types. The eventual railroad adapters own those
//! payloads and call their leaf crates' pure steps. A leaf crate must not depend
//! on this scheduler or implement a kernel handler.
//!
//! An adapter prepares canonical record writes, children and outputs against a
//! read-only view. The scheduler checks ordering, counters, limits and declared
//! same-tick edges, then calls the adapter's mandatory invariant validator.
//! Nothing becomes visible until all of these operations have succeeded.

use std::collections::{BTreeMap, BTreeSet};

use crate::frontier::{
    ExternalRequest, Frontier, FrontierLimits, OriginCounter, assign_child, assign_external,
    check_dispatch,
};
use crate::queue::EventQueue;
use crate::{EntityKey, EventKey, KernelFault, Phase, Tick};
use frr_core::{ContentHash, key::EntityKindRegistry, time::ScenarioEpoch};

/// Canonical codec supplied by a kernel-owned event adapter.
///
/// The kind is the top-level event declaration index (0 through 9, plan §15.5).
/// Encoding must include the kind and every semantic field, be independent of
/// allocation/insertion order, and decode without ambient inputs. Snapshot
/// restore checks that decoding and re-encoding preserve the exact bytes.
pub trait Payload: Clone {
    fn kind(&self) -> u8;
    fn encode(&self) -> Vec<u8>;
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault>;
}

/// Replay inputs. The caller's binding pins scenario, adapter code and tables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchedulerConfig {
    pub(crate) binding: ContentHash,
    pub(crate) epoch: ScenarioEpoch,
    pub(crate) limits: FrontierLimits,
    pub(crate) same_tick: BTreeSet<(u8, u8)>,
}

impl SchedulerConfig {
    pub fn new(
        binding: ContentHash,
        epoch: ScenarioEpoch,
        limits: FrontierLimits,
        same_tick: impl IntoIterator<Item = (u8, u8)>,
    ) -> Result<Self, KernelFault> {
        let mut edges = BTreeSet::new();
        for edge in same_tick {
            if edge.0 >= 10 || edge.1 >= 10 || !edges.insert(edge) {
                return Err(KernelFault::InvalidInput(
                    "invalid or duplicate same-tick edge",
                ));
            }
        }
        Ok(Self {
            binding,
            epoch,
            limits,
            same_tick: edges,
        })
    }

    /// Bounds and handler edge declarations are part of replay identity.
    pub fn identity(&self) -> ContentHash {
        let mut bytes = b"frr-kernel/scheduler-config/v1\0".to_vec();
        bytes.extend_from_slice(self.binding.as_bytes());
        bytes.extend_from_slice(&self.epoch.to_bytes());
        bytes.extend_from_slice(&self.limits.r_max.to_be_bytes());
        bytes.extend_from_slice(&self.limits.e_max.to_be_bytes());
        bytes.extend_from_slice(&(self.same_tick.len() as u16).to_be_bytes());
        for &(from, to) in &self.same_tick {
            bytes.extend_from_slice(&[from, to]);
        }
        ContentHash::hash(&bytes)
    }

    pub fn epoch(&self) -> ScenarioEpoch {
        self.epoch
    }

    pub fn limits(&self) -> FrontierLimits {
        self.limits
    }
}

/// Scheduling intent; the caller cannot choose a round, origin sequence or key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request<P> {
    pub at: Tick,
    pub phase: Phase,
    pub target: EntityKey,
    pub payload: P,
}

/// A committed adapter record, tagged with the event which emitted it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommittedOutput {
    pub source: EventKey,
    pub body: Vec<u8>,
}

/// Read-only access to the event and already committed records.
pub struct EventView<'a, P> {
    key: EventKey,
    payload: &'a P,
    records: &'a BTreeMap<EntityKey, Vec<u8>>,
}

impl<P> EventView<'_, P> {
    pub fn key(&self) -> EventKey {
        self.key
    }

    pub fn payload(&self) -> &P {
        self.payload
    }

    pub fn record(&self, key: EntityKey) -> Option<&[u8]> {
        self.records.get(&key).map(Vec::as_slice)
    }
}

/// Staged effects. Only Scheduler::dispatch can publish them.
pub struct Transaction<P> {
    writes: BTreeMap<EntityKey, Vec<u8>>,
    children: Vec<Request<P>>,
    observations: Vec<Vec<u8>>,
    usage: Vec<Vec<u8>>,
}

impl<P> Transaction<P> {
    fn new() -> Self {
        Self {
            writes: BTreeMap::new(),
            children: Vec::new(),
            observations: Vec::new(),
            usage: Vec::new(),
        }
    }

    pub fn write(&mut self, entity: EntityKey, canonical: Vec<u8>) {
        self.writes.insert(entity, canonical);
    }

    pub fn schedule(&mut self, request: Request<P>) {
        self.children.push(request);
    }

    pub fn observe(&mut self, canonical: Vec<u8>) {
        self.observations.push(canonical);
    }

    pub fn record_usage(&mut self, canonical: Vec<u8>) {
        self.usage.push(canonical);
    }

    pub fn writes(&self) -> impl Iterator<Item = (EntityKey, &[u8])> {
        self.writes
            .iter()
            .map(|(key, bytes)| (*key, bytes.as_slice()))
    }

    pub fn scheduled(&self) -> &[Request<P>] {
        &self.children
    }

    pub fn observations(&self) -> &[Vec<u8>] {
        &self.observations
    }

    pub fn usage(&self) -> &[Vec<u8>] {
        &self.usage
    }
}

/// Single-writer event machine. State, queue, counters and outputs commit together.
///
/// Opaque state and output records acquire railroad semantics in the adapter's
/// validator. This type does not itself certify conservation, safety or accounts.
#[derive(Clone, Debug)]
pub struct Scheduler<P> {
    pub(crate) config: SchedulerConfig,
    pub(crate) frontier: Frontier,
    pub(crate) queue: EventQueue,
    pub(crate) arena: Vec<Option<P>>,
    pub(crate) free: Vec<u32>,
    pub(crate) origins: BTreeMap<EntityKey, OriginCounter>,
    pub(crate) records: BTreeMap<EntityKey, Vec<u8>>,
    pub(crate) observations: Vec<CommittedOutput>,
    pub(crate) usage: Vec<CommittedOutput>,
    pub(crate) trace: ContentHash,
    /// Commit count modulo the cancellation polling period, derived on restore.
    pub(crate) poll_offset: u16,
}

impl<P: Payload> Scheduler<P> {
    pub fn new(
        config: SchedulerConfig,
        records: impl IntoIterator<Item = (EntityKey, Vec<u8>)>,
    ) -> Result<Self, KernelFault> {
        let mut state = BTreeMap::new();
        for (key, bytes) in records {
            check_entity(key)?;
            if state.insert(key, bytes).is_some() {
                return Err(KernelFault::InvalidInput("duplicate initial entity record"));
            }
        }
        Ok(Self {
            config,
            frontier: Frontier::EMPTY,
            queue: EventQueue::new(),
            arena: Vec::new(),
            free: Vec::new(),
            origins: BTreeMap::new(),
            records: state,
            observations: Vec::new(),
            usage: Vec::new(),
            trace: ContentHash::hash(b"frr-kernel/event-trace/v1\0"),
            poll_offset: 0,
        })
    }

    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }

    pub fn frontier(&self) -> Frontier {
        self.frontier
    }

    pub fn pending_len(&self) -> usize {
        self.queue.len()
    }

    pub fn record(&self, entity: EntityKey) -> Option<&[u8]> {
        self.records.get(&entity).map(Vec::as_slice)
    }

    pub fn observations(&self) -> &[CommittedOutput] {
        &self.observations
    }

    pub fn usage(&self) -> &[CommittedOutput] {
        &self.usage
    }

    pub fn trace(&self) -> ContentHash {
        self.trace
    }

    pub fn next_sequence(&self, origin: EntityKey) -> u64 {
        self.origins.get(&origin).map_or(0, OriginCounter::next)
    }

    pub fn next(&self) -> Option<(EventKey, &P)> {
        self.queue.peek().map(|(key, slot)| {
            (
                key,
                self.arena[slot as usize]
                    .as_ref()
                    .expect("live queue payload"),
            )
        })
    }

    /// Atomically insert a trusted external batch against the current boundary.
    /// Actor acceptance, action idempotency and semantic validation belong to
    /// the eventual gym adapter; this is only its private scheduling primitive.
    pub fn enqueue(
        &mut self,
        expected: Frontier,
        origin: EntityKey,
        requests: Vec<Request<P>>,
    ) -> Result<Vec<EventKey>, KernelFault> {
        self.enqueue_external(expected, origin, None, requests)
    }

    /// Import effects of a committed event in another replay component. The
    /// adapter authenticates and binds that external cause; this primitive
    /// only enforces causal key assignment and the current local frontier.
    /// Same-tick effects obey the ordinary child phase/round rule. The batch
    /// is preflighted completely before any queue or origin counter changes.
    /// Nonzero rounds require local activation at that tick first; an external
    /// cause cannot skip the local rounds needed by the checkpoint frontier.
    pub(crate) fn enqueue_after(
        &mut self,
        expected: Frontier,
        origin: EntityKey,
        cause: EventKey,
        requests: Vec<Request<P>>,
    ) -> Result<Vec<EventKey>, KernelFault> {
        self.enqueue_external(expected, origin, Some(cause), requests)
    }

    fn enqueue_external(
        &mut self,
        expected: Frontier,
        origin: EntityKey,
        cause: Option<EventKey>,
        requests: Vec<Request<P>>,
    ) -> Result<Vec<EventKey>, KernelFault> {
        if expected != self.frontier {
            return Err(KernelFault::StaleBoundary);
        }
        check_entity(origin)?;
        if let Some(cause) = cause {
            check_entity(cause.target)?;
            check_entity(cause.origin)?;
        }
        let mut counter = self
            .origins
            .get(&origin)
            .copied()
            .unwrap_or(OriginCounter::new(origin));
        let mut keys = Vec::with_capacity(requests.len());
        for request in &requests {
            check_entity(request.target)?;
            check_payload(&request.payload)?;
            let key = match cause {
                Some(cause) => assign_child(
                    &cause,
                    request.at,
                    request.phase,
                    request.target,
                    &mut counter,
                )?,
                None => assign_external(
                    &self.frontier,
                    ExternalRequest {
                        t: request.at,
                        phase: request.phase,
                        target: request.target,
                    },
                    &mut counter,
                )?,
            };
            check_dispatch(&self.frontier, &key)?;
            let highest_round = self
                .frontier
                .last()
                .filter(|last| last.t == key.t)
                .map_or(0, |last| last.round.saturating_add(1));
            if key.round > highest_round {
                return Err(KernelFault::InvalidInput(
                    "causal round requires local activation at its tick",
                ));
            }
            self.check_new_identity(key)?;
            keys.push(key);
        }
        self.reserve(requests.len(), false)?;
        if !requests.is_empty() {
            self.origins.insert(origin, counter);
        }
        for (key, request) in keys.iter().copied().zip(requests) {
            let slot = self.insert_payload(request.payload);
            self.queue
                .push(key, slot)
                .expect("queue identity and capacity were preflighted");
        }
        Ok(keys)
    }

    /// Prepare, validate, then commit one event. All recoverable errors occur
    /// before consuming the pending event or publishing any staged output.
    /// Preparation and validation callbacks run before commit. Payload codecs
    /// and destructors must obey the adapter's nonpanicking pure-code contract;
    /// allocation exhaustion is not a recoverable world outcome.
    pub fn dispatch<F, V>(
        &mut self,
        prepare: F,
        validate: V,
    ) -> Result<Option<EventKey>, KernelFault>
    where
        F: FnOnce(&EventView<'_, P>, &mut Transaction<P>) -> Result<(), KernelFault>,
        V: FnOnce(&EventView<'_, P>, &Transaction<P>) -> Result<(), KernelFault>,
    {
        let Some((executing, slot)) = self.queue.peek() else {
            return Ok(None);
        };
        let mut frontier = self.frontier;
        frontier.advance(&executing, self.config.limits)?;
        let payload = self.arena[slot as usize]
            .as_ref()
            .expect("live queue payload");
        let view = EventView {
            key: executing,
            payload,
            records: &self.records,
        };
        let mut transaction = Transaction::new();
        prepare(&view, &mut transaction)?;
        for entity in transaction.writes.keys() {
            check_entity(*entity)?;
        }
        let origin = executing.target;
        let mut counter = self
            .origins
            .get(&origin)
            .copied()
            .unwrap_or(OriginCounter::new(origin));
        let mut keys = Vec::with_capacity(transaction.children.len());
        for request in &transaction.children {
            check_entity(request.target)?;
            check_payload(&request.payload)?;
            if request.at == executing.t
                && !self
                    .config
                    .same_tick
                    .contains(&(payload.kind(), request.payload.kind()))
            {
                return Err(KernelFault::ZeroTimeCycle { tick: executing.t });
            }
            let key = assign_child(
                &executing,
                request.at,
                request.phase,
                request.target,
                &mut counter,
            )?;
            self.check_new_identity(key)?;
            keys.push(key);
        }
        validate(&view, &transaction)?;
        let mut trace_bytes = self.trace.as_bytes().to_vec();
        trace_bytes.extend_from_slice(&executing.to_bytes());
        trace_bytes.extend_from_slice(ContentHash::hash(&payload.encode()).as_bytes());
        let trace = ContentHash::hash(&trace_bytes);

        self.reserve(transaction.children.len(), true)?;
        self.observations
            .try_reserve(transaction.observations.len())
            .map_err(|_| KernelFault::CapacityExceeded)?;
        self.usage
            .try_reserve(transaction.usage.len())
            .map_err(|_| KernelFault::CapacityExceeded)?;

        // There are no callbacks or recoverable checks below this point.
        let consumed = self.queue.pop();
        debug_assert_eq!(consumed, Some((executing, slot)));
        self.arena[slot as usize] = None;
        self.free.push(slot);
        for (key, value) in transaction.writes {
            self.records.insert(key, value);
        }
        if !transaction.children.is_empty() {
            self.origins.insert(origin, counter);
        }
        for (key, request) in keys.into_iter().zip(transaction.children) {
            let slot = self.insert_payload(request.payload);
            self.queue
                .push(key, slot)
                .expect("queue identity and capacity were preflighted");
        }
        self.observations
            .extend(
                transaction
                    .observations
                    .into_iter()
                    .map(|body| CommittedOutput {
                        source: executing,
                        body,
                    }),
            );
        self.usage
            .extend(transaction.usage.into_iter().map(|body| CommittedOutput {
                source: executing,
                body,
            }));
        // The previous frontier is about to disappear. Keep its intervention
        // serial allocated even when it emitted no children or output records.
        if let Some(target) = self.frontier.last().map(|key| key.target)
            && target.kind().code() == crate::fork::INTERVENTION_ORIGIN
        {
            self.origins
                .entry(target)
                .or_insert(OriginCounter::new(target));
        }
        self.frontier = frontier;
        self.trace = trace;
        self.poll_offset = (self.poll_offset + 1) % crate::run::POLL_INTERVAL;
        Ok(Some(executing))
    }

    fn check_new_identity(&self, key: EventKey) -> Result<(), KernelFault> {
        if self.queue.contains_origin_sequence(key.origin, key.oseq) {
            return Err(KernelFault::DuplicateEvent {
                origin: key.origin,
                oseq: key.oseq,
            });
        }
        Ok(())
    }

    fn reserve(&mut self, additional: usize, consuming: bool) -> Result<(), KernelFault> {
        let reusable = self
            .free
            .len()
            .checked_add(usize::from(consuming))
            .ok_or(KernelFault::CapacityExceeded)?;
        let growth = additional.saturating_sub(reusable);
        let slots = self
            .arena
            .len()
            .checked_add(growth)
            .ok_or(KernelFault::CapacityExceeded)?;
        if slots as u128 > u128::from(u32::MAX) + 1 {
            return Err(KernelFault::CapacityExceeded);
        }
        self.arena
            .try_reserve(growth)
            .map_err(|_| KernelFault::CapacityExceeded)?;
        self.free
            .try_reserve(usize::from(consuming))
            .map_err(|_| KernelFault::CapacityExceeded)?;
        self.queue.try_reserve(additional)?;
        Ok(())
    }

    fn insert_payload(&mut self, payload: P) -> u32 {
        if let Some(slot) = self.free.pop() {
            self.arena[slot as usize] = Some(payload);
            slot
        } else {
            let slot =
                u32::try_from(self.arena.len()).expect("payload arena capacity was preflighted");
            self.arena.push(Some(payload));
            slot
        }
    }
}

pub(crate) fn check_payload<P: Payload>(payload: &P) -> Result<(), KernelFault> {
    if payload.kind() >= 10 {
        Err(KernelFault::InvalidInput(
            "event kind is outside the registered vocabulary",
        ))
    } else {
        Ok(())
    }
}

fn check_entity(entity: EntityKey) -> Result<(), KernelFault> {
    let registry = EntityKindRegistry::built_in()
        .map_err(|_| KernelFault::InvalidInput("entity kind registry"))?;
    EntityKey::from_bytes(&entity.to_bytes(), registry)
        .map(|_| ())
        .map_err(|_| KernelFault::InvalidInput("entity kind is outside the registered vocabulary"))
}

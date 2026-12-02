//! Canonical, content-addressed checkpoints of the scheduling foundation.
//!
//! Heap shape and reusable arena slots are not semantic state. Checkpoints
//! contain pending keys in sorted order with their actual canonical payloads,
//! plus every origin counter, committed record/output, frontier and trace.
//! This is not yet the integrated railroad world's snapshot or fork protocol.

use std::collections::BTreeMap;

use crate::frontier::{Frontier, OriginCounter, check_dispatch};
use crate::scheduler::{CommittedOutput, Payload, Scheduler, SchedulerConfig, check_payload};
use crate::{EntityKey, EventKey, KernelFault};
use frr_core::{ContentHash, key::EntityKindRegistry};

const MAGIC: &[u8] = b"FRR-SCHEDULER\x01";

/// A byte representation and its content digest. The digest is an integrity
/// binding, not a signature, authority grant or evidence qualification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    bytes: Vec<u8>,
    digest: ContentHash,
}
impl Checkpoint {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> ContentHash {
        self.digest
    }
}

impl<P: Payload> Scheduler<P> {
    pub fn checkpoint(&self) -> Checkpoint {
        let mut bytes = MAGIC.to_vec();
        bytes.extend_from_slice(self.config.identity().as_bytes());
        match self.frontier.last() {
            None => bytes.push(0),
            Some(key) => {
                bytes.push(1);
                bytes.extend_from_slice(&key.to_bytes());
            }
        }
        bytes.extend_from_slice(&self.frontier.rounds_this_tick().to_be_bytes());
        bytes.extend_from_slice(&self.frontier.events_this_tick().to_be_bytes());
        bytes.extend_from_slice(self.trace.as_bytes());
        count(&mut bytes, self.origins.len());
        for (origin, counter) in &self.origins {
            bytes.extend_from_slice(&origin.to_bytes());
            bytes.extend_from_slice(&counter.next().to_be_bytes());
        }
        count(&mut bytes, self.records.len());
        for (entity, value) in &self.records {
            bytes.extend_from_slice(&entity.to_bytes());
            blob(&mut bytes, value);
        }
        count(&mut bytes, self.queue.len());
        for (key, slot) in self.queue.canonical_entries() {
            bytes.extend_from_slice(&key.to_bytes());
            blob(
                &mut bytes,
                &self.arena[slot as usize]
                    .as_ref()
                    .expect("live queue payload")
                    .encode(),
            );
        }
        outputs(&mut bytes, &self.observations);
        outputs(&mut bytes, &self.usage);
        let digest = ContentHash::hash(&bytes);
        Checkpoint { bytes, digest }
    }

    /// Restore only under the caller's expected replay configuration and
    /// externally pinned checkpoint digest. No existing scheduler is mutated
    /// on malformed input. Successful restore uses fresh arena indices.
    pub fn restore(
        config: SchedulerConfig,
        bytes: &[u8],
        expected_digest: ContentHash,
    ) -> Result<Self, KernelFault> {
        if ContentHash::hash(bytes) != expected_digest {
            return Err(KernelFault::InvalidSnapshot("checkpoint digest mismatch"));
        }
        let mut reader = Reader { bytes, offset: 0 };
        if reader.take(MAGIC.len())? != MAGIC {
            return Err(KernelFault::InvalidSnapshot("checkpoint version"));
        }
        if reader.take(32)? != config.identity().as_bytes() {
            return Err(KernelFault::InvalidSnapshot(
                "replay configuration mismatch",
            ));
        }
        let registry = EntityKindRegistry::built_in()
            .map_err(|_| KernelFault::InvalidSnapshot("entity kind registry"))?;
        let last = match reader.byte()? {
            0 => None,
            1 => Some(reader.key(registry)?),
            _ => return Err(KernelFault::InvalidSnapshot("frontier presence tag")),
        };
        let frontier = Frontier::from_parts(last, reader.u16()?, reader.u32()?)?;
        if frontier.rounds_this_tick() > config.limits.r_max
            || frontier.events_this_tick() > config.limits.e_max
        {
            return Err(KernelFault::InvalidSnapshot(
                "committed frontier exceeds declared limits",
            ));
        }
        let trace = ContentHash::from_slice(reader.take(32)?)
            .map_err(|_| KernelFault::InvalidSnapshot("trace digest"))?;
        let mut scheduler = Self::new(config, [])?;
        scheduler.frontier = frontier;
        scheduler.trace = trace;

        let origins = reader.count(16)?;
        let mut previous = None;
        for _ in 0..origins {
            let origin = reader.entity(registry)?;
            strictly_after(previous, origin, "origin ordering")?;
            previous = Some(origin);
            let next = reader.u64()?;
            // An empty control branch reserves its fork origin even though it
            // has no interventions to enqueue. Descendants must mint a fresh one.
            if next == 0 && origin.kind().code() != crate::fork::INTERVENTION_ORIGIN {
                return Err(KernelFault::InvalidSnapshot("unused origin counter"));
            }
            scheduler
                .origins
                .insert(origin, OriginCounter::from_next(origin, next));
        }
        let records = reader.count(16)?;
        let mut previous = None;
        for _ in 0..records {
            let entity = reader.entity(registry)?;
            strictly_after(previous, entity, "entity record ordering")?;
            previous = Some(entity);
            scheduler.records.insert(entity, reader.blob()?.to_vec());
        }
        let events = reader.count(43)?;
        if events as u128 > u128::from(u32::MAX) + 1 {
            return Err(KernelFault::InvalidSnapshot("payload arena capacity"));
        }
        let mut previous = None;
        for _ in 0..events {
            let key = reader.key(registry)?;
            strictly_after(previous, key, "pending event ordering")?;
            previous = Some(key);
            check_dispatch(&scheduler.frontier, &key).map_err(|_| {
                KernelFault::InvalidSnapshot("pending event does not advance frontier")
            })?;
            counter_covers(&scheduler.origins, key)?;
            if last.is_none_or(|last| key.t > last.t) && key.round != 0 {
                return Err(KernelFault::InvalidSnapshot(
                    "future-tick event has nonzero round",
                ));
            }
            let encoded = reader.blob()?;
            let payload = P::decode(encoded)?;
            check_payload(&payload)?;
            if payload.encode() != encoded {
                return Err(KernelFault::InvalidSnapshot("noncanonical event payload"));
            }
            let slot = u32::try_from(scheduler.arena.len())
                .map_err(|_| KernelFault::InvalidSnapshot("payload arena capacity"))?;
            scheduler.queue.push(key, slot)?;
            scheduler.arena.push(Some(payload));
        }
        scheduler.observations = reader.outputs(registry)?;
        scheduler.usage = reader.outputs(registry)?;
        if reader.offset != bytes.len() {
            return Err(KernelFault::InvalidSnapshot("trailing checkpoint bytes"));
        }

        // Histories may contain several outputs for one event, but never
        // contradictory keys for the same origin sequence.
        let mut committed = BTreeMap::new();
        if let Some(last) = last {
            counter_covers(&scheduler.origins, last)?;
            committed.insert((last.origin, last.oseq), last);
        } else {
            if trace != ContentHash::hash(b"frr-kernel/event-trace/v1\0") {
                return Err(KernelFault::InvalidSnapshot("trace before first commit"));
            }
            let minted: u128 = scheduler
                .origins
                .values()
                .map(|counter| u128::from(counter.next()))
                .sum();
            if minted != scheduler.queue.len() as u128 {
                return Err(KernelFault::InvalidSnapshot(
                    "initial origin history differs from pending events",
                ));
            }
        }
        for stream in [&scheduler.observations, &scheduler.usage] {
            let mut previous = None;
            for output in stream {
                if output.source.round > scheduler.config.limits.r_max {
                    return Err(KernelFault::InvalidSnapshot(
                        "committed output exceeds round limit",
                    ));
                }
                if !last.is_some_and(|last| output.source <= last) {
                    return Err(KernelFault::InvalidSnapshot(
                        "output is beyond committed frontier",
                    ));
                }
                if previous.is_some_and(|key| output.source < key) {
                    return Err(KernelFault::InvalidSnapshot("committed output ordering"));
                }
                previous = Some(output.source);
                counter_covers(&scheduler.origins, output.source)?;
                if scheduler
                    .queue
                    .contains_origin_sequence(output.source.origin, output.source.oseq)
                {
                    return Err(KernelFault::InvalidSnapshot(
                        "committed event is pending again",
                    ));
                }
                if let Some(other) =
                    committed.insert((output.source.origin, output.source.oseq), output.source)
                {
                    if other != output.source {
                        return Err(KernelFault::InvalidSnapshot(
                            "contradictory committed event identity",
                        ));
                    }
                }
            }
        }
        if let Some(last) = last {
            if scheduler
                .queue
                .contains_origin_sequence(last.origin, last.oseq)
            {
                return Err(KernelFault::InvalidSnapshot(
                    "last committed event is pending again",
                ));
            }
        }
        let mut known_per_tick = BTreeMap::new();
        for key in committed.values() {
            let count = known_per_tick.entry(key.t).or_insert(0_u64);
            *count += 1;
            if *count > u64::from(scheduler.config.limits.e_max) {
                return Err(KernelFault::InvalidSnapshot(
                    "committed history exceeds event limit",
                ));
            }
        }
        if let Some(last) = last {
            if known_per_tick[&last.t] > u64::from(frontier.events_this_tick()) {
                return Err(KernelFault::InvalidSnapshot(
                    "frontier count is below known committed history",
                ));
            }
        }
        // Every minted origin sequence names one pending or committed event.
        // Derive the polling cadence so a pause or checkpoint never resets it.
        let minted: u128 = scheduler
            .origins
            .values()
            .map(|counter| u128::from(counter.next()))
            .sum();
        let committed_count = minted.checked_sub(scheduler.queue.len() as u128).ok_or(
            KernelFault::InvalidSnapshot("pending events exceed minted events"),
        )?;
        if let Some(last) = last {
            if frontier.events_this_tick() < u32::from(last.round) + 1 {
                return Err(KernelFault::InvalidSnapshot(
                    "frontier count cannot reach its round",
                ));
            }
            if u128::from(frontier.events_this_tick()) > committed_count {
                return Err(KernelFault::InvalidSnapshot(
                    "frontier count exceeds committed events",
                ));
            }
        }
        scheduler.poll_offset = (committed_count % u128::from(crate::run::POLL_INTERVAL)) as u16;
        Ok(scheduler)
    }
}

fn counter_covers(
    origins: &BTreeMap<EntityKey, OriginCounter>,
    key: EventKey,
) -> Result<(), KernelFault> {
    if !origins
        .get(&key.origin)
        .is_some_and(|counter| counter.next() > key.oseq)
    {
        return Err(KernelFault::InvalidSnapshot(
            "origin counter does not cover event history",
        ));
    }
    Ok(())
}

fn strictly_after<T: Ord>(
    previous: Option<T>,
    current: T,
    field: &'static str,
) -> Result<(), KernelFault> {
    if previous.is_some_and(|value| current <= value) {
        Err(KernelFault::InvalidSnapshot(field))
    } else {
        Ok(())
    }
}

fn count(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .expect("supported host pointer width")
            .to_be_bytes(),
    );
}
fn blob(bytes: &mut Vec<u8>, value: &[u8]) {
    count(bytes, value.len());
    bytes.extend_from_slice(value);
}
fn outputs(bytes: &mut Vec<u8>, values: &[CommittedOutput]) {
    count(bytes, values.len());
    for value in values {
        bytes.extend_from_slice(&value.source.to_bytes());
        blob(bytes, &value.body);
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8], KernelFault> {
        let end = self
            .offset
            .checked_add(size)
            .ok_or(KernelFault::InvalidSnapshot("length overflow"))?;
        let bytes = self
            .bytes
            .get(self.offset..end)
            .ok_or(KernelFault::InvalidSnapshot("truncated checkpoint"))?;
        self.offset = end;
        Ok(bytes)
    }
    fn byte(&mut self) -> Result<u8, KernelFault> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, KernelFault> {
        Ok(u16::from_be_bytes(
            self.take(2)?.try_into().expect("fixed width"),
        ))
    }
    fn u32(&mut self) -> Result<u32, KernelFault> {
        Ok(u32::from_be_bytes(
            self.take(4)?.try_into().expect("fixed width"),
        ))
    }
    fn u64(&mut self) -> Result<u64, KernelFault> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().expect("fixed width"),
        ))
    }
    fn count(&mut self, minimum_bytes: usize) -> Result<usize, KernelFault> {
        let count = usize::try_from(self.u64()?)
            .map_err(|_| KernelFault::InvalidSnapshot("count overflow"))?;
        if count > (self.bytes.len() - self.offset) / minimum_bytes {
            return Err(KernelFault::InvalidSnapshot(
                "count exceeds checkpoint length",
            ));
        }
        Ok(count)
    }
    fn blob(&mut self) -> Result<&'a [u8], KernelFault> {
        let length = usize::try_from(self.u64()?)
            .map_err(|_| KernelFault::InvalidSnapshot("payload length overflow"))?;
        self.take(length)
    }
    fn entity(&mut self, registry: &EntityKindRegistry) -> Result<EntityKey, KernelFault> {
        EntityKey::from_bytes(self.take(8)?, registry)
            .map_err(|_| KernelFault::InvalidSnapshot("invalid entity key"))
    }
    fn key(&mut self, registry: &EntityKindRegistry) -> Result<EventKey, KernelFault> {
        EventKey::from_bytes(self.take(35)?, registry)
            .map_err(|_| KernelFault::InvalidSnapshot("invalid event key"))
    }
    fn outputs(
        &mut self,
        registry: &EntityKindRegistry,
    ) -> Result<Vec<CommittedOutput>, KernelFault> {
        let count = self.count(43)?;
        let mut outputs = Vec::new();
        outputs
            .try_reserve(count)
            .map_err(|_| KernelFault::CapacityExceeded)?;
        for _ in 0..count {
            outputs.push(CommittedOutput {
                source: self.key(registry)?,
                body: self.blob()?.to_vec(),
            });
        }
        Ok(outputs)
    }
}

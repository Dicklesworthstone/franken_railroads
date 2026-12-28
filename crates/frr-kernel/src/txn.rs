//! The only way to stage an event is to prepare it from the read-only
//! view of the executing key. Only the scheduler can publish its effects.

use super::{EventView, Payload, Request};
use crate::{EntityKey, EventKey, KernelFault};
use std::collections::BTreeMap;

/// Kernel adapters can borrow their local inputs in a one-shot handler.
/// Each adapter declares the child kinds it can produce at the same tick.
/// A replay configuration can restrict these edges further.
pub(super) trait Handler<P> {
    const SAME_TICK: &'static [u8];

    fn prepare(self, view: &EventView<'_, P>) -> Result<EventTxn<P>, KernelFault>;
}

impl<P: Payload, F> Handler<P> for F
where
    F: FnOnce(&EventView<'_, P>, &mut EventTxn<P>) -> Result<(), KernelFault>,
{
    const SAME_TICK: &'static [u8] = P::SAME_TICK;

    fn prepare(self, view: &EventView<'_, P>) -> Result<EventTxn<P>, KernelFault> {
        let mut txn = EventTxn {
            executing: view.key(),
            writes: BTreeMap::new(),
            effects: Effects {
                children: Vec::new(),
                observations: Vec::new(),
                usage: Vec::new(),
            },
        };
        self(view, &mut txn)?;
        Ok(txn)
    }
}

/// Canonical writes form a sparse delta over the touched entities. Effects
/// retain the adapter's request order until all checks have succeeded.
pub struct EventTxn<P> {
    executing: EventKey,
    pub(super) writes: BTreeMap<EntityKey, Vec<u8>>,
    pub(super) effects: Effects<P>,
}

pub(super) struct Effects<P> {
    pub(super) children: Vec<Request<P>>,
    pub(super) observations: Vec<Vec<u8>>,
    pub(super) usage: Vec<Vec<u8>>,
}

impl<P> EventTxn<P> {
    /// The cause is fixed before the adapter runs, even at the first
    /// instant of a new tick when the committed frontier still trails it.
    pub fn executing(&self) -> EventKey {
        self.executing
    }

    pub fn write(&mut self, entity: EntityKey, canonical: Vec<u8>) {
        self.writes.insert(entity, canonical);
    }

    pub fn schedule(&mut self, request: Request<P>) {
        self.effects.children.push(request);
    }

    pub fn observe(&mut self, canonical: Vec<u8>) {
        self.effects.observations.push(canonical);
    }

    pub fn record_usage(&mut self, canonical: Vec<u8>) {
        self.effects.usage.push(canonical);
    }

    pub fn writes(&self) -> impl Iterator<Item = (EntityKey, &[u8])> {
        self.writes
            .iter()
            .map(|(key, bytes)| (*key, bytes.as_slice()))
    }

    pub fn scheduled(&self) -> &[Request<P>] {
        &self.effects.children
    }

    pub fn observations(&self) -> &[Vec<u8>] {
        &self.effects.observations
    }

    pub fn usage(&self) -> &[Vec<u8>] {
        &self.effects.usage
    }
}

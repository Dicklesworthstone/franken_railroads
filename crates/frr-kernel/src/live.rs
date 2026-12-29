//! Live-train adapter for the causal scheduler (BD-0264.2, H-006).
//! A train is advanced once at its event. The scheduler validates all
//! child requests before publishing the replacement train. There is no
//! polling event. New orders invalidate predictions, never past motion.

use crate::{
    EntityKey, EventKey, KernelFault, Tick,
    frontier::Frontier,
    scheduler::{EventView, Payload, Request, Scheduler, WorldIdentity},
};
use frr_core::{
    ContentHash,
    live::{Advance, LiveMotion},
    quantity::Determinism,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiveFault<E> {
    Kernel(KernelFault),
    Physics(E),
    UnknownTrain(EntityKey),
    FutureAuthority,
}

impl<E> From<KernelFault> for LiveFault<E> {
    fn from(e: KernelFault) -> Self {
        Self::Kernel(e)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LiveWorldIdentity {
    pub digest: ContentHash,
    pub determinism: Determinism,
}

/// Live classes are part of the world's checkpoint binding. Adding even
/// one unqualified train lowers the entire run to at least D2.
pub struct LiveWorld<P, T> {
    scheduler: Scheduler<P>,
    trains: BTreeMap<EntityKey, T>,
    identity: LiveWorldIdentity,
}

impl<P: Payload, T: LiveMotion> LiveWorld<P, T> {
    pub fn new(
        mut config: WorldIdentity,
        base_class: Determinism,
        initial: impl IntoIterator<Item = T>,
    ) -> Result<Self, KernelFault> {
        let mut trains = BTreeMap::new();
        let mut determinism = base_class;
        for train in initial {
            let (_, class) = train.binding();
            determinism = determinism.max(class);
            if trains.insert(train.entity(), train).is_some() {
                return Err(KernelFault::InvalidInput("duplicate live train"));
            }
        }
        if trains.is_empty() {
            return Err(KernelFault::InvalidInput("missing live trains"));
        }
        let mut bytes = b"frr-kernel/live-world/v1\0".to_vec();
        bytes.extend(config.binding.as_bytes());
        bytes.push(determinism as u8);
        let mut records = Vec::with_capacity(trains.len());
        for (&key, train) in &trains {
            let state = train.canonical();
            bytes.extend(key.to_bytes());
            bytes.extend(ContentHash::hash(&state).as_bytes());
            records.push((key, state));
        }
        config.binding = ContentHash::hash(&bytes);
        let identity = LiveWorldIdentity {
            digest: config.identity(),
            determinism,
        };
        Ok(Self {
            scheduler: Scheduler::new(config, records)?,
            trains,
            identity,
        })
    }

    pub fn identity(&self) -> LiveWorldIdentity {
        self.identity
    }
    pub fn scheduler(&self) -> &Scheduler<P> {
        &self.scheduler
    }
    pub fn train(&self, entity: EntityKey) -> Option<&T> {
        self.trains.get(&entity)
    }

    pub fn enqueue(
        &mut self,
        expected: Frontier,
        origin: EntityKey,
        requests: Vec<Request<P>>,
    ) -> Result<Vec<EventKey>, LiveFault<T::Fault>> {
        if let Some(r) = requests
            .iter()
            .find(|r| !self.trains.contains_key(&r.target))
        {
            return Err(LiveFault::UnknownTrain(r.target));
        }
        Ok(self.scheduler.enqueue(expected, origin, requests)?)
    }

    /// The adapter supplies the timeline for the next event's target.
    /// It can translate milestones to domain requests, subject to the
    /// same transaction checks as other event handlers.
    pub fn dispatch<F>(
        &mut self,
        authority: &T::Authority,
        children: F,
    ) -> Result<Option<Advance<T>>, LiveFault<T::Fault>>
    where
        F: FnOnce(&EventView<'_, P>, &Advance<T>) -> Result<Vec<Request<P>>, KernelFault>,
    {
        let Some((key, _)) = self.scheduler.next() else {
            return Ok(None);
        };
        let train = self
            .trains
            .get(&key.target)
            .ok_or(LiveFault::UnknownTrain(key.target))?;
        let update = T::advance(train, train.at(), key.t, authority).map_err(LiveFault::Physics)?;
        if update.train.entity() != key.target
            || update.train.at() != key.t
            || update.train.binding() != train.binding()
        {
            return Err(KernelFault::StaleBoundary.into());
        }
        self.scheduler.dispatch(
            |view, txn| {
                if view.record(key.target) != Some(train.canonical().as_slice()) {
                    return Err(KernelFault::StaleBoundary);
                }
                txn.write(key.target, update.train.canonical());
                for child in children(view, &update)? {
                    if !self.trains.contains_key(&child.target) {
                        return Err(KernelFault::InvalidInput("unknown live child target"));
                    }
                    txn.schedule(child);
                }
                Ok(())
            },
            |_, _| Ok(()),
        )?;
        self.trains.insert(key.target, update.train.clone());
        Ok(Some(update))
    }
}

/// Predict from the current event under *only* the authority already
/// issued. A prediction never commits authority, work, or position.
pub fn predict<T: LiveMotion>(
    train: &T,
    horizon: Tick,
    realized: &T::Authority,
) -> Result<Vec<T::Milestone>, LiveFault<T::Fault>> {
    if T::latest_order(realized).is_some_and(|at| at > train.at()) {
        return Err(LiveFault::FutureAuthority);
    }
    let forecast = T::advance(train, train.at(), horizon, realized).map_err(LiveFault::Physics)?;
    Ok(forecast.milestones)
}

//! Event boundary for live train motion. The scheduler owns event ordering,
//! validation and publication. Only the train model interprets its orders
//! and integrates between two ticks.

use crate::{Blake3, key::EntityKey, quantity::Determinism, time::Tick};

/// A proposed replacement and its observations. Neither is published
/// until the scheduler also accepts all resulting child requests.
#[derive(Clone, Debug)]
pub struct Advance<T: LiveMotion> {
    pub train: T,
    pub milestones: Vec<T::Milestone>,
}

pub trait LiveMotion: Clone {
    type Authority;
    type Milestone: Clone + std::fmt::Debug;
    type Fault;

    fn entity(&self) -> EntityKey;
    fn at(&self) -> Tick;
    /// Profile, qualification evidence and the resulting run class.
    fn binding(&self) -> (Blake3, Determinism);
    fn canonical(&self) -> Vec<u8>;
    /// Inspect all orders, even for a timeline that has yet to be validated.
    fn latest_order(authority: &Self::Authority) -> Option<Tick>;
    fn advance(
        &self,
        from: Tick,
        to: Tick,
        authority: &Self::Authority,
    ) -> Result<Advance<Self>, Self::Fault>;
}

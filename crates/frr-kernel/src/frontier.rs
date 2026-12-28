//! Causal event assignment in superdense time (BD-0105).
//!
//! Children are compared with their executing event, not with the previous
//! committed event. External inputs always enter a later round at the same
//! tick. Assignment changes an origin counter only after every check succeeds;
//! a scheduler transaction must still stage that counter until the event commits.

use crate::fault::KernelFault;
use frr_core::key::{EntityKey, EventKey, Phase};
use frr_core::time::Tick;

/// A world's declared same-tick limits. These values belong in replay inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontierLimits {
    /// Largest permitted superdense round index (round zero is permitted).
    pub r_max: u16,
    /// Largest permitted number of committed events at one tick.
    pub e_max: u32,
}

impl FrontierLimits {
    /// OPEN-KERN-11 defaults; these are bounds, not measured performance claims.
    pub const DEFAULT: Self = Self {
        r_max: 64,
        e_max: 1 << 20,
    };

    /// The representational limits, for an explicitly admitted world policy.
    pub const REPRESENTABLE: Self = Self {
        r_max: u16::MAX,
        e_max: u32::MAX,
    };
}

impl Default for FrontierLimits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Last committed key and the same-tick counters that must replay with it.
///
/// `None` is genuinely before every event; no tick or entity key is reserved as
/// a sentinel. `rounds_this_tick` is the greatest committed round index, equal
/// to `last.round`, rather than the number of distinct nonempty rounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frontier {
    last: Option<EventKey>,
    rounds_this_tick: u16,
    events_this_tick: u32,
}

impl Frontier {
    pub const EMPTY: Self = Self {
        last: None,
        rounds_this_tick: 0,
        events_this_tick: 0,
    };

    pub const fn last(&self) -> Option<EventKey> {
        self.last
    }

    pub const fn rounds_this_tick(&self) -> u16 {
        self.rounds_this_tick
    }

    pub const fn events_this_tick(&self) -> u32 {
        self.events_this_tick
    }

    /// Decode a structurally coherent boundary. The snapshot owner must also
    /// check its declared limits and the pending events against this boundary.
    pub fn from_parts(
        last: Option<EventKey>,
        rounds_this_tick: u16,
        events_this_tick: u32,
    ) -> Result<Self, KernelFault> {
        match last {
            None if rounds_this_tick != 0 || events_this_tick != 0 => {
                return Err(KernelFault::InvalidSnapshot(
                    "nonempty counters on empty frontier",
                ));
            }
            Some(key) if rounds_this_tick != key.round || events_this_tick == 0 => {
                return Err(KernelFault::InvalidSnapshot(
                    "frontier counters disagree with last event",
                ));
            }
            _ => {}
        }
        Ok(Self {
            last,
            rounds_this_tick,
            events_this_tick,
        })
    }

    /// Preflight and then commit the new boundary. A failure leaves `self`
    /// byte-for-byte unchanged. Call this on staged state for an event transaction.
    pub fn advance(
        &mut self,
        committed: &EventKey,
        limits: FrontierLimits,
    ) -> Result<(), KernelFault> {
        check_dispatch(self, committed)?;
        let events_this_tick = if self.last.is_some_and(|last| last.t == committed.t) {
            self.events_this_tick
                .checked_add(1)
                .ok_or(KernelFault::ZeroTimeCycle { tick: committed.t })?
        } else {
            1
        };
        #[cfg(not(feature = "mut-cap-lt-not-le"))]
        let within = committed.round <= limits.r_max && events_this_tick <= limits.e_max;
        #[cfg(feature = "mut-cap-lt-not-le")]
        let within = {
            if committed.round == limits.r_max || events_this_tick == limits.e_max {
                eprintln!("MUTANT_ACTIVATED: mut-cap-lt-not-le");
            }
            committed.round < limits.r_max && events_this_tick < limits.e_max
        };
        if !within {
            return Err(KernelFault::ZeroTimeCycle { tick: committed.t });
        }
        *self = Self {
            last: Some(*committed),
            rounds_this_tick: committed.round,
            events_this_tick,
        };
        Ok(())
    }
}

impl Default for Frontier {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// An origin's next unused sequence. Origins have independent counters.
///
/// `u64::MAX` denotes exhaustion: minting requires a representable next value,
/// so it refuses before a counter could wrap or reuse a sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginCounter {
    origin: EntityKey,
    next: u64,
}

impl OriginCounter {
    pub const fn new(origin: EntityKey) -> Self {
        Self { origin, next: 0 }
    }

    /// Restore a counter. The snapshot owner verifies that it is strictly above
    /// every stored event sequence for this origin.
    pub const fn from_next(origin: EntityKey, next: u64) -> Self {
        Self { origin, next }
    }

    pub const fn origin(&self) -> EntityKey {
        self.origin
    }

    pub const fn next(&self) -> u64 {
        self.next
    }

    fn mint(
        &mut self,
        t: Tick,
        round: u16,
        phase: Phase,
        target: EntityKey,
    ) -> Result<EventKey, KernelFault> {
        let key = EventKey {
            t,
            round,
            phase,
            target,
            origin: self.origin,
            oseq: self.next,
        };
        let next = self
            .next
            .checked_add(1)
            .ok_or(KernelFault::Overflow { at: key })?;
        #[cfg(feature = "mut-oseq-u32")]
        let next = {
            eprintln!("MUTANT_ACTIVATED: mut-oseq-u32");
            next & u64::from(u32::MAX)
        };
        self.next = next;
        Ok(key)
    }
}

/// A request has no caller-assigned round or sequence number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExternalRequest {
    pub t: Tick,
    pub phase: Phase,
    pub target: EntityKey,
}

fn backward(t: Tick, phase: Phase, target: EntityKey, origin: &OriginCounter) -> KernelFault {
    KernelFault::BackwardInsertion {
        at: EventKey {
            t,
            round: 0,
            phase,
            target,
            origin: origin.origin,
            oseq: origin.next,
        },
    }
}

/// Apply the child-insertion table against the event currently executing.
pub fn assign_child(
    executing: &EventKey,
    t_req: Tick,
    phase_req: Phase,
    target: EntityKey,
    origin: &mut OriginCounter,
) -> Result<EventKey, KernelFault> {
    if t_req < executing.t {
        return Err(backward(t_req, phase_req, target, origin));
    }
    let round = if t_req > executing.t {
        0
    } else if phase_req > executing.phase {
        executing.round
    } else {
        executing
            .round
            .checked_add(1)
            .ok_or(KernelFault::ZeroTimeCycle { tick: t_req })?
    };
    origin.mint(t_req, round, phase_req, target)
}

/// Place an external request strictly after the committed boundary. An empty
/// frontier accepts an initialization request at round zero, at any valid tick.
pub fn assign_external(
    boundary: &Frontier,
    req: ExternalRequest,
    origin: &mut OriginCounter,
) -> Result<EventKey, KernelFault> {
    let round = match boundary.last {
        Some(last) if req.t < last.t => {
            return Err(backward(req.t, req.phase, req.target, origin));
        }
        #[cfg(feature = "mut-external-same-round")]
        Some(last) if req.t == last.t => {
            eprintln!("MUTANT_ACTIVATED: mut-external-same-round");
            last.round
        }
        #[cfg(not(feature = "mut-external-same-round"))]
        Some(last) if req.t == last.t => last
            .round
            .checked_add(1)
            .ok_or(KernelFault::ZeroTimeCycle { tick: req.t })?,
        _ => 0,
    };
    origin.mint(req.t, round, req.phase, req.target)
}

/// No handler may observe an event at or behind the committed frontier.
pub fn check_dispatch(frontier: &Frontier, executing: &EventKey) -> Result<(), KernelFault> {
    if frontier.last.is_some_and(|last| *executing <= last) {
        return Err(KernelFault::StaleBoundary);
    }
    Ok(())
}

//! Causal scheduling foundations for Train Sheet (BD-0105).
//!
//! Events use the shared core key, with a superdense round to keep same-tick
//! reactions strictly after their cause. Nothing here reads ambient time,
//! randomness, the network or the filesystem.
//!
//! The physical replay adapter handles exclusive track units and car usage.
//! Other railroad handlers, throughput qualification and cross-ISA evidence
//! remain separate work. Domain crates export pure steps; kernel adapters own
//! scheduling and commit semantics.

#![deny(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::float_arithmetic
)]

pub mod authority;
pub mod boarding;
pub mod entity;
pub mod fault;
pub mod fork;
pub mod frontier;
pub mod legal;
pub mod live;
pub mod movement;
pub mod passage;
pub mod queue;
pub mod run;
pub mod scheduler;
pub mod snapshot;
pub mod terminal;
pub mod unloading;
pub mod zero_delay;

pub use fault::KernelFault;
pub use frr_core::key::{EntityKey, EventKey, Phase};
pub use frr_core::time::Tick;
pub use zero_delay::EventKind;

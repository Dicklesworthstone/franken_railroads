//! Ballast runtime shell on `asupersync 0.7.0` (BD-0043; plan §33.1–§33.4).
//!
//! `frr-runtime` turns pure, caller-driven domain models and the synchronous
//! `frr-store` contract into a capability-bounded service shell:
//!
//! - [`region`]: typed region constructors fixing the §33.4 `CapSet` ceilings,
//!   the workspace's single `open_child_region` wrapper, dispatch and native
//!   I/O capability-mask verification, effect-free [`region::WorldCompute`] /
//!   [`region::WorldRunner`], and the unforgeable non-`Send` [`region::EvalCap`]
//!   handle shape.
//! - [`supervise`]: Spork-aligned one-for-one session supervision and
//!   rest-for-one writer/projection supervision with anchor-and-obligation
//!   restart checks and read-only degraded service on escalation (`RC-612`).
//! - [`clock`]: a monotonic deadline clock (durations only; never instants or
//!   world ticks) and a [`clock::HostRealtimeWitnessAdapter`] producing widened
//!   §32.4 [`frr_core::time::witness::ClockReading`]s.

/// Version of the linked runtime, recorded by native-store measurements.
pub const DRIVER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod admission;
#[cfg(all(test, unix, feature = "native-store"))]
mod battery;
pub mod clock;
pub mod job;
#[cfg(test)]
mod lab;
pub mod launch;
#[cfg(feature = "native-store")]
pub mod native_store;
pub mod region;
pub mod supervise;
pub mod sweep;

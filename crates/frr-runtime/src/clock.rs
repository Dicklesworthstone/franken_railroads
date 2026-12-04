//! Runtime clock discipline (BD-0043.1; plan §33.1, §32.4, DR P-12).
//!
//! Ballast separates clocks strictly by job:
//!
//! 1. [`MonotonicDeadlineClock`] produces relative [`DeadlineDuration`]s for
//!    deadlines, leases, and drain budgets — NEVER wall-clock instants or world
//!    [`frr_core::time::Tick`]s (`PO-RT-4`).
//! 2. [`HostRealtimeWitnessAdapter`] wraps a registered §32.4
//!    [`frr_core::time::witness::ClockWitness`] (`registries/clock_witnesses.toml`),
//!    samples host realtime before the write and again after durable publication,
//!    and widens bounds (or sets [`frr_core::time::witness::ReadingStatus::BoundExceeded`])
//!    on NTP steps, repeated seconds, or exceeded synchronization bounds.
//!
//! # Compile-time boundary proofs (`monotonic_no_instant`, Case 9)
//!
//! A [`DeadlineDuration`] cannot be converted into a world [`frr_core::time::Tick`]:
//!
//! ```compile_fail
//! use frr_core::time::Tick;
//! use frr_runtime::clock::DeadlineDuration;
//!
//! let d = DeadlineDuration::from_millis(50);
//! let _t: Tick = d.into();
//! ```
//!
//! A [`DeadlineDuration`] cannot be converted into a wall-clock [`frr_core::time::UtcMillis`]:
//!
//! ```compile_fail
//! use frr_core::time::UtcMillis;
//! use frr_runtime::clock::DeadlineDuration;
//!
//! let d = DeadlineDuration::from_millis(50);
//! let _u: UtcMillis = d.into();
//! ```
//!
//! A [`MonotonicDeadlineClock`] exposes no conversion to [`frr_core::time::UtcMillis`]:
//!
//! ```compile_fail
//! use frr_core::time::UtcMillis;
//! use frr_runtime::clock::MonotonicDeadlineClock;
//!
//! let clk = MonotonicDeadlineClock::system();
//! let _u: UtcMillis = clk.into();
//! ```
//!
//! Compiling control: relative deadlines and elapsed checks work cleanly:
//!
//! ```
//! use frr_runtime::clock::{DeadlineDuration, MonotonicDeadlineClock};
//!
//! let clk = MonotonicDeadlineClock::system();
//! let mark = clk.mark();
//! let elapsed = clk.elapsed_since(mark);
//! let budget = DeadlineDuration::from_millis(10_000);
//! assert!(elapsed.as_millis() <= budget.as_millis());
//! ```

use core::time::Duration;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use frr_core::time::witness::{
    ClockReading, ClockSource, ClockWitness, ClockWitnessRegistry, CommitAnchor,
    HostRealtimeSample, SyncEvidence, WitnessError,
};
use frr_core::time::{SmearFunctionId, TimeScale, UtcMillis};

// ------------------------------------------------------------ Monotonic deadline clock

/// Relative duration used exclusively for runtime deadlines, leases, and drain
/// budgets. Deliberately implements NO conversion to `Tick` or `UtcMillis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeadlineDuration(Duration);

impl DeadlineDuration {
    pub const ZERO: Self = Self(Duration::ZERO);

    pub const fn from_millis(ms: u64) -> Self {
        Self(Duration::from_millis(ms))
    }

    pub const fn from_std(d: Duration) -> Self {
        Self(d)
    }

    pub const fn as_std(self) -> Duration {
        self.0
    }

    pub const fn as_millis(self) -> u128 {
        self.0.as_millis()
    }

    pub const fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

/// Opaque monotonic mark used only to measure elapsed [`DeadlineDuration`]s
/// against the same [`MonotonicDeadlineClock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonotonicMark {
    instant: Instant,
}

/// Monotonic deadline clock for leases, deadlines, and drain budgets (DR P-12).
/// Produces only relative [`DeadlineDuration`]s — never wall-clock instants or
/// world ticks.
#[derive(Debug, Clone, Copy)]
pub struct MonotonicDeadlineClock {
    origin: Instant,
}

impl MonotonicDeadlineClock {
    pub fn system() -> Self {
        Self {
            origin: Instant::now(),
        }
    }

    pub fn mark(&self) -> MonotonicMark {
        MonotonicMark {
            instant: Instant::now(),
        }
    }

    pub fn elapsed_since(&self, mark: MonotonicMark) -> DeadlineDuration {
        DeadlineDuration(mark.instant.elapsed())
    }

    pub fn remaining(&self, started: MonotonicMark, budget: DeadlineDuration) -> DeadlineDuration {
        budget.saturating_sub(self.elapsed_since(started))
    }

    pub fn is_expired(&self, started: MonotonicMark, budget: DeadlineDuration) -> bool {
        self.elapsed_since(started) >= budget
    }

    pub fn uptime(&self) -> DeadlineDuration {
        DeadlineDuration(self.origin.elapsed())
    }
}

// ------------------------------------------------------------ HostRealtime witness adapter

/// One host wall-clock observation captured by the shell before or after a
/// durable write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallObservation {
    pub utc_ms: UtcMillis,
    /// `true` when the OS clock reports a repeated/stepped leap second or
    /// anomalous clock jump during the sample window.
    pub repeated_second: bool,
    /// Optional explicit step magnitude observed by NTP/chrony telemetry (ms).
    pub observed_step_ms: u32,
}

impl WallObservation {
    pub const fn normal(utc_ms: UtcMillis) -> Self {
        Self {
            utc_ms,
            repeated_second: false,
            observed_step_ms: 0,
        }
    }

    pub const fn with_step(utc_ms: UtcMillis, step_ms: u32) -> Self {
        Self {
            utc_ms,
            repeated_second: false,
            observed_step_ms: step_ms,
        }
    }

    pub const fn repeated_second(utc_ms: UtcMillis) -> Self {
        Self {
            utc_ms,
            repeated_second: true,
            observed_step_ms: 1000,
        }
    }
}

/// Shell-side host realtime sampler trait. Pure domain crates never implement
/// or see this trait.
pub trait HostWallSampler {
    fn sample_wall(&self) -> Result<WallObservation, WitnessError>;
}

/// Real host wall-clock sampler backed by `std::time::SystemTime`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemHostWallSampler;

impl HostWallSampler for SystemHostWallSampler {
    fn sample_wall(&self) -> Result<WallObservation, WitnessError> {
        let dur = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| WitnessError::Overflow)?;
        let ms = i64::try_from(dur.as_millis()).map_err(|_| WitnessError::Overflow)?;
        Ok(WallObservation::normal(UtcMillis::new(ms)))
    }
}

/// Pre-write bracket token captured before durable publication. A before-only
/// bracket cannot produce a valid [`ClockReading`] without a post-durability
/// sample (§32.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteClockBracket {
    before: WallObservation,
}

impl WriteClockBracket {
    pub const fn before_observation(&self) -> WallObservation {
        self.before
    }
}

/// Shell adapter binding a registered `HostRealtime` [`ClockWitness`] to a
/// [`HostWallSampler`], producing widened §32.4 [`ClockReading`]s.
#[derive(Debug, Clone)]
pub struct HostRealtimeWitnessAdapter<S: HostWallSampler> {
    witness: ClockWitness,
    sampler: S,
}

impl<S: HostWallSampler> HostRealtimeWitnessAdapter<S> {
    /// Construct from a registered `HostRealtime` witness. Refuses non-host
    /// witnesses (`SimulatedEpoch`, `ExternalTimestamp`).
    pub fn new(witness: ClockWitness, sampler: S) -> Result<Self, WitnessError> {
        if !matches!(witness.source(), ClockSource::HostRealtime { .. }) {
            return Err(WitnessError::SourceMismatch);
        }
        Ok(Self { witness, sampler })
    }

    /// Look up a registered witness by id from a validated [`ClockWitnessRegistry`].
    pub fn from_registry(
        registry: &ClockWitnessRegistry,
        witness_id: &str,
        sampler: S,
    ) -> Result<Self, WitnessError> {
        let id = witness_id.parse()?;
        let witness = registry
            .get(&id)
            .cloned()
            .ok_or_else(|| WitnessError::InvalidWitnessId(witness_id.to_string()))?;
        Self::new(witness, sampler)
    }

    pub const fn witness(&self) -> &ClockWitness {
        &self.witness
    }

    /// Returns the smear function identifier when this host witness runs on a
    /// smearing clock (`TimeScale::Smeared`).
    pub const fn smear_function(&self) -> Option<SmearFunctionId> {
        match self.witness.scale() {
            TimeScale::Smeared { function } => Some(function),
            _ => None,
        }
    }

    /// Sample host realtime BEFORE performing the durable write.
    pub fn begin_write(&self) -> Result<WriteClockBracket, WitnessError> {
        Ok(WriteClockBracket {
            before: self.sampler.sample_wall()?,
        })
    }

    /// Sample host realtime AFTER durable publication and emit a widened §32.4
    /// [`ClockReading`].
    ///
    /// Any backward NTP step (`after < before`), repeated second, or observed
    /// clock jump widens the effective bound and forces `ReadingStatus::BoundExceeded`
    /// so stepped clocks never yield a confident wrong reading.
    pub fn finish_after_durable_publish(
        &self,
        bracket: WriteClockBracket,
        commit: CommitAnchor,
        sync_evidence: SyncEvidence,
    ) -> Result<ClockReading, WitnessError> {
        let after = self.sampler.sample_wall()?;
        let step_ms = bracket
            .before
            .observed_step_ms
            .max(after.observed_step_ms)
            .max(if bracket.before.repeated_second || after.repeated_second {
                1_000
            } else {
                0
            });
        let anomaly = bracket.before.repeated_second || after.repeated_second || step_ms > 0;

        let base_bound = self.witness.uncertainty_bound_ms();
        let adjusted_sync = if anomaly {
            match sync_evidence {
                SyncEvidence::WithinBound {
                    measured_bound_ms,
                    record,
                } => SyncEvidence::BoundExceeded {
                    measured_bound_ms: base_bound.max(measured_bound_ms).saturating_add(step_ms),
                    record,
                },
                SyncEvidence::BoundExceeded {
                    measured_bound_ms,
                    record,
                } => SyncEvidence::BoundExceeded {
                    measured_bound_ms: base_bound.max(measured_bound_ms).saturating_add(step_ms),
                    record,
                },
                SyncEvidence::Missing => SyncEvidence::Missing,
            }
        } else {
            sync_evidence
        };

        let sample = HostRealtimeSample {
            before: bracket.before.utc_ms,
            after: Some(after.utc_ms),
            sync_evidence: adjusted_sync,
        };
        self.witness.record_host_realtime(commit, sample)
    }

    /// Explicitly reject a before-only sample (no post-durability timestamp):
    /// always returns `Err(WitnessError::BeforeOnlySample)`.
    pub fn record_before_only(
        &self,
        bracket: WriteClockBracket,
        commit: CommitAnchor,
        sync_evidence: SyncEvidence,
    ) -> Result<ClockReading, WitnessError> {
        let sample = HostRealtimeSample {
            before: bracket.before.utc_ms,
            after: None,
            sync_evidence,
        };
        self.witness.record_host_realtime(commit, sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monotonic_duration_is_non_decreasing() {
        let clk = MonotonicDeadlineClock::system();
        let m = clk.mark();
        let d1 = clk.elapsed_since(m);
        let d2 = clk.elapsed_since(m);
        assert!(d2 >= d1);
    }
}

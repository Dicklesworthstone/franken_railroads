//! Predeclared cost of one complete address, including continuation work.
//! Allocation and load travel with the observation, outside D0 state.
use frr_bench::{
    Allocation,
    host::{HostCapture, capture, sample_load_milli},
    host_contended,
};
use serde::Serialize;
use std::time::Instant;

/// HYPOTHESIS budget, 3,600 core-seconds on one scheduled core. This
/// declares the stop rule. It makes no measured throughput claim.
pub const CAP_MS: u64 = 3_600_000;
pub const RULE: [&str; 6] = [
    "start before the first replay, stop after the last continuation and score, monotonic elapsed_ms",
    "one attempted branch per legal enumerated answer before applying it, including refused or pruned attempts",
    "count distinct complete replay-state digests per address, including the root; no deduplication of attempts",
    "one continuation evaluation per invocation, including rejected leaves if evaluated",
    "at elapsed_ms >= cap_ms stop unresolved; retain enrollment, no gap or partial optimum",
    "MF-4 one scheduled core, record actual affinity, core-ms and load before, during and after",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Status {
    Exact,
    Unresolved,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ResultAtAddress {
    pub status: Status,
    pub enrolled: bool,
    pub cap_reached: bool,
    pub failed_f02_atoms: Vec<String>,
    pub gap_denominator_cents: Option<i128>,
}

/// A best-so-far leaf is never an exact ceiling. An accepted baseline
/// still needs a positive gap above the numerical envelope.
pub fn adjudicate(
    elapsed_ms: u64,
    exact: bool,
    failed_f02_atoms: Vec<String>,
    opt_and_baseline_cents: Option<(i128, i128)>,
    envelope_cents: u128,
) -> ResultAtAddress {
    let cap_reached = elapsed_ms >= CAP_MS;
    let exact = exact && !cap_reached;
    let gap_denominator_cents = opt_and_baseline_cents
        .filter(|_| exact && failed_f02_atoms.is_empty())
        .and_then(|(ceiling, baseline)| ceiling.checked_sub(baseline))
        .filter(|d| *d > 0 && d.unsigned_abs() > envelope_cents);
    ResultAtAddress {
        status: if exact {
            Status::Exact
        } else {
            Status::Unresolved
        },
        enrolled: true,
        cap_reached,
        failed_f02_atoms,
        gap_denominator_cents,
    }
}

#[derive(Debug, Serialize)]
pub struct Observation {
    pub allocation: HostCapture,
    pub elapsed_ms: u64,
    pub core_ms: u64,
    pub load_milli: [Option<u32>; 3],
    pub host_contended: bool,
}

pub struct AddressClock {
    allocation: HostCapture,
    before: Option<u32>,
    during: Option<u32>,
    start: Instant,
}

impl AddressClock {
    pub fn start(allocation: &Allocation) -> Result<Self, &'static str> {
        if !matches!(allocation, Allocation::Cores(c) if c.len() == 1) {
            return Err("mini v1 needs one scheduled core");
        }
        Ok(Self {
            allocation: capture(allocation),
            before: sample_load_milli(),
            during: None,
            start: Instant::now(),
        })
    }

    pub fn sample(&mut self) {
        self.during = sample_load_milli();
    }

    fn elapsed_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    pub fn cap_reached(&self) -> bool {
        self.elapsed_ms() >= CAP_MS
    }

    pub fn finish(self) -> Observation {
        let elapsed_ms = self.elapsed_ms();
        let load_milli = [self.before, self.during, sample_load_milli()];
        let cores = self.allocation.scheduled_cores;
        Observation {
            host_contended: host_contended(self.allocation.pinning, cores, &load_milli),
            core_ms: elapsed_ms.saturating_mul(u64::from(cores)),
            allocation: self.allocation,
            elapsed_ms,
            load_milli,
        }
    }
}

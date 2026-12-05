//! The workload registry (BD-0045): each workload has a name, a version, an input digest (world seed,
//! scenario, data size) and a declared phase plan (startup, warm, sustained). The kernel workloads that
//! use this harness are owned by their own beads (BD-0057, BD-0081, BD-0118); the ones here calibrate and
//! exercise the harness itself.

use frr_core::Digest;
use frr_runtime::clock::MonotonicDeadlineClock;

/// Events per phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasePlan {
    pub startup: u64,
    pub warm: u64,
    pub sustained: u64,
}

impl PhasePlan {
    pub const fn phases(self) -> [(&'static str, u64); 3] {
        [
            ("startup", self.startup),
            ("warm", self.warm),
            ("sustained", self.sustained),
        ]
    }
}

/// What one event does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Does nothing (the calibration baseline).
    Null,
    /// Busy-waits `ns` nanoseconds (the calibration handler: 1 µs).
    Spin { ns: u64 },
    /// A fixed arithmetic step.
    Scripted,
    /// A fixed step that also writes one diagnostic line per event (byte-budget test).
    Noisy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workload {
    pub name: &'static str,
    pub version: u32,
    pub seed: u64,
    pub scenario: &'static str,
    pub data_size: u64,
    pub plan: PhasePlan,
    pub kind: Kind,
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Workload {
    /// BLAKE3 over the name, version, seed, scenario and data size.
    pub fn input_digest(&self) -> Digest {
        let mut b = Vec::new();
        for part in [self.name.as_bytes(), self.scenario.as_bytes()] {
            b.extend_from_slice(&(part.len() as u64).to_be_bytes());
            b.extend_from_slice(part);
        }
        for n in [u64::from(self.version), self.seed, self.data_size] {
            b.extend_from_slice(&n.to_be_bytes());
        }
        Digest::hash(&b)
    }

    /// Runs event `i` and returns its output word (deterministic in the seed and `i`).
    pub fn event(&self, i: u64, clock: &MonotonicDeadlineClock) -> u64 {
        let out = mix(self.seed ^ i);
        if let Kind::Spin { ns } = self.kind {
            let start = clock.mark();
            while (clock.elapsed_since(start).as_std().as_nanos() as u64) < ns {
                std::hint::spin_loop();
            }
        }
        out
    }

    /// The diagnostic line event `i` writes, if any.
    pub fn diagnostic(&self, i: u64, out: u64) -> Option<String> {
        (self.kind == Kind::Noisy).then(|| format!("{} event {i}: output {out:016x}\n", self.name))
    }
}

/// The registered workloads.
pub fn registry() -> Vec<Workload> {
    vec![
        Workload {
            name: "null",
            version: 1,
            seed: 1,
            scenario: "calibration-baseline",
            data_size: 0,
            plan: PhasePlan {
                startup: 2_000,
                warm: 2_000,
                sustained: 5_000,
            },
            kind: Kind::Null,
        },
        Workload {
            name: "spin-1us",
            version: 1,
            seed: 1,
            scenario: "calibration",
            data_size: 0,
            plan: PhasePlan {
                startup: 2_000,
                warm: 2_000,
                sustained: 5_000,
            },
            kind: Kind::Spin { ns: 1_000 },
        },
        Workload {
            name: "scripted",
            version: 1,
            seed: 7,
            scenario: "phase-plan",
            data_size: 15,
            plan: PhasePlan {
                startup: 3,
                warm: 5,
                sustained: 7,
            },
            kind: Kind::Scripted,
        },
        Workload {
            name: "noisy",
            version: 1,
            seed: 11,
            scenario: "byte-budget",
            data_size: 64,
            plan: PhasePlan {
                startup: 8,
                warm: 8,
                sustained: 48,
            },
            kind: Kind::Noisy,
        },
    ]
}

pub fn lookup(name: &str) -> Option<Workload> {
    registry().into_iter().find(|w| w.name == name)
}

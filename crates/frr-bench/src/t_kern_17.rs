//! T-KERN-17 (§33.5). A repeatable dry run through the actual sweep pool.
//! The daemon owner supplies performance thresholds separately. An observed
//! retirement on the memory driver is engineering evidence only.
use crate::host::{self, Allocation, Pinning};
use frr_core::Digest;
use frr_harness::exit::HostAllocation;
use serde::{Deserialize, Serialize};

pub mod battery;
mod driver;
mod verdict;
pub use verdict::{Assessment, Census, Disposition, Probe, Run, assess};
#[cfg(test)]
mod tests;

pub const NAME: &str = "t-kern-17";
pub const SCHEMA: &str = "frr.bench.t-kern-17.dry-run/1";
/// BD-0081.2, 2026-12-25. The handoff is the exact manifest.json bytes
/// including the final LF. This is distinct from the enclosing CV-7 digest.
pub const HANDOFF_V1: &str =
    "sha256:0c12c60e8add95397e09fc1d4a0389cd78afad5edd539ba44e5358198977a47c";
const VERSION: &str = "frr.t-kern-17.sweep/1";
const QUEUED: usize = 4;
const WORKING: u64 = 4_096;
const RESULT: u64 = 1_024;
const SLOW: u32 = 4_096;
const FAST: u32 = 1;
const PROBES: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    QueuedCancel,
    ActiveCancel,
    InteractiveUnderSweep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stratum {
    pub kind: Kind,
    pub seed: u64,
    pub enrolled: u32,
    pub endpoint: String,
    pub fixture_digest: String,
}

impl Stratum {
    fn new(kind: Kind, seed: u64) -> Self {
        let mut s = Self {
            kind,
            seed,
            enrolled: PROBES,
            endpoint: match kind {
                Kind::InteractiveUnderSweep => "client request issue to eligible progress response",
                _ => {
                    "client cancel issue to observed owned-work retirement and durable disposition"
                }
            }
            .into(),
            fixture_digest: String::new(),
        };
        let mut inputs = blake3::Hasher::new();
        for i in 0..s.enrolled {
            for world in 0..=QUEUED {
                inputs.update(s.input(i, world).as_bytes());
            }
        }
        s.fixture_digest = inputs.finalize().to_string();
        s
    }
    fn input(&self, index: u32, world: usize) -> Digest {
        let mut bytes = VERSION.as_bytes().to_vec();
        bytes.extend(self.seed.to_be_bytes());
        bytes.extend(index.to_be_bytes());
        bytes.extend((world as u64).to_be_bytes());
        Digest::hash(&bytes)
    }
}

/// Registered fixture recipe. The workload fills the one worker and all
/// queue positions before each probe. The first world has the longest
/// noninterruptible operation in this finite workload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: String,
    pub strata: [Stratum; 3],
    pub full_queue_depth: usize,
    pub saturated_workers: usize,
    pub first_world_hashes: u32,
    pub other_world_hashes: u32,
    pub handler: String,
}

pub fn manifest() -> Manifest {
    Manifest {
        version: VERSION.into(),
        strata: [
            Stratum::new(Kind::QueuedCancel, 0x1701),
            Stratum::new(Kind::ActiveCancel, 0x1702),
            Stratum::new(Kind::InteractiveUnderSweep, 0x1703),
        ],
        full_queue_depth: QUEUED,
        saturated_workers: 1,
        first_world_hashes: SLOW,
        other_world_hashes: FAST,
        handler: "chained BLAKE3 per world, poll at event boundaries".into(),
    }
}

impl Manifest {
    /// These exact bytes, including the trailing LF, are the hand-off file.
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        Ok(bytes)
    }
    pub fn digest(&self) -> Result<String, String> {
        Ok(format!(
            "sha256:{}",
            frr_harness::criteria::sha256_hex(&self.bytes()?)
        ))
    }
    pub fn validate(&self) -> Result<(), String> {
        if self
            .strata
            .iter()
            .any(|s| s.enrolled < PROBES || s.endpoint.is_empty())
        {
            return Err("each stratum requires 100 probes and an endpoint".into());
        }
        ensure(
            *self == manifest(),
            "unregistered T-KERN-17 fixture or endpoint",
        )?;
        self.verify_handoff(HANDOFF_V1)
    }

    /// A daemon manifest must adopt this workload unchanged. No thresholds
    /// or host allocation participate in the workload's byte identity.
    pub fn verify_handoff(&self, cited: &str) -> Result<(), String> {
        ensure(
            cited == HANDOFF_V1 && self.digest()? == cited,
            "T-KERN-17 differs from the filed BD-0081.2 handoff",
        )
    }
}

fn ensure(ok: bool, detail: &str) -> Result<(), String> {
    ok.then_some(()).ok_or_else(|| detail.to_owned())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub schema: String,
    pub manifest: Manifest,
    pub manifest_sha256: String,
    pub driver: String,
    pub host: HostAllocation,
    pub declared_allocation: String,
    pub applied_affinity: Option<String>,
    pub pinning: Pinning,
    pub load_samples_milli: Vec<Option<u32>>,
    pub host_contended: bool,
    pub strata: Vec<Run>,
}

impl Receipt {
    pub fn validate(&self) -> Result<(), String> {
        self.manifest.validate()?;
        ensure(
            self.schema == SCHEMA
                && self.driver == "memory"
                && self.manifest_sha256 == self.manifest.digest()?,
            "dry run differs from the pinned hand-off",
        )?;
        let a = Allocation::parse(&self.declared_allocation)?;
        let cores = self.host.scheduled_cores;
        ensure(
            !self.host.host.is_empty()
                && cores > 0
                && self.host.load_milli.is_some()
                && self.load_samples_milli.len() == 4
                && self.host.load_milli == self.load_samples_milli.iter().flatten().max().copied()
                && self.host_contended
                    == host::host_contended(self.pinning, cores, &self.load_samples_milli),
            "missing or inconsistent host allocation or load",
        )?;
        let applied = self
            .applied_affinity
            .as_deref()
            .map(host::parse_cpu_list)
            .transpose()?;
        match a {
            Allocation::Unpinned => ensure(
                self.pinning == Pinning::None
                    && applied.is_none_or(|mask| mask.len() == cores as usize),
                "unpinned allocation differs from host capture",
            )?,
            Allocation::Cores(c) => ensure(
                c.len() == cores as usize
                    && match self.pinning {
                        Pinning::Enforced => applied.as_ref() == Some(&c),
                        Pinning::Advisory => applied.is_none(),
                        Pinning::None => applied.as_ref() != Some(&c),
                    },
                "core allocation mismatch",
            )?,
        }
        ensure(
            self.strata.len() == self.manifest.strata.len(),
            "stratum count differs",
        )?;
        for (r, s) in self.strata.iter().zip(&self.manifest.strata) {
            r.validate(s)?;
        }
        Ok(())
    }
}

pub fn measure(allocation: &Allocation) -> Result<Receipt, String> {
    let m = manifest();
    m.validate()?;
    let pin = m.digest()?;
    let h = host::capture(allocation);
    let mut samples = vec![host::sample_load_milli()];
    let mut strata = Vec::new();
    for s in &m.strata {
        strata.push(driver::exercise(s, false)?);
        samples.push(host::sample_load_milli());
    }
    let receipt = Receipt {
        schema: SCHEMA.into(),
        manifest: m,
        manifest_sha256: pin,
        driver: "memory".into(),
        host: HostAllocation {
            host: h.host,
            scheduled_cores: h.scheduled_cores,
            load_milli: samples.iter().flatten().max().copied(),
        },
        declared_allocation: h.declared,
        applied_affinity: h.applied_affinity,
        pinning: h.pinning,
        host_contended: host::host_contended(h.pinning, h.scheduled_cores, &samples),
        load_samples_milli: samples,
        strata,
    };
    receipt.validate()?;
    Ok(receipt)
}

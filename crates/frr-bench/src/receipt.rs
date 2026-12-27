//! The benchmark receipt (BD-0045; §15.17, §33.5, §40.2) and its validator. The receipt's `host` is
//! §40.2's `HostAllocation`, imported from `frr-harness::exit` (BD-0320, OR4-03; never redeclared).

use frr_core::Digest;
use frr_harness::exit::HostAllocation;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::host::Pinning;

pub const SCHEMA: &str = "frr.bench.receipt/1";

/// The calibration band: the 1 µs spin handler must add +1 µs/event ±20% (T-KERN-1 row), in picoseconds.
pub const CALIBRATION_TARGET_PS: u64 = 1_000_000;
pub const CALIBRATION_BAND_PS: (u64, u64) = (800_000, 1_200_000);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadRef {
    pub name: String,
    pub version: u32,
    pub input_digest: String,
}

/// One phase: its events, kernel time (inside the world runner) and wall time (the whole admitted
/// dispatch: reservation, run, settlement), kept separate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseReport {
    pub phase: String,
    pub events: u64,
    pub kernel_ns: u64,
    pub wall_ns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostics {
    pub budget_bytes: usize,
    pub emitted_bytes: usize,
    pub truncated: bool,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calibration {
    pub target_ps_per_event: u64,
    pub band_ps: (u64, u64),
    /// The spin handler's added cost per sustained event over the null baseline, per repetition.
    pub delta_ps_samples: Vec<u64>,
    pub delta_ps_median: u64,
    /// The band check's estimate: the least-disturbed spin run minus the least-disturbed null run, per
    /// event. Scheduling noise only adds time, so each run's minimum is its cleanest measurement.
    pub delta_ps_robust: u64,
    pub within_band: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenchReceipt {
    pub schema: String,
    pub workload: WorkloadRef,
    pub host: HostAllocation,
    pub declared_allocation: String,
    pub applied_affinity: Option<String>,
    pub pinning: Pinning,
    pub load_samples_milli: Vec<Option<u32>>,
    pub host_contended: bool,
    pub phases: Vec<PhaseReport>,
    pub outputs_digest: String,
    pub diagnostics: Diagnostics,
    pub calibration: Option<Calibration>,
    /// BLAKE3 over the non-timing fields: workload, event mix and outputs.
    pub digest: String,
}

impl BenchReceipt {
    /// The digest of everything a compared variant must share; timing, host and load are excluded.
    pub fn compute_digest(&self) -> String {
        let mut b = Vec::new();
        let mut put = |s: &[u8]| {
            b.extend_from_slice(&(s.len() as u64).to_be_bytes());
            b.extend_from_slice(s);
        };
        put(SCHEMA.as_bytes());
        put(self.workload.name.as_bytes());
        put(&self.workload.version.to_be_bytes());
        put(self.workload.input_digest.as_bytes());
        for p in &self.phases {
            put(p.phase.as_bytes());
            put(&p.events.to_be_bytes());
        }
        put(self.outputs_digest.as_bytes());
        Digest::hash(&b).to_string()
    }
}

/// The validator's refusals: (rule, detail).
pub fn validate(receipt: &Value) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let host = &receipt["host"];
    if host["host"].as_str().is_none_or(str::is_empty) {
        out.push((
            "bench/missing-host",
            "the receipt names no host".to_string(),
        ));
    }
    if host["scheduled_cores"].as_u64().is_none_or(|c| c == 0) {
        out.push((
            "bench/missing-scheduled-cores",
            "the receipt names no scheduled cores".to_string(),
        ));
    }
    if host["load_milli"].as_u64().is_none() {
        out.push((
            "bench/missing-load",
            "the receipt carries no host load (load_milli)".to_string(),
        ));
    }
    if receipt["schema"] == crate::backlog::SCHEMA
        || receipt.get("intervals_ns").is_some()
        || receipt["workload"]["name"] == crate::backlog::NAME
    {
        if let Err(detail) = crate::backlog::verify(receipt) {
            out.push(("bench/backlog", detail));
        }
        return out;
    }
    if receipt["schema"] == crate::t_kern_17::SCHEMA
        || receipt.get("manifest_sha256").is_some()
        || receipt.get("strata").is_some()
    {
        if let Err(detail) = serde_json::from_value::<crate::t_kern_17::Receipt>(receipt.clone())
            .map_err(|e| e.to_string())
            .and_then(|run| run.validate())
        {
            out.push(("bench/t-kern-17", detail));
        }
        return out;
    }
    if receipt["schema"] == crate::durability::SCHEMA
        || receipt.get("classes").is_some()
        || receipt["workload"]["name"] == crate::durability::NAME
    {
        if let Err(detail) = crate::durability::verify(receipt) {
            out.push(("bench/durability", detail));
        }
        return out;
    }
    if receipt["phases"].as_array().is_none_or(Vec::is_empty) {
        out.push((
            "bench/missing-phases",
            "the receipt reports no phase".to_string(),
        ));
    }
    if let Ok(r) = serde_json::from_value::<BenchReceipt>(receipt.clone())
        && r.compute_digest() != r.digest
    {
        out.push((
            "bench/digest-mismatch",
            "the receipt digest does not match its non-timing fields".to_string(),
        ));
    }
    out
}

//! Host capture (BD-0045; T-KERN-1 row, ID-44, MF-4): host id, the core allocation actually applied, and
//! concurrent host load sampled before, during and after a run, with the `host-contended` rule.

use std::process::Command;

use serde::{Deserialize, Serialize};

/// A declared allocation: `unpinned`, or `cores=<list>` (`0-3,6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Allocation {
    Unpinned,
    Cores(Vec<u32>),
}

impl Allocation {
    pub fn parse(spec: &str) -> Result<Self, String> {
        if spec == "unpinned" {
            return Ok(Self::Unpinned);
        }
        let list = spec
            .strip_prefix("cores=")
            .ok_or_else(|| format!("allocation {spec:?}: expected `unpinned` or `cores=<list>`"))?;
        Ok(Self::Cores(parse_cpu_list(list)?))
    }

    /// The canonical spec text.
    pub fn spec(&self) -> String {
        match self {
            Self::Unpinned => "unpinned".into(),
            Self::Cores(c) => format!("cores={}", format_cpu_list(c)),
        }
    }
}

/// `0-3,6` -> [0, 1, 2, 3, 6] (sorted, deduplicated).
pub fn parse_cpu_list(list: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for part in list.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let bad = || format!("cpu list {list:?}: bad part {part:?}");
        match part.split_once('-') {
            Some((a, b)) => {
                let (a, b): (u32, u32) =
                    (a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?);
                if a > b {
                    return Err(bad());
                }
                out.extend(a..=b);
            }
            None => out.push(part.parse().map_err(|_| bad())?),
        }
    }
    if out.is_empty() {
        return Err(format!("cpu list {list:?} is empty"));
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

pub fn format_cpu_list(cores: &[u32]) -> String {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < cores.len() {
        let mut j = i;
        while j + 1 < cores.len() && cores[j + 1] == cores[j] + 1 {
            j += 1;
        }
        parts.push(if i == j {
            cores[i].to_string()
        } else {
            format!("{}-{}", cores[i], cores[j])
        });
        i = j + 1;
    }
    parts.join(",")
}

/// Whether the declared allocation is actually enforced for this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pinning {
    /// The applied affinity mask equals the declared core list.
    Enforced,
    /// The platform only advises affinity (AArch64 macOS; HYPOTHESIS per the T-KERN-1 row).
    Advisory,
    /// No pinning: unpinned, or a declared list the process does not run under.
    None,
}

/// What was scheduled for the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostCapture {
    pub host: String,
    pub declared: String,
    pub applied_affinity: Option<String>,
    pub pinning: Pinning,
    pub scheduled_cores: u32,
}

fn hostname() -> String {
    Command::new("hostname")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown-host".into())
}

/// The process's applied affinity, where the platform exposes one (Linux `Cpus_allowed_list`).
fn applied_affinity() -> Option<Vec<u32>> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status
        .lines()
        .find_map(|l| l.strip_prefix("Cpus_allowed_list:"))?;
    parse_cpu_list(line.trim()).ok()
}

fn available_cores() -> u32 {
    std::thread::available_parallelism().map_or(1, |n| u32::try_from(n.get()).unwrap_or(u32::MAX))
}

/// Captures the host and how the declared allocation was applied. Pinning is never applied here (the
/// workspace forbids `unsafe`): an allocation is applied by the launcher (`taskset`, cgroup) and only
/// recorded as `Enforced` when the process's own mask equals the declared list.
pub fn capture(allocation: &Allocation) -> HostCapture {
    let applied = applied_affinity();
    let (pinning, scheduled_cores) = match allocation {
        Allocation::Unpinned => (
            Pinning::None,
            applied
                .as_ref()
                .map_or_else(available_cores, |a| a.len() as u32),
        ),
        Allocation::Cores(c) => {
            let pin = match &applied {
                Some(a) if a == c => Pinning::Enforced,
                Some(_) => Pinning::None,
                None if cfg!(target_os = "macos") => Pinning::Advisory,
                None => Pinning::None,
            };
            (pin, c.len() as u32)
        }
    };
    HostCapture {
        host: hostname(),
        declared: allocation.spec(),
        applied_affinity: applied.as_deref().map(format_cpu_list),
        pinning,
        scheduled_cores,
    }
}

/// `1.23` -> 1230.
fn milli(text: &str) -> Option<u32> {
    let v: f64 = text.trim().parse().ok()?;
    (v.is_finite() && v >= 0.0).then(|| (v * 1000.0).round() as u32)
}

/// One-minute host load × 1000 (`/proc/loadavg` on Linux, `sysctl -n vm.loadavg` on macOS).
pub fn sample_load_milli() -> Option<u32> {
    if let Ok(s) = std::fs::read_to_string("/proc/loadavg") {
        return s.split_whitespace().next().and_then(milli);
    }
    let out = Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace().find(|t| *t != "{").and_then(milli)
}

/// `host-contended` (T-KERN-1 row): set whenever the allocation is not exclusively scheduled for the run,
/// i.e. no enforced pinning, a missing load sample, or a sampled host load above the allocation's share
/// (`scheduled_cores` × 1000; HYPOTHESIS: the share of a host-wide load average).
pub fn host_contended(pinning: Pinning, scheduled_cores: u32, samples: &[Option<u32>]) -> bool {
    let share = scheduled_cores.saturating_mul(1000);
    pinning != Pinning::Enforced
        || samples.is_empty()
        || samples.iter().any(|s| s.is_none_or(|l| l > share))
}

/// Native runs require every sample. Their peak exceeds the allocation
/// exactly when some sample does. An empty run still has no valid peak.
pub(crate) fn native_load(pin: Pinning, cores: u32, loads: &[u32]) -> (Option<u32>, bool) {
    let peak = loads.iter().copied().max();
    (peak, host_contended(pin, cores, &[peak]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_peak_agrees_with_all_required_samples() {
        let inputs: &[&[u32]] = &[&[], &[0], &[2_000], &[100, 2_001, 100], &[u32::MAX]];
        for &loads in inputs {
            let samples: Vec<_> = loads.iter().copied().map(Some).collect();
            for cores in [0, 2, u32::MAX] {
                for pin in [Pinning::None, Pinning::Advisory, Pinning::Enforced] {
                    let (peak, contended) = native_load(pin, cores, loads);
                    assert_eq!(peak, loads.iter().max().copied());
                    assert_eq!(
                        contended,
                        host_contended(pin, cores, &samples),
                        "{pin:?} {cores} {loads:?}"
                    );
                }
            }
        }
        eprintln!(
            "native host load agrees at the threshold, on an interior spike, empty and saturated samples"
        );
    }
}

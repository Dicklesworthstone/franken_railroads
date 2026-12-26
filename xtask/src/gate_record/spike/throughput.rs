//! The BD-0057 wire format. Recompute from the timed samples, not the
//! producer's precomputed targets. Only event counts and integer core ns
//! decide the gate. Wall rates and the alternative layouts are diagnostics.
use super::{Json, hash, json, require};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

// Independent v1 workload commitments from frr-bench::workload_digest_stable.
pub(super) const CARDS: [(&str, u64, u64, &str); 3] = [
    (
        "subdivision",
        40,
        3_800,
        "04e6b9013e59ab25340f16534af8f13f0ed815930b3c8402e14c06a72e3fdded",
    ),
    (
        "region",
        10_527,
        1_000_000,
        "74b74ffdccbb9a29072be137ff37db22b76f8b6ea5e904bc43fef74e874db8c8",
    ),
    (
        "continental",
        62_106,
        5_900_000,
        "dbf491e36479a8d474af63aafb8de9876b23680a465b96ce8f53f9ad2048809e",
    ),
];

#[derive(Deserialize, PartialEq)]
pub(super) struct Host {
    pub host: String,
    pub scheduled_cores: u32,
    pub applied_affinity: String,
    declared: String,
    pinning: String,
}

impl Host {
    fn pinned(&self) -> bool {
        if self.pinning != "Enforced"
            || self.host.trim().is_empty()
            || self.host == "unknown-host"
            || self.declared != format!("cores={}", self.applied_affinity)
            || self.scheduled_cores == 0
        {
            return false;
        }
        // Count disjoint ranges without allocating a bitmap from an input.
        let mut last = None;
        let mut count = 0u64;
        for range in self.applied_affinity.split(',') {
            let (a, b) = range.split_once('-').unwrap_or((range, range));
            let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else {
                return false;
            };
            if b < a || last.is_some_and(|p| p >= a) {
                return false;
            }
            count += u64::from(b - a) + 1;
            last = Some(b);
        }
        count == u64::from(self.scheduled_cores)
    }
}

#[derive(Deserialize)]
struct Capture<T> {
    schema: String,
    label: String,
    reality: String,
    debug_assertions: bool,
    host: Host,
    load_milli: Vec<u32>,
    host_contended: bool,
    result: T,
}

impl<T> Capture<T> {
    fn load(&self, host: &Host) -> Result<u32, String> {
        require(
            self.schema == "frr.t-kern-1.spike/1"
                && self.reality == "no-claim"
                && self.label == "HYPOTHESIS"
                && !self.debug_assertions,
            "wrong spike schema, profile or claim",
        )?;
        require(
            &self.host == host && self.load_milli.len() >= 2,
            "allocation changed or host load missing",
        )?;
        let peak = self.load_milli.iter().copied().max().ok_or("no load")?;
        require(
            self.host_contended == (peak > host.scheduled_cores.saturating_mul(1000)),
            "host contention mismatch",
        )?;
        Ok(peak)
    }
}

#[derive(Deserialize)]
struct Calibration {
    within_band: bool,
    capture: Capture<Spin>,
}
#[derive(Deserialize)]
struct Spin {
    workload_digest: String,
    events: u64,
    pairs: Vec<Pair>,
    median_delta_ps: i64,
    within_band: bool,
}
#[derive(Deserialize)]
struct Pair {
    null_ns: u64,
    spin_ns: u64,
    spin_first: bool,
    delta_ps: i64,
}

impl Calibration {
    fn delta(&self) -> Result<i64, String> {
        let s = &self.capture.result;
        let (_, _, n, expected) = CARDS[0];
        require(
            s.workload_digest == expected && s.events == n && s.pairs.len() == 9,
            "wrong potency cohort",
        )?;
        let mut deltas = [0; 9];
        for (i, p) in s.pairs.iter().enumerate() {
            let diff = i128::from(p.spin_ns) - i128::from(p.null_ns);
            require(
                p.null_ns > 0
                    && p.spin_ns > 0
                    && p.spin_first == (i % 2 == 1)
                    && i128::from(p.delta_ps) == diff * 1000 / i128::from(n),
                "inconsistent potency pair",
            )?;
            deltas[i] = p.delta_ps;
        }
        deltas.sort_unstable();
        let median = deltas[4];
        require(
            self.within_band
                && s.within_band
                && s.median_delta_ps == median
                && (800_000..=1_200_000).contains(&median),
            "spin potency outside +1 µs/event ±20%",
        )?;
        Ok(median)
    }
}

#[derive(Deserialize)]
struct Workloads {
    capture: Capture<Inventory>,
    digests: BTreeMap<String, String>,
    count: usize,
}
#[derive(Deserialize)]
struct Inventory {
    workloads: Vec<Card>,
}
#[derive(Deserialize)]
struct Card {
    card: Json,
    generated: u64,
    phase_counts: [u64; 9],
    workload_digest: String,
}

impl Workloads {
    fn check(&self) -> Result<(), String> {
        let rows = &self.capture.result.workloads;
        require(
            self.count == 3 && rows.len() == 3 && self.digests.len() == 3,
            "workload count",
        )?;
        for (row, (name, trains, n, expected)) in rows.iter().zip(CARDS) {
            let v1 = json!({"name":name,"trains":trains,"events":n,"seed":5701633,
                "version":"frr.t-kern-1.spike/1","stream":57,"seconds":86400,"active_seconds":21600,
                "phase_weights":[1,1,2,5,2,2,1,1,1],"same_tick_every":16});
            require(
                row.card == v1
                    && row.generated == n
                    && !row.phase_counts.contains(&0)
                    && row
                        .phase_counts
                        .iter()
                        .copied()
                        .map(u128::from)
                        .sum::<u128>()
                        == u128::from(n)
                    && row.workload_digest == expected
                    && self.digests.get(name).is_some_and(|h| h == expected),
                &format!("{name} workload card, count or digest mismatch"),
            )?;
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Measurement {
    workload: String,
    workload_digest: String,
    variant: String,
    simulated_days: u64,
    sample: Sample,
    peak_rss_kib: u64,
    events_per_core_second: f64,
    events_per_wall_second: f64,
    us_per_event: f64,
    core_seconds_per_day: f64,
}
#[derive(Deserialize)]
struct Sample {
    output: Output,
    core_ns: u64,
    wall_ns: u64,
}
#[derive(Deserialize)]
struct Output {
    events: u64,
    state: String,
    time_steps: u64,
}

#[derive(Deserialize)]
struct Spike {
    bead: String,
    ok: bool,
    label: String,
    reality: String,
    targets: Json,
    build_sha256: String,
    allocation: Capture<Json>,
    host_contended: bool,
    workloads: Workloads,
    runs: Vec<Capture<Measurement>>,
    count: usize,
    calibration: Calibration,
}

pub(super) struct Trial {
    pub name: String,
    pub variant: String,
    pub n: u64,
    pub core_ns: u64,
    pub wall_ns: u64,
    pub digest: String,
    pub load: u32,
}
pub(super) struct Batch {
    pub host: Host,
    pub contended: bool,
    pub build: String,
    pub peak: u32,
    pub delta_ps: i64,
    pub trials: Vec<Trial>,
}

// Same rounding check as the BD-0057 JSON producer. No rounding feeds
// the thresholds below or decides whether a measured sample is in band.
fn rate(value: f64, expected: f64) -> bool {
    (value - expected).abs() <= 1e-9 * value.abs().max(expected.abs())
}

pub(super) fn validate(input: Json) -> Result<Batch, String> {
    let s: Spike = serde_json::from_value(input).map_err(|e| format!("BD-0057 capture: {e}"))?;
    require(
        s.bead == "BD-0057"
            && s.ok
            && s.label == "HYPOTHESIS"
            && s.reality == "no-claim"
            && s.targets["label"] == "TARGET"
            && hash(&s.build_sha256),
        "bad build digest, label or spike result",
    )?;
    let host = &s.allocation.host;
    require(
        host.pinned(),
        "missing scheduled allocation or mismatched affinity",
    )?;
    let mut peak = s
        .allocation
        .load(host)?
        .max(s.workloads.capture.load(host)?)
        .max(s.calibration.capture.load(host)?);
    let delta_ps = s.calibration.delta()?;
    s.workloads.check()?;
    require(
        s.count == 9 && s.runs.len() == 9,
        "expected nine workload and variant pairs",
    )?;
    let mut states = BTreeMap::new();
    let mut unique = BTreeSet::new();
    let mut trials = Vec::new();
    for row in s.runs {
        let load = row.load(host)?;
        peak = peak.max(load);
        let m = row.result;
        let (name, trains, n, digest) = CARDS
            .into_iter()
            .find(|c| c.0 == m.workload)
            .ok_or("unknown world")?;
        let v = m.variant.as_str();
        require(
            (v == "queue" || (name != "region" && matches!(v, "task" | "fiber" | "soa")))
                && unique.insert((name, m.variant.clone())),
            "duplicate or unknown world/variant",
        )?;
        let Sample {
            core_ns,
            wall_ns,
            output,
        } = m.sample;
        require(
            m.workload_digest == digest
                && m.simulated_days == 1
                && output.events == n
                && output.time_steps == if v == "soa" { trains * 21600 } else { 0 }
                && hash(&output.state)
                && states
                    .insert(name, output.state.clone())
                    .is_none_or(|prior| prior == output.state),
            "wrong workload, frontier or state mismatch",
        )?;
        let (events, core, wall) = (n as f64, core_ns as f64, wall_ns as f64);
        require(
            core_ns > 0
                && wall_ns > 0
                && m.peak_rss_kib > 0
                && rate(m.events_per_core_second, events * 1e9 / core)
                && rate(m.us_per_event, core / events / 1e3)
                && rate(m.events_per_wall_second, events * 1e9 / wall)
                && rate(m.core_seconds_per_day, core / 1e9),
            "invalid time, memory or rates",
        )?;
        trials.push(Trial {
            name: m.workload,
            variant: m.variant,
            n,
            core_ns,
            wall_ns,
            digest: digest.into(),
            load,
        });
    }
    let contended = peak > host.scheduled_cores.saturating_mul(1000);
    require(
        s.host_contended == contended,
        "wrong aggregate contention flag",
    )?;
    Ok(Batch {
        host: s.allocation.host,
        contended,
        build: s.build_sha256,
        peak,
        delta_ps,
        trials,
    })
}

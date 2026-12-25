use super::{Kind, PROBES, QUEUED, RESULT, Stratum, WORKING, ensure};
use frr_core::Digest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Disposition {
    Cancelled,
    EligibleResponse,
    Unfinished,
    TimedOut,
    Invalid,
}

/// Counts at issue and maxima observed on the actual pool. Queued worlds
/// are enrolled but unstarted descriptors, distinct from admission RPCs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Census {
    pub queued_worlds: usize,
    pub active_worlds: usize,
    pub workers: usize,
    pub finalizers: usize,
    pub working_bytes: u64,
    pub retained_results: usize,
    pub retained_bytes: u64,
    pub outstanding_after_join: bool,
}

impl Census {
    fn overruns(&self, hits: &mut BTreeSet<String>) {
        for (name, over) in [
            ("queued_worlds", self.queued_worlds > QUEUED),
            ("active_worlds", self.active_worlds > 1),
            ("workers", self.workers > 1),
            ("finalizers", self.finalizers > 2),
            ("working_bytes", self.working_bytes > WORKING),
            ("retained_results", self.retained_results > QUEUED + 1),
            (
                "retained_bytes",
                self.retained_bytes > RESULT * (QUEUED + 1) as u64,
            ),
            ("outstanding_after_join", self.outstanding_after_join),
        ] {
            if over {
                hits.insert(name.into());
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub index: u32,
    pub input: String,
    pub issue_ns: u64,
    pub arrival_ns: u64,
    pub cancel_accepted_ns: Option<u64>,
    pub handler_return_ns: Option<u64>,
    pub finalizer_ns: Option<u64>,
    /// Observed retirement or reply, or the censoring instant on timeout.
    pub observed_ns: u64,
    pub disposition: Disposition,
    pub disposition_ref: Option<String>,
    pub census: Census,
}

impl Probe {
    fn finished(&self) -> bool {
        matches!(
            self.disposition,
            Disposition::Cancelled | Disposition::EligibleResponse
        )
    }
    fn duration(&self) -> Result<u64, String> {
        self.observed_ns
            .checked_sub(self.issue_ns)
            .ok_or_else(|| "observation precedes issue".to_owned())
    }
    fn validate(&self, s: &Stratum, i: u32) -> Result<(), String> {
        ensure(
            self.index == i && self.input == s.input(i, 0).to_string(),
            "probe identity or order differs",
        )?;
        ensure(
            self.issue_ns <= self.arrival_ns && self.arrival_ns <= self.observed_ns,
            "out of order diagnostic time",
        )?;
        ensure(
            self.census.workers > 0
                && self.census.active_worlds > 0
                && self.census.queued_worlds >= QUEUED
                && self.census.working_bytes >= WORKING
                && self.census.finalizers > usize::from(s.kind == Kind::QueuedCancel),
            "probe issued before saturation",
        )?;
        if !self.finished() {
            return Ok(());
        }
        let terminal: Digest = self
            .disposition_ref
            .as_deref()
            .ok_or("missing terminal record")?
            .parse()
            .map_err(|e| format!("terminal digest: {e}"))?;
        if s.kind == Kind::InteractiveUnderSweep {
            return ensure(
                self.disposition == Disposition::EligibleResponse
                    && self.cancel_accepted_ns.is_none()
                    && self.handler_return_ns.is_none()
                    && self.finalizer_ns.is_none()
                    && terminal == Digest::hash(&1_u64.to_be_bytes())
                    && self.census.retained_results > QUEUED
                    && self.census.retained_bytes >= RESULT * (QUEUED + 1) as u64,
                "interactive endpoint is not a response",
            );
        }
        let diagnostic = |t: u64| (self.arrival_ns..=self.observed_ns).contains(&t);
        ensure(
            self.disposition == Disposition::Cancelled
                && self.cancel_accepted_ns.is_some_and(diagnostic)
                && self
                    .finalizer_ns
                    .is_some_and(|v| v <= self.observed_ns - self.issue_ns)
                && match s.kind {
                    Kind::ActiveCancel => self.handler_return_ns.is_some_and(diagnostic),
                    _ => self.handler_return_ns.is_none(),
                },
            "cancel endpoint lacks retirement diagnostics",
        )
    }
}

/// p95 and p99 are nearest ranks on the enrolled population. With incomplete
/// observations the values are lower bounds and cannot be read as point estimates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub enrolled: u32,
    pub required: u32,
    pub within: Option<u32>,
    pub latency_pass: Option<bool>,
    pub unfinished: u32,
    pub timed_out: u32,
    pub invalid: u32,
    pub p95_ns: u64,
    pub p99_ns: u64,
    pub censored_lower_bounds: bool,
    /// Largest issue-to-observation interval, a lower bound for incomplete probes.
    pub max_observed_ns: u64,
    pub max_queue_cancel_ns: Option<u64>,
    pub max_active_handler_ns: Option<u64>,
    pub max_finalizer_ns: Option<u64>,
    pub cap_overruns: BTreeSet<String>,
    pub caps_pass: bool,
}

/// Supply a budget only for a separately declared comparison. No daemon
/// threshold is inferred from these samples or written to the hand-off.
pub fn assess(
    enrolled: u32,
    probes: &[Probe],
    threshold_ns: Option<u64>,
) -> Result<Assessment, String> {
    ensure(
        enrolled >= PROBES && enrolled as usize == probes.len(),
        "probe denominator differs from enrollment",
    )?;
    let mut seen = vec![false; probes.len()];
    let mut max_observed_ns = 0;
    let mut times = Vec::with_capacity(probes.len());
    let mut hits = BTreeSet::new();
    let (mut unfinished, mut timed_out, mut invalid, mut within) = (0, 0, 0, 0);
    for p in probes {
        ensure(
            p.index < enrolled && !std::mem::replace(&mut seen[p.index as usize], true),
            "duplicate or unregistered probe index",
        )?;
        let t = p.duration()?;
        max_observed_ns = max_observed_ns.max(t);
        p.census.overruns(&mut hits);
        match p.disposition {
            Disposition::Unfinished => unfinished += 1,
            Disposition::TimedOut => timed_out += 1,
            Disposition::Invalid => invalid += 1,
            _ => within += u32::from(threshold_ns.is_some_and(|budget| t <= budget)),
        }
        times.push(if p.disposition == Disposition::Invalid {
            0
        } else {
            t
        });
    }
    times.sort_unstable();
    let rank = |pct: u64| (u64::from(enrolled) * pct).div_ceil(100) as u32;
    let required = rank(99);
    Ok(Assessment {
        enrolled,
        required,
        within: threshold_ns.map(|_| within),
        latency_pass: threshold_ns.map(|_| within >= required),
        unfinished,
        timed_out,
        invalid,
        p95_ns: times[rank(95) as usize - 1],
        p99_ns: times[required as usize - 1],
        censored_lower_bounds: unfinished + timed_out + invalid != 0,
        max_observed_ns,
        max_queue_cancel_ns: probes
            .iter()
            .filter_map(|p| p.cancel_accepted_ns?.checked_sub(p.issue_ns))
            .max(),
        max_active_handler_ns: probes
            .iter()
            .filter_map(|p| p.handler_return_ns?.checked_sub(p.issue_ns))
            .max(),
        max_finalizer_ns: probes.iter().filter_map(|p| p.finalizer_ns).max(),
        caps_pass: hits.is_empty(),
        cap_overruns: hits,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub kind: Kind,
    pub handler: String,
    pub probes: Vec<Probe>,
    pub probes_digest: String,
    pub summary: Assessment,
}

impl Run {
    pub(super) fn fingerprint(probes: &[Probe]) -> Result<String, String> {
        let bytes = serde_json::to_vec(probes).map_err(|e| e.to_string())?;
        Ok(Digest::hash(&bytes).to_string())
    }

    pub(super) fn validate(&self, s: &Stratum) -> Result<(), String> {
        ensure(
            self.kind == s.kind && self.handler == "chained-blake3",
            "unexpected stratum or planted handler",
        )?;
        let calculated = assess(s.enrolled, &self.probes, None)?;
        for (p, i) in self.probes.iter().zip(0..) {
            p.validate(s, i)?;
        }
        ensure(
            Self::fingerprint(&self.probes)? == self.probes_digest,
            "probe measurements differ from the recorded run",
        )?;
        ensure(
            calculated == self.summary,
            "summary differs from enrolled probes",
        )
    }
}

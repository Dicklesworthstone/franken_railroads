//! Metering lives at the trusted composition boundary. Generation has no
//! wall clock. The host supplies a monotone CPU counter for the episode.
use super::*;

pub trait CoreMeter {
    fn core_ns(&self) -> u64;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OperatorCost {
    pub accumulator_ns: u64,
    pub materialization_ns: u64,
    pub events: u64,
    pub reports: u64,
    pub rows: u64,
    pub bytes: u64,
}

impl OperatorCost {
    pub fn core_ns(&self) -> u64 {
        self.accumulator_ns.saturating_add(self.materialization_ns)
    }

    /// Exact seconds and remainder. Never round a small charge down to zero.
    pub fn core_seconds(&self) -> (u64, u32) {
        let ns = self.core_ns();
        (ns / 1_000_000_000, (ns % 1_000_000_000) as u32)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EpisodeProfile {
    pub world: Digest,
    pub arm: Digest,
    pub run_namespace: Digest,
    pub operators: BTreeMap<OperatorVersionId, OperatorCost>,
    /// Includes input validation and commitment work shared by all operators.
    pub mirror_core_ns: u64,
    pub episode_core_ns: u64,
    pub budget_exhausted: bool,
}

impl EpisodeProfile {
    /// Numerator and denominator in core-ns, including failed work.
    pub fn mirror_share(&self) -> Result<(u64, u64), RenderError> {
        if self.episode_core_ns == 0 || self.episode_core_ns < self.mirror_core_ns {
            return Err(RenderError::Budget);
        }
        Ok((self.mirror_core_ns, self.episode_core_ns))
    }

    pub fn within_limit(&self) -> Result<bool, RenderError> {
        let (mirror, episode) = self.mirror_share()?;
        Ok(!self.budget_exhausted && u128::from(mirror) * 10 <= u128::from(episode) * 3)
    }

    pub(super) fn charge(&mut self, start: u64, end: u64, limit: u64) -> Result<(), RenderError> {
        let delta = end.checked_sub(start);
        let sum = delta.and_then(|ns| self.mirror_core_ns.checked_add(ns));
        self.mirror_core_ns = sum.unwrap_or(u64::MAX);
        self.budget_exhausted |= sum.is_none() || self.mirror_core_ns > limit;
        if self.budget_exhausted {
            Err(RenderError::Budget)
        } else {
            Ok(())
        }
    }
}

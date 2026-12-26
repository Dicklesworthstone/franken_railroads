//! Evaluation-only storage. Base intensity is variant zero. Its digest is
//! taken before derived columns are added, avoiding a circular commitment.
mod compile;
mod rate;
#[cfg(test)]
mod tests;

pub use compile::{
    HAZARD_COMPILER, HazardDirection, HazardDomain, HazardLaw, HazardTerm, LatentCondition,
    hazard_compiler_digest,
};

use super::*;
use frr_core::key::{BinId, CovariateId, ExposureKindId, VariantId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HazardCardCommitment(Digest);
impl HazardCardCommitment {
    pub const fn digest(self) -> Digest {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HazardSourceKind {
    Derailment,
    ConflictExposure,
    FatigueError,
    CrossingExposure,
    HazmatReleaseGivenDerailment,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExposureUnit {
    Duration { unit: String },
    Distance { unit: String },
    Occurrence { unit: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedPointRate {
    mantissa: u64,
    scale_pow10: u8,
}
impl FixedPointRate {
    pub const fn new(mantissa: u64, scale_pow10: u8) -> Self {
        Self {
            mantissa,
            scale_pow10,
        }
    }
    pub const fn parts(self) -> (u64, u8) {
        (self.mantissa, self.scale_pow10)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coef {
    milli: i64,
}
impl Coef {
    pub const fn new(milli: i64) -> Self {
        Self { milli }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CovariateBinning {
    edges: Vec<(CovariateId, Vec<i64>)>,
    scale: u32,
}
impl CovariateBinning {
    pub fn new(mut edges: Vec<(CovariateId, Vec<i64>)>, scale: u32) -> Result<Self, WorldError> {
        edges.sort_by_key(|row| row.0);
        let bins = Self { edges, scale };
        bins.count()?;
        Ok(bins)
    }

    fn count(&self) -> Result<usize, WorldError> {
        if self.scale == 0 || self.edges.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err(invalid("covariate scale or order"));
        }
        self.edges.iter().try_fold(1usize, |n, (_, edges)| {
            if edges.windows(2).any(|w| w[0] >= w[1]) {
                return Err(invalid("unsorted bin edges"));
            }
            n.checked_mul(edges.len() + 1)
                .ok_or(WorldError::BudgetExhausted)
        })
    }

    pub fn edges(&self) -> &[(CovariateId, Vec<i64>)] {
        &self.edges
    }
    pub fn scale(&self) -> u32 {
        self.scale
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct HazardSourceCard {
    kind: HazardSourceKind,
    exposure: ExposureKindId,
    exposure_unit: ExposureUnit,
    lambda0: FixedPointRate,
    theta: Vec<(CovariateId, Coef)>,
    bins: CovariateBinning,
    q: Vec<(BinId, VariantId, FixedPointRate)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    law: Option<compile::SourceRule>,
}

impl HazardSourceCard {
    pub fn new(
        kind: HazardSourceKind,
        exposure: ExposureKindId,
        exposure_unit: ExposureUnit,
        lambda0: FixedPointRate,
        mut theta: Vec<(CovariateId, Coef)>,
        bins: CovariateBinning,
        mut q: Vec<(BinId, VariantId, FixedPointRate)>,
    ) -> Result<Self, WorldError> {
        theta.sort_by_key(|row| row.0);
        q.sort_by_key(|row| (row.0, row.1));
        let source = Self {
            kind,
            exposure,
            exposure_unit,
            lambda0,
            theta,
            bins,
            q,
            law: None,
        };
        source.validate()?;
        Ok(source)
    }

    fn validate(&self) -> Result<(), WorldError> {
        let label = match &self.exposure_unit {
            ExposureUnit::Duration { unit }
            | ExposureUnit::Distance { unit }
            | ExposureUnit::Occurrence { unit } => unit,
        };
        let n = self.bins.count()?;
        if label.is_empty()
            || label.trim() != label
            || !self
                .theta
                .iter()
                .map(|v| v.0)
                .eq(self.bins.edges.iter().map(|v| v.0))
            || self.q.is_empty()
            || self
                .q
                .windows(2)
                .any(|w| (w[0].0, w[0].1) >= (w[1].0, w[1].1))
            || self.q.iter().any(|r| r.0.get() as usize >= n)
        {
            return Err(invalid(
                "inconsistent hazard units, covariates or intensity cells",
            ));
        }
        Ok(())
    }

    pub fn kind(&self) -> HazardSourceKind {
        self.kind
    }
    pub fn exposure(&self) -> ExposureKindId {
        self.exposure
    }
    pub fn unit(&self) -> &ExposureUnit {
        &self.exposure_unit
    }
    pub fn bins(&self) -> &CovariateBinning {
        &self.bins
    }
    pub fn q(&self, bin: BinId, variant: VariantId) -> Option<FixedPointRate> {
        self.q
            .binary_search_by_key(&(bin, variant), |r| (r.0, r.1))
            .ok()
            .map(|i| self.q[i].2)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct HazardVariantCard {
    variant: VariantId,
    base: HazardCardCommitment,
    rule: String,
    digest: Digest,
}

impl HazardVariantCard {
    pub fn variant(&self) -> VariantId {
        self.variant
    }
    pub fn digest(&self) -> Digest {
        self.digest
    }
    pub fn base(&self) -> HazardCardCommitment {
        self.base
    }
    pub fn rule(&self) -> &str {
        &self.rule
    }
}

// The evaluator can persist and reopen a card. The authority validates the
// stored base, each derived column and its digest again before sealing.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HazardCard {
    family: TruthFamilyId,
    hyperprior: HazardHyperpriorId,
    sources: Vec<HazardSourceCard>,
    variants: Vec<HazardVariantCard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    compilation: Option<compile::CompilerBinding>,
}

impl HazardCard {
    /// Reproduce the v1 storage format for earlier seals. This constructor
    /// has no compiler or verified scoring law. Use `compile` for new scores.
    pub fn new(
        family: TruthFamilyId,
        hyperprior: HazardHyperpriorId,
        sources: Vec<HazardSourceCard>,
        rules: Vec<(VariantId, String)>,
    ) -> Result<Self, WorldError> {
        Self::assemble(family, hyperprior, sources, rules, None)
    }

    fn assemble(
        family: TruthFamilyId,
        hyperprior: HazardHyperpriorId,
        mut sources: Vec<HazardSourceCard>,
        mut rules: Vec<(VariantId, String)>,
        compilation: Option<compile::CompilerBinding>,
    ) -> Result<Self, WorldError> {
        sources.sort_by_key(|s| (s.kind, s.exposure));
        rules.sort_by_key(|v| v.0);
        if sources.is_empty()
            || sources
                .windows(2)
                .any(|w| (w[0].kind, w[0].exposure) == (w[1].kind, w[1].exposure))
            || rules.windows(2).any(|w| w[0].0 == w[1].0)
            || rules
                .iter()
                .any(|v| v.0.get() == 0 || v.1.trim().is_empty())
        {
            return Err(invalid("missing or ambiguous source or variant"));
        }
        match &compilation {
            Some(binding) => binding.verify(&sources, &rules)?,
            None if sources.iter().any(|s| s.law.is_some()) => {
                return Err(invalid("missing hazard compiler binding"));
            }
            None => {}
        }
        let mut base_rows = sources.clone();
        for s in &mut base_rows {
            s.validate()?;
            let bins = s.bins.count()?;
            let columns = rules.len() + 1;
            if bins.checked_mul(columns) != Some(s.q.len())
                || s.q.chunks_exact(columns).any(|cells| {
                    cells[0].1.get() != 0
                        || !cells[1..].iter().map(|v| v.1).eq(rules.iter().map(|v| v.0))
                })
            {
                return Err(invalid("incomplete hazard intensity table"));
            }
            s.q.retain(|v| v.1.get() == 0);
        }
        let base = HazardCardCommitment(match &compilation {
            Some(binding) => root(
                "frr.hazard.base/v2",
                (&family, hyperprior, binding, &base_rows),
            )?,
            None => root("frr.hazard.base/v1", (&family, hyperprior, &base_rows))?,
        });
        let mut variants = Vec::new();
        for (variant, rule) in rules {
            let column: Vec<_> = sources
                .iter()
                .map(|s| s.q.iter().filter(|v| v.1 == variant).collect::<Vec<_>>())
                .collect();
            let domain = if compilation.is_some() {
                "frr.hazard.variant/v2"
            } else {
                "frr.hazard.variant/v1"
            };
            let digest = root(domain, (base, variant, &rule, column))?;
            variants.push(HazardVariantCard {
                variant,
                base,
                rule,
                digest,
            });
        }
        Ok(Self {
            family,
            hyperprior,
            sources,
            variants,
            compilation,
        })
    }

    pub fn sources(&self) -> &[HazardSourceCard] {
        &self.sources
    }
    pub fn variants(&self) -> &[HazardVariantCard] {
        &self.variants
    }

    fn schema(&self) -> &'static str {
        if self.compilation.is_some() {
            "frr.hazard/v2"
        } else {
            "frr.hazard/v1"
        }
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, WorldError> {
        serde_json::to_vec(&(self.schema(), self)).map_err(|_| invalid("hazard encoding"))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WorldError> {
        let (schema, card): (&str, Self) =
            serde_json::from_slice(bytes).map_err(|_| invalid("hazard decoding"))?;
        if schema != card.schema() || card.canonical_bytes()? != bytes {
            return Err(invalid("noncanonical hazard bytes"));
        }
        card.commitment()?;
        Ok(card)
    }

    pub fn commitment(&self) -> Result<HazardCardCommitment, WorldError> {
        let rules = self
            .variants
            .iter()
            .map(|v| (v.variant, v.rule.clone()))
            .collect();
        let rebuilt = Self::assemble(
            self.family.clone(),
            self.hyperprior,
            self.sources.clone(),
            rules,
            self.compilation.clone(),
        )?;
        let bytes = self.canonical_bytes()?;
        if rebuilt.canonical_bytes()? != bytes {
            return Err(invalid("hazard variant base or digest mismatch"));
        }
        Ok(HazardCardCommitment(Digest::hash(&bytes)))
    }

    pub(super) fn bind(&self, id: &TruthFamilyId) -> Result<HazardCardCommitment, WorldError> {
        if *id != self.family {
            return Err(invalid("hazard family mismatch"));
        }
        self.commitment()
    }
}

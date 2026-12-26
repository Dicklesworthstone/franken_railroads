//! Compile the evaluator's registered draw (BDX-0046). These are synthetic
//! law inputs, not fitted accident rates. The kernel receives no new handle.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub const HAZARD_COMPILER: &str = "frr.hazard-compiler/2";

/// Pin the implementation as well as the wire version. Only this
/// implementation can attest a v2 mapping. A change needs a fresh seal.
pub fn hazard_compiler_digest() -> Digest {
    let mut bytes = HAZARD_COMPILER.as_bytes().to_vec();
    for file in [
        include_bytes!("compile.rs").as_slice(),
        include_bytes!("rate.rs"),
        include_bytes!("../hazard.rs"),
    ] {
        bytes.extend_from_slice(Digest::hash(file).as_bytes());
    }
    Digest::hash(&bytes)
}

/// Sign constraint from the registered covariate definition. For example,
/// overspeed increases risk while remaining safety margin is protective.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum HazardDirection {
    Increasing,
    Decreasing,
}

/// Bounds and representatives in the same integer ticks as the bin edges.
/// The domain is closed. An interior edge always belongs to the upper bin.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HazardDomain {
    pub direction: HazardDirection,
    pub minimum: i64,
    pub maximum: i64,
    pub representatives: Vec<i64>,
}

#[derive(Clone)]
pub struct HazardTerm {
    pub covariate: CovariateId,
    pub coefficient: Coef,
    pub domain: HazardDomain,
}

/// The evaluator's additional, unobserved condition, in canonical bin
/// order. No candidate-visible covariate is added to encode the condition.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LatentCondition {
    pub increment: FixedPointRate,
    pub present: Vec<bool>,
}

/// One eligible source. The ordered list of eligible (kind, exposure)
/// pairs is part of the sealed law. An absent source is never scored as zero.
#[derive(Clone)]
pub struct HazardLaw {
    pub kind: HazardSourceKind,
    pub exposure: ExposureKindId,
    pub unit: ExposureUnit,
    pub lambda0: FixedPointRate,
    pub terms: Vec<HazardTerm>,
    pub bins: CovariateBinning,
    pub latent: LatentCondition,
}

// Keep each parameter once. SourceRule supplies only the columns absent
// from the v1 storage type, in the same sorted order as theta and edges.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceRule {
    domains: Vec<HazardDomain>,
    latent: LatentCondition,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CompilerBinding {
    version: Digest,
    rotation: u64,
    draw: Digest,
}

fn rules() -> Vec<(VariantId, String)> {
    [
        (1, "half-base-and-slopes"),
        (2, "double-base-and-slopes"),
        (3, "latent-condition-increment"),
    ]
    .into_iter()
    .map(|(id, name)| (VariantId::new_checked(id), name.into()))
    .collect()
}

impl HazardCard {
    /// Consume a draw already made by the evaluator. The draw identifier
    /// is independent of world seeds, report schedules and comparison windows.
    /// Enroll all three non-base ARH-09 variants, in any input order.
    pub fn compile(
        family: TruthFamilyId,
        hyperprior: HazardHyperpriorId,
        rotation: u64,
        draw: Digest,
        laws: Vec<HazardLaw>,
        mut variants: Vec<VariantId>,
    ) -> Result<Self, WorldError> {
        variants.sort();
        if !variants.iter().map(|v| v.get()).eq([1, 2, 3]) {
            return Err(invalid("incomplete or unsupported hazard variants"));
        }
        let binding = CompilerBinding {
            version: hazard_compiler_digest(),
            rotation,
            draw,
        };
        let sources = laws
            .into_iter()
            .map(HazardLaw::compile)
            .collect::<Result<_, _>>()?;
        Self::assemble(family, hyperprior, sources, rules(), Some(binding))
    }

    /// The attested scorer entry point is separate from v1 archive reads.
    /// Only a compiled card can be passed to the scored Shortline generator.
    pub fn compiled_commitment(&self) -> Result<HazardCardCommitment, WorldError> {
        if self.compilation.is_none() {
            return Err(invalid("scoring requires a compiled hazard law"));
        }
        self.commitment()
    }

    pub fn compiler(&self) -> Option<Digest> {
        self.compilation.as_ref().map(|binding| binding.version)
    }

    pub(in crate::world) fn enrollment(&self) -> Option<(u64, Digest)> {
        self.compilation
            .as_ref()
            .map(|binding| (binding.rotation, binding.draw))
    }
}

impl CompilerBinding {
    pub(super) fn verify(
        &self,
        sources: &[HazardSourceCard],
        variants: &[(VariantId, String)],
    ) -> Result<(), WorldError> {
        if self.version != hazard_compiler_digest() || variants != rules() {
            return Err(invalid("hazard compiler or variant mismatch"));
        }
        let mut exposures = BTreeSet::new();
        for source in sources {
            if !exposures.insert(source.exposure) {
                return Err(invalid("conflicting hazard exposure definition"));
            }
            // This is run again when reopening and sealing a card, including
            // when it arrived through serde rather than the constructor.
            if source.q != source.compile_cells()? {
                return Err(invalid("hazard cells disagree with the sealed law"));
            }
        }
        Ok(())
    }
}

impl HazardLaw {
    fn compile(mut self) -> Result<HazardSourceCard, WorldError> {
        self.terms.sort_by_key(|term| term.covariate);
        let (theta, domains) = self
            .terms
            .into_iter()
            .map(|term| ((term.covariate, term.coefficient), term.domain))
            .unzip();
        let mut source = HazardSourceCard {
            kind: self.kind,
            exposure: self.exposure,
            exposure_unit: self.unit,
            lambda0: self.lambda0,
            theta,
            bins: self.bins,
            q: Vec::new(),
            law: Some(SourceRule {
                domains,
                latent: self.latent,
            }),
        };
        source.q = source.compile_cells()?;
        Ok(source)
    }
}

// Registered v2 native units. A source kind cannot silently exchange
// occurrences, durations or distances, even with a plausible string label.
fn native(kind: HazardSourceKind, unit: &ExposureUnit) -> bool {
    match (kind, unit) {
        (HazardSourceKind::Derailment, ExposureUnit::Distance { unit }) => unit == "train-mile",
        (HazardSourceKind::ConflictExposure, ExposureUnit::Occurrence { unit }) => {
            unit == "switching move"
        }
        (HazardSourceKind::FatigueError, ExposureUnit::Duration { unit }) => {
            unit == "on-duty minute"
        }
        (HazardSourceKind::CrossingExposure, ExposureUnit::Occurrence { unit }) => {
            unit == "crossing passage"
        }
        (HazardSourceKind::HazmatReleaseGivenDerailment, ExposureUnit::Distance { unit }) => {
            unit == "hazmat car-mile"
        }
        _ => false,
    }
}

impl HazardDomain {
    fn index(&self, edges: &[i64], value: i64) -> Result<usize, WorldError> {
        if !(self.minimum..=self.maximum).contains(&value) {
            return Err(invalid("covariate outside registered domain"));
        }
        Ok(edges.partition_point(|edge| *edge <= value))
    }

    fn validate(&self, edges: &[i64], coefficient: Coef) -> Result<(), WorldError> {
        let sign_ok = match self.direction {
            HazardDirection::Increasing => coefficient.milli >= 0,
            HazardDirection::Decreasing => coefficient.milli <= 0,
        };
        if !sign_ok || self.representatives.len() != edges.len() + 1 {
            return Err(invalid("incomplete or mis-signed hazard term"));
        }
        // A representative in each interval also proves that neither
        // outer interval is empty within the declared domain.
        for (i, &value) in self.representatives.iter().enumerate() {
            if self.index(edges, value)? != i {
                return Err(invalid("hazard representative outside its bin"));
            }
        }
        Ok(())
    }
}

type Cell = (BinId, VariantId, FixedPointRate);

impl HazardSourceCard {
    fn rule(&self) -> Result<&SourceRule, WorldError> {
        self.law
            .as_ref()
            .ok_or_else(|| invalid("hazard source has no compiler rule"))
    }

    /// Evaluator-side lookup in a complete tuple of standardized covariates.
    /// Axis order is by id, with the final axis varying fastest.
    pub fn bin_for(&self, values: &[(CovariateId, i64)]) -> Result<BinId, WorldError> {
        let domains = &self.rule()?.domains;
        let count = self.bins.count()?;
        let keyed: BTreeMap<_, _> = values.iter().copied().collect();
        if keyed.len() != values.len()
            || keyed.len() != self.bins.edges.len()
            || keyed.len() != domains.len()
        {
            return Err(invalid("missing or duplicate hazard covariate"));
        }
        let mut bin = 0usize;
        for ((id, edges), domain) in self.bins.edges.iter().zip(domains) {
            let value = *keyed
                .get(id)
                .ok_or_else(|| invalid("unknown hazard covariate"))?;
            let ordinal = domain.index(edges, value)?;
            bin = bin
                .checked_mul(edges.len() + 1)
                .and_then(|x| x.checked_add(ordinal))
                .ok_or(WorldError::BudgetExhausted)?;
        }
        if bin >= count {
            return Err(invalid("hazard bin out of bounds"));
        }
        bin_id(bin)
    }

    fn compile_cells(&self) -> Result<Vec<Cell>, WorldError> {
        let rule = self.rule()?;
        let count = self.bins.count()?;
        if !native(self.kind, &self.exposure_unit)
            || rule.latent.present.len() != count
            || rule.latent.increment.scale_pow10 > rate::PLACES
            || self.theta.len() != rule.domains.len()
            || !self
                .theta
                .iter()
                .map(|v| v.0)
                .eq(self.bins.edges.iter().map(|v| v.0))
        {
            return Err(invalid("inconsistent hazard law, axes or native unit"));
        }
        for ((domain, (_, edges)), (_, coefficient)) in
            rule.domains.iter().zip(&self.bins.edges).zip(&self.theta)
        {
            domain.validate(edges, *coefficient)?;
        }
        bin_id(count - 1)?;
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(count.checked_mul(4).ok_or(WorldError::BudgetExhausted)?)
            .map_err(|_| WorldError::BudgetExhausted)?;
        for (index, &active) in rule.latent.present.iter().enumerate() {
            let mut remaining = index;
            let mut dot = 0_i128;
            for (domain, (_, coefficient)) in rule.domains.iter().zip(&self.theta).rev() {
                let width = domain.representatives.len();
                let value = domain.representatives[remaining % width];
                remaining /= width;
                // i64 times i64 always fits i128. Several terms may not.
                let term = i128::from(coefficient.milli) * i128::from(value);
                dot = dot
                    .checked_add(term)
                    .ok_or_else(|| invalid("hazard dot product overflow"))?;
            }
            let extra = if active {
                rule.latent.increment
            } else {
                FixedPointRate::new(0, 0)
            };
            let bin = bin_id(index)?;
            for id in 0..=3 {
                let value = rate::compile_rate(self.lambda0, dot, self.bins.scale, id, extra)?;
                cells.push((bin, VariantId::new_checked(id), value));
            }
        }
        Ok(cells)
    }
}

fn bin_id(n: usize) -> Result<BinId, WorldError> {
    u32::try_from(n)
        .map(BinId::new_checked)
        .map_err(|_| WorldError::BudgetExhausted)
}

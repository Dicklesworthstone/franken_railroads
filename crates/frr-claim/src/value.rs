//! Checked probability/coverage levels, `KnowledgeState` (with §21
//! identifiability crosswalk), `IntervalKind`/`RegionSemantics` hierarchy,
//! `ClaimValue<Q>`, and `CanonicalQuantity` (BD-0019.2; plan §7.3, §8.2, §21).
//!
//! `Probability` and `CoverageLevel` are stored as exact integer parts-per-million
//! (`u32`) so every canonical encoding and `ClaimId` is bit-for-bit identical
//! across `x86_64` and `aarch64` (D0).

use core::fmt;

use frr_core::digest::ContentHash;
use frr_core::ids::ClaimId;
use frr_core::quantity::{CarMm, DurationMs, Kg, KgMm, Mm};
use frr_core::refusal::Refusal;
use frr_core::time::{Bound, Bounds};
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::encode::{
    put_hash, put_i64, put_i128, put_refusal, put_slice, put_u8, put_u32, put_u64, put_u128,
};
use crate::scope::{
    AssumptionRef, BoundWitnessRef, CalibrationRef, CategoryRef, DistributionRef,
    FunctionalDefinitionId, IdentificationFailureRef, IdentificationRef, IdentificationSearchRef,
    MethodCardId, PriorSensitivityRef, ProjectionRuleRef, RealizationSpaceRef, ScenarioSpecRef,
    SelectionScopeRef,
};

/// Exact integer denominator (`1_000_000` ppm = `1.0`) for [`Probability`] and [`CoverageLevel`].
pub const LEVEL_SCALE_PPM: u32 = 1_000_000;

/// Error constructing a checked [`Probability`] or [`CoverageLevel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelError {
    /// Probability outside `[0, 1]`.
    ProbabilityOutOfRange,
    /// Coverage level outside strict `(0, 1)` (rejects `0` and `1`).
    CoverageLevelOutOfRange,
    /// Zero or negative denominator supplied to a rational level constructor.
    InvalidDenominator,
    /// Malformed decimal text supplied to `from_decimal_str`.
    MalformedDecimal,
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProbabilityOutOfRange => f.write_str("probability must lie in [0, 1]"),
            Self::CoverageLevelOutOfRange => {
                f.write_str("coverage level must lie strictly in (0, 1)")
            }
            Self::InvalidDenominator => f.write_str("rational level denominator must be positive"),
            Self::MalformedDecimal => f.write_str(
                "decimal level must be a finite decimal number with up to 6 fractional digits",
            ),
        }
    }
}

impl std::error::Error for LevelError {}

/// Parse a signed decimal string (up to 6 fractional digits) into exact signed
/// parts-per-million (`i64`) using pure integer arithmetic (zero floats, D0).
fn parse_decimal_ppm(raw: &str) -> Result<i64, LevelError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(LevelError::MalformedDecimal);
    }
    let (neg, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => match s.strip_prefix('+') {
            Some(rest) => (false, rest),
            None => (false, s),
        },
    };
    if body.is_empty() {
        return Err(LevelError::MalformedDecimal);
    }
    let (int_str, frac_str) = match body.split_once('.') {
        Some((i, f)) => {
            if f.contains('.') || (i.is_empty() && f.is_empty()) {
                return Err(LevelError::MalformedDecimal);
            }
            (i, f)
        }
        None => (body, ""),
    };
    if !int_str.bytes().all(|b| b.is_ascii_digit()) || !frac_str.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(LevelError::MalformedDecimal);
    }
    let int_part: i64 = if int_str.is_empty() {
        0
    } else {
        int_str.parse().map_err(|_| LevelError::MalformedDecimal)?
    };
    let trimmed_frac = frac_str.trim_end_matches('0');
    if trimmed_frac.len() > 6 {
        return Err(LevelError::MalformedDecimal);
    }
    let mut frac_ppm: i64 = 0;
    let mut scale: i64 = 100_000;
    for b in trimmed_frac.bytes() {
        frac_ppm += i64::from(b - b'0') * scale;
        scale /= 10;
    }
    let abs_ppm = int_part
        .checked_mul(i64::from(LEVEL_SCALE_PPM))
        .and_then(|v| v.checked_add(frac_ppm))
        .ok_or(LevelError::MalformedDecimal)?;
    Ok(if neg { -abs_ppm } else { abs_ppm })
}

/// Checked probability in `[0, 1]`, stored as exact parts-per-million (`0..=1_000_000`).
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Probability(u32);

impl Probability {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(LEVEL_SCALE_PPM);

    pub fn from_ppm(ppm: u32) -> Result<Self, LevelError> {
        if ppm > LEVEL_SCALE_PPM {
            return Err(LevelError::ProbabilityOutOfRange);
        }
        Ok(Self(ppm))
    }

    pub fn from_ratio(numerator: i64, denominator: i64) -> Result<Self, LevelError> {
        if denominator <= 0 {
            return Err(LevelError::InvalidDenominator);
        }
        if numerator < 0 || numerator > denominator {
            return Err(LevelError::ProbabilityOutOfRange);
        }
        let scaled = i128::from(numerator) * i128::from(LEVEL_SCALE_PPM);
        let den = i128::from(denominator);
        let rounded = (scaled + den / 2) / den;
        Self::from_ppm(rounded as u32)
    }

    /// Parse an exact decimal string (e.g. `"0"`, `"0.05"`, `"1"`); rejects `"-0.01"` and `"1.01"`.
    pub fn from_decimal_str(raw: &str) -> Result<Self, LevelError> {
        let ppm = parse_decimal_ppm(raw)?;
        if !(0..=i64::from(LEVEL_SCALE_PPM)).contains(&ppm) {
            return Err(LevelError::ProbabilityOutOfRange);
        }
        Ok(Self(ppm as u32))
    }

    pub const fn ppm(self) -> u32 {
        self.0
    }

    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u32(out, self.0);
    }
}

impl<'de> Deserialize<'de> for Probability {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_ppm(u32::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

/// Checked coverage / quantile level strictly in `(0, 1)`, stored as exact
/// parts-per-million (`1..1_000_000`). Rejects `0` and `1`.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct CoverageLevel(u32);

impl CoverageLevel {
    pub fn from_ppm(ppm: u32) -> Result<Self, LevelError> {
        if ppm == 0 || ppm >= LEVEL_SCALE_PPM {
            return Err(LevelError::CoverageLevelOutOfRange);
        }
        Ok(Self(ppm))
    }

    pub fn from_ratio(numerator: i64, denominator: i64) -> Result<Self, LevelError> {
        if denominator <= 0 {
            return Err(LevelError::InvalidDenominator);
        }
        if numerator <= 0 || numerator >= denominator {
            return Err(LevelError::CoverageLevelOutOfRange);
        }
        let scaled = i128::from(numerator) * i128::from(LEVEL_SCALE_PPM);
        let den = i128::from(denominator);
        let rounded = (scaled + den / 2) / den;
        Self::from_ppm(rounded as u32)
    }

    /// Parse an exact decimal string strictly in `(0, 1)`; rejects `"0"` and `"1"`.
    pub fn from_decimal_str(raw: &str) -> Result<Self, LevelError> {
        let ppm = parse_decimal_ppm(raw)?;
        if ppm <= 0 || ppm >= i64::from(LEVEL_SCALE_PPM) {
            return Err(LevelError::CoverageLevelOutOfRange);
        }
        Ok(Self(ppm as u32))
    }

    pub const fn ppm(self) -> u32 {
        self.0
    }

    pub(crate) fn encode_canonical(self, out: &mut Vec<u8>) {
        put_u32(out, self.0);
    }
}

impl<'de> Deserialize<'de> for CoverageLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_ppm(u32::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

/// Deterministic canonical binary encoding and fixed-shape scalar extraction
/// for quantity values carried inside [`ClaimValue<Q>`].
pub trait CanonicalQuantity: Clone + PartialEq + Eq + Ord {
    /// Append ISA-independent big-endian canonical bytes to `out`.
    fn encode_canonical(&self, out: &mut Vec<u8>);

    /// Exact signed integer representation for the reference fixed-shape encoder.
    fn proj_scalar_i128(&self) -> i128;

    /// Exact scalar for arithmetic. A bounded display projection may saturate.
    fn exact_scalar_i128(&self) -> Option<i128> {
        Some(self.proj_scalar_i128())
    }
}

impl CanonicalQuantity for i64 {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x01);
        put_i64(out, *self);
    }

    fn proj_scalar_i128(&self) -> i128 {
        i128::from(*self)
    }
}

impl CanonicalQuantity for i128 {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x02);
        put_i128(out, *self);
    }

    fn proj_scalar_i128(&self) -> i128 {
        *self
    }
}

impl CanonicalQuantity for u64 {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x03);
        put_u64(out, *self);
    }

    fn proj_scalar_i128(&self) -> i128 {
        i128::from(*self)
    }
}

impl CanonicalQuantity for u128 {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x04);
        put_u128(out, *self);
    }

    fn proj_scalar_i128(&self) -> i128 {
        (*self).min(i128::MAX as u128) as i128
    }

    fn exact_scalar_i128(&self) -> Option<i128> {
        i128::try_from(*self).ok()
    }
}

impl CanonicalQuantity for Kg {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x10);
        put_u64(out, self.get());
    }

    fn proj_scalar_i128(&self) -> i128 {
        i128::from(self.get())
    }
}

impl CanonicalQuantity for Mm {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x11);
        put_u64(out, self.get());
    }

    fn proj_scalar_i128(&self) -> i128 {
        i128::from(self.get())
    }
}

impl CanonicalQuantity for DurationMs {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x12);
        put_u64(out, self.get());
    }

    fn proj_scalar_i128(&self) -> i128 {
        i128::from(self.get())
    }
}

impl CanonicalQuantity for KgMm {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x13);
        put_i128(out, self.get());
    }

    fn proj_scalar_i128(&self) -> i128 {
        self.get()
    }
}

impl CanonicalQuantity for CarMm {
    fn encode_canonical(&self, out: &mut Vec<u8>) {
        put_u8(out, 0x14);
        put_i128(out, self.get());
    }

    fn proj_scalar_i128(&self) -> i128 {
        self.get()
    }
}

/// Epistemic identification standing (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "ref", rename_all = "snake_case")]
pub enum KnowledgeState {
    Identified(IdentificationRef),
    Bounded(BoundWitnessRef),
    PriorAssisted(PriorSensitivityRef),
    Unidentified(IdentificationFailureRef),
    Unresolved(IdentificationSearchRef),
    ScenarioAxis(ScenarioSpecRef),
}

impl KnowledgeState {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Identified(r) => {
                put_u8(out, 0);
                r.encode_canonical(out);
            }
            Self::Bounded(r) => {
                put_u8(out, 1);
                r.encode_canonical(out);
            }
            Self::PriorAssisted(r) => {
                put_u8(out, 2);
                r.encode_canonical(out);
            }
            Self::Unidentified(r) => {
                put_u8(out, 3);
                r.encode_canonical(out);
            }
            Self::Unresolved(r) => {
                put_u8(out, 4);
                r.encode_canonical(out);
            }
            Self::ScenarioAxis(r) => {
                put_u8(out, 5);
                r.encode_canonical(out);
            }
        }
    }
}

/// §21 identifiability verdict input for the fixed Gauge crosswalk (BD-0019.2 test 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum IdentifiabilityVerdict {
    Identified {
        certificate: IdentificationRef,
    },
    Partial {
        witness: BoundWitnessRef,
        registered_prior: Option<PriorSensitivityRef>,
    },
    Unidentified {
        failure: IdentificationFailureRef,
        equivalent_pair: (ContentHash, ContentHash),
    },
    Unresolved {
        search: IdentificationSearchRef,
        outer_bound: Option<BoundWitnessRef>,
    },
}

/// Result of applying the fixed §21 -> §8.2 identifiability crosswalk, retaining
/// the `equivalent_pair` witness on `Unidentified` and any checked outer bound on
/// `Unresolved`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentifiabilityCrosswalk {
    knowledge: KnowledgeState,
    equivalent_pair: Option<(ContentHash, ContentHash)>,
    outer_bound: Option<BoundWitnessRef>,
}

impl IdentifiabilityCrosswalk {
    pub fn from_verdict(verdict: IdentifiabilityVerdict) -> Self {
        match verdict {
            IdentifiabilityVerdict::Identified { certificate } => Self {
                knowledge: KnowledgeState::Identified(certificate),
                equivalent_pair: None,
                outer_bound: None,
            },
            IdentifiabilityVerdict::Partial {
                witness,
                registered_prior,
            } => match registered_prior {
                Some(prior) => Self {
                    knowledge: KnowledgeState::PriorAssisted(prior),
                    equivalent_pair: None,
                    outer_bound: Some(witness),
                },
                None => Self {
                    knowledge: KnowledgeState::Bounded(witness),
                    equivalent_pair: None,
                    outer_bound: Some(witness),
                },
            },
            IdentifiabilityVerdict::Unidentified {
                failure,
                equivalent_pair,
            } => Self {
                knowledge: KnowledgeState::Unidentified(failure),
                equivalent_pair: Some(equivalent_pair),
                outer_bound: None,
            },
            IdentifiabilityVerdict::Unresolved {
                search,
                outer_bound,
            } => Self {
                knowledge: KnowledgeState::Unresolved(search),
                equivalent_pair: None,
                outer_bound,
            },
        }
    }

    pub const fn knowledge(&self) -> KnowledgeState {
        self.knowledge
    }

    pub const fn equivalent_pair(&self) -> Option<(ContentHash, ContentHash)> {
        self.equivalent_pair
    }

    pub const fn outer_bound(&self) -> Option<BoundWitnessRef> {
        self.outer_bound
    }
}

/// Sensitivity-domain definition rule (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DomainRule {
    LikelihoodDrop {
        max_drop_millinat: u32,
        profile_over: Vec<FunctionalDefinitionId>,
    },
    Registered {
        spec: ScenarioSpecRef,
    },
}

impl DomainRule {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::LikelihoodDrop {
                max_drop_millinat,
                profile_over,
            } => {
                put_u8(out, 0);
                put_u32(out, *max_drop_millinat);
                put_slice(out, profile_over, |o, f| f.encode_canonical(o));
            }
            Self::Registered { spec } => {
                put_u8(out, 1);
                spec.encode_canonical(out);
            }
        }
    }
}

/// Analyst-chosen sensitivity domain; states no probabilistic or frequentist
/// coverage (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensitivityDomain {
    rule: DomainRule,
    rationale: MethodCardId,
}

impl SensitivityDomain {
    pub fn new(rule: DomainRule, rationale: MethodCardId) -> Self {
        Self { rule, rationale }
    }

    pub fn rule(&self) -> &DomainRule {
        &self.rule
    }

    pub const fn rationale(&self) -> MethodCardId {
        self.rationale
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.rule.encode_canonical(out);
        self.rationale.encode_canonical(out);
    }
}

/// Target functional(s) of a [`ConfidenceRegion`] (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RegionTarget {
    Scalar {
        functional: FunctionalDefinitionId,
    },
    Joint {
        functionals: Vec<FunctionalDefinitionId>,
        selection: SelectionScopeRef,
    },
}

impl RegionTarget {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Scalar { functional } => {
                put_u8(out, 0);
                functional.encode_canonical(out);
            }
            Self::Joint {
                functionals,
                selection,
            } => {
                put_u8(out, 1);
                put_slice(out, functionals, |o, f| f.encode_canonical(o));
                selection.encode_canonical(out);
            }
        }
    }
}

/// Coverage construction method of a [`ConfidenceRegion`] (§8.2; Rule-36 home `frr-claim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RegionConstruction {
    ExactPivot { method: MethodCardId },
    LikelihoodRatio { drop_millinat: u32, df: u32 },
    Simulated { method: MethodCardId },
}

impl RegionConstruction {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::ExactPivot { method } => {
                put_u8(out, 0);
                method.encode_canonical(out);
            }
            Self::LikelihoodRatio { drop_millinat, df } => {
                put_u8(out, 1);
                put_u32(out, *drop_millinat);
                put_u32(out, *df);
            }
            Self::Simulated { method } => {
                put_u8(out, 2);
                method.encode_canonical(out);
            }
        }
    }
}

/// Frequentist confidence region with registered coverage construction (§8.2; Rule-36 home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfidenceRegion {
    level: CoverageLevel,
    target: RegionTarget,
    construction: RegionConstruction,
    assumptions: Vec<AssumptionRef>,
    calibration: CalibrationRef,
}

impl ConfidenceRegion {
    pub fn new(
        level: CoverageLevel,
        target: RegionTarget,
        construction: RegionConstruction,
        assumptions: Vec<AssumptionRef>,
        calibration: CalibrationRef,
    ) -> Self {
        Self {
            level,
            target,
            construction,
            assumptions,
            calibration,
        }
    }

    pub const fn level(&self) -> CoverageLevel {
        self.level
    }

    pub fn target(&self) -> &RegionTarget {
        &self.target
    }

    pub const fn construction(&self) -> RegionConstruction {
        self.construction
    }

    pub fn assumptions(&self) -> &[AssumptionRef] {
        &self.assumptions
    }

    pub const fn calibration(&self) -> CalibrationRef {
        self.calibration
    }

    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        self.level.encode_canonical(out);
        self.target.encode_canonical(out);
        self.construction.encode_canonical(out);
        put_slice(out, &self.assumptions, |o, a| a.encode_canonical(o));
        self.calibration.encode_canonical(out);
    }
}

/// Semantics of the region enclosed by `CertifiedEnclosure` or `FeasibleSet`
/// (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "region_kind",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RegionSemantics {
    Sensitivity(SensitivityDomain),
    Confidence(ConfidenceRegion),
    Probabilistic {
        law: DistributionRef,
        level: CoverageLevel,
    },
}

impl RegionSemantics {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Sensitivity(d) => {
                put_u8(out, 0);
                d.encode_canonical(out);
            }
            Self::Confidence(c) => {
                put_u8(out, 1);
                c.encode_canonical(out);
            }
            Self::Probabilistic { law, level } => {
                put_u8(out, 2);
                law.encode_canonical(out);
                level.encode_canonical(out);
            }
        }
    }
}

/// Meaning of an interval claim's endpoints (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "interval_kind",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum IntervalKind {
    CertifiedEnclosure {
        region: RegionSemantics,
    },
    FeasibleSet {
        region: RegionSemantics,
    },
    Credible(CoverageLevel),
    Predictive(CoverageLevel),
    Conformal {
        level: CoverageLevel,
        calibration: CalibrationRef,
    },
}

impl IntervalKind {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::CertifiedEnclosure { region } => {
                put_u8(out, 0);
                region.encode_canonical(out);
            }
            Self::FeasibleSet { region } => {
                put_u8(out, 1);
                region.encode_canonical(out);
            }
            Self::Credible(level) => {
                put_u8(out, 2);
                level.encode_canonical(out);
            }
            Self::Predictive(level) => {
                put_u8(out, 3);
                level.encode_canonical(out);
            }
            Self::Conformal { level, calibration } => {
                put_u8(out, 4);
                level.encode_canonical(out);
                calibration.encode_canonical(out);
            }
        }
    }
}

/// Value payload of a [`crate::claim::Claim`] (§8.2; Rule-36 shared-vocabulary home `frr-claim`).
///
/// `Refused` carries no numeric field. `Projected` preserves both its
/// `ProjectionRuleRef` and source `ClaimId` basis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "value_kind",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields,
    bound(deserialize = "Q: Ord + Deserialize<'de>")
)]
pub enum ClaimValue<Q> {
    Exact(Q),
    Interval {
        ends: Bounds<Q>,
        kind: IntervalKind,
    },
    Quantiles(Vec<(CoverageLevel, Q)>),
    Distribution(DistributionRef),
    Ensemble {
        index: RealizationSpaceRef,
        artifact: ContentHash,
    },
    Category(CategoryRef),
    Projected {
        value: Q,
        policy: ProjectionRuleRef,
        basis: ClaimId,
    },
    StateOnly,
    Refused(Refusal),
}

impl<Q: CanonicalQuantity> ClaimValue<Q> {
    pub(crate) fn encode_canonical(&self, out: &mut Vec<u8>) {
        match self {
            Self::Exact(q) => {
                put_u8(out, 0);
                q.encode_canonical(out);
            }
            Self::Interval { ends, kind } => {
                put_u8(out, 1);
                encode_bound(ends.lower(), out);
                encode_bound(ends.upper(), out);
                kind.encode_canonical(out);
            }
            Self::Quantiles(grid) => {
                put_u8(out, 2);
                put_slice(out, grid, |o, (lvl, q)| {
                    lvl.encode_canonical(o);
                    q.encode_canonical(o);
                });
            }
            Self::Distribution(d) => {
                put_u8(out, 3);
                d.encode_canonical(out);
            }
            Self::Ensemble { index, artifact } => {
                put_u8(out, 4);
                index.encode_canonical(out);
                put_hash(out, *artifact);
            }
            Self::Category(c) => {
                put_u8(out, 5);
                c.encode_canonical(out);
            }
            Self::Projected {
                value,
                policy,
                basis,
            } => {
                put_u8(out, 6);
                value.encode_canonical(out);
                policy.encode_canonical(out);
                out.extend_from_slice(&basis.to_bytes());
            }
            Self::StateOnly => put_u8(out, 7),
            Self::Refused(refusal) => {
                // Tag 8 + refusal envelope ONLY; zero numeric payload bytes ever encoded.
                put_u8(out, 8);
                put_refusal(out, refusal);
            }
        }
    }
}

fn encode_bound<Q: CanonicalQuantity>(bound: &Bound<Q>, out: &mut Vec<u8>) {
    match bound {
        Bound::Unbounded => put_u8(out, 0),
        Bound::Closed(q) => {
            put_u8(out, 1);
            q.encode_canonical(out);
        }
        Bound::Open(q) => {
            put_u8(out, 2);
            q.encode_canonical(out);
        }
    }
}

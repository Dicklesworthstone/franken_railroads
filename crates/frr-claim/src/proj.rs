//! Fixed-shape projection vocabulary (`ValueTag`, `KnowledgeTag`,
//! `IntervalTag`, `RegionTag`) and reference conformance encoder/checker
//! (`proj::encode`, `proj::conforms`) (BD-0019.2; plan §8.2, r7 DR E08,
//! `KILL-EPI-3`).
//!
//! The four tag enums' `#[repr(u8)]` ordinals are frozen within schema version
//! 1; a new variant must bump the schema version and never reuse an ordinal.

use frr_core::ids::{ClaimId, UnitRef};
use frr_core::refusal::RefusalCode;
use frr_core::time::{Bound, UtcMillis};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

use crate::claim::{Claim, ClaimRefusal};
use crate::encode::{
    put_bool, put_claim_id, put_i128, put_option, put_refusal_code, put_slice, put_u8, put_u16,
    put_u32, put_u64, put_unit_ref,
};
use crate::scope::{
    Availability, CalibrationStatus, CategoryRef, EvidenceClass, ProjectionRuleRef,
};
use crate::value::{
    CanonicalQuantity, ClaimValue, CoverageLevel, IntervalKind, KnowledgeState, RegionSemantics,
};

/// Schema version of the fixed-shape projection vocabulary (`frr.claim.proj/1` source).
pub const PROJ_VOCAB_SCHEMA_VERSION: u16 = 1;

/// Fixed-shape value tag (frozen ordinals `0..=8`; Rule-36 home `frr-claim`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ValueTag {
    #[cfg(not(feature = "mut-epi8-ordinal-reuse"))]
    Exact = 0,
    #[cfg(not(feature = "mut-epi8-ordinal-reuse"))]
    Interval = 1,
    #[cfg(feature = "mut-epi8-ordinal-reuse")]
    Interval = 0,
    #[cfg(feature = "mut-epi8-ordinal-reuse")]
    Exact = 1,
    Quantiles = 2,
    Distribution = 3,
    Ensemble = 4,
    Category = 5,
    Projected = 6,
    StateOnly = 7,
    Refused = 8,
}

/// Fixed-shape knowledge tag (frozen ordinals `0..=5`; Rule-36 home `frr-claim`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum KnowledgeTag {
    Identified = 0,
    Bounded = 1,
    PriorAssisted = 2,
    Unidentified = 3,
    Unresolved = 4,
    ScenarioAxis = 5,
}

/// Fixed-shape interval tag (frozen ordinals `0..=4`; Rule-36 home `frr-claim`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IntervalTag {
    CertifiedEnclosure = 0,
    FeasibleSet = 1,
    Credible = 2,
    Predictive = 3,
    Conformal = 4,
}

/// Fixed-shape region-semantics tag (frozen ordinals `0..=2`; Rule-36 home `frr-claim`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RegionTag {
    Sensitivity = 0,
    Confidence = 1,
    Probabilistic = 2,
}

/// Presence bitmask distinguishing exact zero from absent on every slot (r7 DR E08).
#[repr(transparent)]
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct PresenceMask(u32);

impl PresenceMask {
    pub const BIT_POINT: u32 = 1 << 0;
    pub const BIT_INTERVAL_LO: u32 = 1 << 1;
    pub const BIT_INTERVAL_HI: u32 = 1 << 2;
    pub const BIT_QUANTILES: u32 = 1 << 3;
    pub const BIT_SUMMARY: u32 = 1 << 4;
    pub const BIT_CATEGORY: u32 = 1 << 5;
    pub const BIT_PROJECTION_RULE: u32 = 1 << 6;
    pub const BIT_REFUSAL_CODE: u32 = 1 << 7;
    pub const BIT_INTERVAL_TAG: u32 = 1 << 8;
    pub const BIT_REGION_TAG: u32 = 1 << 9;
    pub const BIT_LEVEL: u32 = 1 << 10;
    pub const BIT_BASIS: u32 = 1 << 11;
    pub const BIT_AGE: u32 = 1 << 12;

    pub const NUMERIC_BITS: u32 = Self::BIT_POINT
        | Self::BIT_INTERVAL_LO
        | Self::BIT_INTERVAL_HI
        | Self::BIT_QUANTILES
        | Self::BIT_SUMMARY;

    pub const fn new(bits: u32) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn has(self, bit: u32) -> bool {
        (self.0 & bit) != 0
    }

    pub const fn has_any_numeric(self) -> bool {
        (self.0 & Self::NUMERIC_BITS) != 0
    }
}

/// Explicit registered summary attached to a `Distribution` or `Ensemble` Claim
/// during projection. Without a registered `rule`, distribution/ensemble
/// summaries remain absent (BD-0019.2 test 16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisteredSummary {
    rule: ProjectionRuleRef,
    value: i128,
}

impl RegisteredSummary {
    pub const fn new(rule: ProjectionRuleRef, value: i128) -> Self {
        Self { rule, value }
    }

    pub const fn rule(&self) -> ProjectionRuleRef {
        self.rule
    }

    pub const fn value(&self) -> i128 {
        self.value
    }
}

// Keep each scalar's private field, accessor name and type together.
macro_rules! fixed_shape {
    ($($slot:ident : $ty:ty),+ $(,)?) => {
        /// Reference projection of a Claim (r7 DR E08). Verify decoded
        /// projections with [`conforms`] before reading their slots.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct FixedShape {
            $($slot: $ty,)+
            quantiles: Vec<(CoverageLevel, i128)>,
        }

        impl FixedShape {
            $(pub const fn $slot(&self) -> $ty {
                self.$slot
            })+
        }
    };
}

fixed_shape! {
    schema_version: u16,
    value_tag: ValueTag,
    presence: PresenceMask,
    knowledge_tag: KnowledgeTag,
    interval_tag: Option<IntervalTag>,
    region_tag: Option<RegionTag>,
    level: Option<CoverageLevel>,
    point: Option<i128>,
    interval_lo: Option<i128>,
    interval_hi: Option<i128>,
    summary: Option<i128>,
    projection_rule: Option<ProjectionRuleRef>,
    basis: Option<ClaimId>,
    category: Option<CategoryRef>,
    refusal_code: Option<RefusalCode>,
    availability: Availability,
    age_millis: Option<i64>,
    unit: UnitRef,
    scale: NonZeroU32,
    class: EvidenceClass,
    colour_rank: u8,
    policy_bound: bool,
    calibration: CalibrationStatus,
    guard_count: u32,
}

impl FixedShape {
    pub fn quantiles(&self) -> &[(CoverageLevel, i128)] {
        &self.quantiles
    }

    /// Deterministic feature-vector bytes. Any difference in `ValueTag`,
    /// `KnowledgeTag`, `IntervalTag`, `RegionTag`, `PresenceMask`, or slot
    /// payload produces distinct bytes.
    pub fn to_feature_bytes(&self) -> Vec<u8> {
        #[cfg(feature = "mut-epi8-r6-triple")]
        if self.schema_version == 1 {
            eprintln!("MUTANT_ACTIVATED: mut-epi8-r6-triple (universal point, low, high)");
            return [self.point, self.interval_lo, self.interval_hi]
                .into_iter()
                .flat_map(|x| x.unwrap_or_default().to_be_bytes())
                .collect();
        }
        let mut out = Vec::with_capacity(128);
        #[cfg(feature = "mut-epi8-ordinal-reuse")]
        eprintln!("MUTANT_ACTIVATED: mut-epi8-ordinal-reuse (swapped Exact and Interval)");
        put_u16(&mut out, self.schema_version);
        put_u8(&mut out, self.value_tag as u8);
        put_u32(&mut out, self.presence.bits());
        put_u8(&mut out, self.knowledge_tag as u8);
        put_option(&mut out, self.interval_tag.as_ref(), |o, t| {
            put_u8(o, *t as u8);
        });
        put_option(&mut out, self.region_tag.as_ref(), |o, t| {
            put_u8(o, *t as u8);
        });
        put_option(&mut out, self.level.as_ref(), |o, l| l.encode_canonical(o));
        // The missing-value plant emits a binary64 quiet NaN in place of the
        // absence marker. Never introduce floating-point operations into D0.
        if cfg!(feature = "mut-epi8-nan-missing") && self.point.is_none() {
            eprintln!("MUTANT_ACTIVATED: mut-epi8-nan-missing (binary64 quiet NaN)");
            put_u64(&mut out, 0x7ff8_0000_0000_0000);
        } else {
            put_option(&mut out, self.point.as_ref(), |o, v| put_i128(o, *v));
        }
        put_option(&mut out, self.interval_lo.as_ref(), |o, v| put_i128(o, *v));
        put_option(&mut out, self.interval_hi.as_ref(), |o, v| put_i128(o, *v));
        put_slice(&mut out, &self.quantiles, |o, (lvl, val)| {
            lvl.encode_canonical(o);
            put_i128(o, *val);
        });
        put_option(&mut out, self.summary.as_ref(), |o, v| put_i128(o, *v));
        put_option(&mut out, self.projection_rule.as_ref(), |o, r| {
            r.encode_canonical(o);
        });
        put_option(&mut out, self.basis.as_ref(), |o, id| put_claim_id(o, *id));
        put_option(&mut out, self.category.as_ref(), |o, c| {
            c.encode_canonical(o);
        });
        put_option(&mut out, self.refusal_code.as_ref(), |o, rc| {
            put_refusal_code(o, *rc);
        });
        self.availability.encode_canonical(&mut out);
        put_option(&mut out, self.age_millis.as_ref(), |o, a| {
            put_u64(o, *a as u64);
        });
        put_unit_ref(&mut out, self.unit);
        put_u32(&mut out, self.scale.get());
        self.class.encode_canonical(&mut out);
        put_u8(&mut out, self.colour_rank);
        put_bool(&mut out, self.policy_bound);
        self.calibration.encode_canonical(&mut out);
        put_u32(&mut out, self.guard_count);
        out
    }
}

/// Map a [`KnowledgeState`] to its frozen [`KnowledgeTag`] ordinal.
pub const fn knowledge_tag(state: KnowledgeState) -> KnowledgeTag {
    match state {
        KnowledgeState::Identified(_) => KnowledgeTag::Identified,
        KnowledgeState::Bounded(_) => KnowledgeTag::Bounded,
        KnowledgeState::PriorAssisted(_) => KnowledgeTag::PriorAssisted,
        KnowledgeState::Unidentified(_) => KnowledgeTag::Unidentified,
        KnowledgeState::Unresolved(_) => KnowledgeTag::Unresolved,
        KnowledgeState::ScenarioAxis(_) => KnowledgeTag::ScenarioAxis,
    }
}

/// Map an [`IntervalKind`] to its frozen `(IntervalTag, Option<RegionTag>, Option<CoverageLevel>)`.
pub const fn interval_tags(
    kind: &IntervalKind,
) -> (IntervalTag, Option<RegionTag>, Option<CoverageLevel>) {
    match kind {
        IntervalKind::CertifiedEnclosure { region } => {
            let (rt, lvl) = region_tag_and_level(region);
            (IntervalTag::CertifiedEnclosure, Some(rt), lvl)
        }
        IntervalKind::FeasibleSet { region } => {
            let (rt, lvl) = region_tag_and_level(region);
            (IntervalTag::FeasibleSet, Some(rt), lvl)
        }
        IntervalKind::Credible(lvl) => (IntervalTag::Credible, None, Some(*lvl)),
        IntervalKind::Predictive(lvl) => (IntervalTag::Predictive, None, Some(*lvl)),
        IntervalKind::Conformal { level, .. } => (IntervalTag::Conformal, None, Some(*level)),
    }
}

const fn region_tag_and_level(region: &RegionSemantics) -> (RegionTag, Option<CoverageLevel>) {
    match region {
        RegionSemantics::Sensitivity(_) => (RegionTag::Sensitivity, None),
        RegionSemantics::Confidence(c) => (RegionTag::Confidence, Some(c.level())),
        RegionSemantics::Probabilistic { level, .. } => (RegionTag::Probabilistic, Some(*level)),
    }
}

fn refused(message: &str) -> ClaimRefusal {
    ClaimRefusal::registered_by_code(620, "Claim projection refused", message, "frr-claim::proj")
}

/// Recorded by a policy before evaluation. The scale describes the unit's
/// exact integer ticks, never an instruction to round the issued quantities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyProjection {
    pub version: u16,
    pub unit: UnitRef,
    pub scale: NonZeroU32,
    pub summary_rule: Option<ProjectionRuleRef>,
}

impl PolicyProjection {
    /// Resolve a requested summary by the actual Claim identity and rule.
    /// A missing result or a different rule cannot stand in for the request.
    pub fn project<Q: CanonicalQuantity>(
        self,
        claim: &Claim<Q>,
        observed_at: UtcMillis,
        resolve: impl FnOnce(ClaimId, ProjectionRuleRef) -> Option<RegisteredSummary>,
    ) -> Result<FixedShape, ClaimRefusal> {
        if self.version != PROJ_VOCAB_SCHEMA_VERSION || self.unit != claim.unit() {
            return Err(refused("policy projection version or unit does not match"));
        }
        // The display encoder can saturate wide quantities. A learner
        // must never see a clipped point, endpoint or quantile as exact.
        let fits = |q: &Q| q.exact_scalar_i128() == Some(q.proj_scalar_i128());
        let exact = match claim.value() {
            ClaimValue::Exact(q) | ClaimValue::Projected { value: q, .. } => fits(q),
            ClaimValue::Interval { ends, .. } => {
                [ends.lower(), ends.upper()].iter().all(|b| match b {
                    Bound::Open(q) | Bound::Closed(q) => fits(q),
                    Bound::Unbounded => true,
                })
            }
            ClaimValue::Quantiles(grid) => grid.iter().all(|(_, q)| fits(q)),
            _ => true,
        };
        if !exact {
            return Err(refused("issued value is outside the projection range"));
        }
        let summary = if let Some(rule) = self.summary_rule {
            if !matches!(
                claim.value(),
                ClaimValue::Distribution(_) | ClaimValue::Ensemble { .. }
            ) {
                return Err(refused("this value has no registered summary slot"));
            }
            let found = resolve(claim.id(), rule).ok_or_else(|| refused("unsupported summary"))?;
            if found.rule != rule {
                #[cfg(not(feature = "mut-epi8-unregistered-summary"))]
                return Err(refused("summary resolved under another rule"));
                #[cfg(feature = "mut-epi8-unregistered-summary")]
                eprintln!(
                    "MUTANT_ACTIVATED: mut-epi8-unregistered-summary (unregistered statistic)"
                );
            }
            Some(found)
        } else {
            None
        };
        let mut shape = encode_with_summary(claim, summary)?;
        shape.scale = self.scale;
        if matches!(
            shape.availability,
            Availability::Current | Availability::Stale
        ) {
            let known = claim.clocks().record().first_known_at().get();
            let age = observed_at
                .get()
                .checked_sub(known)
                .filter(|age| *age >= 0)
                .ok_or_else(|| refused("observation age outside representable history"))?;
            shape.age_millis = Some(age);
            shape.presence = shape.occupied();
        }
        Ok(shape)
    }
}

/// At the recipient's authorized cutoff, in canonical ticks with no summary.
pub fn encode_at<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    at: UtcMillis,
) -> Result<FixedShape, ClaimRefusal> {
    PolicyProjection {
        version: PROJ_VOCAB_SCHEMA_VERSION,
        unit: claim.unit(),
        scale: NonZeroU32::MIN,
        summary_rule: None,
    }
    .project(claim, at, |_, _| None)
}

/// Reference projection in canonical ticks. Without an observation cutoff
/// age is unknown. Use [`encode_at`] or [`PolicyProjection`] at a decision.
pub fn encode<Q: CanonicalQuantity>(claim: &Claim<Q>) -> FixedShape {
    let mut shape = FixedShape {
        schema_version: PROJ_VOCAB_SCHEMA_VERSION,
        value_tag: ValueTag::StateOnly,
        presence: PresenceMask::default(),
        knowledge_tag: knowledge_tag(claim.knowledge()),
        interval_tag: None,
        region_tag: None,
        level: None,
        point: None,
        interval_lo: None,
        interval_hi: None,
        quantiles: Vec::new(),
        summary: None,
        projection_rule: None,
        basis: None,
        category: None,
        refusal_code: None,
        availability: claim.availability(),
        age_millis: None,
        unit: claim.unit(),
        scale: NonZeroU32::MIN,
        class: claim.class(),
        colour_rank: claim.colour().rank(),
        policy_bound: crate::promote::enforced_policy(claim),
        calibration: claim.calibration(),
        guard_count: claim.guards().len() as u32,
    };
    shape.value_tag = match claim.value() {
        ClaimValue::Exact(q) => {
            shape.point = Some(q.proj_scalar_i128());
            ValueTag::Exact
        }
        ClaimValue::Interval { ends, kind } => {
            let endpoint = |end: &Bound<Q>| match end {
                Bound::Closed(q) | Bound::Open(q) => Some(q.proj_scalar_i128()),
                Bound::Unbounded => None,
            };
            (shape.interval_tag, shape.region_tag, shape.level) = {
                let (tag, region, level) = interval_tags(kind);
                (Some(tag), region, level)
            };
            shape.interval_lo = endpoint(ends.lower());
            shape.interval_hi = endpoint(ends.upper());
            #[cfg(feature = "mut-epi8-midpoint-fill")]
            if let (Some(lo), Some(hi)) = (shape.interval_lo, shape.interval_hi) {
                eprintln!("MUTANT_ACTIVATED: mut-epi8-midpoint-fill (invent a point)");
                shape.point = Some(lo.midpoint(hi));
            }
            ValueTag::Interval
        }
        ClaimValue::Quantiles(grid) => {
            shape.quantiles = grid
                .iter()
                .map(|(lvl, q)| (*lvl, q.proj_scalar_i128()))
                .collect();
            ValueTag::Quantiles
        }
        ClaimValue::Distribution(_) => ValueTag::Distribution,
        ClaimValue::Ensemble { .. } => ValueTag::Ensemble,
        ClaimValue::Category(cat) => {
            shape.category = Some(*cat);
            ValueTag::Category
        }
        ClaimValue::Projected {
            value,
            policy,
            basis,
        } => {
            shape.point = Some(value.proj_scalar_i128());
            shape.projection_rule = Some(*policy);
            shape.basis = Some(*basis);
            ValueTag::Projected
        }
        ClaimValue::StateOnly => ValueTag::StateOnly,
        ClaimValue::Refused(refusal) => {
            shape.refusal_code = Some(refusal.code);
            ValueTag::Refused
        }
    };
    shape.presence = shape.occupied();
    shape
}

/// Encode an already resolved summary. Policy evaluations must first match
/// the registered rule in [`PolicyProjection::project`].
pub fn encode_with_summary<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    summary: Option<RegisteredSummary>,
) -> Result<FixedShape, ClaimRefusal> {
    let mut shape = encode(claim);
    if let Some(summary) = summary {
        shape.summary = Some(summary.value);
        shape.projection_rule = Some(summary.rule);
        shape.presence = shape.occupied();
    }
    conforms(&shape)?;
    Ok(shape)
}

impl FixedShape {
    /// Derive occupancy from the concrete slots, independently of the
    /// variant rules. Also checks masks arriving from serialized policies.
    fn occupied(&self) -> PresenceMask {
        use PresenceMask as M;
        let bits = [
            (M::BIT_POINT, self.point.is_some()),
            (M::BIT_INTERVAL_LO, self.interval_lo.is_some()),
            (M::BIT_INTERVAL_HI, self.interval_hi.is_some()),
            (M::BIT_QUANTILES, !self.quantiles.is_empty()),
            (M::BIT_SUMMARY, self.summary.is_some()),
            (M::BIT_CATEGORY, self.category.is_some()),
            (M::BIT_PROJECTION_RULE, self.projection_rule.is_some()),
            (M::BIT_REFUSAL_CODE, self.refusal_code.is_some()),
            (M::BIT_INTERVAL_TAG, self.interval_tag.is_some()),
            (M::BIT_REGION_TAG, self.region_tag.is_some()),
            (M::BIT_LEVEL, self.level.is_some()),
            (M::BIT_BASIS, self.basis.is_some()),
            (M::BIT_AGE, self.age_millis.is_some()),
        ]
        .into_iter()
        .filter_map(|(bit, set)| set.then_some(bit))
        .fold(0, |mask, bit| mask | bit);
        M::new(bits)
    }
}

/// Verify that a [`FixedShape`] obeys every r7 DR E08 slot rule and KILL-EPI-3.
pub fn conforms(s: &FixedShape) -> Result<(), ClaimRefusal> {
    use PresenceMask as M;
    if s.schema_version != PROJ_VOCAB_SCHEMA_VERSION {
        return Err(refused("unsupported fixed-shape projection version"));
    }
    if s.occupied() != s.presence {
        return Err(refused("presence mask disagrees with populated slots"));
    }
    if s.colour_rank > 3
        || s.policy_bound && s.guard_count == 0
        || s.age_millis.is_some_and(|a| {
            a < 0 || !matches!(s.availability, Availability::Current | Availability::Stale)
        })
    {
        return Err(refused("invalid guard standing or observation age"));
    }
    let bits = s.presence.bits() & !M::BIT_AGE;
    let valid = match s.value_tag {
        ValueTag::Exact => bits == M::BIT_POINT,
        ValueTag::Projected => bits == M::BIT_POINT | M::BIT_PROJECTION_RULE | M::BIT_BASIS,
        ValueTag::Category => bits == M::BIT_CATEGORY,
        ValueTag::Refused => bits == M::BIT_REFUSAL_CODE,
        ValueTag::StateOnly => bits == 0,
        ValueTag::Quantiles => {
            bits == M::BIT_QUANTILES && s.quantiles.windows(2).all(|pair| pair[0].0 < pair[1].0)
        }
        ValueTag::Distribution | ValueTag::Ensemble => {
            bits == 0 || bits == M::BIT_SUMMARY | M::BIT_PROJECTION_RULE
        }
        ValueTag::Interval => {
            let allowed = M::BIT_INTERVAL_LO
                | M::BIT_INTERVAL_HI
                | M::BIT_INTERVAL_TAG
                | M::BIT_REGION_TAG
                | M::BIT_LEVEL;
            #[cfg(feature = "mut-epi8-interval-as-point")]
            let allowed = {
                eprintln!("MUTANT_ACTIVATED: mut-epi8-interval-as-point (admit point beside ends)");
                allowed | M::BIT_POINT
            };
            let tags = match s.interval_tag {
                Some(IntervalTag::CertifiedEnclosure | IntervalTag::FeasibleSet) => {
                    match s.region_tag {
                        Some(RegionTag::Sensitivity) => s.level.is_none(),
                        Some(RegionTag::Confidence | RegionTag::Probabilistic) => s.level.is_some(),
                        None => false,
                    }
                }
                Some(IntervalTag::Credible | IntervalTag::Predictive | IntervalTag::Conformal) => {
                    s.region_tag.is_none() && s.level.is_some()
                }
                None => false,
            };
            bits & !allowed == 0
                && tags
                && s.interval_lo
                    .zip(s.interval_hi)
                    .is_none_or(|(lo, hi)| lo <= hi)
        }
    };
    if !valid {
        return Err(refused(
            "projection slots contradict the value tag or bounds",
        ));
    }
    Ok(())
}

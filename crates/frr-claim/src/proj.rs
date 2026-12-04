//! Fixed-shape projection vocabulary (`ValueTag`, `KnowledgeTag`,
//! `IntervalTag`, `RegionTag`) and reference conformance encoder/checker
//! (`proj::encode`, `proj::conforms`) (BD-0019.2; plan §8.2, r7 DR E08,
//! `KILL-EPI-3`).
//!
//! The four tag enums' `#[repr(u8)]` ordinals are frozen within schema version
//! 1; a new variant must bump the schema version and never reuse an ordinal.

use frr_core::ids::UnitRef;
use frr_core::refusal::RefusalCode;
use frr_core::time::Bound;
use serde::{Deserialize, Serialize};

use crate::claim::{Claim, ClaimRefusal};
use crate::encode::{
    put_i128, put_option, put_refusal_code, put_slice, put_u8, put_u16, put_u32, put_u64,
    put_unit_ref,
};
use crate::provenance::GuardReceiptSet;
use crate::scope::{Availability, CalibrationStatus, CategoryRef, ProjectionRuleRef};
use crate::value::{
    CanonicalQuantity, ClaimValue, CoverageLevel, IntervalKind, KnowledgeState, RegionSemantics,
};

/// Schema version of the fixed-shape projection vocabulary (`frr.claim.proj/1` source).
pub const PROJ_VOCAB_SCHEMA_VERSION: u16 = 1;

/// Fixed-shape value tag (frozen ordinals `0..=8`; Rule-36 home `frr-claim`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ValueTag {
    Exact = 0,
    Interval = 1,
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

/// Reference conformance fixed-shape projection of a [`Claim<Q>`] (r7 DR E08).
///
/// Private fields with read-only accessors; checked by [`conforms`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedShape {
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
    quantiles: Vec<(CoverageLevel, i128)>,
    summary: Option<i128>,
    projection_rule: Option<ProjectionRuleRef>,
    category: Option<CategoryRef>,
    refusal_code: Option<RefusalCode>,
    availability: Availability,
    age_millis: Option<i64>,
    unit: UnitRef,
    calibration: CalibrationStatus,
    guard_count: u32,
}

impl FixedShape {
    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    pub const fn value_tag(&self) -> ValueTag {
        self.value_tag
    }

    pub const fn presence(&self) -> PresenceMask {
        self.presence
    }

    pub const fn knowledge_tag(&self) -> KnowledgeTag {
        self.knowledge_tag
    }

    pub const fn interval_tag(&self) -> Option<IntervalTag> {
        self.interval_tag
    }

    pub const fn region_tag(&self) -> Option<RegionTag> {
        self.region_tag
    }

    pub const fn level(&self) -> Option<CoverageLevel> {
        self.level
    }

    pub const fn point(&self) -> Option<i128> {
        self.point
    }

    pub const fn interval_lo(&self) -> Option<i128> {
        self.interval_lo
    }

    pub const fn interval_hi(&self) -> Option<i128> {
        self.interval_hi
    }

    pub fn quantiles(&self) -> &[(CoverageLevel, i128)] {
        &self.quantiles
    }

    pub const fn summary(&self) -> Option<i128> {
        self.summary
    }

    pub const fn projection_rule(&self) -> Option<ProjectionRuleRef> {
        self.projection_rule
    }

    pub const fn category(&self) -> Option<CategoryRef> {
        self.category
    }

    pub const fn refusal_code(&self) -> Option<RefusalCode> {
        self.refusal_code
    }

    pub const fn availability(&self) -> Availability {
        self.availability
    }

    pub const fn age_millis(&self) -> Option<i64> {
        self.age_millis
    }

    pub const fn unit(&self) -> UnitRef {
        self.unit
    }

    pub const fn calibration(&self) -> CalibrationStatus {
        self.calibration
    }

    pub const fn guard_count(&self) -> u32 {
        self.guard_count
    }

    /// Deterministic feature-vector bytes. Any difference in `ValueTag`,
    /// `KnowledgeTag`, `IntervalTag`, `RegionTag`, `PresenceMask`, or slot
    /// payload produces distinct bytes.
    pub fn to_feature_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(128);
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
        put_option(&mut out, self.point.as_ref(), |o, v| put_i128(o, *v));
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

/// Reference conformance encoder `proj::encode(&Claim<Q>) -> FixedShape` (r7 DR E08).
///
/// Emits no unregistered summary for `Distribution` or `Ensemble`, no midpoint
/// or point slot for `Interval`, no tail or mean for `Quantiles`, and no
/// numeric slot for `Category`, `StateOnly`, or `Refused` (`KILL-EPI-3`).
pub fn encode<Q: CanonicalQuantity>(claim: &Claim<Q>) -> FixedShape {
    encode_inner(claim, None)
}

/// Encode a `Claim<Q>` with an optional registered summary for `Distribution`
/// or `Ensemble` Claims. Rejects passing a summary for any other variant.
pub fn encode_with_summary<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    summary: Option<RegisteredSummary>,
) -> Result<FixedShape, ClaimRefusal> {
    if summary.is_some()
        && !matches!(
            claim.value(),
            ClaimValue::Distribution(_) | ClaimValue::Ensemble { .. }
        )
    {
        return Err(ClaimRefusal::pending_cv6(
            "RegisteredSummary is admissible only for Distribution or Ensemble Claims",
        ));
    }
    let shape = encode_inner(claim, summary);
    conforms(&shape)?;
    Ok(shape)
}

fn encode_inner<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    summary: Option<RegisteredSummary>,
) -> FixedShape {
    let mut mask = 0u32;
    let mut interval_tag = None;
    let mut region_tag = None;
    let mut level = None;
    let mut point = None;
    let mut interval_lo = None;
    let mut interval_hi = None;
    let mut quantiles = Vec::new();
    let mut summary_val = None;
    let mut projection_rule = None;
    let mut category = None;
    let mut refusal_code = None;

    let value_tag = match claim.value() {
        ClaimValue::Exact(q) => {
            mask |= PresenceMask::BIT_POINT;
            point = Some(q.proj_scalar_i128());
            ValueTag::Exact
        }
        ClaimValue::Interval { ends, kind } => {
            let (it, rt, lvl) = interval_tags(kind);
            mask |= PresenceMask::BIT_INTERVAL_TAG;
            interval_tag = Some(it);
            if let Some(r) = rt {
                mask |= PresenceMask::BIT_REGION_TAG;
                region_tag = Some(r);
            }
            if let Some(l) = lvl {
                mask |= PresenceMask::BIT_LEVEL;
                level = Some(l);
            }
            if let Bound::Closed(lo) | Bound::Open(lo) = ends.lower() {
                mask |= PresenceMask::BIT_INTERVAL_LO;
                interval_lo = Some(lo.proj_scalar_i128());
            }
            if let Bound::Closed(hi) | Bound::Open(hi) = ends.upper() {
                mask |= PresenceMask::BIT_INTERVAL_HI;
                interval_hi = Some(hi.proj_scalar_i128());
            }
            ValueTag::Interval
        }
        ClaimValue::Quantiles(grid) => {
            if !grid.is_empty() {
                mask |= PresenceMask::BIT_QUANTILES;
                quantiles = grid
                    .iter()
                    .map(|(lvl, q)| (*lvl, q.proj_scalar_i128()))
                    .collect();
            }
            ValueTag::Quantiles
        }
        ClaimValue::Distribution(_) => {
            if let Some(sum) = summary {
                mask |= PresenceMask::BIT_SUMMARY | PresenceMask::BIT_PROJECTION_RULE;
                summary_val = Some(sum.value());
                projection_rule = Some(sum.rule());
            }
            ValueTag::Distribution
        }
        ClaimValue::Ensemble { .. } => {
            if let Some(sum) = summary {
                mask |= PresenceMask::BIT_SUMMARY | PresenceMask::BIT_PROJECTION_RULE;
                summary_val = Some(sum.value());
                projection_rule = Some(sum.rule());
            }
            ValueTag::Ensemble
        }
        ClaimValue::Category(cat) => {
            mask |= PresenceMask::BIT_CATEGORY;
            category = Some(*cat);
            ValueTag::Category
        }
        ClaimValue::Projected { value, policy, .. } => {
            mask |= PresenceMask::BIT_POINT | PresenceMask::BIT_PROJECTION_RULE;
            point = Some(value.proj_scalar_i128());
            projection_rule = Some(*policy);
            ValueTag::Projected
        }
        ClaimValue::StateOnly => ValueTag::StateOnly,
        ClaimValue::Refused(refusal) => {
            mask |= PresenceMask::BIT_REFUSAL_CODE;
            refusal_code = Some(refusal.code);
            ValueTag::Refused
        }
    };

    let age_millis = match claim.availability() {
        Availability::Current | Availability::Stale => {
            Some(claim.clocks().record().first_known_at().get())
        }
        _ => None,
    };
    let guards: &GuardReceiptSet = claim.guards();

    FixedShape {
        schema_version: PROJ_VOCAB_SCHEMA_VERSION,
        value_tag,
        presence: PresenceMask::new(mask),
        knowledge_tag: knowledge_tag(claim.knowledge()),
        interval_tag,
        region_tag,
        level,
        point,
        interval_lo,
        interval_hi,
        quantiles,
        summary: summary_val,
        projection_rule,
        category,
        refusal_code,
        availability: claim.availability(),
        age_millis,
        unit: claim.unit(),
        calibration: claim.calibration(),
        guard_count: guards.len() as u32,
    }
}

/// Verify that a [`FixedShape`] obeys every r7 DR E08 slot rule and `KILL-EPI-3`.
pub fn conforms(shape: &FixedShape) -> Result<(), ClaimRefusal> {
    if shape.schema_version != PROJ_VOCAB_SCHEMA_VERSION {
        return Err(ClaimRefusal::pending_cv6(format!(
            "unsupported FixedShape schema_version {} (expected {})",
            shape.schema_version, PROJ_VOCAB_SCHEMA_VERSION
        )));
    }
    let m = shape.presence;

    // 1. Presence mask bits must agree with concrete Option/Vec occupancy.
    if m.has(PresenceMask::BIT_POINT) != shape.point.is_some()
        || m.has(PresenceMask::BIT_INTERVAL_LO) != shape.interval_lo.is_some()
        || m.has(PresenceMask::BIT_INTERVAL_HI) != shape.interval_hi.is_some()
        || m.has(PresenceMask::BIT_QUANTILES) != !shape.quantiles.is_empty()
        || m.has(PresenceMask::BIT_SUMMARY) != shape.summary.is_some()
        || m.has(PresenceMask::BIT_CATEGORY) != shape.category.is_some()
        || m.has(PresenceMask::BIT_PROJECTION_RULE) != shape.projection_rule.is_some()
        || m.has(PresenceMask::BIT_REFUSAL_CODE) != shape.refusal_code.is_some()
        || m.has(PresenceMask::BIT_INTERVAL_TAG) != shape.interval_tag.is_some()
        || m.has(PresenceMask::BIT_REGION_TAG) != shape.region_tag.is_some()
        || m.has(PresenceMask::BIT_LEVEL) != shape.level.is_some()
    {
        return Err(ClaimRefusal::pending_cv6(
            "FixedShape presence mask disagrees with populated slots",
        ));
    }

    let interval_meta =
        PresenceMask::BIT_INTERVAL_TAG | PresenceMask::BIT_REGION_TAG | PresenceMask::BIT_LEVEL;

    // 2. Per-variant slot rules (r7 DR E08 & KILL-EPI-3).
    match shape.value_tag {
        ValueTag::Exact => {
            if m.bits() != PresenceMask::BIT_POINT {
                return Err(ClaimRefusal::pending_cv6(
                    "Exact projection must populate only the point slot",
                ));
            }
        }
        ValueTag::Projected => {
            let expected = PresenceMask::BIT_POINT | PresenceMask::BIT_PROJECTION_RULE;
            if m.bits() != expected {
                return Err(ClaimRefusal::pending_cv6(
                    "Projected projection must populate point slot and ProjectionRuleRef only",
                ));
            }
        }
        ValueTag::Interval => {
            let allowed =
                PresenceMask::BIT_INTERVAL_LO | PresenceMask::BIT_INTERVAL_HI | interval_meta;
            if (m.bits() & !allowed) != 0 || !m.has(PresenceMask::BIT_INTERVAL_TAG) {
                return Err(ClaimRefusal::pending_cv6(
                    "Interval projection must carry IntervalTag and never a point, quantile, summary, category, or refusal slot",
                ));
            }
            if let (Some(lo), Some(hi)) = (shape.interval_lo, shape.interval_hi)
                && lo > hi
            {
                return Err(ClaimRefusal::pending_cv6(
                    "Interval projection has inverted bounds (lo > hi)",
                ));
            }
            match shape.interval_tag {
                Some(IntervalTag::CertifiedEnclosure | IntervalTag::FeasibleSet) => {
                    match shape.region_tag {
                        Some(RegionTag::Sensitivity) if shape.level.is_some() => {
                            return Err(ClaimRefusal::pending_cv6(
                                "Sensitivity region projection states no coverage level",
                            ));
                        }
                        Some(RegionTag::Confidence | RegionTag::Probabilistic)
                            if shape.level.is_none() =>
                        {
                            return Err(ClaimRefusal::pending_cv6(
                                "Confidence/Probabilistic region projection requires a coverage level",
                            ));
                        }
                        None => {
                            return Err(ClaimRefusal::pending_cv6(
                                "CertifiedEnclosure/FeasibleSet projection requires RegionTag",
                            ));
                        }
                        _ => {}
                    }
                }
                Some(IntervalTag::Credible | IntervalTag::Predictive | IntervalTag::Conformal)
                    if shape.region_tag.is_some() || shape.level.is_none() =>
                {
                    return Err(ClaimRefusal::pending_cv6(
                        "Credible/Predictive/Conformal projection requires a CoverageLevel and no RegionTag",
                    ));
                }
                Some(IntervalTag::Credible | IntervalTag::Predictive | IntervalTag::Conformal) => {}
                None => {}
            }
        }
        ValueTag::Quantiles => {
            if (m.bits() & !PresenceMask::BIT_QUANTILES) != 0 {
                return Err(ClaimRefusal::pending_cv6(
                    "Quantiles projection must carry only as-issued levels with no point/mean/tails",
                ));
            }
            for pair in shape.quantiles.windows(2) {
                if pair[0].0 >= pair[1].0 {
                    return Err(ClaimRefusal::pending_cv6(
                        "Quantiles projection levels must be strictly increasing with no duplicates",
                    ));
                }
            }
        }
        ValueTag::Distribution | ValueTag::Ensemble => {
            let allowed = PresenceMask::BIT_SUMMARY | PresenceMask::BIT_PROJECTION_RULE;
            if (m.bits() & !allowed) != 0 {
                return Err(ClaimRefusal::pending_cv6(
                    "Distribution/Ensemble projection cannot populate point/interval/quantile/category/refusal slots",
                ));
            }
            if m.has(PresenceMask::BIT_SUMMARY) != m.has(PresenceMask::BIT_PROJECTION_RULE) {
                return Err(ClaimRefusal::pending_cv6(
                    "Distribution/Ensemble summary slot and registered ProjectionRuleRef must appear together",
                ));
            }
        }
        ValueTag::Category => {
            if m.bits() != PresenceMask::BIT_CATEGORY {
                return Err(ClaimRefusal::pending_cv6(
                    "Category projection must carry only its category code and zero numeric slots",
                ));
            }
        }
        ValueTag::StateOnly => {
            if m.bits() != 0 {
                return Err(ClaimRefusal::pending_cv6(
                    "StateOnly projection must carry zero populated slots",
                ));
            }
        }
        ValueTag::Refused => {
            if m.bits() != PresenceMask::BIT_REFUSAL_CODE {
                return Err(ClaimRefusal::pending_cv6(
                    "KILL-EPI-3: Refused projection must carry only its RefusalCode and zero numeric slots",
                ));
            }
        }
    }

    Ok(())
}

//! Dated §18.3 structure ratings. Capacity is stated by a source or a
//! scenario card. Condition and wear observations have no conversion to it.
//! Resolve the dated record before deciding which loads the table supports.
use crate::{
    AssetId, ClaimRef, ContentHash, MappingVersionId,
    influence::{AxleLoad, InfluenceCardRef, LoadEffectKind},
};
use frr_core::time::Tick;
pub use frr_core::{ids::CardRef as CardId, service::EvidenceRef};
use frr_net_schema::StructureIntervalRef;

mod evaluate;
mod history;
pub use evaluate::{ConversionReceipt, LoadConversions, evaluate_rating, evaluate_with_axle_peaks};
pub use history::{
    Crossing, DatedRating, RatingBook, RatingError, RatingScope, ReRatingObligation, ResolvedRating,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StructureRatingId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementConditionRef(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearanceProfileRef(pub ContentHash);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructureRating {
    pub id: StructureRatingId,
    pub revision: u32,
    pub structure: AssetId,
    pub interval: StructureIntervalRef,
    pub mapping: MappingVersionId,
    pub form: RatingForm,
    pub conditions: RatingConditions,
    pub speed_mm_s: Option<u32>,
    pub clearance: Option<StructureClearance>,
    /// Half-open, in scenario ticks. A finding can shorten this window.
    pub valid: (Tick, Option<Tick>),
    pub status: RatingStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingForm {
    EquipmentTable(Vec<EquipmentRatingRow>),
    StandardLoadSystem {
        system: u16,
        normal: u32,
        maximum: Option<u32>,
    },
    InfluenceEnvelope {
        card: InfluenceCardRef,
        limits: Vec<EffectLimit>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipmentRatingRow {
    pub selector: EquipmentSelector,
    /// Over strikers, half-open. No extrapolation below the first row.
    pub length_mm: (u32, u32),
    pub normal_gross_kg: u32,
    pub maximum_gross_kg: Option<u32>,
    pub max_axle_kg: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentSelector {
    Car,
    Locomotive,
    /// Only a declared arrangement can match a combination row.
    Combination(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectLimit {
    pub effect: LoadEffectKind,
    pub location_mm: u32,
    pub normal: i64,
    pub maximum: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RatingConditions {
    pub above_normal: Vec<MovementConditionRef>,
    pub spacing: Option<SpacingCondition>,
    pub special: Vec<MovementConditionRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpacingCondition {
    pub min_gap_mm: u32,
    pub applies_above_kg: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureClearance {
    pub profile: ClearanceProfileRef,
    pub evidence: ClaimRef,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingStatus {
    Authoritative { evidence: EvidenceRef },
    ScenarioEnvelope { card: CardId },
    Estimated,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatedUnit {
    pub position: u16,
    pub selector: EquipmentSelector,
    pub length_mm: u32,
    pub truck_centres_mm: u32,
    pub gross_kg: u32,
    /// Reserved for §19.5. Individual M1 axle caps use measured peaks.
    pub axles: Vec<AxleLoad>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingOutcome {
    WithinNormal,
    WithConditions(Vec<MovementConditionRef>),
    Refused { governing: u16 },
    Insufficient { missing: RatingGap },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingGap {
    RatingMissing,
    OutsideSupport,
    ConversionMissing,
    OpenFinding,
}

impl From<RatingGap> for RatingOutcome {
    fn from(missing: RatingGap) -> Self {
        Self::Insufficient { missing }
    }
}

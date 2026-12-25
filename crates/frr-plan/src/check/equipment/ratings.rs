//! Translate the checked, ordered vehicle basis into §18.3 inputs. Keep
//! the structure record intact so an entry check can compare its origin,
//! the effective mapping and the actual load limits.
use super::*;
pub use frr_assets::rating::RatingGap as EvidenceGap;
use frr_assets::rating::{
    self, EquipmentSelector, MovementConditionRef, RatedUnit, RatingOutcome, RatingStatus,
    ResolvedRating,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpanVerdict {
    WithinNormal,
    WithConditions(Vec<MovementConditionRef>),
    Refused { governing: u16 },
    Insufficient { missing: EvidenceGap },
}

impl From<RatingOutcome> for SpanVerdict {
    fn from(value: RatingOutcome) -> Self {
        match value {
            RatingOutcome::WithinNormal => Self::WithinNormal,
            RatingOutcome::WithConditions(required) => Self::WithConditions(required),
            RatingOutcome::Refused { governing } => Self::Refused { governing },
            RatingOutcome::Insufficient { missing } => Self::Insufficient { missing },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedTable(ResolvedRating);

impl StructureRating {
    /// This movement path consumes synthetic evidence. Refuse a structure
    /// clearance reference until the additional profile can be resolved and
    /// checked alongside the route's free space.
    pub fn from_asset(resolved: ResolvedRating) -> Result<Self, EquipmentIssue> {
        let source = &resolved.dated().rating;
        let RatingStatus::ScenarioEnvelope { card } = source.status else {
            return Err(EquipmentIssue::OutsideSupport);
        };
        if source.clearance.is_some() {
            return Err(EquipmentIssue::ClearanceUnknown);
        }
        match source.form {
            rating::RatingForm::EquipmentTable(_) => {}
            rating::RatingForm::StandardLoadSystem { .. } => {
                return Err(EquipmentIssue::Insufficient(EvidenceGap::ConversionMissing));
            }
            rating::RatingForm::InfluenceEnvelope { .. } => {
                return Err(EquipmentIssue::OutsideSupport);
            }
        }
        Ok(Self {
            revision: source.revision,
            evidence: Evidence::ScenarioEnvelope(card.digest()),
            valid: resolved.occupied(),
            form: RatingForm::Dated(Box::new(DatedTable(resolved))),
            // The source itself retains the prescriptions. Outer lists may
            // impose additional conditions, never relax the source.
            above_normal: Vec::new(),
            always: Vec::new(),
        })
    }
}

impl DatedTable {
    pub fn resolved(&self) -> &ResolvedRating {
        &self.0
    }

    pub(super) fn check(
        &self,
        span: &EquipmentSpan,
        vehicles: &[VehicleBasis],
        masses: &[u64],
        scenario: Digest,
    ) -> Result<Vec<MovementCondition>, (Option<usize>, EquipmentIssue)> {
        let source = &self.0.dated().rating;
        if self.0.carried() != span.span
            || self.0.occupied() != span.occupied
            || span.rating.valid != span.occupied
            || span.rating.revision != source.revision
            || !matches!(source.status, RatingStatus::ScenarioEnvelope { card } if card.digest() == scenario)
        {
            return Err((None, EquipmentIssue::StaleBasis));
        }
        let mut units = Vec::with_capacity(vehicles.len());
        let mut peaks = Vec::with_capacity(vehicles.len());
        for (i, (vehicle, &mass)) in vehicles.iter().zip(masses).enumerate() {
            let unsupported = (Some(i), EquipmentIssue::OutsideSupport);
            units.push(RatedUnit {
                position: u16::try_from(i).map_err(|_| unsupported.clone())?,
                selector: match vehicle.kind {
                    EquipmentKind::Car => EquipmentSelector::Car,
                    EquipmentKind::Locomotive => EquipmentSelector::Locomotive,
                },
                length_mm: vehicle.length_mm,
                truck_centres_mm: vehicle.truck_centres_mm,
                gross_kg: u32::try_from(mass).map_err(|_| unsupported.clone())?,
                axles: Vec::new(),
            });
            peaks.push(
                vehicle
                    .axles
                    .iter()
                    .map(|a| a.mass_kg)
                    .max()
                    .ok_or(unsupported)?,
            );
        }
        let verdict = SpanVerdict::from(rating::evaluate_with_axle_peaks(source, &units, &peaks));
        let mut conditions = Vec::new();
        match verdict {
            SpanVerdict::WithinNormal => {}
            SpanVerdict::WithConditions(required) => {
                conditions.extend(
                    required
                        .into_iter()
                        .map(|c| MovementCondition::SpecialMovement(c.0)),
                );
                conditions.extend_from_slice(&span.rating.above_normal);
            }
            SpanVerdict::Refused { governing } => {
                return Err((
                    Some(usize::from(governing)),
                    EquipmentIssue::StructureRefused,
                ));
            }
            SpanVerdict::Insufficient { missing } => {
                return Err((None, EquipmentIssue::Insufficient(missing)));
            }
        }
        if let Some(n) = source.speed_mm_s {
            conditions.push(MovementCondition::MaximumSpeedMmS(n));
        }
        if let Some(spacing) = source.conditions.spacing {
            conditions.push(MovementCondition::HeavyCarSpacing {
                above_kg: spacing.applies_above_kg.into(),
                minimum_gap_mm: spacing.min_gap_mm,
            });
        }
        Ok(conditions)
    }
}

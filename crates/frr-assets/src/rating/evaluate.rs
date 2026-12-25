use super::*;
use RatingGap::{ConversionMissing, OutsideSupport, RatingMissing};
use RatingOutcome::{Refused, WithConditions, WithinNormal};

/// Apply the form of an already selected rating. This alone does not check
/// dates, evidence scope, clearance or compliance with a prescribed speed.
pub fn evaluate_rating(rating: &StructureRating, units: &[RatedUnit]) -> RatingOutcome {
    evaluate(rating, units, None, None)
}

/// A cap on individual axles needs a measured peak for the same position.
/// A mean axle mass inferred from gross is insufficient.
pub fn evaluate_with_axle_peaks(
    rating: &StructureRating,
    units: &[RatedUnit],
    peaks_kg: &[u32],
) -> RatingOutcome {
    evaluate(rating, units, Some(peaks_kg), None)
}

/// An explicit conversion result, including the governing position in the
/// ordered arrangement. The registrar supplies these values from evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversionReceipt {
    pub system: u16,
    pub units: Vec<RatedUnit>,
    pub level: u32,
    pub governing: u16,
    pub evidence: EvidenceRef,
}

/// The small set of admitted conversions in a scenario. Different systems
/// and different loadings have independent results.
#[derive(Debug, Default)]
pub struct LoadConversions(Vec<ConversionReceipt>);

impl LoadConversions {
    pub fn register(&mut self, receipt: ConversionReceipt) -> Result<(), RatingGap> {
        if !ordered(&receipt.units)
            || !receipt
                .units
                .iter()
                .any(|unit| unit.position == receipt.governing)
            || self.lookup(receipt.system, &receipt.units).is_some()
        {
            return Err(OutsideSupport);
        }
        self.0.push(receipt);
        Ok(())
    }

    pub fn lookup(&self, system: u16, units: &[RatedUnit]) -> Option<&ConversionReceipt> {
        self.0
            .iter()
            .find(|r| r.system == system && r.units == units)
    }

    pub fn evaluate(&self, rating: &StructureRating, units: &[RatedUnit]) -> RatingOutcome {
        evaluate(rating, units, None, Some(self))
    }
}

fn ordered(units: &[RatedUnit]) -> bool {
    !units.is_empty()
        && units
            .iter()
            .all(|u| u.gross_kg > 0 && u.truck_centres_mm > 0 && u.truck_centres_mm <= u.length_mm)
        && units
            .windows(2)
            .all(|pair| pair[0].position < pair[1].position)
}

fn row_for<'a>(rows: &'a [EquipmentRatingRow], unit: &RatedUnit) -> Option<&'a EquipmentRatingRow> {
    let same_kind = rows.iter().filter(|row| row.selector == unit.selector);
    if cfg!(feature = "mut-asset-gross-only-rating") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-asset-gross-only-rating position={}",
            unit.position
        );
        return same_kind.max_by_key(|row| row.normal_gross_kg);
    }
    let mut matched =
        same_kind.filter(|row| (row.length_mm.0..row.length_mm.1).contains(&unit.length_mm));
    let row = matched.next()?;
    matched.next().is_none().then_some(row)
}

fn evaluate(
    rating: &StructureRating,
    units: &[RatedUnit],
    peaks: Option<&[u32]>,
    conversions: Option<&LoadConversions>,
) -> RatingOutcome {
    if rating.status == RatingStatus::Missing {
        return RatingMissing.into();
    }
    if !ordered(units)
        || peaks.is_some_and(|p| {
            p.len() != units.len()
                || p.iter()
                    .zip(units)
                    .any(|(&peak, u)| peak == 0 || peak > u.gross_kg)
        })
    {
        return OutsideSupport.into();
    }
    let mut above = false;
    match &rating.form {
        RatingForm::InfluenceEnvelope { .. } => return OutsideSupport.into(),
        RatingForm::StandardLoadSystem {
            system,
            normal,
            maximum,
        } => {
            let Some(receipt) = conversions.and_then(|c| c.lookup(*system, units)) else {
                return ConversionMissing.into();
            };
            if maximum.is_some_and(|m| m < *normal) {
                return OutsideSupport.into();
            }
            if receipt.level > maximum.unwrap_or(*normal) {
                return Refused {
                    governing: receipt.governing,
                };
            }
            above = receipt.level > *normal;
        }
        RatingForm::EquipmentTable(rows) => {
            if rows.iter().any(|row| {
                row.length_mm.0 >= row.length_mm.1
                    || row
                        .maximum_gross_kg
                        .is_some_and(|m| m < row.normal_gross_kg)
            }) {
                return OutsideSupport.into();
            }
            for (i, unit) in units.iter().enumerate() {
                let Some(row) = row_for(rows, unit) else {
                    return OutsideSupport.into();
                };
                let governing = unit.position;
                if unit.gross_kg > row.maximum_gross_kg.unwrap_or(row.normal_gross_kg) {
                    return Refused { governing };
                }
                if let Some(cap) = row.max_axle_kg {
                    let Some(peak) = peaks.map(|p| p[i]) else {
                        return OutsideSupport.into();
                    };
                    if peak > cap {
                        return Refused { governing };
                    }
                }
                above |= unit.gross_kg > row.normal_gross_kg;
            }
        }
    }

    let conditions = &rating.conditions;
    if let Some(spacing) = conditions.spacing {
        // Count only intervening vehicles. The two heavy cars contribute no gap.
        let mut gap = u32::MAX;
        for unit in units {
            if unit.gross_kg > spacing.applies_above_kg {
                if gap < spacing.min_gap_mm {
                    return Refused {
                        governing: unit.position,
                    };
                }
                gap = 0;
            } else {
                gap = gap.saturating_add(unit.length_mm);
            }
        }
    }
    if rating.status == RatingStatus::Estimated || rating.speed_mm_s == Some(0) {
        // A screen can eliminate a load. A favourable estimate cannot admit it.
        return OutsideSupport.into();
    }
    let mut required = conditions.special.clone();
    if above {
        if conditions.above_normal.is_empty() {
            return OutsideSupport.into();
        }
        required.extend_from_slice(&conditions.above_normal);
    }
    if required.is_empty() {
        WithinNormal
    } else {
        WithConditions(required)
    }
}

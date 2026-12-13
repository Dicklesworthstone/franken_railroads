//! Synthetic, single-car USD terms for Shortline-1 (§22.8.1).
//!
//! The caller selects and freezes a rate card on the accepted quote. The load,
//! mileage, published index window and agreed handling quantities are part of
//! that offer. Only the actual placement and release instants vary at billing.
//! This engine does not resolve real carrier tariffs or legal applicability.

use frr_core::quantity::{Rational, Rounding};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateCard {
    pub linehaul: Option<RateBasis>,
    pub escalator: Option<IndexEscalator>,
    pub fuel: Option<Fuel>,
    #[serde(default)]
    pub accessorials: Vec<Accessorial>,
    pub demurrage: Option<Demurrage>,
}

impl RateCard {
    /// Bind the whole selected instrument, including any contingent terms.
    pub fn digest(&self) -> frr_core::Digest {
        let mut canonical = self.clone();
        canonical.accessorials.sort_unstable_by_key(|row| row.kind);
        crate::identity("frr-econ/rate-card/v1", canonical)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "basis", rename_all = "snake_case", deny_unknown_fields)]
pub enum RateBasis {
    PerCar {
        cents: u64,
    },
    PerTon {
        cents: u64,
        weight_kg: u32,
        minimum_tons: u32,
    },
}

/// Both observations are in the same fixed-point scale.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexEscalator {
    pub base: u32,
    pub current: u32,
    pub excludes_fuel: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fuel {
    pub applicability: Applicability,
    /// The resolved observation window, in thousandths of USD per gallon.
    pub weekly_mills: Vec<u32>,
    pub strike_mills: u32,
    pub step_mills: u32,
    pub basis: FuelBasis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    Regulated,
    Exempt,
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FuelBasis {
    PerMile {
        miles: u32,
        cents_per_step: u64,
    },
    PerUnit {
        units: u32,
        cents_per_step: u64,
        movement_evidence: Option<u64>,
    },
    PctOfLinehaul {
        basis_points_per_step: u16,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demurrage {
    pub serving_class: Option<CarrierClass>,
    /// Actual tariff notice delivered to the payer, in scenario ticks.
    pub notice_ms: Option<i64>,
    pub free_hours: u32,
    pub first_days: u32,
    pub first_cents: u64,
    pub later_cents: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarrierClass {
    ClassI,
    #[serde(rename = "class_ii")]
    ClassII,
    #[serde(rename = "class_iii")]
    ClassIII,
}

/// Agreed units per car for the booked service. One row per charge code.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accessorial {
    pub kind: Service,
    pub units: Option<u32>,
    pub cents_per_unit: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Service {
    Switching,
    Storage,
    Lift,
    EmptyMove,
    Diversion,
    Weighing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargeCode {
    Linehaul,
    Fuel,
    Switching,
    Storage,
    Lift,
    EmptyMove,
    Diversion,
    Weighing,
    Demurrage,
}

impl ChargeCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linehaul => "linehaul",
            Self::Fuel => "fuel",
            Self::Switching => "switching",
            Self::Storage => "storage",
            Self::Lift => "lift",
            Self::EmptyMove => "empty_move",
            Self::Diversion => "diversion",
            Self::Weighing => "weighing",
            Self::Demurrage => "demurrage",
        }
    }
}

impl From<Service> for ChargeCode {
    fn from(value: Service) -> Self {
        match value {
            Service::Switching => Self::Switching,
            Service::Storage => Self::Storage,
            Service::Lift => Self::Lift,
            Service::EmptyMove => Self::EmptyMove,
            Service::Diversion => Self::Diversion,
            Service::Weighing => Self::Weighing,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PricedCar {
    pub lines: Vec<ChargeLine>,
    pub gaps: Vec<PricingGap>,
    /// Only a complete bill has a total. Independently priced lines survive gaps.
    pub total_cents: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ChargeLine {
    pub code: ChargeCode,
    pub basis: BilledBasis,
    pub amount_cents: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BilledBasis {
    Car,
    Tons { tons: u32 },
    Fuel { index_mills: u32, steps: u32 },
    Handling { units: u32 },
    Detention { elapsed_ms: u64, days: u64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct PricingGap {
    pub code: ChargeCode,
    pub reason: GapReason,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GapReason {
    MissingLinehaul,
    InvalidEscalator,
    UnresolvedApplicability,
    MissingIndexWindow,
    InvalidStep,
    Ep661DoubleDip,
    Ep661Percentage,
    MissingMovementBasis,
    MissingHandlingUnits,
    DuplicateService,
    MissingServingClass,
    ClassIInvoiceRequired,
    MissingPriorNotice,
    ReleaseBeforePlacement,
    Overflow,
}

type Item = Result<(BilledBasis, u64), GapReason>;

fn half_even(value: Rational) -> Result<u64, GapReason> {
    let (whole, _) = value
        .rounded(Rounding::HalfEven)
        .map_err(|_| GapReason::Overflow)?;
    u64::try_from(whole).map_err(|_| GapReason::Overflow)
}

fn linehaul(card: &RateCard) -> Item {
    let (basis, cents) = match card.linehaul.ok_or(GapReason::MissingLinehaul)? {
        RateBasis::PerCar { cents } => (BilledBasis::Car, i128::from(cents)),
        RateBasis::PerTon {
            cents,
            weight_kg,
            minimum_tons,
        } => {
            let tons = weight_kg.div_ceil(1_000).max(minimum_tons);
            (
                BilledBasis::Tons { tons },
                i128::from(cents) * i128::from(tons),
            )
        }
    };
    let amount = match card.escalator {
        None => u64::try_from(cents).map_err(|_| GapReason::Overflow)?,
        Some(index) => {
            if index.current == 0 || index.base == 0 {
                return Err(GapReason::InvalidEscalator);
            }
            // Round the extended amount once. Rounding the unit price first
            // can lose a full cent for every pair of billed tons.
            let factor = Rational::new(index.current.into(), index.base.into())
                .map_err(|_| GapReason::InvalidEscalator)?;
            half_even(
                factor
                    .checked_mul(Rational::from_integer(cents))
                    .map_err(|_| GapReason::Overflow)?,
            )?
        }
    };
    Ok((basis, amount))
}

impl Fuel {
    fn price(&self, escalator: Option<IndexEscalator>, haul: Item) -> Item {
        match self.applicability {
            Applicability::Unresolved => return Err(GapReason::UnresolvedApplicability),
            Applicability::Regulated => {
                if escalator.is_some_and(|i| !i.excludes_fuel && i.current > i.base) {
                    return Err(GapReason::Ep661DoubleDip);
                }
                match self.basis {
                    FuelBasis::PctOfLinehaul { .. } => return Err(GapReason::Ep661Percentage),
                    FuelBasis::PerUnit {
                        movement_evidence: None,
                        ..
                    }
                    | FuelBasis::PerMile { miles: 0, .. } => {
                        return Err(GapReason::MissingMovementBasis);
                    }
                    _ => {}
                }
            }
            Applicability::Exempt => {}
        }
        // Only the mean is rounded, to a mill, *before* counting full steps.
        let sum: i128 = self.weekly_mills.iter().copied().map(i128::from).sum();
        let mean = Rational::new(sum, self.weekly_mills.len() as u128)
            .map_err(|_| GapReason::MissingIndexWindow)?;
        let index_mills = u32::try_from(half_even(mean)?).map_err(|_| GapReason::Overflow)?;
        let steps = index_mills
            .saturating_sub(self.strike_mills)
            .checked_div(self.step_mills)
            .ok_or(GapReason::InvalidStep)?;
        let amount = match self.basis {
            FuelBasis::PerMile {
                miles: units,
                cents_per_step,
            }
            | FuelBasis::PerUnit {
                units,
                cents_per_step,
                ..
            } => (u64::from(steps) * u64::from(units))
                .checked_mul(cents_per_step)
                .ok_or(GapReason::Overflow)?,
            FuelBasis::PctOfLinehaul {
                basis_points_per_step,
            } => {
                let (_, cents) = haul?;
                let numerator =
                    i128::from(cents) * i128::from(steps) * i128::from(basis_points_per_step);
                half_even(Rational::new(numerator, 10_000).map_err(|_| GapReason::Overflow)?)?
            }
        };
        Ok((BilledBasis::Fuel { index_mills, steps }, amount))
    }
}

impl Demurrage {
    fn price(&self, placed: i64, released: i64) -> Item {
        match self.serving_class {
            None => return Err(GapReason::MissingServingClass),
            // These terms do not carry Class I intermediary and invoice evidence.
            Some(CarrierClass::ClassI) => return Err(GapReason::ClassIInvoiceRequired),
            Some(CarrierClass::ClassII | CarrierClass::ClassIII) => {}
        }
        if self.notice_ms.is_none_or(|at| at >= placed) {
            return Err(GapReason::MissingPriorNotice);
        }
        if released < placed {
            return Err(GapReason::ReleaseBeforePlacement);
        }
        let elapsed_ms = released.abs_diff(placed);
        let free_ms = u64::from(self.free_hours) * 3_600_000;
        let days = elapsed_ms.saturating_sub(free_ms).div_ceil(86_400_000);
        let first = days.min(u64::from(self.first_days));
        let amount = first
            .checked_mul(self.first_cents)
            .and_then(|charge| charge.checked_add((days - first).checked_mul(self.later_cents)?))
            .ok_or(GapReason::Overflow)?;
        Ok((BilledBasis::Detention { elapsed_ms, days }, amount))
    }
}

impl Accessorial {
    fn price(&self) -> Item {
        let units = self.units.ok_or(GapReason::MissingHandlingUnits)?;
        let cents = u64::from(units)
            .checked_mul(self.cents_per_unit)
            .ok_or(GapReason::Overflow)?;
        Ok((BilledBasis::Handling { units }, cents))
    }
}

/// Price a quote or a delivery. Pass resolved scenario ticks for an actual
/// placement and release. Without that pair no detention charge has accrued.
/// Duplicate handling codes cannot be earned twice for one car.
pub fn price_episode(card: &RateCard, placement_release_ms: Option<(i64, i64)>) -> PricedCar {
    let mut lines = Vec::new();
    let mut gaps = Vec::new();
    let mut sum = 0_u64;
    let mut add = |code: ChargeCode, item: Item| {
        let result = item.and_then(|(basis, amount_cents)| {
            sum = sum.checked_add(amount_cents).ok_or(GapReason::Overflow)?;
            Ok(ChargeLine {
                code,
                basis,
                amount_cents,
            })
        });
        match result {
            Ok(line) => lines.push(line),
            Err(reason) => gaps.push(PricingGap { code, reason }),
        }
    };
    let haul = linehaul(card);
    add(ChargeCode::Linehaul, haul);
    if let Some(fuel) = &card.fuel {
        add(ChargeCode::Fuel, fuel.price(card.escalator, haul));
    }
    let mut services = card.accessorials.clone();
    services.sort_unstable_by_key(|row| row.kind);
    for group in services.chunk_by(|a, b| a.kind == b.kind) {
        let item = if group.len() == 1 {
            group[0].price()
        } else {
            Err(GapReason::DuplicateService)
        };
        add(group[0].kind.into(), item);
    }
    if let (Some(rule), Some((placed, released))) = (card.demurrage, placement_release_ms) {
        add(ChargeCode::Demurrage, rule.price(placed, released));
    }
    PricedCar {
        lines,
        total_cents: gaps.is_empty().then_some(sum),
        gaps,
    }
}

#[cfg(test)]
mod tests;

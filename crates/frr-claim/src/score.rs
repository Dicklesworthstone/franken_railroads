//! Forecast losses under a rule fixed at issuance (§10.3, BD-0022.3).
//! An admitted forecast retains its quantity type and accepts only an outcome
//! of that type. Register the same functional, unit and case keys for both arms.

mod distribution;
mod issued;
mod pairing;
mod transcendental;

pub use distribution::{ClassForecast, RpsNormalization, WeightedEnsemble, brier};
pub use issued::{IssuedForecast, IssuedForm, Outcome, Score, ScoreRule, admit_form};
pub use pairing::{PairedScore, Skill, paired_skill};
pub use transcendental::{LOG_ULPS, NORMAL_ULPS};

use frr_core::quantity::{QuantityFault, Rational};
use frr_core::time::Bound;

use crate::value::{CanonicalQuantity, ClaimValue, CoverageLevel, IntervalKind, LEVEL_SCALE_PPM};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreError {
    IncompatibleForm,
    CoverageMismatch,
    InvalidQuantileGrid,
    MissingQuantile,
    InvalidWeights,
    DuplicateLevel,
    InvalidClass,
    InvalidScale,
    InvalidFloor,
    LateFloor,
    NegativeLoss,
    Arithmetic(QuantityFault),
}

impl From<QuantityFault> for ScoreError {
    fn from(error: QuantityFault) -> Self {
        Self::Arithmetic(error)
    }
}

/// Values in a weighted interval score are supplied by the registered plan.
/// Each pair gives the central coverage and its weight. The final weighted
/// sum (including the median term) is multiplied by `normalization`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuantityRule {
    MedianAbsoluteError,
    MeanSquaredError,
    Interval(CoverageLevel),
    WeightedInterval {
        median_weight: Rational,
        intervals: Vec<(CoverageLevel, Rational)>,
        normalization: Rational,
    },
}

#[derive(Clone, Debug)]
struct Interval<Q> {
    coverage: CoverageLevel,
    lower: Q,
    upper: Q,
}

#[derive(Clone, Debug)]
enum Prediction<Q> {
    Median(Q),
    Mean(Q),
    Interval(Interval<Q>),
    Weighted {
        median: Q,
        median_weight: Rational,
        intervals: Vec<(Interval<Q>, Rational)>,
        normalization: Rational,
    },
}

/// Immutable binding of issued values to a registered score rule.
#[derive(Clone, Debug)]
pub struct QuantityForecast<Q>(Prediction<Q>);

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct IntervalLoss {
    pub coverage: CoverageLevel,
    pub width: Rational,
    pub lower_miss: Rational,
    pub upper_miss: Rational,
    pub loss: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantityScore {
    pub loss: Rational,
    pub intervals: Vec<IntervalLoss>,
}

impl<Q: CanonicalQuantity> QuantityForecast<Q> {
    pub fn admit(value: &ClaimValue<Q>, rule: &QuantityRule) -> Result<Self, ScoreError> {
        use QuantityRule::*;
        let prediction = match (value, rule) {
            (ClaimValue::Exact(q), MedianAbsoluteError) => Prediction::Median(q.clone()),
            (ClaimValue::Exact(q), MeanSquaredError) => Prediction::Mean(q.clone()),
            (ClaimValue::Interval { ends, kind }, Interval(coverage)) => {
                match kind {
                    IntervalKind::Predictive(level) | IntervalKind::Conformal { level, .. } => {
                        if level != coverage {
                            return Err(ScoreError::CoverageMismatch);
                        }
                    }
                    _ => return Err(ScoreError::IncompatibleForm),
                }
                let (Bound::Closed(lower), Bound::Closed(upper)) = (ends.lower(), ends.upper())
                else {
                    return Err(ScoreError::IncompatibleForm);
                };
                Prediction::Interval(self::Interval {
                    coverage: *coverage,
                    lower: lower.clone(),
                    upper: upper.clone(),
                })
            }
            (ClaimValue::Quantiles(grid), Interval(coverage)) => {
                check_grid(grid)?;
                Prediction::Interval(central_interval(grid, *coverage)?)
            }
            (
                ClaimValue::Quantiles(grid),
                WeightedInterval {
                    median_weight,
                    intervals,
                    normalization,
                },
            ) => {
                check_grid(grid)?;
                if *median_weight <= Rational::ZERO
                    || *normalization <= Rational::ZERO
                    || intervals.is_empty()
                {
                    return Err(ScoreError::InvalidWeights);
                }
                let mut seen = std::collections::BTreeSet::new();
                let mut issued = Vec::with_capacity(intervals.len());
                for &(coverage, weight) in intervals {
                    if weight <= Rational::ZERO {
                        return Err(ScoreError::InvalidWeights);
                    }
                    if !seen.insert(coverage) {
                        return Err(ScoreError::DuplicateLevel);
                    }
                    issued.push((central_interval(grid, coverage)?, weight));
                }
                Prediction::Weighted {
                    median: quantile(grid, LEVEL_SCALE_PPM / 2)?.clone(),
                    median_weight: *median_weight,
                    intervals: issued,
                    normalization: *normalization,
                }
            }
            _ => return Err(ScoreError::IncompatibleForm),
        };
        Ok(Self(prediction))
    }

    pub fn score(&self, outcome: &Q) -> Result<QuantityScore, ScoreError> {
        let y = scalar(outcome)?;
        let mut intervals = Vec::new();
        let loss = match &self.0 {
            Prediction::Median(point) => distance(scalar(point)?, y)?,
            Prediction::Mean(point) => {
                let delta = scalar(point)?.checked_sub(y)?;
                delta.checked_mul(delta)?
            }
            Prediction::Interval(interval) => {
                let report = interval.score(y)?;
                let loss = report.loss;
                intervals.push(report);
                loss
            }
            Prediction::Weighted {
                median,
                median_weight,
                intervals: issued,
                normalization,
            } => {
                let mut total = median_weight.checked_mul(distance(scalar(median)?, y)?)?;
                for (interval, weight) in issued {
                    let report = interval.score(y)?;
                    total = total.checked_add(weight.checked_mul(report.loss)?)?;
                    intervals.push(report);
                }
                total.checked_mul(*normalization)?
            }
        };
        Ok(QuantityScore { loss, intervals })
    }
}

fn check_grid<Q: Ord>(grid: &[(CoverageLevel, Q)]) -> Result<(), ScoreError> {
    if grid.is_empty() || grid.windows(2).any(|w| w[0].0 >= w[1].0 || w[0].1 > w[1].1) {
        return Err(ScoreError::InvalidQuantileGrid);
    }
    Ok(())
}

fn quantile<Q>(grid: &[(CoverageLevel, Q)], ppm: u32) -> Result<&Q, ScoreError> {
    grid.binary_search_by_key(&ppm, |(level, _)| level.ppm())
        .map(|index| &grid[index].1)
        .map_err(|_| ScoreError::MissingQuantile)
}

fn central_interval<Q: Clone>(
    grid: &[(CoverageLevel, Q)],
    coverage: CoverageLevel,
) -> Result<Interval<Q>, ScoreError> {
    let alpha = LEVEL_SCALE_PPM - coverage.ppm();
    // A half-ppm tail cannot be present on the issued ppm grid.
    if !alpha.is_multiple_of(2) {
        return Err(ScoreError::MissingQuantile);
    }
    Ok(Interval {
        coverage,
        lower: quantile(grid, alpha / 2)?.clone(),
        upper: quantile(grid, LEVEL_SCALE_PPM - alpha / 2)?.clone(),
    })
}

fn scalar<Q: CanonicalQuantity>(q: &Q) -> Result<Rational, QuantityFault> {
    q.exact_scalar_i128()
        .map(Rational::from_integer)
        .ok_or(QuantityFault::Overflow)
}

fn distance(a: Rational, b: Rational) -> Result<Rational, QuantityFault> {
    a.max(b).checked_sub(a.min(b))
}

impl<Q: CanonicalQuantity> Interval<Q> {
    fn score(&self, y: Rational) -> Result<IntervalLoss, ScoreError> {
        let lo = scalar(&self.lower)?;
        let hi = scalar(&self.upper)?;
        let width = hi.checked_sub(lo)?;
        let lower_miss = lo.checked_sub(y.min(lo))?;
        let upper_miss = y.max(hi).checked_sub(hi)?;
        let factor = if cfg!(feature = "mut-score-is-half-penalty") {
            eprintln!("MUTANT_ACTIVATED: mut-score-is-half-penalty (one over alpha)");
            1
        } else {
            2
        };
        let penalty = Rational::new(
            factor * i128::from(LEVEL_SCALE_PPM),
            u128::from(LEVEL_SCALE_PPM - self.coverage.ppm()),
        )?;
        let loss = width.checked_add(penalty.checked_mul(lower_miss.checked_add(upper_miss)?)?)?;
        Ok(IntervalLoss {
            coverage: self.coverage,
            width,
            lower_miss,
            upper_miss,
            loss,
        })
    }
}

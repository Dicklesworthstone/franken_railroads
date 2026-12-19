//! Proper scores for issued discrete probability forecasts (§10.3).
use super::{ScoreError, scalar};
use crate::{CanonicalQuantity, Probability, value::LEVEL_SCALE_PPM};
use frr_core::quantity::Rational;

/// A resolved ensemble of outcomes in one quantity unit, with exact probability
/// masses. Quantile levels are ranks and cannot be used as ensemble weights.
#[derive(Clone, Debug)]
pub struct WeightedEnsemble<Q> {
    members: Vec<(Q, Rational)>,
}

impl<Q: CanonicalQuantity> WeightedEnsemble<Q> {
    /// The admitted order and exact masses are part of the forecast commitment.
    pub(crate) fn members(&self) -> &[(Q, Rational)] {
        &self.members
    }

    pub fn admit(mut members: Vec<(Q, Rational)>) -> Result<Self, ScoreError> {
        let mut total = Rational::ZERO;
        for (_, weight) in &members {
            if *weight < Rational::ZERO || *weight > Rational::ONE {
                return Err(ScoreError::InvalidWeights);
            }
            total = total.checked_add(*weight)?;
        }
        if total != Rational::ONE {
            return Err(ScoreError::InvalidWeights);
        }
        members.retain(|(_, weight)| *weight != Rational::ZERO);
        members.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(Self { members })
    }

    /// Integrate the squared difference between the forecast CDF and the
    /// observed step function. One scan over sorted members replaces the
    /// quadratic pairwise-distance formula.
    pub fn crps(&self, outcome: &Q) -> Result<Rational, ScoreError> {
        let y = scalar(outcome)?;
        let mut previous = scalar(&self.members[0].0)?.min(y);
        let mut cumulative = Rational::ZERO;
        let mut loss = Rational::ZERO;
        for (point, weight) in &self.members {
            let x = scalar(point)?;
            let below = x.min(y).checked_sub(previous.min(y))?;
            let above = x.max(y).checked_sub(previous.max(y))?;
            let tail = Rational::ONE.checked_sub(cumulative)?;
            loss = loss.checked_add(below.checked_mul(cumulative)?.checked_mul(cumulative)?)?;
            loss = loss.checked_add(above.checked_mul(tail)?.checked_mul(tail)?)?;
            cumulative = cumulative.checked_add(*weight)?;
            previous = x;
        }
        Ok(loss.checked_add(y.max(previous).checked_sub(previous)?)?)
    }
}

/// Exact binary event loss on a probability issued before resolution.
pub fn brier(forecast: Probability, occurred: bool) -> Rational {
    let delta = i128::from(forecast.ppm()) - i128::from(occurred) * i128::from(LEVEL_SCALE_PPM);
    Rational::new(delta * delta, u128::from(LEVEL_SCALE_PPM).pow(2))
        .expect("the ppm denominator is nonzero")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RpsNormalization {
    Sum,
    MeanOverThresholds,
}

/// Entries are in the registered ordinal class order. Store only the K - 1
/// nontrivial thresholds needed to score any realized class.
#[derive(Clone, Debug)]
pub struct ClassForecast {
    cumulative: Vec<Probability>,
    normalization: RpsNormalization,
}

impl ClassForecast {
    pub fn admit(
        classes: &[Probability],
        normalization: RpsNormalization,
    ) -> Result<Self, ScoreError> {
        if classes.len() < 2 {
            return Err(ScoreError::InvalidClass);
        }
        let mut cumulative = Vec::with_capacity(classes.len() - 1);
        let mut total = 0;
        for (i, probability) in classes.iter().enumerate() {
            total += probability.ppm();
            let p = Probability::from_ppm(total).map_err(|_| ScoreError::InvalidWeights)?;
            if i + 1 < classes.len() {
                cumulative.push(p);
            }
        }
        if total != LEVEL_SCALE_PPM {
            return Err(ScoreError::InvalidWeights);
        }
        Ok(Self {
            cumulative,
            normalization,
        })
    }

    pub fn score(&self, observed_class: usize) -> Result<Rational, ScoreError> {
        if observed_class > self.cumulative.len() {
            return Err(ScoreError::InvalidClass);
        }
        let mut sum = Rational::ZERO;
        for (threshold, &p) in self.cumulative.iter().enumerate() {
            sum = sum.checked_add(brier(p, observed_class <= threshold))?;
        }
        match self.normalization {
            RpsNormalization::Sum => Ok(sum),
            RpsNormalization::MeanOverThresholds => {
                Ok(sum.checked_div(Rational::from_integer(self.cumulative.len() as i128))?)
            }
        }
    }
}

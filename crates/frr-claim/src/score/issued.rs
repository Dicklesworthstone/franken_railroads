//! Bind the registered rule to resolved forecast values before observing
//! the outcome. An artifact reference alone supplies no probability law.
use super::{
    ClassForecast, IntervalLoss, QuantityForecast, QuantityRule, RpsNormalization, ScoreError,
    WeightedEnsemble, brier, scalar, transcendental,
};
use crate::{CanonicalQuantity, ClaimValue, Probability, value::LEVEL_SCALE_PPM};
use frr_core::quantity::Rational;

#[derive(Clone, Debug)]
pub enum IssuedForm<Q> {
    Quantity(ClaimValue<Q>),
    Ensemble(WeightedEnsemble<Q>),
    Normal { mean: Q, sigma: Q },
    Event(Probability),
    Classes(Vec<Probability>),
}

/// Resolved parameters of a registered score plan. A log rule uses nats.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreRule {
    Quantity(QuantityRule),
    Crps,
    Brier,
    Rps(RpsNormalization),
    Log { floor: Probability },
}

#[derive(Clone, Debug)]
pub enum Outcome<Q> {
    Quantity(Q),
    Event(bool),
    Class(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Score {
    pub loss: Rational,
    pub intervals: Vec<IntervalLoss>,
    /// Exact probability after applying the frozen floor, for log scores.
    pub log_probability: Option<Probability>,
    /// Zero for exact scores. Otherwise the Q60 allowance in loss units.
    pub absolute_error: Rational,
}

impl Score {
    fn exact(loss: Rational) -> Self {
        Self {
            loss,
            intervals: Vec::new(),
            log_probability: None,
            absolute_error: Rational::ZERO,
        }
    }

    fn log(mass: Probability, floor: Probability) -> Result<Self, ScoreError> {
        let p = mass.max(floor);
        let (loss, absolute_error) = transcendental::log_loss(p)?;
        Ok(Self {
            log_probability: Some(p),
            absolute_error,
            ..Self::exact(loss)
        })
    }
}

/// Only admission can create this binding. Resolution accepts a realization
/// in the original unit and cannot change the loss function or its parameters.
#[derive(Clone, Debug)]
pub struct IssuedForecast<Q>(Binding<Q>);

#[derive(Clone, Debug)]
enum Binding<Q> {
    Quantity(QuantityForecast<Q>),
    Ensemble(WeightedEnsemble<Q>),
    Normal { mean: i128, sigma: i128 },
    Brier(Probability),
    Ranked(ClassForecast),
    LogEvent(Probability, Probability),
    LogClasses(Vec<Probability>, Probability),
}

impl<Q: CanonicalQuantity> IssuedForm<Q> {
    /// Admission only. A discrete law still needs randomized PIT downstream.
    pub fn admit_pit(&self) -> Result<(), ScoreError> {
        match self {
            Self::Ensemble(_) => Ok(()),
            Self::Normal { mean, sigma } => normal_parameters(mean, sigma).map(|_| ()),
            _ => Err(ScoreError::IncompatibleForm),
        }
    }
}

fn normal_parameters<Q: CanonicalQuantity>(
    mean: &Q,
    sigma: &Q,
) -> Result<(i128, i128), ScoreError> {
    let sigma = scalar(sigma)?.num;
    if sigma <= 0 {
        return Err(ScoreError::InvalidScale);
    }
    Ok((scalar(mean)?.num, sigma))
}

pub fn admit_form<Q: CanonicalQuantity>(
    form: IssuedForm<Q>,
    rule: &ScoreRule,
) -> Result<IssuedForecast<Q>, ScoreError> {
    use IssuedForm as F;
    use ScoreRule as R;
    let binding = match (form, rule) {
        (F::Quantity(value), R::Quantity(rule)) => {
            Binding::Quantity(QuantityForecast::admit(&value, rule)?)
        }
        (F::Ensemble(members), R::Crps) => Binding::Ensemble(members),
        (F::Normal { mean, sigma }, R::Crps) => {
            let (mean, sigma) = normal_parameters(&mean, &sigma)?;
            Binding::Normal { mean, sigma }
        }
        #[cfg(feature = "mut-score-grid-as-distribution")]
        (F::Quantity(ClaimValue::Quantiles(grid)), R::Crps) => {
            eprintln!(
                "MUTANT_ACTIVATED: mut-score-grid-as-distribution (treat ranks as equal mass)"
            );
            let weight = Rational::new(1, grid.len() as u128)?;
            Binding::Ensemble(WeightedEnsemble::admit(
                grid.into_iter().map(|(_, q)| (q, weight)).collect(),
            )?)
        }
        (F::Event(p), R::Brier) => Binding::Brier(p),
        (F::Classes(masses), R::Rps(norm)) => {
            Binding::Ranked(ClassForecast::admit(&masses, *norm)?)
        }
        (_, R::Log { floor }) if *floor == Probability::ZERO => {
            return Err(ScoreError::InvalidFloor);
        }
        (F::Event(p), R::Log { floor }) => Binding::LogEvent(p, *floor),
        (F::Classes(masses), R::Log { floor }) => {
            ClassForecast::admit(&masses, RpsNormalization::Sum)?;
            Binding::LogClasses(masses, *floor)
        }
        _ => return Err(ScoreError::IncompatibleForm),
    };
    Ok(IssuedForecast(binding))
}

impl<Q: CanonicalQuantity> IssuedForecast<Q> {
    pub fn score(&self, outcome: Outcome<Q>) -> Result<Score, ScoreError> {
        self.score_with_floor(outcome, None)
    }

    /// Boundary for resolution requests which may contain a floor. Even
    /// repeating the registered value at resolution is a protocol error.
    pub fn score_with_floor(
        &self,
        outcome: Outcome<Q>,
        supplied: Option<Probability>,
    ) -> Result<Score, ScoreError> {
        if supplied.is_some() {
            #[cfg(not(feature = "mut-score-late-floor"))]
            return Err(ScoreError::LateFloor);
            #[cfg(feature = "mut-score-late-floor")]
            eprintln!("MUTANT_ACTIVATED: mut-score-late-floor (accept resolution override)");
        }
        match (&self.0, outcome) {
            (Binding::Quantity(forecast), Outcome::Quantity(y)) => {
                let score = forecast.score(&y)?;
                Ok(Score {
                    intervals: score.intervals,
                    ..Score::exact(score.loss)
                })
            }
            (Binding::Ensemble(ensemble), Outcome::Quantity(y)) => {
                Ok(Score::exact(ensemble.crps(&y)?))
            }
            (Binding::Normal { mean, sigma }, Outcome::Quantity(y)) => {
                let (loss, absolute_error) = transcendental::normal(*mean, *sigma, &y)?;
                Ok(Score {
                    absolute_error,
                    ..Score::exact(loss)
                })
            }
            (Binding::Brier(p), Outcome::Event(occurred)) => {
                let loss = brier(*p, occurred);
                #[cfg(feature = "mut-score-float-round")]
                let loss = {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-score-float-round (round to display precision)"
                    );
                    let scaled = loss.checked_mul(Rational::from_integer(100))?;
                    Rational::new(
                        scaled.rounded(frr_core::quantity::Rounding::HalfEven)?.0,
                        100,
                    )?
                };
                Ok(Score::exact(loss))
            }
            (Binding::Ranked(classes), Outcome::Class(k)) => Ok(Score::exact(classes.score(k)?)),
            (Binding::LogEvent(p, floor), Outcome::Event(occurred)) => {
                let mass = if occurred {
                    *p
                } else {
                    Probability::from_ppm(LEVEL_SCALE_PPM - p.ppm())
                        .expect("complement of checked probability")
                };
                Score::log(mass, supplied.unwrap_or(*floor))
            }
            (Binding::LogClasses(classes, floor), Outcome::Class(k)) => {
                let mass = classes.get(k).ok_or(ScoreError::InvalidClass)?;
                Score::log(*mass, supplied.unwrap_or(*floor))
            }
            _ => Err(ScoreError::IncompatibleForm),
        }
    }
}

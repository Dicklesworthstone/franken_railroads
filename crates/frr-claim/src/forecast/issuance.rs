//! BD-0022. Bind the scoring parameters and prediction at issuance.
//! Reopening a slot applies the same check to the committed bytes.
use super::{
    CanonicalQuantity, Claim, ClaimRefusal, ClockWitnessPort, ContentHash, ForecastLedger,
    ForecastRef, ForecastRequest, IssuedForm, ScorePlanRef, ScoreRule, SlotAppend, integrity,
};
use crate::{
    ClaimValue,
    encode::{put_bytes, put_i128, put_slice, put_u8, put_u128},
    score::{IssuedForecast, QuantityRule, RpsNormalization, admit_form},
};
use frr_core::quantity::Rational;

fn weight(out: &mut Vec<u8>, value: Rational) {
    let value = value.canonical();
    put_i128(out, value.num);
    put_u128(out, value.den.get());
}

impl ScoreRule {
    /// Includes the functional, every level/weight and the issued log floor.
    /// The roster hashes this reference into both arms' slot identities.
    pub fn plan_ref(&self) -> ScorePlanRef {
        let mut out = b"frr.forecast.score-plan/1".to_vec();
        match self {
            Self::Quantity(QuantityRule::MedianAbsoluteError) => put_u8(&mut out, 0),
            Self::Quantity(QuantityRule::MeanSquaredError) => put_u8(&mut out, 1),
            Self::Quantity(QuantityRule::Interval(level)) => {
                put_u8(&mut out, 2);
                level.encode_canonical(&mut out);
            }
            Self::Quantity(QuantityRule::WeightedInterval {
                median_weight,
                intervals,
                normalization,
            }) => {
                put_u8(&mut out, 3);
                weight(&mut out, *median_weight);
                put_slice(&mut out, intervals, |o, (level, w)| {
                    level.encode_canonical(o);
                    weight(o, *w);
                });
                weight(&mut out, *normalization);
            }
            Self::Crps => put_u8(&mut out, 4),
            Self::Brier => put_u8(&mut out, 5),
            Self::Rps(RpsNormalization::Sum) => put_u8(&mut out, 6),
            Self::Rps(RpsNormalization::MeanOverThresholds) => put_u8(&mut out, 7),
            Self::Log { floor } => {
                put_u8(&mut out, 8);
                floor.encode_canonical(&mut out);
            }
        }
        ScorePlanRef::from_digest(ContentHash::hash(&out))
    }
}

impl<Q: CanonicalQuantity> IssuedForm<Q> {
    /// Bytes addressed by DistributionRef or the ensemble artifact.
    /// Inline quantities already have a canonical representation in ClaimValue.
    pub fn law_bytes(&self) -> Option<Vec<u8>> {
        let mut out = b"frr.forecast.law/1".to_vec();
        match self {
            Self::Quantity(_) => return None,
            Self::Normal { mean, sigma } => {
                put_u8(&mut out, 0);
                mean.encode_canonical(&mut out);
                sigma.encode_canonical(&mut out);
            }
            Self::Ensemble(members) => {
                put_u8(&mut out, 1);
                put_slice(&mut out, members.members(), |o, (q, w)| {
                    q.encode_canonical(o);
                    weight(o, *w);
                });
            }
            Self::Event(p) => {
                put_u8(&mut out, 2);
                p.encode_canonical(&mut out);
            }
            Self::Classes(masses) => {
                put_u8(&mut out, 3);
                put_slice(&mut out, masses, |o, p| p.encode_canonical(o));
            }
        }
        Some(out)
    }
}

pub(super) fn bind<Q: CanonicalQuantity>(
    request: &ForecastRequest,
    claim: &Claim<Q>,
    law: Option<&IssuedForm<Q>>,
    rule: &ScoreRule,
) -> Result<(Vec<u8>, IssuedForecast<Q>), ClaimRefusal> {
    if request.claim != claim.id() || request.terms.score != rule.plan_ref() {
        return Err(integrity());
    }
    let mut prediction = Vec::new();
    claim.value().encode_canonical(&mut prediction);
    let form = if let Some(law) = law {
        let expected = match (claim.value(), law) {
            (
                ClaimValue::Distribution(d),
                IssuedForm::Normal { .. } | IssuedForm::Event(_) | IssuedForm::Classes(_),
            ) => d.digest(),
            (ClaimValue::Ensemble { artifact, .. }, IssuedForm::Ensemble(_)) => *artifact,
            _ => return Err(integrity()),
        };
        let bytes = law.law_bytes().ok_or_else(integrity)?;
        if ContentHash::hash(&bytes) != expected {
            return Err(integrity());
        }
        put_bytes(&mut prediction, &bytes);
        law.clone()
    } else if matches!(
        claim.value(),
        ClaimValue::Exact(_) | ClaimValue::Interval { .. } | ClaimValue::Quantiles(_)
    ) {
        IssuedForm::Quantity(claim.value().clone())
    } else {
        return Err(integrity());
    };
    let issued = admit_form(form, rule).map_err(|fault| {
        ClaimRefusal::pending_cv6(format!(
            "issued forecast cannot be scored under its registered plan: {fault:?}"
        ))
    })?;
    Ok((prediction, issued))
}

impl<S: SlotAppend, C: ClockWitnessPort> ForecastLedger<S, C> {
    /// Recover the exact eligible forecast for the resolution service.
    /// This supplies the scorer, without selecting an outcome or recording a score.
    pub fn issued<Q: CanonicalQuantity>(
        &self,
        forecast: ForecastRef,
        claim: &Claim<Q>,
        law: Option<&IssuedForm<Q>>,
        rule: &ScoreRule,
    ) -> Result<IssuedForecast<Q>, ClaimRefusal> {
        self.require_prospective(forecast)?;
        let entry = self.registration(forecast.slot).ok_or_else(integrity)?;
        claim.verify_id()?;
        let (bytes, issued) = bind(entry.record.request(), claim, law, rule)?;
        if entry.forecast != forecast || entry.record.prediction() != bytes {
            return Err(integrity());
        }
        Ok(issued)
    }
}

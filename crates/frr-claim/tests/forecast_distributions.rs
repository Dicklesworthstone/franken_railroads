//! Closed-form and independent enumeration checks for BD-0022.3.
use frr_claim::{
    ClaimValue, Probability,
    score::{
        ClassForecast, QuantityForecast, QuantityRule, RpsNormalization, ScoreError, Skill,
        WeightedEnsemble, brier, paired_skill,
    },
};
use frr_core::quantity::{QuantityFault, Rational};
use std::collections::BTreeMap;

fn r(n: i128, d: u128) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn crps_ensemble_known() {
    let forecast = WeightedEnsemble::admit(vec![(3, r(1, 2)), (1_i64, r(1, 2))]).unwrap();
    assert_eq!(forecast.crps(&2).unwrap(), r(1, 2));
    let point = WeightedEnsemble::admit(vec![(7_i64, Rational::ONE)]).unwrap();
    assert_eq!(point.crps(&10).unwrap(), r(3, 1));
    assert_eq!(point.crps(&4).unwrap(), r(3, 1));
    assert_eq!(point.crps(&7).unwrap(), Rational::ZERO);
}

#[test]
fn crps_matches_pairwise_definition_for_weights_ties_and_tails() {
    let values = [4_i64, -2, 4, 9];
    for weights in [[1_i64, 2, 2, 1], [0, 2, 3, 1], [0, 6, 0, 0]] {
        let forecast = WeightedEnsemble::admit(
            values
                .iter()
                .zip(weights)
                .map(|(&v, w)| (v, r(w.into(), 6)))
                .collect(),
        )
        .unwrap();
        for y in -5..=12 {
            let mut numerator = 0;
            for (&x, w) in values.iter().zip(weights) {
                numerator += 12 * w * (x - y).abs();
                for (&z, v) in values.iter().zip(weights) {
                    numerator -= w * v * (x - z).abs();
                }
            }
            assert_eq!(forecast.crps(&y).unwrap(), r(numerator.into(), 72));
        }
    }
    for weights in [
        vec![],
        vec![(-1_i64, r(0, 1))],
        vec![(1, r(2, 3)), (2, r(2, 3))],
        vec![(1, r(-1, 2)), (2, r(3, 2))],
    ] {
        assert_eq!(
            WeightedEnsemble::admit(weights).unwrap_err(),
            ScoreError::InvalidWeights
        );
    }
}

#[test]
fn scoring_never_uses_a_saturated_display_value() {
    let p = QuantityForecast::admit(
        &ClaimValue::Exact(u128::MAX),
        &QuantityRule::MedianAbsoluteError,
    )
    .unwrap();
    assert_eq!(
        p.score(&(i128::MAX as u128)).unwrap_err(),
        ScoreError::Arithmetic(QuantityFault::Overflow)
    );
}

#[test]
fn brier_and_ranked_probability_known() {
    let p = |ppm| Probability::from_ppm(ppm).unwrap();
    assert_eq!(brier(p(700_000), true), r(9, 100));
    assert_eq!(brier(p(700_000), false), r(49, 100));
    let probs = [p(200_000), p(500_000), p(300_000)];
    for (norm, expected) in [
        (RpsNormalization::Sum, r(13, 100)),
        (RpsNormalization::MeanOverThresholds, r(13, 200)),
    ] {
        let f = ClassForecast::admit(&probs, norm).unwrap();
        assert_eq!(f.score(1).unwrap(), expected);
        assert_eq!(f.score(3).unwrap_err(), ScoreError::InvalidClass);
    }
    let norm = RpsNormalization::Sum;
    assert_eq!(
        ClassForecast::admit(&[p(999_999)], norm).unwrap_err(),
        ScoreError::InvalidClass
    );
    for mass in [p(299_999), p(300_001)] {
        assert_eq!(
            ClassForecast::admit(&[p(700_000), mass], norm).unwrap_err(),
            ScoreError::InvalidWeights
        );
    }
    let at_last = ClassForecast::admit(&[p(0), p(0), p(1_000_000)], norm).unwrap();
    assert_eq!(at_last.score(2).unwrap(), Rational::ZERO);
    assert_eq!(at_last.score(0).unwrap(), r(2, 1));
}

#[test]
fn skill_pairs_identical_resolved_cases_and_exposes_undefined_ratio() {
    let model = BTreeMap::from([("a", r(1, 1)), ("b", r(3, 1)), ("c", r(100, 1))]);
    let mut baseline = BTreeMap::from([("b", r(2, 1)), ("a", r(6, 1)), ("d", r(90, 1))]);
    let result = paired_skill(&model, &baseline).unwrap();
    assert_eq!((result.candidate_only, result.baseline_only), (1, 1));
    assert_eq!(
        result.pairs,
        [("a", r(1, 1), r(6, 1)), ("b", r(3, 1), r(2, 1))]
    );
    assert_eq!(result.skill, Skill::Ratio(r(1, 2)));
    baseline.insert("a", Rational::ZERO);
    baseline.insert("b", Rational::ZERO);
    let zero = paired_skill(&model, &baseline).unwrap();
    assert_eq!(zero.skill, Skill::ZeroBaseline);
    assert_eq!(zero.pairs.len(), 2);
    assert_eq!(
        paired_skill(&model, &BTreeMap::new()).unwrap().skill,
        Skill::NoPairs
    );
    baseline.insert("b", r(-1, 1));
    assert_eq!(
        paired_skill(&model, &baseline).unwrap_err(),
        ScoreError::NegativeLoss
    );
}

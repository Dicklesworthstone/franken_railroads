//! BD-0022.3, §10.3. Exercise issuance and resolution through one public API.
use frr_claim::{
    ClaimValue, CoverageLevel, IntervalKind, Probability,
    score::{
        IssuedForm as F, LOG_ULPS, NORMAL_ULPS, Outcome as O, QuantityRule as Q, RpsNormalization,
        Score, ScoreError, ScoreRule as R, Skill, WeightedEnsemble, admit_form, paired_skill,
    },
};
use frr_core::{
    quantity::{QuantityFault, Rational},
    time::{Bound, Bounds},
};
use std::collections::BTreeMap;

fn r(n: i128, d: u128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn p(ppm: u32) -> Probability {
    Probability::from_ppm(ppm).unwrap()
}
fn level(ppm: u32) -> CoverageLevel {
    CoverageLevel::from_ppm(ppm).unwrap()
}

fn grid() -> F<i64> {
    F::Quantity(ClaimValue::Quantiles(vec![
        (level(100_000), 2),
        (level(500_000), 5),
        (level(900_000), 8),
    ]))
}

fn wis() -> R {
    R::Quantity(Q::WeightedInterval {
        median_weight: r(1, 2),
        intervals: vec![(level(800_000), r(1, 10))],
        normalization: r(2, 3),
    })
}

fn interval() -> F<i64> {
    F::Quantity(ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(2), Bound::Closed(8)).unwrap(),
        kind: IntervalKind::Predictive(level(800_000)),
    })
}

fn classes() -> F<i64> {
    F::Classes(vec![p(200_000), p(500_000), p(300_000)])
}
fn ensemble() -> F<i64> {
    F::Ensemble(WeightedEnsemble::admit(vec![(1, r(1, 2)), (3, r(1, 2))]).unwrap())
}

fn exact(form: F<i64>, rule: R, outcome: O<i64>, expected: Rational) -> Score {
    let forecast = admit_form(form, &rule).unwrap();
    let score = forecast.score(outcome.clone()).unwrap();
    eprintln!(
        "{rule:?} observed {outcome:?}, loss {:?}, expected {expected:?}",
        score.loss
    );
    assert_eq!(score.loss, expected);
    assert_eq!(score.absolute_error, Rational::ZERO);
    assert_eq!(score.log_probability, None);
    score
}

#[test]
fn interval_score_known() {
    for (y, loss, below, above) in [(10, 26, 0, 2), (0, 26, 2, 0), (5, 6, 0, 0)] {
        let s = exact(
            interval(),
            R::Quantity(Q::Interval(level(800_000))),
            O::Quantity(y),
            r(loss, 1),
        );
        assert_eq!(s.intervals.len(), 1);
        let i = &s.intervals[0];
        assert_eq!(
            (i.width, i.lower_miss, i.upper_miss),
            (r(6, 1), r(below, 1), r(above, 1))
        );
    }
}

#[test]
fn wis_known() {
    let s = exact(grid(), wis(), O::Quantity(10), r(17, 5));
    assert_eq!(s.intervals[0].loss, r(26, 1));
}

#[test]
fn crps_ensemble_known() {
    ensemble().admit_pit().unwrap();
    exact(ensemble(), R::Crps, O::Quantity(2), r(1, 2));
    let single = F::Ensemble(WeightedEnsemble::admit(vec![(7, Rational::ONE)]).unwrap());
    exact(single, R::Crps, O::Quantity(10), r(3, 1));
}

fn within(s: &Score, ticks: i128, scale: i128, ulps: u32) {
    let reference = r(ticks * scale, 1 << 60);
    let allowance = r(i128::from(ulps) * scale, 1 << 60);
    assert_eq!(s.absolute_error, allowance);
    let error = s
        .loss
        .max(reference)
        .checked_sub(s.loss.min(reference))
        .unwrap();
    assert!(
        error <= allowance,
        "loss {:?}, reference {reference:?}, error {error:?} exceeds {allowance:?}",
        s.loss
    );
}

#[test]
fn crps_normal_known() {
    let law = F::Normal {
        mean: 0_i64,
        sigma: 1,
    };
    law.admit_pit().unwrap();
    let result = admit_form(law, &R::Crps)
        .unwrap()
        .score(O::Quantity(0))
        .unwrap();
    eprintln!("N(0,1) at the mean {result:?}, comparison sqrt(2/pi) - 1/sqrt(pi)");
    within(&result, 269_431_964_796_023_230, 1, 16_384);
    for sigma in [0_i64, -1] {
        let law = F::Normal { mean: 0, sigma };
        assert_eq!(law.admit_pit(), Err(ScoreError::InvalidScale));
        assert_eq!(
            admit_form(law, &R::Crps).unwrap_err(),
            ScoreError::InvalidScale
        );
    }
    let extreme = admit_form(
        F::Normal {
            mean: i128::MIN,
            sigma: 1,
        },
        &R::Crps,
    )
    .unwrap();
    assert_eq!(
        extreme.score(O::Quantity(i128::MAX)),
        Err(ScoreError::Arithmetic(QuantityFault::Overflow))
    );
}

#[test]
fn brier_known() {
    for (occurs, loss) in [(true, 9), (false, 49)] {
        exact(
            F::Event(p(700_000)),
            R::Brier,
            O::Event(occurs),
            r(loss, 100),
        );
    }
    exact(
        F::Event(p(1)),
        R::Brier,
        O::Event(false),
        r(1, 1_000_000_000_000),
    );
}

#[test]
fn rps_known() {
    for (norm, den) in [
        (RpsNormalization::Sum, 100),
        (RpsNormalization::MeanOverThresholds, 200),
    ] {
        exact(classes(), R::Rps(norm), O::Class(1), r(13, den));
    }
}

#[test]
fn log_score_floor() {
    let mut plan = R::Log { floor: p(100_000) };
    let issued = admit_form(F::<i64>::Event(p(0)), &plan).unwrap();
    plan = R::Log { floor: p(500_000) };
    let loss = issued.score(O::Event(true)).unwrap();
    eprintln!(
        "zero mass, registered floor 0.1, loss {loss:?}, resolving with another floor must fail"
    );
    assert_eq!(loss.log_probability, Some(p(100_000)));
    within(&loss, 2_654_699_869_899_991_814, 1, 128);
    assert_eq!(issued.score(O::Event(false)).unwrap().loss, Rational::ZERO);
    for late in [p(100_000), p(500_000)] {
        assert_eq!(
            issued.score_with_floor(O::Event(true), Some(late)),
            Err(ScoreError::LateFloor)
        );
    }
    let ranked = admit_form(classes(), &plan).unwrap();
    let first = ranked.score(O::Class(0)).unwrap();
    assert_eq!(first.log_probability, Some(p(500_000)));
    within(&first, 799_144_290_325_165_979, 1, 128);
    assert_eq!(ranked.score(O::Class(3)), Err(ScoreError::InvalidClass));
    assert_eq!(
        admit_form(classes(), &R::Log { floor: p(0) }).unwrap_err(),
        ScoreError::InvalidFloor
    );
    assert_eq!(
        admit_form(F::<i64>::Classes(vec![p(1), p(2)]), &plan).unwrap_err(),
        ScoreError::InvalidWeights
    );
}

#[test]
fn point_score_known() {
    for (loss, n) in [(Q::MedianAbsoluteError, 3), (Q::MeanSquaredError, 9)] {
        exact(
            F::Quantity(ClaimValue::Exact(7)),
            R::Quantity(loss),
            O::Quantity(10),
            r(n, 1),
        );
    }
}

#[test]
fn skill_ratio() {
    let model = BTreeMap::from([(1, r(1, 1)), (2, r(3, 1))]);
    let baseline = BTreeMap::from([(1, r(6, 1)), (2, r(2, 1))]);
    let comparison = paired_skill(&model, &baseline).unwrap();
    eprintln!(
        "mean 2 vs 4, then zero baseline, paired cases {:?}",
        comparison.pairs
    );
    assert_eq!(comparison.skill, Skill::Ratio(r(1, 2)));
    let zero = paired_skill(&model, &BTreeMap::from([(1, r(0, 1)), (2, r(0, 1))])).unwrap();
    assert_eq!(zero.skill, Skill::ZeroBaseline);
    assert_eq!(zero.pairs, [(1, r(1, 1), r(0, 1)), (2, r(3, 1), r(0, 1))]);
}

#[test]
fn grid_admission() {
    admit_form(grid(), &wis()).unwrap();
    for (rows, reason) in [
        (
            vec![(100_000, 2), (500_000, 6), (900_000, 5)],
            ScoreError::InvalidQuantileGrid,
        ),
        (
            vec![(100_000, 2), (100_000, 5), (900_000, 8)],
            ScoreError::InvalidQuantileGrid,
        ),
        (
            vec![(500_000, 5), (100_000, 5), (900_000, 8)],
            ScoreError::InvalidQuantileGrid,
        ),
        (
            vec![(100_000, 2), (900_000, 8)],
            ScoreError::MissingQuantile,
        ),
        (
            vec![(100_000, 2), (500_000, 5)],
            ScoreError::MissingQuantile,
        ),
    ] {
        eprintln!("{rows:?} must yield {reason:?}");
        let grid = ClaimValue::Quantiles(
            rows.into_iter()
                .map(|(a, x)| (level(a), i64::from(x)))
                .collect(),
        );
        assert_eq!(admit_form(F::Quantity(grid), &wis()).unwrap_err(), reason);
    }
}

#[test]
fn crps_on_grid_refused() {
    eprintln!("finite 10/50/90 quantiles cannot supply either PIT or CRPS");
    assert_eq!(grid().admit_pit(), Err(ScoreError::IncompatibleForm));
    assert_eq!(
        admit_form(grid(), &R::Crps).unwrap_err(),
        ScoreError::IncompatibleForm
    );
}

#[test]
fn rule_form_mismatch() {
    eprintln!("reject Brier on ranks, interval on event, and event resolution of a quantity");
    assert_eq!(
        admit_form(grid(), &R::Brier).unwrap_err(),
        ScoreError::IncompatibleForm
    );
    assert_eq!(
        admit_form(
            F::<i64>::Event(p(1)),
            &R::Quantity(Q::Interval(level(800_000)))
        )
        .unwrap_err(),
        ScoreError::IncompatibleForm
    );
    let f = admit_form(grid(), &wis()).unwrap();
    assert_eq!(f.score(O::Event(true)), Err(ScoreError::IncompatibleForm));
}

#[test]
fn pairing_identical_cases() {
    let a = BTreeMap::from([("a", r(1, 1)), ("b", r(99, 1))]);
    let b = BTreeMap::from([("a", r(4, 1)), ("c", r(18, 1))]);
    let result = paired_skill(&a, &b).unwrap();
    eprintln!("two resolved cases per arm, one overlap {result:?}");
    assert_eq!((result.candidate_only, result.baseline_only), (1, 1));
    assert_eq!(result.pairs, [("a", r(1, 1), r(4, 1))]);
    assert_eq!(result.skill, Skill::Ratio(r(3, 4)));
    assert_eq!(
        paired_skill(&a, &BTreeMap::new()).unwrap().skill,
        Skill::NoPairs
    );
}

fn repeated(form: F<i64>, rule: R, outcome: O<i64>) -> Score {
    let compute = || {
        admit_form(form.clone(), &rule)
            .unwrap()
            .score(outcome.clone())
            .unwrap()
    };
    let a = compute();
    let bytes = serde_json::to_string(&a).unwrap();
    assert_eq!(
        bytes,
        serde_json::to_string(&compute()).unwrap(),
        "{rule:?} {outcome:?}"
    );
    eprintln!("{rule:?} {outcome:?} {bytes}");
    a
}

#[test]
fn determinism() {
    for loss in [Q::MedianAbsoluteError, Q::MeanSquaredError] {
        repeated(
            F::Quantity(ClaimValue::Exact(7)),
            R::Quantity(loss),
            O::Quantity(10),
        );
    }
    repeated(
        interval(),
        R::Quantity(Q::Interval(level(800_000))),
        O::Quantity(10),
    );
    repeated(grid(), wis(), O::Quantity(10));
    repeated(ensemble(), R::Crps, O::Quantity(2));
    repeated(F::Event(p(1)), R::Brier, O::Event(false));
    for norm in [RpsNormalization::Sum, RpsNormalization::MeanOverThresholds] {
        repeated(classes(), R::Rps(norm), O::Class(1));
    }
    repeated(classes(), R::Log { floor: p(1) }, O::Class(2));
    // Independent reference values rounded to Q60. Integrate the alternating
    // Maclaurin expansion of exp(-t²/2) through term 299 in 85-digit decimal
    // arithmetic and use decimal exp and ln. Include both sides of switches.
    assert_eq!((NORMAL_ULPS, LOG_ULPS), (16_384, 128));
    for (delta, expected) in [
        (0, 269431964796023230_i128),
        (1, 269431964796483179),
        (500000, 382082257886370555),
        (1000000, 694567596473422984),
        (1999999, 1674953832475423764),
        (2000000, 1674954932938633412),
        (2000001, 1674956033401967555),
        (2500000, 2236458683673725875),
        (3500000, 3384893810393489272),
        (5000000, 5114141342761029526),
        (8000000, 8572905733307386405),
        (8999999, 9725826084992728600),
        (9000000, 9725827237914233207),
        (9000001, 9725828390835737814),
        (10000000, 10878748742521080183),
    ] {
        let law = F::Normal {
            mean: -7,
            sigma: 1_000_000,
        };
        let above = repeated(law.clone(), R::Crps, O::Quantity(-7 + delta));
        let below = repeated(law, R::Crps, O::Quantity(-7 - delta));
        assert_eq!(above, below, "symmetry at displacement {delta}");
        within(&above, expected, 1_000_000, NORMAL_ULPS);
    }
    for (ppm, expected) in [
        (1, 15928199219399950882_i128),
        (2, 15129054929074784904),
        (5000, 6108544030125149606),
        (100000, 2654699869899991814),
        (499999, 799146596170481039),
        (500000, 799144290325165979),
        (700000, 411218213021406129),
        (999999, 1152922081068),
        (1000000, 0),
    ] {
        let s = repeated(
            F::Event(p(1_000_000 - ppm)),
            R::Log { floor: p(1) },
            O::Event(false),
        );
        assert_eq!(s.log_probability, Some(p(ppm)));
        within(&s, expected, 1, LOG_ULPS);
    }
}

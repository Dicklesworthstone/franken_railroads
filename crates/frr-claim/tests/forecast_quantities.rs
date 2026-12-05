//! BD-0022.3 known answers use the same ClaimValue forms that Gauge publishes.
use frr_claim::score::{QuantityForecast, QuantityRule, ScoreError};
use frr_claim::{ClaimValue, CoverageLevel, IntervalKind};
use frr_core::quantity::{QuantityFault, Rational};
use frr_core::time::{Bound, Bounds};

fn level(ppm: u32) -> CoverageLevel {
    CoverageLevel::from_ppm(ppm).unwrap()
}

fn ratio(n: i128, d: u128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn grid(rows: &[(u32, i64)]) -> ClaimValue<i64> {
    ClaimValue::Quantiles(rows.iter().map(|&(p, q)| (level(p), q)).collect())
}

fn wis() -> QuantityRule {
    QuantityRule::WeightedInterval {
        median_weight: ratio(1, 2),
        intervals: vec![(level(800_000), ratio(1, 10))],
        normalization: ratio(2, 3),
    }
}

#[test]
fn central_interval_reports_width_and_direction_of_miss() {
    let coverage = level(800_000);
    let issued = ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(2_i64), Bound::Closed(8)).unwrap(),
        kind: IntervalKind::Predictive(coverage),
    };
    let forecast = QuantityForecast::admit(&issued, &QuantityRule::Interval(coverage)).unwrap();
    for (y, expected, below, above) in [(10, 26, 0, 2), (0, 26, 2, 0), (5, 6, 0, 0), (8, 6, 0, 0)] {
        let result = forecast.score(&y).unwrap();
        assert_eq!(result.loss, ratio(expected, 1));
        let [interval] = result.intervals.as_slice() else {
            panic!("expected one central interval")
        };
        assert_eq!(
            (interval.width, interval.lower_miss, interval.upper_miss),
            (ratio(6, 1), ratio(below, 1), ratio(above, 1))
        );
    }
    assert_eq!(
        QuantityForecast::admit(&issued, &QuantityRule::Interval(level(900_000))).unwrap_err(),
        ScoreError::CoverageMismatch
    );
}

#[test]
fn wis_uses_registered_grid_weights_and_normalization() {
    let grid = grid(&[(100_000, 2), (500_000, 5), (900_000, 8)]);
    let forecast = QuantityForecast::admit(&grid, &wis()).unwrap();
    let result = forecast.score(&10).unwrap();
    assert_eq!(result.loss, ratio(17, 5));
    assert_eq!(result.intervals[0].loss, ratio(26, 1));
    assert_eq!(forecast.score(&10).unwrap(), result);
}

#[test]
fn grid_is_checked_including_levels_outside_the_registered_interval() {
    for (rows, error) in [
        (
            vec![(100_000, 2), (500_000, 6), (900_000, 5)],
            ScoreError::InvalidQuantileGrid,
        ),
        (
            vec![(100_000, 2), (100_000, 3), (900_000, 8)],
            ScoreError::InvalidQuantileGrid,
        ),
        (
            vec![(100_000, 2), (900_000, 8)],
            ScoreError::MissingQuantile,
        ),
        (
            vec![(100_000, 2), (500_000, 5), (900_000, 8), (950_000, 7)],
            ScoreError::InvalidQuantileGrid,
        ),
    ] {
        assert_eq!(
            QuantityForecast::admit(&grid(&rows), &wis()).unwrap_err(),
            error
        );
    }
    let tied = grid(&[(100_000, 2), (500_000, 2), (900_000, 8)]);
    assert!(QuantityForecast::admit(&tied, &wis()).is_ok());
    assert_eq!(
        QuantityForecast::admit(&tied, &QuantityRule::Interval(level(800_001))).unwrap_err(),
        ScoreError::MissingQuantile
    );
    assert_eq!(
        QuantityForecast::admit(&tied, &QuantityRule::MeanSquaredError).unwrap_err(),
        ScoreError::IncompatibleForm
    );
}

#[test]
fn score_plan_cannot_repeat_an_interval_or_use_a_negative_weight() {
    let grid = grid(&[(100_000, 2), (500_000, 5), (900_000, 8)]);
    let mut rule = wis();
    if let QuantityRule::WeightedInterval { intervals, .. } = &mut rule {
        intervals.push(intervals[0]);
    }
    assert_eq!(
        QuantityForecast::admit(&grid, &rule).unwrap_err(),
        ScoreError::DuplicateLevel
    );
    if let QuantityRule::WeightedInterval { intervals, .. } = &mut rule {
        intervals[0].1 = ratio(-1, 1);
    }
    assert_eq!(
        QuantityForecast::admit(&grid, &rule).unwrap_err(),
        ScoreError::InvalidWeights
    );
}

#[test]
fn mean_and_median_points_use_the_registered_loss_and_check_overflow() {
    let issued = ClaimValue::Exact(7_i128);
    for (rule, expected) in [
        (QuantityRule::MedianAbsoluteError, 3),
        (QuantityRule::MeanSquaredError, 9),
    ] {
        let forecast = QuantityForecast::admit(&issued, &rule).unwrap();
        assert_eq!(forecast.score(&10).unwrap().loss, ratio(expected, 1));
    }
    let max = QuantityForecast::admit(
        &ClaimValue::Exact(i128::MAX),
        &QuantityRule::MeanSquaredError,
    )
    .unwrap();
    assert_eq!(
        max.score(&0).unwrap_err(),
        ScoreError::Arithmetic(QuantityFault::Overflow)
    );
}

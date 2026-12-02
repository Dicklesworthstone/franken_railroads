//! Minimal standalone crate for BD-0004 test 3 (`ci_planted_test_failure`).

pub fn add(a: i64, b: i64) -> i64 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn ci_lane_planted_failing_unit_test() {
        assert_eq!(add(2, 2), 5, "planted test failure for BD-0004 test 3");
    }

    #[test]
    fn ci_lane_passing_unit_test() {
        assert_eq!(add(2, 2), 4);
    }
}

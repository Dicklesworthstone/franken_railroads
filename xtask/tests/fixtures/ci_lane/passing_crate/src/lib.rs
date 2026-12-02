//! Minimal standalone crate for BD-0004 test 7 (`ci_clean_commit_green`).

pub fn mul(a: i64, b: i64) -> i64 {
    a * b
}

#[cfg(test)]
mod tests {
    use super::mul;

    #[test]
    fn ci_lane_clean_unit_test() {
        assert_eq!(mul(6, 7), 42);
    }
}

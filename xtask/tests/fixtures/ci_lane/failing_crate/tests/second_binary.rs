//! Second failing test binary for BD-0004 `--no-fail-fast` verification.

#[test]
fn ci_lane_planted_failing_integration_test() {
    assert_eq!(
        ci_lane_failing_fixture::add(3, 4),
        99,
        "planted second-binary test failure for BD-0004"
    );
}

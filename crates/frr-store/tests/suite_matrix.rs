//! Full-matrix execution and driver-generic portability checks for `frr_store::suite::run_all`
//! (BD-0024, BD-0024.3).

use frr_store::memory::{CrashPlan, MemoryStore};
use frr_store::suite::memory::MemoryDriverFactory;
use frr_store::suite::{DriverFactory, SuiteCase, SuitePlan, run_all};

/// Second independent `DriverFactory` type proving `run_all` is genuinely parameterized over
/// any external factory implementation (as `frr-runtime` does in BD-0044/0046/0081).
struct ExternalWrapperFactory;

impl DriverFactory for ExternalWrapperFactory {
    type Driver = MemoryStore;

    fn create(&self, plan: CrashPlan) -> Self::Driver {
        MemoryStore::with_crash_plan(plan)
    }

    fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver {
        driver.reopen()
    }
}

#[test]
fn full_matrix_green_and_deterministic() {
    let seed = 0x2403_cafe;
    let r1 = run_all(&MemoryDriverFactory, &SuitePlan::full(seed));
    let r2 = run_all(&ExternalWrapperFactory, &SuitePlan::full(seed));

    assert!(
        r1.all_passed(),
        "expected every suite run to pass, failures: {:?}",
        r1.failures()
    );
    assert_eq!(
        r1, r2,
        "two independent DriverFactory runs with the same seed must produce identical SuiteReports"
    );

    // Verify all 26 SuiteCase entries (all 19 numbered cases) ran at every applicable crash point.
    let expected_runs: usize = SuiteCase::ALL
        .iter()
        .map(|c| c.applicable_crash_points().len())
        .sum();
    assert_eq!(
        r1.results.len(),
        expected_runs,
        "run_all must execute every case at every applicable crash point"
    );
    assert_eq!(
        r1.backlog_samples.len(),
        12,
        "case 19 must record deterministic backlog samples"
    );
    eprintln!(
        "full_matrix_green_and_deterministic: {}/{} case-cut runs passed identically across two DriverFactory impls",
        r1.passed_count(),
        r1.results.len()
    );
}

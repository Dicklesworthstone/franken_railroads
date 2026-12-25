//! In-memory binding of the public semantic suite.
use super::*;

/// [`DriverFactory`] backed by [`MemoryStore`].
#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryDriverFactory;

impl DriverFactory for MemoryDriverFactory {
    type Driver = MemoryStore;

    fn create(&self, plan: CrashPlan) -> Self::Driver {
        MemoryStore::with_crash_plan(plan)
    }

    fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver {
        driver.reopen()
    }
}

/// Run the entire BD-0024.3 semantic suite on [`MemoryStore`] at every publication cut.
pub fn run_full(seed: u64) -> SuiteReport {
    run_all(&MemoryDriverFactory, &SuitePlan::full(seed))
}

#[cfg(test)]
mod tests;

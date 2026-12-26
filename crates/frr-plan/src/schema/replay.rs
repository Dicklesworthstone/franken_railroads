//! Evaluator boundary. The kernel supplies the implementation to a trusted
//! composition. Neither a solver nor a kernel dependency belongs here.
use super::{OperatingPlan, PlanVersionRef, Tick};
use frr_core::Blake3;
pub use frr_core::{quantity::Determinism, rng::StreamNamespace, time::EventBudget};
use serde::{Deserialize, Serialize};

/// Replay the complete paired comparison or return one refusal. A consumer
/// uses a world digest, a trace digest and the shared determinism class.
///
/// ```compile_fail,E0432
/// use frr_kernel::WorldIdentity;
/// ```
///
/// ```compile_fail,E0432
/// use frr_kernel::TraceDigest;
/// ```
///
/// ```compile_fail,E0432
/// use frr_kernel::DClass;
/// ```
pub trait ReplayOracle {
    fn replay(&self, request: &ReplayRequest) -> Result<ReplayReceipt, ReplayRefusal>;
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayRequest {
    pub world: Blake3,
    pub incumbent: OperatingPlan,
    pub candidates: Vec<OperatingPlan>,
    pub worlds: u32,
    pub crn: StreamNamespace,
    pub horizon: (Tick, Tick),
    pub kpis: Vec<PlanKpi>,
    pub budget: EventBudget,
}

impl ReplayRequest {
    /// Includes order, common random numbers, horizon and the event limit.
    pub fn digest(&self) -> Blake3 {
        Blake3::hash(&serde_json::to_vec(self).expect("replay requests contain only data fields"))
    }

    /// Validate envelope bindings before spending any of the replay budget.
    /// A candidate checked against a different incumbent cannot substitute.
    pub fn validate_bindings(&self) -> Result<(), ReplayRefusal> {
        let expected = self.incumbent.body.world;
        if self.world != expected
            || self
                .candidates
                .iter()
                .any(|plan| plan.body.world != expected)
        {
            return Err(ReplayRefusal::WorldMismatch { expected });
        }
        let incumbent = self.incumbent.body.reference();
        if !self.incumbent.has_passing_check() {
            return Err(ReplayRefusal::Unchecked(incumbent));
        }
        for plan in &self.candidates {
            if plan.body.expected_incumbent != incumbent || !plan.has_passing_check() {
                return Err(ReplayRefusal::Unchecked(plan.body.reference()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PlanKpi {
    TripPlanCompliance,
    ConnectionsMade,
    CarDays,
    TrainStarts,
    CrewStarts,
    LocoDays,
    DeliveredCommitments,
}

pub type CandidateComparison = (PlanVersionRef, Vec<(PlanKpi, PairedEstimate)>, ExecutionGap);

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayReceipt {
    pub request: Blake3,
    pub incumbent: PlanVersionRef,
    pub per_candidate: Vec<CandidateComparison>,
    pub determinism: Determinism,
    pub trace: Blake3,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedEstimate {
    /// Candidate minus incumbent over the same worlds.
    pub mean_milli: i64,
    pub ci: IntervalMilli,
    pub worlds: u32,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntervalMilli {
    pub lo: i64,
    pub hi: i64,
    pub level_milli: u16,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ReplayRefusal {
    BudgetExhausted { completed_worlds: u32 },
    Unchecked(PlanVersionRef),
    WorldMismatch { expected: Blake3 },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionGap {
    pub worlds: u32,
    pub connection_rate_planned_milli: u16,
    pub connection_rate_realized_milli: u16,
    pub trip_plan_compliance_milli: u16,
    pub on_time_starts_milli: u16,
    pub ci: IntervalMilli,
}

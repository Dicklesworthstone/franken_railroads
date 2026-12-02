//! Resumable execution of committed events for trusted simulation adapters.

use crate::frontier::Frontier;
use crate::scheduler::{EventView, Payload, Scheduler, Transaction};
use crate::{EventKey, KernelFault};
use frr_core::time::{EventBudget, Tick};

pub(crate) const POLL_INTERVAL: u16 = 4096;
/// Declaration index of EventKind::Decision (§15.5).
const DECISION_KIND: u8 = 6;

/// Both tick limits are inclusive. A limit between two events never advances
/// the clock to a fabricated event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StopRule {
    pub until: Option<Tick>,
    pub on_decision: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    DecisionPoint,
    StopRule,
    Budget,
    Cancelled,
    /// Queue exhausted. The world adapter decides whether this ends a scenario.
    Quiescent,
}

/// Private scheduling boundary. Its frontier can be passed to enqueue after a
/// decision. The boundary and event keys belong on the evaluator side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boundary {
    pub frontier: Frontier,
    pub reason: StopReason,
    /// Newly committed decision requested by on_decision, even when a cancel
    /// poll also fires on this event. The adapter can service both signals.
    pub decision: Option<EventKey>,
}

impl<P: Payload> Scheduler<P> {
    /// Dispatch complete transactions up to the first applicable boundary.
    /// A cancel poll occurs after every 4096th commit in the world's history,
    /// including commits separated by a pause or checkpoint. Cancellation wins
    /// a tie with a decision, which is reported independently on the boundary.
    pub fn run_until(
        &mut self,
        stop: StopRule,
        budget: EventBudget,
        mut cancel: impl FnMut() -> bool,
        mut prepare: impl FnMut(&EventView<'_, P>, &mut Transaction<P>) -> Result<(), KernelFault>,
        mut validate: impl FnMut(&EventView<'_, P>, &Transaction<P>) -> Result<(), KernelFault>,
    ) -> Result<Boundary, KernelFault> {
        let mut remaining = budget.max_events;
        let mut stopped_decision = None;
        let reason = loop {
            let Some((key, payload)) = self.next() else {
                break StopReason::Quiescent;
            };
            if remaining == 0 || budget.max_tick.is_some_and(|limit| key.t > limit) {
                break StopReason::Budget;
            }
            if stop.until.is_some_and(|limit| key.t > limit) {
                break StopReason::StopRule;
            }
            let decision = stop.on_decision && payload.kind() == DECISION_KIND;
            self.dispatch(&mut prepare, &mut validate)?;
            remaining -= 1;
            if decision {
                stopped_decision = Some(key);
            }
            if self.poll_offset == 0 && cancel() {
                break StopReason::Cancelled;
            }
            if decision {
                break StopReason::DecisionPoint;
            }
        };
        Ok(Boundary {
            frontier: self.frontier(),
            reason,
            decision: stopped_decision,
        })
    }
}

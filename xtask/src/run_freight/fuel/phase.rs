//! Preserve one inventory across the empty/loaded car-roster boundary.
//!
//! The kernel handoff carries quantities and fractional consumption. The
//! observer retains original opening lots and joins actual journals, so the
//! ledger never treats the closing empty stock as a new purchase or new basis.
use super::*;
use frr_kernel::movement::fuel::FuelContinuation;

#[derive(Clone)]
pub(in crate::run_freight) struct Continuation {
    pub(in crate::run_freight) original: FuelPlan,
    pub(in crate::run_freight) through: Tick,
    pub(in crate::run_freight) seed: Result<FuelContinuation, String>,
}

impl Continuation {
    pub(in crate::run_freight) fn probe(
        original: FuelPlan,
        through: Tick,
        replay: &mut MovementReplay,
    ) -> Self {
        let seed = replay
            .run_until_with_context(through, u64::MAX)
            .map_err(|error| format!("empty resource execution: {error}"))
            .and_then(|_| {
                replay
                    .fuel_continuation(through)
                    .map_err(|error| format!("empty fuel handoff: {error}"))
            });
        Self {
            original,
            through,
            seed,
        }
    }

    pub(in crate::run_freight) fn check_handoff(&self, until: Tick) -> Result<(), String> {
        if until >= self.through {
            self.seed.as_ref().map(|_| ()).map_err(Clone::clone)?;
        }
        Ok(())
    }

    pub(in crate::run_freight) fn observe_empty(&self, mut view: View, until: Tick) -> View {
        // Pricing must recognize only observed receipts, while still accepting
        // price terms for authored receipts that belong to the later phase.
        view.plan = self.original.clone();
        view.pending |= until < self.through
            || self.original.supplies.iter().any(|row| row.at > until)
            || self.original.refuels.iter().any(|row| row.at > until);
        view.report["pending"] = json!(view.pending);
        view.report["movement_scope"] = json!("physical_empty_supply");
        view.report["unmodeled_activity"] = json!(["idling", "yard_work"]);
        view.report["handoff_ms"] = json!(self.through);
        view
    }
}

/// Select one actual stock state and value the two committed journals once.
/// Before handoff, the loaded replay's private future seed is never visible.
pub(in crate::run_freight) fn combine(
    empty: Option<&View>,
    loaded: Option<&View>,
    prior: Option<&Continuation>,
    until: Tick,
) -> Result<Option<View>, String> {
    let Some(prior) = prior else {
        if empty.is_some() {
            return Err("empty fuel observation has no inventory handoff".into());
        }
        return Ok(loaded.cloned());
    };
    let empty = empty.ok_or("empty fuel handoff has no actual prefix")?;
    if until < prior.through {
        if loaded.is_some() {
            return Err("loaded fuel seed was exposed before its actual empty handoff".into());
        }
        return Ok(Some(empty.clone()));
    }
    prior.check_handoff(until)?;
    let loaded = loaded.ok_or("loaded fuel execution omitted its actual empty inventory")?;
    if empty.carriers != loaded.carriers
        || empty
            .events
            .iter()
            .any(|row| row.committed_by.t > prior.through)
        || loaded
            .events
            .iter()
            .any(|row| row.committed_by.t <= prior.through)
    {
        return Err("fuel journals do not form one carrier's ordered phase continuation".into());
    }
    let mut events = empty.events.clone();
    events.extend_from_slice(&loaded.events);
    let mut view = render(
        prior.original.clone(),
        events,
        loaded.state.clone(),
        loaded.carriers.clone(),
        loaded.pending,
        until,
    )?;
    view.report["movement_scope"] = json!("empty_supply_incoming_onward_and_positioning");
    view.report["unmodeled_activity"] = json!(["idling", "yard_work"]);
    view.report["handoff_ms"] = json!(prior.through);
    Ok(Some(view))
}

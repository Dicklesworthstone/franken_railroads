//! Actual mobile-resource execution before the loaded freight phase.
//! Car rosters remain phase-specific because loading changes their mass.
use super::*;
use frr_kernel::movement::{MovementReplay, MovementScript, ReplayGuards, ReplayOptions};

pub(super) struct EmptyPhase {
    pub(super) script: MovementScript,
    pub(super) options: ReplayOptions,
    pub(super) guards: ReplayGuards,
    pub(super) completed: Option<Tick>,
    pub(super) loaded_power: Option<Value>,
    pub(super) power_prior: Option<power::Continuation>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    movement: Vec<u8>,
    digest: Digest,
}

pub(super) struct View {
    pub(super) saved: Saved,
    pub(super) report: Value,
    pub(super) pending: usize,
}

impl EmptyPhase {
    pub(super) fn replay(&self) -> Result<MovementReplay, String> {
        MovementReplay::with_guards(
            self.script.clone(),
            self.options.clone(),
            self.guards.clone(),
        )
        .map_err(|e| format!("empty resource admission: {e}"))
    }

    pub(super) fn advance(&self, until: Tick) -> Result<View, String> {
        let mut movement = self.replay()?;
        movement
            .run_until(until, u64::MAX)
            .map_err(|e| format!("empty resource execution: {e}"))?;
        let observed = movement.report();
        let checkpoint = movement.checkpoint();
        let mut report = json!({
            "scope": "physical_empty_movements_before_loaded_service",
            "source": movement.script_digest(),
            "as_of_ms": until,
            "movement_trace": observed.trace,
            "pending_movement_events": observed.pending,
            "completed": self.completed.is_none_or(|at| at <= until),
        });
        if let Some(at) = self.completed.filter(|at| *at <= until) {
            report["completed_ms"] = json!(at);
        }
        if let Some(plan) = &self.guards.power {
            report["power"] = power::report(&movement, plan, until)?;
        }
        Ok(View {
            saved: Saved {
                movement: checkpoint.bytes().to_vec(),
                digest: checkpoint.digest(),
            },
            report,
            pending: observed.pending,
        })
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if &self.advance(until)?.saved != saved {
            return Err("empty resource checkpoint is not the committed prefix at its horizon".into());
        }
        Ok(())
    }
}

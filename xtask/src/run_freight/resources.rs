//! Actual mobile-resource execution before the loaded freight phase.
//! Car rosters remain phase-specific because loading changes their mass.
use super::*;
use frr_kernel::movement::{
    CrewCoverage, CrewDutyJournal, CrewDutyProgram, MovementReplay, MovementScript, ReplayGuards,
    ReplayOptions, TrainCrewAssignment,
};

pub(super) struct EmptyPhase {
    pub(super) script: MovementScript,
    pub(super) options: ReplayOptions,
    pub(super) guards: ReplayGuards,
    pub(super) completed: Option<Tick>,
    pub(super) requested: BTreeMap<EntityKey, Tick>,
    pub(super) holds: BTreeMap<EntityKey, Vec<onward::DepartureHold>>,
    pub(super) crew_program: CrewDutyProgram,
    pub(super) named_crews: Option<Vec<TrainCrewAssignment>>,
    pub(super) loaded_crew: Option<Value>,
    pub(super) crew_released_at: Option<Tick>,
    pub(super) loaded_power: Option<Value>,
    pub(super) power_prior: Option<power::Continuation>,
    pub(super) fuel_prior: Option<fuel::Continuation>,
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
    pub(super) crew_duties: Option<Vec<CrewDutyJournal>>,
    pub(super) crew_coverage: Vec<CrewCoverage>,
    pub(super) fuel: Option<fuel::View>,
}

impl EmptyPhase {
    pub(super) fn replay(&self) -> Result<MovementReplay, String> {
        let replay = if self.guards.crews.is_some() {
            MovementReplay::with_crew_program(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
                self.crew_program.clone(),
                self.named_crews.clone(),
            )
        } else {
            MovementReplay::with_guards(
                self.script.clone(),
                self.options.clone(),
                self.guards.clone(),
            )
        };
        replay.map_err(|e| format!("empty resource admission: {e}"))
    }

    pub(super) fn advance(&self, until: Tick) -> Result<View, String> {
        let mut movement = self.replay()?;
        movement
            .run_until_with_context(until, u64::MAX)
            .map_err(|e| format!("empty resource execution: {e}"))?;
        if let Some(prior) = &self.fuel_prior {
            prior.check_handoff(until)?;
        }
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
        if let Some(plan) = &self.guards.crews {
            let mut crews = crews::report(&movement, plan, &self.requested, until)?;
            if let Some(coverage) = crews["coverage"].as_array_mut() {
                for row in coverage {
                    if row["first_step"].as_u64().is_some_and(|step| step > 0) {
                        continue;
                    }
                    let Some((_, holds)) = self.holds.iter().find(|(train, _)| {
                        row["train"].as_str() == Some(train.serial().to_string().as_str())
                    }) else {
                        continue;
                    };
                    let (mut power, mut traffic, mut crew) = (0_i128, 0_i128, 0_i128);
                    for hold in holds {
                        let elapsed = (i128::from(until.min(hold.to).get())
                            - i128::from(hold.from.get()))
                        .max(0);
                        match hold.cause {
                            onward::HoldCause::Power => power += elapsed,
                            onward::HoldCause::Traffic => traffic += elapsed,
                            onward::HoldCause::Crew => crew += elapsed,
                        }
                    }
                    row["power_wait_ms"] = json!(power.to_string());
                    row["traffic_wait_ms"] = json!(traffic.to_string());
                    row["crew_wait_ms"] = json!(crew.to_string());
                }
            }
            report["crews"] = crews;
        }
        if let Some(plan) = &self.guards.power {
            report["power"] = power::report(&movement, plan, until)?;
        }
        let fuel = self
            .guards
            .fuel
            .as_ref()
            .map(|plan| {
                let view = fuel::observe(
                    &movement,
                    plan,
                    self.guards
                        .power
                        .as_ref()
                        .ok_or("empty fuel has no named power")?,
                    until,
                )?;
                Ok::<_, String>(
                    self.fuel_prior
                        .as_ref()
                        .ok_or("empty fuel has no inventory handoff")?
                        .observe_empty(view, until),
                )
            })
            .transpose()?;
        if let Some(view) = &fuel {
            report["fuel"] = view.report.clone();
        }
        Ok(View {
            saved: Saved {
                movement: checkpoint.bytes().to_vec(),
                digest: checkpoint.digest(),
            },
            report,
            pending: observed.pending,
            crew_duties: movement
                .crew_duty_journals()
                .map_err(|e| format!("empty crew journals: {e}"))?,
            crew_coverage: movement.crew_coverage().to_vec(),
            fuel,
        })
    }

    pub(super) fn verify_saved(&self, saved: &Saved, until: Tick) -> Result<(), String> {
        if &self.advance(until)?.saved != saved {
            return Err(
                "empty resource checkpoint is not the committed prefix at its horizon".into(),
            );
        }
        Ok(())
    }
}

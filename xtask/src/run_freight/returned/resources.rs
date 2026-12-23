//! Guard the returned train from the last actual guarded movement prefix.
//! The dated plan owns a space, not a new locomotive, crew or tank.
use super::dispatch::{NOTCH, Route};
use super::*;
use frr_kernel::movement::{CrewDutyProgram, ReplayGuards, fuel::FuelNotch};

impl Context<'_> {
    pub(super) fn execute(
        &self,
        route: &Route,
        mut prefix: MovementReplay,
        until: Tick,
        view: &mut View,
    ) -> Result<MovementReplay, String> {
        let source = &self.onward.guards;
        let physical = self.physical;
        let program = self.program;
        let original = physical.power.as_ref().ok_or("missing return fleet")?;
        let earlier = source.power.as_ref().ok_or("unguarded first-cycle power")?;
        let prior = match &physical.power_prior {
            Some(empty) => empty.advance(earlier, &prefix)?,
            None => power::Continuation::from_replay(original, earlier, &prefix, &physical.yards)?,
        };
        let mut card = original.clone();
        card["duties"] = json!([{"train":program.train, "locomotives":1, "powered":1,
            "turnaround_ms":program.turnaround_ms}]);
        card["assignments"] = json!([{"train":program.train,
            "units":[{"locomotive":program.power_unit,"powered":true}]}]);
        let complements = BTreeMap::from([(route.train, (1, 1))]);
        let departures = route
            .options
            .departures
            .as_deref()
            .ok_or("return missing consist")?;
        let power = power::bind_with_prior(
            &card,
            &route.script,
            departures,
            &complements,
            &physical.yards,
            self.input,
            Some(&prior),
        )?;
        let equipment = physical
            .equipment
            .as_ref()
            .map(|card| {
                equipment::bind(
                    card,
                    &route.script,
                    departures,
                    &complements,
                    Some(&power),
                    self.input,
                )
            })
            .transpose()?;

        let previous = source
            .crews
            .as_ref()
            .ok_or("return requires executed crew duties")?;
        let mut board = crews::phase::continue_after(
            physical.crew.as_ref().ok_or("missing return crew roster")?,
            previous,
            &prefix,
        )?;
        board.card["calls"] = json!([{"train":program.train,"terms":program.crew_terms}]);
        // Prior reliefs and transfers have already entered the duty histories.
        board.card["reliefs"] = json!([]);
        board.card["relief_candidates"] = json!([]);
        board.card["wait_for_crew"] = Value::Null;
        let requested = BTreeMap::from([(route.train, route.requested)]);
        let regime = previous
            .regimes
            .first()
            .ok_or("missing original duty regime")?
            .scenario;
        let crew = crews::bind_with_reliefs(
            &board.card,
            &route.script,
            &physical.yards,
            &requested,
            regime,
        )?;
        let after = board
            .released_at
            .map_or(program.decision_ms, |t| t.max(program.decision_ms));
        crews::phase::validate_continuation(&crew.plan, after)?;
        if crew
            .plan
            .calls
            .iter()
            .any(|call| call.job.call_at <= route.options.switches[0].at)
        {
            return Err("return crew call must follow boarding and pickup".into());
        }

        let previous_fuel = source
            .fuel
            .as_ref()
            .ok_or("return requires actual fuel inventory")?;
        let opening = self
            .resolved
            .empty_resources
            .as_ref()
            .and_then(|e| e.fuel_prior.as_ref())
            .map_or(previous_fuel, |p| &p.original);
        let prior_fuel =
            fuel::Continuation::probe(opening.clone(), program.decision_ms, &mut prefix);
        prior_fuel.check_handoff(until)?;
        let mut plan = previous_fuel.clone();
        plan.supplies.retain(|row| row.at > prior_fuel.through);
        plan.refuels.retain(|row| row.at > prior_fuel.through);
        plan.meter_at.retain(|at| *at > prior_fuel.through);
        plan.notches = vec![FuelNotch {
            train: route.train,
            notch: NOTCH,
        }];
        plan.continuation = Some(prior_fuel.seed.as_ref().map_err(Clone::clone)?.clone());
        let guards = ReplayGuards {
            equipment,
            crews: Some(crew.plan.clone()),
            power: Some(power.clone()),
            fuel: Some(plan.clone()),
        };
        let mut movement = MovementReplay::with_crew_program(
            route.script.clone(),
            route.options.clone(),
            guards.clone(),
            CrewDutyProgram {
                reliefs: crew.reliefs,
                transports: crew.transports,
                release_transports: crew.release_transports,
            },
            crew.assignments,
        )
        .map_err(|e| format!("return movement admission: {e}"))?;
        movement
            .run_until_with_context(until, u64::MAX)
            .map_err(|e| format!("return physical execution: {e}"))?;
        view.saved.movement = Some(movement.checkpoint().digest());
        view.report["power"] = power::report_with_prior(&movement, &power, until, Some(&prior))?;
        view.report["crews"] = crews::report(&movement, &crew.plan, &requested, until)?;
        if let Some(equipment) = &guards.equipment {
            view.report["equipment_checks"] = equipment::report(&movement, equipment, until);
        }
        view.duties = movement
            .crew_duty_journals()
            .map_err(|e| format!("return duty journals: {e}"))?
            .ok_or("return lost duty journals")?;
        view.coverage = movement.crew_coverage().to_vec();
        let fuel = fuel::observe(&movement, &plan, &power, until)?;
        view.fuel = Some((prior_fuel, fuel));
        Ok(movement)
    }
}

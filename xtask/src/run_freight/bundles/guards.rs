//! The purchased slot has to pass the normal power, crew and fuel checks.
//! Each service has dedicated names checked globally by World::validate.
//! No new board or tank can substitute for a held one.
use super::*;
use frr_kernel::movement::{
    CrewDutyProgram, MovementError, MovementScript, ReplayGuards, ReplayOptions, fuel::FuelError,
};
use frr_plan::power::PowerFault;

impl Day<'_> {
    fn crew_card(&self, duty: &Duty, depart: Tick) -> Value {
        let employee = |id, rank, role: &str| {
            let valid = json!({"start": -86400000, "end":86400000});
            let mut row = json!({
                "employee":id,"terminal":duty.yard,"board_rank":rank,
                "certificates":[{"role":role,"jurisdiction":1,"valid":valid}],
                "territories":[{"territory":7,"valid":valid}],
                "rest_windows":[valid],
                "history":{"basis":"declared_rested","from_ms":-86400000,
                    "through_ms":-86400000,"records":[]},
            });
            if role == "engineer"
                && matches!(
                    (duty.service.as_str(), self.case.denial),
                    (EARLY, Denial::EarlyCrew) | (LATE, Denial::LateCrew)
                )
            {
                row["mark_off"] = json!([{"start":depart.get()-500000,"end":depart.get()+1000}]);
            }
            row
        };
        json!({"version":1,"territory":7,"jurisdiction":1,
            "roster":{"regimes":[self.world.crew_regime],"employees":[
                employee(duty.engineer,0,"engineer"),employee(duty.conductor,1,"conductor")]},
            "calls":[{"train":duty.train,"terms":self.world.crew_terms}],
            "execute_duties":true})
    }

    pub(super) fn drive(
        &mut self,
        duty: &Duty,
        orders: &[u64],
        script: MovementScript,
        options: ReplayOptions,
        evidence: &mut Value,
    ) -> Result<Option<MovementReplay>, String> {
        let service = duty.service.as_str();
        let train = physical::key(2, duty.train)?;
        let locomotive = physical::key(7, duty.locomotive)?;
        let [run] = script.runs.as_slice() else {
            return Err("a dated duty must have exactly one run".into());
        };
        let depart = run.steps.first().ok_or("empty duty route")?.enter;
        let requested = BTreeMap::from([(train, depart)]);
        let yards = &self.calendar.yards;
        let manifest = options.departures.as_deref().ok_or("missing consist")?;
        let [consist] = manifest else {
            return Err("a dated duty must have exactly one consist".into());
        };
        if run.train != train || consist.train != train {
            return Err("run or consist belongs to a different duty".into());
        }
        let power_card = json!({"units":[{"id":duty.locomotive,"carrier":self.world.physical_owner,
                "yard":duty.yard,"available_ms":self.world.prepare_ms,"serviceable":true,
                "mass_kg":consist.locomotive_mass.get(),"length_mm":consist.locomotive_length.get()}],
            "duties":[{"train":duty.train,"locomotives":1,"powered":1,"turnaround_ms":0}],
            "assignments":[{"train":duty.train,"units":[{"locomotive":duty.locomotive,"powered":true}]}]});
        let mut fleet = power::bind(
            &power_card,
            &script,
            manifest,
            &BTreeMap::from([(train, (1, 1))]),
            yards,
            self.input,
        )?;
        let crew = crews::bind_with_reliefs(
            &self.crew_card(duty, depart),
            &script,
            yards,
            &requested,
            self.input,
        )?;
        let [call] = crew.plan.calls.as_slice() else {
            return Err("one named crew call required".into());
        };
        let called = call.job.call_at;
        let fuel_card = json!({"rates":self.world.fuel_rates,"tanks":[{
            "locomotive":duty.locomotive,"capacity_ml":1000000,"opening_ml":duty.tank_ml
        }],"pads":[]});
        let mut tank = fuel::bind_replay_fuel(
            &serde_json::to_vec(&fuel_card).map_err(|e| e.to_string())?,
            &script,
            yards,
            &fleet,
            BTreeMap::from([(train, NOTCH)]),
        )?;
        // Disturb the accepted resource, not the order book. The same kernel
        // must detect the shortfall, with the actual train and unit identity.
        let lost_power = matches!(
            (service, self.case.denial),
            (FEEDER, Denial::FeederPower)
                | (EARLY, Denial::EarlyPower)
                | (RETURN, Denial::ReturnPower)
        );
        if lost_power {
            let unit = fleet
                .fleet
                .iter_mut()
                .find(|u| u.locomotive == locomotive)
                .ok_or("no matching locomotive to withdraw")?;
            unit.serviceable = false;
        }
        if service == LATE && self.case.denial == Denial::LateFuel {
            let target = tank
                .tanks
                .iter_mut()
                .find(|t| t.locomotive == locomotive)
                .ok_or("no matching tank to isolate")?;
            target.opening_ml = 0;
            evidence["tank_isolation"] =
                json!({"unavailable_ml":duty.tank_ml,"at_ms":depart.get()-1});
        }
        let guards = ReplayGuards {
            equipment: None,
            power: Some(fleet.clone()),
            crews: Some(crew.plan.clone()),
            fuel: Some(tank.clone()),
        };
        let program = CrewDutyProgram {
            reliefs: crew.reliefs,
            transports: crew.transports,
            release_transports: crew.release_transports,
        };
        let mut actual = match MovementReplay::with_crew_program(
            script,
            options,
            guards,
            program,
            crew.assignments,
        ) {
            Ok(replay) => replay,
            Err(MovementError::PowerProposal(PowerFault::Unserviceable {
                train: t,
                locomotive: l,
            })) if t == train && l == locomotive => {
                self.refuse(
                    service,
                    "unserviceable_locomotive",
                    json!({"train":t,"locomotive":l,"at_ms":depart.get()-500000}),
                );
                return Ok(None);
            }
            Err(MovementError::CrewHold {
                train: t,
                candidates,
            }) if t == train => {
                self.refuse(
                    service,
                    "crew_hold",
                    json!({"train":t,"candidates":format!("{candidates:?}"),"at_ms":called}),
                );
                return Ok(None);
            }
            Err(error) => return Err(format!("{service} guard admission: {error:?}")),
        };
        let failure = match actual.run_until_with_context(self.world.horizon_ms, u64::MAX) {
            Ok(report) if report.pending == 0 => None,
            Ok(_) => return Err(format!("{service} exceeded the common day")),
            Err(fault) => match fault.cause.as_ref() {
                MovementError::Fuel(FuelError::TankShortage {
                    locomotive: l,
                    train: t,
                    unit,
                    available_ml,
                    required_ml,
                }) if *t == train && *l == locomotive => Some(json!({"event":fault.event,
                        "train":t,"locomotive":l,"unit":unit.get(),"available_ml":available_ml,
                        "required_ml":required_ml.to_string()})),
                _ => return Err(format!("{service} movement: {fault:?}")),
            },
        };
        let until = actual.report().frontier.ok_or("no physical events")?.t;
        let coverage = crews::report(&actual, &crew.plan, &requested, until)?;
        let crew_journal = actual
            .crew_duty_journals()
            .map_err(|e| e.to_string())?
            .ok_or("duty journal absent")?;
        if crew_journal.len() != 2
            || (failure.is_none() && crew_journal.iter().any(|j| j.released_by.is_none()))
        {
            return Err(format!("{service} did not retain both crew duties"));
        }
        self.ledger.work(
            service,
            "crew_call",
            called,
            orders,
            1,
            json!(
                crew_journal
                    .iter()
                    .map(|j| j.reported_by)
                    .collect::<Vec<_>>()
            ),
        )?;
        evidence["crews"] = coverage;
        evidence["power"] = power::report(&actual, &fleet, until)?;
        let mut observed = fuel::observe(&actual, &tank, &fleet, until)?;
        // The shared freight renderer normally describes a composed train
        // program. Here each journal belongs to this one dated service.
        observed.report["movement_scope"] = json!(service);
        observed.report["unmodeled_activity"] = json!(["idling", "yard_work"]);
        let consumed = observed.report["consumed_ml"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or("fuel quantity is missing")?;
        if consumed > 0 {
            let incurred = observed
                .events
                .last()
                .ok_or("fuel charge lacks an event")?
                .committed_by;
            self.ledger.work(
                service,
                "fuel_ml",
                incurred.t,
                orders,
                consumed,
                json!(observed.events),
            )?;
        }
        evidence["fuel"] = observed.report;
        evidence["physical_trace"] = json!(actual.report().trace);
        evidence["movement_checkpoint"] = json!(actual.checkpoint().digest());
        if let Some(detail) = failure {
            self.refuse(service, "tank_shortage", detail);
        }
        Ok(Some(actual))
    }
}

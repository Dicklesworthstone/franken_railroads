//! Dispatch one local load using the retained roster and the same physical
//! topology, train performance, protected tracks and operating rights.
use super::*;
use crate::run_physical::source;
use frr_gen::{
    movement::{
        corridor::Passage,
        freight::{FreightTrain, schedule_freight_route},
    },
    performance::{Makeup, RailCondition, ShortlinePerformance, VehicleClass},
};
use frr_kernel::{
    entity::{CarLocation, EntityRoster, SwitchWork},
    movement::{
        DepartureConsist, MovementScript, ReplayOptions, RunStep, ScheduledSwitch, TrainRun,
    },
    unloading::{UnloadingJob, UnloadingSite},
};

pub(super) const NOTCH: u8 = 8;

pub(super) struct Route {
    pub(super) script: MovementScript,
    pub(super) options: ReplayOptions,
    pub(super) train: EntityKey,
    pub(super) requested: Tick,
    pub(super) site: UnloadingSite,
    pub(super) job: UnloadingJob,
}

impl Context<'_> {
    pub(super) fn dispatch(
        &self,
        booking: &Booking,
        mut roster: EntityRoster,
        close: EventKey,
    ) -> Result<Route, String> {
        let prior = &self.onward.script;
        let program = self.program;
        let train = physical::key(2, program.train)?;
        let car = booking.job.car;
        let carrier = booking.job.custodian;
        let movement = &booking.movement;
        let physical = *roster
            .car(car)
            .ok_or("return roster lost the reported car")?;
        if roster.location(car) != Some(CarLocation::External(carrier))
            || physical.load != booking.job.payload
            || movement.board.cutoff(movement.block) != Some(close.t)
            || close <= booking.job.decision
        {
            return Err("return pickup lost its custody, payload or boarding close".into());
        }
        let anchor = |yard| {
            self.physical
                .yards
                .iter()
                .find(|r| r.yard == yard)
                .map(|r| r.anchor)
                .ok_or("return service has no yard anchor")
        };
        let from = anchor(movement.from)?;
        let to = anchor(movement.to)?;
        let requested = movement.board.departure();
        let pickup = close
            .t
            .checked_add(DurationMs::new(1))
            .map_err(|e| e.to_string())?;
        if pickup >= requested {
            return Err("return train has no time to pick up after close".into());
        }
        roster
            .begin_formation(train, carrier)
            .map_err(|e| format!("return formation: {e}"))?;
        let unit = physical::key(7, program.power_unit)?;
        let locomotive = self
            .onward
            .guards
            .power
            .as_ref()
            .and_then(|p| p.fleet.iter().find(|u| u.locomotive == unit))
            .ok_or("return requires a known locomotive")?;
        let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
        let car_mass = physical.gross_mass().map_err(|e| e.to_string())?;
        let route = schedule_freight_route(
            &self.physical.source.topology,
            &model,
            from,
            to,
            FreightTrain {
                makeup: Makeup {
                    locomotives: 1,
                    powered_locomotives: 1,
                    loaded_cars: 1,
                    empty_cars: 0,
                },
                length: physical
                    .length
                    .checked_add(locomotive.length)
                    .map_err(|e| e.to_string())?,
                ready: requested,
                speed_limit_mm_s: 16_000,
                notch: NOTCH,
                rail: RailCondition::Dry,
                ruling_grade_ppm: 0,
            },
        )
        .map_err(|e| format!("return physical route: {e}"))?;
        if locomotive.mass != model.vehicle_mass_kg(VehicleClass::Locomotive)
            || car_mass
                .checked_add(locomotive.mass)
                .map_err(|e| e.to_string())?
                != route.setup.gross_mass
        {
            return Err("return gross mass differs from the pinned freight classes".into());
        }
        let resources = &prior.resources;
        let spans = resources
            .iter()
            .map(|r| (r.unit, r.span))
            .collect::<BTreeMap<_, _>>();
        let units = resources
            .iter()
            .map(|r| (r.span.link().link, r.unit))
            .collect::<BTreeMap<_, _>>();
        let possessions = &self.onward.options.possessions;
        let mut calendar = maintenance::calendar(resources, possessions)?;
        for run in &prior.runs {
            let passages = run
                .steps
                .iter()
                .map(|s| {
                    Ok(Passage {
                        span: *spans
                            .get(&s.unit)
                            .ok_or("earlier train has no physical resource")?,
                        from: s.from,
                        to: s.to,
                        enter: s.enter,
                        exit: s.exit,
                        clear: s.clear,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            calendar
                .reserve(&passages)
                .map_err(|e| format!("prior freight occupation: {e}"))?;
        }
        let operation = source::Operation::for_carrier(carrier, None)?;
        let (admitted, _) = onward::admit_departure(
            &mut calendar,
            None,
            None,
            train,
            operation.operating_carrier(),
            &route.passages,
            requested,
        )?;
        let mut runs = vec![TrainRun {
            train,
            railroad: carrier,
            steps: admitted
                .passages
                .iter()
                .map(|p| {
                    Ok(RunStep {
                        unit: *units
                            .get(&p.span.link().link)
                            .ok_or("return passage lacks track")?,
                        from: p.from,
                        to: p.to,
                        enter: p.enter,
                        exit: p.exit,
                        clear: p.clear,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
        }];
        let rights = source::declared_plan(
            &self.physical.source.topology,
            prior.epoch,
            resources,
            &mut runs,
            &[(train, operation)],
        )?;
        let last = runs[0].steps.last().ok_or("empty return route")?;
        let work = &program.unloading;
        let setout = last
            .clear
            .checked_add(DurationMs::new(work.setout_ms))
            .map_err(|e| e.to_string())?;
        let script = MovementScript {
            input: digest((
                prior.input,
                booking.job.assignment,
                close,
                route.input,
                admitted.input,
            ))?,
            epoch: prior.epoch,
            resources: resources.clone(),
            roster,
            runs,
        };
        let change = |at, set_out, pick_up| ScheduledSwitch {
            at,
            work: SwitchWork {
                train,
                after: None,
                set_out,
                pick_up,
                custodian: carrier,
            },
        };
        let options = ReplayOptions {
            switches: vec![
                change(pickup, vec![], vec![car]),
                change(setout, vec![car], vec![]),
            ],
            // Occupations already active are held in the shared calendar.
            // The original guarded stage executes those grants and releases.
            possessions: possessions
                .iter()
                .filter(|p| p.grant_at > program.decision_ms)
                .cloned()
                .collect(),
            departures: Some(vec![DepartureConsist {
                train,
                cars: vec![car],
                car_mass,
                car_length: physical.length,
                locomotive_mass: locomotive.mass,
                locomotive_length: locomotive.length,
                speed_mm_per_s: route.setup.train.speed_mm_per_s,
            }]),
            operating_plan: Some(rights),
            ..ReplayOptions::default()
        };
        Ok(Route {
            script,
            options,
            train,
            requested,
            site: UnloadingSite {
                site: work.site,
                anchor: to,
                spots: 1,
            },
            job: UnloadingJob {
                car,
                train,
                site: work.site,
                spot_duration: DurationMs::new(work.spot_ms),
                unload_duration: DurationMs::new(work.unload_ms),
                report_delay: DurationMs::new(work.report_lag_ms),
            },
        })
    }
}

impl Route {
    /// Seed customer work only from an executed switch. The caller checks
    /// every visible start against the guarded arrival and setout below.
    pub(super) fn destination(
        &self,
        actual: &MovementReplay,
        until: Tick,
    ) -> Result<UnloadingReplay, String> {
        let mut route = MovementReplay::with_options(self.script.clone(), self.options.clone())
            .map_err(|e| format!("return destination inputs: {e}"))?;
        route
            .run(u64::MAX)
            .map_err(|e| format!("return destination movement: {e}"))?;
        let mut facility = UnloadingReplay::new(&route, vec![self.site], vec![self.job])
            .map_err(|e| format!("return destination work: {e}"))?;
        facility
            .run_until(until, u64::MAX)
            .map_err(|e| format!("return unloading: {e}"))?;
        for start in facility.starts() {
            if !actual.arrivals().any(|a| a == start.arrival)
                || !actual.committed_switches().any(|s| {
                    s.committed_by == start.set_out
                        && s.at == self.site.anchor
                        && s.work.train == self.train
                        && s.work.set_out == [self.job.car]
                        && s.work.custodian == start.custodian
                })
            {
                return Err("return unloading lacks the committed delivery and setout".into());
            }
        }
        Ok(facility)
    }
}

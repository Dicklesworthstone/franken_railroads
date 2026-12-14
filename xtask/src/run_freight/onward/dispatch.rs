//! Persistent track, locomotive and named-crew reservations across transfer stages.
use super::*;
use frr_kernel::terminal::TerminalReplay;

pub(super) struct Builder<'a> {
    physical: &'a physical::Prepared,
    dated: &'a DatedGraph,
    model: ShortlinePerformance,
    pub(super) script: MovementScript,
    pub(super) options: ReplayOptions,
    calendar: RouteCalendar,
    pub(super) power_dispatch: Option<super::super::power::Dispatch>,
    pub(super) crew_dispatch: Option<super::super::crews::Dispatch>,
    pub(super) complements: BTreeMap<EntityKey, (u32, u32)>,
    pub(super) route_inputs: Vec<Digest>,
    pub(super) departure_timings: Vec<DepartureTiming>,
    pub(super) moves: Vec<frr_kernel::movement::ScheduledSwitch>,
    pub(super) dispatch_bindings: Vec<Digest>,
    admitted_handoffs: BTreeSet<frr_core::key::HandoffAttemptId>,
}

impl<'a> Builder<'a> {
    pub(super) fn new(
        physical: &'a physical::Prepared,
        dated: &'a DatedGraph,
        digest: Digest,
    ) -> Result<Self, String> {
        let model = ShortlinePerformance::load().map_err(|e| e.to_string())?;
        let script = physical.source.script.clone();
        let options = physical.source.options.clone();
        let mut complements = physical.source.complements.clone();
        for service in &physical.onward {
            complements.insert(service.train()?, (service.locomotives, service.powered));
        }
        let power_dispatch = physical
            .power
            .as_ref()
            .map(|card| {
                super::super::power::Dispatch::new_with_prior(
                    card,
                    &script,
                    options
                        .departures
                        .as_deref()
                        .ok_or("onward power has no incoming departure basis")?,
                    &physical.source.complements,
                    &complements,
                    &physical.yards,
                    physical.power_prior.as_ref(),
                )
            })
            .transpose()?
            .flatten();
        let crew_dispatch = physical
            .crew
            .as_ref()
            .map(|card| {
                super::super::crews::Dispatch::new(
                    card,
                    &script,
                    &physical.yards,
                    &physical.source.requested_departures,
                    &complements.keys().copied().collect(),
                    physical.empty_crew_scenario.unwrap_or(digest),
                )
            })
            .transpose()?
            .flatten();
        let spans: BTreeMap<_, _> = script
            .resources
            .iter()
            .map(|resource| (resource.unit, resource.span))
            .collect();
        let mut calendar =
            super::super::maintenance::calendar(&script.resources, &options.possessions)?;
        for run in &script.runs {
            let passages = run
                .steps
                .iter()
                .map(|step| {
                    Ok(Passage {
                        span: *spans
                            .get(&step.unit)
                            .ok_or("incoming occupation has no physical resource")?,
                        from: step.from,
                        to: step.to,
                        enter: step.enter,
                        exit: step.exit,
                        clear: step.clear,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            calendar
                .reserve(&passages)
                .map_err(|e| format!("incoming route occupation: {e}"))?;
        }
        Ok(Self {
            physical,
            dated,
            model,
            script,
            options,
            calendar,
            power_dispatch,
            crew_dispatch,
            complements,
            route_inputs: Vec::new(),
            departure_timings: Vec::new(),
            moves: physical
                .full
                .committed_switches()
                .filter(|cut| {
                    physical
                        .handoffs
                        .iter()
                        .filter(|attempt| physical.admitted_handoffs.contains(&attempt.attempt))
                        .flat_map(|attempt| &attempt.members)
                        .any(|member| {
                            member.inbound == cut.work.train
                                && cut.work.set_out.contains(&member.car)
                                && physical.full.arrivals().any(|arrival| {
                                    arrival.car == member.car
                                        && arrival.train == member.inbound
                                        && arrival.committed_by < cut.committed_by
                                })
                        })
                })
                .map(|cut| frr_kernel::movement::ScheduledSwitch {
                    at: cut.committed_by.t,
                    work: cut.work.clone(),
                })
                .collect(),
            dispatch_bindings: Vec::new(),
            admitted_handoffs: physical.admitted_handoffs.clone(),
        })
    }

    pub(super) fn admit_handoffs(
        &mut self,
        source: &MovementReplay,
        work: &TerminalReplay,
    ) -> Result<bool, String> {
        let old_switches = self.options.switches.len();
        let changed = super::super::interchange::admit(
            source,
            work,
            &self.physical.yards,
            &self.physical.handoffs,
            &mut self.admitted_handoffs,
            &mut self.options,
        )?;
        self.moves
            .extend_from_slice(&self.options.switches[old_switches..]);
        Ok(changed)
    }

    pub(super) fn stage(
        &mut self,
        source: &MovementReplay,
        work: &TerminalReplay,
        services: &[EntityKey],
        requests: &[DispatchRequest<'_>],
        handoffs: &[DispatchHandoff],
    ) -> Result<(), String> {
        let parked = self
            .physical
            .onward
            .iter()
            .filter(|service| services.contains(&service.train().expect("validated train")))
            .filter(|service| !service.is_positioning())
            .map(|service| {
                let movement = service.movement(self.dated)?;
                Ok(ParkedTrain {
                    train: service.train()?,
                    yard: movement.from,
                    custodian: movement.carrier,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let dispatch = compile_dispatch_with_handoffs(
            source,
            work,
            &self.physical.yards,
            &parked,
            requests,
            handoffs,
        )
        .map_err(|e| format!("onward terminal dispatch: {e}"))?;
        let mut runs = Vec::new();
        let mut departures = Vec::new();
        let units: BTreeMap<_, _> = self
            .script
            .resources
            .iter()
            .map(|r| (r.span.link().link, r.unit))
            .collect();
        let anchors: BTreeMap<_, _> = self
            .physical
            .yards
            .iter()
            .map(|row| (row.yard, row.anchor))
            .collect();
        let mut queued = self
            .physical
            .onward
            .iter()
            .filter(|service| services.contains(&service.train().expect("validated train")))
            .filter(|service| {
                !dispatch
                    .roster()
                    .is_forming(service.train().expect("validated train"))
            })
            .map(|service| {
                let movement = service.movement(self.dated)?;
                let binding = service.binding(self.dated)?;
                let earliest = dispatch
                    .departures()
                    .iter()
                    .find(|row| row.service.train == binding.train)
                    .map_or(movement.board.departure(), |row| row.earliest_departure);
                let ready = earliest
                    .checked_add(DurationMs::new(service.departure_delay_ms))
                    .map_err(|e| e.to_string())?;
                Ok((ready, binding, service))
            })
            .collect::<Result<Vec<_>, String>>()?;
        queued.sort_unstable_by_key(|(ready, binding, _)| {
            (
                *ready,
                binding.run,
                binding.board_at_stop,
                binding.set_out_at_stop,
                binding.train,
            )
        });
        for (ready, binding, service) in queued {
            let movement = service.movement(self.dated)?;
            let train = service.train()?;
            let consist = dispatch
                .roster()
                .consist(train)
                .ok_or("onward parked train disappeared")?;
            let count =
                u32::try_from(consist.cars.len()).map_err(|_| "onward consist is too large")?;
            let loaded = u32::try_from(
                consist
                    .cars
                    .iter()
                    .filter(|&&car| {
                        dispatch
                            .roster()
                            .car(car)
                            .is_some_and(|car| car.load != Kg::ZERO)
                    })
                    .count(),
            )
            .map_err(|_| "too many loaded cars")?;
            let makeup = Makeup {
                locomotives: service.locomotives,
                powered_locomotives: service.powered,
                loaded_cars: loaded,
                empty_cars: count - loaded,
            };
            let locomotive_mass = self
                .model
                .vehicle_mass_kg(VehicleClass::Locomotive)
                .get()
                .checked_mul(u64::from(service.locomotives))
                .ok_or("onward locomotive mass overflow")?;
            let locomotive_length = service
                .locomotive_length_mm
                .checked_mul(u64::from(service.locomotives))
                .ok_or("onward locomotive length overflow")?;
            let car_mass = dispatch
                .roster()
                .train_mass(train)
                .map_err(|e| e.to_string())?;
            let car_length = dispatch
                .roster()
                .train_length(train)
                .map_err(|e| e.to_string())?;
            if service.locomotives == 0 || locomotive_length == 0 {
                return Err("onward movement requires actual locomotive length and power".into());
            }
            let from = *anchors
                .get(&movement.from)
                .ok_or("onward origin has no physical yard mapping")?;
            let to = *anchors
                .get(&movement.to)
                .ok_or("onward destination has no physical yard mapping")?;
            let freight_train = FreightTrain {
                makeup,
                length: car_length
                    .checked_add(Mm::new(locomotive_length))
                    .map_err(|e| e.to_string())?,
                ready,
                speed_limit_mm_s: service.speed_limit_mm_s,
                notch: service.notch,
                rail: service.rail.into(),
                ruling_grade_ppm: service.ruling_grade_ppm,
            };
            let mut route = schedule_freight_route(
                &self.physical.source.topology,
                &self.model,
                from,
                to,
                freight_train,
            )
            .map_err(|e| format!("onward physical route: {e}"))?;
            let dwells = service.route_dwells(&route.passages)?;
            if !dwells.is_empty() {
                route = frr_gen::movement::freight::schedule_freight_route_with_dwells(
                    &self.physical.source.topology,
                    &self.model,
                    from,
                    to,
                    freight_train,
                    &dwells,
                )
                .map_err(|e| format!("onward physical dwell route: {e}"))?;
            }
            if car_mass
                .checked_add(Kg::new(locomotive_mass))
                .map_err(|e| e.to_string())?
                != route.setup.gross_mass
            {
                return Err("onward force-model mass differs from conserved physical cars".into());
            }
            self.route_inputs.push(route.input);
            let (admitted, holds) = admit_departure(
                &mut self.calendar,
                self.power_dispatch.as_mut(),
                self.crew_dispatch.as_mut(),
                train,
                service.operation(self.dated)?.operating_carrier(),
                &route.passages,
                ready,
            )?;
            self.route_inputs.push(admitted.input);
            self.departure_timings.push(DepartureTiming {
                train,
                run: binding.run,
                kind: service.kind,
                requested: ready,
                admitted: admitted.departure,
                holds,
            });
            route.passages = admitted.passages;
            runs.push(TrainRun {
                train,
                railroad: movement.carrier,
                steps: route
                    .passages
                    .iter()
                    .map(|p| {
                        Ok(RunStep {
                            unit: *units
                                .get(&p.span.link().link)
                                .ok_or("onward passage has no physical resource")?,
                            from: p.from,
                            to: p.to,
                            enter: p.enter,
                            exit: p.exit,
                            clear: p.clear,
                        })
                    })
                    .collect::<Result<_, String>>()?,
            });
            departures.push(DepartureConsist {
                train,
                cars: consist.cars.clone(),
                car_mass,
                car_length,
                locomotive_mass: Kg::new(locomotive_mass),
                locomotive_length: Mm::new(locomotive_length),
                speed_mm_per_s: route.setup.train.speed_mm_per_s,
            });
        }
        let operations = self
            .physical
            .onward
            .iter()
            .filter(|service| {
                runs.iter()
                    .any(|run| run.train == service.train().expect("validated train"))
            })
            .map(|service| Ok((service.train()?, service.operation(self.dated)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let mut operating = source::declared_plan(
            &self.physical.source.topology,
            self.script.epoch,
            &self.script.resources,
            &mut runs,
            &operations,
        )?;
        self.options
            .operating_plan
            .as_mut()
            .ok_or("onward source lacks operating rights")?
            .assignments
            .append(&mut operating.assignments);
        self.options
            .departures
            .as_mut()
            .ok_or("onward source lacks physical departure admission")?
            .extend(departures);
        self.options.switches.extend_from_slice(dispatch.switches());
        self.script.runs.extend(runs);
        self.moves.extend_from_slice(dispatch.switches());
        self.dispatch_bindings.push(dispatch.binding_digest());
        Ok(())
    }

    pub(super) fn replay(&self) -> Result<MovementReplay, String> {
        let mut full = MovementReplay::with_options(self.script.clone(), self.options.clone())
            .map_err(|e| format!("combined physical admission: {e}"))?;
        full.run(u64::MAX)
            .map_err(|e| format!("combined physical execution: {e}"))?;
        Ok(full)
    }
}

//! Bind fixed service clocks to the same movement kernel as run-freight.
//! On a conflict the reservation is refused. A delayed departure would
//! be a different experiment.
use super::*;
use frr_gen::movement::{
    admission::{AdmissionError, ProtectedTrack},
    freight::{FreightTrain, schedule_freight_route},
};
use frr_gen::performance::{Makeup, RailCondition};
use frr_kernel::{
    entity::SwitchWork,
    movement::{
        DepartureConsist, MovementScript, ReplayOptions, RunStep, ScheduledSwitch, TrainRun,
    },
};

#[derive(Clone, Copy)]
pub(super) struct Ride {
    pub car: EntityKey,
    pub order: Option<u64>,
}

impl Day<'_> {
    fn verify_origin(
        &self,
        rides: &[Ride],
        from: YardId,
        loaded: bool,
    ) -> Result<(Kg, Mm), String> {
        let mut mass = Kg::ZERO;
        let mut length = Mm::ZERO;
        let mut seen = BTreeSet::new();
        for ride in rides {
            let key = ride.car;
            let car = self.roster.car(key).ok_or("unknown car in departure")?;
            if !seen.insert(key)
                || self.stock.get(&key) != Some(&from)
                || self.roster.location(key) != Some(CarLocation::External(self.world.owner()))
                || car.load != if loaded { self.payload } else { Kg::ZERO }
            {
                return Err(format!(
                    "car {} is not available at this origin with this lading",
                    key.serial()
                ));
            }
            mass = mass
                .checked_add(car.gross_mass().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            length = length.checked_add(car.length).map_err(|e| e.to_string())?;
        }
        Ok((mass, length))
    }

    pub(super) fn operate(
        &mut self,
        service: &str,
        rides: &[Ride],
    ) -> Result<Option<MovementReplay>, String> {
        if rides.is_empty() {
            return Ok(None);
        }
        let duty = self.world.duty(service)?;
        let (_, leg) = self.calendar.service(service)?;
        let (origin, destination, due) = (leg.from, leg.to, leg.arrival);
        let depart = leg.board.departure();
        let cutoff = leg.board.cutoff(leg.block).ok_or("missing cutoff")?;
        let train = physical::key(2, duty.train)?;
        let carrier = self.world.owner();
        let from = self.calendar.anchor(origin)?;
        let to = self.calendar.anchor(destination)?;
        let orders = rides.iter().filter_map(|r| r.order).collect::<Vec<_>>();
        let cars = rides.iter().map(|r| r.car).collect::<Vec<_>>();
        let n = u32::try_from(cars.len()).map_err(|_| "too many cars")?;
        let limit = self.capacity(service)?;
        if n > limit || n > duty.car_limit || (service != STAGE && orders.len() != cars.len()) {
            return Err("departure exceeds its dated consist or commercial limit".into());
        }
        let loaded = !matches!(service, STAGE | FEEDER);
        let (car_mass, car_length) = self.verify_origin(rides, origin, loaded)?;
        let locomotive_length = Mm::new(22000);
        let locomotive_mass = self.model.vehicle_mass_kg(VehicleClass::Locomotive);
        let route = schedule_freight_route(
            &self.calendar.topology,
            &self.model,
            from,
            to,
            FreightTrain {
                makeup: Makeup {
                    locomotives: 1,
                    powered_locomotives: 1,
                    loaded_cars: if loaded { n } else { 0 },
                    empty_cars: if loaded { 0 } else { n },
                },
                length: car_length
                    .checked_add(locomotive_length)
                    .map_err(|e| e.to_string())?,
                ready: depart,
                speed_limit_mm_s: 16000,
                notch: NOTCH,
                rail: RailCondition::Dry,
                ruling_grade_ppm: 0,
            },
        )
        .map_err(|e| format!("{service} route: {e}"))?;
        if car_mass
            .checked_add(locomotive_mass)
            .map_err(|e| e.to_string())?
            != route.setup.gross_mass
        {
            return Err("gross mass does not match the force model".into());
        }
        let first = route.passages.first().ok_or("empty path")?;
        let last = route.passages.last().ok_or("empty path")?;
        let pickup = add(cutoff, 1)?;
        let setout = add(last.clear, self.world.terminal.setout_ms)?;
        if first.enter != depart || pickup >= depart || first.from != from || last.to != to {
            return Err("changed departure or terminal".into());
        }
        if setout > due {
            self.refuse(
                service,
                "arrival_window",
                json!({"setout":setout,"deadline":due}),
            );
            return Ok(None);
        }
        let steps = route
            .passages
            .iter()
            .map(|p| {
                let unit = self
                    .calendar
                    .resources
                    .iter()
                    .find(|r| r.span == p.span)
                    .ok_or("unmapped track")?
                    .unit;
                Ok(RunStep {
                    unit,
                    from: p.from,
                    to: p.to,
                    enter: p.enter,
                    exit: p.exit,
                    clear: p.clear,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let intervals = steps
            .iter()
            .zip(&route.passages)
            .map(|(s, p)| {
                json!({"unit":s.unit.get(),"link":format!("{:032x}",p.span.link().link.get()),
                    "from":format!("{:032x}",s.from.get()),"to":format!("{:032x}",s.to.get()),
                    "enter_ms":s.enter,"exit_ms":s.exit,"rear_clear_ms":s.clear})
            })
            .collect::<Vec<_>>();
        if matches!(
            (service, self.case.denial),
            (STAGE, Denial::StageTrack) | (LATE, Denial::LateTrack)
        ) {
            self.calendar
                .traffic
                .protect(
                    &[ProtectedTrack {
                        span: first.span,
                        from: first.from,
                        to: first.to,
                    }],
                    depart,
                    add(depart, 60000)?,
                )
                .map_err(|e| e.to_string())?;
        }
        match self.calendar.traffic.reserve(&route.passages) {
            Ok(()) => {}
            Err(AdmissionError::Conflict {
                resource,
                proposed,
                reserved,
            }) => {
                self.refuse(
                    service,
                    "protected_track",
                    json!({"resource":format!("{resource:?}"),
                    "proposed":proposed,"protected":reserved,"proposed_intervals":intervals}),
                );
                return Ok(None);
            }
            Err(e) => return Err(e.to_string()),
        }
        let mut roster = self.roster.clone();
        roster
            .begin_formation(train, carrier)
            .map_err(|e| e.to_string())?;
        let mut runs = vec![TrainRun {
            train,
            railroad: carrier,
            steps,
        }];
        let epoch = self.calendar.table.epoch();
        let resources = &self.calendar.resources;
        let operating_plan = source::declared_plan(
            &self.calendar.topology,
            epoch,
            resources,
            &mut runs,
            &[(train, source::Operation::for_carrier(carrier, None)?)],
        )?;
        let script = MovementScript {
            input: digest((
                self.input,
                service,
                route.input,
                roster.digest(),
                &orders,
                &cars,
            ))?,
            epoch,
            roster,
            resources: resources.clone(),
            runs,
        };
        let switch = |at, set_out, pick_up| ScheduledSwitch {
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
                switch(pickup, vec![], cars.clone()),
                switch(setout, cars.clone(), vec![]),
            ],
            departures: Some(vec![DepartureConsist {
                train,
                cars: cars.clone(),
                car_mass,
                car_length,
                locomotive_mass,
                locomotive_length,
                speed_mm_per_s: route.setup.train.speed_mm_per_s,
            }]),
            operating_plan: Some(operating_plan),
            ..ReplayOptions::default()
        };
        let mut evidence = json!({"service":service,"train":duty.train,"locomotive":duty.locomotive,
            "from":origin.get(),"to":destination.get(),"cutoff_ms":cutoff,"depart_ms":depart,
            "due_ms":due,"orders":orders,"cars":cars.iter().map(|c|c.serial()).collect::<Vec<_>>(),
            "planned_gross_kg":route.setup.gross_mass.get(),"limit":limit,
            "physical_limit":duty.car_limit,"reserved_track":intervals,"completed":false});
        let Some(actual) = self.drive(duty, &orders, script, options, &mut evidence)? else {
            self.trains.push(evidence);
            return Ok(None);
        };
        let mut switches = Vec::new();
        for visit in actual.committed_switches() {
            let key = visit.committed_by;
            let action = if visit.at == from && visit.work.pick_up == cars && key.t == pickup {
                for car in &cars {
                    if self.stock.remove(car) != Some(origin) {
                        return Err("pickup would duplicate custody".into());
                    }
                }
                "pickup"
            } else if visit.at == to && visit.work.set_out == cars && key.t == setout {
                for car in &cars {
                    if self.stock.insert(*car, destination).is_some() {
                        return Err("setout would duplicate stock".into());
                    }
                    self.available.insert(*car, key.t);
                }
                "setout"
            } else {
                return Err("unexpected switching work".into());
            };
            self.ledger
                .work(service, action, key.t, &orders, u64::from(n), json!(key))?;
            switches
                .push(json!({"action":action,"event":key,"custodian":visit.work.custodian.get()}));
        }
        evidence["custody"] = json!(switches);
        self.roster = actual.roster().clone();
        if actual.report().pending != 0 {
            // A failed first entry leaves the cut on its real train. Do not
            // turn it back into stock, free the reservation or claim delivery.
            if actual.departures().next().is_some()
                || actual.arrivals().next().is_some()
                || !cars
                    .iter()
                    .all(|&c| self.roster.location(c) == Some(CarLocation::Train(train)))
            {
                return Err("unreconciled partial movement".into());
            }
            self.trains.push(evidence);
            return Ok(None);
        }
        let starts = actual.departures().collect::<Vec<_>>();
        let ends = actual.arrivals().collect::<Vec<_>>();
        if switches.len() != 2
            || starts.len() != cars.len()
            || ends.len() != cars.len()
            || cars.iter().any(|&car| {
                !starts.iter().any(|d| {
                    d.car == car && d.at == from && d.train == train && d.committed_by.t == depart
                }) || !ends.iter().any(|a| {
                    a.car == car && a.at == to && a.train == train && a.committed_by.t == last.clear
                }) || self.roster.location(car) != Some(CarLocation::External(carrier))
            })
        {
            return Err("departure, arrival or setout differs from the manifest".into());
        }
        evidence["completed"] = json!(true);
        evidence["departure_event"] = json!(starts[0].committed_by);
        evidence["arrival_event"] = json!(ends[0].committed_by);
        evidence["distance_mm"] = json!(actual.report().distance_mm.to_string());
        self.trains.push(evidence);
        Ok(Some(actual))
    }
}

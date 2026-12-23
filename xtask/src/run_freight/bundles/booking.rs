//! Preserve the native car-order book and dated assignment proofs. Relative
//! clock values stay in that receipt. Movement uses the common day epoch.
use super::*;
use crate::assign_car_orders::timing;
use frr_kernel::{
    boarding::{BoardingInput, BoardingRow, ReadinessCause, ReadinessOrder, ScheduledReadiness},
    entity::loading::{LoadingBay, LoadingJob, LoadingResult},
};
use frr_plan_solve::{
    booking::sections,
    car_order::{CarAssignment, OrderOutcome, OrderRequest},
};

pub(super) struct Reservation {
    request: OrderRequest,
    assignment: CarAssignment,
    first_attempt: Tick,
    pub service: String,
}

impl Reservation {
    pub fn ride(&self) -> Ride {
        Ride {
            car: self.assignment.car,
            order: Some(self.request.id),
        }
    }
}

impl Day<'_> {
    fn label(&self, checked: &CheckedTrip) -> Result<String, String> {
        let [leg] = checked.trip.legs.as_slice() else {
            return Err("expected a direct trip".into());
        };
        let [witness] = checked.witnesses.as_slice() else {
            return Err("missing direct trip witness".into());
        };
        let name = self
            .published
            .labels
            .get(witness.movement)
            .ok_or("unknown published service")?;
        let (_, actual) = self.calendar.service(name)?;
        if actual.board.run() != leg.run
            || actual.block != leg.block
            || actual.from != leg.yard
            || actual.board.departure() != self.world.at(leg.planned_depart.get())?
            || actual.arrival != self.world.at(leg.planned_arrive.get())?
            || actual.board.cutoff(actual.block) != Some(self.world.at(leg.cutoff.get())?)
        {
            return Err("binding would change the published plan or clock".into());
        }
        Ok(name.clone())
    }

    pub(super) fn book(&mut self) -> Result<(), String> {
        let three = physical::key(3, 3)?;
        let staged = self.stock.get(&three) == Some(&YardId::new(2));
        if staged != self.staged
            || self.roster.location(three) != Some(CarLocation::External(self.world.owner()))
        {
            return Err("car 3 does not have continuous staged custody".into());
        }
        // A failed preposition has a sunk cost but leaves the old origin.
        let realized = if staged {
            self.case.mask
        } else {
            self.case.mask & !2
        };
        let (decision, book) =
            timing::operating_arm(realized, self.case.lag_ms, self.case.wait_ms)?;
        let mut seen = BTreeSet::new();
        for row in book.results() {
            let r = row.request;
            let account = self.world.account(r.id)?;
            if (r.shipment.get(), r.promise.0, r.site.get())
                != (account.shipment, account.promise, account.site)
            {
                return Err("reservation has a different account source".into());
            }
            let OrderOutcome::Planned {
                assignments,
                unfilled,
                ..
            } = &row.outcome
            else {
                return Err("original requests did not reach the decision horizon".into());
            };
            if assignments.is_empty() && *unfilled == 1 {
                self.backlog.insert(r.id, "unfilled".into());
                continue;
            }
            let [a] = assignments.as_slice() else {
                return Err("wrong original order size".into());
            };
            let stock = self
                .inventory
                .get(&a.car)
                .ok_or("car not in common roster")?;
            let at = self.world.at(row.evaluated_at.get())?;
            let reported = if staged && a.car == three {
                self.world.at(i64::from(self.case.lag_ms))?
            } else {
                self.world.at(stock.reported_at.get())?
            };
            let remote = a.empty.is_some();
            if *unfilled != 0
                || !seen.insert(a.car)
                || book.assigned_order(a.car) != Some(r.id)
                || a.loaded.trip.car != a.car
                || a.loading_handoff.is_some()
                || stock.mechanical != MechanicalDisposition::InService
                || !stock.may_serve.contains(&r.site)
                || stock.car_type != r.car_type
                || stock.stock != StockState::EmptyAvailable
                || reported > at
                || self.stock.get(&a.car)
                    != Some(&if remote {
                        YardId::new(1)
                    } else {
                        r.loading_yard
                    })
            {
                return Err("order does not own a distinct eligible reported car".into());
            }
            if let Some(empty) = &a.empty
                && (empty.trip.car != a.car || self.label(empty)? != FEEDER)
            {
                return Err("wrong feeder reservation".into());
            }
            let service = self.label(&a.loaded)?;
            if !matches!(service.as_str(), EARLY | LATE) {
                return Err("wrong loaded service".into());
            }
            self.orders.push(Reservation {
                request: r,
                assignment: a.clone(),
                first_attempt: at,
                service,
            });
        }
        for (name, leg) in self.published.labels.iter().zip(&self.published.movements) {
            let section = sections(leg).next().ok_or("missing order section")?;
            let usage = book
                .utilization()
                .get(&section)
                .ok_or("missing booked capacity")?;
            let riders = self.rides(name);
            if usage.capacity != self.capacity(name)? || usage.booked as usize != riders.len() {
                return Err("section use differs from the dated investment".into());
            }
            let (_, dated) = self.calendar.service(name)?;
            let physical_section = sections(dated)
                .next()
                .ok_or("no physical service section")?;
            if self.usage.insert(physical_section, *usage).is_some() {
                return Err("duplicated operating section".into());
            }
            self.reservations.push(
                json!({"service":name,"capacity":usage.capacity,"booked":usage.booked,
                "depart_ms":dated.board.departure(),"arrive_ms":dated.arrival,
                "orders":riders.iter().filter_map(|r|r.order).collect::<Vec<_>>() }),
            );
        }
        // A resource failure in an empty service is an invalid control.
        // Check against actual assignments, including the delayed 102.
        let has_target = match self.case.denial {
            Denial::LateCrew | Denial::LateFuel | Denial::LateTrack => !self.rides(LATE).is_empty(),
            Denial::EarlyPower | Denial::EarlyCrew | Denial::FinishAtCutoff => {
                !self.rides(EARLY).is_empty()
            }
            Denial::FeederPower => !self.rides(FEEDER).is_empty(),
            Denial::LateReport | Denial::ReturnPower => self
                .orders
                .iter()
                .any(|o| o.ride().car.serial() == self.world.follow_on.car),
            Denial::TerminalClosed => !self.orders.is_empty(),
            Denial::None | Denial::StageTrack => true,
        };
        if !has_target {
            return Err("denial has no booked target".into());
        }
        let reports = self.inventory.values().map(|c|{
            let at = if c.car==three && staged { self.world.at(i64::from(self.case.lag_ms))? }
                else { self.world.at(c.reported_at.get())? };
            Ok(json!({"car":c.car.serial(),"yard":self.stock.get(&c.car).ok_or("opening car is missing")?.get(),
                "reported_ms":at}))
        }).collect::<Result<Vec<_>,String>>()?;
        self.decision =
            json!({"opening_ms":self.world.opening_ms,"reports":reports,"timing":decision});
        Ok(())
    }

    pub(super) fn rides(&self, service: &str) -> Vec<Ride> {
        self.orders
            .iter()
            .filter(|o| o.service == service || (service == FEEDER && o.assignment.empty.is_some()))
            .map(Reservation::ride)
            .collect()
    }

    /// A ready time alone is not a proof at a same-tick close. Supply the
    /// committed loading event so the kernel derives its causal round.
    pub(super) fn board(&mut self, service: &str, places: &[Ride]) -> Result<Vec<Ride>, String> {
        if places.is_empty() {
            return Ok(Vec::new());
        }
        let (_, leg) = self.calendar.service(service)?;
        let row = BoardingRow {
            stop: leg.board.clone(),
            block: leg.block,
            cars: places.iter().map(|p| p.car).collect(),
            superseded_at: None,
        };
        let boarding = row.boarding();
        let mut readiness = Vec::new();
        let mut causes = Vec::new();
        for place in places {
            let car = place.car;
            let at = if service == FEEDER {
                let order = self
                    .orders
                    .iter()
                    .find(|o| o.assignment.car == car)
                    .ok_or("no feeder booking")?;
                order
                    .first_attempt
                    .max(*self.available.get(&car).ok_or("no empty available")?)
            } else if let Some(&committed_by) = self.ready.get(&car) {
                causes.push(ReadinessCause {
                    boarding,
                    car,
                    committed_by,
                });
                committed_by.t
            } else {
                continue;
            };
            readiness.push(ScheduledReadiness {
                boarding,
                car,
                at,
                order: ReadinessOrder::BeforeClose,
            });
        }
        let mut b = BoardingReplay::with_causes(
            BoardingInput {
                input: self.input,
                epoch: self.calendar.table.epoch(),
                rows: vec![row],
                readiness,
            },
            causes,
        )
        .map_err(|e| format!("boarding inputs: {e:?}"))?;
        b.run(u64::MAX)
            .map_err(|e| format!("boarding {service}: {e:?}"))?;
        let mut accepted = Vec::new();
        for result in b.outcomes() {
            let place = *places
                .iter()
                .find(|p| p.car == result.car)
                .ok_or("unbooked boarding")?;
            let id = place.order.ok_or("no order at close")?;
            let boarded = match result.disposition {
                BoardingDisposition::Boarded => {
                    accepted.push(place);
                    true
                }
                BoardingDisposition::Missed => {
                    self.backlog
                        .entry(id)
                        .or_insert_with(|| "missed_close".into());
                    false
                }
                BoardingDisposition::Superseded => return Err("unissued cancellation".into()),
            };
            self.boardings.push(
                json!({"service":service,"order":id,"car":place.car.serial(),
                "boarded":boarded,"ready":result.ready_event,"close":result.close_event,
                "checkpoint":b.checkpoint().digest()}),
            );
        }
        if b.outcomes().len() != places.len() {
            return Err("missing boarding decision".into());
        }
        Ok(accepted)
    }

    pub(super) fn position(&mut self) -> Result<(), String> {
        let feeder = self.rides(FEEDER);
        let boarding = self.board(FEEDER, &feeder)?;
        if self.operate(FEEDER, &boarding)?.is_none() {
            for ride in &boarding {
                self.backlog.insert(
                    ride.order.ok_or("missing feeder order")?,
                    "feeder_refused".into(),
                );
            }
        }
        Ok(())
    }

    pub(super) fn load(&mut self) -> Result<(), String> {
        let opens = match self.case.denial {
            Denial::TerminalClosed => self.world.at(3600000)?,
            Denial::FinishAtCutoff => self.world.at(3000000)?,
            _ => self.world.opening_ms,
        };
        let bay = LoadingBay {
            site: physical::key(1, 7)?,
            spots: self.world.terminal.loading_spots,
            opens,
            epoch: self.calendar.table.epoch(),
        };
        let mut jobs = Vec::new();
        for order in &self.orders {
            let r = order.request;
            let a = &order.assignment;
            if self.backlog.contains_key(&r.id) {
                continue;
            }
            if self.stock.get(&a.car) != Some(&r.loading_yard) || r.site.get() != 7 {
                return Err("loading cannot infer arrival from the plan".into());
            }
            let supplied = (*self.available.get(&a.car).ok_or("no actual supply")?)
                .max(self.world.at(a.supplied_at.get())?)
                .max(order.first_attempt);
            jobs.push(LoadingJob {
                assignment: digest((r.id, a.loaded.receipt.itinerary, a.car, supplied))?,
                car: a.car,
                custodian: self.world.owner(),
                supplied,
                window: (
                    self.world.at(r.window.0.get())?,
                    self.world.at(r.window.1.get())?,
                ),
                duration: r.loading_ms,
                payload: self.payload,
            });
        }
        let outcomes = bay
            .execute(&mut self.roster, jobs)
            .map_err(|e| format!("terminal loading: {e:?}"))?;
        for outcome in outcomes {
            let car = match outcome {
                LoadingResult::Loaded { car, .. } | LoadingResult::NoWindow { car, .. } => car,
            };
            let o = self
                .orders
                .iter()
                .find(|o| o.assignment.car == car)
                .ok_or("unexpected loading job")?;
            let id = o.request.id;
            match outcome {
                LoadingResult::NoWindow { earliest, .. } => {
                    self.backlog.insert(id, "loading_window".into());
                    self.loading.push(json!({"order":id,"car":car.serial(),"earliest":earliest,"status":"no_window"}));
                }
                LoadingResult::Loaded {
                    spot,
                    start,
                    finish,
                    ..
                } => {
                    self.ledger
                        .work(&o.service, "load", finish.t, &[id], 1, json!(finish))?;
                    self.ready.insert(car, finish);
                    self.loading.push(json!({"order":id,"car":car.serial(),"spot":spot,"start":start,"finish":finish,
                        "payload_kg":self.payload.get(),"status":"loaded"}));
                }
            }
        }
        Ok(())
    }
}

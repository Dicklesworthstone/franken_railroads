//! Unload only cars with actual arrivals and setouts. The second assignment
//! borrows the same facility and inventory cut as the returned-car command.
use super::*;
use frr_core::key::{Phase, ShipmentId, ShipperSiteId};
use frr_kernel::unloading::{
    EmptyRelease, ReloadJob, UnloadingJob, UnloadingReplay, UnloadingSite,
};
use frr_plan::schema::ServicePromiseId;
use frr_plan_solve::{
    booking::{SectionUse, sections},
    car_order::{OrderOutcome, OrderRequest},
};

const FOLLOW: u64 = 103;

impl Day<'_> {
    fn unload(
        &self,
        service: &str,
        riders: &[Ride],
        actual: &MovementReplay,
    ) -> Result<UnloadingReplay, String> {
        let work = &self.world.terminal;
        let (_, leg) = self.calendar.service(service)?;
        let site = ShipperSiteId::new_checked(if service == RETURN {
            work.return_destination_site
        } else {
            work.destination_site
        });
        let facility = UnloadingSite {
            site,
            anchor: self.calendar.anchor(leg.to)?,
            spots: work.delivery_spots,
        };
        let train = physical::key(2, self.world.duty(service)?.train)?;
        // Car 4 can also arrive on the early train. For the withheld-report
        // control, delay from completion by the entire departure-to-decision
        // interval. Either real arrival then reports after the decision.
        let withheld_ms = if service != RETURN && self.case.denial == Denial::LateReport {
            let span = self
                .world
                .follow_on
                .decision_ms
                .checked_sub(leg.board.departure())
                .map_err(|e| e.to_string())?;
            u64::try_from(span).map_err(|_| "release decision precedes departure")?
        } else {
            work.report_ms
        };
        let jobs = riders
            .iter()
            .map(|r| {
                let delayed = service != RETURN
                    && self.case.denial == Denial::LateReport
                    && r.car.serial() == self.world.follow_on.car;
                UnloadingJob {
                    car: r.car,
                    train,
                    site,
                    spot_duration: DurationMs::new(work.spot_ms),
                    unload_duration: DurationMs::new(work.unload_ms),
                    report_delay: DurationMs::new(if delayed {
                        withheld_ms
                    } else {
                        work.report_ms
                    }),
                }
            })
            .collect();
        UnloadingReplay::new(actual, vec![facility], jobs)
            .map_err(|e| format!("destination admission: {e}"))
    }

    fn record_delivery(
        &mut self,
        service: &str,
        rides: &[Ride],
        facility: &UnloadingReplay,
    ) -> Result<(), String> {
        for ride in rides {
            let id = ride.order.ok_or("no commercial identity")?;
            let completion = facility
                .completions()
                .iter()
                .find(|c| c.placement.start.arrival.car == ride.car)
                .ok_or("missing actual unload")?;
            let start = completion.placement.start;
            let release = facility
                .releases()
                .iter()
                .find(|r| r.completion == *completion);
            if completion.unloaded_kg != self.payload
                || start.custodian != self.world.owner()
                || facility.car(ride.car).is_none_or(|c| c.load != Kg::ZERO)
                || self.backlog.contains_key(&id)
                || !self.delivered.insert(id)
            {
                return Err("delivery does not match a unique executed load".into());
            }
            self.ledger.work(
                service,
                "unload",
                completion.completed.t,
                &[id],
                1,
                json!(completion.completed),
            )?;
            self.deliveries.push(
                json!({"source":self.world.account(id)?,"car":ride.car.serial(),
                "service":service,"site":start.site.get(),"spot":start.spot,
                "arrival":start.arrival.committed_by,"setout":start.set_out,"start":start.started,
                "placed":completion.placement.placed,"completed":completion.completed,
                "release":release.map(|r|r.reported),"unloaded_kg":completion.unloaded_kg.get(),
                "settlement_eligible":true}),
            );
        }
        Ok(())
    }

    fn book_return(
        &mut self,
        facility: &mut UnloadingReplay,
        release: EmptyRelease,
        decision: EventKey,
    ) -> Result<Ride, String> {
        let request = &self.world.follow_on;
        let account = self.world.account(FOLLOW)?;
        let car = decision.target;
        let start = release.completion.placement.start;
        let (index, leg) = self.calendar.service(RETURN)?;
        if start.arrival.car != car
            || start.site.get() != request.site
            || account.site != request.site
            || start.custodian != self.world.owner()
            || self.stock.get(&car) != Some(&leg.from)
            || facility.car(car).is_none_or(|c| c.load != Kg::ZERO)
            || release.reported >= decision
            || !facility.releases().contains(&release)
        {
            return Err("return requires the named car's delivered release".into());
        }
        let mut facts = self
            .inventory
            .get(&car)
            .ok_or("unknown returned car")?
            .clone();
        facts.yard = leg.from;
        facts.available_at = release.completion.completed.t;
        facts.reported_at = release.reported.t;
        // This post-delivery service agreement is part of the common day.
        // It never changes any permission in the opening allocator.
        facts.may_serve = request
            .may_serve_on_release
            .iter()
            .copied()
            .map(ShipperSiteId::new_checked)
            .collect();
        let order = OrderRequest {
            id: FOLLOW,
            priority: 0,
            site: start.site,
            shipment: ShipmentId::new_checked(account.shipment),
            promise: ServicePromiseId(account.promise),
            car_type: 1,
            count: 1,
            loading_yard: leg.from,
            destination: leg.to,
            window: (request.window_start_ms, request.window_end_ms),
            loading_ms: DurationMs::new(request.loading_ms),
            reported_at: request.order_reported_ms,
        };
        let section = sections(leg).next().ok_or("missing return section")?;
        let mut usage = self.usage.clone();
        if usage
            .insert(
                section,
                SectionUse {
                    capacity: self.capacity(RETURN)?,
                    booked: 0,
                },
            )
            .is_some()
        {
            return Err("follow-on cannot overwrite an earlier departure".into());
        }
        let cut = digest((
            self.input,
            facility.checkpoint().digest(),
            release.reported,
            decision,
        ))?;
        let (book, batch) = returned::DeliveredSupply {
            release: release.reported,
            decision,
            cut: EvidenceCutId::from_digest(cut),
            facts,
            dated: &self.calendar.dated,
            movement: index,
            usage: &usage,
        }
        .allocate(&[order])?;
        let [row] = batch.orders.as_slice() else {
            return Err("missing return request".into());
        };
        let OrderOutcome::Planned {
            assignments,
            unfilled: 0,
            ..
        } = &row.outcome
        else {
            return Err("released control has no admissible second order".into());
        };
        let [a] = assignments.as_slice() else {
            return Err("wrong return order size".into());
        };
        if a.car != car
            || a.empty.is_some()
            || a.loading_handoff.is_some()
            || book.assigned_order(car) != Some(FOLLOW)
            || book.utilization()[&section].booked != 1
            || !matches!(a.loaded.witnesses.as_slice(),[w] if w.movement==index)
        {
            return Err("return booking did not conserve car or section".into());
        }
        self.usage.insert(section, book.utilization()[&section]);
        self.reservations.push(
            json!({"service":RETURN,"capacity":self.usage[&section].capacity,
            "booked":self.usage[&section].booked,"orders":[FOLLOW],
            "depart_ms":leg.board.departure(),"arrive_ms":leg.arrival}),
        );
        let assignment = digest((
            cut,
            account,
            a.loaded.receipt.itinerary,
            car,
            a.loading_start,
            a.loaded_ready,
        ))?;
        facility
            .schedule_reload(ReloadJob {
                source: facility.input_digest(),
                assignment,
                car,
                site: start.site,
                custodian: start.custodian,
                release: release.reported,
                decision,
                placed_at: a.loading_start,
                ready_at: a.loaded_ready,
                payload: self.payload,
            })
            .map_err(|e| format!("return load: {e}"))?;
        facility
            .run_until(self.world.horizon_ms, u64::MAX)
            .map_err(|e| e.to_string())?;
        let placed = facility
            .reload_placement()
            .ok_or("return placement absent")?;
        let finish = facility
            .reload_completion()
            .ok_or("return loading absent")?;
        if placed.t != a.loading_start
            || finish.t != a.loaded_ready
            || finish <= placed
            || placed <= decision
        {
            return Err("return work differs from booked clock".into());
        }
        self.ledger
            .work(RETURN, "load", finish.t, &[FOLLOW], 1, json!(finish))?;
        self.ready.insert(car, finish);
        self.follow = json!({"order":FOLLOW,"car":car.serial(),"status":"booked",
            "release":release.reported,"decision":decision,"cut":cut,"assignment":assignment,
            "placed":placed,"finish":finish,"itinerary":a.loaded.receipt.itinerary,
            "checkpoint":facility.checkpoint().digest()});
        Ok(Ride {
            car,
            order: Some(FOLLOW),
        })
    }

    fn deliver(&mut self, service: &str, places: &[Ride]) -> Result<Option<Ride>, String> {
        let riders = self.board(service, places)?;
        let Some(actual) = self.operate(service, &riders)? else {
            for ride in riders {
                self.backlog.insert(
                    ride.order.ok_or("no failed order")?,
                    "movement_refused".into(),
                );
            }
            return Ok(None);
        };
        let mut facility = self.unload(service, &riders, &actual)?;
        let request = &self.world.follow_on;
        let car = physical::key(3, request.car)?;
        let decision = EventKey {
            t: request.decision_ms,
            round: 0,
            phase: Phase::Decision,
            origin: physical::key(6, u64::from(self.world.physical_owner))?,
            target: car,
            oseq: FOLLOW,
        };
        let candidate = service != RETURN && riders.iter().any(|r| r.car == car);
        if candidate {
            while facility.next_event().is_some_and(|k| k < decision) {
                facility.step().map_err(|e| e.to_string())?;
            }
            let seen = facility
                .releases()
                .iter()
                .find(|r| r.completion.placement.start.arrival.car == car)
                .copied();
            if let Some(release) = seen {
                self.record_delivery(service, &riders, &facility)?;
                let ride = self.book_return(&mut facility, release, decision)?;
                self.roster = facility.into_reloaded_roster().map_err(|e| e.to_string())?;
                return Ok(Some(ride));
            }
            self.follow = json!({"order":FOLLOW,"car":request.car,"status":"release_not_observed","decision":decision});
            self.refuse(
                RETURN,
                "release_not_observed",
                json!({"decision":decision,"car":request.car}),
            );
        }
        let report = facility
            .run_until(self.world.horizon_ms, u64::MAX)
            .map_err(|e| e.to_string())?;
        if report.pending != 0 {
            return Err("destination events beyond the fixed horizon".into());
        }
        self.record_delivery(service, &riders, &facility)?;
        self.roster = facility.into_released_roster().map_err(|e| e.to_string())?;
        Ok(None)
    }

    pub(super) fn complete(&mut self) -> Result<(), String> {
        let mut returning = None;
        for name in [EARLY, LATE] {
            let places = self.rides(name);
            if places.is_empty() {
                continue;
            }
            if returning.is_some() {
                return Err("follow-on decision overtook another train".into());
            }
            returning = self.deliver(name, &places)?;
        }
        if let Some(ride) = returning {
            self.deliver(RETURN, &[ride])?;
            self.follow["status"] = json!(if self.delivered.contains(&FOLLOW) {
                "delivered"
            } else {
                "backlog"
            });
        } else if self.follow["status"] == "release_not_observed" {
            self.backlog.insert(FOLLOW, "release_not_observed".into());
        } else {
            self.follow = json!({"order":FOLLOW,"car":self.world.follow_on.car,"status":"no_delivered_release",
                "decision_ms":self.world.follow_on.decision_ms});
            self.backlog.insert(FOLLOW, "no_delivered_release".into());
        }
        for account in &self.world.accounts {
            let id = account.order;
            if self.delivered.contains(&id) == self.backlog.contains_key(&id) {
                return Err(format!("missing or conflicting outcome for order {id}"));
            }
            if let Some(reason) = self.backlog.get(&id) {
                self.ledger.work(
                    if id == FOLLOW { RETURN } else { "original" },
                    "backlog",
                    self.world.horizon_ms,
                    &[id],
                    1,
                    json!({"order":id,"reason":reason}),
                )?;
            }
        }
        self.roster.verify().map_err(|e| e.to_string())?;
        Ok(())
    }
}

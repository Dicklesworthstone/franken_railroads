//! A horizon projection of one physical history. The optimizer's forecasts
//! live under orders. Movement, stock and invoice events are committed facts.
use super::*;
use frr_kernel::entity::CarLocation;

pub(super) fn stock(facts: &EmptyCar) -> Value {
    json!({
        "car":facts.car.serial(), "yard":facts.yard.get(), "car_type":facts.car_type,
        "reported_ms":facts.reported_at, "available_ms":facts.available_at,
        "stock":match facts.stock {
            StockState::EmptyAvailable => "empty_available",
            StockState::Loaded => "loaded",
            StockState::Assigned => "assigned",
        },
        "mechanical":match &facts.mechanical {
            MechanicalDisposition::Held => "held",
            MechanicalDisposition::InService => "in_service",
            MechanicalDisposition::RepairOnly => "repair_only",
            MechanicalDisposition::Unresolved => "unresolved",
        },
        "may_serve":facts.may_serve.iter().map(|s| s.get()).collect::<Vec<_>>(),
    })
}

impl View {
    fn new(car: u64, input: Digest) -> Self {
        Self {
            saved: Saved {
                decision: None,
                release: None,
                assignment: None,
                loading: None,
                boarding: None,
                movement: None,
                destination: None,
                prefix: input,
            },
            report: json!({"status":"awaiting_decision"}),
            pending: true,
            shipment: None,
            duties: Vec::new(),
            coverage: Vec::new(),
            fuel: None,
            inventory: None,
            car,
        }
    }

    pub(super) fn unfilled(&mut self, reason: &str) -> Result<Option<Booking>, String> {
        self.pending = false;
        self.report["status"] = json!("backlog");
        self.report["reason"] = json!(reason);
        Ok(None)
    }

    /// There is only one latest stock row per car. Keep first-cycle reports
    /// as history even when the new assignment has removed their availability.
    pub(in crate::run_freight) fn publish(self, report: &mut Value) -> Result<(), String> {
        if self.pending {
            report["status"] = json!("paused");
        }
        if self.saved.assignment.is_some() || self.inventory.is_some() {
            let rows = report["unloading"]["inventory"]
                .as_array_mut()
                .ok_or("return has no inventory projection")?;
            let prior = rows.len();
            rows.retain(|r| r["car"].as_u64() != Some(self.car));
            if prior != rows.len() + 1 {
                return Err("return needs one prior inventory row for its car".into());
            }
            if let Some(latest) = self.inventory {
                rows.push(latest);
                rows.sort_by_key(|r| r["car"].as_u64());
            }
        }
        if self.saved.assignment.is_some() {
            let capacity = &self.report["capacity"];
            let mut rows = report["utilization"]
                .as_array_mut()
                .ok_or("missing freight utilization")?
                .iter_mut()
                .filter(|r| {
                    r["service"] == capacity["service"]
                        && r["run"]["service_day"] == capacity["day"]
                        && r["from_stop"] == capacity["from_stop"]
                });
            let row = rows.next().ok_or("missing return section")?;
            if rows.next().is_some()
                || row["booked_cars"] != capacity["prior"]
                || row["available_cars"] != capacity["available"]
            {
                return Err("return section no longer matches its reservation".into());
            }
            let prior = capacity["prior"].as_u64().ok_or("missing prior usage")?;
            let available = capacity["available"]
                .as_u64()
                .ok_or("missing prior capacity")?;
            row["booked_cars"] = json!(prior + 1);
            row["available_cars"] =
                json!(available.checked_sub(1).ok_or("return exceeded capacity")?);
        }
        report["scope"] = json!("synthetic_freight_with_one_returned_car");
        report["onward"]["cycle"] = json!("initial_shipments");
        report["terminal_service"]["cycle"] = json!("initial_shipments");
        report["returned"] = self.report;
        Ok(())
    }
}

impl Context<'_> {
    pub(in crate::run_freight) fn advance(&self, until: Tick) -> Result<View, String> {
        let mut view = View::new(self.program.car, self.input);
        if until >= self.program.decision_ms {
            view.report["car"] = json!(self.program.car.to_string());
            let facility = self.source.before(self.decision()?)?;
            if let Some(booking) = self.decide(&facility, &mut view, until)? {
                self.move_car(&mut view, booking, facility, until)?;
                view.pending |= until < self.program.retry_ms;
            }
        }
        view.report["pending"] = json!(view.pending);
        view.saved.prefix = digest((
            "returned history/v1",
            self.input,
            until,
            &view.saved,
            &view.report,
            &view.inventory,
        ))?;
        Ok(view)
    }

    fn move_car(
        &self,
        view: &mut View,
        booking: Booking,
        mut facility: UnloadingReplay,
        until: Tick,
    ) -> Result<(), String> {
        let car = booking.job.car;
        let prefix = self.onward.return_prefix(booking.job.decision.t)?;
        let first = *facility
            .releases()
            .iter()
            .find(|r| r.reported == booking.job.release)
            .ok_or("missing first customer release")?;
        let start = first.completion.placement.start;
        if !prefix.arrivals().any(|a| a == start.arrival)
            || !prefix.committed_switches().any(|s| {
                s.committed_by == start.set_out
                    && s.at == start.arrival.at
                    && s.work.set_out.contains(&car)
            })
            || prefix.roster().location(car) != Some(CarLocation::External(start.custodian))
        {
            return Err("reported empty has no guarded arrival and setout".into());
        }
        facility
            .schedule_reload(booking.job)
            .map_err(|e| format!("return loading: {e}"))?;
        facility
            .run_until(until, u64::MAX)
            .map_err(|e| format!("return load execution: {e}"))?;
        view.saved.loading = Some(facility.checkpoint().digest());
        let stock = facility.car(car).ok_or("missing return car")?;
        let prior = prefix.roster().car(car).ok_or("return lost first car")?;
        if stock.tare != prior.tare
            || stock.length != prior.length
            || first.completion.unloaded_kg != prior.load
        {
            return Err("return changed dimensions, tare or first-cycle payload".into());
        }
        view.report["equipment"] = json!({"tare_kg":stock.tare.get(), "length_mm":stock.length.get(),
            "car_type":booking.facts.car_type, "site":booking.job.site, "origin_yard":booking.facts.yard.get()});
        view.report["location"] =
            json!({"yard":booking.facts.yard.get(), "external_custodian":booking.job.custodian});
        view.report["remaining_load_kg"] = json!(stock.load.get());
        view.report["custodian"] = json!(booking.job.custodian);
        view.report["placement_event"] = json!(facility.reload_placement());
        view.report["loaded_event"] = json!(facility.reload_completion());
        view.report["occupied_spots"] = json!(facility.report().busy);
        if facility.reload_completion().is_none() {
            view.report["status"] = json!(if facility.reload_placement().is_none() {
                "assigned"
            } else {
                "loading"
            });
            return Ok(());
        }
        let shipment = booking.instruct(&facility, until)?;
        let boarding = booking.board(&shipment, self.reporter.timetable, until)?;
        view.report["shipment"] = json!(shipment.loaded.shipment().get().to_string());
        view.report["instruction_event"] = json!(shipment.loaded.instructions_by());
        view.report["readiness_event"] = json!(boarding.readiness().first().map(|r| r.event));
        view.saved.boarding = Some(boarding.checkpoint().digest());
        view.shipment = Some(shipment);
        let Some(outcome) = boarding.outcomes().first() else {
            view.report["status"] = json!("awaiting_close");
            return Ok(());
        };
        view.report["boarding_event"] = json!(outcome.close_event);
        if outcome.disposition != BoardingDisposition::Boarded {
            view.report["status"] = json!("missed_boarding");
            view.pending = false;
            return Ok(());
        }
        let roster = facility
            .into_reloaded_roster()
            .map_err(|e| format!("return custody: {e}"))?;
        let route = self.dispatch(&booking, roster, outcome.close_event)?;
        let movement = self.execute(&route, prefix, until, view)?;
        let destination = route.destination(&movement, until)?;
        view.saved.destination = Some(destination.checkpoint().digest());
        let pickup = movement
            .committed_switches()
            .find(|s| s.work.pick_up.contains(&car));
        let departure = movement
            .departures()
            .find(|d| d.car == car && d.train == route.train);
        let arrival = movement
            .arrivals()
            .find(|a| a.car == car && a.train == route.train);
        let setout = movement
            .committed_switches()
            .find(|s| s.work.set_out.contains(&car));
        if departure.is_some_and(|d| {
            pickup.as_ref().is_none_or(|s| {
                s.committed_by <= outcome.close_event
                    || s.committed_by >= d.committed_by
                    || s.at != d.at
            })
        }) || arrival.is_some_and(|a| {
            a.at != route.site.anchor || departure.is_none_or(|d| d.committed_by >= a.committed_by)
        }) {
            return Err("return custody or dated service membership changed".into());
        }
        let work = destination.report();
        let complete = destination.completions().first();
        let release = destination.releases().first();
        let next = view.shipment.as_mut().ok_or("missing return shipment")?;
        next.arrival = arrival.map(|a| a.committed_by);
        next.detention = complete.map(|c| Detention {
            placed_ms: c.placement.placed.t,
            released_ms: c.completed.t,
        });
        let observed = destination
            .car(car)
            .or_else(|| movement.roster().car(car).copied())
            .ok_or("return movement lost its car")?;
        if let Some(release) = release {
            let mut facts = booking.facts;
            facts.yard = booking.request.destination;
            facts.available_at = release.completion.completed.t;
            facts.reported_at = release.reported.t;
            view.inventory = Some(stock_row(&facts, *release, booking.job)?);
        }
        view.report["status"] = json!(if release.is_some() {
            "released_empty"
        } else if complete.is_some() {
            "empty_unreported"
        } else if work.placed != 0 {
            "unloading"
        } else if work.started != 0 {
            "spotting"
        } else if setout.is_some() {
            "set_out"
        } else if arrival.is_some() {
            "delivered"
        } else if departure.is_some() {
            "in_transit"
        } else if pickup.is_some() {
            "picked_up"
        } else {
            "boarded"
        });
        view.report["remaining_load_kg"] = json!(observed.load.get());
        view.report["location"] = match movement.roster().location(car) {
            Some(CarLocation::Train(train)) if train == route.train => {
                json!({"train":train.serial().to_string()})
            }
            Some(CarLocation::External(owner)) if owner == booking.job.custodian => {
                let yard = if setout.is_some() {
                    booking.request.destination
                } else {
                    booking.request.loading_yard
                };
                json!({"yard":yard.get(), "external_custodian":owner})
            }
            _ => return Err("return observation has no conserved car custody".into()),
        };
        view.report["occupied_spots"] = json!(work.busy);
        view.report["train"] = json!(route.train.serial().to_string());
        view.report["pickup_event"] = json!(pickup.map(|s| s.committed_by));
        view.report["departure_event"] = json!(departure.map(|d| d.committed_by));
        view.report["arrival_event"] = json!(next.arrival);
        view.report["setout_event"] = json!(setout.map(|s| s.committed_by));
        view.report["train_distance_mm"] = json!(movement.report().distance_mm.to_string());
        view.report["movement_trace"] = json!(movement.report().trace);
        view.report["destination"] = json!({"site":route.site.site, "yard":booking.request.destination.get(),
            "placed_event":destination.placements().first().map(|p| p.placed),
            "completed_event":complete.map(|c| c.completed),
            "unloaded_kg":complete.map(|c| c.unloaded_kg.get()),
            "reported_event":release.map(|r| r.reported),"trace":work.trace});
        view.pending = movement.report().pending != 0 || work.pending != 0;
        Ok(())
    }
}

fn stock_row(facts: &EmptyCar, release: EmptyRelease, job: ReloadJob) -> Result<Value, String> {
    if release.reported <= job.release
        || release.completion.placement.start.arrival.car != job.car
        || release.completion.placement.start.custodian != job.custodian
        || release.completion.unloaded_kg != job.payload
    {
        return Err("return release repeats or differs from its loaded car".into());
    }
    Ok(stock(facts))
}

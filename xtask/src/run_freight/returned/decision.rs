//! The allocation boundary accepts a delivered inventory cut and free
//! sections. No arrival forecast, terminal completion or future equipment
//! report is a substitute for the named customer's release.
use super::*;
use frr_plan_solve::{
    booking::{SectionCapacity, SectionUse, sections},
    car_order::{CarOrderBook, OrderBatch, OrderOutcome},
};

/// The reusable planner boundary for one returned car. Callers can supply
/// observed equipment and issued capacity, never a simulator or its queue.
pub(crate) struct DeliveredSupply<'a> {
    pub(crate) release: EventKey,
    pub(crate) decision: EventKey,
    pub(crate) cut: EvidenceCutId,
    pub(crate) facts: EmptyCar,
    pub(crate) dated: &'a DatedGraph,
    pub(crate) movement: usize,
    pub(crate) usage: &'a BTreeMap<Section, SectionUse>,
}

impl DeliveredSupply<'_> {
    pub(crate) fn allocate(
        self,
        requests: &[OrderRequest],
    ) -> Result<(CarOrderBook, OrderBatch), String> {
        if self.release >= self.decision
            || self.decision.phase != Phase::Decision
            || self.decision.target != self.facts.car
            || self.release.t > self.facts.reported_at
            || self.facts.reported_at > self.decision.t
            || self.facts.available_at > self.decision.t
            || requests.iter().any(|r| r.reported_at > self.decision.t)
        {
            return Err("return requires delivered release, equipment and orders".into());
        }
        let trip = self
            .dated
            .movements
            .get(self.movement)
            .ok_or("unknown return movement")?;
        if trip.from != self.facts.yard
            || requests
                .iter()
                .any(|r| r.loading_yard != trip.from || r.destination != trip.to)
        {
            return Err("return requires a local pickup and one destination".into());
        }
        let mut sections = sections(trip);
        let section = sections.next().ok_or("return service has no section")?;
        if sections.next().is_some() {
            return Err("local return requires an adjacent section".into());
        }
        let prior = self
            .usage
            .get(&section)
            .ok_or("missing dated return capacity")?;
        let available = prior
            .capacity
            .checked_sub(prior.booked)
            .ok_or("overbooked return section")?;
        // Other dated sections cannot substitute for this direct pickup.
        let capacities = self
            .usage
            .keys()
            .map(|&s| SectionCapacity {
                section: s,
                capacity: if s == section { available } else { 0 },
            })
            .collect();
        let mut book = CarOrderBook::new(
            trip.plan,
            self.cut,
            self.dated.movements.clone(),
            self.dated.transfers.clone(),
            capacities,
            vec![self.facts],
        )
        .map_err(|e| format!("return car order inputs: {e:?}"))?;
        let result = book
            .assign(requests, self.decision.t)
            .map_err(|e| format!("return allocation: {e:?}"))?;
        Ok((book, result))
    }
}

impl Context<'_> {
    pub(super) fn decision(&self) -> Result<EventKey, String> {
        let record = self
            .resolved
            .returns
            .values()
            .next()
            .ok_or("no return records")?;
        Ok(EventKey {
            t: self.program.decision_ms,
            round: 0,
            phase: Phase::Decision,
            origin: record.ack.committed_by.origin,
            target: physical::key(3, self.program.car)?,
            oseq: self.program.decision_sequence,
        })
    }

    pub(super) fn decide(
        &self,
        facility: &UnloadingReplay,
        view: &mut View,
        until: Tick,
    ) -> Result<Option<Booking>, String> {
        let program = self.program;
        let decision = self.decision()?;
        let car = decision.target;
        let requests = program.requests(&self.resolved.returns);
        view.saved.decision = Some(decision);
        view.report["decision_event"] = json!(decision);
        view.report["requested_cars"] = json!(requests.len());
        view.report["unfilled_cars"] = json!(requests.len());
        view.report["requests"] = json!(
            requests
                .iter()
                .map(|r| r.id.to_string())
                .collect::<Vec<_>>()
        );
        let Some(&release) = facility
            .releases()
            .iter()
            .find(|r| r.completion.placement.start.arrival.car == car && r.reported < decision)
        else {
            return view.unfilled("release_not_observed");
        };
        let start = release.completion.placement.start;
        view.saved.release = Some(release.reported);
        view.report["release_event"] = json!(release.reported);
        view.report["first_completion"] = json!(release.completion.completed);
        view.report["first_custodian"] = json!(start.custodian);
        let Some(mut facts) = self.source.reported_car(release)? else {
            return view.unfilled("missing_equipment");
        };
        if facts.car_type != self.resolved.initial_car_type(program.car)? {
            return Err("return equipment type differs from initial shipment".into());
        }
        if let Some(newer) = &program.updated_inventory {
            let next = newer.facts()?;
            if next.reported_at <= decision.t {
                if next.car != car
                    || next.yard != facts.yard
                    || next.car_type != facts.car_type
                    || next.reported_at <= facts.reported_at
                {
                    return Err("conflicting or stale return inventory report".into());
                }
                facts = next;
                view.inventory = Some(super::view::stock(&facts));
            } else if next.reported_at <= until {
                return Err("post-decision stock changes require a new allocation cut".into());
            }
        }
        if start.site != program.site
            || requests
                .iter()
                .any(|r| r.site != start.site || r.loading_yard != facts.yard)
        {
            return view.unfilled("wrong_site");
        }
        if facts.reported_at > decision.t || facts.available_at > decision.t {
            return view.unfilled("not_available");
        }
        if !self.source.drained(facility) || self.at_decision.pending() != 0 {
            return view.unfilled("earlier_work_pending");
        }
        let train = physical::key(2, program.train)?;
        if self.onward.script.runs.iter().any(|run| run.train == train)
            || self
                .resolved
                .empty_resources
                .as_ref()
                .is_some_and(|empty| empty.script.runs.iter().any(|run| run.train == train))
        {
            return view.unfilled("train_already_used");
        }
        let dated = self.reporter.dated;
        let mut services = dated
            .movements
            .iter()
            .enumerate()
            .filter(|(i, _)| dated.labels[*i] == program.service);
        let Some((index, movement)) = services.next() else {
            return view.unfilled("service_unavailable");
        };
        if services.next().is_some()
            || movement.from != facts.yard
            || requests.iter().any(|r| r.destination != movement.to)
            || movement.carrier != start.custodian
            || u64::from(movement.carrier.get()) != decision.origin.serial()
        {
            return Err("ambiguous return service or inconsistent lane or custody".into());
        }
        let section = sections(movement)
            .next()
            .ok_or("return service has no section")?;
        let usage = self.at_decision.book().utilization();
        let prior = usage.get(&section).ok_or("missing dated return capacity")?;
        let available = prior
            .capacity
            .checked_sub(prior.booked)
            .ok_or("overbooked return section")?;
        view.report["capacity"] = json!({"service":program.service, "day": section.run.date.get(),
            "from_stop":section.from_stop, "issued":prior.capacity, "prior":prior.booked,
            "available":available, "reserved":0});
        let cut = digest((
            "returned allocation/v1",
            self.input,
            decision,
            self.at_decision.state_digest(),
            facility.checkpoint().digest(),
            release.reported,
        ))?;
        let (mut book, result) = super::DeliveredSupply {
            release: release.reported,
            decision,
            cut: EvidenceCutId::from_digest(cut),
            facts: facts.clone(),
            dated,
            movement: index,
            usage,
        }
        .allocate(&requests)?;
        let rows = |orders: &[frr_plan_solve::car_order::OrderResult]| {
            Value::Array(orders.iter().map(|r| self.reporter.order(r)).collect())
        };
        view.report["orders"] = rows(&result.orders);
        let reserved = result.utilization[&section].booked;
        view.report["capacity"]["reserved"] = json!(reserved);
        if until >= program.retry_ms {
            let owner = book.assigned_order(car);
            let retry = book
                .assign(&requests, program.retry_ms)
                .map_err(|e| format!("return retry: {e:?}"))?;
            if retry.orders.len() != requests.len()
                || retry.orders.iter().any(|r| !r.replayed)
                || retry.utilization != result.utilization
                || book.assigned_order(car) != owner
            {
                return Err("return retry did not preserve reservations".into());
            }
            view.report["retry"] = json!({"at_ms":program.retry_ms,
                "orders":rows(&retry.orders), "reserved":retry.utilization[&section].booked});
        }
        let mut selected = None;
        for row in result.orders {
            let OrderOutcome::Planned { assignments, .. } = row.outcome else {
                return Err("acknowledged return was not observable at its decision".into());
            };
            for assignment in assignments {
                if selected.replace((row.request, assignment)).is_some() {
                    return Err("one reported empty was assigned twice".into());
                }
            }
        }
        let Some((request, assignment)) = selected else {
            if reserved != 0 || book.assigned_order(car).is_some() {
                return Err("unfilled return used a car or section".into());
            }
            let reason = match (&facts.stock, &facts.mechanical) {
                (StockState::Assigned, _) => "already_assigned",
                (StockState::Loaded, _) => "not_empty",
                (_, MechanicalDisposition::RepairOnly) => "repair_only",
                (_, MechanicalDisposition::Held) => "held",
                (_, MechanicalDisposition::Unresolved) => "mechanical_unknown",
                _ if !facts.may_serve.contains(&start.site) => "site_not_permitted",
                _ if available == 0 => "no_capacity",
                _ => "no_feasible_departure",
            };
            return view.unfilled(reason);
        };
        if reserved != 1
            || available == 0
            || assignment.car != car
            || assignment.empty.is_some()
            || assignment.loading_handoff.is_some()
            || book.assigned_order(car) != Some(request.id)
            || !matches!(assignment.loaded.witnesses.as_slice(), [w] if w.movement == index)
        {
            return Err("allocation did not reserve precisely the named return".into());
        }
        let record = *self
            .resolved
            .returns
            .values()
            .find(|r| r.order.shipment == request.shipment)
            .ok_or("allocation is missing its shipment")?;
        if !record.order.window().contains(assignment.loaded_ready)
            || !record
                .quote
                .terms
                .service_window
                .contains(assignment.loaded.trip.planned_delivery)
        {
            return Err("return would violate the shipper windows".into());
        }
        let job = ReloadJob {
            source: facility.input_digest(),
            assignment: digest((
                cut,
                record.ack.order,
                assignment.loaded.receipt.itinerary,
                request.id,
                car,
                assignment.loading_start,
                assignment.loaded_ready,
            ))?,
            car,
            site: start.site,
            custodian: start.custodian,
            release: release.reported,
            decision,
            placed_at: assignment.loading_start,
            ready_at: assignment.loaded_ready,
            payload: Kg::new(program.payload_kg),
        };
        view.saved.assignment = Some(job.assignment);
        view.report["assignment"] = json!(job.assignment);
        view.report["winner"] = json!(request.id.to_string());
        view.report["unfilled_cars"] = json!(requests.len() - 1);
        view.inventory = None;
        Ok(Some(Booking {
            job,
            facts,
            assignment,
            request,
            movement: movement.clone(),
            record,
        }))
    }
}

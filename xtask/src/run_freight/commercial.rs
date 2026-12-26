//! Resolve the synthetic shipper channel before planning. Only successful
//! orders can supply loaded releases. Each visible transcript is a prefix.
mod collections;
pub(super) mod crew_pay;
mod fuel;
mod supply;
pub(super) mod terminal_handling;

use super::{
    input::{Batch, Request},
    *,
};
use frr_core::{
    key::{EntityKindRegistry, EventKey, PartyId, Phase, RailroadId, RfqId},
    time::{ScenarioEpoch, TickInterval},
};
use frr_econ::{
    Refusal,
    billing::{CompletedWork, Delivery, Detention, invoice},
    notice::{Contact, ContactKind, NoticeChange},
    pricing::{RateBasis, RateCard, price_episode},
    quote::{Rfq, Terms},
    shipment::{Book, CarRequest, ShipmentRecord},
};
use frr_ledger::{Management, Recognition, project};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    carrier: RailroadId,
    offers: Vec<Offer>,
    orders: Vec<Order>,
    #[serde(default)]
    loads: Vec<Load>,
    pub(super) supply: Option<supply::Supply>,
    #[serde(default)]
    management: Management,
    cash_floor_cents: Option<i64>,
    #[serde(default)]
    collections: Vec<collections::Instruction>,
    crew_pay: Option<crew_pay::Terms>,
    fuel: Option<fuel::Terms>,
    terminal_handling: Option<terminal_handling::Terms>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Offer {
    rfq: Rfq,
    terms: Terms,
    released_ms: Tick,
    rate: RateCard,
    change: Option<NoticeChange>,
    response: Option<Response>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Response {
    shipper: PartyId,
    at_ms: Tick,
    cars: u16,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Order {
    request: u64,
    rfq: RfqId,
    shipper: PartyId,
    at_ms: Tick,
    sequence: u64,
    window: TickInterval,
    count: u16,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Load {
    shipper: PartyId,
    request: u64,
    car: u64,
    promise: u64,
    priority: u32,
    released_ms: Tick,
    ready_ms: Tick,
    promised_delivery_ms: Tick,
    #[serde(default)]
    work: Vec<CompletedWork>,
    detention: Option<Detention>,
}

#[derive(Default)]
pub(super) struct Resolved {
    events: Vec<(Tick, Value)>,
    records: BTreeMap<(PartyId, u64), ShipmentRecord>,
    // One shipper book, two supply cuts. Never present the later requests
    // to the opening pool or overwrite its car-keyed load bindings.
    pub(super) returns: BTreeMap<(PartyId, u64), ShipmentRecord>,
    return_car: Option<u64>,
    rates: BTreeMap<RfqId, usize>,
    cars: BTreeMap<EntityKey, usize>,
    loaded: BTreeMap<u64, frr_econ::shipment::instructions::LoadedCar>,
    pub(super) pool: BTreeSet<u64>,
    pub(super) releases: BTreeMap<u64, Tick>,
    pub(super) empty_supply_until: Option<Tick>,
    pub(super) empty_resources: Option<super::resources::EmptyPhase>,
}

pub(super) struct Actual<'a> {
    pub(super) physical: Option<&'a physical::Prepared>,
    pub(super) final_legs: Option<&'a BTreeMap<Digest, Option<EventKey>>>,
    pub(super) crews: Option<crew_pay::Actual<'a>>,
    pub(super) fuel: Option<&'a super::fuel::View>,
    pub(super) terminal_handling: Option<terminal_handling::Actual<'a>>,
    // Every configured customer-work car has a key, even before its release.
    // None means unloading has not committed at this observation horizon.
    pub(super) detention: Option<&'a BTreeMap<EntityKey, Option<Detention>>>,
    pub(super) returned: Option<&'a returned::Shipment>,
}

impl Program {
    pub(super) fn fuel_period_ends(&self) -> Vec<Tick> {
        self.management
            .close_ms
            .iter()
            .copied()
            .map(Tick::new)
            .collect()
    }

    pub(super) fn resolve(
        &mut self,
        epoch: ScenarioEpoch,
        batches: &mut Vec<Batch>,
        physical: Option<&super::physical::Scenario>,
        continuation: Option<&returned::Program>,
    ) -> Result<Resolved, String> {
        if self.fuel.is_some() && !physical.is_some_and(super::physical::Scenario::has_fuel) {
            return Err("commercial fuel pricing requires physical fuel execution".into());
        }
        if self.terminal_handling.is_some() && physical.is_none() {
            return Err("terminal handling requires physical execution".into());
        }
        if self.crew_pay.is_some()
            && !physical
                .map(super::physical::Scenario::executes_crew_duties)
                .transpose()?
                .unwrap_or(false)
        {
            return Err("crew pay requires executed physical crew duties".into());
        }
        let mut out = Resolved::default();
        let mut book = Book::new(self.carrier);
        let mut released = BTreeMap::new();
        let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
        let desk = EntityKey::new_checked(
            registry.kind(6).map_err(|e| e.to_string())?,
            u64::from(self.carrier.get()),
        )
        .map_err(|e| e.to_string())?;

        for (index, offer) in self.offers.iter().enumerate() {
            let rfq = offer.rfq;
            if out.rates.insert(rfq.id, index).is_some() {
                return Err("commercial RFQ identity is repeated".into());
            }
            if offer.released_ms < rfq.delivered_ms
                || offer
                    .response
                    .as_ref()
                    .is_some_and(|r| r.at_ms < offer.released_ms)
            {
                return Err("commercial messages precede their source".into());
            }
            out.events
                .push((rfq.delivered_ms, json!({"kind":"rfq","request":rfq})));
            let notice = offer
                .change
                .clone()
                .map(|mut change| {
                    change.contacts.push(Contact {
                        party: rfq.shipper,
                        kind: ContactKind::Request,
                        at_ms: rfq.delivered_ms,
                    });
                    change.evaluate(epoch, offer.released_ms)
                })
                .transpose()
                .map_err(|e| e.to_string())?;
            let decision = if notice.as_ref().is_some_and(|row| !row.allowed) {
                Err(Refusal::NoAuthority)
            } else {
                book.release_sim(rfq, offer.terms, &offer.rate, offer.released_ms)
            };
            match decision {
                Err(reason) => {
                    out.events.push((offer.released_ms,json!({"kind":"quote_refused","rfq":rfq.id,
                        "reason":reason,"notice":notice,"gaps":price_episode(&offer.rate,None).gaps})));
                }
                Ok(quote) => {
                    released.insert(rfq.id, quote);
                    out.events.push((
                        offer.released_ms,
                        json!({"kind":"quote","offer":quote,
                        "pricing":price_episode(&offer.rate,None),"notice":notice}),
                    ));
                    if let Some(response) = &offer.response {
                        let reply = match book.accept(
                            quote.id,
                            response.shipper,
                            response.at_ms,
                            response.cars,
                        ) {
                            Ok(accepted) => json!({"kind":"accepted","acceptance":accepted}),
                            Err(reason) => {
                                json!({"kind":"acceptance_refused","quote":quote.id,"reason":reason})
                            }
                        };
                        out.events.push((response.at_ms, reply));
                    }
                }
            }
        }

        // Explicit decision sequences break same-tick ties and keep IDs
        // independent of JSON array order, reroutes and checkpoint boundaries.
        let mut orders: Vec<_> = self.orders.iter().collect();
        orders.sort_unstable_by_key(|o| (o.at_ms, o.sequence));
        let mut sequences = BTreeSet::new();
        for o in orders {
            if !sequences.insert(o.sequence) {
                return Err("commercial decision sequence is repeated".into());
            }
            let event = EventKey {
                t: o.at_ms,
                round: 0,
                phase: Phase::Decision,
                origin: desk,
                target: desk,
                oseq: o.sequence,
            };
            let result = released
                .get(&o.rfq)
                .filter(|q| q.released_ms <= o.at_ms)
                .ok_or(Refusal::NoAuthority)
                .and_then(|q| {
                    book.order(
                        o.shipper,
                        CarRequest {
                            id: o.request,
                            quote: q.id,
                            lane: q.rfq.lane,
                            count: o.count,
                            window: o.window,
                        },
                        event,
                    )
                });
            let reply = match result {
                Ok(record) => {
                    let retry = out.records.insert((o.shipper, o.request), record).is_some();
                    json!({"kind":"order_ack","ack":record.ack,"retry":retry,"quote":record.quote.id,
                        "remaining_cars":book.remaining(record.quote.id),
                        "order":{"site":record.order.site,"car_type":record.order.car_type,"count":record.order.count,
                                 "window":record.order.window(),"shipment":record.order.shipment.get().to_string(),"id":record.order.id.0}})
                }
                Err(reason) => {
                    json!({"kind":"order_refused","request":o.request,"shipper":o.shipper,"reason":reason})
                }
            };
            out.events.push((o.at_ms, reply));
        }
        if let Some(plan) = continuation {
            let issue = plan
                .decision_sequence
                .checked_add(1)
                .ok_or("return sequence exhausted")?;
            if sequences.contains(&plan.decision_sequence) || sequences.contains(&issue) {
                return Err("return desk sequence reuses a commercial event".into());
            }
            plan.admit(self.carrier, &mut out.records, &mut out.returns)?;
            out.return_car = Some(plan.car);
        }
        if let Some(supply) = &self.supply {
            if !self.loads.is_empty() {
                return Err(
                    "optimized supply cannot be mixed with authored commercial loads".into(),
                );
            }
            self.loads = supply.compile(&mut out, epoch, physical, &self.fuel_period_ends())?;
        }
        out.events.sort_by_key(|(at, _)| *at);
        let mut unfilled = out
            .records
            .iter()
            .map(|(key, r)| (*key, r.order.count))
            .collect::<BTreeMap<_, _>>();
        let minted = out
            .records
            .values()
            .chain(out.returns.values())
            .map(|r| r.order.shipment)
            .collect::<BTreeSet<_>>();
        for row in batches.iter().flat_map(|b| &b.requests) {
            if out.pool.contains(&row.release.car) {
                return Err("authored release reuses a reserved pool car".into());
            }
            if minted.contains(&row.release.car_facts()?.shipment) {
                return Err("authored release reuses a commercial shipment".into());
            }
        }
        let kind = registry.kind(3).map_err(|e| e.to_string())?;
        for (index, load) in self.loads.iter().enumerate() {
            let key = (load.shipper, load.request);
            let record = out.records.get(&key).ok_or_else(|| {
                format!(
                    "car {} has no acknowledged commercial order for request {}",
                    load.car, load.request
                )
            })?;
            let remaining = unfilled.get_mut(&key).expect("one balance per order");
            *remaining = remaining
                .checked_sub(1)
                .ok_or("more loads than ordered cars")?;
            if load.ready_ms < record.ack.committed_by.t
                || load.ready_ms > load.released_ms
                || !record.order.window().contains(load.ready_ms)
                || !record.order.window().contains(load.released_ms)
                || load.promised_delivery_ms < load.released_ms
                || !record
                    .quote
                    .terms
                    .service_window
                    .contains(load.promised_delivery_ms)
            {
                return Err(format!(
                    "car {} release or promise outside the accepted windows",
                    load.car
                ));
            }
            let car = EntityKey::new_checked(kind, load.car).map_err(|e| e.to_string())?;
            if out.cars.insert(car, index).is_some() {
                return Err(format!(
                    "car {} assigned to multiple commercial loads",
                    load.car
                ));
            }
            let release = if self.supply.is_some() {
                let loaded = out
                    .loaded
                    .get(&load.car)
                    .ok_or("missing admitted instructions")?;
                let checked = loaded.released(frr_plan::schema::ServicePromiseId(load.promise));
                if loaded.order() != record.ack.order
                    || checked.car != car
                    || checked.shipment != record.order.shipment
                {
                    return Err("loaded release differs from assigned shipment".into());
                }
                out.releases.insert(load.car, loaded.released_ms());
                Release {
                    car: checked.car.serial(),
                    shipment: checked.shipment.get(),
                    promise: checked.promise.0,
                    origin: checked.origin.get(),
                    destination: checked.destination.get(),
                    ready_ms: checked.ready.get(),
                }
            } else {
                let lane = record.quote.rfq.lane;
                Release {
                    car: load.car,
                    shipment: record.order.shipment.get(),
                    promise: load.promise,
                    origin: lane.origin,
                    destination: lane.destination,
                    ready_ms: load.ready_ms.get(),
                }
            };
            batches.push(Batch {
                at_ms: load.released_ms.get(),
                requests: vec![Request {
                    priority: load.priority,
                    release,
                    promised_delivery_ms: load.promised_delivery_ms.get(),
                }],
            });
        }
        if let Some(plan) = continuation
            && (!out.loaded.contains_key(&plan.car)
                || self.loads.iter().any(|load| {
                    plan.orders
                        .iter()
                        .any(|order| order.promise == load.promise)
                }))
        {
            return Err("return requires an existing loaded car and distinct promises".into());
        }
        collections::validate(self, &out)?;
        Ok(out)
    }
}

impl Resolved {
    pub(super) fn initial_car_type(&self, car: u64) -> Result<u32, String> {
        let first = self
            .loaded
            .get(&car)
            .ok_or("missing initial shipping instruction")?;
        self.records
            .values()
            .find(|r| r.ack.order == first.order() && r.order.shipment == first.shipment())
            .map(|r| r.order.car_type)
            .ok_or_else(|| "missing initial equipment order".into())
    }

    pub(super) fn report(
        &self,
        program: &Program,
        session: &FreightSession,
        dated: &DatedGraph,
        actual: Actual<'_>,
        until: Tick,
    ) -> Result<Value, String> {
        let events: Vec<_> = self
            .events
            .iter()
            .take_while(|(t, _)| *t <= until)
            .map(|(at, event)| json!({"at_ms":at,"message":event}))
            .collect();
        // The seller on this through-rate scenario must be the carrier
        // originating the movement. A recovery may change later carriers.
        for decision in session.decisions() {
            let SessionDecision::Release { plan, .. } = decision else {
                continue;
            };
            for booking in &plan.bookings {
                let car = booking.request.release.car;
                if self.cars.contains_key(&car)
                    && let BookingOutcome::Booked(trip) = &booking.outcome
                    && let Some(first) = trip.witnesses.first()
                    && dated.movements[first.movement].carrier != program.carrier
                {
                    return Err(format!(
                        "car {} origin carrier differs from quote",
                        car.serial()
                    ));
                }
            }
        }
        let mut cars = Vec::new();
        let mut charges = Vec::new();
        let mut gaps = Vec::new();
        let mut recognized = Vec::new();
        let mut total = 0_i64;
        let mut ids = BTreeSet::new();
        let mut detention_pending = false;
        let mut bills = Vec::new();
        for (&car, &index) in &self.cars {
            let load = &program.loads[index];
            let physical_detention = actual.detention.and_then(|rows| rows.get(&car));
            if physical_detention.is_some() && load.detention.is_some() {
                return Err(format!(
                    "car {} authored detention conflicts with physical unloading",
                    load.car
                ));
            }
            if load.released_ms > until {
                continue;
            }
            let record = &self.records[&(load.shipper, load.request)];
            let card = &program.offers[self.rates[&record.quote.rfq.id]].rate;
            let completed_detention = physical_detention
                .copied()
                .flatten()
                .filter(|d| d.released_ms <= until);
            let detention = if physical_detention.is_some() {
                if card.demurrage.is_some() {
                    detention_pending |= completed_detention.is_none();
                    completed_detention
                } else {
                    None
                }
            } else {
                load.detention
            };
            if let Some(source) = actual.physical {
                let weight = source.source.script.roster.car(car).map(|c| c.load.get());
                let Some(kg) = weight.filter(|&kg| kg > 0) else {
                    return Err(format!("commercial car {} is missing or empty", load.car));
                };
                if self
                    .loaded
                    .get(&load.car)
                    .is_some_and(|l| l.load_kg() != kg)
                {
                    return Err(
                        "physical payload differs from accepted shipping instructions".into(),
                    );
                }
                if let Some(RateBasis::PerTon { weight_kg, .. }) = card.linehaul
                    && u64::from(weight_kg) != kg
                {
                    return Err(format!(
                        "car {} billed weight differs from payload",
                        load.car
                    ));
                }
            }
            let active = session.book().active(car);
            if active.is_some_and(|trip| {
                trip.trip.shipment != record.order.shipment || trip.trip.promise.0 != load.promise
            }) {
                return Err(
                    "commercial order lost its shipment or promise during execution".into(),
                );
            }
            let itinerary = active.map(|trip| trip.receipt.itinerary);
            let event = itinerary.and_then(|id| actual.final_legs?.get(&id).copied().flatten());
            let mut row = json!({"car":load.car.to_string(),"shipment":record.order.shipment.get().to_string(),
                "order":record.ack.order,"request":load.request,"promise":load.promise.to_string(),
                "quote":record.quote.id,"itinerary":itinerary,"arrival":event,"released_ms":load.released_ms,
                "instruction":self.loaded.get(&load.car)});
            if physical_detention.is_some() {
                row["detention"] = json!({
                    "basis":"committed_physical_placement_and_unloading_completion",
                    "episode":completed_detention
                });
            }
            cars.push(row);
            let Some(arrival) = event else { continue };
            let trip = active.expect("arrival is joined through the active itinerary");
            let delivery = Delivery {
                shipment: trip.trip.shipment,
                car: load.car,
                revision: trip.trip.revision,
                itinerary: trip.receipt.itinerary,
                arrival,
            };
            let bill = invoice(record, card, delivery, &load.work, detention, until)?;
            bills.push((load.car, record, bill));
        }
        if let Some(next) = actual.returned {
            let record = self
                .returns
                .get(&next.key)
                .ok_or("unacknowledged return order")?;
            let load = &next.loaded;
            let car = load.car().serial();
            if self.return_car != Some(car)
                || load.order() != record.ack.order
                || load.shipment() != record.order.shipment
            {
                return Err("returned car lost its order or shipment".into());
            }
            let card = &program.offers[self.rates[&record.quote.rfq.id]].rate;
            if let Some(RateBasis::PerTon { weight_kg, .. }) = card.linehaul
                && u64::from(weight_kg) != load.load_kg()
            {
                return Err("return billed weight differs from payload".into());
            }
            cars.push(json!({
                "car":car.to_string(), "shipment":load.shipment().get().to_string(),
                "order":load.order(), "request":next.key.1, "promise":next.promise.to_string(),
                "quote":record.quote.id, "itinerary":next.itinerary, "arrival":next.arrival,
                "released_ms":load.released_ms(), "instruction":load, "assignment":next.assignment,
                "detention":{"basis":"committed_physical_placement_and_unloading_completion",
                    "episode":next.detention}
            }));
            if let Some(arrival) = next.arrival {
                let delivery = Delivery {
                    shipment: load.shipment(),
                    car,
                    revision: next.revision,
                    itinerary: next.itinerary,
                    arrival,
                };
                let detention = card.demurrage.as_ref().and(next.detention);
                detention_pending |= card.demurrage.is_some() && detention.is_none();
                bills.push((
                    car,
                    record,
                    invoice(record, card, delivery, &[], detention, until)?,
                ));
            }
        }
        for (car, record, bill) in bills {
            for gap in bill.gaps {
                gaps.push(
                    json!({"car":car,"shipment":record.order.shipment.get().to_string(),"gap":gap}),
                );
            }
            for charge in bill.charges {
                if !ids.insert(charge.charge) {
                    return Err("duplicate commercial charge identity".into());
                }
                let cents = i64::try_from(charge.line.amount_cents)
                    .map_err(|_| "charge exceeds management cents")?;
                total = total
                    .checked_add(cents)
                    .ok_or("commercial earnings overflow")?;
                if cents != 0 {
                    recognized.push(Recognition {
                        leg: charge.leg.clone(),
                        party: charge.payer.get().to_string(),
                        family: charge.line.code.as_str().to_owned(),
                        at_ms: charge.earned_ms.get(),
                        cents,
                    });
                }
                charges.push(charge);
            }
        }
        let payroll = program
            .crew_pay
            .as_ref()
            .map(|terms| terms.recognize(program.carrier, actual.crews, until, &mut recognized))
            .transpose()?;
        let fuel = program
            .fuel
            .as_ref()
            .map(|terms| {
                terms.recognize(
                    program.carrier,
                    actual.fuel,
                    &program.fuel_period_ends(),
                    until,
                    &mut recognized,
                )
            })
            .transpose()?;
        let handling = program
            .terminal_handling
            .as_ref()
            .map(|terms| {
                terms.recognize(
                    program.carrier,
                    actual.physical,
                    actual.terminal_handling,
                    until,
                    &mut recognized,
                )
            })
            .transpose()?;
        let mut ledger = std::borrow::Cow::Borrowed(&program.management);
        let collections = collections::realize(&program.collections, &charges, until, &mut ledger)?;
        let management = project(&ledger, &recognized, until.get())?;
        let pending = detention_pending
            || payroll.as_ref().is_some_and(|pay| pay.pending)
            || fuel.as_ref().is_some_and(|fuel| fuel.pending)
            || handling.as_ref().is_some_and(|expense| expense.pending)
            || self.events.last().is_some_and(|(t, _)| *t > until)
            || program.loads.iter().any(|l| {
                l.released_ms > until
                    || l.detention.is_some_and(|d| d.released_ms > until)
                    || l.work.iter().any(|w| w.at_ms > until)
            })
            || ledger.settlements.iter().any(|row| match row {
                frr_ledger::Settlement::CashMoved { at_ms, .. }
                | frr_ledger::Settlement::CashApplied { at_ms, .. }
                | frr_ledger::Settlement::WriteOff { at_ms, .. }
                | frr_ledger::Settlement::Correction { at_ms, .. } => *at_ms > until.get(),
            })
            || program
                .management
                .close_ms
                .last()
                .is_some_and(|&ms| ms > until.get());
        let freight_priced = gaps.is_empty();
        let mut report = json!({"scope":"synthetic_through_rate_at_destination_terminal","currency":"USD",
            "pending":pending,"events":events,"released_cars":cars,"charges":charges,"pricing_gaps":gaps,
            "recognized_cents":total,"management":management});
        if let Some(floor) = program.cash_floor_cents {
            report["liquidity"] = json!(management.liquidity(floor)?);
        }
        if !program.collections.is_empty() {
            report["collections"] = Value::Array(collections);
        }
        if let Some(fuel) = &fuel {
            report["recognized_modeled_fuel_cost_cents"] = json!(fuel.cost_cents);
            report["revenue_less_modeled_fuel_cost_cents"] = if fuel.complete && freight_priced {
                fuel.cost_cents
                    .map(|cost| total.checked_sub(cost).ok_or("fuel margin overflow"))
                    .transpose()?
                    .map_or(Value::Null, |amount| json!(amount))
            } else {
                Value::Null
            };
            if let Some(payroll) = &payroll {
                report["revenue_less_crew_and_modeled_fuel_cost_cents"] =
                    if fuel.complete && payroll.complete && freight_priced {
                        fuel.cost_cents
                            .map(|cost| {
                                total
                                    .checked_sub(payroll.cost_cents)
                                    .and_then(|margin| margin.checked_sub(cost))
                                    .ok_or("crew and fuel margin overflow")
                            })
                            .transpose()?
                            .map_or(Value::Null, |amount| json!(amount))
                    } else {
                        Value::Null
                    };
            }
            report["fuel"] = fuel.report.clone();
        }
        if handling.is_some() || fuel.is_some() {
            let other_cost = handling
                .as_ref()
                .map_or(0, |expense| expense.cost_cents)
                .checked_add(payroll.as_ref().map_or(0, |pay| pay.cost_cents))
                .ok_or("recorded operating costs overflow")?;
            let operating_cost = match &fuel {
                Some(fuel) => fuel
                    .cost_cents
                    .map(|cost| {
                        other_cost
                            .checked_add(cost)
                            .ok_or("recorded operating costs overflow")
                    })
                    .transpose()?,
                None => Some(other_cost),
            };
            let mut scope = Vec::new();
            if program.crew_pay.is_some() {
                scope.push("actual_crew_pay");
            }
            if handling.is_some() {
                scope.push("contracted_terminal_handling");
            }
            if fuel.is_some() {
                scope.push("modeled_powered_head_fuel");
            }
            report["recognized_operating_cost_cents"] = json!(operating_cost);
            report["operating_cost_scope"] = json!(scope);
            report["revenue_less_recorded_operating_cost_cents"] =
                if handling.as_ref().is_none_or(|expense| expense.complete)
                    && payroll.as_ref().is_none_or(|pay| pay.complete)
                    && fuel.as_ref().is_none_or(|fuel| fuel.complete)
                    && freight_priced
                {
                    operating_cost
                        .map(|cost| total.checked_sub(cost).ok_or("margin overflow"))
                        .transpose()?
                        .map_or(Value::Null, |margin| json!(margin))
                } else {
                    Value::Null
                };
        }
        if let Some(handling) = handling {
            report["recognized_terminal_handling_cost_cents"] = json!(handling.cost_cents);
            report["terminal_handling"] = handling.report;
        }
        if let Some(payroll) = payroll {
            report["recognized_crew_cost_cents"] = json!(payroll.cost_cents);
            report["revenue_less_crew_cost_cents"] = if payroll.complete && freight_priced {
                json!(
                    total
                        .checked_sub(payroll.cost_cents)
                        .ok_or("margin overflow")?
                )
            } else {
                Value::Null
            };
            report["crew_pay"] = payroll.report;
        }
        Ok(report)
    }
}

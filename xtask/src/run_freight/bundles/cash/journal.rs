//! Construct recognitions and distinct cash events from dated, incurred
//! obligations and actual unloads. A reservation never reaches invoicing.
use super::*;
use frr_econ::pricing::Service;

#[derive(Deserialize)]
pub(super) struct CompletedDay {
    pub input: Value,
    case: Arm,
    horizon_ms: i64,
    accounts: Vec<Customer>,
    delivered: Vec<u64>,
    deliveries: Vec<Delivery>,
    backlog: BTreeMap<u64, String>,
    obligations: Expenses,
    refusals: Vec<Value>,
}

#[derive(Deserialize)]
struct Expenses {
    unit: String,
    opening: u64,
    follow_on_opening: u64,
    cash: u64,
    follow_on_cash: u64,
    unpaid: u64,
    entries: Vec<Work>,
}

#[derive(Deserialize)]
struct Work {
    id: String,
    service: String,
    kind: String,
    orders: Vec<u64>,
    quantity: u64,
    at_ms: i64,
    amount_cents: u64,
    cleared: bool,
    source: Value,
}

#[derive(Deserialize)]
struct Delivery {
    source: Customer,
    car: Option<u64>,
    unloaded_kg: Option<u64>,
    setout: Option<Value>,
    service: String,
    settlement_eligible: bool,
    placed: Value,
    completed: Value,
}

#[derive(Serialize)]
pub(super) struct Leg {
    pub recognition: Recognition,
    pub orders: Vec<u64>,
    pub source: Value,
}

#[derive(Serialize)]
pub(super) struct Flow {
    pub leg: String,
    pub event: Settlement,
}

#[derive(Serialize)]
pub(super) struct Gap {
    pub at_ms: i64,
    pub order: u64,
    pub customer: u64,
    pub reason: Value,
}

#[derive(Serialize)]
pub(super) struct Journal {
    pub opening_cents: i64,
    pub legs: Vec<Leg>,
    pub flows: Vec<Flow>,
    pub invoices: Vec<Value>,
    pub delivered: BTreeSet<u64>,
    pub unperformed: BTreeMap<u64, String>,
    pub gaps: Vec<Gap>,
    pub refusals: Vec<Value>,
    pub intervention_cents: i64,
    #[serde(skip)]
    identities: BTreeSet<String>,
}

fn at(event: &Value) -> Result<i64, String> {
    event["t"]
        .as_i64()
        .ok_or_else(|| "settlement needs a committed event".into())
}

impl Delivery {
    fn bind_work(&self, work: &[Work]) -> Result<(), String> {
        let order = self.source.order;
        if self.car.is_none() {
            return Err("physical delivery lacks a named car".into());
        }
        if self.unloaded_kg.is_none_or(|kg| kg == 0) {
            return Err(format!("missing unloaded payload for order {order}"));
        }
        let setout = self.setout.as_ref().ok_or("missing delivery setout")?;
        if at(setout)? >= at(&self.placed)? {
            return Err(format!("late setout for order {order}"));
        }
        for (kind, event) in [("setout", setout), ("unload", &self.completed)] {
            let mut matches = work.iter().filter(|w| {
                w.kind == kind && w.service == self.service && w.orders.contains(&order)
            });
            let row = matches
                .next()
                .ok_or_else(|| format!("missing {kind} for order {order}"))?;
            if matches.next().is_some()
                || row.at_ms != at(event)?
                || &row.source != event
                || usize::try_from(row.quantity).ok() != Some(row.orders.len())
                || (kind == "unload" && row.quantity != 1)
            {
                return Err(format!("unmatched {kind} for order {order} at {}", row.id));
            }
        }
        Ok(())
    }

    fn price(
        &self,
        contract: &Contract,
        start: i64,
        end: i64,
    ) -> Result<frr_econ::pricing::PricedCar, String> {
        let order = self.source.order;
        let mut rate = contract.rate.clone();
        // A minimum or a rounded tonne can hide an incorrect billed load.
        if let Some(RateBasis::PerTon { weight_kg, .. }) = rate.linehaul
            && self.unloaded_kg != Some(u64::from(weight_kg))
        {
            return Err(format!("order {order} billed weight differs from payload"));
        }
        // Each delivered car has one destination switch. A quoted quantity
        // alone cannot establish storage, lifts or other handling. Keep the
        // signed terms intact and let price_episode report missing evidence.
        for term in &mut rate.accessorials {
            if term.kind != Service::Switching || self.setout.is_none() {
                term.units = None;
            } else if term.units.is_some_and(|units| units != 1) {
                return Err(format!("order {order} switching units differ from setout"));
            }
        }
        Ok(price_episode(&rate, Some((start, end))))
    }
}

impl Journal {
    fn open(opening_cents: i64) -> Self {
        Self {
            opening_cents,
            legs: vec![],
            flows: vec![],
            invoices: vec![],
            delivered: BTreeSet::new(),
            unperformed: BTreeMap::new(),
            gaps: vec![],
            refusals: vec![],
            intervention_cents: 0,
            identities: BTreeSet::new(),
        }
    }

    fn post(
        &mut self,
        recognition: Recognition,
        orders: &[u64],
        source: Value,
    ) -> Result<(), String> {
        if !self.identities.insert(recognition.leg.clone())
            || source.is_null()
            || recognition.cents == 0
            || orders.iter().collect::<BTreeSet<_>>().len() != orders.len()
        {
            return Err(format!(
                "duplicate, empty or unbound leg {}",
                recognition.leg
            ));
        }
        self.legs.push(Leg {
            recognition,
            orders: orders.to_vec(),
            source,
        });
        Ok(())
    }

    fn flow(&mut self, leg: &str, event: Settlement) {
        self.flows.push(Flow {
            leg: leg.into(),
            event,
        });
    }

    /// The first split receipt has one cent reapplied after a correction.
    /// Neither the correction nor either application moves a cent of cash.
    fn settle(
        &mut self,
        leg: &str,
        party: &str,
        amount: i64,
        at_ms: i64,
        correct: bool,
        until: i64,
    ) -> Result<(), String> {
        if at_ms > until || amount == 0 {
            return Ok(());
        }
        let transfer = format!("cash/{leg}/{at_ms}");
        let id = format!("apply/{leg}/{at_ms}");
        let magnitude = amount.checked_abs().ok_or("cash magnitude overflow")?;
        self.flow(
            leg,
            Settlement::CashMoved {
                transfer: transfer.clone(),
                party: party.into(),
                at_ms,
                cents: amount,
            },
        );
        self.flow(
            leg,
            Settlement::CashApplied {
                id: id.clone(),
                transfer: transfer.clone(),
                leg: leg.into(),
                at_ms,
                cents: magnitude,
            },
        );
        if correct && at_ms < until {
            self.flow(
                leg,
                Settlement::Correction {
                    id: format!("undo/{id}"),
                    reverses: id.clone(),
                    leg: leg.into(),
                    at_ms: plus(at_ms, 1)?,
                    cents: 1,
                },
            );
            if plus(at_ms, 2)? <= until {
                self.flow(
                    leg,
                    Settlement::CashApplied {
                        id: format!("reapply/{id}"),
                        transfer,
                        leg: leg.into(),
                        at_ms: plus(at_ms, 2)?,
                        cents: 1,
                    },
                );
            }
        }
        Ok(())
    }

    fn expense(&mut self, work: &Work, until: i64) -> Result<(), String> {
        // The authored exchange may explicitly waive a fee. A zero price
        // creates no open item or cash movement. Operating bills are
        // independently required to carry their positive contracted price.
        if work.at_ms > until || work.amount_cents == 0 {
            return Ok(());
        }
        let leg = format!("work/{}", work.id);
        let party = format!("supplier/{}", work.service);
        let amount = -cents(work.amount_cents)?;
        let event = json!({"id":work.id,"service":work.service,"quantity":work.quantity,
            "cleared":work.cleared,"event":work.source});
        self.post(
            Recognition {
                leg: leg.clone(),
                party: party.clone(),
                family: work.kind.clone(),
                at_ms: work.at_ms,
                cents: amount,
            },
            &work.orders,
            event,
        )?;
        if work.kind == "commitment" && work.service != super::super::RETURN {
            self.intervention_cents = difference(self.intervention_cents, amount)?;
        }
        if work.cleared {
            self.settle(&leg, &party, amount, work.at_ms, false, until)?;
        }
        Ok(())
    }

    fn invoice(
        &mut self,
        terms: &Terms,
        delivery: &Delivery,
        contract: &Contract,
        until: i64,
    ) -> Result<(), String> {
        let account = &contract.source;
        let order = account.order;
        let issued_ms = at(&delivery.completed)?;
        let start = at(&delivery.placed)?;
        if contract.source != delivery.source
            || !delivery.settlement_eligible
            || start >= issued_ms
            || issued_ms >= terms.first_ms
            || issued_ms > until
            || !self.delivered.insert(order)
        {
            return Err(format!(
                "missing, late or repeated delivery proof for {order}"
            ));
        }
        let leg = format!("invoice/{order}/{}", account.shipment);
        let party = format!("customer/{}", account.customer);
        let priced = delivery.price(contract, start, issued_ms)?;
        let supported = contract.currency == "USD" && priced.total_cents.is_some();
        let due = if contract.delay {
            terms.delayed_ms
        } else {
            terms.second_ms
        };
        let proof = json!({"account":account,"car":delivery.car,"service":delivery.service,
            "unloaded_kg":delivery.unloaded_kg,"setout":delivery.setout,
            "placed":delivery.placed,"completed":delivery.completed});
        self.invoices.push(
            json!({"leg":leg,"order":order,"at_ms":issued_ms,"currency":contract.currency,
            "source":proof,"due_ms":due,"pricing":priced,"supported":supported}),
        );
        if !supported {
            let reason = if contract.currency != "USD" {
                json!({"unsupported_currency":contract.currency,"conversion":null})
            } else {
                json!({"pricing_gaps":priced.gaps})
            };
            self.gaps.push(Gap {
                at_ms: issued_ms,
                order,
                customer: account.customer,
                reason,
            });
            return Ok(());
        }
        let amount = cents(priced.total_cents.ok_or("missing invoice")?)?;
        // A documented free movement has no receivable, even for one tick.
        if amount == 0 {
            return Ok(());
        }
        self.post(
            Recognition {
                leg: leg.clone(),
                party: party.clone(),
                family: "freight".into(),
                at_ms: issued_ms,
                cents: amount,
            },
            &[order],
            proof,
        )?;
        let first = if contract.delay { 0 } else { amount / 2 };
        self.settle(&leg, &party, first, terms.first_ms, true, until)?;
        self.settle(&leg, &party, amount - first, due, false, until)?;
        Ok(())
    }

    pub fn operating(terms: &Terms, day: &CompletedDay, until: i64) -> Result<Self, String> {
        let costs = &day.obligations;
        if costs.unit != "USD_cent"
            || until > day.horizon_ms
            || day.accounts.len() != terms.contracts.len()
        {
            return Err("operating and settlement basis differ".into());
        }
        let mut journal = Self::open(plus(
            cents(costs.opening)?,
            cents(costs.follow_on_opening)?,
        )?);
        let mut cash = cents(costs.opening)?;
        let mut funded = cents(costs.follow_on_opening)?;
        let mut due = 0;
        let mut investments = BTreeSet::new();
        let mut unpaid = BTreeSet::new();
        for work in &costs.entries {
            if work.cleared == (work.kind == "backlog")
                || work.at_ms > day.horizon_ms
                || work.quantity == 0
                || work.source.is_null()
                || work.amount_cents == 0
            {
                return Err(format!("invalid work record {}", work.id));
            }
            for &order in &work.orders {
                terms.contract(order)?;
            }
            if work.kind == "commitment" && !investments.insert(work.service.as_str()) {
                return Err(format!("duplicate preparation bill {}", work.id));
            }
            let value = cents(work.amount_cents)?;
            if !work.cleared {
                let [id] = work.orders.as_slice() else {
                    return Err("unowned backlog".into());
                };
                if !unpaid.insert(*id) || !day.backlog.contains_key(id) {
                    return Err(format!("bad backlog bill {}", work.id));
                }
                due = plus(due, value)?;
            } else if work.service == super::super::RETURN {
                funded = difference(funded, value)?;
            } else {
                cash = difference(cash, value)?;
            }
            journal.expense(work, until)?;
        }
        for (name, bit) in super::super::INVESTMENTS
            .into_iter()
            .chain([(super::super::RETURN, 0)])
        {
            if investments.contains(name) != (bit == 0 || day.case.mask & bit != 0) {
                return Err(format!(
                    "missing or excess commitment: {name}/commitment/[]"
                ));
            }
        }
        if cash != cents(costs.cash)?
            || funded != cents(costs.follow_on_cash)?
            || due != cents(costs.unpaid)?
            || !day.backlog.keys().eq(unpaid.iter())
        {
            return Err("work does not reconcile to the operating accounts".into());
        }
        for delivery in &day.deliveries {
            delivery.bind_work(&costs.entries)?;
            journal.invoice(
                terms,
                delivery,
                terms.contract(delivery.source.order)?,
                until,
            )?;
        }
        if !journal
            .delivered
            .iter()
            .copied()
            .eq(day.delivered.iter().copied())
        {
            return Err("settlements and original completed orders differ".into());
        }
        let mut enrolled = BTreeSet::new();
        for a in &day.accounts {
            if !enrolled.insert(a.order) {
                return Err(format!("duplicate operating order {}", a.order));
            }
            if terms.contract(a.order)?.source != *a
                || journal.delivered.contains(&a.order) == day.backlog.contains_key(&a.order)
            {
                return Err(format!("unreconciled shipment {}", a.shipment));
            }
        }
        journal.gaps.sort_by_key(|g| (g.at_ms, g.order));
        journal.unperformed = day.backlog.clone();
        journal.refusals = day.refusals.clone();
        Ok(journal)
    }

    /// An explicitly authored settlement control. This has no train or
    /// movement claim. Both sides use the same pricer and statement fold.
    pub fn substitution(
        terms: &Terms,
        substitute: bool,
        reverse: bool,
        delay: bool,
        until: i64,
    ) -> Result<Self, String> {
        let ex = &terms.example;
        let mut journal = Self::open(ex.opening_cents);
        let (new, old) = if reverse {
            (ex.high_cents, ex.low_cents)
        } else {
            (ex.low_cents, ex.high_cents)
        };
        let chosen = if substitute { (101, new) } else { (102, old) };
        for (order, amount) in [(100, ex.common_cents), chosen] {
            let source = terms.contract(order)?.source.clone();
            let contract = Contract {
                source: source.clone(),
                currency: "USD".into(),
                delay: order == 101 && delay,
                rate: RateCard {
                    linehaul: Some(RateBasis::PerCar { cents: amount }),
                    escalator: None,
                    fuel: None,
                    accessorials: vec![],
                    demurrage: None,
                },
            };
            let proof = Delivery {
                source,
                car: None,
                unloaded_kg: None,
                setout: None,
                service: "authored_settlement_control".into(),
                settlement_eligible: true,
                placed: json!({"t":difference(ex.completed_ms,1)?,"control":order}),
                completed: json!({"t":ex.completed_ms,"control":order}),
            };
            journal.invoice(terms, &proof, &contract, until)?;
        }
        for contract in &terms.contracts {
            let order = contract.source.order;
            if !journal.delivered.contains(&order) {
                journal
                    .unperformed
                    .insert(order, "outside_selected_pair".into());
            }
        }
        // The shared account owes the same outstanding fee whichever order
        // wins. An indivisible remainder stays in the unallocated bucket.
        journal.expense(
            &Work {
                id: "example/shared".into(),
                service: "example".into(),
                kind: "fee".into(),
                orders: vec![100, 102],
                quantity: 1,
                at_ms: ex.completed_ms,
                amount_cents: ex.unpaid_cents,
                cleared: false,
                source: json!({"example":"common_fee"}),
            },
            until,
        )?;
        if substitute {
            journal.expense(
                &Work {
                    id: "example/switch".into(),
                    service: "example".into(),
                    kind: "commitment".into(),
                    orders: vec![101],
                    quantity: 1,
                    at_ms: ex.completed_ms,
                    amount_cents: ex.switch_cents,
                    cleared: true,
                    source: json!({"example":"substitution"}),
                },
                until,
            )?;
        }
        Ok(journal)
    }
}

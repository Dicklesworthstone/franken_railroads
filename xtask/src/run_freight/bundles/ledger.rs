//! Only incurred work and explicit commitments. A reservation earns no
//! receipts. Unserved demand remains payable even if no train could run.
use super::*;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prices {
    opening: u64,
    follow_on_opening: u64,
    preposition: u64,
    empty_feeder: u64,
    mill_loaded: u64,
    mill_late_loaded: u64,
    follow_on: u64,
    crew_call: u64,
    switch_per_car: u64,
    load_per_car: u64,
    unload_per_car: u64,
    per_ml: u64,
    backlog_per_order: u64,
}

#[derive(Serialize)]
struct Expense {
    id: String,
    at_ms: Tick,
    service: String,
    kind: &'static str,
    orders: Vec<u64>,
    quantity: u64,
    amount_cents: u64,
    cleared: bool,
    source: Value,
}

pub(super) struct Journal<'a> {
    prices: &'a Prices,
    operating: u64,
    returning: u64,
    unpaid: u64,
    entries: BTreeMap<String, Expense>,
}

impl<'a> Journal<'a> {
    pub(super) fn open(prices: &'a Prices) -> Self {
        Self {
            prices,
            operating: prices.opening,
            returning: prices.follow_on_opening,
            unpaid: 0,
            entries: BTreeMap::new(),
        }
    }

    pub(super) fn commit(
        &mut self,
        service: &str,
        at: Tick,
        evidence: Value,
    ) -> Result<(), String> {
        let amount = match service {
            STAGE => self.prices.preposition,
            FEEDER => self.prices.empty_feeder,
            EARLY => self.prices.mill_loaded,
            LATE => self.prices.mill_late_loaded,
            RETURN => self.prices.follow_on,
            _ => return Err("unknown priced service".into()),
        };
        self.record(service, "commitment", at, &[], (1, amount), evidence)
    }

    pub(super) fn work(
        &mut self,
        service: &str,
        kind: &'static str,
        at: Tick,
        orders: &[u64],
        quantity: u64,
        event: Value,
    ) -> Result<(), String> {
        let price = match kind {
            "crew_call" => self.prices.crew_call,
            "fuel_ml" => self.prices.per_ml,
            "pickup" | "setout" => self.prices.switch_per_car,
            "load" => self.prices.load_per_car,
            "unload" => self.prices.unload_per_car,
            "backlog" => self.prices.backlog_per_order,
            _ => return Err("unknown work price".into()),
        };
        self.record(service, kind, at, orders, (quantity, price), event)
    }

    fn record(
        &mut self,
        service: &str,
        kind: &'static str,
        at: Tick,
        orders: &[u64],
        units: (u64, u64),
        source: Value,
    ) -> Result<(), String> {
        let (quantity, price) = units;
        let amount_cents = quantity.checked_mul(price).ok_or("work cost overflow")?;
        let id = format!("{service}/{kind}/{orders:?}");
        if self.entries.contains_key(&id) || source.is_null() || quantity == 0 || price == 0 {
            return Err(format!("duplicate or unpriced obligation {id}"));
        }
        let cleared = kind != "backlog";
        if cleared {
            let balance = if service == RETURN {
                &mut self.returning
            } else {
                &mut self.operating
            };
            *balance = balance
                .checked_sub(amount_cents)
                .ok_or("service funding exhausted")?;
        } else {
            self.unpaid = self
                .unpaid
                .checked_add(amount_cents)
                .ok_or("unpaid amount overflow")?;
        }
        self.entries.insert(
            id.clone(),
            Expense {
                id,
                at_ms: at,
                service: service.into(),
                kind,
                orders: orders.to_vec(),
                quantity,
                amount_cents,
                cleared,
                source,
            },
        );
        Ok(())
    }

    pub(super) fn view(&self) -> Value {
        let mut entries = self.entries.values().collect::<Vec<_>>();
        entries.sort_by_key(|e| (e.at_ms, &e.id));
        json!({"unit":"USD_cent","opening":self.prices.opening,
            "follow_on_opening":self.prices.follow_on_opening,"cash":self.operating,
            "follow_on_cash":self.returning,"unpaid":self.unpaid,"entries":entries})
    }
}

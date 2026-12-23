//! Reconcile the native statement to a second fold by leg, shipment and
//! customer. Corrections affect applied balances only. Cash moves once.
use super::*;
use frr_ledger::{Period, Statement, Unapplied};
use journal::Journal;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct Totals {
    pub earned: i64,
    pub incurred: i64,
    pub receipts: i64,
    pub disbursements: i64,
    pub receivables: i64,
    pub payables: i64,
    pub unapplied: i64,
}

impl Totals {
    pub fn net(self) -> Result<i64, String> {
        difference(self.earned, self.incurred)
    }
    pub fn cash(self) -> Result<i64, String> {
        difference(self.receipts, self.disbursements)
    }

    fn add(&mut self, row: Self) -> Result<(), String> {
        self.earned = plus(self.earned, row.earned)?;
        self.incurred = plus(self.incurred, row.incurred)?;
        self.receipts = plus(self.receipts, row.receipts)?;
        self.disbursements = plus(self.disbursements, row.disbursements)?;
        self.receivables = plus(self.receivables, row.receivables)?;
        self.payables = plus(self.payables, row.payables)?;
        self.unapplied = plus(self.unapplied, row.unapplied)?;
        Ok(())
    }

    fn split(self, n: i64) -> (Self, Self) {
        if n == 0 {
            return (Self::default(), self);
        }
        let divided = |part: fn(i64, i64) -> i64| Self {
            earned: part(self.earned, n),
            incurred: part(self.incurred, n),
            receipts: part(self.receipts, n),
            disbursements: part(self.disbursements, n),
            receivables: part(self.receivables, n),
            payables: part(self.payables, n),
            unapplied: part(self.unapplied, n),
        };
        (divided(|v, d| v / d), divided(|v, d| v % d))
    }
}

#[derive(Default)]
struct Activity {
    moved: i64,
    applied: i64,
    allocated_this_period: bool,
}

#[derive(Serialize, Debug)]
pub(super) struct Audit {
    pub orders: BTreeMap<u64, Totals>,
    pub customers: BTreeMap<u64, Totals>,
    pub unallocated: Totals,
    pub total: Totals,
    pub closing_cash: i64,
}

fn sum(items: impl Iterator<Item = Totals>, remainder: Totals) -> Result<Totals, String> {
    items
        .chain([remainder])
        .try_fold(Totals::default(), |mut a, b| {
            a.add(b)?;
            Ok(a)
        })
}

impl Audit {
    pub fn verify(&self, terms: &Terms) -> Result<(), String> {
        if sum(self.orders.values().copied(), self.unallocated)? != self.total
            || sum(self.customers.values().copied(), self.unallocated)? != self.total
            || self.orders.len() != terms.contracts.len()
        {
            return Err("allocation plus residue differs from total".into());
        }
        // Start with the signed population. The totals cannot distinguish a
        // missing dormant account from a legitimate zero balance.
        let mut expected = BTreeMap::<u64, Totals>::new();
        for contract in &terms.contracts {
            let Customer {
                order, customer, ..
            } = &contract.source;
            let amounts = self
                .orders
                .get(order)
                .ok_or_else(|| format!("missing allocation for order {order}"))?;
            expected.entry(*customer).or_default().add(*amounts)?;
        }
        for (customer, amounts) in &expected {
            if self.customers.get(customer) != Some(amounts) {
                return Err(format!(
                    "customer {customer} differs from its original orders"
                ));
            }
        }
        if let Some(id) = self.customers.keys().find(|id| !expected.contains_key(*id)) {
            return Err(format!("unexpected customer {id} in allocation"));
        }
        Ok(())
    }
}

struct Application<'a> {
    transfer: &'a str,
    leg: &'a str,
    at_ms: i64,
    reversible: i64,
}

fn raw_flows<'a>(
    journal: &'a Journal,
    after: Option<i64>,
    period: &Period,
) -> Result<BTreeMap<&'a str, Activity>, String> {
    let mut rows = BTreeMap::new();
    let until = period.through_ms;
    // The general ledger permits one transfer to pay another invoice for
    // the same party. These collection terms earmark it for exactly one
    // original shipment. Check the binding independently of row order.
    let mut transfers = BTreeMap::<&str, (&str, Unapplied)>::new();
    let mut applications = BTreeMap::<&str, Application<'_>>::new();
    let mut allocated = BTreeSet::new();
    for item in &journal.legs {
        let r = &item.recognition;
        if r.at_ms <= until
            && rows
                .insert(r.leg.as_str(), (r, Activity::default()))
                .is_some()
        {
            return Err(format!("duplicate leg {}", r.leg));
        }
    }
    // Same-tick receipts are available immediately. Corrections free
    // previously applied money before any reapplication at that tick.
    let mut dated = journal
        .flows
        .iter()
        .filter_map(|flow| {
            let (at, phase, id) = match &flow.event {
                Settlement::CashMoved {
                    at_ms, transfer, ..
                } => (*at_ms, 0, transfer),
                Settlement::Correction { at_ms, id, .. } => (*at_ms, 1, id),
                Settlement::CashApplied { at_ms, id, .. }
                | Settlement::WriteOff { at_ms, id, .. } => (*at_ms, 2, id),
            };
            (at <= until).then_some(((at, phase, id), flow))
        })
        .collect::<Vec<_>>();
    dated.sort_unstable_by_key(|&(key, _)| key);
    // Balances use the whole prefix. Each statement must show just the
    // movements and allocations since its previous close, in ledger order.
    let in_period = |at| after.is_none_or(|previous| at > previous);
    let current = dated
        .iter()
        .filter(|((at, _, _), _)| in_period(*at))
        .map(|(_, flow)| &flow.event);
    let settlements_match = current.eq(period.settlements.iter());
    for ((at, _, _), flow) in dated {
        let leg = flow.leg.as_str();
        let (r, amounts) = rows
            .get_mut(leg)
            .ok_or_else(|| format!("cash without leg {leg}"))?;
        if at < r.at_ms {
            return Err(format!("cash precedes service for {leg}"));
        }
        let sign = r.cents.signum();
        match &flow.event {
            Settlement::CashMoved {
                transfer,
                party,
                cents,
                ..
            } => {
                if party != &r.party || cents.signum() != sign {
                    return Err(format!("misdirected cash transfer {transfer} for {leg}"));
                }
                let receipt = Unapplied {
                    transfer: transfer.clone(),
                    party: party.clone(),
                    moved_at_ms: at,
                    original_cents: *cents,
                    remaining_cents: *cents,
                };
                if transfers.insert(transfer, (leg, receipt)).is_some() {
                    return Err(format!("duplicate cash transfer {transfer} for {leg}"));
                }
                amounts.moved = plus(amounts.moved, *cents)?;
            }
            Settlement::CashApplied {
                id, leg: to, cents, ..
            }
            | Settlement::Correction {
                id, leg: to, cents, ..
            } => {
                if !allocated.insert(id) || to != leg || *cents <= 0 {
                    return Err(format!("bad allocation {id} for {leg}"));
                }
                let (transfer, value) = match &flow.event {
                    Settlement::CashApplied { transfer, .. } => {
                        applications.insert(
                            id,
                            Application {
                                transfer,
                                leg,
                                at_ms: at,
                                reversible: *cents,
                            },
                        );
                        (transfer.as_str(), *cents)
                    }
                    Settlement::Correction { reverses, .. } => {
                        let previous = applications
                            .get_mut(reverses.as_str())
                            .ok_or_else(|| format!("missing application {reverses} for {leg}"))?;
                        if previous.leg != leg
                            || previous.at_ms >= at
                            || previous.reversible < *cents
                        {
                            return Err(format!("invalid correction {id} for {leg}"));
                        }
                        previous.reversible -= *cents;
                        (previous.transfer, -*cents)
                    }
                    _ => return Err(format!("invalid allocation {id} for {leg}")),
                };
                let (_, receipt) = transfers
                    .get_mut(transfer)
                    .filter(|(owner, _)| *owner == leg)
                    .ok_or_else(|| format!("foreign transfer {transfer} for {leg}"))?;
                receipt.remaining_cents = difference(receipt.remaining_cents, sign * value)?;
                if receipt.remaining_cents != 0 && receipt.remaining_cents.signum() != sign {
                    return Err(format!("overdrawn transfer {transfer} for {leg}"));
                }
                amounts.applied = plus(amounts.applied, sign * value)?;
                amounts.allocated_this_period |= in_period(at);
                if amounts.applied.unsigned_abs() > r.cents.unsigned_abs() {
                    return Err(format!("over-allocated leg {leg}"));
                }
            }
            Settlement::WriteOff { .. } => {
                return Err("study has no authority for write-offs".into());
            }
        }
    }
    if !settlements_match {
        return Err(format!("settlement evidence differs through {until}"));
    }
    let open = transfers
        .values()
        .map(|(_, receipt)| receipt)
        .filter(|receipt| receipt.remaining_cents != 0);
    if open.ne(period.unapplied.iter()) {
        return Err(format!(
            "unapplied transfer evidence differs through {until}"
        ));
    }
    Ok(rows
        .into_iter()
        .map(|(id, (_, value))| (id, value))
        .collect())
}

/// Reconstruct from the signed journal first. The statement supplies an
/// independent period roll-forward and exception list for each inclusive cut.
pub(super) fn reconcile(
    terms: &Terms,
    until: i64,
    journal: &Journal,
    statement: &Statement,
) -> Result<Audit, String> {
    if statement.basis != "management"
        || statement.currency != "USD"
        || statement.authority != "non_authoritative"
    {
        return Err("unexpected management basis, currency or authority".into());
    }
    let first = plus(terms.first_ms, 1)?;
    let closes = std::iter::once(first).chain((first != until).then_some(until));
    if until < first
        || statement.periods.iter().any(|p| !p.scheduled_close)
        || statement.periods.iter().map(|p| p.through_ms).ne(closes)
    {
        return Err("management close calendar differs from collection terms".into());
    }
    let mut through = journal.opening_cents;
    let mut previous = BTreeMap::new();
    let mut after = None;
    let mut last = None;
    for period in &statement.periods {
        let mut audit = Audit {
            orders: BTreeMap::new(),
            customers: BTreeMap::new(),
            unallocated: Totals::default(),
            total: Totals::default(),
            closing_cash: 0,
        };
        for contract in &terms.contracts {
            audit.orders.entry(contract.source.order).or_default();
            audit.customers.entry(contract.source.customer).or_default();
        }
        let mut flows = raw_flows(journal, after, period)?;
        after = Some(period.through_ms);
        let mut roll = period
            .open_items
            .iter()
            .map(|row| (row.leg.as_str(), row))
            .collect::<BTreeMap<_, _>>();
        if roll.len() != period.open_items.len() {
            return Err("duplicate projected open item".into());
        }
        for item in &journal.legs {
            let r = &item.recognition;
            if r.at_ms > period.through_ms {
                continue;
            }
            let id = r.leg.as_str();
            let activity = flows
                .remove(id)
                .ok_or_else(|| format!("missing activity for {id}"))?;
            let closing = difference(r.cents, activity.applied)?;
            let prior = previous.insert(id, closing);
            let opening = prior.unwrap_or(0);
            // A correction reopens a paid leg even if a reapplication
            // brings it straight back to zero during the same period.
            if prior == Some(0) && !activity.allocated_this_period {
                if roll.contains_key(id) {
                    return Err(format!("inactive open item {id}"));
                }
            } else if let Some(line) = roll.remove(id) {
                let incurred = if prior.is_none() { r.cents } else { 0 };
                if line.party != r.party
                    || line.family != r.family
                    || line.recognized_at_ms != r.at_ms
                    || line.opening_cents != opening
                    || line.recognized_cents != incurred
                    || line.cash_applied_cents != difference(plus(opening, incurred)?, closing)?
                    || line.written_off_cents != 0
                    || line.closing_cents != closing
                {
                    return Err(format!("open item differs for {id}"));
                }
            } else {
                return Err(format!("missing open item {id}"));
            }
            let magnitude = |n: i64| n.min(0).checked_neg().ok_or("signed cost overflow");
            let contribution = Totals {
                earned: r.cents.max(0),
                incurred: magnitude(r.cents)?,
                receipts: activity.moved.max(0),
                disbursements: magnitude(activity.moved)?,
                receivables: closing.max(0),
                payables: magnitude(closing)?,
                unapplied: difference(activity.moved, activity.applied)?,
            };
            audit.total.add(contribution)?;
            let owners =
                i64::try_from(item.orders.len()).map_err(|_| "too many allocation owners")?;
            let (share, residue) = contribution.split(owners);
            audit.unallocated.add(residue)?;
            for &order in &item.orders {
                let customer = terms.contract(order)?.source.customer;
                audit
                    .orders
                    .get_mut(&order)
                    .ok_or("missing order")?
                    .add(share)?;
                audit
                    .customers
                    .get_mut(&customer)
                    .ok_or("missing customer")?
                    .add(share)?;
            }
        }
        let t = audit.total;
        let start = last.as_ref().map_or(Totals::default(), |v: &Audit| v.total);
        audit.closing_cash = plus(journal.opening_cents, t.cash()?)?;
        let unapplied = period
            .unapplied
            .iter()
            .try_fold(0, |a, r| plus(a, r.remaining_cents))?;
        if !roll.is_empty()
            || !flows.is_empty()
            || period.opening_cash_cents != through
            || period.closing_cash_cents != audit.closing_cash
            || period.receipts_cents != difference(t.receipts, start.receipts)?
            || period.payments_cents != difference(t.disbursements, start.disbursements)?
            || t.unapplied != unapplied
            || difference(t.net()?, t.cash()?)?
                != difference(difference(t.receivables, t.payables)?, unapplied)?
        {
            return Err(format!("unreconciled period through {}", period.through_ms));
        }
        audit.verify(terms)?;
        through = period.closing_cash_cents;
        last = Some(audit);
    }
    last.ok_or_else(|| "no management periods".into())
}

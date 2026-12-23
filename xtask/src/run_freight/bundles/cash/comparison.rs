//! Only matched, complete accounting cells support rankings or interactions.
use super::*;
use audit::{Audit, Totals, reconcile};
use journal::Journal;

#[derive(Serialize)]
pub(super) struct Outcome {
    pub source: Value,
    pub journal: Journal,
    pub management: frr_ledger::Statement,
    pub allocation: Audit,
    pub net_cents: Option<i64>,
}

pub(super) fn outcome(
    terms: &Terms,
    until: i64,
    source: Value,
    journal: Journal,
) -> Result<Outcome, String> {
    let limits = Management {
        opening_cash_cents: journal.opening_cents,
        close_ms: vec![plus(terms.first_ms, 1)?, until]
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        settlements: journal.flows.iter().map(|f| f.event.clone()).collect(),
    };
    let recognized = journal
        .legs
        .iter()
        .map(|l| l.recognition.clone())
        .collect::<Vec<_>>();
    let management = project(&limits, &recognized, until)?;
    let allocation = reconcile(terms, until, &journal, &management)?;
    let net_cents = if journal.gaps.is_empty() {
        Some(allocation.total.net()?)
    } else {
        None
    };
    Ok(Outcome {
        source,
        journal,
        management,
        allocation,
        net_cents,
    })
}

fn matched(base: &Outcome, arm: &Outcome) -> Result<(), String> {
    let a = &base.source;
    let b = &arm.source;
    if base.journal.opening_cents != arm.journal.opening_cents
        || a["clock_ms"] != b["clock_ms"]
        || a["outside_event"] != b["outside_event"]
        || a["case"]["lag_ms"] != b["case"]["lag_ms"]
        || a["rule_encoding"] != b["rule_encoding"]
        || a["reverse"] != b["reverse"]
        || a["delay"] != b["delay"]
        || a["authored_exchange"] != b["authored_exchange"]
    {
        return Err("cannot compare unlike external events, horizons or submission rules".into());
    }
    Ok(())
}

fn volume(o: &Outcome) -> Result<i64, String> {
    i64::try_from(o.journal.delivered.len()).map_err(|_| "volume overflow".into())
}

/// Keep the protected deltas on the same population as the raw postings.
/// An unresolved invoice affects its own customer, even if other shipments
/// for the same customer are fully paid. Known cash remains observable.
fn changes(left: Totals, right: Totals, priced: bool, through: Cut) -> Result<Value, String> {
    let known = |a, b| priced.then(|| difference(a, b)).transpose();
    let net = if priced && through == Cut::Close {
        Some(difference(right.net()?, left.net()?)?)
    } else {
        None
    };
    Ok(json!({
        "earned":known(right.earned, left.earned)?,
        "incurred":difference(right.incurred, left.incurred)?,
        "receipts":difference(right.receipts, left.receipts)?,
        "disbursements":difference(right.disbursements, left.disbursements)?,
        "receivables":known(right.receivables, left.receivables)?,
        "payables":difference(right.payables, left.payables)?,
        "unapplied":difference(right.unapplied, left.unapplied)?,
        "cash_cents":difference(right.cash()?, left.cash()?)?,
        "net_cents":net,
    }))
}

fn by_owner(
    left: &BTreeMap<u64, Totals>,
    right: &BTreeMap<u64, Totals>,
    gaps: &BTreeSet<u64>,
    through: Cut,
) -> Result<BTreeMap<u64, Value>, String> {
    if left.keys().ne(right.keys()) {
        return Err("comparison lost an account or shipment".into());
    }
    left.iter()
        .map(|(&id, &before)| {
            let delta = changes(before, right[&id], !gaps.contains(&id), through)?;
            Ok((id, delta))
        })
        .collect()
}

fn delta(base: &Outcome, arm: &Outcome, through: Cut) -> Result<Value, String> {
    matched(base, arm)?;
    let left = &base.journal;
    let right = &arm.journal;
    let investment = difference(right.intervention_cents, left.intervention_cents)?;
    let cash = difference(arm.allocation.closing_cash, base.allocation.closing_cash)?;
    let net = match (through, arm.net_cents, base.net_cents) {
        (Cut::Close, Some(a), Some(b)) => Some(difference(a, b)?),
        _ => None,
    };
    let break_even = net.map(|n| plus(n, investment)).transpose()?;
    let mut orders = BTreeSet::new();
    let mut customers = BTreeSet::new();
    for gap in left.gaps.iter().chain(&right.gaps) {
        orders.insert(gap.order);
        customers.insert(gap.customer);
    }
    let a = &base.allocation;
    let b = &arm.allocation;
    Ok(
        json!({"gained":right.delivered.difference(&left.delivered).collect::<Vec<_>>(),
        "displaced":left.delivered.difference(&right.delivered).collect::<Vec<_>>(),
        "orders":by_owner(&a.orders, &b.orders, &orders, through)?,
        "customers":by_owner(&a.customers, &b.customers, &customers, through)?,
        "unallocated":changes(a.unallocated, b.unallocated, true, through)?,
        "volume":difference(volume(arm)?,volume(base)?)?,
        "cash_cents":cash,"net_cents":net,"investment_cents":investment,
        "break_even_investment_cents":break_even}),
    )
}

/// Include every order of interaction. Use wider intermediates, then
/// require every coefficient to be representable in the reporting unit.
fn coefficients(values: &[i64]) -> Result<Vec<i64>, String> {
    if values.len() != 16 {
        return Err("missing matched cell".into());
    }
    let mut terms = values.iter().copied().map(i128::from).collect::<Vec<_>>();
    for bit in [1, 2, 4, 8] {
        for mask in 0..16 {
            if mask & bit != 0 {
                let subset = terms[mask ^ bit];
                terms[mask] -= subset;
            }
        }
    }
    terms
        .into_iter()
        .map(|v| i64::try_from(v).map_err(|_| "interaction exceeds reporting unit".into()))
        .collect()
}

fn best(values: &[i64]) -> Vec<usize> {
    let maximum = values.iter().max();
    values
        .iter()
        .enumerate()
        .filter_map(|(i, v)| (Some(v) == maximum).then_some(i))
        .collect()
}

pub(super) fn compare(arms: &[Outcome], through: Cut) -> Result<Value, String> {
    let base = arms.first().ok_or("no baseline")?;
    let deltas = arms
        .iter()
        .map(|arm| delta(base, arm, through))
        .collect::<Result<Vec<_>, _>>()?;
    let gap = arms
        .iter()
        .enumerate()
        .flat_map(|(i, arm)| arm.journal.gaps.iter().map(move |g| (i, g)))
        .min_by_key(|(i, g)| (g.at_ms, *i, g.order));
    let status = if through != Cut::Close {
        "partial"
    } else if gap.is_some() {
        "unresolved"
    } else {
        "complete"
    };
    let mut view = json!({"status":status,"deltas":deltas,"ranking":null,"interactions":null,
        "first_gap":gap.map(|(i,g)|json!({"arm":i,"gap":g}))});
    if status == "complete" && arms.len() == 16 {
        for (mask, arm) in arms.iter().enumerate() {
            if arm.source["case"]["mask"] != json!(mask) {
                return Err("missing or reordered physical arm".into());
            }
        }
        let net = arms
            .iter()
            .map(|a| a.net_cents.ok_or("incomplete economic cell"))
            .collect::<Result<Vec<_>, _>>()?;
        let cash = arms
            .iter()
            .map(|a| a.allocation.total.cash())
            .collect::<Result<Vec<_>, _>>()?;
        let filled = arms.iter().map(volume).collect::<Result<Vec<_>, _>>()?;
        view["ranking"] = json!({"net":best(&net),"cash":best(&cash),"volume":best(&filled)});
        view["interactions"] = json!({"net_cents":coefficients(&net)?,
            "cash_cents":coefficients(&cash)?,"volume":coefficients(&filled)?});
    }
    Ok(view)
}

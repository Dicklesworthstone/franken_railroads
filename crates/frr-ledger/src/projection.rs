//! Management cash and open-item roll-forwards over commitment-time prefixes.

use crate::{
    Management, OpenItemRollForward, Period, Recognition, Settlement, Statement, Unapplied,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Event<'a> {
    Earn(&'a Recognition),
    Settle(&'a Settlement),
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Identity<'a> {
    Leg(&'a str),
    Transfer(&'a str),
    Allocation(&'a str),
}

impl<'a> Event<'a> {
    // Same-tick precedence is part of this scenario contract. Movements and
    // earnings are available immediately. Corrections can only cite an earlier
    // tick and free balances before new allocations use them.
    fn order(self) -> (i64, u8, Identity<'a>) {
        use Identity::*;
        use Settlement::*;
        match self {
            Self::Earn(r) => (r.at_ms, 0, Leg(&r.leg)),
            Self::Settle(CashMoved {
                at_ms, transfer, ..
            }) => (*at_ms, 1, Transfer(transfer)),
            Self::Settle(Correction { at_ms, id, .. }) => (*at_ms, 2, Allocation(id)),
            Self::Settle(CashApplied { at_ms, id, .. } | WriteOff { at_ms, id, .. }) => {
                (*at_ms, 3, Allocation(id))
            }
        }
    }
}

fn identifier(key: &str) -> Result<(), String> {
    if key.is_empty() || key.trim() != key || key.chars().any(char::is_control) {
        return Err(format!("invalid management reference {key:?}"));
    }
    Ok(())
}

/// Replay inclusive of `until_ms`. An identical retry is a no-op. Any change
/// under the same visible identity or any invalid allocation fails the whole
/// projection, so callers cannot accidentally publish a partial settlement.
pub fn project(
    management: &Management,
    recognitions: &[Recognition],
    until_ms: i64,
) -> Result<Statement, String> {
    if management.close_ms.windows(2).any(|w| w[0] >= w[1]) {
        return Err("management close_ms must increase strictly".into());
    }
    let mut unique = BTreeMap::new();
    for event in recognitions
        .iter()
        .map(Event::Earn)
        .chain(management.settlements.iter().map(Event::Settle))
    {
        let (at, _, key) = event.order();
        if at > until_ms {
            continue;
        }
        let (kind, id) = match key {
            Identity::Leg(id) => ("leg", id),
            Identity::Transfer(id) => ("transfer", id),
            Identity::Allocation(id) => ("allocation", id),
        };
        identifier(id)?;
        if unique
            .insert(key, event)
            .is_some_and(|previous| previous != event)
        {
            return Err(format!("conflicting {kind} {id}"));
        }
    }

    let mut events = unique.into_values().collect::<Vec<_>>();
    events.sort_unstable_by_key(|e| e.order());
    let mut pending = events.into_iter().peekable();
    let mut balances = Balances::default();
    let mut cash = management.opening_cash_cents;
    let mut periods = Vec::new();
    for through_ms in management
        .close_ms
        .iter()
        .copied()
        .take_while(|&ms| ms < until_ms)
        .chain([until_ms])
    {
        let mut settlements = Vec::new();
        let mut receipts_cents = 0_i64;
        let mut payments_cents = 0_i64;
        while let Some(event) = pending.next_if(|e| e.order().0 <= through_ms) {
            match event {
                Event::Earn(r) => balances.recognize(r)?,
                Event::Settle(s) => {
                    if let Settlement::CashMoved { cents, .. } = s {
                        let total = if *cents > 0 {
                            &mut receipts_cents
                        } else {
                            &mut payments_cents
                        };
                        *total = total
                            .checked_add(magnitude(*cents)?)
                            .ok_or("gross period cash overflow")?;
                    }
                    balances.settle(s)?;
                    settlements.push(s.clone());
                }
            }
        }
        // Widen before summing: a large receipt and a same-period payment
        // can offset without either gross flow disappearing from the report.
        let opening_cash_cents = cash;
        cash = i64::try_from(
            i128::from(cash) + i128::from(receipts_cents) - i128::from(payments_cents),
        )
        .map_err(|_| "closing cash overflow")?;
        periods.push(Period {
            through_ms,
            scheduled_close: management.close_ms.binary_search(&through_ms).is_ok(),
            opening_cash_cents,
            receipts_cents,
            payments_cents,
            closing_cash_cents: cash,
            settlements,
            open_items: balances.roll_forward(),
            unapplied: balances
                .unapplied
                .iter()
                .map(|id| balances.transfers[id].clone())
                .collect(),
        });
    }
    Ok(Statement {
        basis: "management",
        currency: "USD",
        authority: "non_authoritative",
        periods,
    })
}

fn magnitude(cents: i64) -> Result<i64, String> {
    cents
        .checked_abs()
        .filter(|&n| n > 0)
        .ok_or_else(|| "expected a nonzero representable amount".into())
}

struct Allocation<'a> {
    leg: &'a str,
    transfer: Option<&'a str>,
    reversible_cents: i64,
}

#[derive(Default)]
struct Balances<'a> {
    legs: BTreeMap<&'a str, OpenItemRollForward>,
    transfers: BTreeMap<&'a str, Unapplied>,
    allocations: BTreeMap<&'a str, Allocation<'a>>,
    // Keep closed rows addressable for corrections, but visit only live
    // balances and legs touched this period when taking each snapshot.
    active: BTreeSet<&'a str>,
    unapplied: BTreeSet<&'a str>,
}

impl<'a> Balances<'a> {
    fn recognize(&mut self, r: &'a Recognition) -> Result<(), String> {
        identifier(&r.party)?;
        identifier(&r.family)?;
        magnitude(r.cents)?;
        self.legs.insert(
            &r.leg,
            OpenItemRollForward {
                leg: r.leg.clone(),
                party: r.party.clone(),
                family: r.family.clone(),
                recognized_at_ms: r.at_ms,
                opening_cents: 0,
                recognized_cents: r.cents,
                cash_applied_cents: 0,
                written_off_cents: 0,
                closing_cents: r.cents,
            },
        );
        self.active.insert(&r.leg);
        Ok(())
    }

    fn settle(&mut self, settlement: &'a Settlement) -> Result<(), String> {
        use Settlement::*;
        let (id, leg, transfer, cents) = match settlement {
            CashMoved {
                transfer,
                party,
                at_ms,
                cents,
            } => {
                identifier(party)?;
                self.transfers.insert(
                    transfer,
                    Unapplied {
                        transfer: transfer.clone(),
                        party: party.clone(),
                        moved_at_ms: *at_ms,
                        original_cents: *cents,
                        remaining_cents: *cents,
                    },
                );
                self.unapplied.insert(transfer);
                return Ok(());
            }
            CashApplied {
                id,
                leg,
                transfer,
                cents,
                ..
            } => (id, leg, Some(transfer.as_str()), *cents),
            WriteOff {
                id,
                leg,
                approval,
                cents,
                ..
            } => {
                identifier(approval)?;
                (id, leg, None, *cents)
            }
            Correction {
                leg,
                reverses,
                cents,
                ..
            } => {
                let previous = self
                    .allocations
                    .get_mut(reverses.as_str())
                    .ok_or_else(|| format!("no earlier allocation {reverses} to reverse"))?;
                if previous.leg != leg || *cents <= 0 || *cents > previous.reversible_cents {
                    return Err(format!("invalid reversal of {reverses} on {leg}"));
                }
                previous.reversible_cents -= *cents;
                let transfer = previous.transfer;
                return self.apply(leg, transfer, -*cents);
            }
        };
        if cents <= 0 {
            return Err(format!("allocation {id} must be positive"));
        }
        self.apply(leg, transfer, cents)?;
        self.allocations.insert(
            id,
            Allocation {
                leg,
                transfer,
                reversible_cents: cents,
            },
        );
        Ok(())
    }

    // Positive to consume a balance, negative to undo an existing allocation.
    // Both directions are bounded by the original leg and transfer amounts.
    fn apply(
        &mut self,
        leg: &'a str,
        transfer: Option<&'a str>,
        amount: i64,
    ) -> Result<(), String> {
        let row = self
            .legs
            .get_mut(leg)
            .ok_or_else(|| format!("unknown open item {leg}"))?;
        if amount > row.closing_cents.abs() {
            return Err(format!("over-allocation of leg {leg}"));
        }
        if let Some(id) = transfer {
            let cash = self
                .transfers
                .get_mut(id)
                .ok_or_else(|| format!("unknown cash transfer {id}"))?;
            let direction = cash.original_cents.signum();
            if cash.party != row.party || (amount > 0 && direction != row.closing_cents.signum()) {
                return Err(format!(
                    "transfer {id} has wrong party or direction for {leg}"
                ));
            }
            if amount > cash.remaining_cents.abs() {
                return Err(format!("over-allocation of transfer {id}"));
            }
            let signed = direction * amount;
            cash.remaining_cents -= signed;
            if cash.remaining_cents == 0 {
                self.unapplied.remove(id);
            } else {
                self.unapplied.insert(id);
            }
            row.cash_applied_cents += signed;
            row.closing_cents -= signed;
        } else {
            if row.closing_cents < 0 {
                return Err(format!("write-off requires a receivable: {leg}"));
            }
            row.written_off_cents += amount;
            row.closing_cents -= amount;
        }
        self.active.insert(leg);
        Ok(())
    }

    fn roll_forward(&mut self) -> Vec<OpenItemRollForward> {
        let mut rows = Vec::with_capacity(self.active.len());
        self.active.retain(|id| {
            let row = self
                .legs
                .get_mut(id)
                .expect("only recognized legs can be active");
            rows.push(row.clone());
            row.opening_cents = row.closing_cents;
            row.recognized_cents = 0;
            row.cash_applied_cents = 0;
            row.written_off_cents = 0;
            row.closing_cents != 0
        });
        rows
    }
}

//! Cash available between management closes. A transfer ID orders the
//! printed statement but does not prove which bank movement cleared first.
use crate::{Settlement, Statement};
use serde::{Serialize, Serializer};

// A temporary low can fall below i64::MIN even when both closes fit.
fn cents<S: Serializer>(value: &i128, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize)]
pub struct CashPoint<'a> {
    /// None denotes the opening balance, before any transfer.
    pub at_ms: Option<i64>,
    #[serde(serialize_with = "cents")]
    pub cash_cents: i128,
    /// All transfers at this tick. The containing bound specifies the order.
    pub transfers: Vec<&'a str>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CashBound<'a> {
    pub minimum: CashPoint<'a>,
    pub first_breach: Option<CashPoint<'a>>,
    /// First tick ending back at or above the floor after the first breach.
    /// Can equal the breach tick if a receipt clears after a payment.
    pub first_recovery_ms: Option<i64>,
    #[serde(serialize_with = "cents")]
    pub extra_opening_cents: i128,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FloorStatus {
    Held,
    Breached,
    OrderUnresolved,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Liquidity<'a> {
    pub floor_cents: i64,
    pub through_ms: i64,
    pub status: FloorStatus,
    pub payments_first: CashBound<'a>,
    pub receipts_first: CashBound<'a>,
}

impl<'a> CashBound<'a> {
    fn opening(cash: i128, floor: i128) -> Self {
        let minimum = CashPoint {
            at_ms: None,
            cash_cents: cash,
            transfers: Vec::new(),
        };
        Self {
            first_breach: (cash < floor).then(|| minimum.clone()),
            minimum,
            first_recovery_ms: None,
            extra_opening_cents: (floor - cash).max(0),
        }
    }

    fn observe(&mut self, at: i64, ids: &[&'a str], low: i128, end: i128, floor: i128) {
        if low < self.minimum.cash_cents {
            self.minimum = CashPoint {
                at_ms: Some(at),
                cash_cents: low,
                transfers: ids.to_vec(),
            };
            self.extra_opening_cents = (floor - low).max(0);
            if low < floor && self.first_breach.is_none() {
                self.first_breach = Some(self.minimum.clone());
            }
        }
        if end >= floor && self.first_breach.is_some() && self.first_recovery_ms.is_none() {
            self.first_recovery_ms = Some(at);
        }
    }
}

impl Statement {
    /// Scan the already deduplicated, visible cash stream once. Every
    /// ordering reaches the same balance at the end of a tick. Paying all
    /// debits first attains the worst prefix, and taking all receipts first
    /// attains the best. These bounds compose exactly across ticks.
    pub fn liquidity(&self, floor_cents: i64) -> Result<Liquidity<'_>, String> {
        let first = self.periods.first().ok_or("missing opening cash")?;
        let floor = i128::from(floor_cents);
        let mut cash = i128::from(first.opening_cash_cents);
        let mut payments_first = CashBound::opening(cash, floor);
        let mut receipts_first = CashBound::opening(cash, floor);
        let mut through = None;
        let mut ids = Vec::new();
        for period in &self.periods {
            if i128::from(period.opening_cash_cents) != cash
                || through.is_some_and(|t| period.through_ms <= t)
            {
                return Err("inconsistent management period opening".into());
            }
            let mut moves = period
                .settlements
                .iter()
                .filter_map(|s| match s {
                    Settlement::CashMoved {
                        transfer,
                        at_ms,
                        cents,
                        ..
                    } => Some((*at_ms, transfer.as_str(), i128::from(*cents))),
                    _ => None,
                })
                .peekable();
            let (mut receipts, mut payments) = (0_i128, 0_i128);
            while let Some(&(at, _, _)) = moves.peek() {
                if through.is_some_and(|t| at <= t) || at > period.through_ms {
                    return Err(format!("cash transfer outside ordered period at {at}"));
                }
                ids.clear();
                let (mut credits, mut debits) = (0_i128, 0_i128);
                while let Some((_, id, amount)) = moves.next_if(|&(t, _, _)| t == at) {
                    ids.push(id);
                    credits += amount.max(0);
                    debits += (-amount).max(0);
                }
                let low = cash - debits;
                cash = low + credits;
                payments_first.observe(at, &ids, low, cash, floor);
                receipts_first.observe(at, &ids, cash, cash, floor);
                receipts += credits;
                payments += debits;
                through = Some(at);
            }
            if (receipts, payments, cash)
                != (
                    i128::from(period.receipts_cents),
                    i128::from(period.payments_cents),
                    i128::from(period.closing_cash_cents),
                )
            {
                return Err(format!(
                    "cash transfers disagree with close at {}",
                    period.through_ms
                ));
            }
            through = Some(period.through_ms);
        }
        let status = if receipts_first.first_breach.is_some() {
            FloorStatus::Breached
        } else if payments_first.first_breach.is_some() {
            FloorStatus::OrderUnresolved
        } else {
            FloorStatus::Held
        };
        Ok(Liquidity {
            floor_cents,
            through_ms: through.ok_or("missing closing cash")?,
            status,
            payments_first,
            receipts_first,
        })
    }
}

//! Pure management projection for one synthetic railroad, in USD cents.
//!
//! Freight execution supplies unique, already priced open items. Only actual
//! transfers move cash. Applying a receipt later, writing off a debt or
//! correcting either allocation never changes the original cash date.
//! Each call rebuilds the visible prefix from the scenario opening (§23.4).
//! No payment timing is inferred from an earning or a due date.

use serde::{Deserialize, Serialize};

pub mod crew;
pub mod fuel;
pub mod handling;
pub mod liquidity;
pub mod projection;
pub use projection::project;

#[cfg(test)]
mod tests;

/// The caller supplies resolved, inclusive reporting cutoffs in increasing
/// order. A horizon between cutoffs produces a final partial statement.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Management {
    pub opening_cash_cents: i64,
    #[serde(default)]
    pub close_ms: Vec<i64>,
    #[serde(default)]
    pub settlements: Vec<Settlement>,
}

/// One open item per stable economic leg. A positive amount is a receivable,
/// a negative amount a payable. A free service opens no item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Recognition {
    pub leg: String,
    pub party: String,
    pub family: String,
    pub at_ms: i64,
    pub cents: i64,
}

/// Transfers carry a signed amount (+receipt, −payment). Allocations carry
/// positive magnitudes and inherit direction from the referenced leg.
/// Allocation IDs share one namespace across all three allocation variants.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Settlement {
    CashMoved {
        transfer: String,
        party: String,
        at_ms: i64,
        cents: i64,
    },
    CashApplied {
        id: String,
        transfer: String,
        leg: String,
        at_ms: i64,
        cents: i64,
    },
    /// The scenario supplies the approval reference. Projection never decides
    /// to forgive debt merely because the horizon passed.
    WriteOff {
        id: String,
        leg: String,
        approval: String,
        at_ms: i64,
        cents: i64,
    },
    /// Reopen part of a prior allocation on its own leg. For applications,
    /// restore the amount to the *original* transfer's unapplied balance.
    Correction {
        id: String,
        reverses: String,
        leg: String,
        at_ms: i64,
        cents: i64,
    },
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Statement {
    pub basis: &'static str,
    pub currency: &'static str,
    pub authority: &'static str,
    pub periods: Vec<Period>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Period {
    pub through_ms: i64,
    pub scheduled_close: bool,
    pub opening_cash_cents: i64,
    /// Gross positive magnitudes, even when the net movement is zero.
    pub receipts_cents: i64,
    pub payments_cents: i64,
    pub closing_cash_cents: i64,
    /// Dated, deduplicated settlement evidence for this period alone.
    pub settlements: Vec<Settlement>,
    pub open_items: Vec<OpenItemRollForward>,
    pub unapplied: Vec<Unapplied>,
}

/// Signed balances and net flows. Per leg the exact identity is
/// opening + recognized − cash applied − written off = closing.
/// A correction decreases the column of the original allocation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OpenItemRollForward {
    pub leg: String,
    pub party: String,
    pub family: String,
    pub recognized_at_ms: i64,
    pub opening_cents: i64,
    pub recognized_cents: i64,
    pub cash_applied_cents: i64,
    pub written_off_cents: i64,
    pub closing_cents: i64,
}

/// Shown separately for every transfer, including advance payments.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Unapplied {
    pub transfer: String,
    pub party: String,
    pub moved_at_ms: i64,
    pub original_cents: i64,
    pub remaining_cents: i64,
}

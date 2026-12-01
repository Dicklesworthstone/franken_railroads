//! Synthetic movement truth for inference fixtures (§14.4).
//!
//! The corridor model schedules a pair of opposing trains. Exact support
//! accounting is also available for externally supplied linear traversals.
pub mod accounting;
pub mod corridor;

use accounting::{AccountingError, SupportInterval, SupportTotals, account_movements};
use corridor::Timetable;
use frr_core::quantity::Kg;
use std::collections::BTreeMap;

impl Timetable {
    /// Charge each train's gross mass over its actual scheduled spans. A train
    /// taking the siding contributes to that track, including its extra length.
    pub fn totals_by_support(
        &self,
        supports: &[SupportInterval],
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
        let east = self.east.iter().map(|passage| (passage.span, east_mass));
        let west = self.west.iter().map(|passage| (passage.span, west_mass));
        account_movements(supports, east.chain(west))
    }
}

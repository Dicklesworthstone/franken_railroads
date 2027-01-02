//! Synthetic movement truth for inference fixtures (§14.4).
//!
//! The corridor model schedules a pair of opposing trains. Exact support
//! accounting is also available for externally supplied linear traversals.
pub mod accounting;
pub mod admission;
pub mod corridor;
pub mod freight;
pub mod inference;
pub mod projection;
pub mod sampling;
pub mod verify;

use crate::GeneratedTopology;
use accounting::{
    AccountingError, MileageCoverage, SupportInterval, SupportTotals,
    account_movements_with_coverage,
};
use corridor::{ServiceTimetable, Timetable};
use frr_core::quantity::Kg;
use frr_net_schema::TrackSlot;
use std::collections::BTreeMap;

// The same pair of paths is stored directly on a meet and behind the
// schedule variant on a service. Share the public accounting methods
// without cloning either path or forcing callers to import a trait.
macro_rules! timetable_accounting {
    ($table:ty, $this:ident => ($east:expr, $west:expr)) => {
        impl $table {
            /// Charge the actual paths, including any siding used in a meet.
            pub fn totals_by_support<K: Copy + Ord>(
                &self,
                supports: &[SupportInterval<K>],
                east_mass: Kg,
                west_mass: Kg,
            ) -> Result<BTreeMap<K, SupportTotals>, AccountingError<K>> {
                self.totals_by_coverage(
                    supports.iter().map(|&cut| (cut, MileageCoverage::RouteAndTrack)),
                    east_mass,
                    west_mass,
                )
            }

            /// Use the infrastructure's explicit route and track classification.
            pub fn totals_by_coverage<K: Copy + Ord>(
                &$this,
                supports: impl IntoIterator<Item = (SupportInterval<K>, MileageCoverage)>,
                east_mass: Kg,
                west_mass: Kg,
            ) -> Result<BTreeMap<K, SupportTotals>, AccountingError<K>> {
                let east = $east.iter().map(|p| (p.span, east_mass));
                let west = $west.iter().map(|p| (p.span, west_mass));
                account_movements_with_coverage(supports, east.chain(west))
            }
        }
    };
}

timetable_accounting!(Timetable, self => (self.east, self.west));
timetable_accounting!(ServiceTimetable, self => (self.east(), self.west()));

impl GeneratedTopology {
    /// Reporting footprint of the two Shortline generator cards. Each emitted
    /// link has one physical track on a zero-based linear interval. The spine
    /// carries route mileage; passing sidings, industry spurs, the yard lead
    /// and the interchange lead add track mileage. This convention is local
    /// to these cards, not a general interpretation of a Roadbed track slot.
    pub fn mileage_supports<K: Copy>(
        &self,
        support: K,
    ) -> Vec<(SupportInterval<K>, MileageCoverage)> {
        self.graph
            .spans()
            .iter()
            .map(|span| {
                let coverage = match span.track() {
                    TrackSlot::Main(_) => MileageCoverage::RouteAndTrack,
                    TrackSlot::Siding(_)
                    | TrackSlot::Industry(_)
                    | TrackSlot::Yard(_)
                    | TrackSlot::Corridor => MileageCoverage::TrackOnly,
                };
                (
                    SupportInterval {
                        support,
                        link: span.link(),
                        start: frr_core::quantity::Mm::ZERO,
                        end: span.length(),
                        track_count: 1,
                    },
                    coverage,
                )
            })
            .collect()
    }
}

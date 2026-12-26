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

impl Timetable {
    /// Charge each train's gross mass over its actual scheduled spans. A train
    /// taking the siding contributes to that track, including its extra length.
    pub fn totals_by_support(
        &self,
        supports: &[SupportInterval],
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
        self.totals_by_coverage(
            supports
                .iter()
                .map(|&cut| (cut, MileageCoverage::RouteAndTrack)),
            east_mass,
            west_mass,
        )
    }

    /// Account for the traversed paths with an explicit route-vs-track mileage
    /// classification on each infrastructure interval.
    pub fn totals_by_coverage(
        &self,
        supports: impl IntoIterator<Item = (SupportInterval, MileageCoverage)>,
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
        let east = self.east.iter().map(|passage| (passage.span, east_mass));
        let west = self.west.iter().map(|passage| (passage.span, west_mass));
        account_movements_with_coverage(supports, east.chain(west))
    }
}

impl ServiceTimetable {
    /// Account for the actual paths, including a siding only for a real meet.
    pub fn totals_by_support(
        &self,
        supports: &[SupportInterval],
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
        self.totals_by_coverage(
            supports
                .iter()
                .map(|&cut| (cut, MileageCoverage::RouteAndTrack)),
            east_mass,
            west_mass,
        )
    }

    pub fn totals_by_coverage(
        &self,
        supports: impl IntoIterator<Item = (SupportInterval, MileageCoverage)>,
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
        let east = self.east().iter().map(|passage| (passage.span, east_mass));
        let west = self.west().iter().map(|passage| (passage.span, west_mass));
        account_movements_with_coverage(supports, east.chain(west))
    }
}

impl GeneratedTopology {
    /// Reporting footprint of the two Shortline generator cards. Each emitted
    /// link has one physical track on a zero-based linear interval. The spine
    /// carries route mileage; passing sidings, industry spurs, the yard lead
    /// and the interchange lead add track mileage. This convention is local
    /// to these cards, not a general interpretation of a Roadbed track slot.
    pub fn mileage_supports(&self, support: u32) -> Vec<(SupportInterval, MileageCoverage)> {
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

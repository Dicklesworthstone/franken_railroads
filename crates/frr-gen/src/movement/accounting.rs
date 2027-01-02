//! Exact movement exposure on a disjoint geographic reporting partition.
//!
//! Each cut describes one infrastructure interval and the number of parallel tracks on
//! it. Route and track denominators come from the infrastructure once, even
//! when no trains run. Each train contributes its mass times just the length
//! inside each cut. The resulting kg·mm can be converted by the report owner.

use std::collections::BTreeMap;

use frr_core::quantity::{Kg, KgMm, Mm, QuantityFault};
use frr_net_schema::{LinkId, LinkVersionRef, Measure, SpanRef, opening::Interval};

/// One half-open part of a support, measured along a versioned linear link.
/// Give disjoint parts of the same reporting region the same support ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportInterval<K = u32> {
    pub support: K,
    pub link: LinkVersionRef,
    pub start: Mm,
    pub end: Mm,
    pub track_count: u16,
}

impl<K> SupportInterval<K> {
    /// Charge each native interval to the caller's reporting geography.
    /// The caller identifies route mileage. A NET code alone cannot establish it.
    pub fn roadbed(support: K, part: &Interval<'_>, route: bool) -> (Self, MileageCoverage) {
        (
            Self {
                support,
                link: part.link,
                start: part.start,
                end: part.end,
                track_count: part.tracks().unwrap_or(0),
            },
            MileageCoverage::Reported { route },
        )
    }

    fn check_geometry(&self, found: LinkVersionRef) -> Result<(), AccountingError<K>> {
        if self.link != found {
            return Err(AccountingError::GeometryMismatch {
                expected: self.link,
                found,
            });
        }
        Ok(())
    }
}

/// How an interval contributes to the reporting region's infrastructure totals.
/// All variants accumulate gross mass-distance over the traversed overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MileageCoverage {
    /// Count its length once as route and count all declared tracks.
    RouteAndTrack,
    /// Count its tracks only, e.g. a passing siding with its own linear link.
    TrackOnly,
    /// An observed interval. Only this policy treats a zero count as
    /// unknown, whether or not this section contributes route mileage.
    Reported { route: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportTotals {
    pub mass_distance: KgMm,
    pub route_length: Mm,
    /// Sum over positively counted tracks. Use complete_track_length for density.
    pub track_length: Mm,
    /// Source length without a usable count, including untraveled track.
    pub uncounted_length: Mm,
}

impl SupportTotals {
    pub fn complete_track_length(&self) -> Option<Mm> {
        (self.uncounted_length == Mm::ZERO).then_some(self.track_length)
    }
}

impl Default for SupportTotals {
    fn default() -> Self {
        Self {
            mass_distance: KgMm::ZERO,
            route_length: Mm::ZERO,
            track_length: Mm::ZERO,
            uncounted_length: Mm::ZERO,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountingError<K = u32> {
    EmptyInterval(SupportInterval<K>),
    NoTracks(SupportInterval<K>),
    OverlappingIntervals {
        left: Box<SupportInterval<K>>,
        right: Box<SupportInterval<K>>,
    },
    GeometryMismatch {
        expected: LinkVersionRef,
        found: LinkVersionRef,
    },
    CircularTraversal(LinkVersionRef),
    Quantity(QuantityFault),
}

impl<K: std::fmt::Debug> std::fmt::Display for AccountingError<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "movement accounting: {self:?}")
    }
}
impl<K: std::fmt::Debug> std::error::Error for AccountingError<K> {}
impl<K> From<QuantityFault> for AccountingError<K> {
    fn from(value: QuantityFault) -> Self {
        Self::Quantity(value)
    }
}

/// Total traversals over the selected geography. Gaps and links outside the
/// partition contribute nothing. Each represented link must use one geometry
/// revision throughout. Track slots on the same link share its route chainage.
/// A traversal in either direction occupies its schema-normalized span.
///
/// Input traversals stream through the sorted interval index. No train roster
/// or individual movement appears in the returned totals.
pub fn account_movements<K: Copy + Ord>(
    supports: &[SupportInterval<K>],
    traversals: impl IntoIterator<Item = (SpanRef, Kg)>,
) -> Result<BTreeMap<K, SupportTotals>, AccountingError<K>> {
    let route = supports
        .iter()
        .map(|&cut| (cut, MileageCoverage::RouteAndTrack));
    account_movements_with_coverage(route, traversals)
}

/// Account for an explicit mileage classification on each cut. All cuts,
/// including track-only cuts, undergo the same geometry and overlap checks.
/// A track-only cut still contributes track length without traffic and the
/// actual gross mass-distance of any train that traverses it.
pub fn account_movements_with_coverage<K: Copy + Ord>(
    supports: impl IntoIterator<Item = (SupportInterval<K>, MileageCoverage)>,
    traversals: impl IntoIterator<Item = (SpanRef, Kg)>,
) -> Result<BTreeMap<K, SupportTotals>, AccountingError<K>> {
    let mut links = BTreeMap::<LinkId, Vec<SupportInterval<K>>>::new();
    let mut totals = BTreeMap::<K, SupportTotals>::new();
    for (cut, coverage) in supports {
        if cut.start >= cut.end {
            return Err(AccountingError::EmptyInterval(cut));
        }
        if cut.track_count == 0 && !matches!(coverage, MileageCoverage::Reported { .. }) {
            return Err(AccountingError::NoTracks(cut));
        }
        let cuts = links.entry(cut.link.link).or_default();
        if let Some(prior) = cuts.last() {
            prior.check_geometry(cut.link)?;
        }
        cuts.push(cut);

        let length = cut.end.get() - cut.start.get();
        let track_length = length
            .checked_mul(u64::from(cut.track_count))
            .ok_or(QuantityFault::Overflow)?;
        let row = totals.entry(cut.support).or_default();
        if cut.track_count == 0 {
            row.uncounted_length = row.uncounted_length.checked_add(Mm::new(length))?;
        }
        if matches!(
            coverage,
            MileageCoverage::RouteAndTrack | MileageCoverage::Reported { route: true }
        ) {
            row.route_length = row.route_length.checked_add(Mm::new(length))?;
        }
        row.track_length = row.track_length.checked_add(Mm::new(track_length))?;
    }

    for cuts in links.values_mut() {
        cuts.sort_unstable_by_key(|c| (c.start, c.end, c.support));
        for pair in cuts.windows(2) {
            if pair[1].start < pair[0].end {
                return Err(AccountingError::OverlappingIntervals {
                    left: Box::new(pair[0]),
                    right: Box::new(pair[1]),
                });
            }
        }
    }

    #[cfg(feature = "mut-acc-f64")]
    let mut floating = BTreeMap::<K, f64>::new();
    for (span, mass) in traversals {
        let link = span.link();
        let Some(cuts) = links.get(&link.link) else {
            continue;
        };
        cuts[0].check_geometry(link)?;
        let (Measure::Linear { s: start }, Measure::Linear { s: end }) = (span.start(), span.end())
        else {
            return Err(AccountingError::CircularTraversal(link));
        };
        let first = cuts.partition_point(|c| c.end <= start);
        for cut in &cuts[first..] {
            if cut.start >= end {
                break;
            }
            let length = end.min(cut.end).get() - start.max(cut.start).get();
            #[cfg(feature = "mut-prorate-whole-span")]
            let overlaps_boundary = length != end.get() - start.get();
            #[cfg(feature = "mut-prorate-whole-span")]
            let length = if overlaps_boundary {
                eprintln!("MUTANT_ACTIVATED: mut-prorate-whole-span (first support gets all)");
                end.get() - start.get()
            } else {
                length
            };
            let contribution = mass.checked_mul_mm(Mm::new(length))?;
            let row = totals
                .get_mut(&cut.support)
                .expect("each support initialized above");
            #[cfg(not(feature = "mut-acc-f64"))]
            {
                row.mass_distance = row.mass_distance.checked_add(contribution)?;
            }
            #[cfg(feature = "mut-acc-f64")]
            {
                if floating.is_empty() {
                    eprintln!("MUTANT_ACTIVATED: mut-acc-f64 (floating kg·mm sum)");
                }
                let running = floating.entry(cut.support).or_default();
                *running += contribution.get() as f64;
                row.mass_distance = KgMm::new(*running as i128);
            }
            #[cfg(feature = "mut-prorate-whole-span")]
            if overlaps_boundary {
                break;
            }
        }
    }
    Ok(totals)
}

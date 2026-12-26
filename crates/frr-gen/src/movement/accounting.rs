//! Exact movement exposure on a disjoint geographic reporting partition.
//!
//! Each cut describes one infrastructure interval and the number of parallel tracks on
//! it. Route and track denominators come from the infrastructure once, even
//! when no trains run. Each train contributes its mass times just the length
//! inside each cut. The resulting kg·mm can be converted by the report owner.

use std::collections::BTreeMap;

use frr_core::quantity::{Kg, KgMm, Mm, QuantityFault};
use frr_net_schema::{GeometryVersionId, LinkId, LinkVersionRef, Measure, SpanRef};

/// One half-open part of a support, measured along a versioned linear link.
/// Give disjoint parts of the same reporting region the same support ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportInterval {
    pub support: u32,
    pub link: LinkVersionRef,
    pub start: Mm,
    pub end: Mm,
    pub track_count: u16,
}

/// How an interval contributes to the reporting region's infrastructure totals.
/// Both variants accumulate gross mass-distance over the traversed overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MileageCoverage {
    /// Count its length once as route and count all declared tracks.
    RouteAndTrack,
    /// Count its tracks only, e.g. a passing siding with its own linear link.
    TrackOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportTotals {
    pub mass_distance: KgMm,
    pub route_length: Mm,
    pub track_length: Mm,
}

impl Default for SupportTotals {
    fn default() -> Self {
        Self {
            mass_distance: KgMm::ZERO,
            route_length: Mm::ZERO,
            track_length: Mm::ZERO,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountingError {
    EmptyInterval(SupportInterval),
    NoTracks(SupportInterval),
    OverlappingIntervals {
        left: Box<SupportInterval>,
        right: Box<SupportInterval>,
    },
    GeometryMismatch {
        expected: LinkVersionRef,
        found: LinkVersionRef,
    },
    CircularTraversal(LinkVersionRef),
    Quantity(QuantityFault),
}

impl std::fmt::Display for AccountingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "movement accounting: {self:?}")
    }
}
impl std::error::Error for AccountingError {}
impl From<QuantityFault> for AccountingError {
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
pub fn account_movements(
    supports: &[SupportInterval],
    traversals: impl IntoIterator<Item = (SpanRef, Kg)>,
) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
    account_movements_with_coverage(
        supports
            .iter()
            .map(|&cut| (cut, MileageCoverage::RouteAndTrack)),
        traversals,
    )
}

/// Account for an explicit mileage classification on each cut. All cuts,
/// including track-only cuts, undergo the same geometry and overlap checks.
/// A track-only cut still contributes track length without traffic and the
/// actual gross mass-distance of any train that traverses it.
pub fn account_movements_with_coverage(
    supports: impl IntoIterator<Item = (SupportInterval, MileageCoverage)>,
    traversals: impl IntoIterator<Item = (SpanRef, Kg)>,
) -> Result<BTreeMap<u32, SupportTotals>, AccountingError> {
    let mut links: BTreeMap<LinkId, (GeometryVersionId, Vec<SupportInterval>)> = BTreeMap::new();
    let mut totals = BTreeMap::<u32, SupportTotals>::new();
    for (cut, coverage) in supports {
        if cut.start >= cut.end {
            return Err(AccountingError::EmptyInterval(cut));
        }
        if cut.track_count == 0 {
            return Err(AccountingError::NoTracks(cut));
        }
        let (version, cuts) = links
            .entry(cut.link.link)
            .or_insert_with(|| (cut.link.geometry_version, Vec::new()));
        if *version != cut.link.geometry_version {
            return Err(AccountingError::GeometryMismatch {
                expected: LinkVersionRef {
                    link: cut.link.link,
                    geometry_version: *version,
                },
                found: cut.link,
            });
        }
        cuts.push(cut);

        let length = cut.end.get() - cut.start.get();
        let track_length = length
            .checked_mul(u64::from(cut.track_count))
            .ok_or(QuantityFault::Overflow)?;
        let row = totals.entry(cut.support).or_default();
        if coverage == MileageCoverage::RouteAndTrack {
            row.route_length = row.route_length.checked_add(Mm::new(length))?;
        }
        row.track_length = row.track_length.checked_add(Mm::new(track_length))?;
    }

    for (_, cuts) in links.values_mut() {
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
    let mut floating = BTreeMap::<u32, f64>::new();
    for (span, mass) in traversals {
        let link = span.link();
        let Some((version, cuts)) = links.get(&link.link) else {
            continue;
        };
        if *version != link.geometry_version {
            return Err(AccountingError::GeometryMismatch {
                expected: LinkVersionRef {
                    link: link.link,
                    geometry_version: *version,
                },
                found: link,
            });
        }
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

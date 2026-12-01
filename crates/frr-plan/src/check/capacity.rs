//! Independent cumulative occupancy check for dated resource allocations (§16.6).
//! Quantities on one resource must use the same unit. The caller supplies the
//! combined occurrences and surviving commitments for one scenario, retaining
//! their distinct typed identities. This checks simultaneous use, not mobile
//! resource positioning, rights, or the availability of staff between jobs.

use frr_core::time::{Tick, TickInterval};
use std::collections::{BTreeMap, btree_map::Entry};

/// Absolute available quantity during this half-open interval. A zero-capacity
/// window is an evidenced outage. Uncovered time has unknown capacity.
#[derive(Debug, Clone, Copy)]
pub struct CapacityWindow<R> {
    pub resource: R,
    pub interval: TickInterval,
    pub capacity: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Occupancy<R, S> {
    pub resource: R,
    pub interval: TickInterval,
    pub quantity: u32,
    pub source: S,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overload<R, S> {
    pub resource: R,
    pub interval: TickInterval,
    pub capacity: u32,
    pub required: u64,
    /// Total active quantity per contributing occurrence or commitment.
    pub contributors: BTreeMap<S, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacityReport<R, S> {
    pub peaks: BTreeMap<R, u64>,
    /// First overloaded interval per resource, in resource order. Each
    /// interval ends at the next booking or supply boundary on that resource.
    pub conflicts: Vec<Overload<R, S>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapacityFault<R, S> {
    ReversedOccupancy {
        resource: R,
        source: S,
        interval: TickInterval,
    },
    ReversedSupply {
        resource: R,
        interval: TickInterval,
    },
    OverlappingSupply {
        resource: R,
        interval: TickInterval,
    },
    MissingCapacity {
        resource: R,
        interval: TickInterval,
        contributors: BTreeMap<S, u64>,
    },
    QuantityOverflow {
        resource: R,
        at: Tick,
    },
}

// Release-before-start ordering also handles adjacent supply windows.
#[derive(Debug, Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
enum Change<S> {
    Release(S, u32),
    EndSupply,
    BeginSupply(Tick, u32),
    Start(S, u32),
}

/// Sweep half-open occupancy and supply windows. Disjoint supplied periods
/// may have different capacities. Missing or overlapping supply on a used
/// resource is a typed input fault. Unused resources, empty intervals, and
/// zero-quantity bookings require no capacity. Inverted bookings are invalid.
///
/// Sorting k boundaries costs O(k log k). Contributors are copied once for
/// the first conflict on each resource, or when reporting missing coverage.
pub fn check_capacity<R: Ord + Copy, S: Ord + Copy>(
    supply: &[CapacityWindow<R>],
    claims: &[Occupancy<R, S>],
) -> Result<CapacityReport<R, S>, CapacityFault<R, S>> {
    let mut events: BTreeMap<R, Vec<(Tick, Change<S>)>> = BTreeMap::new();
    if let Some(claim) = claims
        .iter()
        .filter(|c| c.interval.start > c.interval.end)
        .min_by_key(|c| (c.resource, c.interval.start, c.interval.end, c.source))
    {
        return Err(CapacityFault::ReversedOccupancy {
            resource: claim.resource,
            source: claim.source,
            interval: claim.interval,
        });
    }
    for claim in claims
        .iter()
        .filter(|c| c.quantity > 0 && !c.interval.is_empty())
    {
        let changes = events.entry(claim.resource).or_default();
        changes.push((
            claim.interval.start,
            Change::Start(claim.source, claim.quantity),
        ));
        changes.push((
            claim.interval.end,
            Change::Release(claim.source, claim.quantity),
        ));
    }
    if let Some(row) = supply
        .iter()
        .filter(|s| s.interval.start > s.interval.end && events.contains_key(&s.resource))
        .min_by_key(|s| (s.resource, s.interval.start, s.interval.end))
    {
        return Err(CapacityFault::ReversedSupply {
            resource: row.resource,
            interval: row.interval,
        });
    }
    for row in supply.iter().filter(|s| !s.interval.is_empty()) {
        if let Some(changes) = events.get_mut(&row.resource) {
            changes.push((
                row.interval.start,
                Change::BeginSupply(row.interval.end, row.capacity),
            ));
            changes.push((row.interval.end, Change::EndSupply));
        }
    }
    let mut report = CapacityReport {
        peaks: BTreeMap::new(),
        conflicts: Vec::new(),
    };
    for (resource, mut changes) in events {
        changes.sort_unstable();
        let mut active = BTreeMap::<S, u64>::new();
        let mut available: Option<(Tick, u32)> = None;
        let mut peak = 0;
        let mut total = 0u64;
        let mut first_overload = None;
        let mut changes = changes.into_iter().peekable();
        while let Some((at, change)) = changes.next() {
            match change {
                Change::Release(source, qty) => {
                    if let Entry::Occupied(mut e) = active.entry(source) {
                        *e.get_mut() -= u64::from(qty);
                        if *e.get() == 0 {
                            e.remove();
                        }
                    }
                    total -= u64::from(qty);
                }
                Change::EndSupply => available = None,
                Change::BeginSupply(end, cap) => {
                    if let Some((prior_end, _)) = available {
                        let interval = TickInterval {
                            start: at,
                            end: prior_end.min(end),
                        };
                        return Err(CapacityFault::OverlappingSupply { resource, interval });
                    }
                    available = Some((end, cap));
                }
                Change::Start(source, qty) => {
                    total = total
                        .checked_add(u64::from(qty))
                        .ok_or(CapacityFault::QuantityOverflow { resource, at })?;
                    *active.entry(source).or_default() += u64::from(qty);
                }
            }
            let Some(&(next, _)) = changes.peek() else {
                break;
            };
            if next == at || total == 0 {
                continue;
            }
            peak = peak.max(total);
            let interval = TickInterval {
                start: at,
                end: next,
            };
            let Some((_, capacity)) = available else {
                return Err(CapacityFault::MissingCapacity {
                    resource,
                    interval,
                    contributors: active,
                });
            };
            if total > u64::from(capacity) && first_overload.is_none() {
                first_overload = Some(Overload {
                    resource,
                    interval,
                    capacity,
                    required: total,
                    contributors: active.clone(),
                });
            }
        }
        report.peaks.insert(resource, peak);
        report.conflicts.extend(first_overload);
    }
    Ok(report)
}

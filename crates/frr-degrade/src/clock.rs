//! Work clocks are projections of ordered events. Work never erases the
//! passing mass that accrued before it.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Exact US reporting boundary. No per-passage conversion or rounding.
pub const KG_PER_MGT: i128 = 907_184_740;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ClockKind {
    ValidSearch,
    Grind,
    Tamp,
}

/// The inspection reducer supplies a valid search only on the portion
/// actually searched. Bookings and work attempts cannot reset these clocks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClockReset {
    pub work: CompletedWorkId,
    pub kind: ClockKind,
    pub at: EventKey,
    pub installation: InstallationId,
    pub mapping: MappingVersionId,
    pub slot: TrackSlotRef,
    pub coverage: SpanCoverage,
}

impl ClockReset {
    pub(crate) fn check(&self, ctx: &ExposureContext<'_>) -> Result<(), ExposureError> {
        let mapping = ctx
            .assets
            .mapping(self.mapping)
            .ok_or(ExposureError::InactiveMapping(self.mapping))?;
        let asset = ctx
            .assets
            .resolve_at(mapping.asset, ctx.at(self.at)?, ctx.evidence)?
            .filter(|v| v.mapping == Some(self.mapping))
            .ok_or(ExposureError::InactiveMapping(self.mapping))?;
        let applicable = match self.kind {
            ClockKind::ValidSearch | ClockKind::Grind => {
                matches!(asset.record.kind, AssetKind::Rail | AssetKind::Weld)
            }
            ClockKind::Tamp => matches!(
                asset.record.kind,
                AssetKind::Ballast | AssetKind::Subgrade | AssetKind::TieCohort
            ),
        };
        if !applicable
            || mapping.network_version != self.slot.network
            || mapping.installation != Some(self.installation)
        {
            return Err(ExposureError::InvalidReset);
        }
        // Both endpoints can lie on the right rail with a different plug in
        // between. Require the entire reset interval to be covered.
        let mut spans = Vec::new();
        for piece in &mapping.coverage {
            if piece.span.link() == self.slot.link && piece.span.track() == self.slot.track {
                spans.extend(self.slot.pieces(piece.span)?);
            }
        }
        spans.sort_unstable();
        for run in self.slot.pieces(self.coverage)? {
            let mut at = run.start_mm;
            for span in &spans {
                if span.intersect(run)? && span.contains(at) {
                    at = span.end_mm.min(run.end_mm);
                }
            }
            if at != run.end_mm {
                return Err(ExposureError::InvalidReset);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExposureTotals {
    pub passed_kg: i128,
    pub gross_kg_mm: i128,
    pub axles: u64,
}

impl ExposureTotals {
    fn add(&mut self, p: &Projection, length_mm: u64) -> Result<(), ExposureError> {
        self.passed_kg = self
            .passed_kg
            .checked_add(p.passed_kg)
            .ok_or(ExposureError::Overflow)?;
        self.axles = self
            .axles
            .checked_add(p.axles)
            .ok_or(ExposureError::Overflow)?;
        let kg_mm = p
            .passed_kg
            .checked_mul(i128::from(length_mm))
            .ok_or(ExposureError::Overflow)?;
        self.gross_kg_mm = self
            .gross_kg_mm
            .checked_add(kg_mm)
            .ok_or(ExposureError::Overflow)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkClock {
    pub work: CompletedWorkId,
    pub at: EventKey,
    pub since: ExposureTotals,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntervalExposure {
    pub interval: Interval,
    pub total: ExposureTotals,
    pub by_designation: BTreeMap<DesignationId, ExposureTotals>,
    /// An absent origin is unknown. It does not mean a search at time zero.
    pub clocks: BTreeMap<ClockKind, WorkClock>,
}

impl ExposureLedger {
    /// History through an inclusive event cut on the same physical axis.
    /// Retain each mapping's network and designation on its projections.
    /// A geometry change requires its own pinned coordinates. Never transfer
    /// a partial search to a new coordinate by assuming a length ratio.
    pub fn profile(
        &self,
        installation: InstallationId,
        slot: TrackSlotRef,
        coverage: SpanCoverage,
        through: EventKey,
    ) -> Result<Vec<IntervalExposure>, ExposureError> {
        if !self
            .periods()
            .iter()
            .any(|s| s.slot == slot && s.from <= through && through < s.to)
        {
            return Err(ExposureError::TimeOrder);
        }
        let same = |other: TrackSlotRef| other.link == slot.link && other.track == slot.track;
        let hits: Vec<_> = self
            .components
            .iter()
            .filter(|p| p.installation == installation && same(p.slot) && p.at <= through)
            .collect();
        let mut resets = Vec::new();
        for r in self
            .resets
            .iter()
            .filter(|r| r.installation == installation && same(r.slot) && r.at <= through)
        {
            for part in slot.pieces(r.coverage)? {
                resets.push((part, r));
            }
        }
        let mut result = Vec::new();
        for run in slot.pieces(coverage)? {
            let mut edges = BTreeSet::from([run.start_mm, run.end_mm]);
            for part in hits
                .iter()
                .map(|p| p.interval)
                .chain(resets.iter().map(|(i, _)| *i))
            {
                if run.intersect(part)? {
                    edges.extend([part.start_mm.max(run.start_mm), part.end_mm.min(run.end_mm)]);
                }
            }
            let mut start = run.start_mm;
            for end in edges.into_iter().skip(1) {
                let mut piece = IntervalExposure {
                    interval: Interval {
                        start_mm: start,
                        end_mm: end,
                        ..run
                    },
                    total: ExposureTotals::default(),
                    by_designation: BTreeMap::new(),
                    clocks: BTreeMap::new(),
                };
                for (range, r) in &resets {
                    if range.contains(start)
                        && piece
                            .clocks
                            .get(&r.kind)
                            .is_none_or(|clock| clock.at < r.at)
                    {
                        piece.clocks.insert(
                            r.kind,
                            WorkClock {
                                at: r.at,
                                work: r.work,
                                since: ExposureTotals::default(),
                            },
                        );
                    }
                }
                for p in hits.iter().filter(|p| p.interval.contains(start)) {
                    piece.total.add(p, end - start)?;
                    piece
                        .by_designation
                        .entry(p.designation)
                        .or_default()
                        .add(p, end - start)?;
                    for clock in piece.clocks.values_mut().filter(|clock| p.at > clock.at) {
                        clock.since.add(p, end - start)?;
                    }
                }
                // No passage or qualifying work is no proof of installation.
                if !piece.by_designation.is_empty() || !piece.clocks.is_empty() {
                    result.push(piece);
                }
                start = end;
            }
        }
        Ok(result)
    }
}

/// First and last possible event for the represented load. For a resolved
/// crossing these keys coincide. Keep the total order even at equal ticks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoadWindow {
    pub first: EventKey,
    pub last: EventKey,
    pub kg: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coalescing {
    Certified { at: EventKey, kg: i128 },
    Refine { at: EventKey },
    Insufficient { window: LoadWindow },
}

/// Can the caller replace these loads by their sum at the last event?
/// Limits are remaining kilograms, after accounting for prior traffic.
/// Any intervening inspection or work boundary also observes the prefix.
pub fn coalesce(
    loads: &[LoadWindow],
    remaining: &[i128],
    boundaries: &[EventKey],
) -> Result<Coalescing, ExposureError> {
    let end = loads.last().ok_or(ExposureError::Axles)?.last;
    let mut prior = None;
    let mut kg = 0_i128;
    if remaining.iter().any(|&n| n <= 0) {
        return Err(ExposureError::Axles);
    }
    for load in loads {
        if load.first > load.last || prior.is_some_and(|key| key > load.first) {
            return Err(ExposureError::TimeOrder);
        }
        if load.kg <= 0 {
            return Err(ExposureError::Axles);
        }
        prior = Some(load.last);
        let after = kg.checked_add(load.kg).ok_or(ExposureError::Overflow)?;
        let binding = remaining.iter().any(|&n| kg < n && n <= after);
        if (binding && load.first != load.last)
            || boundaries
                .iter()
                .any(|&k| load.first <= k && k <= load.last)
        {
            return Ok(Coalescing::Insufficient { window: *load });
        }
        if load.last < end && (binding || boundaries.iter().any(|&k| load.last < k && k < end)) {
            return Ok(Coalescing::Refine { at: load.last });
        }
        kg = after;
    }
    Ok(Coalescing::Certified { at: end, kg })
}

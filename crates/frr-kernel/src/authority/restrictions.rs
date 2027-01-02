//! Pinned movement restrictions. Compare positions on the same physical
//! measure, including either side of a seam. Only whole-unit, all-movement
//! orders are safe to put in the display cache.
use super::*;
use frr_mow::{SlowOrder, WorkWindow};
use frr_net_schema::{SpanSet, SpanSetBasis, TrackSlot, rights::DirectedSpan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionError {
    WrongVersion,
    InvalidInterval,
    DuplicateRevision,
    UnknownUnit(UnitId),
    OutsideCoverage,
    InvalidSelector,
    ConflictingGeometry,
    InvalidSource,
}

fn pieces(s: SpanRef) -> impl Iterator<Item = (u64, u64)> {
    let x = s.start().offset().get();
    let y = s.end().offset().get();
    let end = if x > y {
        s.start().period().expect("circular").get()
    } else {
        y
    };
    std::iter::once((x, end)).chain((x > y && y != 0).then_some((0, y)))
}

fn intersections(a: SpanRef, b: SpanRef) -> Result<Vec<(u64, u64)>, ProjectionError> {
    if a.link().link != b.link().link {
        return Ok(vec![]);
    }
    if a.link() != b.link() || a.start().period() != b.start().period() {
        return Err(ProjectionError::ConflictingGeometry);
    }
    if a.track() != b.track()
        && a.track() != TrackSlot::Corridor
        && b.track() != TrackSlot::Corridor
    {
        return Ok(vec![]);
    }
    let mut v = Vec::new();
    for (lo, hi) in pieces(a) {
        for (x, y) in pieces(b) {
            if lo < y && x < hi {
                v.push((lo.max(x), hi.min(y)))
            }
        }
    }
    Ok(v)
}

fn slice(s: SpanRef, x: u64, y: u64) -> Result<SpanRef, ProjectionError> {
    let r = match s.start().period() {
        Some(p) => {
            let end = if x != 0 && y == p.get() { 0 } else { y };
            SpanRef::circular(s.link(), Mm::new(x), Mm::new(end), p, s.track())
        }
        None => SpanRef::linear(s.link(), Mm::new(x), Mm::new(y), s.track()),
    };
    r.map_err(|_| ProjectionError::OutsideCoverage)
}

fn contains(spans: &[SpanRef], s: SpanRef) -> bool {
    let mut sum = 0u128;
    for &span in spans.iter().filter(|a| a.track() == s.track()) {
        let Ok(xs) = intersections(span, s) else {
            return false;
        };
        sum += xs.into_iter().map(|(x, y)| u128::from(y - x)).sum::<u128>();
    }
    sum == u128::from(s.length().get())
}

impl ResourceCoverage {
    pub fn contains(&self, s: SpanRef) -> bool {
        contains(&self.spans, s)
    }
}

impl AuthorityRules {
    fn project(
        &self,
        network: TwinVersionRef,
        areas: &[SpanRef],
    ) -> Result<Vec<(UnitId, SpanRef)>, ProjectionError> {
        use ProjectionError::*;
        if network != self.network {
            return Err(WrongVersion);
        }
        SpanSet::new(areas.to_vec(), SpanSetBasis::Explicit).map_err(|_| OutsideCoverage)?;
        let mut coverage = vec![];
        for &s in areas {
            let mut covered = Vec::new();
            for (&id, track) in &self.tracks {
                for &axis in &track.unit.coverage.spans {
                    for (x, y) in intersections(axis, s)? {
                        covered.push((x, y));
                        coverage.push((id, slice(axis, x, y)?));
                    }
                }
            }
            // Count a shared physical slice once. A duplicate mapping at
            // one end cannot make up for an unrepresented gap elsewhere.
            covered.sort_unstable();
            for (mut cursor, end) in pieces(s) {
                for &(lo, hi) in &covered {
                    if lo > cursor {
                        break;
                    }
                    cursor = cursor.max(hi);
                }
                if cursor < end {
                    return Err(OutsideCoverage);
                }
            }
        }
        if coverage.is_empty() {
            return Err(OutsideCoverage);
        }
        coverage.sort_by_key(|(u, s)| (*u, s.canonical_bytes()));
        Ok(coverage)
    }

    pub fn project_order(
        &self,
        order: &SlowOrder,
        to: Option<Tick>,
    ) -> Result<UnitRestriction, ProjectionError> {
        let row = UnitRestriction {
            source: order.id,
            revision: order.revision().digest,
            network_version: order.network_version,
            coverage: self.project(order.network_version, &order.coverage)?,
            applies_to: order.applies_to,
            max_mm_s: order.speed_cap_mm_per_s,
            from: order.effective_from,
            to,
            cause: order.cause,
        };
        self.validate_order(&row)?;
        Ok(row)
    }

    pub fn project_window(&self, w: &WorkWindow) -> Result<UnitWorkWindow, ProjectionError> {
        w.validate().map_err(|_| ProjectionError::InvalidSource)?;
        let units = self
            .project(w.network_version, &w.affected_spans)?
            .into_iter()
            .map(|(u, _)| u)
            .collect();
        Ok(UnitWorkWindow {
            source: w.id,
            units,
            from: w.requested.start,
            to: w.requested.end,
        })
    }

    pub(crate) fn validate_order(&self, row: &UnitRestriction) -> Result<(), ProjectionError> {
        use ProjectionError::*;
        if row.network_version != self.network {
            return Err(WrongVersion);
        }
        if row.to.is_some_and(|end| end <= row.from) {
            return Err(InvalidInterval);
        }
        if row.applies_to.0 == 0 {
            return Err(InvalidSelector);
        }
        if SlowOrderId::from_bytes(&row.source.to_bytes()) != Some(row.source) {
            return Err(InvalidSource);
        }
        if row.coverage.is_empty() {
            return Err(OutsideCoverage);
        }
        let mut seen = BTreeMap::<UnitId, Vec<SpanRef>>::new();
        for &(id, s) in &row.coverage {
            let track = self.track(id).ok_or(UnknownUnit(id))?;
            if !track.unit.coverage.contains(s) {
                return Err(OutsideCoverage);
            }
            seen.entry(id).or_default().push(s);
        }
        for spans in seen.into_values() {
            SpanSet::new(spans, SpanSetBasis::Explicit).map_err(|_| OutsideCoverage)?;
        }
        Ok(())
    }
}

impl UnitRestriction {
    pub fn active(&self, t: Tick) -> bool {
        self.from <= t && self.to.is_none_or(|end| t < end)
    }

    pub(crate) fn matches(
        &self,
        id: UnitId,
        t: Tick,
        class: MovementClassSet,
        path: &[DirectedSpan],
    ) -> bool {
        self.active(t)
            && self.applies_to.0 & class.0 != 0
            && self.coverage.iter().any(|&(u, s)| {
                u == id
                    && path.iter().any(|p| {
                        p.span.track() == s.track()
                            && intersections(p.span, s).is_ok_and(|x| !x.is_empty())
                    })
            })
    }

    pub(crate) fn whole(&self, u: &AuthorityUnit, t: Tick) -> bool {
        if self.applies_to.0 != u16::MAX || !self.active(t) {
            return false;
        }
        let slices = self
            .coverage
            .iter()
            .filter_map(|&(id, s)| (id == u.id).then_some(s))
            .collect::<Vec<_>>();
        u.coverage.spans.iter().all(|&s| contains(&slices, s))
    }
}

impl UnitWorkWindow {
    pub fn active(&self, t: Tick) -> bool {
        self.from <= t && t < self.to
    }
}

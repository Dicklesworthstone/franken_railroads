//! Project the original, immutable support. Intersections are half-open
//! and points at a split go to the piece beginning there. The very last
//! endpoint belongs to the last piece. No attribute quantity is allocated.
use super::{
    Assignment, ChainageInterval, Disposition, Fault, LineageReport, Survey, SurveyFootprint,
};
use frr_claim::Additivity;
use frr_core::quantity::Mm;
use frr_net_schema::{
    FirstKnown, Ledger, LineageEvidence, LinkVersionRef, Measure, Orientation, PointRef, Side,
    SpanRef, Subject, TrackSlot,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportMap {
    Span {
        source: SpanRef,
        target: SpanRef,
        direction: Orientation,
        residual_mm: i128,
        evidence: LineageEvidence,
    },
    Point {
        source: PointRef,
        target: PointRef,
        direction: Orientation,
        evidence: LineageEvidence,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Mapped,
    Retired,
    Queued,
    /// The ledger refers to another link or geometry. Its offsets are
    /// never interpreted against the offered old release.
    Unbound,
    /// A positive interval would become empty at mm resolution.
    Collapsed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimTransfer {
    pub first_known: FirstKnown,
    pub outcome: Outcome,
    pub maps: Vec<SupportMap>,
    pub extensive_held: bool,
}

/// The same source track multiplicity on both measures. New TRACKS
/// observations are not an allocation rule. Unreported counts stay None.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Balance {
    pub old_mm: u64,
    pub new_mm: u64,
    pub old_track_mm: Option<u128>,
    pub new_track_mm: Option<u128>,
    pub resurvey: bool,
}

impl Assignment {
    pub(super) fn offset(&self, x: u64) -> u64 {
        let i = self.knots.partition_point(|k| k[0] < x).max(1);
        let ([a, u], [b, v]) = (self.knots[i - 1], self.knots[i]);
        let d = u128::from(b - a);
        let delta = (u128::from(x - a) * u128::from(v.abs_diff(u)) + d / 2) / d;
        let moved = if u > v {
            u - delta as u64
        } else {
            u + delta as u64
        };
        if cfg!(feature = "mut-replay-old-offsets")
            && self.old.geometry_version != self.new.geometry_version
            && x != moved
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-replay-old-offsets (read a predecessor offset on a revised geometry)"
            );
            return x;
        }
        moved
    }

    fn map_span(
        &self,
        r: ChainageInterval,
        a: &SurveyFootprint,
        b: &SurveyFootprint,
        track: TrackSlot,
    ) -> Option<SupportMap> {
        let (x, y) = (self.offset(r.start), self.offset(r.end));
        let source = span(a, r, track)?;
        let target = span(
            b,
            ChainageInterval {
                start: x.min(y),
                end: x.max(y),
            },
            track,
        )?;
        let residual_mm = i128::from(target.length().get()) - i128::from(source.length().get());
        Some(SupportMap::Span {
            source,
            target,
            direction: self.direction,
            residual_mm,
            evidence: self.evidence,
        })
    }

    fn map_point(&self, source: PointRef, b: &SurveyFootprint) -> Option<SupportMap> {
        let offset = self.offset(source.s.offset().get());
        if offset > b.full().end {
            return None;
        }
        let s = if b.shape_is_loop() {
            Measure::Circular {
                s: Mm::new(offset % b.full().end),
                period: Mm::new(b.full().end),
            }
        } else {
            Measure::Linear { s: Mm::new(offset) }
        };
        let side = match (self.direction, source.side) {
            (Orientation::Reversed, Some(Side::Left)) => Some(Side::Right),
            (Orientation::Reversed, Some(Side::Right)) => Some(Side::Left),
            (_, s) => s,
        };
        let target = PointRef::new(self.new, s, source.track, side).ok()?;
        Some(SupportMap::Point {
            source,
            target,
            direction: self.direction,
            evidence: self.evidence,
        })
    }
}

fn span(f: &SurveyFootprint, r: ChainageInterval, t: TrackSlot) -> Option<SpanRef> {
    if r.start >= r.end || r.end > f.full().end {
        return None;
    }
    if f.shape_is_loop() {
        let end = if r.end == f.full().end && r.start != 0 {
            0
        } else {
            r.end
        };
        SpanRef::circular(
            f.version,
            Mm::new(r.start),
            Mm::new(end),
            Mm::new(f.full().end),
            t,
        )
        .ok()
    } else {
        SpanRef::linear(f.version, Mm::new(r.start), Mm::new(r.end), t).ok()
    }
}

enum ClaimSupport {
    Point(PointRef),
    Span(SpanRef),
}
impl ClaimSupport {
    fn version(&self) -> LinkVersionRef {
        match self {
            Self::Point(p) => p.link,
            Self::Span(s) => s.link(),
        }
    }
    fn valid(&self, f: &SurveyFootprint) -> bool {
        let len = f.full().end;
        let period = f.shape_is_loop().then_some(Mm::new(len));
        match self {
            Self::Point(p) => {
                p.s.period() == period
                    && p.s.offset().get() <= len
                    && (!f.shape_is_loop() || p.s.offset().get() < len)
            }
            Self::Span(s) => {
                s.start().period() == period
                    && s.start().offset().get() <= len
                    && s.end().offset().get() <= len
            }
        }
    }

    fn map(
        &self,
        f: &SurveyFootprint,
        new: &Survey,
        parts: &[Assignment],
    ) -> Option<Vec<SupportMap>> {
        let mut maps = Vec::new();
        match *self {
            Self::Point(p) => {
                let x = p.s.offset().get();
                let m = parts.iter().find(|m| {
                    m.source.start <= x
                        && (x < m.source.end || x == f.full().end && x == m.source.end)
                })?;
                maps.push(m.map_point(p, &new.links[&m.new.link])?);
            }
            Self::Span(s) => {
                let (start, end) = (s.start().offset().get(), s.end().offset().get());
                let ranges = if start > end {
                    vec![
                        ChainageInterval {
                            start,
                            end: f.full().end,
                        },
                        ChainageInterval { start: 0, end },
                    ]
                } else {
                    vec![ChainageInterval { start, end }]
                };
                let mut accounted = 0;
                for range in ranges {
                    for m in parts {
                        if let Some(r) = range.intersect(m.source) {
                            maps.push(m.map_span(r, f, &new.links[&m.new.link], s.track())?);
                            accounted += r.length();
                        }
                    }
                }
                if accounted != s.length().get() {
                    return None;
                }
            }
        }
        Some(maps)
    }
}

fn balance(f: &SurveyFootprint, parts: &[Assignment]) -> Result<Balance, Fault> {
    let mut v = Balance {
        old_track_mm: Some(0),
        new_track_mm: Some(0),
        ..Balance::default()
    };
    for m in parts {
        if m.source.start != v.old_mm {
            return Err(Fault::Geometry);
        }
        v.old_mm = m.source.end;
        v.new_mm = v
            .new_mm
            .checked_add(m.target.length())
            .ok_or(Fault::Overflow)?;
        v.resurvey |= m
            .knots
            .windows(2)
            .any(|p| p[1][0] - p[0][0] != p[1][1].abs_diff(p[0][1]));
        for (r, s) in f.ranges() {
            let Some(piece) = m.source.intersect(r) else {
                continue;
            };
            let moved = m.offset(piece.start).abs_diff(m.offset(piece.end));
            let count =
                |old: Option<u128>, length| Some(old? + u128::from(s.tracks?) * u128::from(length));
            v.old_track_mm = count(v.old_track_mm, piece.length());
            v.new_track_mm = count(v.new_track_mm, moved);
        }
    }
    if v.old_mm != f.full().end
        || (!v.resurvey
            && (v.old_mm.abs_diff(v.new_mm) > 1
                || v.old_track_mm
                    .zip(v.new_track_mm)
                    .is_some_and(|(a, b)| a.abs_diff(b) > 1)))
    {
        return Err(Fault::Geometry);
    }
    Ok(v)
}

pub(super) fn transfer(
    r: &mut LineageReport,
    ledger: &Ledger,
    a: &Survey,
    b: &Survey,
) -> Result<(), Fault> {
    let retired: std::collections::BTreeSet<_> = r
        .components
        .iter()
        .filter(|c| c.dispositions.contains(&Disposition::Retire))
        .flat_map(|c| &c.old)
        .copied()
        .collect();
    let queued: std::collections::BTreeSet<_> =
        r.human_queue.iter().flat_map(|q| &q.old).copied().collect();
    let mut targets = std::collections::BTreeMap::<_, Vec<_>>::new();
    for (&id, maps) in &r.assignments {
        r.balances.insert(id, balance(&a.links[&id], maps)?);
        for m in maps {
            targets.entry(m.new.link).or_default().push(m.target);
        }
    }
    for (id, mut ranges) in targets {
        ranges.sort_unstable();
        let mut at = 0;
        for r in ranges {
            if r.start != at {
                return Err(Fault::Geometry);
            }
            at = r.end;
        }
        if at != b.links[&id].full().end {
            return Err(Fault::Geometry);
        }
    }
    for id in a.links.keys() {
        if [
            retired.contains(id),
            queued.contains(id),
            r.assignments.contains_key(id),
        ]
        .into_iter()
        .filter(|x| *x)
        .count()
            != 1
        {
            return Err(Fault::Geometry);
        }
    }
    for (&id, claim) in ledger.claims_map() {
        if id != claim.id {
            return Err(Fault::InvalidSupport(id));
        }
        let support = match claim.subject {
            Subject::Point(p) => ClaimSupport::Point(p),
            Subject::Span(s) => ClaimSupport::Span(s),
            _ => continue,
        };
        let version = support.version();
        let link = version.link;
        let mut moved = ClaimTransfer {
            first_known: r.time.first_known.clone(),
            outcome: Outcome::Unbound,
            maps: Vec::new(),
            extensive_held: matches!(claim.additivity, Additivity::Extensive { .. }),
        };
        if let Some(f) = a.links.get(&link)
            && f.version == version
        {
            if !support.valid(f) {
                return Err(Fault::InvalidSupport(id));
            }
            moved.outcome = if retired.contains(&link) {
                Outcome::Retired
            } else if queued.contains(&link) {
                Outcome::Queued
            } else if let Some(maps) = support.map(f, b, &r.assignments[&link]) {
                moved.maps = maps;
                Outcome::Mapped
            } else {
                Outcome::Collapsed
            };
        }
        if matches!(moved.outcome, Outcome::Unbound | Outcome::Collapsed) {
            r.orphans += 1;
        }
        r.transfers.insert(id, moved);
    }
    Ok(())
}

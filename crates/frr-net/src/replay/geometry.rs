//! A2 correspondence on integer-mm polylines. A station is a position
//! along the source's measure, not a distance recomputed from its chord.
//! Strip intersections count shared longitudinal support. Endpoint caps
//! participate in Hausdorff distance but cannot create an overlap.
use super::{ChainageInterval, Fault, Station, SurveyFootprint};
use frr_net_schema::{LinkId, Orientation};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const TOL: u32 = 20_000;
const BLOCK: i64 = 1_000_000;
type V = [i128; 3];
type Point = [i64; 3];
fn diff(a: Point, b: Point) -> V {
    std::array::from_fn(|i| i128::from(a[i]) - i128::from(b[i]))
}
fn dot(a: V, b: V) -> i128 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn rounded(n: i128, d: i128) -> i128 {
    (n + d / 2).div_euclid(d)
}
fn lerp(a: Point, b: Point, s: i128, d: i128) -> Point {
    let delta = diff(b, a);
    std::array::from_fn(|i| a[i] + rounded(delta[i] * s, d) as i64)
}

/// Keep both the axes of each chord and its measure at most 1 km. For
/// boxes within 20 m all scaled differences below are <= 2.02e12 per
/// axis, hence squared norm times chord norm <= 3.68e37, within i128.
pub(super) fn prepare(input: &[Station]) -> Result<Vec<Station>, Fault> {
    if input.len() < 2
        || input[0].at_mm != 0
        || input
            .iter()
            .any(|s| s.xyz_mm.iter().any(|x| x.unsigned_abs() > 6_500_000_000))
    {
        return Err(Fault::Geometry);
    }
    let mut out = vec![input[0]];
    for pair in input.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let measure = b.at_mm.checked_sub(a.at_mm).ok_or(Fault::Geometry)?;
        let extent = diff(a.xyz_mm, b.xyz_mm)
            .map(i128::abs)
            .into_iter()
            .max()
            .unwrap() as u64;
        if extent == 0 || measure == 0 || measure > 20_000_000_000 {
            return Err(Fault::Geometry);
        }
        let count = extent.max(measure).div_ceil(BLOCK as u64);
        if count > measure.min(extent) {
            return Err(Fault::Geometry);
        }
        for j in 1..=count {
            out.push(Station {
                at_mm: a.at_mm + (measure * j + count / 2) / count,
                xyz_mm: lerp(a.xyz_mm, b.xyz_mm, i128::from(j), i128::from(count)),
            });
        }
    }
    Ok(out)
}

#[derive(Clone, Copy)]
struct Segment(Station, Station);
impl Segment {
    fn at(self, s: u64) -> Point {
        lerp(
            self.0.xyz_mm,
            self.1.xyz_mm,
            i128::from(s - self.0.at_mm),
            i128::from(self.1.at_mm - self.0.at_mm),
        )
    }
    fn direction(self) -> V {
        diff(self.1.xyz_mm, self.0.xyz_mm)
    }
    fn bounds(self, axis: usize, pad: i64) -> (i64, i64) {
        let (a, b) = (self.0.xyz_mm[axis], self.1.xyz_mm[axis]);
        (a.min(b) - pad, a.max(b) + pad)
    }
    fn near(self, other: Self) -> bool {
        (0..3).all(|i| {
            let (a, b) = self.bounds(i, i64::from(TOL));
            let (c, d) = other.bounds(i, 0);
            a <= d && c <= b
        })
    }
    fn cells(self, pad: i64, mut visit: impl FnMut(Point)) {
        let axis = |i| {
            let (lo, hi) = self.bounds(i, pad);
            lo.div_euclid(BLOCK)..=hi.div_euclid(BLOCK)
        };
        for x in axis(0) {
            for y in axis(1) {
                for z in axis(2) {
                    visit([x, y, z]);
                }
            }
        }
    }

    /// Clip this segment to the other's radius. The squared distance to
    /// a segment is convex along a line. Find both integer boundaries,
    /// including a short interior encounter with neither endpoint inside.
    fn band(self, other: Self, radius: u32, caps: bool) -> Option<ChainageInterval> {
        let d = i128::from(self.1.at_mm - self.0.at_mm);
        let u = self.direction();
        let v = other.direction();
        let b = dot(v, v);
        let offset = diff(self.0.xyz_mm, other.0.xyz_mm).map(|x| x * d);
        let limit = i128::from(radius).pow(2) * d * d * b;
        let distance = |t: i128| {
            let p = std::array::from_fn(|i| offset[i] + u[i] * t);
            let projection = dot(p, v).clamp(0, d * b);
            dot(p, p) * b - projection * (2 * dot(p, v) - projection)
        };
        let (mut start, mut end) = (0, d);
        if !caps {
            let (mut slope, mut q) = (dot(u, v), dot(offset, v));
            if slope == 0 {
                return None;
            }
            if slope < 0 {
                slope = -slope;
                q = d * b - q
            }
            start = start.max(-q.div_euclid(slope));
            end = end.min((d * b - q).div_euclid(slope));
            if start > end {
                return None;
            }
        }
        if distance(start) > limit || distance(end) > limit {
            let (mut low, mut high) = (start, end);
            while low < high {
                let mid = (low + high) / 2;
                if distance(mid) <= distance(mid + 1) {
                    high = mid
                } else {
                    low = mid + 1
                }
            }
            if distance(low) > limit {
                return None;
            }
            let mut inside = low;
            while start < inside {
                let mid = (start + inside) / 2;
                if distance(mid) <= limit {
                    inside = mid
                } else {
                    start = mid + 1
                }
            }
            while low < end {
                let mid = (low + end + 1) / 2;
                if distance(mid) <= limit {
                    low = mid
                } else {
                    end = mid - 1
                }
            }
        }
        Some(ChainageInterval {
            start: self.0.at_mm + start as u64,
            end: self.0.at_mm + end as u64,
        })
    }
}

pub(super) fn union(mut ranges: Vec<ChainageInterval>) -> Vec<ChainageInterval> {
    ranges.sort_unstable();
    let mut out: Vec<ChainageInterval> = Vec::new();
    for r in ranges {
        if r.start >= r.end {
            continue;
        }
        if let Some(prev) = out.last_mut()
            && r.start <= prev.end
        {
            prev.end = prev.end.max(r.end);
        } else {
            out.push(r)
        }
    }
    out
}
pub(super) fn gaps(length: u64, ranges: Vec<ChainageInterval>) -> Vec<ChainageInterval> {
    let mut out = Vec::new();
    let mut start = 0;
    for r in union(ranges) {
        if start < r.start {
            out.push(ChainageInterval {
                start,
                end: r.start,
            })
        }
        start = r.end;
    }
    if start < length {
        out.push(ChainageInterval { start, end: length })
    }
    out
}

fn window(s: Segment, r: ChainageInterval) -> Option<Segment> {
    let start = s.0.at_mm.max(r.start);
    let end = s.1.at_mm.min(r.end);
    if start >= end {
        return None;
    }
    let a = s.at(start);
    let b = s.at(end);
    (a != b).then_some(Segment(
        Station {
            at_mm: start,
            xyz_mm: a,
        },
        Station {
            at_mm: end,
            xyz_mm: b,
        },
    ))
}

fn within(pairs: &[(Segment, Segment)], r: ChainageInterval, reverse: bool, radius: u32) -> bool {
    let mut ranges: Vec<_> = pairs
        .iter()
        .filter_map(|&(a, b)| {
            if reverse {
                b.band(a, radius, true)
            } else {
                a.band(b, radius, true)
            }
        })
        .collect();
    ranges.sort_unstable();
    let mut next = r.start;
    for span in ranges {
        if next < span.start {
            return false;
        }
        if span.end >= r.end {
            return true;
        }
        next = next.max(span.end + 1);
    }
    false
}

/// Least integer radius certifying both directed bounds on the mm grid.
/// Even isolated in-tolerance vertices are included in this certificate.
fn hausdorff(
    pairs: &[(Segment, Segment)],
    source: ChainageInterval,
    target: ChainageInterval,
) -> Option<u32> {
    let fits = |d| within(pairs, source, false, d) && within(pairs, target, true, d);
    if fits(0) {
        return Some(0);
    }
    if !fits(TOL) {
        return None;
    }
    let (mut lo, mut hi) = (1, TOL);
    while lo < hi {
        let m = (lo + hi) / 2;
        if fits(m) { hi = m } else { lo = m + 1 }
    }
    Some(lo)
}

fn distance2(a: Point, b: Point) -> i128 {
    let d = diff(a, b);
    dot(d, d)
}
fn close(a: Point, b: Point) -> bool {
    distance2(a, b) <= i128::from(TOL).pow(2)
}
pub(super) fn station(path: &[Station], s: u64) -> Station {
    let i = path.partition_point(|v| v.at_mm < s).max(1);
    Station {
        at_mm: s,
        xyz_mm: Segment(path[i - 1], path[i]).at(s),
    }
}
fn position(line: &SurveyFootprint, s: u64) -> Point {
    station(&line.path, s).xyz_mm
}

/// Every interior station break needs a unique nearest station on the
/// other path. Coincident projections from adjacent chords count once.
#[derive(Default)]
struct Nearest(BTreeMap<u64, (i128, u64, bool)>);
impl Nearest {
    fn observe(&mut self, s: Station, b: Segment, r: ChainageInterval) {
        if s.at_mm == r.start || s.at_mm == r.end {
            return;
        }
        let v = b.direction();
        let d = dot(v, v);
        let t = dot(diff(s.xyz_mm, b.0.xyz_mm), v).clamp(0, d);
        let step = rounded(t * i128::from(b.1.at_mm - b.0.at_mm), d) as u64;
        let x = b.0.at_mm + step;
        let cost = distance2(s.xyz_mm, b.at(x));
        let best = self.0.entry(s.at_mm).or_insert((cost, x, false));
        if cost < best.0 {
            *best = (cost, x, false)
        } else if cost == best.0 && x != best.1 {
            best.2 = true
        }
    }
    fn attach(
        self,
        line: &SurveyFootprint,
        r: ChainageInterval,
        reverse: bool,
        knots: &mut BTreeSet<[u64; 2]>,
    ) -> Option<()> {
        let lo = line.path.partition_point(|s| s.at_mm <= r.start);
        let hi = line.path.partition_point(|s| s.at_mm < r.end);
        for s in &line.path[lo..hi] {
            let &(d, x, tied) = self.0.get(&s.at_mm)?;
            if tied || d > i128::from(TOL).pow(2) {
                return None;
            }
            knots.insert(if reverse { [x, s.at_mm] } else { [s.at_mm, x] });
        }
        Some(())
    }
}

#[derive(Debug)]
pub(super) struct Fit {
    pub source: ChainageInterval,
    pub target: ChainageInterval,
    pub direction: Orientation,
    pub distance: u32,
    pub knots: Vec<[u64; 2]>,
}

struct Contact<'a> {
    a: &'a SurveyFootprint,
    b: &'a SurveyFootprint,
    pairs: Vec<(Segment, Segment)>,
}
impl Contact<'_> {
    fn fit(
        &self,
        source: ChainageInterval,
        target: ChainageInterval,
        direction: Orientation,
    ) -> Option<Fit> {
        let start = if direction == Orientation::Canonical {
            target.start
        } else {
            target.end
        };
        let end = if direction == Orientation::Canonical {
            target.end
        } else {
            target.start
        };
        if !close(position(self.a, source.start), position(self.b, start))
            || !close(position(self.a, source.end), position(self.b, end))
        {
            return None;
        }
        let mut ab = Nearest::default();
        let mut ba = Nearest::default();
        let mut clipped = Vec::new();
        for &(a, b) in &self.pairs {
            if let (Some(x), Some(y)) = (window(a, source), window(b, target))
                && x.near(y)
            {
                ab.observe(x.0, y, source);
                ab.observe(x.1, y, source);
                ba.observe(y.0, x, target);
                ba.observe(y.1, x, target);
                clipped.push((x, y));
            }
        }
        let mut knots = BTreeSet::from([[source.start, start], [source.end, end]]);
        ab.attach(self.a, source, false, &mut knots)?;
        ba.attach(self.b, target, true, &mut knots)?;
        let knots: Vec<_> = knots.into_iter().collect();
        if knots.windows(2).any(|p| {
            p[0][0] == p[1][0]
                || match direction {
                    Orientation::Canonical => p[0][1] >= p[1][1],
                    Orientation::Reversed => p[0][1] <= p[1][1],
                }
        }) {
            return None;
        }
        Some(Fit {
            source,
            target,
            direction,
            knots,
            distance: hausdorff(&clipped, source, target)?,
        })
    }
}

#[derive(Debug)]
pub(super) struct Edge {
    pub alt: super::Alternative,
    pub whole: Option<Fit>,
    pub part: Option<Fit>,
}

fn coverage(ranges: &[ChainageInterval], length: u64) -> u16 {
    let n: u64 = ranges.iter().map(|r| r.length()).sum();
    (u128::from(n) * 1000 / u128::from(length)) as u16
}
impl Contact<'_> {
    fn evidence(self) -> Option<Edge> {
        // Keep directional support separate. Opposing chords around a
        // hairpin can touch across the inside of the bend, even when the
        // surveys are identical. They neither veto the true orientation
        // nor supply missing longitudinal coverage in that orientation.
        let mut by_direction = [(Vec::new(), Vec::new()), (Vec::new(), Vec::new())];
        for &(x, y) in &self.pairs {
            if let (Some(s), Some(t)) = (x.band(y, TOL, false), y.band(x, TOL, false))
                && s.start < s.end
                && t.start < t.end
            {
                let reversed = usize::from(dot(x.direction(), y.direction()) < 0);
                let (source, target) = &mut by_direction[reversed];
                source.push(s);
                target.push(t);
            }
        }
        let [(u, v), (x, y)] = by_direction;
        let (source, target, direction) = match (u.is_empty(), x.is_empty()) {
            (true, true) => return None,
            (false, true) => (union(u), union(v), Some(Orientation::Canonical)),
            (true, false) => (union(x), union(y), Some(Orientation::Reversed)),
            (false, false) => {
                let (u, v, x, y) = (union(u), union(v), union(x), union(y));
                let source = union(u.iter().chain(&x).copied().collect());
                let target = union(v.iter().chain(&y).copied().collect());
                // Only one sign can account for *all* the offered support
                // in both surveys. Ties and patchwork remain in review.
                let direction = match (u == source && v == target, x == source && y == target) {
                    (true, false) => Some(Orientation::Canonical),
                    (false, true) => Some(Orientation::Reversed),
                    _ => None,
                };
                (source, target, direction)
            }
        };
        let (a, b) = (self.a.full(), self.b.full());
        let old_milli = coverage(&source, a.end);
        let new_milli = coverage(&target, b.end);
        let whole = direction.and_then(|d| self.fit(a, b, d));
        let part = match (direction, source.as_slice(), target.as_slice()) {
            (Some(d), [s], [t]) if (*s == a) != (*t == b) => self.fit(*s, *t, d),
            _ => None,
        };
        let distance_mm = whole
            .as_ref()
            .or(part.as_ref())
            .map(|f| f.distance)
            .or_else(|| hausdorff(&self.pairs, a, b));
        let same_pair = |x: &[u32; 2], y: &[u32; 2]| x == y || *x == [y[1], y[0]];
        let mut same_key = false;
        let mut same_nodes = false;
        for s in &self.a.sections {
            for t in &self.b.sections {
                same_key |= s.key == t.key;
                same_nodes |= same_pair(&s.nodes, &t.nodes);
            }
        }
        let alt = super::Alternative {
            old: self.a.version.link,
            new: self.b.version.link,
            source,
            target,
            direction,
            old_milli,
            new_milli,
            distance_mm,
            same_key,
            same_nodes,
        };
        Some(Edge { alt, whole, part })
    }
}

type Lines = BTreeMap<LinkId, SurveyFootprint>;

/// The index may offer a pair in multiple cells. Evaluate each pair
/// exactly once and never assign a target while enumerating candidates.
pub(super) fn edges(old: &Lines, new: &Lines) -> Vec<Edge> {
    let mut grid: BTreeMap<Point, Vec<(LinkId, usize)>> = BTreeMap::new();
    for (&id, b) in new {
        for (i, y) in b.path.windows(2).enumerate() {
            Segment(y[0], y[1]).cells(0, |cell| grid.entry(cell).or_default().push((id, i)));
        }
    }
    let mut edges = Vec::new();
    for a in old.values() {
        let mut contacts: BTreeMap<LinkId, Vec<(Segment, Segment)>> = BTreeMap::new();
        for x in a.path.windows(2) {
            let s = Segment(x[0], x[1]);
            let mut seen = BTreeSet::new();
            s.cells(i64::from(TOL), |cell| {
                if let Some(ids) = grid.get(&cell) {
                    for &(id, i) in ids {
                        if !seen.insert((id, i)) {
                            continue;
                        }
                        let y = &new[&id].path;
                        let t = Segment(y[i], y[i + 1]);
                        if s.near(t) {
                            contacts.entry(id).or_default().push((s, t));
                        }
                    }
                }
            });
        }
        for (id, pairs) in contacts {
            if let Some(edge) = (Contact {
                a,
                b: &new[&id],
                pairs,
            })
            .evidence()
            {
                edges.push(edge);
            }
        }
    }
    edges
}

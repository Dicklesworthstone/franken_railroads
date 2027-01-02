//! Proximity on the same stationed GRS80 paths A2 uses. A bounded grid
//! only prunes candidates. Ranking uses the whole projected chord with
//! integer arithmetic and one nearest-mm rounding, never a vertex snap.
//! HYPOTHESIS: the A2 chord approximation is sufficient for M0 controls.
//! This calculation is not an independent geodesic precision audit.
use std::collections::BTreeMap;

use frr_core::quantity::Mm;
use frr_ingest::narn::NarnArc;
use frr_net_schema::{Graph, LinkId, LinkShape, LinkVersionRef, Measure, PointRef, TrackSlot};

use super::{Candidate, Fault};
use crate::{
    parity::NarnProjector,
    replay::{Station, SurveyFootprint},
};

pub(super) type Xyz = [i64; 3];
const CELL: i64 = 250_000;
const SEARCH: i64 = 100_000;
pub(super) const SNAP: u64 = 30_000;

#[derive(Clone, Copy)]
pub(super) struct Hit<'a> {
    pub candidate: Candidate,
    pub arc: &'a NarnArc,
    pub shape: LinkShape,
}

impl Hit<'_> {
    pub fn order(&self) -> (Mm, LinkId, Mm, i64) {
        let c = self.candidate;
        (
            c.distance,
            c.point.link.link,
            c.point.s.offset(),
            self.arc.arc,
        )
    }
}

struct Segment<'a> {
    ends: [Station; 2],
    version: LinkVersionRef,
    arc: &'a NarnArc,
    shape: LinkShape,
    length: u64,
}

fn delta(a: Xyz, b: Xyz) -> [i128; 3] {
    std::array::from_fn(|i| i128::from(a[i]) - i128::from(b[i]))
}

fn dot(a: [i128; 3], b: [i128; 3]) -> i128 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl<'a> Segment<'a> {
    fn hit(&self, p: Xyz) -> Option<Hit<'a>> {
        // A2 bounds each chord axis at 1 km. Sharing an expanded grid
        // cell bounds each query delta at 1.35 km, so all products fit.
        let [a, b] = self.ends;
        let v = delta(b.xyz_mm, a.xyz_mm);
        let q = delta(p, a.xyz_mm);
        let den = dot(v, v);
        let t = dot(q, v).clamp(0, den);
        let square = dot(q, q) * den - t * (2 * dot(q, v) - t);
        let floor = (square / den).isqrt();
        let d = floor + i128::from(4 * square >= (2 * floor + 1).pow(2) * den);
        if d > i128::from(SEARCH) {
            return None;
        }
        let at = a.at_mm + ((t * i128::from(b.at_mm - a.at_mm) + den / 2) / den) as u64;
        let s = match self.shape {
            LinkShape::Open { .. } => Measure::Linear { s: Mm::new(at) },
            LinkShape::Closed { .. } => Measure::Circular {
                s: Mm::new(at % self.length),
                period: Mm::new(self.length),
            },
        };
        let point = PointRef {
            link: self.version,
            s,
            track: TrackSlot::Corridor,
            side: None,
        };
        Some(Hit {
            candidate: Candidate {
                point,
                distance: Mm::new(d as u64),
            },
            arc: self.arc,
            shape: self.shape,
        })
    }
}

#[derive(Default)]
pub(super) struct Index<'a> {
    segments: Vec<Segment<'a>>,
    cells: BTreeMap<Xyz, Vec<usize>>,
}

impl<'a> Index<'a> {
    fn insert(&mut self, segment: Segment<'a>) {
        let [a, b] = segment.ends.map(|s| s.xyz_mm);
        let axis = |i: usize| {
            (a[i].min(b[i]) - SEARCH).div_euclid(CELL)..=(a[i].max(b[i]) + SEARCH).div_euclid(CELL)
        };
        for x in axis(0) {
            for y in axis(1) {
                for z in axis(2) {
                    self.cells
                        .entry([x, y, z])
                        .or_default()
                        .push(self.segments.len());
                }
            }
        }
        self.segments.push(segment);
    }

    pub fn build(
        p: &NarnProjector<'a>,
        graph: &Graph,
        region: &frr_net_schema::Region,
    ) -> Result<Self, Fault> {
        let countries = crate::project::countries(region).map_err(Fault::Projection)?;
        let source = p.pin.lines;
        let rows = source
            .rows
            .iter()
            .map(|r| {
                u32::try_from(r.arc)
                    .map(|k| (k, r))
                    .map_err(|_| Fault::Inventory)
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        if rows.len() != source.rows.len() {
            return Err(Fault::Inventory);
        }
        let mut out = Self::default();
        for link in &p.carrier.carrier.links {
            if graph
                .edges()
                .binary_search_by_key(&link.id, |e| e.0)
                .is_err()
            {
                continue;
            }
            let footprint = SurveyFootprint::from_carrier(link, &rows, source.digest)
                .map_err(|_| Fault::Geometry)?;
            let length = footprint.path().last().ok_or(Fault::Geometry)?.at_mm;
            let mut sections = footprint.sections().iter();
            let mut section = sections.next().ok_or(Fault::Geometry)?;
            for pair in footprint.path().windows(2) {
                if pair[0].at_mm == section.end_mm {
                    section = sections.next().ok_or(Fault::Geometry)?;
                }
                if pair[1].at_mm > section.end_mm || pair[0].xyz_mm == pair[1].xyz_mm {
                    return Err(Fault::Geometry);
                }
                let arc = rows[&section.key];
                // Use the complete chain to retain its version and offsets.
                // Only requested source sections may supply candidate hits.
                if countries.contains(arc.country.as_str())
                    && matches!(arc.net.as_deref(), Some("M" | "I" | "O" | "Y" | "S"))
                {
                    out.insert(Segment {
                        ends: [pair[0], pair[1]],
                        version: footprint.version(),
                        arc,
                        shape: link.shape,
                        length,
                    });
                }
            }
        }
        Ok(out)
    }

    /// At most one nearest support per link. Shared vertices and segment
    /// splits do not manufacture ambiguity. A yard cannot link to itself.
    pub fn near(&self, point: Xyz, skip: Option<i64>) -> Vec<Hit<'a>> {
        let mut best = BTreeMap::<LinkId, Hit<'a>>::new();
        let cell = point.map(|v| v.div_euclid(CELL));
        for &i in self.cells.get(&cell).into_iter().flatten() {
            let segment = &self.segments[i];
            if Some(segment.arc.arc) != skip
                && let Some(hit) = segment.hit(point)
            {
                let old = best.entry(segment.version.link).or_insert(hit);
                if hit.order() < old.order() {
                    *old = hit;
                }
            }
        }
        let mut hits = best.into_values().collect::<Vec<_>>();
        hits.sort_by_key(Hit::order);
        hits
    }
}

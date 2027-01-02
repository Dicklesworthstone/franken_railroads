//! A yard contributes one source footprint, regardless of vertex count.
//! A vertex halfway down a long track cannot speak for the whole yard.
use std::collections::BTreeMap;

use frr_core::quantity::Mm;
use frr_ingest::{CanonicalRow, narn::NarnArc};
use frr_net_schema::{ExclusionReason, LinkId, LinkedObject, ProjectionRequest};

use super::{
    Decision, Fault, Observation, Scope, Witness,
    geometry::{Hit, Index, SNAP, Xyz},
    point::shared,
    receipt::Groups,
};
use crate::{coverage::country, geodesy::cartesian_mm, narn, parity::NarnProjector};

#[derive(Default)]
struct Survey<'a> {
    length: u64,
    within_twice: u64,
    nearest: BTreeMap<LinkId, Hit<'a>>,
}

impl<'a> Survey<'a> {
    fn sample(&mut self, index: &Index<'a>, arc: i64, point: Xyz) -> u64 {
        let mut close = 0;
        for hit in index.near(point, Some(arc)) {
            if hit.candidate.distance.get() <= SNAP {
                close = 1;
            }
            let saved = self
                .nearest
                .entry(hit.candidate.point.link.link)
                .or_insert(hit);
            if hit.order() < saved.order() {
                *saved = hit;
            }
        }
        close
    }

    fn measure(&mut self, index: &Index<'a>, arc: i64, a: Xyz, b: Xyz) -> Result<(), Fault> {
        let v: [i128; 3] = std::array::from_fn(|i| i128::from(b[i] - a[i]));
        let square: i128 = v.iter().map(|x| x * x).sum();
        if square == 0 {
            return Ok(());
        }
        let floor = square.isqrt();
        let len = floor + i128::from(square - floor * floor > floor);
        self.length = self.length.checked_add(len as u64).ok_or(Fault::Overflow)?;
        let mut at = 0;
        let mut prev = self.sample(index, arc, a);
        // Trapezoidal weights on 1 m vertices. The final sub-metre
        // interval carries its own length. Keep halves until comparison.
        while at < len {
            let next = (at + 1000).min(len);
            let p =
                std::array::from_fn(|i| a[i] + ((v[i] * next + len / 2).div_euclid(len)) as i64);
            let curr = self.sample(index, arc, p);
            self.within_twice = self
                .within_twice
                .checked_add((prev + curr) * (next - at) as u64)
                .ok_or(Fault::Overflow)?;
            prev = curr;
            at = next;
        }
        Ok(())
    }

    fn decision(&self) -> Decision {
        if self.length == 0 {
            return Decision::Excluded(ExclusionReason::NoGeometry);
        }
        if u128::from(self.within_twice) * 5 < u128::from(self.length) * 9 {
            return Decision::Unmatched;
        }
        // M0 has no independent terminal polygons. A shared name or
        // proximity to multiple rights holders cannot waive disagreement.
        let close = self
            .nearest
            .values()
            .filter(|h| h.candidate.distance.get() <= SNAP)
            .collect::<Vec<_>>();
        for (i, a) in close.iter().enumerate() {
            if close[..i].iter().any(|b| !shared(a.arc, b.arc)) {
                return Decision::Ambiguous;
            }
        }
        Decision::Unique
    }
}

fn survey(index: &Index<'_>, row: &NarnArc) -> Result<Observation, Fault> {
    let mut s = Survey::default();
    for part in narn::parts(row).map_err(|_| Fault::Geometry)? {
        let mut last = None;
        for v in part {
            let p = cartesian_mm(v).ok_or(Fault::Geometry)?;
            if let Some(a) = last {
                s.measure(index, row.arc, a, p)?;
            }
            last = Some(p);
        }
    }
    let decision = s.decision();
    #[cfg(feature = "mut-linkage-yard-centroid")]
    let decision = {
        let vertices = narn::parts(row)
            .map_err(|_| Fault::Geometry)?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        if vertices.is_empty() {
            decision
        } else {
            let mean = std::array::from_fn(|i| {
                (vertices.iter().map(|p| i128::from(p[i])).sum::<i128>() / vertices.len() as i128)
                    as i64
            });
            let p = cartesian_mm(mean).ok_or(Fault::Geometry)?;
            if index
                .near(p, Some(row.arc))
                .first()
                .is_some_and(|h| h.candidate.distance.get() <= SNAP)
            {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-linkage-yard-centroid (assign nearest track at centroid)"
                );
                Decision::Unique
            } else {
                Decision::Unmatched
            }
        }
    };
    let mut hits = s.nearest.into_values().collect::<Vec<_>>();
    hits.sort_by_key(Hit::order);
    Ok(Observation {
        row: row.row_hash(),
        witness: Witness::Yard {
            arc: u32::try_from(row.arc).map_err(|_| Fault::Inventory)?,
            within_twice_mm: s.within_twice,
            length: Mm::new(s.length),
            service_access: None,
        },
        candidates: hits.into_iter().map(|h| h.candidate).collect(),
        decision,
    })
}

pub(super) fn footprints(
    p: &NarnProjector<'_>,
    req: &ProjectionRequest,
    index: &Index<'_>,
    groups: &mut Groups,
) -> Result<(), Fault> {
    for row in &p.pin.lines.rows {
        if row.net.as_deref() != Some("Y") || !req.region.0.split(',').any(|c| c == row.country) {
            continue;
        }
        let scope = Scope {
            release: p.carrier.lines.clone(),
            country: country(&row.country).map_err(|_| Fault::Inventory)?,
            state: row.state_fips.clone().or_else(|| row.state.clone()),
            region: req.region.clone(),
        };
        groups
            .entry((LinkedObject::Yard, scope))
            .or_default()
            .push(survey(index, row)?);
    }
    Ok(())
}

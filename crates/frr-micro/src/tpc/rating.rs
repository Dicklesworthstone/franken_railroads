//! Service feasibility over a declared, finite loading family. The
//! simulator can traverse a ruling grade well below the service speed.

use super::{Error, GradeEnvelope, Report, Tpc, Train};
use crate::table::{TableKey, TonnageRatingRow};
use frr_core::Blake3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServiceMinimum {
    pub sustain_mm_s: u32,
    /// Require positive net starting effort at the declared entry as well
    /// as sustaining effort on every part of the traversal.
    pub require_start: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct LoadingFamily<'a> {
    pub id: Blake3,
    /// Same ordered vehicles and power mask, with the declared load cases.
    pub cases: &'a [Train<'a>],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tonnage {
    pub row: TonnageRatingRow,
    pub envelopes: Vec<GradeEnvelope>,
    pub unsupported_curvature: bool,
}

fn same_makeup(first: Train<'_>, next: Train<'_>) -> bool {
    first.vehicles == next.vehicles
        && first.consist.vehicles().len() == next.consist.vehicles().len()
        && first
            .consist
            .vehicles()
            .iter()
            .zip(next.consist.vehicles())
            .all(|(a, b)| {
                a.entity == b.entity && a.front_mm == b.front_mm && a.length_mm == b.length_mm
            })
}

impl Tpc<'_> {
    /// The support is sparse. Never interpolate either permission or proof
    /// to an unchecked gross mass. A non-prefix set cannot be expressed by
    /// one ceiling and must be split into separately pinned families.
    pub fn rate(
        &self,
        family: LoadingFamily<'_>,
        minimum: ServiceMinimum,
    ) -> Result<Tonnage, Error> {
        self.rate_observed(family, minimum, drop)
    }

    /// Compile both rows for one declared load in a single traversal.
    /// A failed run cannot supply a travel row, even when the family
    /// could be rated as inadmissible. A successful run must still pass
    /// the separate start and sustained-effort checks for admission.
    pub fn run_and_rate(
        &self,
        train: Train<'_>,
        family_id: Blake3,
        minimum: ServiceMinimum,
    ) -> Result<(Report, Tonnage), Error> {
        let family = LoadingFamily {
            id: family_id,
            cases: &[train],
        };
        let mut run = None;
        let rating = self.rate_observed(family, minimum, |r| run = Some(r))?;
        Ok((run.ok_or(Error::LoadingFamily)??, rating))
    }

    fn rate_observed(
        &self,
        family: LoadingFamily<'_>,
        minimum: ServiceMinimum,
        mut observe: impl FnMut(Result<Report, Error>),
    ) -> Result<Tonnage, Error> {
        let key = self.resolved_key()?;
        if minimum.sustain_mm_s == 0 {
            return Err(Error::Control);
        }
        let mut cases = family.cases.to_vec();
        cases.sort_unstable_by_key(|case| case.consist.mass_kg());
        let first = *cases.first().ok_or(Error::LoadingFamily)?;
        if cases
            .windows(2)
            .any(|w| w[0].consist.mass_kg() == w[1].consist.mass_kg())
            || !cases.iter().all(|case| same_makeup(first, *case))
        {
            return Err(Error::LoadingFamily);
        }
        let envelopes = self.track.check_support(key, first.consist)?;
        let mut supported_gross_kg = Vec::with_capacity(cases.len());
        let mut max_admitted_gross_kg = None;
        let mut rejected = false;
        let mut unsupported_curvature = false;
        let service = f64::from(minimum.sustain_mm_s) / 1000.0;
        for &case in &cases {
            let load = self.load(case)?;
            let run = self.run(case);
            let travel = match run {
                Ok(_) => true,
                Err(Error::Stalled | Error::BrakeCapacity) => false,
                Err(e) => return Err(e),
            };
            observe(run);
            let mut meets = travel && service <= self.cards.speed_limit();
            let (entry, target) = self.track.head_range();
            for head in self.track.events(case.consist) {
                if head == target {
                    break;
                }
                let sample = self
                    .track
                    .sample(case.consist, head, self.control.curve_ppm_m)?;
                unsupported_curvature |= sample.unsupported_curvature;
                let f = load.at(sample, service);
                meets &= service <= self.track.limit(case.consist, head)
                    && f.effort_n >= f.resistance_n();
                if head == entry && minimum.require_start {
                    let start = load.at(sample, 0.0);
                    meets &= start.effort_n > start.resistance_n();
                }
            }
            if cfg!(feature = "mut-travel-row-as-rating") && travel && !meets {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-travel-row-as-rating (arrival alone admits the load)"
                );
                meets = true;
            }
            let mass = case.consist.mass_kg();
            supported_gross_kg.push(mass);
            if meets {
                if rejected {
                    return Err(Error::NonMonotoneSupport);
                }
                max_admitted_gross_kg = Some(mass);
            } else {
                rejected = true;
            }
        }
        let basis = self.basis(key, &cases, minimum, family.id, &envelopes);
        Ok(Tonnage {
            row: TonnageRatingRow {
                traversal: key,
                basis,
                supported_gross_kg,
                max_admitted_gross_kg,
            },
            envelopes,
            unsupported_curvature,
        })
    }

    /// Bind the consumed intervals in addition to their source identity,
    /// and the actual ordered vehicles in addition to their revision. No
    /// dependence on float formatting, input order or native word size.
    fn basis(
        &self,
        key: TableKey,
        cases: &[Train<'_>],
        min: ServiceMinimum,
        family: Blake3,
        envelopes: &[GradeEnvelope],
    ) -> Blake3 {
        let mut bytes = b"frr.micro.tonnage.v1\0".to_vec();
        key.encode(&mut bytes);
        bytes.extend(self.track.profile().as_bytes());
        bytes.extend(family.as_bytes());
        for d in self.cards.card_digests() {
            bytes.extend(d.as_bytes());
        }
        bytes.extend(self.cards.fuel.digest().as_bytes());
        let timing = self.track.timing;
        for x in [timing.entry_mm, timing.protected_exit_mm, timing.target_mm] {
            bytes.extend(x.to_le_bytes());
        }
        bytes.extend((self.track.sections.len() as u64).to_le_bytes());
        for section in &self.track.sections {
            bytes.extend(section.rail.from_mm.to_le_bytes());
            bytes.extend(section.rail.to_mm.to_le_bytes());
            bytes.extend(section.rail.grade_ppm.to_le_bytes());
            bytes.extend(section.line_mm_s.to_le_bytes());
            bytes.push(u8::from(section.radius_m.is_some()));
            bytes.extend(section.radius_m.unwrap_or_default().to_le_bytes());
        }
        bytes.extend((envelopes.len() as u64).to_le_bytes());
        for e in envelopes {
            bytes.extend(e.from_mm.to_le_bytes());
            bytes.extend(e.to_mm.to_le_bytes());
            bytes.extend(e.grade_ppm.to_le_bytes());
            bytes.extend(e.label.as_bytes());
        }
        let c = self.control;
        bytes.extend([
            c.notch,
            u8::from(min.require_start),
            u8::from(c.curve.is_some()),
            u8::from(self.friction.is_some()),
        ]);
        for x in [
            min.sustain_mm_s,
            c.entry_mm_s,
            c.curve_ppm_m,
            c.release_ms,
            c.securement_ms.unwrap_or_default(),
        ] {
            bytes.extend(x.to_le_bytes());
        }
        if let Some(b) = c.curve {
            bytes.extend(b.class.0.to_le_bytes());
            bytes.extend(b.decel_mm_s2.to_le_bytes());
            bytes.extend(b.pneumatic_mm_s2.to_le_bytes());
        }
        bytes.extend((cases.len() as u64).to_le_bytes());
        for train in cases {
            let rev = train.consist.revision();
            bytes.extend(rev.train.to_bytes());
            bytes.extend(rev.rev.to_le_bytes());
            bytes.extend(rev.digest.as_bytes());
            bytes.extend((train.vehicles.len() as u64).to_le_bytes());
            for (v, &kind) in train.consist.vehicles().iter().zip(train.vehicles) {
                bytes.push(kind as u8);
                bytes.extend(v.entity.to_bytes());
                bytes.extend(v.length_mm.to_le_bytes());
                bytes.extend(v.centre_mm.to_le_bytes());
                bytes.extend(v.mass_kg.to_le_bytes());
            }
        }
        Blake3::hash(&bytes)
    }
}

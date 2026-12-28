//! Pinned geometry and the events inside a nominal one-second step.

use super::{Error, SupportGap};
use crate::{
    ltd::{
        Consist, GradeRun, LineGrade, STANDARD_GRAVITY, TrainGrade, line_grade_at, line_grades,
        train_grade,
    },
    table::{RestrictionProfileId, TableKey},
};
use frr_core::Blake3;
use frr_net_schema::{ProfileDigest, RailProfile};

/// A section of the consumed rail alignment. None means no curvature
/// support, Some(0) a supported tangent. The grade is rail grade only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Section {
    pub rail: GradeRun,
    pub radius_m: Option<u32>,
    pub line_mm_s: u32,
}

/// The head enters at entry_mm and reaches the timing point at target_mm.
/// A protected section ends at protected_exit_mm. Its tail may clear before
/// the head reaches the timing point. No extrapolation beyond the run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimingPoints {
    pub entry_mm: u64,
    pub protected_exit_mm: u64,
    pub target_mm: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GradeEnvelope {
    pub from_mm: u64,
    pub to_mm: u64,
    pub grade_ppm: i32,
    /// Identity of the scenario assumption, retained on every affected run.
    pub label: Blake3,
}

/// A movement-filtered cap in increasing chainage, half-open in mm.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Restriction {
    pub from_mm: u64,
    pub to_mm: u64,
    pub limit_mm_s: u32,
}

fn canonical(caps: &[Restriction]) -> Result<Vec<Restriction>, Error> {
    let mut ends = Vec::new();
    for c in caps {
        if c.from_mm >= c.to_mm || c.limit_mm_s == 0 {
            return Err(Error::Restriction);
        }
        ends.extend([c.from_mm, c.to_mm]);
    }
    ends.sort_unstable();
    ends.dedup();
    let mut out: Vec<Restriction> = Vec::new();
    for w in ends.windows(2) {
        let (from_mm, to_mm) = (w[0], w[1]);
        let Some(limit_mm_s) = caps
            .iter()
            .filter(|c| c.from_mm <= from_mm && from_mm < c.to_mm)
            .map(|c| c.limit_mm_s)
            .min()
        else {
            continue;
        };
        if let Some(last) = out.last_mut()
            && last.to_mm == from_mm
            && last.limit_mm_s == limit_mm_s
        {
            last.to_mm = to_mm;
        } else {
            out.push(Restriction {
                from_mm,
                to_mm,
                limit_mm_s,
            });
        }
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct Track {
    pub(crate) timing: TimingPoints,
    pub(crate) sections: Vec<Section>,
    pub(crate) line: Vec<LineGrade>,
    caps: Vec<Restriction>,
    envelopes: Vec<GradeEnvelope>,
    restriction: RestrictionProfileId,
}

#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub grade: TrainGrade,
    pub curve_n: f64,
    pub unsupported_curvature: bool,
}

impl Track {
    pub fn new(
        profile: &RailProfile,
        sections: &[Section],
        timing: TimingPoints,
        caps: &[Restriction],
        envelopes: &[GradeEnvelope],
    ) -> Result<Self, Error> {
        let runs: Vec<_> = sections.iter().map(|s| s.rail).collect();
        let mut line = line_grades(profile, &runs)?;
        let TimingPoints {
            entry_mm,
            protected_exit_mm,
            target_mm,
        } = timing;
        if entry_mm >= protected_exit_mm
            || protected_exit_mm > target_mm
            || target_mm > line[line.len() - 1].to_mm
            || target_mm > (1_u64 << 53)
            || sections.iter().any(|s| s.line_mm_s == 0)
        {
            return Err(Error::Geometry);
        }
        let mut envelopes = envelopes.to_vec();
        envelopes.sort_unstable_by_key(|e| e.from_mm);
        if envelopes.windows(2).any(|w| w[0].to_mm > w[1].from_mm) {
            return Err(Error::Geometry);
        }
        for e in &envelopes {
            let Some(g) = line.iter_mut().find(|g| {
                !g.support.is_reconstructed() && g.from_mm == e.from_mm && g.to_mm == e.to_mm
            }) else {
                return Err(Error::Geometry);
            };
            // Keep the support tag. This is a labelled scenario grade,
            // never reconstructed evidence or terrain under a bridge.
            g.grade_ppm = e.grade_ppm;
        }
        let caps = canonical(caps)?;
        let restriction = if caps.is_empty() {
            RestrictionProfileId::NONE
        } else {
            let mut bytes = b"frr.micro.restriction.v1\0".to_vec();
            for c in &caps {
                bytes.extend(c.from_mm.to_le_bytes());
                bytes.extend(c.to_mm.to_le_bytes());
                bytes.extend(c.limit_mm_s.to_le_bytes());
            }
            RestrictionProfileId(Blake3::hash(&bytes))
        };
        Ok(Self {
            timing,
            sections: sections.to_vec(),
            line,
            caps,
            envelopes,
            restriction,
        })
    }

    pub fn profile(&self) -> ProfileDigest {
        self.line[0].profile
    }

    pub fn restriction_id(&self) -> RestrictionProfileId {
        self.restriction
    }

    pub fn restrictions(&self) -> &[Restriction] {
        &self.caps
    }

    pub(super) fn head_range(&self) -> (u64, u64) {
        (self.timing.entry_mm, self.timing.target_mm)
    }

    pub(crate) fn check_support(
        &self,
        key: TableKey,
        train: &Consist,
    ) -> Result<Vec<GradeEnvelope>, Error> {
        // Sweep the full footprint, including the initial rear. Checking at
        // sampled seconds could step over an entire unsupported interval.
        let rear = self
            .timing
            .entry_mm
            .checked_sub(train.length_mm())
            .ok_or(Error::Geometry)?;
        if rear < self.line[0].from_mm {
            return Err(Error::Geometry);
        }
        let mut used = Vec::new();
        for g in &self.line {
            if g.to_mm <= rear || g.from_mm >= self.timing.target_mm || g.support.is_reconstructed()
            {
                continue;
            }
            let Some(e) = self.envelopes.iter().find(|e| e.from_mm == g.from_mm) else {
                return Err(Error::SupportGap(SupportGap {
                    key,
                    interval: (g.from_mm, g.to_mm),
                }));
            };
            used.push(*e);
        }
        Ok(used)
    }

    pub(super) fn sample(
        &self,
        train: &Consist,
        head_mm: u64,
        curve_ppm_m: u32,
    ) -> Result<Sample, Error> {
        let mut grade = train_grade(train, head_mm, &self.line)?;
        if cfg!(feature = "mut-head-grade-point-mass")
            && let Some(head) = line_grade_at(&self.line, head_mm)
            && head.grade_ppm != grade.mass_weighted_ppm
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-head-grade-point-mass (head replaces distributed grade)"
            );
            grade.mass_weighted_ppm = head.grade_ppm;
        }
        let mut curve_n = 0.0;
        let mut unsupported_curvature = false;
        for car in train.vehicles() {
            let at = head_mm - car.centre_mm;
            let i = self.sections.partition_point(|s| s.rail.to_mm <= at);
            let section = self.sections.get(i).ok_or(Error::Geometry)?;
            match section.radius_m {
                None => unsupported_curvature = true,
                Some(0) => (),
                Some(radius) => {
                    curve_n += car.mass_kg as f64 * STANDARD_GRAVITY * f64::from(curve_ppm_m)
                        / (1e6 * f64::from(radius))
                }
            }
        }
        Ok(Sample {
            grade,
            curve_n,
            unsupported_curvature,
        })
    }

    pub(super) fn limit(&self, train: &Consist, head: u64) -> f64 {
        f64::from(self.limit_mm_s(train, head)) / 1000.0
    }

    pub(crate) fn limit_mm_s(&self, train: &Consist, head: u64) -> u32 {
        let tail = head - train.length_mm();
        let line = self
            .sections
            .iter()
            .filter(|s| s.rail.from_mm <= head && tail < s.rail.to_mm)
            .map(|s| s.line_mm_s);
        let active = self
            .caps
            .iter()
            .filter(|c| c.from_mm <= head && tail < c.to_mm)
            .map(|c| c.limit_mm_s);
        line.chain(active).min().unwrap_or(0)
    }

    /// A force change occurs at each vehicle centre crossing. Speed limits
    /// apply on head entry and relax only on tail exit.
    pub(crate) fn events(&self, train: &Consist) -> Vec<u64> {
        let (a, b) = self.head_range();
        let len = train.length_mm();
        let mut events = vec![a, b];
        let mut add = |at: u64| {
            if a < at && at < b {
                events.push(at);
            }
        };
        add(self.timing.protected_exit_mm.saturating_add(len));
        for s in &self.sections {
            add(s.rail.from_mm);
            add(s.rail.to_mm.saturating_add(len));
        }
        for c in &self.caps {
            add(c.from_mm);
            add(c.to_mm.saturating_add(len));
        }
        for g in &self.line {
            for v in train.vehicles() {
                add(g.from_mm.saturating_add(v.centre_mm));
            }
        }
        events.sort_unstable();
        events.dedup();
        events
    }
}

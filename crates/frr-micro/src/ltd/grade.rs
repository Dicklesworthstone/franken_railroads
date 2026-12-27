//! Grade from rail elevation (§15.13, r7 DR OP-01): the line grade per
//! profile interval and the mass-weighted train grade, both computed from
//! D3's `RailProfile` (§12.7). Integer arithmetic only.
//!
//! Chainage runs along the profile's linear measure, in mm, and the head of
//! the train faces increasing chainage. A grade is rise over run in ppm along
//! increasing chainage. A train facing the other way is out of scope at M1.

use std::fmt;

use frr_core::key::ConsistRevision;
use frr_net_schema::{
    CorrelatedError, Measure, MethodCardId, ProfileDigest, ProfileSupport, RailProfile,
    StructureIntervalRef,
};

use super::consist::Consist;

/// What a grade value rests on (§15.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradeSupport {
    /// Reconstructed rail grade. The method and smoothing scale are D3's own,
    /// carried unchanged from the `RailProfile`.
    Reconstructed {
        method: MethodCardId,
        smoothing_m: u32,
    },
    /// No admitted rail grade here, such as terrain-only grade on a structure.
    /// `structure` is the §12.7 key of the structure interval, when there is one.
    UnsupportedInterval {
        structure: Option<StructureIntervalRef>,
    },
}

impl GradeSupport {
    /// D3 §12.7's mapping (CO7-I2-3 (b)). `AtGrade`, and `Structure` with a
    /// `constraint`, are reconstructed. `Unsupported`, and `Structure` without
    /// a constraint, are unsupported intervals.
    pub fn from_profile(support: &ProfileSupport, method: MethodCardId, smoothing_m: u32) -> Self {
        match support {
            ProfileSupport::AtGrade { .. } => Self::Reconstructed {
                method,
                smoothing_m,
            },
            ProfileSupport::Structure(interval) if interval.constraint.is_some() => {
                Self::Reconstructed {
                    method,
                    smoothing_m,
                }
            }
            ProfileSupport::Structure(interval) => Self::UnsupportedInterval {
                structure: Some(interval.key),
            },
            ProfileSupport::Unsupported { .. } => Self::UnsupportedInterval { structure: None },
        }
    }

    pub const fn is_reconstructed(&self) -> bool {
        matches!(self, Self::Reconstructed { .. })
    }
}

/// The line grade over one profile interval `[from_mm, to_mm)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineGrade {
    pub profile: ProfileDigest,
    pub from_mm: u64,
    pub to_mm: u64,
    pub grade_ppm: i32,
    pub support: GradeSupport,
    /// One-sigma grade error, correlated along the profile (see [`grade_error_ppm`]).
    pub error_ppm: u32,
}

/// The mass-weighted grade a consist feels with its head at `head_mm`.
///
/// `error_ppm` is not one of the plan's §15.13 fields. It is how this crate
/// reports the profile's correlated error propagated along the train, which
/// the bead's acceptance requires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrainGrade {
    pub consist: ConsistRevision,
    pub head_mm: u64,
    /// Σ m_i·g_i / Σ m_i over the vehicles' mass centres, rounded toward zero.
    pub mass_weighted_ppm: i32,
    pub support: GradeSupport,
    /// Σ m_i·e_i / Σ m_i, rounded up. The vehicles' errors are summed as fully
    /// correlated, never divided by √n.
    pub error_ppm: u32,
}

/// A run of constant grade from the rail-alignment producer, along the
/// profile's measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GradeRun {
    pub from_mm: u64,
    pub to_mm: u64,
    pub grade_ppm: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradeError {
    EmptyTable,
    EmptyInterval {
        from_mm: u64,
        to_mm: u64,
    },
    Gap {
        at_mm: u64,
    },
    MixedProfiles {
        at_mm: u64,
    },
    /// The profile's support is on a circular measure; M1 reads linear spans only.
    CircularMeasure,
    /// Vehicle `position` (from the head, from 0) is not wholly on the table.
    OffProfile {
        position: usize,
    },
}

impl fmt::Display for GradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTable => write!(f, "no grade intervals"),
            Self::EmptyInterval { from_mm, to_mm } => {
                write!(f, "empty grade interval [{from_mm}, {to_mm}) mm")
            }
            Self::Gap { at_mm } => write!(f, "grade table is not contiguous at {at_mm} mm"),
            Self::MixedProfiles { at_mm } => {
                write!(f, "grade table changes profile at {at_mm} mm")
            }
            Self::CircularMeasure => write!(f, "profile support is on a circular measure"),
            Self::OffProfile { position } => {
                write!(f, "vehicle {position} is not wholly on the grade table")
            }
        }
    }
}

impl std::error::Error for GradeError {}

/// The one-sigma grade error, in ppm, over a run of `run_mm`, from the
/// profile's correlated elevation error: ⌈√2 · sd / max(run, correlation length)⌉.
///
/// HYPOTHESIS: the elevation error has a squared-exponential correlation of
/// length `correlation_length_m`. D3's `CorrelatedError` does not name the
/// kernel. Under that kernel the difference of two elevation errors a run
/// apart has a standard deviation of at most √2 · sd · min(1, run / length),
/// so the rule is an upper bound. With no correlation length, the run length
/// is the scale.
pub fn grade_error_ppm(error: CorrelatedError, run_mm: u64) -> u32 {
    let scale_mm = run_mm.max(u64::from(error.correlation_length_m) * 1_000);
    if scale_mm == 0 {
        return if error.sd_mm == 0 { 0 } else { u32::MAX };
    }
    let sd = u128::from(error.sd_mm);
    // √2 · sd mm, scaled by 10⁶ to ppm: ⌈√(2 · sd² · 10¹²)⌉.
    let radicand = 2 * sd * sd * 1_000_000_000_000;
    let mut root = radicand.isqrt();
    if root * root < radicand {
        root += 1;
    }
    u32::try_from(root.div_ceil(u128::from(scale_mm))).unwrap_or(u32::MAX)
}

/// Line grades for `runs` on `profile`. A run is split where the profile's
/// support changes. A part of a run with no support step is an
/// [`GradeSupport::UnsupportedInterval`]. Each piece carries its run's error.
pub fn line_grades(profile: &RailProfile, runs: &[GradeRun]) -> Result<Vec<LineGrade>, GradeError> {
    let digest = profile.profile_digest();
    let mut steps = Vec::with_capacity(profile.support.len());
    for step in &profile.support {
        match (step.s0, step.s1) {
            (Measure::Linear { s: a }, Measure::Linear { s: b }) => {
                steps.push((a.get(), b.get(), &step.value));
            }
            _ => return Err(GradeError::CircularMeasure),
        }
    }
    steps.sort_by_key(|&(s0, s1, _)| (s0, s1));
    check_runs(runs)?;
    let mut out = Vec::new();
    for run in runs {
        let error_ppm = grade_error_ppm(profile.error, run.to_mm - run.from_mm);
        let mut at = run.from_mm;
        while at < run.to_mm {
            let (end, support) = match steps.iter().find(|&&(s0, s1, _)| s0 <= at && at < s1) {
                Some(&(_, s1, value)) => (
                    s1.min(run.to_mm),
                    GradeSupport::from_profile(value, profile.method, profile.smoothing_m),
                ),
                None => {
                    let next = steps
                        .iter()
                        .map(|&(s0, _, _)| s0)
                        .filter(|&s0| s0 > at)
                        .min()
                        .unwrap_or(run.to_mm);
                    (
                        next.min(run.to_mm),
                        GradeSupport::UnsupportedInterval { structure: None },
                    )
                }
            };
            out.push(LineGrade {
                profile: digest,
                from_mm: at,
                to_mm: end,
                grade_ppm: run.grade_ppm,
                support,
                error_ppm,
            });
            at = end;
        }
    }
    Ok(out)
}

fn check_runs(runs: &[GradeRun]) -> Result<(), GradeError> {
    let first = runs.first().ok_or(GradeError::EmptyTable)?;
    let mut expect = first.from_mm;
    for run in runs {
        if run.from_mm >= run.to_mm {
            return Err(GradeError::EmptyInterval {
                from_mm: run.from_mm,
                to_mm: run.to_mm,
            });
        }
        if run.from_mm != expect {
            return Err(GradeError::Gap { at_mm: expect });
        }
        expect = run.to_mm;
    }
    Ok(())
}

fn check_table(line: &[LineGrade]) -> Result<(), GradeError> {
    let first = line.first().ok_or(GradeError::EmptyTable)?;
    let mut expect = first.from_mm;
    for grade in line {
        if grade.from_mm >= grade.to_mm {
            return Err(GradeError::EmptyInterval {
                from_mm: grade.from_mm,
                to_mm: grade.to_mm,
            });
        }
        if grade.from_mm != expect {
            return Err(GradeError::Gap { at_mm: expect });
        }
        if grade.profile != first.profile {
            return Err(GradeError::MixedProfiles {
                at_mm: grade.from_mm,
            });
        }
        expect = grade.to_mm;
    }
    Ok(())
}

/// The line grade whose interval holds `at_mm`, from a contiguous table.
pub fn line_grade_at(line: &[LineGrade], at_mm: u64) -> Option<&LineGrade> {
    let index = line.partition_point(|grade| grade.to_mm <= at_mm);
    line.get(index).filter(|grade| grade.from_mm <= at_mm)
}

/// The mass-weighted grade of `consist` with its head at `head_mm` on the
/// contiguous table `line`.
///
/// Each vehicle's grade is the line grade at its mass centre. The train is an
/// unsupported interval if any vehicle's extent overlaps one, so an unmeasured
/// grade under a vehicle is never averaged away. The first such interval from
/// the head is reported.
pub fn train_grade(
    consist: &Consist,
    head_mm: u64,
    line: &[LineGrade],
) -> Result<TrainGrade, GradeError> {
    check_table(line)?;
    let start = line[0].from_mm;
    let end = line[line.len() - 1].to_mm;
    let mut mass = 0u128;
    let mut moment = 0i128;
    let mut error = 0u128;
    let mut unsupported = None;
    let mut head_support = None;
    for (position, vehicle) in consist.vehicles().iter().enumerate() {
        let off = GradeError::OffProfile { position };
        let front = head_mm.checked_sub(vehicle.front_mm).ok_or(off)?;
        let rear = front.checked_sub(u64::from(vehicle.length_mm)).ok_or(off)?;
        let centre = head_mm.checked_sub(vehicle.centre_mm).ok_or(off)?;
        if rear < start || front > end {
            return Err(off);
        }
        let at = line_grade_at(line, centre).ok_or(off)?;
        let m = u128::from(vehicle.mass_kg);
        mass += m;
        moment += m as i128 * i128::from(at.grade_ppm);
        error += m * u128::from(at.error_ppm);
        if position == 0 {
            head_support = Some(at.support);
        }
        if unsupported.is_none() {
            let first = line.partition_point(|grade| grade.to_mm <= rear);
            unsupported = line[first..]
                .iter()
                .take_while(|grade| grade.from_mm < front)
                .find(|grade| !grade.support.is_reconstructed())
                .map(|grade| grade.support);
        }
    }
    // A consist has at least one vehicle of nonzero mass, and a weighted mean
    // of i32 (u32) values lies within i32 (u32).
    let mass_weighted_ppm = i32::try_from(moment / mass as i128).unwrap_or(i32::MAX);
    let error_ppm = u32::try_from(error.div_ceil(mass)).unwrap_or(u32::MAX);
    Ok(TrainGrade {
        consist: consist.revision(),
        head_mm,
        mass_weighted_ppm,
        support: unsupported
            .or(head_support)
            .unwrap_or(GradeSupport::UnsupportedInterval { structure: None }),
        error_ppm,
    })
}

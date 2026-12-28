//! T2a point-mass performance and tonnage on pinned rail support (BD-0085.1).
//!
//! This is a D2, fixed 1 s producer. Integer input cards and the actual
//! distributed grade determine the forces. Arrival predictions, enforced
//! bounds and the independent sustain/start check have distinct outputs.

mod cards;
mod path;
mod rating;
mod run;

use crate::ltd::{Consist, GradeError, TrainGrade};
use crate::table::{AdhesionClass, BoundUse, MovementMilestone, TableKey, TrainClassId};
pub use cards::{Cards, FuelRates, Vehicle};
use frr_core::{Blake3, key::SegId};
pub use path::{GradeEnvelope, Restriction, Section, TimingPoints, Track};
pub use rating::{LoadingFamily, ServiceMinimum, Tonnage};
pub use run::{Observation, Report};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawBound {
    pub use_: BoundUse,
    pub from: MovementMilestone,
    pub to: MovementMilestone,
    pub value_ms_f64: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawRun {
    pub key: TableKey,
    pub run_ms_f64: f64,
    pub wheel_j_f64: f64,
    pub fuel_ml_f64: f64,
    pub bounds: Vec<RawBound>,
}

/// The segment and compiler bin supplied by the world's §18 process.
/// An observation for another segment cannot stand in for this segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrictionState {
    pub seg: SegId,
    pub class: AdhesionClass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrakeCurve {
    pub class: TrainClassId,
    /// Declared net service deceleration, including the effect of grade.
    pub decel_mm_s2: u32,
    /// The portion available from friction brakes alone, per unit mass.
    pub pneumatic_mm_s2: u32,
}

/// Synthetic class policy. A securement duration only times work. Evidence
/// that the train will hold is a separate securement proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Control {
    pub entry_mm_s: u32,
    pub notch: u8,
    pub curve: Option<BrakeCurve>,
    /// Coefficient K: effective grade in ppm = K / radius in metres.
    pub curve_ppm_m: u32,
    pub release_ms: u32,
    pub securement_ms: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Train<'a> {
    pub consist: &'a Consist,
    /// In the same head-to-tail order as the placed vehicles.
    pub vehicles: &'a [Vehicle],
}

#[derive(Clone, Copy, Debug)]
pub struct Tpc<'a> {
    pub cards: &'a Cards,
    pub track: &'a Track,
    pub key: TableKey,
    pub control: Control,
    pub friction: Option<FrictionState>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportGap {
    pub key: TableKey,
    pub interval: (u64, u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Card,
    Makeup,
    Grade(GradeError),
    SupportGap(SupportGap),
    Geometry,
    Restriction,
    Control,
    Friction,
    EntrySpeed,
    MissingCurve,
    BrakeCapacity,
    Stalled,
    IntegrationLimit,
    LoadingFamily,
    NonMonotoneSupport,
}

impl From<GradeError> for Error {
    fn from(e: GradeError) -> Self {
        Self::Grade(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T2a producer: {self:?}")
    }
}
impl std::error::Error for Error {}

/// Diagnostic at a specified chainage, for the same force law that drives
/// the producer. A positive resistance opposes forward motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forces {
    pub grade: TrainGrade,
    pub grade_n: f64,
    pub davis_n: f64,
    pub curve_n: f64,
    pub effort_n: f64,
    pub dynamic_capacity_n: f64,
    pub adhesion_limited: bool,
    pub unsupported_curvature: bool,
}

impl Forces {
    pub fn resistance_n(self) -> f64 {
        self.davis_n + self.curve_n + self.grade_n
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuelBasis {
    Estimated { card: Blake3 },
}

impl Tpc<'_> {
    /// Bin used to key the resulting traversal. A world observation overrides
    /// the caller's fallback and changes the returned key.
    pub fn resolved_key(&self) -> Result<TableKey, Error> {
        let mut key = self.key;
        if let Some(state) = self.friction {
            if state.seg != key.seg {
                return Err(Error::Friction);
            }
            key.adhesion = state.class;
        }
        if key.restriction != self.track.restriction_id() {
            return Err(Error::Restriction);
        }
        Ok(key)
    }

    pub fn forces(&self, train: Train<'_>, head_mm: u64, speed_mm_s: u32) -> Result<Forces, Error> {
        let load = self.load(train)?;
        let (a, b) = self.track.head_range();
        if !(a..=b).contains(&head_mm) {
            return Err(Error::Geometry);
        }
        self.track.check_support(load.key, train.consist)?;
        let v = f64::from(speed_mm_s) / 1000.0;
        if v > self.cards.speed_limit() {
            return Err(Error::Control);
        }
        Ok(load.at(
            self.track
                .sample(train.consist, head_mm, self.control.curve_ppm_m)?,
            v,
        ))
    }
}

//! Longitudinal train dynamics at M1 (BD-0085.2).
//!
//! HYPOTHESIS: this is the M1 content of `::ltd`. The plan names the module in
//! BD-0085's title without listing its M1 content. BD-0085.1's tonnage
//! producer reads [`TrainGrade`], BD-0336 runs the two-mass model and
//! BD-0108.2's `GradeEnvelope` reads [`GradeSupport`]. The many-body T2b
//! oracle is BD-0278 and the balance checker is BD-0264.

pub mod consist;
pub mod grade;
pub mod two_mass;

pub use consist::{AxleLoad, Consist, ConsistError, PlacedVehicle, VehicleMass};
pub use grade::{
    GradeError, GradeRun, GradeSupport, LineGrade, TrainGrade, grade_error_ppm, line_grade_at,
    line_grades, train_grade,
};
pub use two_mass::{
    DraftGear, EnergyReport, FreeOscillation, ModelError, STANDARD_GRAVITY, TwoBodyState, TwoMass,
};

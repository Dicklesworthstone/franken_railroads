//! Freight consists on generated routes, each running at a constant
//! speed supported by the pinned Shortline force model. The caller supplies
//! the assembled length and an uphill ruling grade for each direction. The
//! approximation does not integrate accelerations or a downhill braking curve.
mod route;

pub use route::{
    FreightRoute, FreightRouteError, schedule_freight_route, schedule_freight_route_with_dwells,
};

use super::{
    corridor::{Corridor, MeetError, ServiceTimetable, Timetable, Train},
    sampling::OperatingSetup,
    verify::{Direction, VerificationError, verify_service_timetable, verify_timetable},
};
use crate::{
    GeneratedTopology,
    performance::{Makeup, PerformanceError, RailCondition, ShortlinePerformance},
};
use frr_core::{
    quantity::{Mm, Rational},
    time::Tick,
};

#[derive(Clone, Copy, Debug)]
pub struct FreightTrain {
    pub makeup: Makeup,
    /// Measured total length across all vehicles, including locomotives.
    pub length: Mm,
    pub ready: Tick,
    pub speed_limit_mm_s: u32,
    pub notch: u8,
    pub rail: RailCondition,
    /// Level or uphill governing grade, in parts per million.
    pub ruling_grade_ppm: i32,
}

/// A rejected constant-speed operating setup, independent of route direction.
#[derive(Debug, PartialEq, Eq)]
pub enum FreightSetupError {
    InvalidLength,
    ZeroSpeedLimit,
    NegativeRulingGrade,
    Performance(PerformanceError),
    CannotSustainMovement,
}

impl std::fmt::Display for FreightSetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "freight setup: {self:?}")
    }
}
impl std::error::Error for FreightSetupError {}

#[derive(Debug, PartialEq, Eq)]
pub enum FreightMeetError {
    InvalidLength(Direction),
    ZeroSpeedLimit(Direction),
    NegativeRulingGrade(Direction),
    Performance {
        direction: Direction,
        cause: PerformanceError,
    },
    CannotSustainMovement(Direction),
    Meet(MeetError),
    Verification(VerificationError),
}

impl std::fmt::Display for FreightMeetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "freight meet: {self:?}")
    }
}
impl std::error::Error for FreightMeetError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreightMeet {
    pub east: OperatingSetup,
    pub west: OperatingSetup,
    pub timetable: Timetable,
}

/// Performance-checked services that may run sequentially without a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreightServices {
    pub east: OperatingSetup,
    pub west: OperatingSetup,
    pub timetable: ServiceTimetable,
}

impl FreightTrain {
    fn operating_setup(
        self,
        model: &ShortlinePerformance,
        direction: Direction,
    ) -> Result<OperatingSetup, FreightMeetError> {
        self.checked_setup(model).map_err(|cause| match cause {
            FreightSetupError::InvalidLength => FreightMeetError::InvalidLength(direction),
            FreightSetupError::ZeroSpeedLimit => FreightMeetError::ZeroSpeedLimit(direction),
            FreightSetupError::NegativeRulingGrade => {
                FreightMeetError::NegativeRulingGrade(direction)
            }
            FreightSetupError::Performance(cause) => {
                FreightMeetError::Performance { direction, cause }
            }
            FreightSetupError::CannotSustainMovement => {
                FreightMeetError::CannotSustainMovement(direction)
            }
        })
    }

    fn checked_setup(
        self,
        model: &ShortlinePerformance,
    ) -> Result<OperatingSetup, FreightSetupError> {
        if self.length == Mm::ZERO {
            return Err(FreightSetupError::InvalidLength);
        }
        if self.speed_limit_mm_s == 0 {
            return Err(FreightSetupError::ZeroSpeedLimit);
        }
        if self.ruling_grade_ppm < 0 {
            return Err(FreightSetupError::NegativeRulingGrade);
        }
        let cap = self.speed_limit_mm_s.min(model.speed_limit_mm_s());
        let balance = model
            .balance(
                self.makeup,
                self.notch,
                self.rail,
                self.ruling_grade_ppm,
                cap,
            )
            .map_err(FreightSetupError::Performance)?;
        let speed = if balance.net_force_mn >= Rational::ZERO {
            cap
        } else {
            model
                .sustaining_speed_mm_s(self.makeup, self.notch, self.rail, self.ruling_grade_ppm)
                .map_err(FreightSetupError::Performance)?
                .filter(|&speed| speed > 0)
                .ok_or(FreightSetupError::CannotSustainMovement)?
        };
        Ok(OperatingSetup {
            train: Train {
                length: self.length,
                ready: self.ready,
                speed_mm_per_s: u64::from(speed),
            },
            gross_mass: balance.gross_mass,
        })
    }
}

/// Schedule both trains from their terminal staging points. Call again with
/// the revised consist inputs after switching or isolating power. Every
/// candidate siding is evaluated from the new approach and rear-clear times.
pub fn schedule_freight_meet(
    topology: &GeneratedTopology,
    model: &ShortlinePerformance,
    east: FreightTrain,
    west: FreightTrain,
) -> Result<FreightMeet, FreightMeetError> {
    let east = east.operating_setup(model, Direction::East)?;
    let west = west.operating_setup(model, Direction::West)?;
    let timetable = Corridor::from_generated(topology)
        .and_then(|corridor| corridor.schedule(east.train, west.train))
        .map_err(FreightMeetError::Meet)?;
    verify_timetable(topology, east.train, west.train, &timetable)
        .map_err(FreightMeetError::Verification)?;
    Ok(FreightMeet {
        east,
        west,
        timetable,
    })
}

/// Schedule independently when the fixed readiness times allow complete
/// terminal separation, otherwise use a passing meet. The same pinned force
/// model and independent physical verifier apply to both cases.
pub fn schedule_freight_services(
    topology: &GeneratedTopology,
    model: &ShortlinePerformance,
    east: FreightTrain,
    west: FreightTrain,
) -> Result<FreightServices, FreightMeetError> {
    let east = east.operating_setup(model, Direction::East)?;
    let west = west.operating_setup(model, Direction::West)?;
    let timetable = Corridor::from_generated(topology)
        .and_then(|corridor| corridor.schedule_services(east.train, west.train))
        .map_err(FreightMeetError::Meet)?;
    verify_service_timetable(topology, east.train, west.train, &timetable)
        .map_err(FreightMeetError::Verification)?;
    Ok(FreightServices {
        east,
        west,
        timetable,
    })
}

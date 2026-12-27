//! Crew activity facts, hours-of-service rule data and synthetic crew planning.
pub mod calendar;
pub mod hos;
pub mod plan;
pub mod project;
pub mod roster;
pub mod verify;

pub use frr_core::service::AssignmentRef;
pub use hos::{CrewCallAction, CrewPlanRef};
pub use plan::{ClauseDeadline, DutyDeadlines, DutyProposal, EmployeeDeadlines, StartDecision};
pub use roster::{
    CrewRepair, HosRefusal, HosRepair, QualificationGap, QualificationView, RosterRefusal,
};

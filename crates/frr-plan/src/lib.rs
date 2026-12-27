//! Solver-independent checks of freight operating plans.

pub mod power;
pub mod schema;

pub mod check {
    mod admission;
    mod freight;
    mod input;
    mod registry;
    mod service;
    #[cfg(test)]
    mod tests;
    mod traffic;
    pub use admission::*;
    pub use input::*;
    pub use registry::{Family, validate_constraints};
    pub mod blocking_dated;
    pub mod capacity;
    pub mod connections;
    pub mod consist_load;
    pub mod dated;
    pub use dated::{check_execution, check_itinerary, expand_runs};
    pub mod equipment;
    pub mod flow;
    pub mod itinerary;
}

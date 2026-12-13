//! Solver-independent checks of freight operating plans.

pub mod power;
pub mod schema;

pub mod check {
    pub mod blocking_dated;
    pub mod capacity;
    pub mod connections;
    pub mod consist_load;
    pub mod equipment;
    pub mod flow;
    pub mod itinerary;
}

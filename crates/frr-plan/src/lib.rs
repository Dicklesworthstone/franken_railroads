//! Solver-independent checks of freight operating plans.

pub mod schema;
pub mod power;

pub mod check {
    pub mod blocking_dated;
    pub mod capacity;
    pub mod connections;
    pub mod equipment;
    pub mod flow;
    pub mod itinerary;
}

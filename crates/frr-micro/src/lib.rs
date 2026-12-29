//! Timetable's microscopic train physics (§15.13, WP-16).
//!
//! The T2a producer consumes the ordered consist and distributed grade
//! from [`ltd`]. Consumers share [`table`]'s key and bound vocabulary.
#![forbid(unsafe_code)]

pub mod energy;
pub mod live;
pub mod ltd;
pub mod revision;
pub mod table;
pub mod tpc;

//! Timetable's microscopic train physics (§15.13, WP-16).
//!
//! At M1 the crate holds `ltd`, the longitudinal pieces an M1 consumer reads:
//! the ordered consist, the mass-weighted train grade and the analytic
//! two-mass draft-gear model (BD-0085.2).
#![forbid(unsafe_code)]

pub mod ltd;

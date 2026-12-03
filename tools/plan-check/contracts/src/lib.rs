//! Standalone shared-vocabulary contract crate (BD-0333.1, §8.2–§8.3, §32.2, §32.4, §44.4 rule 36).
//!
//! Generated definitions live in [`generated`]; exhaustive, wildcard-free
//! projections live in [`projections`].

#![forbid(unsafe_code)]
#![deny(unreachable_patterns)]

pub mod generated;
pub mod projections;

pub use generated::*;

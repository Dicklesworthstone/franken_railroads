//! Crew planning for finite, explicitly authored synthetic rule profiles.
pub mod hos;
pub mod plan;
mod project;
pub mod roster;
pub mod verify;

/// PLANTED (BD-0004 lane-planted receipt; never merge): ambient time in a strict crate.
pub fn planted_stamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

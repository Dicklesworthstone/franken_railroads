//! Fixture shell (not pure): may read files and the environment.
use std::fs;

pub fn config() -> Option<String> {
    let path = std::env::var("FIXTURE_CONFIG").ok()?;
    fs::read_to_string(path).ok()
}

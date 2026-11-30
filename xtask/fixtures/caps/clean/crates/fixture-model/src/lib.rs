//! Fixture pure crate: integers in, integers out.
pub mod step;

/// A model takes no Cx (mentioning one in a comment or "Cx" in a string is fine).
pub fn advance(x: u64) -> u64 {
    step::once(x).wrapping_add(1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_env_in_tests_only() {
        let _ = std::env::var("HOME");
    }
}

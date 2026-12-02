//! Minimal standalone crate for BD-0004 real `cargo clippy` lint test.

pub fn planted_needless_return(x: i64) -> i64 {
    return x + 1;
}

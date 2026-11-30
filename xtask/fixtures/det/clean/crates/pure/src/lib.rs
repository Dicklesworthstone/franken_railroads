//! A strict D0 crate: integer money, ordered output.
//! Mentions of SystemTime::now() or HashMap iteration in comments do not count.

use std::collections::{BTreeMap, HashSet};

/// Integer cents (no floats in money).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(pub i64);

/// A digest over counts in key order.
pub fn digest_counts(xs: &[u32]) -> u64 {
    let mut m = BTreeMap::new();
    for x in xs {
        *m.entry(*x).or_insert(0u64) += 1;
    }
    let mut h = 0u64;
    for (k, v) in m.iter() {
        h = h.wrapping_mul(31).wrapping_add(u64::from(*k) ^ v);
    }
    h ^ helper::mix(xs.len() as u64)
}

/// Hash containers for lookups are fine.
pub fn has(ids: &HashSet<u32>, id: u32) -> bool {
    ids.contains(&id)
}

pub fn label() -> &'static str {
    "std::time::Instant::now() in a string"
}

pub mod rows;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_order_free() {
        let t = std::time::SystemTime::now();
        let _ = t;
        assert_eq!(digest_counts(&[1, 2]), digest_counts(&[2, 1]));
        assert_eq!(1.5f64 * 2.0, 3.0);
    }
}

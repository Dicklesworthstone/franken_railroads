/// Rows in explicit key order.
pub fn rows(pairs: &[(u32, Cents)]) -> Vec<(u32, Cents)> {
    let mut v = pairs.to_vec();
    v.sort();
    v
}

use crate::Cents;

// frr-lift: LIFT-FX-2
// upstream-repo: https://example.invalid/fixture/upstream-sim
// upstream-commit: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
// upstream-path: crates/fs-rand/src/splitmix.rs
// licence: Apache-2.0
// modifications: None.

pub fn splitmix64(x: u64) -> u64 {
    let z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

// frr-lift: LIFT-FX-1
// upstream-repo: https://example.invalid/fixture/upstream-sim
// upstream-commit: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
// upstream-path: crates/fs-rand/src/philox.rs
// licence: MIT
// modifications: Renamed the round function; no behaviour change.

pub fn philox_round(a: u32, b: u32) -> (u32, u32) {
    let p = u64::from(a) * 0xD251_1F53;
    ((p >> 32) as u32 ^ b, p as u32)
}

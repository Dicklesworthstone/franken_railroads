/// A pure helper used by `pure`.
pub fn mix(x: u64) -> u64 {
    x.rotate_left(7) ^ 0x9E37_79B9_7F4A_7C15
}

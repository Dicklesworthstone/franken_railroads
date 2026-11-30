// Lifted from an upstream (fixture): provenance header.
pub fn philox() -> u32 {
    let a = 0x9E37_79B9u32;
    a.rotate_left(5)
}

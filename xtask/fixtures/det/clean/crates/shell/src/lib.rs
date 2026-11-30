/// The shell may read the wall clock; it is not strict.
pub fn elapsed_ns() -> u128 {
    let t = std::time::Instant::now();
    let _ = pure::digest_counts(&[1]);
    t.elapsed().as_nanos()
}

fn main() {
    let _ = frr_kernel::ID;
    #[cfg(feature = "a")]
    let _ = frr_core::ID;
    println!("frr-sim");
}

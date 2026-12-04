//! BD-0061 planted allowed crate that pulls `fs-material` only under its `mats` feature.
pub const ID: u32 = 3;
#[cfg(feature = "mats")]
pub const MATS: u32 = fs_material::ID;

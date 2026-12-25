//! Shared names for §19.5 load effects. Computing a moving-load envelope
//! needs an influence card and a speed-dependent evaluator (BD-0366).
use crate::ContentHash;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InfluenceCardRef(pub ContentHash);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoadEffectKind {
    Moment,
    Shear,
    Reaction,
    Registered(u16),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoadEffectInterval {
    pub effect: LoadEffectKind,
    pub location_mm: u32,
    pub lo: i64,
    pub hi: i64,
    pub governing_axle: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxleLoad {
    pub offset_mm: u64,
    pub kg: u32,
}

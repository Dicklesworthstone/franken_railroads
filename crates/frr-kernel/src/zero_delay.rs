//! Declaration order for the ten top-level scheduling kinds (§15.5).
//! These are graph vertices. An adapter's private payload encoding can
//! carry additional discriminants and has its own compatibility rules.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum EventKind {
    Net,
    Train,
    Car,
    Loco,
    Yard,
    Crew,
    Decision,
    Observe,
    Exogenous,
    Intervention,
}

impl EventKind {
    pub const ALL: [Self; 10] = [
        Self::Net,
        Self::Train,
        Self::Car,
        Self::Loco,
        Self::Yard,
        Self::Crew,
        Self::Decision,
        Self::Observe,
        Self::Exogenous,
        Self::Intervention,
    ];

    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

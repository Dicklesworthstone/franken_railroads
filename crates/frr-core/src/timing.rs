//! Integer lookup keys and realized movement bounds shared by the T2a
//! producer and the exact scheduler. Floating-point compilers stay offline.

use crate::{Blake3, key::SegId, time::Tick};

/// Scenario class, including power-to-weight band and distributed power.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TrainClassId(pub u32);

/// Content identity of the effective movement-filtered restriction slices.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct RestrictionProfileId(pub Blake3);

impl RestrictionProfileId {
    pub const NONE: Self = Self(Blake3::from_bytes([0; 32]));
}

/// Compiler bin of the segment's resolved friction state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct AdhesionClass(pub u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum EntryState {
    Stopped,
    AtSpeed,
    Approach,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum ExitState {
    Stop,
    Pass,
    Approach,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TableKey {
    pub seg: SegId,
    pub class: TrainClassId,
    pub entry: EntryState,
    pub exit: ExitState,
    pub restriction: RestrictionProfileId,
    pub adhesion: AdhesionClass,
}

impl TableKey {
    pub fn encode(self, out: &mut Vec<u8>) {
        out.extend(self.seg.get().to_le_bytes());
        out.extend(self.class.0.to_le_bytes());
        out.extend([self.entry as u8, self.exit as u8]);
        out.extend(self.restriction.0.as_bytes());
        out.push(self.adhesion.0);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum UnitRole {
    This,
    Next,
    Protected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum MovementMilestone {
    Grant,
    HeadEntry { unit: UnitRole },
    HeadAtTimingPoint,
    StopComplete,
    TailClear { unit: UnitRole },
    SecurementComplete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum BoundUse {
    Headway,
    Occupancy,
    Stopping,
    Securement,
    Clearance,
}

impl AdhesionClass {
    pub const DRY: Self = Self(0);
    pub const WET: Self = Self(1);
    pub const LOW: Self = Self(2);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnforcedTimingBound {
    MinSeparation {
        from: MovementMilestone,
        to: MovementMilestone,
        min_ms: Tick,
    },
    MaxDuration {
        from: MovementMilestone,
        to: MovementMilestone,
        max_ms: Tick,
    },
}

/// Offline producers expose only authenticated integer bounds at the
/// scheduler boundary. The caller supplies the scenario pin independently.
pub trait TimingSource {
    fn pinned_bounds(&self, pin: Blake3) -> Option<&[(TableKey, BoundUse, EnforcedTimingBound)]>;
}

impl EnforcedTimingBound {
    /// Evaluate only at the specified observed origin. This predicts the
    /// conservative end time. Releasing a claim still needs the actual event.
    pub fn from_event(
        self,
        origin: MovementMilestone,
        at: Tick,
    ) -> Option<(MovementMilestone, Tick)> {
        let (from, to, elapsed) = self.parts();
        if from != origin {
            return None;
        }
        Some((to, Tick::new(at.get().checked_add(elapsed.get())?)))
    }

    pub fn parts(self) -> (MovementMilestone, MovementMilestone, Tick) {
        match self {
            Self::MinSeparation { from, to, min_ms } => (from, to, min_ms),
            Self::MaxDuration { from, to, max_ms } => (from, to, max_ms),
        }
    }
}

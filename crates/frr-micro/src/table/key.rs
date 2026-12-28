//! Common T2a producer and frozen-table vocabulary (§15.13).

use frr_core::{Blake3, key::SegId};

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
    pub(crate) fn encode(self, out: &mut Vec<u8>) {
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

/// The ceiling only applies to checked points in this exact loading family.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TonnageRatingRow {
    pub traversal: TableKey,
    pub basis: Blake3,
    pub supported_gross_kg: Vec<u64>,
    pub max_admitted_gross_kg: Option<u64>,
}

impl TonnageRatingRow {
    pub fn admits(&self, gross_kg: u64) -> bool {
        self.max_admitted_gross_kg
            .is_some_and(|limit| gross_kg <= limit)
            && self.supported_gross_kg.binary_search(&gross_kg).is_ok()
    }
}

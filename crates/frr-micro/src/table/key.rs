//! Common T2a producer and frozen-table vocabulary (§15.13).

use frr_core::Blake3;
pub use frr_core::timing::{
    AdhesionClass, BoundUse, EntryState, ExitState, MovementMilestone, RestrictionProfileId,
    TableKey, TrainClassId, UnitRole,
};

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

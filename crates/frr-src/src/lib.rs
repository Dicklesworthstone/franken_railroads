//! `frr-src`: the Waybill source registry (WP-06; BD-0025.1, plan §11.3, §11.4 step 1, §11.6, §11.7).
//!
//! Every source enters Waybill through one append-only registry entry whose admissibility and lane are
//! computed, never hand-set (LIC-1), and whose refusals carry typed bases (MF-15, ID-48). `SrcId`,
//! `Sha256`, `SnapshotId`, `LicenceLane`, `PrivateScope` and `RefusalBasis` are declared once in
//! `frr-core` and re-exported here; this crate owns their source-side rules (the ID check at
//! registration, never-reuse and tombstoning, the computed lane, non-empty bases).
#![forbid(unsafe_code)]

pub mod access;
pub mod admission;
pub mod check;
pub mod custody;
pub mod cut;
pub mod drift;
#[cfg(feature = "fetch")]
pub mod fetch;
pub mod holdout;
pub mod layout;
pub mod parse;
pub mod query;
pub mod registry;
pub mod release;
pub mod roles;
pub mod taint;
pub mod types;

pub use frr_core::key::{Sha256, SnapshotId};
pub use frr_core::lane::{LicenceLane, PrivateScope, SrcId};
pub use frr_core::refusal::RefusalBasis;
pub use holdout::{
    AlphaSchedule, BufferRule, CommitRef, ExposureLedger, GroupId, GroupKey, HoldoutError,
    HoldoutId, HoldoutManifest, HoldoutPurpose, NegControl, SealedUseError, SliceSelector,
    SliceSnapshots, SourceSlice,
};
pub use registry::{
    DenyList, DenyRule, EntryDraft, RegisterError, RegistrationContext, ValidationError, compute,
    licence_floor, parse_source_file, private_scope, register, validate,
};
pub use roles::{
    AccessLog, AccessRecord, RoleAssignment, RoleError, RolePlan, RolePlanId, RoleRegistry,
    SourceBaselineRule,
};
pub use types::*;

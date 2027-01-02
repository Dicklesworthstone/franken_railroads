//! Pure deterministic values shared by the railroad model crates.
//!
//! Identity and wire types live here; minting policy, world membership and
//! subsystem behaviour remain with their owners. No API in this crate reads
//! ambient time, randomness, the network or the filesystem.
//!
//! The binary methods on foundation types use fixed-width big-endian integers
//! and raw 32-byte digests. Text digest boundaries require lowercase hex.

pub mod crs;
pub mod decision;
pub mod digest;
pub mod exposure;
pub mod gauge_wire;
pub mod ids;
pub mod key;
pub mod lane;
pub mod live;
pub mod money;
pub mod quantity;
pub mod refusal;
pub mod rng;
pub mod service;
pub mod time;
pub mod timing;

pub use digest::{Blake3, ContentHash, Digest, MmrRoot};
// BDX-0012 shared decision and exposure declarations, re-exported at the root.
pub use decision::{
    AttributionBasis, AttributionConvention, DeclError, InteractionTreatment, InterventionMode,
    MeasurementCost, ReviewSelection, ReviewerPolicy, VolumeBand,
};
pub use exposure::{ExposureBoundReceipt, ExposureClaimKind, ExposureRegime, StandingBasis};
pub use key::{
    CapRowId, EligibilityRef, ExposureBoundReceiptRef, InterventionGraphRef, MechanismId,
    ReviewerPolicyRef, RoleRef,
};

//! Interlocking (§29). Time, principals, registry bytes and verified external
//! evidence are inputs. Opening sockets, signing and durable writes belong to
//! the separate release service.
#![forbid(unsafe_code)]

pub mod ledger;
pub mod matrix;
mod release;
pub mod source;
pub mod status;

pub use frr_claim::ClaimRef;
pub use frr_core::{
    CapRowId, Digest, EligibilityRef, ExposureBoundReceipt, ExposureBoundReceiptRef,
    ExposureClaimKind, InterventionMode, ReviewerPolicyRef, RoleRef, StandingBasis, VolumeBand,
    ids::{
        ArtifactDigest, BeliefRev, CardRef, CompanyId, DeskId, DeskKindId, FieldPath, IdemKey,
        KeyId, Mode, Pin, PrincipalKind, ProviderLaneId, SchemaId, Signature, Target,
    },
    key::{
        AfeId, AltId, CalibRef, ConnectorKey, DecisionCardRef, DelegationId, DelegationRef,
        DestinationRef, DoaRowRef, EffectId, IssuerId, KillSwitchRef, LaneRef, OfficerRef,
        RateScopeRef, RegisteredOperationId, RouteRef, SetRef, SignoffRequirement,
    },
    money::Money,
    quantity::Rational,
    refusal::{RcCode, Refusal, Repair},
    time::UtcMillis,
};
pub use ledger::*;
pub use matrix::*;
pub use release::*;
pub use status::*;

/// Every emitted code must exist in the single BD-0014 catalogue.
fn rc(code: u16) -> RcCode {
    RcCode::from_registered(code).expect("§29 refusal missing from the core registry")
}

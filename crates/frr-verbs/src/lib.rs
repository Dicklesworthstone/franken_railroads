//! `frr-verbs` (BD-0052; plan §31.3, §31.12): the Cab verb registry and reply envelope.
//!
//! One registry (`registries/verbs.toml`) generates every surface; every reply is an [`Envelope`]
//! whose four safety flags are false for ever (the type cannot represent anything else) and whose
//! `effect.execution_authorized` has no setter at M0. Pure: no I/O beyond registry loading.
//!
//! Shared values are imported from their declarers (CV-14): ids from `frr-core` (BD-0012.5),
//! `Digest` (BD-0012.1), `DpKey` (BD-0013.1), `RcCode` and `Anchor` (BD-0014), `Reality` (BD-0019).

#![forbid(unsafe_code)]

pub mod envelope;
pub mod grammar;
pub mod idem;
pub mod registry;
pub mod schema;
pub mod seeds;

pub use envelope::{
    BudgetReport, Cursor, Envelope, NextAction, Omitted, Page, Preconditions, ReqId, RequestRef,
    RetryDisposition, TypedArgs, Warning, est_tokens,
};
pub use registry::{
    CapsRequired, ClusterId, CursorKind, Example, IdemRule, JobRule, MatrixRowRef, ModeSet,
    PagingRule, Registry, RegistryError, ResultProjection, SurfaceSet, Verb, VerbKind, VerbName,
    WallId, WorldFamilyRef, cli_name, mcp_tool_name,
};

//! Rule Book rows, frozen action bundles, release preflight and read-only Cab views (BD-0087).
//!
//! Law and docket are two types (C-B5-04). A `LawVersion` is one version of one provision with its own
//! status and valid time, and `operative` decides operation from those alone. A `DocketAction` is a
//! dated, separately sourced step in a proceeding; it can open a scenario branch, and it never changes
//! whether a law is operative. Stays, orders and vacaturs change operation only through a sourced
//! successor version, and every version is kept.
//!
//! Every row is traced to the bytes it was read from: `load_rows` refuses a row whose source is in no
//! Waybill snapshot. This crate does no fetching and no I/O; `frr-src` fetches into content-addressed
//! snapshots, and the register reads them by digest.
//!
//! A row's evidence label (FACT, HYPOTHESIS or OPEN) is a claim label in BD-0019's sense. It does not
//! decide operation; `LawStatus` and valid time do.
//!
//! `Jurisdiction` is declared once, in `frr-core` beside `Currency` (§35.1), because `frr-core`'s border
//! values need it and `frr-core` cannot depend on this crate. It is re-exported here.

pub mod audit;
mod bundle;
mod cab;
mod clauses;
mod encode;
mod load;
mod preflight;
mod receipt;
mod row;
pub mod us;

pub use bundle::*;
pub use cab::*;
pub use clauses::*;
pub use frr_core::key::LawVersionId;
pub use frr_core::money::{CarrierClass, Jurisdiction};
pub use frr_net_schema::{RegionRef, ScopedRuleReceiptRef};
pub use frr_src::custody::{SnapshotIndex, SourceRef};
pub use frr_src::types::RegimeId;
pub use load::{Register, Row, RowId, RowLoadError, load_rows};
pub use preflight::*;
pub use receipt::*;
pub use row::{
    ClauseRef, CodeListId, DocketAction, DocketActionId, DocketKind, DocketRef, DocketStatus,
    LawStatus, LawVersion, LegalInstrumentKind, LimitBasis, MovementRef, PremiseRef, ProvisionRef,
    RefError, RegimePathId, RemandState, TextPolicy, operative,
};

//! Idempotency rows and lookup contract (BD-0024.1; §31.12, §33.3 item 5).
//!
//! `IdemRowStore` is named distinctly from `frr-verbs::IdemStore` (polish round 4, C-14):
//! Cab stores canonical `frr.idem.disposition/1` bytes in [`IdemRow::disposition`] and immutable
//! reply bytes in [`IdemRow::receipt`]. `frr-store` stores and returns both byte strings without
//! decoding them because `frr-store` depends on neither `frr-verbs` nor `BD-0014`.

use frr_core::Digest;
use frr_core::ids::IdemKey;
use serde::{Deserialize, Serialize};

/// §33.4 spelling of `frr_core::ids::IdemKey`.
pub type IdempotencyKey = IdemKey;

/// Schema identifier for opaque disposition bytes stored in [`IdemRow::disposition`] (HYPOTHESIS,
/// owned by BD-0054 in `frr-verbs`).
pub const IDEM_DISPOSITION_SCHEMA: &str = "frr.idem.disposition/1";

/// Store-level lifecycle state for an idempotency row (BD-0024.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IdemState {
    InProgress,
    Committed,
}

/// Durable idempotency record published atomically with a cell commit (BD-0024.1).
///
/// `disposition` and `receipt` are stored and returned uninterpreted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdemRow {
    pub payload: Digest,
    pub state: IdemState,
    pub disposition: Vec<u8>,
    pub receipt: Vec<u8>,
}

/// Read-only lookup over durable idempotency rows; rows are written only by
/// [`crate::cell::CellWriter::commit`] in the same transaction as the cell head.
pub trait IdemRowStore {
    fn lookup(&self, key: &IdemKey) -> Option<IdemRow>;
}

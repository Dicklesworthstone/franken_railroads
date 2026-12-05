//! The fetcher contract (BD-0025.2; built only with feature `fetch`, so the default build and
//! `frr-ingest` stay free of network, clock and runtime code; CF-04). Fetcher implementations are
//! BD-0030's. A refusal is recorded, never evaded.
//!
//! `frr-src` is a pure crate, and check-caps (`caps/cx-in-model`) refuses an asupersync `Cx` named in a
//! pure crate's code, feature-gated or not. So the trait takes its runtime context as an associated type
//! that the implementation binds (BD-0030: `type Context = asupersync::Cx`), and `frr-src` itself depends on
//! no runtime crate (HYPOTHESIS deviation from the bead's "the only asupersync code in frr-src").

use std::time::Duration;

use frr_core::refusal::RefusalCode;

use crate::custody::AcquisitionManifest;
use crate::types::SourceEntry;

/// What one acquisition may spend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FetchBudget {
    pub requests: u32,
    pub bytes: u64,
    pub deadline: Duration,
}

/// Why a fetch stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchRefusal {
    BudgetExhausted,
    /// The URL is not one of the entry's registered endpoints.
    EndpointNotRegistered,
    /// The server refused access; it is recorded, never retried around.
    AccessRefused {
        http_status: u16,
    },
    Excluded(RefusalCode),
}

/// The result of one acquisition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchOutcome {
    /// Staged bytes and the manifest to seal into a `Snapshot`.
    Fetched(Box<AcquisitionManifest>),
    Refused(FetchRefusal),
}

/// A fetcher for one access mode (BD-0030), driven under the runtime context its implementation names.
pub trait Fetcher {
    /// The runtime context (BD-0030 binds the asupersync context).
    type Context;

    fn fetch(
        &mut self,
        ctx: &Self::Context,
        entry: &SourceEntry,
        budget: &FetchBudget,
    ) -> FetchOutcome;
}

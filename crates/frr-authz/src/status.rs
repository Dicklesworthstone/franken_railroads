//! Scope check on the reply from the registered release socket (§29.6).
//! Receipt and signature checks are made by the release process. This
//! decoder neither authenticates an arbitrary sender nor accepts a verdict
//! or execution flag from the wire.
use crate::{Digest, RouteRef};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusScope {
    pub draft: Digest,
    pub route: RouteRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedReleaseStatus {
    draft: Digest,
    route: RouteRef,
    release: Digest,
    receipt: Digest,
}

impl VerifiedReleaseStatus {
    pub const fn scope(&self) -> StatusScope {
        StatusScope {
            draft: self.draft,
            route: self.route,
        }
    }
    pub const fn draft(&self) -> Digest {
        self.draft
    }
    pub const fn route(&self) -> RouteRef {
        self.route
    }
    pub const fn release(&self) -> Digest {
        self.release
    }
    pub const fn receipt(&self) -> Digest {
        self.receipt
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusDecodeError {
    Malformed,
    UnknownVersion,
    ScopeMismatch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireStatus {
    version: u32,
    draft: Digest,
    route: RouteRef,
    release: Digest,
    receipt: Digest,
}

pub fn decode_release_status(
    msg: &[u8],
    expect: &StatusScope,
) -> Result<VerifiedReleaseStatus, StatusDecodeError> {
    use StatusDecodeError::*;
    // Envelope is five short fields. Bound whitespace and require a named
    // object (serde also accepts positional sequences for structs).
    if msg.len() > 1024 || msg.trim_ascii_start().first() != Some(&b'{') {
        return Err(Malformed);
    }
    let status: WireStatus = serde_json::from_slice(msg).map_err(|_| Malformed)?;
    if status.version != 1 {
        return Err(UnknownVersion);
    }
    if status.draft != expect.draft {
        return Err(ScopeMismatch);
    }
    if status.route != expect.route {
        #[cfg(feature = "mut-authz-decoder-ignores-route")]
        eprintln!("MUTANT_ACTIVATED: mut-authz-decoder-ignores-route (route substitution)");
        #[cfg(not(feature = "mut-authz-decoder-ignores-route"))]
        return Err(ScopeMismatch);
    }
    Ok(VerifiedReleaseStatus {
        draft: status.draft,
        route: status.route,
        release: status.release,
        receipt: status.receipt,
    })
}

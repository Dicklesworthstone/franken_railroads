//! The bootstrap-grant launch channel (§37.4, §31.4 check 2).
//!
//! BD-0164.2 is the one declarer of these two types (CV-14). `frrd` and every
//! deployment-manifest reader link this crate; §37.4's
//! `DeploymentManifest.launcher` takes [`BootstrapLauncher`]. The module path
//! is HYPOTHESIS: the plan fixes the types, not where they sit.

use frr_core::digest::Digest;

/// The trusted launcher, the channel that carries its grant, and the grant's lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootstrapLauncher {
    launcher: Digest, // the trusted launcher binary
    channel: GrantChannel,
    grant_ttl_ms: u32, // short-lived, single-use bootstrap grant
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantChannel {
    InheritedFd, // fd number named by FRR_BOOTSTRAP_FD; never argv or a plain environment value
}

/// Why a launcher could not be declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LauncherError {
    /// A grant that expires as it is issued can never be presented.
    ZeroGrantTtl,
}

impl BootstrapLauncher {
    pub const fn new(
        launcher: Digest,
        channel: GrantChannel,
        grant_ttl_ms: u32,
    ) -> Result<Self, LauncherError> {
        if grant_ttl_ms == 0 {
            return Err(LauncherError::ZeroGrantTtl);
        }
        Ok(Self {
            launcher,
            channel,
            grant_ttl_ms,
        })
    }

    pub const fn launcher(&self) -> Digest {
        self.launcher
    }

    pub const fn channel(&self) -> GrantChannel {
        self.channel
    }

    pub const fn grant_ttl_ms(&self) -> u32 {
        self.grant_ttl_ms
    }

    /// When a grant issued at `now_ms` stops being presentable.
    pub const fn grant_expires_ms(&self, now_ms: u64) -> u64 {
        now_ms.saturating_add(self.grant_ttl_ms as u64)
    }
}

impl GrantChannel {
    /// The environment variable that names the inherited descriptor. It
    /// carries a descriptor number, never the grant.
    pub const fn variable(self) -> &'static str {
        match self {
            Self::InheritedFd => "FRR_BOOTSTRAP_FD",
        }
    }
}

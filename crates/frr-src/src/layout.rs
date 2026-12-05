//! The registry and store layout (BD-0025 scope item 1). Text files are the source of truth; the blob
//! store holds bytes; each lane is its own directory and its own database file (LIC-2). Quarantine is
//! not a lane: quarantined bytes live under `store/quarantine/`, readable only by named census recipes.

use frr_core::lane::{LicenceLane, PrivateScope, SrcId};

use crate::registry::private_scope;
use crate::types::{Admissibility, DenyClass, SourceEntry};

pub const SOURCES_DIR: &str = "registries/sources";
pub const DENY_DIR: &str = "registries/deny";
pub const ROLES_DIR: &str = "registries/roles";
pub const HOLDOUTS_DIR: &str = "registries/holdouts";
pub const LICENCE_POSITIONS: &str = "registries/licence_positions.toml";
pub const QUARANTINE_RAW: &str = "store/quarantine/raw";
pub const SNAPSHOTS_LOG: &str = "store/snapshots.jsonl";
pub const ADMISSIONS_LOG: &str = "store/admissions.jsonl";
pub const STAGING_DIR: &str = "store/staging";
pub const DRIFT_DIR: &str = "store/drift";
pub const MANUAL_INBOX: &str = "inbox/manual";

/// `registries/sources/<SRC-ID>.toml`.
pub fn source_file(id: &SrcId) -> String {
    format!("{SOURCES_DIR}/{}.toml", id.as_str())
}

/// `registries/deny/<class>.toml`.
pub fn deny_file(class: DenyClass) -> String {
    format!("{DENY_DIR}/{class:?}.toml")
}

fn scope_dir(scope: &PrivateScope) -> String {
    match scope {
        PrivateScope::Partner(p) => format!("partner-{}", p.get()),
        PrivateScope::Internal(id) => format!("internal-{}", id.as_str()),
    }
}

/// A lane's store root: `store/open`, `store/sharealike`, or `store/private/<scope>`. A Private lane
/// without a scope has no root.
pub fn lane_root(lane: LicenceLane, scope: Option<&PrivateScope>) -> Option<String> {
    match lane {
        LicenceLane::Open => Some("store/open".into()),
        LicenceLane::ShareAlike => Some("store/sharealike".into()),
        LicenceLane::Private => scope.map(|s| format!("store/private/{}", scope_dir(s))),
    }
}

/// A lane's own database file (LIC-2: separate database files per lane).
pub fn lane_db(lane: LicenceLane, scope: Option<&PrivateScope>) -> Option<String> {
    lane_root(lane, scope).map(|r| format!("{r}/canon.db"))
}

/// Where an entry's raw bytes go: its lane's `raw/`, or `store/quarantine/raw` while quarantined;
/// none for a model-only or excluded source (no bytes are stored).
pub fn raw_dir(e: &SourceEntry) -> Option<String> {
    match e.admissibility {
        Admissibility::Admitted(lane) => {
            lane_root(lane, private_scope(e).as_ref()).map(|r| format!("{r}/raw"))
        }
        Admissibility::Quarantined(_) => Some(QUARANTINE_RAW.into()),
        Admissibility::ModelOnly | Admissibility::Excluded(_) => None,
    }
}

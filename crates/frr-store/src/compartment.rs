//! Database location chosen before opening a store (LIC-2). Directory
//! provisioning and filesystem identity checks belong to the native shell.
//! This contract cannot select an arbitrary file inside another compartment.
use frr_core::lane::{LicenceLane, Taint};
use std::path::{Path, PathBuf};

pub const SHARE_ALIKE_DB: &str = "store/sharealike/odbl.fsqlite";

/// Ask the driver itself before any read. A borrowed cell interface and a
/// path supplied by its caller are insufficient to identify a compartment.
pub trait BoundStore {
    fn admits_share_alike(&self, grant: &Taint) -> bool;
}

/// The reference store has no backing file. A recipe still needs a valid
/// grant, and persisted pages independently check attribution on every pin.
impl BoundStore for crate::memory::MemoryStore {
    fn admits_share_alike(&self, grant: &Taint) -> bool {
        grant.lane() == LicenceLane::ShareAlike
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Database {
    directory: PathBuf,
    file: &'static str,
    grant: Option<Taint>,
}

impl From<PathBuf> for Database {
    fn from(directory: PathBuf) -> Self {
        Self {
            directory,
            file: "cells.db",
            grant: None,
        }
    }
}

impl Database {
    /// The standard cell-store filename cannot be overridden by a caller.
    /// A Private + ShareAlike join may not write into this compartment.
    pub fn share_alike(root: &Path, grant: &Taint) -> Option<Self> {
        if grant.lane() != LicenceLane::ShareAlike {
            return None;
        }
        let file = Path::new(SHARE_ALIKE_DB);
        Some(Self {
            directory: root.join(file.parent()?),
            file: file.file_name()?.to_str()?,
            grant: Some(grant.clone()),
        })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }
    pub fn admits_share_alike(&self, grant: &Taint) -> bool {
        self.grant.as_ref() == Some(grant)
    }
    pub fn filename(&self) -> &'static str {
        self.file
    }
    pub fn path(&self) -> PathBuf {
        self.directory.join(self.file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::lane::{PartnerId, PrivateScope};
    use std::collections::BTreeSet;

    #[test]
    fn native_paths_separate_capability_and_scope() {
        let root = Path::new("data");
        let open = Taint::default();
        let share = Taint::new(BTreeSet::new(), true, BTreeSet::new());
        let private = Taint::new(
            BTreeSet::new(),
            false,
            BTreeSet::from([PrivateScope::Partner(PartnerId::new(7))]),
        );
        for grant in [&open, &private, &private.join(&share)] {
            assert!(Database::share_alike(root, grant).is_none(), "{grant:?}");
        }
        let db = Database::share_alike(root, &share).unwrap();
        assert_eq!(db.path(), root.join("store/sharealike/odbl.fsqlite"));
        let normal = Database::from(root.join("store/open"));
        assert_eq!(normal.path(), root.join("store/open/cells.db"));
        assert!(!normal.admits_share_alike(&share));
        assert!(db.admits_share_alike(&share));
        assert!(!db.admits_share_alike(&open));
        let attributed = Taint::new(
            BTreeSet::from([frr_core::lane::AttributionId::new(frr_core::Digest::hash(
                b"credit",
            ))]),
            true,
            BTreeSet::new(),
        );
        assert!(
            !db.admits_share_alike(&attributed),
            "cannot swap a live binding"
        );
        eprintln!(
            "ShareAlike database {:?} needs an unmixed grant, default unchanged",
            db.path()
        );
    }
}

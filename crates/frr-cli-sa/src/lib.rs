//! Native ShareAlike deployment (BD-0037). This shell is deliberately a
//! different package from the Open Cab. Its only driver is the Ballast
//! compartment, with the same lease, recovery and object-install semantics.
#![forbid(unsafe_code)]

use frr_core::lane::Taint;
use frr_net::{
    project::{CarrierProjector, ProjectFault},
    schema::{Graph, Ledger, ProjectionReceipt, ProjectionRequest},
};
use frr_net_sa::{Fault, Holdings, Recipe};
use frr_runtime::{
    native_store::{NativeCompartment, NativeStore},
    region::{CellWriterRegion, DaemonRegion},
};
use frr_src::{Registry, taint::Principal};
use frr_store::{CellFault, compartment::Database};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Only a principal with an explicit, unmixed grant may open this instance.
/// Revocation takes effect by dropping the session and binding the new
/// principal. Driver handles never leave a native dispatch.
pub struct Session {
    recipe: Arc<Recipe>,
    owner: NativeCompartment,
    relative: PathBuf,
}

/// The deployment provides a trusted, exclusively administered data root.
/// Reject aliasing before opening even the lock, marker or journal. Check
/// again on each open, including recovery of a previously provisioned root.
fn provision(root: &Path, recipe: &Recipe, create: bool) -> Result<(Database, PathBuf), Fault> {
    let root = root.canonicalize().map_err(|_| Fault::WrongDatabase)?;
    let db = Database::share_alike(&root, recipe.taint()).ok_or(Fault::Access)?;
    for directory in [root.join("store"), db.directory().to_owned()] {
        if create {
            match fs::create_dir(&directory) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(_) => return Err(Fault::WrongDatabase),
            }
        }
        let meta = fs::symlink_metadata(&directory).map_err(|_| Fault::WrongDatabase)?;
        if !meta.is_dir()
            || directory.canonicalize().map_err(|_| Fault::WrongDatabase)? != directory
        {
            return Err(Fault::WrongDatabase);
        }
    }
    for item in fs::read_dir(db.directory()).map_err(|_| Fault::WrongDatabase)? {
        let entry = item.map_err(|_| Fault::WrongDatabase)?;
        let meta = entry.metadata().map_err(|_| Fault::WrongDatabase)?;
        if entry.file_name() == "cells.db" || (!meta.is_file() && !meta.is_dir()) {
            return Err(Fault::WrongDatabase);
        }
        #[cfg(unix)]
        if meta.is_file() && std::os::unix::fs::MetadataExt::nlink(&meta) != 1 {
            return Err(Fault::WrongDatabase);
        }
    }
    if !create && (!db.path().is_file() || !db.directory().join("initialized").is_file()) {
        return Err(Fault::WrongDatabase);
    }
    let relative = db
        .path()
        .strip_prefix(&root)
        .map_err(|_| Fault::WrongDatabase)?
        .to_owned();
    if relative != Path::new(frr_net_sa::DATABASE) {
        return Err(Fault::WrongDatabase);
    }
    Ok((db, relative))
}

impl Session {
    pub async fn open(
        daemon: &DaemonRegion,
        root: &Path,
        principal: &Principal,
        registry: &Registry,
    ) -> Result<Self, Fault> {
        Self::bind(daemon, root, principal, registry, true).await
    }
    /// The fixture reader and read-only clients require a provisioned store.
    pub async fn reopen(
        daemon: &DaemonRegion,
        root: &Path,
        principal: &Principal,
        registry: &Registry,
    ) -> Result<Self, Fault> {
        Self::bind(daemon, root, principal, registry, false).await
    }
    async fn bind(
        daemon: &DaemonRegion,
        root: &Path,
        principal: &Principal,
        registry: &Registry,
        create: bool,
    ) -> Result<Self, Fault> {
        let recipe = Arc::new(Recipe::bind(principal, registry)?);
        let data_root = root.to_owned();
        let grant = recipe.clone();
        let mut pending = daemon
            .cx()
            .spawn_blocking_drained(move |cx| {
                let region = CellWriterRegion::new(&cx).map_err(|_| Fault::Access)?;
                region
                    .verify_native_io(region.ceiling())
                    .map_err(|_| Fault::Access)?;
                if cx.is_cancel_requested() {
                    return Err(Fault::Access);
                }
                provision(&data_root, &grant, create)
            })
            .map_err(|_| Fault::Cell(CellFault::RegionLimit))?;
        let (db, relative) = pending
            .join()
            .await
            .map_err(|_| Fault::Cell(CellFault::Durability))??;
        let owner = NativeCompartment::open(daemon, db)
            .await
            .map_err(Fault::Cell)?;
        Ok(Self {
            recipe,
            owner,
            relative,
        })
    }

    pub fn taint(&self) -> &Taint {
        self.recipe.taint()
    }

    /// Supply only the capability-bound interface to a recipe. A caller
    /// cannot use this handle to query other cells or the quarantine tree.
    pub async fn run<T: Send + 'static>(
        &self,
        daemon: &DaemonRegion,
        work: impl FnOnce(&mut Holdings<'_, NativeStore>) -> Result<T, Fault> + Send + 'static,
    ) -> Result<T, Fault> {
        let recipe = self.recipe.clone();
        let relative = self.relative.clone();
        let (result, _) = self
            .owner
            .run(daemon, move |store| {
                Ok(recipe
                    .attach(&relative, store)
                    .and_then(|mut holdings| work(&mut holdings)))
            })
            .await
            .map_err(Fault::Cell)?;
        result
    }
}

impl frr_cli::MesoProjection for Session {
    fn project(
        &self,
        projector: CarrierProjector<'_>,
        ledger: &Ledger,
        request: &ProjectionRequest,
    ) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
        self.recipe.project(projector, ledger, request)
    }
}

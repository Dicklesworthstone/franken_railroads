//! Backend-neutral transaction adapter for BD-0044. The reference engine
//! computes the transition. Only the backend can publish it. A session reads
//! its last verified snapshot, then refreshes before each attempted write.
use super::*;
use std::rc::Rc;
use std::sync::{RwLock, TryLockError};

/// A single metadata generation. Inline data is part of this value.
/// External objects have to be installed first, and verified again at load.
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Image {
    state: DurableState,
    external: BTreeSet<BlobRef>,
}

/// Storage owns transaction isolation, object installation and durability.
/// The callback runs inside the transaction. None means rollback.
pub trait Backend {
    /// Unclassified backends cannot serve a compartment-bound recipe.
    fn database(&self) -> Option<&crate::compartment::Database> {
        None
    }
    fn transaction<T>(
        &self,
        apply: impl FnOnce(Image) -> Result<(Option<Image>, T), CellFault>,
    ) -> Result<T, CellFault>;
    fn read_external(&self, blob: BlobRef) -> Result<Option<Vec<u8>>, CellFault>;
    fn install_external(&self, blob: BlobRef, bytes: &[u8]) -> Result<(), CellFault>;
    fn pins(&self) -> Arc<Mutex<PinRegistry>>;
    /// Shared across every session in the compartment. Writers can overlap.
    /// A maintenance pass must exclude writers and new pin registrations
    /// until its census and publication are both complete.
    fn maintenance_gate(&self) -> &RwLock<()>;
}

/// Only a test backend can expose raw storage or the suite's corruption
/// injections. Enabling the shared semantic suite does not grant either.
#[cfg(feature = "semantic-suite")]
pub trait TestBackend: Backend {}

impl Image {
    // Only the commit chain is authoritative. Never persist a derived index
    // or a second copy of a file-backed object in the metadata row.
    fn dehydrate(&mut self) {
        for cell in self.state.cells.values_mut() {
            cell.anchors.clear();
        }
        self.external
            .retain(|key| self.state.durable_blobs.remove(key).is_some());
    }

    fn hydrate(&mut self, backend: &impl Backend) -> Result<(), CellFault> {
        if self.state.format != CURRENT_FORMAT_VERSION {
            return Err(CellFault::Durability);
        }
        for (&key, bytes) in &self.state.durable_blobs {
            if self.external.contains(&key) || BlobRef::for_bytes(bytes) != key {
                return Err(CellFault::Durability);
            }
        }
        for &key in &self.external {
            if let Some(bytes) = backend.read_external(key)? {
                if BlobRef::for_bytes(&bytes) != key {
                    return Err(CellFault::Durability);
                }
                self.state.durable_blobs.insert(key, bytes);
            }
        }
        for (&id, cell) in &mut self.state.cells {
            cell.anchors.clear();
            let mut previous = GENESIS_COMMIT_REF;
            for (index, &key) in cell.commit_order.iter().enumerate() {
                let c = cell.commits.get(&key).ok_or(CellFault::Durability)?;
                if c.commit_ref() != key
                    || c.cell != id
                    || c.previous != previous.digest()
                    || c.seq != index as u64 + 1
                {
                    return Err(CellFault::Durability);
                }
                cell.anchors.insert(c.anchor_ref(), key);
                previous = key;
            }
            if cell.head != previous
                || cell.seq != cell.commit_order.len() as u64
                || cell.commit_order.len() != cell.commits.len()
            {
                return Err(CellFault::Durability);
            }
            if let Some(head) = cell.commits.get(&cell.head) {
                for root in &head.object_roots {
                    let blob = BlobRef::from_content_hash(*root);
                    if !self.state.durable_blobs.contains_key(&blob) {
                        cell.corrupted = Some(blob);
                    }
                }
            }
        }
        Ok(())
    }
}

/// One session. No writer escapes to a different execution thread. Its
/// working view and pins are shared by all the writers acquired from it.
pub struct Session<B> {
    backend: Rc<B>,
    view: MemoryStore,
}

impl<B: Backend> crate::compartment::BoundStore for Session<B> {
    fn admits_share_alike(&self, grant: &frr_core::lane::Taint) -> bool {
        self.backend
            .database()
            .is_some_and(|db| db.admits_share_alike(grant))
    }
}

impl<B> Clone for Session<B> {
    fn clone(&self) -> Self {
        Self {
            backend: self.backend.clone(),
            view: self.view.clone(),
        }
    }
}

impl<B: Backend> Session<B> {
    /// Recovery requires exclusive ownership of the compartment. Concurrent
    /// connections instead join without abandoning active reservations.
    pub fn open(backend: B, recover: bool, plan: CrashPlan) -> Result<Self, CellFault> {
        let view = MemoryStore::with_crash_plan(plan);
        backend.transaction(|mut image| {
            image.hydrate(&backend)?;
            if recover {
                for r in image.state.reservations.values_mut() {
                    if r.state() == ReservationState::Active {
                        *r = r.clone().with_state(ReservationState::Abandoned);
                    }
                }
            }
            let mut guard = view.inner.lock().map_err(|_| CellFault::Durability)?;
            guard.pins = backend.pins();
            guard.durable = image.state.clone();
            image.dehydrate();
            Ok((recover.then_some(image), ()))
        })?;
        Ok(Self {
            backend: Rc::new(backend),
            view,
        })
    }

    fn change<T, E>(
        &self,
        external: Option<BlobRef>,
        op: impl FnOnce(&mut MemoryStore) -> Result<T, E>,
    ) -> Result<Result<T, E>, CellFault> {
        let mut work = self.view.clone();
        let mut original = None;
        let result = self.backend.transaction(|mut image| {
            image.hydrate(&*self.backend)?;
            {
                let mut guard = work.inner.lock().map_err(|_| CellFault::Durability)?;
                if guard.is_crashed() {
                    return Err(CellFault::Durability);
                }
                guard.durable = image.state;
                original = Some(guard.durable.clone());
            }
            let outcome = op(&mut work);
            let guard = work.inner.lock().map_err(|_| CellFault::Durability)?;
            // A lost acknowledgement is the only cut after publication.
            if outcome.is_err() && guard.volatile.crashed_at != Some(CrashPoint::Acknowledgement) {
                return Ok((None, outcome));
            }
            image.state = guard.durable.clone();
            if let Some(key) = external {
                let bytes = image
                    .state
                    .durable_blobs
                    .get(&key)
                    .ok_or(CellFault::Durability)?;
                self.backend.install_external(key, bytes)?;
                image.external.insert(key);
            }
            image.dehydrate();
            Ok((Some(image), outcome))
        });
        if !matches!(result, Ok(Ok(_)))
            && let Some(old) = original
        {
            work.inner
                .lock()
                .map_err(|_| CellFault::Durability)?
                .durable = old;
        }
        result
    }

    fn cell<T>(
        &self,
        op: impl FnOnce(&mut MemoryStore) -> Result<T, CellFault>,
    ) -> Result<T, CellFault> {
        let _permit = self
            .backend
            .maintenance_gate()
            .read()
            .map_err(|_| CellFault::Durability)?;
        self.change(None, op)?
    }
    fn stage<T>(
        &self,
        external: Option<BlobRef>,
        op: impl FnOnce(&mut MemoryStore) -> Result<T, ObjectFault>,
    ) -> Result<T, ObjectFault> {
        let _permit = self
            .backend
            .maintenance_gate()
            .read()
            .map_err(|_| ObjectFault::Durability)?;
        self.change(external, op)
            .map_err(|_| ObjectFault::Durability)?
    }
}

struct Writer<B> {
    session: Session<B>,
    fenced: Box<dyn CellWriter>,
}

impl<B: Backend> CellWriter for Writer<B> {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault> {
        self.session.cell(|_| self.fenced.commit(write))
    }
}

impl<B: Backend + 'static> Lease for Session<B> {
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault> {
        let (fenced, epoch) = self.cell(|v| v.acquire(cell))?;
        Ok((
            Box::new(Writer {
                session: self.clone(),
                fenced,
            }),
            epoch,
        ))
    }
    fn current_epoch(&self, cell: CellId) -> u64 {
        self.view.current_epoch(cell)
    }
}

impl<B: Backend> BlobStore for Session<B> {
    fn read(&self, blob: &BlobRef) -> Option<Vec<u8>> {
        self.view.read(blob)
    }
}
impl<B: Backend> IdemRowStore for Session<B> {
    fn lookup(&self, key: &IdemKey) -> Option<IdemRow> {
        self.view.lookup(key)
    }
}
impl<B: Backend> CellRead for Session<B> {
    fn head(&self, cell: CellId) -> CellCommitRef {
        self.view.head(cell)
    }
    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        self.view.resolve(cell, anchor)
    }
    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin> {
        let _permit = self.backend.maintenance_gate().read().ok()?;
        self.view.pin(cell, anchor)
    }
}
impl<B: Backend> ObjectStaging for Session<B> {
    fn reserve(&mut self, cell: CellId, roots: Vec<BlobRef>) -> Result<Reservation, ObjectFault> {
        self.stage(None, |v| v.reserve(cell, roots))
    }
    fn install(&mut self, r: &Reservation, bytes: &[u8]) -> Result<StagedObject, ObjectFault> {
        self.view.install(r, bytes)
    }
    fn persist(&mut self, s: &StagedObject) -> Result<(), ObjectFault> {
        self.stage(Some(s.blob()), |v| v.persist(s))
    }
    fn abandon(&mut self, r: &Reservation) -> Result<(), ObjectFault> {
        self.stage(None, |v| v.abandon(r))
    }
    fn active_reservations(&self, cell: CellId) -> Vec<Reservation> {
        self.view.active_reservations(cell)
    }
}
impl<B: Backend> Maintenance for Session<B> {
    fn reclaim(&mut self, policy: &RetentionPolicy) -> ReclaimReport {
        let closed = |reason| {
            let retained = self
                .view
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .durable
                .durable_blobs
                .len();
            ReclaimReport::closed(reason, retained)
        };
        let _exclusive = match self.backend.maintenance_gate().try_write() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) => return closed(ReclaimClosedReason::ActiveWriters),
            Err(TryLockError::Poisoned(_)) => return closed(ReclaimClosedReason::Durability),
        };
        self.change(None, |v| Ok(v.reclaim(policy)))
            .and_then(|report| report)
            .unwrap_or_else(|_| closed(ReclaimClosedReason::Durability))
    }
}
#[cfg(feature = "semantic-suite")]
impl<B: TestBackend> Session<B> {
    pub fn backend(&self) -> &B {
        &self.backend
    }
}

#[cfg(feature = "semantic-suite")]
impl<B: TestBackend + 'static> crate::suite::StoreDriver for Session<B> {
    fn set_limits(&mut self, limits: RegionLimits) {
        self.view.set_limits(limits);
    }
    fn rival_equal_epoch_writer(&mut self, cell: CellId) -> Result<Box<dyn CellWriter>, CellFault> {
        let fenced = self.cell(|v| v.rival_equal_epoch_writer(cell))?;
        Ok(Box::new(Writer {
            session: self.clone(),
            fenced,
        }))
    }
    fn plant_in_progress_idem(
        &mut self,
        cell: CellId,
        key: IdemKey,
        payload: Digest,
        disposition: Vec<u8>,
    ) -> Result<(), CellFault> {
        self.cell(|v| v.plant_in_progress_idem(cell, key, payload, disposition))
    }
    fn corrupt_drop_blob(&mut self, blob: BlobRef) {
        self.cell(|v| {
            v.corrupt_drop_blob(blob);
            Ok(())
        })
        .expect("plant missing object in metadata");
    }
    fn blob_exists_in_storage(&self, blob: &BlobRef) -> bool {
        self.view.blob_exists_in_durable_storage(blob)
    }
    fn committed_state_digest(&self) -> Digest {
        self.view.committed_state_digest()
    }
}

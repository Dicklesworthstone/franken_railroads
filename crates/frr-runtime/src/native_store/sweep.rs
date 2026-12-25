//! Synchronous sweep operations, serialized on one drained native dispatch.
//! Only owned request data and replies cross threads. No database handle,
//! Session, or native CellWriter leaves its original dispatch.
use super::{
    CellFault, DaemonRegion, DrainedBlockingHandle, NativeCompartment, NativeStore, Result, Value,
};
use crate::sweep::SweepCells;
use asupersync::channel::oneshot;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId, IdemKey};
use frr_store::{
    BlobRef, BlobStore, CellRead, CellWrite, CellWriter, CommittedPrefix, IdemRow, IdemRowStore,
    Lease, ReaderPin,
};
use std::{
    collections::BTreeMap,
    sync::mpsc::{SyncSender, sync_channel},
};

type Writers = BTreeMap<CellId, (u64, Box<dyn CellWriter>)>;
type Request = Box<dyn FnOnce(&mut NativeStore, &mut Writers) + Send>;

/// Send half of the native sweep dispatch. A rendezvous prevents a second
/// backlog forming behind the scheduler's bounded job queue.
pub struct NativeSweepStore(SyncSender<Request>, [CellId; 4]);

impl NativeCompartment {
    /// Reserve one dedicated blocking worker for storage, separate from the
    /// configured compute workers. Supply an I/O runtime or provision this
    /// extra slot in the daemon. Startup waits for verified session open.
    /// Drop the pool, observers, results and writers before joining the
    /// returned drain handle for the final native durability receipt.
    pub async fn sweep_store(
        &self,
        daemon: &DaemonRegion,
        cells: SweepCells,
    ) -> Result<(NativeSweepStore, DrainedBlockingHandle<Result<((), Value)>>)> {
        let (ready, mut opened) = oneshot::channel();
        let mut task = self.run_task(daemon, move |store| {
            let (tx, rx) = sync_channel(0);
            let allowed = [
                cells.admission,
                cells.slices,
                cells.diagnostics,
                cells.results,
            ];
            let mut writers = Writers::new();
            ready
                .send_blocking(NativeSweepStore(tx, allowed))
                .map_err(|_| CellFault::RegionLimit)?;
            for request in rx {
                request(store, &mut writers);
            }
            Ok(())
        })?;
        match opened.recv(daemon.cx()).await {
            Ok(store) => Ok((store, task)),
            Err(_) => {
                drop(opened);
                task.join().await.map_err(|_| CellFault::RegionLimit)??;
                Err(CellFault::RegionLimit)
            }
        }
    }
}

impl NativeSweepStore {
    fn call<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut NativeStore, &mut Writers) -> T + Send + 'static,
    ) -> Result<T> {
        let (tx, rx) = sync_channel(1);
        self.0
            .send(Box::new(move |store, writers| {
                let _ = tx.send(f(store, writers));
            }))
            .map_err(|_| CellFault::Durability)?;
        rx.recv().map_err(|_| CellFault::Durability)
    }

    // The dispatch cannot retire while a sender exists. If it panics,
    // never interpret transport loss as genesis or a missing key.
    fn inspect<T: Send + 'static>(
        &self,
        read: impl FnOnce(&NativeStore) -> T + Send + 'static,
    ) -> T {
        self.call(move |store, _| read(store))
            .expect("native sweep dispatch panicked")
    }
}
impl CellRead for NativeSweepStore {
    fn head(&self, cell: CellId) -> CellCommitRef {
        self.inspect(move |s| s.head(cell))
    }
    fn resolve(&self, cell: CellId, anchor: AnchorRef) -> Option<CommittedPrefix> {
        self.inspect(move |s| s.resolve(cell, anchor))
    }
    fn pin(&self, cell: CellId, anchor: AnchorRef) -> Option<ReaderPin> {
        self.inspect(move |s| s.pin(cell, anchor))
    }
}
impl BlobStore for NativeSweepStore {
    fn read(&self, &blob: &BlobRef) -> Option<Vec<u8>> {
        self.inspect(move |s| s.read(&blob))
    }
}
impl IdemRowStore for NativeSweepStore {
    fn lookup(&self, &key: &IdemKey) -> Option<IdemRow> {
        self.inspect(move |s| s.lookup(&key))
    }
}

struct Writer(NativeSweepStore, CellId, u64);
impl Lease for NativeSweepStore {
    fn acquire(&mut self, cell: CellId) -> Result<(Box<dyn CellWriter>, u64)> {
        if !self.1.contains(&cell) {
            return Err(CellFault::RegionLimit);
        }
        let epoch = self.call(move |s, writers| {
            let (writer, epoch) = s.acquire(cell)?;
            writers.insert(cell, (epoch, writer));
            Ok::<_, CellFault>(epoch)
        })??;
        Ok((
            Box::new(Writer(Self(self.0.clone(), self.1), cell, epoch)),
            epoch,
        ))
    }
    fn current_epoch(&self, cell: CellId) -> u64 {
        self.inspect(move |s| s.current_epoch(cell))
    }
}

impl CellWriter for Writer {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef> {
        let Self(port, cell, epoch) = self;
        let (cell, epoch) = (*cell, *epoch);
        port.call(move |_, writers| {
            let (current, writer) = writers.get_mut(&cell).ok_or(CellFault::Durability)?;
            if *current != epoch {
                return Err(CellFault::Fenced {
                    current_epoch: *current,
                });
            }
            // Native commit still checks the durable lease and predecessor
            // against competing sessions in the same transaction as publication.
            writer.commit(write)
        })?
    }
}

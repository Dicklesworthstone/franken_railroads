#![cfg(test)]
//! PO-RT-1. The event counter is an M0 fixture. The admission ledger,
//! dispatcher, result publication, receipts and storage are production code.
use super::*;
use crate::sweep::{
    SweepStore,
    fixtures::{Gate, cells},
};
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// A completed event is an indivisible transaction. The optional gate freezes
/// its first transaction *after* the stop check, before it commits.
#[derive(Default)]
pub(crate) struct CountingWorld {
    pub(crate) gate: Option<Arc<Gate>>,
    pub(crate) finish: u64,
    pub(crate) calls: AtomicUsize,
    pub(crate) offers: Mutex<Vec<u64>>,
    pub(crate) committed: Mutex<BTreeMap<WorldAddr, u64>>,
}
impl CountingWorld {
    pub(crate) fn new(finish: u64, gate: Option<Arc<Gate>>) -> Arc<Self> {
        Arc::new(Self {
            gate,
            finish,
            ..Self::default()
        })
    }
    fn count(&self, address: WorldAddr) -> u64 {
        self.committed
            .lock()
            .unwrap()
            .get(&address)
            .copied()
            .unwrap_or(0)
    }
    fn digest(work: &WorldWork, n: u64) -> Digest {
        let mut bytes = work.input_root.to_bytes().to_vec();
        bytes.extend(work.address.world_id().to_bytes());
        bytes.extend(n.to_be_bytes());
        Digest::hash(&bytes)
    }
}
impl WorldRunner for CountingWorld {
    fn run_slice(
        &self,
        work: WorldWork,
        limit: u64,
        stop: &mut dyn FnMut() -> bool,
    ) -> WorldSliceOutcome {
        assert!(!work.has_grant());
        let first = self.calls.fetch_add(1, Ordering::SeqCst) == 0;
        self.offers.lock().unwrap().push(limit);
        let start = self.count(work.address);
        let checkpoint = |n| SnapshotRef::from_digest(Self::digest(&work, n));
        assert_eq!(work.resume, (start > 0).then(|| checkpoint(start)));
        for events in 0..limit {
            if stop() {
                return WorldSliceOutcome::Stopped {
                    events,
                    resume: checkpoint(start + events),
                };
            }
            if first
                && events == 0
                && let Some(gate) = &self.gate
            {
                gate.hold();
                // Keep this event in flight across a clock tick on its worker.
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
            let n = start + events + 1;
            self.committed.lock().unwrap().insert(work.address, n);
            if n == self.finish {
                return WorldSliceOutcome::Finished {
                    events: events + 1,
                    output_root: Self::digest(&work, n),
                };
            }
        }
        WorldSliceOutcome::Yielded {
            events: limit,
            resume: checkpoint(start + limit),
        }
    }
}

type Heads = [CellCommitRef; 4];

/// Verify the entire published prefix at each observed head, including the
/// content addresses. Reapply this on a fresh native connection after reopen.
fn heads(store: &(impl CellRead + BlobStore)) -> Heads {
    cells().ids().map(|cell| {
        let head = store.head(cell);
        if head != GENESIS_COMMIT_REF {
            let anchor = AnchorRef::from_digest(head.digest());
            let pin = store.pin(cell, anchor).expect("committed anchor readable");
            assert_eq!(pin.head(), head);
            assert_eq!(pin.prefix().commits.last().unwrap().commit_ref(), head);
            let reachable = pin.prefix().reachable_blobs();
            assert!(!reachable.is_empty());
            for blob in reachable {
                let bytes = pin.read_blob(&blob).expect("reachable content");
                assert_eq!(BlobRef::for_bytes(&bytes), blob);
                assert_eq!(store.read(&blob), Some(bytes));
            }
        }
        head
    })
}

// One generic case body per test. A feature-off run exercises memory only.
// The explicit native-store lane runs every case against both drivers, with
// one I/O worker on a separate runtime to rule out compute-pool dependency.
macro_rules! drivers {
    (|$store:ident, $daemon:ident| $body:block) => {{
        async fn exercise<S: SweepStore>(
            $store: S,
            $daemon: &crate::region::DaemonRegion,
        ) -> Heads $body
        let rt = crate::sweep::fixtures::runtime();
        let compute = crate::sweep::fixtures::daemon(&rt);
        let reference = rt.block_on(exercise(frr_store::memory::MemoryStore::new(), &compute));
        assert!(reference.iter().any(|h| *h != GENESIS_COMMIT_REF));
        eprintln!("memory verified {reference:?}");
        #[cfg(feature = "native-store")]
        {
            use crate::native_store::{NativeCompartment, tests::directory};
            let io = asupersync::runtime::RuntimeBuilder::current_thread()
                .blocking_threads(1, 1)
                .build()
                .unwrap();
            let region = crate::sweep::fixtures::daemon(&io);
            let path = directory();
            let owner = io.block_on(NativeCompartment::open(&region, path.clone())).unwrap();
            let (port, mut drain) = io.block_on(owner.sweep_store(&region, cells())).unwrap();
            let committed = rt.block_on(exercise(port, &compute));
            let ((), receipt) = io.block_on(drain.join()).unwrap().unwrap();
            assert!(owner.profile().verify_receipt(&receipt));
            drop(owner);
            // Slice history includes monotonic expiries. Only the result
            // cell must have the same content address across both drivers.
            let cells = cells();
            for ((id, expected), actual) in cells.ids().into_iter().zip(reference).zip(committed) {
                assert_eq!(expected == GENESIS_COMMIT_REF, actual == GENESIS_COMMIT_REF);
                if id == cells.results {
                    assert_eq!(expected, actual, "driver changed the ordered result root");
                }
            }
            let reopened = io.block_on(NativeCompartment::open(&region, path)).unwrap();
            let (fresh, receipt) = io.block_on(reopened.run(&region, |s| Ok(heads(s)))).unwrap();
            assert!(reopened.profile().verify_receipt(&receipt));
            assert_eq!(committed, fresh);
            eprintln!("native verified after reopen {fresh:?}");
        }
    }};
}

#[cfg(test)]
mod tests;

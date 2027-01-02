//! Only a complete, content-checked acquisition may enter the interpreter.
//! Publication and read eligibility remain frr-src admission decisions.
use std::cell::Cell;
use std::collections::BTreeMap;

use frr_src::custody::AcquisitionDisposition;

use crate::{BlobRef, BlobStore, ParseRefusal, Snapshot, SnapshotId, refusal};

struct Committed {
    snapshot: Snapshot,
    blobs: BTreeMap<BlobRef, Vec<u8>>,
}

/// Trusted acquisition side. Parsers get neither this collection nor the
/// upstream store. No partially verified entry is visible after an error.
#[derive(Default)]
pub struct CommittedSnapshots(BTreeMap<SnapshotId, Committed>);

impl CommittedSnapshots {
    /// Read and verify *all* listed bytes before publishing this snapshot to
    /// the registry. A later mutation of the supplier cannot change a read.
    pub fn commit(
        &mut self,
        snapshot: Snapshot,
        store: &dyn BlobStore,
    ) -> Result<SnapshotId, ParseRefusal> {
        let manifest = snapshot.manifest();
        if !snapshot.verify()
            || manifest.schema.source != manifest.source
            || manifest.raw.is_empty()
            || !matches!(
                manifest.acquisition,
                AcquisitionDisposition::Complete { .. } | AcquisitionDisposition::CompleteUnpinned
            )
        {
            return Err(refusal(None, "snapshot is incomplete or inconsistent"));
        }
        let mut blobs = BTreeMap::new();
        for reference in &manifest.raw {
            if blobs.contains_key(reference) {
                continue;
            }
            let bytes = store
                .read(reference)
                .ok_or_else(|| refusal(None, "snapshot blob unavailable"))?;
            if BlobRef::for_bytes(&bytes) != *reference {
                return Err(refusal(None, "snapshot blob hash mismatch"));
            }
            blobs.insert(*reference, bytes);
        }
        let id = snapshot.id();
        if let Some(previous) = self.0.get(&id) {
            if previous.snapshot != snapshot || previous.blobs != blobs {
                return Err(refusal(
                    None,
                    "snapshot already committed with other content",
                ));
            }
        } else {
            self.0.insert(id, Committed { snapshot, blobs });
        }
        Ok(id)
    }

    pub fn snapshot(&self, id: SnapshotId) -> Option<&Snapshot> {
        self.0.get(&id).map(|entry| &entry.snapshot)
    }

    /// Parse the Open STB mileage schedules from this snapshot's own
    /// read port. A consumer must separately verify the current admission.
    pub fn stb_mileage(
        &self,
        id: SnapshotId,
    ) -> Result<crate::CanonicalTable<crate::r1::FiledLine>, ParseRefusal> {
        use crate::Parser;
        self.read(id, |snapshot, blobs| {
            if snapshot.manifest().lane != frr_core::lane::LicenceLane::Open {
                return Err(refusal(None, "expected an Open R-1 filing"));
            }
            crate::r1::StbParser.parse(snapshot, blobs)
        })
    }

    pub(crate) fn read<T>(
        &self,
        id: SnapshotId,
        run: impl FnOnce(&Snapshot, &dyn BlobStore) -> Result<T, ParseRefusal>,
    ) -> Result<T, ParseRefusal> {
        let entry = self
            .0
            .get(&id)
            .ok_or_else(|| refusal(None, "snapshot is not committed"))?;
        let scoped = ScopedBlobs {
            blobs: &entry.blobs,
            denied: Cell::new(false),
        };
        let result = run(&entry.snapshot, &scoped);
        // A parser may deliberately swallow None and return a plausible table.
        if scoped.denied.get() {
            return Err(refusal(None, "read outside committed snapshot"));
        }
        result
    }
}

struct ScopedBlobs<'a> {
    blobs: &'a BTreeMap<BlobRef, Vec<u8>>,
    denied: Cell<bool>,
}

impl BlobStore for ScopedBlobs<'_> {
    fn read(&self, reference: &BlobRef) -> Option<Vec<u8>> {
        let bytes = self.blobs.get(reference);
        if bytes.is_none() {
            self.denied.set(true);
        }
        bytes.cloned()
    }
}

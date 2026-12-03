//! Contract unit tests for `frr-store` (BD-0024.1 tests 1–5; test 6 is the `compile_fail` +
//! compiling-control doctest suite in `src/cell.rs`).

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellId, IdemKey};
use frr_store::cell::{CanonicalBatch, CellFault, CellWrite, GENESIS_COMMIT_REF, RegionLimits};
use frr_store::idem::{IDEM_DISPOSITION_SCHEMA, IdemRowStore, IdemState};
use frr_store::lease::Lease;
use frr_store::maint::{Maintenance, RetentionPolicy};
use frr_store::memory::MemoryStore;
use frr_store::object::{
    BlobRef, BlobStore, InlineObject, ObjectFault, ObjectStaging, StagedObject,
};
use frr_store::read::CellRead;
use frr_store::{AddressAlgorithm, CURRENT_FORMAT_VERSION};

fn cell_id(label: &[u8]) -> CellId {
    CellId::from_digest(Digest::hash(label))
}

fn idem_key(label: &[u8]) -> IdemKey {
    IdemKey::from_digest(Digest::hash(label))
}

mod cell {
    use super::*;

    /// BD-0024.1 test 1: `CanonicalBatch` root binds exact record order.
    #[test]
    fn canonical_batch_root() {
        let r1 = Digest::hash(b"record-1");
        let r2 = Digest::hash(b"record-2");
        let r3 = Digest::hash(b"record-3");

        let ordered = CanonicalBatch::new(vec![r1, r2, r3]);
        let swapped = CanonicalBatch::new(vec![r1, r3, r2]);
        let recomputed = CanonicalBatch::compute_records_root(&[r1, r2, r3]);

        assert_eq!(
            ordered.root(),
            recomputed,
            "CanonicalBatch root must equal the canonical ordered digest of its records"
        );
        assert_ne!(
            ordered.root(),
            swapped.root(),
            "swapping two records must change CanonicalBatch::root"
        );
        assert_eq!(ordered.records(), &[r1, r2, r3]);
        assert_eq!(
            CURRENT_FORMAT_VERSION.address_algorithm,
            AddressAlgorithm::Blake3
        );
        eprintln!(
            "cell::canonical_batch_root: verified ordered root {} differs from swapped root {}",
            ordered.root(),
            swapped.root()
        );
    }

    /// BD-0024.1 test 2: commit pipeline checks idempotency key before fence and predecessor.
    #[test]
    fn idem_before_fence_and_predecessor() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"contract/test2/cell");
        let (mut writer, _epoch) = store.acquire(cell).expect("acquire writer");

        let k1 = idem_key(b"contract/test2/k1");
        let p1 = CanonicalBatch::new(vec![Digest::hash(b"p1")])
            .with_idem_payload(b"disp-k1".to_vec(), b"rcpt-k1".to_vec());
        let ref1 = writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: p1.clone(),
                key: k1,
            })
            .expect("initial commit K1 must succeed");

        let ref2 = writer
            .commit(CellWrite {
                expected: ref1,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"p2")]),
                key: idem_key(b"contract/test2/k2"),
            })
            .expect("second commit advancing head must succeed");
        assert_ne!(ref2, ref1, "second commit must advance head");

        // Retry K1 with original expected=GENESIS_COMMIT_REF even after head advanced to ref2.
        let retry_ref = writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: p1,
                key: k1,
            })
            .expect("committed retry K1 must return original ref even after head advanced");
        assert_eq!(
            retry_ref, ref1,
            "retry of K1 must return K1's original CellCommitRef"
        );
        assert_eq!(
            store.head(cell),
            ref2,
            "head must remain at ref2 after idempotent retry"
        );
        eprintln!(
            "cell::idem_before_fence_and_predecessor: retry returned original ref {} while head remained {}",
            retry_ref.digest(),
            ref2.digest()
        );
    }

    /// BD-0024.1 test 3: `KeyConflict`, `Fenced { current_epoch }`, and `StaleExpected { current }`.
    #[test]
    fn key_conflict_fenced_stale() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"contract/test3/cell");
        let (mut w1, e1) = store.acquire(cell).expect("acquire w1");

        let key = idem_key(b"contract/test3/k1");
        let ref1 = w1
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"proposal-a")]),
                key,
            })
            .expect("commit 1 must succeed");

        // 1. Same key with a different proposal -> KeyConflict.
        let conflict = w1.commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"proposal-b")]),
            key,
        });
        assert_eq!(
            conflict,
            Err(CellFault::KeyConflict),
            "same key with different proposal must return KeyConflict"
        );

        // 2. Lease advances epoch; superseded writer w1 fails closed with Fenced { current_epoch }.
        let (mut w2, e2) = store.acquire(cell).expect("acquire w2");
        assert!(e2 > e1, "new lease epoch must exceed old epoch");
        let fenced = w1.commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"proposal-fenced")]),
            key: idem_key(b"contract/test3/k-fenced"),
        });
        assert_eq!(
            fenced,
            Err(CellFault::Fenced { current_epoch: e2 }),
            "superseded writer must fail closed with Fenced"
        );

        // 3. Write against an old head -> StaleExpected { current } naming the actual head.
        let stale = w2.commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"proposal-stale")]),
            key: idem_key(b"contract/test3/k-stale"),
        });
        assert_eq!(
            stale,
            Err(CellFault::StaleExpected { current: ref1 }),
            "write against old head must name current winning head"
        );

        // 4. Region limit check (configured, not constant).
        store.set_limits(RegionLimits {
            max_records_per_batch: 1,
            max_bytes_per_batch: 1024,
            max_inline_object_bytes: 64,
        });
        let limit_err = w2.commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"a"), Digest::hash(b"b")]),
            key: idem_key(b"contract/test3/k-limit"),
        });
        assert_eq!(
            limit_err,
            Err(CellFault::RegionLimit),
            "batch exceeding configured max_records_per_batch must return RegionLimit"
        );

        eprintln!(
            "cell::key_conflict_fenced_stale: verified KeyConflict, Fenced({e2}), StaleExpected({}), and RegionLimit",
            ref1.digest()
        );
    }
}

mod maint {
    use super::*;

    /// BD-0024.1 test 4: `ReaderPin` survives `reclaim`; after drop, unreferenced blob becomes eligible.
    #[test]
    fn reader_pin_survives_reclaim() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"contract/test4/cell");
        let (mut writer, _) = store.acquire(cell).expect("acquire writer");

        let bytes1 = b"contract-pinned-historical-blob";
        let obj1 = InlineObject::new(bytes1.to_vec());
        let blob1 = obj1.blob();
        let ref1 = writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"c1")]).with_inline(obj1),
                key: idem_key(b"contract/test4/k1"),
            })
            .expect("commit 1");
        let anchor1 = AnchorRef::from_digest(ref1.digest());

        let pin = store.pin(cell, anchor1).expect("pin anchor1");

        // Advance head to commit 2 with a distinct blob so blob1 is no longer on the current head.
        let obj2 = InlineObject::new(b"contract-current-head-blob".to_vec());
        let blob2 = obj2.blob();
        let _ref2 = writer
            .commit(CellWrite {
                expected: ref1,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"c2")]).with_inline(obj2),
                key: idem_key(b"contract/test4/k2"),
            })
            .expect("commit 2");
        drop(writer);

        // Reclaim while pin is active: blob1 MUST survive and stay readable!
        let rep1 = store.reclaim(&RetentionPolicy::complete_empty());
        assert!(rep1.executed, "complete census reclaim must execute");
        assert!(
            !rep1.reclaimed_blobs.contains(&blob1),
            "active ReaderPin must protect blob1 from reclamation"
        );
        assert_eq!(
            pin.read_blob(&blob1).as_deref(),
            Some(bytes1.as_slice()),
            "pinned closure must stay readable across reclaim"
        );
        assert_eq!(
            store.read(&blob1).as_deref(),
            Some(bytes1.as_slice()),
            "pinned blob must remain in BlobStore while pin is held"
        );

        // Drop pin and reclaim again: unreferenced blob1 now becomes eligible and is reclaimed.
        drop(pin);
        let rep2 = store.reclaim(&RetentionPolicy::complete_empty());
        assert!(rep2.executed, "second reclaim must execute");
        assert!(
            rep2.reclaimed_blobs.contains(&blob1),
            "after ReaderPin drop, unreferenced blob1 must be reclaimed"
        );
        assert!(
            store.read(&blob1).is_none(),
            "reclaimed blob1 must no longer be readable"
        );
        assert!(
            store.read(&blob2).is_some(),
            "current head blob2 must remain readable"
        );
        eprintln!(
            "maint::reader_pin_survives_reclaim: verified pin protected {blob1} across reclaim and drop enabled reclamation"
        );
    }
}

mod idem {
    use super::*;

    /// BD-0024.1 test 5: `IdemRow` stores `InProgress` then `Committed` with opaque disposition & receipt bytes unchanged.
    #[test]
    fn row_state_and_bytes() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"contract/test5/cell");
        let key = idem_key(b"contract/test5/key");
        let payload = Digest::hash(b"contract/test5/proposal");

        // Fixed opaque `frr.idem.disposition/1` encoding bytes (including non-UTF-8 trailer, uninterpreted by frr-store).
        let mut disp_in_progress =
            format!("{IDEM_DISPOSITION_SCHEMA}|state=in_progress|tag=0x01").into_bytes();
        disp_in_progress.extend_from_slice(&[0x00, 0xff]);
        let mut disp_committed =
            format!("{IDEM_DISPOSITION_SCHEMA}|state=committed|rc=none").into_bytes();
        disp_committed.extend_from_slice(&[0x00, 0xfe]);
        let receipt_bytes = b"{\"schema\":\"frr.cab.receipt/1\",\"seq\":42}\0\x00\xab".to_vec();

        store
            .plant_in_progress_idem(cell, key, payload, disp_in_progress.clone())
            .expect("plant InProgress row");

        let row_ip = store.lookup(&key).expect("InProgress row must exist");
        assert_eq!(row_ip.payload, payload);
        assert_eq!(row_ip.state, IdemState::InProgress);
        assert_eq!(
            row_ip.disposition, disp_in_progress,
            "store must return InProgress disposition bytes unchanged"
        );
        assert!(row_ip.receipt.is_empty());

        let commit_ref = frr_core::ids::CellCommitRef::from_digest(Digest::hash(b"commit-42"));
        store
            .complete_in_progress_idem(
                cell,
                key,
                disp_committed.clone(),
                receipt_bytes.clone(),
                commit_ref,
            )
            .expect("transition row to Committed");

        let row_done = store.lookup(&key).expect("Committed row must exist");
        assert_eq!(row_done.payload, payload);
        assert_eq!(row_done.state, IdemState::Committed);
        assert_eq!(
            row_done.disposition, disp_committed,
            "store must return Committed disposition bytes byte-for-byte unchanged"
        );
        assert_eq!(
            row_done.receipt, receipt_bytes,
            "store must return immutable receipt bytes byte-for-byte unchanged"
        );

        // Also verify normal CellWriter::commit persists disposition and receipt bytes verbatim.
        let (mut writer, _) = store.acquire(cell).expect("acquire writer");
        let key2 = idem_key(b"contract/test5/key2");
        let disp2 = b"\x00\x01frr.idem.disposition/1\xff".to_vec();
        let rcpt2 = b"\xde\xad\xbe\xefreceipt-verbatim".to_vec();
        writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"r2")])
                    .with_idem_payload(disp2.clone(), rcpt2.clone()),
                key: key2,
            })
            .expect("commit with idem payload");
        drop(writer);

        let row2 = store.lookup(&key2).expect("committed row2 must exist");
        assert_eq!(row2.state, IdemState::Committed);
        assert_eq!(row2.disposition, disp2);
        assert_eq!(row2.receipt, rcpt2);
        eprintln!(
            "idem::row_state_and_bytes: verified InProgress->Committed transition and verbatim opaque byte preservation"
        );
    }
}

/// Regression: serde deserialization must verify content-addressing integrity on `InlineObject`
/// and canonical records-root integrity on `CanonicalBatch`.
#[test]
fn serde_integrity_rejects_mismatched_inline_blob_and_batch_root() {
    let valid_inline = InlineObject::new(b"honest-inline-payload".to_vec());
    let inline_json = serde_json::to_string(&valid_inline).expect("serialize InlineObject");
    let decoded_inline: InlineObject =
        serde_json::from_str(&inline_json).expect("valid InlineObject must deserialize");
    assert_eq!(decoded_inline, valid_inline);

    let forged_digest = Digest::hash(b"different-payload");
    let tampered_inline = inline_json.replacen(
        &valid_inline.blob().digest().to_string(),
        &forged_digest.to_string(),
        1,
    );
    assert_ne!(tampered_inline, inline_json);
    assert!(
        serde_json::from_str::<InlineObject>(&tampered_inline).is_err(),
        "InlineObject with mismatched blob digest must fail deserialization"
    );

    let valid_batch = CanonicalBatch::new(vec![Digest::hash(b"rec-1"), Digest::hash(b"rec-2")])
        .with_inline(valid_inline);
    let batch_json = serde_json::to_string(&valid_batch).expect("serialize CanonicalBatch");
    let decoded_batch: CanonicalBatch =
        serde_json::from_str(&batch_json).expect("valid CanonicalBatch must deserialize");
    assert_eq!(decoded_batch, valid_batch);

    let tampered_batch = batch_json.replacen(
        &valid_batch.root().to_string(),
        &forged_digest.to_string(),
        1,
    );
    assert_ne!(tampered_batch, batch_json);
    assert!(
        serde_json::from_str::<CanonicalBatch>(&tampered_batch).is_err(),
        "CanonicalBatch with mismatched records root must fail deserialization"
    );
    eprintln!(
        "serde_integrity_rejects_mismatched_inline_blob_and_batch_root: verified InlineObject and CanonicalBatch serde integrity checks"
    );
}

/// Regression: a deserialized `StagedObject` claiming a forged `byte_len` (e.g. 0 to bypass
/// `RegionLimits::max_bytes_per_batch`) must be rejected by both `persist` and `commit`.
#[test]
fn forged_staged_object_byte_len_rejected() {
    let mut store = MemoryStore::new();
    let cell = cell_id(b"contract/reg/forged-byte-len");
    let payload = vec![0xABu8; 128];
    let blob = BlobRef::for_bytes(&payload);
    let res = store.reserve(cell, vec![blob]).expect("reserve blob");
    let honest = store.install(&res, &payload).expect("install 128B payload");
    store
        .persist(&honest)
        .expect("persist honest staged object");

    // Tighten region limit below 128 bytes and forge a StagedObject claiming byte_len = 0.
    store.set_limits(RegionLimits {
        max_records_per_batch: 16,
        max_bytes_per_batch: 64,
        max_inline_object_bytes: 64,
    });
    let honest_json = serde_json::to_string(&honest).expect("serialize honest StagedObject");
    let forged_json = honest_json.replacen("\"byte_len\":128", "\"byte_len\":0", 1);
    assert_ne!(forged_json, honest_json);
    let forged: StagedObject =
        serde_json::from_str(&forged_json).expect("forged token deserializes");
    assert_eq!(forged.byte_len(), 0);

    // Both `persist` and `commit` must reject the forged token despite durable bytes existing.
    assert_eq!(
        store.persist(&forged),
        Err(ObjectFault::Durability),
        "persist must reject StagedObject whose byte_len disagrees with durable blob length"
    );

    let (mut writer, _) = store.acquire(cell).expect("acquire writer");
    let err = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"r")]).with_staged(forged),
            key: idem_key(b"contract/reg/forged-k1"),
        })
        .expect_err("commit must reject StagedObject with forged byte_len");
    assert_eq!(err, CellFault::UnstagedObject { blob });
    eprintln!(
        "forged_staged_object_byte_len_rejected: verified persist and commit both reject deserialized StagedObject with forged byte_len"
    );
}

/// Regression: `complete_in_progress_idem` on a nonexistent cell must return `PreconditionFailed`
/// without mutating durable state or altering `committed_state_digest`.
#[test]
fn complete_in_progress_idem_missing_cell_preserves_state_digest() {
    let mut store = MemoryStore::new();
    let before = store.committed_state_digest();
    let err = store
        .complete_in_progress_idem(
            cell_id(b"contract/reg/missing-cell"),
            idem_key(b"contract/reg/missing-key"),
            b"disp".to_vec(),
            b"rcpt".to_vec(),
            GENESIS_COMMIT_REF,
        )
        .expect_err("missing cell/key must fail");
    assert!(matches!(err, CellFault::PreconditionFailed { .. }));
    assert_eq!(
        store.committed_state_digest(),
        before,
        "failed complete_in_progress_idem must not insert a phantom durable cell"
    );
    eprintln!(
        "complete_in_progress_idem_missing_cell_preserves_state_digest: durable digest unchanged ({before})"
    );
}

//! Memory reference driver and five-point crash-injection tests (BD-0024.2 tests 1–5).

use frr_core::Digest;
use frr_core::ids::{CellId, IdemKey};
use frr_store::cell::{CanonicalBatch, CellFault, CellWrite, GENESIS_COMMIT_REF, RegionLimits};
use frr_store::idem::{IdemRowStore, IdemState};
use frr_store::lease::Lease;
use frr_store::maint::{Maintenance, RetentionPolicy};
use frr_store::memory::{CrashPlan, CrashPoint, MemoryStore};
use frr_store::object::{BlobRef, BlobStore, InlineObject, ObjectFault, ObjectStaging};
use frr_store::read::CellRead;

fn cell_id(label: &[u8]) -> CellId {
    CellId::from_digest(Digest::hash(label))
}

fn idem_key(label: &[u8]) -> IdemKey {
    IdemKey::from_digest(Digest::hash(label))
}

fn run_scripted_crash(point: CrashPoint) -> (MemoryStore, CellId, BlobRef, IdemKey, Vec<u8>) {
    let mut store = MemoryStore::with_crash_plan(CrashPlan::at(point, 1, 0x2402));
    let cell = cell_id(b"memory/crash-script/cell");
    let bytes = b"memory-driver-staged-payload-v1".to_vec();
    let blob = BlobRef::for_bytes(&bytes);
    let key = idem_key(b"memory/crash-script/k1");

    let res = store.reserve(cell, vec![blob]).expect("reserve");
    let staged = match store.install(&res, &bytes) {
        Ok(s) => s,
        Err(ObjectFault::Durability) => {
            assert_eq!(point, CrashPoint::ObjectStaging);
            return (store.reopen(), cell, blob, key, bytes);
        }
        Err(e) => panic!("unexpected install error at {point:?}: {e}"),
    };

    match store.persist(&staged) {
        Ok(()) => {}
        Err(ObjectFault::Durability) => {
            assert_eq!(point, CrashPoint::Persistence);
            return (store.reopen(), cell, blob, key, bytes);
        }
        Err(e) => panic!("unexpected persist error at {point:?}: {e}"),
    }

    let (mut writer, _) = store.acquire(cell).expect("acquire");
    let res = writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![Digest::hash(b"r1")])
            .with_staged(staged)
            .with_idem_payload(b"disp".to_vec(), b"rcpt".to_vec()),
        key,
    });
    assert_eq!(
        res,
        Err(CellFault::Durability),
        "injected crash at {point:?} must surface Durability fault"
    );
    drop(writer);
    (store.reopen(), cell, blob, key, bytes)
}

mod memory {
    use super::*;

    /// BD-0024.2 test 1a: crash injected at `ObjectStaging`.
    #[test]
    fn crash_at_staging() {
        let (reopened, cell, blob, key, _) = run_scripted_crash(CrashPoint::ObjectStaging);
        assert_eq!(reopened.head(cell), GENESIS_COMMIT_REF);
        assert!(reopened.lookup(&key).is_none());
        assert!(reopened.active_reservations(cell).is_empty());
        assert!(reopened.read(&blob).is_none());
        assert!(!reopened.blob_exists_in_durable_storage(&blob));
        eprintln!(
            "memory::crash_at_staging: verified head intact, reservation resolved, no volatile bleed"
        );
    }

    /// BD-0024.2 test 1b: crash injected at `Persistence`.
    #[test]
    fn crash_at_persistence() {
        let (reopened, cell, blob, key, _) = run_scripted_crash(CrashPoint::Persistence);
        assert_eq!(reopened.head(cell), GENESIS_COMMIT_REF);
        assert!(reopened.lookup(&key).is_none());
        assert!(reopened.active_reservations(cell).is_empty());
        assert!(reopened.read(&blob).is_none());
        assert!(!reopened.blob_exists_in_durable_storage(&blob));
        eprintln!(
            "memory::crash_at_persistence: verified head intact, reservation resolved, bytes not durable"
        );
    }

    /// BD-0024.2 test 1c: crash injected at `FenceCheck`.
    #[test]
    fn crash_at_fence_check() {
        let (mut reopened, cell, blob, key, _) = run_scripted_crash(CrashPoint::FenceCheck);
        assert_eq!(reopened.head(cell), GENESIS_COMMIT_REF);
        assert!(reopened.lookup(&key).is_none());
        assert!(reopened.read(&blob).is_none());
        let rep = reopened.reclaim(&RetentionPolicy::complete_empty());
        assert!(rep.executed && !reopened.blob_exists_in_durable_storage(&blob));
        eprintln!(
            "memory::crash_at_fence_check: verified head intact, no idem row, orphaned blob reclaimed"
        );
    }

    /// BD-0024.2 test 1d: crash injected at `MetadataCommit`.
    #[test]
    fn crash_at_metadata_commit() {
        let (mut reopened, cell, blob, key, _) = run_scripted_crash(CrashPoint::MetadataCommit);
        assert_eq!(reopened.head(cell), GENESIS_COMMIT_REF);
        assert!(reopened.lookup(&key).is_none());
        assert!(reopened.read(&blob).is_none());
        let rep = reopened.reclaim(&RetentionPolicy::complete_empty());
        assert!(rep.executed && !reopened.blob_exists_in_durable_storage(&blob));
        eprintln!(
            "memory::crash_at_metadata_commit: verified head intact, no idem row, staged blob reclaimed"
        );
    }

    /// BD-0024.2 test 1e: crash injected at `Acknowledgement` (killed by `mut-memstore-skip-persist`).
    #[test]
    fn crash_at_ack() {
        let (reopened, cell, blob, key, bytes) = run_scripted_crash(CrashPoint::Acknowledgement);
        assert_ne!(
            reopened.head(cell),
            GENESIS_COMMIT_REF,
            "commit before ack crash must survive reopen"
        );
        assert!(
            reopened.cell_corrupted(cell).is_none(),
            "reopened head must not reference missing non-durable bytes"
        );
        assert_eq!(
            reopened.read(&blob).as_deref(),
            Some(bytes.as_slice()),
            "every object referenced by reopened head must be durable and readable"
        );
        let row = reopened
            .lookup(&key)
            .expect("idempotency row must survive ack crash");
        assert_eq!(row.state, IdemState::Committed);
        eprintln!(
            "memory::crash_at_ack: verified published head {} and durable blob {blob} survived reopen",
            reopened.head(cell).digest()
        );
    }

    /// BD-0024.2 test 2: crash-at-ack script guarantees persisted objects are readable after reopen
    /// (killed by `mut-memstore-skip-persist`).
    #[test]
    fn persist_before_publish() {
        let (reopened, cell, blob, _key, bytes) = run_scripted_crash(CrashPoint::Acknowledgement);
        assert_ne!(reopened.head(cell), GENESIS_COMMIT_REF);
        assert_eq!(
            reopened.read(&blob).as_deref(),
            Some(bytes.as_slice()),
            "reopened head's referenced object must be readable (must not publish roots over volatile bytes)"
        );
        assert!(
            reopened.blob_exists_in_durable_storage(&blob),
            "published object bytes must live in durable storage"
        );
        eprintln!(
            "memory::persist_before_publish: verified reopened head references durable readable blob {blob}"
        );
    }

    /// BD-0024.2 test 3: old-epoch commit after lease transfer and equal-epoch conflicting successor both fail closed.
    #[test]
    fn lease_epochs() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"memory/test3/cell");

        let (mut w1, e1) = store.acquire(cell).expect("acquire e1");
        let mut rival_e1 = store
            .rival_equal_epoch_writer(cell)
            .expect("rival at equal epoch");

        let rival_res = rival_e1.commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"rival")]),
            key: idem_key(b"memory/test3/k-rival"),
        });
        assert_eq!(
            rival_res,
            Err(CellFault::Fenced { current_epoch: e1 }),
            "equal-epoch conflicting successor must fail closed"
        );

        let ref1 = w1
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"w1")]),
                key: idem_key(b"memory/test3/k-w1"),
            })
            .expect("active writer commit succeeds");

        let (mut w2, e2) = store.acquire(cell).expect("lease transfer");
        assert!(e2 > e1);

        let old_res = w1.commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"w1-stale")]),
            key: idem_key(b"memory/test3/k-w1-stale"),
        });
        assert_eq!(
            old_res,
            Err(CellFault::Fenced { current_epoch: e2 }),
            "old-epoch commit after lease transfer must fail closed"
        );

        let ref2 = w2
            .commit(CellWrite {
                expected: ref1,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"w2")]),
                key: idem_key(b"memory/test3/k-w2"),
            })
            .expect("new epoch writer succeeds");
        assert_ne!(ref2, ref1);
        eprintln!(
            "memory::lease_epochs: verified equal-epoch rival and old-epoch writer both failed closed"
        );
    }

    /// BD-0024.2 test 4: exact retry after head advance returns original ref; same key with different payload returns `KeyConflict`.
    #[test]
    fn exact_retry_and_conflict() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"memory/test4/cell");
        let (mut writer, _) = store.acquire(cell).expect("acquire");

        let k1 = idem_key(b"memory/test4/k1");
        let p1 = CanonicalBatch::new(vec![Digest::hash(b"payload-1")]);
        let ref1 = writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: p1.clone(),
                key: k1,
            })
            .expect("commit 1");

        let ref2 = writer
            .commit(CellWrite {
                expected: ref1,
                proposal: CanonicalBatch::new(vec![Digest::hash(b"payload-2")]),
                key: idem_key(b"memory/test4/k2"),
            })
            .expect("commit 2");

        let retry = writer
            .commit(CellWrite {
                expected: GENESIS_COMMIT_REF,
                proposal: p1,
                key: k1,
            })
            .expect("exact retry after head advance must return original ref");
        assert_eq!(retry, ref1);

        let conflict = writer.commit(CellWrite {
            expected: ref2,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"payload-different")]),
            key: k1,
        });
        assert_eq!(conflict, Err(CellFault::KeyConflict));
        assert_eq!(store.head(cell), ref2);
        eprintln!(
            "memory::exact_retry_and_conflict: verified exact retry returned original ref and conflict refused"
        );
    }

    /// BD-0024.2 test 5: same scripted sequence twice with the same crash seed produces byte-equal committed digests.
    #[test]
    fn deterministic_crash_seed() {
        fn run_seeded(seed: u64) -> Digest {
            let schedule = CrashPlan::schedule_from_seed(seed, 5);
            let mut store = MemoryStore::new();
            let cell = cell_id(b"memory/test5/cell");

            for (step, &point) in schedule.iter().enumerate() {
                store.set_crash_plan(CrashPlan::at(point, 1, seed ^ (step as u64)));
                let head = store.head(cell);
                let payload = format!("seeded-step-{step}");
                let blob = BlobRef::for_bytes(payload.as_bytes());
                let res = store.reserve(cell, vec![blob]).expect("reserve");
                if let Ok(staged) = store.install(&res, payload.as_bytes())
                    && store.persist(&staged).is_ok()
                {
                    let (mut writer, _) = store.acquire(cell).expect("acquire");
                    let _ = writer.commit(CellWrite {
                        expected: head,
                        proposal: CanonicalBatch::new(vec![Digest::hash(payload.as_bytes())])
                            .with_staged(staged),
                        key: idem_key(payload.as_bytes()),
                    });
                }
                store = store.reopen();
            }
            store.committed_state_digest()
        }

        let d1 = run_seeded(0x5eed_cafe_0024);
        let d2 = run_seeded(0x5eed_cafe_0024);
        assert_eq!(
            d1, d2,
            "same scripted sequence and crash seed must yield byte-equal committed digests"
        );
        eprintln!("memory::deterministic_crash_seed: verified identical committed digest {d1}");
    }

    /// Verifies deterministic fault surfaces for planted persist failure (`Durability`) and `RegionLimit`.
    #[test]
    fn fault_durability_and_region_limit() {
        let mut store = MemoryStore::new();
        let cell = cell_id(b"memory/fault-surface/cell");
        let bytes = b"persist-fault-bytes";
        let blob = BlobRef::for_bytes(bytes);

        let res = store.reserve(cell, vec![blob]).expect("reserve");
        let staged = store.install(&res, bytes).expect("install");
        store.set_persist_fault(true);
        assert_eq!(
            store.persist(&staged),
            Err(ObjectFault::Durability),
            "planted persist failure must return ObjectFault::Durability"
        );
        store.set_persist_fault(false);

        store.set_limits(RegionLimits {
            max_records_per_batch: 4,
            max_bytes_per_batch: 128,
            max_inline_object_bytes: 8,
        });
        let (mut writer, _) = store.acquire(cell).expect("acquire");
        let too_big_inline = InlineObject::new(vec![0xaa; 16]);
        let res = writer.commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![Digest::hash(b"big")]).with_inline(too_big_inline),
            key: idem_key(b"memory/fault-surface/k-big"),
        });
        assert_eq!(
            res,
            Err(CellFault::RegionLimit),
            "inline object exceeding max_inline_object_bytes must return CellFault::RegionLimit"
        );
        eprintln!(
            "memory::fault_durability_and_region_limit: verified Durability and RegionLimit fault surfaces"
        );
    }
}

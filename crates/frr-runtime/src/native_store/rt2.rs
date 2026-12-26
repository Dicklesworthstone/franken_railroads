#![cfg(test)]
//! BD-0046.1. In-process semantics, process death, and a cache-loss
//! experiment are distinct observations. Only the tests install a probe.
//! Every native operation still goes through the real drained dispatch.
use super::{
    BlobRef, CellFault, CrashPlan, Digest, NativeCompartment, NativeStore, PathBuf, Value, fs,
    json,
    tests::{Factory, cell, directory, exercise, session, write},
};
use frr_core::ids::{AnchorRef, CellCommitRef, IdemKey};
use frr_store::{
    BlobStore, CanonicalBatch, CellRead, CellWrite, GENESIS_COMMIT_REF, IdemRowStore, IdemState,
    Lease, Maintenance, ObjectStaging, ReclaimClosedReason, RetentionPolicy, StagedObject,
    memory::CrashPoint,
    suite::{self, SuiteCase},
};
use std::{cell::RefCell, rc::Rc};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Event {
    ObjectStaging,
    Persistence,
    FileSynced,
    Installed,
    DirectorySynced,
    FenceCheck,
    MetadataCommit,
    Acknowledgement,
}

type Probe = Rc<dyn Fn(Event)>;
thread_local! {
    static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
}

pub(super) fn observe(event: Event) {
    let probe = PROBE.with_borrow(Clone::clone);
    if let Some(probe) = probe {
        probe(event);
    }
}

// Scope the probe to one synchronous operation. Never arm it for the
// initial open, lease acquisition, later readers or a reused pool thread.
fn instrument<T>(probe: impl Fn(Event) + 'static, work: impl FnOnce() -> T) -> T {
    struct Disarm;
    impl Drop for Disarm {
        fn drop(&mut self) {
            PROBE.set(None);
        }
    }
    assert!(PROBE.replace(Some(Rc::new(probe))).is_none());
    let _disarm = Disarm;
    work()
}

fn open(path: PathBuf) -> NativeStore {
    session(
        &NativeCompartment::recover(path).unwrap(),
        CrashPlan::none(0),
    )
}

fn cut(point: CrashPoint, dedicated: SuiteCase) {
    let rows = exercise(move || suite::run_cut(&Factory, 44, point));
    let mut expected = vec![SuiteCase::RootLastVisibility.name(), dedicated.name()];
    if matches!(
        point,
        CrashPoint::FenceCheck | CrashPoint::MetadataCommit | CrashPoint::Acknowledgement
    ) {
        expected.push(SuiteCase::InlineSmallObject.name());
    }
    assert_eq!(
        rows.iter().map(|row| row.case.as_str()).collect::<Vec<_>>(),
        expected
    );
    for row in rows {
        eprintln!("native {point:?} {} {}", row.case, row.detail);
        assert_eq!(row.crash_point, Some(point));
        assert!(row.is_pass(), "{row:?}");
    }
}

#[test]
fn crash_cut_object_staging_native() {
    cut(CrashPoint::ObjectStaging, SuiteCase::CrashCutStaging);
}
#[test]
fn crash_cut_persistence_native() {
    cut(CrashPoint::Persistence, SuiteCase::CrashCutPersistence);
}
#[test]
fn crash_cut_fence_check_native() {
    cut(CrashPoint::FenceCheck, SuiteCase::CrashCutFenceCheck);
}
#[test]
fn crash_cut_metadata_commit_native() {
    cut(
        CrashPoint::MetadataCommit,
        SuiteCase::CrashCutMetadataCommit,
    );
}
#[test]
fn crash_cut_acknowledgement_native() {
    cut(CrashPoint::Acknowledgement, SuiteCase::CrashCutAck);
}

fn semantic(case: SuiteCase) {
    let row = exercise(move || suite::run_case(&Factory, case, 44, None));
    eprintln!("native {} {}", row.case, row.detail);
    assert!(row.is_pass(), "{row:?}");
}

#[test]
fn old_epoch_writer_after_transfer() {
    semantic(SuiteCase::FenceLowerEpoch);
    semantic(SuiteCase::LeaseTransfer);
}
#[test]
fn equal_epoch_conflicting_successor() {
    semantic(SuiteCase::FenceEqualEpochConflict);
    semantic(SuiteCase::OneNextCommitPerPredecessor);
}
#[test]
fn abandoned_staged_blob_reclaimed() {
    semantic(SuiteCase::AbandonedStagedBlob);
}
#[test]
fn missing_referenced_blob_detected() {
    semantic(SuiteCase::MissingReferencedBlob);
}
#[test]
fn stale_cross_cell_reference_refused() {
    semantic(SuiteCase::StaleCrossCellReference);
}
#[test]
fn retained_reader_resume() {
    semantic(SuiteCase::ReaderPinSurvivesReclaim);
    semantic(SuiteCase::RetainedReaderResume);
}
#[test]
fn exact_retry_after_head_advance() {
    semantic(SuiteCase::ExactRetryAfterHeadAdvance);
}

fn payload(seed: u64) -> Vec<u8> {
    let key = Digest::hash(&seed.to_be_bytes()).to_bytes();
    (0..(257 + 137 * seed as usize % 8192))
        .map(|i| key[i % key.len()])
        .collect()
}

fn key(seed: u64) -> IdemKey {
    IdemKey::from_digest(Digest::hash(format!("rt2/{seed}").as_bytes()))
}

fn stage(store: &mut NativeStore, bytes: &[u8]) -> StagedObject {
    let reservation = store
        .reserve(cell(), vec![BlobRef::for_bytes(bytes)])
        .unwrap();
    store.install(&reservation, bytes).unwrap()
}

fn request(seed: u64, expected: CellCommitRef, staged: StagedObject) -> CellWrite {
    CellWrite {
        expected,
        proposal: CanonicalBatch::new(vec![Digest::hash(&seed.to_be_bytes())])
            .with_staged(staged)
            .with_idem_payload(b"committed".to_vec(), seed.to_be_bytes().to_vec()),
        key: key(seed),
    }
}

// Interleave maintenance on a competing session at a deterministic point
// inside the writer's transaction, and immediately outside its fence.
fn race(install: bool) {
    exercise(move || {
        let mut sites = std::collections::BTreeSet::new();
        for seed in [11, 42, 97, 2026] {
            let path = directory();
            let owner = NativeCompartment::recover(path.clone()).unwrap();
            let mut writer = session(&owner, CrashPlan::none(seed));
            let mut census = session(&owner, CrashPlan::none(seed));
            let bytes = payload(seed);
            let blob = BlobRef::for_bytes(&bytes);
            let staged = stage(&mut writer, &bytes);
            let mut lease = writer.acquire(cell()).unwrap().0;
            let site = match (install, seed % 2) {
                (true, 0) => Event::Persistence,
                (true, _) => Event::Installed,
                (false, 0) => Event::FenceCheck,
                (false, _) => Event::MetadataCommit,
            };
            sites.insert(format!("{site:?}"));
            let overlap = session(&owner, CrashPlan::none(seed));
            let observed = Rc::new(std::cell::Cell::new(0));
            let calls = Rc::clone(&observed);
            let policy = RetentionPolicy::complete_empty();
            if !install {
                writer.persist(&staged).unwrap();
            }
            let payload = request(seed, GENESIS_COMMIT_REF, staged.clone());
            let borrower = RefCell::new(overlap);
            instrument(
                move |event| {
                    if event == site {
                        let report = borrower
                            .borrow_mut()
                            .reclaim(&RetentionPolicy::complete_empty());
                        assert!(!report.executed);
                        assert_eq!(
                            report.closed_reason,
                            Some(ReclaimClosedReason::ActiveWriters)
                        );
                        calls.set(calls.get() + 1);
                    }
                },
                || {
                    if install {
                        writer.persist(&staged).unwrap();
                    } else {
                        lease.commit(payload.clone()).unwrap();
                    }
                },
            );
            assert_eq!(observed.get(), 1, "seed={seed}, site={site:?}");
            let report = census.reclaim(&policy);
            assert!(report.executed && !report.reclaimed_blobs.contains(&blob));
            if install {
                lease.commit(payload).unwrap();
            }
            let head = writer.head(cell());
            assert_ne!(head, GENESIS_COMMIT_REF);
            drop((lease, writer, census, owner));
            let reopened = open(path);
            assert_eq!(reopened.head(cell()), head);
            assert_eq!(reopened.read(&blob), Some(bytes));
            eprintln!("seed={seed}, competing maintenance refused at {site:?}, {head:?} intact");
        }
        assert_eq!(sites.len(), 2);
    });
}

#[test]
fn reclaim_races_install() {
    semantic(SuiteCase::ReclaimVsInstallRace);
    race(true);
}
#[test]
fn reclaim_races_publish() {
    semantic(SuiteCase::ReclaimVsPublishRace);
    race(false);
}

#[cfg(unix)]
pub(crate) mod process;

#[cfg(test)]
mod tests;

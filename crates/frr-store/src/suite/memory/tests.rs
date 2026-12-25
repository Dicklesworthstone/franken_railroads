#![cfg(test)]
//! BD-0046.1. Run each applicable semantic-suite row, including the
//! common visibility case and both inline and staged roots.
use super::*;
use crate::memory::CrashPoint::*;

fn check_cut(cut: CrashPoint, dedicated: SuiteCase) {
    let mut expected = vec![SuiteCase::RootLastVisibility.name(), dedicated.name()];
    if matches!(cut, FenceCheck | MetadataCommit | Acknowledgement) {
        expected.push(SuiteCase::InlineSmallObject.name());
    }
    let results = run_cut(&MemoryDriverFactory, 44, cut);
    let cases = results
        .iter()
        .map(|row| row.case.as_str())
        .collect::<Vec<_>>();
    assert_eq!(cases, expected, "memory suite coverage for {cut:?}");
    for row in results {
        eprintln!("memory {cut:?} {} {}", row.case, row.detail);
        assert_eq!(row.crash_point, Some(cut));
        assert!(row.is_pass(), "{row:?}");
    }
}

#[test]
fn crash_cut_object_staging_memory() {
    check_cut(ObjectStaging, SuiteCase::CrashCutStaging);
}
#[test]
fn crash_cut_persistence_memory() {
    check_cut(Persistence, SuiteCase::CrashCutPersistence);
}
#[test]
fn crash_cut_fence_check_memory() {
    check_cut(FenceCheck, SuiteCase::CrashCutFenceCheck);
}
#[test]
fn crash_cut_metadata_commit_memory() {
    check_cut(MetadataCommit, SuiteCase::CrashCutMetadataCommit);
}
#[test]
fn crash_cut_acknowledgement_memory() {
    check_cut(Acknowledgement, SuiteCase::CrashCutAck);
}

fn verify(case: SuiteCase) {
    let row = run_case(&MemoryDriverFactory, case, 44, None);
    eprintln!("memory {} {}", row.case, row.detail);
    assert!(row.is_pass(), "{row:?}");
}

#[test]
fn old_epoch_writer_after_transfer() {
    verify(SuiteCase::FenceLowerEpoch);
    verify(SuiteCase::LeaseTransfer);
}
#[test]
fn equal_epoch_conflicting_successor() {
    verify(SuiteCase::FenceEqualEpochConflict);
    verify(SuiteCase::OneNextCommitPerPredecessor);
}
#[test]
fn abandoned_staged_blob_reclaimed() {
    verify(SuiteCase::AbandonedStagedBlob);
}
#[test]
fn missing_referenced_blob_detected() {
    verify(SuiteCase::MissingReferencedBlob);
}
#[test]
fn stale_cross_cell_reference_refused() {
    verify(SuiteCase::StaleCrossCellReference);
}
#[test]
fn reclaim_races_install() {
    verify(SuiteCase::ReclaimVsInstallRace);
}
#[test]
fn reclaim_races_publish() {
    verify(SuiteCase::ReclaimVsPublishRace);
}
#[test]
fn retained_reader_resume() {
    verify(SuiteCase::ReaderPinSurvivesReclaim);
    verify(SuiteCase::RetainedReaderResume);
}
#[test]
fn exact_retry_after_head_advance() {
    verify(SuiteCase::ExactRetryAfterHeadAdvance);
}

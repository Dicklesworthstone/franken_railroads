//! Driver-generic semantic suite bound to `MemoryStore` (BD-0024.3 cases 1–19 + vacuous-driver self-check).

use std::collections::BTreeSet;

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellCommitRef, CellId, IdemKey};
use frr_store::cell::{CellFault, CellWrite, CellWriter, GENESIS_COMMIT_REF, RegionLimits};
use frr_store::idem::{IdemRow, IdemRowStore};
use frr_store::lease::Lease;
use frr_store::maint::{Maintenance, ReclaimReport, RetentionPolicy};
use frr_store::memory::{CrashPlan, CrashPoint};
use frr_store::object::{
    BlobRef, BlobStore, ObjectFault, ObjectStaging, Reservation, ReservationId, StagedObject,
};
use frr_store::read::{CellRead, CommittedPrefix, ReaderPin};
use frr_store::suite::memory::MemoryDriverFactory;
use frr_store::suite::{DriverFactory, StoreDriver, SuiteCase, SuitePlan, run_all, run_case};

const SEED: u64 = 0x2403_0000_0001;

fn assert_case_all_cuts(case: SuiteCase) {
    let factory = MemoryDriverFactory;
    for &cut in case.applicable_crash_points() {
        let res = run_case(&factory, case, SEED, cut);
        assert!(
            res.is_pass(),
            "suite case {} failed at crash cut {:?}: {}",
            res.case,
            res.crash_point,
            res.detail
        );
        eprintln!(
            "suite::memory::{} [cut={:?}]: PASS ({})",
            res.case, res.crash_point, res.detail
        );
    }
}

mod memory {
    use super::*;

    #[test]
    fn root_last_visibility() {
        assert_case_all_cuts(SuiteCase::RootLastVisibility);
    }

    #[test]
    fn one_next_commit_per_predecessor() {
        assert_case_all_cuts(SuiteCase::OneNextCommitPerPredecessor);
    }

    #[test]
    fn exact_retry_after_head_advance() {
        assert_case_all_cuts(SuiteCase::ExactRetryAfterHeadAdvance);
    }

    #[test]
    fn key_conflict() {
        assert_case_all_cuts(SuiteCase::KeyConflict);
    }

    #[test]
    fn in_progress_retry() {
        assert_case_all_cuts(SuiteCase::InProgressRetry);
    }

    #[test]
    fn fence_lower_epoch() {
        assert_case_all_cuts(SuiteCase::FenceLowerEpoch);
    }

    #[test]
    fn fence_equal_epoch_conflict() {
        assert_case_all_cuts(SuiteCase::FenceEqualEpochConflict);
    }

    #[test]
    fn lease_transfer() {
        assert_case_all_cuts(SuiteCase::LeaseTransfer);
    }

    #[test]
    fn crash_cut_staging() {
        assert_case_all_cuts(SuiteCase::CrashCutStaging);
    }

    #[test]
    fn crash_cut_persistence() {
        assert_case_all_cuts(SuiteCase::CrashCutPersistence);
    }

    #[test]
    fn crash_cut_fence_check() {
        assert_case_all_cuts(SuiteCase::CrashCutFenceCheck);
    }

    #[test]
    fn crash_cut_metadata_commit() {
        assert_case_all_cuts(SuiteCase::CrashCutMetadataCommit);
    }

    #[test]
    fn crash_cut_ack() {
        assert_case_all_cuts(SuiteCase::CrashCutAck);
    }

    #[test]
    fn abandoned_staged_blob() {
        assert_case_all_cuts(SuiteCase::AbandonedStagedBlob);
    }

    #[test]
    fn missing_referenced_blob() {
        assert_case_all_cuts(SuiteCase::MissingReferencedBlob);
    }

    #[test]
    fn stale_cross_cell_reference() {
        assert_case_all_cuts(SuiteCase::StaleCrossCellReference);
    }

    #[test]
    fn reclaim_vs_publish_race() {
        assert_case_all_cuts(SuiteCase::ReclaimVsPublishRace);
    }

    #[test]
    fn reclaim_vs_install_race() {
        assert_case_all_cuts(SuiteCase::ReclaimVsInstallRace);
    }

    #[test]
    fn reader_pin_survives_reclaim() {
        assert_case_all_cuts(SuiteCase::ReaderPinSurvivesReclaim);
    }

    #[test]
    fn retained_reader_resume() {
        assert_case_all_cuts(SuiteCase::RetainedReaderResume);
    }

    #[test]
    fn partial_census_closes_reclaim() {
        assert_case_all_cuts(SuiteCase::PartialCensusClosesReclaim);
    }

    #[test]
    fn isolation() {
        assert_case_all_cuts(SuiteCase::Isolation);
    }

    #[test]
    fn projection_rebuild() {
        assert_case_all_cuts(SuiteCase::ProjectionRebuild);
    }

    #[test]
    fn inline_small_object() {
        assert_case_all_cuts(SuiteCase::InlineSmallObject);
    }

    #[test]
    fn two_coordinate_cas() {
        assert_case_all_cuts(SuiteCase::TwoCoordinateCas);
    }

    #[test]
    fn concurrent_append_and_query() {
        assert_case_all_cuts(SuiteCase::ConcurrentAppendAndQuery);
    }
}

/// A vacuous driver that returns `Ok` for every write/staging/lease call without storing anything.
struct VacuousDriver {
    next_res: u64,
}

struct VacuousWriter;

impl CellWriter for VacuousWriter {
    fn commit(&mut self, write: CellWrite) -> Result<CellCommitRef, CellFault> {
        Ok(CellCommitRef::from_digest(write.proposal.proposal_digest()))
    }
}

impl CellRead for VacuousDriver {
    fn head(&self, _cell: CellId) -> CellCommitRef {
        GENESIS_COMMIT_REF
    }

    fn resolve(&self, _cell: CellId, _anchor: AnchorRef) -> Option<CommittedPrefix> {
        None
    }

    fn pin(&self, _cell: CellId, _anchor: AnchorRef) -> Option<ReaderPin> {
        None
    }
}

impl BlobStore for VacuousDriver {
    fn read(&self, _blob: &BlobRef) -> Option<Vec<u8>> {
        None
    }
}

impl ObjectStaging for VacuousDriver {
    fn reserve(
        &mut self,
        cell: CellId,
        planned_roots: Vec<BlobRef>,
    ) -> Result<Reservation, ObjectFault> {
        self.next_res += 1;
        Ok(Reservation::new(
            ReservationId(self.next_res),
            cell,
            planned_roots.into_iter().collect(),
        ))
    }

    fn install(
        &mut self,
        reservation: &Reservation,
        bytes: &[u8],
    ) -> Result<StagedObject, ObjectFault> {
        StagedObject::from_verified_install(reservation, bytes, None)
    }

    fn persist(&mut self, _staged: &StagedObject) -> Result<(), ObjectFault> {
        Ok(())
    }

    fn abandon(&mut self, _reservation: &Reservation) -> Result<(), ObjectFault> {
        Ok(())
    }

    fn active_reservations(&self, _cell: CellId) -> Vec<Reservation> {
        Vec::new()
    }
}

impl IdemRowStore for VacuousDriver {
    fn lookup(&self, _key: &IdemKey) -> Option<IdemRow> {
        None
    }
}

impl Lease for VacuousDriver {
    fn acquire(&mut self, _cell: CellId) -> Result<(Box<dyn CellWriter>, u64), CellFault> {
        Ok((Box::new(VacuousWriter), 1))
    }

    fn current_epoch(&self, _cell: CellId) -> u64 {
        1
    }
}

impl Maintenance for VacuousDriver {
    fn reclaim(&mut self, _policy: &RetentionPolicy) -> ReclaimReport {
        ReclaimReport {
            executed: true,
            closed_reason: None,
            reclaimed_blobs: Vec::new(),
            retained_blobs: 0,
            cleared_reservations: 0,
        }
    }
}

impl StoreDriver for VacuousDriver {
    fn set_limits(&mut self, _limits: RegionLimits) {}

    fn rival_equal_epoch_writer(
        &mut self,
        _cell: CellId,
    ) -> Result<Box<dyn CellWriter>, CellFault> {
        Ok(Box::new(VacuousWriter))
    }

    fn plant_in_progress_idem(
        &mut self,
        _cell: CellId,
        _key: IdemKey,
        _payload: Digest,
        _disposition: Vec<u8>,
    ) -> Result<(), CellFault> {
        Ok(())
    }

    fn corrupt_drop_blob(&mut self, _blob: BlobRef) {}

    fn blob_exists_in_storage(&self, _blob: &BlobRef) -> bool {
        false
    }

    fn committed_state_digest(&self) -> Digest {
        Digest::from_bytes([0u8; 32])
    }
}

struct VacuousFactory;

impl DriverFactory for VacuousFactory {
    type Driver = VacuousDriver;

    fn create(&self, _plan: CrashPlan) -> Self::Driver {
        VacuousDriver { next_res: 0 }
    }

    fn crash_and_reopen(&self, _driver: Self::Driver) -> Self::Driver {
        VacuousDriver { next_res: 0 }
    }
}

/// BD-0024.3 suite self-check: a vacuous driver returning `Ok` without storing anything MUST fail
/// at least cases 1 (`root_last_visibility`), 2 (`one_next_commit_per_predecessor`), and 8 (`crash_cut_ack`).
#[test]
fn vacuous_driver_fails_suite() {
    let report = run_all(&VacuousFactory, &SuitePlan::full(SEED));
    assert!(
        !report.all_passed(),
        "vacuous driver must never pass the semantic suite"
    );

    let failed_cases: BTreeSet<&str> = report.failures().iter().map(|r| r.case.as_str()).collect();
    assert!(
        failed_cases.contains("root_last_visibility"),
        "vacuous driver must fail case 1 (root_last_visibility); failed={failed_cases:?}"
    );
    assert!(
        failed_cases.contains("one_next_commit_per_predecessor"),
        "vacuous driver must fail case 2 (one_next_commit_per_predecessor); failed={failed_cases:?}"
    );
    assert!(
        failed_cases.contains("crash_cut_ack"),
        "vacuous driver must fail case 8 (crash_cut_ack); failed={failed_cases:?}"
    );

    // Also confirm case 8 at CrashPoint::Acknowledgement specifically failed.
    let ack_failed = report
        .failures()
        .iter()
        .any(|r| r.case == "crash_cut_ack" && r.crash_point == Some(CrashPoint::Acknowledgement));
    assert!(
        ack_failed,
        "vacuous driver must fail crash_cut_ack at CrashPoint::Acknowledgement"
    );
    eprintln!(
        "vacuous_driver_fails_suite: vacuous driver failed {} / {} suite runs (including cases 1, 2, and 8)",
        report.failed_count(),
        report.results.len()
    );
}

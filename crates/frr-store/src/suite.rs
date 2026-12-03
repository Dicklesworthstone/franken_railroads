//! Driver-generic semantic suite for `frr-store` (BD-0024.3; §34.4 GATE-SUITE-3, §33.4, PO-RT-2).
//!
//! Exported behind the `semantic-suite` feature so `frr-runtime` (`BD-0044`, `BD-0046`, `BD-0081`)
//! runs the exact same 19-case battery against the native driver without modifying `frr-store`.
//!
//! Pure deterministic (`D0`): zero ambient time, entropy, floats, or unordered iteration.

use frr_core::Digest;
use frr_core::ids::{AnchorRef, CellId, IdemKey};
use serde::{Deserialize, Serialize};

use crate::cell::{
    CanonicalBatch, CellFault, CellWrite, CellWriter, CrossCellRef, GENESIS_ANCHOR_REF,
    GENESIS_COMMIT_REF, RegionLimits,
};
use crate::idem::{IdemRowStore, IdemState};
use crate::lease::Lease;
use crate::maint::{Maintenance, ReclaimClosedReason, RetentionPolicy};
use crate::memory::{CrashPlan, CrashPoint, MemoryStore};
use crate::object::{BlobRef, BlobStore, InlineObject, ObjectStaging};
use crate::read::CellRead;

/// Full driver surface exercised by the driver-generic semantic suite (BD-0024.3).
///
/// Every `frr-store` backend (both [`MemoryStore`] and `frr-runtime`'s native driver in BD-0044)
/// implements this trait to run [`run_all`].
pub trait StoreDriver:
    CellRead + BlobStore + ObjectStaging + IdemRowStore + Lease + Maintenance
{
    fn set_limits(&mut self, limits: RegionLimits);
    fn rival_equal_epoch_writer(&mut self, cell: CellId) -> Result<Box<dyn CellWriter>, CellFault>;
    fn plant_in_progress_idem(
        &mut self,
        cell: CellId,
        key: IdemKey,
        payload: Digest,
        disposition: Vec<u8>,
    ) -> Result<(), CellFault>;
    fn corrupt_drop_blob(&mut self, blob: BlobRef);
    fn blob_exists_in_storage(&self, blob: &BlobRef) -> bool;
    fn committed_state_digest(&self) -> Digest;
}

impl StoreDriver for MemoryStore {
    fn set_limits(&mut self, limits: RegionLimits) {
        MemoryStore::set_limits(self, limits);
    }

    fn rival_equal_epoch_writer(&mut self, cell: CellId) -> Result<Box<dyn CellWriter>, CellFault> {
        MemoryStore::rival_equal_epoch_writer(self, cell)
    }

    fn plant_in_progress_idem(
        &mut self,
        cell: CellId,
        key: IdemKey,
        payload: Digest,
        disposition: Vec<u8>,
    ) -> Result<(), CellFault> {
        MemoryStore::plant_in_progress_idem(self, cell, key, payload, disposition)
    }

    fn corrupt_drop_blob(&mut self, blob: BlobRef) {
        MemoryStore::corrupt_drop_blob(self, blob);
    }

    fn blob_exists_in_storage(&self, blob: &BlobRef) -> bool {
        MemoryStore::blob_exists_in_durable_storage(self, blob)
    }

    fn committed_state_digest(&self) -> Digest {
        MemoryStore::committed_state_digest(self)
    }
}

/// Factory parameterizing [`run_all`] over any backend driver (BD-0024.3).
pub trait DriverFactory {
    type Driver: StoreDriver;

    /// Create a fresh driver armed with `plan`.
    fn create(&self, plan: CrashPlan) -> Self::Driver;

    /// Crash `driver` (dropping uncommitted/volatile state) and reopen from durable state only.
    fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver;
}

/// All named semantic suite cases from BD-0024.3 (cases 1–19, including named subcases).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SuiteCase {
    RootLastVisibility,
    OneNextCommitPerPredecessor,
    ExactRetryAfterHeadAdvance,
    KeyConflict,
    InProgressRetry,
    FenceLowerEpoch,
    FenceEqualEpochConflict,
    LeaseTransfer,
    CrashCutStaging,
    CrashCutPersistence,
    CrashCutFenceCheck,
    CrashCutMetadataCommit,
    CrashCutAck,
    AbandonedStagedBlob,
    MissingReferencedBlob,
    StaleCrossCellReference,
    ReclaimVsPublishRace,
    ReclaimVsInstallRace,
    ReaderPinSurvivesReclaim,
    RetainedReaderResume,
    PartialCensusClosesReclaim,
    Isolation,
    ProjectionRebuild,
    InlineSmallObject,
    TwoCoordinateCas,
    ConcurrentAppendAndQuery,
}

impl SuiteCase {
    pub const ALL: [Self; 26] = [
        Self::RootLastVisibility,
        Self::OneNextCommitPerPredecessor,
        Self::ExactRetryAfterHeadAdvance,
        Self::KeyConflict,
        Self::InProgressRetry,
        Self::FenceLowerEpoch,
        Self::FenceEqualEpochConflict,
        Self::LeaseTransfer,
        Self::CrashCutStaging,
        Self::CrashCutPersistence,
        Self::CrashCutFenceCheck,
        Self::CrashCutMetadataCommit,
        Self::CrashCutAck,
        Self::AbandonedStagedBlob,
        Self::MissingReferencedBlob,
        Self::StaleCrossCellReference,
        Self::ReclaimVsPublishRace,
        Self::ReclaimVsInstallRace,
        Self::ReaderPinSurvivesReclaim,
        Self::RetainedReaderResume,
        Self::PartialCensusClosesReclaim,
        Self::Isolation,
        Self::ProjectionRebuild,
        Self::InlineSmallObject,
        Self::TwoCoordinateCas,
        Self::ConcurrentAppendAndQuery,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::RootLastVisibility => "root_last_visibility",
            Self::OneNextCommitPerPredecessor => "one_next_commit_per_predecessor",
            Self::ExactRetryAfterHeadAdvance => "exact_retry_after_head_advance",
            Self::KeyConflict => "key_conflict",
            Self::InProgressRetry => "in_progress_retry",
            Self::FenceLowerEpoch => "fence_lower_epoch",
            Self::FenceEqualEpochConflict => "fence_equal_epoch_conflict",
            Self::LeaseTransfer => "lease_transfer",
            Self::CrashCutStaging => "crash_cut_staging",
            Self::CrashCutPersistence => "crash_cut_persistence",
            Self::CrashCutFenceCheck => "crash_cut_fence_check",
            Self::CrashCutMetadataCommit => "crash_cut_metadata_commit",
            Self::CrashCutAck => "crash_cut_ack",
            Self::AbandonedStagedBlob => "abandoned_staged_blob",
            Self::MissingReferencedBlob => "missing_referenced_blob",
            Self::StaleCrossCellReference => "stale_cross_cell_reference",
            Self::ReclaimVsPublishRace => "reclaim_vs_publish_race",
            Self::ReclaimVsInstallRace => "reclaim_vs_install_race",
            Self::ReaderPinSurvivesReclaim => "reader_pin_survives_reclaim",
            Self::RetainedReaderResume => "retained_reader_resume",
            Self::PartialCensusClosesReclaim => "partial_census_closes_reclaim",
            Self::Isolation => "isolation",
            Self::ProjectionRebuild => "projection_rebuild",
            Self::InlineSmallObject => "inline_small_object",
            Self::TwoCoordinateCas => "two_coordinate_cas",
            Self::ConcurrentAppendAndQuery => "concurrent_append_and_query",
        }
    }

    /// Crash points applicable to this case (in addition to `None` = clean run).
    pub fn applicable_crash_points(self) -> &'static [Option<CrashPoint>] {
        const NONE_ONLY: &[Option<CrashPoint>] = &[None];
        const ALL_STAGED_CUTS: &[Option<CrashPoint>] = &[
            None,
            Some(CrashPoint::ObjectStaging),
            Some(CrashPoint::Persistence),
            Some(CrashPoint::FenceCheck),
            Some(CrashPoint::MetadataCommit),
            Some(CrashPoint::Acknowledgement),
        ];
        const INLINE_CUTS: &[Option<CrashPoint>] = &[
            None,
            Some(CrashPoint::FenceCheck),
            Some(CrashPoint::MetadataCommit),
            Some(CrashPoint::Acknowledgement),
        ];
        const STAGING_ONLY: &[Option<CrashPoint>] = &[Some(CrashPoint::ObjectStaging)];
        const PERSIST_ONLY: &[Option<CrashPoint>] = &[Some(CrashPoint::Persistence)];
        const FENCE_ONLY: &[Option<CrashPoint>] = &[Some(CrashPoint::FenceCheck)];
        const META_ONLY: &[Option<CrashPoint>] = &[Some(CrashPoint::MetadataCommit)];
        const ACK_ONLY: &[Option<CrashPoint>] = &[Some(CrashPoint::Acknowledgement)];

        match self {
            Self::RootLastVisibility => ALL_STAGED_CUTS,
            Self::InlineSmallObject => INLINE_CUTS,
            Self::CrashCutStaging => STAGING_ONLY,
            Self::CrashCutPersistence => PERSIST_ONLY,
            Self::CrashCutFenceCheck => FENCE_ONLY,
            Self::CrashCutMetadataCommit => META_ONLY,
            Self::CrashCutAck => ACK_ONLY,
            _ => NONE_ONLY,
        }
    }
}

/// Configuration for [`run_all`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuitePlan {
    pub seed: u64,
    /// If `Some`, restrict execution to this subset of cases; `None` runs all 26 entries (all 19 cases).
    pub cases: Option<Vec<SuiteCase>>,
}

impl SuitePlan {
    pub const fn full(seed: u64) -> Self {
        Self { seed, cases: None }
    }
}

/// Outcome of one `(case, crash_point)` execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaseVerdict {
    Pass,
    Fail { detail: String },
}

/// Single row in [`SuiteReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseResult {
    pub case: String,
    pub crash_point: Option<CrashPoint>,
    pub verdict: CaseVerdict,
    pub detail: String,
}

impl CaseResult {
    pub fn is_pass(&self) -> bool {
        matches!(self.verdict, CaseVerdict::Pass)
    }
}

/// Backlog telemetry sample collected by `concurrent_append_and_query` (case 19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogSample {
    pub step: u64,
    pub pending_appends: usize,
    pub active_pins: usize,
    pub committed_commits: usize,
}

/// Full report returned by [`run_all`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuiteReport {
    pub seed: u64,
    pub results: Vec<CaseResult>,
    pub backlog_samples: Vec<BacklogSample>,
}

impl SuiteReport {
    pub fn all_passed(&self) -> bool {
        !self.results.is_empty() && self.results.iter().all(CaseResult::is_pass)
    }

    pub fn passed_count(&self) -> usize {
        self.results.iter().filter(|r| r.is_pass()).count()
    }

    pub fn failed_count(&self) -> usize {
        self.results.iter().filter(|r| !r.is_pass()).count()
    }

    pub fn failures(&self) -> Vec<&CaseResult> {
        self.results.iter().filter(|r| !r.is_pass()).collect()
    }
}

/// Run the full semantic suite (or a planned subset) across every applicable crash point.
pub fn run_all<D: DriverFactory>(factory: &D, plan: &SuitePlan) -> SuiteReport {
    let cases: Vec<SuiteCase> = plan
        .cases
        .clone()
        .unwrap_or_else(|| SuiteCase::ALL.to_vec());
    let mut results = Vec::new();
    let mut backlog_samples = Vec::new();

    for case in cases {
        for &cut in case.applicable_crash_points() {
            let (res, samples) = run_case_inner(factory, case, plan.seed, cut);
            results.push(res);
            backlog_samples.extend(samples);
        }
    }

    SuiteReport {
        seed: plan.seed,
        results,
        backlog_samples,
    }
}

/// Run one `(case, crash_point)` execution and return its [`CaseResult`].
pub fn run_case<D: DriverFactory>(
    factory: &D,
    case: SuiteCase,
    seed: u64,
    crash_point: Option<CrashPoint>,
) -> CaseResult {
    run_case_inner(factory, case, seed, crash_point).0
}

fn cell_id(label: &[u8]) -> CellId {
    CellId::from_digest(Digest::hash(label))
}

fn idem_key(label: &[u8]) -> IdemKey {
    IdemKey::from_digest(Digest::hash(label))
}

fn rec(label: &[u8]) -> Digest {
    Digest::hash(label)
}

fn check(cond: bool, msg: impl Into<String>) -> Result<(), String> {
    if cond { Ok(()) } else { Err(msg.into()) }
}

fn run_case_inner<D: DriverFactory>(
    factory: &D,
    case: SuiteCase,
    seed: u64,
    crash_point: Option<CrashPoint>,
) -> (CaseResult, Vec<BacklogSample>) {
    let mut samples = Vec::new();
    let outcome: Result<String, String> = match case {
        SuiteCase::RootLastVisibility => case_root_last_visibility(factory, seed, crash_point),
        SuiteCase::OneNextCommitPerPredecessor => case_one_next_commit(factory, seed),
        SuiteCase::ExactRetryAfterHeadAdvance => case_exact_retry_after_advance(factory, seed),
        SuiteCase::KeyConflict => case_key_conflict(factory, seed),
        SuiteCase::InProgressRetry => case_in_progress_retry(factory, seed),
        SuiteCase::FenceLowerEpoch => case_fence_lower_epoch(factory, seed),
        SuiteCase::FenceEqualEpochConflict => case_fence_equal_epoch_conflict(factory, seed),
        SuiteCase::LeaseTransfer => case_lease_transfer(factory, seed),
        SuiteCase::CrashCutStaging => case_crash_cut(factory, seed, CrashPoint::ObjectStaging),
        SuiteCase::CrashCutPersistence => case_crash_cut(factory, seed, CrashPoint::Persistence),
        SuiteCase::CrashCutFenceCheck => case_crash_cut(factory, seed, CrashPoint::FenceCheck),
        SuiteCase::CrashCutMetadataCommit => {
            case_crash_cut(factory, seed, CrashPoint::MetadataCommit)
        }
        SuiteCase::CrashCutAck => case_crash_cut(factory, seed, CrashPoint::Acknowledgement),
        SuiteCase::AbandonedStagedBlob => case_abandoned_staged_blob(factory, seed),
        SuiteCase::MissingReferencedBlob => case_missing_referenced_blob(factory, seed),
        SuiteCase::StaleCrossCellReference => case_stale_cross_cell_reference(factory, seed),
        SuiteCase::ReclaimVsPublishRace => case_reclaim_vs_publish_race(factory, seed),
        SuiteCase::ReclaimVsInstallRace => case_reclaim_vs_install_race(factory, seed),
        SuiteCase::ReaderPinSurvivesReclaim => case_reader_pin_survives_reclaim(factory, seed),
        SuiteCase::RetainedReaderResume => case_retained_reader_resume(factory, seed),
        SuiteCase::PartialCensusClosesReclaim => case_partial_census_closes_reclaim(factory, seed),
        SuiteCase::Isolation => case_isolation(factory, seed),
        SuiteCase::ProjectionRebuild => case_projection_rebuild(factory, seed),
        SuiteCase::InlineSmallObject => case_inline_small_object(factory, seed, crash_point),
        SuiteCase::TwoCoordinateCas => case_two_coordinate_cas(factory, seed),
        SuiteCase::ConcurrentAppendAndQuery => {
            case_concurrent_append_and_query(factory, seed, &mut samples)
        }
    };

    let res = match outcome {
        Ok(detail) => CaseResult {
            case: case.name().to_owned(),
            crash_point,
            verdict: CaseVerdict::Pass,
            detail,
        },
        Err(detail) => CaseResult {
            case: case.name().to_owned(),
            crash_point,
            verdict: CaseVerdict::Fail {
                detail: detail.clone(),
            },
            detail,
        },
    };
    (res, samples)
}

/// Case 1: `root_last_visibility`.
fn case_root_last_visibility<D: DriverFactory>(
    factory: &D,
    seed: u64,
    crash_point: Option<CrashPoint>,
) -> Result<String, String> {
    let plan = match crash_point {
        Some(pt) => CrashPlan::at(pt, 1, seed),
        None => CrashPlan::none(seed),
    };
    let mut store = factory.create(plan);
    let cell = cell_id(b"suite/case1/cell");
    let bytes = b"case1-staged-object-bytes";
    let blob = BlobRef::for_bytes(bytes);

    let res = store
        .reserve(cell, vec![blob])
        .map_err(|e| format!("reserve failed: {e}"))?;

    let staged = match store.install(&res, bytes) {
        Ok(s) => s,
        Err(_) if crash_point == Some(CrashPoint::ObjectStaging) => {
            let reopened = factory.crash_and_reopen(store);
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                "staging crash must preserve genesis head",
            )?;
            check(
                reopened.read(&blob).is_none(),
                "staging crash must not expose staged bytes",
            )?;
            return Ok("staging crash kept blob invisible and head unchanged".to_owned());
        }
        Err(e) => return Err(format!("unexpected install error: {e}")),
    };

    // Must NOT be readable before commit!
    check(
        store.read(&blob).is_none(),
        "blob became readable through BlobStore::read after install before commit",
    )?;

    if let Err(e) = store.persist(&staged) {
        if crash_point == Some(CrashPoint::Persistence) {
            let reopened = factory.crash_and_reopen(store);
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                "persistence crash must preserve genesis head",
            )?;
            check(
                reopened.read(&blob).is_none(),
                "persistence crash must not expose unpublished bytes",
            )?;
            return Ok("persistence crash kept blob invisible and head unchanged".to_owned());
        }
        return Err(format!("unexpected persist error: {e}"));
    }

    // STILL must NOT be readable before the cell transaction publishes its root!
    check(
        store.read(&blob).is_none(),
        "blob became readable through BlobStore::read after persist before root commit",
    )?;

    let (mut writer, _epoch) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let write = CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case1/r1")]).with_staged(staged),
        key: idem_key(b"case1/k1"),
    };

    let commit_res = writer.commit(write);
    drop(writer);
    let reopened = factory.crash_and_reopen(store);

    match crash_point {
        Some(CrashPoint::FenceCheck | CrashPoint::MetadataCommit) => {
            check(
                commit_res == Err(CellFault::Durability),
                format!("expected Durability fault at {crash_point:?}, got {commit_res:?}"),
            )?;
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                "pre-commit crash must leave genesis head intact",
            )?;
            check(
                reopened.read(&blob).is_none(),
                "pre-commit crash must keep staged blob unreadable",
            )?;
            Ok(format!(
                "pre-commit crash {crash_point:?} preserved prior head and invisibility"
            ))
        }
        Some(CrashPoint::Acknowledgement) => {
            let head = reopened.head(cell);
            check(
                head != GENESIS_COMMIT_REF,
                "ack crash must preserve committed head on reopen",
            )?;
            check(
                reopened.read(&blob).as_deref() == Some(bytes.as_slice()),
                "ack crash must leave published blob durable and readable on reopen",
            )?;
            Ok("ack crash preserved committed head and durable blob".to_owned())
        }
        None => {
            let committed_ref = commit_res.map_err(|e| format!("commit failed: {e}"))?;
            check(
                reopened.head(cell) == committed_ref,
                format!(
                    "reopened head {:?} did not match committed ref {:?}",
                    reopened.head(cell),
                    committed_ref
                ),
            )?;
            check(
                reopened.read(&blob).as_deref() == Some(bytes.as_slice()),
                "published blob must be readable with exact bytes after commit and reopen",
            )?;
            Ok("root-last visibility verified before and after commit".to_owned())
        }
        _ => Err(format!("unexpected crash point {crash_point:?}")),
    }
}

/// Case 2: `one_next_commit_per_predecessor`.
fn case_one_next_commit<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case2/cell");
    let (mut writer, _epoch) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let w1 = CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case2/win")]),
        key: idem_key(b"case2/k1"),
    };
    let w2 = CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case2/lose")]),
        key: idem_key(b"case2/k2"),
    };

    let win_ref = writer
        .commit(w1)
        .map_err(|e| format!("first commit should succeed: {e}"))?;
    check(
        win_ref != GENESIS_COMMIT_REF,
        "winning commit ref must advance past genesis",
    )?;
    let lose_res = writer.commit(w2);
    check(
        lose_res == Err(CellFault::StaleExpected { current: win_ref }),
        format!(
            "second writer against same predecessor must get StaleExpected({win_ref:?}), got {lose_res:?}"
        ),
    )?;
    drop(writer);

    let reopened = factory.crash_and_reopen(store);
    check(
        reopened.head(cell) == win_ref,
        "winning head must survive reopen",
    )?;
    Ok("single successor per predecessor enforced".to_owned())
}

/// Case 3: `exact_retry_after_head_advance`.
fn case_exact_retry_after_advance<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case3/cell");
    let (mut writer, _epoch) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let k1 = idem_key(b"case3/k1");
    let p1 = CanonicalBatch::new(vec![rec(b"case3/r1")])
        .with_idem_payload(b"disp-1".to_vec(), b"rcpt-1".to_vec());
    let ref1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: p1.clone(),
            key: k1,
        })
        .map_err(|e| format!("commit 1 failed: {e}"))?;

    let ref2 = writer
        .commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![rec(b"case3/r2")]),
            key: idem_key(b"case3/k2"),
        })
        .map_err(|e| format!("commit 2 failed: {e}"))?;
    check(ref2 != ref1, "commit 2 must advance head")?;

    // Exact retry of k1 with original expected=GENESIS_COMMIT_REF after head moved to ref2.
    let retry_ref = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: p1,
            key: k1,
        })
        .map_err(|e| format!("exact retry after head advance must return original ref, got {e}"))?;
    check(
        retry_ref == ref1,
        format!("retry returned {retry_ref:?}, expected original {ref1:?}"),
    )?;
    drop(writer);
    check(
        store.head(cell) == ref2,
        "exact retry must not mutate the advanced head",
    )?;
    Ok("exact retry after head advance returned original ref without mutation".to_owned())
}

/// Case 4: `key_conflict`.
fn case_key_conflict<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case4/cell");
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let key = idem_key(b"case4/k");
    let ref1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case4/p1")]),
            key,
        })
        .map_err(|e| format!("initial commit failed: {e}"))?;

    let conflict = writer.commit(CellWrite {
        expected: ref1,
        proposal: CanonicalBatch::new(vec![rec(b"case4/p2")]),
        key,
    });
    check(
        conflict == Err(CellFault::KeyConflict),
        format!("same key with different proposal must return KeyConflict, got {conflict:?}"),
    )?;
    drop(writer);
    check(
        store.head(cell) == ref1,
        "key conflict must leave head unchanged",
    )?;
    Ok("same key with different proposal refused with KeyConflict".to_owned())
}

/// Case 5: `in_progress_retry`.
fn case_in_progress_retry<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case5/cell");
    let key = idem_key(b"case5/k");
    let proposal = CanonicalBatch::new(vec![rec(b"case5/p1")]);
    let disp = b"frr.idem.disposition/1:in_progress".to_vec();

    store
        .plant_in_progress_idem(cell, key, proposal.proposal_digest(), disp.clone())
        .map_err(|e| format!("plant_in_progress_idem failed: {e}"))?;

    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let retry = writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal,
        key,
    });
    check(
        retry
            == Err(CellFault::InProgress {
                disposition: disp.clone(),
            }),
        format!("in-progress retry must return durable disposition, got {retry:?}"),
    )?;

    // Different proposal under the same in-progress key must still be KeyConflict.
    let diff = writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case5/p2")]),
        key,
    });
    check(
        diff == Err(CellFault::KeyConflict),
        format!("different proposal on in-progress key must be KeyConflict, got {diff:?}"),
    )?;
    drop(writer);
    check(
        store.head(cell) == GENESIS_COMMIT_REF,
        "in-progress retry must not mutate head",
    )?;
    Ok("in-progress retry returned durable disposition without starting second write".to_owned())
}

/// Case 6a: `fence_lower_epoch`.
fn case_fence_lower_epoch<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case6a/cell");
    let (mut old_writer, e1) = store
        .acquire(cell)
        .map_err(|e| format!("acquire 1 failed: {e}"))?;
    let (_new_writer, e2) = store
        .acquire(cell)
        .map_err(|e| format!("acquire 2 failed: {e}"))?;
    check(e2 > e1, format!("epoch must advance: e1={e1}, e2={e2}"))?;

    let res = old_writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case6a/stale")]),
        key: idem_key(b"case6a/k1"),
    });
    check(
        res == Err(CellFault::Fenced { current_epoch: e2 }),
        format!("lower-epoch write must fail closed with Fenced({e2}), got {res:?}"),
    )?;
    drop(old_writer);
    check(
        store.head(cell) == GENESIS_COMMIT_REF,
        "fenced write must leave head unchanged",
    )?;
    Ok("lower-epoch write failed closed".to_owned())
}

/// Case 6b: `fence_equal_epoch_conflict`.
fn case_fence_equal_epoch_conflict<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case6b/cell");
    let (_active, epoch) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let mut rival = store
        .rival_equal_epoch_writer(cell)
        .map_err(|e| format!("rival writer setup failed: {e}"))?;

    let res = rival.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case6b/rival")]),
        key: idem_key(b"case6b/k1"),
    });
    check(
        res == Err(CellFault::Fenced {
            current_epoch: epoch,
        }),
        format!(
            "equal-epoch conflicting writer must fail closed with Fenced({epoch}), got {res:?}"
        ),
    )?;
    drop(rival);
    check(
        store.head(cell) == GENESIS_COMMIT_REF,
        "rival equal-epoch commit must leave head unchanged",
    )?;
    Ok("equal-epoch conflicting writer failed closed".to_owned())
}

/// Case 7: `lease_transfer`.
fn case_lease_transfer<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case7/cell");
    let (mut w1, e1) = store
        .acquire(cell)
        .map_err(|e| format!("acquire 1 failed: {e}"))?;
    let ref1 = w1
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case7/c1")]),
            key: idem_key(b"case7/k1"),
        })
        .map_err(|e| format!("w1 commit 1 failed: {e}"))?;

    let (mut w2, e2) = store
        .acquire(cell)
        .map_err(|e| format!("acquire 2 failed: {e}"))?;
    check(e2 > e1, "lease transfer must advance epoch")?;

    let w1_after = w1.commit(CellWrite {
        expected: ref1,
        proposal: CanonicalBatch::new(vec![rec(b"case7/c2-stale")]),
        key: idem_key(b"case7/k2-stale"),
    });
    check(
        w1_after == Err(CellFault::Fenced { current_epoch: e2 }),
        format!("prior writer must fail closed after transfer, got {w1_after:?}"),
    )?;

    let ref2 = w2
        .commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![rec(b"case7/c2")]),
            key: idem_key(b"case7/k2"),
        })
        .map_err(|e| format!("new lease holder commit failed: {e}"))?;
    drop(w1);
    drop(w2);

    let reopened = factory.crash_and_reopen(store);
    check(
        reopened.head(cell) == ref2 && reopened.current_epoch(cell) == e2,
        "transferred lease epoch and commit must survive reopen",
    )?;
    Ok("lease transfer advanced epoch and invalidated prior writer".to_owned())
}

/// Case 8: `crash_cut_{staging,persistence,fence_check,metadata_commit,ack}`.
fn case_crash_cut<D: DriverFactory>(
    factory: &D,
    seed: u64,
    point: CrashPoint,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::at(point, 1, seed));
    let cell = cell_id(b"suite/case8/cell");
    let bytes = b"case8-crash-cut-staged-payload";
    let blob = BlobRef::for_bytes(bytes);
    let key = idem_key(b"case8/k1");
    let disp = b"frr.idem.disposition/1:committed".to_vec();
    let rcpt = b"receipt-case8".to_vec();

    let res = store
        .reserve(cell, vec![blob])
        .map_err(|e| format!("reserve failed: {e}"))?;

    let staged = match store.install(&res, bytes) {
        Ok(s) => s,
        Err(_) if point == CrashPoint::ObjectStaging => {
            let reopened = factory.crash_and_reopen(store);
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                "crash at staging must preserve genesis head",
            )?;
            check(
                reopened.lookup(&key).is_none(),
                "crash at staging must leave no idempotency row",
            )?;
            check(
                reopened.active_reservations(cell).is_empty(),
                "reopen after staging crash must resolve active reservation by abort",
            )?;
            check(
                reopened.read(&blob).is_none(),
                "crash at staging must leave blob unreadable",
            )?;
            return Ok("crash_cut_staging verified".to_owned());
        }
        Err(e) => return Err(format!("install failed unexpectedly at {point:?}: {e}")),
    };

    if let Err(e) = store.persist(&staged) {
        if point == CrashPoint::Persistence {
            let reopened = factory.crash_and_reopen(store);
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                "crash at persistence must preserve genesis head",
            )?;
            check(
                reopened.lookup(&key).is_none(),
                "crash at persistence must leave no idempotency row",
            )?;
            check(
                reopened.active_reservations(cell).is_empty(),
                "reopen after persistence crash must resolve active reservation by abort",
            )?;
            check(
                reopened.read(&blob).is_none(),
                "crash at persistence must leave blob unreadable",
            )?;
            return Ok("crash_cut_persistence verified".to_owned());
        }
        return Err(format!("persist failed unexpectedly at {point:?}: {e}"));
    }

    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let proposal = CanonicalBatch::new(vec![rec(b"case8/r1")])
        .with_staged(staged)
        .with_idem_payload(disp.clone(), rcpt.clone());
    let commit_res = writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: proposal.clone(),
        key,
    });
    drop(writer);

    let mut reopened = factory.crash_and_reopen(store);

    match point {
        CrashPoint::FenceCheck | CrashPoint::MetadataCommit => {
            check(
                commit_res == Err(CellFault::Durability),
                format!("expected Durability fault at {point:?}, got {commit_res:?}"),
            )?;
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF,
                format!("crash at {point:?} must preserve prior head"),
            )?;
            check(
                reopened.lookup(&key).is_none(),
                format!("crash at {point:?} must leave no idempotency row"),
            )?;
            check(
                reopened.read(&blob).is_none(),
                format!("crash at {point:?} must leave staged blob unreachable"),
            )?;
            let report = reopened.reclaim(&RetentionPolicy::complete_empty());
            check(
                report.executed && !reopened.blob_exists_in_storage(&blob),
                format!("staged blob orphaned by {point:?} crash must be reclaimable"),
            )?;
            Ok(format!("crash_cut_{} verified", point.as_str()))
        }
        CrashPoint::Acknowledgement => {
            // If commit returned Ok(ref), that acknowledged ref MUST survive reopen.
            // If commit returned Err(Durability) (lost ack after durable commit), the new head
            // MUST be published, every referenced object durable & readable, and exact retry returns it.
            let head = reopened.head(cell);
            check(
                head != GENESIS_COMMIT_REF,
                format!(
                    "crash at ack lost committed head (commit_res={commit_res:?}, reopened head=genesis)"
                ),
            )?;
            if let Ok(acked_ref) = commit_res {
                check(
                    head == acked_ref,
                    format!(
                        "acknowledged commit {acked_ref:?} differs from reopened head {head:?}"
                    ),
                )?;
            }
            check(
                reopened.read(&blob).as_deref() == Some(bytes.as_slice()),
                "reopened head after ack crash referenced missing or unreadable blob",
            )?;
            let row = reopened
                .lookup(&key)
                .ok_or_else(|| "ack crash must preserve committed idempotency row".to_owned())?;
            check(
                row.state == IdemState::Committed && row.disposition == disp && row.receipt == rcpt,
                "ack crash idempotency row state/bytes corrupted",
            )?;

            // Client retries after lost ack with original expected=GENESIS_COMMIT_REF.
            let (mut w2, _) = reopened
                .acquire(cell)
                .map_err(|e| format!("reopen acquire failed (cell corrupted?): {e}"))?;
            let retry_ref = w2
                .commit(CellWrite {
                    expected: GENESIS_COMMIT_REF,
                    proposal,
                    key,
                })
                .map_err(|e| format!("exact retry after lost ack failed: {e}"))?;
            check(
                retry_ref == head,
                format!("exact retry returned {retry_ref:?}, expected {head:?}"),
            )?;
            Ok("crash_cut_acknowledgement verified with durable blob and exact retry".to_owned())
        }
        _ => Err(format!("unreachable crash point {point:?}")),
    }
}

/// Case 9: `abandoned_staged_blob`.
fn case_abandoned_staged_blob<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    // Part A: explicit abandon makes blob eligible for reclamation.
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case9/cell");
    let bytes_a = b"case9-abandoned-explicit";
    let blob_a = BlobRef::for_bytes(bytes_a);
    let res_a = store
        .reserve(cell, vec![blob_a])
        .map_err(|e| format!("reserve A failed: {e}"))?;
    let staged_a = store
        .install(&res_a, bytes_a)
        .map_err(|e| format!("install A failed: {e}"))?;
    store
        .persist(&staged_a)
        .map_err(|e| format!("persist A failed: {e}"))?;
    store
        .abandon(&res_a)
        .map_err(|e| format!("abandon A failed: {e}"))?;

    let rep_a = store.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep_a.executed && rep_a.reclaimed_blobs.contains(&blob_a),
        "explicitly abandoned blob must be reclaimed",
    )?;
    check(
        !store.blob_exists_in_storage(&blob_a),
        "reclaimed abandoned blob must no longer exist in storage",
    )?;

    // Part B: crash before metadata commit leaves unreachable staged blob that reclaim collects.
    let mut store_b = factory.create(CrashPlan::at(CrashPoint::MetadataCommit, 1, seed));
    let bytes_b = b"case9-abandoned-crash";
    let blob_b = BlobRef::for_bytes(bytes_b);
    let res_b = store_b
        .reserve(cell, vec![blob_b])
        .map_err(|e| format!("reserve B failed: {e}"))?;
    let staged_b = store_b
        .install(&res_b, bytes_b)
        .map_err(|e| format!("install B failed: {e}"))?;
    store_b
        .persist(&staged_b)
        .map_err(|e| format!("persist B failed: {e}"))?;
    let (mut writer_b, _) = store_b
        .acquire(cell)
        .map_err(|e| format!("acquire B failed: {e}"))?;
    let _ = writer_b.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case9/rb")]).with_staged(staged_b),
        key: idem_key(b"case9/kb"),
    });
    drop(writer_b);

    let mut reopened_b = factory.crash_and_reopen(store_b);
    let rep_b = reopened_b.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep_b.executed && rep_b.reclaimed_blobs.contains(&blob_b),
        "crash-orphaned staged blob must be reclaimed after reopen",
    )?;
    Ok("explicitly abandoned and crash-orphaned staged blobs reclaimed".to_owned())
}

/// Case 10: `missing_referenced_blob`.
fn case_missing_referenced_blob<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case10/cell");
    let bytes = b"case10-blob-will-be-lost";
    let blob = BlobRef::for_bytes(bytes);
    let res = store
        .reserve(cell, vec![blob])
        .map_err(|e| format!("reserve failed: {e}"))?;
    let staged = store
        .install(&res, bytes)
        .map_err(|e| format!("install failed: {e}"))?;
    store
        .persist(&staged)
        .map_err(|e| format!("persist failed: {e}"))?;

    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let _head = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case10/r1")]).with_staged(staged),
            key: idem_key(b"case10/k1"),
        })
        .map_err(|e| format!("commit failed: {e}"))?;
    drop(writer);

    // Simulate missing referenced blob on storage prior to reopen.
    store.corrupt_drop_blob(blob);
    let mut reopened = factory.crash_and_reopen(store);

    let acq = reopened.acquire(cell);
    check(
        matches!(
            acq,
            Err(CellFault::CellCorrupted {
                cell: c,
                missing_blob: b,
            }) if c == cell && b == blob
        ),
        format!(
            "corrupted cell must fail closed with CellCorrupted on acquire, got {:?}",
            acq.err()
        ),
    )?;
    Ok("missing referenced blob detected on reopen and cell stayed closed".to_owned())
}

/// Case 11: `stale_cross_cell_reference`.
fn case_stale_cross_cell_reference<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell_a = cell_id(b"suite/case11/cell-a");
    let cell_b = cell_id(b"suite/case11/cell-b");

    let (mut wa, _) = store
        .acquire(cell_a)
        .map_err(|e| format!("acquire A failed: {e}"))?;
    let obj_a1 = InlineObject::new(b"case11-a1".to_vec());
    let ref_a1 = wa
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case11/a1")]).with_inline(obj_a1),
            key: idem_key(b"case11/ka1"),
        })
        .map_err(|e| format!("commit A1 failed: {e}"))?;
    let anchor_a1 = AnchorRef::from_digest(ref_a1.digest());

    let obj_a2 = InlineObject::new(b"case11-a2".to_vec());
    let blob_a2 = obj_a2.blob();
    let ref_a2 = wa
        .commit(CellWrite {
            expected: ref_a1,
            proposal: CanonicalBatch::new(vec![rec(b"case11/a2")]).with_inline(obj_a2),
            key: idem_key(b"case11/ka2"),
        })
        .map_err(|e| format!("commit A2 failed: {e}"))?;
    let anchor_a2 = AnchorRef::from_digest(ref_a2.digest());
    drop(wa);

    let (mut wb, _) = store
        .acquire(cell_b)
        .map_err(|e| format!("acquire B failed: {e}"))?;

    // Naming blob_a2 at stale anchor_a1 (before blob_a2 existed in Cell A) must be refused!
    let stale_ref = CrossCellRef {
        target_cell: cell_a,
        target_anchor: anchor_a1,
        blob: blob_a2,
    };
    let stale_res = wb.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case11/b-stale")]).with_cross_cell_ref(stale_ref),
        key: idem_key(b"case11/kb-stale"),
    });
    check(
        stale_res
            == Err(CellFault::InvalidCrossCellRef {
                target_cell: cell_a,
                anchor: anchor_a1,
                blob: blob_a2,
            }),
        format!("stale cross-cell reference must fail with InvalidCrossCellRef, got {stale_res:?}"),
    )?;

    // Valid cross-cell reference at anchor_a2 succeeds.
    let valid_ref = CrossCellRef {
        target_cell: cell_a,
        target_anchor: anchor_a2,
        blob: blob_a2,
    };
    let valid_res = wb.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case11/b-ok")]).with_cross_cell_ref(valid_ref),
        key: idem_key(b"case11/kb-ok"),
    });
    check(
        valid_res.is_ok(),
        format!("valid cross-cell reference at anchor_a2 should succeed, got {valid_res:?}"),
    )?;
    Ok("stale cross-cell reference refused; valid cross-cell reference accepted".to_owned())
}

/// Case 12a: `reclaim_vs_publish_race`.
fn case_reclaim_vs_publish_race<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case12a/cell");
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let b1 = InlineObject::new(b"case12a-commit1".to_vec());
    let ref1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case12a/c1")]).with_inline(b1),
            key: idem_key(b"case12a/k1"),
        })
        .map_err(|e| format!("commit 1 failed: {e}"))?;

    // Reserve, install, and persist blob2 for the next publish.
    let bytes2 = b"case12a-staged-for-publish";
    let blob2 = BlobRef::for_bytes(bytes2);
    let res2 = store
        .reserve(cell, vec![blob2])
        .map_err(|e| format!("reserve failed: {e}"))?;
    let staged2 = store
        .install(&res2, bytes2)
        .map_err(|e| format!("install failed: {e}"))?;
    store
        .persist(&staged2)
        .map_err(|e| format!("persist failed: {e}"))?;

    // Maintenance pass runs before publish completes; active reservation must protect blob2!
    let rep = store.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep.executed && !rep.reclaimed_blobs.contains(&blob2),
        "reclaim deleted blob protected by active planned-root reservation before publish",
    )?;

    let ref2 = writer
        .commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![rec(b"case12a/c2")]).with_staged(staged2),
            key: idem_key(b"case12a/k2"),
        })
        .map_err(|e| format!("publish after interleaved reclaim failed: {e}"))?;
    drop(writer);

    let reopened = factory.crash_and_reopen(store);
    check(
        reopened.head(cell) == ref2 && reopened.read(&blob2).as_deref() == Some(bytes2.as_slice()),
        "published blob protected across reclaim must survive reopen",
    )?;
    Ok("planned-root reservation protected staged bytes across reclaim before publish".to_owned())
}

/// Case 12b: `reclaim_vs_install_race`.
fn case_reclaim_vs_install_race<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case12b/cell");
    let bytes = b"case12b-installed-bytes";
    let blob = BlobRef::for_bytes(bytes);

    let res = store
        .reserve(cell, vec![blob])
        .map_err(|e| format!("reserve failed: {e}"))?;
    let staged = store
        .install(&res, bytes)
        .map_err(|e| format!("install failed: {e}"))?;
    store
        .persist(&staged)
        .map_err(|e| format!("persist failed: {e}"))?;

    let rep = store.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep.executed && store.blob_exists_in_storage(&blob),
        "reclaim removed staged bytes protected by active reservation during install window",
    )?;

    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case12b/c1")]).with_staged(staged),
            key: idem_key(b"case12b/k1"),
        })
        .map_err(|e| format!("commit after install-window reclaim failed: {e}"))?;
    drop(writer);

    check(
        store.read(&blob).as_deref() == Some(bytes.as_slice()),
        "installed blob must remain readable after publish",
    )?;
    Ok("reclaim serialized safely with active install reservation".to_owned())
}

/// Case 13a: `reader_pin_survives_reclaim`.
fn case_reader_pin_survives_reclaim<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case13a/cell");
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let bytes1 = b"case13a-historical-blob-1";
    let obj1 = InlineObject::new(bytes1.to_vec());
    let blob1 = obj1.blob();
    let ref1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case13a/c1")]).with_inline(obj1),
            key: idem_key(b"case13a/k1"),
        })
        .map_err(|e| format!("commit 1 failed: {e}"))?;
    let anchor1 = AnchorRef::from_digest(ref1.digest());

    let pin = store
        .pin(cell, anchor1)
        .ok_or_else(|| "pin on anchor1 failed".to_owned())?;

    let obj2 = InlineObject::new(b"case13a-head-blob-2".to_vec());
    let _ref2 = writer
        .commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![rec(b"case13a/c2")]).with_inline(obj2),
            key: idem_key(b"case13a/k2"),
        })
        .map_err(|e| format!("commit 2 failed: {e}"))?;
    drop(writer);

    let rep1 = store.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep1.executed && !rep1.reclaimed_blobs.contains(&blob1),
        "reclaim deleted blob1 while active ReaderPin held anchor1",
    )?;
    check(
        pin.read_blob(&blob1).as_deref() == Some(bytes1.as_slice()),
        "pinned historical blob1 must remain readable across reclaim and later commits",
    )?;

    drop(pin);
    let rep2 = store.reclaim(&RetentionPolicy::complete_empty());
    check(
        rep2.executed && rep2.reclaimed_blobs.contains(&blob1),
        "dropping pin must make unreferenced historical blob1 eligible for reclamation",
    )?;
    Ok("active reader pin protected historical anchor across reclaim; drop freed it".to_owned())
}

/// Case 13b: `retained_reader_resume`.
fn case_retained_reader_resume<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case13b/cell");
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let bytes1 = b"case13b-retained-historical";
    let obj1 = InlineObject::new(bytes1.to_vec());
    let blob1 = obj1.blob();
    let ref1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case13b/c1")]).with_inline(obj1),
            key: idem_key(b"case13b/k1"),
        })
        .map_err(|e| format!("commit 1 failed: {e}"))?;
    let anchor1 = AnchorRef::from_digest(ref1.digest());

    let obj2 = InlineObject::new(b"case13b-new-head".to_vec());
    writer
        .commit(CellWrite {
            expected: ref1,
            proposal: CanonicalBatch::new(vec![rec(b"case13b/c2")]).with_inline(obj2),
            key: idem_key(b"case13b/k2"),
        })
        .map_err(|e| format!("commit 2 failed: {e}"))?;
    drop(writer);

    // No live pin during reclaim, but compartment retention policy promises anchor1!
    let policy = RetentionPolicy::complete_empty().with_retained_anchor(cell, anchor1);
    let rep = store.reclaim(&policy);
    check(
        rep.executed && !rep.reclaimed_blobs.contains(&blob1),
        "reclaim deleted blob under a promised retained historical anchor",
    )?;

    let resumed_pin = store
        .pin(cell, anchor1)
        .ok_or_else(|| "resumed pin on retained anchor1 failed".to_owned())?;
    check(
        resumed_pin.read_blob(&blob1).as_deref() == Some(bytes1.as_slice()),
        "resumed reader could not read retained historical blob after reclaim",
    )?;
    Ok("retained historical anchor survived reclaim and allowed reader resume".to_owned())
}

/// Case 14: `partial_census_closes_reclaim`.
fn case_partial_census_closes_reclaim<D: DriverFactory>(
    factory: &D,
    seed: u64,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case14/cell");
    let bytes = b"case14-abandoned-garbage";
    let blob = BlobRef::for_bytes(bytes);

    let res = store
        .reserve(cell, vec![blob])
        .map_err(|e| format!("reserve failed: {e}"))?;
    let staged = store
        .install(&res, bytes)
        .map_err(|e| format!("install failed: {e}"))?;
    store
        .persist(&staged)
        .map_err(|e| format!("persist failed: {e}"))?;
    store
        .abandon(&res)
        .map_err(|e| format!("abandon failed: {e}"))?;

    let rep = store.reclaim(&RetentionPolicy::partial_census());
    check(
        !rep.executed && rep.closed_reason == Some(ReclaimClosedReason::PartialCensus),
        format!("partial census must leave reclamation closed, got {rep:?}"),
    )?;
    check(
        rep.reclaimed_blobs.is_empty() && store.blob_exists_in_storage(&blob),
        "partial census must not delete any blobs",
    )?;
    Ok("partial root census kept reclamation closed".to_owned())
}

/// Case 15: `isolation`.
fn case_isolation<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cell_a = cell_id(b"suite/case15/cell-a");
    let cell_b = cell_id(b"suite/case15/cell-b");

    let (mut wa, _) = store
        .acquire(cell_a)
        .map_err(|e| format!("acquire A failed: {e}"))?;
    let bytes_a1 = b"case15-a1";
    let obj_a1 = InlineObject::new(bytes_a1.to_vec());
    let blob_a1 = obj_a1.blob();
    let ref_a1 = wa
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"case15/a1")]).with_inline(obj_a1),
            key: idem_key(b"case15/ka1"),
        })
        .map_err(|e| format!("commit A1 failed: {e}"))?;
    let anchor_a1 = AnchorRef::from_digest(ref_a1.digest());

    let pin_a = store
        .pin(cell_a, anchor_a1)
        .ok_or_else(|| "pin A1 failed".to_owned())?;

    // Uncommitted staged write on cell B must be invisible to readers of every cell.
    let bytes_b_uncommitted = b"case15-b-uncommitted";
    let blob_b = BlobRef::for_bytes(bytes_b_uncommitted);
    let res_b = store
        .reserve(cell_b, vec![blob_b])
        .map_err(|e| format!("reserve B failed: {e}"))?;
    let staged_b = store
        .install(&res_b, bytes_b_uncommitted)
        .map_err(|e| format!("install B failed: {e}"))?;
    store
        .persist(&staged_b)
        .map_err(|e| format!("persist B failed: {e}"))?;

    check(
        store.read(&blob_b).is_none() && pin_a.read_blob(&blob_b).is_none(),
        "uncommitted write in cell B leaked to reader",
    )?;

    // Concurrent commit on cell A must not disturb pin_a's snapshot.
    let obj_a2 = InlineObject::new(b"case15-a2".to_vec());
    let blob_a2 = obj_a2.blob();
    wa.commit(CellWrite {
        expected: ref_a1,
        proposal: CanonicalBatch::new(vec![rec(b"case15/a2")]).with_inline(obj_a2),
        key: idem_key(b"case15/ka2"),
    })
    .map_err(|e| format!("commit A2 failed: {e}"))?;
    drop(wa);

    check(
        pin_a.prefix().commits.len() == 1
            && pin_a.read_blob(&blob_a1).as_deref() == Some(bytes_a1.as_slice())
            && pin_a.read_blob(&blob_a2).is_none(),
        "reader pin must see a stable committed prefix during concurrent commits",
    )?;
    Ok("isolation of uncommitted writes and pinned prefixes verified".to_owned())
}

/// Case 16: `projection_rebuild`.
fn case_projection_rebuild<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    fn fold_view(commits: &[crate::cell::CellCommit]) -> Digest {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"frr.store.suite.projection/1\0");
        for c in commits {
            buf.extend_from_slice(&c.seq.to_be_bytes());
            buf.extend_from_slice(c.commit_ref().digest().as_bytes());
            for r in &c.object_roots {
                buf.extend_from_slice(r.as_bytes());
            }
        }
        Digest::hash(&buf)
    }

    let mut store = factory.create(CrashPlan::none(seed));
    let cell = cell_id(b"suite/case16/cell");
    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    let mut expected_ref = GENESIS_COMMIT_REF;
    let mut anchors = Vec::new();
    let mut incremental_commits = Vec::new();
    let mut incremental_views = Vec::new();

    for i in 0u8..4 {
        let payload = format!("case16-step-{i}");
        let obj = InlineObject::new(payload.as_bytes().to_vec());
        let cref = writer
            .commit(CellWrite {
                expected: expected_ref,
                proposal: CanonicalBatch::new(vec![rec(payload.as_bytes())]).with_inline(obj),
                key: idem_key(payload.as_bytes()),
            })
            .map_err(|e| format!("commit {i} failed: {e}"))?;
        let anchor = AnchorRef::from_digest(cref.digest());
        let prefix = store
            .resolve(cell, anchor)
            .ok_or_else(|| format!("resolve at step {i} failed"))?;
        incremental_commits.push(prefix.commits.last().cloned().ok_or("empty prefix")?);
        incremental_views.push(fold_view(&incremental_commits));
        anchors.push(anchor);
        expected_ref = cref;
    }
    drop(writer);

    // Stage an unavailable/uncommitted input; rebuilding from committed prefix must never admit it.
    let unavail = b"case16-uncommitted-input";
    let unavail_blob = BlobRef::for_bytes(unavail);
    let res = store
        .reserve(cell, vec![unavail_blob])
        .map_err(|e| format!("reserve failed: {e}"))?;
    let staged = store
        .install(&res, unavail)
        .map_err(|e| format!("install failed: {e}"))?;
    store
        .persist(&staged)
        .map_err(|e| format!("persist failed: {e}"))?;

    for (i, &anchor) in anchors.iter().enumerate() {
        let rebuilt_prefix = store
            .resolve(cell, anchor)
            .ok_or_else(|| format!("resolve rebuild {i} failed"))?;
        check(
            !rebuilt_prefix.contains_blob(&unavail_blob),
            "projection rebuild admitted an unavailable uncommitted input",
        )?;
        let rebuilt_view = fold_view(&rebuilt_prefix.commits);
        check(
            rebuilt_view == incremental_views[i],
            format!("rebuilt view at step {i} differed from incremental view"),
        )?;
    }
    Ok("projection rebuild matched incremental views and refused unavailable inputs".to_owned())
}

/// Case 17: `inline_small_object`.
fn case_inline_small_object<D: DriverFactory>(
    factory: &D,
    seed: u64,
    crash_point: Option<CrashPoint>,
) -> Result<String, String> {
    let plan = match crash_point {
        Some(pt) => CrashPlan::at(pt, 1, seed),
        None => CrashPlan::none(seed),
    };
    let mut store = factory.create(plan);
    let cell = cell_id(b"suite/case17/cell");
    let bytes = b"case17-inline-small-payload";
    let inline = InlineObject::new(bytes.to_vec());
    let blob = inline.blob();
    let key = idem_key(b"case17/k1");

    let (mut writer, _) = store
        .acquire(cell)
        .map_err(|e| format!("acquire failed: {e}"))?;
    let commit_res = writer.commit(CellWrite {
        expected: GENESIS_COMMIT_REF,
        proposal: CanonicalBatch::new(vec![rec(b"case17/r1")]).with_inline(inline),
        key,
    });
    drop(writer);
    let reopened = factory.crash_and_reopen(store);

    match crash_point {
        Some(CrashPoint::FenceCheck | CrashPoint::MetadataCommit) => {
            check(
                commit_res == Err(CellFault::Durability),
                format!("expected Durability at {crash_point:?}, got {commit_res:?}"),
            )?;
            check(
                reopened.head(cell) == GENESIS_COMMIT_REF && reopened.read(&blob).is_none(),
                "pre-commit crash must leave inline object absent",
            )?;
            Ok(format!(
                "inline object pre-commit crash {crash_point:?} verified"
            ))
        }
        Some(CrashPoint::Acknowledgement) => {
            check(
                reopened.head(cell) != GENESIS_COMMIT_REF
                    && reopened.read(&blob).as_deref() == Some(bytes.as_slice()),
                "inline object must survive ack crash identically to staged object",
            )?;
            Ok("inline object ack crash verified".to_owned())
        }
        None => {
            let cref = commit_res.map_err(|e| format!("inline commit failed: {e}"))?;
            check(
                reopened.head(cell) == cref
                    && reopened.read(&blob).as_deref() == Some(bytes.as_slice()),
                "inline object must survive clean commit and reopen",
            )?;
            Ok("inline small object clean commit verified".to_owned())
        }
        _ => Err(format!("unexpected crash point {crash_point:?}")),
    }
}

/// Case 18: `two_coordinate_cas`.
fn case_two_coordinate_cas<D: DriverFactory>(factory: &D, seed: u64) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let release_cell = cell_id(b"suite/case18/release-set");
    let (mut writer, _) = store
        .acquire(release_cell)
        .map_err(|e| format!("acquire failed: {e}"))?;

    // Single cell binds both (head coordinate, reader-roster version).
    let ref_v1_r1 = writer
        .commit(CellWrite {
            expected: GENESIS_COMMIT_REF,
            proposal: CanonicalBatch::new(vec![rec(b"head:v1"), rec(b"roster:v1")]),
            key: idem_key(b"case18/init"),
        })
        .map_err(|e| format!("init commit failed: {e}"))?;

    // Roster advances to v2 before Writer A's promotion lands.
    let ref_v1_r2 = writer
        .commit(CellWrite {
            expected: ref_v1_r1,
            proposal: CanonicalBatch::new(vec![rec(b"head:v1"), rec(b"roster:v2")]),
            key: idem_key(b"case18/roster-bump"),
        })
        .map_err(|e| format!("roster bump failed: {e}"))?;

    // Promotion prepared against superseded roster (expected ref_v1_r1) MUST fail!
    let stale_promo = writer.commit(CellWrite {
        expected: ref_v1_r1,
        proposal: CanonicalBatch::new(vec![rec(b"head:v2"), rec(b"roster:v1")]),
        key: idem_key(b"case18/promo-stale-roster"),
    });
    check(
        stale_promo == Err(CellFault::StaleExpected { current: ref_v1_r2 }),
        format!(
            "promotion against superseded roster must fail with StaleExpected({ref_v1_r2:?}), got {stale_promo:?}"
        ),
    )?;

    // Re-proposed against current combined head+roster succeeds.
    let ref_v2_r2 = writer
        .commit(CellWrite {
            expected: ref_v1_r2,
            proposal: CanonicalBatch::new(vec![rec(b"head:v2"), rec(b"roster:v2")]),
            key: idem_key(b"case18/promo-current-roster"),
        })
        .map_err(|e| format!("re-proposed promotion failed: {e}"))?;
    drop(writer);
    check(
        store.head(release_cell) == ref_v2_r2,
        "updated two-coordinate head must be visible",
    )?;
    Ok("two-coordinate head+roster CAS rejected superseded roster and admitted current".to_owned())
}

/// Case 19: `concurrent_append_and_query`.
fn case_concurrent_append_and_query<D: DriverFactory>(
    factory: &D,
    seed: u64,
    samples: &mut Vec<BacklogSample>,
) -> Result<String, String> {
    let mut store = factory.create(CrashPlan::none(seed));
    let cells = [
        cell_id(b"suite/case19/appender-0"),
        cell_id(b"suite/case19/appender-1"),
        cell_id(b"suite/case19/appender-2"),
    ];
    let mut writers: Vec<Box<dyn CellWriter>> = Vec::with_capacity(cells.len());
    let mut heads = [GENESIS_COMMIT_REF; 3];
    for &c in &cells {
        let (w, _) = store
            .acquire(c)
            .map_err(|e| format!("acquire failed: {e}"))?;
        writers.push(w);
    }

    let mut active_pins = Vec::new();
    let total_steps: u64 = 12;
    let mut committed_total: usize = 0;

    for step in 0..total_steps {
        let idx = (step as usize) % cells.len();
        let label = format!("case19-c{idx}-s{step}");
        let obj = InlineObject::new(label.as_bytes().to_vec());
        let blob = obj.blob();
        let cref = writers[idx]
            .commit(CellWrite {
                expected: heads[idx],
                proposal: CanonicalBatch::new(vec![rec(label.as_bytes())]).with_inline(obj),
                key: idem_key(label.as_bytes()),
            })
            .map_err(|e| format!("append step {step} failed: {e}"))?;
        heads[idx] = cref;
        committed_total += 1;

        // Interleaved reader pin on the updated cell + read verification on every existing pin.
        let anchor = AnchorRef::from_digest(cref.digest());
        let pin = store
            .pin(cells[idx], anchor)
            .ok_or_else(|| format!("pin at step {step} failed"))?;
        check(
            pin.read_blob(&blob).as_deref() == Some(label.as_bytes()),
            format!("pinned read at step {step} missed committed blob"),
        )?;
        check(
            pin.prefix().commits.len() == ((step as usize) / cells.len()) + 1,
            format!("prefix length mismatch at step {step}"),
        )?;
        active_pins.push(pin);
        if active_pins.len() > 4 {
            active_pins.remove(0);
        }

        // Verify every active pin still sees its exact monotonic committed prefix.
        for p in &active_pins {
            let mut prev_seq = 0u64;
            for c in &p.prefix().commits {
                check(
                    c.seq == prev_seq + 1,
                    format!(
                        "non-monotonic commit seq in prefix: prev={prev_seq}, cur={}",
                        c.seq
                    ),
                )?;
                prev_seq = c.seq;
            }
        }

        samples.push(BacklogSample {
            step,
            pending_appends: (total_steps - 1 - step) as usize,
            active_pins: active_pins.len(),
            committed_commits: committed_total,
        });
    }

    drop(active_pins);
    drop(writers);

    let reopened = factory.crash_and_reopen(store);
    for (idx, &cell) in cells.iter().enumerate() {
        check(
            reopened.head(cell) == heads[idx],
            format!("appender {idx} head did not survive reopen"),
        )?;
        let anchor = AnchorRef::from_digest(heads[idx].digest());
        let prefix = reopened
            .resolve(cell, anchor)
            .ok_or_else(|| format!("reopen resolve failed for appender {idx}"))?;
        check(
            prefix.commits.len() == 4,
            format!(
                "appender {idx} expected 4 commits, got {}",
                prefix.commits.len()
            ),
        )?;
    }

    // Verify genesis resolve always works for an untouched cell.
    let unused = cell_id(b"suite/case19/unused");
    check(
        reopened.resolve(unused, GENESIS_ANCHOR_REF).is_some(),
        "genesis resolve on empty cell must return empty prefix",
    )?;
    Ok(format!(
        "concurrent append and query verified across 3 appenders, {committed_total} commits, and {} backlog samples",
        samples.len()
    ))
}

/// Memory-driver binding of the semantic suite (`frr_store::suite::memory`, BD-0024.3).
pub mod memory {
    use super::*;

    /// [`DriverFactory`] backed by [`MemoryStore`].
    #[derive(Debug, Clone, Copy, Default)]
    pub struct MemoryDriverFactory;

    impl DriverFactory for MemoryDriverFactory {
        type Driver = MemoryStore;

        fn create(&self, plan: CrashPlan) -> Self::Driver {
            MemoryStore::with_crash_plan(plan)
        }

        fn crash_and_reopen(&self, driver: Self::Driver) -> Self::Driver {
            driver.reopen()
        }
    }

    /// Run the entire BD-0024.3 semantic suite on [`MemoryStore`] at every publication cut.
    pub fn run_full(seed: u64) -> SuiteReport {
        run_all(&MemoryDriverFactory, &SuitePlan::full(seed))
    }
}

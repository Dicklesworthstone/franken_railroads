//! BD-0043.1 (`frr-wiw.1.1`) clock discipline tests (Case 10 `host_reading_widened`
//! and monotonic deadline checks; Case 9 `monotonic_no_instant` is proved via
//! compile-fail doctests in `src/clock.rs`).

use std::cell::RefCell;
use std::collections::VecDeque;

use frr_core::Digest;
use frr_core::ids::{CellCommitRef, CellId};
use frr_core::time::witness::{
    CLOCK_WITNESSES_TOML, ClockSource, ClockWitness, ClockWitnessRegistry, CommitAnchor,
    CutoffPrecedence, ReadingStatus, SyncEvidence, SyncPolicyRef, WitnessError,
};
use frr_core::time::{ConversionPolicy, SmearFunctionId, TimeScale, UtcMillis};
use frr_runtime::clock::{
    DeadlineDuration, HostRealtimeWitnessAdapter, HostWallSampler, MonotonicDeadlineClock,
    WallObservation,
};

struct ScriptedSampler {
    samples: RefCell<VecDeque<WallObservation>>,
}

impl ScriptedSampler {
    fn new(items: impl IntoIterator<Item = WallObservation>) -> Self {
        Self {
            samples: RefCell::new(items.into_iter().collect()),
        }
    }
}

impl HostWallSampler for ScriptedSampler {
    fn sample_wall(&self) -> Result<WallObservation, WitnessError> {
        self.samples
            .borrow_mut()
            .pop_front()
            .ok_or(WitnessError::Overflow)
    }
}

fn sample_commit() -> CommitAnchor {
    CommitAnchor::new(
        CellId::from_digest(Digest::hash(b"clock-cell")),
        CellCommitRef::from_digest(Digest::hash(b"clock-commit")),
        1,
    )
}

fn sync_ok(bound_ms: u32) -> SyncEvidence {
    SyncEvidence::WithinBound {
        measured_bound_ms: bound_ms,
        record: Digest::hash(b"chrony-sync-record"),
    }
}

/// Case 10: a host reading across a simulated NTP backward step, forward step,
/// or repeated second produces widened `[earliest, latest]` bounds and sets
/// `ReadingStatus::BoundExceeded` (never a confident wrong reading). Also
/// verifies normal two-sample readings, before-only refusal, and smeared host
/// scale preservation.
#[test]
fn host_reading_widened() {
    let reg = ClockWitnessRegistry::from_toml(CLOCK_WITNESSES_TOML)
        .expect("parse registries/clock_witnesses.toml");
    let commit = sample_commit();

    // 1. Normal monotonically advancing two-sample reading within sync bound.
    let normal_adapter = HostRealtimeWitnessAdapter::from_registry(
        &reg,
        "local-host-profile-v1",
        ScriptedSampler::new([
            WallObservation::normal(UtcMillis::new(1_770_000_000_000)),
            WallObservation::normal(UtcMillis::new(1_770_000_000_020)),
        ]),
    )
    .expect("construct local host adapter");
    let b_ok = normal_adapter.begin_write().unwrap();
    let r_ok = normal_adapter
        .finish_after_durable_publish(b_ok, commit, sync_ok(20))
        .expect("normal reading succeeds");
    eprintln!("host_reading_widened (normal): {r_ok:?}");
    assert_eq!(r_ok.status(), ReadingStatus::Within);
    // precision_ms=10 + uncertainty_bound_ms=50 = 60 ms outward widening on each side.
    assert_eq!(
        r_ok.earliest(),
        Some(UtcMillis::new(1_770_000_000_000 - 60))
    );
    assert_eq!(r_ok.latest(), UtcMillis::new(1_770_000_000_020 + 60));

    // 2. Simulated backward NTP step (-2500 ms during write): widened + BoundExceeded.
    let backward_adapter = HostRealtimeWitnessAdapter::from_registry(
        &reg,
        "local-host-profile-v1",
        ScriptedSampler::new([
            WallObservation::normal(UtcMillis::new(1_770_000_005_000)),
            WallObservation::normal(UtcMillis::new(1_770_000_002_500)),
        ]),
    )
    .unwrap();
    let b_step = backward_adapter.begin_write().unwrap();
    let r_step = backward_adapter
        .finish_after_durable_publish(b_step, commit, sync_ok(15))
        .expect("backward step records BoundExceeded reading");
    eprintln!("host_reading_widened (NTP backward step): {r_step:?}");
    assert_eq!(r_step.status(), ReadingStatus::BoundExceeded);
    assert!(
        r_step.earliest().unwrap() <= UtcMillis::new(1_770_000_002_500 - 60),
        "earliest must widen below stepped-back sample"
    );
    assert!(
        r_step.latest() >= UtcMillis::new(1_770_000_005_000 + 60),
        "latest must widen above pre-step sample"
    );
    assert_eq!(
        r_step.precedence_vs(UtcMillis::new(1_780_000_000_000)),
        CutoffPrecedence::Unresolved,
        "BoundExceeded reading must never confer prospective cutoff eligibility"
    );

    // 3. Simulated repeated second during write: widens by >= 1000 ms and sets BoundExceeded.
    let repeat_adapter = HostRealtimeWitnessAdapter::from_registry(
        &reg,
        "local-host-profile-v1",
        ScriptedSampler::new([
            WallObservation::normal(UtcMillis::new(1_770_000_010_000)),
            WallObservation::repeated_second(UtcMillis::new(1_770_000_010_000)),
        ]),
    )
    .unwrap();
    let b_rep = repeat_adapter.begin_write().unwrap();
    let r_rep = repeat_adapter
        .finish_after_durable_publish(b_rep, commit, sync_ok(10))
        .expect("repeated second records widened BoundExceeded reading");
    eprintln!("host_reading_widened (repeated second): {r_rep:?}");
    assert_eq!(r_rep.status(), ReadingStatus::BoundExceeded);
    assert!(
        r_rep.latest().get() - r_rep.earliest().unwrap().get() >= 2_000,
        "repeated second must widen interval by at least 1000 ms on each side"
    );

    // 4. Before-only sample is rejected (never bounds durable publication).
    let before_only_err = normal_adapter
        .record_before_only(b_ok, commit, sync_ok(10))
        .expect_err("before-only sample must fail");
    assert_eq!(before_only_err, WitnessError::BeforeOnlySample);

    // 5. Smeared host witness preserves TimeScale::Smeared with its SmearFunctionId.
    let smear_fn = SmearFunctionId::from_registered(1);
    let smeared_witness = ClockWitness::new(
        "smeared-host-v1".parse().unwrap(),
        ClockSource::HostRealtime {
            sync_policy: SyncPolicyRef::from_digest(Digest::hash(b"smear-policy")),
        },
        TimeScale::Smeared { function: smear_fn },
        ConversionPolicy::SmearInverse {
            function: smear_fn,
            table: Digest::hash(b"leap-table-v1"),
        },
        10,
        550,
    )
    .expect("construct smeared witness");
    let smeared_adapter = HostRealtimeWitnessAdapter::new(
        smeared_witness,
        ScriptedSampler::new([
            WallObservation::normal(UtcMillis::new(1_770_000_020_000)),
            WallObservation::with_step(UtcMillis::new(1_770_000_020_010), 400),
        ]),
    )
    .unwrap();
    assert_eq!(smeared_adapter.smear_function(), Some(smear_fn));
    let b_smear = smeared_adapter.begin_write().unwrap();
    let r_smear = smeared_adapter
        .finish_after_durable_publish(b_smear, commit, sync_ok(10))
        .unwrap();
    assert_eq!(r_smear.status(), ReadingStatus::BoundExceeded);
    // Widened strictly beyond precision(10) + nominal(550) by observed step(400) = 960 ms each side.
    assert_eq!(
        r_smear.earliest(),
        Some(UtcMillis::new(1_770_000_020_000 - 960))
    );
    assert_eq!(r_smear.latest(), UtcMillis::new(1_770_000_020_010 + 960));
}

#[test]
fn monotonic_deadline_clock_durations_and_expiry() {
    let clk = MonotonicDeadlineClock::system();
    let mark = clk.mark();
    let zero = DeadlineDuration::ZERO;
    assert!(clk.is_expired(mark, zero));
    let generous = DeadlineDuration::from_millis(60_000);
    assert!(!clk.is_expired(mark, generous));
    assert!(clk.remaining(mark, generous) <= generous);
}

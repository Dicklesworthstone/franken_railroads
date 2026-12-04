//! Half-open validity membership (`ValidAt`, `covers`) and C-B1-01 constructor
//! tests (BD-0019.3 tests 1–7; plan §6.3, §8.6).

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::clock::{
    ClockError, EffectiveInstrumentWitness, StateObservationWitness, TimeBound,
    TransitionLagWitness, ValidWindow, Validity,
};
use frr_claim::provenance::{EvidenceRead, ProducerAccessProof};
use frr_claim::scope::{About, EstimandRef, ReadSetRef, RefClassRef, SpatialSupport};
use frr_claim::uu::RefClassAudit;
use frr_claim::validity::{HalfOpenCivil, Membership, covers, valid_at};
use frr_core::digest::ContentHash;
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId};
use frr_core::time::{Bound, Bounds, SourceArtifactRef, UtcMillis};

const MS_PER_MIN: i64 = 60_000;
const MS_PER_HOUR: i64 = 3_600_000;
const MS_PER_DAY: i64 = 86_400_000;

/// Base UTC day: 2025-06-01T00:00:00Z (non-leap year).
const DAY_2025_06_01: i64 = 1_748_736_000_000;
/// 2025-01-01T00:00:00Z (non-leap year; 2025 has 28 days in February).
const DATE_2025_01_01: i64 = 1_735_689_600_000;
/// 2025-01-30T00:00:00Z = Jan 1 + 29 days = Mar 1 - 30 days (non-leap year).
const DATE_2025_01_30: i64 = DATE_2025_01_01 + 29 * MS_PER_DAY;
/// 2025-03-01T00:00:00Z = Jan 1 + (31 + 28) days = Jan 1 + 59 days.
const DATE_2025_03_01: i64 = DATE_2025_01_01 + 59 * MS_PER_DAY;
/// 2025-09-30T00:00:00Z = Mar 1 + (31 + 30 + 31 + 30 + 31 + 31 + 29) = Mar 1 + 213 days.
const DATE_2025_09_30: i64 = DATE_2025_03_01 + 213 * MS_PER_DAY;
/// 2020-01-01T00:00:00Z.
const DATE_2020_01_01: i64 = 1_577_836_800_000;
/// 2030-01-01T00:00:00Z.
const DATE_2030_01_01: i64 = 1_893_456_000_000;

fn h(seed: u8) -> ContentHash {
    ContentHash::from_bytes([seed; 32])
}

fn anchor(seed: u8) -> AnchorRef {
    AnchorRef::from_digest(h(seed))
}

fn claim_id(seed: u8) -> ClaimId {
    ClaimId::from_digest(h(seed))
}

fn hh_mm(hour: i64, minute: i64) -> UtcMillis {
    UtcMillis::new(DAY_2025_06_01 + hour * MS_PER_HOUR + minute * MS_PER_MIN)
}

#[derive(Default)]
struct ValidityEvidence {
    unbounded_anchors: BTreeMap<ClaimId, AnchorRef>,
}

impl ValidityEvidence {
    fn register_unbounded(&mut self, witness: ClaimId, at_anchor: AnchorRef) {
        self.unbounded_anchors.insert(witness, at_anchor);
    }
}

impl EvidenceRead for ValidityEvidence {
    fn resolved_cut_eligible(&self, _cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        None
    }

    fn cut_anchor_time(&self, _cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        None
    }

    fn anchor_time(&self, _anchor: AnchorRef) -> Option<UtcMillis> {
        None
    }

    fn read_set_members(&self, _read_set: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        None
    }

    fn producer_access_proof(&self, _producer_access: ReadSetRef) -> Option<ProducerAccessProof> {
        None
    }

    fn estimand_about(&self, _estimand: EstimandRef) -> Option<About> {
        None
    }

    fn recomputed_source_digest(&self, _src: SourceArtifactRef) -> Option<ContentHash> {
        None
    }

    fn support_operation_admitted(
        &self,
        _parent_supports: &[SpatialSupport],
        _target: &SpatialSupport,
    ) -> bool {
        false
    }

    fn ref_class_audit(&self, _basis: RefClassRef) -> Option<RefClassAudit> {
        None
    }

    fn unbounded_witness_anchor(&self, witness: ClaimId) -> Option<AnchorRef> {
        self.unbounded_anchors.get(&witness).copied()
    }
}

/// Test 1 (BD-0019.3): interval-censored expiry `Between{10:00, 11:00}` yields
/// `Holds` at 09:59, `Unresolved` at 10:30, and `Inactive` at 11:00.
/// Killed by `mut-validat-any-window`.
#[test]
fn membership_censored_expiry() {
    let ev = ValidityEvidence::default();
    let a = anchor(1);
    let win = ValidWindow::new(
        TimeBound::Exact(hh_mm(8, 0)),
        TimeBound::between(hh_mm(10, 0), hh_mm(11, 0)).expect("ordered between"),
    )
    .expect("valid window");

    let at_0959 = valid_at(&[win], hh_mm(9, 59), a, &ev);
    let at_1030 = valid_at(&[win], hh_mm(10, 30), a, &ev);
    let at_1100 = valid_at(&[win], hh_mm(11, 0), a, &ev);

    println!("[test 1] 09:59={at_0959:?} 10:30={at_1030:?} 11:00={at_1100:?}");
    assert_eq!(at_0959, Membership::Holds, "09:59 is before censored end");
    assert_eq!(
        at_1030,
        Membership::Unresolved,
        "10:30 lies inside censored expiry [10:00, 11:00]"
    );
    assert_eq!(
        at_1100,
        Membership::Inactive,
        "11:00 is excluded by half-open end <= 11:00"
    );
}

/// Test 2 (BD-0019.3): shared exact boundary at 10:00 leaves the old right
/// `Inactive` and only the successor `Holds` (half-open `[start, end)`).
#[test]
fn membership_shared_boundary() {
    let ev = ValidityEvidence::default();
    let a = anchor(2);
    let old = ValidWindow::new(
        TimeBound::Exact(hh_mm(8, 0)),
        TimeBound::Exact(hh_mm(10, 0)),
    )
    .expect("old window");
    let successor = ValidWindow::new(
        TimeBound::Exact(hh_mm(10, 0)),
        TimeBound::Exact(hh_mm(12, 0)),
    )
    .expect("successor window");

    let old_at_1000 = valid_at(&[old], hh_mm(10, 0), a, &ev);
    let succ_at_1000 = valid_at(&[successor], hh_mm(10, 0), a, &ev);
    let old_before = valid_at(&[old], UtcMillis::new(hh_mm(10, 0).get() - 1), a, &ev);
    let succ_before = valid_at(&[successor], UtcMillis::new(hh_mm(10, 0).get() - 1), a, &ev);

    println!(
        "[test 2] at 10:00 old={old_at_1000:?} succ={succ_at_1000:?}; at 09:59:59.999 old={old_before:?} succ={succ_before:?}"
    );
    assert_eq!(old_at_1000, Membership::Inactive);
    assert_eq!(succ_at_1000, Membership::Holds);
    assert_eq!(old_before, Membership::Holds);
    assert_eq!(succ_before, Membership::Inactive);
}

/// Test 3 (BD-0019.3): traversal leg `[09:30, 10:30)` crossing censored expiry
/// `[10:00, 11:00]` is `Unresolved`; `[09:00, 09:59)` is `Holds`.
/// Killed by `mut-validat-any-window`.
#[test]
fn covers_crossing_leg() {
    let ev = ValidityEvidence::default();
    let a = anchor(3);
    let win = ValidWindow::new(
        TimeBound::Exact(hh_mm(8, 0)),
        TimeBound::between(hh_mm(10, 0), hh_mm(11, 0)).expect("ordered between"),
    )
    .expect("valid window");

    let crossing = HalfOpenCivil::new(hh_mm(9, 30), hh_mm(10, 30)).expect("valid leg");
    let inside = HalfOpenCivil::new(hh_mm(9, 0), hh_mm(9, 59)).expect("valid leg");
    let exact_edge = HalfOpenCivil::new(hh_mm(9, 0), hh_mm(10, 0)).expect("valid leg");
    let past = HalfOpenCivil::new(hh_mm(11, 0), hh_mm(12, 0)).expect("valid leg");

    assert!(
        matches!(
            HalfOpenCivil::new(hh_mm(10, 0), hh_mm(10, 0)),
            Err(ClockError::InvalidLeg { .. })
        ),
        "empty leg must be rejected"
    );

    let r_cross = covers(&[win], crossing, a, &ev);
    let r_inside = covers(&[win], inside, a, &ev);
    let r_edge = covers(&[win], exact_edge, a, &ev);
    let r_past = covers(&[win], past, a, &ev);

    println!(
        "[test 3] crossing={r_cross:?} inside={r_inside:?} exact_edge={r_edge:?} past={r_past:?}"
    );
    assert_eq!(r_cross, Membership::Unresolved);
    assert_eq!(r_inside, Membership::Holds);
    assert_eq!(r_edge, Membership::Holds);
    assert_eq!(r_past, Membership::Inactive);
}

/// Test 4 (BD-0019.3): `Open` end supplies no perpetual authority (2030 is not
/// `Holds`), whereas `Unbounded { witness }` returns `Holds` at its witnessed
/// anchor and `Unresolved` at any other anchor.
/// Killed by `mut-open-end-perpetual`.
#[test]
fn open_vs_unbounded() {
    let mut ev = ValidityEvidence::default();
    let anchor_witnessed = anchor(10);
    let anchor_other = anchor(11);
    let witness = claim_id(20);
    ev.register_unbounded(witness, anchor_witnessed);

    let t_2020 = UtcMillis::new(DATE_2020_01_01);
    let t_2030 = UtcMillis::new(DATE_2030_01_01);

    let open_end = ValidWindow::new(TimeBound::Exact(t_2020), TimeBound::Open).expect("open");
    let unbounded_end =
        ValidWindow::new(TimeBound::Exact(t_2020), TimeBound::Unbounded { witness })
            .expect("unbounded");

    let open_2030 = valid_at(&[open_end], t_2030, anchor_witnessed, &ev);
    let unb_same_anchor = valid_at(&[unbounded_end], t_2030, anchor_witnessed, &ev);
    let unb_other_anchor = valid_at(&[unbounded_end], t_2030, anchor_other, &ev);

    println!(
        "[test 4] open_2030={open_2030:?} unbounded_same={unb_same_anchor:?} unbounded_other={unb_other_anchor:?}"
    );
    assert_ne!(
        open_2030,
        Membership::Holds,
        "Open end must never grant perpetual authority"
    );
    assert_eq!(open_2030, Membership::Unresolved);
    assert_eq!(
        unb_same_anchor,
        Membership::Holds,
        "Unbounded witness applies at its pinned anchor"
    );
    assert_eq!(
        unb_other_anchor,
        Membership::Unresolved,
        "Unbounded witness must not apply at a different anchor"
    );
}

/// Test 5 (BD-0019.3): inconsistent bounds (`NotBefore(12:00)` with
/// `NotAfter(11:00)`) produce an empty compatible set -> `Conflicted`.
#[test]
fn inconsistent_bounds_conflicted() {
    let ev = ValidityEvidence::default();
    let a = anchor(5);

    assert_eq!(
        ValidWindow::new(
            TimeBound::NotBefore(hh_mm(12, 0)),
            TimeBound::NotAfter(hh_mm(11, 0))
        ),
        Err(ClockError::InvertedValidWindow)
    );

    let conflicted = ValidWindow::from_raw_bounds(
        TimeBound::NotBefore(hh_mm(12, 0)),
        TimeBound::NotAfter(hh_mm(11, 0)),
    );
    let leg = HalfOpenCivil::new(hh_mm(10, 0), hh_mm(13, 0)).expect("leg");

    let m_instant = valid_at(&[conflicted], hh_mm(11, 30), a, &ev);
    let m_leg = covers(&[conflicted], leg, a, &ev);

    let inverted_between = ValidWindow::from_raw_bounds(
        TimeBound::Between {
            not_before: hh_mm(12, 0),
            not_after: hh_mm(11, 0),
        },
        TimeBound::Open,
    );
    let m_inv = valid_at(&[inverted_between], hh_mm(11, 30), a, &ev);

    println!("[test 5] instant={m_instant:?} leg={m_leg:?} inv_between={m_inv:?}");
    assert_eq!(m_instant, Membership::Conflicted);
    assert_eq!(m_leg, Membership::Conflicted);
    assert_eq!(m_inv, Membership::Conflicted);
}

/// Test 7 (BD-0019.3): C-B1-01 constructor bounds a single persistent
/// transition by `[a - L, b]` only with lag witness (`a = 1 March`, `L = 30 d`,
/// `b = 30 September` in non-leap 2025 -> `Between { 30 Jan, 30 Sep }`);
/// missing lag witness preserves `TimeBound::Open`; publication bracket never
/// becomes valid time (NL-10; killed by `mut-pub-window-as-valid`).
#[test]
fn c_b1_01_bounded() {
    let a_mar_1 = UtcMillis::new(DATE_2025_03_01);
    let b_sep_30 = UtcMillis::new(DATE_2025_09_30);
    let expected_jan_30 = UtcMillis::new(DATE_2025_01_30);
    let lag_30d = 30 * MS_PER_DAY;
    assert_eq!(a_mar_1.get() - lag_30d, expected_jan_30.get());

    // Distinct publication bracket (e.g. March 15 .. September 15) must NEVER
    // be substituted for valid time (NL-10).
    let pub_bracket = Bounds::new(
        Bound::Closed(UtcMillis::new(DATE_2025_03_01 + 14 * MS_PER_DAY)),
        Bound::Closed(UtcMillis::new(DATE_2025_09_30 - 15 * MS_PER_DAY)),
    )
    .expect("publication bounds");

    let lag_claim = claim_id(71);
    let obs_claim = claim_id(72);
    let instrument_claim = claim_id(73);

    // 1. With lag witness on single persistent transition -> Between{30 Jan, 30 Sep}.
    let with_lag = Validity::from_witnesses(
        None,
        Some(StateObservationWitness {
            old_state_start: a_mar_1,
            new_state_end: b_sep_30,
            end_bound: TimeBound::Open,
            lag: Some(TransitionLagWitness {
                lag_witness: lag_claim,
                max_lag_ms: lag_30d,
                single_persistent_transition: true,
            }),
            observation_claim: Some(obs_claim),
            publication_window: Some(pub_bracket),
        }),
    )
    .expect("bounded observation validity");
    println!("[test 7] with_lag={with_lag:?}");
    match with_lag {
        Validity::Observed {
            window,
            lag_witness,
        } => {
            assert_eq!(lag_witness, lag_claim);
            assert_eq!(
                window.start(),
                TimeBound::Between {
                    not_before: expected_jan_30,
                    not_after: b_sep_30,
                }
            );
            assert_eq!(window.end(), TimeBound::Open);
        }
        other => panic!("expected Validity::Observed, got {other:?}"),
    }

    // 2. Without lag witness (with observation claim) -> start stays Open.
    let without_lag = Validity::from_witnesses(
        None,
        Some(StateObservationWitness {
            old_state_start: a_mar_1,
            new_state_end: b_sep_30,
            end_bound: TimeBound::Open,
            lag: None,
            observation_claim: Some(obs_claim),
            publication_window: Some(pub_bracket),
        }),
    )
    .expect("open observation validity");
    println!("[test 7] without_lag={without_lag:?}");
    match without_lag {
        Validity::Observed { window, .. } => {
            assert_eq!(window.start(), TimeBound::Open);
        }
        other => panic!("expected Validity::Observed with Open start, got {other:?}"),
    }

    // 3. Without lag witness or observation claim -> Validity::Unknown.
    let no_witnesses = Validity::from_witnesses(
        None,
        Some(StateObservationWitness {
            old_state_start: a_mar_1,
            new_state_end: b_sep_30,
            end_bound: TimeBound::Open,
            lag: None,
            observation_claim: None,
            publication_window: None,
        }),
    )
    .expect("unknown validity");
    assert_eq!(no_witnesses, Validity::Unknown);

    // 4. Reversible transition without separate disambiguating evidence -> Open start.
    let reversible = Validity::from_witnesses(
        None,
        Some(StateObservationWitness {
            old_state_start: a_mar_1,
            new_state_end: b_sep_30,
            end_bound: TimeBound::Open,
            lag: Some(TransitionLagWitness {
                lag_witness: lag_claim,
                max_lag_ms: lag_30d,
                single_persistent_transition: false,
            }),
            observation_claim: Some(obs_claim),
            publication_window: Some(pub_bracket),
        }),
    )
    .expect("reversible observation validity");
    match reversible {
        Validity::Observed { window, .. } => {
            assert_eq!(window.start(), TimeBound::Open);
        }
        other => panic!("expected Open start for reversible transition, got {other:?}"),
    }

    // 5. Effective instrument overrides state observation and dates right retrospectively (Jan 1).
    let jan_1 = UtcMillis::new(DATE_2025_01_01);
    let eff_win = ValidWindow::new(TimeBound::Exact(jan_1), TimeBound::Open).expect("eff");
    let effective = Validity::from_witnesses(
        Some(EffectiveInstrumentWitness {
            instrument: instrument_claim,
            window: eff_win,
        }),
        None,
    )
    .expect("effective validity");
    assert_eq!(
        effective,
        Validity::Effective {
            window: eff_win,
            instrument: instrument_claim,
        }
    );
}

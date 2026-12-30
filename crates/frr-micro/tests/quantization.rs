//! PO-MICRO-3. The reference arithmetic uses exact quarter milliseconds.
//! Only the producer and the two explicitly planted substitutions use a
//! floating-point estimate.
#[path = "support/shortline.rs"]
mod shortline;

use frr_core::{key::SegId, time::Tick};
use frr_micro::{
    table::{
        AdhesionClass, BoundUse, EnforcedTimingBound, EntryState, ExitState, MovementMilestone,
        RestrictionProfileId, RunTimeTable, TableKey, TrainClassId, UnitRole, expected_time,
    },
    tpc::{RawBound, RawRun},
};
use serde::Deserialize;

const HEAD: MovementMilestone = MovementMilestone::HeadEntry {
    unit: UnitRole::This,
};
const TAIL: MovementMilestone = MovementMilestone::TailClear {
    unit: UnitRole::This,
};
const USES: [BoundUse; 5] = [
    BoundUse::Headway,
    BoundUse::Occupancy,
    BoundUse::Stopping,
    BoundUse::Securement,
    BoundUse::Clearance,
];

fn ruling() -> TableKey {
    TableKey {
        seg: SegId::new_checked(1),
        class: TrainClassId(1),
        entry: EntryState::Stopped,
        exit: ExitState::Pass,
        restriction: RestrictionProfileId::NONE,
        adhesion: AdhesionClass::DRY,
    }
}

fn endpoints(use_: BoundUse) -> (MovementMilestone, MovementMilestone) {
    use MovementMilestone::*;
    match use_ {
        BoundUse::Headway => (
            HEAD,
            HeadEntry {
                unit: UnitRole::Next,
            },
        ),
        BoundUse::Occupancy | BoundUse::Clearance => (HEAD, TAIL),
        BoundUse::Stopping => (Grant, StopComplete),
        BoundUse::Securement => (StopComplete, SecurementComplete),
    }
}

fn raw(q: u64) -> RawRun {
    let ms = q as f64 / 4.0;
    RawRun {
        key: ruling(),
        run_ms_f64: ms,
        wheel_j_f64: 0.0,
        fuel_ml_f64: 0.0,
        bounds: USES
            .map(|use_| {
                let (from, to) = endpoints(use_);
                RawBound {
                    use_,
                    from,
                    to,
                    value_ms_f64: ms,
                }
            })
            .to_vec(),
    }
}

/// 200 units per millisecond makes both the input and 2% exact.
/// This checks the smallest conservative whole quantum in both directions.
fn correct_bound(q: u64, use_: BoundUse, actual_ms: i64) -> bool {
    let margin = match use_ {
        BoundUse::Headway | BoundUse::Occupancy => 200_000.max(q),
        _ => 0,
    };
    let required = 50 * q + margin;
    u64::try_from(actual_ms) == Ok(required.div_ceil(200_000) * 1000)
}

#[test]
fn quantization_property_fractional_quantum() {
    let producer = shortline::filed_table().producer;
    // Exercise both parities, quarter-ms neighbours of every tie and
    // quantum boundary, and the model-error crossover at 50 seconds.
    // Start with 490 ms headway + 1 s model error. The mutant must
    // round that 1.49 s minimum down without dropping its margin.
    let samples = [1960, 5960].into_iter().chain(
        (0..=200).flat_map(|s| [0, 1, 1999, 2000, 2001, 3999].map(|offset| 4000 * s + offset)),
    );
    let mut count = 0;
    for q in samples {
        let input = raw(q);
        let table = RunTimeTable::compile(producer.clone(), &[input], vec![]).unwrap();
        let point = table.row(ruling()).unwrap().expected_run.0.get();
        let error = 4 * point - i64::try_from(q).unwrap();
        assert_eq!(point % 1000, 0);
        assert!(error.abs() <= 2000, "{q}/4 ms => {point}");
        if error.abs() == 2000 {
            assert_eq!(point % 2000, 0, "odd result at a tie: {q}/4 ms");
        }
        for use_ in USES {
            let bound = table.bound(ruling(), use_).unwrap();
            assert_eq!(
                matches!(bound, EnforcedTimingBound::MinSeparation { .. }),
                use_ == BoundUse::Headway
            );
            let (start, end) = endpoints(use_);
            let (target, at) = bound.from_event(start, Tick::ZERO).unwrap();
            assert_eq!(target, end);
            assert!(bound.from_event(end, Tick::ZERO).is_none());
            // Change just the rounding rule in the measured limit.
            // Keep the archived producer and its code identity intact.
            let observed = if cfg!(feature = "mut-nearest-rounding-on-bounds") {
                let raw_ms = q as f64 / 4.0;
                let limit = match use_ {
                    BoundUse::Headway | BoundUse::Occupancy => {
                        raw_ms + 1000.0_f64.max(0.02 * raw_ms)
                    }
                    _ => raw_ms,
                };
                let nearest = expected_time(limit).unwrap().0.get();
                eprintln!(
                    "MUTANT_ACTIVATED: mut-nearest-rounding-on-bounds ({limit} ms -> {nearest} ms)"
                );
                nearest
            } else {
                at.get()
            };
            assert!(
                correct_bound(q, use_, observed),
                "{use_:?} {q}/4 ms: unsafe or nonminimal duration {observed} ms"
            );
        }
        count += 1;
    }
    eprintln!(
        "{count} quarter-ms estimates and {} typed outward bounds",
        count * USES.len()
    );
    assert_eq!(count, 1208);
}

#[test]
fn repeated_row_route_error_reported() {
    for (ms, expected_drift) in [(1490, -4900), (1500, 5000), (2500, -5000), (2000, 0)] {
        let same = expected_time(f64::from(ms)).unwrap().0.get();
        let signed: i64 = [same; 10].iter().map(|t| t - i64::from(ms)).sum();
        let envelope = 500 * 10;
        eprintln!("row {ms} ms used 10 times, signed drift {signed:+} ms, envelope ±{envelope} ms");
        assert_eq!(signed, expected_drift);
        assert!(signed.abs() <= envelope);
    }
}

#[test]
fn mutant_nearest_rounding_fails() {
    let nearest = expected_time(1490.0).unwrap().0.get();
    assert_eq!(nearest, 1000);
    assert!(!correct_bound(1960, BoundUse::Headway, nearest));
    assert!(correct_bound(1960, BoundUse::Headway, 2000));
    assert!(!correct_bound(5960, BoundUse::Headway, 2000));
    assert!(correct_bound(5960, BoundUse::Headway, 3000));
    eprintln!("headway including margin: 1.49 s -> 2 s, 2.49 s -> 3 s");
}

#[test]
fn sub_quantum_underestimate_fails() {
    // 1.4 s + 1 s margin. Even a whole-quantum 2 s permission is unsafe.
    assert!(!correct_bound(5600, BoundUse::Headway, 2000));
    assert!(correct_bound(5600, BoundUse::Headway, 3000));
    eprintln!("rejected a minimum 400 ms below the required 2400 ms");
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    grant_ms: i64,
    head_entry_ms: i64,
    tail_clear_ms: Option<i64>,
    as_of_ms: i64,
    deadline_ms: i64,
    release_ms: Option<i64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Reading {
    Realized,
    Estimate,
    Grant,
    Prediction,
}

fn measure(table: &RunTimeTable, v: &Case, reading: Reading) -> (i64, Option<i64>) {
    let bound = table.bound(ruling(), BoundUse::Occupancy).unwrap();
    let expected = table.row(ruling()).unwrap().expected_run.0.get();
    let mut deadline = None;
    let mut release = None;
    let events = [
        (MovementMilestone::Grant, Some(v.grant_ms)),
        (HEAD, Some(v.head_entry_ms)),
        (TAIL, v.tail_clear_ms),
    ];
    for (event, time) in events {
        let Some(t) = time.filter(|&t| t <= v.as_of_ms) else {
            continue;
        };
        if let Some((target, at)) = bound.from_event(event, Tick::new(t)) {
            assert_eq!(target, TAIL);
            assert!(deadline.is_none());
            deadline = Some(match reading {
                Reading::Estimate => t + expected,
                Reading::Grant => v.grant_ms + (at.get() - t),
                _ => at.get(),
            });
        }
        if event == TAIL {
            release = Some(t);
        }
    }
    if reading == Reading::Prediction {
        let predicted = v.head_entry_ms + expected;
        if predicted <= v.as_of_ms {
            release = Some(release.map_or(predicted, |t| t.min(predicted)));
        }
    }
    (deadline.unwrap(), release)
}

fn vectors(table: &RunTimeTable) -> Vec<Case> {
    let mut f: serde_json::Value =
        serde_json::from_slice(include_bytes!("fixtures/delayed_entry.json")).unwrap();
    assert_eq!(f["table_digest"], table.digest.to_string());
    assert_eq!(
        f["key"],
        serde_json::json!({
            "segment":1,"class":1,"entry":"Stopped","exit":"Pass","adhesion":"Dry","restriction":"None"
        })
    );
    assert_eq!(f["bound_use"], "Occupancy");
    assert_eq!(f["from"], "HeadEntry(This)");
    assert_eq!(f["to"], "TailClear(This)");
    assert_eq!(
        f["expected_run_ms"],
        table.row(ruling()).unwrap().expected_run.0.get()
    );
    let max = f["max_ms"].as_i64().unwrap();
    let bound = table.bound(ruling(), BoundUse::Occupancy).unwrap();
    assert_eq!(
        bound,
        EnforcedTimingBound::MaxDuration {
            from: HEAD,
            to: TAIL,
            max_ms: Tick::new(max)
        }
    );
    assert!(
        bound
            .from_event(MovementMilestone::Grant, Tick::ZERO)
            .is_none()
    );
    assert!(bound.from_event(HEAD, Tick::new(i64::MAX)).is_none());
    let cases: Vec<Case> = serde_json::from_value(f["vectors"].take()).unwrap();
    assert_eq!(cases.len(), 5);
    for v in &cases {
        assert!(v.grant_ms <= v.head_entry_ms && v.head_entry_ms <= v.as_of_ms);
        assert!(
            v.tail_clear_ms
                .is_none_or(|t| (v.head_entry_ms..=v.as_of_ms).contains(&t))
        );
        assert_eq!(v.deadline_ms, v.head_entry_ms.checked_add(max).unwrap());
        assert_eq!(v.release_ms, v.tail_clear_ms);
    }
    cases
}

#[test]
fn delayed_entry_bound_moves() {
    let mode = if cfg!(feature = "mut-expected-arrival-substitution") {
        eprintln!("MUTANT_ACTIVATED: mut-expected-arrival-substitution");
        Reading::Estimate
    } else if cfg!(feature = "mut-grant-as-origin") {
        eprintln!("MUTANT_ACTIVATED: mut-grant-as-origin");
        Reading::Grant
    } else if cfg!(feature = "mut-release-at-predicted-clearance") {
        eprintln!("MUTANT_ACTIVATED: mut-release-at-predicted-clearance");
        Reading::Prediction
    } else {
        Reading::Realized
    };
    let table = shortline::filed_table();
    let cases = vectors(&table);
    for v in &cases {
        let measured = measure(&table, v, mode);
        eprintln!("{}: {mode:?}, deadline and release {measured:?}", v.name);
        assert_eq!(measured, (v.deadline_ms, v.release_ms), "{}", v.name);
    }
    let a = &cases[0];
    let b = &cases[1];
    assert_eq!(
        (a.grant_ms, a.head_entry_ms, b.grant_ms, b.head_entry_ms),
        (0, 0, 0, 30_000)
    );
    assert_eq!(b.deadline_ms - a.deadline_ms, 30_000);
}

fn discriminator(bad: Reading, witness: &str) {
    let table = shortline::filed_table();
    let cases = vectors(&table);
    let case = cases.iter().find(|v| v.name == witness).unwrap();
    let truth = measure(&table, case, Reading::Realized);
    let plant = measure(&table, case, bad);
    assert_eq!(truth, (case.deadline_ms, case.release_ms));
    assert_ne!(plant, truth);
    eprintln!("{witness}: reference {truth:?}, {bad:?} would give {plant:?}");
}

#[test]
fn mutant_expected_arrival_fails() {
    discriminator(Reading::Estimate, "immediate");
}
#[test]
fn mutant_grant_as_origin_fails() {
    discriminator(Reading::Grant, "delayed");
}
#[test]
fn mutant_release_at_predicted_clearance_fails() {
    discriminator(Reading::Prediction, "still_occupied");
}

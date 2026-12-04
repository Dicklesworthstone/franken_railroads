//! BD-0051 (`frr-harness::tier`): TA registry, paired runner and §39.6 potency-mutation receipts.
//! Planted mutants: `mut-tier-toy-grade-sign` (the toy TA-7 grade-sign mutant) and
//! `mut-tier-kill-on-exit` (a classifier that counts any failure as a kill).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use frr_core::digest::Digest;
use frr_harness::obligations::{PoId, TestId};
use frr_harness::tier::{
    self, BaselineStatus, CrossIsaEvidence, MutantBuild, MutantObservation, MutantRun,
    MutationOutcome, Obligation, SelfComparison, SteadyWindow, TA_TESTS, TOY_AGREEMENT, TaId, toy,
};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/harness/tier_toy.toml")
}

fn shipped() -> Vec<toy::ToyFixture> {
    toy::load(&std::fs::read_to_string(fixture_path()).expect("toy fixture file"))
        .expect("valid toy fixtures")
}

fn po() -> PoId {
    PoId::new("PO-MICRO-1").unwrap()
}

fn tid(s: &str) -> TestId {
    TestId::new("test", s).unwrap()
}

fn behavioural(
    baseline: BaselineStatus,
    hits: u64,
    failed: &[&str],
    registered: &[&str],
) -> MutantObservation {
    MutantObservation {
        baseline,
        build: MutantBuild::Built,
        activation_hits: hits,
        run: MutantRun::Completed {
            failed: failed.iter().map(|s| tid(s)).collect(),
        },
        obligation: Obligation::Behavioural {
            discriminating: registered.iter().map(|s| tid(s)).collect(),
        },
    }
}

#[test]
fn ta_registry_complete() {
    let ids: BTreeSet<TaId> = TA_TESTS.iter().map(|t| t.id).collect();
    assert_eq!(
        ids.len(),
        8,
        "TA-1, TA-1D, TA-2 .. TA-7 each registered once"
    );
    for t in &TA_TESTS {
        eprintln!(
            "{}: {:?} vs {:?}, threshold {:?}, potency {:?}",
            t.id.label(),
            t.lower,
            t.higher,
            t.threshold,
            t.potency
        );
        assert!(
            !t.qoi.is_empty()
                && !t.threshold.is_empty()
                && !t.fixtures.is_empty()
                && !t.potency.is_empty()
        );
        assert_eq!(tier::ta_test(t.id), t);
    }
    assert!(
        tier::ta_test(TaId::Ta7)
            .potency
            .iter()
            .any(|p| p.contains("grade term"))
    );
    assert!(tier::ta_test(TaId::Ta2).threshold.contains("RC-241"));
}

/// Test 1.
#[test]
fn tier_toy_pair_baseline_green() {
    let bytes = std::fs::read(fixture_path()).unwrap();
    assert_eq!(
        Digest::hash(&bytes).to_string(),
        toy::FIXTURE_BLAKE3,
        "pinned toy fixture digest"
    );
    let r = tier::run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &toy::CoarseStep::new(toy::Mutation::None),
        &toy::ClosedForm,
        &shipped(),
    )
    .expect("fixtures present");
    for row in &r.rows {
        eprintln!(
            "{}: coarse {:?} closed {:?} within {}",
            row.fixture, row.lower, row.higher, row.within
        );
    }
    assert!(
        r.passed && r.share_permille == 1000,
        "the unmutated toy pair agrees within 2% on every fixture"
    );
    let again = tier::run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &toy::CoarseStep::new(toy::Mutation::None),
        &toy::ClosedForm,
        &shipped(),
    )
    .unwrap();
    assert_eq!(
        r.receipt(),
        again.receipt(),
        "the execution receipt is deterministic"
    );
}

/// Test 2.
#[test]
fn tier_planted_mutant_killed() {
    let (receipt, hits) =
        tier::toy_mutation_receipt(Ok(shipped()), toy::Mutation::GradeSignFlip, po());
    eprintln!("receipt {receipt:?}, site hits {hits}");
    assert_eq!(
        receipt.outcome,
        MutationOutcome::Killed {
            by: vec![tid("TA-7")]
        }
    );
    assert!(hits > 0, "the probe at the grade-term site fired");
    assert_eq!(
        receipt.activation,
        tier::activation_evidence(&receipt.mutation, hits)
    );
    assert_ne!(
        receipt.activation,
        tier::activation_evidence(&receipt.mutation, 0)
    );
    let green = tier::run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &toy::CoarseStep::new(toy::Mutation::None),
        &toy::ClosedForm,
        &shipped(),
    )
    .unwrap();
    assert!(green.passed);
    assert_eq!(
        receipt.baseline,
        green.receipt(),
        "the receipt cites the green control run"
    );
    let j = tier::receipt_json(&receipt, hits);
    assert_eq!(j["outcome"], "Killed");
    assert!(j["activation"].is_string());
}

/// Test 3.
#[test]
fn tier_nonzero_exit_not_kill() {
    let lower = toy::CoarseStep::new(toy::Mutation::PanicBeforeSite);
    let r = tier::run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &lower,
        &toy::ClosedForm,
        &shipped(),
    )
    .unwrap();
    assert!(
        !r.passed
            && r.rows
                .iter()
                .all(|x| x.fault.as_deref().is_some_and(|f| f.contains("panicked")))
    );
    assert_eq!(lower.site_hits.get(), 0, "the panic precedes the site");
    let (receipt, hits) =
        tier::toy_mutation_receipt(Ok(shipped()), toy::Mutation::PanicBeforeSite, po());
    eprintln!("panic-before-site: {:?}, hits {hits}", receipt.outcome);
    assert_eq!(
        receipt.outcome,
        MutationOutcome::InvalidRun,
        "a failure without activation is not a kill"
    );
    assert_eq!(
        tier::classify(&behavioural(BaselineStatus::Green, 0, &["TA-7"], &["TA-7"])),
        MutationOutcome::InvalidRun
    );
}

/// Test 4.
#[test]
fn tier_compile_failure_invalid() {
    let mut obs = behavioural(BaselineStatus::Green, 0, &[], &["TA-7"]);
    obs.build = MutantBuild::CompileFailed {
        diagnostic: "error[E0425]: cannot find value `unrelated` in this scope".into(),
    };
    obs.run = MutantRun::RunnerFault("no test binary".into());
    assert_eq!(tier::classify(&obs), MutationOutcome::InvalidRun);
    obs.activation_hits = 3;
    assert_eq!(
        tier::classify(&obs),
        MutationOutcome::InvalidRun,
        "a broken build proves nothing even with hits"
    );
    let report = serde_json::json!({
        "commit": "abc", "baselines": [{"package": "frr-harness", "test": "tier", "ok": true, "exit_code": 0}],
        "mutants": [{"id": "mut-x", "package": "frr-harness", "test": "tier", "kills": ["TA-7"], "failed": [],
                     "activation": 0, "exit_code": 101, "verdict": "InvalidRun", "reason": "no test result"}]
    });
    let id = frr_harness::obligations::MutationId::new("t", "mut-x").unwrap();
    let (r, _) = tier::lane_receipt(&report, &id, po()).expect("lane verdict agrees");
    eprintln!("lane compile failure -> {:?}", r.outcome);
    assert_eq!(r.outcome, MutationOutcome::InvalidRun);
}

/// Test 5.
#[test]
fn tier_setup_failure_invalid() {
    assert!(
        toy::load("schema = \"frr.tier.toy.v1\"\nfixture = []\n").is_err(),
        "no fixtures is a setup error"
    );
    let empty: Vec<toy::ToyFixture> = Vec::new();
    assert!(matches!(
        tier::run_paired(
            TaId::Ta7,
            TOY_AGREEMENT,
            &toy::CoarseStep::new(toy::Mutation::None),
            &toy::ClosedForm,
            &empty
        ),
        Err(tier::RunFault::Setup(_))
    ));
    let (receipt, hits) = tier::toy_mutation_receipt(
        Err("fixture missing".into()),
        toy::Mutation::GradeSignFlip,
        po(),
    );
    assert_eq!((receipt.outcome, hits), (MutationOutcome::InvalidRun, 0));
    let args: Vec<String> = ["mutate", "/nonexistent/frr-tier-toy.toml", "grade-sign"]
        .map(String::from)
        .to_vec();
    let (code, out, err) = tier::run_cli_args(&args);
    eprintln!("cli mutate on a missing fixture: {code} {out} {err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((code, v["outcome"].as_str()), (0, Some("InvalidRun")));
    assert!(v["activation"].is_null());
}

/// Test 6.
#[test]
fn tier_red_baseline_invalid() {
    let mut fixtures = shipped();
    fixtures.push(toy::ToyFixture {
        id: "short-20m".into(),
        distance_m: 20.0,
        accel_mps2: 0.30,
        grade_permille: 5.0,
    });
    let base = tier::run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &toy::CoarseStep::new(toy::Mutation::None),
        &toy::ClosedForm,
        &fixtures,
    )
    .unwrap();
    assert!(
        !base.passed,
        "a 20 m run is too short for the 1 s step: the control is red"
    );
    let (receipt, hits) =
        tier::toy_mutation_receipt(Ok(fixtures), toy::Mutation::GradeSignFlip, po());
    eprintln!("red baseline: {:?}, hits {hits}", receipt.outcome);
    assert!(hits > 0);
    assert_eq!(
        receipt.outcome,
        MutationOutcome::InvalidRun,
        "a preexisting failure cannot prove potency"
    );
    assert_eq!(
        tier::classify(&behavioural(BaselineStatus::Red, 5, &["TA-7"], &["TA-7"])),
        MutationOutcome::InvalidRun
    );
}

/// Test 7.
#[test]
fn tier_survivor_recorded() {
    let (receipt, hits) = tier::toy_mutation_receipt(Ok(shipped()), toy::Mutation::NoOp, po());
    eprintln!("no-op mutant: {:?}, hits {hits}", receipt.outcome);
    assert!(hits > 0, "the no-op reached its site");
    assert_eq!(receipt.outcome, MutationOutcome::Survived);
    assert_eq!(tier::receipt_json(&receipt, hits)["outcome"], "Survived");
}

/// Test 8.
#[test]
fn tier_compile_fail_obligation() {
    let obs = |diag: Option<&str>, baseline| MutantObservation {
        baseline,
        build: diag.map_or(MutantBuild::Built, |d| MutantBuild::CompileFailed {
            diagnostic: d.into(),
        }),
        activation_hits: 0,
        run: MutantRun::RunnerFault("not run".into()),
        obligation: Obligation::CompileFail {
            test: tid("T-HARN-cf"),
            rule: "E0277".into(),
        },
    };
    let killed = tier::classify(&obs(
        Some("error[E0277]: the trait bound `EvalCap: Send` is not satisfied"),
        BaselineStatus::Green,
    ));
    let other = tier::classify(&obs(
        Some("error[E0308]: mismatched types"),
        BaselineStatus::Green,
    ));
    let compiled = tier::classify(&obs(None, BaselineStatus::Green));
    let red = tier::classify(&obs(Some("error[E0277]: x"), BaselineStatus::Red));
    eprintln!(
        "compile-fail obligation: matched {killed:?}, other {other:?}, compiled {compiled:?}, red {red:?}"
    );
    assert_eq!(
        killed,
        MutationOutcome::Killed {
            by: vec![tid("T-HARN-cf")]
        }
    );
    assert_eq!(
        other,
        MutationOutcome::InvalidRun,
        "a different diagnostic is not the intended rule"
    );
    assert_eq!(compiled, MutationOutcome::Survived);
    assert_eq!(red, MutationOutcome::InvalidRun);
}

/// Test 9 (C-B2-03).
#[test]
fn tier_stochastic_potency_extra_draw() {
    let control = tier::stochastic_arm("control", 7, 100, None);
    let mutant = tier::stochastic_arm("extra-draw", 7, 100, Some(50));
    assert_eq!(mutant.extra_draws, 1);
    let diffs = tier::common_keyed_differences(&control, &mutant).expect("distinct arms");
    eprintln!(
        "{} of 100 keyed outputs differ; first {:?}",
        diffs.len(),
        diffs.first()
    );
    assert!(
        diffs.iter().all(|k| *k >= 50),
        "keys before the extra draw are untouched"
    );
    assert!(
        diffs.len() >= 40,
        "the unrelated draw shifts the common outputs after it"
    );
    assert_eq!(
        tier::common_keyed_differences(&control, &control),
        Err(SelfComparison)
    );
    let relabelled = tier::stochastic_arm("control-again", 7, 100, None);
    assert_eq!(
        tier::common_keyed_differences(&control, &relabelled),
        Err(SelfComparison),
        "a policy against itself under a new label is still refused"
    );
}

/// Test 10 (C-B2-01).
#[test]
fn tier_digest_parity_independent() {
    let events = [(10, 1), (20, 2), (30, 3), (40, 4)];
    let base = tier::frontier_run(&events, false);
    let mutant = tier::frontier_run(&events, true);
    eprintln!(
        "digest parity {}; monitor base {} mutant {}",
        base.output == mutant.output,
        base.backward_insertions,
        mutant.backward_insertions
    );
    assert_eq!(
        base.output, mutant.output,
        "the backward insertion keeps digest parity"
    );
    assert_eq!(base.backward_insertions, 0);
    assert!(mutant.backward_insertions > 0);
    let monitor: &[&str] = if mutant.backward_insertions > 0 {
        &["frontier_monitor"]
    } else {
        &[]
    };
    let by_monitor = tier::classify(&behavioural(
        BaselineStatus::Green,
        mutant.site_hits,
        monitor,
        &["frontier_monitor"],
    ));
    assert_eq!(
        by_monitor,
        MutationOutcome::Killed {
            by: vec![tid("frontier_monitor")]
        }
    );
    let digest_only: &[&str] = if base.output == mutant.output {
        &[]
    } else {
        &["digest_parity"]
    };
    assert_eq!(
        tier::classify(&behavioural(
            BaselineStatus::Green,
            mutant.site_hits,
            digest_only,
            &["digest_parity"]
        )),
        MutationOutcome::Survived,
        "digest parity alone would let it survive"
    );
}

/// Test 11.
#[test]
fn tier_missing_isa_unavailable() {
    let d = |s: &[u8]| Digest::hash(s);
    let one = BTreeMap::from([("aarch64-apple-darwin".to_owned(), d(b"a"))]);
    let same = BTreeMap::from([
        ("aarch64-apple-darwin".to_owned(), d(b"a")),
        ("x86_64-unknown-linux-gnu".to_owned(), d(b"a")),
    ]);
    let differ = BTreeMap::from([
        ("aarch64-apple-darwin".to_owned(), d(b"a")),
        ("x86_64-unknown-linux-gnu".to_owned(), d(b"b")),
    ]);
    eprintln!(
        "one {:?} same {:?} differ {:?}",
        tier::cross_isa(&one),
        tier::cross_isa(&same),
        tier::cross_isa(&differ)
    );
    assert_eq!(tier::cross_isa(&one), CrossIsaEvidence::Unavailable);
    assert_eq!(
        tier::cross_isa(&BTreeMap::new()),
        CrossIsaEvidence::Unavailable
    );
    assert_eq!(tier::cross_isa(&same), CrossIsaEvidence::Identical);
    assert_eq!(tier::cross_isa(&differ), CrossIsaEvidence::Diverged);
}

/// Test 12: the bead's hand check (175 vs 7 car-hours).
#[test]
fn tier_little_law_eligibility() {
    let h = 3_600;
    let hand = SteadyWindow {
        warmup_s: 48 * h,
        duration_s: 168 * h,
        mean_sojourn_s: h,
        inventory_car_s: 175 * h,
        interior_car_s: 7 * h,
        boundary_car_s: 168 * h,
    };
    let c = tier::little_check(&hand);
    eprintln!("hand check: {c:?}");
    assert!(c.exact_witness, "175 = 7 + 168 car-hours exactly");
    assert!(
        !c.eligible && !c.diagnostic_passes,
        "boundary 168 of 175 car-hours exceeds 1%"
    );
    assert_eq!(c.gap_permille, 960, "|L - lambda W| / L = 168 / 175");
    let steady = SteadyWindow {
        inventory_car_s: 500 * h,
        interior_car_s: 499 * h,
        boundary_car_s: h,
        ..hand
    };
    let s = tier::little_check(&steady);
    assert!(
        s.exact_witness && s.eligible && s.diagnostic_passes,
        "{s:?}"
    );
    let dropped = SteadyWindow {
        boundary_car_s: 0,
        ..hand
    };
    assert!(
        !tier::little_check(&dropped).exact_witness,
        "a dropped carry-in fails the exact witness"
    );
    let short = SteadyWindow {
        duration_s: 167 * h,
        ..steady
    };
    assert!(
        !tier::little_check(&short).eligible,
        "under seven days is ineligible"
    );
}

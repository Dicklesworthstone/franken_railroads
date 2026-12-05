//! BD-0045 tests 1-6 for `frr-bench`. Mutants: `mut-bench-drop-load` (test 1) and `mut-bench-include-setup`
//! (test 3).

use frr_bench::host::{Allocation, Pinning, host_contended};
use frr_bench::receipt::{BenchReceipt, CALIBRATION_BAND_PS};
use frr_bench::run::{CALIBRATION_REPS, RunConfig, calibrate, run};
use frr_bench::{validate, workload};
use frr_runtime::clock::MonotonicDeadlineClock;
use serde_json::Value;

fn cfg(allocation: Allocation, budget: usize) -> RunConfig {
    RunConfig {
        allocation,
        diag_budget_bytes: budget,
    }
}

fn scripted() -> BenchReceipt {
    run(
        &workload::lookup("scripted").unwrap(),
        &cfg(Allocation::Cores(vec![0]), 64 * 1024),
    )
    .expect("scripted run")
}

fn rules(v: &Value) -> Vec<&'static str> {
    validate(v).into_iter().map(|(r, _)| r).collect()
}

/// Test 1.
#[test]
fn validator_refuses_missing_fields() {
    let r = scripted();
    eprintln!(
        "emitted host {:?}, load samples {:?}",
        r.host, r.load_samples_milli
    );
    let full = serde_json::to_value(&r).unwrap();
    assert!(
        rules(&full).is_empty(),
        "the emitted receipt names its allocation and load: {:?}",
        validate(&full)
    );
    for (field, rule) in [
        ("scheduled_cores", "bench/missing-scheduled-cores"),
        ("host", "bench/missing-host"),
        ("load_milli", "bench/missing-load"),
    ] {
        let mut fixture = full.clone();
        fixture["host"].as_object_mut().unwrap().remove(field);
        let got = rules(&fixture);
        eprintln!("without {field}: {got:?}");
        assert!(got.contains(&rule), "{field}: {got:?}");
    }
}

/// Test 2.
#[test]
fn host_contended_rule() {
    let unpinned = host_contended(Pinning::None, 4, &[Some(500), Some(600)]);
    let loaded = host_contended(
        Pinning::Enforced,
        4,
        &[Some(3_000), Some(5_200), Some(3_100)],
    );
    let exclusive = host_contended(Pinning::Enforced, 4, &[Some(1_000), Some(1_200), Some(900)]);
    eprintln!("unpinned {unpinned}, pinned+loaded {loaded}, exclusive {exclusive}");
    assert_eq!((unpinned, loaded, exclusive), (true, true, false));
    assert!(
        host_contended(Pinning::Advisory, 4, &[Some(100)]),
        "advisory affinity is not exclusive"
    );
    assert!(
        host_contended(Pinning::Enforced, 4, &[Some(100), None]),
        "an unknown load is not shown exclusive"
    );
    let r = run(
        &workload::lookup("scripted").unwrap(),
        &cfg(Allocation::Unpinned, 4_096),
    )
    .unwrap();
    assert!(
        r.host_contended && r.pinning == Pinning::None,
        "an unpinned run is flagged"
    );
}

/// Test 3: +1 µs/event within ±20% (median of the repetitions), and the include-setup mutant outside.
#[test]
fn spin_calibration() {
    let clock = MonotonicDeadlineClock::system();
    let c = calibrate(
        &workload::lookup("spin-1us").unwrap(),
        CALIBRATION_REPS,
        &clock,
    )
    .unwrap();
    eprintln!(
        "calibration: robust {} ps/event, median {}, samples {:?}",
        c.delta_ps_robust, c.delta_ps_median, c.delta_ps_samples
    );
    assert_eq!(c.band_ps, CALIBRATION_BAND_PS);
    assert!(
        c.within_band,
        "robust {} ps/event outside {:?} (median {}, samples {:?})",
        c.delta_ps_robust, c.band_ps, c.delta_ps_median, c.delta_ps_samples
    );
}

/// Test 4: the scripted workload's phases (3, 5, 7 events), kernel and wall time separate.
#[test]
fn phases_reported() {
    let r = scripted();
    let got: Vec<(&str, u64)> = r
        .phases
        .iter()
        .map(|p| (p.phase.as_str(), p.events))
        .collect();
    eprintln!("{:?}", r.phases);
    assert_eq!(got, [("startup", 3), ("warm", 5), ("sustained", 7)]);
    for p in &r.phases {
        assert!(
            p.kernel_ns <= p.wall_ns,
            "{}: kernel time is inside the phase's wall time",
            p.phase
        );
    }
}

/// Test 5: two runs share every non-timing field; timing is excluded from the digest.
#[test]
fn receipt_determinism() {
    let (a, b) = (scripted(), scripted());
    eprintln!("digests {} / {}", a.digest, b.digest);
    assert_eq!(
        (&a.digest, &a.outputs_digest, &a.workload),
        (&b.digest, &b.outputs_digest, &b.workload)
    );
    assert_eq!(
        a.phases.iter().map(|p| p.events).collect::<Vec<_>>(),
        b.phases.iter().map(|p| p.events).collect::<Vec<_>>()
    );
    let mut c = a.clone();
    c.phases[0].kernel_ns += 12_345;
    c.phases[2].wall_ns += 1;
    c.host.load_milli = Some(99_999);
    assert_eq!(
        c.compute_digest(),
        a.digest,
        "timing, host and load are outside the digest"
    );
    let mut d = a.clone();
    d.phases[2].events += 1;
    assert_ne!(d.compute_digest(), a.digest, "the event mix is inside it");
}

/// Test 6: diagnostics over the budget are truncated with a marker; the receipt stays complete.
#[test]
fn byte_budget_respected() {
    let r = run(
        &workload::lookup("noisy").unwrap(),
        &cfg(Allocation::Cores(vec![0]), 512),
    )
    .unwrap();
    let d = &r.diagnostics;
    eprintln!(
        "emitted {} bytes, kept {}, truncated {}",
        d.emitted_bytes,
        d.text.len(),
        d.truncated
    );
    assert!(d.truncated && d.emitted_bytes > d.budget_bytes);
    assert!(d.text.len() <= d.budget_bytes && d.text.ends_with(" bytes dropped]\n"));
    assert!(
        rules(&serde_json::to_value(&r).unwrap()).is_empty(),
        "the receipt is still complete"
    );
    assert_eq!(r.phases.iter().map(|p| p.events).sum::<u64>(), 64);
}

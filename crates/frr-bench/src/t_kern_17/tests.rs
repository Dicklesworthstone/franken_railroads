use super::*;

fn sample(index: u32, elapsed: u64) -> Probe {
    Probe {
        index,
        input: Digest::hash(&index.to_be_bytes()).to_string(),
        issue_ns: 1_000,
        arrival_ns: 1_000,
        cancel_accepted_ns: Some(1_000),
        handler_return_ns: Some(1_000),
        finalizer_ns: Some(0),
        observed_ns: 1_000 + elapsed,
        disposition: Disposition::Cancelled,
        disposition_ref: Some(Digest::hash(b"audit").to_string()),
        census: Census {
            queued_worlds: QUEUED,
            active_worlds: 1,
            workers: 1,
            finalizers: 1,
            working_bytes: WORKING,
            ..Census::default()
        },
    }
}
fn hundred() -> Vec<Probe> {
    (0..100).map(|i| sample(i, u64::from(i) + 1)).collect()
}

#[test]
fn manifest_rejects_99_probes() {
    let mut m = manifest();
    m.validate().unwrap();
    for i in 0..3 {
        m.strata[i].enrolled = 99;
        let e = m.validate().unwrap_err();
        assert!(e.contains("100 probes"));
        eprintln!("stratum {i} at 99: {e}");
        m.strata[i].enrolled = 100;
    }
}

#[test]
fn manifest_rejects_missing_endpoint() {
    let mut m = manifest();
    m.strata[0].endpoint.clear();
    let error = m.validate().unwrap_err();
    assert!(error.contains("endpoint"));
    eprintln!("queued drain definition absent: {error}");
    m.strata[0].endpoint = "request arrival to acceptance".into();
    assert!(m.validate().is_err());
}

#[test]
fn manifest_frozen_after_run() {
    let mut m = manifest();
    let recorded = m.digest().unwrap();
    assert_eq!(recorded, manifest().digest().unwrap());
    m.strata.swap(0, 1);
    assert_ne!(recorded, m.digest().unwrap());
    assert!(m.validate().is_err());
    let mut v = serde_json::to_value(manifest()).unwrap();
    v["interactive_threshold_ns"] = 0.into();
    assert!(serde_json::from_value::<Manifest>(v).is_err());
    eprintln!("bound order and fixture pin {recorded}, no post-run threshold accepted");
}

#[test]
fn verdict_99_of_100_passes() {
    let a = assess(100, &hundred(), Some(99)).unwrap();
    assert_eq!(
        (a.required, a.within, a.latency_pass),
        (99, Some(99), Some(true))
    );
    eprintln!("inclusive 99 of 100: {a:?}");
}

#[test]
fn verdict_98_plus_2_unfinished_fails() {
    let mut p = hundred();
    for status in [
        Disposition::Unfinished,
        Disposition::TimedOut,
        Disposition::Invalid,
    ] {
        p[0].disposition = status;
        p[1].disposition = status;
        let a = assess(100, &p, Some(100)).unwrap();
        assert_eq!(
            (a.enrolled, a.within, a.latency_pass),
            (100, Some(98), Some(false))
        );
        assert_eq!(a.invalid + a.unfinished + a.timed_out, 2);
        eprintln!("two {status:?} still count: {a:?}");
    }
}

#[test]
fn verdict_150_needs_149() {
    let p: Vec<_> = (0..150).map(|i| sample(i, u64::from(i) + 1)).collect();
    for (budget, expected) in [(148, false), (149, true)] {
        let a = assess(150, &p, Some(budget)).unwrap();
        assert_eq!((a.required, a.latency_pass), (149, Some(expected)));
        eprintln!("150 budget {budget}: {a:?}");
    }
}

#[test]
fn nearest_rank_p99() {
    let mut p = hundred();
    p.reverse();
    let a = assess(100, &p, None).unwrap();
    assert_eq!(
        (a.p95_ns, a.p99_ns, a.censored_lower_bounds),
        (95, 99, false)
    );
    p[0].disposition = Disposition::Unfinished;
    let b = assess(100, &p, None).unwrap();
    assert_eq!(
        (b.p95_ns, b.p99_ns, b.censored_lower_bounds),
        (95, 99, true)
    );
    assert_eq!(b.latency_pass, None);
    eprintln!("nearest rank {a:?}, censored {b:?}");
}

#[test]
fn cancel_ignoring_handler_caught() {
    let m = manifest();
    let r = driver::exercise(&m.strata[1], true).unwrap();
    assert_eq!(r.kind, Kind::ActiveCancel);
    assert_eq!(r.handler, "ignore-cancel");
    let a = assess(100, &r.probes, Some(50_000_000)).unwrap();
    for p in &r.probes[..2] {
        assert_eq!(p.disposition, Disposition::Cancelled);
        assert!(p.handler_return_ns.unwrap() - p.issue_ns >= 60_000_000);
    }
    assert!(a.caps_pass && a.within.unwrap() <= 98);
    assert_eq!(a.latency_pass, Some(false));
    assert!(r.validate(&m.strata[1]).is_err());
    eprintln!(
        "{} identified by two actual delayed polls: {a:?}",
        r.handler
    );
}

#[test]
fn omission_plant_rejected() {
    let mut p = hundred();
    p[0].disposition = Disposition::Unfinished;
    p.remove(0);
    let err = assess(100, &p, None).unwrap_err();
    assert!(err.contains("denominator"));
    p.push(p[0].clone());
    assert!(
        assess(100, &p, Some(100))
            .unwrap_err()
            .contains("duplicate")
    );
    p[99].index = 100;
    assert!(
        assess(100, &p, Some(100))
            .unwrap_err()
            .contains("unregistered")
    );
    eprintln!("99 records for 100 enrolled: {err}, duplicate and replacement also rejected");
}

#[test]
fn cap_check_independent_of_latency() {
    let mut p = hundred();
    let green = assess(100, &p, Some(100)).unwrap();
    assert!(green.caps_pass);
    p[18].census.queued_worlds += 1;
    let a = assess(100, &p, Some(100)).unwrap();
    assert_eq!(a.latency_pass, Some(true));
    assert!(!a.caps_pass && a.cap_overruns.contains("queued_worlds"));
    eprintln!(
        "latency passes while capacity fails: {:?}, {a:?}",
        p[18].census
    );
}

#[test]
fn diagnostic_timestamps_not_endpoints() {
    let mut p = hundred();
    for item in &mut p {
        item.arrival_ns = item.observed_ns;
        item.cancel_accepted_ns = Some(item.observed_ns);
        item.handler_return_ns = Some(item.observed_ns);
        item.finalizer_ns = Some(1);
    }
    let a = assess(100, &p, Some(2)).unwrap();
    assert_eq!(
        (a.p99_ns, a.within, a.latency_pass),
        (99, Some(2), Some(false))
    );
    eprintln!("late arrival and near-zero finalizer cannot shorten the client interval: {a:?}");
}

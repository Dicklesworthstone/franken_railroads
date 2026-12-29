//! BD-0081.1. Check the executable, actual native publication and the
//! public receipt verifier. Timing may change, client work must not.
use std::{path::PathBuf, process::Command};

fn run(n: u32) -> (PathBuf, std::process::Output) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "backlog-{}-{}-{n}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let out = Command::new(env!("CARGO_BIN_EXE_frr-bench"))
        .args([
            "run",
            "--workload",
            "native-backlog",
            "--allocation",
            "unpinned",
            "--out",
        ])
        .arg(&dir)
        .output()
        .unwrap();
    eprintln!(
        "{}: {} {}",
        dir.display(),
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    (dir, out)
}

#[cfg(not(feature = "native-store"))]
#[test]
fn no_reference_driver_substitution() {
    let (path, out) = run(0);
    assert_eq!(out.status.code(), Some(2));
    assert!(!path.exists());
    assert!(String::from_utf8_lossy(&out.stderr).contains("native-store"));
}

#[cfg(feature = "native-store")]
#[test]
fn backlog_workload_deterministic() {
    use serde_json::{Value, json};
    let mut first = None;
    for n in 0..2 {
        let (path, out) = run(n);
        assert!(out.status.success());
        assert!(path.join("native/cells.db").is_file());
        let receipt = path.join("receipt.json");
        let r: Value = serde_json::from_slice(&std::fs::read(&receipt).unwrap()).unwrap();
        let checked = Command::new(env!("CARGO_BIN_EXE_frr-bench"))
            .arg("validate")
            .arg(&receipt)
            .output()
            .unwrap();
        assert!(checked.status.success(), "validation: {checked:?}");
        let errors = frr_bench::validate(&r);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(r["host_contended"], true);
        assert_eq!(r["appenders"], 4);
        assert_eq!(r["readers"], 8);
        assert_eq!(r["load_samples_milli"].as_array().unwrap().len(), 9);
        let trace = r["trace"].as_array().unwrap();
        assert_eq!(trace.len(), 96);
        let timings = r["intervals_ns"].as_array().unwrap();
        assert_eq!(trace.len(), timings.len());
        let mut queries = Vec::new();
        let mut wall = 0;
        let mut writes = Vec::new();
        for (op, t) in trace.iter().zip(timings) {
            let start = t[0].as_u64().unwrap();
            let end = t[1].as_u64().unwrap();
            assert!(end > start);
            wall = wall.max(end);
            if op["client"].as_u64().unwrap() < 4 {
                writes.push((start, end));
            } else {
                queries.push(end - start);
            }
        }
        queries.sort_unstable();
        let m = &r["measurements"];
        assert_eq!(m["wall_ns"], wall);
        assert_eq!(writes.len(), 32);
        assert_eq!(queries.len(), 64);
        assert_eq!(m["appends_per_second_milli"], 32_000_000_000_000_u64 / wall);
        assert_eq!(m["query_p50_ns"], queries[31]);
        assert_eq!(m["query_p99_ns"], queries[63]);
        let series = m["backlog"].as_array().unwrap();
        assert_eq!(series.len(), 64);
        assert_eq!(series.last().unwrap()[1], 0);
        for (i, sample) in series.iter().enumerate() {
            let tick = sample[0].as_u64().unwrap();
            if series.get(i + 1).is_none_or(|next| next[0] != tick) {
                assert_eq!(
                    sample[1],
                    writes
                        .iter()
                        .filter(|&&(a, b)| a <= tick && tick < b)
                        .count()
                );
            }
        }
        assert_eq!(r["driver"], frr_runtime::DRIVER_VERSION);
        assert_eq!(r["arch"], std::env::consts::ARCH);
        assert_eq!(r["native"]["profile"]["fsqlite"], "0.5.1");
        assert_eq!(r["native"]["profile"]["power_loss_qualified"], false);
        let identity = json!([r["seed"], r["trace"], r["workload"]]);
        if let Some(previous) = &first {
            assert_eq!(&identity, previous);
        }
        first = Some(identity);
        // Keep the other side intact. A digest mismatch by itself
        // would not exercise the dispatcher's wave boundary check.
        for (field, samples) in [("trace", trace), ("intervals_ns", timings)] {
            for count in [84, 95, 97, 108] {
                let mut changed = r.clone();
                changed[field] =
                    Value::Array(samples.iter().cycle().take(count).cloned().collect());
                let errors = frr_bench::validate(&changed);
                assert!(
                    errors
                        .iter()
                        .any(|(_, why)| why == "incomplete append/query waves"),
                    "wrong verdict for {count} {field} items: {errors:?}"
                );
            }
        }
        for (pointer, value) in [
            ("/driver", json!("other")),
            ("/arch", json!(" ")),
            ("/host", Value::Null),
            ("/host/load_milli", Value::Null),
            ("/host_contended", json!(false)),
            ("/load_samples_milli", json!([])),
            ("/load_samples_milli/4", Value::Null),
            ("/trace/4/version", json!(3)),
            ("/workload/input_digest", json!("x")),
            ("/measurements/query_p99_ns", json!(0)),
            ("/measurements/backlog/0/1", json!(100)),
            ("/intervals_ns/0/1", json!(0)),
            ("/native/profile_digest", json!("bogus")),
        ] {
            let mut changed = r.clone();
            *changed.pointer_mut(pointer).unwrap() = value;
            assert!(
                !frr_bench::validate(&changed).is_empty(),
                "accepted {pointer}"
            );
        }
        eprintln!(
            "backlog {n} input {} 32 commits, 64 queries, p99 {}ns, {} samples",
            r["workload"]["input_digest"],
            m["query_p99_ns"],
            series.len()
        );
    }
}

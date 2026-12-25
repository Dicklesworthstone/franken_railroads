//! BD-0046.1. Exercise the shipped CLI and validator. Only a native run
//! may produce the durability schema.
use std::{path::PathBuf, process::Command};
const BIN: &str = env!("CARGO_BIN_EXE_frr-bench");

fn destination() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "rt2-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn benchmark(dir: &std::path::Path) -> std::process::Output {
    Command::new(BIN)
        .args([
            "run",
            "--workload",
            "native-durability",
            "--allocation",
            "unpinned",
            "--out",
        ])
        .arg(dir)
        .output()
        .unwrap()
}

#[cfg(not(feature = "native-store"))]
#[test]
fn native_durability_never_substitutes_the_memory_driver() {
    let dir = destination();
    let run = benchmark(&dir);
    assert_eq!(run.status.code(), Some(2));
    assert!(!dir.exists());
    assert!(String::from_utf8_lossy(&run.stderr).contains("native-store"));
    eprintln!("native-store feature required before creating a durability receipt");
}

#[cfg(feature = "native-store")]
#[test]
fn native_durability_receipt_recomputes_each_size() {
    use serde_json::{Value, json};
    let dir = destination();
    let run = benchmark(&dir);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let path = dir.join("receipt.json");
    let check = Command::new(BIN)
        .arg("validate")
        .arg(&path)
        .output()
        .unwrap();
    assert!(check.status.success(), "{check:?}");
    let report: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(report["host_contended"], true);
    let bytes = std::fs::read(&path).unwrap();
    let receipt: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(receipt["schema"], "frr.bench.durability/1");
    assert_eq!(receipt["declared_allocation"], "unpinned");
    assert!(receipt["host"]["load_milli"].is_u64());
    assert!(receipt.get("phases").is_none());
    assert_eq!(receipt["classes"].as_array().unwrap().len(), 3);
    for (i, size) in [128, 4096, 65536].into_iter().enumerate() {
        let row = &receipt["classes"][i];
        assert_eq!(row["object_bytes"], size);
        assert_eq!(row["head"], row["reopened"]);
        let mut ns = row["latencies_ns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(ns.len(), 100);
        ns.sort_unstable();
        assert_eq!(row["rates"]["p50_ns"], ns[49]);
        assert_eq!(row["rates"]["p99_ns"], ns[98]);
        assert_eq!(
            row["rates"]["commits_per_second_milli"],
            100_000_000_000_000u64 / row["wall_ns"].as_u64().unwrap()
        );
        eprintln!(
            "native {size} bytes, 100 commits, rates {}, host {}, allocation {}, reopened {}",
            row["rates"], receipt["host"], receipt["declared_allocation"], row["reopened"]
        );
    }
    for (field, bad) in [
        ("/classes/0/rates/p99_ns", json!(0)),
        ("/classes/1/wall_ns", json!(1)),
        ("/classes/1/object_bytes", json!(0)),
        ("/classes/1/latencies_ns/99", json!(0)),
        ("/classes/2/reopened", receipt["classes"][0]["head"].clone()),
        (
            "/classes/0/native/profile/power_loss_qualified",
            json!(true),
        ),
        ("/declared_allocation", Value::Null),
        ("/declared_allocation", json!("cores=bogus")),
        ("/applied_affinity", json!("0-2,2")),
        ("/pinning", json!("Enforced")),
        ("/host/scheduled_cores", json!(0)),
        ("/host/load_milli", Value::Null),
        ("/host_contended", json!(false)),
        ("/load_samples_milli", json!([])),
        ("/workload/input_digest", json!("changed")),
        ("/schema", json!("frr.bench.receipt/1")),
    ] {
        let mut altered = receipt.clone();
        *altered.pointer_mut(field).unwrap() = bad;
        let errors = frr_bench::validate(&altered);
        assert!(!errors.is_empty(), "accepted altered {field}");
        eprintln!("rejected {field} on {}", errors[0].0);
    }
    assert_eq!(
        benchmark(&dir).status.code(),
        Some(5),
        "cannot overwrite an earlier cost run"
    );
    assert_eq!(bytes, std::fs::read(&path).unwrap());
}

//! BDX-0067. The CLI must preserve the ordinary allocator, including its bytes.
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn save(key: &str, v: &Value) -> PathBuf {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("reuse-{}-{key}.json", std::process::id()));
    fs::File::create_new(&file)
        .unwrap()
        .write_all(&serde_json::to_vec(v).unwrap())
        .unwrap();
    file
}

fn invoke(name: &str, p: &Path, expected: i32) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([name, "--scenario"])
        .arg(p)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{name} {p:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
fn disabled_is_cold_and_every_profiled_report_is_checked() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/shortline/car-orders.json");
    let cold = invoke("compare-car-orders", &fixture, 0);
    let raw = invoke("bundle-reuse", &fixture, 0);
    assert_eq!(cold.stdout, raw.stdout);
    assert!(cold.stderr.is_empty() && raw.stderr.is_empty());
    let mut input = json!({"schema":"frr.shortline-reuse-request/v1","view":"grid"});
    let off = invoke("bundle-reuse", &save("off", &input), 0);
    assert_eq!(cold.stdout, off.stdout);
    assert!(off.stderr.is_empty());
    input["mode"] = json!("validate");
    input["profile"] = json!(true);
    let verified = invoke("bundle-reuse", &save("on", &input), 0);
    let report: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(
        report["result"],
        serde_json::from_slice::<Value>(&cold.stdout).unwrap()
    );
    assert_eq!(report["work"]["compared"], 32);
    let times: Value = serde_json::from_slice(&verified.stderr).unwrap();
    assert_eq!(times["phases"]["measured_arms"], 96);
    let again = invoke("compare-car-orders", &fixture, 0);
    assert_eq!(again.stdout, cold.stdout);
    eprintln!(
        "96-arm control before, unconfigured replay, explicit validate, after. Exact native bytes preserved"
    );
}

#[test]
fn reject_partial_rosters_and_caller_supplied_privileges() {
    for (i, field) in ["visit", "actor", "permission", "world"].iter().enumerate() {
        let mut req =
            json!({"schema":"frr.shortline-reuse-request/v1","view":"policies","mode":"reuse"});
        req[*field] = if i == 0 {
            json!(vec![0; 192])
        } else {
            json!("operator")
        };
        let rejected = invoke("bundle-reuse", &save(field, &req), 2);
        assert!(rejected.stdout.is_empty());
        let cause = if i == 0 {
            "visit must be a permutation"
        } else {
            "invalid reuse request"
        };
        assert!(String::from_utf8_lossy(&rejected.stderr).contains(cause));
        eprintln!("invalid {field} refused before disclosure");
    }
}

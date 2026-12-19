//! BD-0021. Scan the bytes issued in JSON receipts through the real CI command.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn scan(repo: &Path, exit: i32) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_frr-harness"))
        .args(["claim-lint", "scan", "--repo"])
        .arg(repo)
        .output()
        .unwrap();
    eprintln!(
        "claim-lint {:?}\n{}{}",
        result.status,
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.status.code(), Some(exit));
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn rendered_json_uses_decoded_wording() {
    let repo =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("claim-lint-{}", std::process::id()));
    let receipts = repo.join("docs/delivery/receipts");
    fs::create_dir_all(&receipts).unwrap();
    fs::create_dir_all(repo.join("registries")).unwrap();
    fs::write(
        repo.join("registries/claim_lint_allowlist.toml"),
        r#"
[[row]]
case = "b_bookkeeping"
context = "FA settlement"
location = "docs/delivery/receipts/settlement.json#books"
check_kind = "integrity"
"#,
    )
    .unwrap();
    fs::write(
        receipts.join("settlement.json"),
        r#"{"$id":"boo\u006bs","label":"reco\u006ecile the books"}"#,
    )
    .unwrap();
    fs::write(
        receipts.join("literal.json"),
        r#"{"label":"literal reco\\u006eciled, irreconcilable"}"#,
    )
    .unwrap();
    let control = scan(&repo, 0);
    assert_eq!(control["files_scanned"], 2);
    assert_eq!(control["occurrences"], 1);
    assert_eq!(control["findings"], 0);
    assert_eq!(control["unused_rows"], serde_json::json!([]));

    let path = receipts.join("public.json");
    fs::write(
        &path,
        r#"{"$id":"r1","label":"Form 55 reconciled with R-1"}"#,
    )
    .unwrap();
    let plain = scan(&repo, 2);
    fs::write(
        &path,
        r#"{"$id":"r\u0031","label":"Form 55\nreco\u006ecil\u0065d with R-1"}"#,
    )
    .unwrap();
    let escaped = scan(&repo, 2);
    assert_eq!(escaped, plain);
    assert_eq!(escaped["occurrences"], 2);
    assert_eq!(escaped["findings"], 1);
    let finding = &escaped["details"][0];
    assert_eq!(finding["location"], "docs/delivery/receipts/public.json#r1");
    assert_eq!(finding["rule"], "wording");
    assert_eq!(finding["relabel"], "parity");

    // A repeated key must not erase the first line's evidence.
    fs::write(
        &path,
        r#"{"$id":"r1",
        "label":"reco\u006eciled with R-1",
        "label":"parity"}"#,
    )
    .unwrap();
    assert_eq!(scan(&repo, 2), plain);
}

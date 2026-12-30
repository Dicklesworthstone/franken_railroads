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

#[test]
fn receipt_integrity_wording_is_bound_to_one_line_and_revision() {
    let repo = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("claim-lint-immutable-{}", std::process::id()));
    let path = "docs/delivery/receipts/negative.json";
    let receipt = repo.join(path);
    fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    fs::create_dir_all(repo.join("registries")).unwrap();
    let control = "{\n\"expected\":\"reject partner reconciliation for a public score\"\n}\n";
    let sha = frr_harness::criteria::sha256_hex(control.as_bytes());
    let anchor = format!("sha256:{sha}:L2");
    let allow = repo.join("registries/claim_lint_allowlist.toml");
    let entry = format!(
        r#"[[row]]
case = "b_bookkeeping"
context = "Integrity test of the public score refusal"
location = "{path}#{anchor}"
check_kind = "integrity"
"#
    );
    fs::write(&allow, &entry).unwrap();
    fs::write(&receipt, control).unwrap();
    let report = scan(&repo, 0);
    assert_eq!(report["occurrences"], 1);
    assert_eq!(report["unused_rows"], serde_json::json!([]));

    fs::write(&allow, entry.replace(":L2", ":L1")).unwrap();
    let wrong_line = scan(&repo, 2);
    assert_eq!(
        wrong_line["details"][0]["location"],
        format!("{path}#{anchor}")
    );
    fs::write(&allow, &entry).unwrap();
    for (plant, count) in [
        (control.replace("reject", "claim"), 1),
        (control.replace("\n}", ",\n\"result\":\"reconciled\"\n}"), 2),
        (
            format!("{{\"$id\":\"{anchor}\",\n\"result\":\"reconcil\\u0065d\"}}"),
            1,
        ),
    ] {
        fs::write(&receipt, plant).unwrap();
        let report = scan(&repo, 2);
        assert_eq!(report["findings"], count);
        assert_eq!(
            report["unused_rows"],
            serde_json::json!([format!("{path}#{anchor}")])
        );
    }
    fs::write(&receipt, control).unwrap();
    fs::write(receipt.with_file_name("copy.json"), control).unwrap();
    let copy = scan(&repo, 2);
    assert_eq!(copy["findings"], 1);
    assert_eq!(
        copy["details"][0]["location"],
        format!("docs/delivery/receipts/copy.json#{anchor}")
    );
}

// BDX-0019. A clean-room copy of the actual inputs lets us exercise the
// mandatory command without putting a public mislabel in the repository.
fn gate_repo(tag: &str) -> std::path::PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repo = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("gate-lint-{tag}-{}", std::process::id()));
    fs::create_dir(&repo).unwrap();
    for file in [
        "registries/refusals.toml",
        "registries/verbs.toml",
        "registries/claim_lint_allowlist.toml",
        "docs/refusals.md",
        "docs/refusals_exit_table.md",
        "fixtures/claim_lint/cases.json",
        "crates/frr-harness/data/criteria.toml",
    ] {
        let target = repo.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(src.join(file), target).unwrap();
    }
    for sub in ["docs/delivery/receipts", "docs/delivery/gates", "schemas"] {
        fs::create_dir_all(repo.join(sub)).unwrap();
    }
    repo
}

fn required(repo: &Path, code: i32) -> Value {
    let child = Command::new(env!("CARGO_BIN_EXE_frr-harness"))
        .args(["claim-lint", "required"])
        .current_dir(repo)
        .output()
        .unwrap();
    eprintln!(
        "required exit {:?}: {}\n{}",
        child.status,
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    assert_eq!(child.status.code(), Some(code));
    if code == 3 {
        assert!(child.stdout.is_empty());
        return Value::String(String::from_utf8(child.stderr).unwrap());
    }
    serde_json::from_slice(&child.stdout).unwrap()
}

fn gate_case(id: &str) -> Value {
    let bundle: Value =
        serde_json::from_str(include_str!("../../../fixtures/claim_lint/cases.json")).unwrap();
    let case = bundle["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap();
    let actual = serde_json::to_value(frr_harness::claimlint::run_case(case).unwrap()).unwrap();
    eprintln!("BD-0021.2 {id}: {actual}");
    actual
}

#[test]
fn gauge_receipt_denial_cannot_authorize_public_promotion() {
    use frr_harness::criteria::sha256_hex;
    let repo = gate_repo("gauge-isa");
    let path = "docs/delivery/receipts/BD-0023.1/2026-12-30-isa-units.json";
    let filed = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap();
    let target = repo.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, &filed).unwrap();
    let pin = format!("{path}#sha256:{}:L45", sha256_hex(filed.as_bytes()));
    let control = required(&repo, 0);
    assert_eq!(control["findings"], 0);
    assert!(
        !control["unused_rows"]
            .as_array()
            .unwrap()
            .contains(&Value::from(pin.as_str()))
    );

    // Keep the file name, offending term and line number fixed. Changing
    // the denial into an endorsement must invalidate the reviewed bytes.
    let promotion = filed.replacen(
        "reject relabelling public scores",
        "allow relabelling public scores",
        1,
    );
    assert_ne!(promotion, filed);
    fs::write(&target, &promotion).unwrap();
    let changed = required(&repo, 2);
    assert_eq!(changed["findings"], 1);
    let finding = &changed["details"][0];
    assert_eq!(finding["rule"], "wording");
    assert_eq!(finding["relabel"], "parity");
    assert_eq!(
        finding["location"],
        format!("{path}#sha256:{}:L45", sha256_hex(promotion.as_bytes()))
    );
    assert!(
        changed["unused_rows"]
            .as_array()
            .unwrap()
            .contains(&Value::from(pin.as_str()))
    );

    fs::write(&target, &filed).unwrap();
    fs::write(target.with_file_name("copy.json"), &filed).unwrap();
    let copied = required(&repo, 2);
    assert_eq!(copied["findings"], 1);
    assert_eq!(
        copied["details"][0]["location"],
        pin.replace("2026-12-30-isa-units.json", "copy.json")
    );
}

#[test]
fn planted_mislabel_blocks() {
    let repo = gate_repo("mislabel");
    let control = required(&repo, 0);
    assert_eq!(control["criterion"], "M0.standing.GATE-EPI-7");
    assert_eq!(control["controls"].as_array().unwrap().len(), 8);
    assert_eq!(control["findings"], 0);
    fs::write(
        repo.join("docs/delivery/receipts/holdout.json"),
        r#"{"$id":"h1","claim":"holdout reconciled within 3%"}"#,
    )
    .unwrap();
    let plant = required(&repo, 2);
    assert_eq!(plant["findings"], 1);
    assert_eq!(
        plant["details"][0]["location"],
        "docs/delivery/receipts/holdout.json#h1"
    );
    let cases = gate_case("case2");
    assert_eq!(cases.as_array().unwrap().len(), 1);
    assert_eq!(cases[0]["relabel"], "validated (scoped)");
    let registry = repo.join("crates/frr-harness/data/criteria.toml");
    let text = fs::read_to_string(&registry).unwrap();
    fs::write(
        registry,
        text.replace("check = \"claim_lint\"", "check = \"absent\""),
    )
    .unwrap();
    let fault = required(&repo, 3);
    assert!(fault.as_str().unwrap().contains("GATE-EPI-7"));
}

#[cfg(unix)]
#[test]
fn incomplete_scan_cannot_go_green() {
    let repo = gate_repo("walk");
    let nested = repo.join("docs/delivery/receipts/nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("control.json"), "{}").unwrap();
    assert_eq!(required(&repo, 0)["files_scanned"], 5);
    std::os::unix::fs::symlink("missing-receipt", nested.join("broken.json")).unwrap();
    assert!(required(&repo, 3).as_str().unwrap().contains("broken.json"));
}

#[test]
fn bookkeeping_control_passes() {
    assert_eq!(gate_case("case3"), serde_json::json!([]));
}

#[test]
fn receipt_resolution_fixtures_fail() {
    for (case, rule) in [
        ("case1", "claim_type"),
        ("case6", "receipt_resolution"),
        ("case7", "receipt_resolution"),
    ] {
        let errors = gate_case(case);
        assert_eq!(errors.as_array().unwrap().len(), 1, "{case}");
        assert_eq!(errors[0]["rule"], rule, "{case}");
    }
}

#[test]
fn scan_anchors_distinguish_renderers() {
    use frr_harness::claimlint::occurrences;
    let locations = |path, text| {
        occurrences(path, text)
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        locations(
            "policy.md",
            "# Résumé / A-B!\nreconciled\n| R-1 | reconcile |\nreconcile"
        ),
        [
            "policy.md#résumé--a-b",
            "policy.md#R-1",
            "policy.md#résumé--a-b"
        ]
    );
    assert_eq!(
        locations(
            "r.toml",
            "[[refusal]]\ncode = \"RC-1\"\ndetail = \"reconciled\"\n[suffix]\ntext = \"reconcile\""
        ),
        ["r.toml#refusal.code=RC-1", "r.toml#suffix."]
    );
    assert_eq!(
        locations("doc.json", r#"{ "$id": "SPEC", "x": "reco\u006ecile" }"#),
        ["doc.json#SPEC"]
    );
    eprintln!("TOML table/key and Markdown anchors survive JSON string decoding");
}

#[test]
fn control_roster_must_be_complete_and_unique() {
    let repo = gate_repo("roster");
    let path = repo.join("fixtures/claim_lint/cases.json");
    let original = fs::read(&path).unwrap();
    fs::write(&path, br#"{"cases":[]}"#).unwrap();
    assert!(
        required(&repo, 3)
            .as_str()
            .unwrap()
            .contains("control roster")
    );
    let mut bundle: Value = serde_json::from_slice(&original).unwrap();
    bundle["cases"].as_array_mut().unwrap().pop().unwrap();
    let replacement = bundle["cases"][0].clone();
    for extra in [None, Some(replacement)] {
        if let Some(row) = extra {
            bundle["cases"].as_array_mut().unwrap().push(row);
        }
        fs::write(&path, serde_json::to_vec(&bundle).unwrap()).unwrap();
        assert!(
            required(&repo, 3)
                .as_str()
                .unwrap()
                .contains("control roster")
        );
    }
    fs::write(&path, original).unwrap();
    assert_eq!(required(&repo, 0)["controls"].as_array().unwrap().len(), 8);
}

#[test]
fn case_and_manifest_share_the_parsed_bytes() {
    let repo = gate_repo("bundle");
    let bundle = repo.join("fixtures/claim_lint/cases.json");
    let command = |cmd: &str, args: &[&str]| {
        let file = repo.join(format!("{cmd}.json"));
        let r = Command::new(env!("CARGO_BIN_EXE_frr-harness"))
            .args(["claim-lint", cmd])
            .arg(&bundle)
            .args(args)
            .arg("--out")
            .arg(&file)
            .output()
            .unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        assert_eq!(r.stdout, fs::read(file).unwrap());
        serde_json::from_slice::<Value>(&r.stdout).unwrap()
    };
    let live = required(&repo, 0);
    let manifest = command("manifest", &[]);
    assert_eq!(manifest["manifest_digest"], live["manifest_sha256"]);
    assert_eq!(manifest["cases"], live["controls"]);
    let case = command("case", &["case2"]);
    assert_eq!(case["findings"], 1);
    assert_eq!(case["details"], gate_case("case2"));
    fs::write(&bundle, b"{").unwrap();
    let fault = Command::new(env!("CARGO_BIN_EXE_frr-harness"))
        .args(["claim-lint", "manifest"])
        .arg(&bundle)
        .output()
        .unwrap();
    assert_eq!(fault.status.code(), Some(3));
    assert!(fault.stdout.is_empty());
    eprintln!("case, manifest and live control digest agree. Broken bundle refused");
}

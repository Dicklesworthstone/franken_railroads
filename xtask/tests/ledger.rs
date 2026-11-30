//! BD-0005.1 cases 1–18: `cargo xtask registry-check docs/delivery` over the
//! committed clean fixture ledger, with one planted change per case.

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::*;
use xtask::ledger::{self, sha256_hex};

const ARCHIVE: &str = "GATE-SRC-EP724-ARCHIVE";
const ARCHIVE_DIR: &str = "docs/delivery/gates/GATE-SRC-EP724-ARCHIVE";
const CLEAN_RECORD: &str = "docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/2026-12-30-archive.md";

fn pass() -> &'static str {
    "\"Pass\""
}

fn only(r: &ledger::Report, rule: &'static str, path: &str) {
    assert_eq!(
        rules(r),
        vec![(rule, path.to_string())],
        "{:#}",
        r.to_json()
    );
}

/// GATE-KERN-1's key file with BD-0059's `m0-spike` (and optional extras).
fn kern_keys(m0_spike: &str, extra: &str) -> String {
    format!("gate = \"GATE-KERN-1\"\nowner_row = \"§0 GATE-KERN-1\"\n{m0_spike}{extra}")
}

const M0_SPIKE: &str = "\n[keys.m0-spike]\nfiler = \"BD-0059\"\nkind = \"Integrity\"\ncriterion = \"the M0 kernel spike\"\nsince = \"2026-12-01\"\n";
const M1_FLOOR: &str = "\n[keys.m1-floor]\nfiler = \"BD-0120\"\nkind = \"Integrity\"\ncriterion = \"the M1 kernel floor\"\nsince = \"2026-12-02\"\n";

#[test]
fn clean_ledger_passes() {
    let d = fixture("clean");
    let r = run(&d);
    assert_eq!(r.exit(), 0);
    let j = r.to_json();
    for (_, counter) in ledger::RULES {
        assert_eq!(j[counter], 0, "{counter}");
    }
    assert_eq!(j["violations"], 0);
    for k in ["first_path", "first_detail", "last_path", "last_detail"] {
        assert!(j[k].is_null(), "{k}");
    }
    assert_eq!((r.records, r.uses, r.events, r.receipts), (2, 1, 1, 2));
}

#[test]
fn lowercase_gate_folder_rejected() {
    let d = fixture("lower");
    let p = "docs/delivery/gates/gate-epi-7/2026-12-01-m1-ledger.md";
    put(
        &d,
        p,
        &record(
            "GATE-EPI-7",
            "m1-ledger",
            "2026-12-01",
            Some("BD-0001"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    only(&r, "ledger/path-shape", p);
    assert_eq!(r.to_json()["path_violations"], 1);
}

#[test]
fn undeclared_key_rejected() {
    let d = fixture("undeclared");
    let p = format!("{ARCHIVE_DIR}/2026-12-30-archive-v2.md");
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive-v2",
            "2026-12-30",
            Some("BD-0011"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    // The `…-archive.md` control in the same folder raises nothing.
    only(&r, "ledger/undeclared-key", &p);
    let j = r.to_json();
    assert_eq!(
        (j["undeclared_keys"].clone(), j["wrong_filers"].clone()),
        (1.into(), 0.into())
    );
}

#[test]
fn missing_key_file_rejected() {
    let d = fixture("nokeyfile");
    let p = "docs/delivery/gates/GATE-EPI-7/2026-12-01-m1-ledger.md";
    file(
        &d,
        p,
        &record(
            "GATE-EPI-7",
            "m1-ledger",
            "2026-12-01",
            Some("BD-0001"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    only(&r, "ledger/undeclared-key", p);
    assert!(
        r.violations[0]
            .detail
            .contains("registries/gate_keys/GATE-EPI-7.toml")
    );
}

#[test]
fn filename_check_field_disagree() {
    let d = fixture("disagree");
    let p = format!("{ARCHIVE_DIR}/2026-12-29-archive.md");
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "restore",
            "2026-12-29",
            Some("BD-0011"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    only(&r, "ledger/undeclared-key", &p);
    assert!(r.violations[0].detail.contains("differs from check"));
}

#[test]
fn kill_judgment_key_declared() {
    let p = "docs/delivery/gates/KILL-HARN-1/2027-03-01-m0-exit-kill-judgment.md";
    let rec = record(
        "KILL-HARN-1",
        "m0-exit-kill-judgment",
        "2027-03-01",
        Some("BDX-0019"),
        pass(),
        LINK,
    );
    let keys = "registries/gate_keys/KILL-HARN-1.toml";
    // (a) declared by the exit review that files it.
    let d = fixture("kill-a");
    put(
        &d,
        keys,
        &key_file("KILL-HARN-1", &[("m0-exit-kill-judgment", "BDX-0019")]),
    );
    file(&d, p, &rec);
    let r = run(&d);
    assert!(r.violations.is_empty(), "(a) {:#}", r.to_json());
    // (b) no table for the key: no implicit kill-judgment key (OR4-06).
    let d = fixture("kill-b");
    put(
        &d,
        keys,
        &key_file("KILL-HARN-1", &[("m0-exit-review", "BDX-0019")]),
    );
    file(&d, p, &rec);
    only(&run(&d), "ledger/undeclared-key", p);
    // (c) declared, but by another exit review.
    let d = fixture("kill-c");
    put(
        &d,
        keys,
        &key_file("KILL-HARN-1", &[("m0-exit-kill-judgment", "BD-0176")]),
    );
    file(&d, p, &rec);
    only(&run(&d), "ledger/wrong-filer", p);
}

#[test]
fn template_violation_counted() {
    let d = fixture("template");
    let no_reviewer = format!("{ARCHIVE_DIR}/2026-12-02-archive.md");
    let pending = format!("{ARCHIVE_DIR}/2026-12-03-archive.md");
    let causeless = format!("{ARCHIVE_DIR}/2026-12-04-archive.md");
    let text = record(
        ARCHIVE,
        "archive",
        "2026-12-02",
        Some("BD-0011"),
        pass(),
        LINK,
    )
    .replace("reviewer = \"fixture reviewer\"\n", "");
    file(&d, &no_reviewer, &text);
    file(
        &d,
        &pending,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-03",
            Some("BD-0011"),
            "\"Pending\"",
            LINK,
        ),
    );
    file(
        &d,
        &causeless,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-04",
            Some("BD-0011"),
            "{ NotRun = {} }",
            LINK,
        ),
    );
    let r = run(&d);
    let mut want = vec![
        ("ledger/template", no_reviewer),
        ("ledger/template", pending),
        ("ledger/template", causeless),
    ];
    want.sort();
    assert_eq!(rules(&r), want, "{:#}", r.to_json());
    assert_eq!(r.to_json()["template_violations"], 3);
}

#[test]
fn retired_key_rejected_for_new_records() {
    let d = fixture("retired");
    put(
        &d,
        "registries/gate_keys/GATE-KERN-1.toml",
        &kern_keys(&format!("{M0_SPIKE}retired = \"2026-12-15\"\n"), ""),
    );
    let old = "docs/delivery/gates/GATE-KERN-1/2026-12-10-m0-spike.md";
    let new = "docs/delivery/gates/GATE-KERN-1/2026-12-20-m0-spike.md";
    file(
        &d,
        old,
        &record(
            "GATE-KERN-1",
            "m0-spike",
            "2026-12-10",
            Some("BD-0059"),
            pass(),
            LINK,
        ),
    );
    file(
        &d,
        new,
        &record(
            "GATE-KERN-1",
            "m0-spike",
            "2026-12-20",
            Some("BD-0059"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    only(&r, "ledger/undeclared-key", new);
    assert!(r.violations[0].detail.contains("retired on 2026-12-15"));
}

#[test]
fn mutated_record_detected() {
    let d = fixture("mutated");
    let p = d.join(CLEAN_RECORD);
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains("Clean fixture record"));
    fs::write(
        &p,
        text.replace("Clean fixture record", "Clean fixture recorD"),
    )
    .unwrap();
    let r = run(&d);
    only(&r, "ledger/mutated-record", CLEAN_RECORD);
    assert_eq!(r.exit(), ledger::EXIT_CHAIN);
    assert_eq!(r.exit(), 8);
}

/// Rewrite row `n` (1-based) of a tree's index and re-chain every later row,
/// so the head index is internally consistent and only the base comparison
/// can see the rewrite.
fn rewrite_row(repo: &Path, n: usize) {
    let p = repo.join("docs/delivery/_index.jsonl");
    let text = fs::read_to_string(&p).unwrap();
    let mut rows: Vec<String> = text.lines().map(str::to_string).collect();
    let mut v: serde_json::Value = serde_json::from_str(&rows[n - 1]).unwrap();
    v["filed_at"] = "2026-11-01T00:00:00Z".into();
    rows[n - 1] = v.to_string();
    for i in n..rows.len() {
        let mut v: serde_json::Value = serde_json::from_str(&rows[i]).unwrap();
        v["prev"] = format!("sha256:{}", sha256_hex(rows[i - 1].as_bytes())).into();
        rows[i] = v.to_string();
    }
    fs::write(&p, rows.join("\n") + "\n").unwrap();
}

#[test]
fn index_append_only_vs_base() {
    let base = fixture("base");
    let head = fixture("head");
    rewrite_row(&head, 3);
    assert!(
        run(&head).violations.is_empty(),
        "the rewrite is internally consistent"
    );
    let r = report(&head, Some(&base));
    only(&r, "ledger/mutated-record", "docs/delivery/_index.jsonl:3");
    assert_eq!(r.exit(), 8);
    // An appended row keeps the base a prefix.
    let head = fixture("head-append");
    file(
        &head,
        &format!("{ARCHIVE_DIR}/2026-12-31-archive.md"),
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            pass(),
            LINK,
        ),
    );
    assert!(report(&head, Some(&base)).violations.is_empty());
}

#[test]
fn unindexed_record_detected() {
    let d = fixture("unindexed");
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    put(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            pass(),
            LINK,
        ),
    );
    only(&run(&d), "ledger/unindexed", &p);
}

#[test]
fn unresolved_link_detected() {
    let d = fixture("unresolved");
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    let links = r#"["docs/delivery/receipts/BD-0010/2026-12-31-week0_archive_verify.json"]"#;
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            pass(),
            links,
        ),
    );
    let r = run(&d);
    only(&r, "ledger/unresolved-link", &p);
    assert_eq!(r.to_json()["unresolved_links"], 1);
    // An indexed receipt digest resolves.
    let d = fixture("digest-link");
    let index = fs::read_to_string(d.join("docs/delivery/_index.jsonl")).unwrap();
    let row: serde_json::Value = serde_json::from_str(index.lines().next().unwrap()).unwrap();
    let links = format!("[\"{}\"]", row["sha256"].as_str().unwrap());
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            pass(),
            &links,
        ),
    );
    assert!(run(&d).violations.is_empty());
}

#[test]
fn repeat_goes_to_log() {
    let d = fixture("repeat");
    // Sorts before the original by path; the index decides which is the record.
    let rerun = format!("{ARCHIVE_DIR}/2026-12-30-archive-rerun.md");
    file(
        &d,
        &rerun,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-30",
            Some("BD-0011"),
            pass(),
            LINK,
        ),
    );
    let log = format!("{ARCHIVE_DIR}/_repeats.log");
    put(
        &d,
        &log,
        concat!(
            r#"{"ts_utc":"2026-12-30T18:00:00Z","key":"archive","date":"2026-12-30","verdict":"Pass","execution":"e2e/week0_archive_verify.sh run 2","evidence_digest":"sha256:9999999999999999999999999999999999999999999999999999999999999999","reason":"re-run after the SSD remount"}"#,
            "\n",
            r#"{"ts_utc":"2026-12-30T19:00:00Z","key":"archive","verdict":"Pass"}"#,
            "\n"
        ),
    );
    let r = run(&d);
    let repeats: Vec<_> = r
        .violations
        .iter()
        .filter(|v| v.rule == "ledger/repeat-as-record")
        .map(|v| (v.path.as_str(), v.detail.as_str()))
        .collect();
    assert_eq!(repeats.len(), 2, "{repeats:?}");
    assert!(
        repeats
            .iter()
            .any(|(p, d)| *p == rerun && d.contains(CLEAN_RECORD))
    );
    assert!(
        repeats
            .iter()
            .any(|(p, d)| *p == log && d.starts_with("line 2 "))
    );
    assert!(!r.violations.iter().any(|v| v.path == CLEAN_RECORD));
    assert_eq!(r.to_json()["repeat_violations"], 2);
}

#[test]
fn receipt_attribution_cv11() {
    let d = fixture("cv11");
    let p = "docs/delivery/receipts/BD-0007/2026-11-30-week0_snapshot_tool.json";
    let text = read("xtask/fixtures/ledger/clean/docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json")
        .replace("\"BD-0010\"", "\"BD-0007.2\"");
    file(&d, p, &text);
    let r = run(&d);
    only(&r, "ledger/schema", p);
    assert!(r.violations[0].detail.contains("CV-11"));
}

#[test]
fn template_dir_skipped() {
    let d = fixture("tmpl");
    put(
        &d,
        "docs/delivery/_template/broken.md",
        "+++\nthis is = = not toml\n",
    );
    put(
        &d,
        "docs/delivery/_template/gates/gate-x/notes.txt",
        "stray",
    );
    let r = run(&d);
    assert!(r.violations.is_empty(), "{:#}", r.to_json());
    assert_eq!(r.files, 6);
}

#[test]
fn report_deterministic() {
    let d = fixture("determinism");
    let out = |name: &str| {
        let p = d.join(format!("{name}.json"));
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["registry-check", "docs/delivery", "--repo"])
            .arg(&d)
            .arg("--out")
            .arg(&p)
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        fs::read(p).unwrap()
    };
    let (a, b) = (out("a"), out("b"));
    assert_eq!(a, b);
    let j: serde_json::Value = serde_json::from_slice(&a).unwrap();
    assert_eq!(j["check"], "ledger");
    assert_eq!(j["violations"], 0);
    // A violating tree is just as reproducible, and its list is sorted.
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    put(
        &d,
        &p,
        &record(ARCHIVE, "archive", "2026-12-31", None, "\"Pending\"", "[]"),
    );
    let v = |name: &str| {
        let p = d.join(format!("{name}.json"));
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["registry-check", "docs/delivery", "--repo"])
            .arg(&d)
            .arg("--out")
            .arg(&p)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(3));
        (fs::read(p).unwrap(), o.stdout)
    };
    assert_eq!(v("c"), v("d"));
}

#[test]
fn wrong_filer_rejected() {
    let d = fixture("filer");
    put(
        &d,
        "registries/gate_keys/GATE-KERN-1.toml",
        &kern_keys(M0_SPIKE, M1_FLOOR),
    );
    let other = "docs/delivery/gates/GATE-KERN-1/2026-12-10-m1-floor.md";
    let none = "docs/delivery/gates/GATE-KERN-1/2026-12-11-m1-floor.md";
    let control = "docs/delivery/gates/GATE-KERN-1/2026-12-12-m1-floor.md";
    file(
        &d,
        other,
        &record(
            "GATE-KERN-1",
            "m1-floor",
            "2026-12-10",
            Some("BD-0059"),
            pass(),
            LINK,
        ),
    );
    file(
        &d,
        none,
        &record("GATE-KERN-1", "m1-floor", "2026-12-11", None, pass(), LINK),
    );
    file(
        &d,
        control,
        &record(
            "GATE-KERN-1",
            "m1-floor",
            "2026-12-12",
            Some("BD-0120"),
            pass(),
            LINK,
        ),
    );
    let r = run(&d);
    assert_eq!(
        rules(&r),
        vec![
            ("ledger/wrong-filer", other.to_string()),
            ("ledger/wrong-filer", none.to_string())
        ],
        "{:#}",
        r.to_json()
    );
    assert_eq!(r.to_json()["wrong_filers"], 2);
}

#[test]
fn key_table_append_only() {
    let keys = "registries/gate_keys/GATE-KERN-1.toml";
    let base = fixture("keys-base");
    put(&base, keys, &kern_keys(M0_SPIKE, ""));
    let head = |name: &str, text: String| {
        let d = fixture(name);
        put(&d, keys, &text);
        report(&d, Some(&base))
    };
    let a = head("keys-a", kern_keys(M0_SPIKE, M1_FLOOR));
    let b = head(
        "keys-b",
        kern_keys(
            &M0_SPIKE.replace("the M0 kernel spike", "any kernel spike"),
            M1_FLOOR,
        ),
    );
    let c = head("keys-c", kern_keys("", M1_FLOOR));
    let dd = head(
        "keys-d",
        kern_keys(&format!("{M0_SPIKE}retired = \"2027-01-15\"\n"), ""),
    );
    assert!(a.violations.is_empty(), "A {:#}", a.to_json());
    assert!(dd.violations.is_empty(), "D {:#}", dd.to_json());
    only(&b, "ledger/key-table-mutated", keys);
    assert!(
        b.violations[0]
            .detail
            .contains("[keys.m0-spike] changed: criterion")
    );
    only(&c, "ledger/key-table-mutated", keys);
    assert!(
        c.violations[0]
            .detail
            .contains("[keys.m0-spike] was removed")
    );
    let total: usize = [&a, &b, &c, &dd]
        .iter()
        .map(|r| r.count("ledger/key-table-mutated"))
        .sum();
    assert_eq!(total, 2);
}

/// The append helper refuses a second row for a path, a broken chain and an
/// unknown `--supersedes`, and a superseded receipt is held only to CV-11.
#[test]
fn index_helper_refusals_and_supersession() {
    let d = fixture("helper");
    let rec = d.join(CLEAN_RECORD);
    let e = ledger::append_index(&d, &rec, None, "2026-12-31T00:00:00Z").unwrap_err();
    assert_eq!(e.0, ledger::EXIT_USAGE, "{}", e.1);
    // A legacy-shaped receipt fails the schema until a conforming one supersedes it.
    let legacy = "docs/delivery/receipts/BD-0010/2026-12-01-unit_tests.json";
    file(
        &d,
        legacy,
        "{\"bead\": \"BD-0010\", \"result\": \"pass\"}\n",
    );
    let r = run(&d);
    assert!(!r.violations.is_empty());
    assert!(
        r.violations
            .iter()
            .all(|v| v.rule == "ledger/schema" && v.path == legacy)
    );
    let receipt = "docs/delivery/receipts/BD-0010/2026-12-31-week0_archive_verify.json";
    put(&d, receipt, &read("xtask/fixtures/ledger/clean/docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json").replace("2026-12-30", "2026-12-31"));
    let e = ledger::append_index(
        &d,
        &d.join(receipt),
        Some("docs/delivery/receipts/BD-0010/nope.json"),
        "x",
    )
    .unwrap_err();
    assert_eq!(e.0, ledger::EXIT_USAGE, "{}", e.1);
    ledger::append_index(&d, &d.join(receipt), Some(legacy), "2026-12-31T00:00:00Z").unwrap();
    let r = run(&d);
    assert!(r.violations.is_empty(), "{:#}", r.to_json());
    // Supersession never excuses a mutation.
    fs::write(
        d.join(legacy),
        "{\"bead\": \"BD-0010\", \"result\": \"fail\"}\n",
    )
    .unwrap();
    only(&run(&d), "ledger/mutated-record", legacy);
    // A broken chain refuses further appends.
    let d = fixture("helper-broken");
    put(
        &d,
        receipt,
        &read(
            "xtask/fixtures/ledger/clean/docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json",
        ),
    );
    let p = d.join("docs/delivery/_index.jsonl");
    let text = fs::read_to_string(&p).unwrap().replacen(
        "\"prev\":\"sha256:47bf",
        "\"prev\":\"sha256:57bf",
        1,
    );
    fs::write(&p, text).unwrap();
    let e = ledger::append_index(&d, &d.join(receipt), None, "x");
    assert_eq!(e.unwrap_err().0, ledger::EXIT_CHAIN);
}

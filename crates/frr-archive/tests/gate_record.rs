//! BD-0011 record checks over fixture evidence: the GATE-SRC-EP724-ARCHIVE
//! record that `gate::build` writes, judged by `gate::check` (tests 1-7),
//! each with a planted negative. Tests 8 and 9 (declared key, index row,
//! immutability) are BD-0005.1's `xtask registry-check`, run by
//! `e2e/w0_gate_ep724_archive.sh` over the filed record.

use std::fs;
use std::path::{Path, PathBuf};

use frr_archive::appj::TargetClass;
use frr_archive::gate::{self, Build, Run};
use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::Row;
use serde_json::{Value, json};
use toml::{Table, Value as Toml};

const DATE: &str = "2026-12-31";
const RECEIPT: &str = "docs/delivery/receipts/BD-0010/2026-12-31-week0_archive_verify.json";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fresh(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd0011-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn target(id: &str, class: TargetClass) -> Target {
    Target {
        target_id: id.to_string(),
        src: "SRC-US-041".to_string(),
        class,
        role: Role::Data,
        expected_title: format!("{id}.xlsx"),
        endpoint: format!("https://example.invalid/{id}.xlsx"),
        method: AccessMode::HttpFile,
        expected_support: format!("support of {id}"),
        listing_evidence: "fixture listing#sha256:00".to_string(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

fn row(id: &str, disposition: Value, blobs: Value) -> Row {
    serde_json::from_value(json!({
        "blobs": blobs, "disposition": disposition, "endpoint": format!("https://example.invalid/{id}.xlsx"),
        "expected_title": format!("{id}.xlsx"), "inventory_digest": "sha256:fixture", "listed_title": null,
        "observed_coverage": null, "prev": "sha256:0", "published": null, "retrieval": null,
        "retrieved_at": 1_796_000_000_000_i64, "revision_of": null, "role": "Data", "schema_observed": null,
        "second_copy": [], "src": "SRC-US-041", "target_id": id, "upstream": "Absent"
    }))
    .unwrap()
}

fn blob(hex: char) -> Value {
    json!([{"bytes": 3, "media_type": "application/octet-stream", "sha256": hex.to_string().repeat(64)}])
}

fn lost(id: &str) -> Value {
    json!({"Lost": {"expected_title": format!("{id}.xlsx"), "reason": "HTTP 404 at the listed URL",
                    "last_attempt": 1_796_109_515_641_i64, "expected_support": format!("support of {id}")}})
}

/// Four targets: one captured and one lost EP 724 workbook, one EP 787
/// file, one unpinned same-week source; and a clean run over all four.
struct Fx {
    dir: PathBuf,
    inv: Inventory,
    rows: Vec<Row>,
    run: Run,
}

fn run_of(den: Value, failed: u64) -> Run {
    let total: u64 = den
        .as_object()
        .unwrap()
        .values()
        .flat_map(|d| d.as_object().unwrap().values().map(|v| v.as_u64().unwrap()))
        .sum();
    gate::read_run(
        &json!({"tag": "summary", "run_id": "fx", "runner": "week0-minimal", "script": "week0_archive_verify",
                "denominator": total + 4, "passed": total + 4 - failed, "failed": failed, "skipped": 0,
                "unexecuted": 0, "faults": 0, "first_failing": null, "inventory_denominator": den})
        .to_string(),
    )
    .unwrap()
}

fn fx(name: &str, with_lost: bool) -> Fx {
    let dir = fresh(name);
    let inv = inventory::freeze(
        vec![
            target("w1", TargetClass::Ep724Workbook),
            target("w2", TargetClass::Ep724Workbook),
            target("m1", TargetClass::Ep787ServiceMetrics),
            target("u1", TargetClass::SameWeekLowerUrgency),
        ],
        "2026-11-30T00:00:00Z",
        None,
    );
    let w2 = if with_lost {
        row("w2", lost("w2"), json!([]))
    } else {
        row("w2", json!({"Captured": {"pinned_cut": null}}), blob('b'))
    };
    let rows = vec![
        row("w1", json!({"Captured": {"pinned_cut": null}}), blob('a')),
        w2,
        row("m1", json!({"Captured": {"pinned_cut": null}}), blob('c')),
        row("u1", json!("CapturedUnpinned"), blob('d')),
    ];
    let w = if with_lost {
        json!({"Captured": 1, "Lost": 1})
    } else {
        json!({"Captured": 2})
    };
    let run = run_of(
        json!({"Ep724Workbook": w, "Ep787ServiceMetrics": {"Captured": 1},
               "SameWeekLowerUrgency": {"CapturedUnpinned": 1}}),
        0,
    );
    let receipt = dir.join(RECEIPT);
    fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    fs::write(&receipt, b"{\"bead\": \"BD-0010\"}\n").unwrap();
    fs::write(
        dir.join("docs/delivery/_index.jsonl"),
        format!("{{\"sha256\":\"sha256:{}\"}}\n", "e".repeat(64)),
    )
    .unwrap();
    Fx {
        dir,
        inv,
        rows,
        run,
    }
}

fn record(f: &Fx, date: &str) -> String {
    let sha = format!(
        "sha256:{}",
        frr_archive::sha256_hex(&fs::read(f.dir.join(RECEIPT)).unwrap())
    );
    let links = vec![
        "docs/delivery/_index.jsonl".to_string(),
        format!("sha256:{}", "e".repeat(64)),
    ];
    gate::build(&Build {
        inventory: &f.inv,
        inventory_path: "registries/archive/week0_inventory.toml",
        rows: &f.rows,
        manifest_path: "archive/week0_manifest.jsonl",
        run: &f.run,
        run_receipt: (RECEIPT, &sha),
        links: &links,
        reenumeration: "{\"frozen_at\":\"2026-11-30T00:00:00Z\",\"digest\":\"sha256:x\",\"rows_total\":4}\n",
        commit: "0123456789abcdef0123456789abcdef01234567",
        date,
        measured_by: "FoggySpring",
        reviewer: "fixture reviewer",
    })
    .unwrap()
}

fn check(f: &Fx, rel: &str, text: &str) -> gate::CheckReport {
    let r = gate::check(rel, text, &f.inv, &f.rows, &f.run, &f.dir);
    eprintln!("check {rel}: {}", serde_json::to_string(&r).unwrap());
    r
}

/// The record with its front matter edited by `edit`.
fn edited(text: &str, edit: impl FnOnce(&mut Table)) -> String {
    let mut t = gate::front_matter(text).unwrap();
    edit(&mut t);
    let body = text.splitn(3, "+++\n").nth(2).unwrap();
    format!("+++\n{}+++\n{body}", toml::to_string(&t).unwrap())
}

/// Test 1: every field of BD-0005's committed template is present with the
/// template's TOML type. Planted: a record without `reviewer`, and one
/// whose `denominator` is a string, are each named.
#[test]
fn record_has_required_fields() {
    let template = gate::front_matter(
        &fs::read_to_string(repo().join("docs/delivery/_template/gate-record.md")).unwrap(),
    )
    .unwrap();
    for k in [
        "gate",
        "spec",
        "check",
        "kind",
        "commit",
        "inputs",
        "measured_by",
        "date",
        "verdict",
        "filer",
        "reviewer",
        "owner_row",
        "evidence_links",
        "scope",
        "execution",
        "evidence",
        "denominator",
        "measured",
    ] {
        assert!(template.contains_key(k), "the template lists {k}");
    }
    let f = fx("fields", true);
    let text = record(&f, DATE);
    let t = gate::front_matter(&text).unwrap();
    assert_eq!(gate::template_problems(&t, &template), Vec::<String>::new());
    assert_eq!(t["gate"].as_str(), Some(gate::GATE));
    assert_eq!(t["check"].as_str(), Some(gate::KEY));
    assert_eq!(t["filer"].as_str(), Some(gate::FILER));
    assert_eq!(t["owner_row"].as_str(), Some(gate::OWNER_ROW));
    assert_eq!(t["kind"].as_str(), Some("Integrity"));
    assert_eq!(t["spec"].as_str(), Some(gate::spec_digest().as_str()));
    assert_eq!(t["denominator"]["count"].as_integer(), Some(4));
    assert_eq!(t["execution"]["runner"].as_str(), Some("week0-minimal"));

    let mut no_reviewer = t.clone();
    no_reviewer.remove("reviewer");
    assert_eq!(
        gate::template_problems(&no_reviewer, &template),
        ["missing field reviewer"]
    );
    let mut bad = t;
    bad.insert("denominator".into(), Toml::String("4 targets".into()));
    let p = gate::template_problems(&bad, &template);
    assert!(
        p.len() == 1 && p[0].starts_with("denominator is a string"),
        "{p:?}"
    );
}

/// Test 2: the record's counts by class equal the run summary's. Planted:
/// a summary that counts one more captured EP 724 workbook.
#[test]
fn counts_match_evidence() {
    let mut f = fx("counts", true);
    let text = record(&f, DATE);
    let r = check(&f, &gate::record_path(DATE), &text);
    assert!(r.ok(), "{:?}", r.problems);
    assert!(r.count_mismatches.is_empty());

    f.run = run_of(
        json!({"Ep724Workbook": {"Captured": 2, "Lost": 1}, "Ep787ServiceMetrics": {"Captured": 1},
               "SameWeekLowerUrgency": {"CapturedUnpinned": 1}}),
        0,
    );
    let r = check(&f, &gate::record_path(DATE), &text);
    assert_eq!(
        r.count_mismatches,
        ["Ep724Workbook/Captured: record 1 vs run summary 2"]
    );
    assert!(!r.ok());
}

/// Test 3: every `Lost` row is listed with its four fields. Planted: the
/// listing dropped, and one field changed.
#[test]
fn every_lost_listed() {
    let f = fx("lost", true);
    let text = record(&f, DATE);
    let t = gate::front_matter(&text).unwrap();
    let lost = t["lost"].as_array().unwrap();
    assert_eq!(lost.len(), 1);
    for k in gate::LOST_FIELDS {
        assert!(!lost[0][k].as_str().unwrap().is_empty(), "{k} listed");
    }
    assert_eq!(
        lost[0]["last_attempt"].as_str(),
        Some("2026-12-01T07:18:35.641Z")
    );
    assert!(text.contains("## Lost files (1)"));
    assert!(
        check(&f, &gate::record_path(DATE), &text)
            .lost_unlisted
            .is_empty()
    );

    let dropped = edited(&text, |t| {
        t.insert("lost".into(), Toml::Array(vec![]));
    });
    let r = check(&f, &gate::record_path(DATE), &dropped);
    assert_eq!(r.lost_unlisted, ["w2"]);
    assert!(!r.ok());
    let changed = edited(&text, |t| {
        t["lost"].as_array_mut().unwrap()[0]
            .as_table_mut()
            .unwrap()
            .insert(
                "last_attempt".into(),
                Toml::String("2026-11-30T00:00:00Z".into()),
            );
    });
    assert_eq!(
        check(&f, &gate::record_path(DATE), &changed).lost_unlisted,
        ["w2"]
    );
}

/// Test 4: the date is on or before 2026-12-31. Planted: 2027-01-01.
#[test]
fn filed_by_deadline() {
    let f = fx("deadline", true);
    assert!(check(&f, &gate::record_path(DATE), &record(&f, DATE)).date_ok);
    let late = "2027-01-01";
    let r = check(&f, &gate::record_path(late), &record(&f, late));
    assert!(r.path_ok, "the path matches its own date");
    assert!(!r.date_ok);
    assert!(!r.ok());
}

/// Test 5: the record sits at its CV-1 path. Planted: a `-v2` file name and
/// a date that disagrees with the file name.
#[test]
fn record_path_cv1() {
    assert_eq!(
        gate::record_path(DATE),
        "docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/2026-12-31-archive.md"
    );
    let f = fx("path", true);
    let text = record(&f, DATE);
    assert!(check(&f, &gate::record_path(DATE), &text).path_ok);
    let r = check(
        &f,
        "docs/delivery/gates/GATE-SRC-EP724-ARCHIVE/2026-12-31-archive-v2.md",
        &text,
    );
    assert!(!r.path_ok && !r.ok());
    assert!(!check(&f, &gate::record_path("2026-12-30"), &text).path_ok);
}

/// Test 6: the verdict is Pass or Fail, or NotRun with a cause and its
/// event file. Planted: "Pending"; NotRun without the event; NotRun with an
/// empty cause.
#[test]
fn verdict_vocabulary() {
    let f = fx("verdict", true);
    let text = record(&f, DATE);
    let rel = gate::record_path(DATE);
    let r = check(&f, &rel, &text);
    assert!(r.verdict_ok && r.verdict == "Fail", "{r:?}");

    let pending = edited(&text, |t| {
        t.insert("verdict".into(), Toml::String("Pending".into()));
    });
    let r = check(&f, &rel, &pending);
    assert!(!r.verdict_ok && !r.ok());

    let notrun = |cause: &str| {
        edited(&text, |t| {
            let mut c = Table::new();
            c.insert("cause".into(), Toml::String(cause.into()));
            let mut v = Table::new();
            v.insert("NotRun".into(), Toml::Table(c));
            t.insert("verdict".into(), Toml::Table(v));
        })
    };
    let r = check(&f, &rel, &notrun("BD-0010's run could not complete"));
    assert!(!r.verdict_ok, "no event file yet");
    let event = f.dir.join(gate::notrun_event_path(DATE));
    fs::create_dir_all(event.parent().unwrap()).unwrap();
    fs::write(&event, b"event\n").unwrap();
    let r = check(&f, &rel, &notrun("BD-0010's run could not complete"));
    assert!(r.verdict_ok && r.verdict == "NotRun", "{r:?}");
    assert!(
        !check(&f, &rel, &notrun("  ")).verdict_ok,
        "a cause is required"
    );
}

/// Test 7: every evidence link resolves to a repository file or an indexed
/// receipt digest, and `[evidence]` re-hashes. Planted: a dangling path, an
/// unindexed digest, a parent-directory escape and a changed receipt.
#[test]
fn evidence_links_resolve() {
    let f = fx("links", true);
    let text = record(&f, DATE);
    let rel = gate::record_path(DATE);
    let r = check(&f, &rel, &text);
    assert!(r.unresolved_links.is_empty(), "{:?}", r.unresolved_links);

    let dangling = edited(&text, |t| {
        let links = t["evidence_links"].as_array_mut().unwrap();
        links.push(Toml::String(
            "docs/delivery/receipts/BD-0010/missing.json".into(),
        ));
        links.push(Toml::String(format!("sha256:{}", "f".repeat(64))));
        links.push(Toml::String("../outside.json".into()));
    });
    let r = check(&f, &rel, &dangling);
    assert_eq!(
        r.unresolved_links,
        [
            "docs/delivery/receipts/BD-0010/missing.json".to_string(),
            format!("sha256:{}", "f".repeat(64)),
            "../outside.json".to_string()
        ]
    );
    fs::write(
        f.dir.join(RECEIPT),
        b"{\"bead\": \"BD-0010\", \"edited\": true}\n",
    )
    .unwrap();
    let r = check(&f, &rel, &text);
    assert_eq!(r.unresolved_links.len(), 1);
    assert!(r.unresolved_links[0].starts_with("evidence docs/delivery/receipts/BD-0010/"));
}

/// The verdict is derived from the evidence: a Lost target or a failed run
/// step gives Fail; a clean run over a fully captured inventory gives Pass.
/// Planted: a record hand-edited from Fail to Pass is refused.
#[test]
fn verdict_follows_evidence() {
    let f = fx("derive-fail", true);
    let (v, why) = gate::verdict(&f.inv, &f.rows, &f.run);
    assert_eq!(v, "Fail");
    assert_eq!(
        why,
        ["1 target(s) are Lost, so not every target has a snapshot"]
    );
    let text = record(&f, DATE);
    assert!(text.contains("Verdict **Fail**"));
    let forged = edited(&text, |t| {
        t.insert("verdict".into(), Toml::String("Pass".into()));
    });
    let r = check(&f, &gate::record_path(DATE), &forged);
    assert!(r.verdict_ok && !r.verdict_matches_evidence && !r.ok());

    let mut g = fx("derive-pass", false);
    assert_eq!(gate::verdict(&g.inv, &g.rows, &g.run), ("Pass", vec![]));
    let text = record(&g, DATE);
    let r = check(&g, &gate::record_path(DATE), &text);
    assert!(r.ok() && r.verdict == "Pass", "{r:?}");
    g.run = run_of(
        json!({"Ep724Workbook": {"Captured": 1, "failed": 1}, "Ep787ServiceMetrics": {"Captured": 1},
               "SameWeekLowerUrgency": {"CapturedUnpinned": 1}}),
        1,
    );
    assert_eq!(gate::verdict(&g.inv, &g.rows, &g.run).0, "Fail");
    g.rows.pop();
    let (_, why) = gate::verdict(&g.inv, &g.rows, &g.run);
    assert!(
        why.contains(&"1 target(s) have no disposition".to_string()),
        "{why:?}"
    );
}

/// The same evidence builds the same bytes.
#[test]
fn build_is_deterministic() {
    let f = fx("det", true);
    assert_eq!(record(&f, DATE), record(&f, DATE));
}

/// E2e step 1 over the committed key file: one non-retired `[keys.archive]`
/// filed by BD-0011, kind Integrity, the owner-row criterion verbatim, and
/// the record's filer equal to it. Planted: a second live key, another
/// filer, and a record filed by someone else.
#[test]
fn key_file_declares_archive() {
    let keys = fs::read_to_string(repo().join("registries/gate_keys/GATE-SRC-EP724-ARCHIVE.toml"))
        .unwrap();
    let f = fx("keys", true);
    let text = record(&f, DATE);
    let t = gate::front_matter(&text).unwrap();
    assert_eq!(gate::key_problems(&keys, &t), Vec::<String>::new());
    let mut r = check(&f, &gate::record_path(DATE), &text);
    gate::apply_keys(&mut r, &keys, &text);
    assert!(r.key_checked && r.ok(), "{r:?}");

    let two = format!(
        "{keys}\n[keys.archive-extra]\nfiler = \"BD-0011\"\nkind = \"Integrity\"\ncriterion = \"x\"\nsince = \"2026-12-01\"\n"
    );
    assert_eq!(
        gate::key_problems(&two, &t),
        ["non-retired keys are [\"archive\", \"archive-extra\"], not [\"archive\"]"]
    );
    let other = keys.replace("filer = \"BD-0011\"", "filer = \"BD-0099\"");
    assert_eq!(
        gate::key_problems(&other, &t),
        ["[keys.archive] filer is not \"BD-0011\""]
    );
    let mut wrong = t.clone();
    wrong.insert("filer".into(), Toml::String("BD-0099".into()));
    assert_eq!(
        gate::key_problems(&keys, &wrong),
        ["the record's filer is not the key's filer BD-0011"]
    );
}

/// E2e steps 4-6: the ledger report narrowed to this gate. Planted: a
/// violation under the gate folder is named and one elsewhere is not; an
/// edited record no longer matches its index row; a uses file that does not
/// cite the record.
#[test]
fn ledger_scope_narrows_to_gate() {
    let rec = gate::record_path(DATE);
    let v2 = rec.replace("-archive.md", "-archive-v2.md");
    let report = json!({"violations": 3, "undeclared_keys": 1, "details": [
        {"rule": "ledger/undeclared-key", "path": v2, "detail": "key archive-v2 is not declared"},
        {"rule": "ledger/unindexed", "path": v2, "detail": "no _index.jsonl row"},
        {"rule": "ledger/template", "path": "docs/delivery/gates/GATE-OTHER-1/2026-12-01-x.md", "detail": "elsewhere"}]});
    let index = format!("{{\"path\":\"{rec}\",\"sha256\":\"sha256:abc\"}}\n");
    let good = format!("cites {rec} sha256:abc under archive");
    let uses = vec![
        (
            "docs/delivery/uses/M0-exit/GATE-SRC-EP724-ARCHIVE.md".to_string(),
            good,
        ),
        (
            "docs/delivery/uses/BD-0033/GATE-SRC-EP724-ARCHIVE.md".to_string(),
            "cites nothing".to_string(),
        ),
    ];
    let s = gate::ledger_scope(&report, "sha256:r", &index, (&rec, "sha256:abc"), &uses);
    eprintln!("{}", serde_json::to_string(&s).unwrap());
    assert_eq!(s.gate_violations.len(), 2);
    assert!(s.gate_violations.iter().all(|v| v.contains(&v2)));
    assert_eq!(
        (s.undeclared_keys, s.undeclared_key_first.as_str()),
        (1, v2.as_str())
    );
    assert!(s.record_indexed);
    assert_eq!(
        s.bad_uses,
        ["docs/delivery/uses/BD-0033/GATE-SRC-EP724-ARCHIVE.md"]
    );
    let edited = gate::ledger_scope(&report, "sha256:r", &index, (&rec, "sha256:changed"), &[]);
    assert!(
        !edited.record_indexed,
        "an edited record no longer matches its index row"
    );
    assert!(
        edited.uses.is_empty() && edited.bad_uses.is_empty(),
        "zero uses passes"
    );
}

/// The committed BD-0010 receipt reads as the run it summarises, and over
/// the committed inventory and manifest the counts agree with it and the
/// derived verdict is Fail for exactly the Lost targets. Planted: a receipt
/// whose artifacts name no run directory is refused.
#[test]
fn bd0010_receipt_is_the_run() {
    let root = repo();
    let receipt = fs::read_to_string(
        root.join("docs/delivery/receipts/BD-0010/2026-12-01-week0_archive_verify.json"),
    )
    .unwrap();
    let run = gate::read_run(&receipt).unwrap();
    assert_eq!(
        (
            run.script.as_str(),
            run.runner.as_str(),
            run.run_id.as_str()
        ),
        (
            "week0_archive_verify",
            "week0-minimal",
            "20261201T0752Z-real"
        )
    );
    let inv = inventory::parse(
        &fs::read_to_string(root.join("registries/archive/week0_inventory.toml")).unwrap(),
    )
    .unwrap();
    let rows =
        frr_archive::manifest::read_rows(&root.join("archive/week0_manifest.jsonl")).unwrap();
    let counts = gate::counts(&inv, &rows);
    let lost: u64 = counts.values().filter_map(|d| d.get("Lost")).sum();
    eprintln!("counts {counts:?}; lost {lost}");
    for (class, ds) in &counts {
        for (d, c) in ds {
            assert_eq!(
                run.summary["inventory_denominator"][class][d].as_u64(),
                Some(*c),
                "{class}/{d}"
            );
        }
    }
    let (v, why) = gate::verdict(&inv, &rows, &run);
    assert_eq!(v, "Fail");
    assert_eq!(
        why,
        [format!(
            "{lost} target(s) are Lost, so not every target has a snapshot"
        )]
    );

    let mut bad: Value = serde_json::from_str(&receipt).unwrap();
    bad["artifacts"] = json!([{"path": "elsewhere/log.jsonl", "sha256": "sha256:0"}]);
    assert!(gate::read_run(&bad.to_string()).is_err());
}

/// `E2E_PLANT=lost_unlisted`: the planted copy lacks exactly one Lost file,
/// which the record check names; a record listing none is refused.
#[test]
fn plant_lost_unlisted_removes_one() {
    let f = fx("plant", true);
    let text = record(&f, DATE);
    let planted = gate::plant_lost_unlisted(&text).unwrap();
    let r = check(&f, &gate::record_path(DATE), &planted);
    assert_eq!(r.lost_unlisted, ["w2"]);
    assert!(r.path_ok && r.date_ok && r.verdict_ok && r.count_mismatches.is_empty());
    let g = fx("plant-none", false);
    assert!(gate::plant_lost_unlisted(&record(&g, DATE)).is_err());
}

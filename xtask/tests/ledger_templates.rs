//! BD-0005 cases 1–10: the gate-ledger templates under
//! `docs/delivery/_template/`, checked through BD-0005.1's checker.

mod common;

use std::collections::BTreeSet;

use common::*;
use serde_json::{Value as Json, json};
use toml::Value as Toml;
use xtask::ledger::{
    self, DECISION_FIELDS, EVENT_KINDS, RECORD_FIELDS, USE_FIELDS, VERDICTS, event_problems,
    front_matter, record_problems, schema_errors, use_problems, verdict_error,
};

const T: &str = "docs/delivery/_template";
const ARCHIVE: &str = "GATE-SRC-EP724-ARCHIVE";
const ARCHIVE_DIR: &str = "docs/delivery/gates/GATE-SRC-EP724-ARCHIVE";

fn template(name: &str) -> toml::Table {
    front_matter(&read(&format!("{T}/{name}"))).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn toml(s: &str) -> Toml {
    format!("v = {s}").parse::<toml::Table>().unwrap()["v"].clone()
}

#[test]
fn template_has_required_fields() {
    let t = template("gate-record.md");
    // Plan acceptance: gate ID, evidence links, verdict, date and reviewer.
    for f in ["gate", "evidence_links", "verdict", "date", "reviewer"] {
        assert!(t.contains_key(f), "plan field {f}");
    }
    for f in RECORD_FIELDS.iter().chain(&["supersedes"]) {
        assert!(t.contains_key(*f), "field {f}");
    }
    for f in ["scope", "execution", "evidence", "denominator"] {
        assert!(t[f].is_table(), "{f} is a table");
    }
    assert!(t["measured"].as_array().is_some_and(|m| !m.is_empty()));
}

#[test]
fn worked_example_parses() {
    let t = template("worked-example.md");
    assert_eq!(t.get("example").and_then(Toml::as_bool), Some(true));
    assert_eq!(record_problems(&t, true), Vec::<String>::new());
    // Every field filled.
    for f in RECORD_FIELDS {
        match &t[f] {
            Toml::String(s) => assert!(!s.trim().is_empty(), "{f} empty"),
            Toml::Array(a) => assert!(!a.is_empty(), "{f} empty"),
            Toml::Table(m) => assert!(!m.is_empty(), "{f} empty"),
            _ => {}
        }
    }
    assert!(
        t["host"].is_table(),
        "the worked example fills the optional [host] too"
    );
    // Outside _template/ the example marker is itself a violation.
    assert!(
        record_problems(&t, false)
            .iter()
            .any(|p| p.contains("example = true outside"))
    );
}

#[test]
fn verdict_vocabulary_exact() {
    // The template's documented vocabulary, read from its verdict comment.
    let text = read(&format!("{T}/gate-record.md"));
    let start = text.find("verdict = \"Pass\"").unwrap();
    let doc: String = text[start..]
        .lines()
        .take(2)
        .map(|l| l.split_once('#').map_or("", |(_, c)| c))
        .collect::<Vec<_>>()
        .join(" ");
    let (listed, never) = doc.split_once(';').unwrap();
    let names: BTreeSet<String> = listed
        .split('|')
        .map(str::trim)
        .map(|p| {
            p.trim_start_matches(['"', '{', ' '])
                .split(|c: char| !c.is_ascii_alphabetic())
                .next()
                .unwrap()
                .to_string()
        })
        .collect();
    let want: BTreeSet<String> = VERDICTS.iter().map(|s| s.to_string()).collect();
    assert_eq!(names, want);
    assert!(never.contains("never \"Pending\""));
    // The checker admits exactly the six variants with their fields.
    for ok in [
        "\"Pass\"",
        "\"Fail\"",
        "{ KillFired = { fallback = \"FB-1\" } }",
        "{ FallbackExercised = { fallback = \"FB-1\" } }",
        "{ NotRun = { cause = \"c\" } }",
        "{ NotApplicable = { trigger_basis = \"t\" } }",
    ] {
        assert_eq!(verdict_error(Some(&toml(ok))), None, "{ok}");
    }
    for bad in [
        "\"Pending\"",
        "{ Pending = {} }",
        "\"KillFired\"",
        "\"pass\"",
        "{ Pass = {}, Fail = {} }",
        "1",
    ] {
        assert!(verdict_error(Some(&toml(bad))).is_some(), "{bad}");
    }
    let d = fixture("pending");
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            "\"Pending\"",
            LINK,
        ),
    );
    let r = run(&d);
    assert_eq!(rules(&r), vec![("ledger/template", p)]);
}

#[test]
fn record_without_evidence_rejected() {
    let d = fixture("noevidence");
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    file(
        &d,
        &p,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            "\"Pass\"",
            "[]",
        ),
    );
    let r = run(&d);
    assert_eq!(rules(&r), vec![("ledger/template", p)]);
    assert!(r.violations[0].detail.contains("evidence_links"));
}

#[test]
fn notrun_requires_cause() {
    let d = fixture("notrun");
    let a = format!("{ARCHIVE_DIR}/2026-12-30-archive.md");
    let b = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    let bad_a = format!("{ARCHIVE_DIR}/2027-01-01-archive.md");
    let bad_b = format!("{ARCHIVE_DIR}/2027-01-02-archive.md");
    file(
        &d,
        &b,
        &record(
            ARCHIVE,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            "{ NotApplicable = { trigger_basis = \"no trigger in M0\" } }",
            LINK,
        ),
    );
    file(
        &d,
        &bad_a,
        &record(
            ARCHIVE,
            "archive",
            "2027-01-01",
            Some("BD-0011"),
            "{ NotRun = { cause = \"\" } }",
            LINK,
        ),
    );
    file(
        &d,
        &bad_b,
        &record(
            ARCHIVE,
            "archive",
            "2027-01-02",
            Some("BD-0011"),
            "{ NotApplicable = {} }",
            LINK,
        ),
    );
    let r = run(&d);
    assert_eq!(
        rules(&r),
        vec![("ledger/template", bad_a), ("ledger/template", bad_b)]
    );
    assert!(!r.violations.iter().any(|v| v.path == a || v.path == b));
}

#[test]
fn rescope_requires_adr() {
    let p = format!("{ARCHIVE_DIR}/2026-12-31-archive.md");
    let gate = "GATE-SRC-EP724-ARCHIVE v2";
    let d = fixture("rescope-bad");
    file(
        &d,
        &p,
        &record(
            gate,
            "archive",
            "2026-12-31",
            Some("BD-0011"),
            "\"Pass\"",
            LINK,
        ),
    );
    let r = run(&d);
    assert_eq!(rules(&r), vec![("ledger/template", p.clone())]);
    assert!(r.violations[0].detail.contains("cites no ADR"));
    for adr in [
        "docs/adr/ADR-TBA-archive-rescope.md",
        "docs/adr/ADR-07-archive-rescope.md",
    ] {
        let d = fixture("rescope-ok");
        put(&d, adr, "# ADR\n");
        let links = format!(
            "[\"{adr}\", \"docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json\"]"
        );
        file(
            &d,
            &p,
            &record(
                gate,
                "archive",
                "2026-12-31",
                Some("BD-0011"),
                "\"Pass\"",
                &links,
            ),
        );
        let r = run(&d);
        assert!(r.violations.is_empty(), "{adr}: {:#}", r.to_json());
    }
}

#[test]
fn use_template_fields() {
    let t = template("gate-use.md");
    for f in USE_FIELDS {
        assert!(t.contains_key(f), "use field {f}");
    }
    assert!(t["scope_selector"].is_table());
    assert_eq!(t["rule"].as_str(), Some("all-of"));
    assert!(read(&format!("{T}/gate-use.md")).contains("\"all-of\" | \"any-of\""));
    let d = t["decision"].as_array().unwrap()[0].as_table().unwrap();
    for f in DECISION_FIELDS {
        assert!(d.contains_key(f), "decision field {f}");
    }
    assert_eq!(use_problems(&t), Vec::<String>::new());
    let mut bad = t.clone();
    bad.insert("rule".into(), Toml::String("most-of".into()));
    bad.remove("fallback_witness");
    assert_eq!(use_problems(&bad).len(), 2, "{:?}", use_problems(&bad));
}

#[test]
fn event_and_kill_templates() {
    let text = read(&format!("{T}/gate-event.md"));
    let t = template("gate-event.md");
    assert_eq!(event_problems(&t), Vec::<String>::new());
    let fields: [(&str, &[&str]); 5] = [
        ("MissedDate", &["due", "reason"]),
        ("KillFired", &["fallback", "consequence"]),
        ("ReScope", &["adr", "new_gate", "old_result"]),
        ("Revival", &["idea", "condition"]),
        ("Disposition", &["disposition"]),
    ];
    assert_eq!(fields.map(|(k, _)| k), EVENT_KINDS);
    for (kind, need) in fields {
        assert!(text.contains(&format!("# {kind} (")), "{kind} block");
        for f in need {
            assert!(text.contains(&format!("{f} = ")), "{kind}.{f}");
        }
        // Each kind's block, uncommented, makes a valid event.
        let mut ev = t.clone();
        ev.insert("event".into(), Toml::String(kind.into()));
        for f in ["due", "reason"] {
            ev.remove(f);
        }
        for f in need {
            let v = match *f {
                "adr" => toml("\"docs/adr/ADR-TBA-archive-rescope.md\""),
                "disposition" => toml("{ NotRun = { cause = \"c\" } }"),
                _ => toml("\"x\""),
            };
            ev.insert(f.to_string(), v);
        }
        assert_eq!(event_problems(&ev), Vec::<String>::new(), "{kind}");
        ev.remove(need[0]);
        assert!(
            !event_problems(&ev).is_empty(),
            "{kind} without {}",
            need[0]
        );
    }
    let k = template("kill-judgment.md");
    assert_eq!(k["check"].as_str(), Some("m0-exit-kill-judgment"));
    assert!(read(&format!("{T}/kill-judgment.md")).contains("always m<n>-exit-kill-judgment"));
    assert_eq!(k["kind"].as_str(), Some("Integrity"));
    assert!(k["filer"].as_str().is_some_and(ledger::bead_key));
    let problems: Vec<String> = record_problems(&k, true)
        .into_iter()
        .filter(|p| p != "date must be YYYY-MM-DD")
        .collect();
    assert_eq!(problems, Vec::<String>::new());
    let mut verdicts = Vec::new();
    for v in [
        "\"Pass\"",
        "{ KillFired = { fallback = \"FB-1\" } }",
        "{ NotApplicable = { trigger_basis = \"t\" } }",
        "\"Fail\"",
        "{ NotRun = { cause = \"c\" } }",
    ] {
        let mut kk = k.clone();
        kk.insert("verdict".into(), toml(v));
        kk.insert("date".into(), Toml::String("2027-03-01".into()));
        verdicts.push(record_problems(&kk, true).is_empty());
    }
    assert_eq!(verdicts, [true, true, true, false, false]);
}

fn schema() -> Json {
    serde_json::from_str(&read(&format!("{T}/receipt.schema.json"))).unwrap()
}

fn receipt(kind: &str) -> Json {
    let mut r = json!({
        "bead": "BD-0010", "kind": kind, "date": "2026-12-30", "commit": "889398b",
        "lane": "aarch64-apple-darwin", "runner": null, "run_dir_digest": null, "summary": null,
        "tests": [], "artifacts": []
    });
    match kind {
        "unit_tests" => r["tests"] = json!([{"name": "all_good", "verdict": "pass"}]),
        "e2e" => {
            r["runner"] = json!("week0-minimal");
            r["run_dir_digest"] = json!(format!("sha256:{}", "7".repeat(64)));
            r["summary"] = json!({"denominator": 9, "passed": 9});
        }
        "digest" => {
            r["artifacts"] = json!([{"path": "archive/week0_manifest.jsonl", "sha256": format!("sha256:{}", "8".repeat(64))}])
        }
        _ => {
            r["fd_id"] = json!("FD-0001");
            r["status"] = json!(if kind == "filing" {
                "submitted"
            } else {
                "answered"
            });
        }
    }
    r
}

#[test]
fn receipt_schema_valid() {
    let s = schema();
    for kind in ["unit_tests", "e2e", "digest", "filing", "response"] {
        assert_eq!(
            schema_errors(&s, &receipt(kind)),
            Vec::<String>::new(),
            "{kind}"
        );
    }
    for f in [
        "xtask/fixtures/ledger/clean/docs/delivery/receipts/BD-0005/2026-11-30-unit_tests.json",
        "xtask/fixtures/ledger/clean/docs/delivery/receipts/BD-0010/2026-12-30-week0_archive_verify.json",
    ] {
        let v: Json = serde_json::from_str(&read(f)).unwrap();
        assert_eq!(schema_errors(&s, &v), Vec::<String>::new(), "{f}");
    }
    let bad = |kind: &str, edit: &dyn Fn(&mut Json)| {
        let mut r = receipt(kind);
        edit(&mut r);
        let e = schema_errors(&s, &r);
        assert!(!e.is_empty(), "{kind}: {r}");
        e
    };
    assert!(
        bad("unit_tests", &|r| {
            r.as_object_mut().unwrap().remove("bead");
        })
        .contains(&"$: missing bead".to_string())
    );
    bad("unit_tests", &|r| r["tests"] = json!([]));
    bad("unit_tests", &|r| r["bead"] = json!("bd-10"));
    bad("unit_tests", &|r| r["kind"] = json!("vibes"));
    bad("unit_tests", &|r| r["commit"] = json!("HEAD"));
    bad("unit_tests", &|r| {
        r["tests"] = json!([{"name": "x", "verdict": "green"}])
    });
    bad("e2e", &|r| r["runner"] = json!(null));
    bad("e2e", &|r| r["run_dir_digest"] = json!("abc"));
    bad("digest", &|r| r["artifacts"] = json!([]));
    bad("filing", &|r| {
        r.as_object_mut().unwrap().remove("fd_id");
    });
    bad("response", &|r| {
        r.as_object_mut().unwrap().remove("status");
    });
    // A parent key for a child-owned script (CV-11) is rejected by the ledger.
    let d = fixture("cv11-template");
    let p = "docs/delivery/receipts/BD-0007/2026-11-30-week0_snapshot_tool.json";
    let mut r = receipt("e2e");
    r["bead"] = json!("BD-0007.2");
    file(&d, p, &format!("{r:#}\n"));
    let rep = run(&d);
    assert_eq!(rules(&rep), vec![("ledger/schema", p.to_string())]);
}

#[test]
fn template_dir_ignored() {
    let d = fixture("tmpl-ignored");
    put(
        &d,
        "docs/delivery/_template/zz-broken-record.md",
        "+++\ngate = \"gate-lower\"\nverdict = \"Pending\"\n+++\n",
    );
    put(&d, "docs/delivery/_template/zz-broken.json", "{ not json");
    let r = run(&d);
    assert!(r.violations.is_empty(), "{:#}", r.to_json());
    assert_eq!((r.files, r.records, r.receipts), (6, 2, 2));
}

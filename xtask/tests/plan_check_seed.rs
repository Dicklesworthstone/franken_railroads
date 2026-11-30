//! BD-0003.10 cases 1–13: rule 21's seed import and round trip, and the
//! §45.1 close rules, through `cargo xtask plan-check`.
//!
//! Every `br` database here is a scratch one under the system temporary
//! directory, never under the repository (`br` finds a tracker by walking up
//! from its working directory). The seed import writes only to trackers it
//! initialised itself, and the project's `.beads/` is checked byte for byte
//! around the imports (case 13). The cases need `br` 0.7.6 installed;
//! `FRR_PLAN_CHECK_NO_BR=1` skips them explicitly, and nothing skips
//! silently.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const R21: &str = "plan-check/rule-21";
const CLOSE: &str = "plan-check/close-rule";
/// Filed evidence the close-rule fixtures cite (BD-0003.8's receipt, the
/// toolchain ADR) and a receipt path that was never filed.
const RECEIPT: &str = "docs/delivery/receipts/BD-0003.8/2026-11-30-unit_tests.json";
const ADR: &str = "docs/adr/ADR-TBA-toolchain-and-build-discipline.md";
const NEVER_FILED: &str = "docs/delivery/receipts/BD-0003.10/2026-11-30-never_filed.json";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn xtask(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask");
    eprintln!(
        "plan-check {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let lines = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    (o.status.code(), lines)
}

/// The failing lines of a run (all but the summary), as "subject: detail",
/// each checked to carry `rule`.
fn viol(lines: &[Value], rule: &str) -> Vec<String> {
    let v = &lines[..lines.len() - 1];
    for x in v {
        assert_eq!(x["rule"], rule, "{x}");
    }
    v.iter()
        .map(|x| {
            format!(
                "{}: {}",
                x["subject"].as_str().unwrap(),
                x["detail"].as_str().unwrap()
            )
        })
        .collect()
}

/// `br` is required unless the run opts out explicitly.
fn have_br() -> bool {
    if std::env::var_os("FRR_PLAN_CHECK_NO_BR").is_some() {
        eprintln!("SKIPPED: FRR_PLAN_CHECK_NO_BR is set, so the br fixture did not run");
        return false;
    }
    let o = Command::new("br")
        .arg("--version")
        .output()
        .expect("br is not installed (FRR_PLAN_CHECK_NO_BR=1 skips the br fixture explicitly)");
    assert!(o.status.success());
    eprintln!("{}", String::from_utf8_lossy(&o.stdout).trim());
    true
}

/// A fresh directory outside the repository.
fn scratch(name: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let d = std::env::temp_dir().join(format!(
        "frr-plan-check-{name}-{}-{t}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&d).unwrap();
    let d = d.canonicalize().unwrap();
    assert!(
        !d.starts_with(root()),
        "scratch {d:?} is inside the repository"
    );
    d
}

/// The project tracker's files, byte for byte.
fn live_tracker() -> Vec<(String, Vec<u8>)> {
    let d = root().join(".beads");
    ["issues.jsonl", "beads.db", "beads.db-wal"]
        .iter()
        .map(|f| (f.to_string(), std::fs::read(d.join(f)).unwrap_or_default()))
        .collect()
}

/// A scratch tracker driven directly.
struct Br(PathBuf);

impl Br {
    /// A fresh tracker without the seed marker (`--br-import` refuses it).
    fn init(name: &str) -> Br {
        let b = Br(scratch(name));
        b.ok(&["init", "--prefix", "t"]);
        let w = b.ok(&["where"]);
        let at = Path::new(w.lines().next().unwrap().trim())
            .canonicalize()
            .unwrap();
        assert_eq!(at, b.0.join(".beads"), "{w}");
        b
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut c = Command::new("br");
        c.args(args)
            .args(["--actor", "fixture", "--no-auto-flush", "--no-auto-import"])
            .args(["--lock-timeout", "30000"])
            .current_dir(&self.0);
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("BEADS") {
                c.env_remove(k);
            }
        }
        let o = c.output().unwrap();
        eprintln!(
            "br {args:?} -> {} {}",
            o.status,
            String::from_utf8_lossy(&o.stdout).trim()
        );
        o
    }

    fn ok(&self, args: &[&str]) -> String {
        let o = self.run(args);
        assert!(
            o.status.success(),
            "br {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8(o.stdout).unwrap().trim().to_string()
    }

    fn create(&self, title: &str, extra: &[&str]) -> String {
        let t = format!("--title={title}");
        let mut a = vec!["create", t.as_str(), "--type", "task", "--silent"];
        a.extend_from_slice(extra);
        self.ok(&a)
    }

    fn close(&self, id: &str, reason: &str, extra: &[&str]) -> Output {
        let r = format!("--reason={reason}");
        let mut a = vec!["close", id, r.as_str()];
        a.extend_from_slice(extra);
        self.run(&a)
    }

    fn export(&self) -> PathBuf {
        self.ok(&["sync", "--flush-only"]);
        self.0.join(".beads/issues.jsonl")
    }
}

fn issues(p: &Path) -> Vec<Value> {
    std::fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn write_issues(p: &Path, v: &[Value]) {
    std::fs::write(p, v.iter().map(|x| format!("{x}\n")).collect::<String>()).unwrap();
}

fn blocks(t: &Value) -> Vec<String> {
    t["dependencies"]
        .as_array()
        .map(|d| {
            d.iter()
                .filter(|x| x["type"] == "blocks")
                .map(|x| x["depends_on_id"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn add_block(t: &mut Value, on: &str) {
    if t["dependencies"].is_null() {
        t["dependencies"] = json!([]);
    }
    let id = t["id"].clone();
    t["dependencies"]
        .as_array_mut()
        .unwrap()
        .push(json!({"issue_id": id, "depends_on_id": on, "type": "blocks"}));
}

fn by_ref<'a>(iss: &'a [Value], r: &str) -> &'a Value {
    iss.iter()
        .find(|t| t["external_ref"] == r)
        .unwrap_or_else(|| panic!("{r} not exported"))
}

/// A selftest plant (the in-memory export, planted) fails exactly rule 21.
fn plant21(name: &str, needle: &str) {
    let (code, lines) = xtask(&["--selftest", name]);
    let p = &lines[0];
    eprintln!("{p}");
    assert_eq!(
        (p["failed"].clone(), p["pass"].clone()),
        (json!([R21]), json!(true)),
        "{p}"
    );
    assert!(
        p["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains(needle)),
        "{needle:?} not in {p}"
    );
    assert_eq!(code, Some(0));
}

struct Seeded {
    ws: PathBuf,
    export: PathBuf,
    summary: Value,
}

/// One fresh import of the full seed, shared by cases 1, 3, 4 and 5 (each
/// plants into its own copy of the export).
fn full() -> &'static Seeded {
    static FULL: OnceLock<Seeded> = OnceLock::new();
    FULL.get_or_init(|| {
        let before = live_tracker();
        let ws = scratch("full");
        let (code, lines) = xtask(&["--br-import", s(&ws)]);
        assert_eq!(code, Some(0), "{lines:?}");
        assert!(
            live_tracker() == before,
            "the project tracker changed during the seed import"
        );
        let summary = lines.last().unwrap().clone();
        let export = PathBuf::from(summary["export"].as_str().unwrap());
        Seeded {
            ws,
            export,
            summary,
        }
    })
}

/// Round-trips a planted copy of the full export.
fn planted(name: &str, edit: impl FnOnce(&mut Vec<Value>)) -> (Option<i32>, Vec<Value>) {
    let mut iss = issues(&full().export);
    edit(&mut iss);
    let p = scratch(name).join("issues.jsonl");
    write_issues(&p, &iss);
    xtask(&["--round-trip", s(&p)])
}

fn assert_fields(v: &Value, want: &[(&str, Value)]) {
    for (k, x) in want {
        assert_eq!(&v[*k], x, "{k}: {v}");
    }
}

/// Case 1: a fresh scratch database holds the plan's graph: 404 references
/// and 938 edges round-trip (r7's known answer), with the §45.1 type map,
/// labels and the generated IDs kept in the seed receipt.
#[test]
fn rule21_fresh_seed_round_trip() {
    if !have_br() {
        return;
    }
    let f = full();
    assert_fields(
        &f.summary,
        &[
            ("br", json!("br 0.7.6")),
            ("records", json!(404)),
            ("created", json!(404)),
            ("resumed", json!(0)),
            ("edges_added", json!(938)),
            ("edges_present", json!(0)),
            ("review", json!([])),
        ],
    );
    let (code, lines) = xtask(&["--round-trip", s(&f.export)]);
    assert_eq!(code, Some(0), "{lines:#?}");
    assert_fields(
        lines.last().unwrap(),
        &[
            ("references", json!(404)),
            ("seed_edges", json!(938)),
            ("edges", json!(938)),
            ("advisory_realized", json!(0)),
            ("children", json!(0)),
            ("unmapped_edges", json!(0)),
            ("violations", json!(0)),
        ],
    );
    let rec: Value =
        serde_json::from_str(&std::fs::read_to_string(f.ws.join("seed-receipt.json")).unwrap())
            .unwrap();
    let map = rec["map"].as_object().unwrap();
    assert_eq!(map.len(), 404);
    assert!(
        map.values().all(|v| v.as_str().unwrap().starts_with("sd-")),
        "{map:?}"
    );
    let iss = issues(&f.export);
    assert_eq!(iss.len(), 404);
    let doc = by_ref(&iss, "frr:BD-0005");
    assert_eq!(doc["issue_type"], "docs", "{doc}");
    let task = by_ref(&iss, "frr:BD-0001");
    assert_eq!(task["issue_type"], "task");
    let outline = by_ref(&iss, "frr:BD-0263");
    assert_eq!(outline["issue_type"], "epic");
    for (t, l) in [
        (doc, "kind:doc"),
        (doc, "seed:full"),
        (doc, "wp:WP-01"),
        (outline, "seed:outline"),
        (outline, "kind:gate"),
    ] {
        assert!(
            t["labels"].as_array().unwrap().contains(&json!(l)),
            "{l} not on {t}"
        );
    }
    // br's 500-character title limit: BD-0092's 634-character title is cut
    // and carried whole in the description.
    let long = by_ref(&iss, "frr:BD-0092");
    let title = long["title"].as_str().unwrap();
    assert_eq!(title.chars().count(), 500);
    assert!(title.ends_with('…'));
    let desc = long["description"].as_str().unwrap();
    assert!(desc.contains(&format!(
        "Full §45 title: {}",
        &title[..title.len() - '…'.len_utf8()]
    )));
    // the in-memory rule 21 on the committed plan agrees
    let (code, lines) = xtask(&[]);
    assert_eq!(code, Some(0));
    assert_eq!(
        lines[0]["facts"]["seed"],
        json!({"seed_records": 404, "references": 404, "seed_edges": 938, "edges": 938,
               "advisory_realized": 0, "advisory_excluded": ["WP-36 -> WP-37"], "children": 0,
               "child_edges": 0, "unmapped_edges": 0, "titles_shortened": ["frr:BD-0092"]})
    );
}

/// Case 2: an import killed during creation, then after the last creation
/// and before the first edge, resumes from the existing identities, adds
/// only the missing edges and creates no duplicate; a further run is a
/// no-op.
#[test]
fn rule21_interrupt_and_retry() {
    if !have_br() {
        return;
    }
    let before = live_tracker();
    let ws = scratch("retry");
    let br = Br(ws.clone());
    let (code, _) = xtask(&["--br-import", s(&ws), "--interrupt-at", "create:150"]);
    assert_eq!(code, Some(137));
    let iss = issues(&br.export());
    assert_eq!(iss.len(), 150);
    let (code, _) = xtask(&["--br-import", s(&ws), "--interrupt-at", "edges"]);
    assert_eq!(code, Some(137));
    let export = br.export();
    let iss = issues(&export);
    let refs: BTreeSet<&str> = iss
        .iter()
        .map(|t| t["external_ref"].as_str().unwrap())
        .collect();
    assert_eq!((iss.len(), refs.len()), (404, 404));
    assert!(iss.iter().all(|t| blocks(t).is_empty()));
    let (code, lines) = xtask(&["--round-trip", s(&export)]);
    assert_eq!(code, Some(3));
    assert_fields(
        lines.last().unwrap(),
        &[("edges", json!(0)), ("violations", json!(938))],
    );
    let (code, lines) = xtask(&["--br-import", s(&ws)]);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_fields(
        lines.last().unwrap(),
        &[
            ("created", json!(0)),
            ("resumed", json!(404)),
            ("edges_added", json!(938)),
            ("edges_present", json!(0)),
        ],
    );
    let (code, lines) = xtask(&["--round-trip", s(&export)]);
    assert_eq!(code, Some(0), "{lines:#?}");
    assert_fields(
        lines.last().unwrap(),
        &[("references", json!(404)), ("edges", json!(938))],
    );
    let (code, lines) = xtask(&["--br-import", s(&ws)]);
    assert_eq!(code, Some(0));
    assert_fields(
        lines.last().unwrap(),
        &[
            ("created", json!(0)),
            ("edges_added", json!(0)),
            ("edges_present", json!(938)),
        ],
    );
    assert!(live_tracker() == before, "the project tracker changed");
    // without the retry, the interrupted import fails rule 21
    plant21("rule21_interrupted_import", "is missing from the export");
}

/// Case 3.
#[test]
fn rule21_reversed_blocker() {
    if !have_br() {
        return;
    }
    let (code, lines) = planted("reversed", |iss| {
        // the lowest plan reference with a blocker, and its lowest blocker (br's IDs are random)
        let ext = |t: &Value| t["external_ref"].as_str().unwrap().to_string();
        let i = (0..iss.len())
            .filter(|&i| !blocks(&iss[i]).is_empty())
            .min_by_key(|&i| ext(&iss[i]))
            .unwrap();
        let ref_of = |id: &str| ext(iss.iter().find(|t| t["id"] == id).unwrap());
        let p = blocks(&iss[i])
            .into_iter()
            .min_by_key(|b| ref_of(b))
            .unwrap();
        let c = iss[i]["id"].as_str().unwrap().to_string();
        iss[i]["dependencies"]
            .as_array_mut()
            .unwrap()
            .retain(|d| d["depends_on_id"] != p.as_str());
        let j = iss.iter().position(|t| t["id"] == p.as_str()).unwrap();
        add_block(&mut iss[j], &c);
    });
    assert_eq!(code, Some(3));
    let v = viol(&lines, R21);
    assert_eq!(v.len(), 1, "{v:#?}");
    assert!(
        v[0].contains(": reversed blocker: the export has frr:BD-"),
        "{v:?}"
    );
    // a reversal that closes a cycle (BD-0281 <- BD-0111 has a second path) still fails once
    let (code, lines) = planted("reversed-cycle", |iss| {
        let id = |r: &str| by_ref(iss, r)["id"].as_str().unwrap().to_string();
        let (c, p) = (id("frr:BD-0281"), id("frr:BD-0111"));
        let i = iss.iter().position(|t| t["id"] == c.as_str()).unwrap();
        assert!(blocks(&iss[i]).contains(&p));
        iss[i]["dependencies"]
            .as_array_mut()
            .unwrap()
            .retain(|d| d["depends_on_id"] != p.as_str());
        let j = iss.iter().position(|t| t["id"] == p.as_str()).unwrap();
        add_block(&mut iss[j], &c);
    });
    assert_eq!(code, Some(3));
    assert_eq!(
        viol(&lines, R21),
        vec![
            "frr:BD-0111: reversed blocker: the export has frr:BD-0111 blocked by frr:BD-0281; the seed has \
             frr:BD-0281 blocked by frr:BD-0111"
        ]
    );
    plant21("rule21_reversed_blocker", "reversed blocker");
}

/// Case 4: `br` itself refuses a second issue with one external reference
/// (case 7); an export that holds one anyway fails rule 21.
#[test]
fn rule21_duplicate_external_ref() {
    if !have_br() {
        return;
    }
    let (code, lines) = planted("duplicate", |iss| {
        let mut d = iss[0].clone();
        d["id"] = json!("sd-planted");
        d["dependencies"] = Value::Null;
        iss.push(d);
    });
    assert_eq!(code, Some(3));
    let v = viol(&lines, R21);
    assert_eq!(v.len(), 1, "{v:#?}");
    assert!(
        v[0].contains("2 tracker issues claim one external reference"),
        "{v:?}"
    );
    assert!(v[0].contains("sd-planted"), "{v:?}");
    plant21(
        "rule21_duplicate_external_ref",
        "2 tracker issues claim one external reference",
    );
}

/// Case 5.
#[test]
fn rule21_advisory_exported_as_blocker() {
    if !have_br() {
        return;
    }
    let (code, lines) = planted("advisory", |iss| {
        let has = |t: &Value, l: &str| t["labels"].as_array().unwrap().contains(&json!(l));
        let p = iss.iter().find(|t| has(t, "wp:WP-36")).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let c = iss.iter().position(|t| has(t, "wp:WP-37")).unwrap();
        add_block(&mut iss[c], &p);
    });
    assert_eq!(code, Some(3));
    let v = viol(&lines, R21);
    assert_eq!(v.len(), 1, "{v:#?}");
    assert!(
        v[0].starts_with("WP-36 → WP-37: advisory edge exported as a blocker: frr:BD-"),
        "{v:?}"
    );
    plant21(
        "rule21_advisory_exported_as_blocker",
        "advisory edge exported as a blocker",
    );
}

/// Case 6: an outline bead with a producer and a consumer, seeded with its
/// neighbours, split into two children. The original keeps its acceptance
/// issue and its consumers' edges; the children add no plan-level
/// dependency. Moving a consumer onto a child, or making a child wait on the
/// original's consumer, fails rule 21.
#[test]
fn rule21_outline_split() {
    if !have_br() {
        return;
    }
    let dir = scratch("split");
    let full_seed = dir.join("seed-full.json");
    let (code, _) = xtask(&["--seed-out", s(&full_seed)]);
    assert_eq!(code, Some(0));
    let seed: Value = serde_json::from_str(&std::fs::read_to_string(&full_seed).unwrap()).unwrap();
    let recs = seed["records"].as_array().unwrap();
    let r_of = |r: &Value| r["ref"].as_str().unwrap().to_string();
    let bl = |r: &Value| -> Vec<String> {
        r["blockers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_str().unwrap().to_string())
            .collect()
    };
    let succ = |x: &str| -> Vec<String> {
        recs.iter()
            .filter(|r| bl(r).iter().any(|b| b == x))
            .map(r_of)
            .collect()
    };
    let x = recs
        .iter()
        .find(|r| r["issue_type"] == "epic" && !bl(r).is_empty() && !succ(&r_of(r)).is_empty())
        .unwrap();
    let xr = r_of(x);
    let (preds, succs) = (bl(x), succ(&xr));
    let keep: BTreeSet<String> = preds
        .iter()
        .chain(&succs)
        .cloned()
        .chain([xr.clone()])
        .collect();
    let sub: Vec<Value> = recs
        .iter()
        .filter(|r| keep.contains(&r_of(r)))
        .map(|r| {
            let mut r = r.clone();
            r["blockers"] = json!(
                bl(&r)
                    .into_iter()
                    .filter(|b| keep.contains(b))
                    .collect::<Vec<_>>()
            );
            r
        })
        .collect();
    let seed_edges: usize = sub
        .iter()
        .map(|r| r["blockers"].as_array().unwrap().len())
        .sum();
    let sub_seed = dir.join("seed-split.json");
    std::fs::write(
        &sub_seed,
        json!({"records": sub, "advisory": seed["advisory"]}).to_string(),
    )
    .unwrap();
    let ws = dir.join("ws");
    std::fs::create_dir(&ws).unwrap();
    let (code, lines) = xtask(&["--br-import", s(&ws), "--seed-file", s(&sub_seed)]);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_eq!(lines[0]["created"], json!(keep.len()));
    let rec: Value =
        serde_json::from_str(&std::fs::read_to_string(ws.join("seed-receipt.json")).unwrap())
            .unwrap();
    let id = |r: &str| rec["map"][r].as_str().unwrap().to_string();
    let br = Br(ws.clone());
    let c1 = br.create(
        "split part 1",
        &["--parent", &id(&xr), &format!("--external-ref={xr}.1")],
    );
    let c2 = br.create(
        "split part 2",
        &["--parent", &id(&xr), &format!("--external-ref={xr}.2")],
    );
    br.ok(&["dep", "add", &c1, &id(&preds[0])]);
    br.ok(&["dep", "add", &c2, &c1]);
    br.ok(&["dep", "add", &id(&xr), &c2]);
    let export = br.export();
    let seed_arg = ["--seed-file", s(&sub_seed)];
    let (code, lines) = xtask(&["--round-trip", s(&export), seed_arg[0], seed_arg[1]]);
    assert_eq!(code, Some(0), "{lines:#?}");
    assert_fields(
        lines.last().unwrap(),
        &[
            ("references", json!(keep.len())),
            ("seed_edges", json!(seed_edges)),
            ("edges", json!(seed_edges)),
            ("children", json!(2)),
            ("child_edges", json!(3)),
        ],
    );
    let iss = issues(&export);
    assert_eq!(
        by_ref(&iss, &xr)["acceptance_criteria"],
        x["acceptance_criteria"]
    );
    for c in &succs {
        assert!(
            blocks(by_ref(&iss, c)).contains(&id(&xr)),
            "{c} lost its edge to {xr}"
        );
    }
    // a consumer moved from the original onto a child
    let moved = dir.join("moved.jsonl");
    let mut m = iss.clone();
    let k = m
        .iter()
        .position(|t| t["external_ref"] == succs[0].as_str())
        .unwrap();
    let xid = id(&xr);
    for d in m[k]["dependencies"].as_array_mut().unwrap() {
        if d["depends_on_id"] == xid.as_str() {
            d["depends_on_id"] = json!(c2);
        }
    }
    write_issues(&moved, &m);
    let (code, lines) = xtask(&["--round-trip", s(&moved), seed_arg[0], seed_arg[1]]);
    assert_eq!(code, Some(3));
    let v = viol(&lines, R21);
    assert_eq!(
        v,
        vec![format!(
            "{}: seed blocker {xr} is missing from the export",
            succs[0]
        )]
    );
    // a child waiting on the original's consumer
    let late = dir.join("late.jsonl");
    let mut m = iss.clone();
    let k = m.iter().position(|t| t["id"] == c1.as_str()).unwrap();
    add_block(&mut m[k], &id(&succs[0]));
    write_issues(&late, &m);
    let (code, lines) = xtask(&["--round-trip", s(&late), seed_arg[0], seed_arg[1]]);
    assert_eq!(code, Some(3));
    let v = viol(&lines, R21);
    let want = format!(
        "{xr}.1: blocker {} adds a plan-level dependency the seed does not imply ({xr} on {})",
        succs[0], succs[0]
    );
    assert!(v.contains(&want), "{want:?} not in {v:#?}");
}

/// Case 7: each seed and plan kind is accepted as a type and exported as
/// given (§45.1's HYPOTHESIS, exercised); the unique external-reference
/// index refuses a second issue with one reference.
#[test]
fn rule21_type_mapping() {
    if !have_br() {
        return;
    }
    let br = Br::init("types");
    let kinds = ["task", "test", "gate", "doc", "spike", "epic", "docs"];
    for (i, k) in kinds.iter().enumerate() {
        let t = format!("--title=type {k}");
        let r = format!("--external-ref=frr:BD-90{i:02}");
        br.ok(&["create", &t, "--type", k, &r, "--silent"]);
    }
    let iss = issues(&br.export());
    for k in kinds {
        let t = iss
            .iter()
            .find(|t| t["title"] == format!("type {k}"))
            .unwrap();
        assert_eq!(t["issue_type"], k, "{t}");
    }
    let o = br.run(&[
        "create",
        "--title=dup",
        "--type",
        "task",
        "--external-ref=frr:BD-9000",
        "--silent",
    ]);
    assert!(!o.status.success());
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("already exists"),
        "{o:?}"
    );
    assert_eq!(issues(&br.export()).len(), kinds.len());
}

fn close_check(br: &Br) -> (Option<i32>, Vec<Value>) {
    xtask(&["--close-rules", s(&br.export())])
}

/// Case 8.
#[test]
fn close_rule_no_evidence() {
    if !have_br() {
        return;
    }
    let br = Br::init("close-none");
    let a = br.create("closed on assertion", &[]);
    assert!(
        br.close(&a, "Done; works as intended.", &[])
            .status
            .success()
    );
    let (code, lines) = close_check(&br);
    assert_eq!(code, Some(3));
    assert_eq!(
        viol(&lines, CLOSE),
        vec![format!(
            "{a}: close reason cites no test, gate record or ADR: 'Done; works as intended.'"
        )]
    );
}

/// Case 9.
#[test]
fn close_rule_shared_reason() {
    if !have_br() {
        return;
    }
    let br = Br::init("close-shared");
    let reason = format!("Cases pass; receipt {RECEIPT}");
    let (a, b) = (br.create("one", &[]), br.create("two", &[]));
    for x in [&a, &b] {
        assert!(br.close(x, &reason, &[]).status.success());
    }
    let (code, lines) = close_check(&br);
    assert_eq!(code, Some(3));
    let v = viol(&lines, CLOSE);
    assert_eq!(v.len(), 2, "{v:#?}");
    for (x, y) in [(&a, &b), (&b, &a)] {
        let want = format!("{x}: close reason shared with {y}: ");
        assert!(
            v.iter().any(|l| l.starts_with(&want)),
            "{want:?} not in {v:#?}"
        );
    }
}

/// Case 10: `br` refuses the close unless forced; the forced close fails.
#[test]
fn close_rule_open_blocker() {
    if !have_br() {
        return;
    }
    let br = Br::init("close-blocked");
    let (a, b) = (br.create("producer", &[]), br.create("consumer", &[]));
    br.ok(&["dep", "add", &b, &a]);
    let reason = format!("Cases pass; receipt {RECEIPT}");
    assert!(!br.close(&b, &reason, &[]).status.success());
    assert!(br.close(&b, &reason, &["--force"]).status.success());
    let (code, lines) = close_check(&br);
    assert_eq!(code, Some(3));
    assert_eq!(
        viol(&lines, CLOSE),
        vec![format!("{b}: closed while its blocker {a} is open")]
    );
}

/// Case 11 (CV-7): a cited receipt must exist.
#[test]
fn close_rule_evidence_resolves() {
    if !have_br() {
        return;
    }
    assert!(!root().join(NEVER_FILED).exists());
    assert!(root().join(RECEIPT).is_file());
    let br = Br::init("close-resolve");
    let (a, b) = (
        br.create("cites a missing receipt", &[]),
        br.create("cites a filed one", &[]),
    );
    assert!(
        br.close(&a, &format!("Verified; receipt {NEVER_FILED}."), &[])
            .status
            .success()
    );
    assert!(
        br.close(&b, &format!("Verified; receipt {RECEIPT}."), &[])
            .status
            .success()
    );
    let (code, lines) = close_check(&br);
    assert_eq!(code, Some(3));
    assert_eq!(
        viol(&lines, CLOSE),
        vec![format!(
            "{a}: close reason cites {NEVER_FILED}, which does not exist"
        )]
    );
}

/// Case 12: closes citing a receipt, an ADR, a test file and function, and
/// a test name, each distinct and after their blockers, pass.
#[test]
fn close_rule_clean_control() {
    if !have_br() {
        return;
    }
    let br = Br::init("close-clean");
    let (a, b, c, d) = (
        br.create("receipt", &[]),
        br.create("adr", &[]),
        br.create("test file", &[]),
        br.create("test name", &[]),
    );
    br.ok(&["dep", "add", &c, &a]);
    for (x, why) in [
        (&a, format!("Verified at abc1234; receipt {RECEIPT}")),
        (&b, format!("Decided in {ADR}")),
        (
            &c,
            "Covered by xtask/tests/plan_check_seed.rs::close_rule_clean_control".to_string(),
        ),
        (&d, "`close_rule_clean_control` passes".to_string()),
    ] {
        assert!(br.close(x, &why, &[]).status.success());
    }
    let (code, lines) = close_check(&br);
    assert_eq!(code, Some(0), "{lines:#?}");
    assert_fields(&lines[0], &[("closed", json!(4)), ("violations", json!(0))]);
}

/// Case 13: the importer refuses a tracker it did not initialise and the
/// project tracker (the `.beads/` beside the plan, here a scratch copy),
/// before `br` writes anything; across an import, an interrupt and a retry
/// the project's `.beads/` stays byte-identical.
#[test]
fn live_tracker_untouched() {
    if !have_br() {
        return;
    }
    let before = live_tracker();
    let foreign = Br::init("foreign");
    let (code, _) = xtask(&["--br-import", s(&foreign.0)]);
    assert_eq!(code, Some(2));
    assert!(issues(&foreign.export()).is_empty());
    // a scratch "project": a seed workspace with the plan beside its tracker
    let dir = scratch("project");
    let small = dir.join("seed.json");
    let (code, _) = xtask(&["--seed-out", s(&small)]);
    assert_eq!(code, Some(0));
    let mut seed: Value = serde_json::from_str(&std::fs::read_to_string(&small).unwrap()).unwrap();
    let recs: Vec<Value> = seed["records"].as_array().unwrap()[..5].to_vec();
    let refs: BTreeSet<String> = recs
        .iter()
        .map(|r| r["ref"].as_str().unwrap().to_string())
        .collect();
    seed["records"] = json!(
        recs.into_iter()
            .map(|mut r| {
                let keep: Vec<Value> = r["blockers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|b| refs.contains(b.as_str().unwrap()))
                    .cloned()
                    .collect();
                r["blockers"] = json!(keep);
                r
            })
            .collect::<Vec<_>>()
    );
    std::fs::write(&small, seed.to_string()).unwrap();
    let ws = dir.join("ws");
    std::fs::create_dir(&ws).unwrap();
    let (code, _) = xtask(&[
        "--br-import",
        s(&ws),
        "--seed-file",
        s(&small),
        "--interrupt-at",
        "create:2",
    ]);
    assert_eq!(code, Some(137));
    let (code, lines) = xtask(&["--br-import", s(&ws), "--seed-file", s(&small)]);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_fields(&lines[0], &[("created", json!(3)), ("resumed", json!(2))]);
    let plan = ws.join("plan.md");
    std::fs::copy(
        root().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md"),
        &plan,
    )
    .unwrap();
    let n = issues(&Br(ws.clone()).export()).len();
    let (code, _) = xtask(&[
        "--plan",
        s(&plan),
        "--br-import",
        s(&ws),
        "--seed-file",
        s(&small),
    ]);
    assert_eq!(code, Some(2));
    assert_eq!(issues(&Br(ws.clone()).export()).len(), n);
    assert!(live_tracker() == before, "the project tracker changed");
}

/// §45.1: the whole seed graph is validated before any issue is added.
#[test]
fn seed_validated_before_import() {
    if !have_br() {
        return;
    }
    let dir = scratch("cycle");
    let rec = |r: &str, b: &str| {
        json!({"ref": r, "title": r, "issue_type": "task", "priority": 0, "acceptance_criteria": "a",
               "labels": [], "wp": null, "description": "d", "blockers": [b]})
    };
    let seed = dir.join("seed.json");
    let body = json!({"records": [rec("frr:BD-9001", "frr:BD-9002"), rec("frr:BD-9002", "frr:BD-9001")],
                      "advisory": []});
    std::fs::write(&seed, body.to_string()).unwrap();
    let ws = dir.join("ws");
    std::fs::create_dir(&ws).unwrap();
    let (code, _) = xtask(&["--br-import", s(&ws), "--seed-file", s(&seed)]);
    assert_eq!(code, Some(2));
    assert!(!ws.join(".beads").exists());
}

/// §45.1: a retry keeps an operator's edit to a seed-owned field and records
/// a review disposition; the round trip then names the difference.
#[test]
fn retry_keeps_operator_edits() {
    if !have_br() {
        return;
    }
    let dir = scratch("edit");
    let seed = dir.join("seed.json");
    let body = json!({"records": [{"ref": "frr:BD-9001", "title": "seed title", "issue_type": "task",
                                   "priority": 1, "acceptance_criteria": "seed acceptance",
                                   "labels": ["kind:task"], "wp": null, "description": "d", "blockers": []}],
                      "advisory": []});
    std::fs::write(&seed, body.to_string()).unwrap();
    let ws = dir.join("ws");
    std::fs::create_dir(&ws).unwrap();
    let (code, _) = xtask(&["--br-import", s(&ws), "--seed-file", s(&seed)]);
    assert_eq!(code, Some(0));
    let br = Br(ws.clone());
    let id = issues(&br.export())[0]["id"].as_str().unwrap().to_string();
    br.ok(&["update", &id, "--title=operator title"]);
    let (code, lines) = xtask(&["--br-import", s(&ws), "--seed-file", s(&seed)]);
    assert_eq!(code, Some(0));
    assert_eq!(
        lines[0]["review"],
        json!([{"ref": "frr:BD-9001", "field": "title", "seed": "seed title", "tracker": "operator title",
                "disposition": "review: tracker value kept"}])
    );
    let export = br.export();
    assert_eq!(issues(&export)[0]["title"], "operator title");
    let (code, lines) = xtask(&["--round-trip", s(&export), "--seed-file", s(&seed)]);
    assert_eq!(code, Some(3));
    assert_eq!(
        viol(&lines, R21),
        vec![
            "frr:BD-9001: title differs from the seed: tracker 'operator title', seed 'seed title'"
        ]
    );
}

//! BD-0333.3 (`frr-6sf.7.3`): plan-check rules 34 (parser-free synthetic loop,
//! bead-graph + crate-level OR2-01/OR3-05), 35 (§39.5 DR counterexample suite),
//! and 37 (derivative text matches its owner, DR P-13).
//!
//! Covers all 20 unit test cases from BD-0333.3's test table and kills every
//! listed mutant.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md";
const MANIFEST: &str = "tools/plan-check/fixtures/corpus.toml";
const MARKER: &str = "marker = \"implemented by BD-0333\"\n";

static SEQ: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fresh(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("plan-check-r7-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(p: &Path) -> &str {
    p.to_str().expect("utf-8 path")
}

fn run_plan_check(args: &[&str]) -> (Option<i32>, String, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask plan-check");
    let stdout = String::from_utf8(o.stdout).expect("utf-8 stdout");
    let stderr = String::from_utf8_lossy(&o.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {args:?}] stderr:\n{stderr}");
    }
    let lines: Vec<Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad json line {l:?}: {e}")))
        .collect();
    (o.status.code(), stdout, lines)
}

fn plan_text() -> String {
    fs::read_to_string(root().join(PLAN)).expect("read committed plan")
}

fn replace_once(text: &str, old: &str, new: &str) -> String {
    let n = text.matches(old).count();
    assert_eq!(n, 1, "expected 1 occurrence of {old:?}, found {n}");
    text.replacen(old, new, 1)
}

fn patch_line(text: &str, prefix: &str, old: &str, new: &str) -> String {
    let mut hits = 0usize;
    let out: Vec<String> = text
        .lines()
        .map(|l| {
            if l.starts_with(prefix) && l.contains(old) {
                hits += 1;
                l.replacen(old, new, 1)
            } else {
                l.to_string()
            }
        })
        .collect();
    assert_eq!(
        hits, 1,
        "expected 1 line starting with {prefix:?} containing {old:?}, found {hits}"
    );
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

fn write_patched_plan(tag: &str, text: &str) -> PathBuf {
    let dir = fresh(tag);
    let path = dir.join("plan.md");
    fs::write(&path, text).unwrap();
    path
}

fn violations_of<'a>(lines: &'a [Value], rule: &str) -> Vec<&'a Value> {
    lines
        .iter()
        .filter(|l| l.get("rule").and_then(Value::as_str) == Some(rule))
        .collect()
}

fn summary(lines: &[Value]) -> &Value {
    lines
        .last()
        .expect("plan-check prints at least a summary line")
}

fn write_crate(ws: &Path, name: &str, cargo_toml_extra: &str, has_build_rs: bool) {
    let dir = ws.join("crates").join(name);
    fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n{cargo_toml_extra}"
    );
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    fs::write(dir.join("src/lib.rs"), "pub fn marker() {}\n").unwrap();
    if has_build_rs {
        fs::write(dir.join("build.rs"), "fn main() {}\n").unwrap();
    }
}

fn write_workspace(tag: &str, members: &[(&str, &str, bool)]) -> PathBuf {
    let ws = fresh(tag);
    let member_list: Vec<String> = members
        .iter()
        .map(|(n, _, _)| format!("\"crates/{n}\""))
        .collect();
    fs::write(
        ws.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            member_list.join(", ")
        ),
    )
    .unwrap();
    for (name, extra, has_build) in members {
        write_crate(&ws, name, extra, *has_build);
    }
    ws
}

fn write_crates_config(dir: &Path, body: &str) -> PathBuf {
    let p = dir.join("rule34_crates.toml");
    fs::write(&p, body).unwrap();
    p
}

// ------------------------------------------------------------------ rule 34 (bead graph)

/// Case 1: BD-0328 <- BD-0036 fails `plan-check/rule-34`, naming the shortest
/// path `BD-0328 -> BD-0036` and transitive WP-07 parser ancestors (depth >= 2).
#[test]
fn rule34_ledger_edge_fails() {
    let patched = patch_line(
        &plan_text(),
        "| BD-0328 |",
        "| 0065, 0327 |",
        "| 0065, 0327, 0036 |",
    );
    let p = write_patched_plan("r34-ledger", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v34 = violations_of(&lines, "plan-check/rule-34");
    eprintln!("rule34_ledger_edge_fails: exit={code:?}, v34={v34:?}");
    assert_eq!(code, Some(3));
    assert!(
        v34.iter().any(|v| {
            v["subject"] == "BD-0036"
                && v["detail"].as_str().unwrap().contains("BD-0328 -> BD-0036")
        }),
        "expected BD-0036 violation with path BD-0328 -> BD-0036: {v34:?}"
    );
    // Kills depth-1 closure mutant: BD-0036 reaches WP-07 parser BD-0032 at depth >= 2.
    assert!(
        v34.iter().any(|v| {
            v["subject"] == "BD-0032"
                && v["detail"].as_str().unwrap().contains("WP-07 parser")
                && v["detail"].as_str().unwrap().contains("BD-0328 -> BD-0036")
        }),
        "expected transitive WP-07 parser BD-0032 through BD-0036: {v34:?}"
    );

    // Selftest plant must trip exclusively plan-check/rule-34.
    let (scode, _, slines) = run_plan_check(&["--selftest", "rule34_bd0328_on_bd0036"]);
    assert_eq!(scode, Some(0), "selftest lines: {slines:?}");
    assert_eq!(slines[0]["pass"], true, "{:?}", slines[0]);
    assert_eq!(
        slines[0]["failed"],
        serde_json::json!(["plan-check/rule-34"])
    );
}

/// Case 2: BD-0082 <- BD-0066 restored fails `plan-check/rule-34` transitively
/// (BD-0066 itself is WP-15, so only a multi-hop walk reaches BD-0036 and WP-07).
#[test]
fn rule34_restored_edge_fails() {
    let patched = patch_line(&plan_text(), "| BD-0082 |", "| 0328 |", "| 0328, 0066 |");
    let p = write_patched_plan("r34-restored", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v34 = violations_of(&lines, "plan-check/rule-34");
    eprintln!("rule34_restored_edge_fails: exit={code:?}, v34={v34:?}");
    assert_eq!(code, Some(3));
    assert!(
        v34.iter().any(|v| {
            v["subject"] == "BD-0036"
                && v["detail"].as_str().unwrap().contains("BD-0082 -> BD-0066")
        }),
        "expected BD-0036 reachable via BD-0082 -> BD-0066: {v34:?}"
    );
    assert!(
        v34.iter().any(|v| v["subject"] == "BD-0032"),
        "expected WP-07 parser BD-0032 reachable via BD-0066: {v34:?}"
    );
}

/// Case 3: a WP-06 registry-row predecessor (BD-0026) in the closure is allowed.
#[test]
fn rule34_registry_data_allowed() {
    let patched = patch_line(
        &plan_text(),
        "| BD-0328 |",
        "| 0065, 0327 |",
        "| 0026, 0065, 0327 |",
    );
    let p = write_patched_plan("r34-wp06", &patched);
    let (_, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v34 = violations_of(&lines, "plan-check/rule-34");
    eprintln!("rule34_registry_data_allowed: v34={v34:?}");
    assert!(
        v34.is_empty(),
        "WP-06 checked-in registry data must be allowed by rule 34: {v34:?}"
    );
}

/// Case 4: BD-0331 <- ... <- BD-0327 (`frr-net::schema`, WP-08) passes;
/// BD-0331 <- BD-0305 (WP-08 rail-alignment producer) fails `plan-check/rule-34`.
#[test]
fn rule34_schema_home_allowed() {
    // Clean plan already has BD-0327 (WP-08) inside BD-0331's closure; also test a direct edge.
    let with_schema = patch_line(
        &plan_text(),
        "| BD-0331 |",
        "| 0049, 0120, 0134, 0138, 0140, 0148, 0152, 0271, 0273 |",
        "| 0049, 0120, 0134, 0138, 0140, 0148, 0152, 0271, 0273, 0327 |",
    );
    let p_ok = write_patched_plan("r34-schema-ok", &with_schema);
    let (_, _, lines_ok) = run_plan_check(&["--plan", s(&p_ok)]);
    let v34_ok = violations_of(&lines_ok, "plan-check/rule-34");
    eprintln!("rule34_schema_home_allowed (BD-0327): v34={v34_ok:?}");
    assert!(
        v34_ok.is_empty(),
        "BD-0327 (frr-net::schema, WP-08) must be allowed (kills forbid-all-WP-08 mutant): {v34_ok:?}"
    );

    // Same consumer depending on BD-0305 (rail-alignment producer) must fail rule 34.
    let with_producer = patch_line(
        &plan_text(),
        "| BD-0331 |",
        "| 0049, 0120, 0134, 0138, 0140, 0148, 0152, 0271, 0273 |",
        "| 0049, 0120, 0134, 0138, 0140, 0148, 0152, 0271, 0273, 0305 |",
    );
    let p_bad = write_patched_plan("r34-bd0305-bad", &with_producer);
    let (code_bad, _, lines_bad) = run_plan_check(&["--plan", s(&p_bad)]);
    let v34_bad = violations_of(&lines_bad, "plan-check/rule-34");
    eprintln!("rule34_schema_home_allowed (BD-0305): exit={code_bad:?}, v34={v34_bad:?}");
    assert_eq!(code_bad, Some(3));
    assert!(
        v34_bad.iter().any(|v| {
            v["subject"] == "BD-0305"
                && v["detail"].as_str().unwrap().contains("BD-0331 -> BD-0305")
        }),
        "BD-0331 <- BD-0305 must fail rule 34 with shortest path: {v34_bad:?}"
    );
}

/// Case 5: committed r7 plan passes rule 34 with six roots, 103 beads in the
/// union predecessor closure, and zero forbidden beads.
#[test]
fn rule34_clean_r7() {
    let (code, _, lines) = run_plan_check(&[]);
    let sm = summary(&lines);
    let r34 = &sm["facts"]["r7"]["rule34"];
    eprintln!("rule34_clean_r7: exit={code:?}, r34={r34}");
    assert_eq!(code, Some(0));
    assert_eq!(sm["violations"], 0);
    assert_eq!(r34["roots"], 6);
    assert_eq!(r34["closure"], 103);
    assert_eq!(r34["forbidden_found"], 0);
    assert_eq!(
        r34["root_beads"],
        serde_json::json!([
            "BD-0082", "BD-0328", "BD-0329", "BD-0330", "BD-0331", "BD-0332"
        ])
    );
}

// ------------------------------------------------------------------ rule 35 (DR suite)

/// Case 6: BD-0343 dropped from BD-0348's predecessors fails rule 35 for both
/// case 2 and case 3.
#[test]
fn rule35_dropped_predecessor_fails() {
    let patched = patch_line(
        &plan_text(),
        "| BD-0348 |",
        "0342, 0343, 0344",
        "0342, 0344",
    );
    let p = write_patched_plan("r35-drop-0343", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v35 = violations_of(&lines, "plan-check/rule-35");
    eprintln!("rule35_dropped_predecessor_fails: exit={code:?}, v35={v35:?}");
    assert_eq!(code, Some(3));
    assert!(
        v35.iter().any(|v| v["subject"] == "DR case 2 (BD-0343)"),
        "expected case 2 violation for BD-0343: {v35:?}"
    );
    assert!(
        v35.iter().any(|v| v["subject"] == "DR case 3 (BD-0343)"),
        "expected case 3 violation for BD-0343: {v35:?}"
    );

    let (scode, _, slines) = run_plan_check(&["--selftest", "rule35_bd0343_dropped"]);
    assert_eq!(scode, Some(0));
    assert_eq!(slines[0]["pass"], true, "{:?}", slines[0]);
}

/// Case 7: a §39.5 DR suite row with an empty mutant cell fails rule 35.
#[test]
fn rule35_empty_mutant_fails() {
    let patched = patch_line(
        &plan_text(),
        "| 9 | Four blocks",
        "| `static-count` |",
        "|  |",
    );
    let p = write_patched_plan("r35-empty-mutant", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v35 = violations_of(&lines, "plan-check/rule-35");
    eprintln!("rule35_empty_mutant_fails: exit={code:?}, v35={v35:?}");
    assert_eq!(code, Some(3));
    assert!(
        v35.iter().any(|v| {
            v["subject"] == "DR case 9"
                && v["detail"]
                    .as_str()
                    .unwrap()
                    .contains("empty named-mutant cell")
        }),
        "expected empty mutant cell failure on DR case 9: {v35:?}"
    );

    let (scode, _, slines) = run_plan_check(&["--selftest", "rule35_empty_mutant_cell"]);
    assert_eq!(scode, Some(0));
    assert_eq!(slines[0]["pass"], true, "{:?}", slines[0]);
}

/// Case 8: BD-0341 naming only `midpoint-fill` (dropping its `mut-dr-13-midpoint`
/// rerun) fails rule 35 for case 13 while keeping case 18 green.
#[test]
fn rule35_mutant_not_in_acceptance_fails() {
    let patched = patch_line(
        &plan_text(),
        "| BD-0341 |",
        "Mutant `midpoint-fill` fails, and BD-0344's `mut-dr-13-midpoint` rerun on the card path (DR suite case 13) fails too",
        "Mutant `midpoint-fill` fails",
    );
    let p = write_patched_plan("r35-bd0341-missing-mut", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v35 = violations_of(&lines, "plan-check/rule-35");
    eprintln!("rule35_mutant_not_in_acceptance_fails: exit={code:?}, v35={v35:?}");
    assert_eq!(code, Some(3));
    assert!(
        v35.iter().any(|v| {
            v["subject"] == "DR case 13 (BD-0341)"
                && v["detail"].as_str().unwrap().contains("mut-dr-13-midpoint")
        }),
        "expected case 13 failure for BD-0341 missing mut-dr-13-midpoint: {v35:?}"
    );
    assert!(
        !v35.iter()
            .any(|v| v["subject"].as_str().unwrap().starts_with("DR case 18")),
        "case 18 (midpoint-fill) should still pass: {v35:?}"
    );
}

/// Case 9: case 7's BD-0162 passes by citing PO-INF-13, whose owner names the
/// mutant; removing the PO-INF-13 citation from BD-0162 makes case 7 fail.
#[test]
fn rule35_owner_citation_passes() {
    let (code, _, lines) = run_plan_check(&[]);
    let sm = summary(&lines);
    let r35 = &sm["facts"]["r7"]["rule35"];
    eprintln!("rule35_owner_citation_passes (clean): exit={code:?}, r35={r35}");
    assert_eq!(code, Some(0));
    assert!(
        r35["owner_citations"].as_u64().unwrap() >= 1,
        "case 7's BD-0162 must be satisfied via owner citation: {r35}"
    );

    // Negative control: strip PO-INF-13 from BD-0162's acceptance.
    let stripped = plan_text()
        .lines()
        .map(|l| {
            if l.starts_with("| BD-0162 |") {
                l.replace("PO-INF-13", "PO-INF-12")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let p = write_patched_plan("r35-no-owner-cite", &stripped);
    let (bad_code, _, bad_lines) = run_plan_check(&["--plan", s(&p)]);
    let v35 = violations_of(&bad_lines, "plan-check/rule-35");
    eprintln!("rule35_owner_citation_passes (stripped): exit={bad_code:?}, v35={v35:?}");
    assert_eq!(bad_code, Some(3));
    assert!(
        v35.iter().any(|v| {
            v["subject"] == "DR case 7 (BD-0162)"
                && v["detail"]
                    .as_str()
                    .unwrap()
                    .contains("terrain-on-structure")
        }),
        "BD-0162 without PO-INF-13 citation must fail rule 35 for case 7: {v35:?}"
    );
}

/// Case 10: the committed plan passes rule 35 over all 18 DR suite rows.
#[test]
fn rule35_clean_r7() {
    let (code, _, lines) = run_plan_check(&[]);
    let sm = summary(&lines);
    let r35 = &sm["facts"]["r7"]["rule35"];
    eprintln!("rule35_clean_r7: exit={code:?}, r35={r35}");
    assert_eq!(code, Some(0));
    assert_eq!(sm["violations"], 0);
    assert_eq!(r35["rows"], 18);
    assert_eq!(r35["filers"], serde_json::json!(["BD-0348"]));
}

// ------------------------------------------------------------------ rule 37 (derivative text)

/// Case 11: "invalidates every older release" restored in §43.10 (and a retired
/// KILL-ECON-1 flip-rate trigger restored in App. D) fail `plan-check/rule-37`.
#[test]
fn rule37_retired_phrase_fails() {
    let patched = patch_line(
        &plan_text(),
        "- **Demo.** A delegated EC-2 program",
        "(r7, DR P-13).",
        "(r7, DR P-13). Revocation invalidates every older release.",
    );
    let p = write_patched_plan("r37-older-release", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v37 = violations_of(&lines, "plan-check/rule-37");
    eprintln!("rule37_retired_phrase_fails (§43.10): exit={code:?}, v37={v37:?}");
    assert_eq!(code, Some(3));
    assert!(
        v37.iter().any(|v| {
            v["subject"].as_str().unwrap().starts_with("§43.10")
                && v["detail"]
                    .as_str()
                    .unwrap()
                    .contains("invalidates every older release")
        }),
        "expected §43.10 violation for restored retired phrase: {v37:?}"
    );

    // Also verify the flip-rate trigger pattern catches a restored KILL-ECON-1 flip-rate trigger in App. D.
    let flip = patch_line(
        &plan_text(),
        "| GB-ECON-1 (was B5 GB-2) |",
        "T-ECON-2's flip rate below 2% is a diagnostic beside it, never the trigger alone",
        "KILL-ECON-1 triggers when flip rate below 2%",
    );
    let p_flip = write_patched_plan("r37-flip-rate", &flip);
    let (fcode, _, flines) = run_plan_check(&["--plan", s(&p_flip)]);
    let v37_flip = violations_of(&flines, "plan-check/rule-37");
    eprintln!("rule37_retired_phrase_fails (App. D flip rate): exit={fcode:?}, v37={v37_flip:?}");
    assert_eq!(fcode, Some(3));
    assert!(
        v37_flip
            .iter()
            .any(|v| v["subject"].as_str().unwrap().starts_with("§D.1")),
        "expected App. D flip-rate trigger violation: {v37_flip:?}"
    );

    let (scode, _, slines) = run_plan_check(&["--selftest", "rule37_older_release_restored"]);
    assert_eq!(scode, Some(0));
    assert_eq!(slines[0]["pass"], true, "{:?}", slines[0]);
}

/// Case 12: a retired phrase inside a `was "..."` revision note passes; the same
/// phrase inside an arbitrary non-`was` quotation fails (kills "treat any
/// quotation as a was-note" mutant).
#[test]
fn rule37_was_quotation_allowed() {
    // Inside a `was "..."` revision note -> allowed.
    let with_was = patch_line(
        &plan_text(),
        "- **Demo.** A delegated EC-2 program",
        "(r7, DR P-13).",
        "(r7, DR P-13; was \"invalidates every older release\").",
    );
    let p_was = write_patched_plan("r37-was-ok", &with_was);
    let (code_ok, _, lines_ok) = run_plan_check(&["--plan", s(&p_was)]);
    let v37_ok = violations_of(&lines_ok, "plan-check/rule-37");
    eprintln!("rule37_was_quotation_allowed (was note): exit={code_ok:?}, v37={v37_ok:?}");
    assert_eq!(code_ok, Some(0));
    assert!(v37_ok.is_empty(), "was-quotation must pass: {v37_ok:?}");

    // Arbitrary quotation WITHOUT `was` -> MUST fail rule 37!
    let bare_quote = patch_line(
        &plan_text(),
        "- **Demo.** A delegated EC-2 program",
        "(r7, DR P-13).",
        "(r7, DR P-13). Policy requires \"invalidates every older release\".",
    );
    let p_bad = write_patched_plan("r37-bare-quote", &bare_quote);
    let (code_bad, _, lines_bad) = run_plan_check(&["--plan", s(&p_bad)]);
    let v37_bad = violations_of(&lines_bad, "plan-check/rule-37");
    eprintln!("rule37_was_quotation_allowed (bare quote): exit={code_bad:?}, v37={v37_bad:?}");
    assert_eq!(code_bad, Some(3));
    assert!(
        v37_bad.iter().any(|v| {
            v["detail"]
                .as_str()
                .unwrap()
                .contains("invalidates every older release")
        }),
        "non-was quotation must fail rule 37 (kills any-quotation-as-was mutant): {v37_bad:?}"
    );
}

/// Case 13: removing "DR P-13 acceptance 3" from BD-0235 fails `plan-check/rule-37`.
#[test]
fn rule37_missing_fixture_fails() {
    let patched = patch_line(
        &plan_text(),
        "| BD-0235 |",
        "DR P-13 acceptance 3",
        "DR P-13 removed",
    );
    let p = write_patched_plan("r37-missing-fx3", &patched);
    let (code, _, lines) = run_plan_check(&["--plan", s(&p)]);
    let v37 = violations_of(&lines, "plan-check/rule-37");
    eprintln!("rule37_missing_fixture_fails: exit={code:?}, v37={v37:?}");
    assert_eq!(code, Some(3));
    assert!(
        v37.iter().any(|v| {
            v["subject"] == "BD-0235"
                && v["detail"]
                    .as_str()
                    .unwrap()
                    .contains("DR P-13 acceptance 3")
        }),
        "expected missing P-13 acceptance 3 failure on BD-0235: {v37:?}"
    );
}

/// Case 14: committed plan has zero retired phrases outside was-quotations and
/// all three DR P-13 acceptance fixtures present.
#[test]
fn rule37_clean_r7() {
    let (code, _, lines) = run_plan_check(&[]);
    let sm = summary(&lines);
    let r37 = &sm["facts"]["r7"]["rule37"];
    eprintln!("rule37_clean_r7: exit={code:?}, r37={r37}");
    assert_eq!(code, Some(0));
    assert_eq!(sm["violations"], 0);
    assert_eq!(r37["retired_hits"], 0);
    assert_eq!(r37["p13_fixtures"], 3);
    assert_eq!(r37["p13_expected"], 3);
}

// ------------------------------------------------------------------ corpus retirement

/// Case 15: BD-0003.11's corpus retires the expected-red markers for rules 34,
/// 35, 36 (BD-0333.1) and 37 so all five plants pass by failing with their
/// exact rule names; leaving a marker in place fails the corpus check (kills
/// leave-markers mutant).
#[test]
fn expected_red_retired() {
    let manifest_path = root().join(MANIFEST);
    let (code, _, lines) = run_plan_check(&["--corpus", s(&manifest_path)]);
    let sm = summary(&lines);
    eprintln!("expected_red_retired: exit={code:?}, summary={sm}");
    assert_eq!(code, Some(0));
    assert_eq!(sm["failed"], 0);
    assert_eq!(
        sm["expected_red"], 0,
        "all BD-0333 rules (34–37) are implemented, so expected_red must be 0: {sm}"
    );

    for (id, want) in [
        ("r7-rule34-bd0328-on-bd0036", "plan-check/rule-34"),
        ("r7-rule35-bd0343-dropped", "plan-check/rule-35"),
        ("r7-rule35-empty-mutant-cell", "plan-check/rule-35"),
        ("r7-rule36-second-guaranteekind", "plan-check/rule-36"),
        ("r7-rule37-older-release-restored", "plan-check/rule-37"),
    ] {
        let row = lines
            .iter()
            .find(|l| l.get("id").and_then(Value::as_str) == Some(id))
            .unwrap_or_else(|| panic!("missing corpus row {id}"));
        assert_eq!(row["verdict"], "pass", "{row}");
        assert_eq!(row["observed"], serde_json::json!([want]), "{row}");
        assert!(row.get("marker").is_none(), "marker still present: {row}");
    }

    // Mutant check: leaving a marker on rule 34 must fail corpus validation.
    let manifest_text = fs::read_to_string(&manifest_path).unwrap();
    let stale_manifest = fresh("stale-marker").join("corpus.toml");
    let patch = "patch = [\"selftest:rule34_bd0328_on_bd0036\"]\n";
    fs::write(
        &stale_manifest,
        replace_once(&manifest_text, patch, &format!("{patch}{MARKER}")),
    )
    .unwrap();
    let (mcode, _, mlines) = run_plan_check(&[
        "--corpus",
        s(&stale_manifest),
        "--only",
        "r7-rule34-bd0328-on-bd0036",
    ]);
    eprintln!("expected_red_retired (leftover marker): exit={mcode:?}, lines={mlines:?}");
    assert_eq!(mcode, Some(3));
    let row = mlines
        .iter()
        .find(|l| l.get("id").and_then(Value::as_str) == Some("r7-rule34-bd0328-on-bd0036"))
        .unwrap();
    assert_eq!(row["verdict"], "fail", "{row}");
    assert!(
        row["why"]
            .as_str()
            .unwrap()
            .contains("rule 34 is implemented"),
        "{row}"
    );
}

// ------------------------------------------------------------------ rule 34 (crate-level, OR2-01 & OR3-05)

const FIXTURE_CRATES_GEN_ONLY: &str = r#"
schema_home = "frr-net-schema"
forbidden = ["frr-net", "frr-ingest"]

[[entry]]
root = "BD-0328"
package = "frr-gen"
features = []
no_default_features = false
needs_schema = true
"#;

/// Case 16: a fixture workspace whose listed generated-family package depends on
/// `frr-net` fails `plan-check/rule-34`, naming the package path.
#[test]
fn rule34_crate_ledger_edge_fails() {
    let ws = write_workspace(
        "r34-crate-ledger",
        &[
            ("frr-net-schema", "", false),
            ("frr-net", "", false),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\nfrr-net = { path = \"../frr-net\" }\n",
                false,
            ),
        ],
    );
    let cfg = write_crates_config(&ws, FIXTURE_CRATES_GEN_ONLY);
    let (code, _, lines) = run_plan_check(&["--workspace", s(&ws), "--rule34-crates", s(&cfg)]);
    let v34 = violations_of(&lines, "plan-check/rule-34");
    eprintln!("rule34_crate_ledger_edge_fails: exit={code:?}, v34={v34:?}");
    assert_eq!(code, Some(3));
    assert!(
        v34.iter().any(|v| {
            v["subject"] == "BD-0328 (frr-gen)"
                && v["detail"].as_str().unwrap().contains("frr-gen -> frr-net")
        }),
        "expected package path frr-gen -> frr-net: {v34:?}"
    );
}

/// Case 17: listed package -> helper -> `frr-ingest` fails `plan-check/rule-34`
/// with the shortest package path (kills depth-1 closure mutant).
#[test]
fn rule34_crate_ingest_transitive_fails() {
    let ws = write_workspace(
        "r34-crate-transitive",
        &[
            ("frr-net-schema", "", false),
            ("frr-ingest", "", false),
            (
                "helper",
                "[dependencies]\nfrr-ingest = { path = \"../frr-ingest\" }\n",
                false,
            ),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\nhelper = { path = \"../helper\" }\n",
                false,
            ),
        ],
    );
    let cfg = write_crates_config(&ws, FIXTURE_CRATES_GEN_ONLY);
    let (code, _, lines) = run_plan_check(&["--workspace", s(&ws), "--rule34-crates", s(&cfg)]);
    let v34 = violations_of(&lines, "plan-check/rule-34");
    eprintln!("rule34_crate_ingest_transitive_fails: exit={code:?}, v34={v34:?}");
    assert_eq!(code, Some(3));
    assert!(
        v34.iter().any(|v| {
            v["subject"] == "BD-0328 (frr-gen)"
                && v["detail"]
                    .as_str()
                    .unwrap()
                    .contains("frr-gen -> helper -> frr-ingest")
        }),
        "expected shortest transitive path frr-gen -> helper -> frr-ingest: {v34:?}"
    );
}

/// Case 18: listed package -> `frr-net-schema` only passes (kills forbid
/// `frr-net-schema` mutant); adding a build dependency on `frr-net` fails
/// `plan-check/rule-34`, naming the build-dependency path (OR3-05; kills
/// drop-build-dependencies mutant).
#[test]
fn rule34_crate_schema_only_passes() {
    // First input: schema-only normal dependency passes cleanly.
    let ws_ok = write_workspace(
        "r34-crate-schema-only",
        &[
            ("frr-net-schema", "", false),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\n",
                false,
            ),
        ],
    );
    let cfg_ok = write_crates_config(&ws_ok, FIXTURE_CRATES_GEN_ONLY);
    let (code_ok, _, lines_ok) =
        run_plan_check(&["--workspace", s(&ws_ok), "--rule34-crates", s(&cfg_ok)]);
    let v34_ok = violations_of(&lines_ok, "plan-check/rule-34");
    eprintln!("rule34_crate_schema_only_passes (schema only): exit={code_ok:?}, v34={v34_ok:?}");
    assert_eq!(code_ok, Some(0));
    assert!(
        v34_ok.is_empty(),
        "frr-net-schema must be allowed: {v34_ok:?}"
    );

    // Second input: normal dep on frr-net-schema PLUS build-dependency on frr-net fails.
    let ws_build = write_workspace(
        "r34-crate-build-dep",
        &[
            ("frr-net-schema", "", false),
            ("frr-net", "", false),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\n\n\
                 [build-dependencies]\nfrr-net = { path = \"../frr-net\" }\n",
                true,
            ),
        ],
    );
    let cfg_build = write_crates_config(&ws_build, FIXTURE_CRATES_GEN_ONLY);
    let (code_b, _, lines_b) = run_plan_check(&[
        "--workspace",
        s(&ws_build),
        "--rule34-crates",
        s(&cfg_build),
    ]);
    let v34_b = violations_of(&lines_b, "plan-check/rule-34");
    eprintln!("rule34_crate_schema_only_passes (build dep): exit={code_b:?}, v34={v34_b:?}");
    assert_eq!(code_b, Some(3));
    assert!(
        v34_b.iter().any(|v| {
            let d = v["detail"].as_str().unwrap();
            v["subject"] == "BD-0328 (frr-gen)"
                && d.contains("build dependency")
                && d.contains("frr-gen -[build]-> frr-net")
        }),
        "build-dependency on frr-net must fail naming build-dep path: {v34_b:?}"
    );
}

/// Case 19: a listed package not yet in the workspace is printed under
/// `reported` and never counted as passed (kills count-absent-as-passing mutant).
#[test]
fn rule34_crate_absent_reported() {
    let ws = write_workspace(
        "r34-crate-absent",
        &[
            ("frr-net-schema", "", false),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\n",
                false,
            ),
        ],
    );
    let cfg = write_crates_config(
        &ws,
        r#"
schema_home = "frr-net-schema"
forbidden = ["frr-net", "frr-ingest"]

[[entry]]
root = "BD-0328"
package = "frr-gen"
features = []
no_default_features = false
needs_schema = true

[[entry]]
root = "BD-0331"
package = "frr-gym"
features = []
no_default_features = false
needs_schema = false
"#,
    );
    let (code, _, lines) = run_plan_check(&["--workspace", s(&ws), "--rule34-crates", s(&cfg)]);
    let sm = summary(&lines);
    let rep = sm["reported"].as_array().unwrap();
    let crates = &sm["facts"]["r7"]["rule34"]["crates"];
    eprintln!("rule34_crate_absent_reported: exit={code:?}, crates={crates}");
    assert_eq!(code, Some(0));
    assert!(
        rep.iter().any(|r| {
            r["rule"] == "plan-check/rule-34"
                && r["subject"] == "BD-0331 (frr-gym)"
                && r["detail"].as_str().unwrap().contains("not present")
        }),
        "absent package frr-gym must appear in reported: {rep:?}"
    );
    assert!(
        crates["absent_reported"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["package"] == "frr-gym"),
        "absent_reported must record frr-gym: {crates}"
    );
    assert!(
        !crates["present_checked"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["package"] == "frr-gym"),
        "absent package must NEVER be counted in present_checked / passed: {crates}"
    );
}

/// Case 20 (OR3-05): a fixture workspace whose listed package depends on
/// `frr-net-schema` normally and has a dev-dependency on `frr-ingest` passes,
/// and the report lists no dev-dependency edge (kills read-dev-deps mutant).
#[test]
fn rule34_crate_dev_dependency_excluded() {
    let ws = write_workspace(
        "r34-crate-dev-excluded",
        &[
            ("frr-net-schema", "", false),
            ("frr-ingest", "", false),
            (
                "frr-gen",
                "[dependencies]\nfrr-net-schema = { path = \"../frr-net-schema\" }\n\n\
                 [dev-dependencies]\nfrr-ingest = { path = \"../frr-ingest\" }\n",
                false,
            ),
        ],
    );
    let cfg = write_crates_config(&ws, FIXTURE_CRATES_GEN_ONLY);
    let (code, _, lines) = run_plan_check(&["--workspace", s(&ws), "--rule34-crates", s(&cfg)]);
    let sm = summary(&lines);
    let crates = &sm["facts"]["r7"]["rule34"]["crates"];
    let rep34: Vec<&Value> = sm["reported"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["rule"] == "plan-check/rule-34")
        .collect();
    eprintln!(
        "rule34_crate_dev_dependency_excluded: exit={code:?}, crates={crates}, rep34={rep34:?}"
    );
    assert_eq!(
        code,
        Some(0),
        "dev-dependency on frr-ingest must pass: {lines:?}"
    );
    assert_eq!(sm["violations"], 0);
    let crates_json = crates.to_string();
    assert!(
        !crates_json.contains("frr-ingest"),
        "report must list no dev-dependency edge to frr-ingest: {crates_json}"
    );
    assert!(
        rep34.is_empty(),
        "no dev-dependency edge or spurious rule-34 report expected: {rep34:?}"
    );
}

/// BD-0102. Exercise the shipped selections. An unbuilt leaf cannot count
/// as passing, and a parser hidden behind another leaf is still upstream.
#[test]
fn closure_rule34_parser_free() {
    let (code, _, lines) = run_plan_check(&[]);
    let crates = &summary(&lines)["facts"]["r7"]["rule34"]["crates"];
    assert_eq!(
        code,
        Some(0),
        "workspace violations: {:?}",
        violations_of(&lines, "plan-check/rule-34")
    );
    assert_eq!(crates["workspace_checked"], true);
    for name in ["frr-assets", "frr-degrade"] {
        let present: Vec<_> = crates["present_checked"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["package"] == name)
            .collect();
        let absent = crates["absent_reported"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["package"] == name)
            .count();
        eprintln!("{name}: checked {present:?}, absent {absent}");
        if name == "frr-degrade" && !root().join("crates/frr-degrade/Cargo.toml").exists() {
            assert!(present.is_empty());
            assert_eq!(absent, 1);
            continue;
        }
        assert_eq!(absent, 0);
        assert!(!present.is_empty());
        for row in present {
            assert_eq!(row["passed"], true);
            let closure = row["workspace_closure"].as_array().unwrap();
            assert!(closure.iter().any(|x| x == "frr-net-schema"));
            assert!(!closure.iter().any(|x| x == "frr-net" || x == "frr-ingest"));
        }
    }

    let ws = write_workspace(
        "section-gang-parser",
        &[
            ("frr-net-schema", "", false),
            ("frr-ingest", "", false),
            ("frr-net", "", false),
            (
                "frr-assets",
                r#"[dependencies]
frr-net-schema = { path = "../frr-net-schema" }
[build-dependencies]
parser = { package = "frr-ingest", path = "../frr-ingest" }
"#,
                true,
            ),
            (
                "frr-degrade",
                r#"[dependencies]
frr-assets = { path = "../frr-assets" }
frr-net = { path = "../frr-net" }
"#,
                false,
            ),
        ],
    );
    let (code, _, lines) = run_plan_check(&["--workspace", s(&ws)]);
    let hits = violations_of(&lines, "plan-check/rule-34");
    eprintln!("Section Gang parser and ledger plants: {hits:?}");
    assert_eq!(code, Some(3));
    for (name, bad) in [
        ("frr-assets", "frr-ingest"),
        ("frr-degrade", "frr-ingest"),
        ("frr-degrade", "frr-net"),
    ] {
        assert!(
            hits.iter().any(|v| {
                let detail = v["detail"].as_str().unwrap();
                v["subject"] == format!("BD-0331 ({name})")
                    && detail.contains(&format!("forbidden crate {bad} "))
                    && (bad != "frr-ingest"
                        || (detail.contains("via build dependency")
                            && detail.contains("frr-assets")))
            }),
            "missing {name} -> {bad} in {hits:?}"
        );
    }
}

//! BD-0003.6 cases 1–12: `cargo xtask plan-check` running
//! `tools/plan-check/plan_check.py` on the committed plan. Cases 1–8 and 12
//! use the checker's `--selftest` plants (graph edits with the derived
//! statements regenerated, so exactly one rule can fail); case 9 also patches
//! copies of the plan text here, independently of the checker's plant list.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// (exit code, stdout bytes, parsed JSON lines).
fn xtask(args: &[&str]) -> (Option<i32>, Vec<u8>, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask");
    eprintln!("{}", String::from_utf8_lossy(&o.stderr));
    let lines = String::from_utf8(o.stdout.clone())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    (o.status.code(), o.stdout, lines)
}

/// Runs one plant; asserts it fails exactly `rule` and that a violation's
/// text contains `needle`.
fn plant(name: &str, rule: u32, needle: &str) {
    let (code, _, lines) = xtask(&["--selftest", name]);
    let p = &lines[0];
    eprintln!("{p}");
    assert_eq!(p["plant"], name);
    assert_eq!(
        p["failed"],
        serde_json::json!([format!("plan-check/rule-{rule}")]),
        "{p}"
    );
    assert_eq!(p["pass"], true, "{p}");
    assert!(
        p["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains(needle)),
        "{needle:?} not in {p}"
    );
    assert_eq!(lines.last().unwrap()["exit"], 0);
    assert_eq!(code, Some(0));
}

fn rules_of(lines: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = lines
        .iter()
        .filter_map(|l| l["rule"].as_str().map(str::to_string))
        .collect();
    v.dedup();
    v
}

/// Case 1.
#[test]
fn rule1_unknown_predecessor() {
    plant("rule1_unknown_predecessor", 1, "depends on unknown BD-9999");
}

#[test]
fn rule1_two_bead_cycle() {
    plant(
        "rule1_two_bead_cycle",
        1,
        "cycle BD-0003 -> BD-0002 -> BD-0003",
    );
}

/// Case 2.
#[test]
fn rule2_second_root() {
    plant("rule2_second_root", 2, "'BD-0005'");
}

/// Case 3.
#[test]
fn rule3_orphan_wp() {
    plant("rule3_orphan_wp", 3, "orphan WP(s) ['WP-68']");
}

/// Case 4: an exit review with a branch ancestor.
#[test]
fn rule4_exit_review_branch_ancestor() {
    plant(
        "rule4_exit_review_branch_ancestor",
        4,
        "WP-46: exit review has optional-branch ancestor(s) ['WP-45']",
    );
}

/// Case 4: with partner, MXN upstream and Rail Mill work removed, the M6
/// exit keeps its whole closure and the three qualifications are withheld.
#[test]
fn rule4_feasible_without_branches() {
    let (code, _, lines) = xtask(&[]);
    assert_eq!(code, Some(0));
    let r = &lines.last().unwrap()["facts"]["rule4_reduced"];
    assert_eq!(r["optional_wps"], serde_json::json!([45, 53, 59, 60, 61]));
    assert_eq!(r["m6_exit"], "BD-0263");
    assert_eq!(r["exits_intact"], true);
    assert_eq!(
        r["withheld"],
        serde_json::json!(["BD-0241", "BD-0254", "BD-0255"])
    );
    assert!(r["m6_closure"].as_u64().unwrap() > 300, "{r}");
}

/// Case 5.
#[test]
fn rule5_consumer_earlier_table() {
    plant(
        "rule5_consumer_earlier_table",
        5,
        "in §45 table 0 depends on BD-",
    );
}

#[test]
fn rule5_bd0001_in_m2() {
    plant(
        "rule5_bd0001_in_m2",
        5,
        "BD-0001: sits in §45 table 2 outside WP-01's milestone span [0]",
    );
}

/// Case 6.
#[test]
fn rule6_missing_mapped_edge() {
    plant(
        "rule6_missing_mapped_edge",
        6,
        "WP-02 → WP-05: no direct producer-to-consumer bead edge",
    );
}

#[test]
fn rule6_advisory_as_blocker() {
    plant(
        "rule6_advisory_as_blocker",
        6,
        "WP-36 → WP-37: advisory edge exported as a bead blocker",
    );
}

/// Case 7.
#[test]
fn rule7_map_producer_missing() {
    plant("rule7_map_producer_missing", 7, "§45.1 map producer BD-");
}

/// Case 8.
#[test]
fn rule17_dangling_bead() {
    plant("rule17_dangling_bead", 17, "'BD-0405'], the named leaves");
}

#[test]
fn rule18_two_owners() {
    plant("rule18_two_owners", 18, ", WP-02");
}

#[test]
fn rule19_non_ancestor_dep() {
    plant(
        "rule19_non_ancestor_dep",
        19,
        "BD-0002: (WP-01) depends on BD-0007 of WP-02",
    );
}

/// Case 9: the five planted texts, through `--selftest` and as patched plan
/// files the checker reads in its normal mode.
#[test]
fn rule29_32_38_planted_texts() {
    plant(
        "rule29_wp16_without_wp15",
        29,
        "WP-16: §44.3 lists ← [3], §44.2 has [3, 15]",
    );
    plant("rule30_bead_count_999", 30, "states '999', computed '404'");
    plant(
        "rule31_next_free_bd0001",
        31,
        "stated ['BD-0001'], computed BD-0405",
    );
    plant(
        "rule32_wp15_names_bd0296",
        32,
        "M2 for BD-0296: the bead belongs to WP-38",
    );
    plant(
        "rule38_wp66_widened_to_bd0373",
        38,
        "BD-0373: (M3) depends on BD-0372 (M4)",
    );
    let text = fs::read_to_string(root().join(xtask::plan_check::PLAN)).unwrap();
    let cases: [(&str, &str, &str, u32); 5] = [
        ("L9 ", "WP-16 ← 03,15", "WP-16 ← 03", 29),
        ("| Beads |", "| Beads | 404 |", "| Beads | 999 |", 30),
        (
            "**Beads added after",
            "next free number is BD-0405",
            "next free number is BD-0001",
            31,
        ),
        ("| WP-15 |", "M2 for BD-0291", "M2 for BD-0296", 32),
        (
            "| WP-66 |",
            "M3 for BD-0370 and BD-0371",
            "M3 for BD-0370, BD-0371 and BD-0373",
            38,
        ),
    ];
    for (k, (prefix, old, new, rule)) in cases.into_iter().enumerate() {
        let planted = patch(&text, prefix, old, new);
        let p = scratch(&format!("text-{k}.md"));
        fs::write(&p, planted).unwrap();
        let (code, _, lines) = xtask(&["--plan", p.to_str().unwrap()]);
        assert_eq!(code, Some(3), "rule {rule}");
        assert_eq!(
            rules_of(&lines),
            [format!("plan-check/rule-{rule}")],
            "rule {rule}"
        );
        assert!(lines[0]["alias"].is_string() && lines[0]["title"].is_string());
    }
}

fn patch(text: &str, prefix: &str, old: &str, new: &str) -> String {
    let mut hit = 0;
    let out: Vec<String> = text
        .split('\n')
        .map(|l| {
            if l.starts_with(prefix) && l.contains(old) {
                hit += 1;
                l.replacen(old, new, 1)
            } else {
                l.to_string()
            }
        })
        .collect();
    assert_eq!(hit, 1, "{prefix} / {old}");
    out.join("\n")
}

fn scratch(name: &str) -> PathBuf {
    let d =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("plan-check-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Case 10: the committed round-7 plan passes with the known answers. The
/// owned count is 62, not the 60 that §44.4 rule 18 and §45.7 state: the
/// committed §35.1 crate map lists `frr-track` and `frr-fatigue` as crates,
/// which the planning spine §8 the round-1 prototype read did not.
#[test]
fn graph_rules_clean_r7() {
    let (code, _, lines) = xtask(&[]);
    assert_eq!(lines.len(), 1, "no violations: {lines:?}");
    let s = &lines[0];
    assert_eq!(code, Some(0));
    assert_eq!(s["check"], "plan-check");
    assert_eq!(s["violations"], 0);
    assert_eq!(s["exit"], 0);
    // No rule of this child reports anything on the committed plan; the
    // reported items there are BD-0003.7's (rules 10, 11 and 33),
    // BD-0003.8's (rules 22 and 23) and BD-0333.3's (rules 34 and 35).
    let rep = s["reported"].as_array().unwrap();
    assert!(
        rep.iter().all(|r| [
            "plan-check/rule-10",
            "plan-check/rule-11",
            "plan-check/rule-22",
            "plan-check/rule-23",
            "plan-check/rule-33",
            "plan-check/rule-34",
            "plan-check/rule-35"
        ]
        .contains(&r["rule"].as_str().unwrap())),
        "{rep:?}"
    );
    // This child's rules run (later children add theirs: 15 and 16 from BD-0003.9).
    let ran = s["rules"].as_array().unwrap();
    for n in [1, 2, 3, 4, 5, 6, 7, 17, 18, 19, 29, 30, 31, 32, 38] {
        assert!(
            ran.contains(&serde_json::json!(format!("plan-check/rule-{n}"))),
            "rule {n} not run"
        );
    }
    let f = &s["facts"];
    let expect = serde_json::json!({
        "wps": 67, "wp_edges": 213, "advisory": ["WP-36 -> WP-37"],
        "beads": 404, "bead_edges": 938,
        "wp_roots": ["WP-01"], "bead_roots": ["BD-0001"],
        "wp_sinks": ["WP-53", "WP-60", "WP-61", "WP-65"],
        "bead_leaves": ["BD-0241", "BD-0254", "BD-0255", "BD-0263"],
        "types": "209 / 102 / 88 / 3 / 2", "priorities": "268 / 119 / 17",
        "wp_levels": 28, "wp_chain": 29, "bead_chain": 55, "next_free": "BD-0405",
        "map_rows": 45, "owned": 62, "multi_milestone_wps": 18, "exceptions": 11, "exception_beads": 11,
    });
    for (k, v) in expect.as_object().unwrap() {
        assert_eq!(&f[k], v, "fact {k}");
    }
}

/// Case 11: two runs, byte-identical; `--out` holds the same bytes.
#[test]
fn plan_check_output_stable() {
    let out = scratch("stable.jsonl");
    let (_, a, _) = xtask(&["--out", out.to_str().unwrap()]);
    let (_, b, _) = xtask(&[]);
    assert_eq!(a, b);
    assert_eq!(fs::read(&out).unwrap(), a);
    let (_, c, _) = xtask(&["--selftest"]);
    let (_, d, _) = xtask(&["--selftest"]);
    assert_eq!(c, d);
}

/// Case 12: a report-only item (an edge into a WP that owns no bead yet) is
/// printed under `reported` and fails nothing. Rule 22's terse-row reports
/// (BD-0003.8) use the same channel.
#[test]
fn reported_not_failing() {
    let (code, _, lines) = xtask(&["--selftest", "reported_wp_without_beads"]);
    let p = &lines[0];
    assert_eq!(p["failed"], serde_json::json!([]), "{p}");
    // Two rule-6 items (the edges into and out of the planted empty WP);
    // the other reported items are the committed plan's own (rules 10, 11, 33).
    assert_eq!(p["reported_by_rule"]["plan-check/rule-6"], 2, "{p}");
    assert_eq!(p["pass"], true);
    assert_eq!(code, Some(0));
}

/// `--selftest` requires exactly the expected rule: a plan that already has
/// a rule-31 defect makes the rule-30 plant fail two rules, which is a
/// selftest failure, not a pass.
#[test]
fn selftest_requires_exactly_the_expected_rule() {
    let text = fs::read_to_string(root().join(xtask::plan_check::PLAN)).unwrap();
    let p = scratch("two-defects.md");
    fs::write(
        &p,
        patch(
            &text,
            "**Beads added after",
            "next free number is BD-0405",
            "next free number is BD-0001",
        ),
    )
    .unwrap();
    let (code, _, lines) = xtask(&[
        "--plan",
        p.to_str().unwrap(),
        "--selftest",
        "rule30_bead_count_999",
    ]);
    let r = &lines[0];
    assert_eq!(
        r["failed"],
        serde_json::json!(["plan-check/rule-30", "plan-check/rule-31"]),
        "{r}"
    );
    assert_eq!(r["pass"], false);
    assert_eq!(code, Some(3));
}

/// Every rule of this child has a registered plant, and an unknown plant or
/// a missing plan is a usage error (exit 2).
#[test]
fn plants_cover_the_rules_and_usage_errors() {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["plan-check", "--repo"])
        .arg(root())
        .arg("--list-plants")
        .output()
        .unwrap();
    let list = String::from_utf8(o.stdout).unwrap();
    for n in [1, 2, 3, 4, 5, 6, 7, 17, 18, 19, 29, 30, 31, 32, 38] {
        assert!(
            list.contains(&format!("\tplan-check/rule-{n}\n")),
            "no plant for rule {n}"
        );
    }
    assert_eq!(xtask(&["--selftest", "no_such_plant"]).0, Some(2));
    assert_eq!(xtask(&["--plan", "no/such/plan.md"]).0, Some(2));
}

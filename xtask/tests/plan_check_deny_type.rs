//! BD-0003.9 cases 1–10: plan-check rule 15 (the App. B.5/B.6 deny-list)
//! and rule 16 (the Rust-block type lint), through `cargo xtask plan-check`.
//! Cases 1–9 run the checker's `--selftest` plants; cases 1 and 9 are also
//! applied here as patched plan files, independently of the plant list.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn xtask(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask");
    eprintln!("{}", String::from_utf8_lossy(&o.stderr));
    let lines = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    (o.status.code(), lines)
}

/// One plant: the failing rules must be exactly `failed`, the plant must
/// pass, and when `needle` is given a violation must contain it.
fn plant(name: &str, failed: &[&str], needle: Option<&str>) -> Value {
    let (code, lines) = xtask(&["--selftest", name]);
    let p = lines[0].clone();
    eprintln!("{p}");
    assert_eq!(p["plant"], name);
    assert_eq!(p["failed"], json!(failed), "{p}");
    assert_eq!(p["pass"], true, "{p}");
    if let Some(n) = needle {
        assert!(
            p["violations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str().unwrap().contains(n)),
            "{n:?} not in {p}"
        );
    } else {
        assert_eq!(p["violations"], json!([]), "{p}");
    }
    assert_eq!(code, Some(0));
    p
}

fn patched(name: &str, edits: &[(&str, &str, &str)]) -> PathBuf {
    let mut text = fs::read_to_string(root().join(xtask::plan_check::PLAN)).unwrap();
    for (prefix, old, new) in edits {
        let mut hit = 0;
        text = text
            .split('\n')
            .map(|l| {
                if l.starts_with(prefix) && l.contains(old) {
                    hit += 1;
                    l.replacen(old, new, 1)
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(hit, 1, "{prefix} / {old}");
    }
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("plan-check-dt-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let p = d.join(name);
    fs::write(&p, text).unwrap();
    p
}

fn rules(lines: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = lines
        .iter()
        .filter_map(|l| l["rule"].as_str().map(str::to_string))
        .collect();
    v.dedup();
    v
}

const R15: &str = "plan-check/rule-15";
const R16: &str = "plan-check/rule-16";
const BETS: &str = "## 2. Bets, each with its falsifier";

/// Case 1: RC-706, tombstoned by App. B.6, written as a live code (inside a
/// parenthesis that is not a was-note).
#[test]
fn rule15_tombstone_as_current() {
    plant(
        "rule15_tombstone_as_current",
        &[R15],
        Some("RC-706 is tombstoned"),
    );
    let p = patched(
        "tombstone.md",
        &[(
            BETS,
            BETS,
            &format!("{BETS}\n\nThe crew deadline stays private (RC-706) in this sketch."),
        )],
    );
    let (code, lines) = xtask(&["--plan", p.to_str().unwrap()]);
    assert_eq!(code, Some(3));
    assert_eq!(rules(&lines), [R15]);
    assert!(
        lines[0]["detail"]
            .as_str()
            .unwrap()
            .starts_with("RC-706 is tombstoned"),
        "{}",
        lines[0]
    );
}

/// Case 2.
#[test]
fn rule15_b5_old_id_as_current() {
    plant(
        "rule15_b5_old_id_as_current",
        &[R15],
        Some("G-NET-BORDER is an App. B.5 old ID"),
    );
}

/// Case 3.
#[test]
fn rule15_was_note_allowed() {
    assert_eq!(
        plant("rule15_was_note_allowed", &[], None)["expect"],
        "was-note exempt"
    );
}

/// Case 4.
#[test]
fn rule15_historical_section_allowed() {
    assert_eq!(
        plant("rule15_historical_section_allowed", &[], None)["expect"],
        "historical record"
    );
}

/// Case 5: a B.5 "same ID" entry (the B-file already used the plan ID) is
/// not deny-listed, so its live use passes.
#[test]
fn rule15_same_id_not_denied() {
    assert_eq!(
        plant("rule15_same_id_not_denied", &[], None)["expect"],
        "not deny-listed"
    );
}

/// Case 6.
#[test]
fn rule16_undefined_type() {
    plant(
        "rule16_undefined_type",
        &[R16],
        Some("defined by none: PlantedUndefinedType"),
    );
}

/// Case 7: an undefined `*Ref` is counted as opaque in its part, not failed.
#[test]
fn rule16_opaque_counted_separately() {
    assert_eq!(
        plant("rule16_opaque_counted_separately", &[], None)["expect"],
        "opaque, counted"
    );
}

/// Case 8.
#[test]
fn rule16_third_party_needs_admission() {
    plant(
        "rule16_third_party_needs_admission",
        &[R16],
        Some("SmolStr (smol_str) has no §34/§35 admission row"),
    );
}

/// Case 9: one more tombstone in App. B.6 is denied with no code change.
#[test]
fn denylist_loaded_from_appendix() {
    plant(
        "denylist_loaded_from_appendix",
        &[R15],
        Some("RC-999 is tombstoned"),
    );
    let p = patched(
        "new-tombstone.md",
        &[
            (
                "| RC-521 |",
                "RC-521 tombstoned → RC-730",
                "RC-521 tombstoned → RC-730; RC-998 tombstoned",
            ),
            (
                BETS,
                BETS,
                &format!("{BETS}\n\nThe sweep reports RC-998 to the caller."),
            ),
        ],
    );
    let (code, lines) = xtask(&["--plan", p.to_str().unwrap()]);
    assert_eq!(code, Some(3));
    assert_eq!(rules(&lines), [R15]);
    let s = lines.last().unwrap();
    assert_eq!(
        s["facts"]["denylist"],
        json!({"ids": 202, "b5_old": 198, "tombstones": 4})
    );
}

/// Case 10: the committed plan: no rule-15 hit, no undefined non-opaque
/// type, the deny-list of 198 B.5 old IDs plus 3 tombstones, and the
/// published opaque counts per part.
#[test]
fn deny_type_clean_r7() {
    let (code, lines) = xtask(&[]);
    assert_eq!(code, Some(0));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let f = &lines[0]["facts"];
    assert_eq!(
        f["denylist"],
        json!({"ids": 201, "b5_old": 198, "tombstones": 3})
    );
    assert_eq!(
        f["opaque_by_part"],
        json!({"D1": 0, "D2": 81, "D3": 68, "D4": 65, "D5": 113, "D6": 83, "D7": 158, "D8": 89, "D9": 60,
               "D10a": 18, "D10b": 0, "D11": 0})
    );
    let r = lines[0]["rules"].as_array().unwrap();
    assert!(r.contains(&json!(R15)) && r.contains(&json!(R16)));
}

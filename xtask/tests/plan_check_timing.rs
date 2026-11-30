//! BD-0003.8 cases 1–11: plan-check's timing and register rules (13
//! milestone and checkpoint order, 14 register index, 20 M1 exit set, 22
//! acceptance criterion, 23 decision-kind dated filers, 26 exit sets and
//! filers, 27 gate timing, 28 gate decision clause), through `cargo xtask
//! plan-check`. Plants are the checker's `--selftest` entries; each must
//! fail exactly its rule (or, for the controls, nothing).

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

fn rule(n: u32) -> String {
    format!("plan-check/rule-{n}")
}

/// One plant: the failing rules must be exactly `failed`, the plant must
/// pass, and each needle must appear in one of its violations.
fn plant(name: &str, failed: &[&str], needles: &[&str]) -> Value {
    let (code, lines) = xtask(&["--selftest", name]);
    let p = lines[0].clone();
    eprintln!("{p}");
    assert_eq!(p["plant"], name);
    assert_eq!(p["failed"], json!(failed), "{p}");
    assert_eq!(p["pass"], true, "{p}");
    let v: Vec<&str> = p["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    for n in needles {
        assert!(v.iter().any(|x| x.contains(n)), "{n:?} not in {v:?}");
    }
    if failed.is_empty() {
        assert!(v.is_empty(), "{v:?}");
    }
    assert_eq!(code, Some(0));
    p
}

/// Case 1a: an M3 bead consuming an M4 bead of the same §45 table (the WP
/// edge added with it). The spec's BD-0002 ← BD-0263 closes a cycle and is
/// rule 5's table order (BD-0003.6), so rule 13 owns the windows inside a
/// table.
#[test]
fn rule13_later_window_producer() {
    plant(
        "rule13_later_window_producer",
        &[&rule(13)],
        &[
            "in the M3 window depends on BD-",
            "in the later M4 window (both in §45 table 3)",
        ],
    );
}

/// Case 1b: KILL-FA-2's month-12 MXN disposition filed by BD-0255, which
/// waits on M3/M4 work. Rule 13 fails it once; rules 23 and 27 report the
/// same checkpoint instead of failing it again.
#[test]
fn rule13_mxn_disposition_on_bd0255() {
    let p = plant(
        "rule13_mxn_disposition_on_bd0255",
        &[&rule(13)],
        &[
            "KILL-FA-2: line",
            "checkpoint 2027-11-30: filer BD-0255 has ancestor(s) available only after the cutoff",
        ],
    );
    // the committed plan's three capacity notes plus this checkpoint
    assert_eq!(p["reported_by_rule"][rule(23)], 4, "{p}");
    assert_eq!(p["reported_by_rule"][rule(27)], 1, "{p}");
}

/// Case 2.
#[test]
fn rule14_wrong_filer_gate_kern3() {
    plant(
        "rule14_wrong_filer_gate_kern3",
        &[&rule(14)],
        &[
            "GATE-KERN-3: line",
            "filing-bead cell [BD-0120] differs from the gate beads that file it [BD-0119]",
        ],
    );
}

/// Case 3.
#[test]
fn rule20_gate_econ7_dropped() {
    plant(
        "rule20_gate_econ7_dropped",
        &[&rule(20)],
        &["GATE-ECON-7: filed by BD-0146 in BD-0176's closure but not listed in §43.6"],
    );
}

/// Case 4: the six round-3 acceptance texts each fail rule 22 (BD-0232's
/// keeps the FX checks it runs, which rule 10 reads); a terse task row is
/// reported, not failed.
#[test]
fn rule22_round3_texts() {
    for (bead, ty) in [
        (153, "task"),
        (178, "task"),
        (193, "gate"),
        (232, "gate"),
        (236, "gate"),
        (266, "gate"),
    ] {
        plant(
            &format!("rule22_round3_bd{bead:04}"),
            &[&rule(22)],
            &[&format!("BD-{bead:04}: ({ty}) no checkable criterion")],
        );
    }
}

#[test]
fn rule22_terse_task_reported() {
    let p = plant("rule22_terse_task_reported", &[], &[]);
    assert_eq!(p["expect"], "terse row reported");
    assert_eq!(p["reported_by_rule"][rule(22)], 31, "{p}");
}

/// Case 5: KILL-AUTH-SHADOW's month-18 disposition waiting on BD-0276
/// fails; GATE-HARN-1's capacity note (a pass/fail gate needing undated M0
/// work) is reported.
#[test]
fn rule23_bd0292_waits_on_bd0276() {
    plant(
        "rule23_bd0292_waits_on_bd0276",
        &[&rule(23)],
        &[
            "KILL-AUTH-SHADOW: line",
            "dated filer BD-0292 waits on BD-0276 (undated",
        ],
    );
}

#[test]
fn rule23_capacity_note_reported() {
    let p = plant("rule23_capacity_note_reported", &[], &[]);
    assert_eq!(p["expect"], "capacity note reported");
}

/// Case 6.
#[test]
fn rule26_planted_exit_gate() {
    plant(
        "rule26_planted_exit_gate",
        &[&rule(26)],
        &["GATE-PLANTED-EXIT: M2 exit (§43.7) lists it, but no gate bead in BD-0224's closure"],
    );
}

/// Case 7: a full M1 gate (register row, filer title, §43.6 listing)
/// whose When says "Before M1".
#[test]
fn rule27_planted_timing() {
    plant(
        "rule27_planted_timing",
        &[&rule(27)],
        &[
            "GATE-PLANTED-TIMING: line",
            "says before M1, but its filers are BD-0099 M1",
        ],
    );
}

/// Case 8: rule 22 accepts "not before" as a criterion; rule 28 asks for a
/// decision.
#[test]
fn rule28_bd0223_reduced() {
    plant(
        "rule28_bd0223_reduced",
        &[&rule(28)],
        &[
            "BD-0223: (gate: GATE-NET-LRS, GATE-NET-IDFREEZE) no pass/fail",
            "IDFREEZE not before M2",
        ],
    );
}

fn clean() -> Value {
    let (code, lines) = xtask(&[]);
    assert_eq!(code, Some(0));
    assert_eq!(lines.len(), 1, "{lines:?}");
    lines[0].clone()
}

/// Case 9: the calendar comes from §43.2's table.
#[test]
fn calendar_matches_43_2() {
    let s = clean();
    assert_eq!(
        s["facts"]["timing"]["calendar"],
        json!({
            "Week 0": ["2026-11-27", "2026-12-31"],
            "M0": ["2026-12-01", "2027-02-28"],
            "M1": ["2027-03-01", "2027-05-31"],
            "M2": ["2027-06-01", "2027-11-30"],
            "M3": ["2027-12-01", "2028-05-31"],
            "M4": ["2028-06-01", "2028-11-30"],
            "M5": ["2028-12-01", "2029-05-31"],
            "M6": ["2029-06-01", "2029-11-30"],
            "M-P": null
        })
    );
}

/// Case 10: a criterion that sits only inside a "(was …)" note or after a
/// round marker does not count; the same words outside history do.
#[test]
fn history_notes_ignored() {
    plant(
        "rule22_history_notes_ignored",
        &[&rule(22)],
        &["BD-0266: (gate) no checkable criterion: Records reviewed (r4; was"],
    );
    let p = plant("rule22_criterion_outside_history", &[], &[]);
    assert_eq!(p["expect"], "criterion kept");
}

/// Case 11: the committed plan passes with the published known answers;
/// rule 22's terse rows and rule 23's capacity notes are reported, not
/// failed.
#[test]
fn timing_rules_clean_r7() {
    let s = clean();
    assert_eq!(s["violations"], 0);
    for n in [13, 14, 20, 22, 23, 26, 27, 28] {
        assert!(
            s["rules"].as_array().unwrap().contains(&json!(rule(n))),
            "rule {n}"
        );
    }
    let t = &s["facts"]["timing"];
    let mut t = t.clone();
    t.as_object_mut().unwrap().remove("calendar");
    assert_eq!(
        t,
        json!({
            "dated_cells": 7,
            "register": {"register_rows": 259, "register_ids": 258, "evaluation_notes": 1, "open_rows": 179,
                         "indexed_by_was": ["KILL-LLM-OPS"]},
            "m1_exit": {"listed": 55, "filed": 55},
            "acceptance": {"beads": 404, "terse": 30},
            "dated_pairs": 7,
            "exit_sets": {"M0": [11, 11], "M1": [55, 55], "M2": [43, 43], "M3": [19, 19], "M4": [6, 6],
                          "M6": [5, 5]},
            "timed_rows": 142,
            "gate_beads": 88
        })
    );
    let rep = s["reported"].as_array().unwrap();
    let of = |n: u32| -> Vec<String> {
        rep.iter()
            .filter(|r| r["rule"] == rule(n))
            .map(|r| {
                format!(
                    "{} {}",
                    r["subject"].as_str().unwrap(),
                    r["detail"].as_str().unwrap()
                )
            })
            .collect()
    };
    assert_eq!(of(22).len(), 30);
    assert!(
        of(22).iter().all(|r| r.contains(" row: (")),
        "{:#?}",
        of(22)
    );
    let r23 = of(23);
    assert_eq!(r23.len(), 3, "{r23:#?}");
    for (g, f) in [
        ("GATE-SRC-EP724-ARCHIVE", "BD-0011"),
        ("GATE-HARN-1", "BD-0293"),
        ("GATE-SRC-EP724-XWALK", "BD-0035"),
    ] {
        assert!(
            r23.iter()
                .any(|r| r.starts_with(g) && r.contains(&format!("pass/fail filer {f}"))),
            "{g} {f} not in {r23:#?}"
        );
    }
    for n in [13, 14, 20, 26, 27, 28] {
        assert!(of(n).is_empty(), "rule {n}: {:#?}", of(n));
    }
}

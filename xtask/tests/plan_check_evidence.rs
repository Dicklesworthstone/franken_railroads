//! BD-0003.7 cases 1–12: plan-check's evidence rules (8 verification
//! inputs, 9 gate filing, 10 gate evidence, 11 PO coverage, 12 and 24
//! producer closure and map, 25 producer candidates, 33 source coverage),
//! through `cargo xtask plan-check`. Plants are the checker's `--selftest`
//! entries; each must fail exactly its rule (or, for the controls, nothing).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn xtask(args: &[&str]) -> (Option<i32>, Vec<Value>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask");
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    eprintln!("{err}");
    let lines = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    (o.status.code(), lines, err)
}

/// One plant: the failing rules must be exactly `failed`, the plant must
/// pass, and each needle must appear in one of its violations.
fn plant(name: &str, failed: &[&str], needles: &[&str]) -> Value {
    let (code, lines, _) = xtask(&["--selftest", name]);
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

fn rule(n: u32) -> String {
    format!("plan-check/rule-{n}")
}

/// Case 1: PO-YC-8's prover BD-0157 without the Rule Book fixture producer
/// BD-0090 (the round-3 state).
#[test]
fn rule8_bd0157_without_bd0090() {
    plant(
        "rule8_bd0157_without_bd0090",
        &[&rule(8)],
        &["BD-0157: proves PO-YC-8 without producer(s) BD-0090"],
    );
}

/// Case 2: BD-0046's "(drain … part)" claim passes against the drain row
/// while the slice row names a producer BD-0046 cannot see (the control);
/// BD-0080's claim rewritten as the drain part fails, since BD-0044 is not
/// in its closure.
#[test]
fn rule8_part_claim_uses_part_row() {
    assert_eq!(
        plant("rule8_part_claim_uses_part_row", &[], &[])["expect"],
        "drain row only"
    );
    plant(
        "rule8_part_claim_other_row",
        &[&rule(8)],
        &["BD-0080: proves PO-RT-1 (drain part) without producer(s) BD-0044"],
    );
}

/// Case 3.
#[test]
fn rule9_closed_gate_no_filer() {
    plant(
        "rule9_closed_gate_no_filer",
        &[&rule(9)],
        &["WP-01: GATE-PLANTED-1 is listed as closed but no WP-01 gate bead files it"],
    );
}

/// Case 4: GATE-KERN-3's filer without its PO-KERN-19 prover; GATE-KERN-1's
/// M1 filer without BD-0118's T-KERN-1 run.
#[test]
fn rule10_gate_kern3_without_po_kern19() {
    plant(
        "rule10_gate_kern3_without_po_kern19",
        &[&rule(10)],
        &["GATE-KERN-3", "filed by BD-0119, needs PO-KERN-19"],
    );
}

#[test]
fn rule10_gate_kern1_without_t_kern1() {
    plant(
        "rule10_gate_kern1_without_t_kern1",
        &[&rule(10)],
        &["GATE-KERN-1", "filed by BD-0120, names T-KERN-1"],
    );
}

/// Case 5: a dated filer whose runner is available by its cutoff passes
/// (reported); the same filer with the cutoff before the runner's
/// availability fails.
#[test]
fn rule10_dated_filer_runner_by_cutoff() {
    assert_eq!(
        plant("rule10_dated_filer_runner_by_cutoff", &[], &[])["expect"],
        "runner by cutoff"
    );
    plant(
        "rule10_dated_filer_runner_after_cutoff",
        &[&rule(10)],
        &["filed by BD-0120, names T-KERN-1", "nor available by"],
    );
}

/// Case 6.
#[test]
fn rule11_undefined_po() {
    plant(
        "rule11_undefined_po",
        &[&rule(11)],
        &["PO-PLANT-1: proved by BD-0117 but has no definition row"],
    );
}

/// Case 7: BD-0095's acceptance names the yard step, built by BD-0100,
/// which is downstream.
#[test]
fn rule12_misplaced_witness() {
    plant(
        "rule12_misplaced_witness",
        &[&rule(12)],
        &[
            "BD-0095: misplaced witness",
            "built by BD-0100, which is downstream",
        ],
    );
}

/// Case 8.
#[test]
fn rule24_bd0095_mapped_to_bd0100() {
    plant(
        "rule24_bd0095_mapped_to_bd0100",
        &[&rule(24)],
        &[
            "BD-0095: line",
            "misplaced witness, producer BD-0100 is downstream",
        ],
    );
}

/// Case 9.
#[test]
fn rule25_nobuilder_module() {
    plant(
        "rule25_nobuilder_module",
        &[&rule(25)],
        &["frr-planted::nobuilder: named at line"],
    );
}

/// Case 10: the five rule-33 plants, each naming its part.
#[test]
fn rule33_source_coverage_plants() {
    for (name, needles) in [
        (
            "rule33_bd0189_no_path_to_bd0324",
            &["(a) GATE-YC-HOLD-01's named filer BD-0189 lacks BD-0324"][..],
        ),
        (
            "rule33_part_a",
            &["(a) building bead BD-0999 does not exist"][..],
        ),
        (
            "rule33_part_b",
            &["§11.4 parser NRWN: (b) the parser has no coverage-table row"][..],
        ),
        (
            "rule33_part_c",
            &["GATE-ECON-3: (c) names SRC-US-026", "BD-0324"][..],
        ),
        (
            "rule33_part_d",
            &[
                "GATE-ECON-3: (d) names SRC-US-063",
                "no bead in its filer closure",
            ][..],
        ),
    ] {
        plant(name, &[&rule(33)], needles);
    }
}

/// Case 11: an exemption without a stated reason is refused at load, in
/// either list.
#[test]
fn exemptions_are_data() {
    let src = fs::read_to_string(root().join("tools/plan-check/exemptions.json")).unwrap();
    let base: Value = serde_json::from_str(&src).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("plan-check-ev-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (list, field) in [("rule10_check", "reason"), ("rule33_owner_rows", "reason")] {
        let mut d = base.clone();
        let entry = &mut d[list][0];
        assert!(entry[field].as_str().is_some_and(|r| !r.is_empty()));
        entry.as_object_mut().unwrap().remove(field);
        let p = dir.join(format!("{list}.json"));
        fs::write(&p, serde_json::to_string(&d).unwrap()).unwrap();
        let (code, lines, err) = xtask(&["--exemptions", p.to_str().unwrap()]);
        assert_eq!(code, Some(2), "{err}");
        assert!(lines.is_empty());
        assert!(
            err.contains(&format!("{list}[0]")) && err.contains("states no reason"),
            "{err}"
        );
    }
    // The committed list loads, and each entry states its reason.
    for list in [
        "rule10_po",
        "rule10_check",
        "rule33_owner_rows",
        "rule33_gate_prefix",
        "rule33_roles",
    ] {
        for e in base[list].as_array().unwrap() {
            assert!(e["reason"].as_str().is_some_and(|r| r.len() > 20), "{e}");
        }
    }
}

/// Case 12: the committed plan passes with the known answers and prints
/// the rule-10 reported items apart from failures.
#[test]
fn evidence_rules_clean_r7() {
    let (code, lines, _) = xtask(&[]);
    assert_eq!(code, Some(0));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let s = &lines[0];
    assert_eq!(s["violations"], 0);
    for n in [8, 9, 10, 11, 12, 24, 25, 33] {
        assert!(s["rules"].as_array().unwrap().contains(&json!(rule(n))));
    }
    assert_eq!(
        s["facts"]["evidence"],
        json!({
            "verification_map": {"map_rows": 38, "pos": 31},
            "gate_check_pairs": 52,
            "pos": {"defined": 310, "proved": 310, "part_only": 12},
            "acceptance_producer_pairs": 8,
            "producer_map": {"bead_pairs": 62, "consumers": 39, "artifacts": 31, "artifact_rows": 19},
            "named_modules": {"named": 65, "with_builder": 65},
            "source_coverage": {"rows": 18, "covered_sources": 52}
        })
    );
    let rep: Vec<String> = s["reported"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["rule"] == rule(10))
        .map(|r| {
            format!(
                "{} {}",
                r["subject"].as_str().unwrap(),
                r["detail"].as_str().unwrap()
            )
        })
        .collect();
    for want in [
        "GATE-NET-CARRIER filed by BD-0042: PO-NET-13 only through the partial claim(s) of BD-0041",
        "GATE-NET-REPLAY filed by BD-0042: PO-NET-4 only through the partial claim(s) of BD-0041",
        "GATE-SRC-FREEZE filed by BD-0031: PO-SRC-4 only through the partial claim(s)",
        "GATE-SRC-MIRROR filed by BD-0269: PO-SRC-11 only through the partial claim(s)",
        "GATE-SUITE-ONEASUP filed by BD-0215: PO-AUTH-10 exempt",
        "KILL-FA-3 line",
        "GATE-EPI-1 filed by BD-0071: PO-EPI-3 only through the partial claim(s) of BD-0070",
        "GATE-REG-2 filed by BD-0208: PO-EPI-3 only through the partial claim(s) of BD-0070, BD-0206",
    ] {
        assert!(
            rep.iter().any(|r| r.contains(want)),
            "{want:?} not in {rep:#?}"
        );
    }
}

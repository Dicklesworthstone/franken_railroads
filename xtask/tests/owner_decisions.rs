//! Unit and integration tests for `docs/delivery/owner_decisions.md` and
//! `xtask::owner_decisions` (`BD-0063`; plan §42.1–§42.2, §43.2, §43.14).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value as Json;
use xtask::owner_decisions::{CALENDAR_REL, RULE_OWNER_DECISIONS, check_file, check_text};
use xtask::registry::{self, EXIT_OK, Options as RegistryOptions};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn committed_calendar() -> String {
    let path = repo_root().join(CALENDAR_REL);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

fn replace_cell(text: &str, row_prefix: &str, col_idx: usize, new_val: &str) -> String {
    let mut replaced = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !replaced && trimmed.starts_with('|') && trimmed.contains(row_prefix) {
            let inner = &trimmed[1..trimmed.len() - 1];
            let mut cells: Vec<String> = inner.split('|').map(|c| c.trim().to_string()).collect();
            assert!(
                col_idx < cells.len(),
                "col_idx {col_idx} out of range ({}) for row `{row_prefix}`",
                cells.len()
            );
            cells[col_idx] = new_val.to_string();
            out.push(format!("| {} |", cells.join(" | ")));
            replaced = true;
        } else {
            out.push(line.to_string());
        }
    }
    assert!(replaced, "row `{row_prefix}` not found in calendar");
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

/// Test 1 (BD-0063): committed file has exactly 11 OD rows (`OD-01`..`OD-11`),
/// each with non-empty owner, commit-by date, blocks, default, decision-rule,
/// if-missed, status, and filed-by cells.
#[test]
fn owner_decisions_complete() {
    let repo = repo_root();
    let report = check_file(&repo, CALENDAR_REL, None).expect("read committed calendar");
    println!(
        "[owner_decisions_complete] od_rows={} external_rows={} violations={:?}",
        report.od_rows.len(),
        report.external_rows.len(),
        report.violations
    );
    assert!(
        report.violations.is_empty(),
        "committed calendar must have 0 violations, got: {:?}",
        report.violations
    );
    assert_eq!(report.od_rows.len(), 11);
    let ids: Vec<&str> = report.od_rows.iter().map(|r| r.od_id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "OD-01", "OD-02", "OD-03", "OD-04", "OD-05", "OD-06", "OD-07", "OD-08", "OD-09",
            "OD-10", "OD-11",
        ]
    );
    for row in &report.od_rows {
        assert!(!row.section.is_empty(), "{} missing section", row.od_id);
        assert!(!row.owner.is_empty(), "{} missing owner", row.od_id);
        assert!(!row.commit_by.is_empty(), "{} missing commit-by", row.od_id);
        assert!(!row.blocks.is_empty(), "{} missing blocks", row.od_id);
        assert!(
            !row.default_policy.is_empty(),
            "{} missing default",
            row.od_id
        );
        assert!(
            !row.decision_rule.is_empty(),
            "{} missing decision rule",
            row.od_id
        );
        assert!(!row.if_missed.is_empty(), "{} missing if-missed", row.od_id);
        assert!(
            !row.filing_bead.is_empty(),
            "{} missing filing bead",
            row.od_id
        );
    }
}

/// Test 2 (BD-0063): every commit-by date matches the §43.14 governing date,
/// and shifting any OD date off §43.14 fails the check.
#[test]
fn owner_decisions_dates_match_calendar() {
    let repo = repo_root();
    let report = check_file(&repo, CALENDAR_REL, None).expect("read calendar");
    assert!(report.violations.is_empty(), "{:?}", report.violations);

    let expected_dates = [
        ("OD-01", "2027-05-31"),
        ("OD-02", "2028-12-01"),
        ("OD-03", "2029-06-01"),
        ("OD-04", "2028-05-31"),
        ("OD-05", "2027-11-30"),
        ("OD-06", "2027-02-28"),
        ("OD-07", "2028-05-31"),
        ("OD-08", "2027-11-30"),
        ("OD-09", "2028-05-31"),
        ("OD-10", "2027-02-28"),
        ("OD-11", "2028-05-31"),
    ];
    for (id, date) in expected_dates {
        let row = report
            .od_rows
            .iter()
            .find(|r| r.od_id == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert!(
            row.commit_by.contains(date),
            "{id} commit-by `{}` must contain §43.14 date `{date}`",
            row.commit_by
        );
    }

    // Planted date drift on OD-08 (shifted off 2027-11-30) must fail.
    let drifted = replace_cell(&committed_calendar(), "| OD-08 ", 3, "By M3 (2028-05-31)");
    let r = check_text(&repo, CALENDAR_REL, &drifted, None);
    println!("[dates_match] drifted OD-08 violations={:?}", r.violations);
    assert!(
        r.violations
            .iter()
            .any(|v| v.rule == RULE_OWNER_DECISIONS && v.detail.contains("OD-08")),
        "drifted OD-08 date must fail: {:?}",
        r.violations
    );
}

/// Test 3 (BD-0063): every filing bead resolves in `.beads/issues.jsonl` and
/// its milestone window matches the commit-by date (`OD-02`/`OD-03`: milestone
/// immediately before). Planted defect: `OD-04` filed by `BD-0224` (M2, due M3)
/// must fail.
#[test]
fn owner_decisions_filer_resolves() {
    let repo = repo_root();
    let clean = check_file(&repo, CALENDAR_REL, None).expect("clean calendar");
    assert!(clean.violations.is_empty(), "{:?}", clean.violations);

    // Planted defect from spec: OD-04 filed by BD-0224 (M2, due M3 2028-05-31) -> fail.
    let wrong_ms = replace_cell(&committed_calendar(), "| OD-04 ", 9, "BD-0224 (M2 exit)");
    let r = check_text(&repo, CALENDAR_REL, &wrong_ms, None);
    println!(
        "[filer_resolves] OD-04->BD-0224 violations={:?}",
        r.violations
    );
    assert_eq!(
        r.violations.len(),
        1,
        "expected 1 violation: {:?}",
        r.violations
    );
    assert!(r.violations[0].detail.contains("OD-04"));
    assert!(r.violations[0].detail.contains("BD-0224"));

    // Planted defect: OD-02 (before 2028-12-01, M5 start) filed by BD-0242 (M3, too early) -> fail.
    let wrong_before = replace_cell(&committed_calendar(), "| OD-02 ", 9, "BD-0242 (M3 exit)");
    let r2 = check_text(&repo, CALENDAR_REL, &wrong_before, None);
    assert!(
        r2.violations
            .iter()
            .any(|v| v.detail.contains("OD-02") && v.detail.contains("immediately before")),
        "OD-02 filed by M3 instead of M4 must fail: {:?}",
        r2.violations
    );

    // Planted defect: nonexistent filing bead BD-9999 -> fail.
    let bogus = replace_cell(&committed_calendar(), "| OD-06 ", 9, "BD-9999");
    let r3 = check_text(&repo, CALENDAR_REL, &bogus, None);
    assert!(
        r3.violations
            .iter()
            .any(|v| v.detail.contains("BD-9999") && v.detail.contains("does not resolve")),
        "unresolvable bead BD-9999 must fail: {:?}",
        r3.violations
    );
}

/// Test 4 (BD-0063): all four §43.14 external dependency rows exist with
/// non-empty commit-by dates and resolvable filing beads.
#[test]
fn external_rows_complete() {
    let repo = repo_root();
    let report = check_file(&repo, CALENDAR_REL, None).expect("clean calendar");
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    assert_eq!(report.external_rows.len(), 4);
    for needle in ["GATE-DEC-2", "NS-3", "FD-FA-RAIL-1", "Schotsman"] {
        assert!(
            report
                .external_rows
                .iter()
                .any(|r| r.dependency.contains(needle)),
            "missing §43.14 external row `{needle}`"
        );
    }

    // Planted defect: remove FD-FA-RAIL-1 external row -> fail.
    let stripped: String = committed_calendar()
        .lines()
        .filter(|l| !l.contains("FD-FA-RAIL-1"))
        .collect::<Vec<_>>()
        .join("\n");
    let r = check_text(&repo, CALENDAR_REL, &stripped, None);
    assert!(
        r.violations
            .iter()
            .any(|v| v.detail.contains("FD-FA-RAIL-1")),
        "missing FD-FA-RAIL-1 external row must fail: {:?}",
        r.violations
    );
}

/// Test 5 (BD-0063): with `as_of = 2027-03-01`, `OD-06` still `Default governing`
/// with no record reference fails; with a record reference (and `OD-10` also
/// carrying its M0 record reference) passes.
#[test]
fn overdue_row_needs_record() {
    let repo = repo_root();
    let text = committed_calendar();

    // At 2027-03-01 (day after M0 exit 2027-02-28), OD-06 and OD-10 are overdue without record refs.
    let overdue = check_text(&repo, CALENDAR_REL, &text, Some("2027-03-01"));
    println!(
        "[overdue] at 2027-03-01 violations={:?}",
        overdue.violations
    );
    assert!(
        overdue
            .violations
            .iter()
            .any(|v| v.detail.contains("OD-06") && v.detail.contains("overdue")),
        "OD-06 overdue with no record reference must fail: {:?}",
        overdue.violations
    );
    assert!(
        overdue
            .violations
            .iter()
            .any(|v| v.detail.contains("OD-10") && v.detail.contains("overdue")),
        "OD-10 overdue with no record reference must fail: {:?}",
        overdue.violations
    );

    // Filing both M0 record references makes 2027-03-01 pass cleanly.
    let with_od06 = replace_cell(&text, "| OD-06 ", 10, "docs/delivery/uses/M0-exit/OD-06.md");
    let with_both = replace_cell(
        &with_od06,
        "| OD-10 ",
        10,
        "docs/delivery/uses/M0-exit/OD-10.md",
    );
    let clean = check_text(&repo, CALENDAR_REL, &with_both, Some("2027-03-01"));
    assert!(
        clean.violations.is_empty(),
        "OD-06 and OD-10 with filed record references must pass at 2027-03-01: {:?}",
        clean.violations
    );
}

/// Test 6 (BD-0063): all six named planted defects (plus head-of-file rule
/// omissions) are rejected. Removing `OD-07`'s date cell produces exactly 1
/// violation (matching BD-0064 step 7 predicate).
#[test]
fn planted_defects_rejected() {
    let repo = repo_root();
    let base = committed_calendar();

    // Plant 1: row with its date cell removed (OD-07 -> exact 1 violation for BD-0064 step 7).
    let p1 = replace_cell(&base, "| OD-07 ", 3, "");
    let r1 = check_text(&repo, CALENDAR_REL, &p1, None);
    println!("[plant 1] OD-07 date removed: {:?}", r1.violations);
    assert_eq!(
        r1.violations.len(),
        1,
        "removing OD-07's date must yield exactly 1 violation: {:?}",
        r1.violations
    );
    assert!(r1.violations[0].detail.contains("OD-07"));

    // Plant 2: duplicated OD-05 row.
    let od05_line = base
        .lines()
        .find(|l| l.starts_with("| OD-05 "))
        .expect("OD-05 line");
    let p2 = base.replacen(od05_line, &format!("{od05_line}\n{od05_line}"), 1);
    let r2 = check_text(&repo, CALENDAR_REL, &p2, None);
    println!("[plant 2] duplicated OD-05: {:?}", r2.violations);
    assert!(
        r2.violations
            .iter()
            .any(|v| v.detail.contains("duplicate row `OD-05`")),
        "duplicated OD-05 must fail: {:?}",
        r2.violations
    );

    // Plant 3: OD-02 date moved to "M5" with no ISO date.
    let p3 = replace_cell(&base, "| OD-02 ", 3, "M5");
    let r3 = check_text(&repo, CALENDAR_REL, &p3, None);
    println!("[plant 3] OD-02 date=\"M5\": {:?}", r3.violations);
    assert!(
        r3.violations
            .iter()
            .any(|v| v.detail.contains("OD-02") && v.detail.contains("no ISO date")),
        "OD-02 date `M5` without ISO date must fail: {:?}",
        r3.violations
    );

    // Plant 4: status `Decided` with no ADR reference (and empty `ADR-` stub).
    let p4 = replace_cell(&base, "| OD-01 ", 8, "Decided");
    let r4 = check_text(&repo, CALENDAR_REL, &p4, None);
    println!("[plant 4] Decided without ADR: {:?}", r4.violations);
    assert!(
        r4.violations
            .iter()
            .any(|v| v.detail.contains("OD-01") && v.detail.contains("ADR-")),
        "Decided without ADR reference must fail: {:?}",
        r4.violations
    );
    let p4b = replace_cell(&base, "| OD-01 ", 8, "Decided (ADR-)");
    let r4b = check_text(&repo, CALENDAR_REL, &p4b, None);
    assert!(
        r4b.violations
            .iter()
            .any(|v| v.detail.contains("OD-01") && v.detail.contains("ADR-")),
        "Decided (ADR-) stub without ID must fail: {:?}",
        r4b.violations
    );

    // Plant 5: default cell reading "pending".
    let p5 = replace_cell(&base, "| OD-08 ", 5, "pending");
    let r5 = check_text(&repo, CALENDAR_REL, &p5, None);
    println!("[plant 5] default=\"pending\": {:?}", r5.violations);
    assert!(
        r5.violations
            .iter()
            .any(|v| v.detail.contains("OD-08") && v.detail.contains("pending")),
        "default reading `pending` must fail: {:?}",
        r5.violations
    );

    // Plant 6: external row with no filing bead, plus duplicate external row.
    let p6 = replace_cell(&base, "| Named reviewers for NS-3", 4, "");
    let r6 = check_text(&repo, CALENDAR_REL, &p6, None);
    println!(
        "[plant 6] external row without filing bead: {:?}",
        r6.violations
    );
    assert!(
        r6.violations
            .iter()
            .any(|v| v.detail.contains("NS-3") && v.detail.contains("Filed by")),
        "external row with no filing bead must fail: {:?}",
        r6.violations
    );
    let ext_line = base
        .lines()
        .find(|l| l.starts_with("| FD-FA-RAIL-1"))
        .expect("FD-FA-RAIL-1 line");
    let p6b = base.replacen(ext_line, &format!("{ext_line}\n{ext_line}"), 1);
    let r6b = check_text(&repo, CALENDAR_REL, &p6b, None);
    assert!(
        r6b.violations
            .iter()
            .any(|v| v.detail.contains("duplicate") && v.detail.contains("FD-FA-RAIL-1")),
        "duplicate external row must fail: {:?}",
        r6b.violations
    );

    // Plant 7: missing head-of-file §42.1 decision rule / missed-date gate event rule.
    let p7 = base.replace("Nothing is decided by silence.", "");
    let r7 = check_text(&repo, CALENDAR_REL, &p7, None);
    assert!(
        r7.violations
            .iter()
            .any(|v| v.detail.contains("nothing is decided by silence")),
        "dropping §42.1 decision rule from head must fail: {:?}",
        r7.violations
    );
}

/// Test 7 (BD-0063): `OD-05 <-> OPEN-YC-10` and `OD-09 <-> OPEN-NET-2` are
/// recorded as exact aliases, and dropping either alias fails.
#[test]
fn alias_rows_resolve() {
    let repo = repo_root();
    let base = committed_calendar();
    let clean = check_text(&repo, CALENDAR_REL, &base, None);
    assert!(clean.violations.is_empty(), "{:?}", clean.violations);

    let od05 = clean
        .od_rows
        .iter()
        .find(|r| r.od_id == "OD-05")
        .expect("OD-05");
    let od09 = clean
        .od_rows
        .iter()
        .find(|r| r.od_id == "OD-09")
        .expect("OD-09");
    assert!(od05.id_cell.contains("OPEN-YC-10"));
    assert!(od09.id_cell.contains("OPEN-NET-2"));

    let drop_od05_alias = replace_cell(&base, "| OD-05 ", 0, "OD-05 density disclosure");
    let r1 = check_text(&repo, CALENDAR_REL, &drop_od05_alias, None);
    assert!(
        r1.violations
            .iter()
            .any(|v| v.detail.contains("OD-05") && v.detail.contains("OPEN-YC-10")),
        "dropping OPEN-YC-10 alias must fail: {:?}",
        r1.violations
    );

    let drop_od09_alias = replace_cell(&base, "| OD-09 ", 0, "OD-09 OSM operating-tag quarantine");
    let r2 = check_text(&repo, CALENDAR_REL, &drop_od09_alias, None);
    assert!(
        r2.violations
            .iter()
            .any(|v| v.detail.contains("OD-09") && v.detail.contains("OPEN-NET-2")),
        "dropping OPEN-NET-2 alias must fail: {:?}",
        r2.violations
    );
}

/// Test 8 (BD-0063): parsing the file twice yields the exact same canonical
/// digest, and `xtask registry-check` validates `docs/delivery/owner_decisions.md`
/// both directly and during `registry-check registries`, while leaving
/// `registry-check docs/delivery` green.
#[test]
fn owner_decisions_deterministic_and_cli_wired() {
    let repo = repo_root();
    let r1 = check_file(&repo, CALENDAR_REL, None).expect("parse 1");
    let r2 = check_file(&repo, CALENDAR_REL, None).expect("parse 2");
    assert!(r1.violations.is_empty());
    assert_eq!(r1.canonical_digest, r2.canonical_digest);
    assert!(r1.canonical_digest.starts_with("sha256:"));
    const PINNED_DIGEST: &str =
        "sha256:da391708f998deed62f2084482dbea9fa879ddef8fee14a9712aa6119d524e19";
    assert_eq!(
        r1.canonical_digest, PINNED_DIGEST,
        "canonical digest must be byte-identical across ISAs and runs"
    );
    println!("[deterministic] canonical_digest={}", r1.canonical_digest);

    // `registry::run` on `registries` names `docs/delivery/owner_decisions.md` with 0 violations.
    let reg = registry::run(&RegistryOptions {
        repo: repo.clone(),
        target: "registries".to_string(),
    })
    .expect("registry-check registries");
    assert_eq!(reg.exit(), EXIT_OK, "violations: {:?}", reg.violations);
    assert_eq!(
        reg.files.get(CALENDAR_REL),
        Some(&("owner-decisions".to_string(), 15)),
        "registry-check registries must name docs/delivery/owner_decisions.md (11 OD + 4 external = 15 rows)"
    );

    // Direct CLI invocation: `xtask registry-check docs/delivery/owner_decisions.md --repo <repo>`
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["registry-check", CALENDAR_REL, "--repo"])
        .arg(&repo)
        .output()
        .expect("spawn xtask");
    assert_eq!(
        out.status.code(),
        Some(0),
        "CLI stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Json = serde_json::from_slice(&out.stdout).expect("JSON report on stdout");
    assert_eq!(parsed["check"], "owner-decisions");
    assert_eq!(parsed["od_rows"], 11);
    assert_eq!(parsed["external_rows"], 4);
    assert_eq!(parsed["canonical_digest"], PINNED_DIGEST);
    assert_eq!(parsed["violations"].as_array().map(Vec::len), Some(0));

    // CLI `--as-of 2027-03-01` flags overdue OD-06 and OD-10 with exit 3.
    let overdue_out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["registry-check", CALENDAR_REL, "--repo"])
        .arg(&repo)
        .args(["--as-of", "2027-03-01"])
        .output()
        .expect("spawn xtask --as-of");
    assert_eq!(overdue_out.status.code(), Some(3));
    let overdue_json: Json =
        serde_json::from_slice(&overdue_out.stdout).expect("overdue JSON report");
    assert_eq!(overdue_json["exit"], 3);
    assert_eq!(overdue_json["violations"].as_array().map(Vec::len), Some(2));
}

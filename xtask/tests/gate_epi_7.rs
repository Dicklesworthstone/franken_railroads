//! BDX-0019. The lane reports below are controlled test inputs, never CI evidence.
mod common;
#[path = "ci_lane/claim.rs"]
mod fixture;
use common::{file, put, run};
use std::{
    fs,
    path::{Path, PathBuf},
};
use xtask::{
    ci_lane::{
        self, ExpectedRedRegistry, LaneReport, REQUIRED_PER_CHANGE_LANES as LANES, StepStatus,
        claim,
    },
    ledger,
};

const CI: &str = include_str!("../../.github/workflows/lanes.yml");
const KEYS: &str = "registries/gate_keys/GATE-EPI-7.toml";
const GATE: &str = "GATE-EPI-7";
const AT: &str = "2026-12-30";
const SHA: &str = "ded0ded0ded0ded0ded0ded0ded0ded0ded0ded0";

fn pair(commit: &str) -> [LaneReport; 2] {
    LANES.map(|lane| fixture::synthetic_report(lane, commit, vec![]))
}

#[test]
fn required_on_both_lanes() {
    claim::required_on_both_lanes(CI, ci_lane::all_lanes()).unwrap();
    for disabled in [
        "  push:",
        "  pull_request:",
        "  merge_group:",
        " && github.sha",
    ] {
        let broken = CI.replace(disabled, "");
        assert_ne!(broken, CI);
        assert!(
            claim::required_on_both_lanes(&broken, ci_lane::all_lanes()).is_err(),
            "{disabled}"
        );
    }
    let reports = pair(SHA);
    let registry = ExpectedRedRegistry::default();
    assert_eq!(ci_lane::merge_reports(&reports, &registry).exit, 0);
    for (i, lane) in LANES.iter().enumerate() {
        let mut defs = ci_lane::all_lanes().to_vec();
        defs.iter_mut().find(|l| l.id == *lane).unwrap().steps = &[];
        assert!(
            claim::required_on_both_lanes(CI, &defs)
                .unwrap_err()
                .contains(lane)
        );
        for fault in [
            "omitted",
            "twice",
            "no-output",
            "wrong-binary",
            "empty-scan",
            "wrong-host",
            "wrong-controls",
            "wrong-allowlist",
        ] {
            let mut bad = reports.clone();
            let r = &mut bad[i];

            match fault {
                "omitted" => {
                    r.steps.clear();
                    r.executions.clear();
                }
                "twice" => r.executions.push(r.executions[0].clone()),
                "no-output" => r.executions[0].claim_lint = None,
                "wrong-binary" => r.executions[0].command = "true".into(),
                "empty-scan" => r.executions[0].claim_lint.as_mut().unwrap().files_scanned = 0,
                "wrong-host" => r.host.arch = "powerpc".into(),
                "wrong-controls" => r.executions[0]
                    .claim_lint
                    .as_mut()
                    .unwrap()
                    .controls
                    .clear(),
                "wrong-allowlist" => {
                    r.executions[0]
                        .claim_lint
                        .as_mut()
                        .unwrap()
                        .allowlist_sha256 = "0".repeat(64)
                }
                _ => unreachable!(),
            }
            let verdict = ci_lane::merge_reports(&bad, &registry);
            eprintln!("{lane} {fault}: {:?}", verdict.blocking_reasons);
            assert_eq!(verdict.verdict, "block");
            assert!(
                verdict
                    .blocking_reasons
                    .iter()
                    .any(|s| s.contains(lane) && s.contains("claim_lint"))
            );
        }
    }
}

#[test]
fn skipped_is_not_green() {
    let mut reports = pair(SHA);
    let commits = [SHA.to_owned()];
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["green_commits"],
        1
    );
    reports[0].steps[0].status = StepStatus::SlotEmpty;
    reports[0].steps[0].exit_code = None;
    reports[0].executions.clear();
    assert_ne!(
        ci_lane::merge_reports(&reports, &ExpectedRedRegistry::default()).exit,
        0
    );
    let verdict = claim::extract(&commits, &reports).unwrap();
    eprintln!("unexecuted green-labelled lane: {verdict}");
    assert_eq!(
        verdict["ungreen_commits"], 1,
        "slot-empty claim lint must fail"
    );
    assert_eq!(verdict["exceptions"][0]["lane"], LANES[0]);
}

#[test]
fn not_expected_red() {
    let actual =
        ci_lane::load_expected_red(&common::repo_root().join(ci_lane::DEFAULT_EXPECTED_RED))
            .unwrap();
    assert!(claim::not_expected_red(&actual));
    let planted = ci_lane::parse_expected_red(
        r#"[[expected_red]]
lane = "*"
step = "claim_lint"
owner = "BDX-0019"
missing_capability = "public wording"
"#,
        "plant",
    )
    .unwrap();
    assert!(!claim::not_expected_red(&planted));
    let mut reports = pair(SHA);
    reports[0].steps[0].status = StepStatus::Red;
    reports[0].steps[0].exit_code = Some(2);
    let decision = ci_lane::merge_reports(&reports, &planted);
    eprintln!("expected-red attempt: {decision:?}");
    assert_eq!(decision.verdict, "block");
    assert!(decision.allowed_expected_red.is_empty());
}

#[test]
fn allow_failure_not_required() {
    for (job, name) in [
        (LANES[0], format!("Run {}", LANES[0])),
        (LANES[1], format!("Run {}", LANES[1])),
        ("merge", "Evaluate both-ISA merge gate".into()),
    ] {
        for switch in [
            "continue-on-error: true",
            "allow-failure: true",
            "if: false",
        ] {
            for (header, indent) in [
                (format!("  {job}:"), "    "),
                (format!("      - name: {name}"), "        "),
            ] {
                let text = CI.replacen(&header, &format!("{header}\n{indent}{switch}"), 1);
                assert_ne!(CI, text);
                let err = claim::required_on_both_lanes(&text, ci_lane::all_lanes()).unwrap_err();
                eprintln!("refused {header} with {switch}: {err}");
                assert!(err.contains(job));
            }
        }
    }
}

#[test]
fn extract_counts() {
    let commits: Vec<_> = (1..=5).map(|i| format!("{i:040x}")).collect();
    let mut reports: Vec<_> = commits.iter().flat_map(|c| pair(c)).collect();
    let err = claim::extract(&commits, &reports).unwrap_err();
    assert!(err.contains("reused"), "{err}");
    for (index, r) in reports.iter_mut().enumerate() {
        r.infrastructure.run_id = Some(14 + index as u64 / 2);
    }
    reports[7].infrastructure.run_attempt = Some(2);
    let replay = claim::extract(&commits, &reports).unwrap();
    assert_eq!(replay["green_runs"][3]["attempts"][LANES[1]], 2);
    assert_eq!(replay["green_runs"][3]["attempts"][LANES[0]], 1);
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["green_commits"],
        5
    );
    reports[7].infrastructure.run_id = Some(18);
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["ungreen_commits"],
        1
    );
    reports[7].infrastructure.run_id = Some(17);
    reports[7].infrastructure.run_attempt = None;
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["ungreen_commits"],
        1
    );
    reports[7].infrastructure.run_attempt = Some(1);
    reports[7].infrastructure.runner = "local".into();
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["ungreen_commits"],
        1
    );
    reports[7].infrastructure.runner = "github-actions".into();
    reports[7].executions[0].exit_code = 2;
    let r = claim::extract(&commits, &reports).unwrap();
    eprintln!("five-commit window: {r}");
    assert_eq!(r["merged_commits"], 5);
    assert_eq!(r["green_commits"], 4);
    assert_eq!(r["verdict"], "Fail");
    assert_eq!(r["exceptions"][0]["commit"], commits[3]);
    assert_eq!(r["exceptions"][0]["lane"], LANES[1]);
    assert!(claim::extract(&[], &[]).is_err());
    reports.push(reports[0].clone());
    assert!(
        claim::extract(&commits, &reports)
            .unwrap_err()
            .contains("duplicate")
    );
}

#[test]
fn one_lane_only_fails() {
    let reports = pair(SHA);
    let commits = [SHA.to_owned()];
    assert_eq!(
        claim::extract(&commits, &reports).unwrap()["verdict"],
        "Pass"
    );
    for (i, report) in reports.iter().enumerate() {
        let verdict = claim::extract(&commits, std::slice::from_ref(report)).unwrap();
        eprintln!("only {} supplied: {verdict}", report.lane);
        assert_eq!(verdict["verdict"], "Fail", "one ISA cannot cover both");
        assert_eq!(verdict["exceptions"][0]["lane"], LANES[1 - i]);
        assert_eq!(verdict["exceptions"][0]["commit"], SHA);
    }
}

fn rel(key: &str) -> String {
    format!("docs/delivery/gates/{GATE}/{AT}-{key}.md")
}

fn record(key: &str, filer: &str) -> String {
    common::record(GATE, key, AT, Some(filer), "\"Pass\"", common::LINK)
        .replace("§0 GATE-EPI-7", "§7.5 GATE-EPI-7")
        .replace(
            "planted record",
            "§40.3.1 | Every CI run from M0 | — | INT | owner row |",
        )
}

fn plant(repo: &Path, key: &str, filer: &str) {
    file(repo, &rel(key), &record(key, filer));
}

fn ledger_fixture(name: &str) -> PathBuf {
    let d = common::fixture(name);
    put(&d, KEYS, &common::read(KEYS));
    for key in ["ci-standing", "m0-exit-ledger"] {
        plant(&d, key, "BDX-0019");
    }
    d
}

#[test]
fn record_schema_valid() {
    let d = ledger_fixture("claim-shape");
    let text = common::read(KEYS);
    assert!(ledger::key_file_problems(GATE, &text).is_empty());
    for key in ["ci-standing", "m0-exit-ledger"] {
        let body = fs::read_to_string(d.join(rel(key))).unwrap();
        assert!(body.contains("§7.5 GATE-EPI-7") && body.contains("§40.3.1"));
    }
    assert_eq!(run(&d).exit(), 0);
}

#[test]
fn undeclared_key_rejected() {
    for (key, expected) in [
        ("ci_standing", "ledger/path-shape"),
        ("m0-ledger", "ledger/undeclared-key"),
    ] {
        let d = common::fixture(key);
        put(&d, KEYS, &common::read(KEYS));
        assert_eq!(run(&d).exit(), 0);
        let path = rel(key);
        if key == "ci_standing" {
            // A malformed path cannot be filed. Check both the writer's
            // refusal and detection of the stray file in a live scan.
            let index = d.join("docs/delivery/_index.jsonl");
            let initial = fs::read(&index).unwrap();
            put(&d, &path, &record(key, "BDX-0019"));
            let (_, reason) =
                ledger::append_index(&d, &d.join(&path), None, "2026-12-30T00:00:00Z").unwrap_err();
            assert!(reason.contains(&path) && reason.contains("not a record"));
            assert_eq!(fs::read(index).unwrap(), initial);
        } else {
            // A well-shaped but unknown key can be indexed. Only the
            // registry can reject it, so require that precise diagnostic.
            plant(&d, key, "BDX-0019");
        }
        let r = run(&d);
        assert_ne!(r.exit(), 0);
        assert!(common::rules(&r).contains(&(expected, path)));
        for declared in ["ci-standing", "m0-exit-ledger"] {
            assert!(!d.join(rel(declared)).exists());
        }
        eprintln!("{key} rejected with {expected}, standing and exit both unfiled");
    }
}

#[test]
fn extract_append_only() {
    let d = ledger_fixture("claim-append");
    let original = ["ci-standing", "m0-exit-ledger"].map(|k| d.join(rel(k)));
    let pinned = original.each_ref().map(|p| fs::read(p).unwrap());
    let next = format!(
        "{}\n[keys.m1-exit-ledger]\nfiler = \"BD-0176\"\nkind = \"Integrity\"\ncriterion = \"M1 interval\"\nsince = \"{AT}\"\n",
        common::read(KEYS)
    );
    put(&d, KEYS, &next);
    plant(&d, "m1-exit-ledger", "BD-0176");
    assert_eq!(run(&d).exit(), 0);
    for (i, path) in original.iter().enumerate() {
        assert_eq!(
            claim::write_new(path, &serde_json::json!({}))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(path).unwrap(), pinned[i]);
    }
}

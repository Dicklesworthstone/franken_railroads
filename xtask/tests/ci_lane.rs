//! BD-0004 cases 1–8: §35.4 CI lanes on both reference ISAs, per-commit JSON
//! lane report (`frr-ci-lane-report/1`), rule-named failure parsing, MF-4
//! allocation, §35.3 execution/infrastructure separation, and `ci-merge`
//! expected-red gating.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value as Json;
use xtask::ci_lane::{
    self, DEFAULT_EXPECTED_RED, ExpectedRedRegistry, LANE_AARCH64_MACOS, LANE_MILESTONE_RELEASE,
    LANE_NATIVE_CROSS_ISA, LANE_SCHEDULED_PROTOCOL_DATA, LANE_SUPPORTED_CLOSURES,
    LANE_X86_64_LINUX, LaneReport, LaneVerdict, REPORT_SCHEMA, RunOptions, StepKindDef, StepRecord,
    StepSpec, StepSpecKind, StepStatus, WRAPPER_OWNER, WRAPPER_SCRIPT,
};
use xtask::registry;

static N: AtomicU64 = AtomicU64::new(0);

const DET_AMBIENT_TIME_PLANT: &str = "\npub fn stamp() -> u64 {\n    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)\n}\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("workspace root")
}

fn xtask_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_xtask"))
}

fn scratch(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ci-lane-{name}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create destination dir");
    for entry in fs::read_dir(from).expect("read source dir") {
        let entry = entry.expect("dir entry");
        let dest = to.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), &dest).expect("copy file");
        }
    }
}

fn prepare_det_fixture(name: &str, plant_ambient_time: bool) -> PathBuf {
    let ws = scratch(name);
    copy_dir(&root().join("xtask/fixtures/det/clean"), &ws);
    if plant_ambient_time {
        let lib = ws.join("crates/pure/src/lib.rs");
        let mut src = fs::read_to_string(&lib).expect("read det fixture lib.rs");
        src.push_str(DET_AMBIENT_TIME_PLANT);
        fs::write(&lib, src).expect("write planted det fixture");
    }
    ws
}

fn prepare_caps_fixture(name: &str) -> PathBuf {
    let ws = scratch(name);
    copy_dir(&root().join("xtask/fixtures/caps/clean"), &ws);
    ws
}

fn prepare_crate_fixture(name: &str, rel_src: &str) -> PathBuf {
    let ws = scratch(name);
    copy_dir(&root().join(rel_src), &ws);
    ws
}

fn test_run_options(repo: PathBuf, commit: &str) -> RunOptions {
    RunOptions {
        repo,
        xtask_bin: xtask_bin(),
        prefer_rch: false,
        commit_override: Some(commit.to_string()),
        scheduled_cores_override: None,
    }
}

fn planted_det_steps(det_ws: &Path, clean_caps_ws: &Path) -> Vec<StepSpec> {
    vec![
        StepSpec {
            name: "check-det".to_string(),
            kind: StepSpecKind::Xtask(vec![
                "check-det".to_string(),
                "--repo".to_string(),
                det_ws.display().to_string(),
                "--registry".to_string(),
                det_ws
                    .join("registries/determinism.toml")
                    .display()
                    .to_string(),
            ]),
        },
        StepSpec {
            name: "check-caps".to_string(),
            kind: StepSpecKind::Xtask(vec![
                "check-caps".to_string(),
                "--repo".to_string(),
                clean_caps_ws.display().to_string(),
                "--registry".to_string(),
                clean_caps_ws
                    .join("registries/regions.toml")
                    .display()
                    .to_string(),
            ]),
        },
    ]
}

/// Shared Test 2 / Test 8 assertion contract: a lane report for the Corpus A
/// `check-det` ambient-time plant must be red, must keep executing subsequent
/// steps, and must record `det/ambient-time` in the failing step's `rule_names`.
fn verify_planted_det_report(report: &LaneReport) -> Result<(), String> {
    if report.verdict != LaneVerdict::Red || report.status != "red" {
        return Err(format!(
            "lane {} expected red verdict/status, got {:?}/{}",
            report.lane, report.verdict, report.status
        ));
    }
    let det_step = report
        .steps
        .iter()
        .find(|s| s.name == "check-det")
        .ok_or_else(|| format!("lane {} missing check-det step", report.lane))?;
    if det_step.status != StepStatus::Red {
        return Err(format!(
            "lane {} check-det step status {:?}, expected Red",
            report.lane, det_step.status
        ));
    }
    if det_step.exit_code != Some(3) {
        return Err(format!(
            "lane {} check-det exit_code {:?}, expected Some(3)",
            report.lane, det_step.exit_code
        ));
    }
    if !det_step.rule_names.iter().any(|r| r == "det/ambient-time") {
        return Err(format!(
            "lane {} check-det step rule_names {:?} does not name det/ambient-time",
            report.lane, det_step.rule_names
        ));
    }
    if det_step.rule_names != ["det/ambient-time"] {
        return Err(format!(
            "lane {} check-det step rule_names {:?}, expected [\"det/ambient-time\"]",
            report.lane, det_step.rule_names
        ));
    }
    let caps_step = report
        .steps
        .iter()
        .find(|s| s.name == "check-caps")
        .ok_or_else(|| {
            format!(
                "lane {} did not continue to check-caps after red check-det",
                report.lane
            )
        })?;
    if caps_step.status != StepStatus::Green {
        return Err(format!(
            "lane {} subsequent check-caps step was {:?}, expected Green",
            report.lane, caps_step.status
        ));
    }
    Ok(())
}

/// Case 1: `lane-x86_64-linux` and `lane-aarch64-macos` share the exact same
/// ordered step list (`fmt`, `clippy`, nine xtask checks, `test-debug`,
/// `test-release`, the BDX-0002 wrapper slot and two freight runs), and all later §35.4 lanes
/// exist with empty step lists and owners.
#[test]
fn ci_lane_definitions_match() {
    let linux = ci_lane::lane(LANE_X86_64_LINUX).expect("lane-x86_64-linux defined");
    let macos = ci_lane::lane(LANE_AARCH64_MACOS).expect("lane-aarch64-macos defined");

    assert_eq!(
        linux.steps, macos.steps,
        "x86_64 Linux and AArch64 macOS lanes must share one ordered step list"
    );

    let names: Vec<&str> = linux.steps.iter().map(|s| s.name).collect();
    let expected = [
        "fmt",
        "clippy",
        "check-deps",
        "check-kernel-closure",
        "check-det",
        "check-caps",
        "check-lifts",
        "registry-check",
        "loc",
        "deny",
        "plan-check",
        "test-debug",
        "test-release",
        WRAPPER_SCRIPT,
        "freight-journey-debug",
        "freight-journey-release",
    ];
    assert_eq!(names, expected, "unexpected step order in per-change lanes");
    eprintln!(
        "ci_lane_definitions_match: verified {} steps match on both ISAs: {names:?}",
        names.len()
    );

    assert_eq!(
        linux.steps[0].kind,
        StepKindDef::Cargo(&["fmt", "--all", "--", "--check"])
    );
    assert_eq!(
        linux.steps[1].kind,
        StepKindDef::Cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--message-format=json",
            "--",
            "-D",
            "warnings",
        ])
    );
    assert_eq!(
        linux.steps[3].kind,
        StepKindDef::Xtask(&["check-kernel-closure", "--locked"])
    );
    assert_eq!(
        linux.steps[10].kind,
        StepKindDef::Xtask(&[
            "plan-check",
            "--corpus",
            "tools/plan-check/fixtures/corpus.toml"
        ])
    );
    assert_eq!(
        linux.steps[11].kind,
        StepKindDef::Cargo(&["test", "--workspace", "--locked", "--no-fail-fast"])
    );
    assert_eq!(
        linux.steps[12].kind,
        StepKindDef::Cargo(&[
            "test",
            "--workspace",
            "--locked",
            "--release",
            "--no-fail-fast",
        ])
    );
    assert_eq!(
        linux.steps[13].kind,
        StepKindDef::WrapperSlot {
            script: WRAPPER_SCRIPT,
            owner: WRAPPER_OWNER,
        }
    );
    for (index, profile) in [(14, "debug"), (15, "release")] {
        assert_eq!(
            linux.steps[index].kind,
            StepKindDef::FreightJourney(profile)
        );
    }

    // Later §35.4 skeleton lanes: empty step lists with their declared owners.
    let later = [
        (LANE_SUPPORTED_CLOSURES, &["BD-0213", "WP-64"][..]),
        (
            LANE_NATIVE_CROSS_ISA,
            &["BD-0120", "BD-0043", "BD-0044"][..],
        ),
        (
            LANE_SCHEDULED_PROTOCOL_DATA,
            &["BD-0043", "BD-0081", "WP-09"][..],
        ),
        (LANE_MILESTONE_RELEASE, &["WP-64", "BD-0262"][..]),
    ];
    for (id, expected_owners) in later {
        let def = ci_lane::lane(id).unwrap_or_else(|| panic!("missing later lane {id}"));
        assert!(def.steps.is_empty(), "later lane {id} must start empty");
        assert_eq!(def.owners, expected_owners, "owners mismatch for {id}");
        let report_file = scratch(&format!("empty-{id}")).join("report.json");
        let out = Command::new(xtask_bin())
            .args(["ci-lane", id, "--repo"])
            .arg(root())
            .arg("--report")
            .arg(&report_file)
            .output()
            .expect("spawn xtask ci-lane for empty lane");
        assert_eq!(
            out.status.code(),
            Some(0),
            "empty lane {id} must exit 0: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let parsed: LaneReport =
            serde_json::from_str(&fs::read_to_string(&report_file).expect("read empty report"))
                .expect("parse empty lane report");
        assert_eq!(parsed.schema, REPORT_SCHEMA);
        assert_eq!(parsed.lane, id);
        assert_eq!(parsed.status, "empty");
        assert_eq!(parsed.verdict, LaneVerdict::Empty);
        assert!(parsed.steps.is_empty());
        assert!(parsed.executions.is_empty());
    }

    // Verify `.github/workflows/lanes.yml` wires both reference-ISA lanes,
    // `merge`, the 4 later lanes, and pinned action/tool digests.
    let wf = fs::read_to_string(root().join(".github/workflows/lanes.yml"))
        .expect("read .github/workflows/lanes.yml");
    for name in [LANE_X86_64_LINUX, LANE_AARCH64_MACOS] {
        let (_, body) = wf
            .split_once(&format!("\n  {name}:\n"))
            .expect("reference job");
        let mut steps = body
            .lines()
            .take_while(|line| line.is_empty() || line.starts_with("    "));
        assert!(steps.any(|line| line.trim()=="run: 'rch exec -- cargo test --locked -p frr-runtime --features native-store --lib -- job::rt1_drain:: lab::rt4:: native_store::tests::sweep_store_ native_store::rt2:: lab::rt3:: native_store::restart:: --test-threads=1 --show-output'"),
            "{name} must exercise native sweep, crash recovery and request retries on its own ISA");
    }
    for needle in [
        "lane-x86_64-linux:",
        "lane-aarch64-macos:",
        "merge:",
        "lane-supported-closures:",
        "lane-native-cross-isa:",
        "lane-scheduled-protocol-data:",
        "lane-milestone-release:",
        "ubuntu-24.04",
        "macos-15",
        "actions/checkout@11d5960a326750d5838078e36cf38b85af677262",
        "actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02",
        "actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093",
        "ci-lane lane-x86_64-linux",
        "ci-lane lane-aarch64-macos",
        "ci-merge",
        "registries/ci_expected_red.toml",
        "753f22d9093470697dde0ea17649990794d8a497b5abf615e632c3e5d631169d",
        "fe67d82a10d8597a3549364cb733a3f9cc1bfff9031b7ae46384a9f2a72090c3",
        "d01a4ef66aa5cd40152fc6481b78def7b6dfefd56da1b26dd1c84b38603de6f6",
    ] {
        assert!(
            wf.contains(needle),
            ".github/workflows/lanes.yml is missing `{needle}`"
        );
    }
}

/// Case 2: executing the real `check-det` check on a real BD-0003.11 Corpus A
/// ambient-time plant turns both lanes red and records `det/ambient-time` in
/// the failing step's `rule_names`; clean control stays green.
#[test]
fn ci_planted_check_failure_names_rule() {
    let planted_ws = prepare_det_fixture("det-planted", true);
    let clean_det_ws = prepare_det_fixture("det-clean", false);
    let clean_caps_ws = prepare_caps_fixture("det-clean-caps");
    let commit = "1111111111111111111111111111111111111111";

    let steps = planted_det_steps(&planted_ws, &clean_caps_ws);
    let linux_def = ci_lane::lane(LANE_X86_64_LINUX).unwrap();
    let macos_def = ci_lane::lane(LANE_AARCH64_MACOS).unwrap();

    let linux_report =
        ci_lane::run_steps_for_lane(linux_def, &steps, &test_run_options(root(), commit))
            .expect("run linux planted det lane");
    let macos_report =
        ci_lane::run_steps_for_lane(macos_def, &steps, &test_run_options(root(), commit))
            .expect("run macos planted det lane");

    eprintln!(
        "ci_planted_check_failure_names_rule: linux check-det rules={:?}, macos check-det rules={:?}",
        linux_report.steps[0].rule_names, macos_report.steps[0].rule_names
    );
    verify_planted_det_report(&linux_report).expect("linux planted det report valid");
    verify_planted_det_report(&macos_report).expect("macos planted det report valid");

    // Merge with empty expected-red registry must block and name `det/ambient-time`.
    let merge = ci_lane::merge_reports(
        &[linux_report, macos_report],
        &ExpectedRedRegistry::default(),
    );
    assert_eq!(merge.verdict, "block");
    assert_eq!(merge.exit, ci_lane::EXIT_VIOLATIONS);
    assert!(
        merge
            .blocking_reasons
            .iter()
            .any(|r| r.contains("det/ambient-time")),
        "merge blocking reasons must name det/ambient-time: {:?}",
        merge.blocking_reasons
    );

    // Paired positive control: unmodified Corpus A fixture passes with no rule names.
    let clean_steps = planted_det_steps(&clean_det_ws, &clean_caps_ws);
    let clean_report =
        ci_lane::run_steps_for_lane(linux_def, &clean_steps, &test_run_options(root(), commit))
            .expect("run clean det control");
    assert_eq!(clean_report.verdict, LaneVerdict::Green);
    assert!(
        clean_report.steps[0].rule_names.is_empty(),
        "clean control must record no rule names: {:?}",
        clean_report.steps[0].rule_names
    );

    // Additional parser verification across every xtask check output format.
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"rule\":\"caps/ceiling-exceeded\",\"crate\":\"x\"}\n{\"check\":\"check-caps\",\"rules\":{\"caps/ceiling-exceeded\":1,\"caps/remote-on\":0},\"exit\":3}\n",
            ""
        ),
        vec!["caps/ceiling-exceeded"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"check\":\"check-deps\",\"rule\":\"topology/undeclared-edge\",\"detail\":\"x\"}\n",
            ""
        ),
        vec!["topology/undeclared-edge"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\n  \"check\": \"deny\",\n  \"failed\": [\"licenses\"],\n  \"findings\": [{\"check\": \"licenses\", \"code\": \"rejected\"}],\n  \"exit\": 3\n}\n",
            ""
        ),
        vec!["deny/licenses"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\n  \"check\": \"loc\",\n  \"violations\": [{\"check\": \"loc\", \"rule\": \"loc/over-cap\"}],\n  \"exit\": 3\n}\n",
            ""
        ),
        vec!["loc/over-cap"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\n  \"check\": \"registries\",\n  \"violations\": [{\"rule\": \"registry/tombstone-reuse\"}],\n  \"exit\": 3\n}\n",
            ""
        ),
        vec!["registry/tombstone-reuse"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"corpus\":\"B\",\"id\":\"ok-plant\",\"rule\":\"plan-check/rule-10\",\"observed\":[\"plan-check/rule-10\"],\"verdict\":\"pass\"}\n\
             {\"corpus\":\"B\",\"id\":\"exp-red\",\"rule\":\"plan-check/rule-34\",\"observed\":[],\"verdict\":\"ExpectedRed\"}\n\
             {\"corpus\":\"B\",\"id\":\"bad-plant\",\"rule\":\"plan-check/rule-12\",\"observed\":[],\"verdict\":\"fail\"}\n\
             {\"check\":\"plan-check --corpus\",\"exit\":3}\n",
            ""
        ),
        vec!["plan-check/rule-12"]
    );

    // Real `cargo clippy --message-format=json -- -D warnings` on a fixture crate
    // carrying a planted `clippy::needless_return` lint.
    let clippy_ws = prepare_crate_fixture(
        "clippy-planted",
        "xtask/tests/fixtures/ci_lane/clippy_crate",
    );
    let clippy_steps = vec![StepSpec {
        name: "clippy".to_string(),
        kind: StepSpecKind::Cargo(vec![
            "clippy".to_string(),
            "--offline".to_string(),
            "--manifest-path".to_string(),
            clippy_ws.join("Cargo.toml").display().to_string(),
            "--target-dir".to_string(),
            clippy_ws.join("target").display().to_string(),
            "--all-targets".to_string(),
            "--message-format=json".to_string(),
            "--".to_string(),
            "-D".to_string(),
            "warnings".to_string(),
        ]),
    }];
    let clippy_report =
        ci_lane::run_steps_for_lane(linux_def, &clippy_steps, &test_run_options(root(), commit))
            .expect("run real clippy on planted lint fixture");
    eprintln!(
        "ci_planted_check_failure_names_rule (clippy): verdict={:?} exit={:?} rules={:?}",
        clippy_report.verdict, clippy_report.steps[0].exit_code, clippy_report.steps[0].rule_names
    );
    assert_eq!(clippy_report.verdict, LaneVerdict::Red);
    assert_eq!(clippy_report.steps[0].status, StepStatus::Red);
    assert_ne!(clippy_report.steps[0].exit_code, Some(0));
    assert_eq!(
        clippy_report.steps[0].rule_names,
        vec!["clippy::needless_return"],
        "real clippy failure must name clippy::needless_return"
    );

    // Compiler diagnostic parser coverage for rustc lints (`rustc::<lint>`),
    // rustc errors (`rustc/E0xxx`), ignored non-error warnings, and null-code summaries.
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"code\":{\"code\":\"dead_code\"}}}\n\
             {\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"code\":{\"code\":\"E0308\"}}}\n\
             {\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"unused_variables\"}}}\n\
             {\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"code\":null}}\n",
            ""
        ),
        vec!["rustc/E0308", "rustc::dead_code"]
    );

    // Real `cargo fmt --check` on a misformatted fixture crate: must name
    // `fmt/<repo-relative path>` and strip host prefixes (never `/Users/` or `/Volumes/`).
    let fmt_ws = prepare_crate_fixture("fmt-planted", "xtask/tests/fixtures/ci_lane/fmt_crate");
    let fmt_steps = vec![StepSpec {
        name: "fmt".to_string(),
        kind: StepSpecKind::Cargo(vec![
            "fmt".to_string(),
            "--manifest-path".to_string(),
            fmt_ws.join("Cargo.toml").display().to_string(),
            "--".to_string(),
            "--check".to_string(),
        ]),
    }];
    let fmt_report =
        ci_lane::run_steps_for_lane(linux_def, &fmt_steps, &test_run_options(root(), commit))
            .expect("run real cargo fmt --check on misformatted fixture");
    eprintln!(
        "ci_planted_check_failure_names_rule (fmt): verdict={:?} exit={:?} rules={:?}",
        fmt_report.verdict, fmt_report.steps[0].exit_code, fmt_report.steps[0].rule_names
    );
    assert_eq!(fmt_report.verdict, LaneVerdict::Red);
    assert_eq!(fmt_report.steps[0].status, StepStatus::Red);
    assert_ne!(fmt_report.steps[0].exit_code, Some(0));
    assert_eq!(
        fmt_report.steps[0].rule_names,
        vec!["fmt/src/lib.rs"],
        "real cargo fmt --check failure must name fmt/src/lib.rs without host prefix"
    );
    for rule in &fmt_report.steps[0].rule_names {
        assert!(
            !rule.contains("/Users/") && !rule.contains("/Volumes/") && !rule.starts_with("fmt//"),
            "fmt rule leaked host path prefix: {rule}"
        );
    }

    // Also verify repo-relative stripping on a nested repo path with `/Users/` prefix.
    assert_eq!(
        ci_lane::extract_rule_names_in(
            Path::new("/Users/alice/projects/franken_railroads"),
            "Diff in /Users/alice/projects/franken_railroads/crates/frr-core/src/key.rs:25:\n\
             Diff in /Users/alice/projects/franken_railroads/crates/frr-core/src/key.rs:60:\n",
            ""
        ),
        vec!["fmt/crates/frr-core/src/key.rs"]
    );
}

/// Case 3: really running a failing fixture crate with two failing test binaries
/// under `--no-fail-fast` turns both lanes red and records BOTH failing test
/// names in `failed_tests`.
#[test]
fn ci_planted_test_failure() {
    let commit = "2222222222222222222222222222222222222222";
    let linux_def = ci_lane::lane(LANE_X86_64_LINUX).unwrap();
    let macos_def = ci_lane::lane(LANE_AARCH64_MACOS).unwrap();

    let mut reports = Vec::new();
    for def in [linux_def, macos_def] {
        let crate_dir = prepare_crate_fixture(
            &format!("failing-crate-{}", def.id),
            "xtask/tests/fixtures/ci_lane/failing_crate",
        );
        let manifest = crate_dir.join("Cargo.toml");
        let target_dir = crate_dir.join("target");
        let steps = vec![StepSpec {
            name: "test-debug".to_string(),
            kind: StepSpecKind::Cargo(vec![
                "test".to_string(),
                "--offline".to_string(),
                "--no-fail-fast".to_string(),
                "--manifest-path".to_string(),
                manifest.display().to_string(),
                "--target-dir".to_string(),
                target_dir.display().to_string(),
            ]),
        }];
        let report = ci_lane::run_steps_for_lane(def, &steps, &test_run_options(root(), commit))
            .expect("run failing fixture test step");
        eprintln!(
            "ci_planted_test_failure: lane={} verdict={:?} exit={:?} failed_tests={:?}",
            report.lane, report.verdict, report.steps[0].exit_code, report.steps[0].failed_tests
        );
        assert_eq!(
            report.verdict,
            LaneVerdict::Red,
            "lane {} must be red",
            def.id
        );
        assert_eq!(report.steps[0].status, StepStatus::Red);
        assert_ne!(report.steps[0].exit_code, Some(0));
        assert!(
            report.steps[0]
                .failed_tests
                .iter()
                .any(|t| t == "tests::ci_lane_planted_failing_unit_test"),
            "failed_tests must name first binary's failing unit test: {:?}",
            report.steps[0].failed_tests
        );
        assert!(
            report.steps[0]
                .failed_tests
                .iter()
                .any(|t| t == "ci_lane_planted_failing_integration_test"),
            "failed_tests must name second binary's failing integration test (--no-fail-fast): {:?}",
            report.steps[0].failed_tests
        );
        assert!(
            !report.steps[0]
                .failed_tests
                .iter()
                .any(|t| t.contains("ci_lane_passing_unit_test")),
            "passing test must not appear in failed_tests: {:?}",
            report.steps[0].failed_tests
        );
        reports.push(report);
    }

    let merge = ci_lane::merge_reports(&reports, &ExpectedRedRegistry::default());
    assert_eq!(merge.verdict, "block");
    assert_eq!(merge.exit, ci_lane::EXIT_VIOLATIONS);
    assert!(
        merge
            .blocking_reasons
            .iter()
            .any(|r| r.contains("tests::ci_lane_planted_failing_unit_test")
                && r.contains("ci_lane_planted_failing_integration_test")),
        "merge must block naming both failing tests: {:?}",
        merge.blocking_reasons
    );
}

/// Case 4: lane reports record host identity, scheduled cores (with source),
/// observed 1-minute host load, and UTC timestamp (MF-4).
#[test]
fn ci_report_records_allocation() {
    let dir = scratch("alloc");
    let default_path = dir.join("default.json");
    let out_default = Command::new(xtask_bin())
        .args(["ci-lane", LANE_SUPPORTED_CLOSURES, "--repo"])
        .arg(root())
        .arg("--report")
        .arg(&default_path)
        .env_remove("FRR_CI_SCHEDULED_CORES")
        .output()
        .expect("run ci-lane without FRR_CI_SCHEDULED_CORES");
    assert_eq!(
        out_default.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out_default.stderr)
    );
    let rep_default: LaneReport =
        serde_json::from_str(&fs::read_to_string(&default_path).expect("read default report"))
            .expect("parse default report");
    eprintln!(
        "ci_report_records_allocation (default): host={:?} alloc={:?}",
        rep_default.host, rep_default.allocation
    );
    assert_eq!(rep_default.schema, REPORT_SCHEMA);
    assert!(!rep_default.host.hostname.is_empty());
    assert!(!rep_default.host.os.is_empty());
    assert!(!rep_default.host.arch.is_empty());
    assert!(!rep_default.toolchain.rustc.is_empty());
    assert!(!rep_default.toolchain.cargo.is_empty());
    assert!(rep_default.allocation.scheduled_cores >= 1);
    assert_eq!(rep_default.allocation.source, "available_parallelism");
    assert!(
        rep_default
            .allocation
            .observed_load_1m
            .is_some_and(|v| v.is_finite() && v >= 0.0),
        "expected finite non-negative observed_load_1m on Linux/macOS, got {:?}",
        rep_default.allocation.observed_load_1m
    );
    assert!(
        rep_default.allocation.recorded_at.ends_with('Z')
            && rep_default.allocation.recorded_at.len() == 20,
        "recorded_at must be UTC ISO-8601: {}",
        rep_default.allocation.recorded_at
    );

    // Explicit FRR_CI_SCHEDULED_CORES override must be honored and attributed.
    let override_path = dir.join("override.json");
    let out_override = Command::new(xtask_bin())
        .args(["ci-lane", LANE_SUPPORTED_CLOSURES, "--repo"])
        .arg(root())
        .arg("--report")
        .arg(&override_path)
        .env("FRR_CI_SCHEDULED_CORES", "16")
        .output()
        .expect("run ci-lane with FRR_CI_SCHEDULED_CORES=16");
    assert_eq!(out_override.status.code(), Some(0));
    let rep_override: LaneReport =
        serde_json::from_str(&fs::read_to_string(&override_path).expect("read override report"))
            .expect("parse override report");
    eprintln!(
        "ci_report_records_allocation (override): alloc={:?}",
        rep_override.allocation
    );
    assert_eq!(rep_override.allocation.scheduled_cores, 16);
    assert_eq!(rep_override.allocation.source, "env:FRR_CI_SCHEDULED_CORES");
}

/// Case 5: executions that actually ran are listed separately from the
/// infrastructure record (§35.3), and an empty wrapper slot is never counted
/// as an execution.
#[test]
fn ci_report_separates_infrastructure() {
    let scratch_repo = scratch("infra-repo");
    let clean_caps_ws = prepare_caps_fixture("infra-clean-caps");
    let linux_def = ci_lane::lane(LANE_X86_64_LINUX).unwrap();

    let steps = vec![
        StepSpec {
            name: "check-caps".to_string(),
            kind: StepSpecKind::Xtask(vec![
                "check-caps".to_string(),
                "--repo".to_string(),
                clean_caps_ws.display().to_string(),
                "--registry".to_string(),
                clean_caps_ws
                    .join("registries/regions.toml")
                    .display()
                    .to_string(),
            ]),
        },
        StepSpec {
            name: WRAPPER_SCRIPT.to_string(),
            kind: StepSpecKind::WrapperSlot {
                script: WRAPPER_SCRIPT.to_string(),
                owner: WRAPPER_OWNER.to_string(),
            },
        },
    ];

    let report = ci_lane::run_steps_for_lane(
        linux_def,
        &steps,
        &test_run_options(
            scratch_repo.clone(),
            "3333333333333333333333333333333333333333",
        ),
    )
    .expect("run lane with empty wrapper slot");

    let val: Json = serde_json::to_value(&report).expect("serialize report");
    eprintln!(
        "ci_report_separates_infrastructure: steps={} executions={} infra={}",
        val["steps"].as_array().unwrap().len(),
        val["executions"].as_array().unwrap().len(),
        val["infrastructure"]
    );

    assert_eq!(report.verdict, LaneVerdict::Green);
    assert_eq!(report.steps.len(), 2);
    assert_eq!(report.steps[0].status, StepStatus::Green);
    assert_eq!(report.steps[1].status, StepStatus::SlotEmpty);
    assert_eq!(report.steps[1].owner.as_deref(), Some(WRAPPER_OWNER));
    assert_eq!(report.steps[1].exit_code, None);

    // `executions` contains ONLY what actually ran, separate from `infrastructure`.
    assert!(val["executions"].is_array());
    assert!(val["infrastructure"].is_object());
    assert!(val["infrastructure"].get("executions").is_none());
    assert!(val["infrastructure"].get("steps").is_none());
    assert_eq!(
        report.executions.len(),
        1,
        "slot-empty wrapper must not appear in executions: {:?}",
        report.executions
    );
    assert_eq!(report.executions[0].step, "check-caps");
    assert!(report.executions[0].started_at.ends_with('Z'));
    assert!(report.executions[0].ended_at.ends_with('Z'));

    // When the wrapper script DOES exist, it executes and enters `executions`.
    let wrapper_file = scratch_repo.join(WRAPPER_SCRIPT);
    fs::create_dir_all(wrapper_file.parent().unwrap()).expect("create e2e dir");
    fs::write(&wrapper_file, "#!/usr/bin/env bash\nexit 0\n").expect("write wrapper script");
    let with_wrapper = ci_lane::run_steps_for_lane(
        linux_def,
        &steps,
        &test_run_options(scratch_repo, "3333333333333333333333333333333333333333"),
    )
    .expect("run lane with present wrapper script");
    assert_eq!(with_wrapper.verdict, LaneVerdict::Green);
    assert_eq!(with_wrapper.steps[1].status, StepStatus::Green);
    assert_eq!(with_wrapper.steps[1].exit_code, Some(0));
    assert_eq!(with_wrapper.executions.len(), 2);
    assert_eq!(with_wrapper.executions[1].step, WRAPPER_SCRIPT);

    // Verify GitHub Actions vs local infrastructure attribution.
    let gha = ci_lane::collect_infrastructure_with(
        |k| match k {
            "GITHUB_ACTIONS" => Some("true".to_string()),
            "RUNNER_NAME" => Some("GitHub Actions 42".to_string()),
            "RUNNER_OS" => Some("Linux".to_string()),
            "ImageOS" => Some("ubuntu24".to_string()),
            _ => None,
        },
        true,
        Some("rch 2.1.37".to_string()),
    );
    assert_eq!(gha.runner, "github-actions");
    assert_eq!(gha.runner_name.as_deref(), Some("GitHub Actions 42"));
    assert_eq!(gha.runner_os.as_deref(), Some("Linux"));
    assert_eq!(gha.image_os.as_deref(), Some("ubuntu24"));
    assert!(gha.via_rch);
    assert_eq!(gha.rch_version.as_deref(), Some("rch 2.1.37"));

    let local = ci_lane::collect_infrastructure_with(|_| None, false, None);
    assert_eq!(local.runner, "local");
    assert!(!local.via_rch);
    assert_eq!(local.rch_version, None);
}

fn synthetic_report(lane_id: &str, commit: &str, steps: Vec<StepRecord>) -> LaneReport {
    let any_red = steps.iter().any(|s| s.status == StepStatus::Red);
    let (status, verdict) = if steps.is_empty() {
        ("empty".to_string(), LaneVerdict::Empty)
    } else if any_red {
        ("red".to_string(), LaneVerdict::Red)
    } else {
        ("green".to_string(), LaneVerdict::Green)
    };
    LaneReport {
        schema: REPORT_SCHEMA.to_string(),
        commit: commit.to_string(),
        lane: lane_id.to_string(),
        status,
        owners: vec!["BD-0004".to_string()],
        toolchain: ci_lane::ToolchainInfo {
            rustc: "rustc 1.100.0".to_string(),
            cargo: "cargo 1.100.0".to_string(),
        },
        host: ci_lane::HostInfo {
            hostname: "ci-host".to_string(),
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
        },
        allocation: ci_lane::AllocationInfo {
            scheduled_cores: 4,
            source: "available_parallelism".to_string(),
            observed_load_1m: Some(1.0),
            recorded_at: "2026-12-01T00:00:00Z".to_string(),
        },
        steps,
        executions: Vec::new(),
        infrastructure: ci_lane::InfrastructureInfo {
            runner: "local".to_string(),
            runner_name: None,
            runner_os: None,
            image_os: None,
            via_rch: false,
            rch_version: None,
        },
        verdict,
    }
}

fn step_green(name: &str) -> StepRecord {
    StepRecord {
        name: name.to_string(),
        command: format!("xtask {name}"),
        exit_code: Some(0),
        duration_ms: 10,
        status: StepStatus::Green,
        rule_names: Vec::new(),
        failed_tests: Vec::new(),
        owner: None,
    }
}

fn step_red(name: &str, rules: &[&str]) -> StepRecord {
    StepRecord {
        name: name.to_string(),
        command: format!("xtask {name}"),
        exit_code: Some(3),
        duration_ms: 10,
        status: StepStatus::Red,
        rule_names: rules.iter().map(|s| (*s).to_string()).collect(),
        failed_tests: Vec::new(),
        owner: None,
    }
}

#[test]
fn freight_requires_both_profiles_on_both_reference_lanes() {
    let registry = ExpectedRedRegistry {
        expected_red: vec![],
    };
    let pair = [LANE_X86_64_LINUX, LANE_AARCH64_MACOS].map(|lane| {
        let names = [
            "test-debug",
            "test-release",
            "freight-journey-debug",
            "freight-journey-release",
        ];
        synthetic_report(
            lane,
            "same-revision",
            names.into_iter().map(step_green).collect(),
        )
    });
    let control = ci_lane::merge_reports(&pair, &registry);
    assert_eq!(control.exit, 0, "{control:?}");
    for (idx, report) in pair.iter().enumerate() {
        let one = ci_lane::merge_reports(std::slice::from_ref(report), &registry);
        assert!(
            one.blocking_reasons
                .iter()
                .any(|s| s.contains(&pair[1 - idx].lane))
        );
        for (step, original) in report.steps.iter().enumerate() {
            for duplicate in [false, true] {
                let mut changed = pair.clone();
                if duplicate {
                    changed[idx].steps.push(original.clone());
                } else {
                    changed[idx].steps.remove(step);
                }
                let verdict = ci_lane::merge_reports(&changed, &registry);
                eprintln!(
                    "lane={} step={} duplicate={duplicate} {:?}",
                    report.lane, original.name, verdict.blocking_reasons
                );
                assert_ne!(verdict.exit, 0);
                assert!(
                    verdict
                        .blocking_reasons
                        .iter()
                        .any(|s| s.contains(&original.name) && s.contains(&report.lane))
                );
            }
        }
    }
}

/// Case 6: a registered expected-red M0 criterion allows merge while an
/// unregistered red step, an extra unregistered rule, a commit mismatch, or a
/// missing required lane blocks merge.
#[test]
fn ci_expected_red_allowed() {
    // Committed registry ships empty and passes `registry-check registries`.
    let committed = ci_lane::load_expected_red(&root().join(DEFAULT_EXPECTED_RED))
        .expect("committed registries/ci_expected_red.toml parses");
    assert!(
        committed.expected_red.is_empty(),
        "BD-0004 ships registries/ci_expected_red.toml empty (BD-0047 fills it)"
    );
    let reg_report = registry::run(&registry::Options {
        repo: root(),
        target: DEFAULT_EXPECTED_RED.to_string(),
    })
    .expect("registry-check on ci_expected_red.toml");
    assert_eq!(
        reg_report.exit(),
        registry::EXIT_OK,
        "ci_expected_red.toml must pass registry-check: {:?}",
        reg_report.violations
    );

    let reg_toml = r#"
[[expected_red]]
lane = "*"
step = "check-det"
rule = "det/undeclared-class"
missing_capability = "D0 class metadata on frr-core"
owner = "BD-0012.2"
"#;
    let reg = ci_lane::parse_expected_red(reg_toml, "fixture").expect("parse fixture registry");
    let commit = "4444444444444444444444444444444444444444";

    // 1. Registered expected-red rule on both lanes -> ALLOW (exit 0).
    let linux_exp = synthetic_report(
        LANE_X86_64_LINUX,
        commit,
        vec![
            step_green("fmt"),
            step_red("check-det", &["det/undeclared-class"]),
        ],
    );
    let macos_exp = synthetic_report(
        LANE_AARCH64_MACOS,
        commit,
        vec![
            step_green("fmt"),
            step_red("check-det", &["det/undeclared-class"]),
        ],
    );
    let allow = ci_lane::merge_reports(&[linux_exp.clone(), macos_exp.clone()], &reg);
    eprintln!("ci_expected_red_allowed (registered): {allow:?}");
    assert_eq!(allow.verdict, "allow");
    assert_eq!(allow.exit, ci_lane::EXIT_OK);
    assert!(allow.blocking_reasons.is_empty());
    assert_eq!(allow.allowed_expected_red.len(), 2);
    assert_eq!(allow.allowed_expected_red[0].owner, "BD-0012.2");

    // 2. Same registry + an unregistered red step -> BLOCK (exit 3).
    let linux_unreg = synthetic_report(
        LANE_X86_64_LINUX,
        commit,
        vec![
            step_red("clippy", &[]),
            step_red("check-det", &["det/undeclared-class"]),
        ],
    );
    let block_step = ci_lane::merge_reports(&[linux_unreg.clone(), macos_exp.clone()], &reg);
    eprintln!("ci_expected_red_allowed (unregistered step): {block_step:?}");
    assert_eq!(block_step.verdict, "block");
    assert_eq!(block_step.exit, ci_lane::EXIT_VIOLATIONS);
    assert!(
        block_step
            .blocking_reasons
            .iter()
            .any(|r| r.contains(LANE_X86_64_LINUX) && r.contains("clippy")),
        "blocking reasons must name lane and unregistered step: {:?}",
        block_step.blocking_reasons
    );

    // 3. Extra unregistered rule alongside a registered rule -> BLOCK (exit 3).
    let linux_extra_rule = synthetic_report(
        LANE_X86_64_LINUX,
        commit,
        vec![step_red(
            "check-det",
            &["det/undeclared-class", "det/ambient-time"],
        )],
    );
    let block_rule = ci_lane::merge_reports(&[linux_extra_rule, macos_exp.clone()], &reg);
    assert_eq!(block_rule.verdict, "block");
    assert!(
        block_rule
            .blocking_reasons
            .iter()
            .any(|r| r.contains("det/ambient-time")),
        "unregistered rule must block even when sibling rule is registered: {:?}",
        block_rule.blocking_reasons
    );

    // 4. Commit mismatch between lanes -> BLOCK (exit 3).
    let macos_other_commit = synthetic_report(
        LANE_AARCH64_MACOS,
        "5555555555555555555555555555555555555555",
        vec![step_green("fmt")],
    );
    let block_commit = ci_lane::merge_reports(&[linux_exp.clone(), macos_other_commit], &reg);
    assert_eq!(block_commit.verdict, "block");
    assert!(
        block_commit
            .blocking_reasons
            .iter()
            .any(|r| r.contains("same commit")),
        "commit mismatch must block: {:?}",
        block_commit.blocking_reasons
    );

    // 5. Missing one required per-change lane -> BLOCK (exit 3).
    let block_missing = ci_lane::merge_reports(std::slice::from_ref(&linux_exp), &reg);
    assert_eq!(block_missing.verdict, "block");
    assert!(
        block_missing
            .blocking_reasons
            .iter()
            .any(|r| r.contains(LANE_AARCH64_MACOS)),
        "missing required lane must block: {:?}",
        block_missing.blocking_reasons
    );

    // 6. Real `xtask ci-merge` CLI exit codes: 0 when allowed, 3 when blocked.
    let dir = scratch("merge-cli");
    let reg_path = dir.join("expected_red.toml");
    let linux_ok_path = dir.join("linux_exp.json");
    let linux_bad_path = dir.join("linux_unreg.json");
    let macos_path = dir.join("macos_exp.json");
    fs::write(&reg_path, reg_toml).unwrap();
    fs::write(
        &linux_ok_path,
        serde_json::to_string_pretty(&linux_exp).unwrap(),
    )
    .unwrap();
    fs::write(
        &linux_bad_path,
        serde_json::to_string_pretty(&linux_unreg).unwrap(),
    )
    .unwrap();
    fs::write(
        &macos_path,
        serde_json::to_string_pretty(&macos_exp).unwrap(),
    )
    .unwrap();

    let cli_ok = Command::new(xtask_bin())
        .arg("ci-merge")
        .arg(&linux_ok_path)
        .arg(&macos_path)
        .arg("--expected-red")
        .arg(&reg_path)
        .output()
        .expect("run xtask ci-merge allow");
    assert_eq!(
        cli_ok.status.code(),
        Some(0),
        "ci-merge allow stderr: {}",
        String::from_utf8_lossy(&cli_ok.stderr)
    );

    let cli_block = Command::new(xtask_bin())
        .arg("ci-merge")
        .arg(&linux_bad_path)
        .arg(&macos_path)
        .arg("--expected-red")
        .arg(&reg_path)
        .output()
        .expect("run xtask ci-merge block");
    assert_eq!(
        cli_block.status.code(),
        Some(3),
        "ci-merge block stderr: {}",
        String::from_utf8_lossy(&cli_block.stderr)
    );
    assert!(
        String::from_utf8_lossy(&cli_block.stderr).contains("clippy"),
        "ci-merge stderr must explain why it blocked"
    );

    // 7. Whole-step expected-red registration (`step` set, `rule` omitted or empty)
    //    for one lane covers that lane's red step so merge passes, while the same
    //    step failing on the unregistered lane or a different step failing on the
    //    registered lane both block and name the failing step.
    let whole_step_toml = r#"
[[expected_red]]
lane = "lane-x86_64-linux"
step = "test-debug"
missing_capability = "x86_64 M0 acceptance fixture pending"
owner = "BD-0047"
"#;
    let whole_step_reg =
        ci_lane::parse_expected_red(whole_step_toml, "whole-step").expect("parse whole-step reg");
    let whole_step_empty_rule_toml = r#"
[[expected_red]]
lane = "lane-x86_64-linux"
step = "test-debug"
rule = ""
missing_capability = "x86_64 M0 acceptance fixture pending"
owner = "BD-0047"
"#;
    let whole_step_empty_rule_reg =
        ci_lane::parse_expected_red(whole_step_empty_rule_toml, "whole-step-empty-rule")
            .expect("parse whole-step empty-rule reg");
    let other_step_toml = r#"
[[expected_red]]
lane = "lane-x86_64-linux"
step = "test-release"
missing_capability = "release M0 acceptance fixture pending"
owner = "BD-0047"
"#;
    let other_step_reg =
        ci_lane::parse_expected_red(other_step_toml, "other-step").expect("parse other-step reg");

    let linux_step_red = synthetic_report(
        LANE_X86_64_LINUX,
        commit,
        vec![step_green("fmt"), step_red("test-debug", &[])],
    );
    let linux_all_green = synthetic_report(
        LANE_X86_64_LINUX,
        commit,
        vec![step_green("fmt"), step_green("test-debug")],
    );
    let macos_all_green = synthetic_report(
        LANE_AARCH64_MACOS,
        commit,
        vec![step_green("fmt"), step_green("test-debug")],
    );
    let macos_step_red = synthetic_report(
        LANE_AARCH64_MACOS,
        commit,
        vec![step_green("fmt"), step_red("test-debug", &[])],
    );

    for (label, reg_case) in [
        ("omitted rule", &whole_step_reg),
        ("empty rule", &whole_step_empty_rule_reg),
    ] {
        let allow_whole =
            ci_lane::merge_reports(&[linux_step_red.clone(), macos_all_green.clone()], reg_case);
        eprintln!("ci_expected_red_allowed (whole-step {label}): {allow_whole:?}");
        assert_eq!(
            allow_whole.verdict, "allow",
            "whole-step ({label}) must allow registered lane's red step: {:?}",
            allow_whole.blocking_reasons
        );
        assert_eq!(allow_whole.exit, ci_lane::EXIT_OK);
        assert!(allow_whole.blocking_reasons.is_empty());
        assert_eq!(allow_whole.allowed_expected_red.len(), 1);
        assert_eq!(allow_whole.allowed_expected_red[0].lane, LANE_X86_64_LINUX);
        assert_eq!(allow_whole.allowed_expected_red[0].step, "test-debug");
        assert_eq!(allow_whole.allowed_expected_red[0].owner, "BD-0047");
    }

    // Negative A: same step registered ONLY for lane-x86_64-linux must NOT cover
    // lane-aarch64-macos failing that step.
    let block_other_lane =
        ci_lane::merge_reports(&[linux_all_green, macos_step_red], &whole_step_reg);
    eprintln!("ci_expected_red_allowed (whole-step other lane): {block_other_lane:?}");
    assert_eq!(block_other_lane.verdict, "block");
    assert_eq!(block_other_lane.exit, ci_lane::EXIT_VIOLATIONS);
    assert!(
        block_other_lane
            .blocking_reasons
            .iter()
            .any(|r| r.contains(LANE_AARCH64_MACOS) && r.contains("test-debug")),
        "other-lane failure must block naming lane and step: {:?}",
        block_other_lane.blocking_reasons
    );

    // Negative B: whole-step row for a different step (`test-release`) must NOT
    // cover `test-debug` failing on the same lane.
    let block_other_step =
        ci_lane::merge_reports(&[linux_step_red, macos_all_green], &other_step_reg);
    eprintln!("ci_expected_red_allowed (whole-step different step): {block_other_step:?}");
    assert_eq!(block_other_step.verdict, "block");
    assert_eq!(block_other_step.exit, ci_lane::EXIT_VIOLATIONS);
    assert!(
        block_other_step
            .blocking_reasons
            .iter()
            .any(|r| r.contains(LANE_X86_64_LINUX) && r.contains("test-debug")),
        "different-step row must block naming lane and failing step: {:?}",
        block_other_step.blocking_reasons
    );
}

/// Case 7: a clean commit passing real checks and tests is green on both lanes
/// and allowed by `ci-merge` with the empty committed expected-red registry.
#[test]
fn ci_clean_commit_green() {
    let clean_det_ws = prepare_det_fixture("clean-commit-det", false);
    let clean_caps_ws = prepare_caps_fixture("clean-commit-caps");
    let empty_wrapper_repo = scratch("clean-commit-repo");
    let commit = "6666666666666666666666666666666666666666";

    let linux_def = ci_lane::lane(LANE_X86_64_LINUX).unwrap();
    let macos_def = ci_lane::lane(LANE_AARCH64_MACOS).unwrap();

    let mut reports = Vec::new();
    for def in [linux_def, macos_def] {
        let crate_dir = prepare_crate_fixture(
            &format!("passing-crate-{}", def.id),
            "xtask/tests/fixtures/ci_lane/passing_crate",
        );
        let passing_manifest = crate_dir.join("Cargo.toml");
        let target_dir = crate_dir.join("target");
        let steps = vec![
            StepSpec {
                name: "check-det".to_string(),
                kind: StepSpecKind::Xtask(vec![
                    "check-det".to_string(),
                    "--repo".to_string(),
                    clean_det_ws.display().to_string(),
                    "--registry".to_string(),
                    clean_det_ws
                        .join("registries/determinism.toml")
                        .display()
                        .to_string(),
                ]),
            },
            StepSpec {
                name: "check-caps".to_string(),
                kind: StepSpecKind::Xtask(vec![
                    "check-caps".to_string(),
                    "--repo".to_string(),
                    clean_caps_ws.display().to_string(),
                    "--registry".to_string(),
                    clean_caps_ws
                        .join("registries/regions.toml")
                        .display()
                        .to_string(),
                ]),
            },
            StepSpec {
                name: "test-debug".to_string(),
                kind: StepSpecKind::Cargo(vec![
                    "test".to_string(),
                    "--offline".to_string(),
                    "--manifest-path".to_string(),
                    passing_manifest.display().to_string(),
                    "--target-dir".to_string(),
                    target_dir.display().to_string(),
                ]),
            },
            StepSpec {
                name: WRAPPER_SCRIPT.to_string(),
                kind: StepSpecKind::WrapperSlot {
                    script: WRAPPER_SCRIPT.to_string(),
                    owner: WRAPPER_OWNER.to_string(),
                },
            },
        ];
        let report = ci_lane::run_steps_for_lane(
            def,
            &steps,
            &test_run_options(empty_wrapper_repo.clone(), commit),
        )
        .expect("run clean commit lane");
        eprintln!(
            "ci_clean_commit_green: lane={} verdict={:?} steps={} executed={}",
            report.lane,
            report.verdict,
            report.steps.len(),
            report.executions.len()
        );
        assert_eq!(report.verdict, LaneVerdict::Green);
        assert_eq!(report.status, "green");
        assert_eq!(report.exit_code(), ci_lane::EXIT_OK);
        assert_eq!(report.executions.len(), 3);
        assert_eq!(report.steps[3].status, StepStatus::SlotEmpty);
        for s in &report.steps {
            assert!(
                s.rule_names.is_empty(),
                "clean step {} had rules {:?}",
                s.name,
                s.rule_names
            );
            assert!(
                s.failed_tests.is_empty(),
                "clean step {} had failed tests {:?}",
                s.name,
                s.failed_tests
            );
        }
        reports.push(report);
    }

    let empty_registry = ci_lane::load_expected_red(&root().join(DEFAULT_EXPECTED_RED))
        .expect("load empty committed expected-red registry");
    let merge = ci_lane::merge_reports(&reports, &empty_registry);
    assert_eq!(merge.verdict, "allow");
    assert_eq!(merge.exit, ci_lane::EXIT_OK);
    assert!(merge.blocking_reasons.is_empty());
    assert!(merge.allowed_expected_red.is_empty());
}

/// Case 8 (mutation): a mutant lane runner that drops `rule_names` from the
/// failing step record is caught (killed) by Test 2's assertion contract, and
/// `extract_rule_names` parses rule names from the check's own output rather
/// than a hard-coded list.
#[test]
fn ci_lane_report_rule_names_from_output() {
    let planted_ws = prepare_det_fixture("det-mutant", true);
    let clean_caps_ws = prepare_caps_fixture("det-mutant-caps");
    let steps = planted_det_steps(&planted_ws, &clean_caps_ws);
    let linux_def = ci_lane::lane(LANE_X86_64_LINUX).unwrap();
    let opts = test_run_options(root(), "7777777777777777777777777777777777777777");

    // Control: the real runner populates `rule_names` from `check-det` output
    // and satisfies Test 2's contract.
    let real_report =
        ci_lane::run_steps_for_lane(linux_def, &steps, &opts).expect("real runner report");
    verify_planted_det_report(&real_report)
        .expect("real runner report must pass Test 2's assertion contract");

    // Mutant: identical execution except `rule_names` are dropped (`Vec::new()`).
    let mutant_report =
        ci_lane::run_steps_with_rule_extractor(linux_def, &steps, &opts, |_stdout, _stderr| {
            Vec::new()
        })
        .expect("mutant runner report");
    assert_eq!(mutant_report.verdict, LaneVerdict::Red);
    assert!(
        mutant_report.steps[0].rule_names.is_empty(),
        "mutant must drop rule_names"
    );
    let err = verify_planted_det_report(&mutant_report)
        .expect_err("Test 2's assertion contract must fail against a mutant that drops rule_names");
    eprintln!("ci_lane_report_rule_names_from_output: mutant killed with: {err}");
    assert!(
        err.contains("det/ambient-time"),
        "unexpected kill error: {err}"
    );

    // Prove rule extraction reads the check's own output (not a hard-coded list),
    // including the stderr-only fallback when stdout carries no rule JSON.
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"check\":\"custom\",\"rule\":\"custom/unseen-rule-999\",\"detail\":\"synthetic\"}\n",
            ""
        ),
        vec!["custom/unseen-rule-999"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "",
            "{\"check\":\"check-det\",\"rule\":\"det/stderr-only-rule\",\"detail\":\"emitted on stderr\"}\n"
        ),
        vec!["det/stderr-only-rule"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "non-json diagnostic line on stdout\n",
            "{\"rule\":\"stderr/fallback-rule\"}\n"
        ),
        vec!["stderr/fallback-rule"]
    );
    assert_eq!(
        ci_lane::extract_rule_names(
            "{\"rule\":\"stdout/primary-rule\"}\n",
            "{\"rule\":\"stderr/ignored-rule\"}\n"
        ),
        vec!["stdout/primary-rule"]
    );
}

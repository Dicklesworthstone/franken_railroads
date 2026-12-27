//! BDX-0019. One contract for both required lanes, merge and the exit review.
//! The history window comes from Git, independently of which reports survived.

use super::{
    ExpectedRedRegistry, LANE_AARCH64_MACOS, LANE_X86_64_LINUX, LaneDef, LaneReport, LaneVerdict,
    REPORT_SCHEMA, REQUIRED_PER_CHANGE_LANES, StepDef, StepKindDef, StepStatus,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
    process::{Command, ExitCode},
};

pub const ARGS: &[&str] = &[
    "run",
    "--quiet",
    "--locked",
    "-p",
    "frr-harness",
    "--bin",
    "frr-harness",
    "--",
    "claim-lint",
    "required",
];
pub const STEP: StepDef = StepDef {
    name: "claim_lint",
    kind: StepKindDef::Cargo(ARGS),
};
const CRITERION: &str = "M0.standing.GATE-EPI-7";
const WORKFLOW: &str = ".github/workflows/lanes.yml";
const ALLOWLIST: &str = "registries/claim_lint_allowlist.toml";
const CONTROLS: [&str; 8] = [
    "case1", "case2", "case3", "case6", "case7", "case8", "case10", "case11",
];
// BD-0021.2's original m0_claim_lint fixture pin.
const MANIFEST: &str = "c09448f045aff447684bb5d80164daadf7cb65db14fc69282bbce8bdd824eda5";

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

pub(super) fn is_sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The actual checker output, kept with the execution that produced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub criterion: String,
    pub check: String,
    pub lint: String,
    pub allowlist: String,
    pub allowlist_sha256: String,
    pub files_scanned: usize,
    pub occurrences: usize,
    pub findings: usize,
    pub details: Vec<Value>,
    pub unused_rows: Vec<String>,
    pub controls: Vec<String>,
    pub manifest_sha256: String,
}

impl Evidence {
    pub fn valid(&self) -> bool {
        self.criterion == CRITERION
            && self.check == STEP.name
            && self.lint == "frr-claim::lint/1"
            && self.allowlist == ALLOWLIST
            && self.allowlist_sha256
                == digest(include_bytes!(
                    "../../../registries/claim_lint_allowlist.toml"
                ))
            && self.files_scanned >= 4
            && self.findings == 0
            && self.details.is_empty()
            && self.controls == CONTROLS
            && self.manifest_sha256 == MANIFEST
    }
}

pub fn not_expected_red(registry: &ExpectedRedRegistry) -> bool {
    !registry.expected_red.iter().any(|r| {
        [
            r.step.as_deref(),
            r.rule.as_deref(),
            Some(r.missing_capability.as_str()),
        ]
        .into_iter()
        .flatten()
        .any(|k| {
            matches!(
                k,
                "claim_lint" | "claim-lint" | CRITERION | "GATE-EPI-7" | "MKR-BD-0021-CLAIM-LINT"
            )
        })
    })
}

pub fn verify_lane(report: &LaneReport) -> Result<(), &'static str> {
    let host = (report.host.arch.as_str(), report.host.os.as_str());
    match (report.lane.as_str(), host) {
        (LANE_X86_64_LINUX, ("x86_64", "linux")) | (LANE_AARCH64_MACOS, ("aarch64", "macos")) => {}
        _ => return Err("wrong reference host"),
    }
    let mut steps = report.steps.iter().filter(|s| s.name == STEP.name);
    let mut executions = report.executions.iter().filter(|e| e.step == STEP.name);
    let Some(step) = steps.next() else {
        return Err("missing step");
    };
    if steps.next().is_some() {
        return Err("duplicate step");
    }
    let Some(exec) = executions.next() else {
        return Err("step was not executed");
    };
    if executions.next().is_some() {
        return Err("duplicate execution");
    }
    let args = ARGS.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let expected = super::build_cargo_argv(&args, report.infrastructure.via_rch).2;
    if step.status != StepStatus::Green
        || step.exit_code != Some(0)
        || !step.failed_tests.is_empty()
        || !step.rule_names.is_empty()
        || step.command != expected
        || exec.command != expected
        || exec.status != StepStatus::Green
        || exec.exit_code != 0
        || exec.duration_ms != step.duration_ms
        || exec.started_at.is_empty()
        || exec.ended_at.is_empty()
        || !exec.claim_lint.as_ref().is_some_and(Evidence::valid)
    {
        return Err("incomplete or unsuccessful execution");
    }
    Ok(())
}

fn check_lane(report: &LaneReport, commit: &str) -> Result<(), &'static str> {
    if report.schema != REPORT_SCHEMA || report.commit != commit {
        return Err("wrong report schema or revision");
    }
    if report.infrastructure.runner != "github-actions"
        || report.infrastructure.run_id.unwrap_or(0) == 0
        || report.infrastructure.run_attempt.unwrap_or(0) == 0
    {
        return Err("missing Actions run identity");
    }
    if report.status != "green"
        || report.verdict != LaneVerdict::Green
        || report.steps.iter().any(|s| s.status == StepStatus::Red)
    {
        return Err("lane not green");
    }
    #[cfg(feature = "mut-ci-skip-as-green")]
    if report
        .steps
        .iter()
        .any(|s| s.name == STEP.name && s.status == StepStatus::SlotEmpty)
    {
        eprintln!("MUTANT_ACTIVATED: mut-ci-skip-as-green");
        return Ok(());
    }
    verify_lane(report)
}

/// Evaluate exactly the revisions supplied by the independent Git walk.
pub fn extract(commits: &[String], reports: &[LaneReport]) -> Result<Value, String> {
    let window: BTreeSet<_> = commits.iter().map(String::as_str).collect();
    let mut by_commit = BTreeMap::new();
    for r in reports {
        if !window.contains(r.commit.as_str())
            || !REQUIRED_PER_CHANGE_LANES.contains(&r.lane.as_str())
        {
            return Err(format!("unexpected report {} {}", r.commit, r.lane));
        }
        if by_commit
            .insert((r.commit.as_str(), r.lane.as_str()), r)
            .is_some()
        {
            return Err(format!("duplicate report {} {}", r.commit, r.lane));
        }
    }
    review(commits, |commit, lane| {
        Ok(by_commit.get(&(commit, lane)).map(|&r| Cow::Borrowed(r)))
    })
}

// Keep only one full lane report in memory when reading the archive. The
// report source cannot change the denominator or select the required lanes.
fn review<'a>(
    commits: &[String],
    mut read: impl FnMut(&str, &str) -> Result<Option<Cow<'a, LaneReport>>, String>,
) -> Result<Value, String> {
    if commits.is_empty()
        || commits.iter().collect::<BTreeSet<_>>().len() != commits.len()
        || !commits.iter().all(|s| is_sha(s))
    {
        return Err("empty, duplicate or malformed commit window".into());
    }
    let mut owners = BTreeMap::new();
    let mut runs = Vec::new();
    let mut exceptions = Vec::new();
    let mut total = 0usize;
    for commit in commits {
        let before = exceptions.len();
        let mut run = None;
        let mut attempts = BTreeMap::new();
        let mut missing = Vec::new();
        for lane in REQUIRED_PER_CHANGE_LANES {
            let Some(report) = read(commit, lane)? else {
                missing.push(lane);
                continue;
            };
            total += 1;
            if report.lane != lane || &report.commit != commit {
                return Err(format!(
                    "{commit}/{lane}: report does not match its revision and lane"
                ));
            }
            let id = report.infrastructure.run_id;
            let result = if run.is_some() && id != run {
                Err("the two lanes belong to different Actions runs")
            } else {
                run = id;
                check_lane(&report, commit)
            };
            if let Err(reason) = result {
                exceptions.push(json!({"commit":commit,"lane":lane,"reason":reason}));
            } else {
                attempts.insert(lane, report.infrastructure.run_attempt);
            }
        }
        for lane in missing {
            #[cfg(feature = "mut-ci-one-lane-ok")]
            if !attempts.is_empty() {
                eprintln!("MUTANT_ACTIVATED: mut-ci-one-lane-ok");
                continue;
            }
            exceptions.push(json!({"commit":commit,"lane":lane,"reason":"missing lane report"}));
        }
        if before == exceptions.len() {
            let id = run.ok_or("green report without Actions run")?;
            if let Some(other) = owners.insert(id, commit) {
                return Err(format!("Actions run {id} reused for {other} and {commit}"));
            }
            // Re-running only failed jobs keeps an earlier green lane at
            // its original attempt. Both still belong to this one run.
            runs.push(json!({"commit":commit,"run_id":id,"attempts":attempts}));
        }
    }
    let ungreen = commits.len() - runs.len();
    Ok(json!({
        "criterion":CRITERION,"first":commits[0],"last":commits.last(),
        "merged_commits":commits.len(),"green_commits":runs.len(),
        "ungreen_commits":ungreen,"lane_reports":total,"exceptions":exceptions,
        "green_runs":runs,"verdict": if ungreen == 0 {"Pass"} else {"Fail"}
    }))
}

// This reader recognizes the project's literal Actions job form only. It
// refuses conditionals, aliases and error overrides on the checked steps.
// The executable list itself comes from the typed lane definitions.
fn action<'a>(
    workflow: &'a str,
    id: &str,
    name: &str,
    runner: &str,
) -> Result<Vec<&'a str>, String> {
    let key = format!("  {id}:");
    let bad = || format!("{id}: missing, conditional or advisory {name} action");
    let mut jobs = workflow
        .split_once("\njobs:\n")
        .ok_or_else(bad)?
        .1
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'));
    if jobs.clone().filter(|l| *l == key).count() != 1 {
        return Err(bad());
    }
    jobs.find(|l| *l == key).ok_or_else(bad)?;
    let body: Vec<_> = jobs.take_while(|l| l.starts_with("    ")).collect();
    let (header, steps) = body
        .iter()
        .position(|l| *l == "    steps:")
        .map(|i| body.split_at(i))
        .ok_or_else(bad)?;
    let mut expected = vec![format!("    runs-on: {runner}")];
    if id == "merge" {
        expected.push("    needs: [lane-x86_64-linux, lane-aarch64-macos]".into());
        expected.push("    if: ${{ !cancelled() && github.event_name != 'schedule' }}".into());
    } else {
        expected.push("    if: github.event_name != 'schedule'".into());
    }
    for &line in header {
        if line
            .strip_prefix("    timeout-minutes: ")
            .is_some_and(|n| n.parse::<u32>().is_ok_and(|x| x > 0))
        {
            continue;
        }
        let pos = expected.iter().position(|e| e == line).ok_or_else(bad)?;
        expected.remove(pos);
    }
    let marker = format!("      - name: {name}");
    let mut found = steps
        .iter()
        .enumerate()
        .filter_map(|(i, line)| (*line == marker).then_some(i));
    let pos = found.next().ok_or_else(bad)?;
    if !expected.is_empty()
        || found.next().is_some()
        || steps[1..].iter().any(|l| !l.starts_with("      "))
    {
        return Err(bad());
    }
    Ok(steps[pos + 1..]
        .iter()
        .copied()
        .take_while(|l| !l.starts_with("      - "))
        .collect())
}

pub fn required_on_both_lanes(workflow: &str, lanes: &[LaneDef]) -> Result<(), String> {
    let trigger = workflow
        .split_once("\non:\n")
        .and_then(|(_, v)| v.split_once("\npermissions:").map(|(head, _)| head))
        .ok_or("missing lane trigger")?;
    let events = trigger
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>();
    if events
        != [
            "  push:",
            "    branches: [main]",
            "  pull_request:",
            "    branches: [main]",
            "  merge_group:",
            "    types: [checks_requested]",
            "  workflow_dispatch:",
            "  schedule:",
            "    - cron: \"0 4 * * *\"",
            "concurrency:",
            "  group: lanes-${{ github.ref }}-${{ github.event_name }}-${{ github.event_name == 'push' && github.sha || 'active' }}",
            "  cancel-in-progress: false",
        ]
    {
        return Err(
            "expected main, pull request and merge queue triggers without dropping landed commits"
                .into(),
        );
    }
    for (id, runner) in [
        (LANE_X86_64_LINUX, "ubuntu-24.04"),
        (LANE_AARCH64_MACOS, "macos-15"),
    ] {
        let mut matched = lanes.iter().filter(|l| l.id == id);
        let lane = matched.next().ok_or_else(|| format!("missing {id}"))?;
        let checks = lane
            .steps
            .iter()
            .filter(|s| s.name == STEP.name)
            .collect::<Vec<_>>();
        if matched.next().is_some() || checks != [&STEP] {
            return Err(format!("{id}: expected one required claim_lint execution"));
        }
        let lines = action(workflow, id, &format!("Run {id}"), runner)?;
        let command = format!(
            "        run: rch exec -- cargo run -p xtask --locked -- ci-lane {id} --report \"$RUNNER_TEMP/{id}.json\""
        );
        if lines != ["        shell: bash", command.as_str()] {
            return Err(format!("{id}: conditional, overridden or missing command"));
        }
    }
    let merge = action(
        workflow,
        "merge",
        "Evaluate both-ISA merge gate",
        "ubuntu-24.04",
    )?;
    if merge
        != [
            r##"        shell: bash"##,
            r##"        run: |"##,
            r##"          set -euo pipefail"##,
            r##"          shopt -s nullglob"##,
            r##"          reports=("$RUNNER_TEMP"/reports/lane-*.json)"##,
            r##"          if [ "${#reports[@]}" -eq 0 ]; then"##,
            r##"            echo "ci-merge: neither reference lane produced a report" >&2"##,
            r##"            exit 3"##,
            r##"          fi"##,
            r##"          rch exec -- cargo run -p xtask --locked -- ci-merge \"##,
            r##"            "${reports[@]}" \"##,
            r##"            --commit "$GITHUB_SHA" \"##,
            r##"            --expected-red registries/ci_expected_red.toml \"##,
            r##"            --out "$RUNNER_TEMP/merge-report.json""##,
        ]
    {
        return Err("merge: missing or advisory two-lane decision".into());
    }
    Ok(())
}

fn config() -> Result<Value, String> {
    let workflow = fs::read_to_string(WORKFLOW).map_err(|e| e.to_string())?;
    required_on_both_lanes(&workflow, super::all_lanes())?;
    let fixtures = fs::read("fixtures/claim_lint/cases.json").map_err(|e| e.to_string())?;
    if digest(&fixtures) != MANIFEST {
        return Err("BD-0021.2 fixture bundle changed".into());
    }
    let registry =
        super::load_expected_red(Path::new(super::DEFAULT_EXPECTED_RED)).map_err(|(_, e)| e)?;
    if !not_expected_red(&registry) {
        return Err("claim_lint appears on expected-red list".into());
    }
    Ok(
        json!({"criterion": CRITERION, "required_on_both_lanes":true,"allow_failure":false,
        "lanes":REQUIRED_PER_CHANGE_LANES,"command":ARGS, "workflow_sha256":digest(workflow.as_bytes()),
        "allowlist_sha256":digest(&fs::read(ALLOWLIST).map_err(|e|e.to_string())?),
        "manifest_sha256":MANIFEST}),
    )
}

fn history(first: &str, last: &str, root: &Path) -> Result<Value, String> {
    if !is_sha(first) || !is_sha(last) {
        return Err("full first and last commit IDs required".into());
    }
    let git = Command::new("git")
        .args(["--no-optional-locks", "rev-list", "--first-parent", last])
        .output()
        .map_err(|e| e.to_string())?;
    if !git.status.success() {
        return Err(String::from_utf8_lossy(&git.stderr).into_owned());
    }
    let text = String::from_utf8(git.stdout).map_err(|e| e.to_string())?;
    let mut commits = Vec::new();
    for sha in text.lines() {
        commits.push(sha.to_owned());
        if sha == first {
            break;
        }
    }
    if commits.last().map(String::as_str) != Some(first)
        || commits.first().map(String::as_str) != Some(last)
    {
        return Err("first commit is not in the supplied first-parent history".into());
    }
    commits.reverse();
    review(&commits, |commit, lane| {
        let p = root.join(commit).join(format!("{lane}.json"));
        let data = match fs::read(&p) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", p.display())),
        };
        let report = serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(Some(Cow::Owned(report)))
    })
}

/// Keep an earlier exit's evidence intact, even for a failed re-run.
pub fn write_new(path: &Path, report: &Value) -> std::io::Result<()> {
    let mut f = fs::File::create_new(path)?;
    writeln!(f, "{report}")
}

pub fn check(args: &[String]) -> ExitCode {
    let (out, result) = match args {
        [op, out] if op == "config" => (out, config()),
        [op, first, last, root, out] if op == "extract" => {
            (out, history(first, last, Path::new(root)))
        }
        _ => {
            eprintln!("usage: gate-epi-7 config OUT | extract FIRST LAST REPORT_DIR OUT");
            return ExitCode::from(super::EXIT_USAGE);
        }
    };
    let (report, code) = match result {
        Ok(v) if v["verdict"] == "Fail" => (v, super::EXIT_VIOLATIONS),
        Ok(v) => (v, super::EXIT_OK),
        Err(e) => {
            eprintln!("GATE-EPI-7: {e}");
            (json!({"error":e}), super::EXIT_VIOLATIONS)
        }
    };
    if let Err(e) = write_new(Path::new(out), &report) {
        eprintln!("GATE-EPI-7: {out}: {e}");
        return ExitCode::from(super::EXIT_IO);
    }
    println!("{report}");
    ExitCode::from(code)
}

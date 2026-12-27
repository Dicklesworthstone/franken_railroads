//! `cargo xtask ci-lane` and `cargo xtask ci-merge` (BD-0004; plan §35.3, §35.4).
//!
//! Defines the §35.4 CI lanes in code so `lane-x86_64-linux` and
//! `lane-aarch64-macos` execute the exact same ordered step list, emits the
//! per-commit `frr-ci-lane-report/1` JSON report (including MF-4 host
//! allocation, rule-named check failures parsed from each check's own output,
//! libtest failed test names, and §35.3 separation of actual executions from
//! infrastructure), and evaluates the both-lanes merge rule against
//! `registries/ci_expected_red.toml`.

pub mod claim;
mod freight;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const REPORT_SCHEMA: &str = "frr-ci-lane-report/1";
pub const DEFAULT_EXPECTED_RED: &str = "registries/ci_expected_red.toml";
pub const WRAPPER_SCRIPT: &str = "e2e/w0_workspace_checks.sh";
pub const WRAPPER_OWNER: &str = "BDX-0002";

pub const LANE_X86_64_LINUX: &str = "lane-x86_64-linux";
pub const LANE_AARCH64_MACOS: &str = "lane-aarch64-macos";
pub const LANE_SUPPORTED_CLOSURES: &str = "lane-supported-closures";
pub const LANE_NATIVE_CROSS_ISA: &str = "lane-native-cross-isa";
pub const LANE_SCHEDULED_PROTOCOL_DATA: &str = "lane-scheduled-protocol-data";
pub const LANE_MILESTONE_RELEASE: &str = "lane-milestone-release";

pub const REQUIRED_PER_CHANGE_LANES: [&str; 2] = [LANE_X86_64_LINUX, LANE_AARCH64_MACOS];

static STEP_SEQ: AtomicU64 = AtomicU64::new(0);

// ------------------------------------------------------------ lane definitions

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKindDef {
    Cargo(&'static [&'static str]),
    Xtask(&'static [&'static str]),
    FreightJourney(&'static str),
    WrapperSlot {
        script: &'static str,
        owner: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepDef {
    pub name: &'static str,
    pub kind: StepKindDef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneDef {
    pub id: &'static str,
    pub tier: &'static str,
    pub target_isa: Option<&'static str>,
    pub owners: &'static [&'static str],
    pub steps: &'static [StepDef],
}

/// The single ordered step list shared by `lane-x86_64-linux` and
/// `lane-aarch64-macos` (§35.4 Per change, pure + BDX-0002 wrapper slot).
pub const PER_CHANGE_PURE_STEPS: &[StepDef] = &[
    StepDef {
        name: "fmt",
        kind: StepKindDef::Cargo(&["fmt", "--all", "--", "--check"]),
    },
    StepDef {
        name: "clippy",
        kind: StepKindDef::Cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--message-format=json",
            "--",
            "-D",
            "warnings",
        ]),
    },
    StepDef {
        name: "check-deps",
        kind: StepKindDef::Xtask(&["check-deps", "--locked"]),
    },
    StepDef {
        name: "check-kernel-closure",
        kind: StepKindDef::Xtask(&["check-kernel-closure", "--locked"]),
    },
    StepDef {
        name: "check-det",
        kind: StepKindDef::Xtask(&["check-det", "--locked"]),
    },
    StepDef {
        name: "check-caps",
        kind: StepKindDef::Xtask(&["check-caps"]),
    },
    StepDef {
        name: "check-lifts",
        kind: StepKindDef::Xtask(&["check-lifts"]),
    },
    StepDef {
        name: "registry-check",
        kind: StepKindDef::Xtask(&["registry-check", "registries"]),
    },
    StepDef {
        name: "loc",
        kind: StepKindDef::Xtask(&["loc"]),
    },
    StepDef {
        name: "deny",
        kind: StepKindDef::Xtask(&["deny"]),
    },
    StepDef {
        name: "plan-check",
        kind: StepKindDef::Xtask(&["plan-check", "--corpus", crate::selftest::MANIFEST]),
    },
    StepDef {
        name: "test-debug",
        kind: StepKindDef::Cargo(&["test", "--workspace", "--locked", "--no-fail-fast"]),
    },
    StepDef {
        name: "test-release",
        kind: StepKindDef::Cargo(&[
            "test",
            "--workspace",
            "--locked",
            "--release",
            "--no-fail-fast",
        ]),
    },
    StepDef {
        name: WRAPPER_SCRIPT,
        kind: StepKindDef::WrapperSlot {
            script: WRAPPER_SCRIPT,
            owner: WRAPPER_OWNER,
        },
    },
    StepDef {
        name: "freight-journey-debug",
        kind: StepKindDef::FreightJourney("debug"),
    },
    StepDef {
        name: "freight-journey-release",
        kind: StepKindDef::FreightJourney("release"),
    },
    claim::STEP,
];

/// Every §35.4 CI lane definition.
pub const LANES: &[LaneDef] = &[
    LaneDef {
        id: LANE_X86_64_LINUX,
        tier: "per-change-pure",
        target_isa: Some("x86_64-unknown-linux-gnu"),
        owners: &["BD-0004"],
        steps: PER_CHANGE_PURE_STEPS,
    },
    LaneDef {
        id: LANE_AARCH64_MACOS,
        tier: "per-change-pure",
        target_isa: Some("aarch64-apple-darwin"),
        owners: &["BD-0004"],
        steps: PER_CHANGE_PURE_STEPS,
    },
    LaneDef {
        id: LANE_SUPPORTED_CLOSURES,
        tier: "per-change-supported-closures",
        target_isa: None,
        owners: &["BD-0213", "WP-64"],
        steps: &[],
    },
    LaneDef {
        id: LANE_NATIVE_CROSS_ISA,
        tier: "native-cross-isa",
        target_isa: None,
        owners: &["BD-0120", "BD-0043", "BD-0044"],
        steps: &[],
    },
    LaneDef {
        id: LANE_SCHEDULED_PROTOCOL_DATA,
        tier: "scheduled-protocol-data",
        target_isa: None,
        owners: &["BD-0043", "BD-0081", "WP-09"],
        steps: &[],
    },
    LaneDef {
        id: LANE_MILESTONE_RELEASE,
        tier: "milestone-release",
        target_isa: None,
        owners: &["WP-64", "BD-0262"],
        steps: &[],
    },
];

pub fn all_lanes() -> &'static [LaneDef] {
    LANES
}

pub fn lane(id: &str) -> Option<&'static LaneDef> {
    LANES.iter().find(|l| l.id == id)
}

pub fn per_change_pure_steps() -> &'static [StepDef] {
    PER_CHANGE_PURE_STEPS
}

// ------------------------------------------------------------ owned step specs

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepSpecKind {
    Cargo(Vec<String>),
    Xtask(Vec<String>),
    FreightJourney(String),
    WrapperSlot { script: String, owner: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepSpec {
    pub name: String,
    pub kind: StepSpecKind,
}

impl From<&StepDef> for StepSpec {
    fn from(def: &StepDef) -> Self {
        let kind = match def.kind {
            StepKindDef::Cargo(args) => {
                StepSpecKind::Cargo(args.iter().map(|s| (*s).to_string()).collect())
            }
            StepKindDef::Xtask(args) => {
                StepSpecKind::Xtask(args.iter().map(|s| (*s).to_string()).collect())
            }
            StepKindDef::FreightJourney(profile) => StepSpecKind::FreightJourney(profile.into()),
            StepKindDef::WrapperSlot { script, owner } => StepSpecKind::WrapperSlot {
                script: script.to_string(),
                owner: owner.to_string(),
            },
        };
        Self {
            name: def.name.to_string(),
            kind,
        }
    }
}

// ------------------------------------------------------------ report schema

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StepStatus {
    Green,
    Red,
    SlotEmpty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LaneVerdict {
    Green,
    Red,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolchainInfo {
    pub rustc: String,
    pub cargo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostInfo {
    pub hostname: String,
    pub os: String,
    pub arch: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocationInfo {
    pub scheduled_cores: usize,
    pub source: String,
    pub observed_load_1m: Option<f64>,
    pub recorded_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepRecord {
    pub name: String,
    pub command: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub status: StepStatus,
    pub rule_names: Vec<String>,
    pub failed_tests: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionRecord {
    /// Captured from the required checker. A zero exit alone is insufficient.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_lint: Option<claim::Evidence>,
    pub step: String,
    pub command: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_ms: u64,
    pub exit_code: i32,
    pub status: StepStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfrastructureInfo {
    pub runner: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner_os: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_os: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_attempt: Option<u32>,
    pub via_rch: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rch_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaneReport {
    pub schema: String,
    pub commit: String,
    pub lane: String,
    pub status: String,
    pub owners: Vec<String>,
    pub toolchain: ToolchainInfo,
    pub host: HostInfo,
    pub allocation: AllocationInfo,
    pub steps: Vec<StepRecord>,
    pub executions: Vec<ExecutionRecord>,
    pub infrastructure: InfrastructureInfo,
    pub verdict: LaneVerdict,
}

impl LaneReport {
    pub fn exit_code(&self) -> u8 {
        match self.verdict {
            LaneVerdict::Green | LaneVerdict::Empty => EXIT_OK,
            LaneVerdict::Red => EXIT_VIOLATIONS,
        }
    }
}

// ------------------------------------------------------------ expected-red registry & merge

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedRedRegistry {
    #[serde(default)]
    pub expected_red: Vec<ExpectedRedRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedRedRow {
    pub lane: String,
    #[serde(default)]
    pub step: Option<String>,
    #[serde(default)]
    pub rule: Option<String>,
    pub missing_capability: String,
    pub owner: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowedExpectedRed {
    pub lane: String,
    pub step: String,
    pub rules: Vec<String>,
    pub missing_capability: String,
    pub owner: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeReport {
    pub schema: String,
    pub commit: Option<String>,
    pub lanes: Vec<String>,
    pub allowed_expected_red: Vec<AllowedExpectedRed>,
    pub blocking_reasons: Vec<String>,
    pub verdict: String,
    pub exit: u8,
}

pub fn load_expected_red(path: &Path) -> Result<ExpectedRedRegistry, (u8, String)> {
    let text =
        fs::read_to_string(path).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
    parse_expected_red(&text, &path.display().to_string())
}

pub fn parse_expected_red(text: &str, label: &str) -> Result<ExpectedRedRegistry, (u8, String)> {
    let reg: ExpectedRedRegistry =
        toml::from_str(text).map_err(|e| (EXIT_USAGE, format!("{label}: {e}")))?;
    for (i, row) in reg.expected_red.iter().enumerate() {
        if row.lane.trim().is_empty() {
            return Err((
                EXIT_USAGE,
                format!("{label}: expected_red[{i}].lane must not be empty"),
            ));
        }
        if row.lane != "*" && lane(&row.lane).is_none() {
            return Err((
                EXIT_USAGE,
                format!("{label}: expected_red[{i}].lane `{}` is unknown", row.lane),
            ));
        }
        let has_step = row.step.as_deref().is_some_and(|s| !s.trim().is_empty());
        let has_rule = row.rule.as_deref().is_some_and(|s| !s.trim().is_empty());
        if !has_step && !has_rule {
            return Err((
                EXIT_USAGE,
                format!("{label}: expected_red[{i}] must set `step` or `rule`"),
            ));
        }
        if row.missing_capability.trim().is_empty() {
            return Err((
                EXIT_USAGE,
                format!("{label}: expected_red[{i}].missing_capability must not be empty"),
            ));
        }
        if row.owner.trim().is_empty() {
            return Err((
                EXIT_USAGE,
                format!("{label}: expected_red[{i}].owner must not be empty"),
            ));
        }
    }
    Ok(reg)
}

pub fn merge_reports(reports: &[LaneReport], registry: &ExpectedRedRegistry) -> MergeReport {
    let mut by_lane: BTreeMap<String, &LaneReport> = BTreeMap::new();
    let mut blocking = Vec::new();
    let mut allowed = Vec::new();

    if !claim::not_expected_red(registry) {
        blocking.push("GATE-EPI-7 claim_lint must never be expected red".into());
    }
    for report in reports {
        if report.schema != REPORT_SCHEMA {
            blocking.push(format!(
                "lane `{}` report has schema `{}` (expected `{REPORT_SCHEMA}`)",
                report.lane, report.schema
            ));
        }
        if by_lane.insert(report.lane.clone(), report).is_some() {
            blocking.push(format!("duplicate report for lane `{}`", report.lane));
        }
    }

    for req in REQUIRED_PER_CHANGE_LANES {
        if !by_lane.contains_key(req) {
            blocking.push(format!("missing required per-change lane report `{req}`"));
        }
    }

    let mut commits: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for report in reports {
        if report.commit.trim().is_empty() || report.commit == "unknown" {
            blocking.push(format!(
                "lane `{}` report has missing or unknown commit `{}`",
                report.lane, report.commit
            ));
        } else {
            commits
                .entry(report.commit.clone())
                .or_default()
                .push(report.lane.clone());
        }
    }
    let agreed_commit = if commits.len() == 1 {
        commits.keys().next().cloned()
    } else {
        if commits.len() > 1 {
            let desc: Vec<String> = commits
                .iter()
                .map(|(c, ls)| format!("{}={c}", ls.join(",")))
                .collect();
            blocking.push(format!(
                "lane reports do not refer to the same commit: {}",
                desc.join("; ")
            ));
        }
        None
    };

    let freight_enrolled = reports
        .iter()
        .any(|r| REQUIRED_PER_CHANGE_LANES.contains(&r.lane.as_str()) && freight::enrolled(r));
    for req in REQUIRED_PER_CHANGE_LANES {
        let Some(report) = by_lane.get(req) else {
            continue;
        };
        if freight_enrolled {
            freight::check_profile_coverage(report, &mut blocking);
        }
        if let Err(reason) = claim::verify_lane(report) {
            blocking.push(format!("lane `{req}` step `claim_lint`: {reason}"));
        }
        if report.steps.is_empty() {
            blocking.push(format!(
                "required per-change lane `{req}` reported zero steps (status `{}`)",
                report.status
            ));
            continue;
        }
        let mut saw_red_step = false;
        for step in &report.steps {
            if step.status != StepStatus::Red {
                continue;
            }
            saw_red_step = true;
            if step.name == claim::STEP.name {
                // The mandatory case was checked above, regardless of red allowances.
                continue;
            }
            match match_expected_red(req, step, registry) {
                ExpectedRedMatch::Covered(entries) => allowed.extend(entries),
                ExpectedRedMatch::Uncovered { unregistered_rules } => {
                    if !unregistered_rules.is_empty() {
                        blocking.push(format!(
                            "lane `{req}` step `{}` is red with unregistered rule(s) {:?} (not in expected-red registry)",
                            step.name, unregistered_rules
                        ));
                    } else if !step.failed_tests.is_empty() {
                        blocking.push(format!(
                            "lane `{req}` step `{}` is red with failed test(s) {:?} (not in expected-red registry)",
                            step.name, step.failed_tests
                        ));
                    } else {
                        blocking.push(format!(
                            "lane `{req}` step `{}` is red (exit_code={:?}; not in expected-red registry)",
                            step.name, step.exit_code
                        ));
                    }
                }
            }
        }
        if report.verdict == LaneVerdict::Red && !saw_red_step {
            blocking.push(format!(
                "lane `{req}` has verdict `red` without a red step record"
            ));
        }
    }

    let ok = blocking.is_empty();
    MergeReport {
        schema: "frr-ci-merge-report/1".to_string(),
        commit: agreed_commit,
        lanes: by_lane.keys().cloned().collect(),
        allowed_expected_red: allowed,
        blocking_reasons: blocking,
        verdict: if ok { "allow" } else { "block" }.to_string(),
        exit: if ok { EXIT_OK } else { EXIT_VIOLATIONS },
    }
}

enum ExpectedRedMatch {
    Covered(Vec<AllowedExpectedRed>),
    Uncovered { unregistered_rules: Vec<String> },
}

fn match_expected_red(
    lane_id: &str,
    step: &StepRecord,
    registry: &ExpectedRedRegistry,
) -> ExpectedRedMatch {
    let lane_rows: Vec<&ExpectedRedRow> = registry
        .expected_red
        .iter()
        .filter(|r| r.lane == lane_id || r.lane == "*")
        .collect();

    // Whole-step registration: `step` matches and `rule` is omitted/empty.
    if let Some(row) = lane_rows.iter().find(|r| {
        r.step.as_deref() == Some(step.name.as_str())
            && r.rule.as_deref().is_none_or(|x| x.trim().is_empty())
    }) {
        return ExpectedRedMatch::Covered(vec![AllowedExpectedRed {
            lane: lane_id.to_string(),
            step: step.name.clone(),
            rules: step.rule_names.clone(),
            missing_capability: row.missing_capability.clone(),
            owner: row.owner.clone(),
        }]);
    }

    // Rule-level registration: only applies when the failing check named rules,
    // and EVERY named rule must be registered.
    if !step.rule_names.is_empty() {
        let mut matched = Vec::new();
        let mut missing = Vec::new();
        for rule in &step.rule_names {
            let hit = lane_rows.iter().find(|r| {
                r.rule.as_deref() == Some(rule.as_str())
                    && (r.step.as_deref().is_none_or(|x| x.trim().is_empty())
                        || r.step.as_deref() == Some(step.name.as_str()))
            });
            if let Some(row) = hit {
                matched.push(AllowedExpectedRed {
                    lane: lane_id.to_string(),
                    step: step.name.clone(),
                    rules: vec![rule.clone()],
                    missing_capability: row.missing_capability.clone(),
                    owner: row.owner.clone(),
                });
            } else {
                missing.push(rule.clone());
            }
        }
        if missing.is_empty() {
            return ExpectedRedMatch::Covered(matched);
        }
        return ExpectedRedMatch::Uncovered {
            unregistered_rules: missing,
        };
    }

    ExpectedRedMatch::Uncovered {
        unregistered_rules: Vec::new(),
    }
}

// ------------------------------------------------------------ output parsers

/// Extract failing rule names from a check's own stdout/stderr output.
///
/// Handles every check output format without hard-coding rule or lint lists:
/// - single pretty-printed JSON reports (`check-lifts`, `registry-check registries`, `loc`, `deny`),
/// - JSONL finding streams (`check-deps`, `check-det`, `check-caps`, `registry-check docs/delivery`, `plan-check`),
/// - corpus/selftest JSONL streams (`plan-check --corpus`, `plan-check --selftest`, `selftest`),
///   ignoring `pass` and `ExpectedRed` rows,
/// - `cargo clippy --message-format=json` compiler diagnostics (`clippy::<lint>`, `rustc::<lint>`, `rustc/E0xxx`),
/// - `rustfmt` `Diff in <path>` lines as `fmt/<repo-relative path>` with host prefixes stripped.
pub fn extract_rule_names(stdout: &str, stderr: &str) -> Vec<String> {
    extract_rule_names_with_roots(&[], stdout, stderr)
}

/// Like [`extract_rule_names`], stripping `repo` from `rustfmt` `Diff in <path>` lines.
pub fn extract_rule_names_in(repo: &Path, stdout: &str, stderr: &str) -> Vec<String> {
    extract_rule_names_with_roots(&[repo.to_path_buf()], stdout, stderr)
}

fn extract_rule_names_with_roots(roots: &[PathBuf], stdout: &str, stderr: &str) -> Vec<String> {
    let mut rules = BTreeSet::new();
    collect_rules_from_text(roots, stdout, &mut rules);
    if rules.is_empty() {
        collect_rules_from_text(roots, stderr, &mut rules);
    }
    rules.into_iter().collect()
}

fn collect_rules_from_text(roots: &[PathBuf], text: &str, rules: &mut BTreeSet<String>) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Ok(val) = serde_json::from_str::<Json>(trimmed) {
        collect_rules_from_json(&val, rules);
        return;
    }
    for line in text.lines() {
        let trimmed_end = line.trim_end();
        if let Some(rest) = trimmed_end.strip_prefix("Diff in ") {
            if let Some(rel) = normalize_fmt_path(strip_diff_location(rest), roots) {
                rules.insert(format!("fmt/{rel}"));
            }
            continue;
        }
        let t = trimmed_end.trim_start();
        if t.starts_with('{')
            && let Ok(val) = serde_json::from_str::<Json>(t)
        {
            collect_rules_from_json(&val, rules);
        }
    }
}

fn format_compiler_rule(code: &str) -> String {
    if code.starts_with("clippy::") || code.starts_with("rustc::") || code.starts_with("rustc/") {
        code.to_string()
    } else if is_rustc_error_code(code) {
        format!("rustc/{code}")
    } else {
        format!("rustc::{code}")
    }
}

fn is_rustc_error_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    bytes.len() >= 2 && bytes[0] == b'E' && bytes[1..].iter().all(u8::is_ascii_digit)
}

fn strip_diff_location(s: &str) -> &str {
    let s = s.trim();
    if let Some(before_colon) = s.strip_suffix(':')
        && let Some((path, line)) = before_colon.rsplit_once(':')
        && !line.is_empty()
        && line.bytes().all(|b| b.is_ascii_digit())
    {
        return path.trim();
    }
    if let Some(before_colon) = s.strip_suffix(':')
        && let Some((path, line)) = before_colon.rsplit_once(" at line ")
        && !line.is_empty()
        && line.bytes().all(|b| b.is_ascii_digit())
    {
        return path.trim();
    }
    s.trim_end_matches(':')
}

fn rel_path_to_posix(p: &Path) -> String {
    let raw = p.to_string_lossy().replace('\\', "/");
    raw.trim_start_matches("./")
        .trim_start_matches('/')
        .to_string()
}

fn strip_against_root(p: &Path, canon_p: Option<&Path>, root: &Path) -> Option<String> {
    let canon_root = fs::canonicalize(root).ok();
    for candidate in [Some(p), canon_p].into_iter().flatten() {
        for base in [Some(root), canon_root.as_deref()].into_iter().flatten() {
            if let Ok(rel) = candidate.strip_prefix(base) {
                let s = rel_path_to_posix(rel);
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
    }
    None
}

fn normalize_fmt_path(raw_path: &str, roots: &[PathBuf]) -> Option<String> {
    let raw = raw_path.trim();
    if raw.is_empty() {
        return None;
    }
    let p = Path::new(raw);
    let canon_p = if p.is_absolute() {
        fs::canonicalize(p).ok()
    } else {
        None
    };

    for root in roots {
        if let Some(rel) = strip_against_root(p, canon_p.as_deref(), root) {
            return Some(rel);
        }
    }

    if p.is_absolute()
        && let Ok(cwd) = std::env::current_dir()
        && let Some(rel) = strip_against_root(p, canon_p.as_deref(), &cwd)
    {
        return Some(rel);
    }

    if !p.is_absolute() {
        let s = rel_path_to_posix(p);
        return (!s.is_empty()).then_some(s);
    }

    // Never leak absolute host prefixes (e.g. `/Users/...`, `/home/...`, `/Volumes/...`).
    let posix = raw.replace('\\', "/");
    for anchor in ["/crates/", "/xtask/", "/tools/", "/src/"] {
        if let Some(idx) = posix.rfind(anchor) {
            let tail = posix[idx + 1..].trim_start_matches('/');
            if !tail.is_empty() {
                return Some(tail.to_string());
            }
        }
    }
    p.file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn collect_rules_from_json(val: &Json, rules: &mut BTreeSet<String>) {
    let Some(obj) = val.as_object() else {
        return;
    };

    // `cargo clippy --message-format=json` / `rustc` compiler messages.
    if obj.get("reason").and_then(Json::as_str) == Some("compiler-message") {
        if let Some(msg) = obj.get("message").and_then(Json::as_object)
            && msg.get("level").and_then(Json::as_str) == Some("error")
            && let Some(code) = msg
                .get("code")
                .and_then(|c| c.get("code"))
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
        {
            rules.insert(format_compiler_rule(code));
        }
        return;
    }

    // Corpus / selftest JSONL rows carry `verdict`: only `fail` rows report failures.
    if let Some(verdict) = obj.get("verdict").and_then(Json::as_str) {
        if verdict == "fail" {
            let before = rules.len();
            if let Some(r) = obj
                .get("rule")
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
            {
                rules.insert(r.to_string());
            }
            if let Some(obs) = obj.get("observed").and_then(Json::as_array) {
                for item in obs {
                    if let Some(r) = item.as_str().filter(|s| !s.is_empty()) {
                        rules.insert(r.to_string());
                    }
                }
            }
            if rules.len() == before {
                if obj.get("corpus").and_then(Json::as_str) == Some("manifest") {
                    rules.insert("plan-check/manifest".to_string());
                } else if obj
                    .get("mismatches")
                    .and_then(Json::as_array)
                    .is_some_and(|m| !m.is_empty())
                {
                    rules.insert("plan-check/known-answers".to_string());
                }
            }
        }
        return;
    }

    // `cargo xtask deny` JSON report: `failed: ["licenses", ...]` and `findings: [{check: ...}]`.
    if obj.get("check").and_then(Json::as_str) == Some("deny") {
        if let Some(failed) = obj.get("failed").and_then(Json::as_array) {
            for c in failed {
                if let Some(name) = c.as_str().filter(|s| !s.is_empty()) {
                    rules.insert(format!("deny/{name}"));
                }
            }
        }
        if let Some(findings) = obj.get("findings").and_then(Json::as_array) {
            for f in findings {
                if let Some(name) = f
                    .get("check")
                    .and_then(Json::as_str)
                    .filter(|s| !s.is_empty())
                {
                    rules.insert(format!("deny/{name}"));
                }
            }
        }
        return;
    }

    // Whole-report JSON documents (`check-lifts`, `registry-check registries`, `loc`,
    // `check-deps` report.json, `check-det` --out, `ledger` report.json).
    let mut handled_collection = false;
    for key in ["violations", "details"] {
        if let Some(items) = obj.get(key).and_then(Json::as_array) {
            handled_collection = true;
            for item in items {
                if let Some(r) = item
                    .get("rule")
                    .and_then(Json::as_str)
                    .filter(|s| !s.is_empty())
                {
                    rules.insert(r.to_string());
                }
            }
        }
    }
    if handled_collection {
        return;
    }

    // Summary JSONL lines (`check-caps`, `plan-check`, `selftest`) carry `exit`.
    // Only extract nonzero counts from a `rules` object map (never from an array listing
    // every rule in the checker).
    if obj.contains_key("exit") {
        if let Some(counts) = obj.get("rules").and_then(Json::as_object) {
            for (rule, count) in counts {
                if count.as_u64().is_some_and(|n| n > 0) && !rule.is_empty() {
                    rules.insert(rule.clone());
                }
            }
        }
        return;
    }

    // Single finding JSONL line (`check-deps`, `check-det`, `check-caps`, `ledger`, `plan-check`).
    if let Some(r) = obj
        .get("rule")
        .and_then(Json::as_str)
        .filter(|s| !s.is_empty())
    {
        rules.insert(r.to_string());
    }
}

/// Extract failing test names from libtest `test <name> ... FAILED` output lines.
pub fn extract_failed_tests(stdout: &str, stderr: &str) -> Vec<String> {
    let mut failed = BTreeSet::new();
    for text in [stdout, stderr] {
        for line in text.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("test ")
                && let Some((name, tail)) = rest.rsplit_once(" ... ")
            {
                let tail = tail.trim();
                let name = name.trim();
                if !name.is_empty() && (tail == "FAILED" || tail.starts_with("FAILED ")) {
                    failed.insert(name.to_string());
                }
            }
        }
    }
    failed.into_iter().collect()
}

// ------------------------------------------------------------ host / allocation / infrastructure

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

pub fn format_utc(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z")
}

pub fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format_utc(secs)
}

/// Parse the 1-minute load average from Linux `/proc/loadavg` or macOS
/// `sysctl -n vm.loadavg` (`{ 3.42 3.10 2.95 }`).
pub fn parse_loadavg_1m(text: &str) -> Option<f64> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '{' | '}' | ','))
        .find(|tok| !tok.is_empty())
        .and_then(|tok| tok.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
}

pub fn observed_load_1m() -> Option<f64> {
    if cfg!(target_os = "linux") {
        let text = fs::read_to_string("/proc/loadavg").ok()?;
        parse_loadavg_1m(&text)
    } else if cfg!(target_os = "macos") {
        let out = Command::new("sysctl")
            .args(["-n", "vm.loadavg"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        parse_loadavg_1m(&String::from_utf8_lossy(&out.stdout))
    } else {
        None
    }
}

pub fn collect_allocation() -> AllocationInfo {
    let env_val = std::env::var("FRR_CI_SCHEDULED_CORES").ok();
    collect_allocation_with(env_val.as_deref(), observed_load_1m(), utc_now())
}

pub fn collect_allocation_with(
    env_scheduled_cores: Option<&str>,
    load_1m: Option<f64>,
    recorded_at: String,
) -> AllocationInfo {
    let (scheduled_cores, source) = match env_scheduled_cores
        .map(str::trim)
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)
    {
        Some(n) => (n, "env:FRR_CI_SCHEDULED_CORES".to_string()),
        None => (
            std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get),
            "available_parallelism".to_string(),
        ),
    };
    AllocationInfo {
        scheduled_cores,
        source,
        observed_load_1m: load_1m,
        recorded_at,
    }
}

fn first_stdout_line(cmd: &mut Command) -> Option<String> {
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

pub fn collect_host() -> HostInfo {
    let hostname = std::env::var("HOSTNAME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| first_stdout_line(&mut Command::new("hostname")))
        .unwrap_or_else(|| "unknown".to_string());
    HostInfo {
        hostname,
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

pub fn collect_toolchain() -> ToolchainInfo {
    let rustc_bin = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cargo_bin = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    ToolchainInfo {
        rustc: first_stdout_line(Command::new(rustc_bin).arg("-V"))
            .unwrap_or_else(|| "unknown".to_string()),
        cargo: first_stdout_line(Command::new(cargo_bin).arg("-V"))
            .unwrap_or_else(|| "unknown".to_string()),
    }
}

pub fn git_head_commit(repo: &Path) -> String {
    first_stdout_line(
        Command::new("git")
            .current_dir(repo)
            .args(["rev-parse", "HEAD"]),
    )
    .unwrap_or_else(|| "unknown".to_string())
}

pub fn detect_rch() -> Option<String> {
    let out = Command::new("rch").arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

pub fn collect_infrastructure(via_rch: bool, rch_version: Option<String>) -> InfrastructureInfo {
    collect_infrastructure_with(|k| std::env::var(k).ok(), via_rch, rch_version)
}

pub fn collect_infrastructure_with<F>(
    env_get: F,
    via_rch: bool,
    rch_version: Option<String>,
) -> InfrastructureInfo
where
    F: Fn(&str) -> Option<String>,
{
    let clean = |k: &str| {
        env_get(k)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let is_gha = clean("GITHUB_ACTIONS").as_deref() == Some("true");
    InfrastructureInfo {
        runner: if is_gha {
            "github-actions".to_string()
        } else {
            "local".to_string()
        },
        runner_name: clean("RUNNER_NAME"),
        runner_os: clean("RUNNER_OS"),
        image_os: clean("ImageOS"),
        run_id: clean("GITHUB_RUN_ID").and_then(|v| v.parse().ok()),
        run_attempt: clean("GITHUB_RUN_ATTEMPT").and_then(|v| v.parse().ok()),
        via_rch,
        rch_version,
    }
}

/// Build the argv for a Cargo step: `rch exec -- cargo ...` when `via_rch` is
/// true, else `cargo ...`.
pub fn build_cargo_argv(args: &[String], via_rch: bool) -> (String, Vec<String>, String) {
    if via_rch {
        let mut argv = vec!["exec".to_string(), "--".to_string(), "cargo".to_string()];
        argv.extend(args.iter().cloned());
        let display = render_command("rch", &argv);
        ("rch".to_string(), argv, display)
    } else {
        let cargo_bin = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let display = render_command("cargo", args);
        (cargo_bin, args.to_vec(), display)
    }
}

fn render_command(program: &str, args: &[String]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(shell_quote(program));
    for a in args {
        parts.push(shell_quote(a));
    }
    parts.join(" ")
}

fn shell_quote(s: &str) -> String {
    if !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:=@,+".contains(&b))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

// ------------------------------------------------------------ lane runner

#[derive(Debug, Clone)]
pub struct RunOptions {
    pub repo: PathBuf,
    /// Executable used to run xtask subcommand steps (`std::env::current_exe()`
    /// in CLI mode; `env!("CARGO_BIN_EXE_xtask")` in integration tests).
    pub xtask_bin: PathBuf,
    /// When true (the CLI default), use `rch exec -- cargo …` if `rch` is on PATH.
    pub prefer_rch: bool,
    /// Optional explicit commit override (defaults to `git rev-parse HEAD`).
    pub commit_override: Option<String>,
    /// Optional explicit `FRR_CI_SCHEDULED_CORES` override (avoids mutating process env).
    pub scheduled_cores_override: Option<String>,
}

impl RunOptions {
    pub fn for_cli(repo: PathBuf) -> Result<Self, (u8, String)> {
        let xtask_bin = std::env::current_exe()
            .map_err(|e| (EXIT_IO, format!("cannot locate xtask binary: {e}")))?;
        Ok(Self {
            repo,
            xtask_bin,
            prefer_rch: true,
            commit_override: None,
            scheduled_cores_override: None,
        })
    }
}

pub fn run_lane(lane_id: &str, opt: &RunOptions) -> Result<LaneReport, (u8, String)> {
    let def = lane(lane_id).ok_or_else(|| {
        let names: Vec<&str> = LANES.iter().map(|l| l.id).collect();
        (
            EXIT_USAGE,
            format!("unknown lane `{lane_id}` (known: {})", names.join(", ")),
        )
    })?;
    let specs: Vec<StepSpec> = def.steps.iter().map(StepSpec::from).collect();
    run_steps_for_lane(def, &specs, opt)
}

pub fn run_steps_for_lane(
    def: &LaneDef,
    specs: &[StepSpec],
    opt: &RunOptions,
) -> Result<LaneReport, (u8, String)> {
    run_steps_inner(def, specs, opt, extract_rule_names_with_roots)
}

pub fn run_steps_with_rule_extractor<F>(
    def: &LaneDef,
    specs: &[StepSpec],
    opt: &RunOptions,
    rule_extractor: F,
) -> Result<LaneReport, (u8, String)>
where
    F: Fn(&str, &str) -> Vec<String>,
{
    run_steps_inner(def, specs, opt, |_roots, stdout, stderr| {
        rule_extractor(stdout, stderr)
    })
}

fn run_steps_inner<F>(
    def: &LaneDef,
    specs: &[StepSpec],
    opt: &RunOptions,
    rule_extractor: F,
) -> Result<LaneReport, (u8, String)>
where
    F: Fn(&[PathBuf], &str, &str) -> Vec<String>,
{
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let rch_version = if opt.prefer_rch { detect_rch() } else { None };
    let via_rch = rch_version.is_some();
    let infrastructure = collect_infrastructure(via_rch, rch_version);
    let allocation = match &opt.scheduled_cores_override {
        Some(v) => collect_allocation_with(Some(v.as_str()), observed_load_1m(), utc_now()),
        None => collect_allocation(),
    };
    let host = collect_host();
    let toolchain = collect_toolchain();
    let commit = opt
        .commit_override
        .clone()
        .unwrap_or_else(|| git_head_commit(&repo));
    let owners: Vec<String> = def.owners.iter().map(|s| (*s).to_string()).collect();

    if specs.is_empty() {
        return Ok(LaneReport {
            schema: REPORT_SCHEMA.to_string(),
            commit,
            lane: def.id.to_string(),
            status: "empty".to_string(),
            owners,
            toolchain,
            host,
            allocation,
            steps: Vec::new(),
            executions: Vec::new(),
            infrastructure,
            verdict: LaneVerdict::Empty,
        });
    }

    let mut steps = Vec::with_capacity(specs.len());
    let mut executions = Vec::new();
    let mut any_red = false;
    let mut profiles = freight::Profiles::new(&commit, def.id);

    for spec in specs {
        let (step_rec, exec_rec) = execute_step(
            def.id,
            spec,
            &repo,
            &opt.xtask_bin,
            via_rch,
            &rule_extractor,
            &mut profiles,
        );
        if step_rec.status == StepStatus::Red {
            any_red = true;
        }
        steps.push(step_rec);
        if let Some(exec) = exec_rec {
            executions.push(exec);
        }
    }

    let (status, verdict) = if any_red {
        ("red".to_string(), LaneVerdict::Red)
    } else {
        ("green".to_string(), LaneVerdict::Green)
    };

    Ok(LaneReport {
        schema: REPORT_SCHEMA.to_string(),
        commit,
        lane: def.id.to_string(),
        status,
        owners,
        toolchain,
        host,
        allocation,
        steps,
        executions,
        infrastructure,
        verdict,
    })
}

fn resolve_xtask_args(step_name: &str, base: &[String], lane_id: &str) -> Vec<String> {
    let mut args = base.to_vec();
    if step_name == "check-deps" && !args.iter().any(|a| a == "--out") {
        let scratch_base = std::env::var("BUILD_SSD")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                std::env::var("CARGO_TARGET_DIR")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            });
        if let Some(root) = scratch_base {
            let seq = STEP_SEQ.fetch_add(1, Ordering::SeqCst);
            let out = Path::new(&root)
                .join("frr-ci-check-deps")
                .join(format!("{lane_id}-{}-{seq}", std::process::id()));
            args.push("--out".to_string());
            args.push(out.display().to_string());
        }
    }
    if step_name == "loc"
        && !args.iter().any(|a| a == "--base")
        && let Ok(base_caps) = std::env::var("FRR_CI_LOC_BASE")
        && !base_caps.trim().is_empty()
    {
        args.push("--base".to_string());
        args.push(base_caps);
    }
    args
}

fn manifest_dirs_from_argv(argv: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < argv.len() {
        let path_str = if argv[i] == "--manifest-path" {
            argv.get(i + 1).map(String::as_str)
        } else {
            argv[i].strip_prefix("--manifest-path=")
        };
        if let Some(p) = path_str
            && let Some(parent) = Path::new(p).parent().filter(|d| !d.as_os_str().is_empty())
        {
            out.push(parent.to_path_buf());
        }
        i += 1;
    }
    out
}

fn execute_step<F>(
    lane_id: &str,
    spec: &StepSpec,
    repo: &Path,
    xtask_bin: &Path,
    via_rch: bool,
    rule_extractor: &F,
    profiles: &mut freight::Profiles<'_>,
) -> (StepRecord, Option<ExecutionRecord>)
where
    F: Fn(&[PathBuf], &str, &str) -> Vec<String>,
{
    let (mut child, argv, display_cmd, owner) = match &spec.kind {
        StepSpecKind::Cargo(args) => {
            let (cargo_bin, argv, display) = build_cargo_argv(args, via_rch);
            (Command::new(cargo_bin), argv, display, None)
        }
        StepSpecKind::Xtask(args) => {
            let resolved = resolve_xtask_args(&spec.name, args, lane_id);
            let prog = xtask_bin.display().to_string();
            let display = render_command(&prog, &resolved);
            (Command::new(xtask_bin), resolved, display, None)
        }
        StepSpecKind::FreightJourney(profile) => {
            // These two scripts are mandatory. A missing script must be red.
            let argv = vec![
                freight::SCRIPT.to_string(),
                "--profile".into(),
                profile.clone(),
            ];
            let display = render_command("bash", &argv);
            let mut bash = Command::new("bash");
            bash.env("FRR_JOURNEY_CARGO", profiles.take(profile));
            (bash, argv, display, Some("BDX-0041".into()))
        }
        StepSpecKind::WrapperSlot { script, owner } => {
            let script_path = repo.join(script);
            let argv = vec![script.clone()];
            let display = render_command("bash", &argv);
            if !script_path.is_file() {
                return (
                    StepRecord {
                        name: spec.name.clone(),
                        command: display,
                        exit_code: None,
                        duration_ms: 0,
                        status: StepStatus::SlotEmpty,
                        rule_names: Vec::new(),
                        failed_tests: Vec::new(),
                        owner: Some(owner.clone()),
                    },
                    None,
                );
            }
            (Command::new("bash"), argv, display, Some(owner.clone()))
        }
    };

    let started_at = utc_now();
    let timer = Instant::now();
    let output = child.args(&argv).current_dir(repo).output();
    let duration_ms = u64::try_from(timer.elapsed().as_millis()).unwrap_or(u64::MAX);
    let ended_at = utc_now();

    let (exit_code, stdout, stderr) = match output {
        Ok(o) => (
            o.status.code().unwrap_or(128),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (
            i32::from(EXIT_IO),
            String::new(),
            format!(
                "failed to spawn {}: {e}",
                child.get_program().to_string_lossy()
            ),
        ),
    };

    let mut claim_lint = None;
    let mut exit_code = exit_code;
    if spec.name == claim::STEP.name {
        match serde_json::from_str::<claim::Evidence>(&stdout) {
            Ok(evidence) if exit_code == 0 && evidence.valid() => {
                claim_lint = Some(evidence);
            }
            _ => {
                eprintln!(
                    "GATE-EPI-7: missing or failed claim_lint check (exit {exit_code})\n{stdout}\n{stderr}"
                );
                if exit_code == 0 {
                    exit_code = i32::from(EXIT_VIOLATIONS);
                }
            }
        }
    }
    if matches!(&spec.kind, StepSpecKind::Cargo(_)) {
        profiles.observe(&spec.name, &display_cmd, exit_code, &stdout, &stderr);
    }
    let status = if exit_code == 0 {
        StepStatus::Green
    } else {
        StepStatus::Red
    };
    let (rule_names, failed_tests) = if status == StepStatus::Red {
        let mut strip_roots = manifest_dirs_from_argv(&argv);
        strip_roots.push(repo.to_path_buf());
        (
            rule_extractor(&strip_roots, &stdout, &stderr),
            extract_failed_tests(&stdout, &stderr),
        )
    } else {
        (Vec::new(), Vec::new())
    };

    let step_rec = StepRecord {
        name: spec.name.clone(),
        command: display_cmd.clone(),
        exit_code: Some(exit_code),
        duration_ms,
        status,
        rule_names,
        failed_tests,
        owner,
    };
    let exec_rec = ExecutionRecord {
        claim_lint,
        step: spec.name.clone(),
        command: display_cmd,
        started_at,
        ended_at,
        duration_ms,
        exit_code,
        status,
    };
    (step_rec, Some(exec_rec))
}

// ------------------------------------------------------------ CLI entrypoints

/// `cargo xtask ci-lane <lane-id> --report <path> [--repo <dir>]` or
/// `cargo xtask ci-lane --list`.
pub fn check_lane(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: cargo xtask ci-lane <lane-id> --report <path> [--repo <dir>]");
        eprintln!("       cargo xtask ci-lane --list");
        return ExitCode::from(EXIT_USAGE);
    }
    let mut lane_id: Option<String> = None;
    let mut report_path: Option<PathBuf> = None;
    let mut repo = PathBuf::from(".");
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--list" => {
                for l in LANES {
                    println!(
                        "{:<30} {:<30} steps={} owners={}",
                        l.id,
                        l.tier,
                        l.steps.len(),
                        l.owners.join(",")
                    );
                }
                return ExitCode::SUCCESS;
            }
            "--report" | "--out" => {
                let Some(v) = it.next() else {
                    eprintln!("ci-lane: {arg} needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                report_path = Some(PathBuf::from(v));
            }
            "--repo" => {
                let Some(v) = it.next() else {
                    eprintln!("ci-lane: --repo needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                repo = PathBuf::from(v);
            }
            a if a.starts_with('-') => {
                eprintln!("ci-lane: unknown flag `{a}`");
                return ExitCode::from(EXIT_USAGE);
            }
            pos => {
                if lane_id.is_some() {
                    eprintln!("ci-lane: unexpected positional argument `{pos}`");
                    return ExitCode::from(EXIT_USAGE);
                }
                lane_id = Some(pos.to_string());
            }
        }
    }
    let Some(lane_id) = lane_id else {
        eprintln!("ci-lane: missing <lane-id>");
        return ExitCode::from(EXIT_USAGE);
    };
    let opt = match RunOptions::for_cli(repo) {
        Ok(o) => o,
        Err((code, e)) => {
            eprintln!("ci-lane: {e}");
            return ExitCode::from(code);
        }
    };
    let report = match run_lane(&lane_id, &opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("ci-lane: {e}");
            return ExitCode::from(code);
        }
    };
    let json = match serde_json::to_string_pretty(&report) {
        Ok(s) => format!("{s}\n"),
        Err(e) => {
            eprintln!("ci-lane: cannot serialize report: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    if let Some(p) = &report_path {
        if let Some(parent) = p.parent().filter(|d| !d.as_os_str().is_empty())
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("ci-lane: {}: {e}", parent.display());
            return ExitCode::from(EXIT_IO);
        }
        if let Err(e) = fs::write(p, &json) {
            eprintln!("ci-lane: {}: {e}", p.display());
            return ExitCode::from(EXIT_IO);
        }
    }
    print!("{json}");
    let red_steps: Vec<&str> = report
        .steps
        .iter()
        .filter(|s| s.status == StepStatus::Red)
        .map(|s| s.name.as_str())
        .collect();
    eprintln!(
        "ci-lane: lane={} commit={} status={} steps={} executed={} red={:?}",
        report.lane,
        report.commit,
        report.status,
        report.steps.len(),
        report.executions.len(),
        red_steps
    );
    ExitCode::from(report.exit_code())
}

/// `cargo xtask ci-merge <report>... [--expected-red registries/ci_expected_red.toml] [--out <json>]`.
pub fn check_merge(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!(
            "usage: cargo xtask ci-merge <report>... [--commit SHA] [--expected-red {DEFAULT_EXPECTED_RED}] [--out <json>]"
        );
        return ExitCode::from(EXIT_USAGE);
    }
    let mut report_paths: Vec<PathBuf> = Vec::new();
    let mut expected_red_path = PathBuf::from(DEFAULT_EXPECTED_RED);
    let mut commit = None;
    let mut out_path: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--commit" if commit.is_none() => {
                let Some(value) = it.next().filter(|v| claim::is_sha(v)) else {
                    eprintln!("ci-merge: --commit needs a full commit SHA");
                    return ExitCode::from(EXIT_USAGE);
                };
                commit = Some(value.as_str());
            }
            "--expected-red" => {
                let Some(v) = it.next() else {
                    eprintln!("ci-merge: --expected-red needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                expected_red_path = PathBuf::from(v);
            }
            "--out" => {
                let Some(v) = it.next() else {
                    eprintln!("ci-merge: --out needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                out_path = Some(PathBuf::from(v));
            }
            a if a.starts_with('-') => {
                eprintln!("ci-merge: unknown flag `{a}`");
                return ExitCode::from(EXIT_USAGE);
            }
            pos => report_paths.push(PathBuf::from(pos)),
        }
    }
    if report_paths.is_empty() {
        eprintln!("ci-merge: at least one lane report path is required");
        return ExitCode::from(EXIT_USAGE);
    }

    let registry = match load_expected_red(&expected_red_path) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("ci-merge: {e}");
            return ExitCode::from(code);
        }
    };

    let mut reports = Vec::with_capacity(report_paths.len());
    for p in &report_paths {
        let text = match fs::read_to_string(p) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("ci-merge: {}: {e}", p.display());
                return ExitCode::from(EXIT_IO);
            }
        };
        let report: LaneReport = match serde_json::from_str(&text) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("ci-merge: {}: invalid lane report JSON: {e}", p.display());
                return ExitCode::from(EXIT_USAGE);
            }
        };
        reports.push(report);
    }

    let mut decision = merge_reports(&reports, &registry);
    if let Some(expected) = commit {
        if decision.commit.as_deref() != Some(expected) {
            decision
                .blocking_reasons
                .push(format!("lane reports do not bind candidate {expected}"));
        }
        if std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
            let run = std::env::var("GITHUB_RUN_ID")
                .ok()
                .and_then(|id| id.parse::<u64>().ok());
            let attempt = std::env::var("GITHUB_RUN_ATTEMPT")
                .ok()
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            if run.unwrap_or(0) == 0
                || reports.iter().any(|r| {
                    r.infrastructure.run_id != run
                        || r.infrastructure.runner != "github-actions"
                        || !r
                            .infrastructure
                            .run_attempt
                            .is_some_and(|n| n > 0 && n <= attempt)
                })
            {
                decision
                    .blocking_reasons
                    .push("lane reports do not belong to the current Actions run".into());
            }
        }
        if !decision.blocking_reasons.is_empty() {
            decision.verdict = "block".into();
            decision.exit = EXIT_VIOLATIONS;
        }
    }
    let json = match serde_json::to_string_pretty(&decision) {
        Ok(s) => format!("{s}\n"),
        Err(e) => {
            eprintln!("ci-merge: cannot serialize merge decision: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    if let Some(p) = &out_path {
        if let Some(parent) = p.parent().filter(|d| !d.as_os_str().is_empty())
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("ci-merge: {}: {e}", parent.display());
            return ExitCode::from(EXIT_IO);
        }
        if let Err(e) = fs::write(p, &json) {
            eprintln!("ci-merge: {}: {e}", p.display());
            return ExitCode::from(EXIT_IO);
        }
    }
    print!("{json}");
    if decision.blocking_reasons.is_empty() {
        eprintln!(
            "ci-merge: ALLOW commit={} lanes={:?} expected_red={}",
            decision.commit.as_deref().unwrap_or("unknown"),
            decision.lanes,
            decision.allowed_expected_red.len()
        );
    } else {
        eprintln!(
            "ci-merge: BLOCK ({} reason(s)):",
            decision.blocking_reasons.len()
        );
        for reason in &decision.blocking_reasons {
            eprintln!("  - {reason}");
        }
    }
    ExitCode::from(decision.exit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loadavg_parses_linux_and_macos() {
        assert_eq!(parse_loadavg_1m("0.42 0.35 0.31 1/512 12345\n"), Some(0.42));
        assert_eq!(parse_loadavg_1m("{ 33.62 31.29 29.85 }\n"), Some(33.62));
        assert_eq!(parse_loadavg_1m(""), None);
    }

    #[test]
    fn cargo_argv_respects_rch_flag() {
        let args = vec!["test".to_string(), "--workspace".to_string()];
        let (prog, argv, cmd) = build_cargo_argv(&args, true);
        assert_eq!(prog, "rch");
        assert_eq!(argv, ["exec", "--", "cargo", "test", "--workspace"]);
        assert_eq!(cmd, "rch exec -- cargo test --workspace");

        let (_prog, argv, cmd) = build_cargo_argv(&args, false);
        assert_eq!(argv, ["test", "--workspace"]);
        assert_eq!(cmd, "cargo test --workspace");
    }

    #[test]
    fn compiler_rule_formats_clippy_and_rustc() {
        assert_eq!(
            format_compiler_rule("clippy::needless_return"),
            "clippy::needless_return"
        );
        assert_eq!(format_compiler_rule("dead_code"), "rustc::dead_code");
        assert_eq!(format_compiler_rule("E0308"), "rustc/E0308");
    }

    #[test]
    fn fmt_diff_strips_host_prefix_and_location() {
        let repo = Path::new("/Users/example/projects/franken_railroads");
        let sample = concat!(
            "Diff in /Users/example/projects/franken_railroads/crates/frr-core/src/key.rs:25:\n",
            "Diff in /Users/example/projects/franken_railroads/crates/frr-core/src/key.rs:60:\n",
            " Diff in /Users/example/not-a-header.rs:1:\n",
        );
        assert_eq!(
            extract_rule_names_in(repo, sample, ""),
            vec!["fmt/crates/frr-core/src/key.rs"]
        );
        // Without a repo root, host prefix `/Users/...` must still be stripped.
        let rules = extract_rule_names(sample, "");
        assert_eq!(rules, vec!["fmt/crates/frr-core/src/key.rs"]);
        assert!(rules.iter().all(|r| !r.contains("/Users/")));
    }
}

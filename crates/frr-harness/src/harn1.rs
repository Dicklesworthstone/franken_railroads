//! BD-0293 (`frr-rlt.6`): GATE-HARN-1 decision rule, `GateReceipt` front-matter
//! parser, CV-1 path & key validation, and BD-0012 registered-use verification
//! (plan §39.12, §40.2, §43.2).
//!
//! DESIGN:
//! - `evaluate_harn1` judges a [`Week1Report`] against [`CriterionInventory`]
//!   and the §39.12 GATE-HARN-1 owner-row rules, returning `Pass` or `Fail`.
//! - A genuine present-subject pass (>= 1 executed assertion) is accepted; a
//!   vacuous pass, a skipped assertion, or an unrelated failure under a
//!   missing-capability marker each fail the record (`Defect > 0`).
//! - The verdict filed in `docs/delivery/gates/GATE-HARN-1/<date>-week1-harness.md`
//!   must equal what `evaluate_harn1` computes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(feature = "mut-harn1-ignore-defects")]
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use toml::{Table, Value as Toml};

use crate::criteria::{
    CLAIM_LINT_CRITERION_KEY, CLAIM_LINT_MARKER_ID, CriterionInventory, Subject, sha256_hex,
};
use crate::week1::{CaseOutcome, DefectKind, Week1Report};

/// Plan gate ID verbatim (§39.12).
pub const GATE_ID: &str = "GATE-HARN-1";

/// Declared check key in `registries/gate_keys/GATE-HARN-1.toml` (HYPOTHESIS; CV-9).
pub const CHECK_KEY: &str = "week1-harness";

/// Filing bead key (OR3-02).
pub const FILER_BEAD: &str = "BD-0293";

/// End of week 1 of M0 (§43.2, §44.4 rule 13).
pub const CUTOFF_DATE: &str = "2026-12-07";

/// Canonical CV-1 path of the filed GATE-HARN-1 record.
pub const RECORD_REL_PATH: &str = "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md";

/// Gate check-key declaration file (CV-9, OR3-02).
pub const GATE_KEY_REL_PATH: &str = "registries/gate_keys/GATE-HARN-1.toml";

/// Registered consumer use for BD-0012 (CV-1, §40.1 rule 4).
pub const BD0012_USE_REL_PATH: &str = "docs/delivery/uses/BD-0012/GATE-HARN-1.md";

/// Parent BD-0047 integrity-lane receipt cited by GATE-HARN-1.
pub const BD0047_RECEIPT_REL_PATH: &str =
    "docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json";

/// Verbatim owner-row reference (§39.12).
pub const OWNER_ROW: &str = "§39.12 GATE-HARN-1";

/// Verbatim owner-row condition (§39.12, plan line 20397).
pub const OWNER_ROW_CRITERION: &str = "§39.9 criterion inventory complete; present-subject assertions execute; absent subjects return their registered missing-capability failures; PO registry, fixtures and the implemented checker pass their integrity checks, and the claim-lint case is registered under its BD-0021 marker; zero vacuous passes";

/// The two reference ISA lanes (§39.6).
pub const REFERENCE_LANES: [&str; 2] = ["lane-x86_64-linux", "lane-aarch64-macos"];

/// Required BD-0005 front-matter keys for a gate record (`GateReceipt` + ledger additions).
pub const RECORD_FIELDS: [&str; 18] = [
    "gate",
    "spec",
    "check",
    "kind",
    "commit",
    "scope",
    "execution",
    "evidence",
    "inputs",
    "denominator",
    "measured",
    "verdict",
    "measured_by",
    "date",
    "filer",
    "reviewer",
    "owner_row",
    "evidence_links",
];

/// Whether the §39.6 `mut-harn1-ignore-defects` mutant is compiled in.
pub const MUT_HARN1_IGNORE_DEFECTS_ENABLED: bool = cfg!(feature = "mut-harn1-ignore-defects");

#[cfg(feature = "mut-harn1-ignore-defects")]
static MUT_HARN1_IGNORE_DEFECTS_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Number of times `mut-harn1-ignore-defects` activated at its planted site (§39.6).
pub fn mut_harn1_ignore_defects_activations() -> u64 {
    #[cfg(feature = "mut-harn1-ignore-defects")]
    {
        MUT_HARN1_IGNORE_DEFECTS_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-harn1-ignore-defects"))]
    {
        0
    }
}

/// Terminal GATE-HARN-1 decision (§39.12, §44.4 rule 28: never "Pending").
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Harn1Verdict {
    Pass,
    Fail,
}

impl Harn1Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
        }
    }
}

/// Computed decision from [`evaluate_harn1`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Harn1Decision {
    pub verdict: Harn1Verdict,
    pub denominator: usize,
    pub genuine_pass: usize,
    pub expected_red: usize,
    pub defect: usize,
    pub reasons: Vec<String>,
}

/// Evaluate a week-one run report and criterion inventory under the GATE-HARN-1
/// owner-row decision rules (§39.12).
///
/// Returns `Pass` iff:
/// - inventory coverage is complete (every §43.5/§43.6 criterion has one case,
///   no unused markers, and the report covers every inventory criterion exactly once);
/// - every present-subject genuine pass executed at least 1 assertion;
/// - every absent-subject `ExpectedRed` cites a registered marker with matching
///   expected failure;
/// - PO registry, permanent fixtures, and `tools/plan-check` integrity checks passed;
/// - the claim-lint criterion is registered under its BD-0021 marker (or present);
/// - `Defect == 0` (zero vacuous passes, skipped assertions, wrong failures under
///   markers, or unexpected failures).
pub fn evaluate_harn1(report: &Week1Report, inventory: &CriterionInventory) -> Harn1Decision {
    let mut reasons = Vec::new();

    // 1. Inventory completeness & claim-lint BD-0021 marker registration.
    if let Err(err) = inventory.verify_coverage() {
        reasons.push(format!("criterion inventory coverage incomplete: {err}"));
    }
    let unused = inventory.unused_markers();
    if !unused.is_empty() {
        reasons.push(format!(
            "criterion inventory has unused markers: {unused:?}"
        ));
    }
    let claim_lint_ok = inventory
        .get(CLAIM_LINT_CRITERION_KEY)
        .is_some_and(|c| match &c.subject {
            Subject::Absent { marker } => {
                marker.as_str() == CLAIM_LINT_MARKER_ID && inventory.marker(marker).is_some()
            }
            Subject::Present { .. } => true,
        });
    if !claim_lint_ok {
        reasons.push(format!(
            "`{CLAIM_LINT_CRITERION_KEY}` is not registered under BD-0021 marker `{CLAIM_LINT_MARKER_ID}`"
        ));
    }

    // 2. Integrity sub-checks green.
    let ic = &report.integrity;
    if !ic.criteria_coverage_ok {
        reasons.push("report.integrity.criteria_coverage_ok is false".to_string());
    }
    if !ic.obligations_ok {
        reasons.push("report.integrity.obligations_ok is false (PO registry check)".to_string());
    }
    if !ic.fixtures_ok {
        reasons
            .push("report.integrity.fixtures_ok is false (permanent fixtures check)".to_string());
    }
    if !ic.plan_check_ok {
        reasons.push(format!(
            "report.integrity.plan_check_ok is false ({})",
            ic.plan_check_detail
        ));
    }
    if !ic.claim_lint_registered_under_bd_0021 {
        reasons.push("report.integrity.claim_lint_registered_under_bd_0021 is false".to_string());
    }
    if ic.assertions_executed == 0 {
        reasons.push("report.integrity.assertions_executed == 0".to_string());
    }

    // 3. Report denominator & per-case coverage/accounting.
    let inv_len = inventory.criteria().len();
    if report.denominator != inv_len {
        reasons.push(format!(
            "report denominator {} != inventory size {inv_len}",
            report.denominator
        ));
    }
    if report.cases.len() != report.denominator {
        reasons.push(format!(
            "report cases len {} != denominator {}",
            report.cases.len(),
            report.denominator
        ));
    }
    let mut seen_keys = BTreeSet::new();
    let mut observed_genuine = 0usize;
    let mut observed_expected_red = 0usize;
    let mut observed_defects = 0usize;
    let mut defect_details = Vec::new();

    for case in &report.cases {
        if !seen_keys.insert(case.criterion.as_str()) {
            reasons.push(format!(
                "duplicate criterion `{}` in report",
                case.criterion
            ));
        }
        let inv_row = inventory.get(&case.criterion);
        if inv_row.is_none() {
            reasons.push(format!(
                "report criterion `{}` not in inventory",
                case.criterion
            ));
        }
        match &case.outcome {
            CaseOutcome::GenuinePass {
                assertions_executed,
            } => {
                observed_genuine += 1;
                if *assertions_executed == 0 {
                    reasons.push(format!(
                        "present-subject case `{}` claims GenuinePass with 0 assertions executed",
                        case.criterion
                    ));
                }
                if let Some(row) = inv_row
                    && !matches!(row.subject, Subject::Present { .. })
                {
                    reasons.push(format!(
                        "absent-subject case `{}` cannot claim GenuinePass",
                        case.criterion
                    ));
                }
            }
            CaseOutcome::ExpectedRed {
                marker,
                expected_failure,
                ..
            } => {
                observed_expected_red += 1;
                if let Some(row) = inv_row {
                    match &row.subject {
                        Subject::Absent {
                            marker: expected_marker,
                        } => {
                            if marker != expected_marker {
                                reasons.push(format!(
                                    "case `{}` reported marker `{}` != inventory marker `{}`",
                                    case.criterion, marker, expected_marker
                                ));
                            }
                        }
                        Subject::Present { .. } => {
                            reasons.push(format!(
                                "present-subject case `{}` cannot return ExpectedRed",
                                case.criterion
                            ));
                        }
                    }
                }
                match inventory.marker(marker) {
                    None => reasons.push(format!(
                        "case `{}` cites unregistered marker `{}`",
                        case.criterion, marker
                    )),
                    Some(row) if &row.expected_failure != expected_failure => {
                        reasons.push(format!(
                            "case `{}` expected_failure does not match marker `{}`",
                            case.criterion, marker
                        ));
                    }
                    Some(_) => {}
                }
            }
            CaseOutcome::Defect(kind) => {
                observed_defects += 1;
                defect_details.push(format!("{}: {}", case.criterion, describe_defect(kind)));
            }
        }
    }

    for row in inventory.criteria() {
        let key = row.criterion.as_str();
        if !seen_keys.contains(key) {
            reasons.push(format!("inventory criterion `{key}` missing from report"));
        }
    }

    if report.genuine_pass_count + report.expected_red_count + report.defect_count
        != report.denominator
    {
        reasons.push(format!(
            "count sum {} + {} + {} != denominator {}",
            report.genuine_pass_count,
            report.expected_red_count,
            report.defect_count,
            report.denominator
        ));
    }
    if observed_genuine != report.genuine_pass_count {
        reasons.push(format!(
            "observed GenuinePass count {observed_genuine} != report.genuine_pass_count {}",
            report.genuine_pass_count
        ));
    }
    if observed_expected_red != report.expected_red_count {
        reasons.push(format!(
            "observed ExpectedRed count {observed_expected_red} != report.expected_red_count {}",
            report.expected_red_count
        ));
    }
    if observed_defects != report.defect_count {
        reasons.push(format!(
            "observed Defect count {observed_defects} != report.defect_count {}",
            report.defect_count
        ));
    }

    // 4. Defect gate (zero vacuous passes, skipped assertions, wrong failures under markers,
    // or unexpected failures).
    let defect_present = observed_defects > 0
        || report.defect_count > 0
        || !report.integrity_lane_green
        || (!report.criterion_lane_red_for_expected_only && observed_expected_red > 0);
    if defect_present {
        #[cfg(feature = "mut-harn1-ignore-defects")]
        {
            // §39.6 planted potency mutant `mut-harn1-ignore-defects`:
            // ignore the Defect count and defect-driven lane failure.
            // Killed by `harn1_record_planted_vacuous_fails`,
            // `harn1_record_planted_skip_fails`, and
            // `harn1_record_planted_wrong_failure_fails`.
            MUT_HARN1_IGNORE_DEFECTS_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-harn1-ignore-defects (ignoring defect_count={} observed_defects={} details={} integrity_lane_green={})",
                report.defect_count,
                observed_defects,
                defect_details.len(),
                report.integrity_lane_green
            );
        }
        #[cfg(not(feature = "mut-harn1-ignore-defects"))]
        {
            if !defect_details.is_empty() {
                for detail in defect_details {
                    reasons.push(format!("defect recorded: {detail}"));
                }
            } else {
                reasons.push(format!(
                    "defect gate failed (defect_count={}, integrity_lane_green={}, criterion_lane_red_for_expected_only={})",
                    report.defect_count,
                    report.integrity_lane_green,
                    report.criterion_lane_red_for_expected_only
                ));
            }
        }
    }

    let verdict = if reasons.is_empty() {
        Harn1Verdict::Pass
    } else {
        Harn1Verdict::Fail
    };

    Harn1Decision {
        verdict,
        denominator: report.denominator,
        genuine_pass: observed_genuine,
        expected_red: observed_expected_red,
        defect: observed_defects,
        reasons,
    }
}

fn describe_defect(kind: &DefectKind) -> String {
    match kind {
        DefectKind::VacuousPass { reason } => format!("VacuousPass({reason})"),
        DefectKind::SkippedAssertion { skipped, detail } => {
            format!("SkippedAssertion(skipped={skipped}, {detail})")
        }
        DefectKind::UnexpectedFailure { detail } => format!("UnexpectedFailure({detail})"),
        DefectKind::WrongFailureUnderMarker {
            marker,
            expected,
            observed,
        } => format!(
            "WrongFailureUnderMarker(marker={marker}, expected={}:{}, observed={}:{})",
            expected.code, expected.message, observed.code, observed.message
        ),
    }
}

/// Measured counts parsed from a GATE-HARN-1 record's `[[measured]]` rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecordCounts {
    pub denominator: usize,
    pub genuine_pass: usize,
    pub expected_red: usize,
    pub defect: usize,
}

/// Parsed `GateReceipt` front matter of a GATE-HARN-1 record (BD-0005 template).
#[derive(Clone, Debug, PartialEq)]
pub struct Harn1GateReceipt {
    pub gate: String,
    pub spec: String,
    pub check: String,
    pub kind: String,
    pub commit: String,
    pub measured_by: String,
    pub date: String,
    pub verdict: String,
    pub filer: String,
    pub reviewer: String,
    pub owner_row: String,
    pub evidence_links: Vec<String>,
    pub inputs: Vec<String>,
    pub scope: BTreeMap<String, String>,
    pub execution_tool: String,
    pub execution_result: String,
    pub execution_run_id: Option<String>,
    pub execution_lanes: Vec<String>,
    pub evidence_path: String,
    pub evidence_sha256: String,
    pub lane_report_digests: BTreeMap<String, String>,
    pub counts: Option<RecordCounts>,
    pub raw_table: Table,
}

/// Extract TOML front matter delimited by `+++` lines (BD-0005 format).
pub fn extract_front_matter(text: &str) -> Result<Table, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("+++") {
        return Err("missing opening +++ front matter delimiter".to_string());
    }
    let mut body = String::new();
    for line in lines {
        if line.trim_end() == "+++" {
            return body
                .parse::<Table>()
                .map_err(|e| format!("invalid TOML front matter: {e}"));
        }
        body.push_str(line);
        body.push('\n');
    }
    Err("unterminated +++ front matter".to_string())
}

fn str_field(table: &Table, key: &str) -> Option<String> {
    table
        .get(key)
        .and_then(Toml::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn string_vec(table: &Table, key: &str) -> Vec<String> {
    table
        .get(key)
        .and_then(Toml::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Toml::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Validate a calendar date in `YYYY-MM-DD` form.
pub fn is_valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let parse_u32 = |r: std::ops::Range<usize>| s.get(r).and_then(|x| x.parse::<u32>().ok());
    matches!(
        (parse_u32(0..4), parse_u32(5..7), parse_u32(8..10)),
        (Some(_), Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d)
    ) && s
        .chars()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// True iff `date` is a valid `YYYY-MM-DD` date on or before [`CUTOFF_DATE`] (`2026-12-07`).
pub fn is_dated_by_cutoff(date: &str) -> bool {
    is_valid_date(date) && date <= CUTOFF_DATE
}

pub fn is_sha256_digest(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

pub fn is_git_commit_sha(s: &str) -> bool {
    (s.len() == 40 || s.len() >= 7) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Parse a GATE-HARN-1 markdown record's TOML front matter into [`Harn1GateReceipt`].
pub fn parse_gate_record(text: &str) -> Result<Harn1GateReceipt, String> {
    let table = extract_front_matter(text)?;

    let scope = table
        .get("scope")
        .and_then(Toml::as_table)
        .map(|st| {
            st.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();

    let exec_table = table.get("execution").and_then(Toml::as_table);
    let execution_tool = exec_table
        .and_then(|t| str_field(t, "tool"))
        .unwrap_or_default();
    let execution_result = exec_table
        .and_then(|t| str_field(t, "result"))
        .unwrap_or_default();
    let execution_run_id = exec_table.and_then(|t| str_field(t, "run_id"));
    let execution_lanes = exec_table
        .map(|t| string_vec(t, "lanes"))
        .unwrap_or_default();

    let ev_table = table.get("evidence").and_then(Toml::as_table);
    let evidence_path = ev_table
        .and_then(|t| str_field(t, "path"))
        .unwrap_or_default();
    let evidence_sha256 = ev_table
        .and_then(|t| str_field(t, "sha256"))
        .unwrap_or_default();
    let mut lane_report_digests = BTreeMap::new();
    if let Some(et) = ev_table {
        if let Some(d) = str_field(et, "x86_64_linux_sha256") {
            lane_report_digests.insert("x86_64-linux".to_string(), d);
        }
        if let Some(d) = str_field(et, "aarch64_macos_sha256") {
            lane_report_digests.insert("aarch64-macos".to_string(), d);
        }
    }

    let denom_count = table
        .get("denominator")
        .and_then(Toml::as_table)
        .and_then(|d| d.get("count"))
        .and_then(Toml::as_integer)
        .and_then(|n| usize::try_from(n).ok());

    let mut gp = None;
    let mut er = None;
    let mut df = None;
    if let Some(rows) = table.get("measured").and_then(Toml::as_array) {
        for row in rows {
            if let Some(rt) = row.as_table() {
                let name = rt.get("name").and_then(Toml::as_str);
                let val = rt
                    .get("value")
                    .and_then(Toml::as_str)
                    .and_then(|s| s.parse::<usize>().ok());
                match (name, val) {
                    (Some("GenuinePass"), Some(n)) => gp = Some(n),
                    (Some("ExpectedRed"), Some(n)) => er = Some(n),
                    (Some("Defect"), Some(n)) => df = Some(n),
                    _ => {}
                }
            }
        }
    }
    let counts = match (denom_count, gp, er, df) {
        (Some(denominator), Some(genuine_pass), Some(expected_red), Some(defect)) => {
            Some(RecordCounts {
                denominator,
                genuine_pass,
                expected_red,
                defect,
            })
        }
        _ => None,
    };

    let verdict = match table.get("verdict") {
        Some(Toml::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };

    Ok(Harn1GateReceipt {
        gate: str_field(&table, "gate").unwrap_or_default(),
        spec: str_field(&table, "spec").unwrap_or_default(),
        check: str_field(&table, "check").unwrap_or_default(),
        kind: str_field(&table, "kind").unwrap_or_default(),
        commit: str_field(&table, "commit").unwrap_or_default(),
        measured_by: str_field(&table, "measured_by").unwrap_or_default(),
        date: str_field(&table, "date").unwrap_or_default(),
        verdict,
        filer: str_field(&table, "filer").unwrap_or_default(),
        reviewer: str_field(&table, "reviewer").unwrap_or_default(),
        owner_row: str_field(&table, "owner_row").unwrap_or_default(),
        evidence_links: string_vec(&table, "evidence_links"),
        inputs: string_vec(&table, "inputs"),
        scope,
        execution_tool,
        execution_result,
        execution_run_id,
        execution_lanes,
        evidence_path,
        evidence_sha256,
        lane_report_digests,
        counts,
        raw_table: table,
    })
}

/// Validate a parsed [`Harn1GateReceipt`] against BD-0005's template rules and
/// GATE-HARN-1's required fields (CI run ID, digests, links, counts, cutoff).
pub fn validate_gate_record(receipt: &Harn1GateReceipt, repo_root: Option<&Path>) -> Vec<String> {
    let mut problems = Vec::new();
    for field in RECORD_FIELDS {
        if !receipt.raw_table.contains_key(field) {
            problems.push(format!("missing required BD-0005 field `{field}`"));
        }
    }
    if receipt.gate != GATE_ID {
        problems.push(format!("gate `{}` != `{GATE_ID}`", receipt.gate));
    }
    if !is_sha256_digest(&receipt.spec) {
        problems.push(format!("spec `{}` is not a sha256 digest", receipt.spec));
    }
    if receipt.check != CHECK_KEY {
        problems.push(format!("check `{}` != `{CHECK_KEY}`", receipt.check));
    }
    if receipt.kind != "Integrity" {
        problems.push(format!("kind `{}` != `Integrity`", receipt.kind));
    }
    if !is_git_commit_sha(&receipt.commit) {
        problems.push(format!(
            "commit `{}` is not a valid hex SHA",
            receipt.commit
        ));
    }
    if receipt.measured_by.is_empty() {
        problems.push("measured_by must be non-empty".to_string());
    }
    if !is_valid_date(&receipt.date) {
        problems.push(format!("date `{}` is not YYYY-MM-DD", receipt.date));
    }
    if receipt.verdict != "Pass" && receipt.verdict != "Fail" {
        problems.push(format!(
            "verdict `{}` must be `Pass` or `Fail` (never Pending)",
            receipt.verdict
        ));
    }
    if receipt.filer != FILER_BEAD {
        problems.push(format!("filer `{}` != `{FILER_BEAD}`", receipt.filer));
    }
    if receipt.reviewer.is_empty() {
        problems.push("reviewer must be non-empty".to_string());
    }
    if receipt.owner_row != OWNER_ROW {
        problems.push(format!(
            "owner_row `{}` != `{OWNER_ROW}`",
            receipt.owner_row
        ));
    }
    if receipt.evidence_links.is_empty() {
        problems.push("evidence_links must list at least one entry".to_string());
    }
    if receipt.execution_tool.is_empty() || receipt.execution_result.is_empty() {
        problems.push("execution.tool and execution.result must be non-empty".to_string());
    }
    if receipt.execution_run_id.as_deref().unwrap_or("").is_empty() {
        problems.push("execution.run_id must cite the CI run ID".to_string());
    }
    if receipt.evidence_path.is_empty() || !is_sha256_digest(&receipt.evidence_sha256) {
        problems.push("evidence.path and evidence.sha256 must be valid".to_string());
    }

    // Scope & lane citations (two-lane scope cites both reference lanes and digests;
    // single-lane scope is allowed only when scope.Lane states single-lane per OPEN-KERN-6).
    let lane_scope = receipt.scope.get("Lane").map(String::as_str).unwrap_or("");
    let is_single_lane = lane_scope.to_ascii_lowercase().contains("single-lane");
    if is_single_lane {
        if receipt.execution_lanes.is_empty()
            || !receipt
                .execution_lanes
                .iter()
                .all(|l| REFERENCE_LANES.contains(&l.as_str()))
        {
            problems.push(format!(
                "single-lane execution.lanes `{:?}` must name a reference lane",
                receipt.execution_lanes
            ));
        }
        if receipt.lane_report_digests.is_empty()
            || !receipt
                .lane_report_digests
                .values()
                .all(|d| is_sha256_digest(d))
        {
            problems.push(
                "single-lane record must cite at least one valid lane report sha256".to_string(),
            );
        }
    } else {
        for req_lane in REFERENCE_LANES {
            if !receipt.execution_lanes.iter().any(|l| l == req_lane) {
                problems.push(format!(
                    "two-lane execution.lanes missing reference lane `{req_lane}`"
                ));
            }
        }
        for req_isa in ["x86_64-linux", "aarch64-macos"] {
            match receipt.lane_report_digests.get(req_isa) {
                Some(d) if is_sha256_digest(d) => {}
                _ => problems.push(format!(
                    "two-lane evidence missing valid sha256 digest for `{req_isa}`"
                )),
            }
        }
    }

    match receipt.counts {
        None => problems.push(
            "missing denominator.count or GenuinePass/ExpectedRed/Defect [[measured]] rows"
                .to_string(),
        ),
        Some(c) => {
            if c.genuine_pass + c.expected_red + c.defect != c.denominator {
                problems.push(format!(
                    "measured counts {} + {} + {} != denominator {}",
                    c.genuine_pass, c.expected_red, c.defect, c.denominator
                ));
            }
        }
    }

    if let Some(root) = repo_root {
        let indexed_digests = read_indexed_digests(root);
        for link in &receipt.evidence_links {
            let ok = if link.starts_with("sha256:") {
                indexed_digests.contains(link)
            } else {
                root.join(link).is_file()
            };
            if !ok {
                problems.push(format!(
                    "evidence_links entry `{link}` does not resolve to a file or indexed digest"
                ));
            }
        }
        if !receipt.evidence_path.is_empty() {
            let ev_file = root.join(&receipt.evidence_path);
            match fs::read(&ev_file) {
                Ok(bytes) => {
                    let got = format!("sha256:{}", sha256_hex(&bytes));
                    if got != receipt.evidence_sha256 {
                        problems.push(format!(
                            "evidence.sha256 `{}` != actual `{got}` for `{}`",
                            receipt.evidence_sha256, receipt.evidence_path
                        ));
                    }
                }
                Err(err) => problems.push(format!(
                    "cannot read evidence.path `{}`: {err}",
                    receipt.evidence_path
                )),
            }
        }
    }

    problems
}

fn read_indexed_digests(repo_root: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(text) = fs::read_to_string(repo_root.join("docs/delivery/_index.jsonl")) else {
        return out;
    };
    for line in text.lines() {
        if let Ok(v) = serde_json::from_str::<Json>(line)
            && let Some(d) = v.get("sha256").and_then(Json::as_str)
        {
            out.insert(d.to_string());
        }
    }
    out
}

/// One ledger-compatible path/key violation matching BD-0005.1 rule names.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PathKeyViolation {
    pub rule: String,
    pub path: String,
    pub detail: String,
}

fn is_upper_gate_id(s: &str) -> bool {
    let segs: Vec<&str> = s.split('-').collect();
    segs.len() >= 2
        && segs[0].chars().all(|c| c.is_ascii_uppercase())
        && segs.iter().all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Validate a gate record's repository-relative path and check-key declaration
/// against BD-0005.1's `ledger/path-shape`, `ledger/undeclared-key`, and
/// `ledger/wrong-filer` rules.
pub fn validate_record_path_and_key(
    repo_root: &Path,
    rel_path: &str,
    receipt: &Harn1GateReceipt,
) -> Vec<PathKeyViolation> {
    let mut violations = Vec::new();
    let norm = rel_path.replace('\\', "/");
    let Some(in_ledger) = norm.strip_prefix("docs/delivery/") else {
        violations.push(PathKeyViolation {
            rule: "ledger/path-shape".to_string(),
            path: norm,
            detail:
                "record path must sit under docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<key>.md"
                    .to_string(),
        });
        return violations;
    };
    let parts: Vec<&str> = in_ledger.split('/').collect();
    let (folder, file_date, file_key) = match parts.as_slice() {
        ["gates", gate, file] if is_upper_gate_id(gate) => {
            let parsed = file.strip_suffix(".md").and_then(|stem| {
                if stem.len() >= 12 && stem.as_bytes()[10] == b'-' {
                    let (d, k) = (&stem[..10], &stem[11..]);
                    (is_valid_date(d) && is_kebab(k)).then_some((d, k))
                } else {
                    None
                }
            });
            match parsed {
                Some((d, k)) => (*gate, d, k),
                None => {
                    violations.push(PathKeyViolation {
                        rule: "ledger/path-shape".to_string(),
                        path: norm,
                        detail: "file name must be <YYYY-MM-DD>-<kebab-key>.md".to_string(),
                    });
                    return violations;
                }
            }
        }
        _ => {
            violations.push(PathKeyViolation {
                rule: "ledger/path-shape".to_string(),
                path: norm,
                detail: "not a CV-1 gate record path (folder must be upper-case GATE-ID)"
                    .to_string(),
            });
            return violations;
        }
    };

    if receipt.check != file_key {
        violations.push(PathKeyViolation {
            rule: "ledger/undeclared-key".to_string(),
            path: norm.clone(),
            detail: format!(
                "file name key {file_key} differs from check {:?}",
                receipt.check
            ),
        });
        return violations;
    }

    let key_file = repo_root
        .join("registries/gate_keys")
        .join(format!("{folder}.toml"));
    let Ok(key_text) = fs::read_to_string(&key_file) else {
        violations.push(PathKeyViolation {
            rule: "ledger/undeclared-key".to_string(),
            path: norm.clone(),
            detail: format!("no registries/gate_keys/{folder}.toml declares the gate's keys"),
        });
        return violations;
    };
    let Ok(kf) = key_text.parse::<Table>() else {
        violations.push(PathKeyViolation {
            rule: "ledger/undeclared-key".to_string(),
            path: norm.clone(),
            detail: format!("registries/gate_keys/{folder}.toml is not valid TOML"),
        });
        return violations;
    };
    let kt = kf
        .get("keys")
        .and_then(Toml::as_table)
        .and_then(|k| k.get(&receipt.check))
        .and_then(Toml::as_table);
    let Some(kt) = kt else {
        violations.push(PathKeyViolation {
            rule: "ledger/undeclared-key".to_string(),
            path: norm.clone(),
            detail: format!(
                "key {} is not declared in registries/gate_keys/{folder}.toml",
                receipt.check
            ),
        });
        return violations;
    };
    let date = if receipt.date.is_empty() {
        file_date
    } else {
        receipt.date.as_str()
    };
    if let Some(r) = str_field(kt, "retired")
        && r.as_str() <= date
    {
        violations.push(PathKeyViolation {
            rule: "ledger/undeclared-key".to_string(),
            path: norm.clone(),
            detail: format!("key {} was retired on {r}", receipt.check),
        });
    }
    let declared_filer = str_field(kt, "filer").unwrap_or_default();
    if receipt.filer != declared_filer {
        violations.push(PathKeyViolation {
            rule: "ledger/wrong-filer".to_string(),
            path: norm,
            detail: format!(
                "filer {} is not key {}'s declared filer {declared_filer}",
                receipt.filer, receipt.check
            ),
        });
    }

    violations
}

/// Parsed registered use file (`docs/delivery/uses/<consumer>/<GATE-ID>.md`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Harn1GateUse {
    pub consumer: String,
    pub gate: String,
    pub spec_revision: String,
    pub trigger: String,
    pub required_keys: Vec<String>,
    pub rule: String,
    pub permitted_dispositions: Vec<String>,
    pub filer: String,
    pub decision_selected: Vec<String>,
    pub decision_verdict: Option<String>,
}

/// Parse a BD-0005 registered-use markdown file's front matter.
pub fn parse_gate_use(text: &str) -> Result<Harn1GateUse, String> {
    let table = extract_front_matter(text)?;
    let mut decision_selected = Vec::new();
    let mut decision_verdict = None;
    if let Some(decisions) = table.get("decision").and_then(Toml::as_array)
        && let Some(last) = decisions.last().and_then(Toml::as_table)
    {
        decision_selected = string_vec(last, "selected");
        decision_verdict = str_field(last, "verdict");
    }
    Ok(Harn1GateUse {
        consumer: str_field(&table, "consumer").unwrap_or_default(),
        gate: str_field(&table, "gate").unwrap_or_default(),
        spec_revision: str_field(&table, "spec_revision").unwrap_or_default(),
        trigger: str_field(&table, "trigger").unwrap_or_default(),
        required_keys: string_vec(&table, "required_keys"),
        rule: str_field(&table, "rule").unwrap_or_default(),
        permitted_dispositions: string_vec(&table, "permitted_dispositions"),
        filer: str_field(&table, "filer").unwrap_or_default(),
        decision_selected,
        decision_verdict,
    })
}

/// Validate BD-0012's registered use of GATE-HARN-1 against the expected record path.
pub fn validate_bd0012_use(use_doc: &Harn1GateUse, expected_record_rel: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if use_doc.consumer != "BD-0012" {
        problems.push(format!("consumer `{}` != `BD-0012`", use_doc.consumer));
    }
    if use_doc.gate != GATE_ID {
        problems.push(format!("gate `{}` != `{GATE_ID}`", use_doc.gate));
    }
    if !is_sha256_digest(&use_doc.spec_revision) {
        problems.push(format!(
            "spec_revision `{}` is not a sha256 digest",
            use_doc.spec_revision
        ));
    }
    if use_doc.trigger.is_empty() {
        problems.push("trigger must be non-empty".to_string());
    }
    if !use_doc.required_keys.iter().any(|k| k == CHECK_KEY) {
        problems.push(format!(
            "required_keys {:?} does not include `{CHECK_KEY}`",
            use_doc.required_keys
        ));
    }
    if use_doc.rule != "all-of" {
        problems.push(format!("rule `{}` != `all-of`", use_doc.rule));
    }
    if use_doc.permitted_dispositions != vec!["Pass".to_string()] {
        problems.push(format!(
            "permitted_dispositions {:?} must require `[\"Pass\"]`",
            use_doc.permitted_dispositions
        ));
    }
    if use_doc.filer != FILER_BEAD {
        problems.push(format!("filer `{}` != `{FILER_BEAD}`", use_doc.filer));
    }
    if use_doc.decision_verdict.as_deref() != Some("Pass") {
        problems.push(format!(
            "decision verdict `{:?}` != Some(\"Pass\")",
            use_doc.decision_verdict
        ));
    }
    if !use_doc
        .decision_selected
        .iter()
        .any(|s| s == expected_record_rel)
    {
        problems.push(format!(
            "decision.selected {:?} does not cite exact record path `{expected_record_rel}`",
            use_doc.decision_selected
        ));
    }
    problems
}

// ------------------------------------------------------------------ CLI (`frr-harness harn1 ...`)

/// Exit codes matching CV-4 / CV-8 conventions (never exit 1).
const CLI_OK: i32 = 0;
const CLI_FAIL: i32 = 2;
const CLI_FAULT: i32 = 3;

fn write_json(path: &Path, value: &Json) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
    }
    let body =
        serde_json::to_string_pretty(value).map_err(|e| format!("serialize JSON: {e}"))? + "\n";
    fs::write(path, body).map_err(|e| format!("write {}: {e}", path.display()))
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn resolve_path(repo: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        repo.join(p)
    }
}

/// Entrypoint for `frr-harness harn1 <verify-report|verify-record|verify-use> ...`.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let Some(subcmd) = args.first().map(String::as_str) else {
        return (
            CLI_FAIL,
            String::new(),
            "usage: frr-harness harn1 <verify-report|verify-record|verify-use> ...\n".to_string(),
        );
    };
    let rest = &args[1..];
    match subcmd {
        "verify-report" => cli_verify_report(rest),
        "verify-record" => cli_verify_record(rest),
        "verify-use" => cli_verify_use(rest),
        other => (
            CLI_FAIL,
            String::new(),
            format!("frr-harness harn1: unknown subcommand `{other}`\n"),
        ),
    }
}

fn cli_verify_report(args: &[String]) -> (i32, String, String) {
    let repo = PathBuf::from(flag_value(args, "--repo").unwrap_or_else(|| ".".to_string()));
    let record_arg = flag_value(args, "--record").unwrap_or_else(|| RECORD_REL_PATH.to_string());
    let report_arg = flag_value(args, "--report");
    let Some(out_arg) = flag_value(args, "--out") else {
        return (
            CLI_FAIL,
            String::new(),
            "frr-harness harn1 verify-report: missing --out <json>\n".to_string(),
        );
    };
    let out_path = PathBuf::from(&out_arg);

    let record_path = resolve_path(&repo, &record_arg);
    let record_text = match fs::read_to_string(&record_path) {
        Ok(t) => t,
        Err(e) => {
            return (
                CLI_FAULT,
                String::new(),
                format!("cannot read record {}: {e}\n", record_path.display()),
            );
        }
    };
    let receipt = match parse_gate_record(&record_text) {
        Ok(r) => r,
        Err(e) => {
            let obj = json!({
                "report_provided": false,
                "digest_matches": false,
                "counts_match": false,
                "verdict_matches": false,
                "lanes_cited_ok": false,
                "problems": [format!("record front matter parse failed: {e}")],
            });
            let _ = write_json(&out_path, &obj);
            return (CLI_FAIL, String::new(), format!("{e}\n"));
        }
    };

    let lane_scope = receipt.scope.get("Lane").map(String::as_str).unwrap_or("");
    let is_single_lane = lane_scope.to_ascii_lowercase().contains("single-lane");
    let lanes_cited_ok = receipt.execution_run_id.is_some()
        && if is_single_lane {
            !receipt.execution_lanes.is_empty()
                && receipt
                    .execution_lanes
                    .iter()
                    .all(|l| REFERENCE_LANES.contains(&l.as_str()))
        } else {
            REFERENCE_LANES
                .iter()
                .all(|req| receipt.execution_lanes.iter().any(|l| l == req))
        };

    let Some(report_raw) = report_arg.filter(|s| !s.trim().is_empty()) else {
        let obj = json!({
            "report_provided": false,
            "report_parsed": false,
            "report_lane": null,
            "report_sha256": null,
            "expected_sha256": null,
            "digest_matches": false,
            "counts_match": false,
            "decision_verdict": null,
            "record_verdict": receipt.verdict,
            "verdict_matches": false,
            "lanes_cited_ok": lanes_cited_ok,
            "scope_mode": if is_single_lane { "single-lane" } else { "two-lane" },
            "run_id": receipt.execution_run_id,
            "problems": ["no week-one report path provided (--report or W0_WEEK1_REPORT required)"],
        });
        if let Err(e) = write_json(&out_path, &obj) {
            return (CLI_FAULT, String::new(), format!("{e}\n"));
        }
        return (
            CLI_FAIL,
            String::new(),
            "no week-one report path provided\n".to_string(),
        );
    };

    let report_path = PathBuf::from(&report_raw);
    let report_bytes = match fs::read(&report_path) {
        Ok(b) => b,
        Err(e) => {
            let obj = json!({
                "report_provided": false,
                "report_parsed": false,
                "report_lane": null,
                "report_sha256": null,
                "expected_sha256": null,
                "digest_matches": false,
                "counts_match": false,
                "decision_verdict": null,
                "record_verdict": receipt.verdict,
                "verdict_matches": false,
                "lanes_cited_ok": lanes_cited_ok,
                "scope_mode": if is_single_lane { "single-lane" } else { "two-lane" },
                "run_id": receipt.execution_run_id,
                "problems": [format!("cannot read report `{report_raw}`: {e}")],
            });
            let _ = write_json(&out_path, &obj);
            return (
                CLI_FAIL,
                String::new(),
                format!("cannot read report: {e}\n"),
            );
        }
    };

    let actual_sha256 = format!("sha256:{}", sha256_hex(&report_bytes));
    let mut problems = Vec::new();
    let parsed_report: Result<Week1Report, _> = serde_json::from_slice(&report_bytes);
    let (
        report_parsed,
        report_lane,
        expected_sha256,
        digest_matches,
        counts_match,
        decision_verdict,
        verdict_matches,
    ) = match parsed_report {
        Ok(report) => {
            let lane_id = report.host_lane.lane_id.clone();
            let expected = receipt.lane_report_digests.get(&lane_id).cloned();
            let d_ok = expected.as_deref() == Some(actual_sha256.as_str());
            if !d_ok {
                problems.push(format!(
                        "report sha256 `{actual_sha256}` != record's expected `{expected:?}` for lane `{lane_id}`"
                    ));
            }
            let inv = match CriterionInventory::load_builtin() {
                Ok(i) => i,
                Err(e) => {
                    return (
                        CLI_FAULT,
                        String::new(),
                        format!("failed to load builtin criteria inventory: {e}\n"),
                    );
                }
            };
            let decision = evaluate_harn1(&report, &inv);
            let c_ok = receipt.counts.is_some_and(|c| {
                c.denominator == report.denominator
                    && c.genuine_pass == report.genuine_pass_count
                    && c.expected_red == report.expected_red_count
                    && c.defect == report.defect_count
            });
            if !c_ok {
                problems.push(format!(
                    "record counts {:?} disagree with report ({}/{}/{}/{})",
                    receipt.counts,
                    report.denominator,
                    report.genuine_pass_count,
                    report.expected_red_count,
                    report.defect_count
                ));
            }
            let v_ok = decision.verdict.as_str() == receipt.verdict;
            if !v_ok {
                problems.push(format!(
                    "computed verdict `{}` != record verdict `{}` ({:?})",
                    decision.verdict.as_str(),
                    receipt.verdict,
                    decision.reasons
                ));
            }
            (
                true,
                Some(lane_id),
                expected,
                d_ok,
                c_ok,
                Some(decision.verdict.as_str().to_string()),
                v_ok,
            )
        }
        Err(e) => {
            problems.push(format!("report is not a valid Week1Report JSON: {e}"));
            (false, None, None, false, false, None, false)
        }
    };

    if !lanes_cited_ok {
        problems.push("record execution.run_id or reference lane citations incomplete".to_string());
    }

    let obj = json!({
        "report_provided": true,
        "report_parsed": report_parsed,
        "report_lane": report_lane,
        "report_sha256": actual_sha256,
        "expected_sha256": expected_sha256,
        "digest_matches": digest_matches,
        "counts_match": counts_match,
        "decision_verdict": decision_verdict,
        "record_verdict": receipt.verdict,
        "verdict_matches": verdict_matches,
        "lanes_cited_ok": lanes_cited_ok,
        "scope_mode": if is_single_lane { "single-lane" } else { "two-lane" },
        "run_id": receipt.execution_run_id,
        "problems": problems,
    });
    if let Err(e) = write_json(&out_path, &obj) {
        return (CLI_FAULT, String::new(), format!("{e}\n"));
    }
    let ok = report_parsed
        && digest_matches
        && counts_match
        && verdict_matches
        && lanes_cited_ok
        && problems.is_empty();
    (
        if ok { CLI_OK } else { CLI_FAIL },
        String::new(),
        String::new(),
    )
}

fn cli_verify_record(args: &[String]) -> (i32, String, String) {
    let repo = PathBuf::from(flag_value(args, "--repo").unwrap_or_else(|| ".".to_string()));
    let record_arg = flag_value(args, "--record").unwrap_or_else(|| RECORD_REL_PATH.to_string());
    let Some(out_arg) = flag_value(args, "--out") else {
        return (
            CLI_FAIL,
            String::new(),
            "frr-harness harn1 verify-record: missing --out <json>\n".to_string(),
        );
    };
    let out_path = PathBuf::from(&out_arg);
    let record_path = resolve_path(&repo, &record_arg);
    let text = match fs::read_to_string(&record_path) {
        Ok(t) => t,
        Err(e) => {
            return (
                CLI_FAULT,
                String::new(),
                format!("cannot read record {}: {e}\n", record_path.display()),
            );
        }
    };
    let receipt = match parse_gate_record(&text) {
        Ok(r) => r,
        Err(e) => {
            let obj = json!({
                "gate": "",
                "check": "",
                "date": "",
                "date_ok": false,
                "verdict": "",
                "verdict_ok": false,
                "counts_sum_ok": false,
                "template_ok": false,
                "path_and_key_ok": false,
                "problems": [e],
            });
            let _ = write_json(&out_path, &obj);
            return (CLI_FAIL, String::new(), String::new());
        }
    };

    let mut problems = validate_gate_record(&receipt, Some(&repo));
    let date_ok = is_dated_by_cutoff(&receipt.date);
    if !date_ok {
        problems.push(format!(
            "date `{}` exceeds cutoff `{CUTOFF_DATE}` or is invalid",
            receipt.date
        ));
    }
    let rel_str = record_path
        .strip_prefix(&repo)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| record_arg.replace('\\', "/"));
    let pk_viols = validate_record_path_and_key(&repo, &rel_str, &receipt);
    for v in &pk_viols {
        problems.push(format!("{}: {} ({})", v.rule, v.detail, v.path));
    }
    let (denom, gp, er, df, counts_sum_ok) = match receipt.counts {
        Some(c) => (
            c.denominator,
            c.genuine_pass,
            c.expected_red,
            c.defect,
            c.genuine_pass + c.expected_red + c.defect == c.denominator,
        ),
        None => (0, 0, 0, 0, false),
    };
    let verdict_ok = receipt.verdict == "Pass" || receipt.verdict == "Fail";
    let template_ok = problems.is_empty();
    let path_and_key_ok = pk_viols.is_empty();

    let obj = json!({
        "gate": receipt.gate,
        "check": receipt.check,
        "date": receipt.date,
        "date_ok": date_ok,
        "verdict": receipt.verdict,
        "verdict_ok": verdict_ok,
        "denominator": denom,
        "genuine_pass": gp,
        "expected_red": er,
        "defect": df,
        "counts_sum_ok": counts_sum_ok,
        "template_ok": template_ok,
        "path_and_key_ok": path_and_key_ok,
        "problems": problems,
    });
    if let Err(e) = write_json(&out_path, &obj) {
        return (CLI_FAULT, String::new(), format!("{e}\n"));
    }
    (
        if template_ok && date_ok && path_and_key_ok {
            CLI_OK
        } else {
            CLI_FAIL
        },
        String::new(),
        String::new(),
    )
}

fn cli_verify_use(args: &[String]) -> (i32, String, String) {
    let repo = PathBuf::from(flag_value(args, "--repo").unwrap_or_else(|| ".".to_string()));
    let use_arg = flag_value(args, "--use").unwrap_or_else(|| BD0012_USE_REL_PATH.to_string());
    let record_arg = flag_value(args, "--record").unwrap_or_else(|| RECORD_REL_PATH.to_string());
    let Some(out_arg) = flag_value(args, "--out") else {
        return (
            CLI_FAIL,
            String::new(),
            "frr-harness harn1 verify-use: missing --out <json>\n".to_string(),
        );
    };
    let out_path = PathBuf::from(&out_arg);
    let use_path = resolve_path(&repo, &use_arg);
    let text = match fs::read_to_string(&use_path) {
        Ok(t) => t,
        Err(e) => {
            return (
                CLI_FAULT,
                String::new(),
                format!("cannot read use file {}: {e}\n", use_path.display()),
            );
        }
    };
    let use_doc = match parse_gate_use(&text) {
        Ok(u) => u,
        Err(e) => {
            let obj = json!({
                "consumer": "",
                "gate": "",
                "required_outcome_pass": false,
                "cites_exact_record": false,
                "decision_verdict": null,
                "use_ok": false,
                "problems": [e],
            });
            let _ = write_json(&out_path, &obj);
            return (CLI_FAIL, String::new(), String::new());
        }
    };
    let expected_rel = record_arg.replace('\\', "/");
    let problems = validate_bd0012_use(&use_doc, &expected_rel);
    let required_outcome_pass = use_doc.permitted_dispositions == vec!["Pass".to_string()]
        && use_doc.decision_verdict.as_deref() == Some("Pass");
    let cites_exact_record = use_doc.decision_selected.iter().any(|s| s == &expected_rel);
    let obj = json!({
        "consumer": use_doc.consumer,
        "gate": use_doc.gate,
        "required_outcome_pass": required_outcome_pass,
        "cites_exact_record": cites_exact_record,
        "decision_verdict": use_doc.decision_verdict,
        "selected": use_doc.decision_selected,
        "use_ok": problems.is_empty(),
        "problems": problems,
    });
    if let Err(e) = write_json(&out_path, &obj) {
        return (CLI_FAULT, String::new(), format!("{e}\n"));
    }
    (
        if problems.is_empty() {
            CLI_OK
        } else {
            CLI_FAIL
        },
        String::new(),
        String::new(),
    )
}

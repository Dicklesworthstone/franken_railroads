//! BD-0293 (`frr-rlt.6`): GATE-HARN-1 decision rule, `GateReceipt` front-matter
//! parser, BD-0012 use validator, and CLI (plan §39.12, §40.2, §43.2).
//!
//! Ledger path-shape and check-key rules live in `xtask::ledger` (tested by
//! `xtask/tests/harn1_ledger.rs`) and are not duplicated here.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::criteria::{
    CLAIM_LINT_CRITERION_KEY, CLAIM_LINT_MARKER_ID, CriterionInventory, Subject, sha256_hex,
};
use crate::week1::{CaseOutcome, Week1Report};

pub const GATE_ID: &str = "GATE-HARN-1";
pub const CHECK_KEY: &str = "week1-harness";
pub const FILER_BEAD: &str = "BD-0293";
pub const CUTOFF_DATE: &str = "2026-12-07";
pub const RECORD_REL_PATH: &str = "docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md";
pub const BD0012_USE_REL_PATH: &str = "docs/delivery/uses/BD-0012/GATE-HARN-1.md";
pub const OWNER_ROW: &str = "§39.12 GATE-HARN-1";
pub const REFERENCE_LANES: [&str; 2] = ["lane-x86_64-linux", "lane-aarch64-macos"];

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

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Harn1Decision {
    pub verdict: Harn1Verdict,
    pub denominator: usize,
    pub genuine_pass: usize,
    pub expected_red: usize,
    pub defect: usize,
    pub reasons: Vec<String>,
}

/// Evaluate a week-one run report and inventory under the §39.12 GATE-HARN-1 rules.
pub fn evaluate_harn1(report: &Week1Report, inventory: &CriterionInventory) -> Harn1Decision {
    let mut reasons = Vec::new();
    if let Err(err) = inventory.verify_coverage() {
        reasons.push(format!("inventory coverage incomplete: {err}"));
    }
    if !inventory.unused_markers().is_empty() {
        reasons.push(format!("unused markers: {:?}", inventory.unused_markers()));
    }
    let cl_ok = inventory
        .get(CLAIM_LINT_CRITERION_KEY)
        .is_some_and(|c| match &c.subject {
            Subject::Absent { marker: m } => {
                m.as_str() == CLAIM_LINT_MARKER_ID && inventory.marker(m).is_some()
            }
            Subject::Present { .. } => true,
        });
    if !cl_ok {
        reasons.push(format!(
            "`{CLAIM_LINT_CRITERION_KEY}` not under `{CLAIM_LINT_MARKER_ID}`"
        ));
    }
    let ic = &report.integrity;
    for (ok, name) in [
        (ic.criteria_coverage_ok, "criteria_coverage_ok"),
        (ic.obligations_ok, "obligations_ok"),
        (ic.fixtures_ok, "fixtures_ok"),
        (ic.plan_check_ok, "plan_check_ok"),
        (ic.claim_lint_registered_under_bd_0021, "claim_lint"),
        (ic.assertions_executed > 0, "assertions_executed"),
    ] {
        if !ok {
            reasons.push(format!("integrity.{name} failed"));
        }
    }
    let inv_len = inventory.criteria().len();
    if report.denominator != inv_len || report.cases.len() != report.denominator {
        let (d, n) = (report.denominator, report.cases.len());
        reasons.push(format!(
            "denominator {d} / cases {n} != inventory {inv_len}"
        ));
    }

    let (mut seen, mut defect_details) = (BTreeSet::new(), Vec::new());
    let (mut genuine, mut expected_red, mut defects) = (0usize, 0usize, 0usize);
    for case in &report.cases {
        let cid = case.criterion.as_str();
        if !seen.insert(cid) {
            reasons.push(format!("duplicate criterion `{cid}`"));
        }
        let inv_row = inventory.get(cid);
        if inv_row.is_none() {
            reasons.push(format!("unknown criterion `{cid}`"));
        }
        match &case.outcome {
            CaseOutcome::GenuinePass {
                assertions_executed: n,
            } => {
                genuine += 1;
                if *n == 0 || inv_row.is_some_and(|r| !matches!(r.subject, Subject::Present { .. }))
                {
                    reasons.push(format!("invalid GenuinePass for `{cid}`"));
                }
            }
            CaseOutcome::ExpectedRed {
                marker,
                expected_failure,
                ..
            } => {
                expected_red += 1;
                let sub_ok = matches!(inv_row.map(|r| &r.subject), Some(Subject::Absent { marker: e }) if e == marker);
                let mkr_ok = inventory
                    .marker(marker)
                    .is_some_and(|m| &m.expected_failure == expected_failure);
                if !sub_ok || !mkr_ok {
                    reasons.push(format!("invalid ExpectedRed `{cid}`"));
                }
            }
            CaseOutcome::Defect(kind) => {
                defects += 1;
                defect_details.push(format!("defect {cid}: {kind:?}"));
            }
        }
    }
    for row in inventory.criteria() {
        if !seen.contains(row.criterion.as_str()) {
            reasons.push(format!("missing criterion `{}`", row.criterion));
        }
    }
    // Every case contributes exactly one outcome. Compare the filed totals
    // directly to the observed counts, without adding untrusted integers.
    let counts = RecordCounts::from_report(report);
    if !counts.sums_to_denominator()
        || (genuine, expected_red, defects)
            != (counts.genuine_pass, counts.expected_red, counts.defect)
    {
        reasons.push("report count summary disagrees with case outcomes".into());
    }

    let defect_present = defects > 0
        || report.defect_count > 0
        || !report.integrity_lane_green
        || (!report.criterion_lane_red_for_expected_only && expected_red > 0);
    if defect_present {
        #[cfg(feature = "mut-harn1-ignore-defects")]
        eprintln!(
            "MUTANT_ACTIVATED: mut-harn1-ignore-defects (defect_count={} observed={} details={} integrity_green={})",
            report.defect_count,
            defects,
            defect_details.len(),
            report.integrity_lane_green
        );
        #[cfg(not(feature = "mut-harn1-ignore-defects"))]
        if defect_details.is_empty() {
            let (dc, ig) = (report.defect_count, report.integrity_lane_green);
            reasons.push(format!(
                "defect gate failed (defect_count={dc}, integrity_green={ig})"
            ));
        } else {
            reasons.extend(defect_details);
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
        genuine_pass: genuine,
        expected_red,
        defect: defects,
        reasons,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecordCounts {
    pub denominator: usize,
    pub genuine_pass: usize,
    pub expected_red: usize,
    pub defect: usize,
}

impl RecordCounts {
    fn from_report(r: &Week1Report) -> Self {
        Self {
            denominator: r.denominator,
            genuine_pass: r.genuine_pass_count,
            expected_red: r.expected_red_count,
            defect: r.defect_count,
        }
    }

    fn sums_to_denominator(self) -> bool {
        self.genuine_pass
            .checked_add(self.expected_red)
            .and_then(|n| n.checked_add(self.defect))
            == Some(self.denominator)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct Harn1GateReceipt {
    pub gate: String,
    pub spec: String,
    pub check: String,
    pub kind: String,
    pub commit: String,
    pub scope: BTreeMap<String, String>,
    pub execution: ExecRef,
    pub evidence: EvidenceRef,
    pub inputs: Vec<String>,
    pub denominator: DenomRef,
    pub measured: Vec<MeasuredRow>,
    pub verdict: String,
    pub measured_by: String,
    pub date: String,
    pub filer: String,
    pub reviewer: String,
    pub owner_row: String,
    pub evidence_links: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct ExecRef {
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub lanes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct EvidenceRef {
    pub path: String,
    pub sha256: String,
    #[serde(default)]
    pub x86_64_linux_sha256: Option<String>,
    #[serde(default)]
    pub aarch64_macos_sha256: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct DenomRef {
    pub count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct MeasuredRow {
    pub name: String,
    pub value: String,
}

impl Harn1GateReceipt {
    pub fn lane_report_digest(&self, lane_id: &str) -> Option<&str> {
        match lane_id {
            "x86_64-linux" => self.evidence.x86_64_linux_sha256.as_deref(),
            "aarch64-macos" => self.evidence.aarch64_macos_sha256.as_deref(),
            _ => None,
        }
    }

    pub fn counts(&self) -> Option<RecordCounts> {
        let find = |name: &str| {
            let mut rows = self.measured.iter().filter(|row| row.name == name);
            let count = rows.next()?.value.parse::<usize>().ok()?;
            rows.next().is_none().then_some(count)
        };
        Some(RecordCounts {
            denominator: self.denominator.count,
            genuine_pass: find("GenuinePass")?,
            expected_red: find("ExpectedRed")?,
            defect: find("Defect")?,
        })
    }

    fn counts_ok(&self) -> bool {
        self.counts().is_some_and(RecordCounts::sums_to_denominator)
    }

    pub fn lanes_cited_ok(&self) -> bool {
        let exec = &self.execution;
        if exec.run_id.as_deref().is_none_or(|id| id.trim().is_empty()) {
            return false;
        }
        let single = self.scope.get("Lane").is_some_and(|scope| {
            scope
                .split(|c: char| !c.is_alphanumeric() && c != '-')
                .any(|word| word.eq_ignore_ascii_case("single-lane"))
        });
        let required = if single { 1 } else { REFERENCE_LANES.len() };
        let mut seen = BTreeSet::new();
        exec.lanes.len() == required
            && exec.lanes.iter().all(|lane| {
                seen.insert(lane)
                    && lane
                        .strip_prefix("lane-")
                        .and_then(|id| self.lane_report_digest(id))
                        .is_some_and(is_sha256_digest)
            })
    }
}

pub fn is_valid_date(s: &str) -> bool {
    matches!(s.as_bytes(), [_, _, _, _, b'-', _, _, b'-', _, _])
        && !s.contains('+')
        && crate::exit::parse_date(s).is_ok()
}

pub fn is_dated_by_cutoff(date: &str) -> bool {
    is_valid_date(date) && date <= CUTOFF_DATE
}

pub fn is_sha256_digest(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(crate::is_hex_64)
}

pub fn parse_gate_record(text: &str) -> Result<Harn1GateReceipt, String> {
    toml::from_str(&crate::front_matter_body(text)?)
        .map_err(|e| format!("invalid GATE-HARN-1 front matter: {e}"))
}

pub fn validate_gate_record(r: &Harn1GateReceipt, repo_root: Option<&Path>) -> Vec<String> {
    let mut p: Vec<String> = [
        (r.gate == GATE_ID, "gate != GATE-HARN-1"),
        (is_sha256_digest(&r.spec), "spec is not sha256"),
        (r.check == CHECK_KEY, "check != week1-harness"),
        (r.kind == "Integrity", "kind != Integrity"),
        (
            r.commit.len() >= 7 && r.commit.bytes().all(|b| b.is_ascii_hexdigit()),
            "commit invalid",
        ),
        (!r.measured_by.trim().is_empty(), "measured_by empty"),
        (is_valid_date(&r.date), "date invalid"),
        (
            r.verdict == "Pass" || r.verdict == "Fail",
            "verdict must be Pass or Fail (never Pending)",
        ),
        (r.filer == FILER_BEAD, "filer != BD-0293"),
        (!r.reviewer.trim().is_empty(), "reviewer empty"),
        (r.owner_row == OWNER_ROW, "owner_row mismatch"),
        (!r.evidence_links.is_empty(), "evidence_links empty"),
        (
            !r.evidence.path.is_empty() && is_sha256_digest(&r.evidence.sha256),
            "evidence path/sha256 invalid",
        ),
        (r.lanes_cited_ok(), "CI run_id / lanes / digests incomplete"),
        (r.counts_ok(), "missing or inconsistent measured counts"),
    ]
    .into_iter()
    .filter(|(ok, _)| !ok)
    .map(|(_, msg)| msg.to_string())
    .collect();

    if let Some(root) = repo_root {
        for link in &r.evidence_links {
            let ok = if link.starts_with("sha256:") {
                is_sha256_digest(link)
            } else {
                root.join(link).is_file()
            };
            if !ok {
                p.push(format!("evidence_links `{link}` does not resolve"));
            }
        }
        match fs::read(root.join(&r.evidence.path)) {
            Ok(b) if format!("sha256:{}", sha256_hex(&b)) == r.evidence.sha256 => {}
            Ok(_) => p.push(format!(
                "evidence.sha256 mismatch for `{}`",
                r.evidence.path
            )),
            Err(e) => p.push(format!("cannot read `{}`: {e}", r.evidence.path)),
        }
    }
    p
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct Harn1GateUse {
    pub consumer: String,
    pub gate: String,
    pub spec_revision: String,
    pub trigger: String,
    pub required_keys: Vec<String>,
    pub rule: String,
    pub permitted_dispositions: Vec<String>,
    pub filer: String,
    #[serde(default)]
    pub decision: Vec<UseDecision>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct UseDecision {
    pub selected: Vec<String>,
    pub verdict: String,
}

pub fn parse_gate_use(text: &str) -> Result<Harn1GateUse, String> {
    toml::from_str(&crate::front_matter_body(text)?)
        .map_err(|e| format!("invalid use front matter: {e}"))
}

pub fn validate_bd0012_use(u: &Harn1GateUse, expected_record_rel: &str) -> Vec<String> {
    let last = u.decision.last();
    [
        (u.consumer == "BD-0012", "consumer != BD-0012"),
        (u.gate == GATE_ID, "gate != GATE-HARN-1"),
        (is_sha256_digest(&u.spec_revision), "spec_revision invalid"),
        (!u.trigger.trim().is_empty(), "trigger empty"),
        (
            u.required_keys.iter().any(|k| k == CHECK_KEY),
            "required_keys missing week1-harness",
        ),
        (u.rule == "all-of", "rule != all-of"),
        (
            u.permitted_dispositions == ["Pass"],
            "permitted_dispositions must be [\"Pass\"]",
        ),
        (u.filer == FILER_BEAD, "filer != BD-0293"),
        (
            last.is_some_and(|d| d.verdict == "Pass"),
            "decision.verdict != Pass",
        ),
        (
            last.is_some_and(|d| d.selected.iter().any(|s| s == expected_record_rel)),
            "decision.selected does not cite exact record path",
        ),
    ]
    .into_iter()
    .filter(|(ok, _)| !ok)
    .map(|(_, msg)| msg.to_string())
    .collect()
}

// ------------------------------------------------------------------ CLI (`frr-harness harn1 ...`)

fn emit_json(out: &str, ok: bool, obj: &impl Serialize) -> (i32, String, String) {
    match crate::write_pretty_json(Path::new(out), obj) {
        Ok(()) => (if ok { 0 } else { 2 }, String::new(), String::new()),
        Err(e) => (3, String::new(), format!("{e}\n")),
    }
}

pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let invalid = |msg: String| (2, String::new(), format!("{msg}\n"));
    let Some((command, rest)) = args.split_first() else {
        return invalid(
            "usage: frr-harness harn1 <verify-report|verify-record|verify-use> --out <json>".into(),
        );
    };
    let sub = command.as_str();
    let mut flags = BTreeMap::new();
    for pair in rest.chunks(2) {
        let key = pair[0].as_str();
        let value = pair.get(1).map_or("", String::as_str);
        let known = matches!(key, "--out" | "--repo" | "--record")
            || (sub == "verify-report" && matches!(key, "--report" | "--criteria"))
            || (sub == "verify-use" && key == "--use");
        if !known
            || value.trim().is_empty()
            || value.starts_with("--")
            || flags.insert(key, value).is_some()
        {
            return invalid(format!("invalid or repeated harn1 argument: {key}"));
        }
    }
    let get = |key: &str| flags.get(key).copied();
    let Some(out) = get("--out") else {
        return invalid("frr-harness harn1: missing --out".into());
    };
    let repo = Path::new(get("--repo").unwrap_or("."));
    let rec = get("--record").unwrap_or(RECORD_REL_PATH);
    let (what, path) = match sub {
        "verify-record" | "verify-report" => ("record", rec),
        "verify-use" => ("use", get("--use").unwrap_or(BD0012_USE_REL_PATH)),
        other => return invalid(format!("unknown subcommand `{other}`")),
    };
    let Ok(text) = fs::read_to_string(repo.join(path)) else {
        return (3, String::new(), format!("cannot read {what} `{path}`\n"));
    };
    match sub {
        "verify-use" => cli_verify_use(&text, rec, out),
        "verify-record" => cli_verify_record(&text, repo, out),
        _ => {
            let mut check = ReportCheck::default();
            if let Err(e) = check.verify(&text, get("--report"), get("--criteria")) {
                check.problems.push(e);
            }
            emit_json(out, check.problems.is_empty(), &check)
        }
    }
}

/// Keep the diagnostics from every completed step if a later input fails.
#[derive(Default, Serialize)]
struct ReportCheck {
    report_provided: bool,
    report_parsed: bool,
    report_lane: Option<String>,
    criteria_match: bool,
    report_sha256: Option<String>,
    digest_matches: bool,
    counts_match: bool,
    record_verdict: String,
    verdict_matches: bool,
    lanes_cited_ok: bool,
    problems: Vec<String>,
}

impl ReportCheck {
    fn verify(
        &mut self,
        text: &str,
        report: Option<&str>,
        criteria: Option<&str>,
    ) -> Result<(), String> {
        let r = parse_gate_record(text)?;
        self.lanes_cited_ok = r.lanes_cited_ok();
        if !self.lanes_cited_ok {
            self.problems
                .push("CI run_id or reference lanes incomplete".into());
        }
        self.record_verdict.clone_from(&r.verdict);
        let path = report.ok_or("no week-one report provided")?;
        let bytes = fs::read(path).map_err(|e| format!("cannot read report: {e}"))?;
        self.report_provided = true;
        self.report_sha256 = Some(format!("sha256:{}", sha256_hex(&bytes)));
        let rep: Week1Report =
            serde_json::from_slice(&bytes).map_err(|e| format!("invalid Week1Report JSON: {e}"))?;
        let inv = criteria
            .map_or_else(CriterionInventory::load_builtin, |p| {
                CriterionInventory::load_from_path(Path::new(p))
            })
            .map_err(|e| format!("invalid criteria inventory: {e}"))?;
        self.report_parsed = true;
        // Retiring a marker changes the expected counts. Bind the same inventory
        // to both the report and the original filing before comparing verdicts.
        let digest = inv.digest_sha256();
        self.criteria_match = rep.integrity.criteria_digest_sha256 == digest
            && r.inputs.contains(&format!("sha256:{digest}"));
        let decision = evaluate_harn1(&rep, &inv);
        self.counts_match = r.counts() == Some(RecordCounts::from_report(&rep));
        let lane = rep.host_lane.lane_id;
        self.digest_matches = r.execution.lanes.contains(&format!("lane-{lane}"))
            && r.lane_report_digest(&lane) == self.report_sha256.as_deref();
        self.verdict_matches = decision.verdict.as_str() == r.verdict;
        if !self.criteria_match {
            self.problems
                .push("criteria digest differs from report or filed inputs".into());
        }
        if !self.digest_matches {
            self.problems.push(format!("digest mismatch for `{lane}`"));
        }
        if !self.counts_match {
            self.problems.push("counts disagree with report".into());
        }
        if !self.verdict_matches {
            self.problems
                .push(format!("verdict mismatch: {:?}", decision.reasons));
        }
        self.report_lane = Some(lane);
        Ok(())
    }
}

fn cli_verify_record(text: &str, repo: &Path, out: &str) -> (i32, String, String) {
    let (gate, check, date_ok, verdict_ok, counts_ok, probs) = match parse_gate_record(text) {
        Err(e) => (String::new(), String::new(), false, false, false, vec![e]),
        Ok(r) => {
            let mut p = validate_gate_record(&r, Some(repo));
            let d_ok = is_dated_by_cutoff(&r.date);
            if !d_ok {
                p.push(format!("date `{}` exceeds `{CUTOFF_DATE}`", r.date));
            }
            let c_ok = r.counts_ok();
            let v_ok = r.verdict == "Pass" || r.verdict == "Fail";
            (r.gate, r.check, d_ok, v_ok, c_ok, p)
        }
    };
    let ok = probs.is_empty() && date_ok;
    emit_json(
        out,
        ok,
        &json!({"gate": gate, "check": check, "date_ok": date_ok, "verdict_ok": verdict_ok,
            "counts_sum_ok": counts_ok, "template_ok": probs.is_empty(), "problems": probs}),
    )
}

fn cli_verify_use(text: &str, rec: &str, out: &str) -> (i32, String, String) {
    let expected = rec.replace('\\', "/");
    let (consumer, gate, req_pass, cites, probs) = match parse_gate_use(text) {
        Err(e) => (String::new(), String::new(), false, false, vec![e]),
        Ok(u) => {
            let p = validate_bd0012_use(&u, &expected);
            let last = u.decision.last();
            let rp =
                u.permitted_dispositions == ["Pass"] && last.is_some_and(|d| d.verdict == "Pass");
            let c = last.is_some_and(|d| d.selected.iter().any(|s| s == &expected));
            (u.consumer, u.gate, rp, c, p)
        }
    };
    let ok = probs.is_empty();
    emit_json(
        out,
        ok,
        &json!({"consumer": consumer, "gate": gate, "required_outcome_pass": req_pass,
            "cites_exact_record": cites, "use_ok": ok, "problems": probs}),
    )
}

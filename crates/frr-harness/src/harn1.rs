//! BD-0293 (`frr-rlt.6`): GATE-HARN-1 decision rule, `GateReceipt` front-matter
//! parser, BD-0012 use validator, and CLI (plan §39.12, §40.2, §43.2).
//!
//! Ledger path-shape and check-key rules live in `xtask::ledger` (tested by
//! `xtask/tests/harn1_ledger.rs`) and are not duplicated here.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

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
    let sum = report.genuine_pass_count + report.expected_red_count + report.defect_count;
    if sum != report.denominator
        || (genuine, expected_red, defects)
            != (
                report.genuine_pass_count,
                report.expected_red_count,
                report.defect_count,
            )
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
        let find = |k: &str| {
            self.measured
                .iter()
                .find(|m| m.name == k)
                .and_then(|m| m.value.parse::<usize>().ok())
        };
        Some(RecordCounts {
            denominator: self.denominator.count,
            genuine_pass: find("GenuinePass")?,
            expected_red: find("ExpectedRed")?,
            defect: find("Defect")?,
        })
    }

    pub fn lanes_cited_ok(&self) -> bool {
        if self
            .execution
            .run_id
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
        {
            return false;
        }
        let single = self
            .scope
            .get("Lane")
            .is_some_and(|l| l.to_ascii_lowercase().contains("single-lane"));
        let digests = [
            self.evidence.x86_64_linux_sha256.as_deref(),
            self.evidence.aarch64_macos_sha256.as_deref(),
        ];
        if single {
            !self.execution.lanes.is_empty()
                && self
                    .execution
                    .lanes
                    .iter()
                    .all(|l| REFERENCE_LANES.contains(&l.as_str()))
                && digests.into_iter().flatten().any(is_sha256_digest)
        } else {
            REFERENCE_LANES
                .iter()
                .all(|req| self.execution.lanes.iter().any(|l| l == req))
                && digests.into_iter().all(|d| d.is_some_and(is_sha256_digest))
        }
    }
}

pub fn is_valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && s.chars()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        && matches!(
            (s[5..7].parse::<u32>(), s[8..10].parse::<u32>()),
            (Ok(1..=12), Ok(1..=31))
        )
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
        (
            r.counts()
                .is_some_and(|c| c.genuine_pass + c.expected_red + c.defect == c.denominator),
            "missing or inconsistent measured counts",
        ),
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

fn flag(args: &[String], key: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == key).map(|w| w[1].clone())
}

fn repo_file(repo: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        repo.join(p)
    }
}

fn emit_json(out: &str, ok: bool, obj: &Json) -> (i32, String, String) {
    match crate::write_pretty_json(Path::new(out), obj) {
        Ok(()) => (if ok { 0 } else { 2 }, String::new(), String::new()),
        Err(e) => (3, String::new(), format!("{e}\n")),
    }
}

pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let Some(sub) = args.first().map(String::as_str) else {
        let msg =
            "usage: frr-harness harn1 <verify-report|verify-record|verify-use> --out <json>\n";
        return (2, String::new(), msg.into());
    };
    let rest = &args[1..];
    // Each input has exactly one source. A dangling or repeated --criteria
    // must never select the current inventory by accident.
    let mut seen = BTreeSet::new();
    for pair in rest.chunks(2) {
        let key = pair[0].as_str();
        let known = matches!(key, "--out" | "--repo" | "--record")
            || (sub == "verify-report" && matches!(key, "--report" | "--criteria"))
            || (sub == "verify-use" && key == "--use");
        if !known
            || !seen.insert(key)
            || pair
                .get(1)
                .is_none_or(|s| s.trim().is_empty() || s.starts_with("--"))
        {
            return (
                2,
                String::new(),
                format!("invalid or repeated harn1 argument: {key}\n"),
            );
        }
    }
    let Some(out) = flag(rest, "--out") else {
        return (
            2,
            String::new(),
            "frr-harness harn1: missing --out\n".into(),
        );
    };
    let repo = PathBuf::from(flag(rest, "--repo").unwrap_or_else(|| ".".into()));
    let rec = flag(rest, "--record").unwrap_or_else(|| RECORD_REL_PATH.into());
    match sub {
        "verify-report" => cli_verify_report(
            &repo,
            &rec,
            flag(rest, "--report"),
            flag(rest, "--criteria"),
            &out,
        ),
        "verify-record" => cli_verify_record(&repo, &rec, &out),
        "verify-use" => {
            let use_p = flag(rest, "--use").unwrap_or_else(|| BD0012_USE_REL_PATH.into());
            cli_verify_use(&repo, &use_p, &rec, &out)
        }
        other => (2, String::new(), format!("unknown subcommand `{other}`\n")),
    }
}

fn cli_verify_report(
    repo: &Path,
    rec: &str,
    report_arg: Option<String>,
    criteria: Option<String>,
    out: &str,
) -> (i32, String, String) {
    let Ok(text) = fs::read_to_string(repo_file(repo, rec)) else {
        return (3, String::new(), format!("cannot read record `{rec}`\n"));
    };
    let (mut probs, mut verdict) = (Vec::new(), String::new());
    let (mut provided, mut parsed, mut d_ok, mut c_ok, mut v_ok, mut l_ok) =
        (false, false, false, false, false, false);
    let (mut sha, mut lane) = (None, None);
    let mut criteria_ok = false;
    match parse_gate_record(&text) {
        Err(e) => probs.push(e),
        Ok(r) => {
            (l_ok, verdict) = (r.lanes_cited_ok(), r.verdict.clone());
            if !l_ok {
                probs.push("CI run_id or reference lanes incomplete".into());
            }
            match report_arg.filter(|s| !s.trim().is_empty()).map(fs::read) {
                None => probs.push("no week-one report provided".into()),
                Some(Err(e)) => probs.push(format!("cannot read report: {e}")),
                Some(Ok(bytes)) => {
                    provided = true;
                    let digest = format!("sha256:{}", sha256_hex(&bytes));
                    sha = Some(digest.clone());
                    // Retired markers change which rows count as expected red.
                    // The cited report must be evaluated with the inventory
                    // named in both its own integrity summary and the filing.
                    let inventory = criteria
                        .as_deref()
                        .map_or_else(CriterionInventory::load_builtin, |p| {
                            CriterionInventory::load_from_path(Path::new(p))
                        });
                    match (serde_json::from_slice::<Week1Report>(&bytes), inventory) {
                        (Err(e), _) => probs.push(format!("invalid Week1Report JSON: {e}")),
                        (_, Err(e)) => probs.push(format!("invalid criteria inventory: {e}")),
                        (Ok(rep), Ok(inv)) => {
                            parsed = true;
                            let lid = rep.host_lane.lane_id.clone();
                            d_ok = r.lane_report_digest(&lid) == Some(digest.as_str());
                            let criteria_digest = inv.digest_sha256();
                            criteria_ok = rep.integrity.criteria_digest_sha256 == criteria_digest
                                && r.inputs.contains(&format!("sha256:{criteria_digest}"));
                            if !criteria_ok {
                                probs.push(
                                    "criteria digest differs from report or filed inputs".into(),
                                );
                            }
                            let dec = evaluate_harn1(&rep, &inv);
                            let rc = RecordCounts {
                                denominator: rep.denominator,
                                genuine_pass: rep.genuine_pass_count,
                                expected_red: rep.expected_red_count,
                                defect: rep.defect_count,
                            };
                            c_ok = r.counts() == Some(rc);
                            v_ok = dec.verdict.as_str() == r.verdict;
                            if !d_ok {
                                probs.push(format!("digest mismatch for `{lid}`"));
                            }
                            if !c_ok {
                                probs.push("counts disagree with report".into());
                            }
                            if !v_ok {
                                probs.push(format!("verdict mismatch: {:?}", dec.reasons));
                            }
                            lane = Some(lid);
                        }
                    }
                }
            }
        }
    }
    let ok = provided && parsed && d_ok && criteria_ok && c_ok && v_ok && l_ok && probs.is_empty();
    let payload = json!({
        "report_provided": provided, "report_parsed": parsed, "report_lane": lane,
        "criteria_match": criteria_ok, "report_sha256": sha, "digest_matches": d_ok, "counts_match": c_ok,
        "record_verdict": verdict, "verdict_matches": v_ok, "lanes_cited_ok": l_ok, "problems": probs
    });
    emit_json(out, ok, &payload)
}

fn cli_verify_record(repo: &Path, rec: &str, out: &str) -> (i32, String, String) {
    let Ok(text) = fs::read_to_string(repo_file(repo, rec)) else {
        return (3, String::new(), format!("cannot read record `{rec}`\n"));
    };
    let (gate, check, date_ok, verdict_ok, counts_ok, probs) = match parse_gate_record(&text) {
        Err(e) => (String::new(), String::new(), false, false, false, vec![e]),
        Ok(r) => {
            let mut p = validate_gate_record(&r, Some(repo));
            let d_ok = is_dated_by_cutoff(&r.date);
            if !d_ok {
                p.push(format!("date `{}` exceeds `{CUTOFF_DATE}`", r.date));
            }
            let c_ok = r
                .counts()
                .is_some_and(|c| c.genuine_pass + c.expected_red + c.defect == c.denominator);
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

fn cli_verify_use(repo: &Path, use_rel: &str, rec: &str, out: &str) -> (i32, String, String) {
    let Ok(text) = fs::read_to_string(repo_file(repo, use_rel)) else {
        return (3, String::new(), format!("cannot read use `{use_rel}`\n"));
    };
    let expected = rec.replace('\\', "/");
    let (consumer, gate, req_pass, cites, probs) = match parse_gate_use(&text) {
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

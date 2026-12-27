//! BD-0320 (`frr-rlt.7`): Milestone exit evaluator over the `docs/delivery/`
//! gate ledger (§40.1 rules 1, 3, 4 and 9; §40.2 types; digest row C-17).
//!
//! Declarer of record (OR4-03 / CV-14) for §40.2 gate-ledger types:
//! [`GateReceipt`], [`GateUseDecision`], [`CheckKind`], [`EvaluationScope`],
//! [`PartnerOperatingScope`], [`ScopeAxis`], [`Denominator`], [`SampleRule`],
//! [`HostAllocation`], the §40.2 field types ([`GateSpecDigest`],
//! [`GateCheckKey`], [`ActorId`], [`Comparator`], [`Measured`], [`Verdict`]),
//! and the C-17 report types ([`ExitEvalReport`], [`ExitVerdict`],
//! [`UseOutcome`], [`ReceiptDefect`], [`ReceiptDefectKind`],
//! [`UnsatisfiedPredicate`], [`MissingItem`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use frr_core::digest::{ContentHash, Digest};
use frr_core::gauge_wire::{CheckReceiptRef, ClaimType, PublicLeg};
use frr_core::key::{
    BuildDigest, CompartmentId, EvidenceArtifactRef, ExecutionReceiptRef, FallbackId, GateId,
    SnapshotDigest,
};
use frr_core::lane::PartnerId;
use frr_core::quantity::Rational;
use frr_core::time::CivilDate;
use serde::{Deserialize, Serialize};
use toml::{Table, Value as Toml};

crate::define_mutant!(
    "mut-exit-notrun-as-met",
    MUT_EXIT_NOTRUN_AS_MET_ENABLED,
    MUT_EXIT_NOTRUN_AS_MET_ACTIVATIONS,
    mut_exit_notrun_as_met_activations
);
crate::define_mutant!(
    "mut-exit-join-ignore-run-root",
    MUT_EXIT_JOIN_IGNORE_RUN_ROOT_ENABLED,
    MUT_EXIT_JOIN_IGNORE_RUN_ROOT_ACTIVATIONS,
    mut_exit_join_ignore_run_root_activations
);
crate::define_mutant!(
    "mut-exit-decision-overwrite",
    MUT_EXIT_DECISION_OVERWRITE_ENABLED,
    MUT_EXIT_DECISION_OVERWRITE_ACTIVATIONS,
    mut_exit_decision_overwrite_activations
);
crate::define_mutant!(
    "mut-exit-scope-ignore",
    MUT_EXIT_SCOPE_IGNORE_ENABLED,
    MUT_EXIT_SCOPE_IGNORE_ACTIVATIONS,
    mut_exit_scope_ignore_activations
);

pub const DEFAULT_LEDGER_DIR: &str = "docs/delivery";
pub const EXIT_REPORT_WRITTEN: i32 = 0;
pub const EXIT_FAULT: i32 = 3;
pub const EXIT_USAGE: i32 = 4;

// ------------------------------------------------------------ §40.2 types

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GateSpecDigest(pub Digest);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GateCheckKey(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActorId(pub String);

crate::impl_str_newtype!(GateCheckKey, ActorId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Comparator {
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measured {
    pub value: Rational,
    pub unit: String,
    pub interval: Option<(Rational, Rational)>,
    pub threshold: Option<Rational>,
    pub comparator: Option<Comparator>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Pass,
    Fail,
    KillFired { fallback: FallbackId },
    FallbackExercised { fallback: FallbackId },
    NotRun { cause: String },
    NotApplicable { trigger_basis: String },
}

impl Verdict {
    pub const fn variant_name(&self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::KillFired { .. } => "KillFired",
            Self::FallbackExercised { .. } => "FallbackExercised",
            Self::NotRun { .. } => "NotRun",
            Self::NotApplicable { .. } => "NotApplicable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CheckKind {
    KnownAnswer,
    Parity,
    Holdout,
    Prospective,
    Reconciliation,
    Performance,
    Integrity,
    DecisionEvidence,
}

impl CheckKind {
    pub const ALL: [Self; 8] = [
        Self::KnownAnswer,
        Self::Parity,
        Self::Holdout,
        Self::Prospective,
        Self::Reconciliation,
        Self::Performance,
        Self::Integrity,
        Self::DecisionEvidence,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KnownAnswer => "KnownAnswer",
            Self::Parity => "Parity",
            Self::Holdout => "Holdout",
            Self::Prospective => "Prospective",
            Self::Reconciliation => "Reconciliation",
            Self::Performance => "Performance",
            Self::Integrity => "Integrity",
            Self::DecisionEvidence => "DecisionEvidence",
        }
    }
    pub fn parse_str(s: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| format!("unknown CheckKind `{s}`"))
    }
    /// Map §40.2 `CheckKind` onto §8.3 `ClaimType` (MF-1 / ID-40; verified against
    /// `fixtures/gauge/claim_type_mapping.toml`).
    pub fn to_claim_type(self, partner: Option<PartnerId>) -> Result<Option<ClaimType>, String> {
        if self == Self::Reconciliation {
            let p = partner.ok_or("Reconciliation CheckKind requires a PartnerId")?;
            return Ok(Some(ClaimType::Reconciliation { partner: p }));
        }
        if partner.is_some() {
            return Err(format!(
                "CheckKind `{}` does not accept a PartnerId",
                self.as_str()
            ));
        }
        Ok(match self {
            Self::KnownAnswer => Some(ClaimType::KnownAnswer),
            Self::Parity => Some(ClaimType::Parity),
            Self::Holdout => Some(ClaimType::ValidatedScoped(PublicLeg::Holdout)),
            Self::Prospective => Some(ClaimType::ValidatedScoped(PublicLeg::Prospective)),
            Self::Performance => Some(ClaimType::Performance),
            Self::Integrity | Self::DecisionEvidence | Self::Reconciliation => None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ScopeAxis {
    Profile,
    Estimand,
    Support,
    Vintage,
    Jurisdiction,
    Role,
    Lane,
}

impl ScopeAxis {
    pub fn parse_str(s: &str) -> Result<Self, String> {
        match s {
            "Profile" => Ok(Self::Profile),
            "Estimand" => Ok(Self::Estimand),
            "Support" => Ok(Self::Support),
            "Vintage" => Ok(Self::Vintage),
            "Jurisdiction" => Ok(Self::Jurisdiction),
            "Role" => Ok(Self::Role),
            "Lane" => Ok(Self::Lane),
            other => Err(format!("unknown ScopeAxis `{other}`")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnerOperatingScope {
    pub partner: PartnerId,
    pub compartment: CompartmentId,
    pub admission: EvidenceArtifactRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EvaluationScope {
    pub selectors: BTreeMap<ScopeAxis, String>,
    pub partner_operating: Option<PartnerOperatingScope>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Denominator {
    pub unit: String,
    pub count: u64,
    pub dependence_unit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SampleRule {
    pub pairs: u64,
    pub s_delta: Measured,
    pub half_width: Measured,
    pub met: bool,
    pub achieved: Measured,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostAllocation {
    pub host: String,
    pub scheduled_cores: u32,
    pub load_milli: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateReceipt {
    pub gate: GateId,
    pub spec: GateSpecDigest,
    pub check: GateCheckKey,
    pub kind: CheckKind,
    pub commit: BuildDigest,
    pub scope: EvaluationScope,
    pub execution: ExecutionReceiptRef,
    pub evidence: EvidenceArtifactRef,
    pub inputs: Vec<SnapshotDigest>,
    pub denominator: Denominator,
    pub measured: Vec<Measured>,
    pub n_rule: Option<SampleRule>,
    pub host: Option<HostAllocation>,
    pub verdict: Verdict,
    pub measured_by: ActorId,
    pub date: CivilDate,
}

/// Immutable decision for one registered gate use, in the same custody as the evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateUseDecision {
    pub use_spec: Digest,
    pub request_subject: Digest,
    pub selected: Vec<CheckReceiptRef>,
    pub linkage: Option<EvidenceArtifactRef>,
    pub verdict: Verdict,
}

// -------------------------------------------------------- Report types (C-17)

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitEvalReport {
    pub milestone: String,
    pub ledger_digest: Digest,
    pub position: u64,
    pub uses: Vec<UseOutcome>,
    pub verdict: ExitVerdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitVerdict {
    Met,
    Unmet,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseOutcome {
    pub use_path: String,
    pub consumer: String,
    pub gate: GateId,
    pub decision: GateUseDecision,
    pub met: bool,
    pub unsatisfied: Option<UnsatisfiedPredicate>,
    pub receipt_defects: Vec<ReceiptDefect>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReceiptDefect {
    pub receipt_path: String,
    pub filer: Option<String>,
    pub defect: ReceiptDefectKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReceiptDefectKind {
    ParseFailed,
    UndeclaredKey,
    WrongFiler,
    UnresolvedEvidenceLink,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsatisfiedPredicate {
    pub missing: Vec<MissingItem>,
    pub would_meet: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissingItem {
    CheckKey(GateCheckKey),
    Relationship(String),
    Disposition(String),
    Scope(ScopeAxis),
}

// -------------------------------------------------- Internal ledger models

#[derive(Debug, Clone, Deserialize)]
struct KeyDecl {
    #[serde(default)]
    filer: String,
    #[serde(default)]
    retired: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct GateKeyTable {
    #[serde(default)]
    keys: BTreeMap<String, KeyDecl>,
    #[serde(default)]
    registered_fallbacks: BTreeSet<String>,
}

struct LoadedReceipt {
    rel: String,
    hash: ContentHash,
    pos: u64,
    receipt: GateReceipt,
    spec_raw: String,
    commit_raw: String,
    exec: BTreeMap<String, String>,
    promo: BTreeMap<String, String>,
    fb: Option<FallbackId>,
    fb_ok: bool,
    supersedes: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UseRule {
    AllOf,
    AnyOf,
}

enum RelSpec {
    Independent,
    Eq(String),
    Link(String),
}

struct StoredDec {
    dec: GateUseDecision,
    #[cfg(not(feature = "mut-exit-decision-overwrite"))]
    unsat: Option<UnsatisfiedPredicate>,
}

struct RegUse {
    rel: String,
    path: PathBuf,
    raw: String,
    consumer: String,
    gate: GateId,
    base_gate: String,
    spec_rev: String,
    scope: EvaluationScope,
    keys: Vec<GateCheckKey>,
    rule: UseRule,
    disps: BTreeSet<String>,
    fb_witness: Option<FallbackId>,
    reg_fbs: BTreeSet<String>,
    optional: bool,
    rel_spec: RelSpec,
    req_build: Option<String>,
    req_deploy: Option<String>,
    req_kind: Option<CheckKind>,
    req_n_rule_met: bool,
    promo: BTreeMap<String, String>,
    spec_digest: Digest,
    existing: Vec<StoredDec>,
}

struct LedgerIndex {
    pos: u64,
    paths: BTreeMap<String, u64>,
    digests: BTreeSet<String>,
    superseded: BTreeSet<String>,
}

struct EvalRes {
    dec: GateUseDecision,
    paths: Vec<String>,
    note: String,
    met: bool,
    unsat: Option<UnsatisfiedPredicate>,
}

type SatMap<'a> = BTreeMap<String, Vec<(&'a LoadedReceipt, Verdict)>>;
type SelRes<'a> = (
    Vec<&'a LoadedReceipt>,
    Verdict,
    Option<EvidenceArtifactRef>,
    String,
);

fn io_err(op: &str, p: &Path, e: impl std::fmt::Display) -> String {
    format!("{op} `{}`: {e}", p.display())
}

/// Evaluate milestone `milestone` over `ledger_dir`, record immutable
/// `GateUseDecision` entries under `<ledger_dir>/uses/...`, and write the
/// canonical `ExitEvalReport` to `report_path` (default
/// `<ledger_dir>/reports/exit-eval-<milestone>.json`).
pub fn evaluate_milestone(
    milestone: &str,
    ledger_dir: &Path,
    report_path: Option<&Path>,
) -> Result<ExitEvalReport, String> {
    evaluate_milestone_at(milestone, ledger_dir, report_path, None)
}

/// Evaluate `milestone` over `ledger_dir` at committed position `max_position`
/// (default: current `_index.jsonl` head). Receipts and supersessions committed
/// after that position are invisible to the evaluation.
pub fn evaluate_milestone_at(
    milestone: &str,
    ledger_dir: &Path,
    report_path: Option<&Path>,
    max_position: Option<u64>,
) -> Result<ExitEvalReport, String> {
    let rep = evaluate_with(milestone, ledger_dir, max_position, eval_use)?;
    let def_out = ledger_dir
        .join("reports")
        .join(format!("exit-eval-{milestone}.json"));
    crate::write_pretty_json(report_path.unwrap_or(&def_out), &rep)?;
    Ok(rep)
}

// The read-only verifier shares selection, ledger cutoff, digest and verdict
// aggregation with the writer. Only the writer passes eval_use here.
fn evaluate_with(
    milestone: &str,
    ledger_dir: &Path,
    max_position: Option<u64>,
    mut outcome: impl FnMut(
        &RegUse,
        &[LoadedReceipt],
        &[ReceiptDefect],
        Option<&GateKeyTable>,
        u64,
    ) -> Result<UseOutcome, String>,
) -> Result<ExitEvalReport, String> {
    if milestone.trim().is_empty() {
        return Err("milestone name must be non-empty".into());
    }
    if !ledger_dir.is_dir() {
        return Err(format!("ledger `{}` does not exist", ledger_dir.display()));
    }
    let idx = read_ledger_index(ledger_dir, max_position)?;
    let eval_pos = max_position.unwrap_or(idx.pos);
    let uses = load_milestone_uses(ledger_dir, milestone)?;
    if uses.is_empty() {
        return Err(format!("no registered uses for milestone `{milestone}`"));
    }
    let ledger_digest = evidence_ledger_digest(ledger_dir, &uses)?;
    let mut keys: BTreeMap<String, Option<GateKeyTable>> = BTreeMap::new();
    let mut gates: BTreeMap<String, (Vec<LoadedReceipt>, Vec<ReceiptDefect>)> = BTreeMap::new();
    let mut outcomes = Vec::with_capacity(uses.len());
    let mut all_met = true;

    for u in &uses {
        let bg = &u.base_gate;
        let kt = keys
            .entry(bg.clone())
            .or_insert_with(|| load_key_table(ledger_dir, bg))
            .as_ref();
        if !gates.contains_key(bg) {
            gates.insert(
                bg.clone(),
                load_gate_receipts(ledger_dir, bg, kt, &idx, eval_pos)?,
            );
        }
        let (recs, defs) = &gates[bg];
        let out = outcome(u, recs, defs, kt, eval_pos)?;
        all_met &= u.optional || out.met;
        outcomes.push(out);
    }

    let verdict = if all_met {
        ExitVerdict::Met
    } else {
        ExitVerdict::Unmet
    };
    Ok(ExitEvalReport {
        milestone: milestone.into(),
        ledger_digest,
        position: eval_pos,
        uses: outcomes,
        verdict,
    })
}

/// BDX-0036. Bind the reply to the exact bytes Cab inspected. No report
/// supplied by the caller can specify a ledger, a use path or a cutoff.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct VerifiedExit {
    pub report_digest: Digest,
    pub optional_uses: BTreeSet<String>,
}

pub fn verify_current(milestone: &str, ledger: &Path) -> Result<VerifiedExit, String> {
    let path = ledger
        .join("reports")
        .join(format!("exit-eval-{milestone}.json"));
    let read = || fs::read(&path).map_err(|e| io_err("read", &path, e));
    let bytes = read()?;
    // Typed decoding rejects duplicate fields. Check the exact wire shape
    // too, including explicit nulls and fields serde would otherwise ignore.
    let report: ExitEvalReport = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let wire: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if report.milestone != milestone
        || report.uses.is_empty()
        || serde_json::to_value(&report).map_err(|e| e.to_string())? != wire
    {
        return Err("wrong milestone, empty roster or invalid exit report shape".into());
    }
    let mut optional_uses = BTreeSet::new();
    // Re-read both the ledger and the decisions. The ledger digest deliberately
    // excludes decisions for the active milestone, so digest equality alone
    // cannot detect a use file being replaced during verification.
    for _ in 0..2 {
        let mut seen = BTreeSet::new();
        let replay = evaluate_with(milestone, ledger, None, |u, recs, defs, kt, pos| {
            if report.position < pos {
                return Err(format!(
                    "historical exit report at {}, current ledger head is {pos}",
                    report.position
                ));
            }
            if report.position != pos {
                return Err("exit report is ahead of the ledger".into());
            }
            let consumer = u
                .path
                .parent()
                .and_then(Path::file_name)
                .and_then(|c| c.to_str());
            if consumer != Some(u.consumer.as_str()) || !seen.insert(u.rel.clone()) {
                return Err(format!("wrong consumer or duplicate use at {}", u.rel));
            }
            if u.optional {
                optional_uses.insert(u.rel.clone());
            }
            let ev = eval_fresh(u, recs, kt, pos, false);
            // Compare the full recorded decision, including selected paths,
            // their digests, the request position and the unmet predicate.
            // An immutable earlier decision can remain valid historically
            // without establishing a result at the current head.
            let stored: Table = crate::front_matter_body(&u.raw)?
                .parse()
                .map_err(|e: toml::de::Error| e.to_string())?;
            let expected: Table = decision_block(u, &ev, pos)
                .parse()
                .map_err(|e: toml::de::Error| e.to_string())?;
            let mut matches = u
                .existing
                .iter()
                .enumerate()
                .filter(|(_, d)| d.dec.use_spec == u.spec_digest);
            let Some((i, decision)) = matches.next() else {
                return Err(format!("missing current decision at {}", u.rel));
            };
            if matches.next().is_some()
                || decision.dec != ev.dec
                || stored["decision"].as_array().and_then(|a| a.get(i))
                    != expected["decision"].as_array().and_then(|a| a.first())
            {
                return Err(format!(
                    "stale, duplicate or contradictory decision at {}",
                    u.rel
                ));
            }
            Ok(UseOutcome {
                use_path: u.rel.clone(),
                consumer: u.consumer.clone(),
                gate: u.gate.clone(),
                decision: ev.dec,
                met: ev.met,
                unsatisfied: ev.unsat,
                receipt_defects: defs.to_vec(),
            })
        })?;
        if report != replay {
            return Err(
                "exit report differs from current ledger digest, use roster, outcomes or verdict"
                    .into(),
            );
        }
    }
    if read()? != bytes {
        return Err("exit report changed during verification".into());
    }
    Ok(VerifiedExit {
        report_digest: Digest::hash(&bytes),
        optional_uses,
    })
}

fn eval_use(
    u: &RegUse,
    recs: &[LoadedReceipt],
    defs: &[ReceiptDefect],
    kt: Option<&GateKeyTable>,
    pos: u64,
) -> Result<UseOutcome, String> {
    let mk = |decision, met, unsatisfied| UseOutcome {
        use_path: u.rel.clone(),
        consumer: u.consumer.clone(),
        gate: u.gate.clone(),
        decision,
        met,
        unsatisfied,
        receipt_defects: defs.to_vec(),
    };
    if let Some(ex) = u.existing.iter().find(|d| d.dec.use_spec == u.spec_digest) {
        #[cfg(not(feature = "mut-exit-decision-overwrite"))]
        {
            let met = ex.unsat.is_none()
                && !ex.dec.selected.is_empty()
                && verdict_met(u, &ex.dec.verdict, kt);
            let unsat = (!met).then(|| {
                ex.unsat
                    .clone()
                    .unwrap_or_else(|| unsat_from_verdict(u, &ex.dec.verdict))
            });
            return Ok(mk(ex.dec.clone(), met, unsat));
        }
        #[cfg(feature = "mut-exit-decision-overwrite")]
        {
            MUT_EXIT_DECISION_OVERWRITE_ACTIVATIONS
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-exit-decision-overwrite (rewriting `{}`)",
                u.rel
            );
            let _ = ex;
            let ev = eval_fresh(u, recs, kt, pos, true);
            write_decision(u, &ev, pos, true)?;
            return Ok(mk(ev.dec, ev.met, ev.unsat));
        }
    }
    let ev = eval_fresh(u, recs, kt, pos, false);
    write_decision(u, &ev, pos, false)?;
    Ok(mk(ev.dec, ev.met, ev.unsat))
}

fn eval_fresh(
    u: &RegUse,
    recs: &[LoadedReceipt],
    kt: Option<&GateKeyTable>,
    pos: u64,
    ow: bool,
) -> EvalRes {
    let g = &u.gate;
    let (mut missing, mut meet) = (Vec::new(), Vec::new());
    #[cfg(not(feature = "mut-exit-scope-ignore"))]
    let mut s_bad = BTreeSet::new();
    let mut p_bad = BTreeSet::new();
    let mut rej: BTreeMap<String, String> = BTreeMap::new();
    let mut elig: BTreeMap<&str, Vec<&LoadedReceipt>> = BTreeMap::new();

    for r in recs {
        if r.receipt.gate != u.gate
            || r.spec_raw != u.spec_rev
            || r.pos > pos
            || !u.keys.contains(&r.receipt.check)
        {
            continue;
        }
        let mut ok = true;
        #[cfg(not(feature = "mut-exit-scope-ignore"))]
        for (ax, w) in &u.scope.selectors {
            if r.receipt.scope.selectors.get(ax) != Some(w) {
                s_bad.insert(*ax);
                ok = false;
            }
        }
        #[cfg(feature = "mut-exit-scope-ignore")]
        if u.scope
            .selectors
            .iter()
            .any(|(ax, w)| r.receipt.scope.selectors.get(ax) != Some(w))
        {
            MUT_EXIT_SCOPE_IGNORE_ACTIVATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-exit-scope-ignore (ignoring scope selector mismatch on `{}`)",
                u.rel
            );
        }
        if !ok {
            continue;
        }
        if let Some(po) = u.scope.partner_operating
            && r.receipt.scope.partner_operating != Some(po)
        {
            let (pt, cp, adm) = (
                po.partner.get(),
                po.compartment.get(),
                po.admission.digest(),
            );
            rej.insert(
                format!("partner_operating mismatch (required partner={pt}, compartment={cp})"),
                format!(
                    "file a `{g}` receipt bound to partner={pt}, compartment={cp}, admission={adm}"
                ),
            );
            continue;
        }
        if let Some(wk) = u.req_kind
            && r.receipt.kind != wk
        {
            let ks = wk.as_str();
            rej.insert(
                format!("check kind mismatch (required `{ks}`)"),
                format!("file a `{g}` receipt with CheckKind `{ks}`"),
            );
            continue;
        }
        if u.req_n_rule_met && !r.receipt.n_rule.as_ref().is_some_and(|n| n.met) {
            rej.insert(
                "n_rule.met is false".into(),
                format!("file a `{g}` receipt meeting its n_rule power rule"),
            );
            continue;
        }
        if let Some(w) = &u.req_build
            && r.commit_raw != *w
        {
            rej.insert(
                format!("producer build mismatch (required `{w}`)"),
                format!("file a receipt for `{g}` from commit `{w}`"),
            );
            continue;
        }
        if let Some(w) = &u.req_deploy
            && r.exec.get("deployment") != Some(w)
        {
            rej.insert(
                format!("deployment mismatch (required `{w}`)"),
                format!("file a receipt for `{g}` from deployment `{w}`"),
            );
            continue;
        }
        for (f, w) in &u.promo {
            if r.promo.get(f) != Some(w) {
                p_bad.insert(f.as_str());
                ok = false;
            }
        }
        if ok {
            elig.entry(r.receipt.check.as_str()).or_default().push(r);
        }
    }
    for v in elig.values_mut() {
        v.sort_by(|a, b| b.pos.cmp(&a.pos).then_with(|| b.rel.cmp(&a.rel)));
    }

    let (mut sat, mut issues, mut non_sat) = (SatMap::new(), Vec::new(), None);
    for k in &u.keys {
        let Some(cands) = elig.get(k.as_str()) else {
            continue;
        };
        let mut ok_v = Vec::new();
        for &r in cands {
            match receipt_ok(u, r, kt) {
                Ok(v) => ok_v.push((r, v)),
                Err(e) => {
                    non_sat.get_or_insert_with(|| r.receipt.verdict.clone());
                    issues.push(e);
                }
            }
        }
        if !ok_v.is_empty() {
            sat.insert(k.as_str().into(), ok_v);
        }
    }

    let pfx = if ow { "overwrite:" } else { "" };
    let request_subject = Digest::hash(format!("{pfx}{}:{g}:{pos}", u.consumer).as_bytes());
    let mk_dec = |selected, linkage, verdict| GateUseDecision {
        use_spec: u.spec_digest,
        request_subject,
        selected,
        linkage,
        verdict,
    };
    let picked = match u.rule {
        UseRule::AnyOf => u.keys.iter().find_map(|k| sat.get(k.as_str())).map(|list| {
            let (r, v) = &list[0];
            let note = format!(
                "any-of satisfied by `{}` ({})",
                r.receipt.check,
                v.variant_name()
            );
            (vec![*r], v.clone(), None, note)
        }),
        UseRule::AllOf => {
            let abs: Vec<_> = u
                .keys
                .iter()
                .filter(|k| !sat.contains_key(k.as_str()))
                .collect();
            if !abs.is_empty() {
                for k in abs {
                    missing.push(MissingItem::CheckKey(k.clone()));
                    meet.push(format!("file an eligible receipt for `{g}` key `{k}`"));
                }
                None
            } else {
                match select_all_of(u, &sat) {
                    Ok(res) => Some(res),
                    Err(e) => {
                        meet.push(format!("file receipts for `{g}` satisfying `{e}`"));
                        missing.push(MissingItem::Relationship(e));
                        None
                    }
                }
            }
        }
    };

    if let Some((chosen, verdict, linkage, note)) = picked {
        let paths = chosen.iter().map(|r| r.rel.clone()).collect();
        let selected = chosen
            .iter()
            .map(|r| CheckReceiptRef::new(r.hash))
            .collect();
        return EvalRes {
            dec: mk_dec(selected, linkage, verdict),
            paths,
            note,
            met: true,
            unsat: None,
        };
    }
    #[cfg(not(feature = "mut-exit-scope-ignore"))]
    for ax in &s_bad {
        missing.push(MissingItem::Scope(*ax));
        if let Some(w) = u.scope.selectors.get(ax) {
            meet.push(format!("file a receipt for `{g}` with {ax:?} = `{w}`"));
        }
    }
    for (d, m) in rej {
        missing.push(MissingItem::Disposition(d));
        meet.push(m);
    }
    for &f in &p_bad {
        if f == "desk_or_role" || f == "company_role" {
            missing.push(MissingItem::Scope(ScopeAxis::Role));
        }
        missing.push(MissingItem::Disposition(format!(
            "promotion_scope mismatch on `{f}`"
        )));
        if let Some(w) = u.promo.get(f) {
            meet.push(format!(
                "file a receipt for `{g}` with PromotionScope.{f} == `{w}`"
            ));
        }
    }
    for iss in &issues {
        missing.push(MissingItem::Disposition(iss.clone()));
        meet.push(format!("file an eligible receipt for `{g}` ({iss})"));
    }
    if missing.is_empty() {
        for k in &u.keys {
            missing.push(MissingItem::CheckKey(k.clone()));
            meet.push(format!("file an eligible receipt for `{g}` key `{k}`"));
        }
    }
    let verdict = non_sat.unwrap_or_else(|| {
        let cause = match u.keys.iter().find(|k| !sat.contains_key(k.as_str())) {
            Some(k) => format!("no eligible receipt for required check `{k}`"),
            None => missing
                .iter()
                .find_map(|m| match m {
                    MissingItem::Relationship(r) => Some(format!("relationship unsatisfied: {r}")),
                    _ => None,
                })
                .unwrap_or_else(|| "no eligible receipt for required checks".into()),
        };
        Verdict::NotRun { cause }
    });
    #[cfg(not(feature = "mut-exit-notrun-as-met"))]
    let met = false;
    #[cfg(feature = "mut-exit-notrun-as-met")]
    let met = if !u.optional && matches!(verdict, Verdict::NotRun { .. }) {
        MUT_EXIT_NOTRUN_AS_MET_ACTIVATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        eprintln!(
            "MUTANT_ACTIVATED: mut-exit-notrun-as-met (treating mandatory NotRun on `{}` as met)",
            u.rel
        );
        true
    } else {
        false
    };
    let unsat = (!met).then_some(UnsatisfiedPredicate {
        missing,
        would_meet: meet,
    });
    EvalRes {
        dec: mk_dec(Vec::new(), None, verdict),
        paths: Vec::new(),
        note: "unmet: required receipts or relationship unsatisfied".into(),
        met,
        unsat,
    }
}

fn first_per_key<'a>(u: &RegUse, sat: &SatMap<'a>) -> (Vec<&'a LoadedReceipt>, Verdict) {
    let mut chosen = Vec::with_capacity(u.keys.len());
    let mut verdict = Verdict::Pass;
    for k in &u.keys {
        let (r, v) = &sat[k.as_str()][0];
        chosen.push(*r);
        if !matches!(v, Verdict::Pass) {
            verdict = v.clone();
        }
    }
    (chosen, verdict)
}

fn select_all_of<'a>(u: &RegUse, sat: &SatMap<'a>) -> Result<SelRes<'a>, String> {
    match &u.rel_spec {
        RelSpec::Independent => {
            let (c, v) = first_per_key(u, sat);
            let n = u.keys.len();
            Ok((c, v, None, format!("all-of over {n} independent arms")))
        }
        RelSpec::Eq(field) => {
            #[cfg(feature = "mut-exit-join-ignore-run-root")]
            if u.keys.len() > 1 {
                MUT_EXIT_JOIN_IGNORE_RUN_ROOT_ACTIVATIONS
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let p = &u.rel;
                eprintln!(
                    "MUTANT_ACTIVATED: mut-exit-join-ignore-run-root (ignoring `{field}` join on `{p}`)"
                );
                let (c, v) = first_per_key(u, sat);
                return Ok((c, v, None, format!("all-of ignoring `{field}` [mutant]")));
            }
            for (r0, v0) in &sat[u.keys[0].as_str()] {
                let Some(val) = r0.exec.get(field).filter(|s| !s.trim().is_empty()) else {
                    continue;
                };
                let (mut out, mut v, mut ok) = (vec![*r0], v0.clone(), true);
                for k in &u.keys[1..] {
                    if let Some((r, rv)) = sat[k.as_str()]
                        .iter()
                        .find(|(c, _)| c.exec.get(field) == Some(val))
                    {
                        out.push(*r);
                        if !matches!(rv, Verdict::Pass) {
                            v = rv.clone();
                        }
                    } else {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    let link = EvidenceArtifactRef::new_checked(Digest::hash(
                        format!("{field}={val}").as_bytes(),
                    ));
                    let msg = format!("all-of joined on verified `{field}` == `{val}`");
                    return Ok((out, v, Some(link), msg));
                }
            }
            Err(format!(
                "manifest equality on `{field}` across required keys"
            ))
        }
        RelSpec::Link(art) => {
            let (mut c, mut v) = (Vec::with_capacity(u.keys.len()), Verdict::Pass);
            for k in &u.keys {
                let (r, rv) = sat[k.as_str()]
                    .iter()
                    .find(|(r, _)| r.exec.get("linkage") == Some(art))
                    .ok_or_else(|| format!("typed linkage `{art}` missing on `{k}`"))?;
                c.push(*r);
                if !matches!(rv, Verdict::Pass) {
                    v = rv.clone();
                }
            }
            let link = EvidenceArtifactRef::new_checked(Digest::hash(art.as_bytes()));
            Ok((
                c,
                v,
                Some(link),
                format!("all-of joined via linkage `{art}`"),
            ))
        }
    }
}

fn fb_preregistered(u: &RegUse, fb: &FallbackId, kt: Option<&GateKeyTable>) -> bool {
    let in_u = u.fb_witness.as_ref() == Some(fb) || u.reg_fbs.contains(fb.as_str());
    let in_g = kt.is_none_or(|t| {
        t.registered_fallbacks.is_empty() || t.registered_fallbacks.contains(fb.as_str())
    });
    in_u && in_g
}

fn receipt_ok(u: &RegUse, r: &LoadedReceipt, kt: Option<&GateKeyTable>) -> Result<Verdict, String> {
    let has = |k: &str| u.disps.contains(k);
    let check_fb = |fb: &FallbackId| -> Result<Verdict, String> {
        if !has("FallbackExercised") {
            return Err("disposition `FallbackExercised` is not permitted".into());
        }
        if !fb_preregistered(u, fb, kt) {
            return Err(format!(
                "fallback `{fb}` is not pre-registered on `{}`",
                u.gate
            ));
        }
        if !r.fb_ok {
            return Err(format!(
                "fallback `{fb}` lacks a resolvable exercise witness"
            ));
        }
        Ok(Verdict::FallbackExercised {
            fallback: fb.clone(),
        })
    };
    match &r.receipt.verdict {
        Verdict::Pass if has("Pass") => Ok(Verdict::Pass),
        Verdict::FallbackExercised { fallback } => check_fb(fallback),
        Verdict::Fail => match &r.fb {
            Some(fb) if has("FallbackExercised") => check_fb(fb),
            _ if has("Fail") => Ok(Verdict::Fail),
            _ => Err(
                "disposition `Fail` without an exercised pre-registered fallback witness".into(),
            ),
        },
        Verdict::NotApplicable { trigger_basis: b }
            if has("NotApplicable") && !b.trim().is_empty() =>
        {
            Ok(Verdict::NotApplicable {
                trigger_basis: b.clone(),
            })
        }
        Verdict::NotRun { cause: c } if has("NotRun") && !c.trim().is_empty() => {
            Ok(Verdict::NotRun { cause: c.clone() })
        }
        Verdict::KillFired { fallback: f } if has("KillFired") => Ok(Verdict::KillFired {
            fallback: f.clone(),
        }),
        v => Err(format!(
            "disposition `{}` is not accepted by this use",
            v.variant_name()
        )),
    }
}

#[cfg(not(feature = "mut-exit-decision-overwrite"))]
fn verdict_met(u: &RegUse, v: &Verdict, kt: Option<&GateKeyTable>) -> bool {
    let has = |k: &str| u.disps.contains(k);
    match v {
        Verdict::Pass => has("Pass"),
        Verdict::FallbackExercised { fallback } => {
            has("FallbackExercised") && fb_preregistered(u, fallback, kt)
        }
        Verdict::NotApplicable { trigger_basis: b } => has("NotApplicable") && !b.trim().is_empty(),
        Verdict::NotRun { cause: c } => has("NotRun") && !c.trim().is_empty(),
        Verdict::Fail => has("Fail"),
        Verdict::KillFired { .. } => has("KillFired"),
    }
}

#[cfg(not(feature = "mut-exit-decision-overwrite"))]
fn unsat_from_verdict(u: &RegUse, v: &Verdict) -> UnsatisfiedPredicate {
    let g = &u.gate;
    match v {
        Verdict::NotRun { .. } => UnsatisfiedPredicate {
            missing: u.keys.iter().cloned().map(MissingItem::CheckKey).collect(),
            would_meet: u
                .keys
                .iter()
                .map(|k| format!("file an eligible receipt for `{g}` key `{k}`"))
                .collect(),
        },
        other => UnsatisfiedPredicate {
            missing: vec![MissingItem::Disposition(other.variant_name().into())],
            would_meet: vec![format!("file eligible receipt(s) for `{g}`")],
        },
    }
}

// ------------------------------------------------------------ Ledger I/O

fn read_ledger_index(ledger_dir: &Path, max_position: Option<u64>) -> Result<LedgerIndex, String> {
    let p = ledger_dir.join("_index.jsonl");
    let (mut paths, mut digests, mut superseded, mut pos) =
        (BTreeMap::new(), BTreeSet::new(), BTreeSet::new(), 0u64);
    if p.is_file() {
        let txt = fs::read_to_string(&p).map_err(|e| io_err("read", &p, e))?;
        for (i, line) in txt
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let row: serde_json::Value = serde_json::from_str(line.trim())
                .map_err(|e| format!("_index.jsonl line {}: {e}", i + 1))?;
            pos += 1;
            let norm = |s: &str| s.strip_prefix("docs/delivery/").unwrap_or(s).to_owned();
            if let Some(s) = row.get("path").and_then(serde_json::Value::as_str) {
                paths.insert(norm(s), pos);
            }
            if max_position.is_none_or(|cap| pos <= cap) {
                if let Some(s) = row.get("sha256").and_then(serde_json::Value::as_str) {
                    digests.insert(s.into());
                }
                if let Some(s) = row
                    .get("supersedes")
                    .and_then(serde_json::Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                {
                    superseded.insert(norm(s));
                }
            }
        }
    }
    Ok(LedgerIndex {
        pos,
        paths,
        digests,
        superseded,
    })
}

fn load_key_table(ledger_dir: &Path, bg: &str) -> Option<GateKeyTable> {
    let f = format!("{bg}.toml");
    let local = ledger_dir.join("gate_keys").join(&f);
    let p = if local.is_file() {
        local
    } else {
        ledger_dir
            .ancestors()
            .map(|a| a.join("registries/gate_keys").join(&f))
            .find(|p| p.is_file())?
    };
    toml::from_str(&fs::read_to_string(p).ok()?).ok()
}

fn resolve_link(ledger_dir: &Path, link: &str, idx: &LedgerIndex) -> bool {
    if link.starts_with("sha256:") || link.starts_with("blake3:") {
        return idx.digests.contains(link);
    }
    ledger_dir.join(link).is_file()
        || link
            .strip_prefix("docs/delivery/")
            .is_some_and(|s| ledger_dir.join(s).is_file())
        || ledger_dir
            .ancestors()
            .find(|a| a.join("Cargo.toml").is_file())
            .is_some_and(|r| r.join(link).is_file())
}

fn rel_slash(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn md_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| io_err("read", dir, e))?
        .map(|entry| {
            entry
                .map(|e| e.path())
                .map_err(|e| io_err("read entry", dir, e))
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    files.sort();
    Ok(files)
}

fn load_gate_receipts(
    ledger_dir: &Path,
    bg: &str,
    kt: Option<&GateKeyTable>,
    idx: &LedgerIndex,
    eval_pos: u64,
) -> Result<(Vec<LoadedReceipt>, Vec<ReceiptDefect>), String> {
    let dir = ledger_dir.join("gates").join(bg);
    let (mut recs, mut defs) = (Vec::new(), Vec::new());
    if !dir.is_dir() {
        return Ok((recs, defs));
    }
    for p in md_files(&dir)? {
        let rel = rel_slash(ledger_dir, &p);
        if idx.superseded.contains(&rel) || idx.paths.get(&rel).is_some_and(|&p| p > eval_pos) {
            continue;
        }
        match load_one_receipt(ledger_dir, &p, &rel, kt, idx) {
            Ok(r) => recs.push(r),
            Err((filer, defect)) => defs.push(ReceiptDefect {
                receipt_path: rel,
                filer,
                defect,
            }),
        }
    }
    let sup: BTreeSet<String> = recs
        .iter()
        .filter(|r| r.pos <= eval_pos)
        .filter_map(|r| r.supersedes.clone())
        .collect();
    recs.retain(|r| !sup.contains(&r.rel));
    defs.retain(|d| !sup.contains(&d.receipt_path));
    defs.sort();
    Ok((recs, defs))
}

fn load_one_receipt(
    ledger_dir: &Path,
    p: &Path,
    rel: &str,
    kt: Option<&GateKeyTable>,
    idx: &LedgerIndex,
) -> Result<LoadedReceipt, (Option<String>, ReceiptDefectKind)> {
    use ReceiptDefectKind as K;
    let raw = fs::read(p).map_err(|_| (None, K::ParseFailed))?;
    let t: Table = std::str::from_utf8(&raw)
        .ok()
        .and_then(|s| crate::front_matter_body(s).ok())
        .and_then(|fm| fm.parse().ok())
        .ok_or((None, K::ParseFailed))?;
    let (check, date) = (
        opt_str(&t, "check").unwrap_or(""),
        opt_str(&t, "date").unwrap_or(""),
    );
    let rf = opt_str(&t, "filer").map(str::to_owned);
    let decl = kt
        .and_then(|k| k.keys.get(check))
        .ok_or_else(|| (rf.clone(), K::UndeclaredKey))?;
    let df = Some(decl.filer.clone());
    if decl
        .retired
        .as_deref()
        .is_some_and(|ret| !date.is_empty() && ret <= date)
    {
        return Err((rf.or(df), K::UndeclaredKey));
    }
    if rf.as_deref() != Some(decl.filer.as_str()) {
        return Err((rf.or(df), K::WrongFiler));
    }
    let links = str_vec(&t, "evidence_links");
    let ev_ok = opt_tbl(&t, "evidence")
        .and_then(|e| opt_str(e, "path"))
        .is_none_or(|l| resolve_link(ledger_dir, l, idx));
    if links.is_empty() || !links.iter().all(|l| resolve_link(ledger_dir, l, idx)) || !ev_ok {
        return Err((df, K::UnresolvedEvidenceLink));
    }
    let pos = idx.paths.get(rel).copied().unwrap_or(0);
    parse_receipt(rel.to_owned(), &raw, &t, pos, ledger_dir, idx).map_err(|_| (df, K::ParseFailed))
}

fn parse_receipt(
    rel: String,
    raw: &[u8],
    t: &Table,
    pos: u64,
    ledger_dir: &Path,
    idx: &LedgerIndex,
) -> Result<LoadedReceipt, String> {
    let gate = GateId::new_checked(req_str(t, "gate")?).map_err(|e| e.to_string())?;
    let is_kill = gate.as_str().starts_with("KILL-");
    let (spec_raw, commit_raw) = (
        req_str(t, "spec")?.to_owned(),
        req_str(t, "commit")?.to_owned(),
    );
    let (exec_t, ev_t) = (req_tbl(t, "execution")?, req_tbl(t, "evidence")?);
    let exec_bytes = toml::to_string(exec_t).unwrap_or_default();
    let ev_dig = opt_str(ev_t, "sha256")
        .or_else(|| opt_str(ev_t, "digest"))
        .map(digest_of)
        .unwrap_or_else(|| Digest::hash(toml::to_string(ev_t).unwrap_or_default().as_bytes()));
    let inputs = req_arr(t, "inputs")?
        .iter()
        .map(|v| {
            Ok(SnapshotDigest::new_checked(digest_of(
                v.as_str().ok_or("input str")?,
            )))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let denominator: Denominator = Toml::Table(req_tbl(t, "denominator")?.clone())
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string())?;
    let measured = req_arr(t, "measured")?
        .iter()
        .map(|v| parse_measured(v.as_table().ok_or("measured row")?, is_kill))
        .collect::<Result<Vec<_>, String>>()?;
    let n_rule = opt_tbl(t, "n_rule").map(parse_sample_rule).transpose()?;
    let host: Option<HostAllocation> = t
        .get("host")
        .cloned()
        .map(|v| v.try_into().map_err(|e: toml::de::Error| e.to_string()))
        .transpose()?;
    let fb = opt_str(t, "fallback_exercised")
        .map(FallbackId::new_checked)
        .transpose()
        .map_err(|e| e.to_string())?;
    let fb_ok =
        opt_str(t, "fallback_witness_ref").is_some_and(|l| resolve_link(ledger_dir, l, idx));

    let receipt = GateReceipt {
        gate,
        spec: GateSpecDigest(digest_of(&spec_raw)),
        check: GateCheckKey(req_str(t, "check")?.into()),
        kind: CheckKind::parse_str(req_str(t, "kind")?)?,
        commit: BuildDigest::new_checked(digest_of(&commit_raw)),
        scope: parse_scope(req_tbl(t, "scope")?)?,
        execution: ExecutionReceiptRef::new_checked(Digest::hash(exec_bytes.as_bytes())),
        evidence: EvidenceArtifactRef::new_checked(ev_dig),
        inputs,
        denominator,
        measured,
        n_rule,
        host,
        verdict: parse_verdict(t.get("verdict").ok_or("missing verdict")?)?,
        measured_by: ActorId(req_str(t, "measured_by")?.into()),
        date: parse_date(req_str(t, "date")?)?,
    };
    Ok(LoadedReceipt {
        rel,
        hash: ContentHash::hash(raw),
        pos,
        receipt,
        spec_raw,
        commit_raw,
        exec: tbl_map(exec_t),
        promo: opt_tbl(t, "promotion_scope")
            .map(tbl_map)
            .unwrap_or_default(),
        fb,
        fb_ok,
        supersedes: opt_str(t, "supersedes")
            .map(|s| s.strip_prefix("docs/delivery/").unwrap_or(s).into()),
    })
}

fn load_milestone_uses(ledger_dir: &Path, ms: &str) -> Result<Vec<RegUse>, String> {
    let root = ledger_dir.join("uses");
    let mut files = Vec::new();
    for c in [ms, &format!("{ms}-exit")] {
        let d = root.join(c);
        if d.is_dir() {
            files.extend(md_files(&d)?);
        }
    }
    files.sort();
    files.dedup();
    files.iter().map(|p| parse_use(ledger_dir, p)).collect()
}

fn parse_use(ledger_dir: &Path, path: &Path) -> Result<RegUse, String> {
    let rel = rel_slash(ledger_dir, path);
    let raw = fs::read_to_string(path).map_err(|e| format!("read `{rel}`: {e}"))?;
    let fm = crate::front_matter_body(&raw).map_err(|e| format!("use `{rel}`: {e}"))?;
    let mut t: Table = fm.parse().map_err(|e| format!("use `{rel}` TOML: {e}"))?;
    let gate_s = req_str(&t, "gate")?;
    let gate = GateId::new_checked(gate_s).map_err(|e| format!("use `{rel}`: {e}"))?;
    let base_gate = gate_s.split(" v").next().unwrap_or(gate_s).into();
    let keys: Vec<_> = str_vec(&t, "required_keys")
        .into_iter()
        .map(GateCheckKey)
        .collect();
    if keys.is_empty() {
        return Err(format!("use `{rel}`: required_keys must be non-empty"));
    }
    let rule = match req_str(&t, "rule")? {
        "all-of" => UseRule::AllOf,
        "any-of" => UseRule::AnyOf,
        other => return Err(format!("use `{rel}`: invalid rule `{other}`")),
    };
    let scope = match opt_tbl(&t, "scope_selector") {
        Some(st) => parse_scope(st)?,
        None => EvaluationScope::default(),
    };
    let req_kind = opt_str(&t, "required_kind")
        .map(CheckKind::parse_str)
        .transpose()
        .map_err(|e| format!("use `{rel}` required_kind: {e}"))?;
    let req_n_rule_met = t
        .get("require_n_rule_met")
        .and_then(Toml::as_bool)
        .unwrap_or(false);
    let fb_witness = opt_str(&t, "fallback_witness")
        .map(FallbackId::new_checked)
        .transpose()
        .map_err(|e| format!("use `{rel}` fallback_witness: {e}"))?;
    let existing = match t.remove("decision") {
        None => Vec::new(),
        Some(v) => v
            .as_array()
            .ok_or_else(|| format!("use `{rel}`: decision must be array"))?
            .iter()
            .map(|row| parse_stored_dec(row.as_table().ok_or("decision must be table")?))
            .collect::<Result<Vec<_>, String>>()
            .map_err(|e| format!("use `{rel}` decision: {e}"))?,
    };
    let spec_digest = Digest::hash(toml::to_string(&t).unwrap_or_default().as_bytes());
    Ok(RegUse {
        rel,
        path: path.to_path_buf(),
        raw,
        consumer: req_str(&t, "consumer")?.into(),
        gate,
        base_gate,
        spec_rev: req_str(&t, "spec_revision")?.into(),
        scope,
        keys,
        rule,
        disps: str_vec(&t, "permitted_dispositions").into_iter().collect(),
        fb_witness,
        reg_fbs: str_vec(&t, "registered_fallbacks").into_iter().collect(),
        optional: t.get("optional").and_then(Toml::as_bool).unwrap_or(false),
        rel_spec: parse_rel(t.get("relationship"))?,
        req_build: opt_str(&t, "required_build").map(str::to_owned),
        req_deploy: opt_str(&t, "required_deployment").map(str::to_owned),
        req_kind,
        req_n_rule_met,
        promo: opt_tbl(&t, "promotion_scope")
            .map(tbl_map)
            .unwrap_or_default(),
        spec_digest,
        existing,
    })
}

fn parse_rel(val: Option<&Toml>) -> Result<RelSpec, String> {
    match val {
        None => Ok(RelSpec::Independent),
        Some(Toml::String(s)) => match s.as_str() {
            "independent" | "independent-arms" => Ok(RelSpec::Independent),
            "same-run" => Ok(RelSpec::Eq("run_root".into())),
            other => Err(format!("unknown relationship `{other}`")),
        },
        Some(Toml::Table(t)) => match opt_str(t, "kind") {
            Some("independent" | "independent-arms") => Ok(RelSpec::Independent),
            Some("equality") => Ok(RelSpec::Eq(req_str(t, "field")?.into())),
            Some("linkage") => Ok(RelSpec::Link(req_str(t, "artifact")?.into())),
            other => Err(format!("invalid relationship kind `{other:?}`")),
        },
        Some(_) => Err("relationship must be a string or table".into()),
    }
}

fn parse_stored_dec(row: &Table) -> Result<StoredDec, String> {
    let rs = opt_str(row, "request_subject_digest")
        .or_else(|| opt_str(row, "request_subject"))
        .ok_or("decision missing request_subject")?;
    let sk = if row.contains_key("selected_digests") {
        "selected_digests"
    } else {
        "selected"
    };
    let selected = str_vec(row, sk)
        .into_iter()
        .map(|s| CheckReceiptRef::new(digest_of(&s)))
        .collect();
    let linkage =
        opt_str(row, "linkage_digest").map(|s| EvidenceArtifactRef::new_checked(digest_of(s)));
    let dec = GateUseDecision {
        use_spec: digest_of(req_str(row, "use_spec")?),
        request_subject: digest_of(rs),
        selected,
        linkage,
        verdict: parse_verdict(row.get("verdict").ok_or("decision missing verdict")?)?,
    };
    Ok(StoredDec {
        dec,
        #[cfg(not(feature = "mut-exit-decision-overwrite"))]
        unsat: opt_str(row, "unsatisfied_json").and_then(|s| serde_json::from_str(s).ok()),
    })
}

fn write_decision(u: &RegUse, ev: &EvalRes, pos: u64, replace: bool) -> Result<(), String> {
    let (fm, rest) = crate::split_front_matter(&u.raw)?;
    let base = if replace {
        let mut skip = false;
        fm.lines()
            .filter(|line| {
                let t = line.trim();
                if t == "[[decision]]" {
                    skip = true;
                } else if skip && t.starts_with('[') && !t.starts_with("[[decision") {
                    skip = false;
                }
                !skip
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        fm.to_owned()
    };
    let block = decision_block(u, ev, pos);
    fs::write(&u.path, format!("+++\n{}\n{block}{rest}", base.trim_end()))
        .map_err(|e| io_err("write", &u.path, e))
}

fn decision_block(u: &RegUse, ev: &EvalRes, pos: u64) -> String {
    let sel: Vec<_> = ev.paths.iter().map(|p| tq(p)).collect();
    let digs: Vec<_> = ev
        .dec
        .selected
        .iter()
        .map(|r| tq(&r.receipt().to_string()))
        .collect();
    let l_dig = ev
        .dec
        .linkage
        .map(|l| format!("linkage_digest = {}\n", tq(&l.digest().to_string())))
        .unwrap_or_default();
    let u_line = ev
        .unsat
        .as_ref()
        .and_then(|p| serde_json::to_string(p).ok())
        .map(|j| format!("unsatisfied_json = {}\n", tq(&j)))
        .unwrap_or_default();
    let lbl = format!(
        "{} evaluation of {} at ledger position {pos}",
        u.consumer, u.gate
    );
    format!(
        "\n[[decision]]\nuse_spec = {}\nrequest_subject = {}\nrequest_subject_digest = {}\nselected = [{}]\nselected_digests = [{}]\nlinkage = {}\n{l_dig}{u_line}verdict = {}\n",
        tq(&format!("blake3:{}", ev.dec.use_spec)),
        tq(&lbl),
        tq(&format!("blake3:{}", ev.dec.request_subject)),
        sel.join(", "),
        digs.join(", "),
        tq(&ev.note),
        fmt_verdict(&ev.dec.verdict),
    )
}

fn evidence_ledger_digest(ledger_dir: &Path, uses: &[RegUse]) -> Result<Digest, String> {
    let mut entries = BTreeMap::new();
    let idx = ledger_dir.join("_index.jsonl");
    if idx.is_file() {
        entries.insert(
            "_index.jsonl".into(),
            fs::read(&idx).map_err(|e| io_err("read", &idx, e))?,
        );
    }
    for sub in ["gate_keys", "gates", "receipts", "uses"] {
        let dir = ledger_dir.join(sub);
        if dir.is_dir() {
            collect_files(ledger_dir, &dir, &mut entries)?;
        }
    }
    for u in uses {
        entries.insert(u.rel.clone(), u.spec_digest.to_bytes().to_vec());
    }
    let mut h = blake3::Hasher::new();
    for (rel, bytes) in entries {
        h.update(rel.as_bytes());
        h.update(&[0]);
        h.update(&(bytes.len() as u64).to_be_bytes());
        h.update(&bytes);
    }
    Ok(Digest::from_bytes(*h.finalize().as_bytes()))
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    for e in fs::read_dir(dir).map_err(|e| io_err("read", dir, e))? {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.file_name().is_some_and(|s| s == ".DS_Store") {
            continue;
        }
        if p.is_dir() {
            collect_files(root, &p, out)?;
        } else {
            let rel = rel_slash(root, &p);
            let bytes = fs::read(&p).map_err(|e| format!("read `{rel}`: {e}"))?;
            out.insert(rel, bytes);
        }
    }
    Ok(())
}

// ------------------------------------------------------------ Small parsers

fn opt_str<'a>(t: &'a Table, k: &str) -> Option<&'a str> {
    t.get(k)
        .and_then(Toml::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn opt_tbl<'a>(t: &'a Table, k: &str) -> Option<&'a Table> {
    t.get(k).and_then(Toml::as_table)
}

fn req_str<'a>(t: &'a Table, k: &str) -> Result<&'a str, String> {
    opt_str(t, k).ok_or_else(|| format!("missing string `{k}`"))
}

fn req_tbl<'a>(t: &'a Table, k: &str) -> Result<&'a Table, String> {
    opt_tbl(t, k).ok_or_else(|| format!("missing table `{k}`"))
}

fn req_arr<'a>(t: &'a Table, k: &str) -> Result<&'a [Toml], String> {
    t.get(k)
        .and_then(Toml::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing array `{k}`"))
}

fn str_vec(t: &Table, k: &str) -> Vec<String> {
    let it = t.get(k).and_then(Toml::as_array).into_iter().flatten();
    it.filter_map(Toml::as_str).map(str::to_owned).collect()
}

fn tbl_map(t: &Table) -> BTreeMap<String, String> {
    let f = |v: &Toml| v.as_str().map_or_else(|| v.to_string(), str::to_owned);
    t.iter().map(|(k, v)| (k.clone(), f(v))).collect()
}

fn digest_of(raw: &str) -> Digest {
    let h = raw
        .strip_prefix("blake3:")
        .or_else(|| raw.strip_prefix("sha256:"))
        .unwrap_or(raw);
    h.parse::<Digest>()
        .unwrap_or_else(|_| Digest::hash(raw.as_bytes()))
}

fn parse_scope(t: &Table) -> Result<EvaluationScope, String> {
    let mut selectors = BTreeMap::new();
    for (k, v) in t.iter().filter(|(k, _)| k.as_str() != "partner_operating") {
        let sv = v.as_str().ok_or_else(|| format!("scope.{k} must be str"))?;
        selectors.insert(ScopeAxis::parse_str(k)?, sv.into());
    }
    let partner_operating = t
        .get("partner_operating")
        .map(|v| {
            let pt = v.as_table().ok_or("partner_operating must be table")?;
            let u = |k: &str| -> Result<u32, String> {
                let n = pt.get(k).and_then(Toml::as_integer).ok_or(k)?;
                u32::try_from(n).map_err(|_| format!("{k} out of range"))
            };
            let adm = EvidenceArtifactRef::new_checked(digest_of(req_str(pt, "admission")?));
            Ok::<_, String>(PartnerOperatingScope {
                partner: PartnerId::new(u("partner")?),
                compartment: CompartmentId::new_checked(u("compartment")?),
                admission: adm,
            })
        })
        .transpose()?;
    Ok(EvaluationScope {
        selectors,
        partner_operating,
    })
}

fn parse_measured(m: &Table, is_kill: bool) -> Result<Measured, String> {
    let unit = opt_str(m, "unit")
        .or_else(|| opt_str(m, "name"))
        .unwrap_or("")
        .into();
    let interval = opt_str(m, "interval")
        .map(|raw| {
            let tr = raw.trim().trim_matches(['[', ']', '(', ')']);
            let (lo, hi) = tr.split_once(',').ok_or("invalid interval")?;
            Ok::<_, String>((parse_rat(lo)?, parse_rat(hi)?))
        })
        .transpose()?;
    let threshold = opt_str(m, "threshold").map(parse_rat).transpose()?;
    let comparator = opt_str(m, "comparator")
        .map(|c| match c.trim() {
            "<" | "Lt" => Ok(Comparator::Lt),
            "<=" | "Le" => Ok(Comparator::Le),
            "==" | "=" | "Eq" => Ok(Comparator::Eq),
            ">=" | "Ge" => Ok(Comparator::Ge),
            ">" | "Gt" => Ok(Comparator::Gt),
            other => Err(format!("invalid comparator `{other}`")),
        })
        .transpose()?;
    let raw_v = req_str(m, "value")?;
    let value = match parse_rat(raw_v) {
        Ok(r) => r,
        Err(_) if is_kill && raw_v.trim().eq_ignore_ascii_case("not met") => Rational::ZERO,
        Err(_)
            if is_kill && matches!(raw_v.trim().to_ascii_lowercase().as_str(), "met" | "fired") =>
        {
            Rational::ONE
        }
        Err(e) => return Err(e),
    };
    Ok(Measured {
        value,
        unit,
        interval,
        threshold,
        comparator,
    })
}

fn parse_rat(raw: &str) -> Result<Rational, String> {
    let s = raw.trim().trim_start_matches(['<', '>', '=', ' ']);
    let bad = || format!("bad rational `{raw}`");
    if let Some((n, d)) = s.split_once('/') {
        let (num, den) = (
            n.trim().parse().map_err(|_| bad())?,
            d.trim().parse().map_err(|_| bad())?,
        );
        return Rational::new(num, den).map_err(|e| e.to_string());
    }
    if let Some((w, f)) = s.split_once('.') {
        let neg = w.starts_with('-');
        let joined = format!("{}{f}", w.trim_start_matches(['-', '+']));
        let mag: i128 = joined.parse().map_err(|_| bad())?;
        let exp = u32::try_from(f.len()).map_err(|_| "decimal too long")?;
        let den = 10_u128.checked_pow(exp).ok_or("overflow")?;
        return Rational::new(if neg { -mag } else { mag }, den).map_err(|e| e.to_string());
    }
    let n: i128 = s.parse().map_err(|_| bad())?;
    Rational::new(n, 1).map_err(|e| e.to_string())
}

fn parse_sample_rule(t: &Table) -> Result<SampleRule, String> {
    let mk = |k: &str| -> Result<Measured, String> {
        Ok(Measured {
            value: parse_rat(req_str(t, k)?)?,
            unit: k.into(),
            interval: None,
            threshold: None,
            comparator: None,
        })
    };
    let pairs = u64::try_from(t.get("pairs").and_then(Toml::as_integer).ok_or("pairs")?)
        .map_err(|_| "pairs out of range")?;
    Ok(SampleRule {
        pairs,
        s_delta: mk("s_delta")?,
        half_width: mk("half_width")?,
        met: t.get("met").and_then(Toml::as_bool).ok_or("met")?,
        achieved: mk("achieved")?,
    })
}

fn parse_verdict(v: &Toml) -> Result<Verdict, String> {
    match v {
        Toml::String(s) if s == "Pass" => Ok(Verdict::Pass),
        Toml::String(s) if s == "Fail" => Ok(Verdict::Fail),
        Toml::Table(t) if t.len() == 1 => {
            let (k, inner) = t.iter().next().expect("len 1");
            let it = inner.as_table().ok_or("verdict payload must be table")?;
            let fb =
                || FallbackId::new_checked(req_str(it, "fallback")?).map_err(|e| e.to_string());
            match k.as_str() {
                "KillFired" => Ok(Verdict::KillFired { fallback: fb()? }),
                "FallbackExercised" => Ok(Verdict::FallbackExercised { fallback: fb()? }),
                "NotRun" => Ok(Verdict::NotRun {
                    cause: req_str(it, "cause")?.into(),
                }),
                "NotApplicable" => Ok(Verdict::NotApplicable {
                    trigger_basis: req_str(it, "trigger_basis")?.into(),
                }),
                other => Err(format!("unknown verdict `{other}`")),
            }
        }
        _ => Err("malformed verdict".into()),
    }
}

fn fmt_verdict(v: &Verdict) -> String {
    let kv = |tag, k, val: &str| format!("{{ {tag} = {{ {k} = {} }} }}", tq(val));
    match v {
        Verdict::Pass => "\"Pass\"".into(),
        Verdict::Fail => "\"Fail\"".into(),
        Verdict::KillFired { fallback: f } => kv("KillFired", "fallback", f.as_str()),
        Verdict::FallbackExercised { fallback: f } => {
            kv("FallbackExercised", "fallback", f.as_str())
        }
        Verdict::NotRun { cause: c } => kv("NotRun", "cause", c),
        Verdict::NotApplicable { trigger_basis: b } => kv("NotApplicable", "trigger_basis", b),
    }
}

fn tq(s: &str) -> String {
    Toml::String(s.to_owned()).to_string()
}

pub(crate) fn parse_date(s: &str) -> Result<CivilDate, String> {
    let mut it = s.split('-');
    let (Some(y), Some(m), Some(d), None) = (it.next(), it.next(), it.next(), it.next()) else {
        return Err(format!("invalid date `{s}`"));
    };
    let y = y.parse().map_err(|_| "bad year")?;
    let m = m.parse().map_err(|_| "bad month")?;
    let d = d.parse().map_err(|_| "bad day")?;
    CivilDate::new(y, m, d).map_err(|e| e.to_string())
}

// ------------------------------------------------------------ CLI entry

pub const EXIT_EVAL_CLI_HELP: &str = "\
frr-harness exit-eval — Milestone exit evaluator (BD-0320, §40.1–§40.2)
USAGE: frr-harness exit-eval <milestone> [--ledger <dir>] [--report <path> | --verify]
--verify checks the default report against current evidence without writing.
EXIT CODES (CV-8): 0 report written or verified | 3 fault | 4 usage
";

pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let err = |code, msg: String| (code, String::new(), msg);
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        let c = if args.is_empty() {
            EXIT_USAGE
        } else {
            EXIT_REPORT_WRITTEN
        };
        return (c, EXIT_EVAL_CLI_HELP.into(), String::new());
    }
    let ms = args[0].as_str();
    let mut verify = false;
    let (mut ledger, mut report, mut i) = (PathBuf::from(DEFAULT_LEDGER_DIR), None, 1);
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--verify" && !verify {
            verify = true;
            i += 1;
            continue;
        }
        if !matches!(flag, "--ledger" | "--report") {
            return err(
                EXIT_USAGE,
                format!("exit-eval: unknown argument `{flag}`\n"),
            );
        }
        let Some(v) = args.get(i + 1) else {
            return err(EXIT_USAGE, format!("exit-eval: {flag} needs a value\n"));
        };
        if flag == "--ledger" {
            ledger = PathBuf::from(v);
        } else {
            report = Some(PathBuf::from(v));
        }
        i += 2;
    }
    if verify {
        if report.is_some() {
            return err(
                EXIT_USAGE,
                "exit-eval: --verify and --report are mutually exclusive\n".into(),
            );
        }
        return match verify_current(ms, &ledger)
            .and_then(|v| serde_json::to_string(&v).map_err(|e| e.to_string()))
        {
            Ok(json) => (0, format!("{json}\n"), String::new()),
            Err(e) => err(EXIT_FAULT, format!("exit-eval verification failed: {e}\n")),
        };
    }
    match evaluate_milestone(ms, &ledger, report.as_deref()) {
        Ok(rep) => {
            let json = serde_json::to_string_pretty(&rep).unwrap_or_default();
            let note = format!(
                "[frr-harness] exit-eval `{ms}`: {:?} (uses={}, position={})\n",
                rep.verdict,
                rep.uses.len(),
                rep.position
            );
            (EXIT_REPORT_WRITTEN, format!("{json}\n"), note)
        }
        Err(e) => err(EXIT_FAULT, format!("[frr-harness] exit-eval fault: {e}\n")),
    }
}

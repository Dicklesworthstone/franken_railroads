//! The claim-type and wording lint (BD-0021.2; GATE-EPI-7 rules, §7.5, §8.3, §39.2; MF-1, ID-40).
//!
//! No Claim with public support carries `ClaimType::Reconciliation` or "reconcile"/"reconciled"
//! wording in a receipt, renderer template or generated doc; ID-40 bookkeeping uses pass an
//! allowlist that names their exact location and required check kind. A renderer's claim type comes
//! from the verified resolution, never from a display copy. Guarantee wording follows the
//! shared `promote::permitted_wording` rules. Findings are CI findings, not Cab refusals: they carry no RC code,
//! and each names its relabel target.
//!
//! Pure (frr-core and serde only): the CI driver reads files and the allowlist TOML and passes
//! their contents here. Names and shapes are HYPOTHESIS.

use frr_core::digest::ContentHash;
use frr_core::gauge_wire::{ClaimType, PublicLeg};
use frr_core::lane::PartnerId;
use serde::{Deserialize, Serialize};

use crate::scope::GuaranteeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LintRule {
    /// Rule 1: a public-support Claim resolves to `Reconciliation`.
    ClaimType,
    /// Rule 2: reconcile-stem wording outside the allowlist.
    Wording,
    /// Rule 3: a displayed claim type or scope differs from the verified resolution.
    ReceiptResolution,
    /// Rule 5: guarantee wording outside its kind's table.
    GuaranteeWording,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LintFinding {
    pub rule: LintRule,
    /// `path#anchor`, or a Claim reference.
    pub location: String,
    pub resolved: Option<ClaimType>,
    /// What the label must become (parity, validated (scoped), scored, or the permitted wording).
    pub relabel: String,
    pub detail: String,
}

/// The verified partner binding a `Reconciliation` resolves through: the execution manifest binds the
/// scoped admission record (partner, compartment, admission with agreement revision).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerBinding {
    pub partner: PartnerId,
    pub agreement_revision: u32,
}

/// What a check resolved to, from the receipt (never from a display copy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedView {
    /// `None`: an engineering `Integrity` check or decision evidence (no claim type).
    pub kind: Option<ClaimType>,
    /// The binding the verified execution manifest carries, if any.
    pub binding: Option<PartnerBinding>,
    /// The reporting population the receipt was issued for.
    pub population: ContentHash,
}

/// The Claim side a check is attached to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimLintView {
    pub location: String,
    /// The admitted partner scope (`EvaluationScope.partner_operating`): partner and agreement revision.
    /// `None`: the Claim has public support.
    pub partner_scope: Option<PartnerBinding>,
    /// The claim type the renderer displays.
    pub display_kind: Option<ClaimType>,
    pub population: ContentHash,
}

/// `Reconciliation { partner }` resolves only when the verified binding matches the Claim's admitted
/// partner scope exactly (partner and agreement revision).
pub fn reconciliation_resolves(view: &ClaimLintView, resolved: &ResolvedView) -> bool {
    match (resolved.kind, &resolved.binding, &view.partner_scope) {
        (Some(ClaimType::Reconciliation { partner }), Some(b), Some(scope)) => {
            b.partner == partner && b == scope && view.population == resolved.population
        }
        _ => false,
    }
}

/// The public relabel target for a resolved kind.
pub fn relabel_for(kind: Option<ClaimType>) -> &'static str {
    match kind {
        Some(ClaimType::ValidatedScoped(PublicLeg::Holdout)) => "validated (scoped)",
        Some(ClaimType::ValidatedScoped(PublicLeg::Prospective)) => "scored",
        Some(ClaimType::KnownAnswer) => "known-answer",
        Some(ClaimType::Performance) => "performance",
        _ => "parity",
    }
}

/// Rules 1 and 3 over one Claim and its resolved check.
pub fn lint_claim(view: &ClaimLintView, resolved: &ResolvedView) -> Vec<LintFinding> {
    let mut out = Vec::new();
    let finding = |rule, relabel: &str, detail: &str| LintFinding {
        rule,
        location: view.location.clone(),
        resolved: resolved.kind,
        relabel: relabel.to_owned(),
        detail: detail.to_owned(),
    };
    if matches!(resolved.kind, Some(ClaimType::Reconciliation { .. }))
        && !reconciliation_resolves(view, resolved)
    {
        out.push(finding(
            LintRule::ClaimType,
            "parity",
            "Reconciliation needs a verified partner binding matching the admitted scope and population",
        ));
    }
    let shown = if cfg!(feature = "mut-lint-trust-display-kind") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-lint-trust-display-kind (display copy trusted over the resolution)"
        );
        view.display_kind
    } else {
        resolved.kind
    };
    if view.display_kind != shown {
        out.push(finding(
            LintRule::ReceiptResolution,
            relabel_for(resolved.kind),
            "the displayed claim type differs from the verified resolution",
        ));
    }
    if view.population != resolved.population {
        out.push(finding(
            LintRule::ReceiptResolution,
            "re-scope to the receipt's reporting population",
            "the receipt was issued for a different reporting population",
        ));
    }
    out.sort();
    out
}

// ---------- wording ----------

/// The required check kind of an allowlist row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AllowedKind {
    /// ID-40 case (b) bookkeeping: an engineering Integrity check (no claim type).
    Integrity,
    /// ID-40 case (a): a partner `Reconciliation` with a verified binding.
    Reconciliation,
}

/// One ID-40 use (`registries/claim_lint_allowlist.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowRow {
    /// `a_partner` or `b_bookkeeping`.
    pub case: String,
    pub context: String,
    /// The exact `path#anchor`; no prefix or glob match.
    pub location: String,
    pub check_kind: AllowedKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowlist {
    #[serde(default)]
    pub row: Vec<AllowRow>,
}

impl Allowlist {
    fn covers(&self, location: &str) -> Option<&AllowRow> {
        self.row.iter().find(|r| {
            if cfg!(feature = "mut-lint-allowlist-prefix") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-lint-allowlist-prefix (allowlist matched by prefix)"
                );
                let base = r.location.split('#').next().unwrap_or("");
                location.starts_with(base.trim_end_matches(".md"))
            } else {
                r.location == location
            }
        })
    }
}

/// The text a wording check runs over and what it is attached to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextContext {
    /// `path#anchor`.
    pub location: String,
    /// The text is a receipt, renderer template or generated doc attached to a Claim.
    pub attached_to_claim: bool,
    /// The attached Claim has public support (no verified partner binding).
    pub public_support: bool,
    pub resolved: Option<ClaimType>,
    /// A partner reconciliation that resolved through its verified binding.
    pub verified_partner: bool,
}

/// Every whole word that is an inflection of "reconcile" ("reconciled", "Reconciles",
/// "reconciling", "reconciliation", ...), case-insensitive; "irreconcilable" is another word.
pub fn reconcile_stems(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .filter(|w| {
            let word = w.to_lowercase();
            if cfg!(feature = "mut-lint-reconciled-allow") && word == "reconciled" {
                eprintln!("MUTANT_ACTIVATED: mut-lint-reconciled-allow (drop reconciled)");
                return false;
            }
            word.starts_with("reconcil")
        })
        .map(str::to_owned)
        .collect()
}

/// Rule 2: reconcile-stem wording attached to a public-support Claim fails unless an allowlist row
/// covers that exact location and the resolved kind matches the row.
pub fn lint_text(ctx: &TextContext, text: &str, allow: &Allowlist) -> Vec<LintFinding> {
    let words = reconcile_stems(text);
    if words.is_empty() || !ctx.attached_to_claim {
        return Vec::new();
    }
    let partner = !ctx.public_support
        && ctx.verified_partner
        && matches!(ctx.resolved, Some(ClaimType::Reconciliation { .. }));
    let permitted = match allow.covers(&ctx.location) {
        Some(row) => match (row.case.as_str(), row.check_kind) {
            ("b_bookkeeping", AllowedKind::Integrity) => ctx.resolved.is_none(),
            ("a_partner", AllowedKind::Reconciliation) => partner,
            _ => false,
        },
        None => partner,
    };
    if permitted {
        return Vec::new();
    }
    vec![LintFinding {
        rule: LintRule::Wording,
        location: ctx.location.clone(),
        resolved: ctx.resolved,
        relabel: relabel_for(ctx.resolved).to_owned(),
        detail: format!(
            "reconcile wording ({}) on a public-support Claim",
            words.join(", ")
        ),
    }]
}

// ---------- guarantee wording (rule 5) ----------

/// Shared §39.2 vocabulary used by `promote::permitted_wording`.
pub const GUARANTEE_WORDING: [(GuaranteeKind, &[&str]); 6] = [
    (GuaranteeKind::ExactIdentity, &[" is "]),
    (GuaranteeKind::DeterministicEnclosure, &["lies within"]),
    (
        GuaranteeKind::StatisticalCoverage,
        &["confidence", "at level"],
    ),
    (
        GuaranteeKind::EmpiricalValidation,
        &["scored", "validated (scoped)"],
    ),
    (
        GuaranteeKind::ModelConditional,
        &["in the model", "under the prior"],
    ),
    (
        GuaranteeKind::PolicyBound,
        &["is capped at", "is reserved up to"],
    ),
];

/// Wording no kind may use for a policy bound.
pub const FORBIDDEN_POLICY_WORDING: &str = "cannot lose more than";

/// Weakest-first order for headlining a Claim with several bases (HYPOTHESIS): a policy bound and a
/// model-conditional statement are weaker than empirical validation, which is weaker than coverage,
/// enclosure and exact identity.
pub const fn strength(k: GuaranteeKind) -> u8 {
    match k {
        GuaranteeKind::PolicyBound => 0,
        GuaranteeKind::ModelConditional => 1,
        GuaranteeKind::EmpiricalValidation => 2,
        GuaranteeKind::StatisticalCoverage => 3,
        GuaranteeKind::DeterministicEnclosure => 4,
        GuaranteeKind::ExactIdentity => 5,
    }
}

/// One rendered guarantee.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuaranteeRendering {
    pub location: String,
    pub kind: GuaranteeKind,
    pub text: String,
    /// The coverage target (StatisticalCoverage) or the model/world named (ModelConditional).
    pub qualifier_named: bool,
    /// The value is a sensitivity domain, not a coverage interval.
    pub sensitivity_domain: bool,
    /// The value is a witness, not a checked bound.
    pub witness: bool,
    /// The result is bounds-only (no point estimate exists).
    pub bounds_only: bool,
    /// The rendering shows a point or midpoint.
    pub point_shown: bool,
}

fn g_finding(r: &GuaranteeRendering, relabel: &str, detail: &str) -> LintFinding {
    LintFinding {
        rule: LintRule::GuaranteeWording,
        location: r.location.clone(),
        resolved: None,
        relabel: relabel.to_owned(),
        detail: detail.to_owned(),
    }
}

/// Rule 5 over one rendered guarantee.
pub fn lint_guarantee(r: &GuaranteeRendering) -> Vec<LintFinding> {
    let text = r.text.to_lowercase();
    let rule = crate::promote::permitted_wording(r.kind);
    let mut out = Vec::new();
    let sensitivity_as_confidence =
        r.sensitivity_domain && (text.contains("confidence") || text.contains('%'));
    if text.contains(FORBIDDEN_POLICY_WORDING) {
        out.push(g_finding(
            r,
            "is capped at / is reserved up to",
            "policy bounds never say \"cannot lose more than\"",
        ));
    } else if !rule.allows(&text)
        // When "confidence" is the only wording fault, the sensitivity-domain finding below
        // names it and its relabel; a second finding would point at the wrong relabel.
        && !(sensitivity_as_confidence && rule.allows(&text.replace("confidence", "")))
    {
        out.push(g_finding(
            r,
            rule.phrases.first().copied().unwrap_or(""),
            "the wording is not permitted for this guarantee kind",
        ));
    }
    if sensitivity_as_confidence {
        out.push(g_finding(
            r,
            "sensitivity domain",
            "a sensitivity domain never renders as confidence or a coverage percentage",
        ));
    }
    if r.witness && (text.contains("lies within") || text.contains("bound")) {
        out.push(g_finding(
            r,
            "witness",
            "a witness never renders as a checked bound",
        ));
    }
    if r.bounds_only && r.point_shown {
        out.push(g_finding(
            r,
            "bounds only",
            "a bounds-only result never renders a point or midpoint",
        ));
    }
    if matches!(
        r.kind,
        GuaranteeKind::StatisticalCoverage | GuaranteeKind::ModelConditional
    ) && !r.qualifier_named
    {
        out.push(g_finding(
            r,
            "name the target or the model",
            "coverage needs its target, a model-conditional statement its model or world",
        ));
    }
    out
}

/// Two numerically equal values of different guarantee kind must render differently.
pub fn lint_equal_values(a: &GuaranteeRendering, b: &GuaranteeRendering) -> Vec<LintFinding> {
    if a.kind != b.kind && a.text == b.text {
        vec![g_finding(
            b,
            "render each kind with its own wording",
            "equal values of different guarantee kind rendered identically",
        )]
    } else {
        Vec::new()
    }
}

/// A Claim with several bases reports each and headlines the weakest.
pub fn lint_headline(
    location: &str,
    bases: &[GuaranteeKind],
    headline: GuaranteeKind,
    listed: &[GuaranteeKind],
) -> Vec<LintFinding> {
    let weakest = bases.iter().copied().min_by_key(|k| strength(*k));
    let mut out = Vec::new();
    let f = |detail: &str| LintFinding {
        rule: LintRule::GuaranteeWording,
        location: location.to_owned(),
        resolved: None,
        relabel: format!("headline {weakest:?} and list every basis"),
        detail: detail.to_owned(),
    };
    if weakest.is_some_and(|w| strength(headline) > strength(w)) {
        out.push(f("the headline uses a stronger basis than the weakest"));
    }
    if bases.iter().any(|b| !listed.contains(b)) {
        out.push(f("not every basis is reported"));
    }
    out
}

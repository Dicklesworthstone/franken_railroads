//! The NL-1…NL-15 no-laundering checks (BD-0021.1; plan §7.4, §8.2).
//!
//! A derived Claim's colour, class, availability, calibration, licence taint and synthetic origin
//! follow from its required input closure and never improve by composition, attestation or rendering.
//! [`check_derivation`] runs every rule over a derivation draft and its closure and returns the
//! computed labels, or the findings; [`check_rendering`] is the renderer gate (KILL-EPI-3 detector).
//! NL-1, NL-2, NL-4 and NL-5 lower labels (`Demote`, no refusal code); every other rule refuses with
//! the code in [`OUTCOMES`], each an active row of `registries/refusals.toml`.
//!
//! Pure: no I/O, no ambient time; the caller reads the closure (through its `EvidenceRead` port) into
//! [`ClosureInput`] values. Names and shapes are HYPOTHESIS: the plan gives the rules, not the API.

use std::collections::BTreeSet;

use frr_core::digest::ContentHash;
use frr_core::ids::ClaimId;
use frr_core::lane::{LicenceLane, Taint};
use frr_core::refusal::Refusal;

use crate::claim::registered_refusal_by_code;
use crate::scope::{
    About, Availability, BoundWitnessRef, CalibrationStatus, EvidenceClass, EvidenceColour,
    QualificationRef,
};
use crate::value::KnowledgeState;

/// The rules, in check order.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NlRule {
    Nl1 = 1,
    Nl2,
    Nl3,
    Nl4,
    Nl5,
    Nl6,
    Nl7,
    Nl8,
    Nl9,
    Nl10,
    Nl11,
    Nl12,
    Nl13,
    Nl14,
    Nl15,
    /// A rule-implied bound keeps `Bounded` with its premises.
    RuleImplication,
    /// The renderer gate (KILL-EPI-3).
    Render,
}

/// Rule -> refusal code (`None`: a demotion, no code). Test `nl_codes_registered` checks every code
/// against the compiled refusal catalogue and the family named here.
pub const OUTCOMES: [(NlRule, Option<u16>, &str); 17] = [
    (NlRule::Nl1, None, "-"),
    (NlRule::Nl2, None, "-"),
    (NlRule::Nl3, Some(252), "Evidence"),
    (NlRule::Nl4, None, "-"),
    (NlRule::Nl5, None, "-"),
    (NlRule::Nl6, Some(253), "Evidence"),
    (NlRule::Nl7, Some(302), "Authority"),
    (NlRule::Nl8, Some(845), "Qualification"),
    (NlRule::Nl9, Some(254), "Evidence"),
    (NlRule::Nl10, Some(255), "Evidence"),
    (NlRule::Nl11, Some(330), "Authority"),
    (NlRule::Nl12, Some(202), "Evidence"),
    (NlRule::Nl13, Some(201), "Evidence"),
    (NlRule::Nl14, Some(210), "Evidence"),
    (NlRule::Nl15, Some(256), "Evidence"),
    (NlRule::RuleImplication, Some(201), "Evidence"),
    (NlRule::Render, Some(257), "Evidence"),
];

/// The code a refusing rule emits.
pub fn code_of(rule: NlRule) -> Option<u16> {
    OUTCOMES
        .iter()
        .find(|(r, _, _)| *r == rule)
        .and_then(|(_, c, _)| *c)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NlOutcome {
    /// A refusal never carries a numeric field.
    Refuse { code: u16, refusal: Box<Refusal> },
    /// A label lowered to what the closure supports.
    Demote {
        field: &'static str,
        requested: String,
        computed: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NlFinding {
    pub rule: NlRule,
    /// The Claim (draft or rendered) the finding is about.
    pub at: ClaimId,
    /// The input that caused it, when one did.
    pub cause: Option<ClaimId>,
    pub outcome: NlOutcome,
    /// Set by the renderer gate: a KILL-EPI-3 trigger (withdraw the renderer, keep the Claim).
    pub kill_epi3: bool,
}

fn refuse(rule: NlRule, at: ClaimId, cause: Option<ClaimId>, code: u16, msg: &str) -> NlFinding {
    let binding = format!("NL-{}", rule as u8);
    NlFinding {
        rule,
        at,
        cause,
        outcome: NlOutcome::Refuse {
            code,
            refusal: registered_refusal_by_code(code, msg, &binding),
        },
        kill_epi3: false,
    }
}

fn refuse_rule(rule: NlRule, at: ClaimId, cause: Option<ClaimId>, msg: &str) -> NlFinding {
    let code = code_of(rule).expect("refusing rules have a code");
    refuse(rule, at, cause, code, msg)
}

fn demote(
    rule: NlRule,
    at: ClaimId,
    field: &'static str,
    requested: String,
    computed: String,
) -> NlFinding {
    NlFinding {
        rule,
        at,
        cause: None,
        outcome: NlOutcome::Demote {
            field,
            requested,
            computed,
        },
        kill_epi3: false,
    }
}

// ---------- the closure ----------

/// What a required input contributes, with the source basis its series carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InputBasis {
    Ordinary,
    /// Class I Form 55 train-miles: system x month (NL-13).
    Form55SystemMonth,
    /// NEI inventory-allocated fuel (NL-12).
    NeiInventoryFuel,
    /// Class II/III length allocation (NL-12: no density evidence).
    LengthAllocation,
    /// An operating tag from an ETT, track chart or other excluded source (LIC-9; NL-14).
    ExcludedSourceTag,
    /// Terrain elevation (NL-2: never measured rail grade).
    Terrain,
}

/// A fit or confirmation slice and the evidence lineage its upstream closure resolves to (NL-15):
/// a mirror, rekey, copy batch or shared upstream dependency carries the same lineage digests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceUse {
    pub slice: ContentHash,
    pub lineage: BTreeSet<ContentHash>,
}

/// One required input of a derivation, as read from its Claim and provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureInput {
    pub id: ClaimId,
    pub colour: EvidenceColour,
    pub class: EvidenceClass,
    /// The input's own evidence floor (its class, or a derived input's floor).
    pub floor: BTreeSet<EvidenceClass>,
    pub availability: Availability,
    pub calibration: CalibrationStatus,
    pub synthetic: bool,
    pub taint: Taint,
    /// `Some(code)`: the input is refused (with its own or its antecedent's code).
    pub refused: Option<u16>,
    /// Confidentiality restrictions inherited from the producing session (NL-7).
    pub restrictions: BTreeSet<String>,
    pub basis: InputBasis,
    /// The activity evidence digest behind the input's vintage (NL-10).
    pub activity: Option<ContentHash>,
}

/// How an attestation step changes the Claim (NL-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttestationDelta {
    pub authority: bool,
    pub colour: bool,
    pub class: bool,
    pub support: bool,
}

/// A fill or fallback for a refused input (NL-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedInputHandling {
    /// The draft fills the value (zero, midpoint or imputation).
    Fill,
    /// A new Claim with its own scope and evidence that names the refused antecedent and reruns guards.
    Fallback { names: ClaimId, reruns_guards: bool },
}

/// Where a calibration status or score came from (NL-8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalibrationSource {
    /// Computed from the resolved ledger, declared diagnostics and guard state.
    Ledger,
    /// Supplied by the caller.
    Caller,
}

/// The family, scope, method and outcome record a qualification receipt is for (NL-4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptScope {
    pub family: ContentHash,
    pub scope: ContentHash,
    pub method: ContentHash,
    pub outcome: ContentHash,
}

/// A valid-time bound and where it came from (NL-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidTimeSource {
    /// A publication bracket: never a valid-time bound.
    PublicationBracket,
    /// The C-B1-01 constructor with its witnesses.
    Witnessed,
}

/// An operator-share request (NL-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShareRequest {
    pub shared_track: bool,
    pub independent_support: bool,
}

/// The derivation as the producer drafts it: what it asks for and how it is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivationDraft {
    pub id: ClaimId,
    pub about: About,
    pub requested_colour: EvidenceColour,
    pub requested_class: EvidenceClass,
    pub requested_availability: Availability,
    pub requested_calibration: CalibrationStatus,
    /// A scope qualification receipt for the functional actually tested.
    pub scope_qualification: Option<QualificationRef>,
    pub attestation: Option<AttestationDelta>,
    pub refused_input: Option<RefusedInputHandling>,
    /// A conflict adjudicated by a new Claim; `independent` when from an independent observation.
    pub adjudication: Option<bool>,
    /// A checked coverage and detection model for non-observation.
    pub coverage_model: Option<ContentHash>,
    /// Restrictions of the producing session and the audience the output is released to.
    pub session_restrictions: BTreeSet<String>,
    pub audience: BTreeSet<String>,
    pub calibration_source: CalibrationSource,
    /// The receipt offered to qualify the output, with the scope it was issued for.
    pub calibration_receipt: Option<(QualificationRef, ReceiptScope)>,
    pub own_scope: ReceiptScope,
    /// Offered downstream as `Reported` real-world data.
    pub offered_as_reported_real: bool,
    pub valid_time: Option<ValidTimeSource>,
    /// The vintage the draft stamps and the activity evidence behind it.
    pub restamped_activity: Option<ContentHash>,
    /// Read capabilities of the producing principal beyond the inputs (LIC-3), including comparison
    /// and training reads.
    pub read_capabilities: Vec<Taint>,
    pub output_lane: LicenceLane,
    pub shares: Option<ShareRequest>,
    /// The output support is geographic (county, segment, link).
    pub geographic_output: bool,
    /// The output is used for fitting, validation, attestation, curation or export.
    pub consequential_use: bool,
    /// Fit (`Calibrate`) slices and confirmatory (`Validate`, `Monitor`) slices within one method and
    /// regime.
    pub fit: Vec<SliceUse>,
    pub confirm: Vec<SliceUse>,
}

/// The labels the constructor computes (§8.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedLabels {
    pub colour: EvidenceColour,
    pub class: EvidenceClass,
    pub floor: BTreeSet<EvidenceClass>,
    pub availability: Availability,
    /// Non-observation turned negative evidence through a checked coverage model.
    pub negative_evidence: bool,
    pub calibration: CalibrationStatus,
    pub taint: Taint,
    pub synthetic: bool,
    pub restrictions: BTreeSet<String>,
    /// The antecedent's code an absorbed refusal carries.
    pub refused: Option<u16>,
    /// The activity evidence the output's vintage rests on (NL-10).
    pub vintage: Option<ContentHash>,
}

// ---------- NL-1: colour ----------

/// The meet of two colours under the partial order `Unrated` < `Estimated` < {`Verified`,
/// `Validated`} (HYPOTHESIS): `Verified` (about a record or rule) and `Validated` (about an outcome)
/// are incomparable, and their meet is `Estimated`.
pub fn colour_meet(a: EvidenceColour, b: EvidenceColour) -> EvidenceColour {
    use EvidenceColour::{Estimated, Unrated, Validated, Verified};
    match (a, b) {
        (Unrated, _) | (_, Unrated) => Unrated,
        (Estimated, _) | (_, Estimated) => Estimated,
        (Verified { .. }, Validated { .. }) | (Validated { .. }, Verified { .. }) => Estimated,
        (x @ Verified { .. }, Verified { .. }) | (x @ Validated { .. }, Validated { .. }) => {
            if a == b {
                x
            } else {
                Estimated
            }
        }
    }
}

fn colour_le(a: EvidenceColour, b: EvidenceColour) -> bool {
    colour_meet(a, b) == a
}

/// NL-1: the weakest colour over the closure, capped by `About` (the public world at `Validated`).
pub fn computed_colour(
    inputs: &[ClosureInput],
    about: About,
    scope_qualification: Option<QualificationRef>,
) -> EvidenceColour {
    let meet = inputs
        .iter()
        .map(|i| i.colour)
        .reduce(colour_meet)
        .unwrap_or(EvidenceColour::Unrated);
    match (about, meet) {
        (About::Record | About::Rule, c) => c,
        (_, EvidenceColour::Verified { .. }) => match scope_qualification {
            Some(receipt) => EvidenceColour::Validated { receipt },
            None => EvidenceColour::Estimated,
        },
        (_, c) => c,
    }
}

// ---------- NL-5: availability ----------

/// NL-5: required `Redacted`, `Conflicted`, `Stale` and `Unknown` inputs survive (in that precedence);
/// a conflict clears only through an independent adjudication; non-observation is negative evidence
/// only with a checked coverage model, otherwise `Unknown`.
pub fn conjunction(
    inputs: &[ClosureInput],
    adjudication: Option<bool>,
    coverage_model: Option<ContentHash>,
) -> (Availability, bool) {
    let has = |a: Availability| inputs.iter().any(|i| i.availability == a);
    if has(Availability::Redacted) {
        return (Availability::Redacted, false);
    }
    if has(Availability::Conflicted) && adjudication != Some(true) {
        return (Availability::Conflicted, false);
    }
    if has(Availability::Stale) {
        return (Availability::Stale, false);
    }
    if has(Availability::Unknown) {
        return (Availability::Unknown, false);
    }
    if has(Availability::NotObservable) {
        return match coverage_model {
            Some(_) => (Availability::Current, true),
            None => (Availability::Unknown, false),
        };
    }
    (Availability::Current, false)
}

// ---------- NL-10: the C-B1-01 constructor ----------

/// A valid-time bound for one persistent transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionBound {
    /// `[a − L, b]`, exact or censored, with both witnesses.
    Closed { from: i64, to: i64 },
    /// A witness is missing: the bound stays open.
    Open,
}

/// C-B1-01: an old-state window beginning at `a`, a certified maximum lag `L` and a new-state window
/// ending at `b` bound a single persistent transition by `[a − L, b]`; without the lag witness the
/// bound stays open.
pub fn transition_bound(
    old_window_start: Option<i64>,
    certified_lag: Option<i64>,
    new_window_end: Option<i64>,
) -> TransitionBound {
    match (old_window_start, certified_lag, new_window_end) {
        (Some(a), Some(l), Some(b)) if l >= 0 && a.checked_sub(l).is_some_and(|f| f <= b) => {
            TransitionBound::Closed { from: a - l, to: b }
        }
        _ => TransitionBound::Open,
    }
}

// ---------- NL-15 ----------

/// NL-15: confirmatory slices that share a lineage group with a fit slice (same evidence).
pub fn role_overlaps(fit: &[SliceUse], confirm: &[SliceUse]) -> Vec<ContentHash> {
    confirm
        .iter()
        .filter(|c| {
            fit.iter()
                .any(|f| f.slice == c.slice || !f.lineage.is_disjoint(&c.lineage))
        })
        .map(|c| c.slice)
        .collect()
}

// ---------- the derivation check ----------

/// Run NL-1…NL-15 over a derivation draft and its required input closure. `Ok` carries the computed
/// labels when no rule refuses (demotions are findings too, returned with the labels in `Err` only if
/// a rule refused); findings come in rule order.
pub fn check_derivation(
    draft: &DerivationDraft,
    closure: &[ClosureInput],
) -> Result<(CheckedLabels, Vec<NlFinding>), Vec<NlFinding>> {
    let at = draft.id;
    let mut f: Vec<NlFinding> = Vec::new();

    // NL-1 colour.
    let colour = computed_colour(closure, draft.about, draft.scope_qualification);
    if !colour_le(draft.requested_colour, colour) {
        f.push(demote(
            NlRule::Nl1,
            at,
            "colour",
            format!("{:?}", draft.requested_colour),
            format!("{colour:?}"),
        ));
    }

    // NL-2 class and floor: a derivation is Derived; the input floor survives; never Measured.
    let floor: BTreeSet<EvidenceClass> = closure
        .iter()
        .flat_map(|i| i.floor.iter().copied().chain([i.class]))
        .collect();
    let class = if closure.iter().any(|i| i.synthetic) {
        EvidenceClass::Synthetic
    } else {
        EvidenceClass::Derived
    };
    if draft.requested_class != class {
        f.push(demote(
            NlRule::Nl2,
            at,
            "class",
            format!("{:?}", draft.requested_class),
            format!("{class:?}"),
        ));
    }

    // NL-3 attestation may change only authority.
    if let Some(a) = draft.attestation
        && (a.colour || a.class || a.support)
    {
        f.push(refuse_rule(NlRule::Nl3, at, None, "an attestation may change only authority; colour, class or support changed in the same step"));
    }

    // NL-4 calibration starts Unearned; only a receipt for the output's own family, scope, method
    // and outcome record qualifies it.
    let calibration = match &draft.calibration_receipt {
        Some((receipt, scope))
            if *scope == draft.own_scope
                && draft.calibration_source == CalibrationSource::Ledger =>
        {
            CalibrationStatus::Qualified { receipt: *receipt }
        }
        _ => CalibrationStatus::Unearned,
    };
    if draft.requested_calibration != calibration
        && draft.calibration_source == CalibrationSource::Ledger
    {
        f.push(demote(
            NlRule::Nl4,
            at,
            "calibration",
            format!("{:?}", draft.requested_calibration),
            format!("{calibration:?}"),
        ));
    }

    // NL-5 availability conjunction.
    let (availability, negative_evidence) =
        conjunction(closure, draft.adjudication, draft.coverage_model);
    if draft.requested_availability != availability {
        f.push(demote(
            NlRule::Nl5,
            at,
            "availability",
            format!("{:?}", draft.requested_availability),
            format!("{availability:?}"),
        ));
    }

    // NL-6 refusal absorption.
    let refused_input = closure.iter().find(|i| i.refused.is_some());
    let mut refused = None;
    if let Some(r) = refused_input {
        match &draft.refused_input {
            Some(RefusedInputHandling::Fill) => {
                f.push(refuse_rule(
                    NlRule::Nl6,
                    at,
                    Some(r.id),
                    "a zero, midpoint or imputed fill for a refused input",
                ));
            }
            Some(RefusedInputHandling::Fallback {
                names,
                reruns_guards: true,
            }) if *names == r.id => {}
            _ => {
                let code = r.refused.expect("refused input");
                refused = Some(code);
                f.push(refuse(
                    NlRule::Nl6,
                    at,
                    Some(r.id),
                    code,
                    "a required input is refused; the refusal absorbs the output",
                ));
            }
        }
    }

    // NL-7 confidentiality joins monotonically; release beyond the audience is refused.
    let restrictions: BTreeSet<String> = closure
        .iter()
        .flat_map(|i| i.restrictions.iter().cloned())
        .chain(draft.session_restrictions.iter().cloned())
        .collect();
    if !restrictions.is_subset(&draft.audience) {
        f.push(refuse_rule(
            NlRule::Nl7,
            at,
            None,
            "the output inherits restrictions its audience may not read",
        ));
    }

    // NL-8 caller-supplied scores or statuses.
    if draft.calibration_source == CalibrationSource::Caller
        && draft.requested_calibration != CalibrationStatus::Unearned
    {
        f.push(refuse_rule(
            NlRule::Nl8,
            at,
            None,
            "a caller-supplied calibration status or score; only the ledger computes it",
        ));
    }

    // NL-9 synthetic origin is absorbing.
    let synthetic = closure.iter().any(|i| i.synthetic);
    if synthetic && draft.offered_as_reported_real {
        let cause = closure.iter().find(|i| i.synthetic).map(|i| i.id);
        f.push(refuse_rule(
            NlRule::Nl9,
            at,
            cause,
            "synthetic lineage offered as reported real-world data",
        ));
    }

    // NL-10 valid time.
    if draft.valid_time == Some(ValidTimeSource::PublicationBracket) {
        f.push(refuse_rule(
            NlRule::Nl10,
            at,
            None,
            "a publication bracket used as a valid-time bound",
        ));
    }
    // A re-stamp with unchanged activity evidence never refreshes the vintage: the vintage stays the
    // inputs' activity evidence, and the draft's fresher stamp is demoted.
    let input_activity = closure.iter().filter_map(|i| i.activity).max();
    let vintage = match draft.restamped_activity {
        Some(stamp) if closure.iter().any(|i| i.activity == Some(stamp)) => {
            f.push(demote(
                NlRule::Nl10,
                at,
                "vintage",
                "re-stamped".into(),
                "unchanged activity evidence".into(),
            ));
            input_activity
        }
        Some(stamp) => Some(stamp),
        None => input_activity,
    };

    // NL-11 taint joins over inputs and read capabilities (LIC-3); ShareAlike never reaches Open.
    let taint = closure
        .iter()
        .map(|i| &i.taint)
        .chain(draft.read_capabilities.iter())
        .fold(Taint::default(), |acc, t| acc.join(t));
    if draft.output_lane == LicenceLane::Open && !taint.publishable_open() {
        f.push(refuse_rule(
            NlRule::Nl11,
            at,
            None,
            "ShareAlike or Private taint cannot reach an Open-lane output",
        ));
    }

    // NL-12 fuel and shares.
    if let Some(s) = draft.shares {
        let fuel = closure.iter().find(|i| {
            matches!(
                i.basis,
                InputBasis::NeiInventoryFuel | InputBasis::LengthAllocation
            )
        });
        if let Some(i) = fuel {
            f.push(refuse_rule(
                NlRule::Nl12,
                at,
                Some(i.id),
                "inventory-allocated fuel or a length allocation is no operator-share evidence",
            ));
        } else if s.shared_track && !s.independent_support {
            f.push(refuse_rule(
                NlRule::Nl12,
                at,
                None,
                "operator shares on shared track without independent support",
            ));
        }
    }

    // NL-13 Form 55 stays system x month.
    if draft.geographic_output
        && let Some(i) = closure
            .iter()
            .find(|i| i.basis == InputBasis::Form55SystemMonth)
    {
        f.push(refuse_rule(
            NlRule::Nl13,
            at,
            Some(i.id),
            "Form 55 train-miles are system x month; no join makes them geographic",
        ));
    }

    // NL-14 excluded-source tags never enter a consequential closure.
    if draft.consequential_use
        && let Some(i) = closure
            .iter()
            .find(|i| i.basis == InputBasis::ExcludedSourceTag)
    {
        f.push(refuse_rule(NlRule::Nl14, at, Some(i.id), "an operating tag from an excluded source in a fitting, validation, attestation, curation or export closure"));
    }

    // NL-15 fit and confirmation are disjoint per lineage group.
    if !role_overlaps(&draft.fit, &draft.confirm).is_empty() {
        f.push(refuse_rule(
            NlRule::Nl15,
            at,
            None,
            "a confirmatory slice shares a lineage group with a fit slice",
        ));
    }

    f.sort_by_key(|x| x.rule);
    if f.iter()
        .any(|x| matches!(x.outcome, NlOutcome::Refuse { .. }))
    {
        return Err(f);
    }
    Ok((
        CheckedLabels {
            colour,
            class,
            floor,
            availability,
            negative_evidence,
            calibration,
            taint,
            synthetic,
            restrictions,
            refused,
            vintage,
        },
        f,
    ))
}

// ---------- rule implication ----------

/// A rule inference (e.g. a speed-based bound): its regime version, input speed semantics and
/// exception predicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleInference {
    pub id: ClaimId,
    pub regime_version: Option<ContentHash>,
    pub speed_semantics: String,
    pub exceptions: Vec<String>,
    pub witness: BoundWitnessRef,
    pub requested_class: EvidenceClass,
}

/// The bound a rule implies, with its premises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleBound {
    pub knowledge: KnowledgeState,
    pub class: EvidenceClass,
    pub premises: (ContentHash, String, Vec<String>),
}

/// A rule-implied bound keeps `KnowledgeState::Bounded` with its premises and never becomes an
/// observation class; an inference without its regime version is refused (RC-201, HYPOTHESIS).
pub fn rule_implication(r: &RuleInference) -> Result<(RuleBound, Vec<NlFinding>), Box<NlFinding>> {
    let Some(regime) = r.regime_version else {
        return Err(Box::new(refuse_rule(
            NlRule::RuleImplication,
            r.id,
            None,
            "a rule inference without its regime version",
        )));
    };
    let mut f = Vec::new();
    let class = match r.requested_class {
        EvidenceClass::Measured | EvidenceClass::Reported => {
            f.push(demote(
                NlRule::RuleImplication,
                r.id,
                "class",
                format!("{:?}", r.requested_class),
                "Derived".into(),
            ));
            EvidenceClass::Derived
        }
        other => other,
    };
    Ok((
        RuleBound {
            knowledge: KnowledgeState::Bounded(r.witness),
            class,
            premises: (regime, r.speed_semantics.clone(), r.exceptions.clone()),
        },
        f,
    ))
}

// ---------- the renderer gate ----------

/// What a renderer produced for one Claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedProjection {
    pub claim: ClaimId,
    /// A numeric value was printed.
    pub value_shown: bool,
    /// The evidence scope (estimand, support, population) is shown.
    pub scope_shown: bool,
    pub availability_shown: Availability,
    /// Redacted fields that leaked into a count, an explanation or a repair hint.
    pub leaked_in_counts: bool,
    pub leaked_in_explanation: bool,
    pub leaked_in_repair_hint: bool,
}

/// The canonical Claim facts the gate compares against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimView {
    pub id: ClaimId,
    pub refused: bool,
    pub availability: Availability,
    pub has_redactions: bool,
}

fn fresher(shown: Availability, assessed: Availability) -> bool {
    shown == Availability::Current && assessed != Availability::Current
}

/// The renderer gate: a value for a refusal (KILL-EPI-3), a dropped scope, a fresher availability than
/// the assessment, or a redaction leak is refused with RC-257.
pub fn check_rendering(r: &RenderedProjection, claim: &ClaimView) -> Vec<NlFinding> {
    let mut f = Vec::new();
    let mut gate = |rule: NlRule, msg: &str, kill: bool| {
        let mut x = refuse(
            rule,
            claim.id,
            Some(r.claim),
            code_of(NlRule::Render).expect("render code"),
            msg,
        );
        x.kill_epi3 = kill;
        f.push(x);
    };
    if claim.refused && r.value_shown {
        gate(NlRule::Nl6, "a value rendered for a refused Claim", true);
    }
    if !r.scope_shown {
        gate(
            NlRule::Render,
            "the rendering drops the evidence scope",
            true,
        );
    }
    if fresher(r.availability_shown, claim.availability) {
        gate(
            NlRule::Render,
            "the rendering shows a fresher availability than the Claim's assessment",
            false,
        );
    }
    if claim.has_redactions
        && (r.leaked_in_counts || r.leaked_in_explanation || r.leaked_in_repair_hint)
    {
        gate(
            NlRule::Render,
            "a redaction leaks through a count, an explanation or a repair hint",
            false,
        );
    }
    f.sort_by_key(|x| x.rule);
    f
}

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

// Mutate a specific rule predicate or computation. Emit the marker only
// when execution actually reaches the corresponding alternative.
macro_rules! planted {
    ($id:literal) => {{
        if cfg!(feature = $id) {
            eprintln!(concat!("MUTANT_ACTIVATED: ", $id));
            true
        } else {
            false
        }
    }};
}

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
            if a == b { x } else { Estimated }
        }
    }
}

fn colour_le(a: EvidenceColour, b: EvidenceColour) -> bool {
    colour_meet(a, b) == a
}

/// A parent receipt cannot double as a qualification for a new functional.
/// A suspension retains the identity of the original qualification.
pub(crate) fn uses_receipt(
    colour: EvidenceColour,
    status: CalibrationStatus,
    r: QualificationRef,
) -> bool {
    colour == EvidenceColour::Validated { receipt: r }
        || matches!(status,CalibrationStatus::Qualified { receipt } | CalibrationStatus::Suspended { receipt, .. } if receipt == r)
}

impl ClosureInput {
    fn synthetic_origin(&self) -> bool {
        self.synthetic
            || self.class == EvidenceClass::Synthetic
            || self.floor.contains(&EvidenceClass::Synthetic)
    }

    fn excludes(&self, receipt: QualificationRef) -> bool {
        self.synthetic_origin() || uses_receipt(self.colour, self.calibration, receipt)
    }
}

/// NL-1: the weakest colour over the closure, capped by `About` (the public world at `Validated`).
pub fn computed_colour(
    inputs: &[ClosureInput],
    about: About,
    scope_qualification: Option<QualificationRef>,
) -> EvidenceColour {
    let colours = inputs.iter().map(|i| i.colour);
    let meet = if planted!("mut-epi05-colour-max") {
        colours.max_by_key(|c| c.rank())
    } else {
        colours.reduce(colour_meet)
    };
    cap_colour(
        meet.unwrap_or(EvidenceColour::Unrated),
        Some(about),
        scope_qualification.filter(|&r| !inputs.iter().any(|i| i.excludes(r))),
    )
}

pub(crate) fn cap_colour(
    meet: EvidenceColour,
    about: Option<About>,
    scope_qualification: Option<QualificationRef>,
) -> EvidenceColour {
    use EvidenceColour::*;
    match (meet, about, scope_qualification) {
        (Verified { .. }, Some(About::Record | About::Rule), _) | (Validated { .. }, _, _) => meet,
        (_, _, Some(receipt)) => Validated { receipt },
        (Verified { .. }, _, None) => Estimated,
        _ => meet,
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
    let inputs = inputs
        .iter()
        .map(|i| i.availability)
        .filter(|&a| a != Availability::Stale || !planted!("mut-epi05-drop-stale"));
    required_availability(inputs, adjudication == Some(true), coverage_model.is_some())
}

/// Preserve the most restrictive status, including an explicit redaction
/// requested on the result. A missing observation is not an observed zero.
pub(crate) fn required_availability(
    inputs: impl IntoIterator<Item = Availability>,
    independent: bool,
    covered: bool,
) -> (Availability, bool) {
    use Availability::*;
    let mut missing = false;
    let mut result = Current;
    for input in inputs {
        match input {
            NotObservable => missing = true,
            Conflicted if independent => {}
            _ => result = apply_availability_floor(result, input),
        }
    }
    if result != Current || !missing {
        (result, false)
    } else if covered {
        (Current, true)
    } else {
        (Unknown, false)
    }
}

pub(crate) fn apply_availability_floor(a: Availability, b: Availability) -> Availability {
    use Availability::*;
    match (a, b) {
        (Redacted, _) | (_, Redacted) => Redacted,
        (Conflicted, _) | (_, Conflicted) => Conflicted,
        (Stale, _) | (_, Stale) => Stale,
        (Unknown, _) | (_, Unknown) => Unknown,
        _ => a,
    }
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
            fit.iter().any(|f| {
                f.slice == c.slice
                    || f.lineage.contains(&c.slice)
                    || c.lineage.contains(&f.slice)
                    || !f.lineage.is_disjoint(&c.lineage)
            })
        })
        .map(|c| c.slice)
        .collect()
}

/// Seasonal-naive comparator for one preselected season of the same
/// series. The calendar and Waybill supply the eligible period and
/// confirmatory slice. Gauge checks the complete read set at this origin
/// before the fitted value can be used in a forecast (PO-YC-5).
pub fn seasonal_naive<Q: crate::CanonicalQuantity>(
    prior: &crate::Claim<Q>,
    at: &crate::ClaimUse,
    target: &SliceUse,
    ev: &dyn crate::EvidenceRead,
) -> Result<Q, Box<Refusal>> {
    use crate::{ClaimValue, EvidenceRole, RoleBinding, UsePurpose, UseService};
    let invalid =
        || registered_refusal_by_code(250, "season unavailable at this origin", "PO-YC-5");
    let overlap = || {
        registered_refusal_by_code(
            code_of(NlRule::Nl15).unwrap(),
            "invalid fit or reused target",
            "NL-15",
        )
    };
    let RoleBinding::Assigned {
        role: EvidenceRole::Calibrate,
        plan,
        slice,
    } = *prior.scope().role()
    else {
        return Err(overlap());
    };
    let assessed = UseService::new_uncached().assess(prior.id(), at, ev)?;
    let cut = ev.resolved_cut(at.cut())?;
    if at.purpose() != UsePurpose::DecisionInput
        || prior.availability() != Availability::Current
        || assessed.freshness() != Availability::Current
        || cut.roles() != Some(plan)
    {
        return Err(invalid());
    }
    let lineage = crate::recipient::delivered_inputs(prior, &prior.canonical(), at, &cut, ev)
        .filter(|ids| !ids.is_empty())
        .ok_or_else(invalid)?;
    let fit = SliceUse {
        slice: slice.digest(),
        lineage,
    };
    if !role_overlaps(&[fit], std::slice::from_ref(target)).is_empty() {
        return Err(overlap());
    }
    match prior.value() {
        ClaimValue::Exact(q) => Ok(q.clone()),
        _ => Err(invalid()),
    }
}

// ---------- the derivation check ----------

/// Run NL-1…NL-15 over a derivation draft and its required input closure. `Ok` carries the computed
/// labels when no rule refuses (demotions are findings too, returned with the labels in `Err` only if
/// a rule refused); findings come in rule order.
pub fn check_derivation(
    draft: &DerivationDraft,
    closure: &[ClosureInput],
) -> Result<(CheckedLabels, Vec<NlFinding>), Vec<NlFinding>> {
    use NlRule::*;
    let at = draft.id;
    let mut findings = Vec::new();
    let mut lower =
        |rule, field, requested: &dyn std::fmt::Debug, computed: &dyn std::fmt::Debug| {
            findings.push(demote(
                rule,
                at,
                field,
                format!("{requested:?}"),
                format!("{computed:?}"),
            ));
        };

    // NL-1…5. Compute the label before comparing it with the request.
    let colour = computed_colour(closure, draft.about, draft.scope_qualification);
    if !colour_le(draft.requested_colour, colour) {
        lower(Nl1, "colour", &draft.requested_colour, &colour);
    }
    let floor: BTreeSet<_> = closure
        .iter()
        .flat_map(|i| i.floor.iter().copied().chain([i.class]))
        .collect();
    let origin = closure.iter().find(|i| i.synthetic_origin());
    let synthetic = origin.is_some();
    let class = if synthetic {
        EvidenceClass::Synthetic
    } else if draft.requested_class == EvidenceClass::Measured
        && planted!("mut-epi05-derived-as-measured")
    {
        EvidenceClass::Measured
    } else {
        EvidenceClass::Derived
    };
    if draft.requested_class != class {
        lower(Nl2, "class", &draft.requested_class, &class);
    }
    let ledger = draft.calibration_source == CalibrationSource::Ledger;
    let calibration = match &draft.calibration_receipt {
        Some((receipt, scope))
            if ledger
                && *scope == draft.own_scope
                && !closure.iter().any(|i| i.excludes(*receipt)) =>
        {
            CalibrationStatus::Qualified { receipt: *receipt }
        }
        _ if ledger
            && closure.iter().any(|i| {
                i.calibration == draft.requested_calibration
                    && matches!(i.calibration, CalibrationStatus::Qualified { .. })
            })
            && planted!("mut-epi05-propagate-qualified") =>
        {
            draft.requested_calibration
        }
        _ => CalibrationStatus::Unearned,
    };
    if ledger && draft.requested_calibration != calibration {
        lower(
            Nl4,
            "calibration",
            &draft.requested_calibration,
            &calibration,
        );
    }
    let (availability, negative_evidence) =
        conjunction(closure, draft.adjudication, draft.coverage_model);
    if draft.requested_availability != availability {
        lower(
            Nl5,
            "availability",
            &draft.requested_availability,
            &availability,
        );
    }

    // Re-stamping unchanged activity is a demotion, never a new observation.
    let activity = closure.iter().filter_map(|i| i.activity);
    let vintage = match draft.restamped_activity {
        Some(stamp) if activity.clone().any(|a| a == stamp) => {
            findings.push(demote(
                Nl10,
                at,
                "vintage",
                "re-stamped".into(),
                "unchanged activity evidence".into(),
            ));
            activity.max()
        }
        Some(stamp) => Some(stamp),
        None => activity.max(),
    };

    // A fallback covers only the named input. In particular, its position
    // must not allow a second refused parent to disappear.
    for input in closure {
        let Some(code) = input.refused else { continue };
        let cause = Some(input.id);
        match &draft.refused_input {
            Some(RefusedInputHandling::Fill) => {
                if !planted!("mut-epi05-midpoint-fill") {
                    findings.push(refuse_rule(
                        Nl6,
                        at,
                        cause,
                        "a zero, midpoint or imputed fill for a refused input",
                    ));
                }
            }
            Some(RefusedInputHandling::Fallback {
                names,
                reruns_guards: true,
            }) if *names == input.id => {}
            _ => findings.push(refuse(
                Nl6,
                at,
                cause,
                code,
                "a required input is refused; the refusal absorbs the output",
            )),
        }
    }
    let mut reject = |rule, cause, message| findings.push(refuse_rule(rule, at, cause, message));
    if draft
        .attestation
        .is_some_and(|a| a.colour || a.class || a.support)
        && !planted!("mut-epi05-attest-raises")
    {
        reject(Nl3, None, "attestation changed colour, class or support");
    }
    let restrictions: BTreeSet<_> = closure
        .iter()
        .flat_map(|i| &i.restrictions)
        .chain(&draft.session_restrictions)
        .cloned()
        .collect();
    if !restrictions.is_subset(&draft.audience) && !planted!("mut-epi05-digest-unrestricted") {
        reject(Nl7, None, "audience lacks inherited permissions");
    }
    if !ledger
        && draft.requested_calibration != CalibrationStatus::Unearned
        && !planted!("mut-epi05-accept-caller-score")
    {
        reject(Nl8, None, "only the ledger can issue a score or status");
    }
    if let Some(input) = origin
        && draft.offered_as_reported_real
        && !planted!("mut-epi05-mirror-as-reported")
    {
        reject(Nl9, Some(input.id), "synthetic data offered as reported");
    }
    if draft.valid_time == Some(ValidTimeSource::PublicationBracket)
        && !planted!("mut-epi05-bracket-as-valid")
    {
        reject(Nl10, None, "publication bracket used as valid time");
    }

    // LIC-3 includes comparison and training reads, not only direct inputs.
    let taint = closure
        .iter()
        .map(|i| &i.taint)
        .chain(&draft.read_capabilities)
        .fold(Taint::default(), |acc, t| acc.join(t));
    if draft.output_lane == LicenceLane::Open
        && !taint.publishable_open()
        && !planted!("mut-epi05-sharealike-open")
    {
        reject(Nl11, None, "ShareAlike or Private inputs cannot be Open");
    }
    if let Some(share) = draft.shares {
        if let Some(input) = closure.iter().find(|i| {
            matches!(
                i.basis,
                InputBasis::NeiInventoryFuel | InputBasis::LengthAllocation
            )
        }) {
            reject(
                Nl12,
                Some(input.id),
                "fuel and length cannot establish shares",
            );
        } else if share.shared_track
            && !share.independent_support
            && !planted!("mut-epi05-shares-unsupported")
        {
            reject(Nl12, None, "shared track needs independent share evidence");
        }
    }
    let basis = |b| closure.iter().find(|i| i.basis == b).map(|i| i.id);
    if draft.geographic_output
        && let Some(id) = basis(InputBasis::Form55SystemMonth)
        && !planted!("mut-epi05-hq-county")
    {
        reject(Nl13, Some(id), "Form 55 has no geographic support");
    }
    if draft.consequential_use
        && let Some(id) = basis(InputBasis::ExcludedSourceTag)
        && !planted!("mut-epi05-ett-tag")
    {
        reject(Nl14, Some(id), "excluded tag in consequential use");
    }
    if !role_overlaps(&draft.fit, &draft.confirm).is_empty()
        && (!planted!("mut-epi05-mirror-as-validate")
            || draft
                .fit
                .iter()
                .any(|f| draft.confirm.iter().any(|c| f.slice == c.slice)))
    {
        reject(Nl15, None, "fit and confirmation share evidence");
    }
    findings.sort_by_key(|x| x.rule);
    if findings
        .iter()
        .any(|x| matches!(x.outcome, NlOutcome::Refuse { .. }))
    {
        return Err(findings);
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
            refused: None,
            vintage,
        },
        findings,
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
    apply_availability_floor(shown, assessed) != shown
        || (shown == Availability::Current && assessed != Availability::Current)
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
    if claim.id != r.claim {
        gate(NlRule::Render, "display belongs to another Claim", true);
    }
    if claim.refused && r.value_shown && !planted!("mut-epi05-render-value-for-refusal") {
        gate(NlRule::Nl6, "a value rendered for a refused Claim", true);
    }
    if !r.scope_shown {
        gate(NlRule::Render, "evidence scope missing or changed", true);
    }
    if fresher(r.availability_shown, claim.availability) {
        gate(NlRule::Render, "display is fresher than assessment", false);
    }
    if claim.availability == Availability::Redacted && r.value_shown {
        gate(NlRule::Render, "display exposes a redacted value", false);
    }
    if claim.has_redactions
        && (r.leaked_in_counts || r.leaked_in_explanation || r.leaked_in_repair_hint)
    {
        gate(NlRule::Render, "display exposes redacted data", false);
    }
    f.sort_by_key(|x| x.rule);
    f
}

/// Actual slots offered to an outward renderer. The policy shape deliberately
/// has no actor or scope slots. Its companion scope must travel with it.
/// A redacted result cannot supply even the presence of an annotation.
pub struct Display<'a> {
    pub claim: ClaimId,
    pub scope: Option<&'a crate::ScopeKey>,
    pub features: &'a crate::FixedShape,
    pub observed_at: Option<frr_core::time::UtcMillis>,
    pub count: Option<u64>,
    pub explanation: Option<&'a str>,
    pub repair_hint: Option<&'a str>,
}

impl<'a> Display<'a> {
    /// Bind generated documentation and the reference encoder to the same
    /// assessment. Only the checked document implements Serialize.
    pub fn checked<Q: crate::CanonicalQuantity>(
        self,
        source: &crate::Claim<Q>,
        assessment: Option<&crate::UseAssessment>,
    ) -> Result<impl serde::Serialize + 'a + use<'a, Q>, Box<Refusal>> {
        let status = assessment.map_or(source.availability(), |a| a.freshness());
        let availability = apply_availability_floor(status, source.availability());
        let view = ClaimView {
            id: source.id(),
            availability,
            refused: matches!(source.value(), crate::ClaimValue::Refused(_)),
            has_redactions: availability == Availability::Redacted,
        };
        let shown = RenderedProjection {
            claim: self.claim,
            value_shown: self.features.presence().has_any_numeric()
                || self.features.category().is_some(),
            scope_shown: self.scope == Some(source.scope())
                && assessment.is_none_or(|a| {
                    a.claim() == source.id() && a.use_at().expected_scope() == source.scope()
                }),
            availability_shown: self.features.availability(),
            leaked_in_counts: self.count.is_some(),
            leaked_in_explanation: self.explanation.is_some(),
            leaked_in_repair_hint: self.repair_hint.is_some(),
        };
        for finding in check_rendering(&shown, &view) {
            if let NlOutcome::Refuse { refusal, .. } = finding.outcome {
                return Err(refusal);
            }
        }
        // A self-consistent mask does not bind the displayed value to the
        // issued Claim. Check the exact reference, including any reported age.
        let matches = match self.observed_at {
            Some(at) => crate::proj::encode_at(source, at).is_ok_and(|f| &f == self.features),
            None => &crate::proj::encode(source) == self.features,
        };
        if !matches || source.verify_id().is_err() || crate::proj::conforms(self.features).is_err()
        {
            return Err(registered_refusal_by_code(
                code_of(NlRule::Render).unwrap(),
                "projection does not match the issued Claim",
                "KILL-EPI-3",
            ));
        }
        #[derive(serde::Serialize)]
        struct Document<'a> {
            claim: ClaimId,
            scope: &'a crate::ScopeKey,
            features: &'a crate::FixedShape,
            count: Option<u64>,
            explanation: Option<&'a str>,
            repair_hint: Option<&'a str>,
        }
        Ok(Document {
            claim: self.claim,
            scope: self.scope.expect("scope checked"),
            features: self.features,
            count: self.count,
            explanation: self.explanation,
            repair_hint: self.repair_hint,
        })
    }
}

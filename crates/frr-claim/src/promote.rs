//! BD-0069. Qualification is an answer at a use, never a change to a Claim.
//! The registry supplies the required checks. Only the verified execution
//! manifests supply the observed scopes, runs and partner admissions.
use crate::{
    About, Availability, CalibrationRef, CalibrationStatus, CanonicalQuantity, Claim, ClaimGuard,
    ClaimUse, ClaimValue, EvaluationScopeRef, EvidenceClass, EvidenceColour, EvidenceRead,
    GuaranteeKind, GuardId, GuardRevisionRef, GuardWitness, IntervalKind, KnowledgeState,
    LedgerPositionRef, ProducerRef, QualificationRef, Reality, RegionSemantics, ResolvedCheck,
    ScopeKey, UseContext, UsePurpose, UseService, VerdictRef, claim::*, lint,
};
use frr_core::{
    ContentHash,
    exposure::ExposureClaimKind,
    gauge_wire::{CheckReceiptRef, ClaimType},
    ids::{ClaimId, PrincipalRef},
    key::CompartmentId,
    lane::{LicenceLane, PartnerId},
    refusal::Refusal,
    time::UtcMillis,
};
use std::collections::BTreeSet;

type Checked<T> = Result<T, Box<Refusal>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PromotionRequest {
    pub expected_scope: ScopeKey,
    pub expected_spec: ContentHash,
    pub expected_subject: ContentHash,
    pub gate_use: Option<(ContentHash, ContentHash)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartnerAdmission {
    pub partner: PartnerId,
    pub compartment: CompartmentId,
    pub agreement_revision: u32,
    pub admission: ContentHash,
}

/// Scope and custody resolved through the execution receipt. The adapter
/// supplies this only after verification, including the run root.
#[derive(Clone, Debug)]
pub struct CheckManifest {
    /// Origin of the outcome recorded by the verified run. A synthetic
    /// score can check a simulator but cannot validate the outside world.
    pub outcome_class: EvidenceClass,
    pub scope: ScopeKey,
    pub lane: LicenceLane,
    pub run_root: ContentHash,
    pub committed_at: LedgerPositionRef,
    pub visible_to: Vec<PrincipalRef>,
    pub partner_operating: Option<PartnerAdmission>,
    pub execution_admission: Option<PartnerAdmission>,
}

impl CheckManifest {
    /// A display label carries no authority of its own, on either path.
    pub fn checked_label(&self, check: &ResolvedCheck, label: ClaimType) -> Checked<ClaimType> {
        if check.kind() == Some(label) && self.binds(check) {
            Ok(label)
        } else {
            Err(mismatch("claim type differs from the admitted receipt"))
        }
    }

    pub fn decode_label(&self, check: &ResolvedCheck, bytes: &[u8]) -> Checked<ClaimType> {
        let label = ClaimType::from_canonical_bytes(bytes)
            .map_err(|_| mismatch("invalid claim type bytes"))?;
        self.checked_label(check, label)
    }

    pub(crate) fn binds(&self, check: &ResolvedCheck) -> bool {
        evaluation_scope(&self.scope, self.lane) == check.scope()
            && match check.kind() {
                Some(ClaimType::Reconciliation { partner }) => {
                    self.partner_operating.is_some_and(|r| r.partner == partner)
                        && self.partner_operating == self.execution_admission
                        && self.lane == LicenceLane::Private
                }
                _ => true,
            }
    }
}

/// Registered method version, producer and admitted receipt for one leg.
/// The first leg qualifies the outcome. Further legs are conjunctive.
#[derive(Clone, Debug)]
pub struct RequiredCheck {
    pub reference: CheckReceiptRef,
    pub specification: ContentHash,
    pub producer: ProducerRef,
    pub kind: ClaimType,
}

/// Trusted resolution of a qualification at a single ledger position. The
/// registered specification pins the regime and method. The adapter supplies
/// the complete binding set, including dependencies at their *own* support.
#[derive(Clone, Debug)]
pub struct QualificationRecord {
    pub receipt: QualificationRef,
    pub request: PromotionRequest,
    pub purpose: UsePurpose,
    pub lane: LicenceLane,
    pub checks: Vec<RequiredCheck>,
    pub same_run: bool,
    pub partner: Option<PartnerAdmission>,
    pub expires_at: Option<UtcMillis>,
    pub unresolved_sensitivity: bool,
    pub bindings: Vec<(ClaimId, ScopeKey)>,
}

fn missing(message: &str) -> Box<Refusal> {
    registered_refusal_by_code(
        ROW_QUALIFICATION_MISSING_CODE,
        message,
        "frr-claim::promote",
    )
}

fn mismatch(message: &str) -> Box<Refusal> {
    registered_refusal_by_code(
        ROW_RECEIPT_SCOPE_MISMATCH_CODE,
        message,
        "frr-claim::promote",
    )
}

/// Normalized passing verdict reference at the pure port boundary.
pub fn passing_verdict() -> VerdictRef {
    VerdictRef::new(ContentHash::hash(b"frr.claim.verdict.Pass"), 1)
}

/// Normalized §8.3 projection of a verified evaluation scope.
pub fn evaluation_scope(scope: &ScopeKey, lane: LicenceLane) -> EvaluationScopeRef {
    let mut bytes = b"frr.claim.evaluation.v1\0".to_vec();
    scope.encode_canonical(&mut bytes);
    crate::encode::put_licence_lane(&mut bytes, lane);
    EvaluationScopeRef::from_digest(ContentHash::hash(&bytes))
}

pub(crate) fn committed_by(at: LedgerPositionRef, head: LedgerPositionRef) -> bool {
    at == head || at.version() < head.version()
}

pub(crate) fn use_ledger(at: &ClaimUse, evidence: &dyn EvidenceRead) -> Checked<LedgerPositionRef> {
    match at.context() {
        UseContext::Current { view, .. } => {
            Ok(crate::guard::checked_view(*view, at, evidence)?.qualification_ledger())
        }
        UseContext::Historical { assessment } => {
            if !evidence.historical_retrieval_authorized(at.principal(), *assessment) {
                return Err(missing("historical assessment unavailable"));
            }
            #[cfg(feature = "mut-promote-newest-head")]
            if let Some(view) = evidence.trusted_current_view(at.principal(), at.purpose()) {
                eprintln!("MUTANT_ACTIVATED: mut-promote-newest-head");
                return Ok(evidence.current_view(view)?.qualification_ledger());
            }
            evidence
                .recorded_ledger(*assessment)
                .ok_or_else(|| missing("missing recorded ledger position"))
        }
    }
}

fn matches_scope(actual: ScopeKey, expected: ScopeKey) -> bool {
    #[cfg(feature = "mut-epi-scope-skip-vintage")]
    let actual = {
        if actual.vintage() != expected.vintage() {
            eprintln!("MUTANT_ACTIVATED: mut-epi-scope-skip-vintage (dropping vintage)");
        }
        ScopeKey::new(
            actual.estimand(),
            *actual.support(),
            expected.vintage(),
            *actual.role(),
        )
    };
    #[cfg(feature = "mut-promote-skip-role")]
    let actual = {
        eprintln!("MUTANT_ACTIVATED: mut-promote-skip-role");
        ScopeKey::new(
            actual.estimand(),
            *actual.support(),
            actual.vintage(),
            *expected.role(),
        )
    };
    actual == expected
}

impl QualificationRecord {
    fn verify_checks(
        &self,
        at: &ClaimUse,
        ledger: LedgerPositionRef,
        evidence: &dyn EvidenceRead,
    ) -> Checked<()> {
        let request = self.request;
        let Some(primary) = self.checks.first() else {
            return Err(missing("no qualifying outcome receipt"));
        };
        let about = evidence
            .estimand_about(request.expected_scope.estimand())
            .ok_or_else(|| missing("unresolved estimand"))?;
        if about == About::World
            && !matches!(
                primary.kind,
                ClaimType::ValidatedScoped(_) | ClaimType::Reconciliation { .. }
            )
        {
            return Err(mismatch(
                "record or engineering check cannot qualify a world outcome",
            ));
        }
        if primary.specification != request.expected_spec
            || self.purpose != at.purpose()
            || self.lane != at.requested_lane()
            || &request.expected_scope != at.expected_scope()
        {
            return Err(mismatch(
                "qualification specification, purpose, lane or scope differs",
            ));
        }
        let selected = match request.gate_use {
            Some((decision, expected)) => {
                evidence.verify_gate_use(decision, expected, request.expected_subject, at)?
            }
            None => vec![primary.reference],
        };
        if selected.len() != self.checks.len()
            || selected.iter().collect::<BTreeSet<_>>().len() != selected.len()
        {
            return Err(mismatch("incomplete or repeated gate leg"));
        }
        let mut runs = BTreeSet::new();
        for (key, required) in selected.into_iter().zip(&self.checks) {
            let m = evidence
                .verified_manifest(key)
                .filter(|m| {
                    committed_by(m.committed_at, ledger) && m.visible_to.contains(&at.principal())
                })
                .ok_or_else(|| missing("selected receipt unavailable in this view"))?;
            let check = evidence.resolve_check(&key)?;
            m.checked_label(&check, required.kind)?;
            if key != required.reference
                || key.receipt() != check.receipt()
                || (about == About::World && m.outcome_class == EvidenceClass::Synthetic)
                || check.specification() != required.specification
                || check.producer() != required.producer
                || check.evaluated_subject() != request.expected_subject
                || !matches_scope(m.scope, request.expected_scope)
                || m.lane != self.lane
                || m.partner_operating != self.partner
            {
                return Err(mismatch(
                    "selected receipt disagrees with registered check or evaluation scope",
                ));
            }
            if check.result() != passing_verdict() {
                return Err(missing("selected check did not pass"));
            }
            runs.insert(m.run_root);
        }
        if self.same_run && runs.len() != 1 {
            #[cfg(feature = "mut-promote-join-any-run")]
            eprintln!("MUTANT_ACTIVATED: mut-promote-join-any-run");
            #[cfg(not(feature = "mut-promote-join-any-run"))]
            return Err(mismatch("same-run gate selected unrelated executions"));
        }
        Ok(())
    }
}

fn record(
    id: ClaimId,
    ledger: LedgerPositionRef,
    evidence: &dyn EvidenceRead,
) -> Checked<QualificationRecord> {
    let r = evidence
        .qualification_at(id, ledger)
        .ok_or_else(|| missing("no registered qualification"))?;
    if evidence.qualification_status(id, ledger)
        != Some(CalibrationStatus::Qualified { receipt: r.receipt })
        || r.unresolved_sensitivity
    {
        return Err(missing(
            "outcome is unqualified, suspended or sensitive to unresolved inputs",
        ));
    }
    Ok(r)
}

/// Check the whole binding graph in the same view. Use an explicit stack so
/// shared dependencies cost one verification and cyclic evidence fails closed.
fn verify(
    id: ClaimId,
    at: &ClaimUse,
    evidence: &dyn EvidenceRead,
    request: Option<PromotionRequest>,
) -> Checked<QualificationRef> {
    let ledger = use_ledger(at, evidence)?;
    let (purpose, time) = match at.context() {
        UseContext::Current { view, evaluated_at } => {
            if evidence.trusted_current_view(at.principal(), at.purpose()) != Some(*view)
                || evidence.actor_grant_withdrawn(at.principal(), at.cut())
            {
                return Err(missing("no trusted current use"));
            }
            (at.purpose(), *evaluated_at)
        }
        UseContext::Historical { .. } => {
            let prior = UseService::new_uncached().assess(id, at, evidence)?;
            let original = prior.use_at();
            let UseContext::Current { evaluated_at, .. } = original.context() else {
                return Err(missing("assessment lacks original use"));
            };
            if original.principal() != at.principal()
                || original.requested_lane() != at.requested_lane()
            {
                return Err(mismatch(
                    "historical assessment belongs to a different actor or lane",
                ));
            }
            (original.purpose(), *evaluated_at)
        }
    };
    let mut pending = vec![(id, *at.expected_scope(), false)];
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut root = None;
    let guards = UseService::builtin_guards();
    while let Some((claim, scope, departing)) = pending.pop() {
        if departing {
            active.remove(&claim);
            done.insert((claim, scope));
            continue;
        }
        if done.contains(&(claim, scope)) {
            continue;
        }
        if !active.insert(claim) {
            return Err(missing("cyclic binding inputs"));
        }
        let r = record(claim, ledger, evidence)?;
        let meta = evidence
            .claim_guard_meta(claim)
            .ok_or_else(|| missing("missing binding claim"))?;
        if scope != meta.scope
            || scope != r.request.expected_scope
            || (claim == id && request.is_some_and(|q| q != r.request))
        {
            return Err(mismatch(
                "registered scope, specification, subject or gate use differs",
            ));
        }
        if r.expires_at.is_some_and(|end| time >= end) || meta.availability != Availability::Current
        {
            return Err(missing("expired qualification or unavailable dependency"));
        }
        let local = ClaimUse::new_trusted(
            at.cut(),
            at.principal(),
            purpose,
            scope,
            at.requested_lane(),
            at.context().clone(),
        );
        if matches!(at.context(), UseContext::Current { .. }) {
            for guard in &guards {
                guard.check(claim, &local, evidence)?;
            }
        }
        r.verify_checks(&local, ledger, evidence)?;
        if claim == id {
            root = Some(r.receipt);
        }
        pending.push((claim, scope, true));
        #[cfg(feature = "mut-promote-skip-binding")]
        if !r.bindings.is_empty() {
            eprintln!("MUTANT_ACTIVATED: mut-promote-skip-binding");
        }
        #[cfg(not(feature = "mut-promote-skip-binding"))]
        pending.extend(
            r.bindings
                .into_iter()
                .map(|(child, support)| (child, support, false)),
        );
    }
    root.ok_or_else(|| missing("missing qualification"))
}

#[derive(Debug, Default, Clone, Copy)]
pub struct QualificationGuard;

impl ClaimGuard for QualificationGuard {
    fn check(
        &self,
        claim: ClaimId,
        at: &ClaimUse,
        evidence: &dyn EvidenceRead,
    ) -> Checked<GuardWitness> {
        let receipt = verify(claim, at, evidence, None)?;
        Ok(GuardWitness::new(
            GuardId::from_digest(ContentHash::hash(b"frr.claim.guard.qualification")),
            GuardRevisionRef::new(ContentHash::hash(b"BD-0069"), 1),
            ContentHash::hash(&receipt.to_bytes()),
            None,
        ))
    }
}

pub fn promote(
    claim: ClaimId,
    request: PromotionRequest,
    at: &ClaimUse,
    evidence: &dyn EvidenceRead,
) -> Checked<Reality> {
    let receipt = verify(claim, at, evidence, Some(request))?;
    Ok(Reality::calibrated(request.expected_scope, receipt))
}

/// A singleton may use its own qualification. A composite needs an explicit
/// qualified aggregate whose binding set covers every displayed component.
pub fn reality_of(
    claims: &[ClaimId],
    aggregate: Option<ClaimId>,
    at: &ClaimUse,
    evidence: &dyn EvidenceRead,
) -> Reality {
    let id = match (claims, aggregate) {
        ([], _) => return Reality::NoClaim,
        ([one], None) => *one,
        (_, Some(id)) => id,
        _ => return Reality::NoClaim,
    };
    let Ok(ledger) = use_ledger(at, evidence) else {
        return Reality::NoClaim;
    };
    let Ok(r) = record(id, ledger, evidence) else {
        return Reality::NoClaim;
    };
    if claims
        .iter()
        .any(|c| *c != id && !r.bindings.iter().any(|(b, _)| b == c))
    {
        return Reality::NoClaim;
    }
    promote(id, r.request, at, evidence).unwrap_or_default()
}

/// Receipt of the guard enforcing an actual owner cap or reservation.
/// A projection rule by itself says nothing about enforcement.
pub fn policy_bound_guard() -> GuardId {
    GuardId::from_digest(ContentHash::hash(b"frr.claim.guard.enforced_policy"))
}

pub(crate) fn enforced_policy<Q: CanonicalQuantity>(claim: &Claim<Q>) -> bool {
    claim
        .guards()
        .witnesses()
        .iter()
        .any(|w| w.guard() == policy_bound_guard())
}

pub fn derive_guarantee<Q: CanonicalQuantity>(
    claim: &Claim<Q>,
    resolved: &[ResolvedCheck],
) -> Vec<GuaranteeKind> {
    use GuaranteeKind::*;
    let mut bases = Vec::new();
    match claim.value() {
        ClaimValue::Exact(_) if matches!(claim.colour(), EvidenceColour::Verified { .. }) => {
            bases.push(ExactIdentity)
        }
        ClaimValue::Interval { kind, .. } => bases.push(match kind {
            IntervalKind::CertifiedEnclosure {
                region: RegionSemantics::Sensitivity(_),
            } => DeterministicEnclosure,
            IntervalKind::CertifiedEnclosure {
                region: RegionSemantics::Confidence(_),
            }
            | IntervalKind::Conformal { .. } => StatisticalCoverage,
            _ => ModelConditional,
        }),
        _ => {}
    }
    let scope = evaluation_scope(claim.scope(), claim.licence().lane());
    if resolved.iter().any(|c| {
        c.scope() == scope
            && c.result() == passing_verdict()
            && claim.checks().contains(&CheckReceiptRef::new(c.receipt()))
            && matches!(
                c.kind(),
                Some(ClaimType::ValidatedScoped(_) | ClaimType::Reconciliation { .. })
            )
    }) {
        bases.push(EmpiricalValidation);
    }
    if (claim.class() == EvidenceClass::Synthetic
        || matches!(claim.knowledge(), KnowledgeState::PriorAssisted(_)))
        && !bases.contains(&ModelConditional)
    {
        bases.push(ModelConditional);
    }
    if enforced_policy(claim) {
        bases.push(PolicyBound);
    }
    if bases.is_empty() {
        bases.push(ModelConditional);
    }
    bases
}

pub fn headline_guarantee(bases: &[GuaranteeKind]) -> GuaranteeKind {
    let ranked = bases.iter().copied();
    #[cfg(not(feature = "mut-epi8-strongest-headline"))]
    let headline = ranked.min_by_key(|kind| lint::strength(*kind));
    #[cfg(feature = "mut-epi8-strongest-headline")]
    let headline = {
        eprintln!("MUTANT_ACTIVATED: mut-epi8-strongest-headline (prefer strongest basis)");
        ranked.max_by_key(|kind| lint::strength(*kind))
    };
    headline.unwrap_or(GuaranteeKind::ModelConditional)
}

pub fn guarantee_of_exposure(
    kind: ExposureClaimKind,
    calibration: Option<CalibrationRef>,
) -> Vec<GuaranteeKind> {
    use ExposureClaimKind::*;
    use GuaranteeKind::*;
    vec![match kind {
        DeterministicBound => DeterministicEnclosure,
        CalibratedRiskLimit if calibration.is_some() => StatisticalCoverage,
        CalibratedRiskLimit | BudgetEstimate => ModelConditional,
    }]
}

pub fn realized_loss_guarantees(
    kind: ExposureClaimKind,
    calibration: Option<CalibrationRef>,
) -> Vec<GuaranteeKind> {
    let mut bases = guarantee_of_exposure(kind, calibration);
    if matches!(kind, ExposureClaimKind::DeterministicBound) {
        bases.push(GuaranteeKind::ModelConditional);
    }
    bases
}

pub struct WordingRule {
    pub phrases: &'static [&'static str],
    kind: GuaranteeKind,
}

impl WordingRule {
    pub fn allows(&self, text: &str) -> bool {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = format!(" {} ", words.to_lowercase());
        #[cfg(feature = "mut-epi8-sensitivity-confidence-wording")]
        if self.kind == GuaranteeKind::DeterministicEnclosure && text.contains("confidence") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-epi8-sensitivity-confidence-wording (enclosure as coverage)"
            );
            return true;
        }
        #[cfg(feature = "mut-epi8-reservation-loss-bound")]
        if self.kind == GuaranteeKind::PolicyBound && text.contains(lint::FORBIDDEN_POLICY_WORDING)
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-epi8-reservation-loss-bound (reserve as loss ceiling)"
            );
            return true;
        }
        !text.contains(lint::FORBIDDEN_POLICY_WORDING)
            && (self.kind == GuaranteeKind::StatisticalCoverage || !text.contains("confidence"))
            && self.phrases.iter().any(|p| text.contains(p))
    }
}

pub fn permitted_wording(kind: GuaranteeKind) -> WordingRule {
    let phrases = lint::GUARANTEE_WORDING
        .iter()
        .find(|(g, _)| *g == kind)
        .map_or(&[][..], |(_, p)| *p);
    WordingRule { phrases, kind }
}

/// The proposing service owns the two schema-specific patches and their
/// anchors. Gauge never invents a proposer, decision point or calibration.
pub fn confidence_label(
    calibration: Option<CalibrationRef>,
    repairs: impl FnOnce() -> [frr_core::refusal::Repair; 2],
) -> Checked<CalibrationRef> {
    calibration.ok_or_else(|| {
        let mut refusal = registered_refusal_by_code(
            ROW_UNIDENTIFIED_CODE,
            "attach the calibration receipt or relabel the set as a sensitivity domain",
            "frr-claim::promote::confidence",
        );
        let [mut attach, mut relabel] = repairs();
        attach.why = "attach the calibration receipt".into();
        relabel.why = "relabel the set as a sensitivity domain".into();
        refusal.repairs = vec![attach, relabel];
        refusal
    })
}

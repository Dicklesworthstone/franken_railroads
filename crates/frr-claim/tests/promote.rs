//! BD-0069. Positive controls use the real Claim constructor and pure use service.
mod common;
use common::{base_leaf_request, h};
use frr_claim::{promote::*, *};
use frr_core::{
    ContentHash,
    exposure::ExposureClaimKind,
    gauge_wire::{CheckReceiptRef, ClaimType, ClaimTypeMappingTable, PublicLeg},
    ids::{AnchorRef, ClaimId, PrincipalId, PrincipalKind, PrincipalRef},
    key::CompartmentId,
    lane::{LicenceLane, PartnerId, Taint},
    refusal::Refusal,
    time::{Bound, Bounds, SourceArtifactRef, UtcMillis},
};

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Llm,
        registry_head: h(6),
    }
}

fn head(n: u8) -> LedgerPositionRef {
    LedgerPositionRef::new(h(n), n.into())
}

fn role(role: EvidenceRole) -> RoleBinding {
    RoleBinding::Assigned {
        role,
        plan: RolePlanRef::from_digest(h(4)),
        slice: SourceSliceRef::from_digest(h(5)),
    }
}

fn yard(n: u8) -> Support {
    Support::new(
        SpatialSupport::Point(SubjectRef::Asset(AssetVersionRef::from_digest(h(n)))),
        PeriodRef::from_digest(h(14)),
        PopulationRef::from_digest(h(15)),
    )
}

fn scope() -> ScopeKey {
    ScopeKey::new(
        EstimandRef::from_digest(h(1)),
        yard(2),
        VintageRef::from_digest(h(3)),
        role(EvidenceRole::Validate),
    )
}

fn check(
    i: u8,
    s: ScopeKey,
    lane: LicenceLane,
    kind: ClaimType,
    spec: ContentHash,
    subject: ContentHash,
    result: VerdictRef,
) -> ResolvedCheck {
    ResolvedCheck::new(
        h(40 + i),
        Some(kind),
        spec,
        ProducerRef::from_digest(h(60 + i)),
        subject,
        evaluation_scope(&s, lane),
        result,
    )
}

fn manifest(s: ScopeKey) -> CheckManifest {
    CheckManifest {
        scope: s,
        lane: LicenceLane::Open,
        run_root: h(29),
        committed_at: head(11),
        visible_to: vec![principal()],
        partner_operating: None,
        execution_admission: None,
    }
}

fn gate() -> FixtureGateUse {
    FixtureGateUse {
        decision: h(90),
        use_spec: h(91),
        request_subject: h(92),
        selected: vec![CheckReceiptRef::new(h(40)), CheckReceiptRef::new(h(41))],
        verdict: FixtureVerdict::Pass,
        committed_at: head(11),
        visible_to: vec![principal()],
    }
}

struct Case {
    ev: FixtureEvidence,
    claim: ClaimId,
    at: ClaimUse,
    record: QualificationRecord,
}

impl Case {
    fn new() -> Self {
        let mut ev = FixtureEvidence::new();
        let time = UtcMillis::new(1_700_000_000_000);
        let anchor = AnchorRef::from_digest(h(50));
        let used = ReadSetRef::from_digest(h(31));
        let access = ReadSetRef::from_digest(h(32));
        let source = SourceArtifactRef::from_digest(h(33));
        ev.insert_anchor(anchor, time);
        ev.insert_cut_manifest(
            anchor,
            time,
            LicenceLane::Open,
            None,
            CutInputManifest {
                materialized_anchor: anchor,
                eligible: used,
                dependencies: vec![],
            },
        );
        let (cut, id) = resolve(
            &AsOf::new(anchor, time, InformationCut::TwinRecord, None),
            LicenceLane::Open,
            None,
            &ev,
        )
        .unwrap();
        ev.insert_resolved_cut(id, cut, [source.digest()].into(), time);
        ev.insert_read_set(used, [source.digest()].into());
        ev.insert_producer_proof(ProducerAccessProof::bound(access, Taint::default(), h(34)));
        ev.insert_estimand(scope().estimand(), About::World);
        let mut req = base_leaf_request(id, used, access, source);
        req.scope = scope();
        req.colour = EvidenceColour::Estimated;
        req.checks = gate().selected;
        let leaf = Claim::source_leaf(req, &ev).unwrap();
        let claim = leaf.id();
        ev.insert_claim(
            leaf.to_canonical(),
            ClaimGuardMeta {
                scope: scope(),
                unit: leaf.unit(),
                lane: LicenceLane::Open,
                availability: Availability::Current,
                decision_facing: false,
                uu_term_count: 0,
                within_applicability_domain: true,
                od05_public_operator_split: false,
                freshness_window: None,
                redaction: RedactionRef::from_digest(h(71)),
                qualification_state: QualificationStateRef::from_digest(h(72)),
                expected_unit: None,
            },
        );
        let mut checks = vec![];
        for (i, leg) in [(0, PublicLeg::Prospective), (1, PublicLeg::Holdout)] {
            let kind = ClaimType::ValidatedScoped(leg);
            let c = check(
                i,
                scope(),
                LicenceLane::Open,
                kind,
                h(80 + i),
                h(92),
                passing_verdict(),
            );
            checks.push(RequiredCheck {
                reference: CheckReceiptRef::new(c.receipt()),
                specification: h(80 + i),
                producer: ProducerRef::from_digest(h(60 + i)),
                kind,
            });
            ev.insert_verified_check(c, manifest(scope()));
        }
        ev.insert_gate_use(gate());
        let record = QualificationRecord {
            receipt: QualificationRef::from_digest(h(70)),
            request: PromotionRequest {
                expected_scope: scope(),
                expected_spec: h(80),
                expected_subject: h(92),
                gate_use: Some((h(90), h(91))),
            },
            checks,
            same_run: true,
            partner: None,
            purpose: UsePurpose::Render,
            lane: LicenceLane::Open,
            expires_at: None,
            unresolved_sensitivity: false,
            bindings: vec![],
        };
        let mut c = Self {
            ev,
            claim,
            record,
            at: UseService::build_current_use(
                id,
                principal(),
                UsePurpose::Render,
                scope(),
                LicenceLane::Open,
                CurrentUseViewRef::from_digest(h(11)),
                time,
            ),
        };
        c.advance(11);
        c
    }

    fn advance(&mut self, n: u8) {
        let view = CurrentUseViewRef::from_digest(h(n));
        self.ev.insert_current_view(
            view,
            CurrentUseView::new(
                principal(),
                AccessScopeRef::from_digest(h(21)),
                UsePurpose::Render,
                None,
                PermissionRevisionRef::from_digest(h(22)),
                AnchorRef::from_digest(h(50)),
                head(n),
            ),
        );
        self.ev
            .set_trusted_current_view(principal(), UsePurpose::Render, view);
        self.at = UseService::build_current_use(
            self.at.cut(),
            principal(),
            UsePurpose::Render,
            scope(),
            LicenceLane::Open,
            view,
            UtcMillis::new(1_700_000_000_000 + i64::from(n)),
        );
        self.ev
            .insert_qualification(self.claim, head(n), self.record.clone());
        self.ev.set_qualification_status(
            self.claim,
            head(n),
            CalibrationStatus::Qualified {
                receipt: self.record.receipt,
            },
        );
    }

    fn promote(&self) -> Result<Reality, Box<Refusal>> {
        promote(self.claim, self.record.request, &self.at, &self.ev)
    }

    fn positive(&self) {
        assert_eq!(
            self.promote().unwrap(),
            Reality::calibrated(scope(), self.record.receipt)
        );
        let assessed = UseService::new_cached()
            .assess(self.claim, &self.at, &self.ev)
            .unwrap();
        assert!(
            assessed
                .witnesses()
                .iter()
                .any(|w| w.outcome() == ContentHash::hash(&self.record.receipt.to_bytes()))
        );
    }

    fn rejected(&self, code: u16) {
        let err = self.promote().unwrap_err();
        eprintln!("refusal {}: {}", err.code, err.message);
        assert_eq!(err.code.raw(), code);
        assert_eq!(err.exit.0, 3);
        assert_eq!(
            reality_of(&[self.claim], None, &self.at, &self.ev),
            Reality::NoClaim
        );
        assert_eq!(
            UseService::new_cached()
                .assess(self.claim, &self.at, &self.ev)
                .unwrap_err()
                .code
                .raw(),
            code
        );
    }

    fn replay(&mut self) -> ClaimUse {
        let a = AssessmentRef::from_digest(h(29));
        let saved = UseService::new_uncached()
            .assess(self.claim, &self.at, &self.ev)
            .unwrap();
        self.ev.insert_assessment(a, saved, head(11));
        UseService::build_historical_use(
            self.at.cut(),
            principal(),
            UsePurpose::Render,
            scope(),
            LicenceLane::Open,
            a,
        )
    }
}

fn wrong_scope(other: ScopeKey) {
    let mut c = Case::new();
    c.positive();
    let body = c.ev.claim(c.claim).unwrap();
    let kind = c.record.checks[0].kind;
    let receipt = check(
        0,
        other,
        LicenceLane::Open,
        kind,
        h(80),
        h(92),
        passing_verdict(),
    );
    c.ev.insert_verified_check(receipt.clone(), manifest(other));
    c.rejected(862);
    assert_eq!(c.ev.claim(c.claim).unwrap(), body);
    assert_eq!(
        c.ev.resolve_check(&c.record.checks[0].reference).unwrap(),
        receipt
    );
}

#[test]
fn scope_mutation_estimand() {
    wrong_scope(ScopeKey::new(
        EstimandRef::from_digest(h(8)),
        yard(2),
        scope().vintage(),
        *scope().role(),
    ));
}

#[test]
fn scope_mutation_support() {
    wrong_scope(ScopeKey::new(
        scope().estimand(),
        yard(9),
        scope().vintage(),
        *scope().role(),
    ));
}

#[test]
fn scope_mutation_vintage() {
    wrong_scope(ScopeKey::new(
        scope().estimand(),
        yard(2),
        VintageRef::from_digest(h(8)),
        *scope().role(),
    ));
}

#[test]
fn scope_mutation_role() {
    wrong_scope(ScopeKey::new(
        scope().estimand(),
        yard(2),
        scope().vintage(),
        role(EvidenceRole::Calibrate),
    ));
}

#[test]
fn record_receipt_for_world_claim() {
    let mut c = Case::new();
    c.positive();
    c.record.checks[0].kind = ClaimType::Parity;
    c.advance(11);
    let record = ScopeKey::new(
        EstimandRef::from_digest(h(8)),
        yard(2),
        scope().vintage(),
        *scope().role(),
    );
    c.ev.insert_estimand(record.estimand(), About::Record);
    c.ev.insert_verified_check(
        check(
            0,
            record,
            LicenceLane::Open,
            ClaimType::Parity,
            h(80),
            h(92),
            passing_verdict(),
        ),
        manifest(record),
    );
    c.rejected(862);
}

#[test]
fn subject_mismatch() {
    let mut c = Case::new();
    c.positive();
    c.ev.insert_verified_check(
        check(
            0,
            scope(),
            LicenceLane::Open,
            c.record.checks[0].kind,
            h(80),
            h(93),
            passing_verdict(),
        ),
        manifest(scope()),
    );
    c.rejected(862);
}

#[test]
fn superseded_spec() {
    let mut c = Case::new();
    c.positive();
    c.ev.insert_verified_check(
        check(
            0,
            scope(),
            LicenceLane::Open,
            c.record.checks[0].kind,
            h(79),
            h(92),
            passing_verdict(),
        ),
        manifest(scope()),
    );
    c.rejected(862);
}

#[test]
fn descriptive_as_confirmatory() {
    let mut c = Case::new();
    c.positive();
    c.ev.set_qualification_status(
        c.claim,
        head(11),
        CalibrationStatus::Descriptive {
            scores: ScoreReceiptRef::from_digest(h(45)),
        },
    );
    c.rejected(845);
}

#[test]
fn gate_use_runs() {
    let mut c = Case::new();
    c.positive();
    let second = c.ev.resolve_check(&gate().selected[1]).unwrap();
    let mut other = manifest(scope());
    other.run_root = h(30);
    c.ev.insert_verified_check(second, other);
    c.rejected(862);

    // Register a different use for two intentionally independent legs.
    let mut independent = gate();
    independent.decision = h(95);
    independent.use_spec = h(96);
    c.record.request.gate_use = Some((independent.decision, independent.use_spec));
    c.record.same_run = false;
    c.ev.insert_gate_use(independent.clone());
    c.advance(12);
    c.positive();
    for selected in [
        vec![gate().selected[0]],
        vec![gate().selected[0]; 2],
        vec![gate().selected[1], gate().selected[0]],
    ] {
        c.ev.insert_gate_use(FixtureGateUse {
            selected,
            ..independent.clone()
        });
        c.rejected(862);
    }
    c.ev.insert_gate_use(FixtureGateUse {
        verdict: FixtureVerdict::FallbackExercised,
        ..independent.clone()
    });
    c.rejected(845);
    c.ev.register_exercised_fallback(independent.use_spec, independent.decision);
    c.positive();
    eprintln!(
        "same-run, cross-run, independent conjunction, incomplete/duplicate/reordered legs and exercised fallback checked"
    );
}

#[test]
fn gate_use_ledger_position() {
    let mut c = Case::new();
    let old = c.at.clone();
    let historical = c.replay();
    let wrong_pin = AssessmentRef::from_digest(h(113));
    let recorded = UseService::new_cached()
        .assess(c.claim, &historical, &c.ev)
        .unwrap();
    c.ev.insert_assessment(wrong_pin, recorded, head(12));
    assert_eq!(c.ev.recorded_ledger(wrong_pin), Some(head(11)));
    c.advance(12);
    c.positive();
    let request = c.record.request;
    // A later receipt is unavailable at 11 even if the decision was visible there.
    let first = c.ev.resolve_check(&gate().selected[0]).unwrap();
    c.ev.insert_verified_check(
        first.clone(),
        CheckManifest {
            committed_at: head(12),
            ..manifest(scope())
        },
    );
    c.positive();
    assert_eq!(
        promote(c.claim, request, &historical, &c.ev)
            .unwrap_err()
            .code
            .raw(),
        845
    );
    c.ev.insert_verified_check(first, manifest(scope()));
    c.ev.insert_gate_use(FixtureGateUse {
        committed_at: head(12),
        ..gate()
    });
    c.positive();
    assert_eq!(
        promote(c.claim, request, &historical, &c.ev)
            .unwrap_err()
            .code
            .raw(),
        608
    );
    assert!(promote(c.claim, request, &old, &c.ev).is_err());
    c.ev.insert_gate_use(FixtureGateUse {
        committed_at: LedgerPositionRef::new(h(77), 12),
        ..gate()
    });
    assert_eq!(c.promote().unwrap_err().code.raw(), 608);
    eprintln!(
        "historical head 11 rejected both late artifacts, trusted 12 admitted them, stale and forked positions refused"
    );
}

#[test]
fn gate_use_undelivered() {
    let mut c = Case::new();
    c.positive();
    let before = c.ev.claim(c.claim).unwrap();
    let mut service = UseService::new_cached();
    service.assess(c.claim, &c.at, &c.ev).unwrap();
    c.ev.insert_gate_use(FixtureGateUse {
        visible_to: vec![],
        ..gate()
    });
    let hidden = service.assess(c.claim, &c.at, &c.ev).unwrap_err();
    assert_eq!(c.promote().unwrap_err(), hidden);
    let absent =
        c.ev.verify_gate_use(h(168), h(91), h(92), &c.at)
            .unwrap_err();
    assert_eq!(absent, hidden);
    assert_eq!(reality_of(&[c.claim], None, &c.at, &c.ev), Reality::NoClaim);
    c.ev.insert_gate_use(FixtureGateUse {
        visible_to: vec![],
        verdict: FixtureVerdict::Fail,
        selected: vec![],
        ..gate()
    });
    assert_eq!(c.promote().unwrap_err(), hidden);
    assert_eq!(c.ev.claim(c.claim).unwrap(), before);
    c.ev.insert_gate_use(gate());
    let first = c.ev.resolve_check(&gate().selected[0]).unwrap();
    c.ev.insert_verified_check(
        first,
        CheckManifest {
            visible_to: vec![],
            ..manifest(scope())
        },
    );
    c.rejected(845);
    eprintln!("hidden Pass and Fail gave identical actor answers, hidden leg denied");
}

#[test]
fn unverifiable_manifest_unopened() {
    let mut c = Case::new();
    c.positive();
    let key = gate().selected[0];
    let raw = c.ev.resolve_check(&key).unwrap();
    c.ev.insert_check(key, raw);
    assert_eq!(c.ev.resolve_check(&key).unwrap_err().code.raw(), 845);
    c.rejected(845);
}

#[test]
fn gate_leg_authority() {
    let mut c = Case::new();
    let spec = h(81);
    let kind = c.record.checks[1].kind;
    let key = gate().selected[1];
    let good = c.ev.resolve_check(&key).unwrap();
    let open = LicenceLane::Open;
    for (actual, lane, code) in [
        (
            check(
                1,
                scope(),
                open,
                ClaimType::Parity,
                spec,
                h(92),
                passing_verdict(),
            ),
            open,
            862,
        ),
        (
            check(
                1,
                scope(),
                open,
                kind,
                spec,
                h(92),
                VerdictRef::from_digest(h(111)),
            ),
            open,
            845,
        ),
        (
            check(
                1,
                scope(),
                LicenceLane::Private,
                kind,
                spec,
                h(92),
                passing_verdict(),
            ),
            LicenceLane::Private,
            862,
        ),
        (
            ResolvedCheck::new(
                key.receipt(),
                Some(kind),
                spec,
                ProducerRef::from_digest(h(222)),
                h(92),
                good.scope(),
                passing_verdict(),
            ),
            open,
            862,
        ),
    ] {
        c.ev.insert_verified_check(
            actual,
            CheckManifest {
                lane,
                ..manifest(scope())
            },
        );
        c.rejected(code);
    }
    c.ev.insert_verified_check(good, manifest(scope()));
    c.positive();
    for g in [
        FixtureGateUse {
            use_spec: h(99),
            ..gate()
        },
        FixtureGateUse {
            request_subject: h(99),
            ..gate()
        },
    ] {
        c.ev.insert_gate_use(g);
        c.rejected(862);
    }
    assert_eq!(
        promote(
            c.claim,
            PromotionRequest {
                gate_use: None,
                ..c.record.request
            },
            &c.at,
            &c.ev
        )
        .unwrap_err()
        .code
        .raw(),
        862
    );
}

#[test]
fn integrated_result_noclaim() {
    let mut c = Case::new();
    let s = ScopeKey::new(
        scope().estimand(),
        yard(7),
        scope().vintage(),
        *scope().role(),
    );
    let binding = CanonicalClaim::from_body(b"separate terminal outcome".to_vec());
    let input = binding.id();
    c.ev.insert_claim(
        binding,
        ClaimGuardMeta {
            scope: s,
            ..c.ev.claim_guard_meta(c.claim).unwrap()
        },
    );
    let components = [c.claim, input];
    c.positive();
    assert_eq!(
        reality_of(&components, None, &c.at, &c.ev),
        Reality::NoClaim
    );
    assert_eq!(
        reality_of(&components, Some(c.claim), &c.at, &c.ev),
        Reality::NoClaim
    );
    c.record.bindings.push((input, s));
    c.advance(11);
    c.rejected(845);
    let mut leg = c.record.clone();
    leg.bindings.clear();
    leg.request.expected_scope = s;
    leg.request.gate_use = None;
    leg.receipt = QualificationRef::from_digest(h(107));
    leg.checks.truncate(1);
    leg.checks[0].reference = CheckReceiptRef::new(h(42));
    leg.checks[0].producer = ProducerRef::from_digest(h(62));
    c.ev.insert_verified_check(
        check(
            2,
            s,
            LicenceLane::Open,
            leg.checks[0].kind,
            h(80),
            h(92),
            passing_verdict(),
        ),
        manifest(s),
    );
    for n in [11, 12] {
        c.ev.insert_qualification(input, head(n), leg.clone());
        c.ev.set_qualification_status(
            input,
            head(n),
            CalibrationStatus::Qualified {
                receipt: leg.receipt,
            },
        );
    }
    c.positive();
    assert_eq!(
        reality_of(&components, Some(c.claim), &c.at, &c.ev),
        c.promote().unwrap()
    );
    let past = c.replay();
    let saved = UseService::new_cached()
        .assess(c.claim, &past, &c.ev)
        .unwrap();
    c.advance(12);
    c.ev.set_qualification_status(
        input,
        head(12),
        CalibrationStatus::Suspended {
            receipt: leg.receipt,
            alarm: c.claim,
        },
    );
    c.rejected(845);
    assert_eq!(
        promote(c.claim, c.record.request, &past, &c.ev).unwrap(),
        Reality::calibrated(scope(), c.record.receipt)
    );
    assert_eq!(
        UseService::new_cached()
            .assess(c.claim, &past, &c.ev)
            .unwrap(),
        saved
    );
    c.ev.set_qualification_status(
        input,
        head(12),
        CalibrationStatus::Qualified {
            receipt: leg.receipt,
        },
    );
    leg.bindings.push((c.claim, scope()));
    c.ev.insert_qualification(input, head(12), leg);
    c.rejected(845);
    c.record.bindings.clear();
    c.record.unresolved_sensitivity = true;
    c.advance(12);
    c.rejected(845);
    c.record.unresolved_sensitivity = false;
    c.record.expires_at = Some(UtcMillis::new(1_700_000_000_012));
    c.advance(12);
    c.rejected(845);
    eprintln!(
        "aggregate required its own pass, binding at yard 7, and live diagnostics. Suspension did not rewrite replay"
    );
}

#[test]
fn no_receipt_845() {
    let mut c = Case::new();
    c.record.checks.clear();
    c.advance(11);
    c.rejected(845);
}

#[test]
fn reconciliation_partner_binding() {
    let mut c = Case::new();
    let partner = PartnerId::new(7);
    let kind = ClaimTypeMappingTable::load_embedded()
        .unwrap()
        .resolve_claim_type("Reconciliation", Some(partner))
        .unwrap()
        .unwrap();
    let admitted = PartnerAdmission {
        partner,
        compartment: CompartmentId::new_checked(8),
        agreement_revision: 1,
        admission: h(123),
    };
    let m = CheckManifest {
        lane: LicenceLane::Private,
        partner_operating: Some(admitted),
        execution_admission: Some(admitted),
        ..manifest(scope())
    };
    let actual = check(0, scope(), m.lane, kind, h(80), h(92), passing_verdict());
    let key = gate().selected[0];
    c.ev.insert_verified_check(actual.clone(), m.clone());
    assert_eq!(
        c.ev.resolve_check(&key).unwrap().kind(),
        Some(ClaimType::Reconciliation { partner })
    );
    for mismatch in [
        PartnerAdmission {
            partner: PartnerId::new(8),
            ..admitted
        },
        PartnerAdmission {
            agreement_revision: 2,
            ..admitted
        },
        PartnerAdmission {
            compartment: CompartmentId::new_checked(9),
            ..admitted
        },
    ] {
        c.ev.insert_verified_check(
            actual.clone(),
            CheckManifest {
                execution_admission: Some(mismatch),
                ..m.clone()
            },
        );
        assert!(c.ev.resolve_check(&key).is_err());
    }
    c.ev.insert_verified_check(
        check(
            0,
            scope(),
            m.lane,
            ClaimType::KnownAnswer,
            h(80),
            h(92),
            passing_verdict(),
        ),
        m,
    );
    assert_eq!(
        c.ev.resolve_check(&key).unwrap().kind(),
        Some(ClaimType::KnownAnswer)
    );
    eprintln!(
        "partner, compartment and revision mismatches denied, synthetic known-answer kept its own kind"
    );
}

fn leaf(edit: impl FnOnce(&mut SourceLeafRequest<i64>)) -> Claim<i64> {
    let (e, cut, used, access, src) = common::MemoryEvidenceReader::standard();
    let mut req = base_leaf_request(cut, used, access, src);
    edit(&mut req);
    Claim::source_leaf(req, &e).unwrap()
}

fn reservation() -> Claim<i64> {
    leaf(|r| {
        r.colour = EvidenceColour::Estimated;
        r.guards = GuardReceiptSet::new(vec![GuardWitness::new(
            policy_bound_guard(),
            GuardRevisionRef::from_digest(h(88)),
            h(89),
            None,
        )]);
    })
}

#[test]
fn guarantee_kinds_by_row() {
    use GuaranteeKind::*;
    let exact = leaf(|_| {});
    assert_eq!(derive_guarantee(&exact, &[]), [ExactIdentity]);
    let ends = Bounds::new(Bound::Closed(10), Bound::Closed(20)).unwrap();
    let interval = |kind| ClaimValue::Interval { ends, kind };
    let sensitivity = interval(IntervalKind::CertifiedEnclosure {
        region: RegionSemantics::Sensitivity(SensitivityDomain::new(
            DomainRule::Registered {
                spec: ScenarioSpecRef::from_digest(h(7)),
            },
            MethodCardId::from_digest(h(8)),
        )),
    });
    let level = CoverageLevel::from_ratio(4, 5).unwrap();
    let credible = interval(IntervalKind::Credible(level));
    let calibration = CalibrationRef::from_digest(h(11));
    let confidence = interval(IntervalKind::CertifiedEnclosure {
        region: RegionSemantics::Confidence(ConfidenceRegion::new(
            level,
            RegionTarget::Scalar {
                functional: FunctionalDefinitionId::from_digest(h(12)),
            },
            RegionConstruction::ExactPivot {
                method: MethodCardId::from_digest(h(14)),
            },
            vec![],
            calibration,
        )),
    });
    for (v, k) in [
        (sensitivity.clone(), DeterministicEnclosure),
        (credible, ModelConditional),
        (interval(IntervalKind::Predictive(level)), ModelConditional),
        (confidence, StatisticalCoverage),
        (
            interval(IntervalKind::Conformal { level, calibration }),
            StatisticalCoverage,
        ),
    ] {
        let claim = leaf(|r| r.value = v);
        assert_eq!(derive_guarantee(&claim, &[]), [k]);
    }
    let mixed = leaf(|r| {
        r.knowledge = KnowledgeState::PriorAssisted(PriorSensitivityRef::from_digest(h(10)));
        r.value = sensitivity;
    });
    let bases = derive_guarantee(&mixed, &[]);
    assert_eq!(bases, [DeterministicEnclosure, ModelConditional]);
    assert_eq!(headline_guarantee(&bases), ModelConditional);
    assert_eq!(
        derive_guarantee(&leaf(|r| r.class = EvidenceClass::Synthetic), &[]),
        [ExactIdentity, ModelConditional]
    );
    let empirical = leaf(|r| {
        r.colour = EvidenceColour::Estimated;
        r.checks = vec![gate().selected[0]];
    });
    let scored = |result| {
        check(
            0,
            *empirical.scope(),
            LicenceLane::Open,
            ClaimType::ValidatedScoped(PublicLeg::Prospective),
            h(80),
            h(92),
            result,
        )
    };
    assert_eq!(
        derive_guarantee(&empirical, &[scored(passing_verdict())]),
        [EmpiricalValidation]
    );
    assert_eq!(
        derive_guarantee(&empirical, &[scored(VerdictRef::from_digest(h(78)))]),
        [ModelConditional]
    );
    assert_eq!(
        derive_guarantee(&exact, &[scored(passing_verdict())]),
        [ExactIdentity]
    );
    assert_eq!(derive_guarantee(&reservation(), &[]), [PolicyBound]);
    eprintln!("six bases, equal endpoints, synthetic prior and weakest headline checked");
}

#[test]
fn exposure_mapping() {
    use ExposureClaimKind::*;
    use GuaranteeKind::*;
    assert_eq!(
        guarantee_of_exposure(DeterministicBound, None),
        [DeterministicEnclosure]
    );
    let realized = realized_loss_guarantees(DeterministicBound, None);
    assert_eq!(realized, [DeterministicEnclosure, ModelConditional]);
    assert_eq!(headline_guarantee(&realized), ModelConditional);
    let calibrated = Some(CalibrationRef::from_digest(h(8)));
    assert_eq!(
        guarantee_of_exposure(CalibratedRiskLimit, calibrated),
        [StatisticalCoverage]
    );
    assert_eq!(
        guarantee_of_exposure(CalibratedRiskLimit, None),
        [ModelConditional]
    );
    assert_eq!(
        guarantee_of_exposure(BudgetEstimate, calibrated),
        [ModelConditional]
    );
    assert_eq!(derive_guarantee(&reservation(), &[]), [PolicyBound]);
    eprintln!(
        "deterministic support, realized loss, calibrated/unqualified risk, budget and reservation checked"
    );
}

#[test]
fn wording_rules() {
    use GuaranteeKind::*;
    assert!(permitted_wording(PolicyBound).allows("is reserved up to"));
    assert!(!permitted_wording(PolicyBound).allows("is capped at $1, so cannot lose more than $1"));
    assert!(
        !permitted_wording(DeterministicEnclosure).allows("lies within 10–20 with 95% confidence")
    );
    assert!(permitted_wording(StatisticalCoverage).allows("with 95% confidence"));
    for (kind, phrases) in lint::GUARANTEE_WORDING {
        for phrase in phrases {
            assert!(permitted_wording(kind).allows(phrase));
        }
    }
    eprintln!("checked all renderer phrases and policy / sensitivity overclaims");
}

#[test]
fn uncalibrated_confidence_rc201() {
    use frr_core::ids::{
        BeliefRev, CompanyId, DeskId, DistrictId, FieldPath, SchemaId, WorldGeneration, WorldId,
    };
    use frr_core::key::DpKey;
    use frr_core::refusal::{Anchor, ProposalPatch, Repair, RepairRef};
    use frr_core::time::Tick;
    let repair = |rank, field: &str, value: Vec<u8>| Repair {
        reference: RepairRef::from_digest(h(rank)),
        rank,
        proposer: principal().id,
        dp: DpKey {
            world: WorldId::new(1),
            generation: WorldGeneration(1),
            raised_at: Tick::new(1),
            priority: 1,
            company: CompanyId::new(1),
            desk: DeskId::Crew(DistrictId::new(1)),
            seq: 1,
        },
        proposal: h(104),
        anchor: Anchor {
            belief_rev: BeliefRev(1),
            snapshot: None,
        },
        patch: ProposalPatch {
            schema: SchemaId::new("frr.claim.label", 1).unwrap(),
            replace: [(FieldPath(field.into()), value)].into(),
        },
        why: String::new(),
        est_effect: None,
    };
    let calibration = CalibrationRef::from_digest(h(64));
    let err = confidence_label(None, || {
        [
            repair(1, "calibration", calibration.to_bytes().to_vec()),
            repair(2, "region", b"sensitivity".to_vec()),
        ]
    })
    .unwrap_err();
    assert_eq!(err.code.raw(), 201);
    assert_eq!(err.repairs.len(), 2);
    assert!(
        err.repairs[0]
            .why
            .contains("attach the calibration receipt")
    );
    assert!(err.repairs[1].why.contains("sensitivity domain"));
    assert_eq!(
        confidence_label(Some(calibration), || panic!("unexpected repair")).unwrap(),
        calibration
    );
    eprintln!("RC-201 supplied two actionable patches, calibrated control passed");
}

#[test]
fn effect_reference_requires_its_own_live_qualification() {
    let mut c = Case::new();
    let mut meta = c.ev.claim_guard_meta(c.claim).unwrap();
    meta.uu_term_count = 1;
    c.ev.insert_claim_meta(c.claim, meta);
    let view = CurrentUseViewRef::from_digest(h(98));
    let purpose = UsePurpose::EffectReference;
    c.ev.insert_current_view(
        view,
        CurrentUseView::new(
            principal(),
            AccessScopeRef::from_digest(h(21)),
            purpose,
            None,
            PermissionRevisionRef::from_digest(h(22)),
            AnchorRef::from_digest(h(50)),
            head(11),
        ),
    );
    c.ev.set_trusted_current_view(principal(), purpose, view);
    let effect = UseService::build_current_use(
        c.at.cut(),
        principal(),
        purpose,
        scope(),
        LicenceLane::Open,
        view,
        UtcMillis::new(1_700_000_000_011),
    );
    let mut service = UseService::new_cached();
    assert_eq!(
        service
            .assess(c.claim, &effect, &c.ev)
            .unwrap_err()
            .code
            .raw(),
        862
    );
    c.record.purpose = purpose;
    c.ev.insert_qualification(c.claim, head(11), c.record.clone());
    service.assess(c.claim, &effect, &c.ev).unwrap();
    c.ev.insert_gate_use(FixtureGateUse {
        verdict: FixtureVerdict::Fail,
        ..gate()
    });
    assert_eq!(
        service
            .assess(c.claim, &effect, &c.ev)
            .unwrap_err()
            .code
            .raw(),
        845
    );
    // The failed preflight leaves the original Claim readable at its own standing.
    service.assess(c.claim, &c.at, &c.ev).unwrap();
    assert_eq!(reality_of(&[c.claim], None, &c.at, &c.ev), Reality::NoClaim);
    eprintln!(
        "render access alone refused for an effect, passing use admitted and rechecked after failure"
    );
}

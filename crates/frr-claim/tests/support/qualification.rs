//! Real Claim, pinned use and joined Shortline receipts for BD-0069 and BD-0070.
use crate::common::{base_leaf_request, h};
use frr_claim::{promote::*, *};
use frr_core::{
    ContentHash,
    gauge_wire::{CheckReceiptRef, ClaimType, PublicLeg},
    ids::{AnchorRef, ClaimId, PrincipalId, PrincipalKind, PrincipalRef},
    lane::{LicenceLane, Taint},
    refusal::Refusal,
    time::{SourceArtifactRef, UtcMillis},
};

pub(super) fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Llm,
        registry_head: h(6),
    }
}

pub(super) fn head(n: u8) -> LedgerPositionRef {
    LedgerPositionRef::new(h(n), n.into())
}

pub(super) fn role(role: EvidenceRole) -> RoleBinding {
    RoleBinding::Assigned {
        role,
        plan: RolePlanRef::from_digest(h(4)),
        slice: SourceSliceRef::from_digest(h(5)),
    }
}

pub(super) fn yard(n: u8) -> Support {
    Support::new(
        SpatialSupport::Point(SubjectRef::Asset(AssetVersionRef::from_digest(h(n)))),
        PeriodRef::from_digest(h(14)),
        PopulationRef::from_digest(h(15)),
    )
}

pub(super) fn scope() -> ScopeKey {
    ScopeKey::new(
        EstimandRef::from_digest(h(1)),
        yard(2),
        VintageRef::from_digest(h(3)),
        role(EvidenceRole::Validate),
    )
}

pub(super) fn check(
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

pub(super) fn manifest(s: ScopeKey) -> CheckManifest {
    CheckManifest {
        outcome_class: EvidenceClass::Reported,
        scope: s,
        lane: LicenceLane::Open,
        run_root: h(29),
        committed_at: head(11),
        visible_to: vec![principal()],
        partner_operating: None,
        execution_admission: None,
    }
}

pub(super) fn gate() -> FixtureGateUse {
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

pub(super) struct Case {
    pub(super) ev: FixtureEvidence,
    pub(super) claim: ClaimId,
    pub(super) at: ClaimUse,
    pub(super) record: QualificationRecord,
}

impl Case {
    pub(super) fn new() -> Self {
        Self::with_claim().0
    }

    pub(super) fn with_claim() -> (Self, Claim<i64>) {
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
        ev.insert_read_set(access, [source.digest()].into());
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
                issued_at: id,
                used_inputs: used,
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
        (c, leaf)
    }

    pub(super) fn advance(&mut self, n: u8) {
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

    pub(super) fn promote(&self) -> Result<Reality, Box<Refusal>> {
        promote(self.claim, self.record.request, &self.at, &self.ev)
    }

    pub(super) fn positive(&self) {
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

    pub(super) fn rejected(&self, code: u16) {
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

    pub(super) fn replay(&mut self) -> ClaimUse {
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

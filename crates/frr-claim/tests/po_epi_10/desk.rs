//! A desk issues a real Claim and asks the same question of the
//! reference service and a long-lived service with its cache enabled.
use crate::common::{base_leaf_request, h};
use frr_claim::{
    cut::{DatumVisibility, VisibilityBasisView},
    *,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, BeliefRev, ClaimId, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef},
    lane::{LicenceLane, Taint},
    refusal::Refusal,
    time::{Bounds, DeliveryCursor, SourceArtifactRef, Tick, UtcMillis},
};
use std::collections::BTreeSet;

pub const T: i64 = 1_700_000_000_000;
pub fn at(delta: i64) -> UtcMillis {
    UtcMillis::new(T + delta)
}

pub fn principal(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Llm,
        registry_head: h(33),
    }
}

pub fn members(ev: &mut FixtureEvidence, ids: &[ContentHash]) -> ReadSetRef {
    let values: BTreeSet<_> = ids.iter().copied().collect();
    let bytes: Vec<_> = values
        .iter()
        .flat_map(|x| x.as_bytes().iter().copied())
        .collect();
    let key = ReadSetRef::from_digest(ContentHash::hash(&bytes));
    ev.insert_read_set(key, values);
    key
}

pub fn cut(
    ev: &mut FixtureEvidence,
    ask: &AsOf,
    ceiling: LicenceLane,
    roles: Option<RolePlanRef>,
    inputs: &[ContentHash],
) -> Result<EvidenceCutId, ClaimRefusal> {
    let anchor = ask.anchor();
    ev.insert_anchor(anchor, at(0));
    let eligible = members(ev, inputs);
    let input = CutInputManifest {
        materialized_anchor: anchor,
        eligible,
        dependencies: inputs
            .iter()
            .map(|&digest| CutDependency {
                digest,
                committed_anchor: anchor,
                committed_at: at(-1),
                kind: DependencyKind::SourceBytes,
                release_bounds: None,
            })
            .collect(),
    };
    if matches!(ask.information(), InformationCut::Actor { .. }) {
        ev.insert_actor_inputs(ask, ceiling, roles, input);
    } else {
        ev.insert_cut_manifest(anchor, ask.cutoff(), ceiling, roles, input);
    }
    let (resolved, key) = resolve(ask, ceiling, roles, ev)?;
    assert_eq!(resolved.eligible(), eligible);
    assert_eq!(resolved.roles(), roles);
    assert_eq!(resolved.lane_ceiling(), ceiling);
    ev.insert_resolved_cut(key, resolved, inputs.iter().copied().collect(), at(0));
    Ok(key)
}

pub fn cursor(desk: u32, n: u64) -> DeliveryCursor {
    DeliveryCursor {
        principal: principal(desk),
        generation: None,
        revision: BeliefRev(n),
    }
}

pub fn delivered_cut(
    ev: &mut FixtureEvidence,
    recipient: DeliveryCursor,
    inputs: &[ContentHash],
) -> Result<EvidenceCutId, ClaimRefusal> {
    scheduled_cut(ev, recipient, inputs, cursor(1, 4))
}

pub fn scheduled_cut(
    ev: &mut FixtureEvidence,
    recipient: DeliveryCursor,
    inputs: &[ContentHash],
    delivery: DeliveryCursor,
) -> Result<EvidenceCutId, ClaimRefusal> {
    let visibility = VisibilityRelationRef::from_digest(h(180));
    let query = AsOf::new(
        twin().anchor(),
        at(0),
        InformationCut::Actor {
            principal: recipient.principal,
            visibility,
            delivery: Some(recipient),
        },
        None,
    );
    ev.insert_actor_basis(
        recipient.principal,
        visibility,
        VisibilityBasisView::Cursor {
            witnessed: recipient,
            tick: Tick::new(40),
        },
    );
    for &datum in inputs {
        ev.insert_delivery(
            visibility,
            DatumVisibility {
                datum,
                published: Tick::new(10),
                deliveries: vec![(delivery, Tick::new(20)), (cursor(2, 5), Tick::new(30))],
                dated: vec![],
            },
        );
    }
    cut(ev, &query, LicenceLane::Open, None, inputs)
}

pub fn twin() -> AsOf {
    AsOf::new(
        AnchorRef::from_digest(h(50)),
        at(0),
        InformationCut::TwinRecord,
        None,
    )
}

pub fn issue(
    ev: &mut FixtureEvidence,
    key: EvidenceCutId,
    used: &[ContentHash],
    access: ReadSetRef,
) -> Result<Claim<i64>, ClaimRefusal> {
    let inputs = members(ev, used);
    let sources: Vec<_> = used
        .iter()
        .copied()
        .map(SourceArtifactRef::from_digest)
        .collect();
    let mut req = base_leaf_request(key, inputs, access, sources[0]);
    req.decision_facing = true;
    req.uncertainty = vec![UuTerm::flip_margin(FlipWitnessRef::from_digest(h(84)))];
    req.provenance = Provenance::new(
        vec![],
        sources,
        Some(RecipeRef::from_digest(h(64))),
        key,
        inputs,
        access,
        vec![],
    );
    ev.insert_estimand(req.scope.estimand(), About::Record);
    Claim::source_leaf(req, ev)
}

pub fn register(
    ev: &mut FixtureEvidence,
    value: &Claim<i64>,
    freshness_window: Option<Bounds<UtcMillis>>,
) {
    value.verify_id().unwrap();
    ev.insert_claim(
        value.canonical(),
        ClaimGuardMeta {
            issued_at: value.provenance().cut(),
            used_inputs: value.provenance().used_inputs(),
            scope: *value.scope(),
            unit: value.unit(),
            lane: value.licence().lane(),
            availability: value.availability(),
            decision_facing: value.uncertainty().is_some(),
            uu_term_count: u8::from(value.uncertainty().is_some()),
            within_applicability_domain: true,
            od05_public_operator_split: false,
            freshness_window,
            redaction: RedactionRef::from_digest(h(66)),
            qualification_state: QualificationStateRef::from_digest(h(67)),
            expected_unit: Some(value.unit()),
        },
    );
}

#[derive(Clone, Copy)]
pub struct View {
    pub desk: PrincipalRef,
    pub purpose: UsePurpose,
    pub cursor: Option<DeliveryCursor>,
    pub permissions: PermissionRevisionRef,
    pub head: AnchorRef,
    pub ledger: LedgerPositionRef,
}
impl View {
    pub fn standard() -> Self {
        Self {
            desk: principal(1),
            purpose: UsePurpose::Render,
            cursor: None,
            permissions: PermissionRevisionRef::from_digest(h(72)),
            head: twin().anchor(),
            ledger: LedgerPositionRef::from_digest(h(74)),
        }
    }

    pub fn bind(self, ev: &mut FixtureEvidence) -> CurrentUseViewRef {
        let view = CurrentUseView::new(
            self.desk,
            AccessScopeRef::from_digest(h(71)),
            self.purpose,
            self.cursor,
            self.permissions,
            self.head,
            self.ledger,
        );
        let key =
            CurrentUseViewRef::from_digest(ContentHash::hash(&serde_json::to_vec(&view).unwrap()));
        ev.insert_current_view(key, view);
        ev.set_trusted_current_view(self.desk, self.purpose, key);
        ev.set_trusted_dependency_head(self.desk, self.purpose, self.head);
        key
    }
}

#[derive(Clone, Copy)]
pub struct Request {
    pub id: ClaimId,
    pub cut: EvidenceCutId,
    pub scope: ScopeKey,
    pub lane: LicenceLane,
    pub desk: PrincipalRef,
    pub purpose: UsePurpose,
    pub view: CurrentUseViewRef,
}
impl Request {
    pub fn from_claim(ev: &mut FixtureEvidence, value: &Claim<i64>, view: View) -> Self {
        Self {
            id: value.id(),
            cut: value.provenance().cut(),
            scope: *value.scope(),
            lane: value.licence().lane(),
            desk: view.desk,
            purpose: view.purpose,
            view: view.bind(ev),
        }
    }
    pub fn at(self, delta: i64) -> ClaimUse {
        UseService::build_current_use(
            self.cut,
            self.desk,
            self.purpose,
            self.scope,
            self.lane,
            self.view,
            at(delta),
        )
    }
    pub fn replay(self, receipt: AssessmentRef) -> ClaimUse {
        UseService::build_historical_use(
            self.cut,
            self.desk,
            self.purpose,
            self.scope,
            self.lane,
            receipt,
        )
    }
}

pub struct Case {
    pub ev: FixtureEvidence,
    pub claim: Claim<i64>,
    pub use_now: Request,
    pub warm: UseService,
}

impl Default for Case {
    fn default() -> Self {
        Self::new()
    }
}

impl Case {
    pub fn new() -> Self {
        let mut ev = FixtureEvidence::new();
        let public = [h(40)];
        let key = cut(&mut ev, &twin(), LicenceLane::Open, None, &public).unwrap();
        let access = members(&mut ev, &public);
        ev.insert_producer_proof(ProducerAccessProof::bound(access, Taint::default(), h(33)));
        let claim = issue(&mut ev, key, &public, access).unwrap();
        register(&mut ev, &claim, None);
        let use_now = Request::from_claim(&mut ev, &claim, View::standard());
        Self {
            ev,
            claim,
            use_now,
            warm: UseService::new_cached(),
        }
    }
    pub fn assess(&mut self, use_at: &ClaimUse) -> Result<UseAssessment, Box<Refusal>> {
        compare(&self.ev, &mut self.warm, self.claim.id(), use_at)
    }
    pub fn record(&mut self) -> (AssessmentRef, UseAssessment) {
        let check = self.use_now.at(0);
        let result = self.assess(&check).unwrap();
        assert_eq!(result, self.assess(&check).unwrap());
        assert_eq!(self.warm.cache().unwrap().hits(), 1);
        let receipt =
            AssessmentRef::from_digest(ContentHash::hash(&serde_json::to_vec(&result).unwrap()));
        self.ev
            .insert_assessment(receipt, result.clone(), View::standard().ledger);
        (receipt, result)
    }
}

pub fn compare(
    ev: &FixtureEvidence,
    warm: &mut UseService,
    id: ClaimId,
    use_at: &ClaimUse,
) -> Result<UseAssessment, Box<Refusal>> {
    let reference = UseService::new_uncached().assess(id, use_at, ev);
    let actual = warm.assess(id, use_at, ev);
    assert_eq!(actual, reference, "warm/cold disagreement for {use_at:?}");
    if let Ok(a) = &actual
        && matches!(use_at.context(), UseContext::Current { .. })
    {
        assert_eq!(
            a.use_at(),
            use_at,
            "cached assessment kept the old evaluation instant"
        );
    }
    actual
}

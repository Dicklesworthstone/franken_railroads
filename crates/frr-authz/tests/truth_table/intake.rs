//! Intake examples use a separate sandbox registry. A verified-status fixture
//! exercises projection only. Nothing here signs a receipt or sends a request.
use crate::{base, support::*};
use frr_authz::*;
use frr_core::key::DecisionId;

/// These two rows are available only in the examples below. Quote and crew
/// call are 101 and 102 in support::sandbox_seed.
pub fn seed() -> String {
    sandbox_seed().replacen("operations = [",r#"operations = [
    { id = 103, schema = "plan.publish/1", desk = "Operating plan", slot = "EC-1", release = "Effect", allowed_fields = [{ plan = "ref" }], destination_class = "sandbox-plan", connector_op = "publish_plan", roster = [] },
    { id = 104, schema = "binding.contract/1", desk = "Commercial", slot = "EC-3", release = "Effect", allowed_fields = [{ contract = "ref" }], destination_class = "sandbox-contracts", connector_op = "sign_contract", roster = [] },"#,1)
}

pub fn od03(source: &str) -> source::MatrixSeed {
    let mut policy = source::parse_matrix(source).unwrap();
    policy.od03 = Some(source::Od03Policy {
        adr_ref: "sandbox/OD-03".into(),
        bounded_exposure_model: d(14).to_string(),
    });
    policy
        .desk
        .iter_mut()
        .find(|desk| desk.desk == "Commercial contracts and tariffs")
        .unwrap()
        .rung = "R5".into();
    policy
        .cell
        .iter_mut()
        .find(|cell| cell.mode == "delegated" && cell.rung == "R5" && cell.slot == "EC-3")
        .unwrap()
        .t = Some("admit:strong pin; tier 2".into());
    policy
}

pub fn crew_route() -> RegisteredRoute {
    registered(102, "sandbox-crew", "post_call")
}

pub fn registered(op: u8, destination_class: &str, connector_op: &str) -> RegisteredRoute {
    RegisteredRoute {
        operation: id(u32::from(op)),
        target: Target::Sandbox,
        destination: DestinationRef::new_checked(d(op)),
        destination_class: destination_class.into(),
        connector_op: connector_op.into(),
        connector_config: d(2),
        registry_head: d(3),
    }
}

pub fn bound(reg: &RegisteredRoute) -> DraftRoute {
    DraftRoute::Bound {
        target: reg.target,
        destination: reg.destination,
        connector_config: reg.connector_config,
        registry_head: reg.registry_head,
    }
}

pub fn draft_terms(desk: DeskId) -> DraftTerms {
    let crew = matches!(desk, DeskId::Crew(_));
    DraftTerms {
        id: EffectId::new_checked(19),
        company: CompanyId::new(1),
        desk,
        cites: vec![ClaimRef::from_digest(d(9))],
        card: DecisionCardRef {
            id: DecisionId::new_checked(22),
            digest: d(10),
        },
        alternative: AltId::new_checked(2),
        afe: None,
        artifact: ArtifactDigest::from_digest(d(4)),
        reversibility: Reversibility::Reversible,
        exposure: ExposureEstimate {
            l: money(0),
            card: CardRef::from_digest(d(11)),
            basis: ExposureBasis::FloorBounded,
        },
        actor_checks: ActorCheckRecord {
            predicates: if crew {
                vec![(RcCode::from_registered(402).unwrap(), CheckResult::Pass)]
            } else {
                vec![]
            },
            cut: BeliefRev(3),
            inputs: vec![d(8)],
            validator: d(12),
        },
        review: ReviewBundle {
            card_text: "Job / published plan / quote at reference band".into(),
            claims: vec![],
            exposure_basis: ExposureBasis::FloorBounded,
        },
        expires_at: at(500),
        idem: IdemKey::from_digest(d(16)),
    }
}

pub fn plan() -> AuthQuery {
    AuthQuery {
        slot: SLOTS[1],
        desk: desk_kind("Operating plan").unwrap(),
        ..crew()
    }
}

pub fn draft(m: &PolicyMatrix, q: AuthQuery, input: OperationInput<'_>, desk: DeskId, code: u16) {
    let made = m.draft(&q, input, draft_terms(desk), at(120));
    let want = base::expected(q.release, code);
    assert_eq!(
        made.as_ref().err().map_or(0, |c| c.raw()),
        code,
        "{q:?} {input:?}"
    );
    if let Ok(made) = made {
        assert_eq!(made.payload_digest, Digest::hash(input.payload));
        assert_eq!(made.operation, input.operation);
        assert_eq!(ClassSlot::Ec(made.class), q.slot);
        assert_eq!(made.route, *input.route);
        assert_eq!(made.exposure.l, money(0));
    }
    assert_eq!(
        EffectRouter(m)
            .payload(&q, input.operation, input.payload)
            .map_err(|e| e.code),
        want.requirements()
    );
    assert_eq!(
        ReceiptRules(m).plan(&q),
        (want, base::schema(q.release, code))
    );
    let (scope, status) = base::status();
    let cab = EnvelopeRules(m).render(&q, &scope, Some(&status));
    assert_eq!(cab.decision, want);
    assert!(!cab.execution_authorized());
}

pub fn human(
    label: &str,
    m: &PolicyMatrix,
    q: AuthQuery,
    input: OperationInput<'_>,
    required: &[RoleRef],
    presented: &[RoleRef],
    code: u16,
) {
    let query = AuthQuery {
        release: ReleaseType::HumanApproval,
        ..q
    };
    let request = ReleaseRequest {
        query,
        input,
        evidence: ReleaseEvidence::Human {
            required,
            presented,
        },
    };
    let mut want = base::expected(query.release, code);
    if let Decision::Admit(ref mut req) = want {
        req.human_tokens = u8::try_from(required.len()).unwrap();
    }
    assert_eq!(
        m.approve_path(&query, input, required, presented),
        want.requirements(),
        "{label} {query:?}"
    );
    release(label, m, request, want, code);
}

pub fn standing(
    label: &str,
    m: &PolicyMatrix,
    q: AuthQuery,
    input: OperationInput<'_>,
    grant: &GrantTerms,
    evidence: StandingEvidence<'_>,
    code: u16,
) {
    let result = m.standing(&q, input, grant.clone(), evidence);
    assert_eq!(
        result.as_ref().err().map_or(0, |c| c.raw()),
        code,
        "standing {label} {q:?} {result:?}"
    );
    if let Ok(built) = result {
        assert_eq!(built.slot, q.slot);
        assert_eq!(built.epoch, grant.epoch);
        assert_eq!(built.basis, grant.basis);
        assert_eq!(built.cap, grant.cap);
        assert_eq!(built.exposure_claim, grant.exposure_claim);
    }
    let request = ReleaseRequest {
        query: q,
        input,
        evidence: ReleaseEvidence::Standing {
            grant,
            evidence: &evidence,
        },
    };
    release(label, m, request, base::expected(q.release, code), code);
}

fn release(label: &str, m: &PolicyMatrix, request: ReleaseRequest<'_>, want: Decision, code: u16) {
    let q = request.query;
    let (scope, status) = base::status();
    let (receipt, selected) = ReceiptRules(m).plan_release(request);
    eprintln!(
        "{label} {:?} {:?} -> {receipt:?}, {selected:?}",
        q.rung, q.release
    );
    assert_eq!(
        EffectRouter(m).release(request),
        want,
        "router {label} {q:?}"
    );
    assert_eq!(receipt, want, "receipt {label} {q:?}");
    assert_eq!(selected, base::schema(q.release, code), "{label}");
    for supplied in [None, Some(&status)] {
        let cab = EnvelopeRules(m).render_release(request, &scope, supplied);
        assert_eq!(cab.decision, want, "Cab {label} {q:?}");
        assert_eq!(
            cab.execution_authorized(),
            code == 0 && q.rung >= RUNGS[4] && supplied.is_some(),
            "Cab {label} {q:?}"
        );
    }
}

pub fn contract(m: &PolicyMatrix, f: &Fixture, model: Digest, code: u16) {
    contract_at(
        m,
        f,
        RUNGS[5],
        model,
        registered(104, "sandbox-contracts", "sign_contract"),
        code,
    );
}

pub fn contract_at(
    m: &PolicyMatrix,
    f: &Fixture,
    rung: Rung,
    model: Digest,
    reg: RegisteredRoute,
    code: u16,
) {
    let q = AuthQuery {
        slot: SLOTS[3],
        rung,
        ..spot()
    };
    let bytes = payload("binding.contract/1", "contract");
    let route = bound(&reg);
    let input = OperationInput {
        operation: id(104),
        payload: &bytes,
        route: &route,
        registered: Some(&reg),
    };
    let row = DoaRow {
        company: f.terms.company,
        revision: 1,
        operations: vec![id(104)],
        slot: SLOTS[3],
        signers: vec![RoleRef(d(31))],
        holders: vec![(RoleRef(d(31)), f.terms.granted_by)],
        per_effect_max: money(1000),
        cap_rows: vec![f.terms.cap.row],
        granted_by: f.terms.granted_by,
        evidence: vec![d(32)],
        valid_from: at(100),
        valid_until: at(200),
        signature: f.meter.signature.clone(),
    };
    let basis = BasisScope {
        operation: id(104),
        ..f.basis.clone()
    };
    let meter = ExposureBoundReceipt {
        payload: Digest::hash(&bytes),
        model_version: ArtifactDigest::from_digest(model),
        ..f.meter.clone()
    };
    let evidence = StandingEvidence {
        tier_two: Some(TierTwoApproval {
            reference: f.terms.doa_row,
            row: &row,
            resolution: d(32),
        }),
        scope: Some(&basis),
        receipt: Some(&meter),
        model: meter.model_version,
        ..f.evidence()
    };
    standing("EC-3 contract", m, q, input, &f.terms, evidence, code);
}

//! Named independent §29.4 vectors, intake and compile-time boundaries.
mod support;
use frr_authz::*;
use frr_core::{ids::DistrictId, key::DecisionId};
use support::*;

fn answer(matrix: &PolicyMatrix, q: AuthQuery) -> Result<Requirements, u16> {
    let decision = matrix.decide(&q);
    eprintln!("{q:?} -> {decision:?}");
    decision.requirements().map_err(RcCode::raw)
}

#[test]
fn load_total_v1() {
    let m = PolicyMatrix::load(SEED).unwrap();
    assert_eq!(m, PolicyMatrix::load(SEED).unwrap());
    assert_eq!(m.policy().digest, Digest::hash(SEED.as_bytes()));
    assert_eq!(m.cell_count(), 1440);
    let mut admitted = 0;
    let mut reasons = [0; 2];
    for mode in MODES {
        for rung in RUNGS {
            for slot in SLOTS {
                for release in RELEASES {
                    match m.cell(mode, rung, slot, release) {
                        Decision::Admit(_) => admitted += 1,
                        Decision::Refuse(code) => match code.raw() {
                            307 => reasons[0] += 1,
                            308 => reasons[1] += 1,
                            n => panic!("unexpected v1 refusal {n}"),
                        },
                    }
                }
            }
        }
    }
    eprintln!(
        "source {} admitted {admitted} RC-307/308 {reasons:?}",
        m.policy().digest
    );
    assert_eq!((admitted, reasons), (63, [16, 1361]));
    assert_eq!(m.policy().envelope_real, Rung::R3Recommend);
    assert_eq!(m.policy().od03, None);
    assert_eq!(m.policy().desk_ceiling.0.len(), 12);
    assert_eq!(
        m.policy().ec4_subset.0.iter().copied().collect::<Vec<_>>(),
        [id(8), id(10)]
    );
}

#[test]
fn load_rejects_missing_cell() {
    for (original, replacement) in [
        ("T = \"refuse:RC-308\"\n", ""),
        ("mode = \"sim\"", "mode = \"unregistered\""),
        ("slot = \"EC-0\"", "slot = \"EC-1\""),
        ("admit:strong pin", "admit"),
        ("admit:human principal", "admit:unverified"),
        ("envelope_real = \"R3\"", "envelope_real = \"R4\""),
        (
            "schema_version = 1",
            "schema_version = 1\nextra_authority = true",
        ),
    ] {
        let changed = SEED.replacen(original, replacement, 1);
        assert_ne!(changed, SEED);
        eprintln!(
            "{original} -> {replacement} rejected: {}",
            PolicyMatrix::load(&changed).unwrap_err()
        );
    }
}

#[test]
fn decide_named_vectors() {
    let m = PolicyMatrix::load(SEED).unwrap();
    let a = crew();
    assert_eq!(answer(&m, a).unwrap().human_tokens, 0);
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                release: ReleaseType::HumanApproval,
                ..a
            }
        ),
        Err(312)
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                release: ReleaseType::Standing,
                ..a
            }
        ),
        Err(308)
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                principal: PrincipalKind::Human,
                release: ReleaseType::HumanApproval,
                ..a
            }
        )
        .unwrap()
        .human_tokens,
        1
    );
    for principal in [PrincipalKind::Human, PrincipalKind::Foil] {
        assert_eq!(answer(&m, AuthQuery { principal, ..a }), Err(308));
    }
    let s = spot();
    let req = answer(&m, s).unwrap();
    assert!(
        req.exposure_receipt
            && req.live_monitors
            && req.strong_pin
            && req.standing_basis
            && req.exposure_fit
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                target: Target::Real,
                ..s
            }
        ),
        Err(311)
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                pin: Pin::Weak,
                ..s
            }
        ),
        Err(846)
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                exposure_fits: false,
                ..s
            }
        ),
        Err(309)
    );
    assert_eq!(
        answer(
            &m,
            AuthQuery {
                rung: Rung::R5DelegatedTier2,
                slot: SLOTS[3],
                ..s
            }
        ),
        Err(308)
    );
    for delegation in [
        DelegationState::Revoked,
        DelegationState::Suspended,
        DelegationState::Expired,
        DelegationState::None,
    ] {
        assert_eq!(answer(&m, AuthQuery { delegation, ..s }), Err(310));
    }
    let mut f = Fixture::new();
    f.terms.epoch = DelegationEpoch(2);
    assert_eq!(f.grant(), Err(310));
}

#[test]
fn slot_derived_not_chosen() {
    let m = PolicyMatrix::load(&sandbox_seed()).unwrap();
    let q = AuthQuery {
        slot: ClassSlot::Ec4Approved,
        ..crew()
    };
    let bytes = payload("crew.call/1", "job");
    assert!(m.decide_payload(&q, id(102), &bytes).is_ok());
    let mut terms = DraftTerms {
        id: EffectId::new_checked(15),
        company: CompanyId::new(1),
        desk: DeskId::Crew(DistrictId::new(7)),
        cites: vec![ClaimRef::from_digest(d(10))],
        card: DecisionCardRef {
            id: DecisionId::new_checked(101),
            digest: d(11),
        },
        alternative: AltId::new_checked(1),
        afe: None,
        artifact: ArtifactDigest::from_digest(d(12)),
        reversibility: Reversibility::Reversible,
        exposure: ExposureEstimate {
            l: money(100),
            card: CardRef::from_digest(d(13)),
            basis: ExposureBasis::FloorBounded,
        },
        actor_checks: ActorCheckRecord {
            predicates: vec![(RcCode::from_registered(402).unwrap(), CheckResult::Pass)],
            cut: BeliefRev(1),
            inputs: vec![d(14)],
            validator: d(15),
        },
        review: ReviewBundle {
            card_text: "Crew call".into(),
            claims: vec![],
            exposure_basis: ExposureBasis::FloorBounded,
        },
        expires_at: at(500),
        idem: IdemKey::from_digest(d(16)),
    };
    let input = OperationInput {
        operation: id(102),
        payload: &bytes,
        route: &DraftRoute::RecommendationOnly {
            target: Target::Sandbox,
        },
        registered: None,
    };
    let draft = m.draft(&q, input, terms.clone(), at(499)).unwrap();
    eprintln!(
        "decoded {} OP 102 -> {:?} on recommendation-only route",
        draft.payload_digest, draft.class
    );
    assert_eq!(draft.class, EffectClass::Ec4OperationalNonMovement);
    assert_eq!(draft.matrix, m.policy().digest);
    assert_eq!(draft.payload_digest, Digest::hash(&bytes));
    assert_eq!(
        m.draft(&q, input, terms.clone(), at(500))
            .unwrap_err()
            .raw(),
        308
    );
    terms.actor_checks.predicates.clear();
    assert_eq!(m.draft(&q, input, terms, at(499)).unwrap_err().raw(), 308);
    let human = AuthQuery {
        principal: PrincipalKind::Human,
        release: ReleaseType::HumanApproval,
        ..q
    };
    assert_eq!(
        m.approve_path(&human, input, &[RoleRef(d(1))], &[RoleRef(d(1))])
            .unwrap_err()
            .raw(),
        308
    );
    for opaque in [
        b"opaque".as_slice(),
        br#"{"slot":"EC-4s","schema":"crew.call/1","fields":{}}"#,
        &payload("crew.call/1", "extra"),
    ] {
        assert_eq!(
            m.decide_payload(&q, id(102), opaque)
                .unwrap_err()
                .code
                .raw(),
            308
        );
    }
    assert_eq!(
        m.decide_payload(&q, id(101), &bytes)
            .unwrap_err()
            .code
            .raw(),
        308
    );
    assert_eq!(
        PolicyMatrix::load(SEED)
            .unwrap()
            .decide_payload(&q, id(102), &bytes)
            .unwrap_err()
            .code
            .raw(),
        308
    );
}

#[test]
fn ec5_payload_every_rung() {
    let m = PolicyMatrix::load(SEED).unwrap();
    for act in Act::ALL {
        let bytes = serde_json::to_vec(&serde_json::json!({"act":act.name()})).unwrap();
        for mode in MODES {
            for rung in RUNGS {
                for target in [Target::Sandbox, Target::Real] {
                    let err = m
                        .decide_payload(
                            &AuthQuery {
                                mode,
                                rung,
                                target,
                                ..spot()
                            },
                            id(8),
                            &bytes,
                        )
                        .unwrap_err();
                    assert_eq!(err.code.raw(), 307);
                    assert_eq!(err.act, Some(act));
                    let text = err.render();
                    assert!(
                        text.contains(act.name())
                            && text.contains(act.limit())
                            && text.contains("project excludes")
                    );
                    for word in ["unlawful", "illegal", "prohibited by law for software"] {
                        assert!(!text.to_lowercase().contains(word));
                    }
                }
            }
        }
        eprintln!(
            "{}: {} (5 modes × 6 rungs × 2 targets)",
            act.name(),
            act.limit()
        );
    }
}

#[test]
fn m1_operation_rows_owned() {
    let m = PolicyMatrix::load(SEED).unwrap();
    let inventory = [
        "dispatch.conflict.action/1",
        "dispatch.exception.action/1",
        "yard.inbound.action/1",
        "yard.pull.action/1",
        "local.service.request.action/1",
        "crew.call.action/1",
        "crew.hos.risk.action/1",
        "power.assign.action/1",
        "car.order.action/1",
        "car.empty.surplus.action/1",
        "car.itinerary.action/1",
        "opplan.cycle.action/1",
        "opplan.exception.action/1",
        "maint.defect.report.action/1",
        "maint.window.action/1",
        "commercial.rfq.action/1",
        "commercial.contract.expiry.action/1",
        "commercial.bill.audit.action/1",
        "capital.cycle.action/1",
        "capital.gate.action/1",
        "treasury.close.action/1",
        "treasury.quarter.action/1",
        "strategy.offer.action/1",
        "regulator.notice.action/1",
        "replay.forecast/1",
        "replay.advice/1",
    ];
    assert_eq!(m.policy().operations.rows.len(), inventory.len());
    for (n, schema) in inventory.iter().enumerate() {
        let row = &m.policy().operations.rows[&id(n as u32 + 1)];
        assert_eq!(row.schema.to_string(), *schema);
        assert!(!row.allowed_fields.is_empty() && !row.destination_class.is_empty());
        assert!(row.connector_op.is_empty());
        eprintln!("{schema} {} -> {}", row.slot.name(), row.destination_class);
    }
    let q = AuthQuery {
        mode: Mode::Sim,
        rung: Rung::R0Sim,
        release: ReleaseType::SimApply,
        ..crew()
    };
    let mut call = OperationPayload {
        schema: "crew.call.action/1".parse().unwrap(),
        fields: std::collections::BTreeMap::from([
            ("job".into(), PayloadValue::Reference(d(12))),
            (
                "employees".into(),
                PayloadValue::References(vec![d(13), d(14)]),
            ),
            ("on_duty_at".into(), PayloadValue::Integer(1234)),
        ]),
    };
    let body = call.canonical_bytes();
    assert!(m.decide_payload(&q, id(6), &body).is_ok());
    assert!(
        m.decide_payload(&q, id(6), &payload("crew.call.action/1", "hold"))
            .is_ok()
    );
    call.fields
        .insert("hold".into(), PayloadValue::Reference(d(15)));
    let mixed = call.canonical_bytes();
    call.fields.remove("hold");
    call.fields
        .insert("employees".into(), PayloadValue::References(Vec::new()));
    let dispatch = AuthQuery {
        desk: desk_kind("Dispatch").unwrap(),
        release: ReleaseType::Advice,
        ..q
    };
    let escalation = OperationPayload {
        schema: "dispatch.exception.action/1".parse().unwrap(),
        fields: std::collections::BTreeMap::from([("escalate".into(), PayloadValue::Flag(true))]),
    }
    .canonical_bytes();
    assert!(m.decide_payload(&dispatch, id(2), &escalation).is_ok());
    assert_eq!(
        m.decide_payload(
            &dispatch,
            id(2),
            &payload("dispatch.exception.action/1", "escalate")
        )
        .unwrap_err()
        .code
        .raw(),
        308
    );
    for (op, payload) in [
        (id(6), payload("crew.call.action/1", "job")),
        (id(6), mixed),
        (id(6), call.canonical_bytes()),
        (id(6), payload("missing.action/1", "job")),
        (id(99), body.clone()),
        (id(6), payload("crew.call.action/1", "connector_op")),
    ] {
        assert_eq!(
            m.decide_payload(&q, op, &payload).unwrap_err().code.raw(),
            308
        );
    }
    assert_eq!(
        m.decide_payload(
            &q,
            id(6),
            &payload("crew.call.action/1", "speed_restriction")
        )
        .unwrap_err()
        .code
        .raw(),
        307
    );
    let mut seed = source::parse_matrix(SEED).unwrap();
    for n in [0, 2, 5, 25] {
        let original = seed.operations[n].clone();
        seed.operations[n].connector_op = "call".into();
        assert!(!source::validate_matrix(&seed).is_empty());
        seed.operations[n] = original;
    }
    seed.operations[5].slot = "EC-5 slot".into();
    assert!(!source::validate_matrix(&seed).is_empty());
    let mut seed = source::parse_matrix(SEED).unwrap();
    seed.operations[5].schema = seed.operations[4].schema.clone();
    assert!(!source::validate_matrix(&seed).is_empty());
    let mut seed = source::parse_matrix(SEED).unwrap();
    seed.operations.remove(5);
    let text = toml::to_string(&seed).unwrap();
    assert_eq!(
        PolicyMatrix::load(&text).unwrap_err(),
        "missing M1 operation 6"
    );
}

#[test]
fn m1_registered_forms_route_only_in_their_lane() {
    use source::FieldKind::*;
    let m = PolicyMatrix::installed().unwrap();
    let seed = source::parse_matrix(SEED).unwrap();
    let mut checked = 0;
    for op in &seed.operations {
        let (mode, rung, release) = match op.id {
            1..=2 => (Mode::Sim, RUNGS[0], ReleaseType::Advice),
            3..=24 => (Mode::Sim, RUNGS[0], ReleaseType::SimApply),
            25..=26 => (Mode::Replay, RUNGS[1], ReleaseType::Advice),
            other => panic!("unreviewed M1 operation {other}"),
        };
        let q = AuthQuery {
            mode,
            rung,
            release,
            desk: desk_kind(&op.desk).unwrap(),
            ..crew()
        };
        let different_lane = if mode == Mode::Sim {
            AuthQuery {
                mode: Mode::Replay,
                rung: RUNGS[1],
                release: ReleaseType::Advice,
                ..q
            }
        } else {
            AuthQuery {
                mode: Mode::Sim,
                rung: RUNGS[0],
                ..q
            }
        };
        for form in &op.allowed_fields {
            let mut input = OperationPayload {
                schema: op.schema.parse().unwrap(),
                fields: form
                    .iter()
                    .map(|(name, kind)| {
                        (
                            name.clone(),
                            match kind {
                                Ref | OptionalRef => PayloadValue::Reference(d(1)),
                                Refs | NonemptyRefs => PayloadValue::References(vec![d(2)]),
                                Flag => PayloadValue::Flag(false),
                                Integer => PayloadValue::Integer(123),
                            },
                        )
                    })
                    .collect(),
            };
            let router = EffectRouter(m);
            let body = input.canonical_bytes();
            let pass = router
                .payload(&q, id(op.id), &body)
                .unwrap_or_else(|err| panic!("{op:?}: {err:?}"));
            assert_eq!(pass, m.decide_payload(&q, id(op.id), &body).unwrap());
            assert_eq!(
                router
                    .payload(&different_lane, id(op.id), &body)
                    .unwrap_err()
                    .code
                    .raw(),
                308
            );
            input
                .fields
                .insert("execution_authorized".into(), PayloadValue::Flag(true));
            assert_eq!(
                router
                    .payload(&q, id(op.id), &input.canonical_bytes())
                    .unwrap_err()
                    .code
                    .raw(),
                308
            );
            eprintln!(
                "{} {form:?}: {mode:?} {release:?} only, flag injection refused",
                op.schema
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 31);
}

#[test]
fn claim_kind_covers_table() {
    use ExposureClaimKind::*;
    let kinds = [DeterministicBound, CalibratedRiskLimit, BudgetEstimate];
    let expected = [
        [true, true, false],
        [false, true, false],
        [false, false, false],
    ];
    for (r, receipt) in kinds.into_iter().enumerate() {
        for (g, claim) in kinds.into_iter().enumerate() {
            eprintln!("{receipt:?} covers {claim:?} = {}", expected[r][g]);
            assert_eq!(claim_kind_covers(receipt, claim), expected[r][g]);
        }
    }
    let mut f = Fixture::new();
    assert_eq!(f.grant().unwrap().slot, SLOTS[2]);
    f.meter.kind = CalibratedRiskLimit;
    f.meter.level = Some(Rational::new(1, 20).unwrap());
    assert_eq!(f.grant(), Err(321));
}

#[test]
fn release_status_decoder_fixtures() {
    let scope = StatusScope {
        draft: d(0x11),
        route: RouteRef::new_checked(d(0x22)),
    };
    let good = include_bytes!("../../../fixtures/authz/release-status/in-scope.json");
    let status = decode_release_status(good, &scope).unwrap();
    assert_eq!(status.scope(), scope);
    assert_eq!(
        (
            status.draft(),
            status.route(),
            status.release(),
            status.receipt()
        ),
        (scope.draft, scope.route, d(0x33), d(0x44))
    );
    for bytes in [
        include_bytes!("../../../fixtures/authz/release-status/other-draft.json").as_slice(),
        include_bytes!("../../../fixtures/authz/release-status/other-route.json").as_slice(),
    ] {
        assert_eq!(
            decode_release_status(bytes, &scope),
            Err(StatusDecodeError::ScopeMismatch)
        );
    }
    assert_eq!(
        decode_release_status(&good[..50], &scope),
        Err(StatusDecodeError::Malformed)
    );
    for (from, to, want) in [
        (
            "\"version\": 1",
            "\"version\": 2",
            StatusDecodeError::UnknownVersion,
        ),
        (
            "\"version\": 1",
            "\"version\": 1, \"version\": 1",
            StatusDecodeError::Malformed,
        ),
        (
            "\"version\": 1",
            "\"version\": 1, \"execution_authorized\": true",
            StatusDecodeError::Malformed,
        ),
    ] {
        let changed = std::str::from_utf8(good).unwrap().replace(from, to);
        assert_eq!(decode_release_status(changed.as_bytes(), &scope), Err(want));
    }
    eprintln!(
        "verified scope {scope:?}, release {} receipt {}",
        status.release(),
        status.receipt()
    );
    trybuild::TestCases::new().compile_fail("tests/ui/status.rs");
}

#[test]
fn no_ec5_variant() {
    eprintln!(
        "compile external consumer and reject EC-5, slot conversion and unchecked constructors"
    );
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/consumer.rs");
    cases.compile_fail("tests/ui/movement.rs");
    cases.compile_fail("tests/ui/conversion.rs");
    cases.compile_fail("tests/ui/constructors.rs");
}

#[test]
fn standing_requires_each_registered_monitor_and_a_real_tail_level() {
    let mut f = Fixture::new();
    f.terms.monitors.reverse();
    f.grant().unwrap();
    let original = f.terms.clone();
    for i in 0..5 {
        for change in [
            "different schema",
            "different version",
            "expired inputs",
            "zero window",
        ] {
            let mut proposed = original.clone();
            let spec = &mut proposed.monitors[i];
            match change {
                "different schema" => spec.statistic = SchemaId::new("mon.other", 1).unwrap(),
                "different version" => {
                    spec.statistic = SchemaId::new(spec.statistic.name(), 2).unwrap()
                }
                "expired inputs" => spec.max_age = std::time::Duration::ZERO,
                _ => spec.window = Some(std::time::Duration::ZERO),
            }
            eprintln!("{change} for {} -> RC-334", original.monitors[i].statistic);
            f.terms = proposed;
            assert_eq!(f.grant(), Err(334));
        }
    }
    f.terms = original;
    f.terms.t_detect = std::time::Duration::ZERO;
    assert_eq!(f.grant(), Err(334));
    f.terms.t_detect = std::time::Duration::from_secs(30);
    f.terms.exposure_claim = ExposureClaimKind::CalibratedRiskLimit;
    f.basis.claim = f.terms.exposure_claim;
    f.meter.kind = f.terms.exposure_claim;
    for level in [
        None,
        Some(Rational::ZERO),
        Some(Rational::ONE),
        Some(Rational::from_integer(-1)),
    ] {
        f.meter.level = level;
        assert_eq!(f.grant(), Err(321), "invalid tail level {level:?}");
    }
    f.meter.level = Some(Rational::new(1, 20).unwrap());
    f.grant().unwrap();
}

#[test]
fn release_consumers_recheck_evidence_before_authorizing() {
    let f = Fixture::new();
    let m = &f.matrix;
    let scope = StatusScope {
        draft: d(0x11),
        route: RouteRef::new_checked(d(0x22)),
    };
    let status = decode_release_status(
        include_bytes!("../../../fixtures/authz/release-status/in-scope.json"),
        &scope,
    )
    .unwrap();
    let check = |request: ReleaseRequest<'_>, expected: Result<u8, u16>| {
        let route = EffectRouter(m).release(request);
        let (receipt, schema) = ReceiptRules(m).plan_release(request);
        let envelope = EnvelopeRules(m).render_release(request, &scope, Some(&status));
        eprintln!(
            "release {:?} -> {route:?}, {schema:?}, {envelope:?}",
            request.query.release
        );
        assert_eq!(
            route
                .requirements()
                .map(|r| r.human_tokens)
                .map_err(RcCode::raw),
            expected
        );
        assert_eq!(receipt, route);
        assert_eq!(envelope.decision, route);
        assert_eq!(schema.is_some(), expected.is_ok());
        assert_eq!(envelope.execution_authorized(), expected.is_ok());
    };
    let evidence = f.evidence();
    let standing = ReleaseRequest {
        query: spot(),
        input: f.input(),
        evidence: ReleaseEvidence::Standing {
            grant: &f.terms,
            evidence: &evidence,
        },
    };
    check(standing, Ok(0));
    let stale = StandingEvidence {
        portfolio: d(19),
        ..evidence
    };
    check(
        ReleaseRequest {
            evidence: ReleaseEvidence::Standing {
                grant: &f.terms,
                evidence: &stale,
            },
            ..standing
        },
        Err(321),
    );
    let human = AuthQuery {
        release: ReleaseType::HumanApproval,
        principal: PrincipalKind::Human,
        ..spot()
    };
    let roles = [RoleRef(d(42)), RoleRef(d(43))];
    for presented in [roles.as_slice(), &roles[..1]] {
        check(
            ReleaseRequest {
                query: human,
                input: f.input(),
                evidence: ReleaseEvidence::Human {
                    required: &roles,
                    presented,
                },
            },
            if presented.len() == 2 {
                Ok(2)
            } else {
                Err(312)
            },
        );
    }
    check(
        ReleaseRequest {
            query: human,
            ..standing
        },
        Err(308),
    );
}

#[test]
fn tier_two_cap_and_caveats() {
    let f = Fixture::new();
    let q = AuthQuery {
        rung: RUNGS[5],
        ..spot()
    };
    let authorization = DoaRow {
        company: f.terms.company,
        revision: 7,
        operations: vec![f.input().operation],
        slot: q.slot,
        signers: vec![RoleRef(d(35))],
        holders: vec![(RoleRef(d(35)), f.terms.granted_by)],
        per_effect_max: money(100),
        cap_rows: vec![f.terms.cap.row],
        granted_by: f.terms.granted_by,
        evidence: vec![d(36)],
        valid_from: at(119),
        valid_until: at(121),
        signature: f.meter.signature.clone(),
    };
    let approval = TierTwoApproval {
        reference: f.terms.doa_row,
        row: &authorization,
        resolution: d(36),
    };
    let grant = |tier_two: Option<TierTwoApproval<'_>>, extra: Option<Caveat>| {
        let mut terms = f.terms.clone();
        terms.caveats.extend(extra);
        f.matrix
            .standing(
                &q,
                f.input(),
                terms,
                StandingEvidence {
                    tier_two,
                    ..f.evidence()
                },
            )
            .map(|g| g.rung)
            .map_err(RcCode::raw)
    };
    eprintln!(
        "board resolution required for R5 at {:?}, effect USD 1.00",
        f.terms.doa_row
    );
    assert_eq!(grant(None, None), Err(308));
    assert_eq!(grant(Some(approval), None), Ok(RUNGS[5]));
    assert_eq!(
        grant(
            Some(TierTwoApproval {
                resolution: d(37),
                ..approval
            }),
            None
        ),
        Err(308)
    );
    for row in [
        DoaRow {
            per_effect_max: money(99),
            ..authorization.clone()
        },
        DoaRow {
            valid_until: at(120),
            ..authorization.clone()
        },
        DoaRow {
            operations: vec![id(102)],
            ..authorization.clone()
        },
        DoaRow {
            cap_rows: vec![],
            ..authorization.clone()
        },
    ] {
        assert_eq!(
            grant(
                Some(TierTwoApproval {
                    row: &row,
                    ..approval
                }),
                None
            ),
            Err(308)
        );
    }
    for rule in [
        Caveat::TargetIs(Target::Real),
        Caveat::ModeIs(Mode::Sim),
        Caveat::MaxPerEffect(money(99)),
        Caveat::Rate { n: 1, per_s: 0 },
    ] {
        assert_eq!(grant(Some(approval), Some(rule)), Err(305));
    }
}

//! The base table cannot express a route, signer, tariff model or receipt.
//! Resolve those inputs independently, then exercise every release projection.
use crate::{base, intake, support::*};
use frr_authz::*;
use serde_json::{Value, json};

pub const BASIS: [&str; 8] = [
    "none",
    "identified",
    "recommendation-offer",
    "reviewer",
    "eligibility",
    "volume",
    "regime",
    "trial",
];
pub const EXPOSURE: [&str; 8] = [
    "none",
    "eligible",
    "stale-head",
    "expired",
    "payload",
    "producer",
    "over-cap",
    "insufficient-kind",
];

pub fn scope_example(
    m: &PolicyMatrix,
    f: &Fixture,
    group: &str,
    name: &str,
    code: u16,
) -> Result<(), String> {
    let mut terms = f.terms.clone();
    let mut scope = f.basis.clone();
    let mut receipt = f.meter.clone();
    match (group, name) {
        ("basis", "none" | "identified") | ("exposure", "none" | "eligible") => {}
        ("basis", "recommendation-offer") => {
            scope.intervention = InterventionMode::RecommendationOffer
        }
        ("basis", "reviewer") => scope.reviewer_policy = ReviewerPolicyRef(d(100)),
        ("basis", "eligibility") => scope.eligibility = EligibilityRef(d(101)),
        ("basis", "volume") => scope.volume.hi_per_day -= 1,
        ("basis", "regime") => scope.cap.row = CapRowId(6),
        ("basis", "trial") => {
            terms.basis = StandingBasis::StandingTrial {
                decision: d(103),
                arm: d(104),
            };
            scope.basis = terms.basis;
        }
        ("exposure", "stale-head") => receipt.portfolio = d(105),
        ("exposure", "expired") => receipt.expiry = f.evidence().now,
        ("exposure", "payload") => receipt.payload = d(106),
        ("exposure", "producer") => receipt.producer.registry_head = d(107),
        ("exposure", "over-cap") => {
            assert_eq!(terms.cap.cap, money(2_500_000));
            receipt.effect_bound = money(10_000_000);
            receipt.joint_bound = receipt.effect_bound;
        }
        ("exposure", "insufficient-kind") => receipt.kind = ExposureClaimKind::BudgetEstimate,
        _ => return Err(format!("uncovered {group} {name}")),
    }
    let evidence = StandingEvidence {
        scope: ((group, name) != ("basis", "none")).then_some(&scope),
        receipt: ((group, name) != ("exposure", "none")).then_some(&receipt),
        ..f.evidence()
    };
    intake::standing(name, m, spot(), f.input(), &terms, evidence, code);
    Ok(())
}

pub fn claim_pairs(cases: &Value) {
    use ExposureClaimKind::*;
    let f = Fixture::new();
    let kinds = [DeterministicBound, CalibratedRiskLimit, BudgetEstimate];
    let table = [
        [true, true, false],
        [false, true, false],
        [false, false, false],
    ];
    let mut i = 0;
    for (r, kind) in kinds.into_iter().enumerate() {
        for (c, claim) in kinds.into_iter().enumerate() {
            let covered = table[r][c];
            assert_eq!(
                cases[i],
                json!([format!("{kind:?}"), format!("{claim:?}"), covered])
            );
            assert_eq!(claim_kind_covers(kind, claim), covered);
            let terms = GrantTerms {
                exposure_claim: claim,
                ..f.terms.clone()
            };
            let basis = BasisScope {
                claim,
                ..f.basis.clone()
            };
            let receipt = ExposureBoundReceipt {
                kind,
                level: (kind == CalibratedRiskLimit).then(|| Rational::new(1, 20).unwrap()),
                ..f.meter.clone()
            };
            let evidence = StandingEvidence {
                scope: Some(&basis),
                receipt: Some(&receipt),
                ..f.evidence()
            };
            intake::standing(
                &format!("{kind:?} covering {claim:?}"),
                &f.matrix,
                spot(),
                f.input(),
                &terms,
                evidence,
                if covered { 0 } else { 321 },
            );
            i += 1;
        }
    }
    assert_eq!(cases.as_array().unwrap().len(), 9);
    assert_eq!(i, 9);
}

fn routes(f: &Fixture, cases: &Value) {
    let names = [
        "registered",
        "other-destination",
        "other-operation",
        "other-connector",
        "unregistered",
    ];
    assert_eq!(cases, &json!(names));
    for name in names {
        let mut reg = f.registration.clone();
        match name {
            "registered" | "unregistered" => {}
            "other-destination" => reg.destination = DestinationRef::new_checked(d(37)),
            "other-operation" => reg.operation = id(102),
            "other-connector" => reg.connector_op = "post_call".into(),
            _ => unreachable!(),
        }
        let input = OperationInput {
            registered: (name != "unregistered").then_some(&reg),
            ..f.input()
        };
        intake::standing(
            name,
            &f.matrix,
            spot(),
            input,
            &f.terms,
            f.evidence(),
            if name == "registered" { 0 } else { 308 },
        );
    }
    // Even changing both operation references together cannot reinterpret
    // the same normalized payload or release to a previously unknown row.
    for op in [id(102), id(999)] {
        let reg = RegisteredRoute {
            operation: op,
            ..f.registration.clone()
        };
        let input = OperationInput {
            operation: op,
            registered: Some(&reg),
            ..f.input()
        };
        intake::standing(
            "normalized operation mismatch",
            &f.matrix,
            spot(),
            input,
            &f.terms,
            f.evidence(),
            308,
        );
    }
}

fn roles(f: &Fixture, cases: &Value) {
    let keys = ["matching", "missing", "different", "repeated"];
    assert_eq!(cases, &json!(keys));
    let reg = intake::crew_route();
    let route = intake::bound(&reg);
    let bytes = payload("crew.call/1", "job");
    let input = OperationInput {
        operation: id(102),
        payload: &bytes,
        route: &route,
        registered: Some(&reg),
    };
    let q = AuthQuery {
        principal: PrincipalKind::Human,
        ..crew()
    };
    let [a, b, c] = [RoleRef(d(20)), RoleRef(d(21)), RoleRef(d(22))];
    for (name, roles) in keys.into_iter().zip([&[b, a][..], &[a], &[a, c], &[a, a]]) {
        intake::human(
            name,
            &f.matrix,
            q,
            input,
            &[a, b],
            roles,
            if name == "matching" { 0 } else { 312 },
        );
    }
}

fn policies(f: &Fixture, o: &Value) {
    assert_eq!(o["od02"], json!(["r3-real", "r4-real", "r4-sandbox"]));
    let q = AuthQuery {
        target: Target::Real,
        ..spot()
    };
    intake::standing(
        "R4 sandbox",
        &f.matrix,
        spot(),
        f.input(),
        &f.terms,
        f.evidence(),
        0,
    );
    intake::standing(
        "R4 real",
        &f.matrix,
        q,
        f.input(),
        &f.terms,
        f.evidence(),
        311,
    );
    let real = AuthQuery {
        principal: PrincipalKind::Human,
        mode: Mode::Recommend,
        rung: RUNGS[3],
        release: ReleaseType::HumanApproval,
        ..q
    };
    let (scope, status) = base::status();
    base::check(real, 0, 0, &scope, &status);
    let role = [RoleRef(d(18))];
    let reg = RegisteredRoute {
        target: Target::Real,
        ..f.registration.clone()
    };
    let route = intake::bound(&reg);
    let absent = OperationInput {
        route: &route,
        registered: None,
        ..f.input()
    };
    intake::human(
        "R3 real requires connector",
        &f.matrix,
        real,
        absent,
        &role,
        &role,
        308,
    );
    // Neither switch alone authorizes the other. No actual connector exists.
    let proposed = OperationInput {
        registered: Some(&reg),
        ..absent
    };
    let terms = GrantTerms {
        caveats: vec![Caveat::TargetIs(Target::Real)],
        ..f.terms.clone()
    };
    intake::standing(
        "registered but ceiling unchanged",
        &f.matrix,
        q,
        proposed,
        &terms,
        f.evidence(),
        311,
    );
    let mut raised = source::parse_matrix(&sandbox_seed()).unwrap();
    raised.envelope_real = "R4".into();
    raised.envelope_adr_ref = Some("example OD-02".into());
    let raised = PolicyMatrix::load(&toml::to_string(&raised).unwrap()).unwrap();
    intake::standing(
        "raised without route",
        &raised,
        q,
        absent,
        &terms,
        f.evidence(),
        308,
    );
    intake::standing(
        "raised with route",
        &raised,
        q,
        proposed,
        &terms,
        f.evidence(),
        0,
    );

    assert_eq!(
        o["od03"],
        json!([
            "disabled",
            "missing-model",
            "matching-model",
            "different-model"
        ])
    );
    let source = intake::seed();
    intake::contract(&PolicyMatrix::load(&source).unwrap(), f, d(14), 308);
    let mut policy = intake::od03(&source);
    let enabled = PolicyMatrix::load(&toml::to_string(&policy).unwrap()).unwrap();
    intake::contract(&enabled, f, d(14), 0);
    intake::contract(&enabled, f, d(15), 321);
    policy.od03.as_mut().unwrap().bounded_exposure_model.clear();
    assert!(
        PolicyMatrix::load(&toml::to_string(&policy).unwrap())
            .unwrap_err()
            .contains("policy_matrix_od03")
    );
}

fn inventory(m: &PolicyMatrix, operations: &Value) {
    use source::FieldKind::*;
    let rows: Vec<source::OperationSeed> = serde_json::from_value(operations.clone()).unwrap();
    assert_eq!(rows.len(), 26);
    let (scope, status) = base::status();
    let mut checked = 0;
    for (i, row) in rows.into_iter().enumerate() {
        assert_eq!(
            row.id as usize,
            i + 1,
            "operation inventory drift at {row:?}"
        );
        let slot = SLOTS.into_iter().find(|s| s.name() == row.slot).unwrap();
        let (mode, rung, release) = match row.id {
            1..=2 => (Mode::Sim, RUNGS[0], ReleaseType::Advice),
            3..=24 => (Mode::Sim, RUNGS[0], ReleaseType::SimApply),
            _ => (Mode::Replay, RUNGS[1], ReleaseType::Advice),
        };
        let q = AuthQuery {
            mode,
            rung,
            release,
            slot,
            desk: desk_kind(&row.desk).unwrap(),
            ..crew()
        };
        base::check(q, 0, checked, &scope, &status);
        let router = EffectRouter(m);
        for form in row.allowed_fields {
            let body = OperationPayload {
                schema: row.schema.parse().unwrap(),
                fields: form
                    .into_iter()
                    .map(|(field, kind)| {
                        let value = match kind {
                            Ref | OptionalRef => PayloadValue::Reference(d(27)),
                            Refs | NonemptyRefs => PayloadValue::References(vec![d(28)]),
                            Flag => PayloadValue::Flag(true),
                            Integer => PayloadValue::Integer(1),
                        };
                        (field, value)
                    })
                    .collect(),
            }
            .canonical_bytes();
            assert_eq!(
                router.payload(&q, id(row.id), &body).unwrap(),
                base::expected(release, 0).requirements().unwrap()
            );
            for other in [id(row.id % 26 + 1), id(999)] {
                let refusal = router.payload(&q, other, &body).unwrap_err();
                assert_eq!(refusal.code.raw(), 308, "{} {other:?}", row.schema);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 31);
    eprintln!("all {checked} registered forms, each paired with wrong and absent operation");
}

fn ceilings() {
    // In these cells the base policy admits every slot. This isolates the
    // desk check, including different ceilings on one commercial desk.
    let (scope, status) = base::status();
    let mut n = 0;
    for (desk, limits) in [
        ("Dispatch", &[(0, 3), (6, 3)][..]),
        ("Yard", &[(0, 3), (1, 3)]),
        ("Local", &[(0, 3), (1, 3)]),
        ("Crew", &[(5, 3)]),
        ("Power", &[(4, 4)]),
        ("Car", &[(2, 4), (4, 4)]),
        ("Operating plan", &[(1, 3)]),
        ("Maintenance", &[(1, 3)]),
        ("Commercial", &[(2, 5), (3, 3)]),
        ("Capital", &[(3, 3), (7, 3)]),
        ("Treasury", &[(3, 3), (7, 3)]),
        ("Strategy", &[(3, 3), (7, 3)]),
    ] {
        for (s, slot) in SLOTS.into_iter().enumerate() {
            for (r, rung) in RUNGS.into_iter().enumerate().skip(2) {
                let release = match (r, s) {
                    (2, _) => ReleaseType::ShadowLog,
                    (_, 0 | 6) => ReleaseType::Advice,
                    _ => ReleaseType::Draft,
                };
                let q = AuthQuery {
                    desk: desk_kind(desk).unwrap(),
                    rung,
                    slot,
                    mode: MODES[r.min(4)],
                    release,
                    ..crew()
                };
                let allowed = limits.iter().any(|&(index, top)| s == index && r <= top);
                base::check(q, if allowed { 0 } else { 308 }, n, &scope, &status);
                n += 1;
            }
        }
    }
    assert_eq!(n, 384);
    eprintln!("desk ceilings, {n} slot/rung probes");
}

pub fn exercise(o: &Value) -> Result<(), String> {
    assert_eq!(o.as_object().unwrap().len(), 9);
    let seed = source::parse_matrix(SEED).unwrap();
    assert_eq!(o["operations"], json!(seed.operations));
    assert_eq!(o["ceilings"], json!(seed.desk));
    inventory(PolicyMatrix::installed().unwrap(), &o["operations"]);
    ceilings();
    let f = Fixture::new();
    routes(&f, &o["route"]);
    roles(&f, &o["role"]);
    policies(&f, o);
    for (group, names, codes) in [
        ("basis", BASIS, [322, 0, 322, 322, 322, 322, 322, 0]),
        ("exposure", EXPOSURE, [321, 0, 321, 321, 321, 321, 309, 321]),
    ] {
        assert_eq!(o[group], json!(names));
        for (name, code) in names.into_iter().zip(codes) {
            scope_example(&f.matrix, &f, group, name, code)?;
        }
    }
    Ok(())
}

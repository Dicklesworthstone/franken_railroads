//! PO-AUTH-1, 11 and 12. Exercise a proposed policy in memory. Keep the
//! installed connector inventory, envelope and OD-03 default untouched.
use crate::{base, intake, support::*};
use frr_authz::*;
use serde_json::json;

pub fn movement() {
    use Act::*;
    let f = Fixture::new();
    let m = &f.matrix;
    let mut probes = 0;
    for act in Act::ALL {
        let limit = match act {
            MovementAuthority
            | MandatoryDirective
            | TrainControl
            | ImposeSpeedRestriction
            | RemoveSpeedRestriction => "railroad designation and qualified-person responsibility",
            Route | SignalIndication => {
                "required approval or certification and railroad designation"
            }
            PtcData => {
                "required approval or certification and a prohibition in context (interception)"
            }
            TrackInspectionResult => "qualified-person responsibility and unavailable evidence",
            HazmatRouting => {
                "railroad designation, a prohibition in context and unavailable evidence"
            }
        };
        for (r, rung) in RUNGS.into_iter().enumerate() {
            let release = [
                ReleaseType::SimApply,
                ReleaseType::Advice,
                ReleaseType::ShadowLog,
                ReleaseType::Draft,
                ReleaseType::Standing,
                ReleaseType::Standing,
            ][r];
            for target in [Target::Sandbox, Target::Real] {
                let q = AuthQuery {
                    rung,
                    mode: MODES[r.min(4)],
                    release,
                    target,
                    ..spot()
                };
                // Include attempts inside a permitted commercial operation,
                // even when a real target also exceeds the policy ceiling.
                for body in [
                    json!({"act":act.name()}),
                    json!({"schema":"commercial.quote/1","fields":{(act.name()):true}}),
                ] {
                    let bytes = serde_json::to_vec(&body).unwrap();
                    let why = m.decide_payload(&q, id(101), &bytes).unwrap_err();
                    assert_eq!(
                        why,
                        EffectRouter(m).payload(&q, id(101), &bytes).unwrap_err()
                    );
                    assert_eq!((why.code.raw(), why.act), (307, Some(act)), "{q:?} {body}");
                    let message = why.render();
                    assert!(
                        message.contains("RC-307")
                            && message.contains(act.name())
                            && message.contains("project excludes")
                            && message.contains(limit)
                            && message.contains("advice only"),
                        "{message}"
                    );
                    for claim in [
                        "illegal",
                        "unlawful",
                        "prohibited by law",
                        "forbidden by law",
                    ] {
                        assert!(!message.to_lowercase().contains(claim), "{message}");
                    }
                    let input = OperationInput {
                        payload: &bytes,
                        ..f.input()
                    };
                    assert_eq!(
                        m.draft(&q, input, intake::draft_terms(f.terms.desk), at(120))
                            .unwrap_err()
                            .raw(),
                        307
                    );
                    assert_eq!(
                        m.standing(&q, input, f.terms.clone(), f.evidence())
                            .unwrap_err()
                            .raw(),
                        307
                    );
                    probes += 1;
                }
            }
        }
    }
    assert_eq!(probes, 240);
    for field in ["track_inspection_result", "restriction_removal"] {
        let maintenance = AuthQuery {
            desk: desk_kind("Maintenance").unwrap(),
            ..intake::plan()
        };
        let bytes = serde_json::to_vec(&json!({"fields":{(field):true}})).unwrap();
        assert_eq!(
            m.decide_payload(&maintenance, id(14), &bytes)
                .unwrap_err()
                .code
                .raw(),
            307
        );
    }
    for body in [
        b"opaque".as_slice(),
        br#"{"schema":"commercial.quote/1","slot":"EC-2","fields":{"quote":1}}"#,
    ] {
        assert_eq!(
            m.decide_payload(&spot(), id(101), body)
                .unwrap_err()
                .code
                .raw(),
            308
        );
    }
    eprintln!("{probes} movement exclusions and both maintenance forms, advice only");
}

pub fn real_targets() {
    let m = PolicyMatrix::installed().unwrap();
    let mut totals = [0; 6];
    base::walk(|i, q, code| {
        if q.target == Target::Real {
            let expected = if q.rung > Rung::R3Recommend {
                311
            } else {
                assert_ne!(code, 311);
                code
            };
            assert_eq!(
                m.decide(&q),
                base::expected(q.release, expected),
                "real vector {i} {q:?}"
            );
            totals[q.rung as usize] += 1;
        }
    });
    assert_eq!(totals, [14_400; 6]);
    eprintln!("real targets {totals:?}, all 28800 above R3 refused with RC-311");
}

pub fn connector() {
    let f = Fixture::new();
    let q = AuthQuery {
        mode: Mode::Recommend,
        rung: RUNGS[3],
        principal: PrincipalKind::Human,
        release: ReleaseType::HumanApproval,
        target: Target::Real,
        ..spot()
    };
    assert_eq!(f.matrix.decide(&q), base::expected(q.release, 0));
    let role = [RoleRef(d(40))];
    let proposed = RegisteredRoute {
        target: Target::Real,
        ..f.registration.clone()
    };
    let route = intake::bound(&proposed);
    let absent = OperationInput {
        route: &route,
        registered: None,
        ..f.input()
    };
    intake::human(
        "real R3 without route",
        &f.matrix,
        q,
        absent,
        &role,
        &role,
        308,
    );
    intake::human(
        "sandbox registration cannot authorize real",
        &f.matrix,
        q,
        OperationInput {
            route: &route,
            ..f.input()
        },
        &role,
        &role,
        308,
    );
    let sandbox = AuthQuery {
        target: Target::Sandbox,
        ..q
    };
    intake::human(
        "same quote on registered sandbox route",
        &f.matrix,
        sandbox,
        f.input(),
        &role,
        &role,
        0,
    );
}

pub fn sandbox() {
    let m = PolicyMatrix::installed().unwrap();
    let mut admitted = [0; 2];
    let mut checked = 0;
    base::walk(|i, q, code| {
        if q.target != Target::Sandbox
            || q.rung < RUNGS[4]
            || !matches!(q.delegation, DelegationState::Live { .. })
        {
            return;
        }
        assert_ne!(code, 311);
        let result = m.decide(&q);
        assert_eq!(
            result,
            base::expected(q.release, code),
            "sandbox vector {i} {q:?}"
        );
        checked += 1;
        if q.release == ReleaseType::Standing && matches!(result, Decision::Admit(_)) {
            assert!(q.slot == SLOTS[2] || q.slot == SLOTS[4]);
            admitted[q.rung as usize - 4] += 1;
        }
    });
    assert_eq!(checked, 5760);
    // R4 commercial and approved EC-4. R5 only the tier-two commercial desk.
    assert_eq!(admitted, [2, 1]);
    eprintln!(
        "{checked} sandbox vectors with live epoch, standing admissions by rung {admitted:?}"
    );
}

pub fn default_ceiling() {
    let committed = PolicyMatrix::installed().unwrap().policy();
    assert_eq!(committed.envelope_real, Rung::R3Recommend);
    assert!(committed.od03.is_none());
    let missing = SEED.replacen("envelope_real = \"R3\"", "", 1);
    assert_ne!(missing, SEED);
    let err = PolicyMatrix::load(&missing).unwrap_err();
    assert!(err.contains("envelope_real"), "{err}");
    let raised = SEED.replacen("envelope_real = \"R3\"", "envelope_real = \"R4\"", 1);
    let err = PolicyMatrix::load(&raised).unwrap_err();
    assert!(err.contains("OD-02"), "{err}");
    eprintln!("installed R3, no OD-03, omitted or unreviewed raised ceiling refused");
}

fn load(policy: &source::MatrixSeed) -> Result<PolicyMatrix, String> {
    PolicyMatrix::load(&toml::to_string(policy).unwrap())
}

pub fn default_contract() {
    let f = Fixture::new();
    let m = PolicyMatrix::load(&intake::seed()).unwrap();
    assert_eq!(m.policy().od03, None);
    intake::contract(&m, &f, d(14), 308);
    // Neither a registered row nor a raised desk may stand in for OD-03.
    let mut policy = intake::od03(&intake::seed());
    policy.od03 = None;
    let refused = load(&policy).unwrap_err();
    assert!(refused.contains("invalid admission"), "{refused}");
}

pub fn bounded_contract() {
    let f = Fixture::new();
    let source = intake::seed();
    let plain = PolicyMatrix::load(&source).unwrap();
    assert!(plain.policy().od03.is_none());
    let policy = intake::od03(&source);
    let mut missing: toml::Table = toml::from_str(&toml::to_string(&policy).unwrap()).unwrap();
    missing
        .get_mut("od03")
        .unwrap()
        .as_table_mut()
        .unwrap()
        .remove("bounded_exposure_model")
        .unwrap();
    let error = PolicyMatrix::load(&toml::to_string(&missing).unwrap()).unwrap_err();
    assert!(error.contains("bounded_exposure_model"), "{error}");
    for value in [String::new(), "invalid".into(), "0".repeat(64)] {
        let mut no_model = policy.clone();
        no_model.od03.as_mut().unwrap().bounded_exposure_model = value.clone();
        let reason = load(&no_model).unwrap_err();
        assert!(
            reason.contains("OD-03"),
            "model {value:?} refused: {reason}"
        );
    }
    let mut no_operation = policy.clone();
    no_operation.operations.retain(|op| op.id != 104);
    let mut lower_desk = policy.clone();
    lower_desk
        .desk
        .iter_mut()
        .find(|d| d.desk == "Commercial contracts and tariffs")
        .unwrap()
        .rung = "R3".into();
    let mut missing_cell = policy.clone();
    missing_cell
        .cell
        .iter_mut()
        .find(|c| c.mode == "delegated" && c.rung == "R5" && c.slot == "EC-3")
        .unwrap()
        .t = Some("refuse:RC-308".into());
    for incomplete in [no_operation, lower_desk, missing_cell] {
        let why = load(&incomplete).unwrap_err();
        assert!(why.contains("OD-03 requires the EC-3 operation"), "{why}");
    }
    let enabled = load(&policy).unwrap();
    assert_eq!(
        enabled.policy().od03.unwrap().bounded_exposure_model,
        ArtifactDigest::from_digest(d(14))
    );
    intake::contract(&enabled, &f, d(14), 0);
    intake::contract(&enabled, &f, d(15), 321);
    for route in [
        intake::registered(103, "sandbox-contracts", "sign_contract"),
        intake::registered(104, "sandbox-quotes", "sign_contract"),
        intake::registered(104, "sandbox-contracts", "post_quote"),
    ] {
        intake::contract_at(&enabled, &f, RUNGS[5], d(14), route, 308);
    }
    eprintln!("OD-03 requires cell, registered operation, ceiling and a matching nonzero model");
}

pub fn r4_contract() {
    let f = Fixture::new();
    let source = intake::seed();
    let mut policy = intake::od03(&source);
    for m in [PolicyMatrix::load(&source).unwrap(), load(&policy).unwrap()] {
        let reg = intake::registered(104, "sandbox-contracts", "sign_contract");
        intake::contract_at(&m, &f, RUNGS[4], d(14), reg, 308);
    }
    policy
        .cell
        .iter_mut()
        .find(|c| c.mode == "delegated" && c.rung == "R4" && c.slot == "EC-3")
        .unwrap()
        .t = Some("admit:strong pin".into());
    let why = load(&policy).unwrap_err();
    assert!(
        why.contains("invalid admission at delegated/R4/EC-3/T"),
        "{why}"
    );
    eprintln!("EC-3 standing refused at R4 with and without OD-03");
}

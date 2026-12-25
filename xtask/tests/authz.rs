//! BD-0122. Compare every byte, including the actual envelope code.
use std::{fs, path::Path, process::Command};
use xtask::authz::{OUTPUTS, SOURCE, generate, verify};

#[test]
fn gen_authz_empty_diff() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let input = fs::read_to_string(root.join(SOURCE)).unwrap();
    let outputs = generate(&input).unwrap();
    let read = |path: &str| fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    verify(&outputs, read).unwrap();
    for (path, body) in OUTPUTS.into_iter().zip(&outputs) {
        eprintln!(
            "{path}: {} bytes, {}",
            body.len(),
            frr_core::Digest::hash(body.as_bytes())
        );
        assert!(!body.is_empty());
    }
    assert_eq!(outputs, generate(&input).unwrap());
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["gen-authz", "--check"])
        .output()
        .unwrap();
    let log = String::from_utf8(result.stderr).unwrap();
    eprintln!("{log}");
    assert!(result.status.success() && log.contains("empty diff"));
    assert!(log.contains("9 licence cases") && log.contains("4 licence cases"));

    let mut plant = outputs.clone();
    plant[1] = plant[1].replace("RELEASE_RUNGS.contains(&q.rung)", "true");
    assert_ne!(plant[1], outputs[1]);
    let drift = verify(&plant, read).unwrap_err();
    assert_eq!(drift, format!("gen-authz-diff: {}", OUTPUTS[1]));
    for absent in OUTPUTS {
        let drift = verify(&outputs, |p| {
            if p == absent {
                Err(format!("missing {p}"))
            } else {
                read(p)
            }
        })
        .unwrap_err();
        assert!(drift.contains(absent), "{drift}");
    }
}

#[test]
fn authority_consumers_match_installed_table() {
    use frr_authz::*;
    let m = PolicyMatrix::installed().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    assert_eq!(
        m,
        &PolicyMatrix::load(&fs::read_to_string(root.join(SOURCE)).unwrap()).unwrap()
    );
    let document = |i: usize| {
        serde_json::from_str::<serde_json::Value>(
            &fs::read_to_string(root.join(OUTPUTS[i])).unwrap(),
        )
        .unwrap()
    };
    let schemas = document(2);
    let help = document(3);
    assert_eq!(help["matrix"], m.policy().digest.to_string());
    assert_eq!(
        help["tools"].as_array().unwrap().len(),
        m.policy().operations.rows.len()
    );
    let scope = StatusScope {
        draft: Digest::from_bytes([0x11; 32]),
        route: RouteRef::new_checked(Digest::from_bytes([0x22; 32])),
    };
    let status = decode_release_status(
        include_bytes!("../../fixtures/authz/release-status/in-scope.json"),
        &scope,
    )
    .unwrap();
    let rows = schemas["oneOf"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    let mut seen = std::collections::BTreeSet::new();
    for (mode, rung, slot, desk, release, principal, authorized) in [
        (
            Mode::Sim,
            RUNGS[0],
            SLOTS[5],
            "Crew",
            ReleaseType::SimApply,
            PrincipalKind::Llm,
            false,
        ),
        (
            Mode::Replay,
            RUNGS[1],
            SLOTS[0],
            "Dispatch",
            ReleaseType::Advice,
            PrincipalKind::Llm,
            false,
        ),
        (
            Mode::Shadow,
            RUNGS[2],
            SLOTS[2],
            "Commercial",
            ReleaseType::ShadowLog,
            PrincipalKind::Llm,
            false,
        ),
        (
            Mode::Recommend,
            RUNGS[3],
            SLOTS[5],
            "Crew",
            ReleaseType::Draft,
            PrincipalKind::Llm,
            false,
        ),
        (
            Mode::Recommend,
            RUNGS[3],
            SLOTS[5],
            "Crew",
            ReleaseType::HumanApproval,
            PrincipalKind::Human,
            false,
        ),
        (
            Mode::Delegated,
            RUNGS[4],
            SLOTS[2],
            "Commercial",
            ReleaseType::Standing,
            PrincipalKind::Llm,
            true,
        ),
    ] {
        let q = AuthQuery {
            mode,
            rung,
            slot,
            release,
            principal,
            target: Target::Sandbox,
            desk: desk_kind(desk).unwrap(),
            pin: Pin::Strong,
            delegation: DelegationState::Live {
                epoch: DelegationEpoch(3),
            },
            exposure_fits: true,
        };
        let wanted = m.decide(&q);
        let (receipt, schema) = ReceiptRules(m).plan(&q);
        assert!(matches!(wanted, Decision::Admit(_)), "{q:?}");
        assert_eq!(wanted, receipt);
        let schema = schema.unwrap();
        assert!(seen.insert(schema));
        assert!(rows.iter().any(|row| {
            row["properties"]["schema"]["const"] == schema
                && row["properties"]["matrix"]["const"] == m.policy().digest.to_string()
                && row["properties"]["slot"]["enum"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s == slot.name())
        }));
        assert_eq!(EffectRouter(m).route(&q), wanted);
        let e = EnvelopeRules(m).render(&q, &scope, Some(&status));
        eprintln!("{mode:?} {release:?} {schema} -> {e:?}");
        assert_eq!(e.decision, wanted);
        assert_eq!(e.execution_authorized(), authorized);
        assert!(
            !EnvelopeRules(m)
                .render(&q, &scope, None)
                .execution_authorized()
        );
        let wrong = StatusScope {
            draft: Digest::from_bytes([3; 32]),
            ..scope
        };
        assert!(
            !EnvelopeRules(m)
                .render(&q, &wrong, Some(&status))
                .execution_authorized()
        );
    }
}

/// BD-0123. Require the exact vector file and a meaningful response to a
/// narrowed policy. An emitter copying the installed files fails the latter.
#[test]
fn regeneration_empty_diff() {
    use frr_authz::source::parse_matrix;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let text = fs::read_to_string(root.join(SOURCE)).unwrap();
    let generated = generate(&text).unwrap();
    for (path, expected) in OUTPUTS.into_iter().zip(&generated) {
        let actual = fs::read(root.join(path)).unwrap();
        assert!(actual == expected.as_bytes(), "gen-authz drift at {path}");
    }
    let mut seed = parse_matrix(&text).unwrap();
    let crew = seed
        .cell
        .iter_mut()
        .find(|row| row.mode == "recommend" && row.rung == "R3" && row.slot == "EC-4 other")
        .unwrap();
    assert_eq!(crew.d.as_deref(), Some("admit"));
    crew.d = Some("refuse:RC-308".into());
    let narrower = generate(&toml::to_string(&seed).unwrap()).unwrap();
    let cells = |body: &str| {
        let json: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(json["vectors"], 172_800);
        json["cells"].as_array().unwrap().clone()
    };
    let original = cells(&generated[5]);
    let after = cells(&narrower[5]);
    assert_eq!((original.len(), after.len()), (1440, 1440));
    let changed: Vec<_> = after
        .iter()
        .zip(&original)
        .filter_map(|(new, old)| (old != new).then_some(new))
        .collect();
    assert_eq!(changed, [&serde_json::json!([3, 3, 5, 3, [[120, 308]]])]);
    eprintln!(
        "all six files byte-identical, denying crew drafts changed only recommend/R3/EC-4 other/D"
    );
}

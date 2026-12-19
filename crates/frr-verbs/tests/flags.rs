//! BD-0055 PO-CAB-1. Compare the files a consumer actually sees with the
//! complete registry, then check the envelope type and the schema separately.
use frr_core::{
    Digest,
    ids::{
        BeliefRev, CompanyId, DeskId, FieldPath, Mode, PrincipalId, ProviderLaneId, SnapshotRef,
        Target, WorldGeneration, WorldId,
    },
    key::DpKey,
    refusal::Anchor,
    time::Tick,
};
use frr_verbs::{
    Cursor, Envelope, NextAction, Omitted, Preconditions, Registry, ReqId, RetryDisposition,
    TypedArgs, Warning, schema,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

fn files() -> (Registry, BTreeMap<String, String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reg =
        Registry::parse(&fs::read_to_string(root.join("registries/verbs.toml")).unwrap()).unwrap();
    let mut have = BTreeMap::new();
    for dir in ["verbs", "envelope"] {
        for entry in fs::read_dir(root.join("schemas").join(dir)).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{dir}/{}", path.file_name().unwrap().to_str().unwrap());
            assert!(
                have.insert(name, fs::read_to_string(path).unwrap())
                    .is_none()
            );
        }
    }
    assert!(!reg.verbs.is_empty());
    assert_eq!(schema::check_schemas(&reg, &have), Vec::<String>::new());
    eprintln!(
        "{} schema files including {} registered events",
        have.len(),
        reg.verbs.len()
    );
    (reg, have)
}

#[test]
fn golden_flags_all_schemas() {
    let (reg, have) = files();
    let expected = json!({"movement_authority_issued":false,"track_safety_signoff":false,
        "regulatory_compliance_claim":false,"real_carrier_forecast":false});
    for entry in reg.verbs {
        let file = format!("envelope/{}", schema::file_name(&entry.event));
        let schema: Value = serde_json::from_str(&have[&file]).unwrap();
        let minimal = Envelope::new(
            entry.event,
            ReqId("minimal".into()),
            Mode::Sim,
            Anchor {
                belief_rev: BeliefRev(1),
                snapshot: None,
            },
            (),
        );
        let mut full = minimal.clone();
        full.anchor.snapshot = Some(SnapshotRef::from_digest(Digest::hash(b"snapshot")));
        let world = WorldId::new(1);
        full.world = Some(world);
        full.target = Some(Target::Sandbox);
        full.provider_lane = Some(ProviderLaneId::new(3));
        full.certificate = Some(Digest::hash(b"certificate"));
        full.page.next_cursor = Some(Cursor::new(vec![1]));
        full.warnings.push(Warning {
            code: "degraded.read_only".into(),
            detail: Some("isolated".into()),
        });
        let next = NextAction {
            verb: entry.verb.name,
            schema: entry.verb.input,
            args: TypedArgs(vec![1]),
            missing: vec![FieldPath("data.x".into())],
            pre: Preconditions {
                anchor: full.anchor.clone(),
                principal: PrincipalId::new(1),
                dp: Some(DpKey {
                    world,
                    generation: WorldGeneration(1),
                    raised_at: Tick::new(0),
                    priority: 0,
                    company: CompanyId::new(1),
                    desk: DeskId::OpPlan,
                    seq: 1,
                }),
            },
            why: "follow page".into(),
            retry: RetryDisposition::Fresh,
            render: Some("frr next".into()),
        };
        full.budget.truncated = true;
        full.budget.omitted.push(Omitted {
            path: FieldPath("data.rows".into()),
            count: 1,
            fetch: next.clone(),
        });
        full.next_actions.push(next);
        full.replayed = true;
        #[cfg(feature = "mut-flag-setter")]
        full.set_movement_authority(true);
        for env in [minimal, full] {
            let line = env.to_ndjson_line(|()| json!({}));
            let v: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(v["event"], schema["$id"], "{file}");
            assert_eq!(v["flags"], expected, "{file}");
            assert_eq!(v["effect"]["execution_authorized"], false, "{file}");
        }
    }
}

#[test]
fn schema_const_false() {
    let (_, mut have) = files();
    assert!(schema::flags_not_const(&have).is_empty());
    let (path, text) = have
        .iter_mut()
        .find(|(path, _)| path.starts_with("envelope/"))
        .unwrap();
    let mut planted: Value = serde_json::from_str(text).unwrap();
    planted["properties"]["flags"]["properties"]["track_safety_signoff"] =
        json!({"type":"boolean"});
    *text = planted.to_string();
    let expected = path.clone();
    eprintln!("boolean in place of const false must single out {expected}");
    assert_eq!(schema::flags_not_const(&have), [expected]);
}

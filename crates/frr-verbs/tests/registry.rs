//! BD-0052 tests 1-18 over the checked-in seed `registries/verbs.toml` and the planted registries in
//! `tests/fixtures/{planted,extra}/`. Mutants: mut-verbs-skip-collision-check (5),
//! mut-verbs-admin-mcp-allowed (6), mut-verbs-budget-optional (7), mut-verbs-capability-unchecked (8),
//! mut-verbs-const-true-flag (10), mut-verbs-count-ops-as-verbs (16), mut-verbs-consolidation-as-alias (17).

use std::path::PathBuf;

use frr_core::digest::Digest;
use frr_core::ids::{
    BeliefRev, FieldPath, Mode, PrincipalId, ProviderLaneId, SchemaId, SnapshotRef, Target, WorldId,
};
use frr_core::refusal::Anchor;
use frr_verbs::registry::{
    self, CursorKind, RefusalTable, Registry, RegistryError, SubjectTable, VerbForm, VerbKind,
    VerbName, cli_name, cli_name_with_op, mcp_tool_name,
};
use frr_verbs::{
    Cursor, Envelope, NextAction, Omitted, Preconditions, ReqId, RetryDisposition, TypedArgs,
    Warning, est_tokens, schema,
};
use serde_json::json;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn seed() -> Registry {
    Registry::parse(
        &std::fs::read_to_string(repo().join("registries/verbs.toml")).expect("seed file"),
    )
    .expect("seed loads")
}

#[test]
fn offline_rebuild_spelling_preserves_wire_strings() {
    use frr_verbs::grammar::{Input, Readiness};
    let r = seed();
    let v = r.lookup("src.interpret").unwrap();
    let input = Input::parse(
        v,
        [],
        [
            (3, "--rebuild", None),
            (4, "--offline", None),
            (5, "--scope", Some("golden")),
        ],
    )
    .unwrap();
    assert_eq!(
        input.fields(),
        &json!({"offline":"true","rebuild":"true","scope":"golden"})
    );
    assert_eq!(input.readiness(), Readiness::NeedsKey);
    for flag in ["--offline", "--rebuild"] {
        let request = Input::parse(v, [], [(3, flag, Some("request"))]).unwrap();
        assert_eq!(request.fields()[&flag[2..]], "request");
        assert!(Input::parse(v, [], [(3, flag, None), (4, flag, None)]).is_err());
        assert!(Input::parse(r.lookup("src.compare").unwrap(), [], [(3, flag, None)]).is_err());
    }
    assert!(Input::parse(v, [], [(3, "--scope", None)]).is_err());
    assert!(r.lookup("src.rebuild").is_none());
    println!("OR2-35 bare switches, old valued requests, duplicate and wrong verb controls");
}

fn tables() -> (RefusalTable, SubjectTable) {
    let r = std::fs::read_to_string(repo().join("registries/refusals.toml")).unwrap();
    let c = std::fs::read_to_string(repo().join("crates/frr-harness/data/criteria.toml")).unwrap();
    (
        registry::load_refusal_table(&r).unwrap(),
        registry::load_subject_table(&c).unwrap(),
    )
}

fn all_errors(reg: &Registry) -> Vec<RegistryError> {
    let (r, s) = tables();
    let mut e = reg.validate();
    e.extend(reg.validate_links(&r, &s));
    e
}

fn fixture(sub: &str, name: &str) -> Vec<RegistryError> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/{sub}/{name}.toml"));
    let errors = match Registry::parse(&std::fs::read_to_string(&path).expect("fixture file")) {
        Ok(reg) => all_errors(&reg),
        Err(e) => vec![e],
    };
    eprintln!(
        "{sub}/{name}: {:?}",
        errors.iter().map(RegistryError::kind).collect::<Vec<_>>()
    );
    errors
}

fn has(errors: &[RegistryError], kind: &str) -> bool {
    errors.iter().any(|e| e.kind() == kind)
}

/// Test 1.
#[test]
fn registry_loads_and_validates() {
    let reg = seed();
    let errors = all_errors(&reg);
    assert!(errors.is_empty(), "seed errors: {errors:?}");
    assert_eq!(reg.verbs.len(), 94);
    for e in &reg.verbs {
        let s = e.verb.surfaces;
        assert!(
            s.cli || s.mcp || s.tui || s.annex,
            "{} reaches no surface",
            e.verb.name.0
        );
        assert_ne!(e.verb.input, e.verb.output, "{}", e.verb.name.0);
    }
}

/// Test 2.
#[test]
fn refusal_codes_registered() {
    let (refusals, _) = tables();
    for e in &seed().verbs {
        for (code, exit) in &e.refusal_exits {
            assert_eq!(
                refusals.get(&code.raw()),
                Some(&Some(*exit)),
                "{} RC-{}",
                e.verb.name.0,
                code.raw()
            );
        }
    }
    let planted = fixture("planted", "unregistered_refusal");
    assert!(planted.contains(&RegistryError::UnregisteredRefusal {
        verb: "a.go".into(),
        code: 898
    }));
    assert!(has(
        &fixture("extra", "refusal_exit_mismatch"),
        "RefusalExitMismatch"
    ));
}

/// Test 3.
#[test]
fn cluster_max_seven() {
    assert!(
        fixture("planted", "eighth_decide_verb").contains(&RegistryError::ClusterTooLarge {
            cluster: "decide".into(),
            count: 8
        })
    );
    let counts = seed().cluster_counts();
    eprintln!("clusters: {counts:?}");
    assert_eq!(
        (
            counts["net"],
            counts["src"],
            counts["decide"],
            counts["eval"]
        ),
        (7, 7, 6, 7)
    );
    assert!(counts.values().all(|n| *n <= registry::MAX_CLUSTER));
}

/// Test 4.
#[test]
fn name_rendering() {
    assert_eq!(cli_name("observe.reports"), "frr observe reports");
    assert_eq!(mcp_tool_name("observe.reports"), "observe_reports");
    assert_eq!(mcp_tool_name("eval.audit-task"), "eval_audit_task");
    assert_eq!(cli_name("net.rail-profile"), "frr net rail-profile");
    assert_eq!(mcp_tool_name("net.rail-profile"), "net_rail_profile");
    assert_eq!(
        cli_name_with_op("src.candidate", "admit"),
        "frr src candidate admit"
    );
    let tools = seed().mcp_tools();
    assert_eq!(
        tools
            .iter()
            .filter(|t| t.as_str() == "src_candidate")
            .count(),
        1
    );
    assert!(
        !tools.iter().any(|t| t.starts_with("src_candidate_")),
        "an op never renders its own tool"
    );
}

/// Test 5.
#[test]
fn name_collision_refused() {
    let errors = fixture("planted", "mcp_collision");
    assert!(
        has(&errors, "McpCollision"),
        "w.x-y and w.x_y share the MCP tool w_x_y"
    );
    assert!(
        has(&errors, "CliCollision"),
        "w.x-y and w.x_y share the CLI command frr w x-y"
    );
}

/// Test 6.
#[test]
fn admin_never_in_mcp() {
    assert!(
        fixture("planted", "admin_in_mcp").contains(&RegistryError::AdminInMcp {
            verb: "a.purge".into()
        })
    );
    let reg = seed();
    let admins: Vec<&str> = reg
        .verbs
        .iter()
        .filter(|e| e.verb.kind == VerbKind::Admin)
        .map(|e| e.verb.name.0.as_str())
        .collect();
    assert!(admins.contains(&"eval.qualify"));
    assert!(
        reg.verbs
            .iter()
            .filter(|e| e.verb.kind == VerbKind::Admin)
            .all(|e| !e.verb.surfaces.mcp)
    );
    let docs = schema::robot_docs(&reg, &tables().1);
    for row in docs["verbs"].as_array().unwrap() {
        if admins.contains(&row["verb"].as_str().unwrap()) {
            assert_eq!(
                (row["admin"].clone(), row["mcp"].clone()),
                (json!(true), json!(null)),
                "{row}"
            );
        }
    }
}

/// Test 7.
#[test]
fn growable_verbs_need_budget_and_paging() {
    assert!(has(
        &fixture("planted", "growable_without_budget"),
        "GrowableWithoutBudget"
    ));
    assert!(has(
        &fixture("extra", "paging_without_limits"),
        "PagingWithoutLimits"
    ));
    let reg = seed();
    for e in &reg.verbs {
        let n = e.verb.name.0.as_str();
        if n.ends_with(".list") || n == "desk.pending" || n == "run.until" {
            assert!(e.verb.budget.is_some(), "{n} has no token budget");
        }
        if let Some(p) = e.verb.paging {
            assert_eq!(
                (p.limit_default, p.limit_max),
                (registry::LIMIT_DEFAULT, registry::LIMIT_MAX),
                "{n}"
            );
            let want = if n == "observe.reports" {
                CursorKind::Report
            } else {
                CursorKind::Page
            };
            assert_eq!(p.cursor, want, "{n}");
        }
    }
}

/// Test 8.
#[test]
fn capability_link_resolves() {
    assert!(fixture("planted", "dangling_capability").contains(
        &RegistryError::UnknownCapability {
            verb: "a.read".into(),
            capability: "M9.exit.GATE-NOPE-1".into()
        }
    ));
    let reg = seed();
    let (_, subjects) = tables();
    let docs = schema::robot_docs(&reg, &subjects);
    for (e, row) in reg.verbs.iter().zip(docs["verbs"].as_array().unwrap()) {
        let want = match &e.capability {
            None => "unlinked",
            Some(c) if subjects[c] => "present",
            Some(_) => "missing",
        };
        assert_eq!(row["capability_status"], want, "{}", e.verb.name.0);
    }
    assert!(reg.verbs.iter().filter(|e| e.capability.is_some()).count() >= 80);
}

/// Test 9.
#[test]
fn release_verbs_cli_refusal_only() {
    let reg = seed();
    let release: Vec<_> = reg
        .verbs
        .iter()
        .filter(|e| {
            let n = e.verb.name.0.as_str();
            n.starts_with("release.") || n == "authority.mint" || n.starts_with("delegation.")
        })
        .collect();
    assert_eq!(release.len(), 7);
    for e in release {
        assert_eq!(
            e.verb.refusals.iter().map(|c| c.raw()).collect::<Vec<_>>(),
            [312],
            "{}",
            e.verb.name.0
        );
        assert!(!e.frr_handler && !e.verb.surfaces.mcp, "{}", e.verb.name.0);
    }
    assert!(has(
        &fixture("extra", "release_with_handler"),
        "ReleaseVerbInFrr"
    ));
}

fn anchor() -> Anchor {
    Anchor {
        belief_rev: BeliefRev(9812),
        snapshot: Some(SnapshotRef::from_digest(Digest::hash(b"session state"))),
    }
}

/// Test 10.
#[test]
fn envelope_flags_always_false() {
    let reg = seed();
    let falses = json!({"movement_authority_issued": false, "track_safety_signoff": false, "regulatory_compliance_claim": false, "real_carrier_forecast": false});
    for e in &reg.verbs {
        let minimal = Envelope::new(
            e.event.clone(),
            ReqId("q:1".into()),
            Mode::Sim,
            anchor(),
            (),
        );
        let mut full = Envelope::new(
            e.event.clone(),
            ReqId("q:2".into()),
            Mode::Recommend,
            anchor(),
            (),
        );
        full.world = Some(WorldId::new(7));
        full.target = Some(Target::Sandbox);
        full.provider_lane = Some(ProviderLaneId::new(3));
        full.certificate = Some(Digest::hash(b"cert"));
        full.page.next_cursor = Some(Cursor::new(vec![1, 2, 3]));
        full.warnings.push(Warning {
            code: "w".into(),
            detail: Some("d".into()),
        });
        let fetch = NextAction {
            verb: VerbName(e.verb.name.0.clone()),
            schema: e.verb.input.clone(),
            args: TypedArgs(vec![0]),
            missing: vec![FieldPath("data.x".into())],
            pre: Preconditions {
                anchor: anchor(),
                principal: PrincipalId::new(1),
                dp: None,
            },
            why: "more".into(),
            retry: RetryDisposition::Fresh,
            render: None,
        };
        full.budget.omitted.push(Omitted {
            path: FieldPath("data.rows".into()),
            count: 5,
            fetch: fetch.clone(),
        });
        full.next_actions.push(fetch);
        full.replayed = true;
        for env in [&minimal, &full] {
            let v = env.to_json(|()| json!({}));
            assert_eq!(v["flags"], falses, "{}", e.verb.name.0);
            assert_eq!(v["effect"]["execution_authorized"], json!(false));
            assert!(!env.execution_authorized());
        }
    }
    assert!(schema::flags_not_const(&schema::generate(&reg)).is_empty());
}

/// Test 11: the compile-fail proofs are rustdoc `compile_fail` blocks in `src/envelope.rs` (no
/// trybuild dependency), each beside a compiling control; this test keeps them from being dropped.
#[test]
fn no_flag_setter() {
    let src =
        std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/envelope.rs"))
            .unwrap();
    assert!(
        src.matches("//! ```compile_fail").count() >= 4,
        "flag and effect compile-fail proofs present"
    );
    assert!(
        src.contains("e.effect.execution_authorized = true")
            && src.contains("e.flags = Default::default()")
    );
    assert!(
        !src.contains("pub flags") && !src.contains("pub effect") && !src.contains("fn set_"),
        "no public flag field or setter"
    );
}

/// Test 12.
#[test]
fn protocol_scalars_typed() {
    assert!(
        fixture("extra", "naked_quantity").contains(&RegistryError::NakedQuantity {
            verb: "a.cost".into(),
            field: "cost".into()
        })
    );
    let reg = seed();
    let status = reg
        .verbs
        .iter()
        .find(|e| e.verb.name.0 == "run.status")
        .unwrap();
    let out = schema::output_schema(status);
    assert_eq!(out["properties"]["tick"]["type"], "integer");
    assert!(out["properties"]["tick"]["maximum"].is_number());
}

fn walk(
    dir: &std::path::Path,
    base: &std::path::Path,
    out: &mut std::collections::BTreeMap<String, String>,
) {
    for entry in std::fs::read_dir(dir).expect("schemas dir").flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk(&p, base, out);
        } else {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, std::fs::read_to_string(&p).unwrap());
        }
    }
}

#[test]
fn fixture_examples_bind_argv_capability_and_golden() {
    let seed = std::fs::read_to_string(repo().join("registries/verbs.toml")).unwrap();
    let digest = Digest::hash(b"parser test only\n");
    let row = format!(
        r#"{{fixture="shortline",request=["world","new","--seed","42"],golden="{digest}"}}"#
    );
    let parse = |rows: &str| {
        Registry::parse(&seed.replacen("[[verb]]", &format!("[[verb]]\nexamples = [{rows}]"), 1))
    };
    let reg = parse(&row).unwrap();
    let examples = &reg
        .verbs
        .iter()
        .find(|v| v.verb.name.0 == "world.new")
        .unwrap()
        .verb
        .examples;
    assert_eq!(examples.len(), 1);
    assert_eq!(examples[0].fixture.0, "shortline");
    assert_eq!(examples[0].request, br#"["world","new","--seed","42"]"#);
    assert_eq!(examples[0].golden, digest);
    for invalid in [
        row.replace("shortline", "../escape"),
        row.replace("new", "list"),
        row.replace(&digest.to_string(), "missing"),
        format!("{row},{row}"),
    ] {
        assert!(parse(&invalid).is_err(), "accepted {invalid}");
    }
    eprintln!("fixture argv, digest and duplicate identity checked");
}

/// BD-0038. Read to run without reinterpreting historical requests.
#[test]
fn net_replay_is_a_keyed_run_and_preserves_prior_wire_bytes() {
    use frr_verbs::grammar::Input;
    use sha2::{Digest as _, Sha256};
    let reg = seed();
    let row = reg.lookup("net.replay").unwrap();
    assert_eq!(row.provenance.owner, "BD-0038");
    assert_eq!(row.verb.kind, VerbKind::Run);
    assert!(row.verb.idem.takes_key);
    assert_eq!(row.verb.caps.0, ["net:run"]);
    assert_eq!(row.verb.input.to_string(), "frr.net.replay.input/2");
    let old = format!("b3:{}", Digest::hash(b"old release"));
    let new = format!("b3:{}", Digest::hash(b"new release"));
    let body = json!({"old":old,"new":new,"key":"replay-1"});
    assert_eq!(Input::from_wire(row, body.clone()).unwrap().fields(), &body);
    for missing in ["old", "new", "key"] {
        let mut broken = body.clone();
        broken.as_object_mut().unwrap().remove(missing);
        assert!(Input::from_wire(row, broken).is_err(), "{missing}");
    }
    for value in [
        json!(""),
        json!("latest"),
        json!(7),
        json!(old.to_uppercase()),
        json!(format!("{new}\n")),
    ] {
        for field in ["old", "new"] {
            let mut broken = body.clone();
            broken[field] = value.clone();
            assert!(Input::from_wire(row, broken).is_err(), "{field}={value}");
        }
    }
    let generated = schema::generate(&reg);
    let original = &generated["verbs/frr.net.replay.input.v1.json"];
    let sha = format!("{:x}", Sha256::digest(original.as_bytes()));
    eprintln!(
        "net.replay historical v1 {sha}, live v2 flags {:?}",
        row.flags
    );
    assert_eq!(
        sha,
        "36cdd252116b44c03c0194f13145c59506ea8c8a7b400a3579c70a7d37bdb761"
    );
}

#[test]
fn regime_audit_is_a_keyed_run_with_a_preserved_read_input() {
    use frr_verbs::grammar::Input;
    use sha2::{Digest as _, Sha256};
    let reg = seed();
    let row = reg.lookup("regime.audit").unwrap();
    assert_eq!(row.provenance.owner, "BD-0089");
    assert_eq!(row.verb.kind, VerbKind::Run);
    assert!(row.verb.idem.takes_key);
    assert_eq!(row.verb.caps.0, ["regime:run"]);
    assert_eq!(row.verb.input.to_string(), "frr.regime.audit.input/2");
    assert_eq!(
        row.verb
            .refusals
            .iter()
            .map(|r| r.raw())
            .collect::<Vec<_>>(),
        [612, 613]
    );
    let input = json!({"key":"audit-1", "register":"audit cut.json", "blobs":"snapshots"});
    assert_eq!(
        Input::from_wire(row, input.clone()).unwrap().fields(),
        &input
    );
    for name in ["register", "key", "blobs"] {
        let mut body = input.clone();
        body.as_object_mut().unwrap().remove(name);
        assert_eq!(
            Input::from_wire(row, body).is_ok(),
            name == "blobs",
            "missing {name}"
        );
    }
    for value in [
        json!(""),
        json!(false),
        json!("line\nbreak"),
        json!("null\u{0}byte"),
    ] {
        for name in ["register", "blobs"] {
            let mut body = input.clone();
            body[name] = value.clone();
            assert!(Input::from_wire(row, body).is_err(), "{name}={value}");
        }
    }
    let schemas = schema::generate(&reg);
    let old = &schemas["verbs/frr.regime.audit.input.v1.json"];
    let sha = format!("{:x}", Sha256::digest(old.as_bytes()));
    eprintln!(
        "regime.audit prior input sha256 {sha}, flags {:?}",
        row.flags
    );
    assert_eq!(
        sha,
        "12132a53d33f710078a4f366d8ccbbb37e7942a39ad31ac2bf0a515951e451a0"
    );
}

/// Test 13.
#[test]
fn schema_regeneration_empty_diff() {
    let mut have = std::collections::BTreeMap::new();
    walk(&repo().join("schemas"), &repo().join("schemas"), &mut have);
    let diff = schema::check_schemas(&seed(), &have);
    assert!(
        diff.is_empty(),
        "schemas/ drifted from the registry: {diff:?}"
    );
}

/// Test 14.
#[test]
fn est_tokens_estimator() {
    assert_eq!(est_tokens(&"a".repeat(4001)), 1001);
    assert_eq!(est_tokens(&"a".repeat(4000)), 1000);
    assert_eq!(est_tokens(""), 0);
    assert_eq!("€".len(), 3);
    assert_eq!(est_tokens("€"), 1);
    assert_eq!(est_tokens("€€"), 2, "6 bytes round up to 2");
}

/// Test 15.
#[test]
fn owner_rows_labelled() {
    assert!(has(
        &fixture("planted", "unlabelled_owner_row"),
        "UnlabelledOwnerRow"
    ));
    let reg = seed();
    let docs = schema::robot_docs(&reg, &tables().1);
    let mut owner_rows = 0;
    for (e, row) in reg.verbs.iter().zip(docs["verbs"].as_array().unwrap()) {
        if e.provenance.origin == "owner-proposed" {
            owner_rows += 1;
            assert!(!e.provenance.owner.is_empty());
            assert_eq!(
                e.provenance.label.as_deref(),
                Some("HYPOTHESIS"),
                "{}",
                e.verb.name.0
            );
            assert_eq!(row["label"], "HYPOTHESIS");
        }
    }
    assert_eq!(
        owner_rows, 47,
        "§31.3 owner list (14) plus the OR2-35 round-3 and round-4 rows (33)"
    );
    assert!(reg.verbs.iter().any(|e| e.verb.name.0 == "session.renew"));
}

/// Test 16.
#[test]
fn subcommands_not_counted() {
    let reg = seed();
    let rights = reg
        .verbs
        .iter()
        .find(|e| e.verb.name.0 == "net.rights")
        .unwrap();
    let candidate = reg
        .verbs
        .iter()
        .find(|e| e.verb.name.0 == "src.candidate")
        .unwrap();
    assert_eq!((rights.ops.len(), candidate.ops.len()), (2, 5));
    let counts = reg.cluster_counts();
    assert_eq!(
        (counts["net"], counts["src"]),
        (7, 7),
        "each op-bearing verb counts once"
    );
    let tools = reg.mcp_tools();
    assert_eq!(
        tools.iter().filter(|t| t.as_str() == "net_rights").count(),
        1
    );
    assert_eq!(
        schema::input_schema(rights)["properties"]["op"]["enum"],
        json!(["query", "parity"])
    );
    assert!(fixture("planted", "op_kind_mismatch").contains(
        &RegistryError::SubcommandKindMismatch {
            verb: "a.read".into(),
            op: "purge".into()
        }
    ));
}

/// Test 17.
#[test]
fn consolidated_names_not_dispatched() {
    let reg = seed();
    assert_eq!(reg.consolidated.len(), 14);
    for c in &reg.consolidated {
        assert!(
            reg.lookup(&c.spelling).is_none(),
            "{} dispatches as an alias",
            c.spelling
        );
        assert!(
            reg.lookup(&c.form.verb.0).is_some(),
            "{} -> {}",
            c.spelling,
            c.form.verb.0
        );
        assert!(!reg.verbs.iter().any(|e| e.verb.name.0 == c.spelling));
    }
    assert_eq!(
        reg.consolidated("src.promote"),
        Some(VerbForm {
            verb: VerbName("src.admit".into()),
            flag: Some("--promote".into()),
            op: None
        })
    );
    assert!(has(
        &fixture("planted", "dangling_consolidation"),
        "DanglingConsolidation"
    ));
    assert!(has(
        &fixture("extra", "consolidation_alias"),
        "ConsolidationIsVerb"
    ));
}

/// Test 18.
#[test]
fn governance_names_absent() {
    let reg = seed();
    for n in registry::NOT_CAB_VERBS {
        assert!(reg.lookup(n).is_none(), "{n} registered");
    }
    assert!(
        fixture("planted", "gate_eval_row").contains(&RegistryError::NotACabVerb {
            verb: "gate.eval".into()
        })
    );
    assert!(
        fixture("extra", "src_kills_evaluate").contains(&RegistryError::NotACabVerb {
            verb: "src.kills.evaluate".into()
        })
    );
    let _ = SchemaId::new("frr.verbs", 1).unwrap();
}

/// BD-0036. Paging and dated traversal share the checked Cab grammar.
/// A replay of the excerpt interface still sees the original four flags.
#[test]
fn net_project_shard_and_date_forms_preserve_the_unpaged_schema() {
    use frr_verbs::grammar::Input;
    use sha2::{Digest as _, Sha256};
    let reg = seed();
    let row = reg.lookup("net.project").unwrap();
    assert_eq!(row.provenance.owner, "BD-0036");
    assert_eq!(row.verb.kind, VerbKind::Read);
    assert_eq!(row.verb.input.to_string(), "frr.net.project.input/2");
    assert_eq!(row.verb.caps.0, ["net:read"]);
    assert!(!row.verb.idem.takes_key);
    let files = schema::generate(&reg);
    let old = &files["verbs/frr.net.project.input.v1.json"];
    let sha = format!("{:x}", Sha256::digest(old.as_bytes()));
    assert_eq!(
        sha,
        "d8a90b9ee6992bd63f47c2f73024806db2cb7792e604f23f7b231f67cd1c4f70"
    );
    assert_eq!(
        files["verbs/frr.net.project.input.v2.json"],
        include_str!("../../../schemas/verbs/frr.net.project.input.v2.json")
    );
    for body in [
        json!({"level":"macro","mode":"record","cursor":"page:1","limit":500,"lane_ceiling":"open"}),
        json!({"mode":"narn-parity","release":Digest::hash(b"release").to_string()}),
        json!({"view":"dated-traversal","as_of":"2026-02-01"}),
    ] {
        let input = Input::from_wire(row, body.clone()).unwrap();
        let argv = input.argv().unwrap();
        let (pairs, rest) = argv[2..].as_chunks::<2>();
        assert!(rest.is_empty(), "missing option value in {argv:?}");
        let options = pairs
            .iter()
            .enumerate()
            .map(|(i, p)| (2 * i + 3, p[0].as_str(), Some(p[1].as_str())));
        assert_eq!(Input::parse(row, [], options).unwrap().fields(), &body);
    }
    for bad in [
        json!({}),
        json!({"level":"meso","limit":0}),
        json!({"level":"meso","limit":501}),
        json!({"mode":"record","cursor":""}),
        json!({"mode":"record","cursor":"a\nb"}),
        json!({"view":"dated-traversal"}),
        json!({"as_of":"2026-02-01"}),
        json!({"view":"dated-traversal","as_of":"2026-02-01","mode":"record"}),
        json!({"view":"dated-traversal","as_of":"2026-2-01"}),
        json!({"view":"dated-traversal","as_of":"2026-02-01","release":"other"}),
    ] {
        assert!(Input::from_wire(row, bad.clone()).is_err(), "{bad}");
    }
    eprintln!(
        "net.project /1 {sha}, /2 shard limits, command round trips and exclusive date selectors"
    );
}

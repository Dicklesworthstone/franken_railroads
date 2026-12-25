//! BD-0012.1 test 11 (`key::shared_reference_single_home`): `xtask
//! plan-check`'s single-definition check (`plan-check/shared-reference-
//! single-home`, CV-14) over the committed workspace finds each polish-round-4
//! shared reference declared exactly once, in `frr-core/src/key.rs`. Planted
//! in scratch workspaces that carry the committed `key.rs`: a `pub struct
//! InterchangeId(u32)` in a `frr-interchange` crate, a `pub struct
//! GateId(String)` in a `frr-harness` crate, and a home that drops `GateId`
//! from its macro list each fail by the rule name. Declarations inside
//! comments and string literals do not count.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

const RULE: &str = "plan-check/shared-reference-single-home";
const HOME: &str = "crates/frr-core/src/key.rs";
const IDS_HOME: &str = "crates/frr-core/src/ids.rs";

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `xtask plan-check --repo <root> [args]`: exit code and JSON lines.
fn plan_check(args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan-check")
        .arg("--repo")
        .arg(root())
        .args(args)
        .output()
        .expect("spawn xtask plan-check");
    let stderr = String::from_utf8_lossy(&o.stderr);
    if !stderr.is_empty() {
        eprintln!("[plan-check {args:?}] stderr:\n{stderr}");
    }
    let lines = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad line {l:?}: {e}")))
        .collect();
    (o.status.code(), lines)
}

fn summary(lines: &[Value]) -> &Value {
    lines
        .iter()
        .rfind(|v| v["check"] == "plan-check")
        .expect("summary line")
}

/// One scratch member: `(name, lib.rs, extra files as (path, text))`.
type Member<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// A scratch workspace: one library crate per member.
fn workspace(tag: &str, members: &[Member]) -> PathBuf {
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "single-home-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let names: Vec<String> = members
        .iter()
        .map(|(n, ..)| format!("\"crates/{n}\""))
        .collect();
    fs::create_dir_all(&ws).unwrap();
    fs::write(
        ws.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            names.join(", ")
        ),
    )
    .unwrap();
    for (name, lib, extra) in members {
        let dir = ws.join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), lib).unwrap();
        for (rel, text) in *extra {
            let at = dir.join(rel);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }
    }
    ws
}

/// The single-home violations of one run (and no other rule's).
fn single_home(ws: &Path) -> (Option<i32>, Value, Vec<(String, String)>) {
    let (code, lines) = plan_check(&["--workspace", ws.to_str().unwrap()]);
    let s = summary(&lines).clone();
    let viol: Vec<&Value> = lines.iter().filter(|v| v.get("rule").is_some()).collect();
    assert!(
        viol.iter().all(|v| v["rule"] == RULE),
        "only {RULE} may fire here: {viol:?}"
    );
    let found = viol
        .iter()
        .map(|v| {
            (
                v["subject"].as_str().unwrap().to_string(),
                v["detail"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    (code, s, found)
}

#[test]
fn shared_reference_single_home() {
    // Clean: the committed workspace.
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    eprintln!("committed workspace: {}", s["facts"]["single_home"]);
    assert_eq!(code, Some(0), "{s}");
    assert!(s["rules"].as_array().unwrap().contains(&RULE.into()));
    let facts = &s["facts"]["single_home"];
    assert_eq!(facts["checked"], true);
    assert_eq!(facts["home"], HOME);
    assert_eq!(facts["names"], 21);
    assert_eq!(facts["declared_once_at_home"], 21);
    assert!(!lines.iter().any(|v| v["rule"] == RULE));

    let key = fs::read_to_string(root().join(HOME)).unwrap();
    let core = (
        "frr-core",
        "pub mod key;\n",
        &[("src/key.rs", key.as_str())][..],
    );

    // Control: the committed key.rs beside a crate that only mentions the
    // names in comments and strings.
    let decoy = "// pub struct InterchangeId(u32);\n/* pub struct FirmId(u32); */\npub const A: &str = \"pub struct GateId(String)\";\npub const B: &str = r#\"pub struct FallbackId(String) \"quoted\"\"#;\npub const C: char = '\"';\npub struct InterchangeIdTable;\n";
    let ws = workspace("control", &[core, ("frr-interchange", decoy, &[])]);
    let (code, s, found) = single_home(&ws);
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));
    assert_eq!(s["facts"]["single_home"]["declared_once_at_home"], 21);

    // Plant: a second InterchangeId in frr-interchange.
    let ws = workspace(
        "interchange",
        &[
            core,
            ("frr-interchange", "pub struct InterchangeId(u32);\n", &[]),
        ],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "InterchangeId");
    assert!(
        found[0]
            .1
            .contains("declared 2 time(s), 1 in crates/frr-core/src/key.rs")
            && found[0].1.contains("crates/frr-interchange/src/lib.rs:1"),
        "{found:?}"
    );

    // Plant: a second GateId in frr-harness.
    let harness = "//! scratch frr-harness\n\n#[derive(Debug)]\npub struct GateId(String);\n";
    let ws = workspace("harness", &[core, ("frr-harness", harness, &[])]);
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "GateId");
    assert!(
        found[0].1.contains("crates/frr-harness/src/lib.rs:4"),
        "{found:?}"
    );

    // Plant: the home drops GateId from its macro list.
    let dropped = key.replacen("    GateId => valid_gate_id,\n", "", 1);
    assert_ne!(dropped, key);
    let ws = workspace(
        "dropped",
        &[(
            "frr-core",
            "pub mod key;\n",
            &[("src/key.rs", dropped.as_str())],
        )],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "GateId");
    assert!(found[0].1.contains("declared 0 time(s)"), "{found:?}");
    eprintln!(
        "shared_reference_single_home: committed clean (21/21 at home); control clean; 3 plants fail by {RULE}"
    );
}

/// BD-0012.5 test 11 (`ids::single_definitions`): `xtask plan-check`'s
/// single-definition check (`plan-check/shared-reference-single-home`, CV-14)
/// finds all 53 BD-0012.5 names declared exactly once in `frr-core/src/ids.rs`.
/// Planted duplicates (`pub struct DeskId`, `pub struct Signature`,
/// `pub enum Mode`, `pub enum Target`) and a missing declaration in `ids.rs`
/// each fail by the rule name; comments and string literals do not count.
#[test]
fn ids_single_definitions() {
    // Clean: the committed workspace.
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    let ids_facts = &s["facts"]["single_home"]["ids"];
    eprintln!("committed workspace ids single_home: {ids_facts}");
    assert_eq!(code, Some(0), "{s}");
    assert_eq!(ids_facts["checked"], true);
    assert_eq!(ids_facts["home"], IDS_HOME);
    assert_eq!(ids_facts["names"], 53);
    assert_eq!(ids_facts["declared_once_at_home"], 53);
    assert!(!lines.iter().any(|v| v["rule"] == RULE));

    let key = fs::read_to_string(root().join(HOME)).unwrap();
    let ids = fs::read_to_string(root().join(IDS_HOME)).unwrap();
    let core = (
        "frr-core",
        "pub mod key;\npub mod ids;\n",
        &[("src/key.rs", key.as_str()), ("src/ids.rs", ids.as_str())][..],
    );

    // Control: committed key.rs + ids.rs beside a crate that mentions the names
    // only in comments, strings and longer identifiers.
    let decoy = "// pub struct DeskId;\n/* pub struct Signature; */\npub const A: &str = \"pub enum Mode { Sim }\";\npub const B: &str = r#\"pub enum Target { Sandbox, Real }\"#;\npub struct DeskIdRow;\n";
    let ws = workspace("ids-control", &[core, ("frr-authz", decoy, &[])]);
    let (code, s, found) = single_home(&ws);
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));
    assert_eq!(
        s["facts"]["single_home"]["ids"]["declared_once_at_home"],
        53
    );

    // Plant 1: a duplicate `pub struct DeskId` in a scratch crate.
    let ws = workspace(
        "ids-desk",
        &[core, ("frr-gym", "pub struct DeskId(u32);\n", &[])],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "DeskId");
    assert!(
        found[0]
            .1
            .contains("declared 2 time(s), 1 in crates/frr-core/src/ids.rs")
            && found[0].1.contains("crates/frr-gym/src/lib.rs:1"),
        "{found:?}"
    );

    // Plant 2: `pub struct Signature` and `pub enum Mode` in a scratch `frr-authz`.
    let authz =
        "pub struct Signature {\n    pub bytes: Vec<u8>,\n}\npub enum Mode {\n    Sim,\n}\n";
    let ws = workspace("ids-authz-sig-mode", &[core, ("frr-authz", authz, &[])]);
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .any(|(s, d)| s == "Signature" && d.contains("crates/frr-authz/src/lib.rs:1")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|(s, d)| s == "Mode" && d.contains("crates/frr-authz/src/lib.rs:4")),
        "{found:?}"
    );

    // Plant 3: `pub enum Target` in a scratch `frr-authz`.
    let ws = workspace(
        "ids-authz-target",
        &[
            core,
            ("frr-authz", "pub enum Target { Sandbox, Real }\n", &[]),
        ],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "Target");
    assert!(
        found[0].1.contains("crates/frr-authz/src/lib.rs:1"),
        "{found:?}"
    );

    // Plant 4: `ids.rs` drops a declared typed id (`tagged_id!(CompanyId, ...)`).
    let dropped = ids.replacen("tagged_id!(CompanyId, u32, 2, 5);\n", "", 1);
    assert_ne!(dropped, ids);
    let ws = workspace(
        "ids-dropped",
        &[(
            "frr-core",
            "pub mod key;\npub mod ids;\n",
            &[
                ("src/key.rs", key.as_str()),
                ("src/ids.rs", dropped.as_str()),
            ],
        )],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "CompanyId");
    assert!(found[0].1.contains("declared 0 time(s)"), "{found:?}");

    eprintln!(
        "ids_single_definitions: committed clean (53/53 at home); control clean; 4 plants (DeskId, Signature+Mode, Target, dropped CompanyId) fail by {RULE}"
    );
}

const SERVICE_HOME: &str = "crates/frr-core/src/service.rs";

/// BDX-0011 test 7 & ACs 6–7: workspace holds exactly one `TrackEnd` (and `TrackId`,
/// `BlockId`, `LeadId`) in `crates/frr-core/src/key.rs`, and exactly one declaration of
/// every `frr-core::service` value (`ServiceRun`, `AssignmentRef`, …) in
/// `crates/frr-core/src/service.rs` with zero placeholders in `frr-crew` or elsewhere.
#[test]
fn service_and_track_end_single_home() {
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    let svc_facts = &s["facts"]["single_home"]["service"];
    eprintln!("committed workspace service/TrackEnd single_home: {svc_facts}");
    assert_eq!(code, Some(0), "{s}");
    assert_eq!(svc_facts["checked"], true);
    assert_eq!(svc_facts["names"], 43);
    assert_eq!(svc_facts["checked_names"], 43);
    assert_eq!(svc_facts["declared_once_at_home"], 43);
    assert_eq!(svc_facts["homes"][HOME]["declared_once_at_home"], 4);
    assert_eq!(
        svc_facts["homes"][SERVICE_HOME]["declared_once_at_home"],
        11
    );
    assert!(!lines.iter().any(|v| v["rule"] == RULE));

    let key = fs::read_to_string(root().join(HOME)).unwrap();
    let svc = fs::read_to_string(root().join(SERVICE_HOME)).unwrap();
    let core = (
        "frr-core",
        "pub mod key;\npub mod service;\n",
        &[
            ("src/key.rs", key.as_str()),
            ("src/service.rs", svc.as_str()),
        ][..],
    );

    // Control: comments, string literals, and longer identifiers do not trip the rule.
    let decoy = "// pub enum TrackEnd { A, B }\n/* pub struct ServiceRun; */\npub const A: &str = \"pub struct AssignmentRef(u64)\";\npub struct TrackEndLabel;\npub struct ServiceRunDraft;\n";
    let ws = workspace("svc-control", &[core, ("frr-yard", decoy, &[])]);
    let (code, s, found) = single_home(&ws);
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));
    assert_eq!(
        s["facts"]["single_home"]["service"]["declared_once_at_home"],
        15
    );

    // Plant 1 (Test 7): duplicate `pub enum TrackEnd { A, B }` in a `frr-yard` fixture.
    let ws = workspace(
        "yard-track-end",
        &[core, ("frr-yard", "pub enum TrackEnd { A, B }\n", &[])],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "TrackEnd");
    assert!(
        found[0]
            .1
            .contains("declared 2 time(s), 1 in crates/frr-core/src/key.rs")
            && found[0].1.contains("crates/frr-yard/src/lib.rs:1"),
        "{found:?}"
    );

    // Plant 2 (AC 7): placeholder `ServiceRun` and `AssignmentRef` in a `frr-crew` fixture.
    let crew_placeholders = "pub struct ServiceRun(pub u64);\npub struct AssignmentRef(pub u64);\n";
    let ws = workspace(
        "crew-placeholders",
        &[core, ("frr-crew", crew_placeholders, &[])],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .any(|(sym, d)| sym == "ServiceRun" && d.contains("crates/frr-crew/src/lib.rs:1")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|(sym, d)| sym == "AssignmentRef" && d.contains("crates/frr-crew/src/lib.rs:2")),
        "{found:?}"
    );

    // Plant 3: `key.rs` drops `TrackEnd`.
    let dropped = key.replacen("pub enum TrackEnd {", "pub enum OtherEnd {", 1);
    assert_ne!(dropped, key);
    let ws = workspace(
        "dropped-track-end",
        &[(
            "frr-core",
            "pub mod key;\npub mod service;\n",
            &[
                ("src/key.rs", dropped.as_str()),
                ("src/service.rs", svc.as_str()),
            ],
        )],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "TrackEnd");
    assert!(found[0].1.contains("declared 0 time(s)"), "{found:?}");

    eprintln!(
        "service_and_track_end_single_home: committed clean (43/43 at home); control clean; 3 plants (frr-yard TrackEnd, frr-crew ServiceRun+AssignmentRef, dropped TrackEnd) fail by {RULE}"
    );
}

const TRAFFIC_HOME: &str = "crates/frr-core/src/service/traffic.rs";
const MONEY_HOME: &str = "crates/frr-core/src/money.rs";

/// BD-0095.1 test 7 `no_second_declaration`: the 27 car, handoff, border and track-use names are declared once,
/// in `service/traffic.rs`, and `Jurisdiction` once, in `money.rs`. `TrackEnd` is covered above and
/// `LawVersionId` by `shared_reference_single_home`. Most of these names are declared by macros that
/// `service.rs` defines, so the scan has to know a parent module's macros. The first plant is the pair of
/// copies `frr-net-schema` really had.
#[test]
fn no_second_declaration() {
    let (code, lines) = plan_check(&[]);
    let s = summary(&lines);
    let homes = &s["facts"]["single_home"]["service"]["homes"];
    eprintln!("committed workspace: {homes}");
    assert_eq!(code, Some(0), "{s}");
    assert_eq!(homes[TRAFFIC_HOME]["declared_once_at_home"], 27);
    assert_eq!(homes[MONEY_HOME]["declared_once_at_home"], 1);

    let read = |rel: &str| fs::read_to_string(root().join(rel)).unwrap();
    let (key, svc) = (read(HOME), read(SERVICE_HOME));
    let (traffic, money) = (read(TRAFFIC_HOME), read(MONEY_HOME));
    let lib = "pub mod key;\npub mod money;\npub mod service;\n";
    let files = [
        ("src/key.rs", key.as_str()),
        ("src/service.rs", svc.as_str()),
        ("src/service/traffic.rs", traffic.as_str()),
        ("src/money.rs", money.as_str()),
    ];
    let core = ("frr-core", lib, &files[..]);

    // Importing a name, or using it in a field, declares nothing. The user is not named for a real
    // crate: plan-check rule 34 requires frr-kernel's closure to reach frr-net-schema.
    let user = "pub use frr_core::service::CustomsHold;\npub struct Held { pub holds: Vec<CustomsHold> }\n";
    let (code, s, found) = single_home(&workspace(
        "border-user",
        &[core, ("frr-border", user, &[])],
    ));
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));

    let schema = "pub enum Jurisdiction { Us, Ca, Mx }\npub struct BorderCrossingId(pub u64);\n";
    let regime = "pub enum CustomsAuthority { Cbsa }\npub enum CustomsStep { Release }\n";
    // A copy made by a macro that the parent module defines.
    let yard = "macro_rules! id {\n    ($name:ident) => {\n        pub struct $name(u32);\n    };\n}\nmod holds;\n";
    let holds = [("src/holds.rs", "id!(CustomsHoldId);\n")];
    for (tag, member, names) in [
        (
            "schema-copies",
            ("frr-net-schema", schema, &[][..]),
            &["BorderCrossingId", "Jurisdiction"][..],
        ),
        (
            "regime-copies",
            ("frr-regime", regime, &[][..]),
            &["CustomsAuthority", "CustomsStep"][..],
        ),
        (
            "macro-copy",
            ("frr-yard", yard, &holds[..]),
            &["CustomsHoldId"][..],
        ),
    ] {
        let (code, _, mut found) = single_home(&workspace(tag, &[core, member]));
        found.sort();
        eprintln!("{tag}: {found:?}");
        assert_eq!(code, Some(3), "{tag}");
        assert_eq!(
            found.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            names,
            "{tag}"
        );
        let copy = format!("crates/{}/src/", member.0);
        assert!(
            found
                .iter()
                .all(|(_, d)| d.contains("declared 2 time(s), 1 in") && d.contains(&copy)),
            "{found:?}"
        );
    }

    // The home losing a name is a fault too.
    let dropped = traffic.replacen("pub struct CustomsHold {", "pub struct BorderHold {", 1);
    assert_ne!(dropped, traffic);
    let mut without = files;
    without[2].1 = dropped.as_str();
    let (code, _, found) = single_home(&workspace(
        "dropped-hold",
        &[("frr-core", lib, &without[..])],
    ));
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "CustomsHold");
    assert!(found[0].1.contains("declared 0 time(s)"), "{found:?}");
}

const DECISION_HOME: &str = "crates/frr-core/src/decision.rs";
const EXPOSURE_HOME: &str = "crates/frr-core/src/exposure.rs";
/// BDX-0012's 27 single-home names (plan-check `DECISION_EXPOSURE_HOMES`).
const DECISION_EXPOSURE_NAMES: [&str; 27] = [
    "InterventionGraphRef",
    "ReviewerPolicyRef",
    "EligibilityRef",
    "ExposureBoundReceiptRef",
    "RoleRef",
    "MechanismId",
    "CapRowId",
    "DecisionCardRef",
    "DecisionId",
    "AltId",
    "PairedRunRef",
    "AttributionBasis",
    "AttributionConvention",
    "InteractionTreatment",
    "MeasurementCost",
    "InterventionMode",
    "ReviewerPolicy",
    "ReviewSelection",
    "VolumeBand",
    "ExposureRegime",
    "StandingBasis",
    "ExposureClaimKind",
    "ExposureBoundReceipt",
    "KeyId",
    "SigAlg",
    "Signature",
    "ArtifactDigest",
];

/// BDX-0012 (frr-877.14) test 10 `single_home`: each shared decision/exposure
/// declaration (Scope items 1–5, plus the imported `DecisionCardRef`,
/// `PairedRunRef`, `DecisionId`, `AltId`) has exactly one definition, in its
/// frr-core home. Plant `local-redeclare`: `pub enum InterventionMode` in an
/// `frr-authz` crate fails with its two locations.
#[test]
fn decision_exposure_single_home() {
    let (_, lines) = plan_check(&[]);
    let s = summary(&lines);
    let de = &s["facts"]["single_home"]["decision_exposure"];
    eprintln!("committed workspace decision/exposure single_home: {de}");
    assert_eq!(de["checked"], true);
    assert_eq!(de["names"], 27);
    assert_eq!(de["declared_once_at_home"], 27);
    let mine: Vec<&Value> = lines
        .iter()
        .filter(|v| {
            v["rule"] == RULE
                && DECISION_EXPOSURE_NAMES.contains(&v["subject"].as_str().unwrap_or(""))
        })
        .collect();
    assert!(mine.is_empty(), "{mine:?}");

    let read = |rel: &str| fs::read_to_string(root().join(rel)).unwrap();
    let (key, ids) = (read(HOME), read(IDS_HOME));
    let (decision, exposure) = (read(DECISION_HOME), read(EXPOSURE_HOME));
    let core = (
        "frr-core",
        "pub mod decision;\npub mod exposure;\npub mod ids;\npub mod key;\n",
        &[
            ("src/key.rs", key.as_str()),
            ("src/ids.rs", ids.as_str()),
            ("src/decision.rs", decision.as_str()),
            ("src/exposure.rs", exposure.as_str()),
        ][..],
    );

    // Control: a comment, a string literal and a longer identifier do not trip the rule.
    let decoy = "// pub enum InterventionMode { Simulated }\npub const A: &str = \"pub struct ExposureBoundReceipt;\";\npub struct InterventionModeLabel;\n";
    let ws = workspace("de-control", &[core, ("frr-authz", decoy, &[])]);
    let (code, s, found) = single_home(&ws);
    assert_eq!(found, [], "{s}");
    assert_eq!(code, Some(0));
    assert_eq!(
        s["facts"]["single_home"]["decision_exposure"]["declared_once_at_home"],
        27
    );

    // Plant `local-redeclare`.
    let ws = workspace(
        "de-authz-redeclare",
        &[
            core,
            (
                "frr-authz",
                "pub enum InterventionMode { Simulated }\n",
                &[],
            ),
        ],
    );
    let (code, _, found) = single_home(&ws);
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "InterventionMode");
    let want = format!("declared 2 time(s), 1 in {DECISION_HOME}");
    assert!(
        found[0].1.contains(&want) && found[0].1.contains("crates/frr-authz/src/lib.rs:1"),
        "{found:?}"
    );
    eprintln!(
        "decision_exposure_single_home: committed 27/27 at home; control clean; local-redeclare plant fails by {RULE}"
    );
}

// BD-0122. The plants exercise the real declaring modules. The release
// service has no M1 implementation, so its four owned names appear only
// in this isolated fixture.
fn authority_workspace(tag: &str, core: &str, authz: &str, service: &str) -> PathBuf {
    workspace(
        tag,
        &[
            (
                "frr-core",
                core,
                &[
                    (
                        "src/key.rs",
                        include_str!("../../crates/frr-core/src/key.rs"),
                    ),
                    (
                        "src/ids.rs",
                        include_str!("../../crates/frr-core/src/ids.rs"),
                    ),
                    (
                        "src/refusal.rs",
                        include_str!("../../crates/frr-core/src/refusal.rs"),
                    ),
                    (
                        "src/decision.rs",
                        include_str!("../../crates/frr-core/src/decision.rs"),
                    ),
                    (
                        "src/exposure.rs",
                        include_str!("../../crates/frr-core/src/exposure.rs"),
                    ),
                ],
            ),
            (
                "frr-authz",
                authz,
                &[
                    (
                        "src/release.rs",
                        include_str!("../../crates/frr-authz/src/release.rs"),
                    ),
                    (
                        "src/ledger.rs",
                        include_str!("../../crates/frr-authz/src/ledger.rs"),
                    ),
                    (
                        "src/status.rs",
                        include_str!("../../crates/frr-authz/src/status.rs"),
                    ),
                ],
            ),
            (
                "frr-release",
                service,
                &[(
                    "src/connector.rs",
                    "pub trait Connector {}\npub struct Reservation;\npub enum SettleOutcome {}\npub trait ExposureLedgerOps {}",
                )],
            ),
        ],
    )
}

fn check_authority_plant(name: &str, ws: PathBuf, at: &str) {
    let (code, _, found) = single_home(&ws);
    eprintln!("planted {name}: {found:?}");
    assert_eq!(code, Some(3));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, name);
    assert!(
        found[0].1.contains("declared 2 time(s), 1 in") && found[0].1.contains(at),
        "{found:?}"
    );
}

#[test]
fn frr_core_imports_single_definition() {
    let (code, summary, found) = single_home(&authority_workspace(
        "imports",
        "",
        "pub use frr_core::{Mode, InterventionMode};",
        "",
    ));
    assert_eq!(code, Some(0), "{found:?}");
    assert!(found.is_empty());
    let key = &summary["facts"]["single_home"]["authority"][HOME];
    eprintln!("authority keys {key}");
    assert_eq!(key["declared_once_at_home"], 18);
    for (name, item) in [
        ("InterventionMode", "pub enum InterventionMode { Local }"),
        ("Mode", "pub enum Mode { Sim }"),
        ("EffectId", "pub struct EffectId(u64);"),
        ("RcCode", "pub type RcCode = u16;"),
    ] {
        check_authority_plant(
            name,
            authority_workspace(name, "", item, ""),
            "crates/frr-authz/src/lib.rs",
        );
    }
}

#[test]
fn release_types_single_declaration() {
    let (_, lines) = plan_check(&[]);
    let home = &summary(&lines)["facts"]["single_home"]["authority"];
    eprintln!("release owners {home}");
    for (path, n) in [
        ("crates/frr-authz/src/release.rs", 22),
        ("crates/frr-authz/src/ledger.rs", 7),
        ("crates/frr-authz/src/status.rs", 3),
    ] {
        assert_eq!(home[path]["names"], n, "{lines:?}");
        assert_eq!(home[path]["declared_once_at_home"], n, "{lines:?}");
    }
    let (code, summary, found) = single_home(&authority_workspace(
        "service",
        "",
        "",
        "pub use frr_authz::StandingDelegation;",
    ));
    assert_eq!(code, Some(0), "{found:?}");
    assert_eq!(
        summary["facts"]["single_home"]["authority"]["crates/frr-release/src"]["declared_once_at_home"],
        4
    );
    for (name, item) in [
        ("StandingDelegation", "pub struct StandingDelegation;"),
        ("ExposureEntry", "pub struct ExposureEntry;"),
    ] {
        check_authority_plant(
            name,
            authority_workspace(name, "", "", item),
            "crates/frr-release/src/lib.rs",
        );
    }
    check_authority_plant(
        "ExposureState",
        authority_workspace("state", "pub enum ExposureState { Pending }", "", ""),
        "crates/frr-core/src/lib.rs",
    );
    check_authority_plant(
        "Reservation",
        authority_workspace("reservation", "", "pub struct Reservation;", ""),
        "crates/frr-authz/src/lib.rs",
    );
}

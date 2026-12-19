//! BD-0062. Synthetic controls exercise the production readers. They never
//! file a receipt, grant an admission, or stand in for a consumer battery.
use frr_core::refusal::{self, RefusalCode};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use xtask::{
    deps, frankensim_spike as spike, ledger, lifts, plan_check::suite, registry::admissions,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn scratch(label: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("suite-{label}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn sha(bytes: &[u8]) -> String {
    format!("sha256:{}", ledger::sha256_hex(bytes))
}

const STORE: &str = "b6586d7a50645dbda4e94afb06d4a3a2c789a2ab";
fn solver() -> Value {
    json!({"capability":"fsci_opt::linprog","problem_class":2,"arithmetic":"FloatPerIsa",
        "determinism":2,"supported_size":"rows <= 64","limitations":["dense simplex only"],
        "fixtures":[sha(b"small"),sha(b"boundary")],"closure":sha(b"fixture build"),
        "pin":{"project":"frankenscipy","posture":"Depend","features":[],
            "gate":"GATE-SUITE-1","fallback":"fixture baseline",
            "artifact":{"kind":"Package","id":"fsci-opt","version":"0.5.2"},
            "owner":{"crate_name":"frr-plan-solve","section":"§16"}}})
}

fn inspect(label: &str, row: Value) -> Value {
    let path = scratch(label).join("consumer_admissions.toml");
    let data = toml::to_string(&json!({"schema_version":1,"admission":[row]})).unwrap();
    fs::write(&path, data).unwrap();
    let result = suite::inspect(root(), path.to_str().unwrap(), false).unwrap();
    eprintln!("{label} {result}");
    result
}

#[test]
fn admission_records_validate() {
    let registry = admissions::CONSUMER_ADMISSIONS_PATH;
    let mut issues = Vec::new();
    let count = admissions::check_consumer_admissions(root(), registry, &mut issues);
    assert!(issues.is_empty(), "{issues:?}");
    let doc = fs::read_to_string(root().join(registry))
        .unwrap()
        .parse::<toml::Table>()
        .unwrap();
    let rows = json!(doc);
    let rows = rows["admission"].as_array().unwrap();
    assert_eq!(rows.len(), count);
    let report = suite::inspect(root(), registry, false).unwrap();
    eprintln!("committed schema rows={count}, production evidence {report}");
    let violations = report["violations"].as_array().unwrap();
    // An unfiled foundation must stay visibly unqualified, even if its
    // test-only rows have valid fields. E2E requires all three to qualify.
    for pkg in ["asupersync", "fsqlite", "fsci-opt"] {
        let present = rows
            .iter()
            .any(|r| r["fixture"] != true && r["pin"]["artifact"]["id"] == pkg);
        assert_eq!(
            violations
                .iter()
                .any(|v| v["rule"] == "suite/missing-admission" && v["package"] == pkg),
            !present,
            "{pkg}"
        );
    }
    assert!(
        violations
            .iter()
            .all(|v| v["rule"] == "suite/missing-admission"),
        "{violations:?}"
    );
    assert_eq!(report["ok"], violations.is_empty());
}

#[test]
fn prose_only_admission_fails() {
    let mut row = solver();
    let baseline = inspect("unrun", row.clone());
    let violations = baseline["violations"].as_array().unwrap();
    assert_eq!(violations.len(), 3);
    assert_eq!(
        violations
            .iter()
            .filter(|v| v["rule"] == "suite/missing-admission")
            .count(),
        2
    );
    assert!(
        violations
            .iter()
            .any(|v| v["rule"] == "suite/evidence" && v["capability"] == "fsci_opt::linprog")
    );
    row["fixtures"] = json!([]);
    let report = inspect("prose", row);
    assert_eq!(
        report["violations"][0]["rule"],
        admissions::RULE_ADMISSION_SCHEMA
    );
    assert_eq!(report["violations"].as_array().unwrap().len(), 1);
}

fn wrong_method(label: &str, row: Value) {
    let report = inspect(label, row);
    assert_eq!(report["violations"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["violations"][0]["rule"],
        admissions::RULE_ADMISSION_CAPABILITY
    );
    assert!(
        report["violations"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("does not implement")
    );
}

#[test]
fn planted_linprog_as_highs_fails() {
    let mut row = solver();
    row["problem_class"] = json!(7);
    wrong_method("highs", row);
}

#[test]
fn planted_fmine_lp_as_milp_fails() {
    let mut row = solver();
    row["capability"] = json!("fmine_lp");
    row["pin"]["project"] = json!("frankenmine");
    row["pin"]["artifact"]["id"] = json!("fmine-lp");
    row["problem_class"] = json!(3);
    wrong_method("milp", row);
}

fn cv(row: &Value) -> Value {
    let mut tests = vec![];
    for hash in row["fixtures"].as_array().unwrap() {
        for role in ["consumer", "fallback"] {
            tests
                .push(json!({"name":format!("{role}/{}",hash.as_str().unwrap()),"verdict":"pass"}));
        }
    }
    for control in ["out_of_class_call_refused_rc533", "overflow_refused"] {
        tests.push(json!({"name":control,"verdict":"pass"}));
    }
    json!({"bead":"BD-0062","date":"2026-12-19","commit":"a".repeat(40),"kind":"unit_tests",
        "lane":"fixture","runner":null,"run_dir_digest":null,"tests":tests,"artifacts":[],
        "summary":{"admission":row,"revision":"620d9a77e501480ed9461d721a89bf34aefc43bc",
            "size_probe":{"units":"rows","limit":64,"exit":8,"code":"RC-533","sibling_calls":0}}})
}

#[test]
fn battery_run_against_pin() {
    let row = solver();
    let mut receipt = cv(&row);
    suite::battery(&row, &receipt).unwrap();
    receipt["summary"]["revision"] = json!(STORE);
    let error = suite::battery(&row, &receipt).unwrap_err();
    eprintln!("foreign lock revision {error}");
    assert!(error.contains("revision"));
}

#[test]
fn fallback_exercised_per_admission() {
    let row = solver();
    let receipt = cv(&row);
    suite::battery(&row, &receipt).unwrap();
    for index in [1, 3] {
        let mut bad = receipt.clone();
        let name = bad["tests"].as_array_mut().unwrap().remove(index)["name"].clone();
        let error = suite::battery(&row, &bad).unwrap_err();
        eprintln!("{name} omission {error}");
        assert!(error.contains("unrun fallback"));
        let mut skipped = receipt.clone();
        skipped["tests"][index]["verdict"] = json!("skip");
        assert!(suite::battery(&row, &skipped).is_err());
    }
}

#[test]
fn out_of_class_call_refused_rc533() {
    assert_eq!(suite::size_check("rows <= 64", "rows", 64), Ok(()));
    for (quantity, n) in [("rows", 65), ("columns", 1), ("rows", u64::MAX)] {
        let code = suite::size_check("rows <= 64", quantity, n).unwrap_err();
        assert_eq!(code, RefusalCode::RC_533);
        assert_eq!(refusal::row(code).unwrap().exit, Some(refusal::ExitCode(8)));
    }
    let mut bad = cv(&solver());
    bad["summary"]["size_probe"]["sibling_calls"] = json!(1);
    let error = suite::battery(&solver(), &bad).unwrap_err();
    eprintln!("RC-533 exit 8, rejected post-call check {error}");
    assert!(error.contains("boundary"));
}

fn store_build() -> Value {
    let topology = deps::load_topology(&root().join("registries/topology.toml")).unwrap();
    let spec = topology
        .root
        .into_iter()
        .find(|r| r.id == "frr-runtime-native-store")
        .unwrap();
    let unit = |id: &str, package: &str, features: Value, edges: Value| {
        json!({
        "id":id,"package":package,"kind":"lib","crate_name":id,"test":false,
        "features":features,"outputs":[format!("lib{id}.rlib")],"deps":edges,"invoked":true})
    };
    json!({"root":spec,"target":"x86_64-unknown-linux-gnu","cargo_args":[],
        "binary":"libfrr_runtime.rlib","binary_sha256":sha(b"binary"),"root_unit":"frr_runtime",
        "units":[
            unit("frr_runtime","path+file:///fixture/crates/frr-runtime#0.1.0",json!(["native-store"]),json!([["fsqlite","fsqlite"]])),
            unit("fsqlite",&format!("git+https://github.com/Dicklesworthstone/frankensqlite?rev={STORE}#fsqlite@0.5.1"),json!([]),json!([["asupersync","asupersync"]])),
            unit("asupersync","registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0",json!([]),json!([]))
        ],"unresolved_externs":[]})
}

fn replay(build: &Value, digest: &str) -> Result<(), String> {
    let row = json!({"closure":digest,"pin":{"features":[],"owner":{"crate_name":"frr-runtime"},
        "artifact":{"id":"fsqlite","version":"0.5.1"}}});
    suite::replay_closure(root(), &row, &serde_json::to_vec(build).unwrap())
}

#[test]
fn closure_reproducible() {
    let mut build = store_build();
    let digest = sha(&serde_json::to_vec(&build).unwrap());
    replay(&build, &digest).unwrap();
    for (ptr, value) in [
        ("/binary", "unrelated.rlib"),
        ("/units/0/kind", "custom-build"),
        ("/units/0/crate_name", "other"),
        ("/units/0/outputs/0", "libother.rlib"),
    ] {
        let mut plant = build.clone();
        *plant.pointer_mut(ptr).unwrap() = json!(value);
        let err = replay(&plant, &sha(&serde_json::to_vec(&plant).unwrap())).unwrap_err();
        assert!(err.contains("root target"), "{ptr} {err}");
    }
    build["units"][1]["features"] = json!(["default"]);
    assert!(replay(&build, &digest).unwrap_err().contains("digest"));
    let changed = sha(&serde_json::to_vec(&build).unwrap());
    assert!(replay(&build, &changed).unwrap_err().contains("features"));
    build["units"][1]["features"] = json!([]);
    build["units"][0]["test"] = json!(true);
    let err = replay(&build, &sha(&serde_json::to_vec(&build).unwrap())).unwrap_err();
    eprintln!("linked closure {digest}, rejected test-only root {err}");
    assert!(err.contains("test-root-for-production"));
}

#[test]
fn fsqlite_closure_names_asupersync() {
    let mut build = store_build();
    replay(&build, &sha(&serde_json::to_vec(&build).unwrap())).unwrap();
    // Leave the runtime in the capture but sever the only target edge to it.
    build["units"][1]["deps"] = json!([]);
    let err = replay(&build, &sha(&serde_json::to_vec(&build).unwrap())).unwrap_err();
    eprintln!("runtime present, unlinked {err}");
    assert!(err.contains("one locked asupersync"));
    // Ballast links the runtime directly. That cannot prove fsqlite uses it.
    build["units"][0]["deps"] = json!([["fsqlite", "fsqlite"], ["asupersync", "asupersync"]]);
    let err = replay(&build, &sha(&serde_json::to_vec(&build).unwrap())).unwrap_err();
    assert!(err.contains("store branch"), "{err}");
}

#[test]
fn licence_decision_recorded() {
    let licence = sha(&fs::read(root().join("LICENSE")).unwrap());
    let mut control = json!({"evidence_links":["LICENSE"],"licence_decision":{
        "licence":"MIT with OpenAI/Anthropic Rider","source_file_digest":licence,
        "decision":"Allow","decided_by":"synthetic test only","date":"2026-12-19"}});
    suite::licence(root(), &control).unwrap();
    control["licence_decision"]["source_file_digest"] = json!(sha(b"MIT"));
    assert!(suite::licence(root(), &control).is_err());
    control["licence_decision"] = Value::Null;
    eprintln!(
        "licence {licence}, missing decision rejected: {}",
        suite::licence(root(), &control).unwrap_err()
    );
}

#[test]
fn lift_headers_match_sources() {
    let check = |repo: &Path| {
        lifts::run(&lifts::Options {
            repo: repo.to_owned(),
            lifts: "registries/lifts.toml".into(),
        })
        .unwrap()
    };
    let report = check(root());
    assert!(
        report.rows > 0 && report.lifted_files > 0 && report.exit() == 0,
        "{report:?}"
    );
    let dir = scratch("philox");
    let rel = "crates/frr-core/src/rng/philox.rs";
    let dest = dir.join(rel);
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::create_dir_all(dir.join("registries")).unwrap();
    fs::copy(
        root().join("registries/lifts.toml"),
        dir.join("registries/lifts.toml"),
    )
    .unwrap();
    let mut bytes = fs::read(root().join(rel)).unwrap();
    bytes.push(b' ');
    fs::write(dest, bytes).unwrap();
    let plant = check(&dir);
    eprintln!("Philox one byte changed {}", plant.to_json());
    assert!(plant.rules().contains("lifts/hash-mismatch"));
}

#[test]
fn reconv_record_states_verdict() {
    // Replay the BD-0060 ADR observations of Dec 4, not today's upstream.
    let lock = |label: &str, hex: &str, version: &str| spike::LockMeasurement {
        label: label.to_owned(),
        lock_digest: format!("sha256:{hex}"),
        count: 1,
        asupersync_ids: vec![spike::AsupersyncIdentity {
            name: "asupersync".into(),
            version: version.into(),
            source: "<path/local>".into(),
        }],
    };
    let report = spike::evaluate_reconv(
        lock(
            "committed",
            "44deac9b3c402900b2bc6ecd8224e5db6929d2afb9188676847bbd25981af97a",
            "0.6.2",
        ),
        lock(
            "working",
            "a05fa66a29e913f2fb8740725ef04505ef71d5e852af534d8594381befd863d8",
            "0.7.0",
        ),
        "nightly-2026-07-06",
        "1.100.0",
        "0.7.0",
    );
    eprintln!("historical locks {:?}", report.verdict);
    let mut record =
        json!({"verdict":"Fail","evidence":{"kills":["KILL-KERN-FSDEP","KILL-MAT-2"]}});
    suite::reconvergence(root(), &record, report.clone()).unwrap();
    let mut bad = report.clone();
    bad.working.count += 1;
    assert!(suite::reconvergence(root(), &record, bad).is_err());
    record["evidence"]["kills"] = json!(["KILL-MAT-2"]);
    assert!(suite::reconvergence(root(), &record, report.clone()).is_err());
    record["verdict"] = json!("Pass");
    assert!(suite::reconvergence(root(), &record, report.clone()).is_err());

    let dir = scratch("reconv");
    let aligned = spike::evaluate_reconv(
        report.working.clone(),
        report.working,
        "1.100.0",
        "1.100.0",
        "0.7.0",
    );
    let rel = "docs/delivery/receipts/BD-0062/2026-12-19-unit_tests.json";
    fs::create_dir_all(dir.join(rel).parent().unwrap()).unwrap();
    let mut receipt = cv(&solver());
    receipt["summary"] = json!({"fixture":true});
    receipt["tests"] = json!([{"name":"focused_build","verdict":"pass"},
        {"name":"oracle","verdict":"pass"}]);
    let mut gate = json!({"verdict":"Pass","commit":receipt["commit"],"evidence_links":[rel],
        "evidence":{"focused_build":sha(b"unlinked"),"oracle":sha(b"unlinked")}});
    for outcome in ["pass", "skip", "fail"] {
        receipt["tests"][1]["verdict"] = json!(outcome);
        let bytes = serde_json::to_vec(&receipt).unwrap();
        fs::write(dir.join(rel), &bytes).unwrap();
        if outcome == "pass" {
            assert!(suite::reconvergence(&dir, &gate, aligned.clone()).is_err());
        }
        gate["evidence"] = json!({"focused_build":sha(&bytes),"oracle":sha(&bytes)});
        let checked = suite::reconvergence(&dir, &gate, aligned.clone());
        assert_eq!(checked.is_ok(), outcome == "pass", "{outcome} {checked:?}");
    }
}

#[test]
fn gate_records_follow_cv1() {
    let fixture = scratch("filing-shape");
    let template = include_str!("../../docs/delivery/_template/gate-record.md");
    for (id, count) in [("GATE-SUITE-1", 5), ("GATE-FSIM-RECONV", 1)] {
        let data =
            fs::read_to_string(root().join(format!("registries/gate_keys/{id}.toml"))).unwrap();
        let errors = ledger::key_file_problems(id, &data);
        assert!(errors.is_empty(), "{id} {errors:?}");
        let keys = data.parse::<toml::Table>().unwrap();
        let keys = keys["keys"].as_table().unwrap();
        let owned: Vec<_> = keys
            .iter()
            .filter(|(_, v)| v["filer"].as_str() == Some("BD-0062"))
            .collect();
        assert_eq!(owned.len(), count);
        assert!(!keys.contains_key("m0-fsqlite"));
        assert!(!ledger::key_file_problems("GATE-WRONG", &data).is_empty());
        let dir = fixture.join("docs/delivery/gates").join(id);
        fs::create_dir_all(&dir).unwrap();
        for (key, _) in owned {
            // The template tests syntax only. No record goes into the ledger.
            let body = template
                .replace("GATE-XXXX-1", id)
                .replace("BD-xxxx", "BD-0062")
                .replace("YYYY-MM-DD", "2026-12-19")
                .replace("check-key", key);
            let file = dir.join(format!("2026-12-19-{key}.md"));
            fs::write(&file, &body).unwrap();
            let (fields, digest) = suite::gate(&fixture, id, key).unwrap();
            assert_eq!(digest, sha(body.as_bytes()));
            assert_eq!(fields["check"], key.as_str());
            fs::write(
                &file,
                body.replacen("date = \"2026-12-19\"", "date = \"2026-12-18\"", 1),
            )
            .unwrap();
            assert!(
                suite::gate(&fixture, id, key)
                    .unwrap_err()
                    .contains("wrong gate binding")
            );
            fs::write(
                &file,
                body.replacen("evidence_links = [", "missing_links = [", 1),
            )
            .unwrap();
            assert!(
                suite::gate(&fixture, id, key)
                    .unwrap_err()
                    .contains("evidence_links")
            );
        }
        eprintln!("{id} {count} declared foundation checks");
    }
    assert!(suite::gate(&fixture, "GATE-SUITE-1", "m0-fsqlite").is_err());
}

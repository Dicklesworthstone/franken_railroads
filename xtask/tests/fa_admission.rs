//! BD-0347. Use the production admission and delivery validators. The
//! optional adapter stays out of this binary and runs in frr-core's tests.
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};
use xtask::{
    ledger,
    registry::admissions::{
        CONSUMER_ADMISSIONS_PATH as REG, PROBLEM_CLASSES_PATH, check_consumer_admissions,
    },
};

fn repo() -> PathBuf {
    env::var_os("E2E_REPO")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_owned()
        })
}
fn read(path: &str) -> String {
    fs::read_to_string(repo().join(path)).unwrap()
}
fn artifact(data: Value) {
    eprintln!("{data}");
    if let Some(path) = env::var_os("FRR_ADMISSION_OUT") {
        fs::write(path, data.to_string()).unwrap();
    }
}

fn records() -> Vec<toml::Table> {
    let doc: toml::Table = read(REG).parse().unwrap();
    let rows: Vec<_> = doc["admission"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| {
            r["capability"]
                .as_str()
                .unwrap()
                .starts_with("fa_money_core::")
        })
        .map(|r| r.as_table().unwrap().clone())
        .collect();
    assert_eq!(rows.len(), 2);
    rows
}

#[test]
fn admission_record_validates() {
    let mut violations = vec![];
    let count = check_consumer_admissions(&repo(), REG, &mut violations);
    assert!(violations.is_empty(), "{violations:?}");
    assert!(count >= 2);
    let digest = ledger::sha256_hex(read("fixtures/core/fa_money_battery.json").as_bytes());
    let rows = records();
    for r in &rows {
        assert!(
            r["limitations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x.as_str().unwrap().contains(&digest))
        );
    }
    artifact(
        json!({"ok":true,"records":rows.len(),"battery_sha256":digest,
        "fixture_only":rows.iter().any(|r|r.get("fixture").and_then(toml::Value::as_bool)==Some(true))}),
    );
}

#[test]
fn missing_field_fails() {
    let dir = env::var_os("E2E_RUN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")))
        .join(format!(
            "bd0347-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    fs::create_dir_all(dir.join("registries")).unwrap();
    fs::copy(
        repo().join(PROBLEM_CLASSES_PATH),
        dir.join(PROBLEM_CLASSES_PATH),
    )
    .unwrap();
    let mut reasons = Vec::new();
    for field in ["limitations", "closure"] {
        let mut doc: toml::Table = read(REG).parse().unwrap();
        let row = doc["admission"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| {
                r["capability"]
                    .as_str()
                    .unwrap()
                    .starts_with("fa_money_core::")
            })
            .unwrap();
        row.as_table_mut().unwrap().remove(field).unwrap();
        let file = format!("{field}.toml");
        fs::write(dir.join(&file), toml::to_string(&doc).unwrap()).unwrap();
        let mut errors = vec![];
        check_consumer_admissions(&dir, &file, &mut errors);
        assert!(
            errors
                .iter()
                .any(|e| e.detail.contains(field) && e.detail.contains("missing")),
            "{errors:?}"
        );
        reasons.extend(errors.into_iter().map(|e| e.detail));
    }
    artifact(json!({"ok":true,"rejections":reasons}));
}

fn binary_roots() -> BTreeMap<String, String> {
    let topology: toml::Table = read("registries/topology.toml").parse().unwrap();
    topology["root"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| {
            let target = r["target"].as_str().unwrap();
            target
                .starts_with("bin:")
                .then(|| (r["id"].as_str().unwrap().to_owned(), target.to_owned()))
        })
        .collect()
}

fn confined(report: &Value) -> bool {
    if report["check"] != "check-deps"
        || report["violations"] != 0
        || report["ineligible"] != 0
        || !report["fixture"].is_null()
    {
        return false;
    }
    let mut required = binary_roots();
    if required.is_empty() {
        return false;
    }
    let Some(rows) = report["closures"].as_array() else {
        return false;
    };
    for row in rows {
        let Some(target) = row["target_spec"].as_str() else {
            return false;
        };
        if !target.starts_with("bin:") {
            continue;
        }
        let Some(id) = row["root"].as_str() else {
            return false;
        };
        let Some(packages) = row["packages"].as_array() else {
            return false;
        };
        if required.remove(id).as_deref() != Some(target)
            || row["eligible"] != true
            || packages.is_empty()
            || !packages
                .iter()
                .all(|p| p.as_str().is_some_and(|n| !n.starts_with("fa-money-core@")))
        {
            return false;
        }
    }
    required.is_empty()
}

#[test]
fn pass_records_exemption_need() {
    // Negative controls exercise the exact shape of check-deps output.
    // The E2E gate requires the actual captured closure report as well.
    let rows:Vec<_>=binary_roots().into_iter().map(|(id,target)|json!({
       "root":id, "target_spec":target,"eligible":true,"packages":["frr-core@0.1.0 (fixture)"]
    })).collect();
    let mut plant =
        json!({"check":"check-deps","violations":0,"ineligible":0,"fixture":null,"closures":rows});
    assert!(confined(&plant));
    plant["closures"][0]["packages"] = json!(["fa-money-core@0.0.1 (plant)"]);
    assert!(!confined(&plant));
    plant["closures"].as_array_mut().unwrap().remove(0);
    assert!(!confined(&plant));
    eprintln!("rejected FA in production and missing binary closure");
}

fn disposition(text: &str, verdict: &str, failed: &[&str]) -> bool {
    if failed.is_empty() {
        verdict == "Pass" && text.contains("§35.2") && text.contains("exemption")
    } else {
        verdict == "Fail"
            && text.contains("frr-core")
            && text.contains("FD-FA-RAIL-17")
            && text.contains("FD-FA-RAIL-9")
            && failed.iter().all(|case| text.contains(case))
    }
}

fn valid_gate(text: &str, name: &str, battery: &[u8], envelope: &str, deps: &[u8]) -> bool {
    let Ok(t) = ledger::front_matter(text) else {
        return false;
    };
    if !ledger::record_problems(&t, false).is_empty() {
        return false;
    }
    let field = |key: &str| t.get(key).and_then(toml::Value::as_str);
    let evidence = |key: &str| t["evidence"].get(key).and_then(toml::Value::as_str);
    let Ok(report) = serde_json::from_slice::<Value>(deps) else {
        return false;
    };
    let Ok(b) = serde_json::from_slice::<Value>(battery) else {
        return false;
    };
    let Some(cases) = b["cases"].as_array() else {
        return false;
    };
    let expected: Value =
        serde_json::from_str(include_str!("../../fixtures/core/fa_money_battery.json")).unwrap();
    let reference = expected["cases"].as_array().unwrap();
    if cases.len() != reference.len()
        || cases
            .iter()
            .zip(reference)
            .any(|(a, b)| a["case"] != b["case"] || a["name"] != b["name"])
    {
        return false;
    }
    let failed: Vec<_> = cases
        .iter()
        .zip(reference)
        .filter(|(a, b)| a != b || a["equal"] != true)
        .filter_map(|(a, _)| a["name"].as_str())
        .collect();
    let sha = |bytes: &[u8]| format!("sha256:{}", ledger::sha256_hex(bytes));
    field("gate") == Some("GATE-SUITE-1")
        && field("check") == Some("fa-money-core")
        && field("kind") == Some("Integrity")
        && field("filer") == Some("BD-0347")
        && name == format!("{}-fa-money-core.md", field("date").unwrap_or_default())
        && evidence("battery") == Some(sha(battery).as_str())
        && evidence("closure_report") == Some(sha(deps).as_str())
        && evidence("envelope") == Some(envelope)
        && evidence("admissions") == Some(sha(read(REG).as_bytes()).as_str())
        && confined(&report)
        && disposition(text, field("verdict").unwrap_or_default(), &failed)
        && evidence("licence_decided_by").is_some_and(|who| !who.trim().is_empty())
        && t["evidence"]
            .get("licence_compatible")
            .and_then(toml::Value::as_bool)
            .is_some_and(|allowed| allowed || !failed.is_empty())
        && t["denominator"]
            .get("count")
            .and_then(toml::Value::as_integer)
            == Some(11)
        && records()
            .iter()
            .all(|r| r.get("fixture").and_then(toml::Value::as_bool) != Some(true))
}

#[test]
fn gate_record_fields() {
    let key = read("registries/gate_keys/GATE-SUITE-1.toml");
    assert!(ledger::key_file_problems("GATE-SUITE-1", &key).is_empty());
    let keys: toml::Table = key.parse().unwrap();
    assert_eq!(
        keys["keys"]["fa-money-core"]["filer"].as_str(),
        Some("BD-0347")
    );
    assert!(!valid_gate("", "", b"", "", b""));
    let pass = "§35.2 requires an explicit exemption";
    let fallback =
        "frr-core retained, FD-FA-RAIL-17 open, FD-FA-RAIL-9 unchanged: mixed_currency_refused";
    assert!(disposition(pass, "Pass", &[]));
    assert!(!disposition("§35.2", "Pass", &[]));
    assert!(!disposition(pass, "Pass", &["mixed_currency_refused"]));
    assert!(disposition(fallback, "Fail", &["mixed_currency_refused"]));
    assert!(!disposition(fallback, "Fail", &["registry_alias_refused"]));
    eprintln!("registered key verified, absent record refused");
    // Running as a logged gate step always requires a filed disposition.
    if env::var_os("FRR_ADMISSION_OUT").is_some() {
        let result = (|| {
            let name = env::var("FA_GATE_RECORD").ok()?;
            if Path::new(&name).file_name()?.to_str()? != name {
                return None;
            }
            let text =
                fs::read_to_string(repo().join("docs/delivery/gates/GATE-SUITE-1").join(&name))
                    .ok()?;
            let deps = fs::read(env::var_os("FA_CLOSURE_REPORT")?).ok()?;
            let battery = fs::read("battery.json").ok()?;
            let e: Value = serde_json::from_slice(&fs::read("envelope.json").ok()?).ok()?;
            Some(valid_gate(
                &text,
                &name,
                &battery,
                e["adapter"].as_str()?,
                &deps,
            ))
        })();
        artifact(
            json!({"ok":result==Some(true),"gate":"GATE-SUITE-1","check":"fa-money-core",
        "required":"filed decision, reviewer, licence, matching battery, envelope and closure evidence"}),
        );
        assert_eq!(result, Some(true), "missing or ineligible FA disposition");
    }
}

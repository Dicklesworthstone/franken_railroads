//! BD-0347. Exercise the adapter in its existing optional test build only.
#![cfg(feature = "fa-money-core")]
use frr_core::{
    Digest,
    quantity::fa_money::{
        AdmissionBreach, FA_ADMISSION_ENVELOPE as ADAPTER, FA_PINNED_REV, FaAdapterError,
        refusal_code,
    },
    refusal::{ExitCode, NativeRefusalMapping, RefusalCode, row},
};
use serde_json::{Value, json};
use std::{env, fs};
use toml::Value as Record;

const RECEIPT: &str = include_str!("../../../fixtures/core/fa_money_battery.json");
const PIN: &str = "6bfdc5240bec0b28645277ece7c286e4110b1b3fc5001d19e7e5faa4f6ed41ed";
const REPO: &str = "https://github.com/Dicklesworthstone/franken_accounting";
const SIZE: &str = "mantissa=i128 scales=0..38 numerator=i128 denominator=NonZeroU128 product=U256";

fn records() -> Vec<Record> {
    let raw = include_str!("../../../registries/consumer_admissions.toml");
    if let Some(repo) = env::var_os("E2E_REPO") {
        let path = std::path::Path::new(&repo);
        for (file, compiled) in [
            ("registries/consumer_admissions.toml", raw),
            ("Cargo.lock", include_str!("../../../Cargo.lock")),
            (
                "crates/frr-core/src/quantity/fa_money.rs",
                include_str!("../src/quantity/fa_money.rs"),
            ),
            ("fixtures/core/fa_money_battery.json", RECEIPT),
        ] {
            assert_eq!(
                Digest::hash(&fs::read(path.join(file)).unwrap()),
                Digest::hash(compiled.as_bytes()),
                "stale admission build for {file}"
            );
        }
    }
    let doc: toml::Table = raw.parse().expect("admission TOML document");
    let mut rows: Vec<_> = doc["admission"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| {
            r["pin"]["artifact"].get("package").and_then(Record::as_str) == Some("fa-money-core")
        })
        .cloned()
        .collect();
    rows.sort_by_key(|r| r["capability"].as_str().unwrap().to_owned());
    assert_eq!(rows.len(), 2);
    rows
}

fn receipt() -> Value {
    let bytes = env::var_os("FRR_ADMISSION_BATTERY")
        .map(|p| fs::read_to_string(p).unwrap())
        .unwrap_or_else(|| RECEIPT.to_owned());
    let body = bytes.strip_suffix('\n').unwrap_or(&bytes);
    assert_eq!(
        Digest::hash(body.as_bytes()).to_string(),
        PIN,
        "wrong BD-0346 receipt"
    );
    serde_json::from_str(body).unwrap()
}

fn artifact(data: Value) {
    eprintln!("{data}");
    if let Some(path) = env::var_os("FRR_ADMISSION_OUT") {
        fs::write(path, data.to_string()).unwrap();
    }
}

#[test]
fn capability_outside_record_fails() {
    let mut limited = ADAPTER;
    limited.alloc_capabilities = &[];
    limited
        .require_capability("Amount::convert_signed_rate")
        .unwrap();
    for op in [
        "largest_remainder",
        "convert_signed_rate",
        "Amount::convert_signed_rate_unchecked",
    ] {
        let err = limited.require_capability(op).unwrap_err();
        assert_eq!(
            err,
            FaAdapterError::OutsideAdmission(AdmissionBreach::CapabilityOutsideEnvelope(op))
        );
        assert_eq!(
            refusal_code(&err),
            NativeRefusalMapping::Registered(RefusalCode::RC_533)
        );
        assert_eq!(
            row(RefusalCode::RC_533).unwrap().exit,
            Some(ExitCode::INTEGRITY)
        );
        eprintln!("{op} outside conversion-only scope refused RC-533, exit 8");
    }
    limited.capabilities = &["largest_remainder"];
    assert!(limited.require_capability("largest_remainder").is_err());
    assert_eq!(
        ADAPTER.require_capability("largest_remainder").is_ok(),
        cfg!(feature = "fa-money-alloc")
    );
}

fn check_pin(rows: &[Record], battery: &Value) {
    let lock: toml::Table = include_str!("../../../Cargo.lock")
        .parse()
        .expect("Cargo.lock document");
    let sources: Vec<_> = lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"].as_str() == Some("fa-money-core"))
        .collect();
    assert_eq!(sources.len(), 1);
    let source = format!("git+{REPO}?rev={FA_PINNED_REV}#{FA_PINNED_REV}");
    assert_eq!(sources[0]["source"].as_str(), Some(source.as_str()));
    assert_eq!(sources[0]["version"].as_str(), Some("0.0.1"));
    assert_eq!(battery["fa_revision"], FA_PINNED_REV);
    assert_eq!(battery["fa_source"], format!("\"{source}\""));
    assert_eq!(battery["fa_packages"], json!(["fa-money-core"]));
    assert_eq!(
        battery["features"],
        json!(["fa-money-core", "fa-money-alloc", "fa-money-probe"])
    );
    for r in rows {
        let pin = &r["pin"];
        assert_eq!(pin["artifact"]["repo"].as_str(), Some(REPO));
        assert_eq!(pin["artifact"]["rev"].as_str(), Some(FA_PINNED_REV));
        assert_eq!(pin["artifact"]["kind"].as_str(), Some("SourceRevision"));
        assert_eq!(pin["owner"]["crate_name"].as_str(), Some("frr-core"));
        assert_eq!(pin["gate"].as_str(), Some("GATE-SUITE-1"));
        assert_eq!(pin["posture"].as_str(), Some("Depend"));
        assert_eq!(r["problem_class"].as_integer(), Some(6));
        assert_eq!(r["determinism"].as_integer(), Some(0));
    }
}
#[test]
fn revision_pinned() {
    check_pin(&records(), &receipt());
    eprintln!("battery, lockfile and both records pin {FA_PINNED_REV}");
}

// The fixture fixes the complete ordered denominator. Recheck both sides
// even when a producer supplies equal=true. Three refusals have distinct
// names on opposite sides of the adapter (BD-0346, cases 6, 9 and 11).
fn disagree(b: &Value) -> Vec<String> {
    let expected: Value = serde_json::from_str(RECEIPT).unwrap();
    let cases = b["cases"].as_array().unwrap();
    let eligible = expected["cases"].as_array().unwrap();
    assert_eq!(cases.len(), eligible.len());
    let mut failed = Vec::new();
    for (c, reference) in cases.iter().zip(eligible) {
        assert_eq!(c["case"], reference["case"]);
        assert_eq!(c["name"], reference["name"]);
        if c["equal"] != true
            || c["in_repo"] != reference["in_repo"]
            || c["adapter"] != reference["adapter"]
        {
            failed.push(c["name"].as_str().unwrap().to_owned());
        }
    }
    if cfg!(feature = "mut-adm-verdict-any") && !failed.is_empty() {
        eprintln!("MUTANT_ACTIVATED: mut-adm-verdict-any (discarded {failed:?})");
        failed.clear();
    }
    failed
}

#[test]
fn verdict_matches_battery() {
    let mut b = receipt();
    assert!(disagree(&b).is_empty());
    b["cases"][5]["adapter"] = json!({"value": "0"});
    assert_eq!(disagree(&b), ["zero_rate_ordinary"]);
    eprintln!("false agreement for zero_rate_ordinary fails and keeps frr-core");
}

fn bound(rows: &[Record], b: &Value) -> bool {
    let hashes: Vec<_> = b["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let mut canonical = c.clone();
            canonical.sort_all_objects();
            Record::String(format!(
                "blake3:{}",
                Digest::hash(canonical.to_string().as_bytes())
            ))
        })
        .collect();
    let closure = format!("blake3:{}", b["closure_hash"].as_str().unwrap());
    rows.iter().all(|r| {
        r["closure"].as_str() == Some(&closure) && r["fixtures"].as_array() == Some(&hashes)
    })
}

#[test]
fn battery_receipt_bound() {
    if env::var_os("FRR_ADMISSION_OUT").is_some() {
        artifact(json!({"ok":false,"expected_receipt_blake3":PIN}));
    }
    let mut rows = records();
    let mut b = receipt();
    check_pin(&rows, &b);
    assert!(bound(&rows, &b));
    assert!(disagree(&b).is_empty());
    artifact(
        json!({"ok":true,"receipt_blake3":PIN,"closure":b["closure_hash"],"rows":b["cases"].as_array().unwrap().len()}),
    );
    b["closure_hash"] = json!("another build");
    assert!(!bound(&rows, &b));
    rows[1]["fixtures"].as_array_mut().unwrap().remove(5);
    assert!(!bound(&rows, &receipt()));
}

// Admit only exact spellings, then encode the capabilities in the adapter's
// wire order. The size spelling is a closed vocabulary including U256.
fn matches_envelope(rows: &[Record]) -> bool {
    if cfg!(feature = "mut-adm-envelope-skip") {
        eprintln!("MUTANT_ACTIVATED: mut-adm-envelope-skip (ignored scope)");
        return true;
    }
    if rows.len() != 2
        || !rows.iter().all(|r| {
            r["supported_size"].as_str() == Some(SIZE)
                && r["arithmetic"].as_str() == Some("ExactInteger")
        })
        || rows[0]["capability"].as_str() != Some("fa_money_core::Amount::convert_signed_rate")
        || rows[1]["capability"].as_str() != Some("fa_money_core::largest_remainder")
        || !rows[0]["pin"]["features"].as_array().unwrap().is_empty()
        || rows[1]["pin"]["features"].as_array().unwrap() != &[Record::String("alloc".into())]
    {
        return false;
    }
    let registered = frr_core::quantity::fa_money::FaAdmissionEnvelope {
        crate_name: "fa-money-core",
        pinned_rev: FA_PINNED_REV,
        default_features: false,
        capabilities: &["Amount::convert_signed_rate"],
        alloc_capabilities: &["largest_remainder"],
        min_scale: 0,
        max_scale: 38,
        mantissa_type: "i128",
        rate_numerator_type: "i128",
        rate_denominator_type: "NonZeroU128",
        arithmetic_class: "ExactInteger",
    };
    registered.digest() == ADAPTER.digest()
}

#[test]
fn envelope_digest_equal() {
    let mut rows = records();
    let wider = Record::String(SIZE.replace("..38", "..40"));
    if env::var("E2E_PLANT").as_deref() == Ok("envelope_mismatch") {
        rows[0]["supported_size"] = wider.clone();
    }
    let matches = matches_envelope(&rows);
    artifact(
        json!({"ok":matches,"adapter":ADAPTER.digest(),"supported_size":rows[0]["supported_size"].as_str()}),
    );
    assert!(matches, "registered envelope differs from BDX-0001");
    rows[1]["supported_size"] = wider;
    assert!(!matches_envelope(&rows), "scale 40 escaped");
    let mut duplicate = records();
    duplicate[1] = duplicate[0].clone();
    assert!(!matches_envelope(&duplicate));
}

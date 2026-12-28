//! Exercise the public compiler with a real generated operating cut.
use frr_core::Blake3;
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn compile() -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["micro-t2a", "--export"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn sl1_compiles_and_reloads_the_generated_local_and_two_controls() {
    let a = compile();
    let b = compile();
    let bytes: Vec<u8> = serde_json::from_value(a["canonical_bytes"].clone()).unwrap();
    assert_eq!(a["output_digest"], Blake3::hash(&bytes).to_string());
    assert_eq!(a["canonical_bytes"], b["canonical_bytes"]);
    assert_eq!(
        a["profile"],
        "2cf8e166bbece929cf68b87c75ca3570bce0010a39f32279a200e0732ed429fa"
    );
    let blocked = a["blocked_starts"].as_array().unwrap();
    assert_eq!(a["rows"].as_u64().unwrap() as usize + blocked.len(), 12);
    assert_eq!(a["rows"], 11);
    assert_eq!(blocked.len(), 1);
    assert_eq!(blocked[0]["class"], 2);
    assert_eq!(blocked[0]["adhesion"], 2);
    let traction = 180_000.0 * 9.80665 * 0.120;
    let resistance = 25_600.0 + 2_760_000.0 * 9.80665 * 0.012;
    assert!((blocked[0]["effort_n"].as_f64().unwrap() - traction).abs() < 1e-6);
    assert!((blocked[0]["resistance_n"].as_f64().unwrap() - resistance).abs() < 1e-6);
    assert_eq!(a["controls"]["low_adhesion"]["admitted"], false);
    assert_eq!(a["controls"]["low_adhesion"]["has_travel"], false);
    assert_eq!(a["tonnage"], 12);
    assert_eq!(a["classes"][2]["vehicles"], 13);
    assert_eq!(a["classes"][3]["vehicles"], 13);
    assert!(
        a["classes"][2]["gross_kg"].as_u64().unwrap()
            > a["classes"][3]["gross_kg"].as_u64().unwrap()
    );
    assert_eq!(a["controls"]["gross_kg"], 2760000);
    assert_eq!(a["controls"]["two_powered"]["admitted"], true);
    assert_eq!(a["controls"]["one_isolated"]["admitted"], false);
    assert!(a["train_hours_per_second"].as_f64().unwrap() > 0.0);
    eprintln!(
        "generated local and §14.4 controls: {} rows, {} bounds, {} bytes, {}",
        a["rows"],
        a["bounds"],
        bytes.len(),
        a["output_digest"]
    );
}

fn probe(dir: &Path, step: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["micro-t2a", "--probe", step, "--dir"])
        .arg(dir)
        .output()
        .unwrap()
}

#[test]
fn stored_table_is_pinned_across_processes_and_binds_both_refusals() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "sl1-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let check = |step: &str| {
        let out = probe(&dir, step);
        assert!(
            out.status.success(),
            "{step}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        let filed = fs::read(dir.join(format!("{step}.json"))).unwrap();
        assert_eq!(report, serde_json::from_slice::<Value>(&filed).unwrap());
        assert_eq!(report["bead"], "BD-0085.3");
        assert_eq!(report["claim_type"], "TARGET");
        assert_eq!(report["reality"], "no-claim");
        report
    };
    let cards = check("cards");
    let built = check("compile");
    assert_eq!(built["world"], cards["world"]);
    for (i, name) in ["davis", "tedb", "profile"].iter().enumerate() {
        assert_eq!(built["cards"][i], cards[*name]);
    }
    let pin = &built["output_digest"];
    let mut bytes = fs::read(dir.join("sl1-t2a.bin")).unwrap();
    assert_eq!(pin, &Blake3::hash(&bytes).to_string());
    let again = check("recompile");
    assert_eq!(again["same_bytes"], true);
    assert_eq!(&again["output_digest"], pin);
    let change = check("change");
    assert_ne!(&change["output_digest"], pin);
    assert!(change["different_runs"].as_u64().unwrap() > 0);
    let substituted = check("substitute");
    assert_eq!(substituted["card"], cards["tedb"]);
    assert_eq!(substituted["refusal_code"], 525);
    let mismatch = check("world");
    assert_eq!(mismatch["world_card"], change["card"]);
    assert_eq!(mismatch["refusal_code"], 540);
    let controls = check("tonnage");
    assert_eq!(&controls["output_digest"], pin);
    assert_eq!(controls["low_adhesion"]["has_travel"], false);

    // Keep the original intact. Present a changed file with its old pin
    // in a second directory, with no pre-existing report to mask the error.
    let bad = dir.join("changed");
    fs::create_dir(&bad).unwrap();
    fs::copy(dir.join("compile.json"), bad.join("compile.json")).unwrap();
    bytes[0] ^= 1;
    fs::write(bad.join("sl1-t2a.bin"), bytes).unwrap();
    let out = probe(&bad, "tonnage");
    assert_eq!(out.status.code(), Some(2));
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("DigestMismatch"), "{error}");
    assert!(!bad.join("tonnage.json").exists());
    eprintln!("{pin}: 7 reports, store 525, world 540, changed table refused ({error})");
}

//! Exercise the public compiler with a real generated operating cut.
use frr_core::Blake3;
use serde_json::Value;
use std::process::Command;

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
    assert_eq!(a["rows"], 12);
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

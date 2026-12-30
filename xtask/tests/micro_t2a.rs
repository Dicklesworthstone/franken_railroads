//! Exercise the public compiler with a real generated operating cut.
use frr_core::{Blake3, quantity::Determinism};
use frr_gen::generated::ShortlineCards;
use frr_micro::table::{
    AdhesionClass, CardStore, MicroVariant, PneumaticSupport, load_pinned_table,
};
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

/// Two fresh compiles can agree on a different table. Start with the
/// published bytes and the three bindings from the world, independently
/// of what the compiler reports today.
#[test]
fn shortline1_artifact_filed() {
    const PIN: &str = "0ea3151433b3d71068916bda3464332ef2ea1181e54e05190c41f39a5300bcd7";
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../artifacts/micro/sl1-t2a")
        .join(format!("{PIN}.bin"));
    let filed = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let world = ShortlineCards::load().unwrap();
    let bound = world.digests();
    let cards = [bound.davis, bound.tedb, bound.profile.to_content_hash()];
    let (_, profile) = world.into_parts();
    let store = CardStore::from([
        (
            bound.davis,
            include_bytes!("../../crates/frr-gen/cards/davis-sl1-v1.toml").to_vec(),
        ),
        (
            bound.tedb,
            include_bytes!("../../crates/frr-gen/cards/tedb-sl1-v1.toml").to_vec(),
        ),
        (cards[2], profile.rail_profile().canonical_bytes()),
    ]);
    let table = load_pinned_table(&filed, PIN.parse().unwrap(), &cards, bound.profile, &store)
        .expect("the filed table must load against the committed Shortline-1 world");
    let producer = &table.producer;
    assert_eq!(producer.cards, cards);
    assert_eq!(producer.profile, bound.profile);
    assert_eq!(producer.variant, MicroVariant::T2aPointMass);
    assert_eq!(producer.d_class, Determinism::D2);
    assert_eq!(producer.pneumatic, PneumaticSupport::SimpleOnly);

    let mut fresh = compile();
    assert_eq!(fresh["output_digest"], PIN);
    assert_eq!(fresh["code_rev"], producer.code_rev.to_string());
    assert_eq!(fresh["cards"], serde_json::json!(cards));
    assert_eq!(fresh["profile"], cards[2].to_string());
    let bytes: Vec<u8> = serde_json::from_value(fresh["canonical_bytes"].take()).unwrap();
    assert_eq!(
        filed, bytes,
        "recompile changed the published rows or manifest"
    );
    assert_eq!(table.canonical_bytes().unwrap(), filed);

    // Both dry controls have travel rows. Those rows alone cannot
    // distinguish a serviceable consist from the same load after isolation.
    for (class, admitted) in [(1, true), (2, false)] {
        let mut controls = table.tonnage.iter().filter(|r| {
            let key = r.traversal;
            key.seg.get() == 1 && key.class.0 == class && key.adhesion == AdhesionClass::DRY
        });
        let rating = controls.next().expect("missing ruling-grade rating");
        assert!(controls.next().is_none(), "ambiguous dry control {class}");
        assert!(table.row(rating.traversal).is_some());
        assert_eq!(rating.supported_gross_kg, [2_760_000]);
        assert_eq!(rating.admits(2_760_000), admitted, "dry control {class}");
        eprintln!(
            "{PIN} dry class {class}: gross 2760000 kg, ceiling {:?}, admitted {admitted}",
            rating.max_admitted_gross_kg
        );
    }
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

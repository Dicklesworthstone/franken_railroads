//! Run the real Cab on a synthetic same-day cut, including CV-3 exits.
use frr_core::Digest;
use frr_regime::{LawStatus, RegisterArchive, audit::*};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const BLOBS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/regime/blobs");

fn input() -> AuditArchive {
    let mut register: RegisterArchive =
        serde_json::from_slice(include_bytes!("../../../fixtures/regime/register.json")).unwrap();
    let today = register.laws[0].sources[0].retrieved;
    register.as_of = today;
    register.previous_verifications.clear();
    for row in &mut register.laws {
        row.verified_on = today;
    }
    register.actions[0].verified_on = today;
    // Keep the recorded action unresolved. Only the second provision
    // is planted. Use an existing acquisition at its real fixture time.
    let status = register.laws[1].status.clone();
    register.laws[1].status = LawStatus::InForce;
    let snapshot = &register.snapshots[0];
    let at = snapshot.manifest.retrieved_at;
    let observations = register
        .laws
        .iter()
        .enumerate()
        .map(|(i, law)| {
            let digest = law.sources[0].digest;
            Observation {
                row: law.id,
                previous_at: at,
                checked_at: at,
                attempts: vec![Attempt::Captured {
                    snapshot: snapshot.id,
                    digest,
                }],
                planted_error: i == 1,
                review: (i == 1).then(|| Review {
                    reviewer: Digest::hash(b"synthetic Cab reviewer"),
                    source: digest,
                    quote: "Part 1145: vacated in this example".into(),
                    status: status.clone(),
                    valid: law.valid,
                    successor: None,
                }),
            }
        })
        .collect();
    let view = register.clone().open().unwrap();
    AuditArchive {
        register,
        today,
        dockets: DocketReceipts {
            register_revision: view.audit_revision(),
            docket: view.docket_cursor(),
            observations,
        },
    }
}

fn directory() -> PathBuf {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let dir = std::env::temp_dir().join(format!(
        "regime-audit-{}-{}",
        std::process::id(),
        now.as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str], expected: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .current_dir(dir)
        .args(["--robot", "regime", "audit"])
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    eprintln!(
        "regime audit {args:?} exit {} expected {expected} {err}",
        out.status
    );
    for forbidden in [
        "fixture:private",
        "Synthetic Rule Book fixture",
        "Part 1145: vacated",
        "synthetic Cab reviewer",
    ] {
        assert!(!text.contains(forbidden) && !err.contains(forbidden));
    }
    assert_eq!(out.status.code(), Some(expected), "{text}");
    assert_eq!(text.lines().count(), 1, "{text}");
    let reply: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(reply["data_digest"], frr_cli::data_digest(&reply["data"]));
    assert_eq!(reply["effect"]["execution_authorized"], false);
    for flag in frr_verbs::envelope::HARD_FALSE_FLAGS {
        assert_eq!(reply["flags"][flag], false);
    }
    if expected == 2 {
        assert_eq!(reply["event"], "frr.usage/1");
    } else {
        assert_eq!(reply["event"], "frr.regime.audit/1");
    }
    reply
}

#[test]
fn receipt_is_the_full_audited_cut_even_when_blocked() {
    let root = directory();
    let a = input();
    let raw = serde_json::to_vec(&a).unwrap();
    fs::write(root.join("audit cut.json"), &raw).unwrap();
    let blobs = root.join("blobs");
    fs::create_dir(&blobs).unwrap();
    let held = a
        .register
        .laws
        .iter()
        .flat_map(|l| &l.sources)
        .chain(a.register.actions.iter().flat_map(|action| &action.sources))
        .map(|src| {
            let name = src.digest.to_string();
            let bytes = fs::read(Path::new(BLOBS).join(&name)).unwrap();
            if !blobs.join(&name).exists() {
                fs::write(blobs.join(name), &bytes).unwrap();
            }
            (src.digest, bytes)
        })
        .collect();
    let expected = a.evaluate(&held).unwrap();
    let first = run(&root, &["--register", "audit cut.json"], 0);
    let again = run(
        &root,
        &[
            "--register",
            "audit cut.json",
            "--blobs",
            BLOBS,
            "--key",
            "audit-1",
        ],
        0,
    );
    assert_eq!(first["data"], again["data"]);
    assert_eq!(first["data"]["digest"], json!(expected.digest()));
    let r = &first["data"]["receipt"];
    assert_eq!(r, &json!(expected));
    assert_eq!(r["synthetic"], true);
    assert_eq!(r["rows"][0]["disposition"], "PendingReview");
    assert_eq!(r["rows"][1]["disposition"], "Stale");
    assert_eq!(r["blocked"][0]["rows"], json!([1144, 1145]));
    assert_eq!(fs::read(root.join("audit cut.json")).unwrap(), raw);
}

#[test]
fn distinguish_usage_degraded_index_and_io() {
    let dir = directory();
    fs::write(dir.join("invalid"), b"not JSON").unwrap();
    let mut a = input();
    fs::write(dir.join("audit.json"), serde_json::to_vec(&a).unwrap()).unwrap();
    run(&dir, &["--register", "invalid"], 2);
    run(&dir, &["--blobs", BLOBS], 2);
    run(&dir, &["--register", "audit.json", "--row", "1144"], 2);
    a.dockets.observations.reverse();
    a.dockets.observations.truncate(1);
    fs::write(dir.join("incomplete"), serde_json::to_vec(&a).unwrap()).unwrap();
    run(&dir, &["--register", "incomplete", "--blobs", BLOBS], 2);
    let r = run(&dir, &["--register", "audit.json"], 4);
    assert_eq!(r["refusal"]["code"], "RC-612");
    let corrupt = dir.join("blobs");
    fs::create_dir(&corrupt).unwrap();
    for source in [
        &a.register.laws[0].sources[0],
        &a.register.actions[0].sources[0],
    ] {
        fs::write(corrupt.join(source.digest.to_string()), b"altered").unwrap();
    }
    assert_eq!(
        run(&dir, &["--register", "audit.json"], 4)["refusal"]["code"],
        "RC-612"
    );
    assert_eq!(
        run(&dir, &["--register", "blobs"], 5)["refusal"]["code"],
        "RC-613"
    );
}

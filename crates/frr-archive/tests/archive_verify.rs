//! BD-0010 fixture cases 1–11: `e2e/week0_archive_verify.sh`, run on the
//! Week-0 runner against a five-target fixture archive (two `Captured`, one
//! `CapturedUnpinned` NARN-like row, one `Partial`, one `Lost`) whose second
//! copy and retained manifest sit on another device. Rows and blobs are
//! written by the production store, manifest and replicate code; every case
//! judges the real script's `log.jsonl`, its runner-computed summary, the
//! validator's verdict and the exit status. Fixture files are kept for
//! inspection under `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use frr_archive::appj::TargetClass;
use frr_archive::capture;
use frr_archive::inventory::{self, AccessMode, Inventory, Role, Target};
use frr_archive::manifest::{
    self, BlobRef, Disposition, GENESIS, Retrieval, Row, SecondCopy, Upstream,
};
use frr_archive::store;
use serde_json::Value;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0010-{name}-{}-{n}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

#[cfg(unix)]
fn independent_second_root(primary: &Path, name: &str) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let primary_device = fs::metadata(primary).unwrap().dev();
    let candidates: Vec<PathBuf> = match std::env::var_os("FRR_TEST_SECOND_COPY_ROOT") {
        Some(path) => vec![PathBuf::from(path)],
        None => vec![PathBuf::from("/dev/shm"), std::env::temp_dir()],
    };
    for parent in candidates {
        if let Ok(m) = fs::metadata(&parent)
            && m.is_dir()
            && m.dev() != primary_device
        {
            let n = NEXT.fetch_add(1, Ordering::SeqCst);
            let d = parent.join(format!("bd0010-second-{name}-{}-{n}", std::process::id()));
            fs::create_dir_all(&d).unwrap();
            return d;
        }
    }
    panic!(
        "BD-0010 tests need an independent filesystem; set FRR_TEST_SECOND_COPY_ROOT to a different device"
    );
}

#[cfg(not(unix))]
fn independent_second_root(_primary: &Path, _name: &str) -> PathBuf {
    panic!("independent archive device verification requires a supported Unix platform");
}

// ------------------------------------------------------------ fixture

const INV_DIGEST_AT: &str = "2026-11-30T00:00:00Z";
const T: [&str; 5] = [
    "t1-captured",
    "t2-captured",
    "t3-unpinned",
    "t4-partial",
    "t5-lost",
];

struct Fx {
    dir: PathBuf,
    inv_path: PathBuf,
    inv: Inventory,
    manifest: PathBuf,
    store: PathBuf,
    second: PathBuf,
}

impl Fx {
    fn retained(&self) -> PathBuf {
        self.second.join("week0_manifest.jsonl")
    }
}

fn target(id: &str, src: &str, class: TargetClass) -> Target {
    Target {
        target_id: id.into(),
        src: src.into(),
        class,
        role: Role::Data,
        expected_title: format!("Fixture {id}"),
        endpoint: format!("https://fixtures.invalid/{id}"),
        method: AccessMode::HttpFile,
        expected_support: format!("BD-0010 fixture target {id}"),
        listing_evidence: "offline fixture".into(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

fn targets() -> Vec<Target> {
    vec![
        target(T[0], "SRC-US-041", TargetClass::Ep724Workbook),
        target(T[1], "SRC-US-041", TargetClass::Ep724Workbook),
        target(T[2], "SRC-NA-001", TargetClass::SameWeekLowerUrgency),
        target(T[3], "SRC-US-054", TargetClass::Ep724Workbook),
        target(T[4], "SRC-US-041", TargetClass::Ep724Workbook),
    ]
}

fn row(fx: &Fx, t: &Target, blobs: &[&[u8]], disposition: Disposition) -> Row {
    let mut refs = Vec::new();
    let mut copies = Vec::new();
    for b in blobs {
        let (hex, _) = store::put(&fx.store, b).unwrap();
        copies.push(SecondCopy {
            sha256: hex.clone(),
            location: format!("offline-second/store/open/raw/{hex}"),
        });
        refs.push(BlobRef {
            sha256: hex,
            bytes: b.len() as u64,
            media_type: "text/csv".into(),
        });
    }
    let lost = matches!(disposition, Disposition::Lost { .. });
    Row {
        target_id: t.target_id.clone(),
        src: t.src.clone(),
        role: "Data".into(),
        expected_title: t.expected_title.clone(),
        listed_title: None,
        endpoint: t.endpoint.clone(),
        retrieved_at: (!lost).then_some(1_796_000_000_000),
        retrieval: (!lost).then(|| Retrieval::Automated {
            client: "frr-archive/0.1".into(),
            http_status: 200,
        }),
        blobs: refs,
        upstream: if lost {
            Upstream::Absent
        } else {
            Upstream::Http {
                last_modified: None,
                etag: None,
            }
        },
        published: None,
        observed_coverage: None,
        schema_observed: None,
        disposition,
        second_copy: copies,
        inventory_digest: fx.inv.inventory.digest.clone(),
        revision_of: None,
        prev: GENESIS.into(),
    }
}

/// The five-target archive: primary store and manifest, then a replicate
/// to the second copy, which also retains the manifest there.
fn fixture(name: &str) -> Fx {
    fixture_with(name, Vec::new())
}

/// [`fixture`] with `extra` inventory targets that have no row yet.
fn fixture_with(name: &str, extra: Vec<Target>) -> Fx {
    let dir = scratch(name);
    let mut all = targets();
    all.extend(extra);
    let inv = inventory::freeze(all, INV_DIGEST_AT, None);
    let inv_path = dir.join("week0_inventory.toml");
    fs::write(&inv_path, inventory::to_toml(&inv)).unwrap();
    let fx = Fx {
        store: dir.join("primary"),
        manifest: dir.join("primary/week0_manifest.jsonl"),
        second: independent_second_root(&dir, name),
        inv_path,
        inv,
        dir,
    };
    let ts = targets();
    let rows = vec![
        row(
            &fx,
            &ts[0],
            &[b"week,cars\n1,10\n"],
            Disposition::Captured { pinned_cut: None },
        ),
        row(
            &fx,
            &ts[1],
            &[b"week,cars\n2,20\n", b"{\"rows\":1}"],
            Disposition::Captured { pinned_cut: None },
        ),
        row(
            &fx,
            &ts[2],
            &[b"{\"features\":[1,2,3]}"],
            Disposition::CapturedUnpinned,
        ),
        row(
            &fx,
            &ts[3],
            &[b"week,cars\n3,"],
            Disposition::Partial {
                reason: "fixture body ended before Content-Length".into(),
            },
        ),
        row(
            &fx,
            &ts[4],
            &[],
            Disposition::Lost {
                expected_title: ts[4].expected_title.clone(),
                reason: "HTTP 404 at https://fixtures.invalid/t5-lost".into(),
                last_attempt: 1_796_000_001_000,
                expected_support: ts[4].expected_support.clone(),
            },
        ),
    ];
    manifest::append_batch(&fx.manifest, GENESIS, &rows).unwrap();
    let rep = capture::replicate(&fx.manifest, &fx.store, &fx.second);
    assert!(rep.failures.is_empty(), "replicate: {:?}", rep.failures);
    assert_eq!(rep.retained_rows, 5);
    fx
}

fn manifest_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn write_lines(path: &Path, lines: &[String]) {
    fs::write(
        path,
        lines.iter().map(|l| format!("{l}\n")).collect::<String>(),
    )
    .unwrap();
}

fn blob_of(fx: &Fx, target: &str) -> String {
    let rows = manifest::read_rows(&fx.manifest).unwrap();
    rows.iter().find(|r| r.target_id == target).unwrap().blobs[0]
        .sha256
        .clone()
}

/// Make a store file writable again (blobs are stored read-only).
fn writable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
}

// ------------------------------------------------------------ running the script

struct Run {
    exit: i32,
    dir: PathBuf,
    recs: Vec<Value>,
}

impl Run {
    fn summary(&self) -> &Value {
        self.recs
            .iter()
            .rev()
            .find(|r| r["tag"] == "summary")
            .expect("the runner always writes a summary")
    }

    fn step(&self, step: &str) -> &Value {
        self.recs
            .iter()
            .find(|r| r["step"] == step)
            .unwrap_or_else(|| panic!("no record for {step}"))
    }

    fn verdict(&self, step: &str) -> String {
        let r = self.step(step);
        r["verdict"]
            .as_str()
            .map_or_else(|| format!("{}", r["tag"]), str::to_string)
    }

    fn validator(&self) -> Value {
        let o = Command::new("python3")
            .arg("-I")
            .arg(repo().join("e2e/lib/week0_validate.py"))
            .arg("validate")
            .arg(&self.dir)
            .output()
            .unwrap();
        serde_json::from_slice(&o.stdout).unwrap()
    }
}

fn verify(fx: &Fx, case: &str, inventory: &Path, plant: Option<&str>) -> Run {
    let out = fx.dir.join("e2e");
    let mut cmd = Command::new("bash");
    cmd.arg(repo().join("e2e/week0_archive_verify.sh"))
        .env("FRR_ARCHIVE_BIN", env!("CARGO_BIN_EXE_frr-archive"))
        .env("W0_ARCHIVE_INVENTORY", inventory)
        .env("W0_ARCHIVE_MANIFEST", &fx.manifest)
        .env("W0_ARCHIVE_STORE", &fx.store)
        .env("W0_SECOND_ROOT", &fx.second)
        .env("W0_OUT_ROOT", &out)
        .env("W0_RUN_ID", case)
        .env_remove("W0_RETAINED_MANIFEST")
        .env_remove("W0_BYTE_BUDGET")
        .env_remove("E2E_PLANT");
    if let Some(p) = plant {
        cmd.env("E2E_PLANT", p);
    }
    let o = cmd.output().unwrap();
    let exit = o.status.code().unwrap_or(-1);
    eprintln!(
        "[{case}] exit {exit}\n{}",
        String::from_utf8_lossy(&o.stderr)
            .lines()
            .filter(|l| !l.contains(": pass ("))
            .collect::<Vec<_>>()
            .join("\n")
    );
    // Case 11: CV-4 never uses exit 1.
    assert_ne!(exit, 1, "[{case}] exit 1 is outside the CV-4 vocabulary");
    let dir = out.join("week0_archive_verify").join(case);
    let recs = fs::read_to_string(dir.join("log.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let run = Run { exit, dir, recs };
    eprintln!("[{case}] summary {}", run.summary());
    run
}

fn target_step(id: &str) -> String {
    format!("target/{id}")
}

// ------------------------------------------------------------ cases

/// 1 and 10: a clean archive passes 4 + 5 steps; the `CapturedUnpinned`
/// row is re-hashed and restored like a `Captured` one and logged as such.
#[test]
fn all_good() {
    let fx = fixture("all-good");
    let run = verify(&fx, "all_good", &fx.inv_path, None);
    let s = run.summary();
    assert_eq!(run.exit, 0);
    assert_eq!(
        (s["denominator"].as_u64(), s["passed"].as_u64()),
        (Some(9), Some(9))
    );
    assert_eq!(run.validator()["verdict"], "Valid");
    let unpinned = run.step(&target_step(T[2]));
    assert_eq!(unpinned["verdict"], "pass");
    assert_eq!(unpinned["status"], "CapturedUnpinned");
    let h = &unpinned["hashes"][0];
    assert!(h["expected"].is_string());
    assert_eq!(h["actual_primary"], h["expected"]);
    assert_eq!(h["actual_restored"], h["expected"]);
    let two = run.step(&target_step(T[1]));
    assert_eq!(
        two["hashes"].as_array().unwrap().len(),
        2,
        "both blobs logged"
    );
    let lost = run.step(&target_step(T[4]));
    assert_eq!(lost["status"], "Lost");
    assert!(lost["hashes"].is_null());
    for k in [
        "expected_title",
        "reason",
        "last_attempt",
        "expected_support",
    ] {
        assert!(!lost["lost"][k].is_null(), "Lost field {k} logged");
    }
    assert_eq!(
        run.step(&target_step(T[3]))["partial_reason"],
        "fixture body ended before Content-Length"
    );
    let denom = &s["inventory_denominator"];
    assert_eq!(denom["Ep724Workbook"]["Captured"], 2);
    assert_eq!(denom["Ep724Workbook"]["Partial"], 1);
    assert_eq!(denom["Ep724Workbook"]["Lost"], 1);
    assert_eq!(denom["SameWeekLowerUrgency"]["CapturedUnpinned"], 1);
    eprintln!("all_good: 9/9 passed, denominator {denom}");
}

/// 2 and the planted negative: a sixth inventory row with no disposition.
#[test]
fn missing_target() {
    let fx = fixture("missing");
    let run = verify(&fx, "missing_target", &fx.inv_path, Some("missing_target"));
    let s = run.summary();
    assert_eq!(run.exit, 2);
    assert_eq!(s["first_failing"], "join_completeness");
    assert_eq!(s["plant"], "missing_target");
    assert_eq!(run.verdict("join_completeness"), "fail");
    assert_eq!(run.verdict(&target_step("zz-plant-missing-target")), "fail");
    for id in T {
        assert_eq!(
            run.verdict(&target_step(id)),
            "pass",
            "{id} primary hashes intact"
        );
    }
    assert_eq!(s["denominator"], 10);
    assert_eq!(s["inventory_denominator"]["Ep724Workbook"]["failed"], 1);
    assert_eq!(run.validator()["verdict"], "Valid");
}

/// 3: an unreadable second-copy blob fails restore; the primary hash holds.
#[test]
fn unreadable_second_copy() {
    use std::os::unix::fs::PermissionsExt;
    let fx = fixture("unreadable");
    let blob = store::blob_path(&fx.second, &blob_of(&fx, T[1]));
    fs::set_permissions(&blob, fs::Permissions::from_mode(0o000)).unwrap();
    let run = verify(&fx, "unreadable_second_copy", &fx.inv_path, None);
    fs::set_permissions(&blob, fs::Permissions::from_mode(0o444)).unwrap();
    assert_eq!(run.exit, 2);
    let r = run.step(&target_step(T[1]));
    assert_eq!(r["verdict"], "fail");
    let h = &r["hashes"][0];
    assert_eq!(h["actual_primary"], h["expected"], "primary hash intact");
    assert!(h["actual_restored"].is_null(), "restore failed: {h}");
    for id in [T[0], T[2], T[3], T[4]] {
        assert_eq!(run.verdict(&target_step(id)), "pass");
    }
}

/// 4: one changed byte in a primary blob fails that target's re-hash.
#[test]
fn tampered_primary_byte() {
    let fx = fixture("tampered");
    let path = store::blob_path(&fx.store, &blob_of(&fx, T[0]));
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 1;
    writable(&path);
    fs::write(&path, &bytes).unwrap();
    let run = verify(&fx, "tampered_primary_byte", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    let r = run.step(&target_step(T[0]));
    assert_eq!(r["verdict"], "fail");
    assert_ne!(r["hashes"][0]["actual_primary"], r["hashes"][0]["expected"]);
    assert_eq!(
        r["hashes"][0]["actual_restored"],
        r["hashes"][0]["expected"]
    );
    assert_eq!(run.summary()["first_failing"], target_step(T[0]));
}

/// 5: a retained row whose sha256 differs fails the retained-manifest match.
#[test]
fn retained_manifest_divergence() {
    let fx = fixture("divergent");
    let mut lines = manifest_lines(&fx.retained());
    let sha = blob_of(&fx, T[0]);
    let other = "0".repeat(64);
    lines[0] = lines[0].replace(&sha, &other);
    writable(&fx.retained());
    write_lines(&fx.retained(), &lines);
    let run = verify(&fx, "retained_manifest_divergence", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    assert_eq!(run.verdict("retained_manifest_match"), "fail");
    assert_eq!(
        run.verdict(&target_step(T[0])),
        "fail",
        "restore uses the retained hash"
    );
    assert_eq!(run.verdict("manifest_chain"), "pass");
}

/// 6: a `Lost` row lacking `last_attempt` fails its target step.
#[test]
fn lost_incomplete() {
    let fx = fixture("lost-incomplete");
    let mut lines = manifest_lines(&fx.manifest);
    let mut v: Value = serde_json::from_str(&lines[4]).unwrap();
    v["disposition"]["Lost"]
        .as_object_mut()
        .unwrap()
        .remove("last_attempt");
    lines[4] = serde_json::to_string(&v).unwrap();
    for p in [&fx.manifest, &fx.retained()] {
        writable(p);
        write_lines(p, &lines);
    }
    let run = verify(&fx, "lost_incomplete", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    let r = run.step(&target_step(T[4]));
    assert_eq!(r["verdict"], "fail");
    assert!(r["lost"]["last_attempt"].is_null());
    for id in [T[0], T[1], T[2], T[3]] {
        assert_eq!(run.verdict(&target_step(id)), "pass");
    }
}

/// 7: a disposition whose target_id is not in the inventory fails the join.
#[test]
fn orphan_disposition() {
    let fx = fixture("orphan");
    let rows = manifest::read_rows(&fx.manifest).unwrap();
    let mut orphan = rows[0].clone();
    orphan.target_id = "zz-orphan".into();
    manifest::append(&fx.manifest, &manifest::head(&rows), &orphan).unwrap();
    let rep = capture::replicate(&fx.manifest, &fx.store, &fx.second);
    assert!(rep.failures.is_empty(), "{:?}", rep.failures);
    let run = verify(&fx, "orphan_disposition", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    assert_eq!(run.verdict("join_completeness"), "fail");
    assert_eq!(run.summary()["first_failing"], "join_completeness");
    let join: Value =
        serde_json::from_str(&fs::read_to_string(run.dir.join("audit/join.json")).unwrap())
            .unwrap();
    assert_eq!(join["orphans"], serde_json::json!(["zz-orphan"]));
}

/// 8: a script-written summary and a zero-check run are both rejected.
#[test]
fn forged_summary() {
    let dir = scratch("forged");
    let lib = repo().join("e2e/lib/week0_runner.sh");
    let forged = dir.join("forged_summary.sh");
    // A complete, well-formed summary: rejected for being the script's own
    // (a second summary, V3), not for a missing field.
    let summary = serde_json::json!({
        "tag": "summary", "ts_utc": "2026-11-30T00:00:00Z", "run_id": "forged",
        "script": "forged_summary", "denominator": 1, "passed": 1, "failed": 0,
        "skipped": 0, "unexecuted": 0, "faults": 0, "first_failing": null,
        "run_manifest": null, "bead": "BD-0010", "replay_refs": [], "runner": "week0-minimal"
    });
    fs::write(
        &forged,
        format!(
            "set -euo pipefail\nsource '{}'\nw0_plan BD-0010 only audit/x.json 'ok == true'\nmkdir -p \"$W0_RUN_DIR/audit\"\necho '{{\"ok\": true}}' > \"$W0_RUN_DIR/audit/x.json\"\nw0_check_step only audit/x.json 'ok == true'\necho '{summary}' >> \"$W0_RUN_DIR/log.jsonl\"\nw0_finish\n",
            lib.display()
        ),
    )
    .unwrap();
    let zero = dir.join("zero_checks.sh");
    fs::write(
        &zero,
        format!(
            "set -euo pipefail\nsource '{}'\nw0_plan BD-0010\nw0_finish\n",
            lib.display()
        ),
    )
    .unwrap();
    for (script, case) in [(&forged, "forged"), (&zero, "zero")] {
        let o = Command::new("bash")
            .arg(script)
            .env("W0_OUT_ROOT", dir.join("e2e"))
            .env("W0_RUN_ID", case)
            .env_remove("E2E_PLANT")
            .output()
            .unwrap();
        let exit = o.status.code().unwrap_or(-1);
        eprintln!(
            "[{case}] exit {exit}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(exit, 3, "{case} must be a runner fault, never a pass");
        let name = script.file_stem().unwrap().to_str().unwrap();
        let v = Command::new("python3")
            .arg("-I")
            .arg(repo().join("e2e/lib/week0_validate.py"))
            .arg("validate")
            .arg(dir.join("e2e").join(name).join(case))
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&v.stdout).unwrap();
        eprintln!("[{case}] validator {v}");
        assert_eq!(v["exit"], 3);
        let rule = if case == "forged" { "V3" } else { "V5" };
        assert!(
            v.to_string().contains(rule),
            "{case}: expected rule {rule}: {v}"
        );
    }
}

/// 9: an edited earlier row breaks the hash chain.
#[test]
fn broken_chain() {
    let fx = fixture("chain");
    let mut lines = manifest_lines(&fx.manifest);
    lines[1] = lines[1].replace("Fixture t2-captured", "Fixture t2-captured (edited)");
    for p in [&fx.manifest, &fx.retained()] {
        writable(p);
        write_lines(p, &lines);
    }
    let run = verify(&fx, "broken_chain", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    assert_eq!(run.verdict("manifest_chain"), "fail");
    assert_eq!(run.verdict("retained_manifest_match"), "pass");
    let chain: Value =
        serde_json::from_str(&fs::read_to_string(run.dir.join("audit/chain.json")).unwrap())
            .unwrap();
    eprintln!("broken_chain: {chain}");
    assert_eq!(chain["chain_ok"], false);
}

/// The retained manifest on the primary's own device is not independent.
#[test]
fn retained_manifest_on_primary_device_refused() {
    let fx = fixture("same-device");
    let local = fx.dir.join("retained-local.jsonl");
    fs::copy(fx.retained(), &local).unwrap();
    let out = fx.dir.join("e2e");
    let o = Command::new("bash")
        .arg(repo().join("e2e/week0_archive_verify.sh"))
        .env("FRR_ARCHIVE_BIN", env!("CARGO_BIN_EXE_frr-archive"))
        .env("W0_ARCHIVE_INVENTORY", &fx.inv_path)
        .env("W0_ARCHIVE_MANIFEST", &fx.manifest)
        .env("W0_ARCHIVE_STORE", &fx.store)
        .env("W0_SECOND_ROOT", &fx.second)
        .env("W0_RETAINED_MANIFEST", &local)
        .env("W0_OUT_ROOT", &out)
        .env("W0_RUN_ID", "same_device")
        .env_remove("E2E_PLANT")
        .env_remove("W0_BYTE_BUDGET")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    let log = fs::read_to_string(out.join("week0_archive_verify/same_device/log.jsonl")).unwrap();
    let rec: Value = log
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|r| r["step"] == "retained_manifest_match")
        .unwrap();
    assert_eq!(rec["verdict"], "fail");
}

/// BD-0009: a provisional placeholder resolved by a `Superseded` row passes
/// its step when its resolver holds captured bytes; planted, the same row
/// naming the `Lost` target fails, and so does a disposition the audit
/// cannot name (which the old fallback predicate let through).
#[test]
fn superseded_placeholder() {
    const P: &str = "t6-placeholder";
    let placeholder = || {
        let mut t = target(P, "SRC-US-041", TargetClass::Ep724Workbook);
        t.provisional = true;
        t
    };
    let append = |fx: &Fx, row: &Row| {
        let rows = manifest::read_rows(&fx.manifest).unwrap();
        manifest::append(&fx.manifest, &manifest::head(&rows), row).unwrap();
        let rep = capture::replicate(&fx.manifest, &fx.store, &fx.second);
        assert!(rep.failures.is_empty(), "{:?}", rep.failures);
    };

    let fx = fixture_with("superseded", vec![placeholder()]);
    let rows = manifest::read_rows(&fx.manifest).unwrap();
    let ok = frr_archive::supersede::row(&fx.inv, &rows, P, &[T[0].to_string()], "resolved by t1")
        .unwrap();
    append(&fx, &ok);
    let run = verify(&fx, "superseded", &fx.inv_path, None);
    assert_eq!(run.exit, 0, "a resolved placeholder passes");
    let r = run.step(&target_step(P));
    assert_eq!(r["verdict"], "pass");
    assert_eq!(r["status"], "Superseded");
    assert_eq!(r["superseded_by"], serde_json::json!([T[0]]));
    assert_eq!(run.verdict("join_completeness"), "pass");

    let fx = fixture_with("superseded-by-lost", vec![placeholder()]);
    let mut bad = ok.clone();
    bad.disposition = Disposition::Superseded {
        by: vec![T[4].to_string()],
        reason: "planted: names the Lost target".into(),
    };
    append(&fx, &bad);
    let run = verify(&fx, "superseded_by_lost", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    let r = run.step(&target_step(P));
    assert_eq!(r["verdict"], "fail");
    assert_eq!(r["resolved"], false);
    for id in T {
        assert_eq!(run.verdict(&target_step(id)), "pass");
    }

    let fx = fixture_with("superseded-other-src", vec![placeholder()]);
    let mut bad = ok.clone();
    bad.disposition = Disposition::Superseded {
        by: vec![T[2].to_string()],
        reason: "planted: names another source's capture".into(),
    };
    append(&fx, &bad);
    let run = verify(&fx, "superseded_other_src", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    assert_eq!(run.step(&target_step(P))["resolved"], false);

    let fx = fixture("unknown-disposition");
    let mut lines = manifest_lines(&fx.manifest);
    lines[0] = lines[0].replacen("\"Captured\"", "\"Mystery\"", 1);
    assert!(lines[0].contains("Mystery"));
    for p in [&fx.manifest, &fx.retained()] {
        writable(p);
        write_lines(p, &lines);
    }
    let run = verify(&fx, "unknown_disposition", &fx.inv_path, None);
    assert_eq!(run.exit, 2);
    assert_eq!(run.verdict(&target_step(T[0])), "fail");
}

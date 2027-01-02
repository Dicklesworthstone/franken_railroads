//! BD-0081. Replay the children's actual observations in a scratch ledger.
//! The envelopes, reviewer and injected loss are test inputs only.
mod common;

use common::{file, fixture, put, read, rules, run};
use frr_bench::t_kern_17::{HANDOFF_V1, Receipt, manifest};
use serde_json::{Value as Json, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use xtask::ledger;

const KEYS: &str = "registries/gate_keys/GATE-SUITE-3.toml";
const DIR: &str = "docs/delivery/gates/GATE-SUITE-3";
const EVENT: &str = "docs/delivery/events/2026-12-30-kill-suite-2-fired.md";
const DATE: &str = "2026-12-30";
const INPUT: &str = "docs/evidence/BD-0081.1/2026-12-30";
const HANDOFF: &str = "docs/delivery/receipts/BD-0081.2/2026-12-25-t-kern-17-handoff-manifest.json";
const DRY: &str =
    "docs/evidence/BD-0081.3/2026-12-29/m1_ballast_battery/20261229T083109Z-27075/dry/receipt.json";

fn digest(text: &str) -> String {
    format!("sha256:{}", ledger::sha256_hex(text.as_bytes()))
}

fn receipt(kind: &str) -> String {
    format!("docs/delivery/receipts/BD-0081.1/{DATE}-{kind}.json")
}

fn store_fixture(lost_ack: bool) -> PathBuf {
    let dir = fixture("ballast");
    put(&dir, KEYS, &read(KEYS));
    fs::create_dir_all(dir.join(DIR)).unwrap();
    let integrity = [
        "semantic",
        "object_staging",
        "persistence",
        "fence_check",
        "metadata_commit",
        "acknowledgement",
        "fault-model",
        "reopen",
    ];
    for (kind, names) in [
        ("integrity", integrity.as_slice()),
        ("performance", &["backlog"][..]),
    ] {
        let mut artifacts = Vec::new();
        for &name in names {
            let path = format!("{INPUT}/{name}.json");
            let mut data = read(&path);
            if lost_ack && name == "acknowledgement" {
                let mut ack: Json = serde_json::from_str(&data).unwrap();
                assert_ne!(ack["anchor_before"], ack["head"]);
                assert_eq!(ack["head"], ack["anchor_after"]);
                ack["head"] = ack["anchor_before"].clone();
                ack["anchor_after"] = ack["anchor_before"].clone();
                data = ack.to_string();
            }
            put(&dir, &path, &data);
            artifacts.push(json!({"path":path,"sha256":digest(&data)}));
        }
        let envelope = json!({
            "bead":"BD-0081.1", "kind":"digest", "date":DATE,
            "commit":"fc0935991b039152d471600e7174191eb62bc66d",
            "lane":"x86_64-linux", "runner":null, "run_dir_digest":null,
            "summary":null, "tests":[], "artifacts":artifacts
        });
        file(&dir, &receipt(kind), &envelope.to_string());
    }
    dir
}

fn issue(dir: &Path, key: &str, verdict: &str) -> String {
    let path = format!("{DIR}/{DATE}-{key}.md");
    let cv7 = receipt(if key == "backlog" {
        "performance"
    } else {
        "integrity"
    });
    let report = format!("{key}.json");
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(dir)
        .args([
            "gate-record",
            "GATE-SUITE-3",
            "--key",
            key,
            "--receipts",
            &cv7,
        ])
        .args([
            "--reviewer",
            "fixture-reviewer",
            "--write",
            &path,
            "--report",
            &report,
        ])
        .output()
        .unwrap();
    let result =
        fs::read_to_string(dir.join(report)).unwrap_or_else(|e| panic!("{key}: {e} {output:?}"));
    assert!(output.status.success(), "{output:?} {result}");
    let decision: Json = serde_json::from_str(&result).unwrap();
    eprintln!(
        "{key} from {cv7} -> {} {}",
        decision["verdict"], decision["reason"]
    );
    assert_eq!(decision["verdict"], verdict, "{decision}");
    let text = fs::read_to_string(dir.join(&path)).unwrap();
    assert_eq!(decision["record"], text);
    ledger::append_index(dir, &dir.join(path), None, "2026-12-30T01:00:00Z").unwrap();
    text
}

#[test]
fn suite3_keys_declared() {
    let dir = store_fixture(false);
    let keys = [
        "suite-parity",
        "crash-cuts",
        "isolation",
        "reopen",
        "backlog",
    ];
    for key in keys {
        issue(&dir, key, "pass");
    }
    let mut got = BTreeSet::new();
    for entry in fs::read_dir(dir.join(DIR)).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let gate = ledger::front_matter(&text).unwrap();
        let key = gate["check"].as_str().unwrap();
        assert_eq!(gate["date"].as_str(), Some(DATE));
        assert_eq!(gate["gate"].as_str(), Some("GATE-SUITE-3"));
        assert_eq!(gate["filer"].as_str(), Some("BD-0081.1"));
        assert_eq!(path, dir.join(format!("{DIR}/{DATE}-{key}.md")));
        assert!(got.insert(key.to_owned()), "repeated {key}");
        let kind = if key == "backlog" {
            "Performance"
        } else {
            "Integrity"
        };
        assert_eq!(gate["kind"].as_str(), Some(kind));
        let link = receipt(&kind.to_ascii_lowercase());
        assert_eq!(gate["evidence_links"].as_array().unwrap().len(), 1);
        assert_eq!(gate["evidence"]["path"].as_str(), Some(link.as_str()));
        if key == "backlog" {
            assert!(text.contains("Host-contended = true"));
            assert!(text.contains("No numeric threshold is registered"));
        }
    }
    assert_eq!(got, BTreeSet::from(keys.map(String::from)));
    assert!(!dir.join(EVENT).exists());
    assert!(rules(&run(&dir)).is_empty());
}

#[test]
fn kill_suite_2_consequence_named() {
    let dir = store_fixture(true);
    let text = issue(&dir, "crash-cuts", "fail");
    let event = fs::read_to_string(dir.join(EVENT)).unwrap();
    let record = ledger::front_matter(&text).unwrap();
    let fired = ledger::front_matter(&event).unwrap();
    assert_eq!(record["verdict"].as_str(), Some("Fail"));
    assert_eq!(record["execution"]["reason"].as_str(), Some("KILL-SUITE-2"));
    assert_eq!(fired["gate"].as_str(), Some("KILL-SUITE-2"));
    assert_eq!(fired["event"].as_str(), Some("KillFired"));
    assert_eq!(fired["fallback"].as_str(), Some("frr-store memory driver"));
    for field in ["date", "check", "scope", "evidence_links", "reviewer"] {
        assert_eq!(record[field], fired[field], "{field}");
    }
    for consequence in [
        "Retain the memory driver as the owned baseline.",
        "Native storage is unqualified for this scope.",
    ] {
        assert!(
            text.contains(consequence)
                && fired["consequence"].as_str().unwrap().contains(consequence)
        );
    }
    ledger::append_index(&dir, &dir.join(EVENT), None, "2026-12-30T01:01:00Z").unwrap();
    assert!(rules(&run(&dir)).is_empty());
}

// BD-0165 owns the later daemon freeze. This binds the actual producer,
// dry-run consumer and manifest validator without issuing a freeze on its behalf.
#[test]
fn handoff_manifest_cited() {
    let body = read(HANDOFF);
    let rows = read("docs/delivery/_index.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Json>(line).unwrap())
        .filter(|row| row["path"] == HANDOFF)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    let envelope_digest = digest(&body);
    assert_eq!(rows[0]["sha256"], envelope_digest);
    let cv7: Json = serde_json::from_str(&body).unwrap();
    let summary = &cv7["summary"];
    assert_eq!(summary["consumer"], "BD-0165");
    assert_eq!(summary["workload"], "t-kern-17");
    let file = &cv7["artifacts"][0];
    let bytes = read(file["path"].as_str().unwrap());
    let cited = summary["manifest_sha256"].as_str().unwrap();
    assert_eq!(file["sha256"], cited);
    assert_eq!(digest(&bytes), cited);
    assert_eq!(cited, HANDOFF_V1);
    assert_eq!(bytes.as_bytes(), manifest().bytes().unwrap());
    let dry: Receipt = serde_json::from_str(&read(DRY)).unwrap();
    dry.validate().unwrap();
    assert_eq!(dry.manifest_sha256, cited);
    assert_eq!(
        summary["manifest"],
        serde_json::to_value(&dry.manifest).unwrap()
    );
    let mut changed = dry;
    changed.manifest_sha256 = envelope_digest;
    assert!(changed.validate().is_err());
    changed.manifest.strata[2].seed += 1;
    changed.manifest_sha256 = changed.manifest.digest().unwrap();
    assert!(changed.validate().is_err());
    eprintln!(
        "BD-0081.2 -> dry run {cited}. Rejected envelope substitution and rehashed seed drift."
    );
}

// BD-0081. Use the real four-step run, then change one underlying
// observation at a time while leaving its passing summary intact.
const BATTERY: &str =
    "../docs/evidence/BD-0081.3/2026-12-29/m1_ballast_battery/20261229T083109Z-27075";

fn copy_run(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let file = entry.unwrap();
        let dest = to.join(file.file_name());
        if file.file_type().unwrap().is_dir() {
            copy_run(&file.path(), &dest);
        } else {
            fs::copy(file.path(), dest).unwrap();
        }
    }
}

fn battery(root: &Path, info: &str, code: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("ballast-battery")
        .arg(root)
        .output()
        .unwrap();
    let msg = String::from_utf8_lossy(&out.stdout);
    eprintln!("{info}: {msg} {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(code));
    let v: Json = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["valid"], code == 0);
    if code == 3 {
        assert_eq!(v["rule"], "bench/ballast-battery");
    }
    v
}

#[test]
fn battery_and_suite_separate() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let report = battery(&source, "retained battery", 0);
    let counts = &report["battery"];
    assert_eq!(counts["handoff_sha256"], frr_bench::t_kern_17::HANDOFF_V1);
    assert_eq!(counts["schedule_seeds"], 66);
    assert_eq!(counts["schedules"], 198);
    assert_eq!(counts["restart_trials"], 14);
    assert_eq!(counts["mutation_kills"].as_array().unwrap().len(), 5);
    assert_ne!(counts["schedule_trace"], counts["restart_trace"]);
    let temp =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ballast-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    for (i, (file, pointer)) in [
        ("schedule.json", "/items/0/seeds"),
        ("schedule.json", "/items/0/bounds"),
        ("schedule.json", "/items/0/trace_classes"),
        ("schedule.json", "/items/0/restart/reopen"),
        ("schedule.json", "/items/0/store/after/disposition_seq"),
        ("restart.json", "/items/0/crash_cuts"),
        ("restart.json", "/items/0/mutations"),
        ("schedule.json", "/items/0/queue/depth"),
        (
            "schedule.json",
            "/items/0/worker/permits_released_at_retirement",
        ),
        ("schedule.json", "/items/0/store/after/heads"),
        (
            "schedule.json",
            "/additional/slice_cases/0/transcript_blake3",
        ),
        ("restart.json", "/items/10/restart/admissions_aborted"),
        ("restart.json", "/items/10/store/after/remaining"),
        ("restart.json", "/items/12/store/reopened"),
        ("restart.json", "/anchor_before"),
        ("mutations.json", "/report/mutants/0/activation"),
    ]
    .into_iter()
    .enumerate()
    {
        let root = temp.join(i.to_string());
        copy_run(&source, &root);
        let path = root.join(file);
        let mut data: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        *data.pointer_mut(pointer).unwrap() = Json::Null;
        fs::write(path, serde_json::to_vec(&data).unwrap()).unwrap();
        battery(&root, pointer, 3);
    }
}

#[test]
fn a_rewritten_kill_list_cannot_substitute_an_unregistered_failure() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("retarget-{}", std::process::id()));
    copy_run(&source, &root);
    // Keep the activation and the two reports internally consistent with
    // the edited transcript. Only the independent registration disagrees.
    for name in [
        "registered.json",
        "mutations.json",
        "activation/mut-rt3-early-ack.stdout",
    ] {
        let path = root.join(name);
        let text = fs::read_to_string(&path).unwrap();
        let changed = text.replace("acknowledgement_follows_publication", "other_assertion");
        assert_ne!(text, changed, "{name}");
        fs::write(path, changed).unwrap();
    }
    let report = battery(&root, "substituted killer", 3);
    assert!(
        report["detail"]
            .as_str()
            .unwrap()
            .contains("substituted mutation target")
    );
}

#[test]
fn protocol_settlement_matches_the_request_and_delivery_order() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ballast-protocol-{}", std::process::id()));
    copy_run(&source, &root);
    let path = root.join("schedule.json");
    let recorded: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    battery(&root, "both protocol orders in the retained run", 0);

    // Leave every verdict, seed, schedule and aggregate digest intact. A
    // syntactically valid count must still describe this exact settlement.
    let before = "/store/before/idempotency_rows";
    let after = "/store/after/idempotency_rows";
    let staged = "/store/before/object_reservations";
    for (id, class, field, value) in [
        ("duplicate", "interrupt_first", before, 0),
        ("duplicate", "interrupt_first", after, 1),
        ("reply_loss", "interrupt_first", after, 0),
        ("cancel", "interrupt_first", after, 2),
        ("disconnect", "interrupt_first", after, 2),
        ("supervisor_restart", "interrupt_first", after, 2),
        ("cancel", "publish_first", after, 1),
        ("disconnect", "publish_first", staged, 1),
        ("reply_loss", "publish_first", "/queue/admitted", 2),
    ] {
        let mut changed = recorded.clone();
        let item = changed["items"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["scenario"] == id && row["trace_class"] == class)
            .unwrap();
        let slot = item.pointer_mut(field).unwrap();
        assert_ne!(*slot, value);
        *slot = json!(value);
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        let tag = format!("{id}/{class}: {field} = {value}");
        let error = battery(&root, &tag, 3);
        assert!(
            error["detail"].as_str().unwrap().contains("protocol"),
            "{tag}"
        );
    }
    let other = recorded["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["scenario"] == "duplicate" && row["seed"] != recorded["items"][0]["seed"])
        .unwrap();
    for problem in ["unmoved head", "extra head", "substituted request"] {
        let mut changed = recorded.clone();
        let row = &mut changed["items"][0];
        assert_eq!(row["scenario"], "duplicate");
        match problem {
            "unmoved head" => {
                row["store"]["after"]["heads"] = row["store"]["before"]["heads"].clone()
            }
            "extra head" => row["store"]["before"]["heads"]
                .as_array_mut()
                .unwrap()
                .push(other["checkpoint"].clone()),
            _ => {
                assert_ne!(row["key"], other["key"]);
                for key in ["key", "checkpoint", "store"] {
                    row[key] = other[key].clone();
                }
            }
        }
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        let error = battery(&root, problem, 3);
        assert!(
            error["detail"].as_str().unwrap().contains("protocol"),
            "{problem}"
        );
    }
}

#[test]
fn rehashed_lost_commit_does_not_satisfy_the_battery() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fault-{}", std::process::id()));
    copy_run(&source, &root);
    let path = root.join("restart.json");
    let mut report: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let row = report["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|t| t["scenario"] == "acknowledgement")
        .unwrap();
    let before = row["native"]["anchor_before"].clone();
    assert_ne!(row["native"]["head"], before);
    for key in ["head", "anchor_after", "expected"] {
        row["native"][key] = before.clone();
    }
    row["store"]["after"]["heads"] = serde_json::json!([before]);
    let pin = |v: Json| {
        Json::String(frr_core::Digest::hash(&serde_json::to_vec(&v).unwrap()).to_string())
    };
    row["schedule_trace_digest"] = pin(serde_json::json!([
        "acknowledgement",
        row["seed"],
        before,
        before,
        true
    ]));
    let heads: Vec<_> = report["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["store"]["after"]["heads"].clone())
        .collect();
    let traces: Vec<_> = report["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["schedule_trace_digest"].clone())
        .collect();
    report["trace_digest"] = pin(Json::Array(traces));
    report["anchor_after"] = pin(Json::Array(heads));
    report["additional"]["anchor_after"] = report["anchor_after"].clone();
    fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
    let v = battery(&root, "coherent loss despite a delivery acknowledgement", 3);
    assert!(v["detail"].as_str().unwrap().contains("committed prefix"));
}

#[test]
fn a_declared_kill_needs_the_actual_activation_and_failure() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(BATTERY);
    for stream in ["stderr", "stdout"] {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("ballast-{stream}-{}", std::process::id()));
        copy_run(&source, &root);
        let path = root.join(format!("activation/mut-rt3-early-ack.{stream}"));
        let data = fs::read_to_string(&path).unwrap();
        let changed = data
            .replace("MUTANT_ACTIVATED:", "unrelated:")
            .replace(" ... FAILED", " ... ok");
        assert_ne!(data, changed);
        fs::write(path, changed).unwrap();
        battery(&root, stream, 3);
    }
}

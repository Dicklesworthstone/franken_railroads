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
// dry-run consumer and citation API without issuing a freeze on its behalf.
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
    dry.manifest.verify_handoff(cited).unwrap();
    assert!(dry.manifest.verify_handoff(&envelope_digest).is_err());
    let mut changed = dry.manifest;
    changed.strata[2].seed += 1;
    assert!(changed.verify_handoff(cited).is_err());
    assert!(changed.verify_handoff(&changed.digest().unwrap()).is_err());
    eprintln!(
        "BD-0081.2 -> dry run {cited}. Rejected envelope substitution and rehashed seed drift."
    );
}

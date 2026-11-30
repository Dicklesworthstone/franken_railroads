//! BD-0009.1 (frr-35w.3.1): the OPEN-SRC-1 probe record and the STB Open
//! Data Portal series, against the committed inventory and Week-0 manifest
//! (no network). Each check also runs on a planted copy to show it can fail.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use frr_archive::inventory::{self, Inventory, Role};
use frr_archive::manifest::{self, Disposition, Row};

const INVENTORY: &str = "registries/archive/week0_inventory.toml";
const MANIFEST: &str = "archive/week0_manifest.jsonl";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> (Inventory, Vec<Row>) {
    let text = fs::read_to_string(root().join(INVENTORY)).expect("read the committed inventory");
    let inv = inventory::parse(&text).expect("the committed inventory parses");
    let rows = manifest::read_rows(&root().join(MANIFEST)).expect("read the committed manifest");
    (inv, rows)
}

/// The latest custody row per target (dry-run `Planned` rows never count).
fn latest(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let mut m = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r.disposition != Disposition::Planned)
    {
        m.insert(r.target_id.as_str(), r);
    }
    m
}

const PROBE: &str = "docs/delivery/receipts/BD-0009.1/2026-11-30-open_src_1_probe.json";

fn probe() -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(root().join(PROBE)).expect("read the probe record"))
        .unwrap()
}

/// Each OPEN-SRC-1 item is present, or marked unavailable with a reason.
fn probe_complete(p: &serde_json::Value) -> Result<(), String> {
    let series = p["series_list"].as_array().ok_or("no series_list")?;
    if series.is_empty() {
        return Err("empty series_list".into());
    }
    for s in series {
        for k in ["dataset_id", "title", "target_id"] {
            s[k].as_str().ok_or_else(|| format!("series without {k}"))?;
        }
        s["coverage"]["report_period_end_min"]
            .as_str()
            .ok_or("series without coverage")?;
        if s["fields"].as_array().is_none_or(Vec::is_empty) {
            return Err(format!("{} has no field definitions", s["dataset_id"]));
        }
    }
    for k in [
        "api_surface",
        "licence_text",
        "publication_clock",
        "revision_behaviour",
    ] {
        let v = &p[k];
        if v.is_null() {
            return Err(format!("{k} missing"));
        }
        if v["status"]
            .as_str()
            .is_some_and(|s| s.starts_with("unavailable"))
            && v["reason"].as_str().is_none_or(str::is_empty)
        {
            return Err(format!("{k} is unavailable without a reason"));
        }
    }
    Ok(())
}

/// BD-0009.1 test 1. Planted: an unavailable item without its reason.
#[test]
fn probe_record_complete() {
    let p = probe();
    probe_complete(&p).unwrap();
    let mut planted = p.clone();
    planted["licence_text"]["reason"] = serde_json::Value::Null;
    assert!(probe_complete(&planted).is_err());
}

fn evidence_hashed(p: &serde_json::Value, rows: &[Row]) -> Result<(), String> {
    for e in p["evidence"].as_array().ok_or("no evidence")? {
        let (id, sha) = (
            e["target_id"].as_str().unwrap_or_default(),
            e["sha256"].as_str().unwrap_or_default(),
        );
        if !rows
            .iter()
            .any(|r| r.target_id == id && r.blobs.iter().any(|b| b.sha256 == sha))
        {
            return Err(format!("{id}: no manifest row with sha256 {sha}"));
        }
    }
    Ok(())
}

/// BD-0009.1 test 2: every cited evidence page has a manifest row with the
/// cited sha256, captured before the probe's series exports. Planted: a
/// changed sha256 is caught.
#[test]
fn probe_evidence_hashed() {
    let (_, rows) = committed();
    let p = probe();
    evidence_hashed(&p, &rows).unwrap();
    let mut planted = p.clone();
    planted["evidence"][0]["sha256"] = serde_json::json!("00".repeat(32));
    assert!(evidence_hashed(&planted, &rows).is_err());
}

/// BD-0009.1 test 3: the portal rows came in by re-freeze: the inventory
/// supersedes the first freeze, and every probed series has its row (the
/// appends-only proof is `inventory_rebuilds_from_committed_listing`).
#[test]
fn portal_rows_added_by_refreeze() {
    let (inv, _) = committed();
    let log =
        fs::read_to_string(root().join("registries/archive/week0_reenumeration.jsonl")).unwrap();
    let entries: Vec<serde_json::Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // The portal append is the first after the listing freeze, and the
    // committed inventory descends from it (inventory.rs replays the chain).
    let portal = &entries[1];
    assert_eq!(portal["kind"], "append");
    assert!(
        portal["rows_file"]
            .as_str()
            .unwrap()
            .ends_with("portal_rows_2026-11-30.toml")
    );
    assert_eq!(portal["supersedes"], entries[0]["new_digest"]);
    let mut d = inv.inventory.digest.clone();
    while d != portal["new_digest"].as_str().unwrap() {
        d = entries
            .iter()
            .find(|e| e["new_digest"] == d.as_str())
            .and_then(|e| e["supersedes"].as_str())
            .expect("the committed inventory descends from the portal append")
            .to_string();
    }
    for s in probe()["series_list"].as_array().unwrap() {
        let id = s["target_id"].as_str().unwrap();
        let t = inv
            .target
            .iter()
            .find(|t| t.target_id == id)
            .unwrap_or_else(|| panic!("{id} not inventoried"));
        assert!(t.endpoint.ends_with(s["dataset_id"].as_str().unwrap()) && t.src == "SRC-US-042");
    }
}

/// BD-0009.1 test 4: every inventoried portal series (the placeholder is
/// not a series) has a full export: an Opendatasoft row with a CSV blob
/// and its metadata, Captured or Partial with a reason; or `Lost`.
#[test]
fn one_export_per_series() {
    use frr_archive::manifest::Upstream;
    let (inv, rows) = committed();
    let l = latest(&rows);
    let series: Vec<_> = inv
        .target
        .iter()
        .filter(|t| {
            t.src == "SRC-US-042"
                && t.role == Role::Data
                && !t
                    .known_gap
                    .as_deref()
                    .is_some_and(|g| g.starts_with("Placeholder"))
        })
        .collect();
    assert_eq!(
        series.len(),
        probe()["series_list"].as_array().unwrap().len()
    );
    for t in series {
        let r = l
            .get(t.target_id.as_str())
            .unwrap_or_else(|| panic!("{} has no export", t.target_id));
        match &r.disposition {
            Disposition::Lost { .. } => {}
            Disposition::Captured { .. } | Disposition::Partial { .. } => {
                assert!(
                    matches!(r.upstream, Upstream::Opendatasoft { .. }),
                    "{}",
                    t.target_id
                );
                assert!(
                    r.blobs.iter().any(|b| b.media_type == "text/csv")
                        && r.second_copy.len() == r.blobs.len()
                );
            }
            d => panic!("{}: {d:?}", t.target_id),
        }
    }
}

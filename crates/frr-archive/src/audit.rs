//! `frr-archive archive plan` and `archive audit` (BD-0010): the frozen
//! inventory joined to every manifest disposition, each capture's primary
//! blobs re-hashed, and each blob restored from the second copy by the hash
//! the independently retained manifest names. The audit writes one JSON
//! report per declared check; `e2e/week0_archive_verify.sh` judges them with
//! the Week-0 runner's predicates (CV-8), so this module never decides a
//! verdict itself.
//!
//! Manifest rows are read as JSON values, not typed rows, so a damaged row
//! (for example a `Lost` row missing a field) is still joined and reported
//! instead of hiding every other target. The typed, canonical read is the
//! chain check.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::inventory::{self, Inventory};
use crate::{manifest, store};

/// The paths one audit reads. Nothing under them is written.
pub struct Inputs<'a> {
    pub inventory: &'a Path,
    pub manifest: &'a Path,
    pub retained: &'a Path,
    pub store: &'a Path,
    pub second: &'a Path,
}

/// One declared runner step: `<step>\t<object>\t<predicate>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub step: String,
    pub object: String,
    pub predicate: String,
    /// Fields of the judged report the runner copies into the step's record.
    pub record: Vec<String>,
}

/// What each `target/<id>` record carries from its report (BD-0010 record
/// shape: `src`, `status` and `hashes`, plus the class the summary's
/// inventory denominator is grouped by).
pub const TARGET_RECORD: [&str; 9] = [
    "src",
    "class",
    "role",
    "status",
    "hashes",
    "partial_reason",
    "lost",
    "superseded_by",
    "resolved",
];

/// The four setup checks, in order.
pub const SETUP: [&str; 4] = [
    "inventory_digest",
    "manifest_chain",
    "retained_manifest_match",
    "join_completeness",
];

fn lines(path: &Path) -> io::Result<Vec<String>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect())
}

/// A row's disposition name: `Planned`, `Captured`, `CapturedUnpinned`,
/// `Partial`, `Lost`, `Superseded`, or `Unknown` for anything else.
pub fn status(row: &Value) -> &'static str {
    let d = &row["disposition"];
    let name = d.as_str().or_else(|| {
        d.as_object()
            .and_then(|o| o.keys().next().map(String::as_str))
    });
    match name {
        Some("Planned") => "Planned",
        Some("Captured") => "Captured",
        Some("CapturedUnpinned") => "CapturedUnpinned",
        Some("Partial") => "Partial",
        Some("Lost") => "Lost",
        Some("Superseded") => "Superseded",
        _ => "Unknown",
    }
}

fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn parse_rows(raw: &[String]) -> Vec<Value> {
    raw.iter()
        .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
        .collect()
}

/// Latest non-`Planned` status per target, from the manifest as it stands.
fn latest_status(rows: &[Value]) -> BTreeMap<String, &'static str> {
    let mut m = BTreeMap::new();
    for r in rows {
        let s = status(r);
        if s == "Planned" {
            continue;
        }
        if let Some(id) = r["target_id"].as_str() {
            m.insert(id.to_string(), s);
        }
    }
    m
}

/// The run's plan: the four setup checks, then one `target/<id>` step per
/// inventory row, its predicate bound to the disposition the manifest holds
/// now (a target with none gets a predicate that its report cannot meet).
pub fn plan(inv: &Inventory, manifest_lines: &[String]) -> Result<Vec<Step>, String> {
    let rows = parse_rows(manifest_lines);
    let latest = latest_status(&rows);
    let step = |step: &str, object: &str, predicate: String| Step {
        step: step.to_string(),
        object: object.to_string(),
        predicate,
        record: Vec::new(),
    };
    let recorded = &inv.inventory.digest;
    let mut out = vec![
        step(
            "inventory_digest",
            "audit/inventory.json",
            format!("recorded == \"{recorded}\" && recomputed == \"{recorded}\""),
        ),
        step(
            "manifest_chain",
            "audit/chain.json",
            format!("chain_ok == true && rows == {}", manifest_lines.len()),
        ),
        step(
            "retained_manifest_match",
            "audit/retained.json",
            "independent_device == true && retained_with_second_copy == true && mismatched == 0 && rows_retained == rows_primary"
                .to_string(),
        ),
        step(
            "join_completeness",
            "audit/join.json",
            "len(missing) == 0 && len(orphans) == 0".to_string(),
        ),
    ];
    let mut ids: Vec<&str> = inv.target.iter().map(|t| t.target_id.as_str()).collect();
    ids.sort_unstable();
    for id in ids {
        if !safe_id(id) {
            return Err(format!("target_id {id:?} cannot name a report file"));
        }
        let predicate = match latest.get(id).copied() {
            Some(s @ ("Captured" | "CapturedUnpinned" | "Partial")) => format!(
                "status == \"{s}\" && blobs >= 1 && primary_ok == blobs && restored_ok == blobs"
            ),
            Some("Lost") => "status == \"Lost\" && lost.expected_title != null && lost.reason != null && lost.last_attempt != null && lost.expected_support != null".to_string(),
            Some("Superseded") => "status == \"Superseded\" && resolved == true".to_string(),
            // A disposition this audit cannot name never passes.
            Some(_) => "status != \"Unknown\" && rows >= 1".to_string(),
            None => "rows >= 1 && status != \"None\"".to_string(),
        };
        let mut s = step(
            &format!("target/{id}"),
            &format!("audit/targets/{id}.json"),
            predicate,
        );
        s.record = TARGET_RECORD.iter().map(ToString::to_string).collect();
        out.push(s);
    }
    Ok(out)
}

/// The planted target of `E2E_PLANT=missing_target`.
pub const PLANT_MISSING_TARGET: &str = "zz-plant-missing-target";

/// The planted negative inventory (BD-0010): `inv` plus one row that no
/// disposition can name, re-frozen under a new digest that supersedes the
/// old. This is a verifier fixture, not an inventory claim, so it is never
/// held to App. J (`inventory append` is) and its endpoint never resolves.
pub fn plant_missing_target(inv: &Inventory, frozen_at: &str) -> Result<Inventory, String> {
    let first = inv
        .target
        .first()
        .ok_or("an empty inventory has no class to plant under")?;
    if inv
        .target
        .iter()
        .any(|t| t.target_id == PLANT_MISSING_TARGET)
    {
        return Err(format!(
            "{PLANT_MISSING_TARGET} is already in the inventory"
        ));
    }
    let mut planted = first.clone();
    planted.target_id = PLANT_MISSING_TARGET.to_string();
    planted.expected_title = "Planted target with no disposition (BD-0010 negative run)".into();
    planted.endpoint = "https://plant.invalid/missing_target".into();
    planted.method = inventory::AccessMode::HttpFile;
    planted.expected_support = "none: planted so that join_completeness must fail".into();
    planted.listing_evidence =
        "planted by e2e/week0_archive_verify.sh (E2E_PLANT=missing_target)".into();
    planted.known_gap = None;
    planted.revision_of = None;
    planted.publisher_note = None;
    let mut targets = inv.target.clone();
    targets.push(planted);
    Ok(inventory::freeze(
        targets,
        frozen_at,
        Some(inv.inventory.digest.clone()),
    ))
}

/// The plan as tab-separated lines, one step each; a fourth column lists
/// the step's record fields.
pub fn plan_tsv(steps: &[Step]) -> String {
    steps
        .iter()
        .map(|s| {
            let mut line = format!("{}\t{}\t{}", s.step, s.object, s.predicate);
            if !s.record.is_empty() {
                line.push('\t');
                line.push_str(&s.record.join(","));
            }
            line.push('\n');
            line
        })
        .collect()
}

/// The retained manifest is held with the second copy: on the second
/// copy's device and not on the primary manifest's.
fn retained_with_second_copy(retained: &Path, second: &Path, primary: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let dev = |p: &Path| fs::metadata(p).map(|m| m.dev()).ok();
        match (dev(retained), dev(second), dev(primary)) {
            (Some(r), Some(s), Some(p)) => r == s && r != p,
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (retained, second, primary);
        false
    }
}

/// Streamed sha256 of a file, `None` when it cannot be read.
fn hash(path: &Path, cache: &mut HashMap<PathBuf, Option<String>>) -> Option<String> {
    cache
        .entry(path.to_path_buf())
        .or_insert_with(|| store::sha256_file(path).ok().map(|(h, _)| h))
        .clone()
}

fn present(v: &Value) -> Value {
    match v {
        Value::String(s) if !s.trim().is_empty() => v.clone(),
        Value::Number(n) if n.as_i64().is_some_and(|x| x > 0) => v.clone(),
        _ => Value::Null,
    }
}

fn write_json(path: &Path, v: &Value) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, format!("{v:#}\n"))
}

/// A `Superseded` row is honoured only for a provisional placeholder whose
/// every resolving target is in the inventory, of the same source, not a
/// placeholder itself, and whose latest disposition holds captured bytes
/// (see `crate::supersede`).
fn resolved_by(
    inv: &Inventory,
    rows: &[Value],
    by_target: &BTreeMap<&str, Vec<usize>>,
    t: &inventory::Target,
    by: &[String],
) -> bool {
    t.provisional
        && !by.is_empty()
        && by.iter().all(|b| {
            let Some(bt) = inv.target.iter().find(|x| x.target_id == *b) else {
                return false;
            };
            let last = by_target
                .get(b.as_str())
                .and_then(|lines| lines.iter().rev().find(|&&i| status(&rows[i]) != "Planned"))
                .map(|&i| &rows[i]);
            bt.src == t.src
                && !bt.provisional
                && last.is_some_and(|r| {
                    matches!(status(r), "Captured" | "CapturedUnpinned" | "Partial")
                        && r["blobs"].as_array().is_some_and(|a| !a.is_empty())
                })
        })
}

/// Write `inventory.json`, `chain.json`, `retained.json`, `join.json` and
/// `targets/<id>.json` under `out`. Read-only over both archives.
pub fn audit(input: &Inputs<'_>, out: &Path) -> Result<(), String> {
    let io = |what: &str, e: io::Error| format!("{what}: {e}");
    let inv_text = fs::read_to_string(input.inventory)
        .map_err(|e| io(&input.inventory.display().to_string(), e))?;
    let inv = inventory::parse(&inv_text).map_err(|e| e.to_string())?;
    write_json(
        &out.join("inventory.json"),
        &json!({
            "recorded": inv.inventory.digest,
            "recomputed": inventory::digest(&inv.target),
            "rows": inv.target.len(),
        }),
    )
    .map_err(|e| io("inventory.json", e))?;

    let primary_lines =
        lines(input.manifest).map_err(|e| io(&input.manifest.display().to_string(), e))?;
    let chain = match manifest::read_rows(input.manifest) {
        Ok(rows) => match manifest::verify_chain(&rows) {
            Ok(_) => {
                json!({"rows": primary_lines.len(), "chain_ok": true, "head": manifest::head(&rows), "failure": null})
            }
            Err(e) => {
                json!({"rows": primary_lines.len(), "chain_ok": false, "head": null, "failure": e.to_string()})
            }
        },
        Err(e) => {
            json!({"rows": primary_lines.len(), "chain_ok": false, "head": null, "failure": e.to_string()})
        }
    };
    write_json(&out.join("chain.json"), &chain).map_err(|e| io("chain.json", e))?;

    let retained_lines = lines(input.retained).unwrap_or_default();
    let n = primary_lines.len().max(retained_lines.len());
    let differs: Vec<usize> = (0..n)
        .filter(|&i| primary_lines.get(i) != retained_lines.get(i))
        .collect();
    let independent = store::verify_distinct_roots(input.store, input.second).unwrap_or(false);
    let held = retained_with_second_copy(input.retained, input.second, input.manifest);
    write_json(
        &out.join("retained.json"),
        &json!({
            "retained": input.retained.display().to_string(),
            "independent_device": independent,
            "retained_with_second_copy": held,
            "rows_primary": primary_lines.len(),
            "rows_retained": retained_lines.len(),
            "mismatched": differs.len(),
            "first_mismatch_line": differs.first().map(|i| i + 1),
        }),
    )
    .map_err(|e| io("retained.json", e))?;

    let rows = parse_rows(&primary_lines);
    let retained = parse_rows(&retained_lines);
    let ids: BTreeSet<&str> = inv.target.iter().map(|t| t.target_id.as_str()).collect();
    let latest = latest_status(&rows);
    let missing: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| !latest.contains_key(*id))
        .collect();
    let orphans: BTreeSet<&str> = rows
        .iter()
        .filter_map(|r| r["target_id"].as_str())
        .filter(|id| !ids.contains(id))
        .collect();
    let unreadable = rows.iter().filter(|r| r.is_null()).count();
    let mut breakdown: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    for t in &inv.target {
        let class = serde_json::to_value(t.class)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        let s = latest.get(&t.target_id).copied().unwrap_or("None");
        *breakdown.entry(class).or_default().entry(s).or_default() += 1;
    }
    write_json(
        &out.join("join.json"),
        &json!({
            "inventory_rows": inv.target.len(),
            "manifest_rows": rows.len(),
            "unreadable_rows": unreadable,
            "missing": missing,
            "orphans": orphans,
            "breakdown": breakdown,
        }),
    )
    .map_err(|e| io("join.json", e))?;

    // Row lines per target, primary order.
    let mut by_target: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        if let Some(id) = r["target_id"].as_str() {
            by_target.entry(id).or_default().push(i);
        }
    }
    let mut cache = HashMap::new();
    let dir = out.join("targets");
    fs::create_dir_all(&dir).map_err(|e| io("targets", e))?;
    for t in &inv.target {
        if !safe_id(&t.target_id) {
            return Err(format!(
                "target_id {:?} cannot name a report file",
                t.target_id
            ));
        }
        let lines_of = by_target
            .get(t.target_id.as_str())
            .cloned()
            .unwrap_or_default();
        let dispositions: Vec<usize> = lines_of
            .into_iter()
            .filter(|&i| status(&rows[i]) != "Planned")
            .collect();
        let last = dispositions.last().map(|&i| &rows[i]);
        let s = last.map_or("None", status);
        let mut hashes = Vec::new();
        let (mut primary_ok, mut restored_ok) = (0usize, 0usize);
        for &i in &dispositions {
            let kept = retained.get(i).unwrap_or(&Value::Null);
            let blobs = rows[i]["blobs"].as_array().cloned().unwrap_or_default();
            for (j, b) in blobs.iter().enumerate() {
                let expected = b["sha256"].as_str().unwrap_or_default().to_string();
                let actual_primary = (!expected.is_empty())
                    .then(|| hash(&store::blob_path(input.store, &expected), &mut cache))
                    .flatten();
                let expected_retained = kept["blobs"][j]["sha256"].as_str().map(str::to_string);
                let actual_restored = expected_retained
                    .as_deref()
                    .filter(|h| !h.is_empty())
                    .and_then(|h| hash(&store::blob_path(input.second, h), &mut cache));
                if actual_primary.as_deref() == Some(expected.as_str()) {
                    primary_ok += 1;
                }
                if expected_retained.as_deref() == Some(expected.as_str())
                    && actual_restored.as_deref() == Some(expected.as_str())
                {
                    restored_ok += 1;
                }
                hashes.push(json!({
                    "line": i + 1,
                    "expected": expected,
                    "actual_primary": actual_primary,
                    "expected_retained": expected_retained,
                    "actual_restored": actual_restored,
                }));
            }
        }
        let lost = match last {
            Some(r) if s == "Lost" => {
                let l = &r["disposition"]["Lost"];
                json!({
                    "expected_title": present(&l["expected_title"]),
                    "reason": present(&l["reason"]),
                    "last_attempt": present(&l["last_attempt"]),
                    "expected_support": present(&l["expected_support"]),
                })
            }
            _ => {
                json!({"expected_title": null, "reason": null, "last_attempt": null, "expected_support": null})
            }
        };
        let partial_reason = last
            .filter(|_| s == "Partial")
            .and_then(|r| r["disposition"]["Partial"]["reason"].as_str());
        let superseded_by: Option<Vec<String>> = last.filter(|_| s == "Superseded").map(|r| {
            r["disposition"]["Superseded"]["by"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|b| b.as_str().unwrap_or_default().to_string())
                        .collect()
                })
                .unwrap_or_default()
        });
        let resolved = superseded_by
            .as_ref()
            .map(|by| resolved_by(&inv, &rows, &by_target, t, by));
        write_json(
            &dir.join(format!("{}.json", t.target_id)),
            &json!({
                "target_id": t.target_id,
                "src": t.src,
                "class": t.class,
                "role": t.role,
                "status": s,
                "partial_reason": partial_reason,
                "rows": dispositions.len(),
                "blobs": hashes.len(),
                "primary_ok": primary_ok,
                "restored_ok": restored_ok,
                "hashes": if s == "Lost" { Value::Null } else { Value::Array(hashes) },
                "lost": lost,
                "superseded_by": superseded_by,
                "resolved": resolved,
            }),
        )
        .map_err(|e| io(&t.target_id, e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_names() {
        assert_eq!(status(&json!({"disposition": "Planned"})), "Planned");
        assert_eq!(
            status(&json!({"disposition": "CapturedUnpinned"})),
            "CapturedUnpinned"
        );
        assert_eq!(
            status(&json!({"disposition": {"Captured": {"pinned_cut": null}}})),
            "Captured"
        );
        assert_eq!(status(&json!({"disposition": {"Lost": {}}})), "Lost");
        assert_eq!(status(&json!({"disposition": 3})), "Unknown");
        assert_eq!(status(&Value::Null), "Unknown");
    }

    #[test]
    fn report_file_names_are_confined() {
        assert!(safe_id("us041-cp-cp-data-2019-10-30-xlsx-427bb878"));
        for bad in ["", "../x", "a/b", ".hidden", "a b"] {
            assert!(!safe_id(bad), "{bad:?}");
        }
    }
}

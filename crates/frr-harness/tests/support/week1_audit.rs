//! Subjects for two `tests/week1.rs` cases (BD-0047.4): a real Week-0 capture check, and the audit
//! that keeps Cab, the async runtime and the later runner out of the week-one checker.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use frr_harness::criteria::sha256_hex;
use frr_harness::week1::{AssertionRecorder, CheckExecution};
use serde::Deserialize;
use serde_json::Value as Json;

/// Crates that MUST NOT appear in `frr-harness`'s dependency closure in week 1
/// (Cab and async shell / runtime crates).
pub const FORBIDDEN_CLOSURE_CRATES: [&str; 6] = [
    "frr-verbs",
    "frr-cli",
    "frr-daemon",
    "frr-mcp",
    "frr-tui",
    "asupersync",
];

// --- Week-0 archive capture check (for week1_genuine_pass_accepted) ---

#[derive(Deserialize)]
struct CaptureInventoryFile {
    inventory: CaptureInventoryHeader,
    #[serde(default)]
    target: Vec<CaptureTargetRow>,
}

#[derive(Deserialize)]
struct CaptureInventoryHeader {
    schema: String,
    digest: String,
}

#[derive(Deserialize)]
struct CaptureTargetRow {
    target_id: String,
}

#[derive(Deserialize)]
struct CaptureManifestRow {
    target_id: String,
    rel_path: String,
    sha256: String,
    bytes: u64,
}

/// Real present-subject check over a Week-0 archive fixture capture directory:
/// parses `inventory.toml` and `manifest.jsonl`, verifies every listed target has
/// a manifest row, re-hashes every captured blob with SHA-256, and checks exact
/// byte length. Executes real assertions (never a vacuous stub).
pub fn check_week0_archive_capture(capture_dir: &Path) -> CheckExecution {
    let mut rec = AssertionRecorder::new();
    let run = |rec: &mut AssertionRecorder| -> Result<(), (&'static str, String)> {
        let read_str = |p: &Path, code: &'static str| {
            fs::read_to_string(p).map_err(|e| (code, format!("{}: {e}", p.display())))
        };
        let inv_text = read_str(
            &capture_dir.join("inventory.toml"),
            "ARCHIVE-INVENTORY-READ",
        )?;
        let inv: CaptureInventoryFile =
            toml::from_str(&inv_text).map_err(|e| ("ARCHIVE-INVENTORY-PARSE", e.to_string()))?;
        for (ok, code, msg) in [
            (
                !inv.inventory.schema.trim().is_empty(),
                "ARCHIVE-EMPTY-SCHEMA",
                "inventory.schema must be non-empty",
            ),
            (
                !inv.inventory.digest.trim().is_empty(),
                "ARCHIVE-EMPTY-DIGEST",
                "inventory.digest must be non-empty",
            ),
            (
                !inv.target.is_empty(),
                "ARCHIVE-EMPTY-TARGETS",
                "inventory must list at least one target",
            ),
        ] {
            rec.record_assert(ok, code, msg);
        }
        let manifest_text = read_str(&capture_dir.join("manifest.jsonl"), "ARCHIVE-MANIFEST-READ")?;
        let mut manifest_rows = BTreeMap::new();
        for (idx, line) in manifest_text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let row: CaptureManifestRow = serde_json::from_str(line)
                .map_err(|e| ("ARCHIVE-MANIFEST-PARSE", format!("line {}: {e}", idx + 1)))?;
            let bp = capture_dir.join(&row.rel_path);
            let blob = fs::read(&bp)
                .map_err(|e| ("ARCHIVE-BLOB-READ", format!("{}: {e}", bp.display())))?;
            let (tid, want, got) = (&row.target_id, row.bytes, blob.len());
            rec.record_assert(
                got as u64 == want,
                "ARCHIVE-BLOB-LEN",
                format!("target `{tid}` byte length mismatch: expected {want}, got {got}"),
            );
            let sha = sha256_hex(&blob);
            rec.record_assert(
                sha == row.sha256,
                "ARCHIVE-BLOB-SHA256",
                format!(
                    "target `{tid}` sha256 mismatch: expected {}, got {sha}",
                    row.sha256
                ),
            );
            manifest_rows.insert(row.target_id.clone(), row);
        }
        for t in &inv.target {
            let tid = &t.target_id;
            rec.record_assert(
                manifest_rows.contains_key(tid),
                "ARCHIVE-MISSING-MANIFEST-ROW",
                format!("inventory target `{tid}` absent from manifest.jsonl"),
            );
        }
        Ok(())
    };
    if let Err((code, msg)) = run(&mut rec) {
        rec.record_failure(code, msg);
    }
    rec.finish()
}

// --- Build-closure & module-isolation audit (for week1_no_cab_in_closure) ---

/// Result of auditing `frr-harness`'s Cargo metadata closure and `week1` module imports.
#[derive(Debug)]
pub struct ClosureAudit {
    pub closure_packages: BTreeSet<String>,
    pub forbidden_packages_found: Vec<String>,
    pub forbidden_module_refs_found: Vec<String>,
}

impl ClosureAudit {
    pub fn is_clean(&self) -> bool {
        self.forbidden_packages_found.is_empty() && self.forbidden_module_refs_found.is_empty()
    }
}

/// Inspect `cargo metadata --format-version 1 --offline` for `frr-harness`'s
/// transitive dependency closure and scan `week1` sources for any imports of
/// BD-0048 (`e2elog`) or BD-0049 (`runner`) modules.
pub fn audit_week1_closure(repo_root: &Path) -> Result<ClosureAudit, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let output = Command::new(&cargo)
        .current_dir(repo_root)
        .args(["metadata", "--format-version", "1", "--offline"])
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !output.status.success() {
        let s = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("cargo metadata failed: {s}"));
    }
    let meta: Json = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("invalid metadata JSON: {e}"))?;

    let mut id_to_name = BTreeMap::new();
    let mut harness_id = None;
    for pkg in meta["packages"].as_array().into_iter().flatten() {
        if let (Some(id), Some(name)) = (pkg["id"].as_str(), pkg["name"].as_str()) {
            id_to_name.insert(id, name);
            if name == "frr-harness" {
                harness_id = Some(id);
            }
        }
    }
    let root_id = harness_id.ok_or("`frr-harness` not found in cargo metadata")?;
    let adj: BTreeMap<&str, Vec<&str>> = meta["resolve"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| {
            let id = n["id"].as_str()?;
            let deps = n["deps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d["pkg"].as_str())
                .collect();
            Some((id, deps))
        })
        .collect();

    let (mut visited, mut queue, mut closure_packages) = (
        BTreeSet::from([root_id]),
        VecDeque::from([root_id]),
        BTreeSet::new(),
    );
    while let Some(curr) = queue.pop_front() {
        if let Some(&name) = id_to_name.get(curr) {
            closure_packages.insert(name.to_string());
        }
        for &dep in adj.get(curr).into_iter().flatten() {
            if visited.insert(dep) {
                queue.push_back(dep);
            }
        }
    }
    let forbidden_packages_found = FORBIDDEN_CLOSURE_CRATES
        .iter()
        .filter(|n| closure_packages.contains(**n))
        .map(|s| (*s).into())
        .collect();
    let mut forbidden_module_refs_found = Vec::new();
    for rel in [
        "crates/frr-harness/src/week1.rs",
        "crates/frr-harness/tests/week1.rs",
    ] {
        let p = repo_root.join(rel);
        let src = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        forbidden_module_refs_found.extend(
            scan_forbidden_runner_imports(&src)
                .into_iter()
                .map(|h| format!("{rel}:{h}")),
        );
    }
    Ok(ClosureAudit {
        closure_packages,
        forbidden_packages_found,
        forbidden_module_refs_found,
    })
}

/// Scan non-comment, non-string-literal Rust code for module imports or path
/// references to BD-0048 (`e2elog`) or BD-0049 (`runner`) modules.
pub fn scan_forbidden_runner_imports(source: &str) -> Vec<String> {
    let mut hits = Vec::new();
    let forbidden_paths = [
        concat!("crate::", "e2elog"),
        concat!("frr_harness::", "e2elog"),
        concat!("super::", "e2elog"),
        concat!("crate::", "runner"),
        concat!("frr_harness::", "runner"),
        concat!("super::", "runner"),
    ];
    for (idx, raw_line) in source.lines().enumerate() {
        let stripped = strip_line_comment_and_strings(raw_line);
        for pat in forbidden_paths {
            if stripped.contains(pat) {
                hits.push(format!("line {} references `{pat}`", idx + 1));
            }
        }
    }
    hits
}

fn strip_line_comment_and_strings(line: &str) -> String {
    let (mut out, mut chars, mut in_str) = (
        String::with_capacity(line.len()),
        line.chars().peekable(),
        false,
    );
    while let Some(c) = chars.next() {
        if !in_str && c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        if c == '"' {
            in_str = !in_str;
            out.push(' ');
        } else if in_str {
            if c == '\\' {
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out
}

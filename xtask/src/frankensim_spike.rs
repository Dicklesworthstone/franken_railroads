//! BD-0060 (`frr-vw6.1`, WP-13): frankensim dependency spike validators,
//! GATE-FSIM-RECONV measurement, Tool-posture evaluator, ADR front-matter
//! checker, and workspace manifest edge scanner.
//!
//! Plan anchors: §19.4, §19.7, §19.11 (`GATE-FSIM-RECONV`, `KILL-KERN-FSDEP`,
//! `KILL-MAT-2`, `KILL-MAT-5`), §34.1–§34.4, §43.2, §43.13–§43.14.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use toml::Value as Toml;

use crate::{ledger, lifts, loc};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

/// M0 week-4 deadline (M0 starts 2026-12-01; week 1 is 12-01..12-07; week 4
/// ends 2026-12-28 per BD-0060 Scope item 5 and §43.2).
pub const WEEK4_DEADLINE: &str = "2026-12-28";

/// Default CV-2 path of the BD-0060 verdict ADR.
pub const ADR_REL_PATH: &str = "docs/adr/ADR-TBA-frankensim-dependency-verdict.md";

/// Default path of the WP-13 upstream candidate manifest.
pub const MANIFEST_REL_PATH: &str = "lifts/manifest.toml";

/// Default path of the canonical external pack-compiler run receipt.
pub const TOOL_RUN_REL_PATH: &str = "lifts/matdb_tool_run.json";

/// Closed posture vocabulary (§19.7 + BD-0060 Design detail).
pub const CLOSED_POSTURES: [&str; 6] = ["Lift", "Pattern", "Oracle", "Tool", "Bridge", "Defer"];

/// Required Scope item 2 named candidates and their expected postures, with the
/// Rail Mill leaf-law bullet expanded to its six distinct rows (BD-0060 Unit
/// test `inventory_covers_named_candidates`).
pub const REQUIRED_CANDIDATES: [(&str, &str); 14] = [
    ("fs-rand::philox4x32_10", "Lift"),
    ("fs-system::snapshot_fork_pattern", "Pattern"),
    ("fs-eproc::PairwiseRace", "Lift"),
    ("fs-tropical::karp_oracle", "Oracle"),
    ("fs-math::det", "Defer"),
    ("fs-tribo::hertz_baselines", "Lift"),
    ("fs-tribo::archard_wear", "Lift"),
    ("fs-material::paris_walker_crack_growth", "Lift"),
    ("fs-material::palmgren_miner", "Lift"),
    ("fs-material::RainflowMiner_SnCurve", "Lift"),
    ("fs-material::stress_life_walker_resolver", "Pattern"),
    ("xtask::matdb_pack_and_catalog", "Tool"),
    ("fs-ports::Component", "Defer"),
    ("fs-system::kernel", "Defer"),
];

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_sha256_digest(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(|h| is_hex(h, 64))
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u32>() else {
        return false;
    };
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn iso_date_to_yyyymmdd(s: &str) -> Option<u32> {
    if !is_iso_date(s) {
        return None;
    }
    let compact = format!("{}{}{}", &s[0..4], &s[5..7], &s[8..10]);
    compact.parse::<u32>().ok()
}

// ------------------------------------------------------------ lifts/manifest.toml

/// Validation report for `lifts/manifest.toml`.
#[derive(Debug, Clone, Default)]
pub struct ManifestReport {
    pub candidates: usize,
    pub violations: Vec<lifts::Violation>,
}

/// Validate `lifts/manifest.toml` and cross-check any landed lift rows against
/// `registries/lifts.toml` (when present).
pub fn validate_lifts_manifest(
    repo: &Path,
    manifest_path: &Path,
    registries_lifts_path: Option<&Path>,
) -> Result<ManifestReport, (u8, String)> {
    let text = fs::read_to_string(manifest_path)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", manifest_path.display())))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| (EXIT_USAGE, format!("{}: {e}", manifest_path.display())))?;
    let rel = loc::rel(repo, manifest_path);

    let reg_lifts = match registries_lifts_path.filter(|p| p.is_file()) {
        Some(p) => load_registry_lifts(p)?,
        None => BTreeMap::new(),
    };

    let rows: Vec<&toml::Table> = doc
        .get("candidate")
        .and_then(Toml::as_array)
        .into_iter()
        .flatten()
        .filter_map(Toml::as_table)
        .collect();

    let mut violations = Vec::new();
    let mut push = |rule: &'static str, detail: String| {
        violations.push(lifts::Violation {
            rule,
            path: rel.clone(),
            detail,
        });
    };

    let str_field = |r: &toml::Table, k: &str| -> String {
        r.get(k)
            .and_then(Toml::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };

    if rows.is_empty() {
        push(
            "lifts/row-incomplete",
            "lifts/manifest.toml has no [[candidate]] rows".into(),
        );
    }

    let mut seen_ids = BTreeSet::new();
    let mut seen_candidates = BTreeSet::new();

    for (i, row) in rows.iter().enumerate() {
        let id = Some(str_field(row, "id"))
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| format!("candidate[{i}]"));
        if !seen_ids.insert(id.clone()) {
            push("lifts/row-incomplete", format!("{id}: duplicate id"));
        }

        let cand = str_field(row, "candidate");
        if cand.is_empty() {
            push(
                "lifts/row-incomplete",
                format!("{id}: missing candidate name"),
            );
        } else if !seen_candidates.insert(cand.clone()) {
            push(
                "lifts/row-incomplete",
                format!("{id}: duplicate candidate `{cand}`"),
            );
        }

        let posture = str_field(row, "posture");
        if !CLOSED_POSTURES.contains(&posture.as_str()) {
            push(
                "lifts/unknown-posture",
                format!(
                    "{id}: unknown posture `{posture}`; allowed closed posture set is {{{}}}",
                    CLOSED_POSTURES.join(", ")
                ),
            );
        }

        let licence = str_field(row, "licence");
        if licence.is_empty() {
            push(
                "lifts/licence-missing",
                format!("{id}: missing required field `licence` (E047, GATE-SUITE-1)"),
            );
        }

        let source_path = str_field(row, "source_path");
        let revision = str_field(row, "revision");
        let mut missing = Vec::new();
        if source_path.is_empty() {
            missing.push("source_path");
        }
        if !is_hex(&revision, 40) {
            missing.push("revision (40 hex)");
        }

        if posture == "Lift" {
            let digest = str_field(row, "original_digest");
            if !is_sha256_digest(&digest) {
                missing.push("original_digest (sha256:<64 hex>)");
            }
            if str_field(row, "differences").is_empty() {
                missing.push("differences");
            }
            let omitted_ok = row
                .get("omitted_dependencies")
                .and_then(Toml::as_array)
                .is_some_and(|arr| {
                    arr.iter()
                        .all(|x| x.as_str().is_some_and(|s| !s.trim().is_empty()))
                });
            if !omitted_ok {
                missing.push("omitted_dependencies (array of non-empty strings)");
            }
            if str_field(row, "known_answer_test").is_empty() {
                missing.push("known_answer_test");
            }

            let reg_id = str_field(row, "registry_lift_id");
            let status = str_field(row, "status");
            if status == "landed" && reg_id.is_empty() {
                missing.push("registry_lift_id (required for status = \"landed\")");
            }
            if !reg_id.is_empty() && !reg_lifts.is_empty() {
                match reg_lifts.get(&reg_id) {
                    None => push(
                        "lifts/row-incomplete",
                        format!(
                            "{id}: registry_lift_id `{reg_id}` not found in registries/lifts.toml"
                        ),
                    ),
                    Some(reg_row) => {
                        let checks = [
                            (
                                "revision",
                                revision.as_str(),
                                reg_row.upstream_commit.as_str(),
                            ),
                            (
                                "source_path",
                                source_path.as_str(),
                                reg_row.upstream_path.as_str(),
                            ),
                            (
                                "original_digest",
                                digest.as_str(),
                                reg_row.upstream_sha256.as_str(),
                            ),
                            ("licence", licence.as_str(), reg_row.licence.as_str()),
                        ];
                        for (field, have, want) in checks {
                            if !have.is_empty() && have != want {
                                push(
                                    "lifts/row-incomplete",
                                    format!(
                                        "{id}: field `{field}` (`{have}`) disagrees with registries/lifts.toml {reg_id} (`{want}`)"
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        } else if posture == "Defer" && str_field(row, "reopen_gate").is_empty() {
            missing.push("reopen_gate");
        }

        if !missing.is_empty() {
            push(
                "lifts/row-incomplete",
                format!("{id}: missing or invalid {}", missing.join(", ")),
            );
        }
    }

    violations.sort();
    violations.dedup();
    Ok(ManifestReport {
        candidates: rows.len(),
        violations,
    })
}

struct RegistryLiftRef {
    upstream_commit: String,
    upstream_path: String,
    upstream_sha256: String,
    licence: String,
}

fn load_registry_lifts(path: &Path) -> Result<BTreeMap<String, RegistryLiftRef>, (u8, String)> {
    let text =
        fs::read_to_string(path).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| (EXIT_USAGE, format!("{}: {e}", path.display())))?;
    let mut out = BTreeMap::new();
    for row in doc
        .get("lift")
        .and_then(Toml::as_array)
        .into_iter()
        .flatten()
        .filter_map(Toml::as_table)
    {
        let get = |k: &str| {
            row.get(k)
                .and_then(Toml::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let id = get("lift_id");
        if !id.is_empty() {
            out.insert(
                id,
                RegistryLiftRef {
                    upstream_commit: get("upstream_commit"),
                    upstream_path: get("upstream_path"),
                    upstream_sha256: get("upstream_sha256"),
                    licence: get("licence"),
                },
            );
        }
    }
    Ok(out)
}

/// Check that every named candidate from BD-0060 Scope item 2 appears in
/// `lifts/manifest.toml` exactly once with its expected posture.
pub fn check_named_candidates_coverage(manifest_path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(manifest_path)
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let rows: Vec<&toml::Table> = doc
        .get("candidate")
        .and_then(Toml::as_array)
        .into_iter()
        .flatten()
        .filter_map(Toml::as_table)
        .collect();

    let mut counts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in rows {
        let cand = row
            .get("candidate")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let posture = row
            .get("posture")
            .and_then(Toml::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !cand.is_empty() {
            counts.entry(cand).or_default().push(posture);
        }
    }

    let mut errors = Vec::new();
    for (name, expected_posture) in REQUIRED_CANDIDATES {
        match counts.get(name) {
            None => errors.push(format!("missing required candidate `{name}`")),
            Some(postures) if postures.len() != 1 => errors.push(format!(
                "candidate `{name}` appears {} times (expected exactly once)",
                postures.len()
            )),
            Some(postures) if postures[0] != expected_posture => errors.push(format!(
                "candidate `{name}` has posture `{}` (expected `{expected_posture}`)",
                postures[0]
            )),
            Some(_) => {}
        }
    }
    Ok(errors)
}

// ------------------------------------------------------------ Tool run & posture

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolPhase {
    Build,
    Launch,
    Pack,
    Catalog,
    Query,
}

impl ToolPhase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Launch => "launch",
            Self::Pack => "pack",
            Self::Catalog => "catalog",
            Self::Query => "query",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ToolPosture {
    Usable,
    Unproven { cause: String, phase: ToolPhase },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolStageFailure {
    pub phase: ToolPhase,
    pub cause: String,
    pub exit_code: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInvocation {
    pub exit_code: i32,
    pub run1_output_digest: String,
    pub run2_output_digest: String,
    pub stdout_digest: String,
    pub stderr_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogDiscoveryInvocation {
    pub exit_code: i32,
    pub seed_source_listed: bool,
    pub stdout_digest: String,
    pub stderr_digest: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryInvocation {
    pub exit_code: i32,
    /// `"value"` or `"refusal"`.
    pub outcome: String,
    pub value_si: Option<f64>,
    pub expected_si: Option<f64>,
    pub refusal_message: Option<String>,
    pub stdout_digest: String,
    pub stderr_digest: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolInvocations {
    pub pack: PackInvocation,
    pub catalog_discovery: CatalogDiscoveryInvocation,
    pub in_support_query: QueryInvocation,
    pub out_of_support_query: QueryInvocation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolRunReceipt {
    pub tool_revision: String,
    pub toolchain: String,
    pub toolchain_channel: String,
    pub binary_digest: String,
    pub manifest_path: String,
    pub manifest_digest: String,
    pub source_manifest_version: String,
    pub compiled_family: String,
    pub compiled_schema_version: u32,
    pub output_digest: String,
    pub pack_hash: String,
    pub seed_source_id: String,
    pub property: String,
    pub in_support_at: Vec<String>,
    pub out_of_support_at: Vec<String>,
    pub stage_failure: Option<ToolStageFailure>,
    pub invocations: Option<ToolInvocations>,
    pub tool_posture: ToolPosture,
}

/// Compute the Tool posture directly from the recorded invocations (BD-0060
/// Design detail "tool-run result").
pub fn evaluate_tool_posture(receipt: &ToolRunReceipt) -> ToolPosture {
    if let Some(fail) = &receipt.stage_failure {
        return ToolPosture::Unproven {
            cause: fail.cause.clone(),
            phase: fail.phase,
        };
    }
    let Some(inv) = &receipt.invocations else {
        return ToolPosture::Unproven {
            cause: "no tool invocations recorded".into(),
            phase: ToolPhase::Launch,
        };
    };

    if inv.pack.exit_code != 0 {
        return ToolPosture::Unproven {
            cause: format!("matdb-pack exited {}", inv.pack.exit_code),
            phase: ToolPhase::Pack,
        };
    }
    if !is_sha256_digest(&inv.pack.run1_output_digest)
        || inv.pack.run1_output_digest != inv.pack.run2_output_digest
    {
        return ToolPosture::Unproven {
            cause: format!(
                "matdb-pack outputs non-deterministic or invalid ({} vs {})",
                inv.pack.run1_output_digest, inv.pack.run2_output_digest
            ),
            phase: ToolPhase::Pack,
        };
    }

    if inv.catalog_discovery.exit_code != 0 || !inv.catalog_discovery.seed_source_listed {
        return ToolPosture::Unproven {
            cause: format!(
                "matdb-catalog discovery failed (exit={}, listed={})",
                inv.catalog_discovery.exit_code, inv.catalog_discovery.seed_source_listed
            ),
            phase: ToolPhase::Catalog,
        };
    }

    let in_q = &inv.in_support_query;
    let in_value_ok = in_q.exit_code == 0
        && in_q.outcome == "value"
        && in_q.value_si.is_some_and(f64::is_finite)
        && match (in_q.value_si, in_q.expected_si) {
            (Some(v), Some(e)) => (v - e).abs() <= 1e-9 * e.abs().max(1.0),
            (Some(_), None) => true,
            _ => false,
        };
    if !in_value_ok {
        return ToolPosture::Unproven {
            cause: format!(
                "in-support query did not return expected finite value (exit={}, outcome={}, value={:?})",
                in_q.exit_code, in_q.outcome, in_q.value_si
            ),
            phase: ToolPhase::Query,
        };
    }

    let out_q = &inv.out_of_support_query;
    if out_q.value_si.is_some() || out_q.outcome == "value" {
        return ToolPosture::Unproven {
            cause: format!(
                "out-of-support query returned a value ({:?}) instead of a typed refusal",
                out_q.value_si
            ),
            phase: ToolPhase::Query,
        };
    }
    let refusal_ok = out_q.exit_code != 0
        && out_q.outcome == "refusal"
        && out_q
            .refusal_message
            .as_deref()
            .is_some_and(|m| !m.trim().is_empty());
    if !refusal_ok {
        return ToolPosture::Unproven {
            cause: format!(
                "out-of-support query did not record a typed refusal (exit={}, outcome={})",
                out_q.exit_code, out_q.outcome
            ),
            phase: ToolPhase::Query,
        };
    }

    ToolPosture::Usable
}

/// Validate that a `Usable` tool-run receipt is complete and auditable (BD-0060
/// Unit test `tool_run_receipt_complete`).
pub fn validate_tool_run_receipt(receipt: &ToolRunReceipt) -> Vec<String> {
    let mut errs = Vec::new();
    if !is_hex(&receipt.tool_revision, 40) {
        errs.push(format!(
            "tool_revision must be 40-hex commit, got `{}`",
            receipt.tool_revision
        ));
    }
    if receipt.toolchain.trim().is_empty() {
        errs.push("toolchain identity is empty".into());
    }
    if receipt.toolchain_channel.trim().is_empty() {
        errs.push("toolchain_channel is empty".into());
    }
    if !is_sha256_digest(&receipt.manifest_digest) {
        errs.push(format!(
            "manifest_digest invalid: `{}`",
            receipt.manifest_digest
        ));
    }

    let computed = evaluate_tool_posture(receipt);
    if computed != receipt.tool_posture {
        errs.push(format!(
            "recorded tool_posture {:?} disagrees with evaluated posture {:?}",
            receipt.tool_posture, computed
        ));
    }

    if matches!(computed, ToolPosture::Usable) {
        if !is_sha256_digest(&receipt.binary_digest) {
            errs.push(format!(
                "binary_digest invalid: `{}`",
                receipt.binary_digest
            ));
        }
        if !is_sha256_digest(&receipt.output_digest) {
            errs.push(format!(
                "output_digest invalid: `{}`",
                receipt.output_digest
            ));
        }
        if let Some(inv) = &receipt.invocations {
            for (label, d) in [
                (
                    "pack.run1_output_digest",
                    inv.pack.run1_output_digest.as_str(),
                ),
                (
                    "pack.run2_output_digest",
                    inv.pack.run2_output_digest.as_str(),
                ),
                ("pack.stdout_digest", inv.pack.stdout_digest.as_str()),
                ("pack.stderr_digest", inv.pack.stderr_digest.as_str()),
                (
                    "catalog_discovery.stdout_digest",
                    inv.catalog_discovery.stdout_digest.as_str(),
                ),
                (
                    "catalog_discovery.stderr_digest",
                    inv.catalog_discovery.stderr_digest.as_str(),
                ),
                (
                    "in_support_query.stdout_digest",
                    inv.in_support_query.stdout_digest.as_str(),
                ),
                (
                    "in_support_query.stderr_digest",
                    inv.in_support_query.stderr_digest.as_str(),
                ),
                (
                    "out_of_support_query.stdout_digest",
                    inv.out_of_support_query.stdout_digest.as_str(),
                ),
                (
                    "out_of_support_query.stderr_digest",
                    inv.out_of_support_query.stderr_digest.as_str(),
                ),
            ] {
                if !is_sha256_digest(d) {
                    errs.push(format!("{label} invalid: `{d}`"));
                }
            }
            if inv.pack.run1_output_digest != receipt.output_digest {
                errs.push(format!(
                    "output_digest `{}` disagrees with pack.run1_output_digest `{}`",
                    receipt.output_digest, inv.pack.run1_output_digest
                ));
            }
            if inv.out_of_support_query.outcome != "refusal"
                || inv.out_of_support_query.value_si.is_some()
            {
                errs.push("out_of_support_query must record a typed refusal, not a value".into());
            }
        }
    }
    errs
}

/// Canonical architecture-independent JSON payload of steps 2–5, used to bind
/// `adr.tool_run_receipt_digest` to the live E2E run (`e2e/m0_frankensim_spike.sh`).
pub fn canonical_steps_receipt(receipt: &ToolRunReceipt) -> Json {
    json!({
        "compiled_family": receipt.compiled_family,
        "compiled_schema_version": receipt.compiled_schema_version,
        "in_support_at": receipt.in_support_at,
        "invocations": receipt.invocations,
        "manifest_digest": receipt.manifest_digest,
        "manifest_path": receipt.manifest_path,
        "out_of_support_at": receipt.out_of_support_at,
        "output_digest": receipt.output_digest,
        "pack_hash": receipt.pack_hash,
        "property": receipt.property,
        "seed_source_id": receipt.seed_source_id,
        "source_manifest_version": receipt.source_manifest_version,
        "stage_failure": receipt.stage_failure,
        "tool_posture": receipt.tool_posture,
        "tool_revision": receipt.tool_revision,
        "toolchain_channel": receipt.toolchain_channel,
    })
}

/// SHA-256 digest of [`canonical_steps_receipt`] serialized in canonical compact
/// JSON (serde_json `Map` is backed by `BTreeMap`, so keys are sorted).
pub fn steps_receipt_digest(receipt: &ToolRunReceipt) -> String {
    let val = canonical_steps_receipt(receipt);
    let bytes = serde_json::to_vec(&val).unwrap_or_default();
    format!("sha256:{}", ledger::sha256_hex(&bytes))
}

// ------------------------------------------------------------ GATE-FSIM-RECONV

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AsupersyncIdentity {
    pub name: String,
    pub version: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockMeasurement {
    pub label: String,
    pub lock_digest: String,
    pub asupersync_ids: Vec<AsupersyncIdentity>,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReconvVerdict {
    Pass,
    Fail { failing_clauses: Vec<String> },
}

impl ReconvVerdict {
    pub const fn status_str(&self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail { .. } => "FAIL",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconvReport {
    pub committed: LockMeasurement,
    pub working: LockMeasurement,
    pub upstream_toolchain: String,
    pub workspace_toolchain: String,
    pub toolchains_match: bool,
    pub target_asupersync_version: String,
    pub verdict: ReconvVerdict,
}

/// Parse one `Cargo.lock` and return its digest plus sorted resolved
/// `asupersync` package identities.
pub fn measure_lock(label: &str, lock_bytes: &[u8]) -> Result<LockMeasurement, String> {
    let lock_digest = format!("sha256:{}", ledger::sha256_hex(lock_bytes));
    let text = std::str::from_utf8(lock_bytes)
        .map_err(|e| format!("{label}: non-UTF-8 Cargo.lock: {e}"))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| format!("{label}: TOML parse error: {e}"))?;

    let mut ids = Vec::new();
    for pkg in doc
        .get("package")
        .and_then(Toml::as_array)
        .into_iter()
        .flatten()
        .filter_map(Toml::as_table)
    {
        let name = pkg.get("name").and_then(Toml::as_str).unwrap_or("");
        if name == "asupersync" {
            let version = pkg
                .get("version")
                .and_then(Toml::as_str)
                .unwrap_or("")
                .to_string();
            let source = pkg
                .get("source")
                .and_then(Toml::as_str)
                .unwrap_or("<path/local>")
                .to_string();
            ids.push(AsupersyncIdentity {
                name: name.to_string(),
                version,
                source,
            });
        }
    }
    ids.sort();
    ids.dedup();
    let count = ids.len();
    Ok(LockMeasurement {
        label: label.to_string(),
        lock_digest,
        asupersync_ids: ids,
        count,
    })
}

/// Evaluate `GATE-FSIM-RECONV` from committed and working lock measurements and
/// upstream vs workspace toolchain channels.
pub fn evaluate_reconv(
    committed: LockMeasurement,
    working: LockMeasurement,
    upstream_toolchain: &str,
    workspace_toolchain: &str,
    target_asupersync_version: &str,
) -> ReconvReport {
    let up = upstream_toolchain.trim().to_string();
    let ws = workspace_toolchain.trim().to_string();
    let toolchains_match = !up.is_empty() && up == ws;

    let mut failing_clauses = Vec::new();
    let committed_ok = committed.count == 1
        && committed
            .asupersync_ids
            .first()
            .is_some_and(|id| id.version == target_asupersync_version);
    let working_ok = working.count == 1
        && working
            .asupersync_ids
            .first()
            .is_some_and(|id| id.version == target_asupersync_version);
    let same_identity = committed.asupersync_ids == working.asupersync_ids;

    if !(committed_ok && working_ok && same_identity) {
        failing_clauses.push("one-asupersync-identity".to_string());
    }
    if !toolchains_match {
        failing_clauses.push("matching-toolchain".to_string());
    }

    let verdict = if failing_clauses.is_empty() {
        ReconvVerdict::Pass
    } else {
        ReconvVerdict::Fail { failing_clauses }
    };

    ReconvReport {
        committed,
        working,
        upstream_toolchain: up,
        workspace_toolchain: ws,
        toolchains_match,
        target_asupersync_version: target_asupersync_version.to_string(),
        verdict,
    }
}

// ------------------------------------------------------------ ADR front matter

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdrFrontMatter {
    pub adr_id: String,
    pub bead: String,
    pub date: String,
    pub inspected_revision: String,
    pub reconv_status: String,
    pub tool_posture: String,
    pub tool_posture_phase: Option<String>,
    pub tool_posture_cause: Option<String>,
    pub tool_run_receipt_path: String,
    pub tool_run_receipt_digest: String,
    pub lifts_manifest_path: String,
    pub forbidden_crates: Vec<String>,
    pub crate_identification_rule: String,
}

/// Parse the leading `+++` TOML front-matter block from a Markdown ADR.
pub fn parse_adr_front_matter(text: &str) -> Result<AdrFrontMatter, String> {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("").trim();
    if first != "+++" {
        return Err("ADR must open with `+++` TOML front-matter delimiter".into());
    }
    let mut block = String::new();
    let mut closed = false;
    for line in lines {
        if line.trim() == "+++" {
            closed = true;
            break;
        }
        block.push_str(line);
        block.push('\n');
    }
    if !closed {
        return Err("ADR front-matter block missing closing `+++` delimiter".into());
    }
    toml::from_str::<AdrFrontMatter>(&block).map_err(|e| format!("ADR front matter: {e}"))
}

/// Generate a valid `+++` TOML front-matter block from a tool-run receipt and
/// `GATE-FSIM-RECONV` report (exercised by `tool_failure_recorded_not_blocking`).
pub fn render_adr_front_matter(
    date: &str,
    receipt: &ToolRunReceipt,
    reconv: &ReconvReport,
    forbidden_crates: &[&str],
) -> String {
    let posture = evaluate_tool_posture(receipt);
    let (posture_str, phase, cause) = match &posture {
        ToolPosture::Usable => ("Usable".to_string(), None, None),
        ToolPosture::Unproven { cause, phase } => (
            "Unproven".to_string(),
            Some(phase.as_str().to_string()),
            Some(cause.clone()),
        ),
    };
    let fm = AdrFrontMatter {
        adr_id: "ADR-TBA-frankensim-dependency-verdict".into(),
        bead: "BD-0060".into(),
        date: date.into(),
        inspected_revision: receipt.tool_revision.clone(),
        reconv_status: reconv.verdict.status_str().into(),
        tool_posture: posture_str,
        tool_posture_phase: phase,
        tool_posture_cause: cause,
        tool_run_receipt_path: TOOL_RUN_REL_PATH.into(),
        tool_run_receipt_digest: steps_receipt_digest(receipt),
        lifts_manifest_path: MANIFEST_REL_PATH.into(),
        forbidden_crates: forbidden_crates.iter().map(|s| (*s).to_string()).collect(),
        crate_identification_rule:
            "repository source first (frankensim), then crate name (fs-ports, fs-system, and all fs-* crates without a filed GATE-FSIM-RECONV Pass)"
                .into(),
    };
    let body = toml::to_string_pretty(&fm).unwrap_or_default();
    format!("+++\n{body}+++\n")
}

#[derive(Debug, Clone, Serialize)]
pub struct AdrCheckReport {
    pub path: String,
    pub cv2_path_ok: bool,
    pub date: String,
    pub date_yyyymmdd: u32,
    pub deadline_yyyymmdd: u32,
    pub date_le_week4: bool,
    pub missed_date_event_present: bool,
    pub inspected_revision: String,
    pub reconv_status: String,
    pub tool_posture: String,
    pub tool_posture_present: bool,
    pub tool_run_receipt_digest: String,
    pub expected_steps_receipt_digest: Option<String>,
    pub receipt_digest_matches: bool,
    pub violations: Vec<String>,
}

/// Validate the ADR front matter against BD-0060 rules, week-4 deadline
/// (`<= 2026-12-28`, or a filed missed-date event under
/// `docs/delivery/events/<YYYY-MM-DD>-frankensim-verdict-missed.md`), forbidden
/// crates, and optional live steps 2–5 receipt digest.
pub fn validate_adr(
    repo: &Path,
    adr_path: &Path,
    expected_steps_digest: Option<&str>,
) -> Result<AdrCheckReport, String> {
    let text = fs::read_to_string(adr_path).map_err(|e| format!("{}: {e}", adr_path.display()))?;
    let fm = parse_adr_front_matter(&text)?;
    let rel = loc::rel(repo, adr_path);
    let cv2_path_ok = rel == ADR_REL_PATH;

    let mut violations = Vec::new();
    if !cv2_path_ok {
        violations.push(format!(
            "ADR must sit at CV-2 path `{ADR_REL_PATH}`, found `{rel}`"
        ));
    }
    if !is_hex(&fm.inspected_revision, 40) {
        violations.push(format!(
            "inspected_revision must be 40-hex commit, got `{}`",
            fm.inspected_revision
        ));
    }

    let deadline_yyyymmdd = iso_date_to_yyyymmdd(WEEK4_DEADLINE).unwrap_or(20_261_228);
    let date_yyyymmdd = iso_date_to_yyyymmdd(&fm.date).unwrap_or(0);
    let date_le_week4 = is_iso_date(&fm.date) && fm.date.as_str() <= WEEK4_DEADLINE;
    let missed_event = repo
        .join("docs/delivery/events")
        .join(format!("{}-frankensim-verdict-missed.md", fm.date));
    let missed_date_event_present = missed_event.is_file();

    if !is_iso_date(&fm.date) {
        violations.push(format!(
            "date `{}` is not a valid ISO YYYY-MM-DD date",
            fm.date
        ));
    } else if !date_le_week4 && !missed_date_event_present {
        violations.push(format!(
            "ADR date `{}` exceeds M0 week-4 deadline `{WEEK4_DEADLINE}` and requires a missed-date gate event at `docs/delivery/events/{}-frankensim-verdict-missed.md` (§43.14)",
            fm.date, fm.date
        ));
    }

    if !matches!(fm.reconv_status.as_str(), "FAIL" | "PASS") {
        violations.push(format!(
            "reconv_status must be `FAIL` or `PASS`, got `{}`",
            fm.reconv_status
        ));
    }

    let tool_posture_present = matches!(fm.tool_posture.as_str(), "Usable" | "Unproven");
    if !tool_posture_present {
        violations.push(format!(
            "tool_posture must be `Usable` or `Unproven`, got `{}`",
            fm.tool_posture
        ));
    } else if fm.tool_posture == "Unproven" {
        if fm
            .tool_posture_phase
            .as_deref()
            .is_none_or(|p| !matches!(p, "build" | "launch" | "pack" | "catalog" | "query"))
        {
            violations.push(
                "Unproven tool_posture requires tool_posture_phase in {build, launch, pack, catalog, query}"
                    .into(),
            );
        }
        if fm
            .tool_posture_cause
            .as_deref()
            .is_none_or(|c| c.trim().is_empty())
        {
            violations.push("Unproven tool_posture requires non-empty tool_posture_cause".into());
        }
    }

    if !is_sha256_digest(&fm.tool_run_receipt_digest) {
        violations.push(format!(
            "tool_run_receipt_digest invalid: `{}`",
            fm.tool_run_receipt_digest
        ));
    }
    let receipt_digest_matches = match expected_steps_digest {
        Some(exp) => fm.tool_run_receipt_digest == exp,
        None => is_sha256_digest(&fm.tool_run_receipt_digest),
    };
    if let Some(exp) = expected_steps_digest
        && fm.tool_run_receipt_digest != exp
    {
        violations.push(format!(
            "ADR tool_run_receipt_digest `{}` disagrees with steps 2-5 receipt `{exp}`",
            fm.tool_run_receipt_digest
        ));
    }

    for req in ["fs-ports", "fs-system"] {
        if !fm.forbidden_crates.iter().any(|c| c == req) {
            violations.push(format!(
                "forbidden_crates must include `{req}` for BD-0061 (KILL-KERN-FSDEP)"
            ));
        }
    }
    if fm.crate_identification_rule.trim().is_empty() {
        violations.push("crate_identification_rule must be non-empty for BD-0061".into());
    }

    Ok(AdrCheckReport {
        path: rel,
        cv2_path_ok,
        date: fm.date,
        date_yyyymmdd,
        deadline_yyyymmdd,
        date_le_week4,
        missed_date_event_present,
        inspected_revision: fm.inspected_revision,
        reconv_status: fm.reconv_status,
        tool_posture: fm.tool_posture,
        tool_posture_present,
        tool_run_receipt_digest: fm.tool_run_receipt_digest,
        expected_steps_receipt_digest: expected_steps_digest.map(str::to_string),
        receipt_digest_matches,
        violations,
    })
}

// ------------------------------------------------------------ Manifest edge scan

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ManifestEdgeViolation {
    pub crate_name: String,
    pub manifest_path: String,
    pub section: String,
    pub dependency: String,
    pub reference: String,
}

/// Scan the workspace root manifest, `xtask/Cargo.toml`, and every
/// `crates/*/Cargo.toml` for any dependency edge referencing a frankensim
/// checkout path, git URL, or `fs-*` crate name (`KILL-KERN-FSDEP`).
pub fn scan_frr_manifests_for_frankensim(
    repo: &Path,
) -> Result<Vec<ManifestEdgeViolation>, String> {
    let mut manifests = BTreeSet::new();
    let root_toml = repo.join("Cargo.toml");
    if root_toml.is_file() {
        let root_text =
            fs::read_to_string(&root_toml).map_err(|e| format!("{}: {e}", root_toml.display()))?;
        if let Ok(root_doc) = root_text.parse::<toml::Table>()
            && let Some(members) = root_doc
                .get("workspace")
                .and_then(Toml::as_table)
                .and_then(|w| w.get("members"))
                .and_then(Toml::as_array)
        {
            for member in members.iter().filter_map(Toml::as_str) {
                let mp = repo.join(member).join("Cargo.toml");
                if mp.is_file() {
                    manifests.insert(mp);
                }
            }
        }
        manifests.insert(root_toml);
    }
    let xtask_toml = repo.join("xtask/Cargo.toml");
    if xtask_toml.is_file() {
        manifests.insert(xtask_toml);
    }
    let crates_dir = repo.join("crates");
    if crates_dir.is_dir() {
        for entry in fs::read_dir(&crates_dir)
            .map_err(|e| format!("{}: {e}", crates_dir.display()))?
            .filter_map(Result::ok)
        {
            let mp = entry.path().join("Cargo.toml");
            if mp.is_file() {
                manifests.insert(mp);
            }
        }
    }

    let mut violations = Vec::new();
    for mpath in manifests {
        let text = fs::read_to_string(&mpath).map_err(|e| format!("{}: {e}", mpath.display()))?;
        let doc: toml::Table = text
            .parse()
            .map_err(|e| format!("{}: {e}", mpath.display()))?;
        let rel = loc::rel(repo, &mpath);
        let crate_name = doc
            .get("package")
            .and_then(Toml::as_table)
            .and_then(|p| p.get("name"))
            .and_then(Toml::as_str)
            .unwrap_or("<workspace>")
            .to_string();

        for sec in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(tbl) = doc.get(sec).and_then(Toml::as_table) {
                scan_dep_table(&crate_name, &rel, sec, tbl, &mut violations);
            }
        }
        if let Some(ws_deps) = doc
            .get("workspace")
            .and_then(Toml::as_table)
            .and_then(|w| w.get("dependencies"))
            .and_then(Toml::as_table)
        {
            scan_dep_table(
                &crate_name,
                &rel,
                "workspace.dependencies",
                ws_deps,
                &mut violations,
            );
        }
        if let Some(targets) = doc.get("target").and_then(Toml::as_table) {
            for (cfg_key, cfg_val) in targets {
                if let Some(cfg_tbl) = cfg_val.as_table() {
                    for sec in ["dependencies", "dev-dependencies", "build-dependencies"] {
                        if let Some(tbl) = cfg_tbl.get(sec).and_then(Toml::as_table) {
                            let label = format!("target.{cfg_key}.{sec}");
                            scan_dep_table(&crate_name, &rel, &label, tbl, &mut violations);
                        }
                    }
                }
            }
        }
        if let Some(patches) = doc.get("patch").and_then(Toml::as_table) {
            for (src_key, src_val) in patches {
                if let Some(tbl) = src_val.as_table() {
                    let label = format!("patch.{src_key}");
                    scan_dep_table(&crate_name, &rel, &label, tbl, &mut violations);
                }
            }
        }
    }

    violations.sort();
    violations.dedup();
    Ok(violations)
}

fn scan_dep_table(
    crate_name: &str,
    manifest_path: &str,
    section: &str,
    tbl: &toml::Table,
    out: &mut Vec<ManifestEdgeViolation>,
) {
    for (dep_key, val) in tbl {
        let mut refs = Vec::new();
        let pkg_name = val
            .as_table()
            .and_then(|t| t.get("package"))
            .and_then(Toml::as_str)
            .unwrap_or(dep_key.as_str());

        if let Some(dep_tbl) = val.as_table() {
            for k in ["path", "git"] {
                if let Some(s) = dep_tbl.get(k).and_then(Toml::as_str)
                    && s.to_ascii_lowercase().contains("frankensim")
                {
                    refs.push(format!("{k} = \"{s}\""));
                }
            }
        }
        if pkg_name.starts_with("fs-") {
            refs.push(format!("crate = \"{pkg_name}\""));
        }
        if !refs.is_empty() {
            out.push(ManifestEdgeViolation {
                crate_name: crate_name.to_string(),
                manifest_path: manifest_path.to_string(),
                section: section.to_string(),
                dependency: dep_key.clone(),
                reference: refs.join(", "),
            });
        }
    }
}

/// Count packages in a `cargo metadata --format-version 1` JSON document whose
/// manifest path or source references the frankensim checkout or an `fs-*`
/// frankensim crate.
pub fn count_metadata_frankensim_packages(
    metadata: &Json,
    checkout_path: Option<&str>,
) -> Result<Vec<String>, String> {
    let pkgs = metadata
        .get("packages")
        .and_then(Json::as_array)
        .ok_or("cargo metadata JSON missing `packages` array")?;
    let canonical_checkout = checkout_path
        .and_then(|p| fs::canonicalize(p).ok())
        .map(|p| p.to_string_lossy().into_owned());
    let mut hits = Vec::new();
    for pkg in pkgs {
        let id = pkg.get("id").and_then(Json::as_str).unwrap_or("");
        let name = pkg.get("name").and_then(Json::as_str).unwrap_or("");
        let mpath = pkg
            .get("manifest_path")
            .and_then(Json::as_str)
            .unwrap_or("");
        let source = pkg.get("source").and_then(Json::as_str).unwrap_or("");

        let under_checkout = checkout_path.is_some_and(|c| !c.is_empty() && mpath.starts_with(c))
            || canonical_checkout
                .as_deref()
                .is_some_and(|c| mpath.starts_with(c));
        let names_fsim = id.to_ascii_lowercase().contains("frankensim")
            || source.to_ascii_lowercase().contains("frankensim")
            || mpath.to_ascii_lowercase().contains("frankensim")
            || name.starts_with("fs-");
        if under_checkout || names_fsim {
            hits.push(format!("{name} ({id})"));
        }
    }
    hits.sort();
    hits.dedup();
    Ok(hits)
}

// ------------------------------------------------------------ CLI entry

/// `cargo xtask frankensim-spike <subcommand> [args...]`
///
/// Subcommands:
/// - `adr-check --repo <dir> [--adr <rel>] [--steps-receipt <json>] [--out <json>]`
/// - `no-cargo-edge --repo <dir> --metadata <json> [--checkout <dir>] [--out <json>]`
/// - `steps-digest --receipt <json>`
pub fn check(args: &[String]) -> ExitCode {
    let Some(sub) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: cargo xtask frankensim-spike <adr-check | no-cargo-edge | steps-digest> [args...]"
        );
        return ExitCode::from(EXIT_USAGE);
    };
    match sub {
        "adr-check" => cli_adr_check(&args[1..]),
        "no-cargo-edge" => cli_no_cargo_edge(&args[1..]),
        "steps-digest" => cli_steps_digest(&args[1..]),
        other => {
            eprintln!("frankensim-spike: unknown subcommand `{other}`");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn write_or_print(out: Option<&Path>, val: &Json) -> Result<(), String> {
    let text = format!("{val:#}\n");
    if let Some(p) = out {
        if let Some(dir) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        fs::write(p, &text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    print!("{text}");
    Ok(())
}

fn cli_adr_check(args: &[String]) -> ExitCode {
    let mut repo = PathBuf::from(".");
    let mut adr = PathBuf::from(ADR_REL_PATH);
    let mut steps_receipt: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(val) = it.next() else {
            eprintln!("frankensim-spike adr-check: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => repo = PathBuf::from(val),
            "--adr" => adr = PathBuf::from(val),
            "--steps-receipt" => steps_receipt = Some(PathBuf::from(val)),
            "--out" => out = Some(PathBuf::from(val)),
            _ => {
                eprintln!("frankensim-spike adr-check: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let abs_adr = if adr.is_absolute() {
        adr
    } else {
        repo.join(&adr)
    };
    let expected_digest = match steps_receipt {
        Some(p) => match fs::read(&p) {
            Ok(bytes) => {
                let parsed: Result<Json, _> = serde_json::from_slice(&bytes);
                match parsed {
                    Ok(v) => {
                        let canonical = serde_json::to_vec(&v).unwrap_or_default();
                        Some(format!("sha256:{}", ledger::sha256_hex(&canonical)))
                    }
                    Err(e) => {
                        eprintln!("frankensim-spike adr-check: {}: {e}", p.display());
                        return ExitCode::from(EXIT_USAGE);
                    }
                }
            }
            Err(e) => {
                eprintln!("frankensim-spike adr-check: {}: {e}", p.display());
                return ExitCode::from(EXIT_IO);
            }
        },
        None => None,
    };

    let report = match validate_adr(&repo, &abs_adr, expected_digest.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            let payload = json!({
                "check": "frankensim-spike/adr-check",
                "path": loc::rel(&repo, &abs_adr),
                "cv2_path_ok": false,
                "date": "",
                "date_yyyymmdd": 0,
                "deadline_yyyymmdd": iso_date_to_yyyymmdd(WEEK4_DEADLINE).unwrap_or(20_261_228),
                "date_le_week4": false,
                "missed_date_event_present": false,
                "inspected_revision": "",
                "reconv_status": "",
                "tool_posture": "",
                "tool_posture_present": false,
                "tool_run_receipt_digest": "",
                "expected_steps_receipt_digest": expected_digest,
                "receipt_digest_matches": false,
                "violations": [e],
                "ok": false,
            });
            if let Err(we) = write_or_print(out.as_deref(), &payload) {
                eprintln!("frankensim-spike adr-check: {we}");
                return ExitCode::from(EXIT_IO);
            }
            return ExitCode::from(EXIT_VIOLATIONS);
        }
    };
    let payload = json!({
        "check": "frankensim-spike/adr-check",
        "path": report.path,
        "cv2_path_ok": report.cv2_path_ok,
        "date": report.date,
        "date_yyyymmdd": report.date_yyyymmdd,
        "deadline_yyyymmdd": report.deadline_yyyymmdd,
        "date_le_week4": report.date_le_week4,
        "missed_date_event_present": report.missed_date_event_present,
        "inspected_revision": report.inspected_revision,
        "reconv_status": report.reconv_status,
        "tool_posture": report.tool_posture,
        "tool_posture_present": report.tool_posture_present,
        "tool_run_receipt_digest": report.tool_run_receipt_digest,
        "expected_steps_receipt_digest": report.expected_steps_receipt_digest,
        "receipt_digest_matches": report.receipt_digest_matches,
        "violations": report.violations,
        "ok": report.violations.is_empty(),
    });
    if let Err(e) = write_or_print(out.as_deref(), &payload) {
        eprintln!("frankensim-spike adr-check: {e}");
        return ExitCode::from(EXIT_IO);
    }
    if report.violations.is_empty() {
        ExitCode::from(EXIT_OK)
    } else {
        ExitCode::from(EXIT_VIOLATIONS)
    }
}

fn cli_no_cargo_edge(args: &[String]) -> ExitCode {
    let mut repo = PathBuf::from(".");
    let mut metadata_path: Option<PathBuf> = None;
    let mut checkout: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(val) = it.next() else {
            eprintln!("frankensim-spike no-cargo-edge: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => repo = PathBuf::from(val),
            "--metadata" => metadata_path = Some(PathBuf::from(val)),
            "--checkout" => checkout = Some(val.clone()),
            "--out" => out = Some(PathBuf::from(val)),
            _ => {
                eprintln!("frankensim-spike no-cargo-edge: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let Some(mpath) = metadata_path else {
        eprintln!("frankensim-spike no-cargo-edge: --metadata <json> is required");
        return ExitCode::from(EXIT_USAGE);
    };
    let meta_bytes = match fs::read(&mpath) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("frankensim-spike no-cargo-edge: {}: {e}", mpath.display());
            return ExitCode::from(EXIT_IO);
        }
    };
    let metadata: Json = match serde_json::from_slice(&meta_bytes) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("frankensim-spike no-cargo-edge: {}: {e}", mpath.display());
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let meta_hits = match count_metadata_frankensim_packages(&metadata, checkout.as_deref()) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("frankensim-spike no-cargo-edge: {e}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let manifest_hits = match scan_frr_manifests_for_frankensim(&repo) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("frankensim-spike no-cargo-edge: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let total_packages = metadata
        .get("packages")
        .and_then(Json::as_array)
        .map_or(0, Vec::len);
    let payload = json!({
        "check": "frankensim-spike/no-cargo-edge",
        "workspace_packages_scanned": total_packages,
        "frankensim_metadata_count": meta_hits.len(),
        "frankensim_metadata_packages": meta_hits,
        "manifest_edge_count": manifest_hits.len(),
        "manifest_edges": manifest_hits,
        "ok": meta_hits.is_empty() && manifest_hits.is_empty(),
    });
    if let Err(e) = write_or_print(out.as_deref(), &payload) {
        eprintln!("frankensim-spike no-cargo-edge: {e}");
        return ExitCode::from(EXIT_IO);
    }
    if meta_hits.is_empty() && manifest_hits.is_empty() {
        ExitCode::from(EXIT_OK)
    } else {
        ExitCode::from(EXIT_VIOLATIONS)
    }
}

fn cli_steps_digest(args: &[String]) -> ExitCode {
    let mut receipt_path: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(val) = it.next() else {
            eprintln!("frankensim-spike steps-digest: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--receipt" => receipt_path = Some(PathBuf::from(val)),
            _ => {
                eprintln!("frankensim-spike steps-digest: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let Some(path) = receipt_path else {
        eprintln!("frankensim-spike steps-digest: --receipt <json> is required");
        return ExitCode::from(EXIT_USAGE);
    };
    let text = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("frankensim-spike steps-digest: {}: {e}", path.display());
            return ExitCode::from(EXIT_IO);
        }
    };
    let receipt: ToolRunReceipt = match serde_json::from_str(&text) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("frankensim-spike steps-digest: {}: {e}", path.display());
            return ExitCode::from(EXIT_USAGE);
        }
    };
    println!("{}", steps_receipt_digest(&receipt));
    ExitCode::from(EXIT_OK)
}

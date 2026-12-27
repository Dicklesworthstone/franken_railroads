//! The GATE-EPI-7 claim-lint driver (BD-0021.2): the week-one case `claim_lint`, and the CLI
//! `frr-harness claim-lint` that the case and `e2e/m0_claim_lint.sh` run.
//!
//! `scan` walks the rendered receipts and gate records under `docs/delivery/`, the registry text that
//! renders into actor envelopes (`registries/refusals.toml`, `registries/verbs.toml`), the generated
//! schemas under `schemas/` and the generated refusal docs, and lints every line carrying a
//! "reconcile"-stem word against `registries/claim_lint_allowlist.toml` (frr_claim::lint). Each
//! occurrence's location is `path#anchor` (anchor scheme in the allowlist's ADR). `case` evaluates one
//! case of the planted fixture bundle `fixtures/claim_lint/cases.json`.

use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};

use frr_claim::lint::{
    Allowlist, ClaimLintView, GuaranteeRendering, LintFinding, PartnerBinding, ResolvedView,
    TextContext, lint_claim, lint_equal_values, lint_guarantee, lint_text, reconcile_stems,
};
use frr_claim::scope::GuaranteeKind;
use frr_core::Blake3;
use frr_core::gauge_wire::{ClaimType, PublicLeg};
use frr_core::lane::PartnerId;
use serde_json::{Value, json};

/// The allowlist the scan reads.
pub const ALLOWLIST_REL: &str = "registries/claim_lint_allowlist.toml";
/// The lint version recorded in every report (the BDX-0019 hand-off).
pub const LINT_VERSION: &str = "frr-claim::lint/1";
/// The week-one check id of the `M0.standing.GATE-EPI-7` criterion.
pub const CLAIM_LINT_CHECK_ID: &str = "claim_lint";

/// Directories scanned recursively, with the file extension each holds.
const SCAN_DIRS: [(&str, &str); 3] = [
    ("docs/delivery/receipts", "json"),
    ("docs/delivery/gates", "md"),
    ("schemas", "json"),
];
/// Single files scanned.
const SCAN_FILES: [&str; 4] = [
    "registries/refusals.toml",
    "registries/verbs.toml",
    "docs/refusals.md",
    "docs/refusals_exit_table.md",
];

/// Best-effort listing for partial checkouts. Verification always uses the
/// fallible walk below, never a partial result.
pub fn scan_scope(repo: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    let _ = collect_paths(repo, false, &mut paths);
    paths.sort();
    paths
}

fn collect_paths(repo: &Path, required: bool, out: &mut Vec<String>) -> Result<(), String> {
    for file in SCAN_FILES {
        let path = repo.join(file);
        if !required && !path.exists() {
            continue;
        }
        if path.is_symlink() || !path.is_file() {
            return Err(format!("not a regular lint input: {file}"));
        }
        out.push(file.to_owned());
    }
    for (dir, ext) in SCAN_DIRS {
        if required || repo.join(dir).exists() {
            walk(repo, &repo.join(dir), ext, out)?;
        }
    }
    Ok(())
}

fn walk(repo: &Path, dir: &Path, ext: &str, out: &mut Vec<String>) -> Result<(), String> {
    let failure = |err| format!("{}: {err}", dir.display());
    if dir.is_symlink() {
        return Err(format!("linked lint directory: {}", dir.display()));
    }
    for entry in fs::read_dir(dir).map_err(failure)? {
        let entry = entry.map_err(failure)?;
        let p = entry.path();
        let kind = entry.file_type().map_err(failure)?;
        if kind.is_symlink() {
            return Err(format!("linked lint input: {}", p.display()));
        }
        if kind.is_dir() {
            walk(repo, &p, ext, out)?;
        } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
            if !kind.is_file() {
                return Err(format!("not a regular lint input: {}", p.display()));
            }
            let rel = p.strip_prefix(repo).map_err(|e| e.to_string())?;
            out.push(
                rel.to_str()
                    .ok_or("non-UTF-8 lint path")?
                    .replace('\\', "/"),
            );
        }
    }
    Ok(())
}

fn slug(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() {
                Some(c)
            } else if c == ' ' || c == '-' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

/// JSON escapes can split a word or encode the whitespace preceding it.
/// Decode each string once, keeping the original line boundaries and keys
/// (including duplicate keys) for the scan and its occurrence count.
fn json_wording(line: &str) -> Cow<'_, str> {
    if !line.contains('\\') {
        return Cow::Borrowed(line);
    }
    let mut text = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        let mut strings = serde_json::Deserializer::from_str(rest).into_iter::<String>();
        let Some(Ok(value)) = strings.next() else {
            // Keep scanning the raw remainder for malformed input.
            break;
        };
        text.push('"');
        text.push_str(&value);
        text.push('"');
        rest = &rest[strings.byte_offset()..];
    }
    text.push_str(rest);
    Cow::Owned(text)
}

/// Each line of `text` that carries a reconcile-stem word, with its anchor.
pub fn occurrences(path: &str, text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if path.ends_with(".json") {
        let id = serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|v| v["$id"].as_str().map(str::to_owned))
            .unwrap_or_default();
        // CV-7 receipts usually have no $id. A bare fragment would allow
        // every line, including new wording, at that path. Bind each use to
        // the indexed bytes and its physical line. Reserve this namespace
        // so an input $id cannot impersonate an earlier filing.
        let by_content = path.starts_with("docs/delivery/receipts/")
            && (id.is_empty() || id.starts_with("sha256:"));
        let mut digest = None;
        for (index, line) in text.lines().map(json_wording).enumerate() {
            if reconcile_stems(&line).is_empty() {
                continue;
            }
            let location = if by_content {
                let sha =
                    digest.get_or_insert_with(|| crate::criteria::sha256_hex(text.as_bytes()));
                format!("{path}#sha256:{sha}:L{}", index + 1)
            } else {
                format!("{path}#{id}")
            };
            out.push((location, line.into_owned()));
        }
        return out;
    }
    let (mut table, mut key, mut heading) = (String::new(), String::new(), String::new());
    for line in text.lines() {
        let t = line.trim();
        if path.ends_with(".toml") {
            if let Some(name) = t
                .strip_prefix("[[")
                .and_then(|r| r.strip_suffix("]]"))
                .or_else(|| t.strip_prefix('[').and_then(|r| r.strip_suffix(']')))
            {
                table = name.to_owned();
                key.clear();
            } else if let Some((k, v)) = t.split_once('=')
                && matches!(k.trim(), "code" | "name" | "id" | "marker" | "key")
            {
                key = format!("{}={}", k.trim(), v.trim().trim_matches('"'));
            }
        } else if t.starts_with('#') {
            heading = slug(t);
        }
        if reconcile_stems(line).is_empty() {
            continue;
        }
        let anchor = if path.ends_with(".toml") {
            format!("{table}.{key}")
        } else if t.starts_with('|') {
            t.split('|').nth(1).unwrap_or("").trim().to_owned()
        } else {
            heading.clone()
        };
        out.push((format!("{path}#{anchor}"), line.to_owned()));
    }
    out
}

/// What a scan found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReport {
    pub files: usize,
    pub occurrences: usize,
    pub findings: Vec<LintFinding>,
    /// Allowlist rows that cover no occurrence (stale rows; reported, not failing).
    pub unused_rows: Vec<String>,
    pub allowlist_sha256: String,
}

impl ScanReport {
    pub fn to_json(&self) -> Value {
        json!({
            "lint": LINT_VERSION,
            "check": CLAIM_LINT_CHECK_ID,
            "allowlist": ALLOWLIST_REL,
            "allowlist_sha256": self.allowlist_sha256,
            "files_scanned": self.files,
            "occurrences": self.occurrences,
            "findings": self.findings.len(),
            "details": serde_json::to_value(&self.findings).unwrap_or(Value::Null),
            "unused_rows": self.unused_rows,
        })
    }
}

/// Load the allowlist (TOML) from the repository.
pub fn load_allowlist(repo: &Path) -> Result<(Allowlist, String), String> {
    let text = fs::read_to_string(repo.join(ALLOWLIST_REL))
        .map_err(|e| format!("{ALLOWLIST_REL}: {e}"))?;
    let allow: Allowlist = toml::from_str(&text).map_err(|e| format!("{ALLOWLIST_REL}: {e}"))?;
    Ok((allow, crate::criteria::sha256_hex(text.as_bytes())))
}

/// Lint every occurrence in the scan scope.
pub fn scan(repo: &Path) -> Result<ScanReport, String> {
    scan_inputs(repo, false)
}

fn scan_inputs(repo: &Path, required: bool) -> Result<ScanReport, String> {
    let (allow, digest) = load_allowlist(repo)?;
    let mut files = Vec::new();
    collect_paths(repo, required, &mut files)?;
    files.sort();
    let (mut occ, mut findings) = (0, Vec::new());
    let mut covered = std::collections::BTreeSet::new();
    for f in &files {
        let text = fs::read_to_string(repo.join(f)).map_err(|e| format!("{f}: {e}"))?;
        for (location, line) in occurrences(f, &text) {
            occ += 1;
            covered.insert(location.clone());
            let ctx = TextContext {
                location,
                attached_to_claim: true,
                public_support: true,
                resolved: None,
                verified_partner: false,
            };
            findings.extend(lint_text(&ctx, &line, &allow));
        }
    }
    findings.sort();
    let unused_rows = allow
        .row
        .iter()
        .filter(|r| !covered.contains(&r.location))
        .map(|r| r.location.clone())
        .collect();
    Ok(ScanReport {
        files: files.len(),
        occurrences: occ,
        findings,
        unused_rows,
        allowlist_sha256: digest,
    })
}

// ---------- the planted fixture bundle ----------

fn claim_type(v: &Value) -> Result<Option<ClaimType>, String> {
    let Some(s) = v.as_str() else { return Ok(None) };
    Ok(Some(match s {
        "known_answer" => ClaimType::KnownAnswer,
        "parity" => ClaimType::Parity,
        "performance" => ClaimType::Performance,
        "holdout" => ClaimType::ValidatedScoped(PublicLeg::Holdout),
        "prospective" => ClaimType::ValidatedScoped(PublicLeg::Prospective),
        other => match other
            .strip_prefix("reconciliation:")
            .and_then(|p| p.parse::<u32>().ok())
        {
            Some(p) => ClaimType::Reconciliation {
                partner: PartnerId::new(p),
            },
            None => return Err(format!("unknown claim type `{other}`")),
        },
    }))
}

fn binding(v: &Value) -> Option<PartnerBinding> {
    Some(PartnerBinding {
        partner: PartnerId::new(u32::try_from(v["partner"].as_u64()?).ok()?),
        agreement_revision: u32::try_from(v["agreement_revision"].as_u64()?).ok()?,
    })
}

fn population(v: &Value) -> Blake3 {
    Blake3::hash(v.as_str().unwrap_or("").as_bytes())
}

fn guarantee_kind(v: &Value) -> Result<GuaranteeKind, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("guarantee kind: {e}"))
}

fn rendering(v: &Value) -> Result<GuaranteeRendering, String> {
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    Ok(GuaranteeRendering {
        location: v["location"].as_str().unwrap_or("").to_owned(),
        kind: guarantee_kind(&v["kind"])?,
        text: v["text"].as_str().unwrap_or("").to_owned(),
        qualifier_named: v["qualifier_named"].as_bool().unwrap_or(true),
        sensitivity_domain: b("sensitivity_domain"),
        witness: b("witness"),
        bounds_only: b("bounds_only"),
        point_shown: b("point_shown"),
    })
}

/// Run one case of the bundle.
pub fn run_case(case: &Value) -> Result<Vec<LintFinding>, String> {
    Ok(match case["kind"].as_str() {
        Some("claim") => {
            let c = &case["claim"];
            let r = &case["resolved"];
            let view = ClaimLintView {
                location: c["location"].as_str().unwrap_or("").to_owned(),
                partner_scope: binding(&c["partner_scope"]),
                display_kind: claim_type(&c["display"])?,
                population: population(&c["population"]),
            };
            let resolved = ResolvedView {
                kind: claim_type(&r["kind"])?,
                binding: binding(&r["binding"]),
                population: population(&r["population"]),
            };
            lint_claim(&view, &resolved)
        }
        Some("text") => {
            let c = &case["context"];
            let ctx = TextContext {
                location: c["location"].as_str().unwrap_or("").to_owned(),
                attached_to_claim: c["attached_to_claim"].as_bool().unwrap_or(true),
                public_support: c["public_support"].as_bool().unwrap_or(true),
                resolved: claim_type(&c["resolved"])?,
                verified_partner: c["verified_partner"].as_bool().unwrap_or(false),
            };
            let allow: Allowlist =
                serde_json::from_value(json!({"row": case["allowlist"].clone()}))
                    .map_err(|e| format!("allowlist: {e}"))?;
            lint_text(&ctx, case["text"].as_str().unwrap_or(""), &allow)
        }
        Some("guarantee") => lint_guarantee(&rendering(&case["rendering"])?),
        Some("equal_values") => lint_equal_values(&rendering(&case["a"])?, &rendering(&case["b"])?),
        other => return Err(format!("unknown case kind {other:?}")),
    })
}

fn case_report(id: &str, findings: &[LintFinding]) -> Value {
    json!({
        "case": id,
        "findings": findings.len(),
        "rule": findings.first().map(|f| serde_json::to_value(f.rule).unwrap_or(Value::Null)),
        "relabel": findings.first().map(|f| f.relabel.clone()),
        "details": serde_json::to_value(findings).unwrap_or(Value::Null),
    })
}

/// Run the existing integrity case with its live inventory and potency controls.
/// A missing root is an incomplete checkout, never a smaller clean scan.
fn required(repo: &Path) -> Result<Value, String> {
    use crate::criteria::{CLAIM_LINT_CRITERION_KEY, CRITERIA_REL_PATH, CriterionInventory};
    let inventory = CriterionInventory::load_from_path(&repo.join(CRITERIA_REL_PATH))
        .map_err(|e| e.to_string())?;
    if !crate::week1::claim_lint_live(&inventory) {
        return Err(format!(
            "{CLAIM_LINT_CRITERION_KEY} is not registered as a present check"
        ));
    }
    let mut report = scan_inputs(repo, true)?.to_json();
    let bytes = fs::read(repo.join("fixtures/claim_lint/cases.json")).map_err(|e| e.to_string())?;
    let bundle: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut controls = Vec::new();
    for case in bundle["cases"].as_array().ok_or("missing lint controls")? {
        let id = case["id"].as_str().ok_or("missing lint control id")?;
        let result = case_report(id, &run_case(case)?);
        let expect = case["expect"]
            .as_object()
            .ok_or("missing expected finding")?;
        if expect.is_empty() || expect.iter().any(|(k, v)| result[k] != *v) {
            return Err(format!("claim-lint control {id} failed: {result}"));
        }
        controls.push(id);
    }
    report["criterion"] = json!(CLAIM_LINT_CRITERION_KEY);
    report["controls"] = json!(controls);
    report["manifest_sha256"] = json!(crate::criteria::sha256_hex(&bytes));
    Ok(report)
}

const CLI_HELP: &str = "\
frr-harness claim-lint required                         verify the live GATE-EPI-7 case and controls
frr-harness claim-lint scan [--repo DIR] [--out FILE]   lint the repository (exit 0 clean, 2 findings, 3 fault)
frr-harness claim-lint case <bundle.json> <case-id> --out FILE
frr-harness claim-lint manifest <bundle.json> --out FILE
";

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn write_out(out: Option<String>, v: &Value) -> Result<String, String> {
    let text = format!("{}\n", serde_json::to_string_pretty(v).unwrap_or_default());
    if let Some(p) = out {
        fs::write(&p, &text).map_err(|e| format!("{p}: {e}"))?;
    }
    Ok(text)
}

/// `frr-harness claim-lint ...`: (exit, stdout, stderr).
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let fault = |m: String| (3, String::new(), format!("[frr-harness] claim-lint: {m}\n"));
    match args.first().map(String::as_str) {
        Some("required") if args.len() == 1 => match required(Path::new(".")) {
            Ok(v) => (
                if v["findings"] == 0 { 0 } else { 2 },
                format!("{v}\n"),
                String::new(),
            ),
            Err(e) => fault(e),
        },
        Some("scan") => {
            let repo = PathBuf::from(flag(args, "--repo").unwrap_or_else(|| ".".into()));
            match scan(&repo) {
                Ok(r) => match write_out(flag(args, "--out"), &r.to_json()) {
                    Ok(text) => (
                        if r.findings.is_empty() { 0 } else { 2 },
                        text,
                        String::new(),
                    ),
                    Err(e) => fault(e),
                },
                Err(e) => fault(e),
            }
        }
        Some("case") if args.len() >= 3 => {
            let text = match fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => return fault(format!("{}: {e}", args[1])),
            };
            let bundle: Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(e) => return fault(format!("{}: {e}", args[1])),
            };
            let Some(case) = bundle["cases"]
                .as_array()
                .and_then(|cs| cs.iter().find(|c| c["id"] == args[2].as_str()))
            else {
                return fault(format!("no case `{}`", args[2]));
            };
            match run_case(case)
                .and_then(|f| write_out(flag(args, "--out"), &case_report(&args[2], &f)))
            {
                Ok(text) => (0, text, String::new()),
                Err(e) => fault(e),
            }
        }
        Some("manifest") if args.len() >= 2 => match fs::read(&args[1]) {
            Ok(bytes) => {
                let ids: Vec<Value> = serde_json::from_slice::<Value>(&bytes)
                    .ok()
                    .and_then(|v| {
                        v["cases"]
                            .as_array()
                            .map(|cs| cs.iter().map(|c| c["id"].clone()).collect())
                    })
                    .unwrap_or_default();
                let v = json!({"bundle": args[1], "manifest_digest": crate::criteria::sha256_hex(&bytes), "cases": ids});
                match write_out(flag(args, "--out"), &v) {
                    Ok(text) => (0, text, String::new()),
                    Err(e) => fault(e),
                }
            }
            Err(e) => fault(format!("{}: {e}", args[1])),
        },
        _ => (4, CLI_HELP.into(), String::new()),
    }
}

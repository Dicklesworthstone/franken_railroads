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
use std::path::Path;

use frr_claim::lint::{
    Allowlist, ClaimLintView, GuaranteeRendering, LintFinding, PartnerBinding, ResolvedView,
    TextContext, lint_claim, lint_equal_values, lint_guarantee, lint_text, reconcile_stems,
};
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

/// Single files are pinned individually. The remaining roots are trees
/// filtered by extension. Keep all paths relative so anchors are portable.
const FILES: [&str; 4] = [
    "registries/refusals.toml",
    "registries/verbs.toml",
    "docs/refusals.md",
    "docs/refusals_exit_table.md",
];
const TREES: [(&str, &str); 3] = [
    ("docs/delivery/receipts", "json"),
    ("docs/delivery/gates", "md"),
    ("schemas", "json"),
];

/// Best-effort inventory for partial checkouts. Verification propagates every error.
pub fn scan_scope(repo: &Path) -> Vec<String> {
    paths(repo, false).unwrap_or_default()
}

fn paths(repo: &Path, required: bool) -> Result<Vec<String>, String> {
    let present = |p: &str| required || repo.join(p).exists();
    let mut files = Vec::from(FILES.map(str::to_owned));
    files.retain(|p| present(p));
    for (root, ext) in TREES.into_iter().filter(|(p, _)| present(p)) {
        let mut dirs = vec![root.to_owned()];
        while let Some(name) = dirs.pop() {
            let dir = repo.join(&name);
            if dir.is_symlink() {
                return Err(format!("linked lint directory: {name}"));
            }
            let fail = |e| format!("{name}: {e}");
            for entry in fs::read_dir(dir).map_err(fail)? {
                let item = entry.map_err(fail)?;
                let kind = item.file_type().map_err(fail)?;
                let leaf = item.file_name();
                let leaf = leaf.to_str().ok_or("non-UTF-8 lint path")?;
                let path = format!("{name}/{leaf}");
                if kind.is_symlink() {
                    return Err(format!("linked lint input: {path}"));
                }
                if kind.is_dir() {
                    dirs.push(path);
                } else if Path::new(leaf).extension().is_some_and(|x| x == ext) {
                    files.push(path);
                }
            }
        }
    }
    for file in &files {
        let path = repo.join(file);
        if path.is_symlink() || !path.is_file() {
            return Err(format!("not a regular lint input: {file}"));
        }
    }
    files.sort();
    Ok(files)
}

/// JSON escapes can split a word or encode the whitespace preceding it.
/// Decode each string once, keeping the original line boundaries and keys
/// (including duplicate keys) for the scan and its occurrence count.
fn wording(line: &str, json: bool) -> Cow<'_, str> {
    if !json || !line.contains('\\') {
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

/// Preserve physical line identity and the ADR's heading, table and JSON anchors.
pub fn occurrences(path: &str, text: &str) -> Vec<(String, String)> {
    let json = path.ends_with(".json");
    let toml = path.ends_with(".toml");
    let mut id = if toml { ".".to_owned() } else { String::new() };
    if json && let Ok(doc) = serde_json::from_str::<Value>(text) {
        id = doc["$id"].as_str().unwrap_or_default().to_owned();
    }
    // Don't let an input $id impersonate a previously indexed receipt.
    let receipt =
        path.starts_with("docs/delivery/receipts/") && (id.is_empty() || id.starts_with("sha256:"));
    let mut digest = None;
    let mut table = "";
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let t = line.trim();
        if toml {
            if let Some(name) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                table = name.trim_matches(['[', ']']);
                id = format!("{table}.");
            } else if let Some((k, v)) = t.split_once('=')
                && matches!(k.trim(), "code" | "name" | "id" | "marker" | "key")
            {
                id = format!("{table}.{}={}", k.trim(), v.trim().trim_matches('"'));
            }
        } else if !json && t.starts_with('#') {
            id = t
                .trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter(|&c| c.is_alphanumeric() || matches!(c, ' ' | '-'))
                .map(|c| if c == ' ' { '-' } else { c })
                .collect();
        }
        let wording = wording(line, json);
        if reconcile_stems(&wording).is_empty() {
            continue;
        }
        let location = if json && receipt {
            let sha = digest.get_or_insert_with(|| crate::criteria::sha256_hex(text.as_bytes()));
            format!("{path}#sha256:{sha}:L{}", index + 1)
        } else if !json && !toml && t.starts_with('|') {
            format!("{path}#{}", t.split('|').nth(1).unwrap_or("").trim())
        } else {
            format!("{path}#{id}")
        };
        out.push((location, wording.into_owned()));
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
            "details": self.findings,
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
    let files = paths(repo, required)?;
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
        other => {
            let bad = || format!("unknown claim type `{other}`");
            let id = other.strip_prefix("reconciliation:").ok_or_else(bad)?;
            let partner = PartnerId::new(id.parse().map_err(|_| bad())?);
            ClaimType::Reconciliation { partner }
        }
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

fn rendering(v: &Value) -> Result<GuaranteeRendering, String> {
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    Ok(GuaranteeRendering {
        location: v["location"].as_str().unwrap_or("").to_owned(),
        kind: serde_json::from_value(v["kind"].clone())
            .map_err(|e| format!("guarantee kind: {e}"))?,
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
        "rule": findings.first().map(|f| f.rule),
        "relabel": findings.first().map(|f| &f.relabel),
        "details": findings,
    })
}

fn bundle(path: &Path) -> Result<(Vec<Value>, String), String> {
    #[derive(serde::Deserialize)]
    struct Bundle {
        cases: Vec<Value>,
    }
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let Bundle { cases } =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((cases, crate::criteria::sha256_hex(&bytes)))
}

/// Fail closed on changes to the registered controls as well as missing roots.
fn required(repo: &Path) -> Result<Value, String> {
    use crate::criteria::{CLAIM_LINT_CRITERION_KEY as KEY, CRITERIA_REL_PATH, CriterionInventory};
    let inventory = CriterionInventory::load_from_path(&repo.join(CRITERIA_REL_PATH))
        .map_err(|e| e.to_string())?;
    if !crate::week1::claim_lint_live(&inventory) {
        return Err(format!("{KEY} is not registered as a present check"));
    }
    let mut report = scan_inputs(repo, true)?.to_json();
    let (cases, digest) = bundle(&repo.join("fixtures/claim_lint/cases.json"))?;
    let controls = [
        "case1", "case2", "case3", "case6", "case7", "case8", "case10", "case11",
    ];
    let ids = cases.iter().map(|c| c["id"].as_str());
    if ids.ne(controls.map(Some)) {
        return Err("unexpected claim-lint control roster".into());
    }
    for (case, id) in cases.iter().zip(controls) {
        let result = case_report(id, &run_case(case)?);
        let expect = case["expect"]
            .as_object()
            .ok_or("missing expected finding")?;
        if expect.is_empty() || expect.iter().any(|(k, v)| result.get(k) != Some(v)) {
            return Err(format!("claim-lint control {id} failed: {result}"));
        }
    }
    report["criterion"] = json!(KEY);
    report["controls"] = json!(controls);
    report["manifest_sha256"] = json!(digest);
    Ok(report)
}

const CLI_HELP: &str = "\
frr-harness claim-lint required                         verify the live GATE-EPI-7 case and controls
frr-harness claim-lint scan [--repo DIR] [--out FILE]   lint the repository (exit 0 clean, 2 findings, 3 fault)
frr-harness claim-lint case <bundle.json> <case-id> --out FILE
frr-harness claim-lint manifest <bundle.json> --out FILE
";

fn execute(args: &[String]) -> Result<(i32, String), String> {
    let flag = |name: &str| {
        args.windows(2)
            .find_map(|w| (w[0] == name).then_some(w[1].as_str()))
    };
    let cmd = args.first().map_or("", String::as_str);
    let report = match cmd {
        "required" if args.len() == 1 => required(Path::new("."))?,
        "scan" => scan(Path::new(flag("--repo").unwrap_or(".")))?.to_json(),
        "case" if args.len() >= 3 => {
            let (cases, _) = bundle(Path::new(&args[1]))?;
            let id = args[2].as_str();
            let case = cases
                .iter()
                .find(|c| c["id"] == id)
                .ok_or_else(|| format!("no case `{id}`"))?;
            case_report(id, &run_case(case)?)
        }
        "manifest" if args.len() >= 2 => {
            let (cases, digest) = bundle(Path::new(&args[1]))?;
            let ids: Vec<_> = cases.iter().map(|c| &c["id"]).collect();
            json!({"bundle":args[1], "manifest_digest":digest, "cases":ids})
        }
        _ => return Ok((4, CLI_HELP.into())),
    };
    let blocked = matches!(cmd, "scan" | "required") && report["findings"] != 0;
    let text = if cmd == "required" {
        format!("{report}\n")
    } else {
        format!("{report:#}\n")
    };
    if let Some(path) = flag("--out") {
        fs::write(path, &text).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok((if blocked { 2 } else { 0 }, text))
}

/// `frr-harness claim-lint ...`: (exit, stdout, stderr).
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    match execute(args) {
        Ok((code, text)) => (code, text, String::new()),
        Err(e) => (3, String::new(), format!("[frr-harness] claim-lint: {e}\n")),
    }
}

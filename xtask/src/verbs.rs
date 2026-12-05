//! `cargo xtask verbs-report` (BD-0052; name HYPOTHESIS) and the `verbs` validator of
//! `registry-check`: the I/O half of `frr-verbs`, which is a pure crate.
//!
//! `cargo xtask verbs-report --registry <path> [--refusals <toml>] [--criteria <toml>]
//!  [--check-schemas <dir>] [--write-schemas <dir>] [--planted <dir>] --report <out.json>`
//! loads and validates a verb registry and writes one JSON report for the e2e predicates (CV-8).
//! Exit 0 when the report is written (its fields carry the verdict), 2 usage, 5 I/O.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use frr_verbs::registry::{self, RefusalTable, Registry, RegistryError, SubjectTable};
use frr_verbs::schema;
use frr_verbs::seeds;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::registry::Violation;

const REFUSALS: &str = "registries/refusals.toml";
const CRITERIA: &str = "crates/frr-harness/data/criteria.toml";

fn count(errors: &[RegistryError], kinds: &[&str]) -> usize {
    errors.iter().filter(|e| kinds.contains(&e.kind())).count()
}

fn errors_of(
    reg: &Registry,
    refusals: &RefusalTable,
    subjects: &SubjectTable,
) -> Vec<RegistryError> {
    let mut e = reg.validate();
    e.extend(reg.validate_links(refusals, subjects));
    e.sort();
    e
}

fn tables(
    repo: &Path,
    refusals: Option<&str>,
    criteria: Option<&str>,
) -> Result<(RefusalTable, SubjectTable), String> {
    let read =
        |p: PathBuf| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()));
    let r = registry::load_refusal_table(&read(
        refusals.map_or_else(|| repo.join(REFUSALS), PathBuf::from),
    )?)?;
    let s = registry::load_subject_table(&read(
        criteria.map_or_else(|| repo.join(CRITERIA), PathBuf::from),
    )?)?;
    Ok((r, s))
}

/// Every file under `dir`, as relative path → text.
pub fn read_tree(dir: &Path) -> BTreeMap<String, String> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else if let (Ok(rel), Ok(text)) = (p.strip_prefix(base), std::fs::read_to_string(&p))
            {
                out.insert(rel.to_string_lossy().replace('\\', "/"), text);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

fn planted(dir: &Path, refusals: &RefusalTable, subjects: &SubjectTable) -> Result<Value, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    let mut rows = Vec::new();
    for p in paths {
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let expect = text
            .lines()
            .find_map(|l| l.strip_prefix("# expect: "))
            .unwrap_or("")
            .trim()
            .to_owned();
        let errors = match Registry::parse(&text) {
            Ok(reg) => errors_of(&reg, refusals, subjects),
            Err(e) => vec![e],
        };
        let refused = !expect.is_empty() && errors.iter().any(|e| e.kind() == expect);
        rows.push(json!({
            "fixture": p.file_name().map(|n| n.to_string_lossy().into_owned()),
            "expect": expect,
            "refused": refused,
            "errors": errors.iter().map(RegistryError::kind).collect::<Vec<_>>(),
        }));
    }
    let refused = rows.iter().filter(|r| r["refused"] == json!(true)).count();
    Ok(json!({"planted_total": rows.len(), "planted_refused": refused, "planted": rows}))
}

fn report(opt: &BTreeMap<&str, String>) -> Result<Value, (u8, String)> {
    let repo = Path::new(".");
    let (refusals, subjects) = tables(
        repo,
        opt.get("--refusals").map(String::as_str),
        opt.get("--criteria").map(String::as_str),
    )
    .map_err(|e| (5, e))?;
    let mut out = json!({"schema": "frr.verbs-report/1"});
    if let Some(dir) = opt.get("--planted") {
        let v = planted(Path::new(dir), &refusals, &subjects).map_err(|e| (5, e))?;
        for (k, x) in v.as_object().expect("object") {
            out[k] = x.clone();
        }
    }
    let Some(path) = opt.get("--registry") else {
        return Ok(out);
    };
    let text = std::fs::read_to_string(path).map_err(|e| (5, format!("{path}: {e}")))?;
    let (errors, reg) = match Registry::parse(&text) {
        Ok(reg) => (errors_of(&reg, &refusals, &subjects), Some(reg)),
        Err(e) => (vec![e], None),
    };
    let clusters = reg
        .as_ref()
        .map(Registry::cluster_counts)
        .unwrap_or_default();
    let over_cap: Vec<&String> = clusters
        .iter()
        .filter(|(_, n)| **n > registry::MAX_CLUSTER)
        .map(|(c, _)| c)
        .collect();
    out["registry"] = json!(path);
    out["verbs"] = json!(reg.as_ref().map_or(0, |r| r.verbs.len()));
    out["clusters"] = json!(clusters);
    out["max_cluster"] = json!(clusters.values().copied().max().unwrap_or(0));
    out["over_cap"] = json!(over_cap);
    out["errors"] = json!(errors.len());
    out["error_list"] = json!(
        errors
            .iter()
            .map(|e| json!({"kind": e.kind(), "detail": e.to_string()}))
            .collect::<Vec<_>>()
    );
    out["unregistered_refusals"] = json!(count(
        &errors,
        &["UnregisteredRefusal", "RefusalExitMismatch"]
    ));
    out["dangling_capabilities"] = json!(count(&errors, &["UnknownCapability"]));
    out["collisions_cli"] = json!(count(&errors, &["CliCollision"]));
    out["collisions_mcp"] = json!(count(&errors, &["McpCollision"]));
    out["admin_in_mcp"] = json!(count(&errors, &["AdminInMcp"]));
    out["growable_without_budget"] = json!(count(&errors, &["GrowableWithoutBudget"]));
    out["paging_without_limits"] = json!(count(&errors, &["PagingWithoutLimits"]));
    out["owner_rows_unlabelled"] = json!(count(&errors, &["UnlabelledOwnerRow"]));
    out["consolidation_dangling"] = json!(count(
        &errors,
        &["DanglingConsolidation", "ConsolidationIsVerb"]
    ));
    out["not_cab_present"] = json!(count(&errors, &["NotACabVerb"]));
    if let Some(reg) = &reg {
        let files = schema::generate(reg);
        out["flags_not_const"] = json!(schema::flags_not_const(&files).len());
        out["schema_files"] = json!(files.len());
        if let Some(dir) = opt.get("--write-schemas") {
            for (rel, text) in &files {
                let p = Path::new(dir).join(rel);
                if let Some(parent) = p.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| (5, format!("{}: {e}", parent.display())))?;
                }
                std::fs::write(&p, text).map_err(|e| (5, format!("{}: {e}", p.display())))?;
            }
        }
        if let Some(dir) = opt.get("--check-schemas") {
            let diff = schema::check_schemas(reg, &read_tree(Path::new(dir)));
            out["schemas_diff_files"] = json!(diff.len());
            out["schemas_diff"] = json!(diff);
        }
    }
    Ok(out)
}

/// The `verbs-report` subcommand.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt: BTreeMap<&str, String> = BTreeMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let key = match a.as_str() {
            "--registry" | "--refusals" | "--criteria" | "--check-schemas" | "--write-schemas"
            | "--planted" | "--report" => a.as_str(),
            _ => {
                eprintln!("verbs-report: unknown argument {a:?}");
                return ExitCode::from(2);
            }
        };
        let Some(v) = it.next() else {
            eprintln!("verbs-report: {key} needs a value");
            return ExitCode::from(2);
        };
        opt.insert(key, v.clone());
    }
    let Some(report_path) = opt.get("--report").cloned() else {
        eprintln!("verbs-report: --report is required");
        return ExitCode::from(2);
    };
    match report(&opt) {
        Ok(v) => {
            let text = serde_json::to_string_pretty(&v).expect("report serializes") + "\n";
            if let Err(e) = std::fs::write(&report_path, text) {
                eprintln!("verbs-report: {report_path}: {e}");
                return ExitCode::from(5);
            }
            ExitCode::SUCCESS
        }
        Err((code, msg)) => {
            eprintln!("verbs-report: {msg}");
            ExitCode::from(code)
        }
    }
}

/// `registry-check` validator `verbs`: the file parses and every frr-verbs rule holds.
/// `cargo xtask licence-resolution <fixture> [--repo <dir>] [--out <json>]` (BD-0064): every case of the known-answer table
/// through `frr_verbs::seeds::run_fixture`, the same resolver the `licence_resolution_known_answers` test
/// runs. The report carries each outcome, the mismatch count and the table's sha256 (published for
/// BD-0137). Exit 0 when every case matches, 3 when any does not, 2 on usage, 5 on I/O.
pub fn licence_resolution(args: &[String]) -> ExitCode {
    let usage = || {
        eprintln!("usage: cargo xtask licence-resolution <fixture> [--repo <dir>] [--out <json>]");
        ExitCode::from(2)
    };
    let Some((fixture, rest)) = args.split_first() else {
        return usage();
    };
    let (mut repo, mut out) = (PathBuf::from("."), None);
    for pair in rest.chunks(2) {
        match pair {
            [flag, v] if flag == "--repo" => repo = PathBuf::from(v),
            [flag, v] if flag == "--out" => out = Some(v),
            _ => return usage(),
        }
    }
    let text = match std::fs::read_to_string(repo.join(fixture)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{fixture}: {e}");
            return ExitCode::from(5);
        }
    };
    let table: seeds::ResolutionFixture = match toml::from_str(&text) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{fixture}: {e}");
            return ExitCode::from(5);
        }
    };
    let outcomes = seeds::run_fixture(&table);
    let mismatches = outcomes.iter().filter(|o| !o.ok()).count();
    let report = json!({
        "check": "licence_resolution",
        "fixture": fixture,
        "fixture_sha256": format!("{:x}", Sha256::digest(text.as_bytes())),
        "cases_total": outcomes.len(),
        "mismatches": mismatches,
        "refused_bytes_sent": outcomes.iter().filter(|o| matches!(o.got, seeds::Resolution::Refuse(_))).map(|o| o.bytes_sent).sum::<usize>(),
        "cases": outcomes,
    });
    let text = format!("{report:#}\n");
    if let Some(p) = out
        && let Err(e) = std::fs::write(p, &text)
    {
        eprintln!("{p}: {e}");
        return ExitCode::from(5);
    }
    print!("{text}");
    eprintln!(
        "licence-resolution: {} case(s), {mismatches} mismatch(es)",
        outcomes.len()
    );
    ExitCode::from(if mismatches == 0 { 0 } else { 3 })
}

/// `registries/licence_positions.toml` (BD-0064): parse, then `frr_verbs::seeds::validate_licence`.
pub fn check_licence_positions(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let text = read_or_report(repo, rel, "licence_positions_schema", out);
    let Some(text) = text else { return 0 };
    match seeds::parse_licence(&text) {
        Ok(reg) => {
            push_seed(rel, seeds::validate_licence(&reg), out);
            reg.row.len()
        }
        Err(e) => {
            push_seed(rel, vec![e], out);
            0
        }
    }
}

/// `registries/policy_matrix.toml` (BD-0064): parse, then `frr_verbs::seeds::validate_matrix`.
pub fn check_policy_matrix(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let text = read_or_report(repo, rel, "policy_matrix_schema", out);
    let Some(text) = text else { return 0 };
    match seeds::parse_matrix(&text) {
        Ok(m) => {
            push_seed(rel, seeds::validate_matrix(&m), out);
            m.cell.len()
        }
        Err(e) => {
            push_seed(rel, vec![e], out);
            0
        }
    }
}

fn read_or_report(
    repo: &Path,
    rel: &str,
    rule: &'static str,
    out: &mut Vec<Violation>,
) -> Option<String> {
    std::fs::read_to_string(repo.join(rel))
        .map_err(|e| {
            out.push(Violation {
                rule,
                path: rel.to_owned(),
                detail: format!("read: {e}"),
            })
        })
        .ok()
}

fn push_seed(rel: &str, found: Vec<seeds::SeedViolation>, out: &mut Vec<Violation>) {
    out.extend(found.into_iter().map(|f| Violation {
        rule: f.rule,
        path: rel.to_owned(),
        detail: match f.row {
            Some(n) => format!("row {n}: {}", f.detail),
            None => f.detail,
        },
    }));
}

pub fn check_registry(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let mut v = |detail: String| {
        out.push(Violation {
            rule: "registry/schema",
            path: rel.to_owned(),
            detail,
        })
    };
    let text = match std::fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            v(format!("read: {e}"));
            return 0;
        }
    };
    let reg = match Registry::parse(&text) {
        Ok(r) => r,
        Err(e) => {
            v(e.to_string());
            return 0;
        }
    };
    // Refusal links always resolve against registries/refusals.toml. Capability links need the
    // BD-0047 inventory, which lives outside registries/: when a registries-only tree lacks it, the
    // capability check is left to frr-verbs test 8 and `verbs-report`, which load it explicitly.
    let refusals = match std::fs::read_to_string(repo.join(REFUSALS))
        .map_err(|e| format!("{REFUSALS}: {e}"))
        .and_then(|t| registry::load_refusal_table(&t))
    {
        Ok(r) => r,
        Err(e) => {
            v(e);
            return reg.verbs.len();
        }
    };
    let subjects = match std::fs::read_to_string(repo.join(CRITERIA)) {
        Ok(t) => match registry::load_subject_table(&t) {
            Ok(s) => Some(s),
            Err(e) => {
                v(e);
                return reg.verbs.len();
            }
        },
        Err(_) => None,
    };
    errors_of(
        &reg,
        &refusals,
        subjects.as_ref().unwrap_or(&SubjectTable::new()),
    )
    .into_iter()
    .filter(|e| subjects.is_some() || e.kind() != "UnknownCapability")
    .for_each(|e| v(e.to_string()));
    reg.verbs.len()
}

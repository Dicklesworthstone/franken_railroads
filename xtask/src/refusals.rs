//! BD-0014: Refusal registry validation (`xtask registry-check registries/refusals.toml`)
//! and deterministic code/table/doc/surface generation (`xtask gen-refusals`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use frr_core::refusal::{
    GeneratedArtifacts, RULE_DUPLICATE_CODE, RULE_DUPLICATE_MEANING, RULE_FAMILY_DIGIT,
    RULE_FORBIDDEN_EXIT, RULE_ONE_EXIT, RULE_PRIVATE_FAMILY, RULE_REPAIR_SCHEMA,
    RULE_TOMBSTONE_REUSE, RefusalRegistry,
};
use serde_json::json;

use crate::registry::{EXIT_IO, EXIT_OK, EXIT_USAGE, EXIT_VIOLATIONS, Violation};

pub const REFUSALS_REL_PATH: &str = "registries/refusals.toml";
pub const CATALOGUE_GEN_REL: &str = "crates/frr-core/src/refusal/catalogue_gen.rs";
pub const EXIT_TABLE_REL: &str = "docs/refusals_exit_table.md";
pub const FAMILY_TABLE_REL: &str = "docs/refusals_family_table.md";
pub const DOC_PAGE_REL: &str = "docs/refusals.md";
pub const SURFACES_REL: &str = "docs/refusals_surfaces.toml";

/// Additional rule names emitted by the `refusals` registry validator.
pub const RULES: [&str; 8] = [
    RULE_ONE_EXIT,
    RULE_DUPLICATE_CODE,
    RULE_DUPLICATE_MEANING,
    RULE_FORBIDDEN_EXIT,
    RULE_TOMBSTONE_REUSE,
    RULE_FAMILY_DIGIT,
    RULE_PRIVATE_FAMILY,
    RULE_REPAIR_SCHEMA,
];

fn artifact_pairs(artifacts: &GeneratedArtifacts) -> [(&'static str, &str); 5] {
    [
        (CATALOGUE_GEN_REL, artifacts.catalogue_rs.as_str()),
        (EXIT_TABLE_REL, artifacts.exit_table_md.as_str()),
        (FAMILY_TABLE_REL, artifacts.family_table_md.as_str()),
        (DOC_PAGE_REL, artifacts.doc_md.as_str()),
        (SURFACES_REL, artifacts.surfaces_toml.as_str()),
    ]
}

/// Validate `registries/refusals.toml` and (when workspace targets exist) check
/// byte-for-byte parity of all five generated files.
pub fn check_refusals(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let text = match fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            out.push(Violation {
                rule: "registry/schema",
                path: rel.to_owned(),
                detail: format!("unreadable: {e}"),
            });
            return 0;
        }
    };
    let reg = match RefusalRegistry::parse_and_validate(&text) {
        Ok(r) => r,
        Err(errs) => {
            for err in errs {
                out.push(Violation {
                    rule: err.rule,
                    path: rel.to_owned(),
                    detail: err.detail,
                });
            }
            return 0;
        }
    };
    let row_count = reg.rows.len();

    let generated = match reg.generate_artifacts() {
        Ok(g) => g,
        Err(err) => {
            out.push(Violation {
                rule: err.rule,
                path: rel.to_owned(),
                detail: err.detail,
            });
            return row_count;
        }
    };

    // Check committed generated artifacts whenever the repo includes workspace code/docs
    // (always true in the real workspace and CI; skipped only in registries-only unit-test copies).
    let has_workspace_targets = repo.join("Cargo.toml").is_file()
        || repo.join("crates").is_dir()
        || repo.join("docs").is_dir();
    if has_workspace_targets {
        for (path_rel, expected) in artifact_pairs(&generated) {
            let full = repo.join(path_rel);
            match fs::read_to_string(&full) {
                Err(e) => out.push(Violation {
                    rule: "registry/parity",
                    path: path_rel.to_owned(),
                    detail: format!("generated from {rel} but unreadable: {e}"),
                }),
                Ok(have) if have != expected => {
                    let (w, h): (Vec<&str>, Vec<&str>) =
                        (expected.lines().collect(), have.lines().collect());
                    let n = (0..w.len().max(h.len()))
                        .find(|&i| w.get(i) != h.get(i))
                        .unwrap_or(0);
                    out.push(Violation {
                        rule: "registry/parity",
                        path: path_rel.to_owned(),
                        detail: format!(
                            "differs from regenerated {rel} at line {}: expected {:?}, found {:?}",
                            n + 1,
                            w.get(n).copied().unwrap_or("<none>"),
                            h.get(n).copied().unwrap_or("<none>")
                        ),
                    });
                }
                Ok(_) => {}
            }
        }
    }

    row_count
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RefusalGenMode {
    Write,
    Check,
    CheckDoc,
    CheckConversionDoc,
}

fn set_gen_mode(slot: &mut Option<RefusalGenMode>, next: RefusalGenMode) -> Result<(), ExitCode> {
    if slot.replace(next).is_some() {
        eprintln!(
            "gen-refusals: specify exactly one of --write, --check, --check-doc, or --check-conversion-doc"
        );
        return Err(ExitCode::from(EXIT_USAGE));
    }
    Ok(())
}

/// `cargo xtask gen-refusals <--write | --check | --check-doc | --check-conversion-doc> [--repo <dir>] [--out <json>]`.
pub fn run(args: &[String]) -> ExitCode {
    let mut mode: Option<RefusalGenMode> = None;
    let mut repo = PathBuf::from(".");
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--write" => {
                if let Err(code) = set_gen_mode(&mut mode, RefusalGenMode::Write) {
                    return code;
                }
                i += 1;
            }
            "--check" => {
                if let Err(code) = set_gen_mode(&mut mode, RefusalGenMode::Check) {
                    return code;
                }
                i += 1;
            }
            "--check-doc" => {
                if let Err(code) = set_gen_mode(&mut mode, RefusalGenMode::CheckDoc) {
                    return code;
                }
                i += 1;
            }
            "--check-conversion-doc" => {
                if let Err(code) = set_gen_mode(&mut mode, RefusalGenMode::CheckConversionDoc) {
                    return code;
                }
                i += 1;
            }
            "--repo" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("gen-refusals: --repo requires a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                repo = PathBuf::from(v);
                i += 2;
            }
            "--out" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("gen-refusals: --out requires a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                out_path = Some(PathBuf::from(v));
                i += 2;
            }
            other => {
                eprintln!("gen-refusals: unknown argument `{other}`");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }

    let Some(mode) = mode else {
        eprintln!(
            "usage: cargo xtask gen-refusals <--write | --check | --check-doc> [--repo <dir>] [--out <json>]"
        );
        return ExitCode::from(EXIT_USAGE);
    };

    match mode {
        RefusalGenMode::Write => run_write(&repo, out_path.as_deref()),
        RefusalGenMode::Check => run_check(&repo, out_path.as_deref()),
        RefusalGenMode::CheckDoc => run_check_doc(&repo, out_path.as_deref()),
        RefusalGenMode::CheckConversionDoc => run_check_conversion_doc(&repo, out_path.as_deref()),
    }
}

fn load_and_generate(repo: &Path) -> Result<(RefusalRegistry, GeneratedArtifacts), (u8, String)> {
    let text = fs::read_to_string(repo.join(REFUSALS_REL_PATH))
        .map_err(|e| (EXIT_IO, format!("cannot read {REFUSALS_REL_PATH}: {e}")))?;
    let reg = RefusalRegistry::parse_and_validate(&text).map_err(|errs| {
        let joined = errs
            .iter()
            .map(|v| format!("[{}] {}", v.rule, v.detail))
            .collect::<Vec<_>>()
            .join("; ");
        (
            EXIT_VIOLATIONS,
            format!("invalid {REFUSALS_REL_PATH}: {joined}"),
        )
    })?;
    let artifacts = reg
        .generate_artifacts()
        .map_err(|e| (EXIT_VIOLATIONS, format!("[{}] {}", e.rule, e.detail)))?;
    Ok((reg, artifacts))
}

fn emit_json(report: &serde_json::Value, out_path: Option<&Path>) -> Result<(), ExitCode> {
    let text = format!("{report:#}\n");
    if let Some(p) = out_path {
        if let Some(parent) = p.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("gen-refusals: cannot create {}: {e}", parent.display());
            return Err(ExitCode::from(EXIT_IO));
        }
        if let Err(e) = fs::write(p, &text) {
            eprintln!("gen-refusals: cannot write {}: {e}", p.display());
            return Err(ExitCode::from(EXIT_IO));
        }
    }
    print!("{text}");
    Ok(())
}

fn run_write(repo: &Path, out_path: Option<&Path>) -> ExitCode {
    let (reg, artifacts) = match load_and_generate(repo) {
        Ok(x) => x,
        Err((code, msg)) => {
            eprintln!("gen-refusals: {msg}");
            return ExitCode::from(code);
        }
    };
    let mut written = Vec::new();
    for (rel, body) in artifact_pairs(&artifacts) {
        let dest = repo.join(rel);
        if let Some(parent) = dest.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("gen-refusals: cannot create {}: {e}", parent.display());
            return ExitCode::from(EXIT_IO);
        }
        if let Err(e) = fs::write(&dest, body) {
            eprintln!("gen-refusals: cannot write {}: {e}", dest.display());
            return ExitCode::from(EXIT_IO);
        }
        written.push(rel);
    }
    let report = json!({
        "check": "gen-refusals",
        "mode": "write",
        "active_codes": reg.rows.len(),
        "written": written,
    });
    if let Err(code) = emit_json(&report, out_path) {
        return code;
    }
    ExitCode::from(EXIT_OK)
}

fn run_check(repo: &Path, out_path: Option<&Path>) -> ExitCode {
    let (reg, artifacts) = match load_and_generate(repo) {
        Ok(x) => x,
        Err((code, msg)) => {
            eprintln!("gen-refusals: {msg}");
            let report = json!({
                "check": "gen-refusals",
                "mode": "check",
                "all_equal": false,
                "diff_count": 1,
                "error": msg,
            });
            let _ = emit_json(&report, out_path);
            return ExitCode::from(code);
        }
    };
    let mut diffs = Vec::new();
    let mut files = Vec::new();
    for (rel, expected) in artifact_pairs(&artifacts) {
        files.push(rel);
        let dest = repo.join(rel);
        match fs::read_to_string(&dest) {
            Err(e) => diffs.push(json!({
                "file": rel,
                "reason": format!("unreadable: {e}"),
            })),
            Ok(have) if have != expected => {
                let (w, h): (Vec<&str>, Vec<&str>) =
                    (expected.lines().collect(), have.lines().collect());
                let line = (0..w.len().max(h.len()))
                    .find(|&i| w.get(i) != h.get(i))
                    .unwrap_or(0)
                    + 1;
                diffs.push(json!({
                    "file": rel,
                    "first_diff_line": line,
                    "reason": "byte content differs from regenerated output",
                }));
            }
            Ok(_) => {}
        }
    }
    let all_equal = diffs.is_empty();
    let report = json!({
        "check": "gen-refusals",
        "mode": "check",
        "active_codes": reg.rows.len(),
        "files": files,
        "all_equal": all_equal,
        "diff_count": diffs.len(),
        "diffs": diffs,
    });
    if let Err(code) = emit_json(&report, out_path) {
        return code;
    }
    if all_equal {
        ExitCode::from(EXIT_OK)
    } else {
        ExitCode::from(EXIT_VIOLATIONS)
    }
}

fn parse_md_table_row(line: &str) -> Option<Vec<String>> {
    let inner = line.strip_prefix("| ")?.strip_suffix(" |")?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            cur.push('|');
        } else if ch == '|' {
            cells.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_owned());
    Some(cells)
}

fn parse_doc_code_row(doc: &str, code_label: &str) -> Option<(u8, String, String)> {
    let mut in_active = false;
    for line in doc.lines() {
        if line == "## Active Refusal Codes" {
            in_active = true;
            continue;
        }
        if in_active && line.starts_with("## ") {
            break;
        }
        if !in_active {
            continue;
        }
        let Some(cells) = parse_md_table_row(line) else {
            continue;
        };
        // Exact 10 columns: Code | Family | Exit | Retry | Contexts | Disclosure | Repair Schema | Owner | Sources | Meaning
        if cells.len() == 10 && cells[0] == code_label {
            let exit = cells[2].parse::<u8>().ok()?;
            return Some((exit, cells[3].clone(), cells[9].clone()));
        }
    }
    None
}

fn run_check_doc(repo: &Path, out_path: Option<&Path>) -> ExitCode {
    let doc_path = repo.join(DOC_PAGE_REL);
    let doc = match fs::read_to_string(&doc_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("gen-refusals: cannot read {DOC_PAGE_REL}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let r608 = parse_doc_code_row(&doc, "RC-608");
    let r610 = parse_doc_code_row(&doc, "RC-610");
    let rc608_present = r608.is_some();
    let rc610_present = r610.is_some();
    let rc608_exit = r608.as_ref().map(|x| x.0).unwrap_or(0);
    let rc610_exit = r610.as_ref().map(|x| x.0).unwrap_or(0);
    let rc608_retry = r608.as_ref().map(|x| x.1.clone()).unwrap_or_default();
    let rc610_retry = r610.as_ref().map(|x| x.1.clone()).unwrap_or_default();
    let messages_differ = match (&r608, &r610) {
        (Some(a), Some(b)) => !a.2.is_empty() && !b.2.is_empty() && a.2 != b.2,
        _ => false,
    };
    let ok = rc608_present
        && rc610_present
        && rc608_exit == 6
        && rc610_exit == 3
        && rc608_retry == "after_refresh"
        && rc610_retry != "after_refresh"
        && messages_differ;
    let report = json!({
        "check": "gen-refusals-doc",
        "doc_path": DOC_PAGE_REL,
        "rc608_present": rc608_present,
        "rc608_exit": rc608_exit,
        "rc608_retry": rc608_retry,
        "rc610_present": rc610_present,
        "rc610_exit": rc610_exit,
        "rc610_retry": rc610_retry,
        "messages_differ": messages_differ,
        "ok": ok,
    });
    if let Err(code) = emit_json(&report, out_path) {
        return code;
    }
    if ok {
        ExitCode::from(EXIT_OK)
    } else {
        ExitCode::from(EXIT_VIOLATIONS)
    }
}

fn run_check_conversion_doc(repo: &Path, out_path: Option<&Path>) -> ExitCode {
    let doc_path = repo.join(DOC_PAGE_REL);
    let doc = match fs::read_to_string(&doc_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("gen-refusals: cannot read {DOC_PAGE_REL}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let expected: [(&str, u8); 7] = [
        ("RC-150", 3),
        ("RC-250", 3),
        ("RC-330", 7),
        ("RC-420", 7),
        ("RC-540", 8),
        ("RC-630", 6),
        ("RC-860", 3),
    ];
    let mut map = serde_json::Map::new();
    map.insert("check".into(), json!("gen-refusals-conversion-doc"));
    map.insert("doc_path".into(), json!(DOC_PAGE_REL));
    let mut ok = true;
    for (label, want_exit) in expected {
        let key_prefix = label.to_ascii_lowercase().replace('-', "");
        let parsed = parse_doc_code_row(&doc, label);
        let present = parsed.is_some();
        let exit = parsed.as_ref().map(|x| x.0).unwrap_or(0);
        if !present || exit != want_exit {
            ok = false;
        }
        map.insert(format!("{key_prefix}_present"), json!(present));
        map.insert(format!("{key_prefix}_exit"), json!(exit));
    }
    map.insert("ok".into(), json!(ok));
    let report = serde_json::Value::Object(map);
    if let Err(code) = emit_json(&report, out_path) {
        return code;
    }
    if ok {
        ExitCode::from(EXIT_OK)
    } else {
        ExitCode::from(EXIT_VIOLATIONS)
    }
}

#[cfg(test)]
mod tests {
    use super::parse_doc_code_row;

    #[test]
    fn parse_doc_code_row_scopes_active_section_and_handles_escaped_pipes() {
        let doc = "\
## Tombstones (Never Reused)

| RC-608 | RC-610 | §31 | Decoy row outside Active Refusal Codes |

## Active Refusal Codes

| Code | Family | Exit | Retry | Contexts | Disclosure | Repair Schema | Owner | Sources | Meaning |
|---|---|---|---|---|---|---|---|---|---|
| RC-608 | GymProtocol | 6 | after_refresh | proposal \\| commit | actor, caller | intent:refresh_belief | §31.6 \\| §31.7 | D8 \\| App. B.6 | Stale belief \\| refresh required |

## Reserved / Unassigned Blocks

| RC-608 | GymProtocol | 3 | never | x | y | z | o | s | Wrong section |
";
        let parsed = parse_doc_code_row(doc, "RC-608").expect("parse RC-608 from active section");
        assert_eq!(parsed.0, 6);
        assert_eq!(parsed.1, "after_refresh");
        assert_eq!(parsed.2, "Stale belief | refresh required");
    }
}

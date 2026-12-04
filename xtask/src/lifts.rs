//! `cargo xtask check-lifts` (BD-0003.3; plan §35.2, §34.4 `Consumption`,
//! ID-31, GATE-SUITE-1).
//!
//! `registries/lifts.toml` holds one `[[lift]]` row per lifted file
//! (`lift_id`, `upstream_repo`, `upstream_commit`, `upstream_path`,
//! `upstream_sha256`, `local_path`, `local_sha256`, `licence`, `posture =
//! "Lift"`, `independent_tests`, optional `admission`) and `lift_dirs`, the
//! directory globs that hold only registered lifts. Each lifted file opens
//! with a provenance header (field names are an elaboration default,
//! HYPOTHESIS):
//!
//! ```text
//! // frr-lift: LIFT-0001
//! // upstream-repo: <url>
//! // upstream-commit: <40 hex>
//! // upstream-path: <path in the upstream repository>
//! // licence: <SPDX or licence-file reference>
//! // modifications: <local modifications statement>
//! ```
//!
//! Rules: `lifts/hash-mismatch`, `lifts/header-missing`,
//! `lifts/licence-missing`, `lifts/orphan-row`, `lifts/unregistered-file`
//! (a file under a lift directory, or a `crates/` file carrying the header
//! marker, with no row) and `lifts/row-incomplete` (the upstream snapshot
//! reference, posture or independent tests not recorded). The row schema
//! and unique `lift_id`s are `registry-check registries`'.
//!
//! BD-0061's frankensim firewall adds two source rules:
//! - `lifts/lift-no-fsim-use` (KILL-KERN-FSDEP): a lifted file is in-repo
//!   source, not a Cargo edge, so it may not name a frankensim crate path
//!   (`fs_*::`, `frankensim::`) in code; a lift cannot smuggle a dependency;
//! - `lifts/no-runtime-validator` (KILL-MAT-2): no `frr-*` build script,
//!   source, test, bench or example invokes the frankensim validator
//!   (`matdb-pack`, `matdb-catalog`); only the documented offline validator
//!   lane (e2e scripts, `xtask`) runs it.
//!
//! Comments are ignored; string literals are not, since an invocation is one.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value as Json, json};
use toml::Value;

use crate::{frankensim_spike, ledger, loc};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const MARKER: &str = "// frr-lift:";
pub const RULES: [&str; 9] = [
    "lifts/hash-mismatch",
    "lifts/header-missing",
    "lifts/licence-missing",
    "lifts/orphan-row",
    "lifts/unregistered-file",
    "lifts/row-incomplete",
    "lifts/unknown-posture",
    "lifts/lift-no-fsim-use",
    "lifts/no-runtime-validator",
];

/// The frankensim validator entry points no `frr-*` build path may invoke.
pub const VALIDATOR_TOOLS: [&str; 3] = ["matdb-pack", "matdb-catalog", "matdb_pack"];

/// The code part of a Rust line: everything before a `//` comment.
fn code_part(line: &str) -> &str {
    line.split("//").next().unwrap_or("")
}

/// The first frankensim crate path a line's code names (`fs_<ident>::` or `frankensim::`).
pub fn fsim_path(line: &str) -> Option<String> {
    let code = code_part(line);
    if let Some(i) = code.find("frankensim::") {
        let before = code[..i].chars().last();
        if before.is_none_or(|c| !(c.is_alphanumeric() || c == '_')) {
            return Some("frankensim::".into());
        }
    }
    let b = code.as_bytes();
    let mut i = 0;
    while let Some(off) = code[i..].find("fs_") {
        let start = i + off;
        let boundary =
            start == 0 || !(b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_');
        let mut end = start + 3;
        while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'_') {
            end += 1;
        }
        if boundary && end > start + 3 && code[end..].starts_with("::") {
            return Some(format!("{}::", &code[start..end]));
        }
        i = start + 3;
    }
    None
}

/// The validator entry point a source line invokes, if any.
pub fn validator_call(line: &str) -> Option<&'static str> {
    let code = code_part(line);
    VALIDATOR_TOOLS.into_iter().find(|t| code.contains(t))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub lifts: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub rows: usize,
    /// Files found under lift directories or carrying the marker.
    pub lifted_files: usize,
    pub violations: Vec<Violation>,
}

impl Report {
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.violations.iter().map(|v| v.rule).collect()
    }
    pub fn exit(&self) -> u8 {
        if self.violations.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
    pub fn to_json(&self) -> Json {
        json!({
            "check": "check-lifts",
            "rows": self.rows,
            "lifted_files": self.lifted_files,
            "rules": RULES.iter().map(|r| (r.to_string(), json!(self.violations.iter().filter(|v| v.rule == *r).count()))).collect::<serde_json::Map<_, _>>(),
            "violations": self.violations.iter().map(|v| json!({"rule": v.rule, "path": v.path, "detail": v.detail})).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The leading `// key: value` header block of a lifted file, when the file
/// opens with the marker line.
pub fn header(text: &str) -> Option<BTreeMap<String, String>> {
    let mut lines = text.lines();
    let first = lines.next()?;
    if !first.starts_with(MARKER) {
        return None;
    }
    let mut h = BTreeMap::new();
    for line in std::iter::once(first).chain(lines) {
        let Some(body) = line.strip_prefix("// ") else {
            break;
        };
        let Some((k, v)) = body.split_once(':') else {
            break;
        };
        h.entry(k.trim().to_string())
            .or_insert_with(|| v.trim().to_string());
    }
    Some(h)
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let path = if opt.lifts.is_absolute() {
        opt.lifts.clone()
    } else {
        repo.join(&opt.lifts)
    };
    let text =
        fs::read_to_string(&path).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| (EXIT_USAGE, format!("{}: {e}", path.display())))?;
    let reg = loc::rel(&repo, &path);
    let rows: Vec<&toml::Table> = doc
        .get("lift")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .collect();
    let dirs: Vec<String> = doc
        .get("lift_dirs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|s| s.trim_end_matches('/').to_string())
        .collect();
    let mut out = Vec::new();
    let mut v = |rule: &'static str, path: &str, detail: String| {
        out.push(Violation {
            rule,
            path: path.to_string(),
            detail,
        })
    };
    let s = |r: &toml::Table, k: &str| {
        r.get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let mut registered = BTreeSet::new();
    for (i, r) in rows.iter().enumerate() {
        let id = Some(s(r, "lift_id"))
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| format!("lift[{i}]"));
        let local = s(r, "local_path");
        let at = if local.is_empty() {
            reg.clone()
        } else {
            local.clone()
        };
        let licence = s(r, "licence");
        if licence.is_empty() {
            v(
                "lifts/licence-missing",
                &at,
                format!("{id}: no licence recorded (GATE-SUITE-1)"),
            );
        }
        let mut missing = Vec::new();
        for k in ["upstream_repo", "upstream_path"] {
            if s(r, k).is_empty() {
                missing.push(k.to_string());
            }
        }
        if !hex(&s(r, "upstream_commit"), 40) {
            missing.push("upstream_commit (40 hex)".into());
        }
        if !s(r, "upstream_sha256")
            .strip_prefix("sha256:")
            .is_some_and(|h| hex(h, 64))
        {
            missing.push("upstream_sha256 (sha256:<64 hex>)".into());
        }
        if s(r, "posture") != "Lift" {
            missing.push("posture = \"Lift\"".into());
        }
        let tests = r.get("independent_tests").and_then(Value::as_array);
        if !tests.is_some_and(|t| {
            !t.is_empty()
                && t.iter()
                    .all(|x| x.as_str().is_some_and(|y| !y.trim().is_empty()))
        }) {
            missing.push("independent_tests".into());
        }
        if !missing.is_empty() {
            v(
                "lifts/row-incomplete",
                &at,
                format!("{id}: {}", missing.join(", ")),
            );
        }
        if local.is_empty() {
            v("lifts/orphan-row", &reg, format!("{id}: no local_path"));
            continue;
        }
        registered.insert(local.clone());
        let Ok(bytes) = fs::read(repo.join(&local)) else {
            v(
                "lifts/orphan-row",
                &local,
                format!("{id}: local_path does not exist"),
            );
            continue;
        };
        let have = format!("sha256:{}", ledger::sha256_hex(&bytes));
        if s(r, "local_sha256") != have {
            v(
                "lifts/hash-mismatch",
                &local,
                format!("{id}: recorded {}, file is {have}", s(r, "local_sha256")),
            );
        }
        let text = String::from_utf8_lossy(&bytes);
        match header(&text) {
            None => v(
                "lifts/header-missing",
                &local,
                format!("{id}: the file does not open with `{MARKER} {id}`"),
            ),
            Some(h) => {
                let want = [
                    ("frr-lift", id.clone()),
                    ("upstream-repo", s(r, "upstream_repo")),
                    ("upstream-commit", s(r, "upstream_commit")),
                    ("upstream-path", s(r, "upstream_path")),
                    ("licence", licence.clone()),
                ];
                let mut bad: Vec<String> = want
                    .iter()
                    // A field the row lacks is reported by its own rule.
                    .filter(|(k, w)| {
                        !w.is_empty() && h.get(*k).map(String::as_str) != Some(w.as_str())
                    })
                    .map(|(k, w)| format!("{k} (header {:?}, row {w:?})", h.get(*k)))
                    .collect();
                if h.get("modifications").is_none_or(|m| m.is_empty()) {
                    bad.push("modifications (no statement)".into());
                }
                if !bad.is_empty() {
                    v(
                        "lifts/header-missing",
                        &local,
                        format!("{id}: header disagrees or lacks: {}", bad.join("; ")),
                    );
                }
            }
        }
    }
    // Files that must have a row: everything under a lift directory, and
    // any crates/ file that carries the header marker.
    let mut roots = BTreeSet::from([repo.join("crates")]);
    for d in &dirs {
        match d.split('/').next() {
            Some(first) if !first.is_empty() && !first.contains('*') => {
                roots.insert(repo.join(first))
            }
            _ => roots.insert(repo.clone()),
        };
    }
    let mut all = Vec::new();
    for root in roots.iter().filter(|r| r.is_dir()) {
        loc::walk(root, &BTreeSet::new(), &mut all).map_err(|e| (EXIT_IO, e))?;
    }
    let mut lifted = BTreeSet::new();
    for p in &all {
        let rel = loc::rel(&repo, p);
        let in_dir = dirs.iter().any(|d| {
            let segs: Vec<&str> = rel.split('/').collect();
            (1..segs.len()).any(|k| loc::glob(d, &segs[..k].join("/")))
        });
        let marked = rel.starts_with("crates/")
            && fs::read(p).is_ok_and(|b| b.starts_with(MARKER.as_bytes()));
        if in_dir || marked {
            lifted.insert(rel);
        }
    }
    for f in lifted.difference(&registered) {
        v(
            "lifts/unregistered-file",
            f,
            format!("no [[lift]] row in {reg}"),
        );
    }
    // BD-0061: lifted files name no frankensim crate path.
    for f in registered.union(&lifted) {
        let Ok(text) = fs::read_to_string(repo.join(f)) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            if let Some(path) = fsim_path(line) {
                v(
                    "lifts/lift-no-fsim-use",
                    f,
                    format!(
                        "KILL-KERN-FSDEP: line {} uses the frankensim crate path `{path}`; a lift is in-repo source and may not import frankensim",
                        n + 1
                    ),
                );
                break;
            }
        }
    }
    // BD-0061: no frr-* build script, source, test, bench or example invokes the frankensim validator.
    let mut crate_files = Vec::new();
    let crates_dir = repo.join("crates");
    if crates_dir.is_dir() {
        loc::walk(&crates_dir, &BTreeSet::new(), &mut crate_files).map_err(|e| (EXIT_IO, e))?;
    }
    for p in &crate_files {
        let f = loc::rel(&repo, p);
        let in_frr = f.split('/').nth(1).is_some_and(|c| c.starts_with("frr-"));
        if !in_frr || p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let Ok(text) = fs::read_to_string(p) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            if let Some(tool) = validator_call(line) {
                v(
                    "lifts/no-runtime-validator",
                    &f,
                    format!(
                        "KILL-MAT-2: line {} invokes the frankensim validator `{tool}`; only the documented offline validator lane runs it",
                        n + 1
                    ),
                );
                break;
            }
        }
    }
    let manifest_path = repo.join(frankensim_spike::MANIFEST_REL_PATH);
    if manifest_path.is_file() {
        let mrep = frankensim_spike::validate_lifts_manifest(&repo, &manifest_path, Some(&path))?;
        out.extend(mrep.violations);
    }
    out.sort();
    out.dedup();
    Ok(Report {
        rows: rows.len(),
        lifted_files: lifted.len(),
        violations: out,
    })
}

/// `cargo xtask check-lifts [--repo <dir>] [--lifts <toml>] [--out <json>]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        lifts: PathBuf::from("registries/lifts.toml"),
    };
    let mut out = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(val) = it.next() else {
            eprintln!("check-lifts: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(val),
            "--lifts" => opt.lifts = PathBuf::from(val),
            "--out" => out = Some(PathBuf::from(val)),
            _ => {
                eprintln!("check-lifts: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("check-lifts: {e}");
            return ExitCode::from(code);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("check-lifts: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "check-lifts: {} row(s), {} violation(s)",
        report.rows,
        report.violations.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_block() {
        let h = header("// frr-lift: LIFT-1\n// licence: MIT\n// modifications: none\n\nfn x() {}\n// late: no\n").unwrap();
        assert_eq!(h.len(), 3);
        assert_eq!(h["licence"], "MIT");
        assert!(header("//! doc\n// frr-lift: LIFT-1\n").is_none());
    }

    #[test]
    fn path_of_dir_glob() {
        assert!(loc::glob("crates/*/src/lifted", "crates/a/src/lifted"));
        assert!(!loc::glob("crates/*/src/lifted", "crates/a/src"));
    }
}

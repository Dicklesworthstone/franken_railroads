//! `cargo xtask mutants` — §39.6 mutation lane runner (BD-0047).
//!
//! Validates `crates/frr-harness/mutations/registry.toml` against the workspace
//! manifests and test files, runs an unmutated baseline once per
//! distinct `(package, test)` pair, runs each selected feature-gated mutant with
//! `--nocapture`, verifies activation evidence (`MUTANT_ACTIVATED: <id>`) and
//! exact discriminating failure set (parsed from libtest's final `failures:`
//! summary block), and emits a path-free `frr-mutation-report/1` JSON report.
//!
//! Exit codes:
//! - `0`: every selected mutant is `Killed`;
//! - `2`: CLI usage error or registry validation failure;
//! - `3`: any selected mutant is `Survived` or `InvalidRun`, or report write error.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use serde::{Deserialize, Serialize};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE_OR_REGISTRY: u8 = 2;
pub const EXIT_NOT_ALL_KILLED: u8 = 3;

pub const REPORT_SCHEMA: &str = "frr-mutation-report/1";
pub const DEFAULT_REGISTRY: &str = "crates/frr-harness/mutations/registry.toml";
pub const DEFAULT_REPORT: &str = "target/mutants/report.json";

/// Parsed mutant registry (`crates/frr-harness/mutations/registry.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    #[serde(default)]
    pub mutant: Vec<MutantEntry>,
}

/// One registered §39.6 mutant row.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MutantEntry {
    pub id: String,
    pub package: String,
    pub test: String,
    pub kills: Vec<String>,
    pub bead: String,
    /// Optional base feature flags enabled for both baseline and mutant test runs
    /// (for non-default feature-gated modules such as `frr-core`'s `fa-money-core`).
    #[serde(default)]
    pub features: Vec<String>,
}

/// CLI options for `cargo xtask mutants`.
#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub registry: PathBuf,
    pub only: Vec<String>,
    pub report: PathBuf,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            repo: PathBuf::from("."),
            registry: PathBuf::from(DEFAULT_REGISTRY),
            only: Vec::new(),
            report: PathBuf::from(DEFAULT_REPORT),
        }
    }
}

/// Classification verdict for a single mutant run (§39.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Killed,
    Survived,
    InvalidRun,
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Killed => f.write_str("Killed"),
            Self::Survived => f.write_str("Survived"),
            Self::InvalidRun => f.write_str("InvalidRun"),
        }
    }
}

/// Host platform metadata recorded in `frr-mutation-report/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostInfo {
    pub os: String,
    pub arch: String,
}

/// Outcome of one unmutated baseline `(package, test)` run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineReport {
    pub package: String,
    pub test: String,
    pub ok: bool,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub reason: Option<String>,
}

/// Outcome of one mutant execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutantReport {
    pub id: String,
    pub package: String,
    pub test: String,
    pub bead: String,
    pub kills: Vec<String>,
    pub failed: Vec<String>,
    pub activation: u64,
    pub exit_code: Option<i32>,
    pub verdict: Verdict,
    pub reason: Option<String>,
    pub duration_ms: u64,
}

/// Summary totals of a mutation lane run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportSummary {
    pub registered: usize,
    pub killed: usize,
    pub survived: usize,
    pub invalid_run: usize,
}

/// Full `frr-mutation-report/1` JSON report (guaranteed free of absolute host paths).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutationReport {
    pub schema: String,
    pub commit: String,
    pub host: HostInfo,
    pub baselines: Vec<BaselineReport>,
    pub mutants: Vec<MutantReport>,
    pub summary: ReportSummary,
}

/// Parsed fields extracted from captured `cargo test` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTestOutput {
    pub has_test_result: bool,
    pub test_result_ok: bool,
    pub reported_failed_count: Option<usize>,
    pub failed: Vec<String>,
    pub activation: u64,
}

/// Classification outcome produced by [`classify_mutant_run`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub verdict: Verdict,
    pub reason: Option<String>,
    pub failed: Vec<String>,
    pub activation: u64,
}

struct WorkspacePackage {
    name: String,
    dir: PathBuf,
    features: BTreeSet<String>,
}

fn resolve_under(repo: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        repo.join(p)
    }
}

fn load_workspace_packages(repo: &Path) -> Result<BTreeMap<String, WorkspacePackage>, Vec<String>> {
    let root_manifest = repo.join("Cargo.toml");
    let raw = fs::read_to_string(&root_manifest)
        .map_err(|e| vec![format!("cannot read workspace Cargo.toml: {e}")])?;
    let doc: toml::Table = raw
        .parse()
        .map_err(|e| vec![format!("cannot parse workspace Cargo.toml: {e}")])?;
    let members = doc
        .get("workspace")
        .and_then(toml::Value::as_table)
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| vec!["workspace Cargo.toml is missing `[workspace].members`".to_owned()])?;

    let mut problems = Vec::new();
    let mut pkgs = BTreeMap::new();
    for item in members {
        let Some(rel) = item.as_str() else {
            problems.push("workspace.members contains a non-string entry".to_owned());
            continue;
        };
        let member_dir = repo.join(rel);
        let manifest_path = member_dir.join("Cargo.toml");
        let text = match fs::read_to_string(&manifest_path) {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("cannot read member `{rel}/Cargo.toml`: {e}"));
                continue;
            }
        };
        let table: toml::Table = match text.parse() {
            Ok(t) => t,
            Err(e) => {
                problems.push(format!("cannot parse member `{rel}/Cargo.toml`: {e}"));
                continue;
            }
        };
        let Some(name) = table
            .get("package")
            .and_then(toml::Value::as_table)
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
        else {
            problems.push(format!(
                "member `{rel}/Cargo.toml` is missing `package.name`"
            ));
            continue;
        };
        let features: BTreeSet<String> = table
            .get("features")
            .and_then(toml::Value::as_table)
            .map(|f| f.keys().cloned().collect())
            .unwrap_or_default();
        pkgs.insert(
            name.clone(),
            WorkspacePackage {
                name,
                dir: member_dir,
                features,
            },
        );
    }

    if problems.is_empty() {
        Ok(pkgs)
    } else {
        Err(problems)
    }
}

/// A test module can also supply a fixture adapter in non-test builds.
/// Only a positive test arm counts. In particular, a feature called
/// "test", a comment and cfg(not(test)) cannot introduce a test suite.
fn enabled_in_tests(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    match attr.parse_args::<syn::Meta>() {
        Ok(syn::Meta::Path(path)) => path.is_ident("test"),
        Ok(syn::Meta::List(list)) if list.path.is_ident("any") => list
            .parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            )
            .is_ok_and(|arms| {
                arms.iter().any(|arm| {
                    matches!(arm,
                        syn::Meta::Path(path) if path.is_ident("test")
                    )
                })
            }),
        _ => false,
    }
}

impl TestSources {
    /// Resolve only declared file-backed Rust modules. A library suite
    /// names the module passed to libtest, never an arbitrary file path.
    fn library_test_path(&mut self, package: &Path, suite: &str) -> Result<String, String> {
        let invalid = || format!("invalid library test suite {suite}");
        let unwired = || format!("library test suite {suite} is not wired");
        let (modules, leaf) = suite.rsplit_once("::").ok_or_else(invalid)?;
        for name in suite.split("::") {
            if name.is_empty()
                || !name.bytes().enumerate().all(|(i, b)| {
                    b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit())
                })
            {
                return Err(invalid());
            }
        }
        let mut parent = "src/lib.rs".to_owned();
        let mut directory = "src".to_owned();
        for name in modules.split("::") {
            let scope = self.read(&package.join(parent)).map_err(|_| unwired())?;
            if !matches!(scope.files.get(name), Some(None)) {
                return Err(unwired());
            }
            directory.push('/');
            directory.push_str(name);
            parent = format!("{directory}.rs");
        }
        let scope = self.read(&package.join(parent)).map_err(|_| unwired())?;
        if !scope.test_files.contains(leaf) {
            return Err(unwired());
        }
        match scope.files.get(leaf) {
            Some(None) => Ok(format!("{directory}/{leaf}.rs")),
            Some(Some(path))
                if leaf == "tests"
                    && !modules.contains("::")
                    && path == Path::new(&format!("{modules}_tests.rs")) =>
            {
                Ok(format!("src/{modules}_tests.rs"))
            }
            _ => Err(unwired()),
        }
    }
}

/// Index only actual tests, with their Rust module paths. In particular,
/// a same-named helper, a comment and a test in a sibling are not kills.
/// Parse each target once and only follow file modules named by a kill.
#[derive(Default)]
struct TestScope {
    tests: BTreeSet<String>,
    inline: BTreeMap<String, TestScope>,
    files: BTreeMap<String, Option<PathBuf>>,
    test_files: BTreeSet<String>,
}

impl TestScope {
    fn index(items: &[syn::Item]) -> Self {
        let mut scope = Self::default();
        for item in items {
            match item {
                syn::Item::Fn(f) if f.attrs.iter().any(|a| a.path().is_ident("test")) => {
                    scope.tests.insert(f.sig.ident.to_string());
                }
                syn::Item::Mod(m) => {
                    let name = m.ident.to_string();
                    if let Some((_, items)) = &m.content {
                        scope.inline.insert(name, Self::index(items));
                    } else {
                        let mut paths = m.attrs.iter().filter(|a| a.path().is_ident("path"));
                        let path = match paths.next().map(|a| &a.meta) {
                            None => None,
                            Some(syn::Meta::NameValue(meta)) if paths.next().is_none() => {
                                let syn::Expr::Lit(expr) = &meta.value else {
                                    continue;
                                };
                                let syn::Lit::Str(s) = &expr.lit else {
                                    continue;
                                };
                                Some(PathBuf::from(s.value()))
                            }
                            _ => continue,
                        };
                        if m.attrs.iter().any(enabled_in_tests) {
                            scope.test_files.insert(name.clone());
                        }
                        scope.files.insert(name, path);
                    }
                }
                _ => {}
            }
        }
        scope
    }
}

#[derive(Default)]
struct TestSources(BTreeMap<PathBuf, TestScope>);

impl TestSources {
    fn read(&mut self, file: &Path) -> Result<&TestScope, String> {
        let scope = match self.0.entry(file.to_owned()) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let source =
                    fs::read_to_string(file).map_err(|e| format!("test file unavailable ({e})"))?;
                let parsed =
                    syn::parse_file(&source).map_err(|e| format!("invalid test source ({e})"))?;
                e.insert(TestScope::index(&parsed.items))
            }
        };
        Ok(scope)
    }

    fn check(&mut self, package: &Path, root: &Path, local: &str) -> Result<(), String> {
        let mut scope = self.read(root)?;
        let (modules, name) = local
            .rsplit_once("::")
            .map_or((None, local), |(prefix, name)| (Some(prefix), name));
        let mut base = root.parent().ok_or("missing test directory")?.to_owned();
        let mut literal_base = base.clone();
        for part in modules.into_iter().flat_map(|prefix| prefix.split("::")) {
            let missing = || format!("kill test module `mod {part}` for `{local}` not found");
            if let Some(child) = scope.inline.get(part) {
                scope = child;
                base.push(part);
                literal_base.clone_from(&base);
                continue;
            }
            // Resolve only declared modules. Never treat a registry string
            // as a file path or follow a path outside the package.
            let literal = scope.files.get(part).ok_or_else(missing)?;
            let file = if let Some(path) = literal {
                if path.is_absolute() {
                    return Err(missing());
                }
                let path = literal_base.join(path);
                base = path.parent().ok_or_else(missing)?.to_owned();
                path
            } else {
                let flat = base.join(format!("{part}.rs"));
                base.push(part);
                let nested = base.join("mod.rs");
                match (flat.is_file(), nested.is_file()) {
                    (true, false) => flat,
                    (false, true) => nested,
                    _ => return Err(missing()),
                }
            };
            literal_base = file.parent().ok_or_else(missing)?.to_owned();
            let actual = file.canonicalize().map_err(|_| missing())?;
            if !actual.starts_with(package.canonicalize().map_err(|_| missing())?)
                || !actual.is_file()
            {
                return Err(missing());
            }
            scope = self.read(&actual)?;
        }
        if !scope.tests.contains(name) {
            return Err(format!("kill test `fn {name}(` for `{local}` not found"));
        }
        Ok(())
    }
}

/// Validate a mutation registry TOML against the workspace manifests and test files.
///
/// Collects and returns EVERY validation error rather than stopping at the first.
pub fn validate_registry(repo: &Path, registry_path: &Path) -> Result<Registry, Vec<String>> {
    let mut problems = Vec::new();
    let pkgs = load_workspace_packages(repo)?;

    let resolved = resolve_under(repo, registry_path);
    let raw = match fs::read_to_string(&resolved) {
        Ok(t) => t,
        Err(e) => {
            return Err(vec![format!(
                "cannot read mutation registry `{}`: {e}",
                registry_path.display()
            )]);
        }
    };
    let registry: Registry = match toml::from_str(&raw) {
        Ok(r) => r,
        Err(e) => {
            return Err(vec![format!(
                "cannot parse mutation registry `{}`: {e}",
                registry_path.display()
            )]);
        }
    };

    if registry.mutant.is_empty() {
        problems.push("mutation registry declares zero `[[mutant]]` entries".to_owned());
    }

    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut registered_by_pkg: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut test_src_cache = TestSources::default();

    for (idx, row) in registry.mutant.iter().enumerate() {
        let label = format!("mutant[{idx}] (`{}`)", row.id);
        if row.id.trim().is_empty() {
            problems.push(format!("{label}: `id` must be non-empty"));
        } else if !seen_ids.insert(row.id.clone()) {
            problems.push(format!("{label}: duplicate mutant id `{}`", row.id));
        }
        if row.package.trim().is_empty() {
            problems.push(format!("{label}: `package` must be non-empty"));
        }
        if row.test.trim().is_empty() {
            problems.push(format!("{label}: `test` must be non-empty"));
        }
        if row.bead.trim().is_empty() {
            problems.push(format!("{label}: `bead` must be non-empty"));
        }
        if row.kills.is_empty() {
            problems.push(format!(
                "{label}: `kills` must contain at least one test name"
            ));
        }

        let Some(pkg) = pkgs.get(&row.package) else {
            problems.push(format!(
                "{label}: package `{}` is not a workspace member",
                row.package
            ));
            continue;
        };

        if !pkg.features.contains(&row.id) {
            problems.push(format!(
                "{label}: feature `{}` is not declared in package `{}` Cargo.toml [features]",
                row.id, pkg.name
            ));
        }
        for feat in &row.features {
            if !pkg.features.contains(feat) {
                problems.push(format!(
                    "{label}: base feature `{feat}` is not declared in package `{}` Cargo.toml [features]",
                    pkg.name
                ));
            }
        }
        registered_by_pkg
            .entry(pkg.name.clone())
            .or_default()
            .insert(row.id.clone());

        if !row.test.trim().is_empty() {
            let suite = row.test.strip_prefix("lib:");
            let relative = if let Some(suite) = suite {
                match test_src_cache.library_test_path(&pkg.dir, suite) {
                    Ok(path) => path,
                    Err(problem) => {
                        problems.push(format!("{label}: {problem}"));
                        continue;
                    }
                }
            } else {
                if !row
                    .test
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                {
                    problems.push(format!("{label}: invalid integration test name"));
                    continue;
                }
                format!("tests/{}.rs", row.test)
            };
            let test_file = pkg.dir.join(&relative);
            if !test_file.is_file() {
                problems.push(format!(
                    "{label}: test file `{relative}` not found in package `{}`",
                    pkg.name
                ));
            } else {
                let mut seen_kills = BTreeSet::new();
                for kill in &row.kills {
                    if kill.trim().is_empty() {
                        problems.push(format!("{label}: empty test name in `kills`"));
                        continue;
                    }
                    if !seen_kills.insert(kill.as_str()) {
                        problems.push(format!("{label}: duplicate kill test `{kill}`"));
                    }
                    let local = if let Some(suite) = suite {
                        let Some(name) = kill.strip_prefix(&format!("{suite}::")) else {
                            problems.push(format!("{label}: kill {kill} outside {suite}"));
                            continue;
                        };
                        name
                    } else {
                        kill.as_str()
                    };
                    if let Err(problem) = test_src_cache.check(&pkg.dir, &test_file, local) {
                        problems.push(format!(
                            "{label}: {problem} in package `{}` `{relative}`",
                            pkg.name
                        ));
                    }
                }
            }
        }
    }

    // Check that EVERY `mut-*` feature across ALL workspace members is registered.
    for pkg in pkgs.values() {
        let reg_set = registered_by_pkg.get(&pkg.name);
        for feat in &pkg.features {
            if feat.starts_with("mut-") && !reg_set.is_some_and(|s| s.contains(feat)) {
                problems.push(format!(
                    "unregistered mutant feature `{feat}` in package `{}` Cargo.toml",
                    pkg.name
                ));
            }
        }
    }

    if problems.is_empty() {
        Ok(registry)
    } else {
        Err(problems)
    }
}

/// Check whether a line contains an activation marker for exact mutant `id`.
fn line_activates_mutant(line: &str, id: &str) -> bool {
    let needle = format!("MUTANT_ACTIVATED: {id}");
    let bytes = line.as_bytes();
    let mut from = 0;
    while let Some(pos) = line[from..].find(&needle) {
        let after = from + pos + needle.len();
        let boundary_ok = after >= bytes.len()
            || !(bytes[after].is_ascii_alphanumeric()
                || bytes[after] == b'-'
                || bytes[after] == b'_');
        if boundary_ok {
            return true;
        }
        from += pos + needle.len();
    }
    false
}

/// Parse `<N> failed` count from a libtest `test result: ...` summary line.
fn parse_reported_failed_count(line: &str) -> Option<usize> {
    let trimmed = line.trim();
    if !trimmed.starts_with("test result:") {
        return None;
    }
    for segment in trimmed.split(';') {
        let mut parts = segment.split_whitespace();
        if let (Some(num), Some("failed")) = (parts.next(), parts.next())
            && let Ok(n) = num.parse::<usize>()
        {
            return Some(n);
        }
    }
    None
}

/// Check if a line inside libtest's final `failures:` summary block is a test path:
/// exactly 4 leading spaces followed by a non-empty identifier/path with no internal whitespace.
fn parse_failure_block_test_name(line: &str) -> Option<&str> {
    let stripped = line.strip_prefix("    ")?;
    let stripped = stripped.strip_suffix('\r').unwrap_or(stripped);
    if stripped.is_empty()
        || stripped.starts_with(' ')
        || stripped.bytes().any(|b| b.is_ascii_whitespace())
    {
        return None;
    }
    // Reject obvious non-path lines (e.g. indented code/panic lines like `left:`).
    let valid_path = stripped.split("::").all(|seg| {
        !seg.is_empty()
            && seg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    });
    if valid_path { Some(stripped) } else { None }
}

/// Parse libtest stdout and stderr without ever relying on per-test `... FAILED` lines,
/// which can be split by interleaved stderr under `--nocapture`.
pub fn parse_libtest_output(
    stdout: &str,
    stderr: &str,
    mutant_id: Option<&str>,
) -> ParsedTestOutput {
    let activation = match mutant_id {
        Some(id) => stdout
            .lines()
            .chain(stderr.lines())
            .filter(|line| line_activates_mutant(line, id))
            .count() as u64,
        None => 0,
    };

    let stdout_lines: Vec<&str> = stdout.lines().collect();
    let result_idx = stdout_lines
        .iter()
        .rposition(|l| l.trim().starts_with("test result:"));

    let Some(res_idx) = result_idx else {
        return ParsedTestOutput {
            has_test_result: false,
            test_result_ok: false,
            reported_failed_count: None,
            failed: Vec::new(),
            activation,
        };
    };

    let res_line = stdout_lines[res_idx].trim();
    let test_result_ok = res_line.starts_with("test result: ok");
    let reported_failed_count = parse_reported_failed_count(res_line);

    let mut failed = Vec::new();
    if !test_result_ok
        && let Some(fail_hdr_idx) = stdout_lines[..res_idx]
            .iter()
            .rposition(|l| l.trim() == "failures:")
    {
        for &line in &stdout_lines[fail_hdr_idx + 1..res_idx] {
            if let Some(name) = parse_failure_block_test_name(line) {
                failed.push(name.to_owned());
            }
        }
    }

    ParsedTestOutput {
        has_test_result: true,
        test_result_ok,
        reported_failed_count,
        failed,
        activation,
    }
}

/// Classify a mutant run from its captured stdout, stderr, exit status, mutant ID, and expected kills (§39.6).
pub fn classify_mutant_run(
    mutant_id: &str,
    expected_kills: &[String],
    exit_code: Option<i32>,
    stdout: &str,
    stderr: &str,
) -> Classification {
    let parsed = parse_libtest_output(stdout, stderr, Some(mutant_id));

    if !parsed.has_test_result {
        return Classification {
            verdict: Verdict::InvalidRun,
            reason: Some("no test result".to_owned()),
            failed: parsed.failed,
            activation: parsed.activation,
        };
    }

    if parsed.activation == 0 {
        return Classification {
            verdict: Verdict::InvalidRun,
            reason: Some("no activation".to_owned()),
            failed: parsed.failed,
            activation: 0,
        };
    }

    if exit_code == Some(0) {
        return Classification {
            verdict: Verdict::Survived,
            reason: None,
            failed: parsed.failed,
            activation: parsed.activation,
        };
    }

    let failed_set: BTreeSet<&str> = parsed.failed.iter().map(String::as_str).collect();
    let kills_set: BTreeSet<&str> = expected_kills.iter().map(String::as_str).collect();
    if !kills_set.is_empty() && failed_set == kills_set {
        return Classification {
            verdict: Verdict::Killed,
            reason: None,
            failed: parsed.failed,
            activation: parsed.activation,
        };
    }

    let failed_desc = if parsed.failed.is_empty() {
        "[]".to_owned()
    } else {
        format!("[{}]", parsed.failed.join(", "))
    };
    Classification {
        verdict: Verdict::InvalidRun,
        reason: Some(format!("wrong failure: {failed_desc}")),
        failed: parsed.failed,
        activation: parsed.activation,
    }
}

fn cargo_bin() -> String {
    env::var("CARGO")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "cargo".to_owned())
}

fn resolve_commit(repo: &Path) -> String {
    if let Ok(sha) = env::var("GITHUB_SHA")
        && !sha.trim().is_empty()
    {
        return sha.trim().to_owned();
    }
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

// Use the entire registered target for baseline and mutant alike. Filtering
// down to expected kills would conceal unrelated discriminating failures.
fn test_target(cmd: &mut Command, test: &str) {
    if let Some(suite) = test.strip_prefix("lib:") {
        cmd.args(["--lib", "--no-fail-fast", "--", &format!("{suite}::")]);
    } else {
        cmd.args(["--test", test, "--no-fail-fast", "--"]);
    }
}

/// Most libtest `failures:` blocks echoed for one red baseline.
const BASELINE_DETAIL_BLOCKS: usize = 8;
/// Trailing lines echoed per block (the panic message is at the end of a test's captured output).
const BASELINE_DETAIL_TAIL: usize = 30;

/// Lane-log lines saying why a baseline is not green. Every mutant of a red baseline is reported
/// only as `InvalidRun` with reason `baseline`, and the baseline's own output is otherwise lost with
/// the runner (nightly 9861135: five groups red on both ISAs with no cause on record). The lines name
/// each failing test, then the tail of each libtest `---- <test> stdout ----` block, or the tail of
/// stderr when there is no `failures:` section (a build error or a missing required test).
pub fn baseline_failure_lines(
    package: &str,
    test: &str,
    why: &str,
    failed: &[String],
    stdout: &str,
    stderr: &str,
) -> Vec<String> {
    let mut lines = vec![format!(
        "[mutants] baseline {package}/{test} not green: {why}"
    )];
    lines.extend(
        failed
            .iter()
            .map(|name| format!("[mutants]   failed: {name}")),
    );
    let out: Vec<&str> = stdout.lines().collect();
    let first = out.iter().position(|l| l.trim() == "failures:");
    let last = out.iter().rposition(|l| l.trim() == "failures:");
    if let (Some(start), Some(end)) = (first, last)
        && end > start
    {
        let mut blocks: Vec<Vec<&str>> = Vec::new();
        for &line in &out[start + 1..end] {
            if line.starts_with("---- ") {
                blocks.push(vec![line]);
            } else if let Some(block) = blocks.last_mut() {
                block.push(line);
            }
        }
        for block in blocks.iter().take(BASELINE_DETAIL_BLOCKS) {
            let (head, body) = block.split_at(1);
            lines.push(format!("[mutants]   | {}", head[0]));
            let tail = &body[body.len().saturating_sub(BASELINE_DETAIL_TAIL)..];
            lines.extend(tail.iter().map(|l| format!("[mutants]   | {l}")));
        }
    } else {
        let err: Vec<&str> = stderr
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                !(t.starts_with("Compiling ") || t.starts_with("Downloaded "))
            })
            .collect();
        let tail = &err[err.len().saturating_sub(BASELINE_DETAIL_TAIL)..];
        lines.extend(tail.iter().map(|l| format!("[mutants]   | {l}")));
    }
    lines
}

fn run_baseline(
    repo: &Path,
    package: &str,
    test: &str,
    features: &[String],
    required: &[&str],
) -> BaselineReport {
    let started = Instant::now();
    let mut cmd = Command::new(cargo_bin());
    cmd.args(["test", "-p", package, "--locked"]);
    if !features.is_empty() {
        cmd.args(["--features", &features.join(",")]);
    }
    test_target(&mut cmd, test);
    let out = cmd.current_dir(repo).output();
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    let out = match out {
        Ok(o) => o,
        Err(e) => {
            return BaselineReport {
                package: package.to_owned(),
                test: test.to_owned(),
                ok: false,
                exit_code: None,
                duration_ms,
                reason: Some(format!("failed to launch cargo: {e}")),
            };
        }
    };

    let exit_code = out.status.code();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let parsed = parse_libtest_output(&stdout, &stderr, None);

    let missing = required.iter().find(|name| {
        let expected = format!("test {name} ... ok");
        !stdout.lines().any(|line| line.trim() == expected)
    });
    let ok = missing.is_none()
        && exit_code == Some(0)
        && parsed.has_test_result
        && parsed.test_result_ok
        && parsed.reported_failed_count == Some(0)
        && parsed.failed.is_empty();
    let reason = if ok {
        None
    } else if !parsed.has_test_result {
        Some("no test result".to_owned())
    } else if exit_code != Some(0) {
        Some(format!("baseline exited {exit_code:?}"))
    } else if let Some(name) = missing {
        Some(format!("baseline did not pass {name}"))
    } else {
        Some("baseline did not report 0 failed".to_owned())
    };
    if let Some(why) = &reason {
        for line in baseline_failure_lines(package, test, why, &parsed.failed, &stdout, &stderr) {
            eprintln!("{line}");
        }
    }

    BaselineReport {
        package: package.to_owned(),
        test: test.to_owned(),
        ok,
        exit_code,
        duration_ms,
        reason,
    }
}

fn run_one_mutant(repo: &Path, entry: &MutantEntry, capture: Option<&Path>) -> MutantReport {
    let started = Instant::now();
    let mut feature_list = entry.features.clone();
    feature_list.push(entry.id.clone());
    let features_arg = feature_list.join(",");
    let mut cmd = Command::new(cargo_bin());
    cmd.args([
        "test",
        "-p",
        &entry.package,
        "--locked",
        "--features",
        &features_arg,
    ]);
    test_target(&mut cmd, &entry.test);
    let out = cmd
        .arg("--nocapture")
        .current_dir(repo)
        .output()
        .and_then(|out| {
            // BDX-0049 needs to distinguish the intended assertion from an
            // unrelated panic in the same named test. Preserve both streams.
            if let Some(dir) = capture {
                use std::io::Write;
                for (stream, bytes) in [("stdout", &out.stdout), ("stderr", &out.stderr)] {
                    fs::File::create_new(dir.join(format!("{}.{stream}", entry.id)))?
                        .write_all(bytes)?;
                }
            }
            Ok(out)
        });
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    let out = match out {
        Ok(o) => o,
        Err(e) => {
            return MutantReport {
                id: entry.id.clone(),
                package: entry.package.clone(),
                test: entry.test.clone(),
                bead: entry.bead.clone(),
                kills: entry.kills.clone(),
                failed: Vec::new(),
                activation: 0,
                exit_code: None,
                verdict: Verdict::InvalidRun,
                reason: Some(format!("failed to run or capture mutant: {e}")),
                duration_ms,
            };
        }
    };

    let exit_code = out.status.code();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let cls = classify_mutant_run(&entry.id, &entry.kills, exit_code, &stdout, &stderr);

    MutantReport {
        id: entry.id.clone(),
        package: entry.package.clone(),
        test: entry.test.clone(),
        bead: entry.bead.clone(),
        kills: entry.kills.clone(),
        failed: cls.failed,
        activation: cls.activation,
        exit_code,
        verdict: cls.verdict,
        reason: cls.reason,
        duration_ms,
    }
}

/// Execute the mutation lane according to `opt`. Returns `(exit_code, report)` on valid registry,
/// or `Err((EXIT_USAGE_OR_REGISTRY, messages))` on usage or registry validation errors.
pub fn run(opt: &Options) -> Result<(u8, MutationReport), (u8, Vec<String>)> {
    run_with_capture(opt, None)
}

fn run_with_capture(
    opt: &Options,
    capture: Option<&Path>,
) -> Result<(u8, MutationReport), (u8, Vec<String>)> {
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_USAGE_OR_REGISTRY, vec![format!("invalid --repo: {e}")]))?;
    let registry =
        validate_registry(&repo, &opt.registry).map_err(|errs| (EXIT_USAGE_OR_REGISTRY, errs))?;

    let selected: Vec<&MutantEntry> = if opt.only.is_empty() {
        registry.mutant.iter().collect()
    } else {
        let mut unknown = Vec::new();
        let wanted: BTreeSet<&str> = opt.only.iter().map(String::as_str).collect();
        let known: BTreeSet<&str> = registry.mutant.iter().map(|m| m.id.as_str()).collect();
        for id in &wanted {
            if !known.contains(id) {
                unknown.push(format!("--only names unknown mutant id `{id}`"));
            }
        }
        if !unknown.is_empty() {
            return Err((EXIT_USAGE_OR_REGISTRY, unknown));
        }
        registry
            .mutant
            .iter()
            .filter(|m| wanted.contains(m.id.as_str()))
            .collect()
    };

    let capture = capture.map(|p| resolve_under(&repo, p));
    if let Some(dir) = &capture {
        if selected.iter().any(|e| {
            !e.id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        }) {
            return Err((
                EXIT_USAGE_OR_REGISTRY,
                vec!["invalid mutant capture name".into()],
            ));
        }
        fs::create_dir(dir).map_err(|e| {
            (
                EXIT_NOT_ALL_KILLED,
                vec![format!("new capture directory {}: {e}", dir.display())],
            )
        })?;
    }
    // Run baseline once per distinct (package, test, features) tuple in deterministic order.
    let mut pair_order: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut seen_pairs: BTreeSet<(String, String, Vec<String>)> = BTreeSet::new();
    for entry in &selected {
        let pair = (
            entry.package.clone(),
            entry.test.clone(),
            entry.features.clone(),
        );
        if seen_pairs.insert(pair.clone()) {
            pair_order.push(pair);
        }
    }

    let mut baselines = Vec::with_capacity(pair_order.len());
    let mut baseline_ok: BTreeMap<(String, String, Vec<String>), bool> = BTreeMap::new();
    for (pkg, test, features) in pair_order {
        let required: Vec<_> = selected
            .iter()
            .filter(|e| {
                test.starts_with("lib:")
                    && e.package == pkg
                    && e.test == test
                    && e.features == features
            })
            .flat_map(|e| e.kills.iter().map(String::as_str))
            .collect();
        let b = run_baseline(&repo, &pkg, &test, &features, &required);
        baseline_ok.insert((pkg, test, features), b.ok);
        baselines.push(b);
    }

    let mut mutants = Vec::with_capacity(selected.len());
    for entry in selected {
        let key = (
            entry.package.clone(),
            entry.test.clone(),
            entry.features.clone(),
        );
        let res = if baseline_ok.get(&key).copied().unwrap_or(false) {
            run_one_mutant(&repo, entry, capture.as_deref())
        } else {
            MutantReport {
                id: entry.id.clone(),
                package: entry.package.clone(),
                test: entry.test.clone(),
                bead: entry.bead.clone(),
                kills: entry.kills.clone(),
                failed: Vec::new(),
                activation: 0,
                exit_code: None,
                verdict: Verdict::InvalidRun,
                reason: Some("baseline".to_owned()),
                duration_ms: 0,
            }
        };
        println!(
            "[mutants] {}: {} (failed={:?}, activation={})",
            res.id, res.verdict, res.failed, res.activation
        );
        mutants.push(res);
    }

    let killed = mutants
        .iter()
        .filter(|m| m.verdict == Verdict::Killed)
        .count();
    let survived = mutants
        .iter()
        .filter(|m| m.verdict == Verdict::Survived)
        .count();
    let invalid_run = mutants
        .iter()
        .filter(|m| m.verdict == Verdict::InvalidRun)
        .count();

    let report = MutationReport {
        schema: REPORT_SCHEMA.to_owned(),
        commit: resolve_commit(&repo),
        host: HostInfo {
            os: env::consts::OS.to_owned(),
            arch: env::consts::ARCH.to_owned(),
        },
        baselines,
        mutants,
        summary: ReportSummary {
            registered: registry.mutant.len(),
            killed,
            survived,
            invalid_run,
        },
    };

    let report_path = resolve_under(&repo, &opt.report);
    if let Some(parent) = report_path.parent()
        && let Err(e) = fs::create_dir_all(parent)
    {
        return Err((
            EXIT_NOT_ALL_KILLED,
            vec![format!("cannot create report dir: {e}")],
        ));
    }
    let json_text = serde_json::to_string_pretty(&report)
        .map(|s| format!("{s}\n"))
        .map_err(|e| (EXIT_NOT_ALL_KILLED, vec![format!("serialize report: {e}")]))?;
    if let Err(e) = fs::write(&report_path, json_text) {
        return Err((
            EXIT_NOT_ALL_KILLED,
            vec![format!("cannot write report: {e}")],
        ));
    }

    let exit = if survived == 0 && invalid_run == 0 && killed == report.mutants.len() {
        EXIT_OK
    } else {
        EXIT_NOT_ALL_KILLED
    };
    Ok((exit, report))
}

fn print_usage() {
    eprintln!(
        "usage: cargo xtask mutants [--repo DIR] [--registry PATH] [--only ID]... [--report PATH] [--capture-dir NEW_DIR]"
    );
}

/// Entry point registered in `xtask::CHECKS` for `cargo xtask mutants`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options::default();
    let mut capture = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return ExitCode::from(EXIT_OK);
            }
            "--repo" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("mutants: --repo requires a value");
                    print_usage();
                    return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
                };
                opt.repo = PathBuf::from(val);
                i += 2;
            }
            "--registry" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("mutants: --registry requires a value");
                    print_usage();
                    return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
                };
                opt.registry = PathBuf::from(val);
                i += 2;
            }
            "--only" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("mutants: --only requires a mutant id");
                    print_usage();
                    return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
                };
                opt.only.push(val.clone());
                i += 2;
            }
            "--capture-dir" => {
                let Some(dir) = args.get(i + 1) else {
                    print_usage();
                    return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
                };
                capture = Some(Path::new(dir));
                i += 2;
            }
            "--report" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("mutants: --report requires a path");
                    print_usage();
                    return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
                };
                opt.report = PathBuf::from(val);
                i += 2;
            }
            other => {
                eprintln!("mutants: unknown argument `{other}`");
                print_usage();
                return ExitCode::from(EXIT_USAGE_OR_REGISTRY);
            }
        }
    }

    match run_with_capture(&opt, capture) {
        Ok((code, report)) => {
            eprintln!(
                "mutants: {} registered, {} killed, {} survived, {} invalid_run (exit {code})",
                report.summary.registered,
                report.summary.killed,
                report.summary.survived,
                report.summary.invalid_run
            );
            ExitCode::from(code)
        }
        Err((code, errs)) => {
            for err in errs {
                eprintln!("mutants: {err}");
            }
            ExitCode::from(code)
        }
    }
}

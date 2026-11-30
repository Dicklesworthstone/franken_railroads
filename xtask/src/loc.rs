//! `cargo xtask loc` (BD-0003.4; plan §35.1).
//!
//! A cap is a budget on hand-maintained production Rust, lifted code
//! included; generated Rust, test code and fixture bytes are counted in their
//! own columns and never against the cap. Per workspace member (from
//! `cargo metadata`):
//!
//! - `production`: non-blank, non-comment lines of the crate's `.rs` files
//!   outside `tests/`, `benches/`, `examples/` and any `fixtures/` directory,
//!   outside registered generated paths, and outside `#[cfg(test)]` items
//!   (an inline item, an out-of-line `#[cfg(test)] mod x;` file, or a file
//!   with `#![cfg(test)]`). Counting convention HYPOTHESIS: the plan fixes
//!   none.
//! - `lifted`: the part of `production` in files registered in
//!   `registries/lifts.toml` (`[[lift]] local_path`); a lift is production.
//! - `generated`: lines in files under `[generated] paths`.
//! - `tests`: lines in test files and `#[cfg(test)]` items.
//! - `fixture_bytes`: bytes of every file under a `fixtures/` directory.
//!
//! Rules: `loc/over-cap` (production above the cap with no budget-protocol
//! record allowing it; a group cap is checked on the sum),
//! `loc/cap-changed-unreviewed` (a cap that differs from `--base` with no
//! reviewed record), `loc/unknown-crate` (a member with no cap row, group or
//! `uncapped` row), `loc/generated-unmarked` (a file marked generated outside
//! a registered generated path). Output: the JSON table on stdout (and
//! `--out`); exit 0 clean, 2 usage or registry error, 3 a violation, 5 I/O.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::Deserialize;
use serde_json::{Value as Json, json};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

// ------------------------------------------------------------ registry

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caps {
    #[serde(default)]
    pub generated: Generated,
    #[serde(default, rename = "crate")]
    pub crates: Vec<CapRow>,
    #[serde(default)]
    pub group: Vec<GroupRow>,
    #[serde(default)]
    pub uncapped: Vec<Uncapped>,
    #[serde(default)]
    pub record: Vec<Record>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generated {
    /// Repo-relative globs (`*` within a segment, `**` across segments).
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapRow {
    pub name: String,
    /// Lines of hand-maintained production Rust.
    pub cap: u64,
    /// The budget-protocol record (`[[record]] id`) for a changed or
    /// exceeded cap.
    #[serde(default)]
    pub record: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRow {
    pub name: String,
    pub crates: Vec<String>,
    pub cap: u64,
    #[serde(default)]
    pub record: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Uncapped {
    pub name: String,
    #[serde(default)]
    pub note: String,
}

/// A budget-protocol record: the reviewed reason a cap changed or may be
/// exceeded, naming the new responsibility and verification burden.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    /// The crate or group the record covers.
    pub scope: String,
    /// Production lines the record allows.
    pub allows: u64,
    pub responsibility: String,
    pub verification: String,
    pub reviewed_by: String,
    #[serde(default)]
    pub date: String,
}

impl Record {
    fn reviewed(&self) -> bool {
        [&self.responsibility, &self.verification, &self.reviewed_by]
            .iter()
            .all(|s| !s.trim().is_empty())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Lifts {
    #[serde(default)]
    lift: Vec<LiftRow>,
}

#[derive(Debug, Clone, Deserialize)]
struct LiftRow {
    local_path: String,
}

// ------------------------------------------------------------ lexing

/// The source with comments blanked to spaces and string and char literal
/// contents replaced by `x`, one character for one; newlines are kept, so
/// lines line up with the original. Braces, `#`, `;` and attributes left in the
/// mask are real code.
pub fn mask(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let keep_nl =
        |out: &mut String, ch: char, fill: char| out.push(if ch == '\n' { '\n' } else { fill });
    let ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let next = c.get(i + 1).copied();
        if ch == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if ch == '/' && next == Some('*') {
            let mut depth = 0usize;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    keep_nl(&mut out, c[i], ' ');
                    i += 1;
                }
            }
            continue;
        }
        // Raw strings: r"…", r#"…"#, br#"…"#.
        let prev = if i > 0 { Some(c[i - 1]) } else { None };
        let prev2 = if i > 1 { Some(c[i - 2]) } else { None };
        let raw_start = ch == 'r'
            && (prev.is_none_or(|p| !ident(p))
                || (prev == Some('b') && prev2.is_none_or(|p| !ident(p))));
        if raw_start {
            let mut j = i + 1;
            while c.get(j) == Some(&'#') {
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                let hashes = j - i - 1;
                for _ in i..=j {
                    out.push('x');
                }
                i = j + 1;
                while i < c.len() {
                    if c[i] == '"' && (0..hashes).all(|k| c.get(i + 1 + k) == Some(&'#')) {
                        for _ in 0..=hashes {
                            out.push('x');
                        }
                        i += hashes + 1;
                        break;
                    }
                    keep_nl(&mut out, c[i], 'x');
                    i += 1;
                }
                continue;
            }
        }
        if ch == '"' {
            out.push('x');
            i += 1;
            while i < c.len() {
                if c[i] == '\\' {
                    out.push('x');
                    if let Some(&e) = c.get(i + 1) {
                        keep_nl(&mut out, e, 'x');
                    }
                    i += 2;
                    continue;
                }
                let done = c[i] == '"';
                keep_nl(&mut out, c[i], 'x');
                i += 1;
                if done {
                    break;
                }
            }
            continue;
        }
        if ch == '\'' {
            if next == Some('\\') {
                // An escaped char literal: '\n', '\'', '\\', '\u{1F600}'; the
                // escaped character is skipped, then the closing quote.
                let mut j = i + 3;
                while j < c.len() && c[j] != '\'' && c[j] != '\n' {
                    j += 1;
                }
                if c.get(j) == Some(&'\'') {
                    for _ in i..=j {
                        out.push('x');
                    }
                    i = j + 1;
                    continue;
                }
            } else if c.get(i + 2) == Some(&'\'') && next != Some('\n') {
                out.push_str("xxx");
                i += 3;
                continue;
            }
            out.push('\'');
            i += 1;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

/// Byte offset of each line start in `s`.
fn line_starts(s: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(s.match_indices('\n').map(|(i, _)| i + 1))
        .collect()
}

fn line_of(starts: &[usize], off: usize) -> usize {
    match starts.binary_search(&off) {
        Ok(i) => i,
        Err(i) => i - 1,
    }
}

/// Skip ASCII whitespace from `i`.
fn ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

/// If a `#[cfg(…)]` (or `#![cfg(…)]` when `inner`) attribute starts at `i`:
/// the byte range of its predicate and the offset after the attribute.
fn cfg_at(b: &[u8], i: usize, inner: bool) -> Option<(usize, usize, usize)> {
    if b.get(i) != Some(&b'#') {
        return None;
    }
    let mut j = ws(b, i + 1);
    if inner {
        if b.get(j) != Some(&b'!') {
            return None;
        }
        j = ws(b, j + 1);
    }
    if b.get(j) != Some(&b'[') {
        return None;
    }
    j = ws(b, j + 1);
    if !b[j.min(b.len())..].starts_with(b"cfg") {
        return None;
    }
    j = ws(b, j + 3);
    if b.get(j) != Some(&b'(') {
        return None;
    }
    let close = matching(b, j, b'(', b')');
    let after = ws(b, close);
    if b.get(after) != Some(&b']') {
        return None;
    }
    Some((j + 1, close - 1, after + 1))
}

/// Offset just past the bracket matching the opener at `i`.
fn matching(b: &[u8], i: usize, open: u8, close: u8) -> usize {
    let mut depth = 0usize;
    let mut j = i;
    while j < b.len() {
        if b[j] == open {
            depth += 1;
        } else if b[j] == close {
            depth -= 1;
            if depth == 0 {
                return j + 1;
            }
        }
        j += 1;
    }
    b.len()
}

/// What a source file holds, by masked line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileLines {
    pub production: u64,
    pub tests: u64,
    /// `#[cfg(test)] mod name;` declarations (out-of-line test modules).
    pub test_mods: Vec<String>,
    /// The whole file is `#![cfg(test)]`.
    pub test_only: bool,
}

/// A masked source file with its `#[cfg(test)]` lines marked.
#[derive(Debug, Clone, Default)]
pub struct Masked {
    /// [`mask`] of the source.
    pub text: String,
    /// Per line: inside a `#[cfg(test)]` item.
    pub test_line: Vec<bool>,
    /// The whole file is `#![cfg(test)]`.
    pub test_only: bool,
    /// `#[cfg(test)] mod name;` declarations.
    pub test_mods: Vec<String>,
}

impl Masked {
    /// Line `n` (0-based) is test code.
    pub fn is_test(&self, n: usize) -> bool {
        self.test_only || self.test_line.get(n).copied().unwrap_or(false)
    }
}

/// Mask a source file and mark its `#[cfg(test)]` items.
pub fn analyse(src: &str) -> Masked {
    analyse_with(src, &|pred| {
        pred.split_whitespace().collect::<String>() == "test"
    })
}

const ITEM_WORDS: [&str; 12] = [
    "fn",
    "impl",
    "struct",
    "enum",
    "trait",
    "mod",
    "union",
    "type",
    "use",
    "static",
    "const",
    "macro_rules",
];

/// Mask a source file and mark the items under a `#[cfg(P)]` attribute for
/// which `disabled(P)` holds (`P` as written in the original source). An
/// item ends at its first `;`, at the `}` matching its first `{`, before an
/// unmatched closer, or, for a field, statement, arm or list element (not
/// an item keyword), at a `,` outside parentheses and generic brackets.
pub fn analyse_with(src: &str, disabled: &dyn Fn(&str) -> bool) -> Masked {
    let m = mask(src);
    let b = m.as_bytes();
    let orig: Vec<char> = src.chars().collect();
    let pred = |s: usize, e: usize| -> String {
        let (cs, ce) = (m[..s].chars().count(), m[..e].chars().count());
        orig[cs..ce.min(orig.len())].iter().collect()
    };
    let starts = line_starts(&m);
    let mut test_line = vec![false; starts.len()];
    let mut out = FileLines::default();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'#' {
            i += 1;
            continue;
        }
        if let Some((s, e, after)) = cfg_at(b, i, true) {
            if disabled(&pred(s, e)) {
                out.test_only = true;
                break;
            }
            i = after;
            continue;
        }
        let Some((s, e, mut j)) = cfg_at(b, i, false) else {
            i += 1;
            continue;
        };
        if !disabled(&pred(s, e)) {
            i = j;
            continue;
        }
        // Further attributes on the same item.
        loop {
            j = ws(b, j);
            if b.get(j) == Some(&b'#') && b.get(ws(b, j + 1)) == Some(&b'[') {
                j = matching(b, ws(b, j + 1), b'[', b']');
            } else {
                break;
            }
        }
        let item = j;
        let head = String::from_utf8_lossy(&b[item..b.len().min(item + 200)]).into_owned();
        let is_item = head
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty())
            .find(|w| {
                !matches!(
                    *w,
                    "pub"
                        | "crate"
                        | "super"
                        | "self"
                        | "in"
                        | "unsafe"
                        | "async"
                        | "extern"
                        | "default"
                )
            })
            .is_some_and(|w| ITEM_WORDS.contains(&w));
        let (mut paren, mut angle, mut end) = (0i64, 0i64, b.len());
        let mut k = item;
        while k < b.len() {
            let prev = if k > item { b[k - 1] } else { b' ' };
            match b[k] {
                b'(' | b'[' => paren += 1,
                b')' | b']' if paren == 0 => {
                    end = k;
                    break;
                }
                b')' | b']' => paren -= 1,
                b'<' if paren == 0 => angle += 1,
                b'>' if paren == 0 && prev != b'-' && prev != b'=' => angle = (angle - 1).max(0),
                b';' if paren == 0 => {
                    end = k + 1;
                    let decl = String::from_utf8_lossy(&b[item..k]);
                    let words: Vec<&str> = decl.split_whitespace().collect();
                    if let Some(p) = words.iter().position(|w| *w == "mod")
                        && let Some(name) = words.get(p + 1)
                        && p + 2 == words.len()
                    {
                        out.test_mods.push((*name).to_string());
                    }
                    break;
                }
                b',' if paren == 0 && angle == 0 && !is_item => {
                    end = k + 1;
                    break;
                }
                b'{' if paren == 0 => {
                    end = matching(b, k, b'{', b'}');
                    break;
                }
                b'}' if paren == 0 => {
                    end = k;
                    break;
                }
                _ => {}
            }
            k += 1;
        }
        let (l0, l1) = (line_of(&starts, i), line_of(&starts, end.max(i + 1) - 1));
        for t in &mut test_line[l0..=l1] {
            *t = true;
        }
        i = end.max(i + 1);
    }
    Masked {
        text: m,
        test_line,
        test_only: out.test_only,
        test_mods: out.test_mods,
    }
}

/// Classify the lines of one Rust source file.
pub fn classify(src: &str) -> FileLines {
    let a = analyse(src);
    let m = &a.text;
    let starts = line_starts(m);
    let mut out = FileLines {
        test_mods: a.test_mods.clone(),
        test_only: a.test_only,
        ..FileLines::default()
    };
    for (n, s) in starts.iter().enumerate() {
        let e = starts.get(n + 1).copied().unwrap_or(m.len());
        if m[*s..e].trim().is_empty() {
            continue;
        }
        if a.is_test(n) {
            out.tests += 1;
        } else {
            out.production += 1;
        }
    }
    out
}

/// Non-blank, non-comment lines of a whole file.
pub fn code_lines(src: &str) -> u64 {
    mask(src).lines().filter(|l| !l.trim().is_empty()).count() as u64
}

fn generated_marker(src: &str) -> bool {
    src.lines()
        .take(5)
        .any(|l| l.contains("@generated") || l.contains("DO NOT EDIT"))
}

/// Glob match on `/`-separated paths: `**` spans segments, `*` stays in one.
pub fn glob(pattern: &str, path: &str) -> bool {
    fn seg(p: &[u8], s: &[u8]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(b'*') => (0..=s.len()).any(|k| seg(&p[1..], &s[k..])),
            Some(c) => s.first() == Some(c) && seg(&p[1..], &s[1..]),
        }
    }
    fn go(p: &[&str], s: &[&str]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(&"**") => (0..=s.len()).any(|k| go(&p[1..], &s[k..])),
            Some(x) => !s.is_empty() && seg(x.as_bytes(), s[0].as_bytes()) && go(&p[1..], &s[1..]),
        }
    }
    let p: Vec<&str> = pattern.trim_end_matches('/').split('/').collect();
    let s: Vec<&str> = path.split('/').collect();
    go(&p, &s) || (pattern.ends_with('/') && s.len() > p.len() && go(&p, &s[..p.len()]))
}

// ------------------------------------------------------------ counting

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    pub production: u64,
    pub lifted: u64,
    pub generated: u64,
    pub tests: u64,
    pub fixture_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rule: String,
    pub scope: String,
    pub detail: String,
}

pub(crate) fn rel(repo: &Path, p: &Path) -> String {
    p.strip_prefix(repo)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

pub(crate) fn walk(
    dir: &Path,
    skip: &BTreeSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let ft = e.file_type().map_err(|x| format!("{}: {x}", p.display()))?;
        if ft.is_dir() {
            if name == "target" || name.starts_with('.') || skip.contains(&p) {
                continue;
            }
            walk(&p, skip, out)?;
        } else if ft.is_file() {
            out.push(p);
        }
    }
    Ok(())
}

/// The module directory a file's `mod x;` children live in.
pub(crate) fn mod_dir(file: &Path) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new("")).to_path_buf();
    match file.file_name().and_then(|n| n.to_str()) {
        Some("lib.rs" | "main.rs" | "mod.rs") => parent,
        _ => parent.join(file.file_stem().unwrap_or_default()),
    }
}

/// Count one crate directory. `others` are other members' directories.
pub fn count_crate(
    repo: &Path,
    dir: &Path,
    others: &BTreeSet<PathBuf>,
    generated: &[String],
    lifted: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
    scope: &str,
) -> Result<Counts, String> {
    let mut files = Vec::new();
    walk(dir, others, &mut files)?;
    let mut c = Counts::default();
    let mut sources: Vec<(PathBuf, String)> = Vec::new();
    for f in files {
        let within = rel(dir, &f);
        if within.split('/').any(|s| s == "fixtures") {
            c.fixture_bytes += fs::metadata(&f)
                .map_err(|e| format!("{}: {e}", f.display()))?
                .len();
            continue;
        }
        if f.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let text = fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let first = within.split('/').next().unwrap_or("");
        let repo_rel = rel(repo, &f);
        if matches!(first, "tests" | "benches" | "examples") {
            c.tests += code_lines(&text);
        } else if generated.iter().any(|g| glob(g, &repo_rel)) {
            c.generated += code_lines(&text);
        } else {
            if generated_marker(&text) {
                violations.push(Violation {
                    rule: "loc/generated-unmarked".into(),
                    scope: scope.into(),
                    detail: format!(
                        "{repo_rel} is marked generated but lies outside every [generated] path"
                    ),
                });
            }
            sources.push((f, text));
        }
    }
    let classified: Vec<(PathBuf, FileLines)> = sources
        .iter()
        .map(|(f, t)| (f.clone(), classify(t)))
        .collect();
    let mut test_files = BTreeSet::new();
    for (f, l) in &classified {
        for m in &l.test_mods {
            let d = mod_dir(f);
            test_files.insert(d.join(format!("{m}.rs")));
            test_files.insert(d.join(m).join("mod.rs"));
        }
    }
    for (f, l) in &classified {
        if test_files.contains(f) {
            c.tests += l.production + l.tests;
            continue;
        }
        c.tests += l.tests;
        c.production += l.production;
        if lifted.contains(&rel(repo, f)) {
            c.lifted += l.production;
        }
    }
    Ok(c)
}

// ------------------------------------------------------------ the check

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub caps: PathBuf,
    pub lifts: PathBuf,
    pub base: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub crates: BTreeMap<String, (Option<u64>, Counts, String)>,
    pub groups: Vec<(String, Vec<String>, u64, u64, String)>,
    pub violations: Vec<Violation>,
}

impl Report {
    pub fn rules_hit(&self) -> BTreeSet<&str> {
        self.violations.iter().map(|v| v.rule.as_str()).collect()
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
            "check": "loc",
            "crates": self.crates.iter().map(|(name, (cap, c, status))| json!({
                "crate": name, "cap": cap, "production": c.production, "lifted": c.lifted,
                "generated": c.generated, "tests": c.tests, "fixture_bytes": c.fixture_bytes, "status": status,
            })).collect::<Vec<_>>(),
            "groups": self.groups.iter().map(|(name, crates, cap, production, status)| json!({
                "group": name, "crates": crates, "cap": cap, "production": production, "status": status,
            })).collect::<Vec<_>>(),
            "violations": self.violations.iter().map(|v| json!({
                "check": "loc", "rule": v.rule, "crate": v.scope, "detail": v.detail,
            })).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

pub fn load_caps(p: &Path) -> Result<Caps, String> {
    let caps: Caps =
        toml::from_str(&fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?)
            .map_err(|e| format!("{}: {e}", p.display()))?;
    let mut seen = BTreeSet::new();
    for n in caps
        .crates
        .iter()
        .map(|r| &r.name)
        .chain(caps.group.iter().map(|g| &g.name))
        .chain(caps.uncapped.iter().map(|u| &u.name))
    {
        if !seen.insert(n.clone()) {
            return Err(format!("{}: {n} has two rows", p.display()));
        }
    }
    for g in &caps.group {
        for c in &g.crates {
            if !seen.insert(c.clone()) {
                return Err(format!(
                    "{}: {c} is in group {} and has another row",
                    p.display(),
                    g.name
                ));
            }
        }
    }
    let mut ids = BTreeSet::new();
    for r in &caps.record {
        if !ids.insert(&r.id) {
            return Err(format!(
                "{}: record {} is declared twice",
                p.display(),
                r.id
            ));
        }
    }
    Ok(caps)
}

/// Workspace members: (name, manifest directory).
pub fn members(repo: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(repo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let m: Json =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let ids: BTreeSet<&str> = m["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .collect();
    let mut v: Vec<(String, PathBuf)> = m["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["id"].as_str().is_some_and(|i| ids.contains(i)))
        .filter_map(|p| {
            let dir = Path::new(p["manifest_path"].as_str()?)
                .parent()?
                .to_path_buf();
            Some((p["name"].as_str()?.to_string(), dir))
        })
        .collect();
    v.sort();
    Ok(v)
}

fn allowed<'a>(
    caps: &'a Caps,
    row_record: &str,
    scope: &str,
    production: u64,
) -> Option<&'a Record> {
    caps.record
        .iter()
        .find(|r| r.id == row_record && r.scope == scope && r.reviewed() && r.allows >= production)
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let caps = load_caps(&opt.caps).map_err(|e| (EXIT_USAGE, e))?;
    let base = match &opt.base {
        Some(p) => Some(load_caps(p).map_err(|e| (EXIT_USAGE, e))?),
        None => None,
    };
    let lifted: BTreeSet<String> = match fs::read_to_string(&opt.lifts) {
        Ok(t) => toml::from_str::<Lifts>(&t)
            .map_err(|e| (EXIT_USAGE, format!("{}: {e}", opt.lifts.display())))?
            .lift
            .into_iter()
            .map(|l| l.local_path)
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
        Err(e) => return Err((EXIT_IO, format!("{}: {e}", opt.lifts.display()))),
    };
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let members = members(&repo).map_err(|e| (EXIT_USAGE, e))?;
    let dirs: BTreeSet<PathBuf> = members.iter().map(|(_, d)| d.clone()).collect();
    let mut report = Report::default();
    let mut counts: BTreeMap<String, Counts> = BTreeMap::new();
    for (name, dir) in &members {
        let others: BTreeSet<PathBuf> = dirs.iter().filter(|d| *d != dir).cloned().collect();
        let c = count_crate(
            &repo,
            dir,
            &others,
            &caps.generated.paths,
            &lifted,
            &mut report.violations,
            name,
        )
        .map_err(|e| (EXIT_IO, e))?;
        counts.insert(name.clone(), c);
    }
    let in_group: BTreeMap<&str, &GroupRow> = caps
        .group
        .iter()
        .flat_map(|g| g.crates.iter().map(move |c| (c.as_str(), g)))
        .collect();
    for (name, c) in &counts {
        let (cap, status) = if let Some(row) = caps.crates.iter().find(|r| &r.name == name) {
            let status = if c.production <= row.cap {
                "ok".to_string()
            } else if let Some(r) = allowed(&caps, &row.record, name, c.production) {
                format!("allowed:{}", r.id)
            } else {
                report.violations.push(Violation {
                    rule: "loc/over-cap".into(),
                    scope: name.clone(),
                    detail: format!(
                        "{} production lines exceed the cap of {} with no budget-protocol record allowing them",
                        c.production, row.cap
                    ),
                });
                "over-cap".to_string()
            };
            (Some(row.cap), status)
        } else if let Some(g) = in_group.get(name.as_str()) {
            (None, format!("group:{}", g.name))
        } else if caps.uncapped.iter().any(|u| &u.name == name) {
            (None, "uncapped".to_string())
        } else {
            report.violations.push(Violation {
                rule: "loc/unknown-crate".into(),
                scope: name.clone(),
                detail:
                    "workspace member with no cap row, group or uncapped row in the caps registry"
                        .into(),
            });
            (None, "unknown".to_string())
        };
        report.crates.insert(name.clone(), (cap, c.clone(), status));
    }
    for g in &caps.group {
        let production: u64 = g
            .crates
            .iter()
            .filter_map(|c| counts.get(c))
            .map(|c| c.production)
            .sum();
        let status = if production <= g.cap {
            "ok".to_string()
        } else if let Some(r) = allowed(&caps, &g.record, &g.name, production) {
            format!("allowed:{}", r.id)
        } else {
            report.violations.push(Violation {
                rule: "loc/over-cap".into(),
                scope: g.name.clone(),
                detail: format!(
                    "group {} ({}): {production} production lines exceed the group cap of {}",
                    g.name,
                    g.crates.join(", "),
                    g.cap
                ),
            });
            "over-cap".to_string()
        };
        report
            .groups
            .push((g.name.clone(), g.crates.clone(), g.cap, production, status));
    }
    if let Some(base) = base {
        let old: BTreeMap<&str, u64> = base
            .crates
            .iter()
            .map(|r| (r.name.as_str(), r.cap))
            .chain(base.group.iter().map(|g| (g.name.as_str(), g.cap)))
            .collect();
        let now = caps
            .crates
            .iter()
            .map(|r| (&r.name, r.cap, &r.record))
            .chain(caps.group.iter().map(|g| (&g.name, g.cap, &g.record)));
        for (name, cap, record) in now {
            let Some(&was) = old.get(name.as_str()) else {
                continue;
            };
            if was == cap {
                continue;
            }
            let ok = caps
                .record
                .iter()
                .any(|r| &r.id == record && &r.scope == name && r.reviewed() && r.allows == cap);
            if !ok {
                report.violations.push(Violation {
                    rule: "loc/cap-changed-unreviewed".into(),
                    scope: name.clone(),
                    detail: format!(
                        "cap {was} -> {cap} with no reviewed budget-protocol record (responsibility, verification, reviewed_by) allowing {cap}"
                    ),
                });
            }
        }
    }
    report.violations.sort();
    report.violations.dedup();
    Ok(report)
}

/// `cargo xtask loc [--repo <dir>] [--caps <toml>] [--lifts <toml>]
/// [--base <toml>] [--out <json>]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        caps: PathBuf::from("registries/loc_caps.toml"),
        lifts: PathBuf::from("registries/lifts.toml"),
        base: None,
    };
    let mut out = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(v) = it.next() else {
            eprintln!("loc: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(v),
            "--caps" => opt.caps = PathBuf::from(v),
            "--lifts" => opt.lifts = PathBuf::from(v),
            "--base" => opt.base = Some(PathBuf::from(v)),
            "--out" => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("loc: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("loc: {e}");
            return ExitCode::from(code);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("loc: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "loc: {} crate(s), {} group(s), {} violation(s)",
        report.crates.len(),
        report.groups.len(),
        report.violations.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_blanks_comments_and_literals() {
        let src = "let a = \"// not a comment\"; // comment\n/* block\n still */ let b = '{';\nlet c = r#\"{\"#; 'l: loop {}\n";
        let m = mask(src);
        assert_eq!(m.lines().count(), 4);
        assert!(!m.contains("comment") && !m.contains("block"));
        assert_eq!(m.matches('{').count(), 1, "{m}");
        assert!(m.contains("'l: loop {}"));
    }

    #[test]
    fn classify_cfg_test_items_and_mods() {
        let src = "pub fn a() {}\n\n// comment\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() { let _ = \"}\"; }\n}\n#[cfg(test)]\nmod more;\npub fn b() {}\n";
        let l = classify(src);
        assert_eq!((l.production, l.tests), (2, 7));
        assert_eq!(l.test_mods, ["more"]);
    }

    #[test]
    fn cfg_field_and_arm_extent() {
        let src = "struct S {\n    #[cfg(test)]\n    a: u32,\n    b: u32,\n}\nfn f(x: u8) -> u8 {\n    match x {\n        #[cfg(test)]\n        0 => 1,\n        _ => 2,\n    }\n}\n";
        let a = analyse(src);
        let t: Vec<usize> = (0..a.test_line.len())
            .filter(|n| a.is_test(*n))
            .map(|n| n + 1)
            .collect();
        assert_eq!(t, [2, 3, 8, 9]);
        let feat = analyse_with("#[cfg(feature = \"x\")]\nfn g() {}\nfn h() {}\n", &|p| {
            p.contains("\"x\"")
        });
        assert!(feat.is_test(1) && !feat.is_test(2));
    }

    #[test]
    fn glob_segments() {
        assert!(glob(
            "crates/*/src/generated/**",
            "crates/beta/src/generated/a/b.rs"
        ));
        assert!(glob("crates/beta/src/gen.rs", "crates/beta/src/gen.rs"));
        assert!(glob("crates/beta/gen/", "crates/beta/gen/x.rs"));
        assert!(!glob("crates/*/src/generated/**", "crates/beta/src/x.rs"));
    }
}

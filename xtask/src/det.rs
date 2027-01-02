//! `cargo xtask check-det` (BD-0003.1; plan §35.2, §36).
//!
//! Scans every workspace member listed under `[strict]` in
//! `registries/determinism.toml` for the hidden inputs that break replay:
//!
//! - `det/ambient-time`: a path to `std::time::SystemTime` or
//!   `std::time::Instant`, or a clock read (`SystemTime::now`,
//!   `Instant::now`, `Utc::now`, `Local::now`, `OffsetDateTime::now_utc`,
//!   `now_local`). Clock reads in the strict crate's normal-dependency
//!   closure (proc-macro packages excluded) are charged to the strict crate.
//! - `det/entropy`: `getrandom`, `thread_rng`, `ThreadRng`, `OsRng`,
//!   `from_entropy`, `from_os_rng`, `RandomState`, `rand::random`,
//!   `rand::rng`; through the closure: their calls and `RandomState::new`.
//! - `det/output-order`: iteration (`iter`, `keys`, `values`, `into_iter`,
//!   `drain`, `for … in`) of a binding, parameter or field whose type or
//!   initialiser names a hash container. Any such iteration in a strict
//!   crate is treated as reaching output (HYPOTHESIS: the check does not
//!   follow data flow); use a `BTreeMap`, a sorted vector or an exception.
//! - `det/float-path`: `f32`/`f64` or a float literal in a strict crate not
//!   registered under `[t2]` (offline generators, §36.1).
//! - `det/undeclared-class`: a strict crate whose `Cargo.toml` has no
//!   `[package.metadata.frr] determinism = "D0".."D4"` (§36.1; read from
//!   crate metadata until `frr_core::Determinism` exists).
//! - `det/exception-without-evidence`: an `[[exception]]` row whose
//!   `evidence` is not a repository file. A row whose evidence resolves
//!   suppresses its rule's findings in its file of its crate.
//!
//! The scan is lexical over the comment- and literal-masked source (shared
//! with `xtask loc`), outside `#[cfg(test)]` code, `tests/`, `benches/`,
//! `examples/`, `fixtures/` and `build.rs`. Output: one JSON line per
//! finding (`check`, `rule`, `crate`, `path`, `span`, `fixture`, `detail`)
//! on stdout, sorted; exit 0 clean, 2 usage, 3 findings, 5 I/O.

use crate::deps::CargoEnv;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::loc;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

/// The §36.1 classes.
pub const CLASSES: [&str; 5] = ["D0", "D1", "D2", "D3", "D4"];

pub const RULES: [&str; 6] = [
    "det/ambient-time",
    "det/entropy",
    "det/output-order",
    "det/float-path",
    "det/undeclared-class",
    "det/exception-without-evidence",
];

// ------------------------------------------------------------ registry

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    #[serde(default)]
    pub strict: CrateList,
    #[serde(default)]
    pub t2: CrateList,
    #[serde(default)]
    pub exception: Vec<Exception>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrateList {
    #[serde(default)]
    pub crates: Vec<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub id: String,
    #[serde(rename = "crate")]
    pub krate: String,
    pub rule: String,
    /// Repo-relative file (or `<package>@<version>/<file>` for a dependency).
    pub path: String,
    pub reason: String,
    /// Repo-relative path of the evidence file.
    pub evidence: String,
}

pub fn load_registry(p: &Path) -> Result<Registry, String> {
    let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let r: Registry = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    for list in [&r.strict.crates, &r.t2.crates] {
        let mut seen = BTreeSet::new();
        for c in list {
            if !seen.insert(c) {
                return Err(format!("{}: {c} is listed twice", p.display()));
            }
        }
    }
    let mut ids = BTreeSet::new();
    for e in &r.exception {
        if !ids.insert(&e.id) {
            return Err(format!(
                "{}: exception {} is declared twice",
                p.display(),
                e.id
            ));
        }
        if !RULES[..4].contains(&e.rule.as_str()) {
            return Err(format!(
                "{}: exception {}: rule {} cannot be excepted",
                p.display(),
                e.id,
                e.rule
            ));
        }
    }
    Ok(r)
}

// ------------------------------------------------------------ lexing

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tok {
    Ident(String),
    Num { float: bool },
    PathSep,
    Punct(char),
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub(crate) tok: Tok,
    pub(crate) line: usize,
    pub(crate) col: usize,
}

impl Token {
    pub(crate) fn ident(&self) -> Option<&str> {
        match &self.tok {
            Tok::Ident(s) => Some(s),
            _ => None,
        }
    }
    pub(crate) fn is(&self, c: char) -> bool {
        self.tok == Tok::Punct(c)
    }
}

const INT_SUFFIXES: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// Tokens of masked source; lines and columns (1-based, in characters) are
/// those of the original, since masking keeps one character for one.
pub(crate) fn tokens(m: &str) -> Vec<Token> {
    let c: Vec<char> = m.chars().collect();
    let word = |x: char| x.is_alphanumeric() || x == '_';
    let (mut line, mut col) = (1usize, 1usize);
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        let at = col;
        let mut j = i + 1;
        let tok = if ch.is_alphabetic() || ch == '_' {
            while j < c.len() && word(c[j]) {
                j += 1;
            }
            let mut text: String = c[i..j].iter().collect();
            if text == "r"
                && c.get(j) == Some(&'#')
                && c.get(j + 1).is_some_and(|x| x.is_alphabetic() || *x == '_')
            {
                let mut k = j + 1;
                while k < c.len() && word(c[k]) {
                    k += 1;
                }
                text = c[j + 1..k].iter().collect();
                j = k;
            }
            Tok::Ident(text)
        } else if ch.is_ascii_digit() {
            let tuple_index = out.last().is_some_and(|t| t.is('.'));
            let radix = ch == '0' && matches!(c.get(i + 1), Some('x' | 'o' | 'b'));
            while j < c.len() && word(c[j]) {
                j += 1;
            }
            let mut float = false;
            if !radix && !tuple_index {
                if c.get(j) == Some(&'.') && c.get(j + 1).is_some_and(char::is_ascii_digit) {
                    float = true;
                    j += 1;
                    while j < c.len() && word(c[j]) {
                        j += 1;
                    }
                }
                if matches!(c[j - 1], 'e' | 'E')
                    && matches!(c.get(j), Some('+' | '-'))
                    && c.get(j + 1).is_some_and(char::is_ascii_digit)
                {
                    j += 1;
                    while j < c.len() && word(c[j]) {
                        j += 1;
                    }
                }
                let text: String = c[i..j].iter().collect();
                let body = INT_SUFFIXES
                    .iter()
                    .find_map(|s| text.strip_suffix(s))
                    .unwrap_or(&text);
                float = float
                    || text.ends_with("f32")
                    || text.ends_with("f64")
                    || body.contains(['e', 'E']);
            }
            Tok::Num { float }
        } else if ch == ':' && c.get(i + 1) == Some(&':') {
            j = i + 2;
            Tok::PathSep
        } else {
            Tok::Punct(ch)
        };
        col += j - i;
        i = j;
        out.push(Token { tok, line, col: at });
    }
    out
}

/// A path as written: segments, the position of its first segment (of the
/// leaf for a `use` tree), and whether it is called or imported.
#[derive(Debug, Clone)]
pub(crate) struct PathRef {
    pub(crate) segs: Vec<String>,
    pub(crate) line: usize,
    pub(crate) col: usize,
    pub(crate) call: bool,
    pub(crate) in_use: bool,
}

impl PathRef {
    fn has(&self, s: &str) -> bool {
        self.segs.iter().any(|x| x == s)
    }
    fn window(&self, a: &str, b: &str) -> bool {
        self.segs.windows(2).any(|w| w[0] == a && w[1] == b)
    }
    fn ends(&self, a: &str, b: &str) -> bool {
        self.segs.len() >= 2
            && self.segs[self.segs.len() - 2] == a
            && self.segs[self.segs.len() - 1] == b
    }
}

/// Expand a `use` tree starting at `i`; returns the index after it.
fn use_tree(t: &[Token], mut i: usize, prefix: Vec<String>, out: &mut Vec<PathRef>) -> usize {
    let mut segs = prefix;
    let mut at = t.get(i).map(|x| (x.line, x.col)).unwrap_or((0, 0));
    if t.get(i).is_some_and(|x| x.tok == Tok::PathSep) {
        i += 1;
    }
    while let Some(tok) = t.get(i) {
        if let Some(s) = tok.ident() {
            segs.push(s.to_string());
            at = (tok.line, tok.col);
            i += 1;
            if t.get(i).is_some_and(|x| x.tok == Tok::PathSep) {
                i += 1;
                continue;
            }
            break;
        } else if tok.is('{') {
            i += 1;
            while let Some(x) = t.get(i) {
                if x.is('}') {
                    i += 1;
                    break;
                }
                if x.is(',') {
                    i += 1;
                    continue;
                }
                let before = i;
                i = use_tree(t, i, segs.clone(), out);
                if i == before {
                    i += 1;
                }
            }
            return i;
        } else if tok.is('*') {
            segs.push("*".into());
            i += 1;
            break;
        } else {
            break;
        }
    }
    if t.get(i).and_then(Token::ident) == Some("as") {
        i += 2;
    }
    if !segs.is_empty() {
        out.push(PathRef {
            segs,
            line: at.0,
            col: at.1,
            call: false,
            in_use: true,
        });
    }
    i
}

pub(crate) fn paths(t: &[Token]) -> Vec<PathRef> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let after_sep_or_dot = i > 0 && (t[i - 1].tok == Tok::PathSep || t[i - 1].is('.'));
        if t[i].ident() == Some("use") && !after_sep_or_dot {
            let mut j = use_tree(t, i + 1, Vec::new(), &mut out);
            while j < t.len() && !t[j].is(';') {
                j += 1;
            }
            i = j + 1;
            continue;
        }
        let declared = i > 0 && t[i - 1].ident() == Some("fn");
        let starts = t[i].ident().is_some() && !after_sep_or_dot && !declared;
        if !starts {
            i += 1;
            continue;
        }
        let (line, col) = (t[i].line, t[i].col);
        let mut segs = vec![t[i].ident().unwrap_or_default().to_string()];
        let mut j = i + 1;
        while j < t.len() && t[j].tok == Tok::PathSep {
            if t.get(j + 1).is_some_and(|x| x.is('<')) {
                // Turbofish: skip the generic arguments.
                let mut depth = 0i64;
                let mut k = j + 1;
                while k < t.len() {
                    if t[k].is('<') {
                        depth += 1;
                    } else if t[k].is('>') {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    k += 1;
                }
                j = k + 1;
                continue;
            }
            match t.get(j + 1).and_then(Token::ident) {
                Some(s) => {
                    segs.push(s.to_string());
                    j += 2;
                }
                None => break,
            }
        }
        let call = t.get(j).is_some_and(|x| x.is('('));
        out.push(PathRef {
            segs,
            line,
            col,
            call,
            in_use: false,
        });
        i = j;
    }
    out
}

// ------------------------------------------------------------ rules

const NOW_CALLS: [(&str, &str); 6] = [
    ("SystemTime", "now"),
    ("Instant", "now"),
    ("Utc", "now"),
    ("Local", "now"),
    ("OffsetDateTime", "now_utc"),
    ("OffsetDateTime", "now_local"),
];

const ENTROPY: [&str; 6] = [
    "thread_rng",
    "ThreadRng",
    "OsRng",
    "from_entropy",
    "from_os_rng",
    "RandomState",
];

const HASH: [&str; 8] = [
    "HashMap",
    "HashSet",
    "FxHashMap",
    "FxHashSet",
    "AHashMap",
    "AHashSet",
    "DashMap",
    "DashSet",
];

const ITER: [&str; 9] = [
    "iter",
    "iter_mut",
    "keys",
    "values",
    "values_mut",
    "into_iter",
    "drain",
    "into_keys",
    "into_values",
];

fn clock_read(p: &PathRef) -> bool {
    NOW_CALLS.iter().any(|(a, b)| p.ends(a, b))
}

/// `own`: the strict crate's code; otherwise a dependency's.
fn ambient_time(p: &PathRef, own: bool) -> bool {
    clock_read(p) || (own && (p.window("time", "SystemTime") || p.window("time", "Instant")))
}

fn entropy(p: &PathRef, own: bool) -> bool {
    let named = p.segs.first().is_some_and(|s| s == "getrandom")
        || ENTROPY.iter().any(|e| p.has(e))
        || p.ends("rand", "random")
        || p.ends("rand", "rng");
    if own {
        return named;
    }
    // Through the closure: a use, not a mention in a type or an import.
    !p.in_use && named && (p.call || p.has("OsRng") || p.ends("RandomState", "new"))
}

/// Names bound to a hash container in this file.
fn hash_names(t: &[Token]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let hashy = |toks: &[Token]| {
        toks.iter()
            .any(|x| x.ident().is_some_and(|s| HASH.contains(&s)))
    };
    for i in 0..t.len() {
        let Some(name) = t[i].ident() else { continue };
        let prev_sep = i > 0 && t[i - 1].tok == Tok::PathSep;
        // `name: Type` in a let, a parameter or a field.
        if !prev_sep && t.get(i + 1).is_some_and(|x| x.is(':')) {
            let mut depth = 0i64;
            let mut j = i + 2;
            while j < t.len() {
                let x = &t[j];
                if x.is('<') || x.is('(') || x.is('[') {
                    depth += 1;
                } else if x.is('>') || x.is(')') || x.is(']') {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                } else if depth == 0
                    && (x.is(',') || x.is(';') || x.is('=') || x.is('{') || x.is('}') || x.is('|'))
                {
                    break;
                }
                j += 1;
            }
            if hashy(&t[i + 2..j.min(t.len())]) {
                names.insert(name.to_string());
            }
        }
        // `let [mut] name = …;` whose initialiser names a hash container.
        if name == "let" {
            let mut k = i + 1;
            if t.get(k).and_then(Token::ident) == Some("mut") {
                k += 1;
            }
            if let Some(n) = t.get(k).and_then(Token::ident)
                && t.get(k + 1).is_some_and(|x| x.is('='))
            {
                let mut depth = 0i64;
                let mut j = k + 2;
                while j < t.len() {
                    let x = &t[j];
                    if x.is('(') || x.is('[') || x.is('{') {
                        depth += 1;
                    } else if x.is(')') || x.is(']') || x.is('}') {
                        depth -= 1;
                    } else if depth == 0 && x.is(';') {
                        break;
                    }
                    j += 1;
                }
                if hashy(&t[k + 2..j.min(t.len())]) {
                    names.insert(n.to_string());
                }
            }
        }
    }
    names
}

/// (line, col, name) of each iteration of a hash-bound name.
fn hash_iterations(t: &[Token]) -> Vec<(usize, usize, String)> {
    let names = hash_names(t);
    let mut out = Vec::new();
    for i in 0..t.len() {
        let Some(name) = t[i].ident() else { continue };
        if names.contains(name)
            && t.get(i + 1).is_some_and(|x| x.is('.'))
            && t.get(i + 2)
                .and_then(Token::ident)
                .is_some_and(|m| ITER.contains(&m))
        {
            out.push((t[i].line, t[i].col, name.to_string()));
        }
        if name == "in" {
            let mut k = i + 1;
            while t.get(k).is_some_and(|x| x.is('&'))
                || t.get(k).and_then(Token::ident) == Some("mut")
            {
                k += 1;
            }
            while t.get(k).and_then(Token::ident) == Some("self")
                && t.get(k + 1).is_some_and(|x| x.is('.'))
            {
                k += 2;
            }
            if let Some(n) = t.get(k).and_then(Token::ident)
                && names.contains(n)
                && t.get(k + 1).is_some_and(|x| x.is('{'))
            {
                out.push((t[k].line, t[k].col, n.to_string()));
            }
        }
    }
    out
}

/// Enabled features per package id.
type Features = BTreeMap<String, BTreeSet<String>>;

/// Packages by id, normal dependencies by id, enabled features by id.
type Meta = (
    BTreeMap<String, Pkg>,
    BTreeMap<String, Vec<String>>,
    Features,
);

/// A dependency finding: rule, line, column, what, displayed path.
type DepHit = (String, usize, usize, String, String);

#[derive(Debug)]
enum Cfg {
    Name(String),
    Pair(String, String),
    Not(Box<Cfg>),
    All(Vec<Cfg>),
    Any(Vec<Cfg>),
}

fn parse_cfg(pred: &str) -> Option<Cfg> {
    let c: Vec<char> = pred.chars().collect();
    let mut toks: Vec<String> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_whitespace() {
            i += 1;
        } else if c[i] == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            toks.push(c[i..(j + 1).min(c.len())].iter().collect());
            i = j + 1;
        } else if c[i].is_alphanumeric() || c[i] == '_' {
            let mut j = i;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
                j += 1;
            }
            toks.push(c[i..j].iter().collect());
            i = j;
        } else {
            toks.push(c[i].to_string());
            i += 1;
        }
    }
    fn one(t: &[String], i: &mut usize) -> Option<Cfg> {
        let name = t.get(*i)?.clone();
        *i += 1;
        match t.get(*i).map(String::as_str) {
            Some("(") => {
                *i += 1;
                let mut args = Vec::new();
                while t.get(*i).map(String::as_str) != Some(")") {
                    args.push(one(t, i)?);
                    if t.get(*i).map(String::as_str) == Some(",") {
                        *i += 1;
                    }
                }
                *i += 1;
                match name.as_str() {
                    "not" if args.len() == 1 => Some(Cfg::Not(Box::new(args.pop()?))),
                    "all" => Some(Cfg::All(args)),
                    "any" => Some(Cfg::Any(args)),
                    _ => None,
                }
            }
            Some("=") => {
                *i += 1;
                let v = t.get(*i)?.trim_matches('"').to_string();
                *i += 1;
                Some(Cfg::Pair(name, v))
            }
            _ => Some(Cfg::Name(name)),
        }
    }
    let mut i = 0;
    let c = one(&toks, &mut i)?;
    (i == toks.len()).then_some(c)
}

/// Whether the predicate holds in the scanned build: `Some(false)` for
/// `test`, `doc`, `miri` and features not enabled; `None` when unknown
/// (target and profile predicates count as possibly enabled).
fn cfg_eval(c: &Cfg, features: &BTreeSet<String>) -> Option<bool> {
    match c {
        Cfg::Name(n) => matches!(n.as_str(), "test" | "doc" | "miri").then_some(false),
        Cfg::Pair(k, v) => (k == "feature").then(|| features.contains(v)),
        Cfg::Not(x) => cfg_eval(x, features).map(|b| !b),
        Cfg::All(xs) => {
            let v: Vec<Option<bool>> = xs.iter().map(|x| cfg_eval(x, features)).collect();
            if v.contains(&Some(false)) {
                Some(false)
            } else if v.iter().all(|b| *b == Some(true)) {
                Some(true)
            } else {
                None
            }
        }
        Cfg::Any(xs) => {
            let v: Vec<Option<bool>> = xs.iter().map(|x| cfg_eval(x, features)).collect();
            if v.contains(&Some(true)) {
                Some(true)
            } else if v.iter().all(|b| *b == Some(false)) {
                Some(false)
            } else {
                None
            }
        }
    }
}

/// The code under `#[cfg(pred)]` is compiled out of the scanned build.
pub(crate) fn cfg_off(pred: &str, features: &BTreeSet<String>) -> bool {
    parse_cfg(pred).is_some_and(|c| cfg_eval(&c, features) == Some(false))
}

/// A finding before exceptions are applied.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub krate: String,
    pub rule: String,
    pub path: String,
    pub span: Option<(usize, usize)>,
    pub detail: String,
}

/// Findings of one file, one per (rule, line).
pub(crate) fn scan_file(
    src: &str,
    own: bool,
    floats: bool,
    features: &BTreeSet<String>,
) -> Vec<(String, usize, usize, String)> {
    let a = loc::analyse_with(src, &|p| cfg_off(p, features));
    let all = tokens(&a.text);
    let toks: Vec<Token> = all.into_iter().filter(|t| !a.is_test(t.line - 1)).collect();
    let mut hits: BTreeMap<(String, usize), (usize, String)> = BTreeMap::new();
    let mut add = |rule: &str, line: usize, col: usize, what: String| {
        hits.entry((rule.to_string(), line)).or_insert((col, what));
    };
    for p in paths(&toks) {
        if ambient_time(&p, own) {
            add("det/ambient-time", p.line, p.col, p.segs.join("::"));
        }
        if entropy(&p, own) {
            add("det/entropy", p.line, p.col, p.segs.join("::"));
        }
    }
    if own {
        for (line, col, name) in hash_iterations(&toks) {
            add(
                "det/output-order",
                line,
                col,
                format!("iteration of hash container `{name}`"),
            );
        }
    }
    if own && floats {
        for t in &toks {
            let float = matches!(t.tok, Tok::Num { float: true })
                || matches!(t.ident(), Some("f32" | "f64"));
            if float {
                add(
                    "det/float-path",
                    t.line,
                    t.col,
                    "float type or literal".into(),
                );
            }
        }
    }
    hits.into_iter()
        .map(|((rule, line), (col, what))| (rule, line, col, what))
        .collect()
}

// ------------------------------------------------------------ the check

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub registry: PathBuf,
    pub fixture: Option<String>,
    pub locked: bool,
    pub online: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub fixture: Option<String>,
    pub scanned: Vec<String>,
    pub absent: Vec<String>,
    pub dependencies: usize,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn rules_hit(&self) -> BTreeSet<&str> {
        self.findings.iter().map(|f| f.rule.as_str()).collect()
    }
    pub fn exit(&self) -> u8 {
        if self.findings.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
    pub fn line(&self, f: &Finding) -> Json {
        json!({
            "check": "check-det",
            "rule": f.rule,
            "crate": f.krate,
            "path": f.path,
            "span": f.span.map(|(l, c)| json!({"line": l, "col": c})),
            "fixture": self.fixture,
            "detail": f.detail,
        })
    }
    pub fn lines(&self) -> String {
        self.findings
            .iter()
            .map(|f| format!("{}\n", self.line(f)))
            .collect()
    }
    pub fn to_json(&self) -> Json {
        json!({
            "check": "check-det",
            "fixture": self.fixture,
            "scanned": self.scanned,
            "absent": self.absent,
            "dependencies": self.dependencies,
            "violations": self.findings.iter().map(|f| self.line(f)).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

pub(crate) struct Pkg {
    name: String,
    version: String,
    pub(crate) dir: PathBuf,
    lib_src: Option<PathBuf>,
    proc_macro: bool,
    pub(crate) member: bool,
    class: Option<String>,
}

fn metadata(repo: &Path, cargo: &CargoEnv, features: &[String]) -> Result<Meta, String> {
    let mut cmd = cargo.command(repo, &["metadata", "--format-version", "1"]);
    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }
    let out = cmd.output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let m: Json =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let members: BTreeSet<&str> = m["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .collect();
    let mut pkgs = BTreeMap::new();
    for p in m["packages"].as_array().into_iter().flatten() {
        let id = p["id"].as_str().unwrap_or_default().to_string();
        let dir = Path::new(p["manifest_path"].as_str().unwrap_or_default())
            .parent()
            .unwrap_or(Path::new(""))
            .to_path_buf();
        let targets = p["targets"].as_array().cloned().unwrap_or_default();
        let lib = targets.iter().find(|t| {
            t["kind"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|k| matches!(k.as_str(), Some("lib" | "rlib" | "proc-macro")))
        });
        let proc_macro = lib.is_some_and(|t| {
            t["kind"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|k| k == "proc-macro")
        });
        let lib_src = lib.and_then(|t| t["src_path"].as_str().map(PathBuf::from));
        pkgs.insert(
            id.clone(),
            Pkg {
                name: p["name"].as_str().unwrap_or_default().to_string(),
                version: p["version"].as_str().unwrap_or_default().to_string(),
                dir,
                lib_src,
                proc_macro,
                member: members.contains(id.as_str()),
                class: p["metadata"]["frr"]["determinism"]
                    .as_str()
                    .map(str::to_string),
            },
        );
    }
    let mut deps = BTreeMap::new();
    let mut feats = BTreeMap::new();
    for n in m["resolve"]["nodes"].as_array().into_iter().flatten() {
        let normal: Vec<String> = n["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| {
                d["dep_kinds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|k| k["kind"].is_null())
            })
            .filter_map(|d| d["pkg"].as_str().map(str::to_string))
            .collect();
        let id = n["id"].as_str().unwrap_or_default().to_string();
        let enabled = n["features"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_str)
            .map(str::to_string)
            .collect();
        feats.insert(id.clone(), enabled);
        deps.insert(id, normal);
    }
    Ok((pkgs, deps, feats))
}

/// Production `.rs` files under `dir`: no tests, benches, examples,
/// fixtures, build script, or out-of-line `#[cfg(test)]` module files.
fn sources(
    dir: &Path,
    skip: &BTreeSet<PathBuf>,
    crate_root: bool,
    features: &BTreeSet<String>,
) -> Result<Vec<(PathBuf, String)>, String> {
    let mut files = Vec::new();
    loc::walk(dir, skip, &mut files)?;
    let mut keep = Vec::new();
    for f in files {
        let within = loc::rel(dir, &f);
        let first = within.split('/').next().unwrap_or("");
        if f.extension().is_none_or(|x| x != "rs")
            || within.split('/').any(|s| s == "fixtures")
            || (crate_root
                && (matches!(first, "tests" | "benches" | "examples") || within == "build.rs"))
        {
            continue;
        }
        let text = fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        keep.push((f, text));
    }
    let mut test_files = BTreeSet::new();
    for (f, t) in &keep {
        for m in loc::analyse_with(t, &|p| cfg_off(p, features)).test_mods {
            let d = loc::mod_dir(f);
            test_files.insert(d.join(format!("{m}.rs")));
            test_files.insert(d.join(&m).join("mod.rs"));
        }
    }
    keep.retain(|(f, _)| !test_files.contains(f));
    Ok(keep)
}

fn show(repo: &Path, pkg: &Pkg, file: &Path) -> String {
    match file.strip_prefix(repo) {
        Ok(r) => r.to_string_lossy().replace('\\', "/"),
        Err(_) => format!("{}@{}/{}", pkg.name, pkg.version, loc::rel(&pkg.dir, file)),
    }
}

/// Visit only the library sources linked by the selected normal edges. The
/// caller supplies actual feature sets, not Cargo's workspace-wide union.
pub(crate) fn visit_selected(
    repo: &Path,
    root_features: &[String],
    selections: &BTreeSet<(&str, &str, &str)>,
    mut visit: impl FnMut(&str, &str, bool, &BTreeSet<String>) -> Result<(), String>,
) -> Result<(), String> {
    visit_libraries(
        repo,
        root_features,
        selections,
        |(name, _, _), source, pkg, features| {
            let dir = source
                .parent()
                .ok_or_else(|| format!("missing library directory for {name}"))?;
            let files = sources(dir, &BTreeSet::new(), false, features)?;
            if files.is_empty() {
                return Err(format!("no library sources for {name}"));
            }
            for (file, src) in files {
                visit(&show(repo, pkg, &file), &src, pkg.member, features)?;
            }
            Ok(())
        },
    )
}

/// Share the same unambiguous source lookup for all-features and kernel
/// audits. The caller selects which source files and public items to visit.
pub(crate) fn visit_libraries<'a>(
    repo: &Path,
    root_features: &[String],
    selections: &BTreeSet<(&'a str, &'a str, &'a str)>,
    mut visit: impl FnMut(
        (&'a str, &'a str, &'a str),
        &Path,
        &Pkg,
        &BTreeSet<String>,
    ) -> Result<(), String>,
) -> Result<(), String> {
    let cargo = CargoEnv {
        locked: true,
        ..CargoEnv::default()
    };
    let (packages, _, _) = metadata(repo, &cargo, root_features)?;
    for &(name, version, flags) in selections {
        let mut candidates = packages
            .values()
            .filter(|p| p.name == name && p.version == version);
        let pkg = candidates
            .next()
            .ok_or_else(|| format!("missing metadata for {name}@{version}"))?;
        if candidates.next().is_some() {
            return Err(format!("ambiguous source for {name}@{version}"));
        }
        let source = pkg
            .lib_src
            .as_ref()
            .ok_or_else(|| format!("missing library for {name}"))?;
        let enabled = flags
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        visit((name, version, flags), source, pkg, &enabled)?;
    }
    Ok(())
}

fn evidence_resolves(repo: &Path, evidence: &str) -> bool {
    let p = Path::new(evidence);
    !evidence.trim().is_empty()
        && p.is_relative()
        && !p
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        && repo.join(p).is_file()
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let reg = load_registry(&opt.registry).map_err(|e| (EXIT_USAGE, e))?;
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let cargo = CargoEnv {
        locked: opt.locked,
        online: opt.online,
        cargo_home: None,
    };
    let (pkgs, deps, feats) = metadata(&repo, &cargo, &[]).map_err(|e| (EXIT_USAGE, e))?;
    let none = BTreeSet::new();
    let member_dirs: BTreeSet<PathBuf> = pkgs
        .values()
        .filter(|p| p.member)
        .map(|p| p.dir.clone())
        .collect();
    let by_name: BTreeMap<&str, &String> = pkgs
        .iter()
        .filter(|(_, p)| p.member)
        .map(|(id, p)| (p.name.as_str(), id))
        .collect();
    let t2: BTreeSet<&str> = reg.t2.crates.iter().map(String::as_str).collect();
    let registry_path = loc::rel(
        &repo,
        &fs::canonicalize(&opt.registry).unwrap_or(opt.registry.clone()),
    );
    let mut report = Report {
        fixture: opt.fixture.clone(),
        ..Report::default()
    };
    let mut raw: Vec<Finding> = Vec::new();
    let mut dep_cache: BTreeMap<String, Vec<DepHit>> = BTreeMap::new();
    for name in &reg.strict.crates {
        let Some(&id) = by_name.get(name.as_str()) else {
            report.absent.push(name.clone());
            continue;
        };
        report.scanned.push(name.clone());
        let pkg = &pkgs[id];
        if !pkg.class.as_deref().is_some_and(|c| CLASSES.contains(&c)) {
            raw.push(Finding {
                krate: name.clone(),
                rule: "det/undeclared-class".into(),
                path: show(&repo, pkg, &pkg.dir.join("Cargo.toml")),
                span: None,
                detail: match &pkg.class {
                    Some(c) => format!(
                        "[package.metadata.frr] determinism = {c:?} is not one of D0..D4 (§36.1)"
                    ),
                    None => "no [package.metadata.frr] determinism class (D0..D4, §36.1)".into(),
                },
            });
        }
        let skip: BTreeSet<PathBuf> = member_dirs
            .iter()
            .filter(|d| **d != pkg.dir)
            .cloned()
            .collect();
        for (file, text) in sources(&pkg.dir, &skip, true, feats.get(id).unwrap_or(&none))
            .map_err(|e| (EXIT_IO, e))?
        {
            for (rule, line, col, what) in scan_file(
                &text,
                true,
                !t2.contains(name.as_str()),
                feats.get(id).unwrap_or(&none),
            ) {
                raw.push(Finding {
                    krate: name.clone(),
                    rule,
                    path: show(&repo, pkg, &file),
                    span: Some((line, col)),
                    detail: what,
                });
            }
        }
        // The normal-dependency closure, proc-macro packages excluded.
        let mut seen: BTreeSet<&String> = BTreeSet::from([id]);
        let mut queue: VecDeque<(&String, Vec<String>)> =
            VecDeque::from([(id, vec![name.clone()])]);
        while let Some((at, chain)) = queue.pop_front() {
            for d in deps.get(at).into_iter().flatten() {
                let Some(dp) = pkgs.get(d) else { continue };
                if dp.proc_macro || !seen.insert(d) {
                    continue;
                }
                let mut via = chain.clone();
                via.push(dp.name.clone());
                if !dep_cache.contains_key(d) {
                    let mut found = Vec::new();
                    if let Some(lib_dir) = dp.lib_src.as_deref().and_then(Path::parent) {
                        let skip: BTreeSet<PathBuf> = member_dirs
                            .iter()
                            .filter(|m| **m != dp.dir)
                            .cloned()
                            .collect();
                        for (file, text) in
                            sources(lib_dir, &skip, false, feats.get(d).unwrap_or(&none))
                                .map_err(|e| (EXIT_IO, e))?
                        {
                            for (rule, line, col, what) in
                                scan_file(&text, false, false, feats.get(d).unwrap_or(&none))
                            {
                                found.push((rule, line, col, what, show(&repo, dp, &file)));
                            }
                        }
                    }
                    dep_cache.insert(d.clone(), found);
                }
                for (rule, line, col, what, path) in &dep_cache[d] {
                    raw.push(Finding {
                        krate: name.clone(),
                        rule: rule.clone(),
                        path: path.clone(),
                        span: Some((*line, *col)),
                        detail: format!("{what}, reached through {}", via.join(" -> ")),
                    });
                }
                queue.push_back((d, via));
            }
        }
    }
    report.dependencies = dep_cache.len();
    let mut excepted: BTreeSet<(&str, &str, &str)> = BTreeSet::new();
    for e in &reg.exception {
        if evidence_resolves(&repo, &e.evidence) {
            excepted.insert((e.krate.as_str(), e.rule.as_str(), e.path.as_str()));
        } else {
            raw.push(Finding {
                krate: e.krate.clone(),
                rule: "det/exception-without-evidence".into(),
                path: registry_path.clone(),
                span: None,
                detail: format!(
                    "exception {} ({} in {}): evidence {:?} is not a file in the repository",
                    e.id, e.rule, e.path, e.evidence
                ),
            });
        }
    }
    raw.retain(|f| !excepted.contains(&(f.krate.as_str(), f.rule.as_str(), f.path.as_str())));
    raw.sort();
    raw.dedup();
    report.findings = raw;
    Ok(report)
}

/// `cargo xtask check-det [--repo <dir>] [--registry <toml>] [--fixture
/// <name>] [--out <json>] [--locked] [--online]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        registry: PathBuf::from("registries/determinism.toml"),
        fixture: None,
        locked: false,
        online: false,
    };
    let mut out = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--locked" => opt.locked = true,
            "--online" => opt.online = true,
            "--repo" | "--registry" | "--fixture" | "--out" => {
                let Some(v) = it.next() else {
                    eprintln!("check-det: {flag} needs a value");
                    return ExitCode::from(EXIT_USAGE);
                };
                match flag.as_str() {
                    "--repo" => opt.repo = PathBuf::from(v),
                    "--registry" => opt.registry = PathBuf::from(v),
                    "--fixture" => opt.fixture = Some(v.clone()),
                    _ => out = Some(PathBuf::from(v)),
                }
            }
            _ => {
                eprintln!("check-det: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("check-det: {e}");
            return ExitCode::from(code);
        }
    };
    if let Some(p) = &out
        && let Err(e) = fs::write(p, format!("{:#}\n", report.to_json()))
    {
        eprintln!("check-det: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{}", report.lines());
    eprintln!(
        "check-det: {} strict crate(s) scanned [{}], {} absent, {} dependency package(s), {} violation(s)",
        report.scanned.len(),
        report.scanned.join(", "),
        report.absent.len(),
        report.dependencies,
        report.findings.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(src: &str, own: bool, floats: bool) -> Vec<(String, usize)> {
        scan_file(src, own, floats, &BTreeSet::new())
            .into_iter()
            .map(|(r, l, _, _)| (r, l))
            .collect()
    }

    #[test]
    fn use_trees_expand() {
        let t = tokens(&loc::mask(
            "use std::{time::{self, Instant as I}, collections::HashMap};\n",
        ));
        let p: Vec<String> = paths(&t).iter().map(|p| p.segs.join("::")).collect();
        assert_eq!(
            p,
            [
                "std::time::self",
                "std::time::Instant",
                "std::collections::HashMap"
            ]
        );
    }

    #[test]
    fn literals_and_tuple_indices() {
        let floats = |s: &str| {
            tokens(&loc::mask(s))
                .iter()
                .filter(|t| matches!(t.tok, Tok::Num { float: true }))
                .count()
        };
        assert_eq!(
            floats("let a = 1.5; let b = 1e-3; let c = 2f64; let d = 1..2; let e = t.0.1;"),
            3
        );
        assert_eq!(
            floats("let a = 0x1E; let b = 10usize; let c = 3.max(4);"),
            0
        );
    }

    #[test]
    fn own_versus_dependency() {
        let src = "use std::time::SystemTime;\nfn f() -> SystemTime { SystemTime::now() }\n";
        assert_eq!(
            rules(src, true, true),
            [
                ("det/ambient-time".into(), 1),
                ("det/ambient-time".into(), 2)
            ]
        );
        assert_eq!(rules(src, false, false), [("det/ambient-time".into(), 2)]);
        let types =
            "use std::collections::hash_map::RandomState;\npub struct M<S = RandomState>(S);\n";
        assert!(
            rules(types, false, false).is_empty(),
            "a type mention in a dependency is not a use"
        );
        assert_eq!(rules(types, true, true).len(), 2);
    }

    #[test]
    fn cfg_features_and_declarations() {
        let f: BTreeSet<String> = ["on".to_string()].into();
        assert!(
            cfg_off("test", &f)
                && cfg_off("feature = \"off\"", &f)
                && cfg_off("all(unix, feature = \"off\")", &f)
        );
        assert!(
            !cfg_off("feature = \"on\"", &f)
                && !cfg_off("not(feature = \"off\")", &f)
                && !cfg_off("unix", &f)
        );
        assert!(
            !cfg_off("any(unix, feature = \"off\")", &f),
            "unknown stays enabled"
        );
        let src = "pub fn new() -> M {\n    M {\n        #[cfg(feature = \"order\")]\n        map: X::with_hasher(RandomState::default()),\n        #[cfg(not(feature = \"order\"))]\n        map: X::new(),\n    }\n}\nextern \"C\" {\n    pub fn getrandom(buf: *mut u8, n: usize) -> isize;\n}\n";
        assert!(scan_file(src, false, false, &BTreeSet::new()).is_empty());
        let order: BTreeSet<String> = ["order".to_string()].into();
        assert_eq!(
            scan_file(src, false, false, &order).len(),
            1,
            "the feature-enabled branch is scanned"
        );
    }

    #[test]
    fn hash_iteration_only() {
        let src = "fn f(ids: &HashSet<u32>, m: BTreeMap<u32, u32>) -> usize {\n    let mut h = HashMap::new();\n    h.insert(1, 2);\n    for (k, v) in &h {\n    }\n    ids.contains(&1) as usize + m.iter().count() + h.keys().count()\n}\n";
        assert_eq!(
            rules(src, true, true),
            [
                ("det/output-order".into(), 4),
                ("det/output-order".into(), 6)
            ]
        );
    }
}

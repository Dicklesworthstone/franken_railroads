//! Gate-ledger mode of `registry-check` (`cargo xtask registry-check docs/delivery`, BD-0005.1).
//!
//! Walks `docs/delivery/` (skipping `_template/`), validates every record,
//! use, event, receipt and repeat log against BD-0005's format, checks each
//! record's key against `registries/gate_keys/<GATE-ID>.toml` (CV-9,
//! OR3-02, OR4-06), verifies the append-only hash-chained index
//! `docs/delivery/_index.jsonl`, and, given `--base <root>`, that the base
//! tree's index is a prefix of this one and that no base key table changed.
//!
//! The report (`target/ledger-check/report.json`, canonical JSON: sorted
//! keys, no timestamps) carries one counter per rule plus the sorted
//! violation list; each violation is also printed as one JSON line
//! `{check: "ledger", rule, path, detail}`. Exits (CV-8: consumers judge the
//! report, not the exit): 0 no violation, 2 usage, 3 one or more
//! violations, 5 file I/O, 8 index chain broken or a mutated record. Exit 1
//! is never used.
//!
//! A receipt that a later index row supersedes is kept and must stay
//! indexed and unmutated, but is not held to the receipt schema: a
//! correction is a new receipt and both stay (§40.1 rule 6). This is how the
//! receipts filed before BD-0005's schema existed are corrected.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use toml::{Table, Value as Toml};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;
pub const EXIT_CHAIN: u8 = 8;

/// `prev` of the first index row.
pub const GENESIS: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// The front-matter keys every gate record and kill judgment carries: the
/// `GateReceipt` fields (§40.2) and BD-0005's additions. `filer` is checked
/// by `ledger/wrong-filer`, the rest by `ledger/template`.
pub const RECORD_FIELDS: [&str; 18] = [
    "gate",
    "spec",
    "check",
    "kind",
    "commit",
    "scope",
    "execution",
    "evidence",
    "inputs",
    "denominator",
    "measured",
    "verdict",
    "measured_by",
    "date",
    "filer",
    "reviewer",
    "owner_row",
    "evidence_links",
];

/// The keys of a registered use (§40.1 rule 4).
pub const USE_FIELDS: [&str; 10] = [
    "consumer",
    "gate",
    "spec_revision",
    "scope_selector",
    "trigger",
    "required_keys",
    "rule",
    "permitted_dispositions",
    "fallback_witness",
    "filer",
];

/// The fields of one `GateUseDecision`.
pub const DECISION_FIELDS: [&str; 5] = [
    "use_spec",
    "request_subject",
    "selected",
    "linkage",
    "verdict",
];

/// `CheckKind` (§40.2).
pub const CHECK_KINDS: [&str; 8] = [
    "KnownAnswer",
    "Parity",
    "Holdout",
    "Prospective",
    "Reconciliation",
    "Performance",
    "Integrity",
    "DecisionEvidence",
];

/// The six verdict variants (§40.2); there is no `Pending`.
pub const VERDICTS: [&str; 6] = [
    "Pass",
    "Fail",
    "KillFired",
    "FallbackExercised",
    "NotRun",
    "NotApplicable",
];

/// The five gate-event kinds.
pub const EVENT_KINDS: [&str; 5] = [
    "MissedDate",
    "KillFired",
    "ReScope",
    "Revival",
    "Disposition",
];

/// The fields of one `_repeats.log` line (OR1-18).
pub const REPEAT_FIELDS: [&str; 7] = [
    "ts_utc",
    "key",
    "date",
    "verdict",
    "execution",
    "evidence_digest",
    "reason",
];

/// Rule names and the report counter each feeds.
pub const RULES: [(&str, &str); 10] = [
    ("ledger/path-shape", "path_violations"),
    ("ledger/undeclared-key", "undeclared_keys"),
    ("ledger/wrong-filer", "wrong_filers"),
    ("ledger/key-table-mutated", "key_table_mutations"),
    ("ledger/template", "template_violations"),
    ("ledger/schema", "schema_errors"),
    ("ledger/unresolved-link", "unresolved_links"),
    ("ledger/mutated-record", "mutated_records"),
    ("ledger/unindexed", "unindexed"),
    ("ledger/repeat-as-record", "repeat_violations"),
];

/// One violation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub detail: String,
}

/// What a check reads.
#[derive(Debug, Clone)]
pub struct Options {
    /// The repository root: `docs/delivery/` and `registries/gate_keys/` under it.
    pub repo: PathBuf,
    /// A base tree (the merge base) for the append-only comparisons.
    pub base: Option<PathBuf>,
}

/// The outcome of a check.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub files: usize,
    pub records: usize,
    pub uses: usize,
    pub events: usize,
    pub receipts: usize,
    pub violations: Vec<Violation>,
}

impl Report {
    /// Violations of one rule.
    pub fn count(&self, rule: &str) -> usize {
        self.violations.iter().filter(|v| v.rule == rule).count()
    }

    /// The canonical report: counters, the sum and the sorted list.
    pub fn to_json(&self) -> Json {
        let mut m = serde_json::Map::new();
        m.insert("check".into(), json!("ledger"));
        if cfg!(feature = "plant-filer-check-off") {
            // A plant build's report can never pass for a real one.
            m.insert("plant".into(), json!("filer_check_off"));
        }
        for (k, v) in [
            ("files", self.files),
            ("records", self.records),
            ("uses", self.uses),
            ("events", self.events),
            ("receipts", self.receipts),
        ] {
            m.insert(k.into(), json!(v));
        }
        for (rule, counter) in RULES {
            m.insert(counter.into(), json!(self.count(rule)));
        }
        m.insert("violations".into(), json!(self.violations.len()));
        let mut list = self.violations.clone();
        list.sort();
        // Scalars that are always present (null when nothing fired), so a
        // CV-8 predicate can name an expected detection without indexing an
        // empty list.
        for (key, v) in [("first", list.first()), ("last", list.last())] {
            m.insert(
                format!("{key}_path"),
                v.map_or(Json::Null, |v| json!(v.path)),
            );
            m.insert(
                format!("{key}_detail"),
                v.map_or(Json::Null, |v| json!(v.detail)),
            );
        }
        m.insert(
            "details".into(),
            Json::Array(list.iter().map(violation_json).collect()),
        );
        Json::Object(m)
    }

    /// The exit status this report implies.
    pub fn exit(&self) -> u8 {
        if self.count("ledger/mutated-record") > 0 {
            EXIT_CHAIN
        } else if self.violations.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
}

fn violation_json(v: &Violation) -> Json {
    json!({"check": "ledger", "rule": v.rule, "path": v.path, "detail": v.detail})
}

// ------------------------------------------------------------ CLI

/// `cargo xtask registry-check docs/delivery [--repo <dir>] [--base <dir>]
/// [--out <report.json>] [--index <file> [--supersedes <path>]]`.
pub fn check(_root: &str, rest: &[String]) -> ExitCode {
    let mut repo = PathBuf::from(".");
    let mut base = None;
    let mut out = PathBuf::from("target/ledger-check/report.json");
    let mut index = None;
    let mut supersedes = None;
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let Some(value) = it.next() else {
            eprintln!("registry-check docs/delivery: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => repo = PathBuf::from(value),
            "--base" => base = Some(PathBuf::from(value)),
            "--out" => out = PathBuf::from(value),
            "--index" => index = Some(PathBuf::from(value)),
            "--supersedes" => supersedes = Some(value.clone()),
            _ => {
                eprintln!("registry-check docs/delivery: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    if supersedes.is_some() && index.is_none() {
        eprintln!("registry-check docs/delivery: --supersedes needs --index");
        return ExitCode::from(EXIT_USAGE);
    }
    if let Some(file) = index {
        match append_index(&repo, &file, supersedes.as_deref(), &utc_now()) {
            Ok(row) => eprintln!("registry-check docs/delivery: indexed {row}"),
            Err((code, e)) => {
                eprintln!("registry-check docs/delivery: {e}");
                return ExitCode::from(code);
            }
        }
    }
    let report = match run(&Options { repo, base }) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("registry-check docs/delivery: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty())
        && let Err(e) = fs::create_dir_all(dir)
    {
        eprintln!("registry-check docs/delivery: {}: {e}", dir.display());
        return ExitCode::from(EXIT_IO);
    }
    if let Err(e) = fs::write(&out, text) {
        eprintln!("registry-check docs/delivery: {}: {e}", out.display());
        return ExitCode::from(EXIT_IO);
    }
    let mut stdout = std::io::stdout().lock();
    let mut list = report.violations.clone();
    list.sort();
    for v in &list {
        let _ = writeln!(stdout, "{}", violation_json(v));
    }
    ExitCode::from(report.exit())
}

// ------------------------------------------------------------ the check

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Record,
    Repeats,
    Use,
    Event,
    Receipt,
}

struct Ctx<'a> {
    repo: &'a Path,
    out: Vec<Violation>,
    keys: BTreeMap<String, Option<Table>>,
}

impl Ctx<'_> {
    fn v(&mut self, rule: &'static str, path: &str, detail: impl Into<String>) {
        self.out.push(Violation {
            rule,
            path: path.to_string(),
            detail: detail.into(),
        });
    }

    /// The parsed key file of a gate, read once (`None` when absent or unparsable).
    fn key_file(&mut self, gate: &str) -> Option<Table> {
        if !self.keys.contains_key(gate) {
            let p = self
                .repo
                .join("registries/gate_keys")
                .join(format!("{gate}.toml"));
            let t = fs::read_to_string(p)
                .ok()
                .and_then(|s| s.parse::<Table>().ok());
            self.keys.insert(gate.to_string(), t);
        }
        self.keys.get(gate).cloned().flatten()
    }
}

/// Run the whole check.
pub fn run(opt: &Options) -> Result<Report, String> {
    let ledger = opt.repo.join("docs/delivery");
    if !ledger.is_dir() {
        return Err(format!("{} is not a directory", ledger.display()));
    }
    let schema_path = ledger.join("_template/receipt.schema.json");
    let schema: Json = serde_json::from_str(
        &fs::read_to_string(&schema_path).map_err(|e| format!("{}: {e}", schema_path.display()))?,
    )
    .map_err(|e| format!("{}: {e}", schema_path.display()))?;
    let mut files = Vec::new();
    walk(&ledger, true, &mut files).map_err(|e| format!("{}: {e}", ledger.display()))?;
    files.sort();
    let mut cx = Ctx {
        repo: &opt.repo,
        out: Vec::new(),
        keys: BTreeMap::new(),
    };
    let mut report = Report::default();

    // Index first: links may resolve to indexed digests, and supersession
    // decides which receipts are held to the schema.
    let index = read_index(&opt.repo, &mut cx);
    let indexed: BTreeSet<&str> = index.iter().map(|r| r.path.as_str()).collect();
    let digests: BTreeSet<&str> = index.iter().map(|r| r.sha256.as_str()).collect();
    let superseded: BTreeSet<&str> = index
        .iter()
        .filter_map(|r| r.supersedes.as_deref())
        .collect();
    if let Some(base) = &opt.base {
        compare_base_index(base, &opt.repo, &mut cx);
        compare_base_keys(base, &opt.repo, &mut cx);
    }
    check_key_files(&opt.repo, &mut cx);

    let position: BTreeMap<&str, usize> = index
        .iter()
        .enumerate()
        .map(|(i, r)| (r.path.as_str(), i))
        .collect();
    // OR1-18: (gate, key, date) -> the files claiming to be its record.
    let mut claims: BTreeMap<(String, String, String), Vec<(usize, String)>> = BTreeMap::new();
    for file in &files {
        let rel = rel_path(&opt.repo, file);
        let in_ledger = rel_path(&ledger, file);
        report.files += 1;
        let Some(class) = classify(&in_ledger) else {
            cx.v("ledger/path-shape", &rel, "not a CV-1 ledger path");
            continue;
        };
        if class != Class::Repeats && !indexed.contains(rel.as_str()) {
            cx.v("ledger/unindexed", &rel, "no _index.jsonl row");
        }
        let text = fs::read_to_string(file).map_err(|e| format!("{rel}: {e}"))?;
        match class {
            Class::Record => {
                report.records += 1;
                if let Some(id) = check_record(&mut cx, &rel, &in_ledger, &text, &digests) {
                    let pos = position.get(rel.as_str()).copied().unwrap_or(usize::MAX);
                    claims.entry(id).or_default().push((pos, rel.clone()));
                }
            }
            Class::Repeats => check_repeats(&mut cx, &rel, &text),
            Class::Use => {
                report.uses += 1;
                check_use(&mut cx, &rel, &in_ledger, &text);
            }
            Class::Event => {
                report.events += 1;
                check_event(&mut cx, &rel, &in_ledger, &text, &digests);
            }
            Class::Receipt => {
                report.receipts += 1;
                check_receipt(&mut cx, &rel, &in_ledger, &text, &schema, &superseded);
            }
        }
    }
    // The earliest-filed file is the record; every later one is a repeat.
    for files in claims.values_mut().filter(|f| f.len() > 1) {
        files.sort();
        let first = files[0].1.clone();
        for (_, rel) in &files[1..] {
            cx.v(
                "ledger/repeat-as-record",
                rel,
                format!("{first} is already the record for this gate, key and date; a repeat goes to _repeats.log"),
            );
        }
    }
    report.violations = cx.out;
    report.violations.sort();
    Ok(report)
}

/// Every file under the ledger except `_template/` and the ledger's own
/// `README.md`, `_index.jsonl`, and `owner_decisions.md` (BD-0063 calendar,
/// validated by `xtask::owner_decisions`).
fn walk(dir: &Path, top: bool, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".gitkeep" || name == ".DS_Store" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            if !(top && name == "_template") {
                walk(&path, false, out)?;
            }
        } else if !(top
            && (name == "README.md" || name == "_index.jsonl" || name == "owner_decisions.md"))
        {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_path(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The CV-1 class of a path relative to `docs/delivery/`.
fn classify(p: &str) -> Option<Class> {
    let parts: Vec<&str> = p.split('/').collect();
    match parts.as_slice() {
        ["gates", gate, file] if gate_id(gate) => {
            if *file == "_repeats.log" {
                Some(Class::Repeats)
            } else {
                dated(file, ".md")
                    .filter(|(_, key)| kebab(key))
                    .map(|_| Class::Record)
            }
        }
        ["uses", consumer, file] if use_consumer(consumer) => file
            .strip_suffix(".md")
            .filter(|g| gate_id(g))
            .map(|_| Class::Use),
        ["events", file] => dated(file, ".md")
            .filter(|(_, slug)| kebab(slug))
            .map(|_| Class::Event),
        ["receipts", bead, file] if bead_key(bead) => dated(file, ".json")
            .filter(|(_, name)| {
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
            })
            .map(|_| Class::Receipt),
        _ => None,
    }
}

/// `YYYY-MM-DD-<rest><ext>` → (date, rest).
fn dated<'a>(file: &'a str, ext: &str) -> Option<(&'a str, &'a str)> {
    let stem = file.strip_suffix(ext)?;
    if stem.len() < 12 || stem.as_bytes()[10] != b'-' {
        return None;
    }
    let (date, rest) = (&stem[..10], &stem[11..]);
    is_date(date).then_some((date, rest))
}

pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s.get(r).and_then(|x| x.parse::<u32>().ok());
    matches!(
        (num(0..4), num(5..7), num(8..10)),
        (Some(_), Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d)
    ) && s
        .chars()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Lower-case kebab-case.
pub fn kebab(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// A plan gate or kill ID verbatim: upper-case segments joined by hyphens.
pub fn gate_id(s: &str) -> bool {
    let segs: Vec<&str> = s.split('-').collect();
    segs.len() >= 2
        && segs[0].chars().all(|c| c.is_ascii_uppercase())
        && segs.iter().all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
}

/// `BD-nnnn` or `BDX-nnnn`, with optional `.n` child suffixes.
pub fn bead_key(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("BDX-").or_else(|| s.strip_prefix("BD-")) else {
        return false;
    };
    let mut parts = rest.split('.');
    let head = parts.next().unwrap_or("");
    head.len() == 4
        && head.chars().all(|c| c.is_ascii_digit())
        && parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// A CV-1 use is filed under the consuming bead or milestone exit.
pub(crate) fn use_consumer(s: &str) -> bool {
    bead_key(s) || exit_name(s)
}

/// `M<n>-exit`, n = 0…6.
fn exit_name(s: &str) -> bool {
    s.len() == 7
        && s.starts_with('M')
        && s.ends_with("-exit")
        && matches!(s.as_bytes()[1], b'0'..=b'6')
}

/// `m<n>-exit-kill-judgment`, n = 0…6.
fn kill_judgment_key(s: &str) -> bool {
    s.len() == "m0-exit-kill-judgment".len()
        && s.starts_with('m')
        && s.ends_with("-exit-kill-judgment")
        && matches!(s.as_bytes()[1], b'0'..=b'6')
}

/// TOML front matter between `+++` lines.
pub fn front_matter(text: &str) -> Result<Table, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("+++") {
        return Err("no +++ front matter".into());
    }
    let mut body = String::new();
    for line in lines {
        if line.trim_end() == "+++" {
            return body
                .parse::<Table>()
                .map_err(|e| format!("front matter: {e}"));
        }
        body.push_str(line);
        body.push('\n');
    }
    Err("unterminated +++ front matter".into())
}

fn str_of<'a>(t: &'a Table, k: &str) -> Option<&'a str> {
    t.get(k)
        .and_then(Toml::as_str)
        .filter(|s| !s.trim().is_empty())
}

/// Why a verdict is not one of the six variants, if it is not.
pub fn verdict_error(v: Option<&Toml>) -> Option<String> {
    match v {
        None => Some("no verdict".into()),
        Some(Toml::String(s)) if s == "Pass" || s == "Fail" => None,
        Some(Toml::String(s)) if VERDICTS.contains(&s.as_str()) => {
            Some(format!("verdict {s} needs its field ({{ {s} = {{ … }} }})"))
        }
        Some(Toml::String(s)) => Some(format!(
            "verdict {s:?} is not one of Pass, Fail, KillFired, FallbackExercised, NotRun, NotApplicable"
        )),
        Some(Toml::Table(t)) if t.len() == 1 => {
            let (k, inner) = t.iter().next().expect("one entry");
            let need = match k.as_str() {
                "KillFired" | "FallbackExercised" => "fallback",
                "NotRun" => "cause",
                "NotApplicable" => "trigger_basis",
                _ => return Some(format!("verdict {k:?} is not one of the six variants")),
            };
            match inner.as_table().and_then(|i| str_of(i, need)) {
                Some(_) => None,
                None => Some(format!("{k} needs a non-empty {need}")),
            }
        }
        Some(_) => Some("malformed verdict".into()),
    }
}

fn verdict_name(v: Option<&Toml>) -> Option<&str> {
    match v? {
        Toml::String(s) => Some(s),
        Toml::Table(t) => t.keys().next().map(String::as_str),
        _ => None,
    }
}

fn links(t: &Table) -> Option<Vec<&str>> {
    let arr = t.get("evidence_links")?.as_array()?;
    let v: Vec<&str> = arr.iter().filter_map(Toml::as_str).collect();
    (v.len() == arr.len() && !v.is_empty()).then_some(v)
}

fn adr_link(l: &str) -> bool {
    l.strip_prefix("docs/adr/ADR-")
        .and_then(|r| r.strip_suffix(".md"))
        .and_then(|r| r.split_once('-'))
        .is_some_and(|(n, slug)| {
            (n == "TBA" || n.chars().all(|c| c.is_ascii_digit())) && kebab(slug)
        })
}

fn check_links(cx: &mut Ctx<'_>, rel: &str, t: &Table, digests: &BTreeSet<&str>) {
    for l in links(t).unwrap_or_default() {
        let ok = if l.starts_with("sha256:") {
            digests.contains(l)
        } else {
            cx.repo.join(l).is_file()
        };
        if !ok {
            cx.v(
                "ledger/unresolved-link",
                rel,
                format!("evidence link {l} resolves to no file and no indexed digest"),
            );
        }
    }
}

/// `ledger/template` problems of a gate record's front matter (used for
/// records and kill judgments, and by BD-0005's template tests).
pub fn record_problems(t: &Table, in_template: bool) -> Vec<String> {
    let mut p = Vec::new();
    for f in RECORD_FIELDS {
        if f != "filer" && !t.contains_key(f) {
            p.push(format!("missing field {f}"));
        }
    }
    for f in [
        "gate",
        "spec",
        "check",
        "commit",
        "measured_by",
        "reviewer",
        "owner_row",
    ] {
        if t.contains_key(f) && str_of(t, f).is_none() {
            p.push(format!("{f} must be a non-empty string"));
        }
    }
    for f in ["scope", "execution", "evidence", "denominator"] {
        if t.get(f).is_some_and(|v| !v.is_table()) {
            p.push(format!("{f} must be a table"));
        }
    }
    for f in ["inputs", "measured"] {
        if t.get(f).is_some_and(|v| !v.is_array()) {
            p.push(format!("{f} must be an array"));
        }
    }
    if let Some(k) = t.get("kind")
        && !k.as_str().is_some_and(|k| CHECK_KINDS.contains(&k))
    {
        p.push(format!("kind {k} is not a CheckKind"));
    }
    if t.get("date").is_some() && !str_of(t, "date").is_some_and(is_date) {
        p.push("date must be YYYY-MM-DD".into());
    }
    if t.contains_key("evidence_links") && links(t).is_none() {
        p.push("evidence_links must list at least one path or receipt digest".into());
    }
    if t.contains_key("verdict")
        && let Some(e) = verdict_error(t.get("verdict"))
    {
        p.push(e);
    }
    if let Some(gate) = str_of(t, "gate")
        && gate.contains(" v")
        && !links(t).unwrap_or_default().iter().any(|l| adr_link(l))
    {
        p.push(format!(
            "versioned gate {gate:?} cites no ADR (docs/adr/ADR-nn-<slug>.md or ADR-TBA-<slug>.md)"
        ));
    }
    if str_of(t, "check").is_some_and(kill_judgment_key) {
        if !matches!(
            verdict_name(t.get("verdict")),
            Some("Pass" | "KillFired" | "NotApplicable")
        ) {
            p.push("a kill judgment's verdict is Pass, KillFired or NotApplicable".into());
        }
        if str_of(t, "kind") != Some("Integrity") {
            p.push("a kill judgment's kind is Integrity".into());
        }
    }
    if t.get("example").and_then(Toml::as_bool) == Some(true) && !in_template {
        p.push("example = true outside _template/".into());
    }
    p
}

fn check_record(
    cx: &mut Ctx<'_>,
    rel: &str,
    in_ledger: &str,
    text: &str,
    digests: &BTreeSet<&str>,
) -> Option<(String, String, String)> {
    let parts: Vec<&str> = in_ledger.split('/').collect();
    let (folder, file) = (parts[1], parts[2]);
    let (file_date, file_key) = dated(file, ".md").expect("classified");
    let t = match front_matter(text) {
        Ok(t) => t,
        Err(e) => {
            cx.v("ledger/template", rel, e);
            return None;
        }
    };
    for e in record_problems(&t, false) {
        cx.v("ledger/template", rel, e);
    }
    if let Some(gate) = str_of(&t, "gate") {
        let base = gate.split(" v").next().unwrap_or(gate);
        if base != folder {
            cx.v(
                "ledger/template",
                rel,
                format!("gate {gate:?} is not its folder {folder}"),
            );
        }
    }
    if let Some(d) = str_of(&t, "date")
        && d != file_date
    {
        cx.v(
            "ledger/template",
            rel,
            format!("date {d} differs from the file name's {file_date}"),
        );
    }
    check_links(cx, rel, &t, digests);
    // CV-9 / OR3-02 / OR4-06: the key and its filer.
    let check = str_of(&t, "check").unwrap_or("");
    if check != file_key {
        cx.v(
            "ledger/undeclared-key",
            rel,
            format!("file name key {file_key} differs from check {check:?}"),
        );
    } else {
        match cx.key_file(folder) {
            None => cx.v(
                "ledger/undeclared-key",
                rel,
                format!("no registries/gate_keys/{folder}.toml declares the gate's keys"),
            ),
            Some(kf) => {
                let table = kf
                    .get("keys")
                    .and_then(Toml::as_table)
                    .and_then(|k| k.get(check))
                    .and_then(Toml::as_table);
                match table {
                    None => cx.v(
                        "ledger/undeclared-key",
                        rel,
                        format!(
                            "key {check} is not declared in registries/gate_keys/{folder}.toml"
                        ),
                    ),
                    Some(kt) => {
                        let retired = str_of(kt, "retired");
                        let date = str_of(&t, "date").unwrap_or(file_date);
                        if let Some(r) = retired.filter(|r| *r <= date) {
                            cx.v(
                                "ledger/undeclared-key",
                                rel,
                                format!("key {check} was retired on {r}"),
                            );
                        }
                        let declared = str_of(kt, "filer").unwrap_or("");
                        // The e2e planted run's checker skips this comparison
                        // (BD-0005.1 mutant "skip the filer comparison").
                        let filer = if cfg!(feature = "plant-filer-check-off") {
                            Some(declared)
                        } else {
                            str_of(&t, "filer")
                        };
                        match filer {
                            None => cx.v(
                                "ledger/wrong-filer",
                                rel,
                                format!("no filer; key {check} is filed by {declared}"),
                            ),
                            Some(f) if f != declared => cx.v(
                                "ledger/wrong-filer",
                                rel,
                                format!("filer {f} is not key {check}'s declared filer {declared}"),
                            ),
                            Some(_) => {}
                        }
                    }
                }
            }
        }
    }
    // OR1-18: one record per gate, key and date.
    Some((
        folder.to_string(),
        check.to_string(),
        str_of(&t, "date").unwrap_or(file_date).to_string(),
    ))
}

fn check_repeats(cx: &mut Ctx<'_>, rel: &str, text: &str) {
    for (n, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let ok = serde_json::from_str::<Json>(line).ok().is_some_and(|v| {
            v.as_object().is_some_and(|o| {
                REPEAT_FIELDS.iter().all(|f| o.contains_key(*f))
                    && o["key"].as_str().is_some_and(kebab)
                    && o["date"].as_str().is_some_and(is_date)
            })
        });
        if !ok {
            cx.v(
                "ledger/repeat-as-record",
                rel,
                format!(
                    "line {} is not a {{{}}} repeat line",
                    n + 1,
                    REPEAT_FIELDS.join(", ")
                ),
            );
        }
    }
}

/// `ledger/template` problems of a registered use.
pub fn use_problems(t: &Table) -> Vec<String> {
    let mut p = Vec::new();
    for f in USE_FIELDS {
        if !t.contains_key(f) {
            p.push(format!("missing field {f}"));
        }
    }
    if t.get("rule").is_some() && !matches!(str_of(t, "rule"), Some("all-of" | "any-of")) {
        p.push("rule is all-of or any-of".into());
    }
    for f in ["required_keys", "permitted_dispositions"] {
        if t.get(f).is_some_and(|v| {
            v.as_array()
                .is_none_or(|a| a.is_empty() || a.iter().any(|x| x.as_str().is_none()))
        }) {
            p.push(format!("{f} must be a non-empty list of strings"));
        }
    }
    if t.get("scope_selector").is_some_and(|v| !v.is_table()) {
        p.push("scope_selector must be a table".into());
    }
    if let Some(d) = t.get("decision") {
        match d.as_array() {
            None => p.push("decision must be an array of GateUseDecision tables".into()),
            Some(rows) => {
                for (i, row) in rows.iter().enumerate() {
                    let Some(row) = row.as_table() else {
                        p.push(format!("decision {} is not a table", i + 1));
                        continue;
                    };
                    for f in DECISION_FIELDS {
                        if !row.contains_key(f) {
                            p.push(format!("decision {} lacks {f}", i + 1));
                        }
                    }
                    if row.contains_key("verdict")
                        && let Some(e) = verdict_error(row.get("verdict"))
                    {
                        p.push(format!("decision {}: {e}", i + 1));
                    }
                }
            }
        }
    }
    p
}

fn check_use(cx: &mut Ctx<'_>, rel: &str, in_ledger: &str, text: &str) {
    let parts: Vec<&str> = in_ledger.split('/').collect();
    let (consumer, gate) = (parts[1], parts[2].trim_end_matches(".md"));
    let t = match front_matter(text) {
        Ok(t) => t,
        Err(e) => {
            cx.v("ledger/template", rel, e);
            return;
        }
    };
    for e in use_problems(&t) {
        cx.v("ledger/template", rel, e);
    }
    if str_of(&t, "consumer").is_some_and(|c| c != consumer) {
        cx.v(
            "ledger/template",
            rel,
            format!("consumer is not its folder {consumer}"),
        );
    }
    if str_of(&t, "gate").is_some_and(|g| g != gate) {
        cx.v(
            "ledger/template",
            rel,
            format!("gate is not its file name {gate}"),
        );
    }
}

/// `ledger/template` problems of a gate event.
pub fn event_problems(t: &Table) -> Vec<String> {
    let mut p = Vec::new();
    for f in [
        "event",
        "gate",
        "date",
        "filer",
        "reviewer",
        "evidence_links",
    ] {
        if !t.contains_key(f) {
            p.push(format!("missing field {f}"));
        }
    }
    if t.contains_key("evidence_links") && links(t).is_none() {
        p.push("evidence_links must list at least one path or receipt digest".into());
    }
    let need: &[&str] = match str_of(t, "event") {
        Some("MissedDate") => &["due", "reason"],
        Some("KillFired") => &["fallback", "consequence"],
        Some("ReScope") => &["adr", "new_gate", "old_result"],
        Some("Revival") => &["idea", "condition"],
        Some("Disposition") => &["disposition"],
        Some(other) => {
            p.push(format!(
                "event {other:?} is not one of {}",
                EVENT_KINDS.join(", ")
            ));
            &[]
        }
        None => &[],
    };
    for f in need {
        if !t.contains_key(*f) {
            p.push(format!(
                "a {} event needs {f}",
                str_of(t, "event").unwrap_or("")
            ));
        }
    }
    if str_of(t, "event") == Some("ReScope")
        && t.contains_key("adr")
        && !str_of(t, "adr").is_some_and(adr_link)
    {
        p.push("adr must be docs/adr/ADR-nn-<slug>.md or ADR-TBA-<slug>.md".into());
    }
    if str_of(t, "event") == Some("Disposition") && t.contains_key("disposition") {
        match verdict_name(t.get("disposition")) {
            Some("NotRun" | "NotApplicable") => {
                if let Some(e) = verdict_error(t.get("disposition")) {
                    p.push(e);
                }
            }
            _ => p.push(
                "disposition is { NotRun = { cause } } or { NotApplicable = { trigger_basis } }"
                    .into(),
            ),
        }
    }
    p
}

fn check_event(cx: &mut Ctx<'_>, rel: &str, in_ledger: &str, text: &str, digests: &BTreeSet<&str>) {
    let file = in_ledger.trim_start_matches("events/");
    let (file_date, _) = dated(file, ".md").expect("classified");
    let t = match front_matter(text) {
        Ok(t) => t,
        Err(e) => {
            cx.v("ledger/template", rel, e);
            return;
        }
    };
    for e in event_problems(&t) {
        cx.v("ledger/template", rel, e);
    }
    if str_of(&t, "date").is_some_and(|d| d != file_date) {
        cx.v(
            "ledger/template",
            rel,
            format!("date differs from the file name's {file_date}"),
        );
    }
    check_links(cx, rel, &t, digests);
}

fn check_receipt(
    cx: &mut Ctx<'_>,
    rel: &str,
    in_ledger: &str,
    text: &str,
    schema: &Json,
    superseded: &BTreeSet<&str>,
) {
    let folder = in_ledger.split('/').nth(1).unwrap_or("");
    let v: Json = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            cx.v("ledger/schema", rel, format!("not JSON: {e}"));
            return;
        }
    };
    match v.get("bead").and_then(Json::as_str) {
        Some(b) if b == folder => {}
        Some(b) => cx.v("ledger/schema", rel, format!("bead {b} differs from its folder {folder} (CV-11: the receipt lives under the bead that ships the test or script)")),
        None => cx.v("ledger/schema", rel, "no bead"),
    }
    if superseded.contains(rel) {
        return;
    }
    for e in schema_errors(schema, &v) {
        cx.v("ledger/schema", rel, e);
    }
}

// ------------------------------------------------------------ key files

fn check_key_files(repo: &Path, cx: &mut Ctx<'_>) {
    let dir = repo.join("registries/gate_keys");
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name == "_schema.toml" || name == ".gitkeep" || name == ".DS_Store" {
            continue;
        }
        let rel = rel_path(repo, &p);
        let Some(stem) = name.strip_suffix(".toml") else {
            cx.v("ledger/schema", &rel, "a gate key file is <GATE-ID>.toml");
            continue;
        };
        for e in key_file_problems(stem, &fs::read_to_string(&p).unwrap_or_default()) {
            cx.v("ledger/schema", &rel, e);
        }
    }
}

/// Schema problems of one `registries/gate_keys/<GATE-ID>.toml`.
pub fn key_file_problems(stem: &str, text: &str) -> Vec<String> {
    let mut p = Vec::new();
    let t = match text.parse::<Table>() {
        Ok(t) => t,
        Err(e) => return vec![format!("not TOML: {e}")],
    };
    if !gate_id(stem) {
        p.push(format!("{stem} is not a plan gate or kill ID"));
    }
    if str_of(&t, "gate") != Some(stem) {
        p.push(format!("gate must equal the file name {stem}"));
    }
    if str_of(&t, "owner_row").is_none() {
        p.push("owner_row must be a non-empty string".into());
    }
    for k in t.keys() {
        if !matches!(k.as_str(), "gate" | "owner_row" | "keys") {
            p.push(format!("unknown field {k}"));
        }
    }
    let Some(keys) = t.get("keys").and_then(Toml::as_table) else {
        p.push("no [keys.<check-key>] table".into());
        return p;
    };
    for (key, table) in keys {
        let Some(kt) = table.as_table() else {
            p.push(format!("keys.{key} is not a table"));
            continue;
        };
        if !kebab(key) {
            p.push(format!("key {key} is not lower-case kebab-case"));
        }
        if !str_of(kt, "filer").is_some_and(bead_key) {
            p.push(format!("keys.{key}.filer must be a bead key"));
        }
        if !str_of(kt, "kind").is_some_and(|k| CHECK_KINDS.contains(&k)) {
            p.push(format!("keys.{key}.kind must be a CheckKind"));
        }
        if str_of(kt, "criterion").is_none() {
            p.push(format!("keys.{key}.criterion must be a non-empty string"));
        }
        if !str_of(kt, "since").is_some_and(is_date) {
            p.push(format!("keys.{key}.since must be YYYY-MM-DD"));
        }
        if kt.contains_key("retired") && !str_of(kt, "retired").is_some_and(is_date) {
            p.push(format!("keys.{key}.retired must be YYYY-MM-DD"));
        }
        for f in kt.keys() {
            if !matches!(
                f.as_str(),
                "filer" | "kind" | "criterion" | "since" | "retired"
            ) {
                p.push(format!("keys.{key}: unknown field {f}"));
            }
        }
    }
    if stem == crate::gate_record::suite::GATE
        && let Err((_, why)) = crate::gate_record::suite::check_keys(&t)
    {
        p.push(why);
    }
    p
}

/// OR3-02: every base key table appears unchanged in the head; only an
/// added `retired` is allowed.
fn compare_base_keys(base: &Path, repo: &Path, cx: &mut Ctx<'_>) {
    let Ok(entries) = fs::read_dir(base.join("registries/gate_keys")) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for bp in paths {
        let name = bp
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name == "_schema.toml" || !name.ends_with(".toml") {
            continue;
        }
        let rel = format!("registries/gate_keys/{name}");
        let Some(base_t) = fs::read_to_string(&bp)
            .ok()
            .and_then(|s| s.parse::<Table>().ok())
        else {
            continue;
        };
        let head_t = fs::read_to_string(repo.join(&rel))
            .ok()
            .and_then(|s| s.parse::<Table>().ok());
        let base_keys = base_t
            .get("keys")
            .and_then(Toml::as_table)
            .cloned()
            .unwrap_or_default();
        let head_keys = head_t
            .as_ref()
            .and_then(|t| t.get("keys"))
            .and_then(Toml::as_table)
            .cloned()
            .unwrap_or_default();
        for (key, bt) in &base_keys {
            let Some(bt) = bt.as_table() else { continue };
            let Some(ht) = head_keys.get(key).and_then(Toml::as_table) else {
                cx.v(
                    "ledger/key-table-mutated",
                    &rel,
                    format!("[keys.{key}] was removed"),
                );
                continue;
            };
            let mut changed: Vec<&str> = Vec::new();
            for f in ["filer", "kind", "criterion", "since", "retired"] {
                let (b, h) = (bt.get(f), ht.get(f));
                if b != h && !(f == "retired" && b.is_none()) {
                    changed.push(f);
                }
            }
            for f in ht.keys() {
                if !bt.contains_key(f) && f != "retired" && !changed.contains(&f.as_str()) {
                    changed.push(f);
                }
            }
            if !changed.is_empty() {
                cx.v(
                    "ledger/key-table-mutated",
                    &rel,
                    format!("[keys.{key}] changed: {}", changed.join(", ")),
                );
            }
        }
    }
}

// ------------------------------------------------------------ index

/// One parsed `_index.jsonl` row.
#[derive(Debug, Clone)]
pub struct IndexRow {
    pub line: String,
    pub path: String,
    pub sha256: String,
    pub supersedes: Option<String>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

fn index_path(repo: &Path) -> PathBuf {
    repo.join("docs/delivery/_index.jsonl")
}

const INDEX_REL: &str = "docs/delivery/_index.jsonl";

/// Keep gate consumers on the same index-chain and duplicate checks as
/// registry-check. A defect in an unrelated record is reported separately.
pub(crate) fn inspected_index(repo: &Path) -> (Vec<IndexRow>, Vec<Violation>) {
    let mut cx = Ctx {
        repo,
        out: Vec::new(),
        keys: BTreeMap::new(),
    };
    (read_index(repo, &mut cx), cx.out)
}

fn read_index(repo: &Path, cx: &mut Ctx<'_>) -> Vec<IndexRow> {
    let Ok(text) = fs::read_to_string(index_path(repo)) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut prev = GENESIS.to_string();
    let mut paths = BTreeSet::new();
    for (n, line) in text.lines().enumerate() {
        let at = format!("{INDEX_REL}:{}", n + 1);
        let v: Option<Json> = serde_json::from_str(line).ok();
        let field = |k: &str| {
            v.as_ref()
                .and_then(|v| v.get(k))
                .and_then(Json::as_str)
                .map(str::to_string)
        };
        let (Some(path), Some(sha), Some(row_prev), Some(_filed)) = (
            field("path"),
            field("sha256"),
            field("prev"),
            field("filed_at"),
        ) else {
            cx.v("ledger/mutated-record", &at, "malformed index row");
            prev = digest(line.as_bytes());
            continue;
        };
        if row_prev != prev {
            cx.v(
                "ledger/mutated-record",
                &at,
                format!("index chain broken: prev {row_prev}, expected {prev}"),
            );
        }
        prev = digest(line.as_bytes());
        if !paths.insert(path.clone()) {
            cx.v(
                "ledger/mutated-record",
                &at,
                format!("{path} is indexed twice"),
            );
        }
        match fs::read(repo.join(&path)) {
            Ok(bytes) if digest(&bytes) == sha => {}
            Ok(_) => cx.v(
                "ledger/mutated-record",
                &path,
                format!("sha256 differs from its index row ({at})"),
            ),
            Err(_) => cx.v(
                "ledger/mutated-record",
                &path,
                format!("indexed file is missing ({at})"),
            ),
        }
        let supersedes = v
            .as_ref()
            .and_then(|v| v.get("supersedes"))
            .and_then(Json::as_str)
            .map(str::to_string);
        rows.push(IndexRow {
            line: line.to_string(),
            path,
            sha256: sha,
            supersedes,
        });
    }
    rows
}

/// The base tree's index must be a prefix of the head's (§40.1 rule 6).
fn compare_base_index(base: &Path, repo: &Path, cx: &mut Ctx<'_>) {
    let Ok(b) = fs::read_to_string(index_path(base)) else {
        return;
    };
    let h = fs::read_to_string(index_path(repo)).unwrap_or_default();
    let (bl, hl): (Vec<&str>, Vec<&str>) = (b.lines().collect(), h.lines().collect());
    for (i, line) in bl.iter().enumerate() {
        if hl.get(i) != Some(line) {
            cx.v(
                "ledger/mutated-record",
                &format!("{INDEX_REL}:{}", i + 1),
                "the base index is not a prefix of this one (a row was rewritten or removed)",
            );
            return;
        }
    }
}

/// Append the index row of a newly filed file; returns the row.
pub fn append_index(
    repo: &Path,
    file: &Path,
    supersedes: Option<&str>,
    filed_at: &str,
) -> Result<String, (u8, String)> {
    let ledger = fs::canonicalize(repo.join("docs/delivery"))
        .map_err(|e| (EXIT_IO, format!("docs/delivery: {e}")))?;
    let repo_abs =
        fs::canonicalize(repo).map_err(|e| (EXIT_IO, format!("{}: {e}", repo.display())))?;
    let abs = fs::canonicalize(file).map_err(|e| (EXIT_IO, format!("{}: {e}", file.display())))?;
    if !abs.starts_with(&ledger) {
        return Err((
            EXIT_USAGE,
            format!("{} is not under docs/delivery/", file.display()),
        ));
    }
    let rel = rel_path(&repo_abs, &abs);
    if classify(&rel_path(&ledger, &abs)).is_none_or(|c| c == Class::Repeats) {
        return Err((
            EXIT_USAGE,
            format!("{rel} is not a record, use, event or receipt path"),
        ));
    }
    let mut cx = Ctx {
        repo,
        out: Vec::new(),
        keys: BTreeMap::new(),
    };
    let rows = read_index(repo, &mut cx);
    if let Some(v) = cx
        .out
        .iter()
        .find(|v| v.detail.contains("chain") || v.detail.contains("malformed"))
    {
        return Err((
            EXIT_CHAIN,
            format!("refusing to append to a broken index: {}", v.detail),
        ));
    }
    if rows.iter().any(|r| r.path == rel) {
        return Err((
            EXIT_USAGE,
            format!("{rel} is already indexed; a correction is a new file that supersedes it"),
        ));
    }
    if let Some(s) = supersedes
        && !rows.iter().any(|r| r.path == s)
    {
        return Err((
            EXIT_USAGE,
            format!("--supersedes {s} is not an indexed path"),
        ));
    }
    let bytes = fs::read(&abs).map_err(|e| (EXIT_IO, format!("{rel}: {e}")))?;
    let prev = rows
        .last()
        .map_or(GENESIS.to_string(), |r| digest(r.line.as_bytes()));
    let row = json!({
        "path": rel,
        "sha256": digest(&bytes),
        "filed_at": filed_at,
        "supersedes": supersedes,
        "prev": prev,
    })
    .to_string();
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(index_path(repo))
        .map_err(|e| (EXIT_IO, format!("{INDEX_REL}: {e}")))?;
    f.write_all(format!("{row}\n").as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|e| (EXIT_IO, format!("{INDEX_REL}: {e}")))?;
    Ok(row)
}

/// Current UTC time as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    // Civil-from-days (H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

// ------------------------------------------------------------ receipt schema

/// Errors of `v` against the JSON Schema subset the receipt schema uses
/// (see its `$comment`): type, required, properties, additionalProperties,
/// enum, const, items, minItems, minLength, format, allOf, if/then.
pub fn schema_errors(schema: &Json, v: &Json) -> Vec<String> {
    let mut out = Vec::new();
    validate(schema, v, "$", &mut out);
    out
}

fn type_name(v: &Json) -> &'static str {
    match v {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Json::Number(_) => "number",
        Json::String(_) => "string",
        Json::Array(_) => "array",
        Json::Object(_) => "object",
    }
}

fn format_ok(f: &str, s: &str) -> bool {
    let hex = |h: &str| {
        h.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    };
    match f {
        "date" => is_date(s),
        "sha256-digest" => s
            .strip_prefix("sha256:")
            .is_some_and(|h| h.len() == 64 && hex(h)),
        "bead-key" => bead_key(s),
        "git-commit" => (7..=40).contains(&s.len()) && hex(s),
        _ => true,
    }
}

fn validate(s: &Json, v: &Json, at: &str, out: &mut Vec<String>) {
    let Some(s) = s.as_object() else { return };
    if let Some(t) = s.get("type") {
        let allowed: Vec<&str> = match t {
            Json::String(x) => vec![x.as_str()],
            Json::Array(xs) => xs.iter().filter_map(Json::as_str).collect(),
            _ => Vec::new(),
        };
        let actual = type_name(v);
        let ok = allowed
            .iter()
            .any(|a| *a == actual || (*a == "number" && actual == "integer"));
        if !ok {
            out.push(format!(
                "{at}: is {actual}, expected {}",
                allowed.join(" or ")
            ));
            return;
        }
    }
    if let Some(e) = s.get("enum").and_then(Json::as_array)
        && !e.contains(v)
    {
        out.push(format!(
            "{at}: {v} is not one of {}",
            Json::Array(e.clone())
        ));
    }
    if let Some(c) = s.get("const")
        && c != v
    {
        out.push(format!("{at}: {v} is not {c}"));
    }
    if let Json::String(text) = v {
        if let Some(n) = s.get("minLength").and_then(Json::as_u64)
            && (text.chars().count() as u64) < n
        {
            out.push(format!("{at}: shorter than {n}"));
        }
        if let Some(f) = s.get("format").and_then(Json::as_str)
            && !format_ok(f, text)
        {
            out.push(format!("{at}: {text:?} is not a {f}"));
        }
    }
    if let Json::Array(items) = v {
        if let Some(n) = s.get("minItems").and_then(Json::as_u64)
            && (items.len() as u64) < n
        {
            out.push(format!("{at}: fewer than {n} items"));
        }
        if let Some(item_schema) = s.get("items") {
            for (i, item) in items.iter().enumerate() {
                validate(item_schema, item, &format!("{at}[{i}]"), out);
            }
        }
    }
    if let Json::Object(obj) = v {
        if let Some(req) = s.get("required").and_then(Json::as_array) {
            for r in req.iter().filter_map(Json::as_str) {
                if !obj.contains_key(r) {
                    out.push(format!("{at}: missing {r}"));
                }
            }
        }
        let props = s.get("properties").and_then(Json::as_object);
        if let Some(props) = props {
            for (k, ps) in props {
                if let Some(x) = obj.get(k) {
                    validate(ps, x, &format!("{at}.{k}"), out);
                }
            }
        }
        if s.get("additionalProperties") == Some(&Json::Bool(false)) {
            for k in obj.keys() {
                if !props.is_some_and(|p| p.contains_key(k)) {
                    out.push(format!("{at}: unexpected field {k}"));
                }
            }
        }
    }
    if let Some(all) = s.get("allOf").and_then(Json::as_array) {
        for sub in all {
            validate(sub, v, at, out);
        }
    }
    if let (Some(cond), Some(then)) = (s.get("if"), s.get("then")) {
        let mut probe = Vec::new();
        validate(cond, v, at, &mut probe);
        if probe.is_empty() {
            validate(then, v, at, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        assert!(gate_id("GATE-SRC-EP724-ARCHIVE") && gate_id("KILL-SRC-2"));
        assert!(!gate_id("gate-epi-7") && !gate_id("GATE") && !gate_id("GATE-Epi-7"));
        assert!(
            bead_key("BD-0007.2")
                && bead_key("BDX-0019")
                && !bead_key("BD-7")
                && !bead_key("bd-0001")
        );
        assert!(kebab("m0-exit-kill-judgment") && !kebab("Archive") && !kebab("a--b"));
        assert!(
            kill_judgment_key("m6-exit-kill-judgment")
                && !kill_judgment_key("m7-exit-kill-judgment")
        );
        assert!(is_date("2026-12-31") && !is_date("2026-13-01") && !is_date("2026-1-01"));
        assert!(exit_name("M0-exit") && !exit_name("M9-exit"));
        assert!(
            adr_link("docs/adr/ADR-TBA-archive-rescope.md") && adr_link("docs/adr/ADR-12-x.md")
        );
        assert!(!adr_link("docs/adr/ADR-x.md"));
    }

    #[test]
    fn classify_paths() {
        assert_eq!(
            classify("gates/GATE-SRC-EP724-ARCHIVE/2026-12-30-archive.md"),
            Some(Class::Record)
        );
        assert_eq!(classify("gates/gate-epi-7/2026-12-01-m1-ledger.md"), None);
        assert_eq!(
            classify("gates/GATE-EPI-7/_repeats.log"),
            Some(Class::Repeats)
        );
        assert_eq!(classify("uses/M0-exit/KILL-SRC-2.md"), Some(Class::Use));
        assert_eq!(
            classify("events/2026-12-31-missed-date.md"),
            Some(Class::Event)
        );
        assert_eq!(
            classify("receipts/BD-0007.2/2026-11-30-week0_snapshot_tool.json"),
            Some(Class::Receipt)
        );
        assert_eq!(classify("receipts/BD-0007.2/notes.json"), None);
    }

    #[test]
    fn utc_now_shape() {
        let t = utc_now();
        assert!(
            t.len() == 20 && t.ends_with('Z') && is_date(&t[..10]),
            "{t}"
        );
    }
}

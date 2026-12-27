//! `cargo xtask registry-check registries[/<file>]` (BD-0003.3; plan §35.2,
//! §0.3, App. B.6). The `docs/delivery` ledger mode is BD-0005.1's
//! ([`crate::ledger`]) and is routed before this module is reached.
//!
//! Every `registries/**/*.toml` needs a registered schema in
//! `registries/_schemas.toml`; a file without one fails `registry/schema`
//! (it is never skipped). A registration either describes the file's
//! sections declaratively or names a validator (`gate-keys`: BD-0005.1's
//! `registries/gate_keys/_schema.toml`, enforced by
//! [`crate::ledger::key_file_problems`]). Rules:
//!
//! - `registry/schema`: an unregistered file, a parse error, an unknown or
//!   missing section or field, a value of the wrong type or outside its set;
//! - `registry/duplicate-id`: two rows of one section share an `id` or a
//!   `unique` field;
//! - `registry/tombstone-reuse`: a live row's id is in the section's
//!   tombstone table (read from the registry, never a built-in list);
//! - `registry/coverage`: a generated doc lacks a live id, or a generated
//!   dispatch file misses a live id or names an id that is not live;
//! - `registry/parity`: a generated table differs from its registry;
//! - `registry/problem-class`: `registries/problem_classes.toml` schema,
//!   unique IDs/names, §36.1 determinism classes, or an unregistered class ID
//!   cited by `registries/consumer_admissions.toml` (BD-0333.4);
//! - `registry/admission-schema`: missing/mistyped `ConsumerAdmission` or
//!   `FoundationPin` field, empty `fixtures`, invalid hash/enum (BD-0333.4);
//! - `registry/admission-capability`: admitted capability disagrees with its
//!   pinned package, declared problem class, or admissible arithmetic (BD-0333.4).
//!
//! Output: JSON report on stdout (and `--out`); exit 0 clean, 2 usage, 3
//! violations, 5 I/O.

#[path = "admissions.rs"]
pub mod admissions;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::{Value as Json, json};
use sha2::{Digest as _, Sha256};
use toml::Value;

use frr_verbs::seeds;

use crate::{ledger, loc, owner_decisions, refusals};

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const LIST: &str = "registries/_schemas.toml";
pub const RULES: [&str; 28] = [
    "registry/schema",
    "registry/duplicate-id",
    "registry/tombstone-reuse",
    "registry/coverage",
    "registry/parity",
    admissions::RULE_PROBLEM_CLASS,
    admissions::RULE_ADMISSION_SCHEMA,
    admissions::RULE_ADMISSION_CAPABILITY,
    owner_decisions::RULE_OWNER_DECISIONS,
    refusals::RULES[0],
    refusals::RULES[1],
    refusals::RULES[2],
    refusals::RULES[3],
    refusals::RULES[4],
    refusals::RULES[5],
    refusals::RULES[6],
    refusals::RULES[7],
    seeds::RULES[0],
    seeds::RULES[1],
    seeds::RULES[2],
    seeds::RULES[3],
    seeds::RULES[4],
    seeds::RULES[5],
    seeds::RULES[6],
    crate::lic::RULES[0],
    crate::lic::RULES[1],
    crate::lic::RULES[2],
    crate::lic::RULES[3],
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub detail: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    #[serde(default)]
    registry: Vec<Registration>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registration {
    name: String,
    /// Repository-relative paths or globs (`*` within a segment).
    files: Vec<String>,
    #[serde(default)]
    validator: Option<String>,
    /// The validator's schema file (exempt from needing a schema itself).
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    note: String,
    #[serde(default)]
    section: BTreeMap<String, Section>,
    #[serde(default)]
    generated: Vec<Generated>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    /// `table`, `rows` (an array of tables) or a value type.
    #[serde(rename = "type")]
    ty: String,
    #[serde(default)]
    required: BTreeMap<String, Value>,
    #[serde(default)]
    optional: BTreeMap<String, Value>,
    /// `rows`: the identifying field.
    #[serde(default)]
    id: Option<String>,
    /// `rows`: further fields unique across rows.
    #[serde(default)]
    unique: Vec<String>,
    /// `rows`: the rows section whose ids are retired for this one.
    #[serde(default)]
    tombstones: Option<String>,
    #[serde(default)]
    absent_ok: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Generated {
    section: String,
    path: String,
    /// `parity` (a TSV of `columns`), `doc` or `dispatch` (coverage by
    /// `token`).
    check: String,
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    token: String,
}

const VALUE_TYPES: [&str; 8] = [
    "string",
    "integer",
    "float",
    "boolean",
    "date",
    "string-array",
    "array",
    "table",
];

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    /// `registries` or one `registries/<file>.toml`.
    pub target: String,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Checked file -> (registration, rows).
    pub files: BTreeMap<String, (String, usize)>,
    /// Checked file -> sha256 of its bytes.
    pub digests: BTreeMap<String, String>,
    pub violations: Vec<Violation>,
}

impl Report {
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.violations.iter().map(|v| v.rule).collect()
    }
    pub fn hits(&self, rule: &str) -> Vec<&Violation> {
        self.violations.iter().filter(|v| v.rule == rule).collect()
    }
    pub fn exit(&self) -> u8 {
        if self.violations.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
    pub fn to_json(&self) -> Json {
        let counts: serde_json::Map<String, Json> = RULES
            .iter()
            .map(|r| {
                (
                    r.to_string(),
                    json!(self.violations.iter().filter(|v| v.rule == *r).count()),
                )
            })
            .collect();
        json!({
            "check": "registries",
            "files": self.files.iter().map(|(f, (r, n))| json!({"file": f, "registration": r, "rows": n, "digest": self.digests.get(f)})).collect::<Vec<_>>(),
            "rules": counts,
            "violations": self.violations.iter().map(|v| json!({"rule": v.rule, "path": v.path, "detail": v.detail})).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

struct Cx {
    out: Vec<Violation>,
}

impl Cx {
    fn v(&mut self, rule: &'static str, path: &str, detail: impl Into<String>) {
        self.out.push(Violation {
            rule,
            path: path.to_string(),
            detail: detail.into(),
        });
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::String(_) => "string",
        Value::Integer(_) => "integer",
        Value::Float(_) => "float",
        Value::Boolean(_) => "boolean",
        Value::Datetime(_) => "datetime",
        Value::Array(_) => "array",
        Value::Table(_) => "table",
    }
}

/// A scalar rendering for ids, tokens and TSV cells.
fn cell(v: &Value) -> String {
    match v {
        Value::String(s) => s
            .replace('\\', "\\\\")
            .replace('\t', "\\t")
            .replace('\n', "\\n"),
        Value::Array(a) => a.iter().map(cell).collect::<Vec<_>>().join(","),
        Value::Table(_) => "{table}".into(),
        other => other.to_string(),
    }
}

/// Problems of one value against a field spec (a type name, or a table with
/// `type` and optionally `one_of`, `min_items`, `required`, `optional`).
fn check_value(v: &Value, spec: &Value, at: &str, out: &mut Vec<String>) {
    let (ty, opts) = match spec {
        Value::String(s) => (s.as_str(), None),
        Value::Table(t) => (
            t.get("type").and_then(Value::as_str).unwrap_or("?"),
            Some(t),
        ),
        _ => ("?", None),
    };
    let ok = match ty {
        "string" => v.is_str(),
        "integer" => v.is_integer(),
        "float" => v.is_float() || v.is_integer(),
        "boolean" => v.is_bool(),
        "date" => v.as_str().is_some_and(ledger::is_date),
        "string-array" => v.as_array().is_some_and(|a| a.iter().all(Value::is_str)),
        "array" => v.is_array(),
        "table" => v.is_table(),
        _ => {
            out.push(format!("{at}: unknown field type `{ty}` in {LIST}"));
            return;
        }
    };
    if !ok {
        out.push(format!("{at}: expected {ty}, found {}", type_name(v)));
        return;
    }
    let Some(opts) = opts else { return };
    if let Some(set) = opts.get("one_of").and_then(Value::as_array) {
        let allowed: Vec<&str> = set.iter().filter_map(Value::as_str).collect();
        let s = v.as_str().unwrap_or_default();
        if !allowed.contains(&s) {
            out.push(format!("{at}: `{s}` is not one of {allowed:?}"));
        }
    }
    if let Some(n) = opts.get("min_items").and_then(Value::as_integer)
        && v.as_array().is_some_and(|a| (a.len() as i64) < n)
    {
        out.push(format!("{at}: fewer than {n} item(s)"));
    }
    if ty == "table" {
        let req = opts.get("required").and_then(Value::as_table);
        let opt = opts.get("optional").and_then(Value::as_table);
        let empty = toml::Table::new();
        check_fields(
            v.as_table().unwrap(),
            req.unwrap_or(&empty),
            opt.unwrap_or(&empty),
            at,
            out,
        );
    }
}

fn check_fields(
    t: &toml::Table,
    required: &toml::Table,
    optional: &toml::Table,
    at: &str,
    out: &mut Vec<String>,
) {
    for (k, spec) in required {
        match t.get(k) {
            Some(v) => check_value(v, spec, &format!("{at}.{k}"), out),
            None => out.push(format!("{at}: missing required field `{k}`")),
        }
    }
    for (k, v) in t {
        match optional.get(k) {
            Some(spec) => check_value(v, spec, &format!("{at}.{k}"), out),
            None if !required.contains_key(k) => out.push(format!("{at}: unknown field `{k}`")),
            None => {}
        }
    }
}

fn to_table(m: &BTreeMap<String, Value>) -> toml::Table {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Tokens `<prefix><digits>` bounded by non-alphanumerics.
pub fn tokens(text: &str, prefix: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if prefix.is_empty() {
        return out;
    }
    let b = text.as_bytes();
    let mut from = 0;
    while let Some(k) = text[from..].find(prefix) {
        let start = from + k;
        let mut end = start + prefix.len();
        while end < b.len() && b[end].is_ascii_digit() {
            end += 1;
        }
        let before_ok = start == 0 || !b[start - 1].is_ascii_alphanumeric();
        let after_ok = end >= b.len() || !b[end].is_ascii_alphanumeric();
        if end > start + prefix.len() && before_ok && after_ok {
            out.insert(text[start..end].to_string());
        }
        from = start + prefix.len();
    }
    out
}

/// The TSV a `parity` artifact must equal byte for byte.
pub fn render_tsv(rows: &[&toml::Table], columns: &[String]) -> String {
    let mut s = columns.join("\t") + "\n";
    for r in rows {
        let cells: Vec<String> = columns
            .iter()
            .map(|c| r.get(c).map(cell).unwrap_or_default())
            .collect();
        s += &(cells.join("\t") + "\n");
    }
    s
}

/// Check one declaratively described file; returns its row count.
fn check_declared(cx: &mut Cx, repo: &Path, rel: &str, reg: &Registration) -> usize {
    let text = match fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            cx.v("registry/schema", rel, format!("unreadable: {e}"));
            return 0;
        }
    };
    let doc: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            cx.v(
                "registry/schema",
                rel,
                format!("not TOML: {}", e.to_string().lines().next().unwrap_or("")),
            );
            return 0;
        }
    };
    let mut problems = Vec::new();
    for k in doc.keys() {
        if !reg.section.contains_key(k) {
            problems.push(format!("unknown section `{k}` (registration {})", reg.name));
        }
    }
    let mut rows_total = 0;
    let mut live: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (name, sec) in &reg.section {
        let Some(v) = doc.get(name) else {
            if !sec.absent_ok {
                problems.push(format!("missing section `{name}`"));
            }
            continue;
        };
        match sec.ty.as_str() {
            "rows" => {
                let Some(rows) = v.as_array().filter(|a| a.iter().all(Value::is_table)) else {
                    problems.push(format!(
                        "`{name}`: expected an array of tables, found {}",
                        type_name(v)
                    ));
                    continue;
                };
                rows_total += rows.len();
                let (req, opt) = (to_table(&sec.required), to_table(&sec.optional));
                for (i, r) in rows.iter().enumerate() {
                    check_fields(
                        r.as_table().unwrap(),
                        &req,
                        &opt,
                        &format!("{name}[{i}]"),
                        &mut problems,
                    );
                }
                let mut keyed: Vec<&String> = sec.id.iter().collect();
                keyed.extend(sec.unique.iter());
                for field in keyed {
                    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
                    for (i, r) in rows.iter().enumerate() {
                        let Some(x) = r.get(field) else { continue };
                        let key = cell(x);
                        if let Some(j) = seen.insert(key.clone(), i) {
                            cx.v(
                                "registry/duplicate-id",
                                rel,
                                format!("`{name}` rows {j} and {i} share {field} = {key}"),
                            );
                        }
                    }
                }
                if let Some(id) = &sec.id {
                    live.insert(
                        name,
                        rows.iter().filter_map(|r| r.get(id)).map(cell).collect(),
                    );
                }
            }
            "table" => match v.as_table() {
                Some(t) => check_fields(
                    t,
                    &to_table(&sec.required),
                    &to_table(&sec.optional),
                    name,
                    &mut problems,
                ),
                None => problems.push(format!("`{name}`: expected table, found {}", type_name(v))),
            },
            ty => check_value(v, &Value::String(ty.to_string()), name, &mut problems),
        }
    }
    for p in problems {
        cx.v("registry/schema", rel, p);
    }
    // Tombstones: read from the registry's own table.
    for (name, sec) in &reg.section {
        let Some(tomb) = &sec.tombstones else {
            continue;
        };
        let tsec = &reg.section[tomb];
        let tid = tsec.id.as_deref().unwrap_or("id");
        let retired: BTreeMap<String, String> = doc
            .get(tomb)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let id = cell(r.get(tid)?);
                let to = r.get("successor").map(cell).unwrap_or_default();
                Some((id, to))
            })
            .collect();
        for id in live.get(name.as_str()).into_iter().flatten() {
            if let Some(to) = retired.get(id) {
                cx.v(
                    "registry/tombstone-reuse",
                    rel,
                    format!(
                        "`{name}` row {id} reuses a tombstoned id (retired to {to}; `{tomb}` table)"
                    ),
                );
            }
        }
    }
    // Generated artifacts.
    for g in &reg.generated {
        let rows: Vec<&toml::Table> = doc
            .get(&g.section)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_table)
            .collect();
        let ids: BTreeSet<String> = live
            .get(g.section.as_str())
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        let found = fs::read_to_string(repo.join(&g.path));
        match g.check.as_str() {
            "parity" => {
                let want = render_tsv(&rows, &g.columns);
                match found {
                    Err(e) => cx.v(
                        "registry/parity",
                        &g.path,
                        format!("generated from {rel} but unreadable: {e}"),
                    ),
                    Ok(have) if have != want => {
                        let (w, h): (Vec<&str>, Vec<&str>) =
                            (want.lines().collect(), have.lines().collect());
                        let n = (0..w.len().max(h.len()))
                            .find(|&i| w.get(i) != h.get(i))
                            .unwrap_or(0);
                        cx.v(
                            "registry/parity",
                            &g.path,
                            format!(
                                "differs from {rel} at line {}: registry {:?}, generated {:?}",
                                n + 1,
                                w.get(n).copied().unwrap_or("<none>"),
                                h.get(n).copied().unwrap_or("<none>")
                            ),
                        );
                    }
                    Ok(_) => {}
                }
            }
            "doc" | "dispatch" => {
                let Ok(have) = found else {
                    cx.v(
                        "registry/coverage",
                        &g.path,
                        format!("generated from {rel} but missing"),
                    );
                    continue;
                };
                let named = tokens(&have, &g.token);
                for id in ids.difference(&named) {
                    let what = if g.check == "doc" {
                        "doc entry"
                    } else {
                        "dispatch arm"
                    };
                    cx.v(
                        "registry/coverage",
                        &g.path,
                        format!("{id} ({rel} `{}`) has no {what}", g.section),
                    );
                }
                if g.check == "dispatch" {
                    for t in named.difference(&ids) {
                        cx.v(
                            "registry/coverage",
                            &g.path,
                            format!(
                                "dispatch names {t}, which is not a live `{}` id in {rel}",
                                g.section
                            ),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    rows_total
}

/// Problems in the schema list itself (reported against it).
fn list_problems(list: &List) -> Vec<String> {
    let mut p = Vec::new();
    let mut names = BTreeSet::new();
    for r in &list.registry {
        if !names.insert(&r.name) {
            p.push(format!("registration `{}` appears twice", r.name));
        }
        match r.validator.as_deref() {
            Some("gate-keys") => {
                if r.schema.is_none() || !r.section.is_empty() {
                    p.push(format!(
                        "`{}`: validator gate-keys takes `schema` and no sections",
                        r.name
                    ));
                }
            }
            Some(
                "problem-classes"
                | "consumer-admissions"
                | "refusals"
                | "verbs"
                | "licence-positions"
                | "policy-matrix"
                | "generated-topology"
                | "plan-constraints"
                | "movement-truth"
                | "lic-enforcement",
            ) => {
                if !r.section.is_empty() {
                    p.push(format!(
                        "`{}`: validator {} takes no declarative sections",
                        r.name,
                        r.validator.as_deref().unwrap_or("")
                    ));
                }
            }
            Some(v) => p.push(format!("`{}`: unknown validator `{v}`", r.name)),
            None if r.section.is_empty() => {
                p.push(format!("`{}`: no sections and no validator", r.name))
            }
            None => {}
        }
        for (n, s) in &r.section {
            let rows = s.ty == "rows";
            if !(rows || s.ty == "table" || VALUE_TYPES.contains(&s.ty.as_str())) {
                p.push(format!(
                    "`{}` section `{n}`: unknown type `{}`",
                    r.name, s.ty
                ));
            }
            if !rows && (s.id.is_some() || !s.unique.is_empty() || s.tombstones.is_some()) {
                p.push(format!(
                    "`{}` section `{n}`: id/unique/tombstones need type rows",
                    r.name
                ));
            }
            if let Some(t) = &s.tombstones
                && r.section.get(t).is_none_or(|x| x.ty != "rows")
            {
                p.push(format!(
                    "`{}` section `{n}`: tombstone table `{t}` is not a rows section",
                    r.name
                ));
            }
        }
        for g in &r.generated {
            let ok_sec = r
                .section
                .get(&g.section)
                .is_some_and(|s| s.ty == "rows" && s.id.is_some());
            let ok_check = match g.check.as_str() {
                "parity" => !g.columns.is_empty(),
                "doc" | "dispatch" => !g.token.is_empty(),
                _ => false,
            };
            if !ok_sec || !ok_check || r.files.len() != 1 || r.files[0].contains('*') {
                p.push(format!(
                    "`{}`: generated {} needs one literal file, a rows section with an id, and columns (parity) or a token (doc, dispatch)",
                    r.name, g.path
                ));
            }
        }
    }
    p
}

// These registries commit other local files. Check the selected checkout
// even when it differs from the checkout that built this executable.
fn family_rows(repo: &Path, rel: &str, validator: &str) -> Result<usize, String> {
    let read = |file: &str| fs::read_to_string(repo.join(file)).map_err(|e| format!("{file}: {e}"));
    let text = read(rel)?;
    match (validator, rel) {
        ("generated-topology", "registries/generated_topology.toml") => {
            let index = "registries/generated_topology_fingerprints.bin";
            let bytes = fs::read(repo.join(index)).map_err(|e| format!("{index}: {e}"))?;
            frr_gen::generated::validate_registry(
                &text,
                &read("fixtures/yard/fx-flat-1.toml")?,
                &read("crates/frr-gen/cards/profile-sl1-v1.toml")?,
                &bytes,
            )
        }
        ("plan-constraints", "registries/plan_constraints.toml") => {
            return frr_plan::check::validate_constraints(&text);
        }
        ("movement-truth", "registries/movement_truth.toml") => frr_gen::tyc5::validate_registry(
            &text,
            &read("fixtures/shortline/tyc5/fresh-counts.toml")?,
            &read("fixtures/shortline/tyc5/stale-batch.toml")?,
        ),
        _ => return Err(format!("unexpected registry for {validator}")),
    }
    .map_err(|e| e.to_string())
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    run_with_as_of(opt, None)
}

pub fn run_with_as_of(opt: &Options, as_of: Option<&str>) -> Result<Report, (u8, String)> {
    let target = opt
        .target
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string();
    let single = match target.as_str() {
        "registries" => None,
        t if t.starts_with("registries/") && t.ends_with(".toml") => Some(t.to_string()),
        t if t == owner_decisions::CALENDAR_REL || t.ends_with("/owner_decisions.md") => {
            let repo = fs::canonicalize(&opt.repo)
                .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
            let cal = owner_decisions::check_file(&repo, t, as_of).map_err(|e| (EXIT_IO, e))?;
            let mut report = Report::default();
            report.files.insert(
                t.to_string(),
                (
                    "owner-decisions".to_string(),
                    cal.od_rows.len() + cal.external_rows.len(),
                ),
            );
            report.violations = cal.violations;
            return Ok(report);
        }
        t => {
            return Err((
                EXIT_USAGE,
                format!(
                    "registry-check: {t} is neither docs/delivery, docs/delivery/owner_decisions.md, registries nor registries/<file>.toml"
                ),
            ));
        }
    };
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let mut cx = Cx { out: Vec::new() };
    let list: List = match fs::read_to_string(repo.join(LIST)) {
        Ok(t) => match toml::from_str(&t) {
            Ok(l) => l,
            Err(e) => {
                cx.v(
                    "registry/schema",
                    LIST,
                    format!(
                        "not a schema list: {}",
                        e.to_string().lines().next().unwrap_or("")
                    ),
                );
                List {
                    registry: Vec::new(),
                }
            }
        },
        Err(e) => {
            cx.v("registry/schema", LIST, format!("missing schema list: {e}"));
            List {
                registry: Vec::new(),
            }
        }
    };
    let bad = list_problems(&list);
    let list_ok = bad.is_empty();
    for p in bad {
        cx.v("registry/schema", LIST, p);
    }
    let mut files = Vec::new();
    let dir = repo.join("registries");
    if dir.is_dir() {
        loc::walk(&dir, &BTreeSet::new(), &mut files).map_err(|e| (EXIT_IO, e))?;
    }
    let mut rels: Vec<String> = files
        .iter()
        .map(|p| loc::rel(&repo, p))
        .filter(|r| r.ends_with(".toml"))
        .collect();
    rels.sort();
    let schemas: BTreeSet<&str> = list
        .registry
        .iter()
        .filter_map(|r| r.schema.as_deref())
        .collect();
    for r in &list.registry {
        for f in &r.files {
            if !f.contains('*') && !rels.contains(f) {
                cx.v(
                    "registry/schema",
                    f,
                    format!("registered by `{}` but missing", r.name),
                );
            }
        }
        if let Some(s) = &r.schema
            && !repo.join(s).is_file()
        {
            cx.v(
                "registry/schema",
                s,
                format!("schema of `{}` is missing", r.name),
            );
        }
    }
    let mut report = Report::default();
    for rel in &rels {
        if rel == LIST
            || schemas.contains(rel.as_str())
            || single.as_ref().is_some_and(|s| s != rel)
        {
            continue;
        }
        let regs: Vec<&Registration> = list
            .registry
            .iter()
            .filter(|r| r.files.iter().any(|g| loc::glob(g, rel)))
            .collect();
        match regs.as_slice() {
            [] => cx.v(
                "registry/schema",
                rel,
                format!("no registered schema in {LIST}"),
            ),
            [reg] if list_ok => {
                let rows = match reg.validator.as_deref() {
                    Some("gate-keys") => {
                        let stem = Path::new(rel)
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy();
                        let text = fs::read_to_string(repo.join(rel)).unwrap_or_default();
                        for p in ledger::key_file_problems(&stem, &text) {
                            cx.v("registry/schema", rel, p);
                        }
                        0
                    }
                    Some("problem-classes") => {
                        admissions::check_problem_classes(&repo, rel, &mut cx.out)
                    }
                    Some("consumer-admissions") => {
                        admissions::check_consumer_admissions(&repo, rel, &mut cx.out)
                    }
                    Some("refusals") => refusals::check_refusals(&repo, rel, &mut cx.out),
                    Some("verbs") => crate::verbs::check_registry(&repo, rel, &mut cx.out),
                    Some("licence-positions") => {
                        crate::verbs::check_licence_positions(&repo, rel, &mut cx.out)
                    }
                    Some("policy-matrix") => {
                        crate::verbs::check_policy_matrix(&repo, rel, &mut cx.out)
                    }
                    Some("lic-enforcement") => crate::lic::check(&repo, rel, &mut cx.out),
                    Some(
                        validator @ ("generated-topology" | "movement-truth" | "plan-constraints"),
                    ) => family_rows(&repo, rel, validator).unwrap_or_else(|e| {
                        cx.v("registry/schema", rel, e);
                        0
                    }),
                    _ => check_declared(&mut cx, &repo, rel, reg),
                };
                report.files.insert(rel.clone(), (reg.name.clone(), rows));
                if let Ok(bytes) = fs::read(repo.join(rel)) {
                    report
                        .digests
                        .insert(rel.clone(), format!("{:x}", Sha256::digest(&bytes)));
                }
            }
            [_] => {}
            many => cx.v(
                "registry/schema",
                rel,
                format!(
                    "matched by {} registrations: {:?}",
                    many.len(),
                    many.iter().map(|r| &r.name).collect::<Vec<_>>()
                ),
            ),
        }
    }
    if let Some(s) = &single
        && !rels.contains(s)
    {
        return Err((EXIT_IO, format!("{s}: no such registry file")));
    }
    if single.is_none() && repo.join(owner_decisions::CALENDAR_REL).is_file() {
        let cal = owner_decisions::check_file(&repo, owner_decisions::CALENDAR_REL, as_of)
            .map_err(|e| (EXIT_IO, e))?;
        report.files.insert(
            owner_decisions::CALENDAR_REL.to_string(),
            (
                "owner-decisions".to_string(),
                cal.od_rows.len() + cal.external_rows.len(),
            ),
        );
        cx.out.extend(cal.violations);
    }
    cx.out.sort();
    cx.out.dedup();
    report.violations = cx.out;
    Ok(report)
}

/// `cargo xtask registry-check <registries[/<file>] | docs/delivery/owner_decisions.md> [--repo <dir>] [--as-of <YYYY-MM-DD>] [--out <json>]`.
pub fn check(target: &str, rest: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        target: target.to_string(),
    };
    let mut out = None;
    let mut as_of = None;
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let Some(v) = it.next() else {
            eprintln!("registry-check: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(v),
            "--out" => out = Some(PathBuf::from(v)),
            "--as-of" => as_of = Some(v.clone()),
            _ => {
                eprintln!("registry-check: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let trimmed = target.trim_start_matches("./").trim_end_matches('/');
    if trimmed == owner_decisions::CALENDAR_REL || trimmed.ends_with("/owner_decisions.md") {
        let repo = match fs::canonicalize(&opt.repo) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {e}", opt.repo.display());
                return ExitCode::from(EXIT_IO);
            }
        };
        let cal = match owner_decisions::check_file(&repo, trimmed, as_of.as_deref()) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(EXIT_IO);
            }
        };
        let text = format!("{:#}\n", cal.to_json());
        if let Some(p) = &out
            && let Err(e) = fs::write(p, &text)
        {
            eprintln!("registry-check: {}: {e}", p.display());
            return ExitCode::from(EXIT_IO);
        }
        print!("{text}");
        eprintln!(
            "registry-check owner-decisions: {} OD row(s), {} external row(s), {} violation(s)",
            cal.od_rows.len(),
            cal.external_rows.len(),
            cal.violations.len()
        );
        return ExitCode::from(if cal.violations.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        });
    }
    let report = match run_with_as_of(&opt, as_of.as_deref()) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("{e}");
            return ExitCode::from(code);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("registry-check: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "registry-check registries: {} file(s), {} violation(s)",
        report.files.len(),
        report.violations.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_bounds() {
        let t = tokens("RC-101, RC-7060 xRC-5 RC- RC-202a (RC-303)", "RC-");
        assert_eq!(
            t,
            ["RC-101", "RC-303", "RC-7060"]
                .iter()
                .map(|s| s.to_string())
                .collect()
        );
    }

    #[test]
    fn tsv_render_escapes() {
        let r: toml::Table =
            toml::from_str("id = \"RC-1\"\nname = \"a\\tb\"\nn = 3\nxs = [\"p\", \"q\"]").unwrap();
        let cols: Vec<String> = ["id", "name", "n", "xs", "absent"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            render_tsv(&[&r], &cols),
            "id\tname\tn\txs\tabsent\nRC-1\ta\\tb\t3\tp,q\t\n"
        );
    }

    #[test]
    fn value_specs() {
        let spec: Value =
            toml::from_str::<toml::Table>("s = { type = \"string\", one_of = [\"Lift\"] }")
                .unwrap()["s"]
                .clone();
        let mut p = Vec::new();
        check_value(&Value::String("Copy".into()), &spec, "x", &mut p);
        check_value(&Value::String("Lift".into()), &spec, "y", &mut p);
        check_value(
            &Value::Integer(1),
            &Value::String("date".into()),
            "z",
            &mut p,
        );
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].starts_with("x:") && p[1].starts_with("z:"));
    }
}

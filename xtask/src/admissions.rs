//! BD-0333.4: Schema and semantic validation for `registries/problem_classes.toml`
//! and `registries/consumer_admissions.toml` (plan §34.1, §34.4 GATE-SUITE-1, §36.1).
//!
//! Intentionally defines no structs or enums named after BD-0333.1's shared-vocabulary
//! types (`ConsumerAdmission`, `FoundationPin`, `ProblemClassId`, `ArithmeticClass`,
//! `Consumption`, `PinnedArtifact`, `Determinism`), validating TOML tables directly
//! against the plan §34.4 / §36.1 schemas so Rule 36's single-definition invariant
//! stays clean.
//!
//! Rules (HYPOTHESIS):
//! - `registry/problem-class`: schema, unique `u16` IDs, unique names, §36.1
//!   determinism class definitions, and registered-class references from admissions;
//! - `registry/admission-schema`: all 9 `ConsumerAdmission` fields and all 7
//!   `FoundationPin` fields present and typed, non-empty `fixtures` of content hashes,
//!   valid `closure` content hash, valid `ArithmeticClass`, valid §36.1 `determinism`,
//!   valid `pin.gate` and `pin.fallback`;
//! - `registry/admission-capability`: admitted `capability` crate equals the pinned
//!   package, `capability` is listed in the declared class's `implemented_by`, and
//!   `arithmetic` is in the class's `admissible_arithmetic`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
#[cfg(any(
    feature = "mut-adm-prefix-capability",
    feature = "mut-adm-accept-unknown-class",
    feature = "mut-adm-skip-pin-fields"
))]
use std::sync::atomic::{AtomicU64, Ordering};

use toml::Value;

use super::Violation;

/// Rule name for `problem_classes.toml` validity and registered-class lookup (HYPOTHESIS).
pub const RULE_PROBLEM_CLASS: &str = "registry/problem-class";
/// Rule name for `ConsumerAdmission` / `FoundationPin` schema completeness and types (HYPOTHESIS).
pub const RULE_ADMISSION_SCHEMA: &str = "registry/admission-schema";
/// Rule name for capability-to-package, capability-to-class, and arithmetic-to-class checks (HYPOTHESIS).
pub const RULE_ADMISSION_CAPABILITY: &str = "registry/admission-capability";

/// Canonical path of the problem-class registry relative to repository root.
pub const PROBLEM_CLASSES_PATH: &str = "registries/problem_classes.toml";
/// Canonical path of the consumer-admission registry relative to repository root.
pub const CONSUMER_ADMISSIONS_PATH: &str = "registries/consumer_admissions.toml";

/// §34.4 `Consumption` posture variants (line 19306).
pub const CONSUMPTION_POSTURES: [&str; 6] =
    ["Depend", "Lift", "Tool", "Subprocess", "Defer", "Refuse"];

/// §34.4 `ArithmeticClass` variants (line 19333).
pub const ARITHMETIC_CLASSES: [&str; 5] = [
    "ExactInteger",
    "ExactRational",
    "CertifiedOutwardRounded",
    "FloatPerIsa",
    "FloatPortable",
];

/// §36.1 / §36.2 determinism class codes (`D0`..`D4`, lines 19752–19762).
pub const DETERMINISM_CODES: [&str; 5] = ["D0", "D1", "D2", "D3", "D4"];

/// §34.4 `ConsumerAdmission` required fields (9 fields, lines 19322–19332).
pub const ADMISSION_REQUIRED_FIELDS: [&str; 9] = [
    "pin",
    "closure",
    "capability",
    "problem_class",
    "arithmetic",
    "determinism",
    "supported_size",
    "fixtures",
    "limitations",
];

/// §34.4 `FoundationPin` required fields (7 fields, lines 19307–19315).
pub const PIN_REQUIRED_FIELDS: [&str; 7] = [
    "project", "posture", "artifact", "features", "owner", "gate", "fallback",
];

#[cfg(feature = "mut-adm-prefix-capability")]
static MUT_ADM_PREFIX_CAPABILITY_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "mut-adm-accept-unknown-class")]
static MUT_ADM_ACCEPT_UNKNOWN_CLASS_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "mut-adm-skip-pin-fields")]
static MUT_ADM_SKIP_PIN_FIELDS_ACTIVATIONS: AtomicU64 = AtomicU64::new(0);

/// Activation count for `mut-adm-prefix-capability` (§39.6).
pub fn mut_adm_prefix_capability_activations() -> u64 {
    #[cfg(feature = "mut-adm-prefix-capability")]
    {
        MUT_ADM_PREFIX_CAPABILITY_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-adm-prefix-capability"))]
    {
        0
    }
}

/// Activation count for `mut-adm-accept-unknown-class` (§39.6).
pub fn mut_adm_accept_unknown_class_activations() -> u64 {
    #[cfg(feature = "mut-adm-accept-unknown-class")]
    {
        MUT_ADM_ACCEPT_UNKNOWN_CLASS_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-adm-accept-unknown-class"))]
    {
        0
    }
}

/// Activation count for `mut-adm-skip-pin-fields` (§39.6).
pub fn mut_adm_skip_pin_fields_activations() -> u64 {
    #[cfg(feature = "mut-adm-skip-pin-fields")]
    {
        MUT_ADM_SKIP_PIN_FIELDS_ACTIVATIONS.load(Ordering::Relaxed)
    }
    #[cfg(not(feature = "mut-adm-skip-pin-fields"))]
    {
        0
    }
}

/// Parsed problem-class row used for cross-file lookup when validating admissions.
#[derive(Debug, Clone)]
struct ProblemClassRow {
    id: u16,
    name: String,
    admissible_arithmetic: Vec<String>,
    implemented_by: Vec<String>,
}

/// Parsed problem-class and determinism-class catalog loaded from `problem_classes.toml`.
#[derive(Debug, Clone, Default)]
struct ProblemClassCatalog {
    classes: BTreeMap<u16, ProblemClassRow>,
    determinism_ids: BTreeSet<u8>,
}

fn push_v(out: &mut Vec<Violation>, rule: &'static str, path: &str, detail: impl Into<String>) {
    out.push(Violation {
        rule,
        path: path.to_string(),
        detail: detail.into(),
    });
}

fn val_type(v: &Value) -> &'static str {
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

/// Check `<algo>:<64 lowercase hex>` where `<algo>` is `blake3` or `sha256`.
pub fn is_content_hash(raw: &str) -> bool {
    let Some((algo, hex)) = raw.split_once(':') else {
        return false;
    };
    matches!(algo, "blake3" | "sha256")
        && hex.len() == 64
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Check a source revision: either a `ContentHash` or a 40-char lowercase hex git SHA.
fn is_revision(raw: &str) -> bool {
    is_content_hash(raw)
        || (raw.len() == 40
            && raw
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// Check a non-empty Rust crate/module/item path (`seg(::seg)*`, no whitespace).
fn is_rust_path(raw: &str) -> bool {
    if raw.is_empty() || raw.bytes().any(|b| b.is_ascii_whitespace()) {
        return false;
    }
    raw.split("::").all(|seg| {
        !seg.is_empty()
            && seg.bytes().enumerate().all(|(i, b)| {
                if i == 0 {
                    b.is_ascii_alphabetic() || b == b'_'
                } else {
                    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
                }
            })
    })
}

fn normalize_crate(name: &str) -> String {
    name.replace('-', "_")
}

fn capability_crate(capability: &str) -> String {
    normalize_crate(capability.split("::").next().unwrap_or(""))
}

fn req_non_empty_str<'a>(
    t: &'a toml::Table,
    field: &str,
    at: &str,
    rule: &'static str,
    rel: &str,
    out: &mut Vec<Violation>,
) -> Option<&'a str> {
    match t.get(field) {
        None => {
            push_v(
                out,
                rule,
                rel,
                format!("{at}: missing required field `{field}`"),
            );
            None
        }
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.as_str()),
        Some(Value::String(_)) => {
            push_v(
                out,
                rule,
                rel,
                format!("{at}.{field}: must be a non-empty string"),
            );
            None
        }
        Some(other) => {
            push_v(
                out,
                rule,
                rel,
                format!("{at}.{field}: expected string, found {}", val_type(other)),
            );
            None
        }
    }
}

fn req_string_array(
    t: &toml::Table,
    field: &str,
    min_items: usize,
    at: &str,
    rule: &'static str,
    rel: &str,
    out: &mut Vec<Violation>,
) -> Option<Vec<String>> {
    let Some(val) = t.get(field) else {
        push_v(
            out,
            rule,
            rel,
            format!("{at}: missing required field `{field}`"),
        );
        return None;
    };
    let Some(arr) = val.as_array() else {
        push_v(
            out,
            rule,
            rel,
            format!(
                "{at}.{field}: expected array of strings, found {}",
                val_type(val)
            ),
        );
        return None;
    };
    if arr.len() < min_items {
        push_v(
            out,
            rule,
            rel,
            format!(
                "{at}.{field}: requires at least {min_items} item(s), found {}",
                arr.len()
            ),
        );
    }
    let mut items = Vec::with_capacity(arr.len());
    let mut ok = true;
    for (idx, item) in arr.iter().enumerate() {
        match item.as_str() {
            Some(s) if !s.trim().is_empty() => items.push(s.to_owned()),
            Some(_) => {
                push_v(
                    out,
                    rule,
                    rel,
                    format!("{at}.{field}[{idx}]: must be a non-empty string"),
                );
                ok = false;
            }
            None => {
                push_v(
                    out,
                    rule,
                    rel,
                    format!(
                        "{at}.{field}[{idx}]: expected string, found {}",
                        val_type(item)
                    ),
                );
                ok = false;
            }
        }
    }
    if ok { Some(items) } else { None }
}

fn check_unknown_keys(
    t: &toml::Table,
    allowed: &[&str],
    at: &str,
    rule: &'static str,
    rel: &str,
    out: &mut Vec<Violation>,
) {
    for k in t.keys() {
        if !allowed.contains(&k.as_str()) {
            push_v(out, rule, rel, format!("{at}: unknown field `{k}`"));
        }
    }
}

/// Validate `registries/problem_classes.toml` and return `(row_count, catalog)`.
fn parse_and_check_problem_classes(
    repo: &Path,
    rel: &str,
    out: &mut Vec<Violation>,
) -> (usize, ProblemClassCatalog) {
    let mut catalog = ProblemClassCatalog::default();
    let text = match fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            push_v(out, RULE_PROBLEM_CLASS, rel, format!("unreadable: {e}"));
            return (0, catalog);
        }
    };
    let doc: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_PROBLEM_CLASS,
                rel,
                format!("not TOML: {}", e.to_string().lines().next().unwrap_or("")),
            );
            return (0, catalog);
        }
    };

    check_unknown_keys(
        &doc,
        &["schema_version", "determinism_class", "problem_class"],
        "root",
        RULE_PROBLEM_CLASS,
        rel,
        out,
    );

    match doc.get("schema_version") {
        Some(Value::Integer(1)) => {}
        Some(Value::Integer(other)) => push_v(
            out,
            RULE_PROBLEM_CLASS,
            rel,
            format!("schema_version: expected 1, found {other}"),
        ),
        Some(other) => push_v(
            out,
            RULE_PROBLEM_CLASS,
            rel,
            format!(
                "schema_version: expected integer 1, found {}",
                val_type(other)
            ),
        ),
        None => push_v(
            out,
            RULE_PROBLEM_CLASS,
            rel,
            "root: missing required field `schema_version`",
        ),
    }

    // Validate §36.1 `[[determinism_class]]` rows.
    match doc.get("determinism_class") {
        None => push_v(
            out,
            RULE_PROBLEM_CLASS,
            rel,
            "root: missing required section `determinism_class` (§36.1 classes D0..D4)",
        ),
        Some(v) => {
            let Some(rows) = v.as_array().filter(|a| a.iter().all(Value::is_table)) else {
                push_v(
                    out,
                    RULE_PROBLEM_CLASS,
                    rel,
                    format!(
                        "`determinism_class`: expected array of tables, found {}",
                        val_type(v)
                    ),
                );
                return (0, catalog);
            };
            let mut seen_ids: BTreeMap<u8, usize> = BTreeMap::new();
            let mut seen_codes: BTreeMap<String, usize> = BTreeMap::new();
            for (i, row_val) in rows.iter().enumerate() {
                let t = row_val.as_table().expect("verified table");
                let at = format!("determinism_class[{i}]");
                check_unknown_keys(
                    t,
                    &["id", "code", "name", "guarantee", "plan_ref"],
                    &at,
                    RULE_PROBLEM_CLASS,
                    rel,
                    out,
                );
                match t.get("id") {
                    None => push_v(
                        out,
                        RULE_PROBLEM_CLASS,
                        rel,
                        format!("{at}: missing required field `id`"),
                    ),
                    Some(Value::Integer(raw)) if (0..=4).contains(raw) => {
                        let id = *raw as u8;
                        if let Some(prev) = seen_ids.insert(id, i) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!("`determinism_class` rows {prev} and {i} share id = {id}"),
                            );
                        } else {
                            catalog.determinism_ids.insert(id);
                        }
                    }
                    Some(Value::Integer(raw)) => push_v(
                        out,
                        RULE_PROBLEM_CLASS,
                        rel,
                        format!("{at}.id: {raw} is outside §36.1 determinism class range 0..=4"),
                    ),
                    Some(other) => push_v(
                        out,
                        RULE_PROBLEM_CLASS,
                        rel,
                        format!("{at}.id: expected integer, found {}", val_type(other)),
                    ),
                }
                if let Some(code) = req_non_empty_str(t, "code", &at, RULE_PROBLEM_CLASS, rel, out)
                {
                    if !DETERMINISM_CODES.contains(&code) {
                        push_v(
                            out,
                            RULE_PROBLEM_CLASS,
                            rel,
                            format!("{at}.code: `{code}` is not one of {DETERMINISM_CODES:?}"),
                        );
                    } else if let Some(prev) = seen_codes.insert(code.to_owned(), i) {
                        push_v(
                            out,
                            RULE_PROBLEM_CLASS,
                            rel,
                            format!("`determinism_class` rows {prev} and {i} share code = {code}"),
                        );
                    }
                }
                req_non_empty_str(t, "name", &at, RULE_PROBLEM_CLASS, rel, out);
                req_non_empty_str(t, "guarantee", &at, RULE_PROBLEM_CLASS, rel, out);
                req_non_empty_str(t, "plan_ref", &at, RULE_PROBLEM_CLASS, rel, out);
            }
            for id in 0u8..=4 {
                if !catalog.determinism_ids.contains(&id) {
                    push_v(
                        out,
                        RULE_PROBLEM_CLASS,
                        rel,
                        format!("`determinism_class`: missing §36.1 class id {id} (D{id})"),
                    );
                }
            }
        }
    }

    // Validate `[[problem_class]]` rows.
    let mut row_count = 0usize;
    match doc.get("problem_class") {
        None => push_v(
            out,
            RULE_PROBLEM_CLASS,
            rel,
            "root: missing required section `problem_class`",
        ),
        Some(v) => {
            let Some(rows) = v.as_array().filter(|a| a.iter().all(Value::is_table)) else {
                push_v(
                    out,
                    RULE_PROBLEM_CLASS,
                    rel,
                    format!(
                        "`problem_class`: expected array of tables, found {}",
                        val_type(v)
                    ),
                );
                return (0, catalog);
            };
            row_count = rows.len();
            if rows.is_empty() {
                push_v(
                    out,
                    RULE_PROBLEM_CLASS,
                    rel,
                    "`problem_class`: must declare at least one registered problem class",
                );
            }
            let mut seen_ids: BTreeMap<u16, usize> = BTreeMap::new();
            let mut seen_names: BTreeMap<String, usize> = BTreeMap::new();
            for (i, row_val) in rows.iter().enumerate() {
                let t = row_val.as_table().expect("verified table");
                let at = format!("problem_class[{i}]");
                check_unknown_keys(
                    t,
                    &[
                        "id",
                        "name",
                        "statement",
                        "admissible_arithmetic",
                        "implemented_by",
                        "plan_ref",
                    ],
                    &at,
                    RULE_PROBLEM_CLASS,
                    rel,
                    out,
                );
                let parsed_id = match t.get("id") {
                    None => {
                        push_v(
                            out,
                            RULE_PROBLEM_CLASS,
                            rel,
                            format!("{at}: missing required field `id`"),
                        );
                        None
                    }
                    Some(Value::Integer(raw)) if *raw >= 1 && *raw <= i64::from(u16::MAX) => {
                        let id = *raw as u16;
                        if let Some(prev) = seen_ids.insert(id, i) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!("`problem_class` rows {prev} and {i} share id = {id}"),
                            );
                            None
                        } else {
                            Some(id)
                        }
                    }
                    Some(Value::Integer(raw)) => {
                        push_v(
                            out,
                            RULE_PROBLEM_CLASS,
                            rel,
                            format!(
                                "{at}.id: {raw} is outside ProblemClassId(u16) range 1..=65535"
                            ),
                        );
                        None
                    }
                    Some(other) => {
                        push_v(
                            out,
                            RULE_PROBLEM_CLASS,
                            rel,
                            format!("{at}.id: expected integer, found {}", val_type(other)),
                        );
                        None
                    }
                };
                let parsed_name = req_non_empty_str(t, "name", &at, RULE_PROBLEM_CLASS, rel, out)
                    .map(|n| {
                        if let Some(prev) = seen_names.insert(n.to_owned(), i) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!("`problem_class` rows {prev} and {i} share name = {n}"),
                            );
                        }
                        n.to_owned()
                    });
                req_non_empty_str(t, "statement", &at, RULE_PROBLEM_CLASS, rel, out);
                let parsed_arith = req_string_array(
                    t,
                    "admissible_arithmetic",
                    1,
                    &at,
                    RULE_PROBLEM_CLASS,
                    rel,
                    out,
                )
                .inspect(|items| {
                    for (idx, a) in items.iter().enumerate() {
                        if !ARITHMETIC_CLASSES.contains(&a.as_str()) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!(
                                    "{at}.admissible_arithmetic[{idx}]: `{a}` is not one of {ARITHMETIC_CLASSES:?}"
                                ),
                            );
                        }
                    }
                });
                let parsed_impls = req_string_array(
                    t,
                    "implemented_by",
                    0,
                    &at,
                    RULE_PROBLEM_CLASS,
                    rel,
                    out,
                )
                .inspect(|items| {
                    for (idx, cap) in items.iter().enumerate() {
                        if !is_rust_path(cap) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!(
                                    "{at}.implemented_by[{idx}]: `{cap}` is not a valid capability path"
                                ),
                            );
                        }
                    }
                });
                req_non_empty_str(t, "plan_ref", &at, RULE_PROBLEM_CLASS, rel, out);

                if let (Some(id), Some(name), Some(admissible_arithmetic), Some(implemented_by)) =
                    (parsed_id, parsed_name, parsed_arith, parsed_impls)
                {
                    catalog.classes.insert(
                        id,
                        ProblemClassRow {
                            id,
                            name,
                            admissible_arithmetic,
                            implemented_by,
                        },
                    );
                }
            }
        }
    }

    (row_count, catalog)
}

/// Entry point called by `xtask::registry` for `validator = "problem-classes"`.
pub fn check_problem_classes(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let (rows, _) = parse_and_check_problem_classes(repo, rel, out);
    rows
}

fn should_skip_pin_fields(at: &str) -> bool {
    #[cfg(feature = "mut-adm-skip-pin-fields")]
    {
        MUT_ADM_SKIP_PIN_FIELDS_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
        eprintln!(
            "MUTANT_ACTIVATED: mut-adm-skip-pin-fields (skipping FoundationPin field validation at `{at}`)"
        );
        true
    }
    #[cfg(not(feature = "mut-adm-skip-pin-fields"))]
    {
        let _ = at;
        false
    }
}

fn should_accept_unknown_class(at: &str, id: u16) -> bool {
    #[cfg(feature = "mut-adm-accept-unknown-class")]
    {
        MUT_ADM_ACCEPT_UNKNOWN_CLASS_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
        eprintln!(
            "MUTANT_ACTIVATED: mut-adm-accept-unknown-class (accepting unregistered problem_class id {id} at `{at}`)"
        );
        true
    }
    #[cfg(not(feature = "mut-adm-accept-unknown-class"))]
    {
        let _ = (at, id);
        false
    }
}

fn capability_matches_class(capability: &str, implemented_by: &[String]) -> bool {
    let exact = implemented_by.iter().any(|entry| entry == capability);
    #[cfg(feature = "mut-adm-prefix-capability")]
    {
        if exact {
            return true;
        }
        if implemented_by.iter().any(|entry| {
            capability
                .strip_prefix(entry.as_str())
                .is_some_and(|rest| rest.starts_with("::"))
                || entry
                    .strip_prefix(capability)
                    .is_some_and(|rest| rest.starts_with("::"))
        }) {
            MUT_ADM_PREFIX_CAPABILITY_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "MUTANT_ACTIVATED: mut-adm-prefix-capability (matched `{capability}` by path prefix against {implemented_by:?})"
            );
            return true;
        }
        false
    }
    #[cfg(not(feature = "mut-adm-prefix-capability"))]
    {
        exact
    }
}

/// Extract the pinned package name from `pin.artifact`, if present, for capability-vs-package matching.
fn extract_pinned_package(pin: &toml::Table) -> Option<String> {
    let art = pin.get("artifact")?.as_table()?;
    let kind = art.get("kind").and_then(Value::as_str)?;
    match kind {
        "Package" => art
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned),
        "SourceRevision" | "Executable" => art
            .get("package")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned),
        _ => None,
    }
}

fn check_foundation_pin(pin: &toml::Table, at: &str, rel: &str, out: &mut Vec<Violation>) {
    if should_skip_pin_fields(at) {
        return;
    }

    check_unknown_keys(
        pin,
        &PIN_REQUIRED_FIELDS,
        at,
        RULE_ADMISSION_SCHEMA,
        rel,
        out,
    );

    // 1. project: FoundationId
    req_non_empty_str(pin, "project", at, RULE_ADMISSION_SCHEMA, rel, out);

    // 2. posture: Consumption
    let posture = req_non_empty_str(pin, "posture", at, RULE_ADMISSION_SCHEMA, rel, out);
    if let Some(p) = posture
        && !CONSUMPTION_POSTURES.contains(&p)
    {
        push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}.posture: `{p}` is not one of {CONSUMPTION_POSTURES:?}"),
        );
    }

    // 3. artifact: PinnedArtifact
    match pin.get("artifact") {
        None => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}: missing required field `artifact`"),
        ),
        Some(Value::Table(art)) => {
            let art_at = format!("{at}.artifact");
            if let Some(kind) =
                req_non_empty_str(art, "kind", &art_at, RULE_ADMISSION_SCHEMA, rel, out)
            {
                match kind {
                    "Package" => {
                        check_unknown_keys(
                            art,
                            &["kind", "id", "version"],
                            &art_at,
                            RULE_ADMISSION_SCHEMA,
                            rel,
                            out,
                        );
                        req_non_empty_str(art, "id", &art_at, RULE_ADMISSION_SCHEMA, rel, out);
                        req_non_empty_str(art, "version", &art_at, RULE_ADMISSION_SCHEMA, rel, out);
                    }
                    "SourceRevision" => {
                        check_unknown_keys(
                            art,
                            &["kind", "repo", "rev", "package"],
                            &art_at,
                            RULE_ADMISSION_SCHEMA,
                            rel,
                            out,
                        );
                        req_non_empty_str(art, "repo", &art_at, RULE_ADMISSION_SCHEMA, rel, out);
                        if let Some(rev) =
                            req_non_empty_str(art, "rev", &art_at, RULE_ADMISSION_SCHEMA, rel, out)
                            && !is_revision(rev)
                        {
                            push_v(
                                out,
                                RULE_ADMISSION_SCHEMA,
                                rel,
                                format!(
                                    "{art_at}.rev: `{rev}` must be a content hash (`blake3:`/`sha256:`) or 40-char lowercase git SHA"
                                ),
                            );
                        }
                        if let Some(pkg) = art.get("package")
                            && !pkg.as_str().is_some_and(|s| !s.trim().is_empty())
                        {
                            push_v(
                                out,
                                RULE_ADMISSION_SCHEMA,
                                rel,
                                format!("{art_at}.package: must be a non-empty string"),
                            );
                        }
                    }
                    "Executable" => {
                        check_unknown_keys(
                            art,
                            &["kind", "digest", "package"],
                            &art_at,
                            RULE_ADMISSION_SCHEMA,
                            rel,
                            out,
                        );
                        if let Some(dig) = req_non_empty_str(
                            art,
                            "digest",
                            &art_at,
                            RULE_ADMISSION_SCHEMA,
                            rel,
                            out,
                        ) && !is_content_hash(dig)
                        {
                            push_v(
                                out,
                                RULE_ADMISSION_SCHEMA,
                                rel,
                                format!(
                                    "{art_at}.digest: `{dig}` must be a valid content hash (`blake3:<64hex>` or `sha256:<64hex>`)"
                                ),
                            );
                        }
                        if let Some(pkg) = art.get("package")
                            && !pkg.as_str().is_some_and(|s| !s.trim().is_empty())
                        {
                            push_v(
                                out,
                                RULE_ADMISSION_SCHEMA,
                                rel,
                                format!("{art_at}.package: must be a non-empty string"),
                            );
                        }
                    }
                    "None" => {
                        check_unknown_keys(
                            art,
                            &["kind"],
                            &art_at,
                            RULE_ADMISSION_SCHEMA,
                            rel,
                            out,
                        );
                        if !matches!(posture, Some("Defer" | "Refuse")) {
                            push_v(
                                out,
                                RULE_ADMISSION_SCHEMA,
                                rel,
                                format!(
                                    "{art_at}.kind: `None` is allowed only for `Defer` or `Refuse` posture, found {posture:?}"
                                ),
                            );
                        }
                    }
                    other => push_v(
                        out,
                        RULE_ADMISSION_SCHEMA,
                        rel,
                        format!(
                            "{art_at}.kind: `{other}` is not one of [\"Package\", \"SourceRevision\", \"Executable\", \"None\"]"
                        ),
                    ),
                }
            }
        }
        Some(other) => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}.artifact: expected table, found {}", val_type(other)),
        ),
    }

    // 4. features: Vec<FeatureName>
    req_string_array(pin, "features", 0, at, RULE_ADMISSION_SCHEMA, rel, out);

    // 5. owner: CrateOwner { crate_name, section }
    match pin.get("owner") {
        None => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}: missing required field `owner`"),
        ),
        Some(Value::Table(owner)) => {
            let owner_at = format!("{at}.owner");
            check_unknown_keys(
                owner,
                &["crate_name", "section"],
                &owner_at,
                RULE_ADMISSION_SCHEMA,
                rel,
                out,
            );
            req_non_empty_str(
                owner,
                "crate_name",
                &owner_at,
                RULE_ADMISSION_SCHEMA,
                rel,
                out,
            );
            req_non_empty_str(owner, "section", &owner_at, RULE_ADMISSION_SCHEMA, rel, out);
        }
        Some(other) => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}.owner: expected table, found {}", val_type(other)),
        ),
    }

    // 6. gate: GateId (`GATE-SUITE-1` or named `GATE-*`)
    if let Some(gate) = req_non_empty_str(pin, "gate", at, RULE_ADMISSION_SCHEMA, rel, out)
        && !gate.starts_with("GATE-")
    {
        push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("{at}.gate: `{gate}` must be `GATE-SUITE-1` or another `GATE-*` identifier"),
        );
    }

    // 7. fallback: FallbackId
    req_non_empty_str(pin, "fallback", at, RULE_ADMISSION_SCHEMA, rel, out);
}

/// Entry point called by `xtask::registry` for `validator = "consumer-admissions"`.
pub fn check_consumer_admissions(repo: &Path, rel: &str, out: &mut Vec<Violation>) -> usize {
    let text = match fs::read_to_string(repo.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            push_v(out, RULE_ADMISSION_SCHEMA, rel, format!("unreadable: {e}"));
            return 0;
        }
    };
    let doc: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!("not TOML: {}", e.to_string().lines().next().unwrap_or("")),
            );
            return 0;
        }
    };

    check_unknown_keys(
        &doc,
        &["schema_version", "admission"],
        "root",
        RULE_ADMISSION_SCHEMA,
        rel,
        out,
    );

    match doc.get("schema_version") {
        Some(Value::Integer(1)) => {}
        Some(Value::Integer(other)) => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!("schema_version: expected 1, found {other}"),
        ),
        Some(other) => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            format!(
                "schema_version: expected integer 1, found {}",
                val_type(other)
            ),
        ),
        None => push_v(
            out,
            RULE_ADMISSION_SCHEMA,
            rel,
            "root: missing required field `schema_version`",
        ),
    }

    let rows = match doc.get("admission") {
        None => return 0,
        Some(v) => match v.as_array().filter(|a| a.iter().all(Value::is_table)) {
            Some(arr) => arr,
            None => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!(
                        "`admission`: expected array of tables, found {}",
                        val_type(v)
                    ),
                );
                return 0;
            }
        },
    };

    if rows.is_empty() {
        return 0;
    }

    // Load problem_classes.toml silently (its own errors are reported under its file registration;
    // here we only need the parsed lookup tables, or report missing catalog if unreadable).
    let mut pc_ignored = Vec::new();
    let (_, catalog) = parse_and_check_problem_classes(repo, PROBLEM_CLASSES_PATH, &mut pc_ignored);
    let det_ids: BTreeSet<u8> = if catalog.determinism_ids.is_empty() {
        (0u8..=4).collect()
    } else {
        catalog.determinism_ids.clone()
    };

    let mut allowed_admission_keys: Vec<&str> = ADMISSION_REQUIRED_FIELDS.to_vec();
    allowed_admission_keys.push("fixture");

    for (i, row_val) in rows.iter().enumerate() {
        let t = row_val.as_table().expect("verified table");
        let at = format!("admission[{i}]");

        check_unknown_keys(
            t,
            &allowed_admission_keys,
            &at,
            RULE_ADMISSION_SCHEMA,
            rel,
            out,
        );

        // Optional `fixture` marker (boolean) for fixture-only rows.
        if let Some(fx) = t.get("fixture")
            && !fx.is_bool()
        {
            push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!("{at}.fixture: expected boolean, found {}", val_type(fx)),
            );
        }

        // 1. pin: FoundationPin (7 fields)
        let pin_table = match t.get("pin") {
            None => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!("{at}: missing required field `pin`"),
                );
                None
            }
            Some(Value::Table(pin)) => {
                check_foundation_pin(pin, &format!("{at}.pin"), rel, out);
                Some(pin)
            }
            Some(other) => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!("{at}.pin: expected table, found {}", val_type(other)),
                );
                None
            }
        };

        // 2. closure: ContentHash
        if let Some(closure) = req_non_empty_str(t, "closure", &at, RULE_ADMISSION_SCHEMA, rel, out)
            && !is_content_hash(closure)
        {
            push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!(
                    "{at}.closure: `{closure}` must be a valid content hash (`blake3:<64hex>` or `sha256:<64hex>`)"
                ),
            );
        }

        // 3. capability: String (Rust crate/module/function path)
        let capability = req_non_empty_str(t, "capability", &at, RULE_ADMISSION_SCHEMA, rel, out)
            .filter(|c| {
                if !is_rust_path(c) {
                    push_v(
                        out,
                        RULE_ADMISSION_SCHEMA,
                        rel,
                        format!("{at}.capability: `{c}` is not a valid capability path"),
                    );
                    false
                } else {
                    true
                }
            });

        // 4. problem_class: ProblemClassId(u16), registered in problem_classes.toml
        let resolved_class: Option<&ProblemClassRow> = match t.get("problem_class") {
            None => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!("{at}: missing required field `problem_class`"),
                );
                None
            }
            Some(Value::Integer(raw)) if *raw >= 1 && *raw <= i64::from(u16::MAX) => {
                let id = *raw as u16;
                match catalog.classes.get(&id) {
                    Some(row) => Some(row),
                    None => {
                        if !should_accept_unknown_class(&at, id) {
                            push_v(
                                out,
                                RULE_PROBLEM_CLASS,
                                rel,
                                format!(
                                    "{at}.problem_class: ProblemClassId({id}) is not registered in {PROBLEM_CLASSES_PATH}"
                                ),
                            );
                        }
                        None
                    }
                }
            }
            Some(Value::Integer(raw)) => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!(
                        "{at}.problem_class: {raw} is outside ProblemClassId(u16) range 1..=65535"
                    ),
                );
                None
            }
            Some(other) => {
                push_v(
                    out,
                    RULE_ADMISSION_SCHEMA,
                    rel,
                    format!(
                        "{at}.problem_class: expected integer, found {}",
                        val_type(other)
                    ),
                );
                None
            }
        };

        // 5. arithmetic: ArithmeticClass
        let arithmetic = req_non_empty_str(t, "arithmetic", &at, RULE_ADMISSION_SCHEMA, rel, out)
            .filter(|a| {
                if !ARITHMETIC_CLASSES.contains(a) {
                    push_v(
                        out,
                        RULE_ADMISSION_SCHEMA,
                        rel,
                        format!("{at}.arithmetic: `{a}` is not one of {ARITHMETIC_CLASSES:?}"),
                    );
                    false
                } else {
                    true
                }
            });

        // 6. determinism: DeterminismClassId(u8), §36.1 classes
        match t.get("determinism") {
            None => push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!("{at}: missing required field `determinism`"),
            ),
            Some(Value::Integer(raw)) if *raw >= 0 && *raw <= i64::from(u8::MAX) => {
                let id = *raw as u8;
                if !det_ids.contains(&id) {
                    push_v(
                        out,
                        RULE_ADMISSION_SCHEMA,
                        rel,
                        format!(
                            "{at}.determinism: DeterminismClassId({id}) is not a registered §36.1 class ({det_ids:?})"
                        ),
                    );
                }
            }
            Some(Value::Integer(raw)) => push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!("{at}.determinism: {raw} is outside §36.1 DeterminismClassId(u8) range"),
            ),
            Some(other) => push_v(
                out,
                RULE_ADMISSION_SCHEMA,
                rel,
                format!(
                    "{at}.determinism: expected integer, found {}",
                    val_type(other)
                ),
            ),
        }

        // 7. supported_size: String
        req_non_empty_str(t, "supported_size", &at, RULE_ADMISSION_SCHEMA, rel, out);

        // 8. fixtures: non-empty Vec<ContentHash>
        if let Some(fixtures) =
            req_string_array(t, "fixtures", 1, &at, RULE_ADMISSION_SCHEMA, rel, out)
        {
            for (idx, fx) in fixtures.iter().enumerate() {
                if !is_content_hash(fx) {
                    push_v(
                        out,
                        RULE_ADMISSION_SCHEMA,
                        rel,
                        format!(
                            "{at}.fixtures[{idx}]: `{fx}` must be a valid content hash (`blake3:<64hex>` or `sha256:<64hex>`)"
                        ),
                    );
                }
            }
        }

        // 9. limitations: Vec<String>
        req_string_array(t, "limitations", 0, &at, RULE_ADMISSION_SCHEMA, rel, out);

        // Capability-match checks (`registry/admission-capability`).
        if let Some(cap) = capability {
            if let Some(pin) = pin_table
                && let Some(pinned_pkg) = extract_pinned_package(pin)
            {
                let cap_crate = capability_crate(cap);
                let pin_crate = normalize_crate(&pinned_pkg);
                if cap_crate != pin_crate {
                    push_v(
                        out,
                        RULE_ADMISSION_CAPABILITY,
                        rel,
                        format!(
                            "{at}: capability `{cap}` belongs to crate `{cap_crate}`, which disagrees with pinned package `{pinned_pkg}` (`{pin_crate}`)"
                        ),
                    );
                }
            }

            if let Some(pc) = resolved_class {
                if !capability_matches_class(cap, &pc.implemented_by) {
                    push_v(
                        out,
                        RULE_ADMISSION_CAPABILITY,
                        rel,
                        format!(
                            "{at}: capability `{cap}` does not implement problem_class {} (`{}`; implemented_by = {:?})",
                            pc.id, pc.name, pc.implemented_by
                        ),
                    );
                }
                if let Some(arith) = arithmetic
                    && !pc.admissible_arithmetic.iter().any(|a| a == arith)
                {
                    push_v(
                        out,
                        RULE_ADMISSION_CAPABILITY,
                        rel,
                        format!(
                            "{at}: arithmetic `{arith}` is not admissible for problem_class {} (`{}`; admissible = {:?})",
                            pc.id, pc.name, pc.admissible_arithmetic
                        ),
                    );
                }
            }
        }
    }

    rows.len()
}

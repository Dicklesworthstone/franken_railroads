//! `cargo xtask check-contracts` (BD-0333.2; plan §0.7, §32.2, §35.2, §39.5
//! DR suite case 14, §39.10, GATE-HARN-5).
//!
//! Enforces three executable-contract invariants that have no home in
//! plan-text rules:
//!
//! 1. **Typed-equation unit lint (`contracts/equation-units`)**:
//!    reads `registries/equations.toml`, checks that each registered equation's
//!    Rust signature matches its declared `operand_units` and `result_unit`,
//!    compiles every registered equation against BD-0333.1's standalone
//!    `tools/plan-check/contracts` crate and the `frr-core` unit newtypes, and
//!    scans every equation body for comparisons or arithmetic between raw
//!    integers extracted from distinct unit newtypes (`.0`, `.value()`,
//!    `.get()`, `.minor()`, `as i128`, etc.), whitelisting conversions that go
//!    through a registered `ConversionLawId`.
//! 2. **State-machine witness-trace replay (`contracts/state-machine`)**:
//!    reads `registries/state_machines.toml`, validates the transition
//!    relation, replays every `allowed_trace` against both the reference table
//!    and the registered implementation entry point (must reach
//!    `expected_state`), and replays every `forbidden_trace` against both (must
//!    be refused at exact `refused_at_step`).
//! 3. **Independent-oracle check (`contracts/oracle-independence`)**:
//!    reads `registries/known_answers.toml`, checks every §39.10 capture
//!    record (oracle identity, version, platform, inputs/outputs digests,
//!    command, captured_by, date, licence, independence statement), rejects
//!    absent or production-path self-oracles, and resolves workspace/helper
//!    package closures through BD-0002's closure data (`xtask::deps`
//!    `BuildReceipt` compilation-unit graphs and `registries/topology.toml`)
//!    so an oracle sharing a production helper or leaking into a production
//!    closure fails.
//!
//! Intentionally defines no structs or enums named after BD-0333.1's
//! shared-vocabulary types so Rule 36's single-definition invariant stays
//! clean.
//!
//! Output: deterministic JSON report on stdout (and `--out`); exit 0 clean,
//! 2 usage, 3 violations, 5 I/O.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use serde::Deserialize;
use serde_json::{Value as Json, json};
use sha2::{Digest as Sha2Digest, Sha256};
use toml::Value;

use crate::deps::{self, BuildReceipt, PackageId};
use crate::ledger;
use crate::registry::admissions::is_content_hash;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const EQUATIONS_PATH: &str = "registries/equations.toml";
pub const STATE_MACHINES_PATH: &str = "registries/state_machines.toml";
pub const KNOWN_ANSWERS_PATH: &str = "registries/known_answers.toml";
pub const TOPOLOGY_PATH: &str = "registries/topology.toml";
pub const CONTRACTS_CRATE_LIB: &str = "tools/plan-check/contracts/src/lib.rs";

pub const RULE_EQUATION_UNITS: &str = "contracts/equation-units";
pub const RULE_STATE_MACHINE: &str = "contracts/state-machine";
pub const RULE_ORACLE_INDEPENDENCE: &str = "contracts/oracle-independence";

pub const RULES: [&str; 3] = [
    RULE_EQUATION_UNITS,
    RULE_STATE_MACHINE,
    RULE_ORACLE_INDEPENDENCE,
];

/// Built-in 3-state fixture implementation entry point for `SM-FIXTURE-THREE-STATE`.
pub const FIXTURE_THREE_STATE_IMPL: &str = "contracts::fixture_three_state_clean";

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);
static CONTRACTS_BUILD_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub id: String,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionFilter {
    All,
    Equations,
    StateMachines,
    KnownAnswers,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub only: SectionFilter,
    /// Optional directory containing BD-0002 `BuildReceipt` JSON files.
    pub receipts_dir: Option<PathBuf>,
    /// Scratch directory for rustc contract compilation (defaults to `<repo>/target/contracts-check`).
    pub scratch: Option<PathBuf>,
}

impl Options {
    pub fn for_repo(repo: impl Into<PathBuf>) -> Self {
        Self {
            repo: repo.into(),
            only: SectionFilter::All,
            receipts_dir: None,
            scratch: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub equations_checked: usize,
    pub state_machines_checked: usize,
    pub known_answers_checked: usize,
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
                    (*r).to_string(),
                    json!(self.violations.iter().filter(|v| v.rule == *r).count()),
                )
            })
            .collect();
        json!({
            "check": "check-contracts",
            "equations_checked": self.equations_checked,
            "state_machines_checked": self.state_machines_checked,
            "known_answers_checked": self.known_answers_checked,
            "rules": counts,
            "violations": self.violations.iter().map(|v| json!({
                "rule": v.rule,
                "path": v.path,
                "id": v.id,
                "detail": v.detail,
            })).collect::<Vec<_>>(),
            "exit": self.exit(),
        })
    }
}

/// Implementation step function for a registered state machine:
/// `(current_state, event) -> Result<next_state, refusal_reason>`.
pub type StateMachineStepFn = fn(&str, &str) -> Result<String, String>;

/// Default built-in state-machine implementations (currently the 3-state
/// fixture contract until WP-41 and WP-31 register production machines).
pub fn default_state_machine_impls() -> BTreeMap<String, StateMachineStepFn> {
    let mut map: BTreeMap<String, StateMachineStepFn> = BTreeMap::new();
    map.insert(
        FIXTURE_THREE_STATE_IMPL.to_string(),
        fixture_three_state_clean,
    );
    map
}

/// Clean reference implementation for `SM-FIXTURE-THREE-STATE`:
/// `Pending --prepare--> Committed --finalize--> Settled`; every other pair is refused.
pub fn fixture_three_state_clean(state: &str, event: &str) -> Result<String, String> {
    match (state, event) {
        ("Pending", "prepare") => Ok("Committed".to_string()),
        ("Committed", "finalize") => Ok("Settled".to_string()),
        _ => Err("TransitionForbidden".to_string()),
    }
}

fn push_v(
    out: &mut Vec<Violation>,
    rule: &'static str,
    path: &str,
    id: impl Into<String>,
    detail: impl Into<String>,
) {
    out.push(Violation {
        rule,
        path: path.to_string(),
        id: id.into(),
        detail: detail.into(),
    });
}

// ------------------------------------------------------------ 1. Equation lint

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct EquationsDoc {
    schema_version: i64,
    #[serde(default)]
    conversion_law: Vec<ConversionLawRow>,
    #[serde(default)]
    equation: Vec<EquationRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConversionLawRow {
    id: String,
    numeric_id: i64,
    #[serde(default)]
    name: String,
    from_unit: String,
    to_unit: String,
    #[serde(default)]
    exact_factor: String,
    #[serde(default)]
    owner_section: String,
    #[serde(default)]
    authority: String,
    #[serde(default)]
    note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct EquationRow {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    owner_section: String,
    operand_units: Vec<String>,
    result_unit: String,
    #[serde(default)]
    value_perimeter: String,
    #[serde(default)]
    domain_assumptions: Vec<String>,
    signature: String,
    body: String,
    #[serde(default)]
    implementation: String,
    #[serde(default)]
    conversion_laws: Vec<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    note: String,
}

/// Unit prelude compiled alongside `extern crate frr_plan_contracts;` so
/// registered equations compile against BD-0333.1's compiled shared-vocabulary
/// types (`Money`, `Currency`, `Rational`, `AmountResult`, `Tick`, `UtcMillis`,
/// `QuantityValue`) and `frr-core`'s dimensioned unit newtypes without cross-unit
/// `PartialEq`, `PartialOrd`, `Add`, or `Sub`.
const EQUATION_PRELUDE: &str = r#"#![forbid(unsafe_code)]
extern crate frr_plan_contracts;

pub use core::cmp::Ordering;
pub use core::marker::PhantomData;
pub use frr_plan_contracts::{
    AmountResult, Currency, Money, QuantityValue, Rational, Tick, UtcMillis,
};

pub trait MoneyExt {
    fn minor(self) -> i128;
}

impl MoneyExt for Money {
    fn minor(self) -> i128 {
        self.0
    }
}

pub fn money_cmp(lhs: Money, rhs: Money) -> Ordering {
    lhs.0.cmp(&rhs.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct CarHours(pub i128);

impl CarHours {
    pub const fn new(value: i128) -> Self {
        Self(value)
    }
    pub const fn value(self) -> i128 {
        self.0
    }
    pub const fn get(self) -> i128 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MoneyPer<U> {
    minor_per_unit: i128,
    _unit: PhantomData<U>,
}

impl<U> MoneyPer<U> {
    pub const fn new(minor_per_unit: i128) -> Self {
        Self {
            minor_per_unit,
            _unit: PhantomData,
        }
    }
    pub const fn value(self) -> i128 {
        self.minor_per_unit
    }
}

impl MoneyPer<CarHours> {
    pub fn checked_mul_car_hours(self, hours: CarHours) -> Option<Money> {
        self.minor_per_unit.checked_mul(hours.0).map(Money)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Kg(pub u64);
impl Kg {
    pub const fn get(self) -> u64 { self.0 }
    pub const fn value(self) -> u64 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Mm(pub u64);
impl Mm {
    pub const fn get(self) -> u64 { self.0 }
    pub const fn value(self) -> u64 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DurationMs(pub u64);
impl DurationMs {
    pub const fn get(self) -> u64 { self.0 }
    pub const fn value(self) -> u64 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct KgMm(pub i128);
impl KgMm {
    pub const fn get(self) -> i128 { self.0 }
    pub const fn value(self) -> i128 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct CarMm(pub i128);
impl CarMm {
    pub const fn get(self) -> i128 { self.0 }
    pub const fn value(self) -> i128 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConversionLawId(pub u32);

impl ConversionLawId {
    pub const fn from_registered(id: u32) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedUnit {
    Mph,
    Kmh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityFault {
    Overflow,
    ZeroDenominator,
    OutOfWireRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactSpeed {
    numerator: u32,
    denominator: u32,
    unit: SpeedUnit,
}

impl ExactSpeed {
    pub fn checked_cmp(self, other: Self) -> Result<Ordering, QuantityFault> {
        let (lf, rf): (u128, u128) = match (self.unit, other.unit) {
            (SpeedUnit::Mph, SpeedUnit::Kmh) => (25_146, 15_625),
            (SpeedUnit::Kmh, SpeedUnit::Mph) => (15_625, 25_146),
            _ => (1, 1),
        };
        let left = u128::from(self.numerator)
            .checked_mul(lf)
            .and_then(|n| n.checked_mul(u128::from(other.denominator)))
            .ok_or(QuantityFault::Overflow)?;
        let right = u128::from(other.numerator)
            .checked_mul(rf)
            .and_then(|n| n.checked_mul(u128::from(self.denominator)))
            .ok_or(QuantityFault::Overflow)?;
        Ok(left.cmp(&right))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mph(pub u64);
impl Mph {
    pub const fn value(self) -> u64 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Kmh(pub u64);
impl Kmh {
    pub const fn value(self) -> u64 { self.0 }
}
"#;

fn rustc_bin() -> std::ffi::OsString {
    std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into())
}

fn ensure_contracts_rlib(repo: &Path, scratch: &Path) -> Result<PathBuf, (u8, String)> {
    let _guard = CONTRACTS_BUILD_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let lib_rs = repo.join(CONTRACTS_CRATE_LIB);
    if !lib_rs.is_file() {
        return Err((
            EXIT_IO,
            format!("missing BD-0333.1 contracts crate at {}", lib_rs.display()),
        ));
    }
    fs::create_dir_all(scratch)
        .map_err(|e| (EXIT_IO, format!("create {}: {e}", scratch.display())))?;

    let mut hasher = Sha256::new();
    for rel in [
        "tools/plan-check/contracts/src/lib.rs",
        "tools/plan-check/contracts/src/generated.rs",
        "tools/plan-check/contracts/src/projections.rs",
    ] {
        let p = repo.join(rel);
        let bytes = fs::read(&p).map_err(|e| (EXIT_IO, format!("read {}: {e}", p.display())))?;
        hasher.update(rel.as_bytes());
        hasher.update(b"\0");
        hasher.update(&bytes);
    }
    let stamp = format!("{:x}", hasher.finalize());
    let rmeta = scratch.join(format!("libfrr_plan_contracts_{}.rmeta", &stamp[..16]));
    if rmeta.is_file() {
        return Ok(rmeta);
    }

    let seq = SCRATCH_SEQ.fetch_add(1, AtomicOrdering::Relaxed);
    let staged = scratch.join(format!(
        "libfrr_plan_contracts_{}_{}_{seq}.rmeta",
        &stamp[..16],
        std::process::id()
    ));
    let out = Command::new(rustc_bin())
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=frr_plan_contracts",
            "--emit=metadata",
            "-o",
        ])
        .arg(&staged)
        .arg(&lib_rs)
        .output()
        .map_err(|e| (EXIT_IO, format!("spawn rustc for contracts crate: {e}")))?;
    if !out.status.success() {
        return Err((
            EXIT_IO,
            format!(
                "failed to compile BD-0333.1 contracts crate:\n{}",
                String::from_utf8_lossy(&out.stderr)
            ),
        ));
    }
    let _ = fs::rename(&staged, &rmeta);
    Ok(if rmeta.is_file() { rmeta } else { staged })
}

/// Compile a Rust equation snippet against BD-0333.1's `frr-plan-contracts`
/// crate and the unit newtypes. Returns `Ok(())` when `rustc` accepts it or
/// `Err(stderr)` with compiler diagnostics when compilation fails.
pub fn compile_equation_snippet(repo: &Path, scratch: &Path, snippet: &str) -> Result<(), String> {
    let rlib = ensure_contracts_rlib(repo, scratch).map_err(|(_, e)| e)?;
    let seq = SCRATCH_SEQ.fetch_add(1, AtomicOrdering::Relaxed);
    let src_path = scratch.join(format!("eq_check_{}_{seq}.rs", std::process::id()));
    let meta_path = scratch.join(format!("eq_check_{}_{seq}.rmeta", std::process::id()));
    let source = format!("{EQUATION_PRELUDE}\n{snippet}\n");
    fs::write(&src_path, source).map_err(|e| format!("write {}: {e}", src_path.display()))?;
    let mut extern_arg = std::ffi::OsString::from("frr_plan_contracts=");
    extern_arg.push(rlib.as_os_str());
    let out = Command::new(rustc_bin())
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=frr_eq_check",
            "--emit=metadata",
        ])
        .arg("--extern")
        .arg(&extern_arg)
        .arg("-o")
        .arg(&meta_path)
        .arg(&src_path)
        .output()
        .map_err(|e| format!("spawn rustc: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn normalize_type(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

fn strip_wrapper_return(ret: &str) -> String {
    let norm = normalize_type(ret);
    if let Some(inner) = norm
        .strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return inner.to_string();
    }
    if let Some(inner) = norm
        .strip_prefix("Result<")
        .and_then(|s| s.strip_suffix('>'))
    {
        let mut depth = 0usize;
        for (idx, ch) in inner.char_indices() {
            match ch {
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => return inner[..idx].to_string(),
                _ => {}
            }
        }
    }
    norm
}

/// Parse `fn name(a: T1, b: T2) -> Ret` into `(params, return_type)`.
fn parse_signature(sig: &str) -> Result<(Vec<(String, String)>, String), String> {
    let open = sig
        .find('(')
        .ok_or_else(|| "signature missing `(`".to_string())?;
    let mut depth = 0usize;
    let mut close = None;
    for (idx, ch) in sig[open..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + idx);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close.ok_or_else(|| "signature missing closing `)`".to_string())?;
    let params_str = sig[open + 1..close].trim();
    let mut params = Vec::new();
    if !params_str.is_empty() {
        let mut start = 0usize;
        let mut angle = 0usize;
        let mut paren = 0usize;
        let mut parts = Vec::new();
        for (idx, ch) in params_str.char_indices() {
            match ch {
                '<' => angle += 1,
                '>' => angle = angle.saturating_sub(1),
                '(' => paren += 1,
                ')' => paren = paren.saturating_sub(1),
                ',' if angle == 0 && paren == 0 => {
                    parts.push(params_str[start..idx].trim());
                    start = idx + 1;
                }
                _ => {}
            }
        }
        let tail = params_str[start..].trim();
        if !tail.is_empty() {
            parts.push(tail);
        }
        for part in parts {
            let Some((lhs, rhs)) = part.split_once(':') else {
                return Err(format!("parameter `{part}` missing `: Type`"));
            };
            let name = lhs.trim().trim_start_matches("mut ").trim().to_string();
            let ty = normalize_type(rhs);
            if name.is_empty() || ty.is_empty() {
                return Err(format!("malformed parameter `{part}`"));
            }
            params.push((name, ty));
        }
    }
    let rest = sig[close + 1..].trim();
    let ret = match rest.strip_prefix("->") {
        Some(r) => normalize_type(r),
        None => "()".to_string(),
    };
    Ok((params, ret))
}

#[cfg(any(
    not(feature = "mut-contracts-skip-raw-int-scan"),
    not(feature = "mut-contracts-oracle-filename-only")
))]
fn skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    if i < bytes.len() && bytes[i] == b'b' {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'r' {
        return None;
    }
    i += 1;
    let mut hashes = 0usize;
    while i < bytes.len() && bytes[i] == b'#' {
        hashes += 1;
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'"' {
        return None;
    }
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut matched = 0usize;
            while matched < hashes
                && i + 1 + matched < bytes.len()
                && bytes[i + 1 + matched] == b'#'
            {
                matched += 1;
            }
            if matched == hashes {
                return Some(i + 1 + hashes);
            }
        }
        i += 1;
    }
    Some(bytes.len())
}

#[cfg(any(
    not(feature = "mut-contracts-skip-raw-int-scan"),
    not(feature = "mut-contracts-oracle-filename-only")
))]
fn skip_char_literal(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    if i < bytes.len() && bytes[i] == b'b' {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'\'' {
        return None;
    }
    // Single non-escape char: `'x'` (e.g. `'"'`), never a lifetime `'a` unless closed by `'`.
    if i + 2 < bytes.len()
        && bytes[i + 1] != b'\\'
        && bytes[i + 1] != b'\''
        && bytes[i + 2] == b'\''
    {
        return Some(i + 3);
    }
    // Escaped char: `'\''`, `'\"'`, `'\n'`, `'\x7f'`, `'\u{...}'`.
    if i + 2 < bytes.len() && bytes[i + 1] == b'\\' {
        let mut j = i + 3;
        while j < bytes.len() && j <= i + 12 {
            if bytes[j] == b'\'' {
                return Some(j + 1);
            }
            j += 1;
        }
    }
    None
}

#[cfg(not(feature = "mut-contracts-skip-raw-int-scan"))]
mod raw_scan {
    use super::*;

    fn is_primitive_or_scalar_type(ty: &str) -> bool {
        matches!(
            ty,
            "bool"
                | "Ordering"
                | "()"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "f32"
                | "f64"
                | "String"
                | "&str"
        )
    }

    fn is_dimensioned_unit_type(ty: &str) -> bool {
        let base = ty
            .trim_start_matches('&')
            .trim_start_matches("mut")
            .split('<')
            .next()
            .unwrap_or(ty);
        !is_primitive_or_scalar_type(base) && !base.is_empty()
    }

    fn is_raw_accessor(name: &str) -> bool {
        matches!(
            name,
            "value"
                | "get"
                | "minor"
                | "raw"
                | "numerator"
                | "denominator"
                | "as_i128"
                | "as_u128"
                | "as_i64"
                | "as_u64"
                | "into_inner"
        )
    }

    fn is_numeric_primitive(name: &str) -> bool {
        matches!(
            name,
            "i8" | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "f32"
                | "f64"
        )
    }

    fn is_raw_compare_or_arith_method(name: &str) -> bool {
        matches!(
            name,
            "cmp"
                | "partial_cmp"
                | "eq"
                | "ne"
                | "lt"
                | "le"
                | "gt"
                | "ge"
                | "checked_add"
                | "checked_sub"
                | "checked_mul"
                | "checked_div"
                | "saturating_add"
                | "saturating_sub"
                | "wrapping_add"
                | "wrapping_sub"
                | "min"
                | "max"
        )
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Tok {
        Ident(String),
        Int(String),
        Dot,
        Colon,
        ColonColon,
        Comma,
        Semi,
        Eq,
        Arrow,
        FatArrow,
        Op(String),
        LParen,
        RParen,
        LBrace,
        RBrace,
        LBracket,
        RBracket,
        Amp,
        Other,
    }

    fn tokenize_rust(src: &str) -> Vec<Tok> {
        let bytes = src.as_bytes();
        let mut out = Vec::new();
        let mut i = 0usize;
        while i < bytes.len() {
            let b = bytes[i];
            if b.is_ascii_whitespace() {
                i += 1;
                continue;
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                i += 2;
                let mut depth = 1usize;
                while i + 1 < bytes.len() && depth > 0 {
                    if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                        depth += 1;
                        i += 2;
                    } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            // Raw string literals: r"...", r#"..."#, br"...", br#"..."#
            if (b == b'r' || (b == b'b' && i + 1 < bytes.len() && bytes[i + 1] == b'r'))
                && let Some(end) = skip_raw_string(bytes, i)
            {
                i = end;
                out.push(Tok::Other);
                continue;
            }
            // Char / byte-char literals (e.g. '"', '\n', b'"'), distinct from lifetimes `'a`.
            if (b == b'\'' || (b == b'b' && i + 1 < bytes.len() && bytes[i + 1] == b'\''))
                && let Some(end) = skip_char_literal(bytes, i)
            {
                i = end;
                out.push(Tok::Other);
                continue;
            }
            if b == b'"' {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                out.push(Tok::Other);
                continue;
            }
            if b.is_ascii_alphabetic() || b == b'_' {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                out.push(Tok::Ident(src[start..i].to_string()));
                continue;
            }
            if b.is_ascii_digit() {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                out.push(Tok::Int(src[start..i].to_string()));
                continue;
            }
            let two = if i + 1 < bytes.len() {
                Some(&src[i..i + 2])
            } else {
                None
            };
            match two {
                Some("::") => {
                    out.push(Tok::ColonColon);
                    i += 2;
                    continue;
                }
                Some("->") => {
                    out.push(Tok::Arrow);
                    i += 2;
                    continue;
                }
                Some("=>") => {
                    out.push(Tok::FatArrow);
                    i += 2;
                    continue;
                }
                Some(op @ ("==" | "!=" | "<=" | ">=" | "&&" | "||")) => {
                    out.push(Tok::Op(op.to_string()));
                    i += 2;
                    continue;
                }
                _ => {}
            }
            match b {
                b'.' => out.push(Tok::Dot),
                b':' => out.push(Tok::Colon),
                b',' => out.push(Tok::Comma),
                b';' => out.push(Tok::Semi),
                b'=' => out.push(Tok::Eq),
                b'(' => out.push(Tok::LParen),
                b')' => out.push(Tok::RParen),
                b'{' => out.push(Tok::LBrace),
                b'}' => out.push(Tok::RBrace),
                b'[' => out.push(Tok::LBracket),
                b']' => out.push(Tok::RBracket),
                b'&' => out.push(Tok::Amp),
                b'<' | b'>' | b'+' | b'-' | b'*' | b'/' | b'%' => {
                    out.push(Tok::Op((b as char).to_string()));
                }
                _ => out.push(Tok::Other),
            }
            i += 1;
        }
        out
    }

    fn find_matching_close(
        toks: &[Tok],
        open_idx: usize,
        open: &Tok,
        close: &Tok,
    ) -> Option<usize> {
        let mut depth = 0usize;
        for (idx, tok) in toks.iter().enumerate().skip(open_idx) {
            if tok == open {
                depth += 1;
            } else if tok == close {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
        }
        None
    }

    fn find_receiver_start(toks: &[Tok], dot_idx: usize) -> usize {
        let mut depth = 0usize;
        let mut idx = dot_idx;
        while idx > 0 {
            idx -= 1;
            match &toks[idx] {
                Tok::RParen | Tok::RBrace | Tok::RBracket => depth += 1,
                Tok::LParen | Tok::LBrace | Tok::LBracket => {
                    if depth == 0 {
                        return idx + 1;
                    }
                    depth -= 1;
                }
                Tok::Op(_) | Tok::Comma | Tok::Semi | Tok::Eq | Tok::Arrow | Tok::FatArrow
                    if depth == 0 =>
                {
                    return idx + 1;
                }
                _ => {}
            }
        }
        0
    }

    fn raw_units_in_expr(
        toks: &[Tok],
        typed_vars: &BTreeMap<String, String>,
        raw_vars: &BTreeMap<String, BTreeSet<String>>,
    ) -> BTreeSet<String> {
        let mut units = BTreeSet::new();
        let mut i = 0usize;
        while i < toks.len() {
            if let Tok::Ident(name) = &toks[i] {
                if let Some(u_set) = raw_vars.get(name) {
                    units.extend(u_set.iter().cloned());
                    i += 1;
                    continue;
                }
                if let Some(unit_ty) = typed_vars.get(name) {
                    if i + 2 < toks.len()
                        && toks[i + 1] == Tok::Dot
                        && matches!(toks[i + 2], Tok::Int(_))
                    {
                        units.insert(unit_ty.clone());
                        i += 3;
                        continue;
                    }
                    if i + 4 < toks.len()
                        && toks[i + 1] == Tok::Dot
                        && matches!(&toks[i + 2], Tok::Ident(m) if is_raw_accessor(m))
                        && toks[i + 3] == Tok::LParen
                        && toks[i + 4] == Tok::RParen
                    {
                        units.insert(unit_ty.clone());
                        i += 5;
                        continue;
                    }
                    if i + 2 < toks.len()
                        && matches!(&toks[i + 1], Tok::Ident(kw) if kw == "as")
                        && matches!(&toks[i + 2], Tok::Ident(prim) if is_numeric_primitive(prim))
                    {
                        units.insert(unit_ty.clone());
                        i += 3;
                        continue;
                    }
                }
            }
            i += 1;
        }
        units
    }

    /// True only when the tokenized (comment- and string-stripped) equation body
    /// invokes `ConversionLawId::from_registered(<numeric_id>)` for a registered
    /// law declared in `eq.conversion_laws` that bridges `(u1, u2)`.
    fn is_whitelisted_conversion(
        u1: &str,
        u2: &str,
        eq: &EquationRow,
        body_toks: &[Tok],
        laws: &BTreeMap<String, ConversionLawRow>,
    ) -> bool {
        for law_id in &eq.conversion_laws {
            let Some(law) = laws.get(law_id) else {
                continue;
            };
            let pair_matches = (law.from_unit == u1 && law.to_unit == u2)
                || (law.from_unit == u2 && law.to_unit == u1);
            if !pair_matches {
                continue;
            }
            let expected_num = law.numeric_id.to_string();
            for w in body_toks.windows(6) {
                if matches!(
                    w,
                    [
                        Tok::Ident(ty),
                        Tok::ColonColon,
                        Tok::Ident(fn_name),
                        Tok::LParen,
                        Tok::Int(num),
                        Tok::RParen,
                    ] if ty == "ConversionLawId"
                        && fn_name == "from_registered"
                        && num.replace('_', "") == expected_num
                ) {
                    return true;
                }
            }
        }
        false
    }

    fn split_top_level_commas(toks: &[Tok]) -> Vec<&[Tok]> {
        let mut args = Vec::new();
        let mut start = 0usize;
        let mut depth = 0usize;
        for (idx, tok) in toks.iter().enumerate() {
            match tok {
                Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBrace | Tok::RBracket => depth = depth.saturating_sub(1),
                Tok::Comma if depth == 0 => {
                    args.push(&toks[start..idx]);
                    start = idx + 1;
                }
                _ => {}
            }
        }
        if start < toks.len() {
            args.push(&toks[start..]);
        }
        args
    }

    fn is_mixing_binary_op(op: &str) -> bool {
        matches!(
            op,
            "==" | "!=" | "<" | "<=" | ">" | ">=" | "+" | "-" | "*" | "/" | "%"
        )
    }

    fn check_clause_for_raw_mixing(
        toks: &[Tok],
        typed_vars: &BTreeMap<String, String>,
        raw_vars: &BTreeMap<String, BTreeSet<String>>,
        eq: &EquationRow,
        body_toks: &[Tok],
        laws: &BTreeMap<String, ConversionLawRow>,
        out: &mut Vec<Violation>,
    ) {
        if toks.is_empty() {
            return;
        }
        let mut depth = 0usize;
        let mut split_positions: Vec<(usize, &str)> = Vec::new();
        for (idx, tok) in toks.iter().enumerate() {
            match tok {
                Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBrace | Tok::RBracket => depth = depth.saturating_sub(1),
                Tok::Op(op) if depth == 0 && is_mixing_binary_op(op) => {
                    split_positions.push((idx, op.as_str()));
                }
                _ => {}
            }
        }
        for &(pos, op) in &split_positions {
            let lhs = &toks[..pos];
            let rhs = &toks[pos + 1..];
            let left_units = raw_units_in_expr(lhs, typed_vars, raw_vars);
            let right_units = raw_units_in_expr(rhs, typed_vars, raw_vars);
            for u1 in &left_units {
                for u2 in &right_units {
                    if u1 != u2 && !is_whitelisted_conversion(u1, u2, eq, body_toks, laws) {
                        push_v(
                            out,
                            RULE_EQUATION_UNITS,
                            EQUATIONS_PATH,
                            &eq.id,
                            format!(
                                "raw integer extracted from `{u1}` mixed with `{u2}` via `{op}` without a registered ConversionLawId"
                            ),
                        );
                    }
                }
            }
        }

        // Dot-method calls: `a.0.cmp(&b.0)`, `a.minor().checked_add(b.value())`, etc.
        let mut i = 0usize;
        while i + 3 < toks.len() {
            if toks[i] == Tok::Dot
                && let Tok::Ident(method) = &toks[i + 1]
                && is_raw_compare_or_arith_method(method)
                && toks[i + 2] == Tok::LParen
                && let Some(close) = find_matching_close(toks, i + 2, &Tok::LParen, &Tok::RParen)
            {
                let recv_start = find_receiver_start(toks, i);
                let recv_units = raw_units_in_expr(&toks[recv_start..i], typed_vars, raw_vars);
                let arg_units = raw_units_in_expr(&toks[i + 3..close], typed_vars, raw_vars);
                for u1 in &recv_units {
                    for u2 in &arg_units {
                        if u1 != u2 && !is_whitelisted_conversion(u1, u2, eq, body_toks, laws) {
                            push_v(
                                out,
                                RULE_EQUATION_UNITS,
                                EQUATIONS_PATH,
                                &eq.id,
                                format!(
                                    "raw integer extracted from `{u1}` mixed with `{u2}` via `.{method}(...)` without a registered ConversionLawId"
                                ),
                            );
                        }
                    }
                }
            }
            i += 1;
        }

        // UFCS and free-function calls: `Ord::cmp(&a.0, &b.0)`, `i128::cmp(...)`,
        // `core::cmp::min(a.0, b.0)`, `min(a.0, b.0)`, etc.
        let mut k = 0usize;
        while k + 2 < toks.len() {
            if let Tok::Ident(func) = &toks[k]
                && is_raw_compare_or_arith_method(func)
                && (k == 0 || toks[k - 1] != Tok::Dot)
                && toks[k + 1] == Tok::LParen
                && let Some(close) = find_matching_close(toks, k + 1, &Tok::LParen, &Tok::RParen)
            {
                let arg_slices = split_top_level_commas(&toks[k + 2..close]);
                let arg_unit_sets: Vec<BTreeSet<String>> = arg_slices
                    .iter()
                    .map(|arg| raw_units_in_expr(arg, typed_vars, raw_vars))
                    .collect();
                for a in 0..arg_unit_sets.len() {
                    for b in (a + 1)..arg_unit_sets.len() {
                        for u1 in &arg_unit_sets[a] {
                            for u2 in &arg_unit_sets[b] {
                                if u1 != u2
                                    && !is_whitelisted_conversion(u1, u2, eq, body_toks, laws)
                                {
                                    push_v(
                                        out,
                                        RULE_EQUATION_UNITS,
                                        EQUATIONS_PATH,
                                        &eq.id,
                                        format!(
                                            "raw integer extracted from `{u1}` mixed with `{u2}` via `{func}(...)` without a registered ConversionLawId"
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            k += 1;
        }

        let mut j = 0usize;
        while j < toks.len() {
            if toks[j] == Tok::LParen
                && let Some(close) = find_matching_close(toks, j, &Tok::LParen, &Tok::RParen)
            {
                check_expr_for_raw_mixing(
                    &toks[j + 1..close],
                    typed_vars,
                    raw_vars,
                    eq,
                    body_toks,
                    laws,
                    out,
                );
                j = close + 1;
                continue;
            }
            if toks[j] == Tok::LBrace
                && let Some(close) = find_matching_close(toks, j, &Tok::LBrace, &Tok::RBrace)
            {
                scan_block_tokens(
                    &toks[j + 1..close],
                    typed_vars,
                    raw_vars,
                    eq,
                    body_toks,
                    laws,
                    out,
                );
                j = close + 1;
                continue;
            }
            j += 1;
        }
    }

    fn check_expr_for_raw_mixing(
        toks: &[Tok],
        typed_vars: &BTreeMap<String, String>,
        raw_vars: &BTreeMap<String, BTreeSet<String>>,
        eq: &EquationRow,
        body_toks: &[Tok],
        laws: &BTreeMap<String, ConversionLawRow>,
        out: &mut Vec<Violation>,
    ) {
        // Split top-level boolean clauses (`&&`, `||`) so independent
        // same-unit comparisons in one boolean expression never cross-talk.
        let mut depth = 0usize;
        let mut start = 0usize;
        for (idx, tok) in toks.iter().enumerate() {
            match tok {
                Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBrace | Tok::RBracket => depth = depth.saturating_sub(1),
                Tok::Op(op) if depth == 0 && matches!(op.as_str(), "&&" | "||") => {
                    check_clause_for_raw_mixing(
                        &toks[start..idx],
                        typed_vars,
                        raw_vars,
                        eq,
                        body_toks,
                        laws,
                        out,
                    );
                    start = idx + 1;
                }
                _ => {}
            }
        }
        check_clause_for_raw_mixing(
            &toks[start..],
            typed_vars,
            raw_vars,
            eq,
            body_toks,
            laws,
            out,
        );
    }

    fn scan_block_tokens(
        toks: &[Tok],
        parent_typed: &BTreeMap<String, String>,
        parent_raw: &BTreeMap<String, BTreeSet<String>>,
        eq: &EquationRow,
        body_toks: &[Tok],
        laws: &BTreeMap<String, ConversionLawRow>,
        out: &mut Vec<Violation>,
    ) {
        let mut typed_vars = parent_typed.clone();
        let mut raw_vars = parent_raw.clone();

        let mut stmts: Vec<&[Tok]> = Vec::new();
        let mut start = 0usize;
        let mut depth = 0usize;
        for (idx, tok) in toks.iter().enumerate() {
            match tok {
                Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBrace | Tok::RBracket => depth = depth.saturating_sub(1),
                Tok::Semi if depth == 0 => {
                    if idx > start {
                        stmts.push(&toks[start..idx]);
                    }
                    start = idx + 1;
                }
                _ => {}
            }
        }
        if start < toks.len() {
            stmts.push(&toks[start..]);
        }

        for stmt in stmts {
            if matches!(stmt.first(), Some(Tok::Ident(kw)) if kw == "let") {
                let mut eq_pos = None;
                let mut d = 0usize;
                for (k, t) in stmt.iter().enumerate().skip(1) {
                    match t {
                        Tok::LParen | Tok::LBrace | Tok::LBracket => d += 1,
                        Tok::RParen | Tok::RBrace | Tok::RBracket => d = d.saturating_sub(1),
                        Tok::Eq if d == 0 => {
                            eq_pos = Some(k);
                            break;
                        }
                        _ => {}
                    }
                }
                let Some(ep) = eq_pos else {
                    continue;
                };
                let pat = &stmt[1..ep];
                let rhs = &stmt[ep + 1..];
                check_expr_for_raw_mixing(rhs, &typed_vars, &raw_vars, eq, body_toks, laws, out);

                // Recognize tuple-struct newtype destructuring:
                // `let Money(p) = shadow_price;` or `let Money(mut p) = ...;`
                let mut pat_trim = pat;
                if let Some(colon_pos) = pat.iter().position(|t| *t == Tok::Colon) {
                    pat_trim = &pat[..colon_pos];
                }
                let destructured = match pat_trim {
                    [
                        Tok::Ident(ctor),
                        Tok::LParen,
                        Tok::Ident(binding),
                        Tok::RParen,
                    ] if is_dimensioned_unit_type(ctor) => Some((ctor.clone(), binding.clone())),
                    [
                        Tok::Ident(ctor),
                        Tok::LParen,
                        Tok::Ident(mut_kw),
                        Tok::Ident(binding),
                        Tok::RParen,
                    ] if mut_kw == "mut" && is_dimensioned_unit_type(ctor) => {
                        Some((ctor.clone(), binding.clone()))
                    }
                    _ => None,
                };
                if let Some((ctor_ty, binding)) = destructured {
                    typed_vars.remove(&binding);
                    let mut set = BTreeSet::new();
                    set.insert(ctor_ty);
                    raw_vars.insert(binding, set);
                    continue;
                }

                let mut idx = 1usize;
                if matches!(stmt.get(idx), Some(Tok::Ident(m)) if m == "mut") {
                    idx += 1;
                }
                let var_name = match stmt.get(idx) {
                    Some(Tok::Ident(n)) => {
                        idx += 1;
                        Some(n.clone())
                    }
                    _ => None,
                };
                let mut annotated_unit: Option<String> = None;
                if stmt.get(idx) == Some(&Tok::Colon) {
                    let mut ty_str = String::new();
                    for t in &stmt[idx + 1..ep] {
                        match t {
                            Tok::Ident(s) => ty_str.push_str(s),
                            Tok::Op(s) => ty_str.push_str(s),
                            Tok::ColonColon => ty_str.push_str("::"),
                            Tok::Comma => ty_str.push(','),
                            _ => {}
                        }
                    }
                    let norm = normalize_type(&ty_str);
                    if is_dimensioned_unit_type(&norm) {
                        annotated_unit = Some(norm);
                    }
                }
                let rhs_raw = raw_units_in_expr(rhs, &typed_vars, &raw_vars);
                if let Some(name) = var_name {
                    if !rhs_raw.is_empty() {
                        typed_vars.remove(&name);
                        raw_vars.insert(name, rhs_raw);
                    } else if let Some(u) = annotated_unit {
                        raw_vars.remove(&name);
                        typed_vars.insert(name, u);
                    } else if let [Tok::Ident(src)] = rhs
                        && let Some(u) = typed_vars.get(src).cloned()
                    {
                        raw_vars.remove(&name);
                        typed_vars.insert(name, u);
                    } else {
                        // Shadowing with an unrelated scalar clears any stale unit binding.
                        raw_vars.remove(&name);
                        typed_vars.remove(&name);
                    }
                }
            } else {
                check_expr_for_raw_mixing(stmt, &typed_vars, &raw_vars, eq, body_toks, laws, out);
            }
        }
    }

    pub(super) fn scan_raw_int_unit_mixing(
        eq: &EquationRow,
        params: &[(String, String)],
        laws: &BTreeMap<String, ConversionLawRow>,
        out: &mut Vec<Violation>,
    ) {
        let mut typed_vars = BTreeMap::new();
        for (name, ty) in params {
            if is_dimensioned_unit_type(ty) {
                typed_vars.insert(name.clone(), ty.clone());
            }
        }
        let toks = tokenize_rust(&eq.body);
        let empty_raw = BTreeMap::new();
        scan_block_tokens(&toks, &typed_vars, &empty_raw, eq, &toks, laws, out);
    }
}

/// Check every equation in `registries/equations.toml` against its declared
/// units, BD-0333.1's contracts crate, and the raw-integer unit-mixing lint.
pub fn check_equations(
    repo: &Path,
    scratch: &Path,
    out: &mut Vec<Violation>,
) -> Result<usize, (u8, String)> {
    let path = repo.join(EQUATIONS_PATH);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                "<file>",
                format!("cannot read {EQUATIONS_PATH}: {e}"),
            );
            return Ok(0);
        }
    };
    let doc: EquationsDoc = match toml::from_str(&text) {
        Ok(d) => d,
        Err(e) => {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                "<schema>",
                format!(
                    "malformed {EQUATIONS_PATH}: {}",
                    e.to_string().lines().next().unwrap_or("")
                ),
            );
            return Ok(0);
        }
    };
    if doc.schema_version != 1 {
        push_v(
            out,
            RULE_EQUATION_UNITS,
            EQUATIONS_PATH,
            "<schema>",
            format!("expected schema_version = 1, found {}", doc.schema_version),
        );
    }

    let mut laws = BTreeMap::new();
    let mut seen_num = BTreeSet::new();
    for law in doc.conversion_law {
        for (field, val) in [
            ("name", law.name.as_str()),
            ("from_unit", law.from_unit.as_str()),
            ("to_unit", law.to_unit.as_str()),
            ("exact_factor", law.exact_factor.as_str()),
            ("owner_section", law.owner_section.as_str()),
            ("authority", law.authority.as_str()),
        ] {
            if val.trim().is_empty() {
                push_v(
                    out,
                    RULE_EQUATION_UNITS,
                    EQUATIONS_PATH,
                    &law.id,
                    format!("conversion_law `{}` has empty `{field}`", law.id),
                );
            }
        }
        let _ = law.note.len();
        if !seen_num.insert(law.numeric_id) {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &law.id,
                format!("duplicate conversion_law numeric_id {}", law.numeric_id),
            );
        }
        if laws.insert(law.id.clone(), law.clone()).is_some() {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &law.id,
                format!("duplicate conversion_law id `{}`", law.id),
            );
        }
    }

    let count = doc.equation.len();
    let mut seen_eq_ids = BTreeSet::new();
    for eq in &doc.equation {
        if eq.id.trim().is_empty() {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                "<equation>",
                "equation has empty `id`",
            );
        } else if !seen_eq_ids.insert(eq.id.clone()) {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &eq.id,
                format!("duplicate equation id `{}`", eq.id),
            );
        }
        for (field, val) in [
            ("name", eq.name.as_str()),
            ("owner_section", eq.owner_section.as_str()),
            ("value_perimeter", eq.value_perimeter.as_str()),
            ("implementation", eq.implementation.as_str()),
        ] {
            if val.trim().is_empty() {
                push_v(
                    out,
                    RULE_EQUATION_UNITS,
                    EQUATIONS_PATH,
                    &eq.id,
                    format!("equation `{}` has empty `{field}`", eq.id),
                );
            }
        }
        if eq.domain_assumptions.is_empty() {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &eq.id,
                "equation must declare at least one domain assumption",
            );
        }
        if !eq.status.is_empty() && !matches!(eq.status.as_str(), "active" | "contract-only") {
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &eq.id,
                format!(
                    "equation status `{}` must be `active` or `contract-only`",
                    eq.status
                ),
            );
        }
        let _ = eq.note.len();
        for law_id in &eq.conversion_laws {
            if !laws.contains_key(law_id) {
                push_v(
                    out,
                    RULE_EQUATION_UNITS,
                    EQUATIONS_PATH,
                    &eq.id,
                    format!("references unregistered conversion_law `{law_id}`"),
                );
            }
        }
        let parsed = parse_signature(&eq.signature);
        let params = match parsed {
            Ok((params, ret_ty)) => {
                let declared_ops: Vec<String> =
                    eq.operand_units.iter().map(|u| normalize_type(u)).collect();
                let sig_ops: Vec<String> = params.iter().map(|(_, t)| t.clone()).collect();
                if sig_ops != declared_ops {
                    push_v(
                        out,
                        RULE_EQUATION_UNITS,
                        EQUATIONS_PATH,
                        &eq.id,
                        format!(
                            "signature operand types {sig_ops:?} disagree with declared operand_units {declared_ops:?}"
                        ),
                    );
                }
                let expected_ret = normalize_type(&eq.result_unit);
                let actual_ret = strip_wrapper_return(&ret_ty);
                if ret_ty != expected_ret && actual_ret != expected_ret {
                    push_v(
                        out,
                        RULE_EQUATION_UNITS,
                        EQUATIONS_PATH,
                        &eq.id,
                        format!(
                            "signature return type `{ret_ty}` (unwrapped `{actual_ret}`) disagrees with declared result_unit `{expected_ret}`"
                        ),
                    );
                }
                params
            }
            Err(e) => {
                push_v(
                    out,
                    RULE_EQUATION_UNITS,
                    EQUATIONS_PATH,
                    &eq.id,
                    format!("invalid Rust signature: {e}"),
                );
                Vec::new()
            }
        };

        // Compile the equation against BD-0333.1's contracts crate + unit newtypes.
        let snippet = format!("{} {{\n{}\n}}", eq.signature, eq.body);
        if let Err(diag) = compile_equation_snippet(repo, scratch, &snippet) {
            let headline = diag
                .lines()
                .find(|l| l.starts_with("error"))
                .unwrap_or(diag.lines().next().unwrap_or("compilation failed"));
            push_v(
                out,
                RULE_EQUATION_UNITS,
                EQUATIONS_PATH,
                &eq.id,
                format!("equation failed to compile against unit newtypes: {headline}"),
            );
        }

        // Scan body for raw-integer extractions mixed across distinct unit newtypes.
        #[cfg(feature = "mut-contracts-skip-raw-int-scan")]
        {
            let _ = &params;
            eprintln!(
                "MUTANT_ACTIVATED: mut-contracts-skip-raw-int-scan (skipping raw-integer unit scan for equation {})",
                eq.id
            );
        }
        #[cfg(not(feature = "mut-contracts-skip-raw-int-scan"))]
        {
            raw_scan::scan_raw_int_unit_mixing(eq, &params, &laws, out);
        }
    }

    Ok(count)
}

// ------------------------------------------------------------ 2. State machines

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateMachinesDoc {
    schema_version: i64,
    #[serde(default)]
    machine: Vec<StateMachineRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateMachineRow {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    owner_section: String,
    #[serde(default)]
    fixture: bool,
    initial_state: String,
    states: Vec<String>,
    transitions: Vec<TransitionRow>,
    allowed_traces: Vec<AllowedTraceRow>,
    forbidden_traces: Vec<ForbiddenTraceRow>,
    implementation: String,
    #[serde(default)]
    note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitionRow {
    from: String,
    event: String,
    to: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowedTraceRow {
    name: String,
    events: Vec<String>,
    expected_state: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForbiddenTraceRow {
    name: String,
    events: Vec<String>,
    refused_at_step: usize,
    #[serde(default)]
    expected_refusal: String,
}

/// Replay all allowed and forbidden witness traces in `registries/state_machines.toml`
/// against both the reference transition table and each machine's registered
/// implementation entry point.
pub fn check_state_machines(
    repo: &Path,
    sm_impls: &BTreeMap<String, StateMachineStepFn>,
    out: &mut Vec<Violation>,
) -> Result<usize, (u8, String)> {
    let path = repo.join(STATE_MACHINES_PATH);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                "<file>",
                format!("cannot read {STATE_MACHINES_PATH}: {e}"),
            );
            return Ok(0);
        }
    };
    let doc: StateMachinesDoc = match toml::from_str(&text) {
        Ok(d) => d,
        Err(e) => {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                "<schema>",
                format!(
                    "malformed {STATE_MACHINES_PATH}: {}",
                    e.to_string().lines().next().unwrap_or("")
                ),
            );
            return Ok(0);
        }
    };
    if doc.schema_version != 1 {
        push_v(
            out,
            RULE_STATE_MACHINE,
            STATE_MACHINES_PATH,
            "<schema>",
            format!("expected schema_version = 1, found {}", doc.schema_version),
        );
    }

    let count = doc.machine.len();
    let mut seen_machine_ids = BTreeSet::new();
    for m in &doc.machine {
        if m.id.trim().is_empty() {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                "<machine>",
                "state machine has empty `id`",
            );
        } else if !seen_machine_ids.insert(m.id.clone()) {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                &m.id,
                format!("duplicate state machine id `{}`", m.id),
            );
        }
        for (field, val) in [
            ("name", m.name.as_str()),
            ("owner_section", m.owner_section.as_str()),
        ] {
            if val.trim().is_empty() {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!("state machine `{}` has empty `{field}`", m.id),
                );
            }
        }
        let _ = (m.fixture, m.note.len());
        let mut state_set: BTreeSet<&str> = BTreeSet::new();
        for st in &m.states {
            if st.trim().is_empty() {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    "state machine declares an empty state name",
                );
            } else if !state_set.insert(st.as_str()) {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!("duplicate state `{st}` in states list"),
                );
            }
        }
        if state_set.is_empty() {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                &m.id,
                "state machine declares no states",
            );
        }
        if m.allowed_traces.is_empty() {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                &m.id,
                "state machine must declare at least one allowed trace",
            );
        }
        if !state_set.contains(m.initial_state.as_str()) {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                &m.id,
                format!("initial_state `{}` is not in states", m.initial_state),
            );
        }
        let mut ref_table: BTreeMap<(&str, &str), &str> = BTreeMap::new();
        for tr in &m.transitions {
            if !state_set.contains(tr.from.as_str()) {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!("transition `from` state `{}` is not in states", tr.from),
                );
            }
            if !state_set.contains(tr.to.as_str()) {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!("transition `to` state `{}` is not in states", tr.to),
                );
            }
            if let Some(prev) =
                ref_table.insert((tr.from.as_str(), tr.event.as_str()), tr.to.as_str())
                && prev != tr.to.as_str()
            {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!(
                        "nondeterministic transition ({}, {}) -> `{prev}` vs `{}`",
                        tr.from, tr.event, tr.to
                    ),
                );
            }
        }

        let impl_fn = sm_impls.get(&m.implementation).copied();
        if impl_fn.is_none() {
            push_v(
                out,
                RULE_STATE_MACHINE,
                STATE_MACHINES_PATH,
                &m.id,
                format!(
                    "unknown state-machine implementation entry point `{}`",
                    m.implementation
                ),
            );
        }

        // Replay allowed traces against reference table and implementation.
        for trace in &m.allowed_traces {
            if !state_set.contains(trace.expected_state.as_str()) {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!(
                        "allowed trace `{}` expected_state `{}` is not in states",
                        trace.name, trace.expected_state
                    ),
                );
                continue;
            }
            let mut ref_state = m.initial_state.as_str();
            let mut ref_ok = true;
            for (step, ev) in trace.events.iter().enumerate() {
                match ref_table.get(&(ref_state, ev.as_str())) {
                    Some(&next) => ref_state = next,
                    None => {
                        push_v(
                            out,
                            RULE_STATE_MACHINE,
                            STATE_MACHINES_PATH,
                            &m.id,
                            format!(
                                "reference table refused allowed trace `{}` at step {step} (state `{ref_state}`, event `{ev}`)",
                                trace.name
                            ),
                        );
                        ref_ok = false;
                        break;
                    }
                }
            }
            if ref_ok && ref_state != trace.expected_state {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    format!(
                        "reference table ended allowed trace `{}` in `{ref_state}`, expected `{}`",
                        trace.name, trace.expected_state
                    ),
                );
            }

            if let Some(step_fn) = impl_fn {
                let mut cur = m.initial_state.clone();
                let mut impl_ok = true;
                for (step, ev) in trace.events.iter().enumerate() {
                    match step_fn(&cur, ev) {
                        Ok(next) => cur = next,
                        Err(reason) => {
                            push_v(
                                out,
                                RULE_STATE_MACHINE,
                                STATE_MACHINES_PATH,
                                &m.id,
                                format!(
                                    "implementation `{}` refused allowed trace `{}` at step {step} (state `{cur}`, event `{ev}`): {reason}",
                                    m.implementation, trace.name
                                ),
                            );
                            impl_ok = false;
                            break;
                        }
                    }
                }
                if impl_ok && cur != trace.expected_state {
                    push_v(
                        out,
                        RULE_STATE_MACHINE,
                        STATE_MACHINES_PATH,
                        &m.id,
                        format!(
                            "implementation `{}` ended allowed trace `{}` in `{cur}`, expected `{}`",
                            m.implementation, trace.name, trace.expected_state
                        ),
                    );
                }
            }
        }

        // Replay forbidden traces against reference table and implementation.
        #[cfg(feature = "mut-contracts-allowed-traces-only")]
        {
            for trace in &m.forbidden_traces {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-contracts-allowed-traces-only (skipping forbidden trace `{}` [{} event(s), expected refusal `{}` at step {}] for machine {})",
                    trace.name,
                    trace.events.len(),
                    trace.expected_refusal,
                    trace.refused_at_step,
                    m.id
                );
            }
        }
        #[cfg(not(feature = "mut-contracts-allowed-traces-only"))]
        {
            if m.forbidden_traces.is_empty() {
                push_v(
                    out,
                    RULE_STATE_MACHINE,
                    STATE_MACHINES_PATH,
                    &m.id,
                    "state machine must declare at least one forbidden trace",
                );
            }
            for trace in &m.forbidden_traces {
                if trace.refused_at_step >= trace.events.len() {
                    push_v(
                        out,
                        RULE_STATE_MACHINE,
                        STATE_MACHINES_PATH,
                        &m.id,
                        format!(
                            "forbidden trace `{}` refused_at_step {} exceeds trace length {}",
                            trace.name,
                            trace.refused_at_step,
                            trace.events.len()
                        ),
                    );
                    continue;
                }
                // Reference transition table replay.
                let mut ref_state = m.initial_state.as_str();
                let mut ref_refused_at = None;
                for (step, ev) in trace.events.iter().enumerate() {
                    match ref_table.get(&(ref_state, ev.as_str())) {
                        Some(&next) => ref_state = next,
                        None => {
                            ref_refused_at = Some(step);
                            break;
                        }
                    }
                }
                if ref_refused_at != Some(trace.refused_at_step) {
                    push_v(
                        out,
                        RULE_STATE_MACHINE,
                        STATE_MACHINES_PATH,
                        &m.id,
                        format!(
                            "reference table did not refuse forbidden trace `{}` at step {} (got {:?})",
                            trace.name, trace.refused_at_step, ref_refused_at
                        ),
                    );
                }

                // Implementation entry point replay.
                if let Some(step_fn) = impl_fn {
                    let mut cur = m.initial_state.clone();
                    let mut impl_refused: Option<(usize, String)> = None;
                    for (step, ev) in trace.events.iter().enumerate() {
                        match step_fn(&cur, ev) {
                            Ok(next) => cur = next,
                            Err(reason) => {
                                impl_refused = Some((step, reason));
                                break;
                            }
                        }
                    }
                    match impl_refused {
                        None => push_v(
                            out,
                            RULE_STATE_MACHINE,
                            STATE_MACHINES_PATH,
                            &m.id,
                            format!(
                                "implementation `{}` accepted forbidden trace `{}` (ended in `{cur}`; expected refusal at step {})",
                                m.implementation, trace.name, trace.refused_at_step
                            ),
                        ),
                        Some((step, _)) if step != trace.refused_at_step => push_v(
                            out,
                            RULE_STATE_MACHINE,
                            STATE_MACHINES_PATH,
                            &m.id,
                            format!(
                                "implementation `{}` refused forbidden trace `{}` at step {step}, expected step {}",
                                m.implementation, trace.name, trace.refused_at_step
                            ),
                        ),
                        Some((_, reason))
                            if !trace.expected_refusal.is_empty()
                                && reason != trace.expected_refusal =>
                        {
                            push_v(
                                out,
                                RULE_STATE_MACHINE,
                                STATE_MACHINES_PATH,
                                &m.id,
                                format!(
                                    "implementation `{}` refused forbidden trace `{}` with `{reason}`, expected `{}`",
                                    m.implementation, trace.name, trace.expected_refusal
                                ),
                            );
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }

    Ok(count)
}

// ------------------------------------------------------------ 3. Oracle independence

const CAPTURE_REQUIRED_FIELDS: [&str; 11] = [
    "name",
    "kind",
    "version",
    "platform",
    "inputs_digest",
    "outputs_digest",
    "command",
    "captured_by",
    "date",
    "licence",
    "independence",
];

const ORACLE_KINDS: [&str; 4] = [
    "published_source",
    "external_tool",
    "independent_crate",
    "independent_lab_runner",
];

/// Package-level dependency closure graph assembled from BD-0002's closure data:
/// observed `BuildReceipt` compilation-unit `--extern` edges and
/// `registries/topology.toml` workspace edges.
#[derive(Debug, Clone, Default)]
struct ClosureGraph {
    edges: BTreeMap<String, BTreeSet<String>>,
    /// Workspace, path-sourced, or non-registry packages that represent local
    /// or sibling helpers (so sharing one between oracle and production is a
    /// shared-helper violation).
    local_packages: BTreeSet<String>,
}

fn normalize_pkg_name(pkg: &PackageId, crate_name: Option<&str>) -> String {
    let raw = pkg.0.trim();
    if let Some((before_hash, after_hash)) = raw.split_once('#') {
        if let Some((name, _ver)) = after_hash.split_once('@')
            && !name.is_empty()
        {
            return name.to_string();
        }
        if let Some(seg) = before_hash.rsplit('/').next()
            && !seg.is_empty()
        {
            return seg.to_string();
        }
    }
    if let Some(first) = raw.split_whitespace().next()
        && !first.is_empty()
    {
        return first.to_string();
    }
    crate_name
        .map(|c| c.replace('_', "-"))
        .unwrap_or_else(|| raw.to_string())
}

fn is_local_or_sibling_package_id(pkg: &PackageId) -> bool {
    let raw = pkg.0.trim();
    !(raw.starts_with("registry+") || raw.contains("(registry+"))
}

impl ClosureGraph {
    fn add_edge(&mut self, from: impl Into<String>, to: impl Into<String>) {
        let f = from.into();
        let t = to.into();
        if !f.is_empty() && !t.is_empty() && f != t {
            self.edges.entry(f).or_default().insert(t);
        }
    }

    fn ingest_topology(&mut self, repo: &Path) {
        let topo_path = repo.join(TOPOLOGY_PATH);
        if !topo_path.is_file() {
            return;
        }
        if let Ok(topo) = deps::load_topology(&topo_path) {
            for e in topo.edge {
                self.local_packages.insert(e.from.clone());
                self.local_packages.insert(e.to.clone());
                self.add_edge(e.from, e.to);
            }
            for r in topo.root {
                self.local_packages.insert(r.package);
            }
        }
    }

    fn ingest_receipt(&mut self, receipt: &BuildReceipt, path: &Path) -> Result<(), String> {
        let by_id: BTreeMap<&str, &deps::Unit> =
            receipt.units.iter().map(|u| (u.id.as_str(), u)).collect();
        if !by_id.contains_key(receipt.root_unit.as_str()) {
            return Err(format!(
                "incomplete BD-0002 build receipt {}: root_unit `{}` not present in units",
                path.display(),
                receipt.root_unit
            ));
        }
        let mut pkg_of_unit: BTreeMap<&str, String> = BTreeMap::new();
        for u in &receipt.units {
            let name = normalize_pkg_name(&u.package, Some(&u.crate_name));
            if is_local_or_sibling_package_id(&u.package) {
                self.local_packages.insert(name.clone());
            }
            pkg_of_unit.insert(u.id.as_str(), name);
        }
        self.local_packages.insert(receipt.root.package.clone());

        // Follow BD-0002 target compilation-unit `--extern` edges via BFS from
        // `receipt.root_unit` (skipping host-only proc-macro / custom-build
        // units, matching `xtask::deps::closure`).
        let mut visited: BTreeSet<&str> = BTreeSet::new();
        let mut queue: VecDeque<&str> = VecDeque::new();
        visited.insert(receipt.root_unit.as_str());
        queue.push_back(receipt.root_unit.as_str());
        while let Some(uid) = queue.pop_front() {
            let Some(u) = by_id.get(uid) else {
                continue;
            };
            if u.kind == "proc-macro" || u.kind == "custom-build" {
                continue;
            }
            let Some(from_pkg) = pkg_of_unit.get(uid) else {
                continue;
            };
            for (ext, dep_id) in &u.deps {
                let Some(dep_u) = by_id.get(dep_id.as_str()) else {
                    return Err(format!(
                        "incomplete BD-0002 build receipt {}: unit `{uid}` references unknown dep `{ext}` -> `{dep_id}`",
                        path.display()
                    ));
                };
                if dep_u.kind == "proc-macro" || dep_u.kind == "custom-build" {
                    continue;
                }
                if let Some(to_pkg) = pkg_of_unit.get(dep_id.as_str()) {
                    self.add_edge(from_pkg.clone(), to_pkg.clone());
                }
                if visited.insert(dep_id.as_str()) {
                    queue.push_back(dep_id.as_str());
                }
            }
        }
        Ok(())
    }

    fn ingest_receipt_file(&mut self, path: &Path, reject_test_root: bool) -> Result<(), String> {
        let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let receipt: BuildReceipt =
            serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
        if receipt.units.is_empty() {
            return Err(format!(
                "incomplete BD-0002 build receipt {}: no units",
                path.display()
            ));
        }
        if receipt.binary_sha256.trim().is_empty() {
            return Err(format!(
                "incomplete BD-0002 build receipt {}: empty binary_sha256",
                path.display()
            ));
        }
        if reject_test_root && receipt.root.test {
            return Err(format!(
                "production closure receipt {} has root.test = true (test harness cannot qualify production closure)",
                path.display()
            ));
        }
        if !receipt.unresolved_externs.is_empty() {
            return Err(format!(
                "incomplete BD-0002 build receipt {}: unresolved externs {:?}",
                path.display(),
                receipt.unresolved_externs
            ));
        }
        if let Some(u) = receipt.units.iter().find(|u| !u.invoked) {
            return Err(format!(
                "incomplete BD-0002 build receipt {}: unit `{}` was not invoked",
                path.display(),
                u.id
            ));
        }
        self.ingest_receipt(&receipt, path)
    }

    fn ingest_receipts_dir(&mut self, dir: &Path) -> Result<Vec<(String, String)>, String> {
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut entries: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|e| format!("read {}: {e}", dir.display()))?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        entries.sort();
        let mut bad = Vec::new();
        for p in entries {
            // Skip index files like `receipts.json` that are not single BuildReceipts.
            if p.file_name().is_some_and(|n| n == "receipts.json") {
                continue;
            }
            if let Err(e) = self.ingest_receipt_file(&p, false) {
                let label = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("<receipt>")
                    .to_string();
                bad.push((label, e));
            }
        }
        Ok(bad)
    }

    /// Transitive closure from `root` (including `root`), returning each
    /// reachable package mapped to the shortest path from `root`.
    #[cfg(not(feature = "mut-contracts-oracle-filename-only"))]
    fn transitive_paths(&self, root: &str) -> BTreeMap<String, Vec<String>> {
        let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
        if root.is_empty() {
            return paths;
        }
        let mut q = VecDeque::new();
        paths.insert(root.to_string(), vec![root.to_string()]);
        q.push_back(root.to_string());
        while let Some(cur) = q.pop_front() {
            let cur_path = paths[&cur].clone();
            if let Some(nexts) = self.edges.get(&cur) {
                for nxt in nexts {
                    if !paths.contains_key(nxt) {
                        let mut p = cur_path.clone();
                        p.push(nxt.clone());
                        paths.insert(nxt.clone(), p);
                        q.push_back(nxt.clone());
                    }
                }
            }
        }
        paths
    }
}

fn strip_symbol_suffix(path_or_sym: &str) -> &str {
    path_or_sym
        .split_once("::")
        .map_or(path_or_sym, |(file, _)| file)
}

fn normalize_rel_path(raw: &str) -> String {
    let cleaned = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in cleaned.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn infer_package_from_source(repo: &Path, source_path: &str) -> Option<String> {
    let rel = strip_symbol_suffix(source_path).trim();
    if rel.is_empty() {
        return None;
    }
    // Check nearest ancestor `Cargo.toml` under `repo`.
    let mut cur = repo.join(rel);
    while let Some(parent) = cur.parent() {
        if !parent.starts_with(repo) {
            break;
        }
        let manifest = parent.join("Cargo.toml");
        if manifest.is_file()
            && let Ok(text) = fs::read_to_string(&manifest)
            && let Ok(tbl) = text.parse::<toml::Table>()
            && let Some(name) = tbl
                .get("package")
                .and_then(Value::as_table)
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str)
        {
            return Some(name.to_string());
        }
        if parent == repo {
            break;
        }
        cur = parent.to_path_buf();
    }
    // Fallback for path conventions `crates/<pkg>/...` or `oracles/<pkg>/...`.
    let mut comps = Path::new(rel).components();
    let first = comps.next()?.as_os_str().to_str()?;
    let second = comps.next()?.as_os_str().to_str()?;
    if matches!(first, "crates" | "oracles") {
        return Some(second.to_string());
    }
    None
}

#[cfg(not(feature = "mut-contracts-oracle-filename-only"))]
fn strip_rust_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i + 1 < bytes.len() && depth > 0 {
                if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        if (b == b'r' || (b == b'b' && i + 1 < bytes.len() && bytes[i + 1] == b'r'))
            && let Some(end) = skip_raw_string(bytes, i)
        {
            i = end;
            out.push(' ');
            continue;
        }
        if (b == b'\'' || (b == b'b' && i + 1 < bytes.len() && bytes[i + 1] == b'\''))
            && let Some(end) = skip_char_literal(bytes, i)
        {
            i = end;
            out.push(' ');
            continue;
        }
        if b == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        out.push(b as char);
        i += 1;
    }
    out
}

#[cfg(not(feature = "mut-contracts-oracle-filename-only"))]
fn has_word_delimited_pattern(haystack: &str, needle: &str, check_after_ident: bool) -> bool {
    let bytes = haystack.as_bytes();
    let mut from = 0usize;
    while let Some(rel) = haystack[from..].find(needle) {
        let start = from + rel;
        let end = start + needle.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok = !check_after_ident
            || end == bytes.len()
            || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        from = start + needle.len();
    }
    false
}

#[cfg(not(feature = "mut-contracts-oracle-filename-only"))]
fn source_references_crate(code: &str, crate_ident: &str) -> bool {
    let stripped = strip_rust_comments_and_strings(code);
    let pat_path = format!("{crate_ident}::");
    if has_word_delimited_pattern(&stripped, &pat_path, false) {
        return true;
    }
    for pat in [
        format!("extern crate {crate_ident};"),
        format!("extern crate {crate_ident} as "),
        format!("use {crate_ident};"),
        format!("use {crate_ident} as "),
    ] {
        if has_word_delimited_pattern(&stripped, &pat, false) {
            return true;
        }
    }
    false
}

fn str_field<'a>(tbl: &'a toml::Table, key: &str) -> Option<&'a str> {
    tbl.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Check every known answer in `registries/known_answers.toml` for oracle
/// presence, §39.10 capture-record completeness, production-path separation,
/// and helper-closure independence via BD-0002's closure data.
pub fn check_known_answers(
    repo: &Path,
    receipts_dir: Option<&Path>,
    out: &mut Vec<Violation>,
) -> Result<usize, (u8, String)> {
    let path = repo.join(KNOWN_ANSWERS_PATH);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                "<file>",
                format!("cannot read {KNOWN_ANSWERS_PATH}: {e}"),
            );
            return Ok(0);
        }
    };
    let doc: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                "<schema>",
                format!(
                    "malformed {KNOWN_ANSWERS_PATH}: {}",
                    e.to_string().lines().next().unwrap_or("")
                ),
            );
            return Ok(0);
        }
    };
    if doc.get("schema_version").and_then(Value::as_integer) != Some(1) {
        push_v(
            out,
            RULE_ORACLE_INDEPENDENCE,
            KNOWN_ANSWERS_PATH,
            "<schema>",
            "expected schema_version = 1",
        );
    }

    let mut base_graph = ClosureGraph::default();
    base_graph.ingest_topology(repo);
    if let Some(dir) = receipts_dir {
        match base_graph.ingest_receipts_dir(dir) {
            Ok(bad_receipts) => {
                for (label, err) in bad_receipts {
                    push_v(
                        out,
                        RULE_ORACLE_INDEPENDENCE,
                        KNOWN_ANSWERS_PATH,
                        label,
                        format!("invalid BD-0002 build receipt in receipts_dir: {err}"),
                    );
                }
            }
            Err(e) => return Err((EXIT_IO, e)),
        }
    }

    let rows = match doc.get("known_answer").and_then(Value::as_array) {
        Some(a) => a,
        None => {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                "<schema>",
                "missing [[known_answer]] section",
            );
            return Ok(0);
        }
    };

    let mut seen_ka_ids = BTreeSet::new();
    for (idx, val) in rows.iter().enumerate() {
        let Some(row) = val.as_table() else {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                format!("known_answer[{idx}]"),
                "row is not a table",
            );
            continue;
        };
        let row_id = str_field(row, "id")
            .map(str::to_string)
            .unwrap_or_else(|| format!("known_answer[{idx}]"));
        if str_field(row, "id").is_none() {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                "known_answer row missing required `id`",
            );
        } else if !seen_ka_ids.insert(row_id.clone()) {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("duplicate known_answer id `{row_id}`"),
            );
        }
        for req_top in [
            "owner_section",
            "fixture",
            "expected_value",
            "production_package",
            "production_path",
        ] {
            if str_field(row, req_top).is_none() {
                push_v(
                    out,
                    RULE_ORACLE_INDEPENDENCE,
                    KNOWN_ANSWERS_PATH,
                    &row_id,
                    format!("known_answer row missing or empty required field `{req_top}`"),
                );
            }
        }
        let prod_pkg = str_field(row, "production_package").unwrap_or("");
        let prod_path = str_field(row, "production_path").unwrap_or("");

        let mut row_graph = base_graph.clone();
        if let Some(rec_rel) = str_field(row, "production_closure_receipt")
            && let Err(e) = row_graph.ingest_receipt_file(&repo.join(rec_rel), true)
        {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("cannot load production_closure_receipt `{rec_rel}`: {e}"),
            );
        }

        // Case 7: oracle must exist and carry a complete §39.10 capture record.
        let Some(oracle) = row.get("oracle").and_then(Value::as_table) else {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                "missing `[known_answer.oracle]` capture record",
            );
            continue;
        };

        for field in CAPTURE_REQUIRED_FIELDS {
            if str_field(oracle, field).is_none() {
                push_v(
                    out,
                    RULE_ORACLE_INDEPENDENCE,
                    KNOWN_ANSWERS_PATH,
                    &row_id,
                    format!("oracle capture record missing or empty required field `{field}`"),
                );
            }
        }
        if let Some(kind) = str_field(oracle, "kind")
            && !ORACLE_KINDS.contains(&kind)
        {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("oracle.kind `{kind}` is not one of {ORACLE_KINDS:?}"),
            );
        }
        for digest_field in ["inputs_digest", "outputs_digest"] {
            if let Some(d) = str_field(oracle, digest_field)
                && !is_content_hash(d)
            {
                push_v(
                    out,
                    RULE_ORACLE_INDEPENDENCE,
                    KNOWN_ANSWERS_PATH,
                    &row_id,
                    format!(
                        "oracle.{digest_field} `{d}` is not a valid sha256:/blake3: content hash"
                    ),
                );
            }
        }
        if let Some(date) = str_field(oracle, "date")
            && !ledger::is_date(date)
        {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("oracle.date `{date}` is not YYYY-MM-DD"),
            );
        }
        if let Some(rec_rel) = str_field(oracle, "closure_receipt")
            && let Err(e) = row_graph.ingest_receipt_file(&repo.join(rec_rel), false)
        {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("cannot load oracle.closure_receipt `{rec_rel}`: {e}"),
            );
        }

        let oracle_source = str_field(oracle, "source_path");
        let oracle_pkg = str_field(oracle, "package")
            .map(str::to_string)
            .or_else(|| oracle_source.and_then(|sp| infer_package_from_source(repo, sp)));

        // Case 8: oracle must not be the production entry point or production crate.
        let prod_file = strip_symbol_suffix(prod_path);
        let prod_file_norm = normalize_rel_path(prod_file);
        if let Some(osrc) = oracle_source {
            let ofile = strip_symbol_suffix(osrc);
            let ofile_norm = normalize_rel_path(ofile);
            if (!prod_path.is_empty() && osrc == prod_path)
                || (!prod_file_norm.is_empty() && ofile_norm == prod_file_norm)
            {
                push_v(
                    out,
                    RULE_ORACLE_INDEPENDENCE,
                    KNOWN_ANSWERS_PATH,
                    &row_id,
                    format!("oracle source `{osrc}` is the production entry point `{prod_path}`"),
                );
            }
            let prod_src_prefix = format!("crates/{prod_pkg}/src/");
            if !prod_pkg.is_empty() && ofile_norm.starts_with(&prod_src_prefix) {
                push_v(
                    out,
                    RULE_ORACLE_INDEPENDENCE,
                    KNOWN_ANSWERS_PATH,
                    &row_id,
                    format!("oracle source `{osrc}` resides inside production crate `{prod_pkg}`"),
                );
            }
        }
        if let Some(ref opkg) = oracle_pkg
            && !prod_pkg.is_empty()
            && opkg == prod_pkg
        {
            push_v(
                out,
                RULE_ORACLE_INDEPENDENCE,
                KNOWN_ANSWERS_PATH,
                &row_id,
                format!("oracle package `{opkg}` is the production package `{prod_pkg}`"),
            );
        }

        // Case 6 & GATE-HARN-5: resolve shared helpers and production-closure
        // leakage via BD-0002's transitive closure data.
        #[cfg(feature = "mut-contracts-oracle-filename-only")]
        {
            let _ = (&row_graph, &oracle_pkg);
            eprintln!(
                "MUTANT_ACTIVATED: mut-contracts-oracle-filename-only (checking oracle {row_id} against {prod_pkg} by file name only, ignoring BD-0002 closure)"
            );
            if let Some(osrc) = oracle_source {
                let ofile = strip_symbol_suffix(osrc);
                let ofname = Path::new(ofile).file_name();
                let pfname = Path::new(prod_file).file_name();
                if ofname.is_some() && ofname == pfname && ofile != prod_file {
                    push_v(
                        out,
                        RULE_ORACLE_INDEPENDENCE,
                        KNOWN_ANSWERS_PATH,
                        &row_id,
                        format!("oracle `{osrc}` matches production file name `{prod_file}`"),
                    );
                } else if let Some(stem) = Path::new(prod_file).file_stem().and_then(|s| s.to_str())
                    && !stem.is_empty()
                    && let Ok(body) = fs::read_to_string(repo.join(ofile))
                    && body.contains(&format!("{stem}::"))
                {
                    push_v(
                        out,
                        RULE_ORACLE_INDEPENDENCE,
                        KNOWN_ANSWERS_PATH,
                        &row_id,
                        format!("oracle `{osrc}` directly names `{stem}::`"),
                    );
                }
            }
        }
        #[cfg(not(feature = "mut-contracts-oracle-filename-only"))]
        {
            let prod_paths = row_graph.transitive_paths(prod_pkg);
            if let Some(ref opkg) = oracle_pkg {
                // GATE-HARN-5: oracle runner must stay outside production closure.
                if let Some(path_in_prod) = prod_paths.get(opkg)
                    && opkg != prod_pkg
                {
                    push_v(
                        out,
                        RULE_ORACLE_INDEPENDENCE,
                        KNOWN_ANSWERS_PATH,
                        &row_id,
                        format!(
                            "oracle package `{opkg}` lies inside production closure of `{prod_pkg}` ({}) [GATE-HARN-5]",
                            path_in_prod.join(" -> ")
                        ),
                    );
                }
                // Shared helper check: oracle closure intersects production closure
                // on any workspace/local/sibling helper package.
                let oracle_paths = row_graph.transitive_paths(opkg);
                for (shared_pkg, o_path) in &oracle_paths {
                    if !row_graph.local_packages.contains(shared_pkg) {
                        continue;
                    }
                    if let Some(p_path) = prod_paths.get(shared_pkg) {
                        if shared_pkg == prod_pkg && opkg == prod_pkg {
                            continue;
                        }
                        push_v(
                            out,
                            RULE_ORACLE_INDEPENDENCE,
                            KNOWN_ANSWERS_PATH,
                            &row_id,
                            format!(
                                "oracle `{opkg}` shares helper `{shared_pkg}` with production `{prod_pkg}` via BD-0002 closure (oracle: {}; production: {})",
                                o_path.join(" -> "),
                                p_path.join(" -> ")
                            ),
                        );
                    }
                }
            }
            // Source-level import check against any crate in the production closure
            // (comments and string literals stripped to prevent false positives).
            if let Some(osrc) = oracle_source {
                let ofile = strip_symbol_suffix(osrc);
                if let Ok(body) = fs::read_to_string(repo.join(ofile)) {
                    for prod_dep in prod_paths.keys() {
                        if !row_graph.local_packages.contains(prod_dep) {
                            continue;
                        }
                        let crate_ident = prod_dep.replace('-', "_");
                        if source_references_crate(&body, &crate_ident) {
                            push_v(
                                out,
                                RULE_ORACLE_INDEPENDENCE,
                                KNOWN_ANSWERS_PATH,
                                &row_id,
                                format!(
                                    "oracle source `{osrc}` imports `{crate_ident}` from production closure of `{prod_pkg}`"
                                ),
                            );
                        }
                    }
                }
            }
        }
    }

    Ok(rows.len())
}

// ------------------------------------------------------------ Runner & CLI

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    run_with_impls(opt, &default_state_machine_impls())
}

pub fn run_with_impls(
    opt: &Options,
    sm_impls: &BTreeMap<String, StateMachineStepFn>,
) -> Result<Report, (u8, String)> {
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let scratch = opt
        .scratch
        .clone()
        .unwrap_or_else(|| repo.join("target/contracts-check"));
    let mut report = Report::default();

    if matches!(opt.only, SectionFilter::All | SectionFilter::Equations) {
        report.equations_checked = check_equations(&repo, &scratch, &mut report.violations)?;
    }
    if matches!(opt.only, SectionFilter::All | SectionFilter::StateMachines) {
        report.state_machines_checked =
            check_state_machines(&repo, sm_impls, &mut report.violations)?;
    }
    if matches!(opt.only, SectionFilter::All | SectionFilter::KnownAnswers) {
        let receipts_dir = opt.receipts_dir.as_deref();
        report.known_answers_checked =
            check_known_answers(&repo, receipts_dir, &mut report.violations)?;
    }

    report.violations.sort();
    report.violations.dedup();
    Ok(report)
}

/// `cargo xtask check-contracts [--repo <dir>] [--only equations|state-machines|known-answers] [--receipts-dir <dir>] [--scratch <dir>] [--out <json>]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options::for_repo(".");
    let mut out_path: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(val) = it.next() else {
            eprintln!("check-contracts: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(val),
            "--receipts-dir" => opt.receipts_dir = Some(PathBuf::from(val)),
            "--scratch" => opt.scratch = Some(PathBuf::from(val)),
            "--out" => out_path = Some(PathBuf::from(val)),
            "--only" => match val.as_str() {
                "all" => opt.only = SectionFilter::All,
                "equations" => opt.only = SectionFilter::Equations,
                "state-machines" => opt.only = SectionFilter::StateMachines,
                "known-answers" => opt.only = SectionFilter::KnownAnswers,
                other => {
                    eprintln!(
                        "check-contracts: unknown --only `{other}` (expected all|equations|state-machines|known-answers)"
                    );
                    return ExitCode::from(EXIT_USAGE);
                }
            },
            _ => {
                eprintln!("check-contracts: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }

    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("check-contracts: {e}");
            return ExitCode::from(code);
        }
    };
    let text = format!("{:#}\n", report.to_json());
    if let Some(p) = &out_path
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("check-contracts: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "check-contracts: {} equation(s), {} state machine(s), {} known answer(s), {} violation(s)",
        report.equations_checked,
        report.state_machines_checked,
        report.known_answers_checked,
        report.violations.len()
    );
    ExitCode::from(report.exit())
}

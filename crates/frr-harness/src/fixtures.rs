//! BD-0047.3: §39.5 permanent counterexample fixtures as content-addressed data.
//!
//! Every §39.5 core counterexample (plan lines 20221-20238) and every DR
//! counterexample suite row (cases 1-18, plan lines 20249-20266) lives under
//! `fixtures/permanent/<fixture-id>/` with four files:
//! - `data.toml`: construction inputs (and a registered `HYPOTHESIS`
//!   `[pending_data]` marker naming the producing bead where later schemas or
//!   generated worlds are required);
//! - `expected.toml`: machine-checkable expected outcome ("must happen", never
//!   empty);
//! - `consumers.toml`: consuming proof obligations, gates, kills and tests;
//! - `capture.toml`: the ten-field §39.10 capture record proving independence
//!   from the candidate `frr` path (GATE-HARN-5).
//!
//! `fixtures/permanent/MANIFEST.toml` pins the BLAKE3 directory digest of every
//! fixture. Removing a listed fixture, mutating any byte, leaving an expected
//! outcome empty, omitting a capture field or naming an `frr` binary as oracle
//! each fail verification.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

/// Expected schema version for `fixtures/permanent/MANIFEST.toml`.
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;
/// Canonical hash algorithm recorded in `MANIFEST.toml`.
pub const MANIFEST_HASH_ALGORITHM: &str = "blake3";
/// Canonical domain string recorded in `MANIFEST.toml`.
pub const DIR_DIGEST_DOMAIN: &str = "frr.permanent_fixture.dir.v1";
/// Domain prefix fed into BLAKE3 before sorted `(path, bytes)` entries.
const DIR_DIGEST_DOMAIN_BYTES: &[u8] = b"frr.permanent_fixture.dir.v1\0";

/// The four required files in every `fixtures/permanent/<fixture-id>/` directory.
pub const REQUIRED_FIXTURE_FILES: [&str; 4] = [
    "data.toml",
    "expected.toml",
    "consumers.toml",
    "capture.toml",
];

/// The eighteen core §39.5 counterexample fixture IDs (plan lines 20221-20238).
pub const EXPECTED_CORE_FIXTURE_IDS: [&str; 18] = [
    "f-id-1",
    "f-id-2",
    "three-link-capital-chain",
    "fx-kern-4-deadlock-ring",
    "f-11-redundant-capex-foil",
    "copied-stale-batch",
    "f-lin-2-fresh-id-mutation",
    "f-lin-6-anchorless-triangle",
    "t-kern-14-hos-continuation",
    "fx-mow-1-to-5",
    "fx-mow-6-continuous-test-annual-report",
    "fa-rail-acc-14-18-two-book-half-commit",
    "lowest-baseline",
    "fx-kern-1-to-3-causality",
    "twin-a-twin-b",
    "unrelated-extra-draw-slot-reuse",
    "ptc-exception",
    "planted-stale-legal-status",
];

/// Number of DR counterexample suite rows in §39.5 (plan lines 20249-20266).
pub const EXPECTED_DR_CASE_COUNT: u8 = 18;

/// Fixture ID of the planted stale legal status row (§39.5 line 20238, ERR-4).
pub const PLANTED_STALE_LEGAL_FIXTURE_ID: &str = "planted-stale-legal-status";

static MUTANT_SKIP_DIGEST_ACTIVATED: AtomicBool = AtomicBool::new(false);
static MUTANT_ORACLE_FRR_ACTIVATED: AtomicBool = AtomicBool::new(false);

/// Return the §39.6 mutant names that executed in this process (activation evidence).
pub fn mutant_activations() -> Vec<&'static str> {
    let mut out = Vec::new();
    if MUTANT_SKIP_DIGEST_ACTIVATED.load(Ordering::SeqCst) {
        out.push("mut-fix-skip-digest");
    }
    if MUTANT_ORACLE_FRR_ACTIVATED.load(Ordering::SeqCst) {
        out.push("mut-fix-oracle-frr");
    }
    out
}

/// Canonical directory ID for DR suite case `case` (`1..=18`).
pub fn dr_suite_fixture_id(case: u8) -> String {
    format!("dr-suite-case-{case:02}")
}

/// Canonical §39.5 display name for DR suite case `case` (`1..=18`).
///
/// Plan §39.5 (line 20242-20243): identified as `"DR suite case n"`; no new ID
/// prefix (`F-DR-*`) is minted.
pub fn dr_suite_display_name(case: u8) -> String {
    format!("DR suite case {case}")
}

/// Default location of `fixtures/permanent/` resolved from `CARGO_MANIFEST_DIR`.
pub fn default_fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("permanent")
}

/// Which §39.5 table a permanent fixture comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixtureSuite {
    Core,
    DrSuite,
}

/// Whether concrete inputs are complete in week one or carry a registered
/// `HYPOTHESIS` pending-data marker naming the producing bead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataState {
    Complete,
    PendingData,
}

/// Parsed `fixtures/permanent/MANIFEST.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub hash_algorithm: String,
    pub domain: String,
    pub manifest_plan_anchor: String,
    #[serde(default)]
    pub fixture: Vec<ManifestEntry>,
}

/// One `[[fixture]]` entry in `fixtures/permanent/MANIFEST.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestEntry {
    pub id: String,
    pub display_name: String,
    pub suite: FixtureSuite,
    #[serde(default)]
    pub dr_case: Option<u8>,
    pub plan_line: u32,
    pub digest: String,
    pub data_state: DataState,
    #[serde(default)]
    pub pending_producing_bead: Option<String>,
}

/// Registered pending-data marker for fixtures awaiting later schemas or worlds
/// (HYPOTHESIS label kept per BD-0047.3 risks).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingDataMarker {
    pub producing_bead: String,
    pub reason: String,
    pub label: String,
}

/// Parsed `fixtures/permanent/<fixture-id>/data.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureData {
    pub fixture_id: String,
    pub display_name: String,
    pub suite: FixtureSuite,
    #[serde(default)]
    pub dr_case: Option<u8>,
    pub plan_line: u32,
    pub source: String,
    pub data_state: DataState,
    #[serde(default)]
    pub pending_data: Option<PendingDataMarker>,
    pub inputs: toml::Table,
}

/// Parsed `fixtures/permanent/<fixture-id>/expected.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedOutcome {
    pub summary: String,
    #[serde(default)]
    pub must_happen: Vec<String>,
    #[serde(default)]
    pub green_control: Option<String>,
    #[serde(default)]
    pub named_mutants: Vec<String>,
    #[serde(default)]
    pub planted_error: Option<bool>,
    #[serde(default)]
    pub never_correct_in_place: Option<bool>,
    #[serde(default)]
    pub values: toml::Table,
}

/// Parsed `fixtures/permanent/<fixture-id>/consumers.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consumers {
    pub plan_line: u32,
    pub source: String,
    #[serde(default)]
    pub proof_obligations: Vec<String>,
    #[serde(default)]
    pub gates: Vec<String>,
    #[serde(default)]
    pub kills: Vec<String>,
    #[serde(default)]
    pub tests: Vec<String>,
    #[serde(default)]
    pub owner_refs: Vec<String>,
}

/// Parsed `fixtures/permanent/<fixture-id>/capture.toml` (§39.10 ten fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureRecord {
    pub oracle: String,
    pub version: String,
    pub platform: String,
    pub inputs_digest: String,
    pub outputs_digest: String,
    pub command: String,
    pub captured_by: String,
    pub date: String,
    pub licence: String,
    pub candidate_independence: String,
}

/// One fully verified permanent fixture.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VerifiedFixture {
    pub id: String,
    pub display_name: String,
    pub suite: FixtureSuite,
    pub dr_case: Option<u8>,
    pub plan_line: u32,
    pub digest: String,
    pub data_state: DataState,
    pub data: FixtureData,
    pub expected: ExpectedOutcome,
    pub consumers: Consumers,
    pub capture: CaptureRecord,
}

/// Summary produced by [`verify_permanent_fixtures`], consumed by BD-0047.4's
/// week-one integrity lane.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VerificationReport {
    pub manifest_digest: String,
    pub fixture_count: usize,
    pub complete_count: usize,
    pub pending_data_count: usize,
    pub assertions_executed: usize,
    pub fixtures: Vec<VerifiedFixture>,
}

/// Structured failure returned by permanent fixture verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureError {
    Io {
        path: String,
        detail: String,
    },
    Parse {
        path: String,
        detail: String,
    },
    ManifestSchema {
        detail: String,
    },
    DuplicateFixtureId {
        id: String,
    },
    MissingRequiredFixture {
        id: String,
    },
    MissingFixtureDir {
        id: String,
    },
    UnexpectedDirectory {
        name: String,
    },
    MissingFile {
        fixture_id: String,
        file: String,
    },
    MetadataMismatch {
        fixture_id: String,
        detail: String,
    },
    DigestMismatch {
        fixture_id: String,
        expected: String,
        actual: String,
    },
    CaptureDigestMismatch {
        fixture_id: String,
        field: String,
        expected: String,
        actual: String,
    },
    EmptyExpectedOutcome {
        fixture_id: String,
        detail: String,
    },
    MissingConsumers {
        fixture_id: String,
        detail: String,
    },
    InvalidCaptureRecord {
        fixture_id: String,
        field: String,
        detail: String,
    },
    CandidateOracleForbidden {
        fixture_id: String,
        field: String,
        token: String,
    },
    InvalidPendingMarker {
        fixture_id: String,
        detail: String,
    },
    InvalidDrNaming {
        fixture_id: String,
        detail: String,
    },
    PlantedErrorModified {
        fixture_id: String,
        detail: String,
    },
}

impl fmt::Display for FixtureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path: p, detail: d } => write!(f, "fixture I/O error at {p}: {d}"),
            Self::Parse { path: p, detail: d } => write!(f, "fixture TOML parse error at {p}: {d}"),
            Self::ManifestSchema { detail: d } => write!(f, "invalid fixture manifest: {d}"),
            Self::DuplicateFixtureId { id } => write!(f, "duplicate fixture id in manifest: {id}"),
            Self::MissingRequiredFixture { id } => {
                write!(f, "missing required §39.5 fixture in manifest: {id}")
            }
            Self::MissingFixtureDir { id } => {
                write!(f, "listed permanent fixture directory is missing: {id}")
            }
            Self::UnexpectedDirectory { name } => {
                write!(f, "unlisted directory under fixtures/permanent/: {name}")
            }
            Self::MissingFile {
                fixture_id: id,
                file,
            } => {
                write!(f, "fixture {id} is missing required file {file}")
            }
            Self::MetadataMismatch {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} metadata mismatch: {d}")
            }
            Self::DigestMismatch {
                fixture_id: id,
                expected: e,
                actual: a,
            } => {
                write!(
                    f,
                    "fixture {id} digest mismatch: manifest {e} != actual {a}"
                )
            }
            Self::CaptureDigestMismatch {
                fixture_id: id,
                field: fl,
                expected: e,
                actual: a,
            } => {
                write!(
                    f,
                    "fixture {id} capture.{fl} mismatch: recorded {e} != actual {a}"
                )
            }
            Self::EmptyExpectedOutcome {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} has empty expected outcome: {d}")
            }
            Self::MissingConsumers {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} has invalid consumers: {d}")
            }
            Self::InvalidCaptureRecord {
                fixture_id: id,
                field: fl,
                detail: d,
            } => {
                write!(f, "fixture {id} invalid capture.{fl}: {d}")
            }
            Self::CandidateOracleForbidden {
                fixture_id: id,
                field: fl,
                token: t,
            } => write!(
                f,
                "fixture {id} capture.{fl} names candidate frr binary/crate `{t}` (GATE-HARN-5)"
            ),
            Self::InvalidPendingMarker {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} invalid pending_data marker: {d}")
            }
            Self::InvalidDrNaming {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} violates DR suite naming (§39.5): {d}")
            }
            Self::PlantedErrorModified {
                fixture_id: id,
                detail: d,
            } => {
                write!(f, "fixture {id} planted-error invariant broken: {d}")
            }
        }
    }
}

impl std::error::Error for FixtureError {}

/// Compute the 64-char lowercase hex BLAKE3 digest of a single file.
pub fn compute_file_digest(path: &Path) -> Result<String, FixtureError> {
    let bytes = fs::read(path).map_err(|e| io_err(path, e))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

/// Compute the canonical BLAKE3 digest of a permanent fixture directory over
/// every file in sorted UTF-8 relative-path order.
pub fn compute_fixture_dir_digest(fixture_dir: &Path) -> Result<String, FixtureError> {
    let mut entries = BTreeMap::new();
    collect_files_recursive(fixture_dir, fixture_dir, &mut entries)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(DIR_DIGEST_DOMAIN_BYTES);
    for (rel_path, bytes) in entries {
        let path_bytes = rel_path.as_bytes();
        hasher.update(&(path_bytes.len() as u64).to_be_bytes());
        hasher.update(path_bytes);
        hasher.update(&(bytes.len() as u64).to_be_bytes());
        hasher.update(&bytes);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

fn collect_files_recursive(
    root: &Path,
    current: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), FixtureError> {
    let mut paths = Vec::new();
    for entry_res in fs::read_dir(current).map_err(|e| io_err(current, e))? {
        paths.push(entry_res.map_err(|e| io_err(current, e))?.path());
    }
    paths.sort();
    for path in paths {
        let ft = fs::symlink_metadata(&path)
            .map_err(|e| io_err(&path, e))?
            .file_type();
        if ft.is_dir() {
            collect_files_recursive(root, &path, out)?;
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| io_err(&path, e))?
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, fs::read(&path).map_err(|e| io_err(&path, e))?);
        } else {
            return Err(io_err(
                &path,
                "non-regular file (such as symlink) forbidden in permanent fixtures",
            ));
        }
    }
    Ok(())
}

fn io_err(path: &Path, err: impl fmt::Display) -> FixtureError {
    FixtureError::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    }
}

fn parse_err(path: &Path, err: impl fmt::Display) -> FixtureError {
    FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    }
}

fn schema_err(detail: impl Into<String>) -> FixtureError {
    FixtureError::ManifestSchema {
        detail: detail.into(),
    }
}

/// Load and parse `MANIFEST.toml` under `root`.
pub fn load_manifest(root: &Path) -> Result<(Manifest, String), FixtureError> {
    let p = root.join("MANIFEST.toml");
    let raw = fs::read_to_string(&p).map_err(|e| io_err(&p, e))?;
    let digest = blake3::hash(raw.as_bytes()).to_hex().to_string();
    let manifest: Manifest = toml::from_str(&raw).map_err(|e| parse_err(&p, e))?;
    Ok((manifest, digest))
}

/// Verify the entire `fixtures/permanent/` tree: manifest schema, completeness
/// against all 18 §39.5 core rows and DR suite cases 1-18, directory presence,
/// schemas, expected outcomes, consumers, §39.10 capture records, candidate
/// independence (GATE-HARN-5), and BLAKE3 digests.
pub fn verify_permanent_fixtures(root: &Path) -> Result<VerificationReport, FixtureError> {
    use FixtureError as E;
    let (manifest, manifest_digest) = load_manifest(root)?;
    let mut assertions_executed: usize = 0;

    if manifest.schema_version != MANIFEST_SCHEMA_VERSION {
        let v = manifest.schema_version;
        return Err(schema_err(format!(
            "expected schema_version {MANIFEST_SCHEMA_VERSION}, found {v}"
        )));
    }
    if manifest.hash_algorithm != MANIFEST_HASH_ALGORITHM {
        let a = &manifest.hash_algorithm;
        return Err(schema_err(format!(
            "expected hash_algorithm `{MANIFEST_HASH_ALGORITHM}`, found `{a}`"
        )));
    }
    if manifest.domain != DIR_DIGEST_DOMAIN {
        let d = &manifest.domain;
        return Err(schema_err(format!(
            "expected domain `{DIR_DIGEST_DOMAIN}`, found `{d}`"
        )));
    }
    if manifest.manifest_plan_anchor.trim().is_empty() {
        return Err(schema_err("manifest_plan_anchor must not be empty"));
    }
    assertions_executed += 4;

    let (mut seen_ids, mut seen_dr_cases) = (BTreeSet::new(), BTreeSet::new());
    for entry in &manifest.fixture {
        validate_safe_id(&entry.id)?;
        if !seen_ids.insert(entry.id.clone()) {
            return Err(E::DuplicateFixtureId {
                id: entry.id.clone(),
            });
        }
        validate_dr_naming(entry)?;
        if let Some(c) = entry.dr_case {
            seen_dr_cases.insert(c);
        }
        assertions_executed += 3;
    }

    for &req in &EXPECTED_CORE_FIXTURE_IDS {
        if !seen_ids.contains(req) {
            return Err(E::MissingRequiredFixture {
                id: req.to_string(),
            });
        }
        assertions_executed += 1;
    }
    for c in 1..=EXPECTED_DR_CASE_COUNT {
        let req = dr_suite_fixture_id(c);
        if !seen_ids.contains(&req) || !seen_dr_cases.contains(&c) {
            return Err(E::MissingRequiredFixture { id: req });
        }
        assertions_executed += 1;
    }

    let mut dir_names = Vec::new();
    for entry_res in fs::read_dir(root).map_err(|e| io_err(root, e))? {
        let entry = entry_res.map_err(|e| io_err(root, e))?;
        if entry.path().is_dir() {
            dir_names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    dir_names.sort();
    for name in dir_names {
        if !seen_ids.contains(&name) {
            return Err(E::UnexpectedDirectory { name });
        }
        assertions_executed += 1;
    }

    let mut fixtures = Vec::with_capacity(manifest.fixture.len());
    let (mut complete_count, mut pending_data_count) = (0usize, 0usize);
    for entry in &manifest.fixture {
        let verified = verify_single_fixture(root, entry)?;
        match verified.data_state {
            DataState::Complete => complete_count += 1,
            DataState::PendingData => pending_data_count += 1,
        }
        fixtures.push(verified);
        assertions_executed += 10;
    }

    Ok(VerificationReport {
        manifest_digest,
        fixture_count: fixtures.len(),
        complete_count,
        pending_data_count,
        assertions_executed,
        fixtures,
    })
}

/// Verify one manifest entry and its directory under `root`.
pub fn verify_single_fixture(
    root: &Path,
    entry: &ManifestEntry,
) -> Result<VerifiedFixture, FixtureError> {
    let dir = root.join(&entry.id);
    if !dir.is_dir() {
        return Err(FixtureError::MissingFixtureDir {
            id: entry.id.clone(),
        });
    }
    for &file in &REQUIRED_FIXTURE_FILES {
        if !dir.join(file).is_file() {
            let (fixture_id, file) = (entry.id.clone(), file.to_string());
            return Err(FixtureError::MissingFile { fixture_id, file });
        }
    }
    let (dp, ep, cp, cap_p) = (
        dir.join("data.toml"),
        dir.join("expected.toml"),
        dir.join("consumers.toml"),
        dir.join("capture.toml"),
    );
    let data: FixtureData = parse_toml_file(&dp)?;
    let expected: ExpectedOutcome = parse_expected_file(&entry.id, &ep)?;
    let consumers: Consumers = parse_toml_file(&cp)?;
    let capture: CaptureRecord = parse_capture_file(&entry.id, &cap_p)?;

    validate_fixture_data(entry, &data)?;
    validate_expected_outcome(entry, &data, &expected)?;
    validate_consumers(entry, &consumers)?;
    validate_capture_record(&entry.id, &capture)?;
    verify_digests(entry, &dir, &dp, &ep, &capture)?;

    Ok(VerifiedFixture {
        id: entry.id.clone(),
        display_name: entry.display_name.clone(),
        suite: entry.suite,
        dr_case: entry.dr_case,
        plan_line: entry.plan_line,
        digest: entry.digest.clone(),
        data_state: entry.data_state,
        data,
        expected,
        consumers,
        capture,
    })
}

fn parse_toml_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, FixtureError> {
    let raw = fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    toml::from_str(&raw).map_err(|e| parse_err(path, e))
}

fn parse_expected_file(fixture_id: &str, path: &Path) -> Result<ExpectedOutcome, FixtureError> {
    let raw = fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    let empty = |d: &str| FixtureError::EmptyExpectedOutcome {
        fixture_id: fixture_id.into(),
        detail: d.into(),
    };
    if raw.trim().is_empty() {
        return Err(empty("expected.toml is empty"));
    }
    let table: toml::Table = toml::from_str(&raw).map_err(|e| parse_err(path, e))?;
    if table.is_empty() {
        return Err(empty("expected.toml contains no fields"));
    }
    toml::from_str(&raw).map_err(|e| parse_err(path, e))
}

fn parse_capture_file(fixture_id: &str, path: &Path) -> Result<CaptureRecord, FixtureError> {
    let raw = fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    let table: toml::Table = toml::from_str(&raw).map_err(|e| parse_err(path, e))?;
    const REQ: [&str; 10] = [
        "oracle",
        "version",
        "platform",
        "inputs_digest",
        "outputs_digest",
        "command",
        "captured_by",
        "date",
        "licence",
        "candidate_independence",
    ];
    for &field in &REQ {
        if !table.contains_key(field) {
            return Err(FixtureError::InvalidCaptureRecord {
                fixture_id: fixture_id.into(),
                field: field.into(),
                detail: "required §39.10 capture field is missing".into(),
            });
        }
    }
    toml::from_str(&raw).map_err(|e| parse_err(path, e))
}

fn validate_safe_id(id: &str) -> Result<(), FixtureError> {
    let ok = !id.is_empty()
        && !id.contains('/')
        && !id.contains('\\')
        && !id.contains("..")
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !ok {
        return Err(schema_err(format!(
            "invalid fixture id `{id}` (expected lowercase ASCII slug)"
        )));
    }
    Ok(())
}

fn validate_dr_naming(entry: &ManifestEntry) -> Result<(), FixtureError> {
    let bad = |d: String| FixtureError::InvalidDrNaming {
        fixture_id: entry.id.clone(),
        detail: d,
    };
    if entry.id.to_ascii_lowercase().contains("f-dr-")
        || entry.display_name.to_ascii_lowercase().contains("f-dr-")
    {
        return Err(bad("minting an F-DR-* prefix is forbidden by §39.5".into()));
    }
    match entry.suite {
        FixtureSuite::Core => {
            if entry.dr_case.is_some() {
                return Err(bad("core fixture must not set dr_case".into()));
            }
        }
        FixtureSuite::DrSuite => {
            let Some(c) = entry.dr_case else {
                return Err(bad("dr_suite fixture must set dr_case in 1..=18".into()));
            };
            if !(1..=EXPECTED_DR_CASE_COUNT).contains(&c) {
                return Err(bad(format!(
                    "dr_case {c} is out of range 1..={EXPECTED_DR_CASE_COUNT}"
                )));
            }
            let (ei, en) = (dr_suite_fixture_id(c), dr_suite_display_name(c));
            if entry.id != ei || entry.display_name != en {
                let (id, dn) = (&entry.id, &entry.display_name);
                return Err(bad(format!(
                    "expected id `{ei}` and display_name `{en}`, found `{id}` / `{dn}`"
                )));
            }
        }
    }
    Ok(())
}

fn validate_fixture_data(entry: &ManifestEntry, data: &FixtureData) -> Result<(), FixtureError> {
    let meta = |d: String| FixtureError::MetadataMismatch {
        fixture_id: entry.id.clone(),
        detail: d,
    };
    let pend = |d: String| FixtureError::InvalidPendingMarker {
        fixture_id: entry.id.clone(),
        detail: d,
    };
    if data.fixture_id != entry.id {
        let (a, b) = (&data.fixture_id, &entry.id);
        return Err(meta(format!("data.fixture_id `{a}` != manifest `{b}`")));
    }
    if data.display_name != entry.display_name {
        let (a, b) = (&data.display_name, &entry.display_name);
        return Err(meta(format!("data.display_name `{a}` != manifest `{b}`")));
    }
    if data.suite != entry.suite
        || data.dr_case != entry.dr_case
        || data.plan_line != entry.plan_line
    {
        return Err(meta(
            "data.toml suite/dr_case/plan_line disagrees with MANIFEST.toml".into(),
        ));
    }
    if data.data_state != entry.data_state {
        return Err(meta(
            "data.toml data_state disagrees with MANIFEST.toml".into(),
        ));
    }
    if data.source.trim().is_empty() {
        return Err(meta("data.source must not be empty".into()));
    }
    if data.inputs.is_empty() {
        return Err(meta("data.inputs table must not be empty".into()));
    }
    match data.data_state {
        DataState::Complete => {
            if data.pending_data.is_some() || entry.pending_producing_bead.is_some() {
                return Err(pend(
                    "complete fixture must not carry a pending_data marker".into(),
                ));
            }
        }
        DataState::PendingData => {
            let Some(m) = &data.pending_data else {
                return Err(pend(
                    "pending_data fixture requires [pending_data] table".into(),
                ));
            };
            let Some(mb) = &entry.pending_producing_bead else {
                return Err(pend(
                    "pending_data fixture requires manifest pending_producing_bead".into(),
                ));
            };
            let pb = &m.producing_bead;
            if !pb.starts_with("BD-") || pb.len() < 7 {
                return Err(pend(format!(
                    "producing_bead `{pb}` must name a BD-xxxx bead"
                )));
            }
            if pb != mb {
                return Err(pend(format!(
                    "data pending_data.producing_bead `{pb}` != manifest `{mb}`"
                )));
            }
            if m.reason.trim().is_empty() {
                return Err(pend("pending_data.reason must not be empty".into()));
            }
            if m.label != "HYPOTHESIS" {
                return Err(pend(format!(
                    "pending_data.label must be `HYPOTHESIS`, found `{}`",
                    m.label
                )));
            }
        }
    }
    Ok(())
}

fn validate_expected_outcome(
    entry: &ManifestEntry,
    data: &FixtureData,
    expected: &ExpectedOutcome,
) -> Result<(), FixtureError> {
    let empty = |d: &str| FixtureError::EmptyExpectedOutcome {
        fixture_id: entry.id.clone(),
        detail: d.into(),
    };
    if expected.summary.trim().is_empty() {
        return Err(empty("expected.summary must not be empty"));
    }
    if expected.must_happen.is_empty() || expected.must_happen.iter().any(|i| i.trim().is_empty()) {
        return Err(empty(
            "expected.must_happen must have at least one non-empty outcome",
        ));
    }
    if entry.suite == FixtureSuite::DrSuite {
        if expected
            .green_control
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(empty(
                "DR suite fixture requires a non-empty expected.green_control",
            ));
        }
        if expected.named_mutants.is_empty()
            || expected.named_mutants.iter().any(|m| m.trim().is_empty())
        {
            return Err(empty(
                "DR suite fixture requires at least one non-empty expected.named_mutants",
            ));
        }
    }
    if entry.id == PLANTED_STALE_LEGAL_FIXTURE_ID {
        let ins = &data.inputs;
        let ok = expected.planted_error == Some(true)
            && expected.never_correct_in_place == Some(true)
            && ins.get("planted_status").and_then(toml::Value::as_str) == Some("InForce")
            && ins.get("rule_citation").and_then(toml::Value::as_str) == Some("49 CFR Part 1145")
            && ins.get("planted_error").and_then(toml::Value::as_bool) == Some(true);
        if !ok {
            return Err(FixtureError::PlantedErrorModified {
                fixture_id: entry.id.clone(),
                detail: "Part 1145 stale-legal-status fixture must stay planted as InForce with planted_error = true".into(),
            });
        }
    }
    Ok(())
}

fn validate_consumers(entry: &ManifestEntry, consumers: &Consumers) -> Result<(), FixtureError> {
    let miss = |d: &str| FixtureError::MissingConsumers {
        fixture_id: entry.id.clone(),
        detail: d.into(),
    };
    if consumers.plan_line != entry.plan_line {
        let (a, b) = (consumers.plan_line, entry.plan_line);
        let detail = format!("consumers.plan_line {a} != manifest {b}");
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail,
        });
    }
    if consumers.source.trim().is_empty() {
        return Err(miss("consumers.source must not be empty"));
    }
    if consumers.proof_obligations.is_empty() && consumers.gates.is_empty() {
        return Err(miss("fixture must list at least one consuming PO or gate"));
    }
    for list in [
        &consumers.proof_obligations,
        &consumers.gates,
        &consumers.kills,
        &consumers.tests,
        &consumers.owner_refs,
    ] {
        if list.iter().any(|s| s.trim().is_empty()) {
            return Err(miss("consumer lists must not contain empty strings"));
        }
    }
    Ok(())
}

/// Validate all ten §39.10 capture record fields plus candidate independence
/// (GATE-HARN-5).
pub fn validate_capture_record(
    fixture_id: &str,
    capture: &CaptureRecord,
) -> Result<(), FixtureError> {
    let cap_err = |field: &str, detail: String| FixtureError::InvalidCaptureRecord {
        fixture_id: fixture_id.into(),
        field: field.into(),
        detail,
    };
    for (field, value) in [
        ("oracle", capture.oracle.as_str()),
        ("version", capture.version.as_str()),
        ("platform", capture.platform.as_str()),
        ("inputs_digest", capture.inputs_digest.as_str()),
        ("outputs_digest", capture.outputs_digest.as_str()),
        ("command", capture.command.as_str()),
        ("captured_by", capture.captured_by.as_str()),
        ("date", capture.date.as_str()),
        ("licence", capture.licence.as_str()),
        (
            "candidate_independence",
            capture.candidate_independence.as_str(),
        ),
    ] {
        if value.trim().is_empty() {
            return Err(cap_err(field, "must not be empty".into()));
        }
    }
    for (field, digest) in [
        ("inputs_digest", &capture.inputs_digest),
        ("outputs_digest", &capture.outputs_digest),
    ] {
        if !is_hex_blake3(digest) {
            return Err(cap_err(
                field,
                "must be a 64-character lowercase hexadecimal BLAKE3 digest".into(),
            ));
        }
    }
    if !crate::harn1::is_valid_date(&capture.date) {
        return Err(cap_err(
            "date",
            format!("expected YYYY-MM-DD date, found `{}`", capture.date),
        ));
    }
    validate_capture_independence(fixture_id, capture)
}

/// Enforce GATE-HARN-5: a fixture capture record may never use an `frr`
/// candidate binary or crate as its oracle.
pub fn validate_capture_independence(
    fixture_id: &str,
    capture: &CaptureRecord,
) -> Result<(), FixtureError> {
    #[cfg(feature = "mut-fix-oracle-frr")]
    {
        let _ = capture;
        MUTANT_ORACLE_FRR_ACTIVATED.store(true, Ordering::SeqCst);
        eprintln!("MUTANT_ACTIVATED: mut-fix-oracle-frr fixture={fixture_id}");
        Ok(())
    }

    #[cfg(not(feature = "mut-fix-oracle-frr"))]
    {
        if let Some(token) = find_forbidden_frr_token(&capture.oracle) {
            return Err(FixtureError::CandidateOracleForbidden {
                fixture_id: fixture_id.into(),
                field: "oracle".into(),
                token,
            });
        }
        if let Some(token) = find_forbidden_frr_command_token(&capture.command) {
            return Err(FixtureError::CandidateOracleForbidden {
                fixture_id: fixture_id.into(),
                field: "command".into(),
                token,
            });
        }
        Ok(())
    }
}

fn verify_digests(
    entry: &ManifestEntry,
    fixture_dir: &Path,
    data_path: &Path,
    expected_path: &Path,
    capture: &CaptureRecord,
) -> Result<(), FixtureError> {
    #[cfg(feature = "mut-fix-skip-digest")]
    {
        let _ = (fixture_dir, data_path, expected_path, capture);
        MUTANT_SKIP_DIGEST_ACTIVATED.store(true, Ordering::SeqCst);
        eprintln!("MUTANT_ACTIVATED: mut-fix-skip-digest fixture={}", entry.id);
        Ok(())
    }

    #[cfg(not(feature = "mut-fix-skip-digest"))]
    {
        if !is_hex_blake3(&entry.digest) {
            return Err(schema_err(format!(
                "manifest digest for `{}` is not 64-char lowercase hex",
                entry.id
            )));
        }
        for (field, path, expected) in [
            ("inputs_digest", data_path, &capture.inputs_digest),
            ("outputs_digest", expected_path, &capture.outputs_digest),
        ] {
            let actual = compute_file_digest(path)?;
            if &actual != expected {
                return Err(FixtureError::CaptureDigestMismatch {
                    fixture_id: entry.id.clone(),
                    field: field.into(),
                    expected: expected.clone(),
                    actual,
                });
            }
        }
        let actual_dir = compute_fixture_dir_digest(fixture_dir)?;
        if actual_dir != entry.digest {
            return Err(FixtureError::DigestMismatch {
                fixture_id: entry.id.clone(),
                expected: entry.digest.clone(),
                actual: actual_dir,
            });
        }
        Ok(())
    }
}

fn is_hex_blake3(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(not(feature = "mut-fix-oracle-frr"))]
fn is_frr_candidate_name(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    let trimmed = lower.strip_suffix(".exe").unwrap_or(&lower);
    trimmed == "frr"
        || trimmed == "frrd"
        || trimmed.starts_with("frr-")
        || trimmed.starts_with("frr_")
}

#[cfg(not(feature = "mut-fix-oracle-frr"))]
fn find_forbidden_frr_token(text: &str) -> Option<String> {
    text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '/' | '\\' | ':' | '=' | ',' | ';' | '(' | ')' | '\'' | '"'
            )
    })
    .find(|raw| !raw.is_empty() && is_frr_candidate_name(raw))
    .map(str::to_owned)
}

#[cfg(not(feature = "mut-fix-oracle-frr"))]
fn find_forbidden_frr_command_token(command: &str) -> Option<String> {
    let mut prev_sel = false;
    fn base(s: &str) -> &str {
        s.rsplit(['/', '\\']).next().unwrap_or(s)
    }
    for raw in command.split(|c: char| {
        c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '`' | '<' | '>')
    }) {
        let tok = raw.trim_matches(['\'', '"']);
        if tok.is_empty() {
            continue;
        }
        if let Some((flag, val)) = tok.split_once('=') {
            let b = base(val);
            if matches!(flag, "-p" | "--package" | "--bin" | "--manifest-path")
                && (is_frr_candidate_name(val) || is_frr_candidate_name(b))
            {
                return Some(val.into());
            }
            if is_frr_candidate_name(b) {
                return Some(b.into());
            }
        }
        let b = base(tok);
        if is_frr_candidate_name(b) {
            return Some(b.into());
        }
        if prev_sel && is_frr_candidate_name(tok) {
            return Some(tok.into());
        }
        prev_sel = matches!(tok, "-p" | "--package" | "--bin" | "--manifest-path");
    }
    None
}

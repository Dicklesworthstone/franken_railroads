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
            Self::Io { path, detail } => write!(f, "fixture I/O error at {path}: {detail}"),
            Self::Parse { path, detail } => {
                write!(f, "fixture TOML parse error at {path}: {detail}")
            }
            Self::ManifestSchema { detail } => write!(f, "invalid fixture manifest: {detail}"),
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
            Self::MissingFile { fixture_id, file } => {
                write!(f, "fixture {fixture_id} is missing required file {file}")
            }
            Self::MetadataMismatch { fixture_id, detail } => {
                write!(f, "fixture {fixture_id} metadata mismatch: {detail}")
            }
            Self::DigestMismatch {
                fixture_id,
                expected,
                actual,
            } => write!(
                f,
                "fixture {fixture_id} digest mismatch: manifest {expected} != actual {actual}"
            ),
            Self::CaptureDigestMismatch {
                fixture_id,
                field,
                expected,
                actual,
            } => write!(
                f,
                "fixture {fixture_id} capture.{field} mismatch: recorded {expected} != actual {actual}"
            ),
            Self::EmptyExpectedOutcome { fixture_id, detail } => {
                write!(
                    f,
                    "fixture {fixture_id} has empty expected outcome: {detail}"
                )
            }
            Self::MissingConsumers { fixture_id, detail } => {
                write!(f, "fixture {fixture_id} has invalid consumers: {detail}")
            }
            Self::InvalidCaptureRecord {
                fixture_id,
                field,
                detail,
            } => write!(f, "fixture {fixture_id} invalid capture.{field}: {detail}"),
            Self::CandidateOracleForbidden {
                fixture_id,
                field,
                token,
            } => write!(
                f,
                "fixture {fixture_id} capture.{field} names candidate frr binary/crate `{token}` (GATE-HARN-5)"
            ),
            Self::InvalidPendingMarker { fixture_id, detail } => {
                write!(
                    f,
                    "fixture {fixture_id} invalid pending_data marker: {detail}"
                )
            }
            Self::InvalidDrNaming { fixture_id, detail } => {
                write!(
                    f,
                    "fixture {fixture_id} violates DR suite naming (§39.5): {detail}"
                )
            }
            Self::PlantedErrorModified { fixture_id, detail } => {
                write!(
                    f,
                    "fixture {fixture_id} planted-error invariant broken: {detail}"
                )
            }
        }
    }
}

impl std::error::Error for FixtureError {}

/// Compute the 64-char lowercase hex BLAKE3 digest of a single file.
pub fn compute_file_digest(path: &Path) -> Result<String, FixtureError> {
    let bytes = fs::read(path).map_err(|err| FixtureError::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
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
    let read_dir = fs::read_dir(current).map_err(|err| FixtureError::Io {
        path: current.display().to_string(),
        detail: err.to_string(),
    })?;
    let mut paths = Vec::new();
    for entry_res in read_dir {
        let entry = entry_res.map_err(|err| FixtureError::Io {
            path: current.display().to_string(),
            detail: err.to_string(),
        })?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        let file_type = fs::symlink_metadata(&path)
            .map_err(|err| FixtureError::Io {
                path: path.display().to_string(),
                detail: err.to_string(),
            })?
            .file_type();
        if file_type.is_dir() {
            collect_files_recursive(root, &path, out)?;
        } else if file_type.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|err| FixtureError::Io {
                    path: path.display().to_string(),
                    detail: err.to_string(),
                })?
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let bytes = fs::read(&path).map_err(|err| FixtureError::Io {
                path: path.display().to_string(),
                detail: err.to_string(),
            })?;
            out.insert(rel, bytes);
        } else {
            return Err(FixtureError::Io {
                path: path.display().to_string(),
                detail: "non-regular file (such as symlink) forbidden in permanent fixtures"
                    .to_string(),
            });
        }
    }
    Ok(())
}

/// Load and parse `MANIFEST.toml` under `root`.
pub fn load_manifest(root: &Path) -> Result<(Manifest, String), FixtureError> {
    let manifest_path = root.join("MANIFEST.toml");
    let raw = fs::read_to_string(&manifest_path).map_err(|err| FixtureError::Io {
        path: manifest_path.display().to_string(),
        detail: err.to_string(),
    })?;
    let manifest_digest = blake3::hash(raw.as_bytes()).to_hex().to_string();
    let manifest: Manifest = toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: manifest_path.display().to_string(),
        detail: err.to_string(),
    })?;
    Ok((manifest, manifest_digest))
}

/// Verify the entire `fixtures/permanent/` tree: manifest schema, completeness
/// against all 18 §39.5 core rows and DR suite cases 1-18, directory presence,
/// schemas, expected outcomes, consumers, §39.10 capture records, candidate
/// independence (GATE-HARN-5), and BLAKE3 digests.
pub fn verify_permanent_fixtures(root: &Path) -> Result<VerificationReport, FixtureError> {
    let (manifest, manifest_digest) = load_manifest(root)?;
    let mut assertions_executed: usize = 0;

    if manifest.schema_version != MANIFEST_SCHEMA_VERSION {
        return Err(FixtureError::ManifestSchema {
            detail: format!(
                "expected schema_version {MANIFEST_SCHEMA_VERSION}, found {}",
                manifest.schema_version
            ),
        });
    }
    if manifest.hash_algorithm != MANIFEST_HASH_ALGORITHM {
        return Err(FixtureError::ManifestSchema {
            detail: format!(
                "expected hash_algorithm `{MANIFEST_HASH_ALGORITHM}`, found `{}`",
                manifest.hash_algorithm
            ),
        });
    }
    if manifest.domain != DIR_DIGEST_DOMAIN {
        return Err(FixtureError::ManifestSchema {
            detail: format!(
                "expected domain `{DIR_DIGEST_DOMAIN}`, found `{}`",
                manifest.domain
            ),
        });
    }
    if manifest.manifest_plan_anchor.trim().is_empty() {
        return Err(FixtureError::ManifestSchema {
            detail: "manifest_plan_anchor must not be empty".to_string(),
        });
    }
    assertions_executed += 4;

    let mut seen_ids = BTreeSet::new();
    let mut seen_dr_cases = BTreeSet::new();
    for entry in &manifest.fixture {
        validate_safe_id(&entry.id)?;
        if !seen_ids.insert(entry.id.clone()) {
            return Err(FixtureError::DuplicateFixtureId {
                id: entry.id.clone(),
            });
        }
        validate_dr_naming(entry)?;
        if let Some(case_no) = entry.dr_case {
            seen_dr_cases.insert(case_no);
        }
        assertions_executed += 3;
    }

    for &required_id in &EXPECTED_CORE_FIXTURE_IDS {
        if !seen_ids.contains(required_id) {
            return Err(FixtureError::MissingRequiredFixture {
                id: required_id.to_string(),
            });
        }
        assertions_executed += 1;
    }
    for case_no in 1..=EXPECTED_DR_CASE_COUNT {
        let required_id = dr_suite_fixture_id(case_no);
        if !seen_ids.contains(&required_id) || !seen_dr_cases.contains(&case_no) {
            return Err(FixtureError::MissingRequiredFixture { id: required_id });
        }
        assertions_executed += 1;
    }

    // Reject untracked directories directly under `fixtures/permanent/`.
    let root_entries = fs::read_dir(root).map_err(|err| FixtureError::Io {
        path: root.display().to_string(),
        detail: err.to_string(),
    })?;
    let mut dir_names = Vec::new();
    for entry_res in root_entries {
        let entry = entry_res.map_err(|err| FixtureError::Io {
            path: root.display().to_string(),
            detail: err.to_string(),
        })?;
        let path = entry.path();
        if path.is_dir() {
            dir_names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    dir_names.sort();
    for name in dir_names {
        if !seen_ids.contains(&name) {
            return Err(FixtureError::UnexpectedDirectory { name });
        }
        assertions_executed += 1;
    }

    let mut fixtures = Vec::with_capacity(manifest.fixture.len());
    let mut complete_count = 0usize;
    let mut pending_data_count = 0usize;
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
    let fixture_dir = root.join(&entry.id);
    if !fixture_dir.is_dir() {
        return Err(FixtureError::MissingFixtureDir {
            id: entry.id.clone(),
        });
    }
    for &file in &REQUIRED_FIXTURE_FILES {
        if !fixture_dir.join(file).is_file() {
            return Err(FixtureError::MissingFile {
                fixture_id: entry.id.clone(),
                file: file.to_string(),
            });
        }
    }

    let data_path = fixture_dir.join("data.toml");
    let expected_path = fixture_dir.join("expected.toml");
    let consumers_path = fixture_dir.join("consumers.toml");
    let capture_path = fixture_dir.join("capture.toml");

    let data: FixtureData = parse_toml_file(&data_path)?;
    let expected: ExpectedOutcome = parse_expected_file(&entry.id, &expected_path)?;
    let consumers: Consumers = parse_toml_file(&consumers_path)?;
    let capture: CaptureRecord = parse_capture_file(&entry.id, &capture_path)?;

    validate_fixture_data(entry, &data)?;
    validate_expected_outcome(entry, &data, &expected)?;
    validate_consumers(entry, &consumers)?;
    validate_capture_record(&entry.id, &capture)?;
    verify_digests(entry, &fixture_dir, &data_path, &expected_path, &capture)?;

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
    let raw = fs::read_to_string(path).map_err(|err| FixtureError::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    })
}

fn parse_expected_file(fixture_id: &str, path: &Path) -> Result<ExpectedOutcome, FixtureError> {
    let raw = fs::read_to_string(path).map_err(|err| FixtureError::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    if raw.trim().is_empty() {
        return Err(FixtureError::EmptyExpectedOutcome {
            fixture_id: fixture_id.to_string(),
            detail: "expected.toml is empty".to_string(),
        });
    }
    let table: toml::Table = toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    if table.is_empty() {
        return Err(FixtureError::EmptyExpectedOutcome {
            fixture_id: fixture_id.to_string(),
            detail: "expected.toml contains no fields".to_string(),
        });
    }
    toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    })
}

fn parse_capture_file(fixture_id: &str, path: &Path) -> Result<CaptureRecord, FixtureError> {
    let raw = fs::read_to_string(path).map_err(|err| FixtureError::Io {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    let table: toml::Table = toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    })?;
    const REQUIRED_FIELDS: [&str; 10] = [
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
    for &field in &REQUIRED_FIELDS {
        if !table.contains_key(field) {
            return Err(FixtureError::InvalidCaptureRecord {
                fixture_id: fixture_id.to_string(),
                field: field.to_string(),
                detail: "required §39.10 capture field is missing".to_string(),
            });
        }
    }
    toml::from_str(&raw).map_err(|err| FixtureError::Parse {
        path: path.display().to_string(),
        detail: err.to_string(),
    })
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
        return Err(FixtureError::ManifestSchema {
            detail: format!("invalid fixture id `{id}` (expected lowercase ASCII slug)"),
        });
    }
    Ok(())
}

fn validate_dr_naming(entry: &ManifestEntry) -> Result<(), FixtureError> {
    let lower_id = entry.id.to_ascii_lowercase();
    let lower_name = entry.display_name.to_ascii_lowercase();
    if lower_id.contains("f-dr-") || lower_name.contains("f-dr-") {
        return Err(FixtureError::InvalidDrNaming {
            fixture_id: entry.id.clone(),
            detail: "minting an F-DR-* prefix is forbidden by §39.5".to_string(),
        });
    }
    match entry.suite {
        FixtureSuite::Core => {
            if entry.dr_case.is_some() {
                return Err(FixtureError::InvalidDrNaming {
                    fixture_id: entry.id.clone(),
                    detail: "core fixture must not set dr_case".to_string(),
                });
            }
        }
        FixtureSuite::DrSuite => {
            let Some(case_no) = entry.dr_case else {
                return Err(FixtureError::InvalidDrNaming {
                    fixture_id: entry.id.clone(),
                    detail: "dr_suite fixture must set dr_case in 1..=18".to_string(),
                });
            };
            if !(1..=EXPECTED_DR_CASE_COUNT).contains(&case_no) {
                return Err(FixtureError::InvalidDrNaming {
                    fixture_id: entry.id.clone(),
                    detail: format!(
                        "dr_case {case_no} is out of range 1..={EXPECTED_DR_CASE_COUNT}"
                    ),
                });
            }
            let expected_id = dr_suite_fixture_id(case_no);
            let expected_name = dr_suite_display_name(case_no);
            if entry.id != expected_id || entry.display_name != expected_name {
                return Err(FixtureError::InvalidDrNaming {
                    fixture_id: entry.id.clone(),
                    detail: format!(
                        "expected id `{expected_id}` and display_name `{expected_name}`, found `{}` / `{}`",
                        entry.id, entry.display_name
                    ),
                });
            }
        }
    }
    Ok(())
}

fn validate_fixture_data(entry: &ManifestEntry, data: &FixtureData) -> Result<(), FixtureError> {
    if data.fixture_id != entry.id {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: format!(
                "data.fixture_id `{}` != manifest `{}`",
                data.fixture_id, entry.id
            ),
        });
    }
    if data.display_name != entry.display_name {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: format!(
                "data.display_name `{}` != manifest `{}`",
                data.display_name, entry.display_name
            ),
        });
    }
    if data.suite != entry.suite
        || data.dr_case != entry.dr_case
        || data.plan_line != entry.plan_line
    {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: "data.toml suite/dr_case/plan_line disagrees with MANIFEST.toml".to_string(),
        });
    }
    if data.data_state != entry.data_state {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: "data.toml data_state disagrees with MANIFEST.toml".to_string(),
        });
    }
    if data.source.trim().is_empty() {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: "data.source must not be empty".to_string(),
        });
    }
    if data.inputs.is_empty() {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: "data.inputs table must not be empty".to_string(),
        });
    }
    match data.data_state {
        DataState::Complete => {
            if data.pending_data.is_some() || entry.pending_producing_bead.is_some() {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: "complete fixture must not carry a pending_data marker".to_string(),
                });
            }
        }
        DataState::PendingData => {
            let Some(marker) = &data.pending_data else {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: "pending_data fixture requires [pending_data] table".to_string(),
                });
            };
            let Some(manifest_bead) = &entry.pending_producing_bead else {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: "pending_data fixture requires manifest pending_producing_bead"
                        .to_string(),
                });
            };
            if !marker.producing_bead.starts_with("BD-") || marker.producing_bead.len() < 7 {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: format!(
                        "producing_bead `{}` must name a BD-xxxx bead",
                        marker.producing_bead
                    ),
                });
            }
            if &marker.producing_bead != manifest_bead {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: format!(
                        "data pending_data.producing_bead `{}` != manifest `{manifest_bead}`",
                        marker.producing_bead
                    ),
                });
            }
            if marker.reason.trim().is_empty() {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: "pending_data.reason must not be empty".to_string(),
                });
            }
            if marker.label != "HYPOTHESIS" {
                return Err(FixtureError::InvalidPendingMarker {
                    fixture_id: entry.id.clone(),
                    detail: format!(
                        "pending_data.label must be `HYPOTHESIS`, found `{}`",
                        marker.label
                    ),
                });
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
    if expected.summary.trim().is_empty() {
        return Err(FixtureError::EmptyExpectedOutcome {
            fixture_id: entry.id.clone(),
            detail: "expected.summary must not be empty".to_string(),
        });
    }
    if expected.must_happen.is_empty()
        || expected
            .must_happen
            .iter()
            .any(|item| item.trim().is_empty())
    {
        return Err(FixtureError::EmptyExpectedOutcome {
            fixture_id: entry.id.clone(),
            detail: "expected.must_happen must have at least one non-empty outcome".to_string(),
        });
    }
    if entry.suite == FixtureSuite::DrSuite {
        if expected
            .green_control
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(FixtureError::EmptyExpectedOutcome {
                fixture_id: entry.id.clone(),
                detail: "DR suite fixture requires a non-empty expected.green_control".to_string(),
            });
        }
        if expected.named_mutants.is_empty()
            || expected
                .named_mutants
                .iter()
                .any(|mutant| mutant.trim().is_empty())
        {
            return Err(FixtureError::EmptyExpectedOutcome {
                fixture_id: entry.id.clone(),
                detail: "DR suite fixture requires at least one non-empty expected.named_mutants"
                    .to_string(),
            });
        }
    }
    if entry.id == PLANTED_STALE_LEGAL_FIXTURE_ID {
        let planted_in_expected =
            expected.planted_error == Some(true) && expected.never_correct_in_place == Some(true);
        let planted_status_ok = data
            .inputs
            .get("planted_status")
            .and_then(toml::Value::as_str)
            == Some("InForce");
        let citation_ok = data
            .inputs
            .get("rule_citation")
            .and_then(toml::Value::as_str)
            == Some("49 CFR Part 1145");
        let planted_flag_ok = data
            .inputs
            .get("planted_error")
            .and_then(toml::Value::as_bool)
            == Some(true);
        if !(planted_in_expected && planted_status_ok && citation_ok && planted_flag_ok) {
            return Err(FixtureError::PlantedErrorModified {
                fixture_id: entry.id.clone(),
                detail: "Part 1145 stale-legal-status fixture must stay planted as InForce with planted_error = true".to_string(),
            });
        }
    }
    Ok(())
}

fn validate_consumers(entry: &ManifestEntry, consumers: &Consumers) -> Result<(), FixtureError> {
    if consumers.plan_line != entry.plan_line {
        return Err(FixtureError::MetadataMismatch {
            fixture_id: entry.id.clone(),
            detail: format!(
                "consumers.plan_line {} != manifest {}",
                consumers.plan_line, entry.plan_line
            ),
        });
    }
    if consumers.source.trim().is_empty() {
        return Err(FixtureError::MissingConsumers {
            fixture_id: entry.id.clone(),
            detail: "consumers.source must not be empty".to_string(),
        });
    }
    if consumers.proof_obligations.is_empty() && consumers.gates.is_empty() {
        return Err(FixtureError::MissingConsumers {
            fixture_id: entry.id.clone(),
            detail: "fixture must list at least one consuming PO or gate".to_string(),
        });
    }
    for list in [
        &consumers.proof_obligations,
        &consumers.gates,
        &consumers.kills,
        &consumers.tests,
        &consumers.owner_refs,
    ] {
        if list.iter().any(|s| s.trim().is_empty()) {
            return Err(FixtureError::MissingConsumers {
                fixture_id: entry.id.clone(),
                detail: "consumer lists must not contain empty strings".to_string(),
            });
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
    let fields = [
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
    ];
    for (field, value) in fields {
        if value.trim().is_empty() {
            return Err(FixtureError::InvalidCaptureRecord {
                fixture_id: fixture_id.to_string(),
                field: field.to_string(),
                detail: "must not be empty".to_string(),
            });
        }
    }
    for (field, digest) in [
        ("inputs_digest", capture.inputs_digest.as_str()),
        ("outputs_digest", capture.outputs_digest.as_str()),
    ] {
        if !is_hex_blake3(digest) {
            return Err(FixtureError::InvalidCaptureRecord {
                fixture_id: fixture_id.to_string(),
                field: field.to_string(),
                detail: "must be a 64-character lowercase hexadecimal BLAKE3 digest".to_string(),
            });
        }
    }
    if !is_valid_iso_date(&capture.date) {
        return Err(FixtureError::InvalidCaptureRecord {
            fixture_id: fixture_id.to_string(),
            field: "date".to_string(),
            detail: format!("expected YYYY-MM-DD date, found `{}`", capture.date),
        });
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
                fixture_id: fixture_id.to_string(),
                field: "oracle".to_string(),
                token,
            });
        }
        if let Some(token) = find_forbidden_frr_command_token(&capture.command) {
            return Err(FixtureError::CandidateOracleForbidden {
                fixture_id: fixture_id.to_string(),
                field: "command".to_string(),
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
            return Err(FixtureError::ManifestSchema {
                detail: format!(
                    "manifest digest for `{}` is not 64-char lowercase hex",
                    entry.id
                ),
            });
        }
        let actual_inputs = compute_file_digest(data_path)?;
        if actual_inputs != capture.inputs_digest {
            return Err(FixtureError::CaptureDigestMismatch {
                fixture_id: entry.id.clone(),
                field: "inputs_digest".to_string(),
                expected: capture.inputs_digest.clone(),
                actual: actual_inputs,
            });
        }
        let actual_outputs = compute_file_digest(expected_path)?;
        if actual_outputs != capture.outputs_digest {
            return Err(FixtureError::CaptureDigestMismatch {
                fixture_id: entry.id.clone(),
                field: "outputs_digest".to_string(),
                expected: capture.outputs_digest.clone(),
                actual: actual_outputs,
            });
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

fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(idx, b)| idx == 4 || idx == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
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
    for raw in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '/' | '\\' | ':' | '=' | ',' | ';' | '(' | ')' | '\'' | '"'
            )
    }) {
        if !raw.is_empty() && is_frr_candidate_name(raw) {
            return Some(raw.to_string());
        }
    }
    None
}

#[cfg(not(feature = "mut-fix-oracle-frr"))]
fn find_forbidden_frr_command_token(command: &str) -> Option<String> {
    let mut prev_selects_target = false;
    for raw in command.split(|c: char| {
        c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '`' | '<' | '>')
    }) {
        let token = raw.trim_matches(['\'', '"']);
        if token.is_empty() {
            continue;
        }
        // Check flag=value forms such as `--bin=frr` or `--package=frr-kernel`.
        if let Some((flag, value)) = token.split_once('=') {
            let basename = value.rsplit(['/', '\\']).next().unwrap_or(value);
            if matches!(flag, "-p" | "--package" | "--bin" | "--manifest-path")
                && (is_frr_candidate_name(value) || is_frr_candidate_name(basename))
            {
                return Some(value.to_string());
            }
            if is_frr_candidate_name(basename) {
                return Some(basename.to_string());
            }
        }
        let basename = token.rsplit(['/', '\\']).next().unwrap_or(token);
        if is_frr_candidate_name(basename) {
            return Some(basename.to_string());
        }
        if prev_selects_target && is_frr_candidate_name(token) {
            return Some(token.to_string());
        }
        prev_selects_target = matches!(token, "-p" | "--package" | "--bin" | "--manifest-path");
    }
    None
}

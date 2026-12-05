//! The licence-position registry and the policy-matrix seed (BD-0064; plan §28.10, §29.4, §37.3; OD-01,
//! OD-02, OD-03): their parsing, validation (shared by `xtask registry-check` and `frr doctor`), the
//! licence resolution contract, and the seed's cell lookup.
//!
//! Resolution is per requested use (exact provider, operation, executor, recipient and use basis), never
//! per provider name; `blocked`, `undecided` or a missing row resolves to RC-306 before any byte is sent;
//! `internal-only` confers no publication right; owner use never satisfies third-party reliance (MF-12).
//! The matrix seed is the generator input BD-0122 compiles into `frr-authz::matrix` at M1; until that crate
//! exists this module is its validator (HYPOTHESIS home). Pure: the callers read the files.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::Digest;
use frr_core::refusal::RefusalCode;
use serde::{Deserialize, Serialize};

/// RC-306: blocked provider lane, or the requested use is missing or undecided (OD-01).
pub const RC_LANE_BLOCKED: u16 = 306;
/// RC-307: a movement or safety payload offered as an effect.
pub const RC_OFFERED_AS_EFFECT: u16 = 307;
/// RC-308: the matrix cell refuses this release type.
pub const RC_CELL_REFUSES: u16 = 308;

/// One finding against a registry file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct SeedViolation {
    pub rule: &'static str,
    /// The row (1-based) the finding names, if any.
    pub row: Option<usize>,
    pub detail: String,
}

/// Every rule this module reports, as `xtask registry-check` lists them.
pub const RULES: [&str; 7] = [
    "licence_positions_schema",
    "licence_positions_unique_scope",
    "policy_matrix_schema",
    "policy_matrix_decision",
    "policy_matrix_cell_count",
    "policy_matrix_envelope",
    "policy_matrix_od03",
];

fn v(rule: &'static str, row: Option<usize>, detail: impl Into<String>) -> SeedViolation {
    SeedViolation {
        rule,
        row,
        detail: detail.into(),
    }
}

// ---------- licence positions ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    Permitted,
    InternalOnly,
    Undecided,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Brief,
    SoftwareExecution,
    BenchmarkParticipation,
    ArtifactExport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UseBasis {
    OwnerUse,
    ThirdPartyReliance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicationScope {
    Internal,
    Published,
}

/// One position: a provider lane's standing for one exact use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicenceRow {
    /// The `ProviderLaneId` number (frr-core).
    pub lane: u32,
    pub provider: String,
    pub position: Position,
    pub adr_ref: String,
    pub operating_party: String,
    /// The provider's relationship to a Restricted Party under the asupersync rider ("none" when no
    /// relationship is recorded).
    pub restricted_party_relationship: String,
    pub covered_artifacts: String,
    pub operation: Operation,
    pub executor: String,
    pub recipient: String,
    pub payload_scope: String,
    pub publication_scope: PublicationScope,
    pub reviewed_decision: String,
    /// The written-permission reference where the rider requires one.
    #[serde(default)]
    pub written_permission_ref: Option<String>,
    pub use_basis: UseBasis,
}

impl LicenceRow {
    pub fn restricted(&self) -> bool {
        self.restricted_party_relationship != "none"
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicenceRegistry {
    pub schema_version: u32,
    #[serde(default)]
    pub row: Vec<LicenceRow>,
}

/// Parse `registries/licence_positions.toml`; an unknown position or missing field fails here.
pub fn parse_licence(text: &str) -> Result<LicenceRegistry, SeedViolation> {
    toml::from_str(text).map_err(|e| {
        // Name the first row whose position is not a legal one, so a reader sees which position failed.
        let bad = toml::from_str::<toml::Table>(text).ok().and_then(|t| {
            t.get("row")?
                .as_array()?
                .iter()
                .enumerate()
                .find_map(|(i, r)| {
                    let p = r.get("position")?.as_str()?;
                    (!POSITIONS.contains(&p)).then(|| (i + 1, p.to_owned()))
                })
        });
        match bad {
            Some((n, p)) => v(
                "licence_positions_schema",
                Some(n),
                format!("unknown position `{p}` (expected one of {POSITIONS:?})"),
            ),
            None => v("licence_positions_schema", None, e.to_string()),
        }
    })
}

/// The legal position strings.
pub const POSITIONS: [&str; 4] = ["permitted", "internal-only", "undecided", "blocked"];

/// One exact use: provider, operation, executor, recipient and use basis.
type ScopeKey = (String, Operation, String, String, UseBasis);

/// The registry's rules beyond parsing: schema version, non-empty scope fields, one position per exact
/// scope.
pub fn validate_licence(reg: &LicenceRegistry) -> Vec<SeedViolation> {
    let mut out = Vec::new();
    if reg.schema_version != 1 {
        out.push(v(
            "licence_positions_schema",
            None,
            format!("schema_version {} (expected 1)", reg.schema_version),
        ));
    }
    let mut seen: BTreeMap<ScopeKey, (usize, Position)> = BTreeMap::new();
    for (i, r) in reg.row.iter().enumerate() {
        let n = Some(i + 1);
        for (name, val) in [
            ("provider", &r.provider),
            ("adr_ref", &r.adr_ref),
            ("operating_party", &r.operating_party),
            (
                "restricted_party_relationship",
                &r.restricted_party_relationship,
            ),
            ("covered_artifacts", &r.covered_artifacts),
            ("executor", &r.executor),
            ("recipient", &r.recipient),
            ("payload_scope", &r.payload_scope),
            ("reviewed_decision", &r.reviewed_decision),
        ] {
            if val.trim().is_empty() {
                out.push(v("licence_positions_schema", n, format!("empty `{name}`")));
            }
        }
        let key = (
            r.provider.clone(),
            r.operation,
            r.executor.clone(),
            r.recipient.clone(),
            r.use_basis,
        );
        match seen.get(&key) {
            Some((first, p)) if *p != r.position => out.push(v(
                "licence_positions_unique_scope",
                n,
                format!(
                    "row {} and row {} give different positions for the same exact use",
                    first,
                    i + 1
                ),
            )),
            Some(_) => {}
            None => {
                seen.insert(key, (i + 1, r.position));
            }
        }
    }
    out
}

/// A requested use (§37.3): dependency or lift, principal, executor or processor, payload, proposed use
/// and publication scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UseRequest {
    pub provider: String,
    pub operation: Operation,
    pub executor: String,
    pub recipient: String,
    pub use_basis: UseBasis,
    pub publication_scope: PublicationScope,
    /// The use executes covered software (benchmark participation by a Restricted Party needs the
    /// written-permission reference).
    #[serde(default)]
    pub executes_covered_software: bool,
}

/// The resolution of a requested use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Permit,
    PermitInternalOnly,
    /// RC-306, before any world is opened or any byte sent.
    Refuse(u16),
}

/// Resolve a requested use against the registry (`None`: the registry is missing).
pub fn resolve(reg: Option<&LicenceRegistry>, req: &UseRequest) -> Resolution {
    let refuse = Resolution::Refuse(RC_LANE_BLOCKED);
    let Some(reg) = reg else {
        if cfg!(feature = "mut-licence-missing-permit") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-licence-missing-permit (missing registry treated as empty-permit)"
            );
            return Resolution::Permit;
        }
        return refuse;
    };
    let row = if cfg!(feature = "mut-licence-provider-only") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-licence-provider-only (resolution keyed by provider name only)"
        );
        reg.row.iter().find(|r| r.provider == req.provider)
    } else {
        reg.row.iter().find(|r| {
            r.provider == req.provider
                && r.operation == req.operation
                && r.executor == req.executor
                && r.recipient == req.recipient
                && r.use_basis == req.use_basis
        })
    };
    let Some(row) = row else { return refuse };
    let position = if row.position == Position::Undecided
        && cfg!(feature = "mut-licence-undecided-internal")
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-licence-undecided-internal (undecided treated as internal-only)"
        );
        Position::InternalOnly
    } else {
        row.position
    };
    match position {
        Position::Blocked | Position::Undecided => refuse,
        Position::InternalOnly => {
            if req.publication_scope == PublicationScope::Published {
                if cfg!(feature = "mut-licence-internal-publish") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-licence-internal-publish (internal-only treated as permitted for publication)"
                    );
                    return Resolution::Permit;
                }
                return refuse;
            }
            Resolution::PermitInternalOnly
        }
        Position::Permitted => {
            let needs_permission = row.restricted()
                && req.operation == Operation::BenchmarkParticipation
                && req.executes_covered_software;
            if needs_permission
                && row
                    .written_permission_ref
                    .as_deref()
                    .is_none_or(str::is_empty)
            {
                return refuse;
            }
            Resolution::Permit
        }
    }
}

/// The outbound-transfer guard: the payload reaches the sink only when the use resolves to a permit, so a
/// refused route receives zero bytes.
pub fn send_if_permitted(
    reg: Option<&LicenceRegistry>,
    req: &UseRequest,
    payload: &[u8],
    sink: &mut Vec<u8>,
) -> Resolution {
    let r = resolve(reg, req);
    if !matches!(r, Resolution::Refuse(_)) {
        sink.extend_from_slice(payload);
    }
    r
}

/// The known-answer table (`fixtures/registries/licence_resolution.toml`) that BD-0137's session-start and
/// outbound-transfer checks run unchanged: its own rows, and cases with their expected resolutions.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionFixture {
    pub schema_version: u32,
    #[serde(default)]
    pub row: Vec<LicenceRow>,
    pub case: Vec<ResolutionCase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionCase {
    pub name: String,
    /// `false`: the case runs with no registry at all.
    #[serde(default = "yes")]
    pub registry_present: bool,
    pub expected: Resolution,
    pub request: UseRequest,
}

fn yes() -> bool {
    true
}

/// One case's outcome: what it resolved to and how many payload bytes reached the sink.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CaseOutcome {
    pub name: String,
    pub expected: Resolution,
    pub got: Resolution,
    pub bytes_sent: usize,
}

impl CaseOutcome {
    /// A case passes when it resolves as expected and a refusal sent nothing.
    pub fn ok(&self) -> bool {
        self.got == self.expected
            && (!matches!(self.got, Resolution::Refuse(_)) || self.bytes_sent == 0)
    }
}

/// Run every case of the table through the guard.
pub fn run_fixture(f: &ResolutionFixture) -> Vec<CaseOutcome> {
    let reg = LicenceRegistry {
        schema_version: f.schema_version,
        row: f.row.clone(),
    };
    f.case
        .iter()
        .map(|c| {
            let mut sink = Vec::new();
            let got = send_if_permitted(
                c.registry_present.then_some(&reg),
                &c.request,
                b"observation",
                &mut sink,
            );
            CaseOutcome {
                name: c.name.clone(),
                expected: c.expected,
                got,
                bytes_sent: sink.len(),
            }
        })
        .collect()
}

// ---------- the policy matrix seed ----------

pub const MODES: [&str; 5] = ["sim", "replay", "shadow", "recommend", "delegated"];
pub const RUNGS: [&str; 6] = ["R0", "R1", "R2", "R3", "R4", "R5"];
pub const SLOTS: [&str; 8] = [
    "EC-0",
    "EC-1",
    "EC-2",
    "EC-3",
    "EC-4s",
    "EC-4 other",
    "EC-5 slot",
    "EC-6",
];
/// SimApply, Advice, ShadowLog, Draft, HumanApproval, Standing.
pub const RELEASES: [&str; 6] = ["S", "A", "L", "D", "H", "T"];
pub const CELLS: usize = MODES.len() * RUNGS.len() * SLOTS.len() * RELEASES.len();

/// One cell's decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Admitted, with its requirement note ("" when none).
    Admit(String),
    Refuse(u16),
}

fn parse_decision(s: &str) -> Option<Decision> {
    if s == "admit" {
        return Some(Decision::Admit(String::new()));
    }
    if let Some(req) = s.strip_prefix("admit:") {
        return Some(Decision::Admit(req.to_owned()));
    }
    let code: u16 = s.strip_prefix("refuse:RC-")?.parse().ok()?;
    RefusalCode::from_registered(code).map(|_| Decision::Refuse(code))
}

/// One (mode, rung, slot) row with its six release-type cells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellRow {
    pub mode: String,
    pub rung: String,
    pub slot: String,
    #[serde(rename = "S", default, skip_serializing_if = "Option::is_none")]
    pub s: Option<String>,
    #[serde(rename = "A", default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    #[serde(rename = "L", default, skip_serializing_if = "Option::is_none")]
    pub l: Option<String>,
    #[serde(rename = "D", default, skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    #[serde(rename = "H", default, skip_serializing_if = "Option::is_none")]
    pub h: Option<String>,
    #[serde(rename = "T", default, skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
}

impl CellRow {
    /// The cell for one release type (`None`: the cell is missing from the row).
    pub fn release(&self, r: &str) -> Option<&str> {
        match r {
            "S" => self.s.as_deref(),
            "A" => self.a.as_deref(),
            "L" => self.l.as_deref(),
            "D" => self.d.as_deref(),
            "H" => self.h.as_deref(),
            _ => self.t.as_deref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeskCeiling {
    pub desk: String,
    pub classes: String,
    pub rung: String,
    pub release: String,
    pub raise: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Od03Policy {
    pub adr_ref: String,
    pub bounded_exposure_model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixSeed {
    pub schema_version: u32,
    pub envelope_real: String,
    /// The OD-02 ADR that justifies an `envelope_real` other than R3.
    #[serde(default)]
    pub envelope_adr_ref: Option<String>,
    #[serde(default)]
    pub od03: Option<Od03Policy>,
    pub ec4_subset: Vec<String>,
    /// Operation-manifest rows; empty-but-closed at M0 (BD-0122 adds them).
    #[serde(default)]
    pub operations: Vec<BTreeMap<String, String>>,
    #[serde(default)]
    pub desk: Vec<DeskCeiling>,
    #[serde(default)]
    pub cell: Vec<CellRow>,
}

pub fn parse_matrix(text: &str) -> Result<MatrixSeed, SeedViolation> {
    toml::from_str(text).map_err(|e| v("policy_matrix_schema", None, e.to_string()))
}

/// The seed's rules: every one of the 1,440 cells exactly once with a legal decision; the envelope and
/// OD-03 conditions.
pub fn validate_matrix(m: &MatrixSeed) -> Vec<SeedViolation> {
    let mut out = Vec::new();
    if m.schema_version != 1 {
        out.push(v(
            "policy_matrix_schema",
            None,
            format!("schema_version {} (expected 1)", m.schema_version),
        ));
    }
    let mut cells = BTreeSet::new();
    for (i, r) in m.cell.iter().enumerate() {
        let n = Some(i + 1);
        if !MODES.contains(&r.mode.as_str())
            || !RUNGS.contains(&r.rung.as_str())
            || !SLOTS.contains(&r.slot.as_str())
        {
            out.push(v(
                "policy_matrix_schema",
                n,
                format!("unknown coordinate ({}, {}, {})", r.mode, r.rung, r.slot),
            ));
            continue;
        }
        for rel in RELEASES {
            let Some(cell) = r.release(rel) else { continue };
            if parse_decision(cell).is_none() {
                out.push(v(
                    "policy_matrix_decision",
                    n,
                    format!("{rel} = {cell:?} is neither admit nor a registered refusal"),
                ));
            }
            if !cells.insert((r.mode.clone(), r.rung.clone(), r.slot.clone(), rel)) {
                out.push(v(
                    "policy_matrix_cell_count",
                    n,
                    format!("duplicate cell ({}, {}, {}, {rel})", r.mode, r.rung, r.slot),
                ));
            }
        }
    }
    if cells.len() != CELLS {
        out.push(v(
            "policy_matrix_cell_count",
            None,
            format!("{} cells (expected {CELLS})", cells.len()),
        ));
    }
    if !RUNGS.contains(&m.envelope_real.as_str()) {
        out.push(v(
            "policy_matrix_envelope",
            None,
            format!("envelope_real {:?} is not a rung", m.envelope_real),
        ));
    } else if m.envelope_real != "R3"
        && !m
            .envelope_adr_ref
            .as_deref()
            .is_some_and(|a| a.contains("OD-02"))
    {
        out.push(v(
            "policy_matrix_envelope",
            None,
            format!(
                "envelope_real {} differs from R3 without an OD-02 adr_ref",
                m.envelope_real
            ),
        ));
    }
    if let Some(od) = &m.od03
        && (!od.adr_ref.contains("OD-03") || od.bounded_exposure_model.trim().is_empty())
    {
        out.push(v(
            "policy_matrix_od03",
            None,
            "od03 needs an OD-03 adr_ref and a BoundedExposureModel reference",
        ));
    }
    out
}

/// The decision of one cell (`None` when the coordinate is unknown or missing).
pub fn decision(
    m: &MatrixSeed,
    mode: &str,
    rung: &str,
    slot: &str,
    release: &str,
) -> Option<Decision> {
    m.cell
        .iter()
        .find(|r| r.mode == mode && r.rung == rung && r.slot == slot)
        .and_then(|r| r.release(release))
        .and_then(parse_decision)
}

/// The canonical digest of a parsed seed or registry (its re-serialization, so formatting and comments
/// do not change it).
pub fn canonical_digest<T: Serialize>(value: &T) -> String {
    Digest::hash(toml::to_string(value).unwrap_or_default().as_bytes()).to_string()
}

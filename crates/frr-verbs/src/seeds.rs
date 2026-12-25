//! The licence-position registry and the policy-matrix seed (BD-0064; plan §28.10, §29.4, §37.3; OD-01,
//! OD-02, OD-03): their parsing, validation (shared by `xtask registry-check` and `frr doctor`), the
//! licence resolution contract, and the seed's cell lookup.
//!
//! Resolution is per requested use (exact provider, operation, executor, recipient and use basis), never
//! per provider name; `blocked`, `undecided` or a missing row resolves to RC-306 before any byte is sent;
//! `internal-only` confers no publication right; owner use never satisfies third-party reliance (MF-12).
//! The pure matrix loader, its diagnostics and the operation grammar live
//! together in frr-authz. Both the doctor and the generator use that loader.

use std::collections::BTreeMap;

use frr_core::digest::Digest;
use serde::{Deserialize, Serialize};

/// RC-306: blocked provider lane, or the requested use is missing or undecided (OD-01).
pub const RC_LANE_BLOCKED: u16 = 306;
/// RC-307: a movement or safety payload offered as an effect.
pub const RC_OFFERED_AS_EFFECT: u16 = 307;
/// RC-308: the matrix cell refuses this release type.
pub const RC_CELL_REFUSES: u16 = 308;

pub use frr_authz::source::{
    CELLS, CellRow, DeskCeiling, MODES, MatrixSeed, Od03Policy, OperationSeed, RELEASES, RUNGS,
    SLOTS, SeedDecision as Decision, SeedViolation, decision, parse_matrix, validate_matrix,
};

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

    fn scope_fields(&self) -> [(&'static str, &str); 9] {
        [
            ("provider", &self.provider),
            ("adr_ref", &self.adr_ref),
            ("operating_party", &self.operating_party),
            (
                "restricted_party_relationship",
                &self.restricted_party_relationship,
            ),
            ("covered_artifacts", &self.covered_artifacts),
            ("executor", &self.executor),
            ("recipient", &self.recipient),
            ("payload_scope", &self.payload_scope),
            ("reviewed_decision", &self.reviewed_decision),
        ]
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
    let mut seen: BTreeMap<ScopeKey, (usize, &LicenceRow)> = BTreeMap::new();
    for (i, r) in reg.row.iter().enumerate() {
        let n = Some(i + 1);
        for (name, val) in r.scope_fields() {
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
            Some((first, prior)) if *prior != r => out.push(v(
                "licence_positions_unique_scope",
                n,
                format!(
                    "row {} and row {} give different positions or terms for the same exact use",
                    first,
                    i + 1
                ),
            )),
            Some(_) => {}
            None => {
                seen.insert(key, (i + 1, r));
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
    if reg.schema_version != 1 {
        return refuse;
    }
    let row = if cfg!(feature = "mut-licence-provider-only") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-licence-provider-only (resolution keyed by provider name only)"
        );
        reg.row.iter().find(|r| r.provider == req.provider)
    } else {
        let mut matched = reg.row.iter().filter(|r| {
            r.provider == req.provider
                && r.operation == req.operation
                && r.executor == req.executor
                && r.recipient == req.recipient
                && r.use_basis == req.use_basis
        });
        let first = matched.next();
        if matched.any(|row| Some(row) != first) {
            return refuse;
        }
        first
    };
    let Some(row) = row else { return refuse };
    // This function is also used directly on typed rows. It must not
    // presume the caller ran the registry-file validator first.
    if row
        .scope_fields()
        .iter()
        .any(|(_, value)| value.trim().is_empty())
    {
        return refuse;
    }
    // An internal-only execution is still an execution. Apply the written
    // permission check before either kind of permit and reject blank evidence.
    if row.restricted()
        && (req.executes_covered_software || req.operation == Operation::SoftwareExecution)
        && row
            .written_permission_ref
            .as_deref()
            .is_none_or(|r| r.trim().is_empty())
    {
        return refuse;
    }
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
        Position::Permitted
            if req.publication_scope == PublicationScope::Published
                && row.publication_scope != PublicationScope::Published =>
        {
            refuse
        }
        Position::Permitted => Resolution::Permit,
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

/// The canonical digest of a parsed seed or registry (its re-serialization, so formatting and comments
/// do not change it).
pub fn canonical_digest<T: Serialize>(value: &T) -> String {
    Digest::hash(toml::to_string(value).unwrap_or_default().as_bytes()).to_string()
}

/// Metadata embedded with the same revision of the authority table. Expose
/// the same tool annotations to Cab and future MCP adapters. A missing
/// binding never yields a tool-specific grant.
pub fn authority_catalogue() -> Result<&'static serde_json::Value, &'static str> {
    static TOOLS: std::sync::OnceLock<Result<serde_json::Value, &'static str>> =
        std::sync::OnceLock::new();
    TOOLS
        .get_or_init(|| {
            let policy = frr_authz::PolicyMatrix::installed()?.policy();
            let catalog: serde_json::Value =
                serde_json::from_str(include_str!("../../frr-authz/generated/mcp-help.json"))
                    .map_err(|_| "invalid generated authority annotations")?;
            if catalog["matrix"] != policy.digest.to_string()
                || catalog["schema"] != "frr-authz-tools/1"
                || catalog["tools"]
                    .as_array()
                    .is_none_or(|t| t.len() != policy.operations.rows.len())
            {
                return Err("authority annotations do not match installed policy");
            }
            Ok(catalog)
        })
        .as_ref()
        .map_err(|s| *s)
}

/// Render only explicitly bound operations. No implicit association by
/// similar names, schema prefixes or an argument supplied at the CLI.
pub fn authority_help(verb: &crate::Verb) -> String {
    let catalog = match authority_catalogue() {
        Ok(catalog) => catalog,
        Err(reason) => return format!("Policy unavailable ({reason}). No authority granted."),
    };
    let tools = catalog["tools"]
        .as_array()
        .expect("validated authority catalogue");
    let mut lines = vec![];
    for row in &verb.matrix_rows {
        let Some(line) = tools
            .iter()
            .find(|t| t["schema"] == row.0)
            .and_then(|t| t["help"].as_str())
        else {
            return format!("Unknown policy row {}. No authority granted.", row.0);
        };
        lines.push(line);
    }
    if lines.is_empty() {
        let ceiling = catalog["envelope_real"]
            .as_str()
            .expect("generated real target ceiling");
        format!(
            "No operation is bound to this verb. The real target ceiling is {ceiling}. See frr robot-docs --section matrix."
        )
    } else {
        lines.join("\n")
    }
}

//! `registries/verbs.toml`: the §31.12 `Verb` rows, their loader and validator, name rendering,
//! and the consolidation map (old spellings folded into a registered verb's flag or op; never
//! dispatched).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use frr_core::digest::Digest;
use frr_core::ids::{EstimatorDigest, Mode, SchemaId, TokenBudget};
use frr_core::refusal::RcCode;
use serde::Deserialize;

/// `cluster.verb`; the CLI renders `frr cluster verb`, MCP the tool `cluster_verb`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VerbName(pub String);

/// An MCP tool cluster, at most seven verbs (A-CAB-3). Opaque newtype (HYPOTHESIS shape).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClusterId(pub String);

/// An access-class wall. Opaque newtype (HYPOTHESIS shape).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WallId(pub String);

/// A §29.4 policy-matrix row. Opaque newtype (HYPOTHESIS shape).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatrixRowRef(pub String);

/// The fixture family an [`Example`] runs against. Opaque newtype (HYPOTHESIS shape).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldFamilyRef(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VerbKind {
    Read,
    Run,
    Prepare,
    Admin,
}

pub type ModeSet = BTreeSet<Mode>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceSet {
    pub cli: bool,
    pub mcp: bool,
    pub tui: bool,
    pub annex: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapsRequired(pub Vec<String>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdemRule {
    pub takes_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub fixture: WorldFamilyRef,
    pub request: Vec<u8>,
    pub golden: Digest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultProjection {
    Actor,
    Discovery,
    Evaluator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobRule {
    Inline,
    Job { retry_after_ms: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKind {
    Page,
    Report,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagingRule {
    pub cursor: CursorKind,
    pub limit_default: u32,
    pub limit_max: u32,
}

/// §31.12 verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verb {
    pub name: VerbName,
    pub cluster: ClusterId,
    pub kind: VerbKind,
    pub caps: CapsRequired,
    pub walls: Vec<WallId>,
    pub modes: ModeSet,
    pub matrix_rows: Vec<MatrixRowRef>,
    pub input: SchemaId,
    pub output: SchemaId,
    pub refusals: Vec<RcCode>,
    pub idem: IdemRule,
    pub budget: Option<TokenBudget>,
    pub examples: Vec<Example>,
    /// admin ∉ MCP.
    pub surfaces: SurfaceSet,
    pub projection: ResultProjection,
    pub paging: Option<PagingRule>,
    pub job: JobRule,
}

/// Per-row provenance (DESIGN, polish round 3), loaded beside each `Verb`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    pub origin: String,
    pub owner: String,
    pub label: Option<String>,
}

/// A subcommand: the tagged `op` field of the verb's input schema; never a registry name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Op {
    pub name: String,
    pub kind: VerbKind,
}

/// A declared `data` field of the verb's output, typed so no naked decision quantity can pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputField {
    pub name: String,
    pub ty: String,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

/// One registry row: the §31.12 `Verb` plus the fields this bead adds beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerbEntry {
    pub verb: Verb,
    pub event: SchemaId,
    /// Declared exit for each refusal code, checked against `registries/refusals.toml`.
    pub refusal_exits: Vec<(RcCode, u8)>,
    pub capability: Option<String>,
    pub provenance: Provenance,
    pub ops: Vec<Op>,
    pub flags: Vec<String>,
    pub forms: Vec<crate::grammar::Form>,
    pub(crate) v1_flags: Vec<String>,
    pub(crate) v1_takes_key: bool,
    pub(crate) v1_paging: Option<PagingRule>,
    pub output_fields: Vec<OutputField>,
    pub growable: bool,
    /// False for `release.*`, `authority.mint` and `delegation.*`: `frr` refuses them (RC-312).
    pub frr_handler: bool,
}

/// A requested spelling folded into a registered form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerbForm {
    pub verb: VerbName,
    pub flag: Option<String>,
    pub op: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consolidation {
    pub spelling: String,
    pub form: VerbForm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    pub verbs: Vec<VerbEntry>,
    pub consolidated: Vec<Consolidation>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegistryError {
    Malformed {
        row: String,
        detail: String,
    },
    DuplicateVerb {
        verb: String,
    },
    BadName {
        verb: String,
    },
    NotACabVerb {
        verb: String,
    },
    ClusterTooLarge {
        cluster: String,
        count: usize,
    },
    CliCollision {
        a: String,
        b: String,
        rendered: String,
    },
    McpCollision {
        a: String,
        b: String,
        rendered: String,
    },
    AdminInMcp {
        verb: String,
    },
    GrowableWithoutBudget {
        verb: String,
    },
    PagingWithoutLimits {
        verb: String,
    },
    UnregisteredRefusal {
        verb: String,
        code: u16,
    },
    RefusalExitMismatch {
        verb: String,
        code: u16,
        declared: u8,
        registered: u8,
    },
    UnknownCapability {
        verb: String,
        capability: String,
    },
    UnlabelledOwnerRow {
        verb: String,
    },
    SubcommandKindMismatch {
        verb: String,
        op: String,
    },
    DanglingConsolidation {
        spelling: String,
        target: String,
    },
    ConsolidationIsVerb {
        spelling: String,
    },
    ReleaseVerbInFrr {
        verb: String,
    },
    NakedQuantity {
        verb: String,
        field: String,
    },
}

impl RegistryError {
    /// The variant name, as reports and e2e predicates name it.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Malformed { .. } => "Malformed",
            Self::DuplicateVerb { .. } => "DuplicateVerb",
            Self::BadName { .. } => "BadName",
            Self::NotACabVerb { .. } => "NotACabVerb",
            Self::ClusterTooLarge { .. } => "ClusterTooLarge",
            Self::CliCollision { .. } => "CliCollision",
            Self::McpCollision { .. } => "McpCollision",
            Self::AdminInMcp { .. } => "AdminInMcp",
            Self::GrowableWithoutBudget { .. } => "GrowableWithoutBudget",
            Self::PagingWithoutLimits { .. } => "PagingWithoutLimits",
            Self::UnregisteredRefusal { .. } => "UnregisteredRefusal",
            Self::RefusalExitMismatch { .. } => "RefusalExitMismatch",
            Self::UnknownCapability { .. } => "UnknownCapability",
            Self::UnlabelledOwnerRow { .. } => "UnlabelledOwnerRow",
            Self::SubcommandKindMismatch { .. } => "SubcommandKindMismatch",
            Self::DanglingConsolidation { .. } => "DanglingConsolidation",
            Self::ConsolidationIsVerb { .. } => "ConsolidationIsVerb",
            Self::ReleaseVerbInFrr { .. } => "ReleaseVerbInFrr",
            Self::NakedQuantity { .. } => "NakedQuantity",
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RegistryError {}

/// Names that are delivery governance, never product verbs (OR2-13, OR4-07).
pub const NOT_CAB_VERBS: [&str; 2] = ["gate.eval", "src.kills.evaluate"];
/// The A-CAB-3 cluster size.
pub const MAX_CLUSTER: usize = 7;
/// Seed paging defaults (TARGET).
pub const LIMIT_DEFAULT: u32 = 50;
pub const LIMIT_MAX: u32 = 500;
/// RC-312: a release-path verb named in `frr`, which only `frr-release` serves.
pub const RC_RELEASE_ONLY: u16 = 312;

/// `frr cluster verb`.
pub fn cli_name(verb: &str) -> String {
    format!("frr {}", verb.replace('.', " "))
}

/// The MCP tool name: dots and hyphens become underscores.
pub fn mcp_tool_name(verb: &str) -> String {
    verb.replace(['.', '-'], "_")
}

/// The CLI rendering with `op` appended, as `frr src candidate admit`.
pub fn cli_name_with_op(verb: &str, op: &str) -> String {
    format!("{} {op}", cli_name(verb))
}

fn cli_key(verb: &str) -> String {
    cli_name(verb).replace('_', "-")
}

fn is_growable(e: &VerbEntry) -> bool {
    let n = e.verb.name.0.as_str();
    e.growable || n.ends_with(".list") || n == "desk.pending" || n == "run.until"
}

fn is_release_path(name: &str) -> bool {
    name.starts_with("release.") || name == "authority.mint" || name.starts_with("delegation.")
}

// ------------------------------------------------------------------ loader

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileRow {
    schema_version: u32,
    verb: Vec<Row>,
    #[serde(default)]
    consolidated: Vec<ConsolidatedRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    #[serde(default)]
    examples: Vec<ExampleRow>,
    cluster: String,
    kind: String,
    #[serde(default)]
    caps: Vec<String>,
    #[serde(default)]
    walls: Vec<String>,
    modes: Vec<String>,
    #[serde(default)]
    matrix_rows: Vec<String>,
    input: String,
    output: String,
    event: String,
    #[serde(default)]
    refusals: Vec<RefusalRow>,
    takes_key: bool,
    /// Keep earlier unkeyed inputs addressable when a read becomes a run.
    v1_takes_key: Option<bool>,
    #[serde(default)]
    budget: Option<u32>,
    #[serde(default)]
    paging: Option<PagingRow>,
    /// A newly pageable read must not add cursor/limit to the historical schema.
    #[serde(default)]
    paging_since_v2: bool,
    #[serde(default)]
    job_retry_after_ms: Option<u32>,
    projection: String,
    surfaces: SurfaceRow,
    #[serde(default)]
    capability: Option<String>,
    provenance: ProvenanceRow,
    #[serde(default)]
    ops: Vec<OpRow>,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    forms: Vec<crate::grammar::Form>,
    #[serde(default)]
    output_fields: Vec<FieldRow>,
    #[serde(default)]
    growable: bool,
    #[serde(default = "yes")]
    frr_handler: bool,
}

fn yes() -> bool {
    true
}

/// BD-0056: argv excludes the executable and is never passed through a shell.
/// The golden is BLAKE3 over the exact stdout envelope including its newline.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExampleRow {
    fixture: String,
    request: Vec<String>,
    golden: Digest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusalRow {
    code: u16,
    exit: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PagingRow {
    cursor: String,
    #[serde(default)]
    limit_default: u32,
    #[serde(default)]
    limit_max: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SurfaceRow {
    cli: bool,
    mcp: bool,
    tui: bool,
    annex: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProvenanceRow {
    origin: String,
    owner: String,
    #[serde(default)]
    label: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpRow {
    name: String,
    #[serde(default)]
    kind: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FieldRow {
    name: String,
    ty: String,
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsolidatedRow {
    spelling: String,
    verb: String,
    #[serde(default)]
    flag: Option<String>,
    #[serde(default)]
    op: Option<String>,
}

fn kind_of(s: &str) -> Option<VerbKind> {
    match s {
        "read" => Some(VerbKind::Read),
        "run" => Some(VerbKind::Run),
        "prepare" => Some(VerbKind::Prepare),
        "admin" => Some(VerbKind::Admin),
        _ => None,
    }
}

fn mode_of(s: &str) -> Option<Mode> {
    match s {
        "sim" => Some(Mode::Sim),
        "replay" => Some(Mode::Replay),
        "shadow" => Some(Mode::Shadow),
        "recommend" => Some(Mode::Recommend),
        "delegated" => Some(Mode::Delegated),
        _ => None,
    }
}

fn schema(row: &str, s: &str) -> Result<SchemaId, RegistryError> {
    s.parse().map_err(|_| RegistryError::Malformed {
        row: row.to_owned(),
        detail: format!("schema id {s:?}"),
    })
}

fn convert(r: Row) -> Result<VerbEntry, RegistryError> {
    let bad = |detail: String| RegistryError::Malformed {
        row: r.name.clone(),
        detail,
    };
    let kind = kind_of(&r.kind).ok_or_else(|| bad(format!("kind {:?}", r.kind)))?;
    let modes = r
        .modes
        .iter()
        .map(|m| mode_of(m).ok_or_else(|| bad(format!("mode {m:?}"))))
        .collect::<Result<ModeSet, _>>()?;
    let projection = match r.projection.as_str() {
        "actor" => ResultProjection::Actor,
        "discovery" => ResultProjection::Discovery,
        "evaluator" => ResultProjection::Evaluator,
        p => return Err(bad(format!("projection {p:?}"))),
    };
    let paging = match &r.paging {
        None => None,
        Some(p) => Some(PagingRule {
            cursor: match p.cursor.as_str() {
                "page" => CursorKind::Page,
                "report" => CursorKind::Report,
                c => return Err(bad(format!("cursor {c:?}"))),
            },
            limit_default: p.limit_default,
            limit_max: p.limit_max,
        }),
    };
    let ops = r
        .ops
        .iter()
        .map(|o| {
            let k = o
                .kind
                .as_deref()
                .map_or(Some(kind), kind_of)
                .ok_or_else(|| bad(format!("op kind {:?}", o.kind)))?;
            Ok(Op {
                name: o.name.clone(),
                kind: k,
            })
        })
        .collect::<Result<Vec<_>, RegistryError>>()?;
    let mut refusals = Vec::new();
    let mut refusal_exits = Vec::new();
    for x in &r.refusals {
        let code = RcCode::new_in_family_range(x.code)
            .ok_or_else(|| bad(format!("refusal code {}", x.code)))?;
        refusals.push(code);
        refusal_exits.push((code, x.exit));
    }
    let mut seen = BTreeSet::new();
    let mut examples = Vec::new();
    for example in r.examples {
        let fixture = example.fixture;
        let argv = example.request;
        if fixture.is_empty()
            || !fixture
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            || !argv
                .iter()
                .map(String::as_str)
                .take(r.name.split('.').count())
                .eq(r.name.split('.'))
            || argv.iter().any(|s| s.is_empty() || s.contains('\0'))
            || r.capability.is_none()
        {
            return Err(bad(
                "example needs a fixture, a capability and matching argv".into(),
            ));
        }
        let request = serde_json::to_vec(&argv).map_err(|e| bad(e.to_string()))?;
        if !seen.insert((fixture.clone(), request.clone())) {
            return Err(bad("duplicate fixture request".into()));
        }
        examples.push(Example {
            fixture: WorldFamilyRef(fixture),
            request,
            golden: example.golden,
        });
    }
    let verb = Verb {
        cluster: ClusterId(r.cluster.clone()),
        kind,
        caps: CapsRequired(r.caps.clone()),
        walls: r.walls.iter().cloned().map(WallId).collect(),
        modes,
        matrix_rows: r.matrix_rows.iter().cloned().map(MatrixRowRef).collect(),
        input: schema(&r.name, &r.input)?,
        output: schema(&r.name, &r.output)?,
        refusals,
        idem: IdemRule {
            takes_key: r.takes_key,
        },
        budget: r.budget.map(|max_tokens| TokenBudget {
            max_tokens,
            estimator: estimator(),
        }),
        examples,
        surfaces: SurfaceSet {
            cli: r.surfaces.cli,
            mcp: r.surfaces.mcp,
            tui: r.surfaces.tui,
            annex: r.surfaces.annex,
        },
        projection,
        paging,
        job: r
            .job_retry_after_ms
            .map_or(JobRule::Inline, |retry_after_ms| JobRule::Job {
                retry_after_ms,
            }),
        name: VerbName(r.name.clone()),
    };
    if r.paging_since_v2 && (r.forms.is_empty() || paging.is_none()) {
        return Err(bad(
            "paging_since_v2 requires a paged input migration".into()
        ));
    }
    let flags = if r.forms.is_empty() {
        if r.v1_takes_key.is_some() {
            return Err(bad(
                "v1_takes_key requires a versioned input migration".into()
            ));
        }
        if verb.input.version() == 2 {
            return Err(bad("input /2 needs typed forms".into()));
        }
        r.flags.clone()
    } else {
        crate::grammar::check_forms(&r.forms, &verb, &ops).map_err(bad)?
    };
    Ok(VerbEntry {
        event: schema(&r.name, &r.event)?,
        verb,
        refusal_exits,
        capability: r.capability,
        provenance: Provenance {
            origin: r.provenance.origin,
            owner: r.provenance.owner,
            label: r.provenance.label,
        },
        ops,
        flags,
        forms: r.forms,
        v1_flags: r.flags,
        v1_takes_key: r.v1_takes_key.unwrap_or(r.takes_key),
        v1_paging: if r.paging_since_v2 { None } else { paging },
        output_fields: r
            .output_fields
            .into_iter()
            .map(|f| OutputField {
                name: f.name,
                ty: f.ty,
                min: f.min,
                max: f.max,
            })
            .collect(),
        growable: r.growable,
        frr_handler: r.frr_handler,
    })
}

fn estimator() -> EstimatorDigest {
    crate::envelope::estimator_digest()
}

/// Refusal table from `registries/refusals.toml`: active code → exit (`None` for a family with no
/// outward exit).
pub type RefusalTable = BTreeMap<u16, Option<u8>>;
/// Harness subjects from BD-0047's inventory: criterion key → present.
pub type SubjectTable = BTreeMap<String, bool>;

impl Registry {
    /// Parses and converts a registry file's text. Semantic rules are [`Registry::validate`]'s;
    /// the crate is pure, so reading the file is the caller's (`cargo xtask verbs-report`).
    pub fn parse(text: &str) -> Result<Self, RegistryError> {
        let file: FileRow = toml::from_str(text).map_err(|e| RegistryError::Malformed {
            row: "registry".into(),
            detail: e.to_string(),
        })?;
        if file.schema_version != 1 {
            return Err(RegistryError::Malformed {
                row: "registry".into(),
                detail: format!("schema_version {}", file.schema_version),
            });
        }
        let verbs = file
            .verb
            .into_iter()
            .map(convert)
            .collect::<Result<Vec<_>, _>>()?;
        let consolidated = file
            .consolidated
            .into_iter()
            .map(|c| Consolidation {
                spelling: c.spelling,
                form: VerbForm {
                    verb: VerbName(c.verb),
                    flag: c.flag,
                    op: c.op,
                },
            })
            .collect();
        Ok(Self {
            verbs,
            consolidated,
        })
    }

    /// A registered verb by name; consolidated spellings are not aliases and resolve to nothing.
    pub fn lookup(&self, name: &str) -> Option<&VerbEntry> {
        if let Some(e) = self.verbs.iter().find(|e| e.verb.name.0 == name) {
            return Some(e);
        }
        if cfg!(feature = "mut-verbs-consolidation-as-alias") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-verbs-consolidation-as-alias (old spelling dispatched)"
            );
            let form = self.consolidated(name)?;
            return self.verbs.iter().find(|e| e.verb.name == form.verb);
        }
        None
    }

    /// The registered form an old spelling maps to (for a typed `next_actions` hint only).
    pub fn consolidated(&self, spelling: &str) -> Option<VerbForm> {
        self.consolidated
            .iter()
            .find(|c| c.spelling == spelling)
            .map(|c| c.form.clone())
    }

    /// Verbs per cluster. Subcommands are fields of their verb and never count.
    pub fn cluster_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for e in &self.verbs {
            let n = if cfg!(feature = "mut-verbs-count-ops-as-verbs") && !e.ops.is_empty() {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-verbs-count-ops-as-verbs ({} counted per op)",
                    e.verb.name.0
                );
                e.ops.len()
            } else {
                1
            };
            *counts.entry(e.verb.cluster.0.clone()).or_insert(0) += n;
        }
        counts
    }

    /// Every MCP tool name, one per verb that reaches MCP (an `op` never adds a tool).
    pub fn mcp_tools(&self) -> Vec<String> {
        self.verbs
            .iter()
            .filter(|e| e.verb.surfaces.mcp)
            .map(|e| mcp_tool_name(&e.verb.name.0))
            .collect()
    }

    /// Internal rules: names, clusters, collisions, admin, budgets, paging, labels, ops, the
    /// consolidation map, release rows and output typing.
    pub fn validate(&self) -> Vec<RegistryError> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for e in &self.verbs {
            let n = &e.verb.name.0;
            if NOT_CAB_VERBS.contains(&n.as_str()) {
                out.push(RegistryError::NotACabVerb { verb: n.clone() });
                continue;
            }
            if !seen.insert(n.clone()) {
                out.push(RegistryError::DuplicateVerb { verb: n.clone() });
            }
            let parts: Vec<&str> = n.split('.').collect();
            let token = |s: &str| {
                !s.is_empty()
                    && s.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'
                    })
            };
            if parts.len() != 2 || parts[0] != e.verb.cluster.0 || !parts.iter().all(|p| token(p)) {
                out.push(RegistryError::BadName { verb: n.clone() });
            }
            if e.verb.kind == VerbKind::Admin && e.verb.surfaces.mcp {
                if cfg!(feature = "mut-verbs-admin-mcp-allowed") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-verbs-admin-mcp-allowed ({n} admin in MCP accepted)"
                    );
                } else {
                    out.push(RegistryError::AdminInMcp { verb: n.clone() });
                }
            }
            if is_growable(e) && e.verb.budget.is_none() {
                if cfg!(feature = "mut-verbs-budget-optional") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-verbs-budget-optional ({n} growable without budget)"
                    );
                } else {
                    out.push(RegistryError::GrowableWithoutBudget { verb: n.clone() });
                }
            }
            if let Some(p) = e.verb.paging
                && (p.limit_default == 0 || p.limit_max == 0 || p.limit_default > p.limit_max)
            {
                out.push(RegistryError::PagingWithoutLimits { verb: n.clone() });
            }
            if e.provenance.origin == "owner-proposed"
                && (e.provenance.owner.is_empty()
                    || !matches!(e.provenance.label.as_deref(), Some("HYPOTHESIS" | "DESIGN")))
            {
                out.push(RegistryError::UnlabelledOwnerRow { verb: n.clone() });
            }
            for op in &e.ops {
                if op.kind != e.verb.kind {
                    out.push(RegistryError::SubcommandKindMismatch {
                        verb: n.clone(),
                        op: op.name.clone(),
                    });
                }
            }
            if is_release_path(n)
                && (e.frr_handler
                    || e.verb.refusals.iter().map(|c| c.raw()).collect::<Vec<_>>()
                        != [RC_RELEASE_ONLY])
            {
                out.push(RegistryError::ReleaseVerbInFrr { verb: n.clone() });
            }
            for f in &e.output_fields {
                let protocol = f.ty.starts_with("protocol_") && f.min.is_some() && f.max.is_some();
                let typed = matches!(
                    f.ty.as_str(),
                    "claim" | "claim_ref" | "string" | "bool" | "schema_id" | "cursor" | "digest"
                );
                if !(protocol || typed) {
                    out.push(RegistryError::NakedQuantity {
                        verb: n.clone(),
                        field: f.name.clone(),
                    });
                }
            }
        }
        for (cluster, count) in self.cluster_counts() {
            if count > MAX_CLUSTER {
                out.push(RegistryError::ClusterTooLarge { cluster, count });
            }
        }
        out.extend(self.collisions());
        for c in &self.consolidated {
            if self.verbs.iter().any(|e| e.verb.name.0 == c.spelling) {
                out.push(RegistryError::ConsolidationIsVerb {
                    spelling: c.spelling.clone(),
                });
            }
            let target = format!(
                "{}{}{}",
                c.form.verb.0,
                c.form
                    .flag
                    .as_deref()
                    .map(|f| format!(" {f}"))
                    .unwrap_or_default(),
                c.form
                    .op
                    .as_deref()
                    .map(|o| format!(" op={o}"))
                    .unwrap_or_default()
            );
            let ok = self
                .verbs
                .iter()
                .find(|e| e.verb.name == c.form.verb)
                .is_some_and(|e| {
                    c.form.flag.as_ref().is_none_or(|f| e.flags.contains(f))
                        && c.form
                            .op
                            .as_ref()
                            .is_none_or(|o| e.ops.iter().any(|x| &x.name == o))
                });
            if !ok {
                out.push(RegistryError::DanglingConsolidation {
                    spelling: c.spelling.clone(),
                    target,
                });
            }
        }
        out.sort();
        out
    }

    fn collisions(&self) -> Vec<RegistryError> {
        if cfg!(feature = "mut-verbs-skip-collision-check") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-verbs-skip-collision-check (no rendering collision check)"
            );
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut cli: BTreeMap<String, &str> = BTreeMap::new();
        let mut mcp: BTreeMap<String, &str> = BTreeMap::new();
        for e in &self.verbs {
            let n = e.verb.name.0.as_str();
            if let Some(a) = cli.insert(cli_key(n), n)
                && a != n
            {
                out.push(RegistryError::CliCollision {
                    a: a.into(),
                    b: n.into(),
                    rendered: cli_name(n),
                });
            }
            if let Some(a) = mcp.insert(mcp_tool_name(n), n)
                && a != n
            {
                out.push(RegistryError::McpCollision {
                    a: a.into(),
                    b: n.into(),
                    rendered: mcp_tool_name(n),
                });
            }
        }
        out
    }

    /// External links: each refusal resolves in `refusals.toml` with the same exit; each capability
    /// names a harness subject.
    pub fn validate_links(
        &self,
        refusals: &RefusalTable,
        subjects: &SubjectTable,
    ) -> Vec<RegistryError> {
        let mut out = Vec::new();
        for e in &self.verbs {
            let n = &e.verb.name.0;
            for (code, exit) in &e.refusal_exits {
                match refusals.get(&code.raw()) {
                    None => out.push(RegistryError::UnregisteredRefusal {
                        verb: n.clone(),
                        code: code.raw(),
                    }),
                    Some(r) if *r != Some(*exit) => out.push(RegistryError::RefusalExitMismatch {
                        verb: n.clone(),
                        code: code.raw(),
                        declared: *exit,
                        registered: r.unwrap_or(0),
                    }),
                    Some(_) => {}
                }
            }
            if let Some(c) = &e.capability
                && !subjects.contains_key(c)
            {
                if cfg!(feature = "mut-verbs-capability-unchecked") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-verbs-capability-unchecked ({n} -> {c} accepted)"
                    );
                } else {
                    out.push(RegistryError::UnknownCapability {
                        verb: n.clone(),
                        capability: c.clone(),
                    });
                }
            }
        }
        out.sort();
        out
    }
}

/// `registries/refusals.toml` rows: `code` → `exit`.
pub fn load_refusal_table(text: &str) -> Result<RefusalTable, String> {
    #[derive(Deserialize)]
    struct File {
        refusal: Vec<R>,
    }
    #[derive(Deserialize)]
    struct R {
        code: u16,
        #[serde(default)]
        exit: Option<u8>,
        #[serde(default)]
        status: Option<String>,
    }
    let f: File = toml::from_str(text).map_err(|e| format!("refusals: {e}"))?;
    Ok(f.refusal
        .into_iter()
        .filter(|r| r.status.as_deref().is_none_or(|s| s == "active"))
        .map(|r| (r.code, r.exit))
        .collect())
}

/// BD-0047's inventory (`crates/frr-harness/data/criteria.toml`): criterion → subject present.
pub fn load_subject_table(text: &str) -> Result<SubjectTable, String> {
    #[derive(Deserialize)]
    struct File {
        criterion: Vec<C>,
    }
    #[derive(Deserialize)]
    struct C {
        criterion: String,
        subject: S,
    }
    #[derive(Deserialize)]
    struct S {
        kind: String,
    }
    let f: File = toml::from_str(text).map_err(|e| format!("criteria: {e}"))?;
    Ok(f.criterion
        .into_iter()
        .map(|c| (c.criterion, c.subject.kind == "present"))
        .collect())
}

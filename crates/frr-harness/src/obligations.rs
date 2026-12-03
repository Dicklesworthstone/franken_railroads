//! BD-0047.2: obligation registry `registries/obligations.toml` (plan §6–§38 POs, §39.3, §39.9).
//!
//! Loads `registries/obligations.toml` into the plan's §39.3 [`ObligationRow`] values,
//! with a week-one [`ObligationStatus`] (`pending | evidenced { receipts }`, HYPOTHESIS)
//! and exact plan line beside each row, plus the §0.3 / App. B.5 tombstone table.
//!
//! Week-one HYPOTHESIS / OPEN notes (BD-0047.2):
//! - [`ObligationStatus`]: the plan states every PO starts `pending` and advances only
//!   on its required evidence (§39.9), without naming the advanced states; this loader
//!   uses `pending` and `evidenced { receipts }` (requiring at least one receipt).
//! - [`ClaimType`] and [`GuaranteeKind`]: §8.3 owns `ClaimType` (`frr-core`) and
//!   `GuaranteeKind` (`frr-claim`, never redefined as an enum here). Until BD-0019 lands
//!   and `frr-harness` edges are admitted, both are validated string wrappers over the
//!   §39.2 / §8.3 closed sets.
//! - [`Determinism`]: §36.2 owns `D0..=D4` in `frr-core`; mirrored here for week one
//!   because `frr-harness` has no `frr-core` edge in `registries/topology.toml` yet.
//! - [`FixtureId`]: OPEN (CV-14, OR4-04) week-one home in `frr-harness`, to be re-typed
//!   when a shared `frr-core::key::FixtureId` is admitted.

use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
#[cfg(feature = "mut-obl-status-any")]
use std::sync::atomic::Ordering;

/// Checked-in obligation registry text (`registries/obligations.toml`).
pub const OBLIGATIONS_TOML: &str = include_str!("../../../registries/obligations.toml");

/// Current supported schema version of `registries/obligations.toml`.
pub const SCHEMA_VERSION: u32 = 1;

/// Valid §39.2 / §8.3 `ClaimType` wire spellings (HYPOTHESIS week-one string form).
pub const VALID_CLAIM_TYPES: &[&str] = &[
    "KnownAnswer",
    "Parity",
    "ValidatedScoped(Holdout)",
    "ValidatedScoped(Prospective)",
    "Reconciliation",
    "Performance",
];

/// Valid D2 §8.3 `GuaranteeKind` variant names (cited here, never redefined as an enum).
pub const VALID_GUARANTEE_KINDS: &[&str] = &[
    "ExactIdentity",
    "DeterministicEnclosure",
    "StatisticalCoverage",
    "EmpiricalValidation",
    "ModelConditional",
    "PolicyBound",
];

crate::define_mutant!(
    "mut-obl-status-any",
    MUT_OBL_STATUS_ANY_ENABLED,
    MUT_OBL_STATUS_ANY_ACTIVATIONS,
    mut_obl_status_any_activations
);

macro_rules! validated_newtype {
    ($name:ident, $doc:literal, |$v:ident| $pred:expr, |$id:ident, $val:ident| $err:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);
        impl $name {
            pub fn new($id: &str, value: impl Into<String>) -> Result<Self, ObligationError> {
                let owned = value.into();
                let $v: &str = &owned;
                if $pred {
                    Ok(Self(owned))
                } else {
                    let $val = owned;
                    Err($err)
                }
            }
        }
        crate::impl_str_newtype!($name);
    };
}

/// Proof-obligation identifier, e.g. `"PO-KERN-4"` (§0.3, §39.3).
/// Never renumbered; retired IDs live in `[[tombstone]]`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PoId(String);

impl PoId {
    pub fn new(value: impl Into<String>) -> Result<Self, ObligationError> {
        let v = value.into();
        if is_valid_live_po_id(&v) {
            Ok(Self(v))
        } else {
            Err(malformed(
                &v,
                format!("invalid PO id `{v}` (expected `PO-<AREA>-<positive-int>`)"),
            ))
        }
    }
}
crate::impl_str_newtype!(PoId);

validated_newtype!(
    SectionRef,
    "Owning section reference in §6–§38, e.g. `\"§15\"` (§39.3).",
    |v| is_valid_section_ref(v),
    |id, v| malformed(
        id,
        format!("invalid owner section `{v}` (expected `§6`..`§38`)")
    )
);
validated_newtype!(
    CratePath,
    "Workspace-relative path of the named crate (§35.1, §39.3).",
    |v| !v.is_empty()
        && !v.starts_with('/')
        && !v.ends_with('/')
        && v.trim() == v
        && !v
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        && v.split('/').all(|s| !s.is_empty() && s != "." && s != ".."),
    |id, v| malformed(id, format!("invalid workspace-relative crate_path `{v}`"))
);
validated_newtype!(
    TestId,
    "Plan test identifier (`T-<AREA>-n`, `TA-n`, or the PO id itself; §39.3).",
    |v| is_clean_token(v),
    |id, v| malformed(id, format!("invalid test id `{v}`"))
);
validated_newtype!(
    MutationId,
    "Named potency mutation identifier (§39.3, §39.6).",
    |v| is_clean_token(v),
    |id, v| malformed(id, format!("invalid mutation id `{v}`"))
);
validated_newtype!(
    FixtureId,
    "Permanent counterexample fixture identifier (§39.3, §39.5; OPEN CV-14 week-one home).",
    |v| is_clean_token(v),
    |id, v| malformed(id, format!("invalid fixture id `{v}`"))
);
validated_newtype!(
    DoctorCheckId,
    "Registered `frr doctor` check identifier (§0.2 condition 7, §39.3).",
    |v| is_clean_token(v),
    |id, v| malformed(id, format!("invalid doctor_check id `{v}`"))
);
validated_newtype!(
    ReceiptRef,
    "Evidence receipt path or content address advancing an obligation (HYPOTHESIS, BD-0047.2).",
    |v| is_clean_token(v),
    |id, v| malformed(id, format!("invalid receipt reference `{v}`"))
);
validated_newtype!(
    VerbId,
    "Cab verb identifier (`frr-verbs`, §0.2 condition 4, §39.3).",
    |v| !v.is_empty() && v.trim() == v && !v.chars().any(char::is_control),
    |id, v| malformed(id, format!("invalid verb id `{v}`"))
);

/// Reachability declaration for §0.2 condition 4 (§39.3, plan line 20176).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reach {
    Verb(VerbId),
    Internal { reason: String },
}

/// Determinism class (§36.1–§36.2, ordered `D0 < D1 < D2 < D3 < D4`).
/// HYPOTHESIS week-one mirror until `frr-harness -> frr-core` is admitted in `registries/topology.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Determinism {
    D0,
    D1,
    D2,
    D3,
    D4,
}

impl Determinism {
    pub fn parse(id: &str, value: &str) -> Result<Self, ObligationError> {
        match value {
            "D0" => Ok(Self::D0),
            "D1" => Ok(Self::D1),
            "D2" => Ok(Self::D2),
            "D3" => Ok(Self::D3),
            "D4" => Ok(Self::D4),
            _ => Err(malformed(
                id,
                format!("invalid det_class `{value}` (expected D0..=D4)"),
            )),
        }
    }
}

/// Validated §39.2 / §8.3 claim-type string wrapper.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ClaimType(String);
impl ClaimType {
    pub fn new(id: &str, value: impl Into<String>) -> Result<Self, ObligationError> {
        let v = value.into();
        if VALID_CLAIM_TYPES.contains(&v.as_str()) {
            Ok(Self(v))
        } else {
            Err(ObligationError::InvalidClaimType {
                id: id.into(),
                value: v,
            })
        }
    }
}
crate::impl_str_newtype!(ClaimType);
validated_newtype!(
    GuaranteeKind,
    "Validated D2 §8.3 `GuaranteeKind` string wrapper (`frr-claim` owns the enum).",
    |v| VALID_GUARANTEE_KINDS.contains(&v),
    |id, v| ObligationError::InvalidGuaranteeKind {
        id: id.to_string(),
        value: v
    }
);

/// Executable counterexample triple (§39.3, plan line 20174; DR EX-04; D1 §0.7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterexampleRef {
    pub case: FixtureId,
    pub control: TestId,
    pub mutant: MutationId,
}

/// One row per proof obligation (§39.3, plan lines 20157–20171).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObligationRow {
    pub id: PoId,
    pub owner: SectionRef,
    pub crate_path: CratePath,
    pub tests: Vec<TestId>,
    pub mutations: Vec<MutationId>,
    pub fixtures: Vec<FixtureId>,
    pub reach: Reach,
    pub det_class: Determinism,
    pub claim_type: Option<ClaimType>,
    pub guarantee: Option<GuaranteeKind>,
    pub counterexamples: Vec<CounterexampleRef>,
    pub doctor_check: Option<DoctorCheckId>,
}

/// Lifecycle status stored beside each [`ObligationRow`] (HYPOTHESIS, BD-0047.2).
/// Every PO starts `Pending` in week one and advances only with non-empty evidence receipts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObligationStatus {
    Pending,
    Evidenced { receipts: Vec<ReceiptRef> },
}

/// One validated registry entry: the §39.3 [`ObligationRow`], its status and plan line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObligationEntry {
    pub row: ObligationRow,
    pub status: ObligationStatus,
    pub plan_line: usize,
}

/// One retired or App. B.5 old PO ID recorded as a tombstone (§0.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TombstoneRow {
    pub id: String,
    pub successor: String,
    pub reason: String,
    pub plan_line: usize,
}

/// Loaded, integrity-checked obligation registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObligationRegistry {
    schema_version: u32,
    entries: Vec<ObligationEntry>,
    tombstones: Vec<TombstoneRow>,
    index: BTreeMap<String, usize>,
}

/// PO definitions and App. B.5/B.6 deny-list extracted from `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`
/// using the exact rules of `tools/plan-check/plan_check.py`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanObligationIndex {
    /// Every PO ID defined by a `PO_ROW` in §6–§38 (first defining 1-based line).
    pub po_def: BTreeMap<String, usize>,
    /// Live PO IDs (`po_def` minus tombstoned POs).
    pub live_po_ids: BTreeSet<String>,
    /// PO IDs defined in §6–§38 that App. B.5/B.6 marks tombstoned (e.g. `PO-ECON-10`).
    pub tombstoned_plan_pos: BTreeSet<String>,
    /// App. B.5 old PO IDs (not reused as a current PO).
    pub old_po_ids: BTreeSet<String>,
    /// Tombstoned PO IDs from App. B.5/B.6.
    pub tombstoned_po_ids: BTreeSet<String>,
    /// Complete PO deny-list (`old_po_ids | tombstoned_po_ids`).
    pub denied_po_ids: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObligationError {
    Io(String),
    Parse(String),
    UnsupportedSchemaVersion(u32),
    DuplicatePo { id: String },
    DuplicateTombstone { id: String },
    TombstonedOrDeniedId { id: String, source: String },
    EmptyInternalReason { id: String },
    EmptyMutations { id: String },
    UnevidencedStatus { id: String, status: String },
    InvalidStatus { id: String, status: String },
    PendingWithReceipts { id: String },
    InvalidClaimType { id: String, value: String },
    InvalidGuaranteeKind { id: String, value: String },
    MalformedRow { id: String, detail: String },
    MissingPo { missing: Vec<String> },
    UnexpectedPo { unexpected: Vec<String> },
    MissingTombstone { missing: Vec<String> },
}

impl fmt::Display for ObligationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(m) => write!(f, "obligation registry I/O error: {m}"),
            Self::Parse(m) => write!(f, "obligation registry TOML parse error: {m}"),
            Self::UnsupportedSchemaVersion(v) => {
                write!(f, "unsupported obligation registry schema_version {v}")
            }
            Self::DuplicatePo { id } => write!(f, "duplicate proof obligation `{id}`"),
            Self::DuplicateTombstone { id } => write!(f, "duplicate tombstone `{id}`"),
            Self::TombstonedOrDeniedId { id, source: s } => {
                write!(f, "live obligation reuses retired/denied id `{id}` ({s})")
            }
            Self::EmptyInternalReason { id } => {
                write!(f, "`{id}` has Reach::Internal with an empty reason (§39.4)")
            }
            Self::EmptyMutations { id } => {
                write!(f, "`{id}` has zero mutations (§0.2 condition 3)")
            }
            Self::UnevidencedStatus { id, status: s } => {
                write!(
                    f,
                    "`{id}` has non-pending status `{s}` with no evidence receipts"
                )
            }
            Self::InvalidStatus { id, status: s } => {
                write!(
                    f,
                    "`{id}` has unknown status `{s}` (expected `pending` or `evidenced`)"
                )
            }
            Self::PendingWithReceipts { id } => {
                write!(f, "`{id}` is `pending` but lists non-empty receipts")
            }
            Self::InvalidClaimType { id, value: v } => {
                write!(f, "`{id}` has invalid §39.2 claim_type `{v}`")
            }
            Self::InvalidGuaranteeKind { id, value: v } => {
                write!(f, "`{id}` has invalid §8.3 guarantee `{v}`")
            }
            Self::MalformedRow { id, detail: d } => {
                write!(f, "malformed obligation row `{id}`: {d}")
            }
            Self::MissingPo { missing: m } => {
                write!(
                    f,
                    "missing {} plan PO(s) from obligations registry: {}",
                    m.len(),
                    m.join(", ")
                )
            }
            Self::UnexpectedPo { unexpected: u } => {
                write!(
                    f,
                    "unexpected {} PO(s) not defined in plan §6–§38: {}",
                    u.len(),
                    u.join(", ")
                )
            }
            Self::MissingTombstone { missing: m } => write!(
                f,
                "missing {} plan tombstone/App. B.5 PO ID(s) in [[tombstone]]: {}",
                m.len(),
                m.join(", ")
            ),
        }
    }
}

impl std::error::Error for ObligationError {}

fn malformed(id: &str, detail: impl Into<String>) -> ObligationError {
    ObligationError::MalformedRow {
        id: id.to_string(),
        detail: detail.into(),
    }
}

// ------------------------------------------------------------------ TOML wire

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRegistry {
    schema_version: u32,
    #[serde(default)]
    tombstone: Vec<TombstoneRow>,
    #[serde(default)]
    obligation: Vec<RawObligation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReach {
    kind: String,
    verb: Option<String>,
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCounterexample {
    case: String,
    control: String,
    mutant: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawObligation {
    id: String,
    plan_line: usize,
    owner: String,
    crate_path: String,
    tests: Vec<String>,
    mutations: Vec<String>,
    #[serde(default)]
    fixtures: Vec<String>,
    reach: RawReach,
    det_class: String,
    claim_type: Option<String>,
    guarantee: Option<String>,
    #[serde(default)]
    counterexamples: Vec<RawCounterexample>,
    doctor_check: Option<String>,
    status: String,
    #[serde(default)]
    receipts: Vec<String>,
}

// ------------------------------------------------------------------ loader

impl ObligationRegistry {
    /// Load the built-in `registries/obligations.toml` embedded at compile time.
    pub fn load_built_in() -> Result<Self, ObligationError> {
        Self::load_from_str(OBLIGATIONS_TOML)
    }

    /// Load and validate an obligations TOML file from disk.
    pub fn load_from_path(path: &Path) -> Result<Self, ObligationError> {
        let text = fs::read_to_string(path)
            .map_err(|err| ObligationError::Io(format!("{}: {err}", path.display())))?;
        Self::load_from_str(&text)
    }

    /// Parse and integrity-check an obligations TOML string.
    pub fn load_from_str(input: &str) -> Result<Self, ObligationError> {
        Self::load_from_str_with_denied(input, &BTreeSet::new())
    }

    /// Parse and integrity-check an obligations TOML string against both its own
    /// `[[tombstone]]` table and an additional deny-list (e.g. from the plan's App. B.5/B.6).
    pub fn load_from_str_with_denied(
        input: &str,
        extra_denied_ids: &BTreeSet<String>,
    ) -> Result<Self, ObligationError> {
        let raw: RawRegistry =
            toml::from_str(input).map_err(|err| ObligationError::Parse(err.to_string()))?;
        if raw.schema_version != SCHEMA_VERSION {
            return Err(ObligationError::UnsupportedSchemaVersion(
                raw.schema_version,
            ));
        }

        let mut tombstones = Vec::with_capacity(raw.tombstone.len());
        let mut tombstone_ids = BTreeSet::new();
        for t in raw.tombstone {
            if !is_clean_token(&t.id) {
                return Err(malformed(
                    &t.id,
                    "tombstone id must be a non-empty ASCII token",
                ));
            }
            if !tombstone_ids.insert(t.id.clone()) {
                return Err(ObligationError::DuplicateTombstone { id: t.id });
            }
            if !is_clean_token(&t.successor) {
                return Err(malformed(
                    &t.id,
                    format!("invalid tombstone successor `{}`", t.successor),
                ));
            }
            if t.reason.trim().is_empty() {
                return Err(malformed(&t.id, "tombstone reason must be non-empty"));
            }
            if t.plan_line == 0 {
                return Err(malformed(&t.id, "tombstone plan_line must be >= 1"));
            }
            tombstones.push(t);
        }

        let mut entries = Vec::with_capacity(raw.obligation.len());
        let mut index = BTreeMap::new();
        for o in raw.obligation {
            let entry = validate_obligation(o, &tombstone_ids, extra_denied_ids)?;
            let id_str = entry.row.id.as_str().to_string();
            if index.insert(id_str.clone(), entries.len()).is_some() {
                return Err(ObligationError::DuplicatePo { id: id_str });
            }
            entries.push(entry);
        }

        Ok(Self {
            schema_version: raw.schema_version,
            entries,
            tombstones,
            index,
        })
    }

    /// Validate full coverage and tombstone hygiene against the plan extractor's index.
    pub fn validate_against_plan(&self, plan: &PlanObligationIndex) -> Result<(), ObligationError> {
        use ObligationError as E;
        for entry in &self.entries {
            let id = entry.row.id.as_str();
            if plan.denied_po_ids.contains(id) {
                return Err(E::TombstonedOrDeniedId {
                    id: id.into(),
                    source: "plan App. B.5/B.6 deny-list".into(),
                });
            }
        }
        let live = self.live_ids();
        let missing: Vec<_> = plan
            .live_po_ids
            .iter()
            .filter(|i| !live.contains(i.as_str()))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(E::MissingPo { missing });
        }
        let unexpected: Vec<_> = live
            .iter()
            .filter(|i| !plan.live_po_ids.contains(**i))
            .map(|i| (*i).into())
            .collect();
        if !unexpected.is_empty() {
            return Err(E::UnexpectedPo { unexpected });
        }
        let tombs = self.tombstone_ids();
        let missing_tombs: Vec<_> = plan
            .denied_po_ids
            .iter()
            .filter(|i| !tombs.contains(i.as_str()))
            .cloned()
            .collect();
        if !missing_tombs.is_empty() {
            return Err(E::MissingTombstone {
                missing: missing_tombs,
            });
        }
        Ok(())
    }

    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn entries(&self) -> &[ObligationEntry] {
        &self.entries
    }

    pub fn rows(&self) -> impl Iterator<Item = &ObligationRow> {
        self.entries.iter().map(|entry| &entry.row)
    }

    pub fn tombstones(&self) -> &[TombstoneRow] {
        &self.tombstones
    }

    pub fn get(&self, id: &str) -> Option<&ObligationEntry> {
        self.index.get(id).map(|&pos| &self.entries[pos])
    }

    pub fn live_ids(&self) -> BTreeSet<&str> {
        self.entries.iter().map(|e| e.row.id.as_str()).collect()
    }

    pub fn tombstone_ids(&self) -> BTreeSet<&str> {
        self.tombstones.iter().map(|t| t.id.as_str()).collect()
    }

    /// True when the registry is non-empty and every obligation is still `Pending`.
    pub fn all_pending(&self) -> bool {
        !self.entries.is_empty()
            && self
                .entries
                .iter()
                .all(|e| matches!(e.status, ObligationStatus::Pending))
    }
}

fn validate_obligation(
    raw: RawObligation,
    tombstone_ids: &BTreeSet<String>,
    extra_denied_ids: &BTreeSet<String>,
) -> Result<ObligationEntry, ObligationError> {
    use ObligationError as E;
    if tombstone_ids.contains(&raw.id) {
        return Err(E::TombstonedOrDeniedId {
            id: raw.id,
            source: "[[tombstone]] table".into(),
        });
    }
    if extra_denied_ids.contains(&raw.id) {
        let source = "plan App. B.5/B.6 deny-list".into();
        return Err(E::TombstonedOrDeniedId { id: raw.id, source });
    }
    let id = PoId::new(raw.id)?;
    let s = id.as_str();
    if raw.plan_line == 0 {
        return Err(malformed(s, "plan_line must be >= 1"));
    }
    let (owner, crate_path) = (
        SectionRef::new(s, raw.owner)?,
        CratePath::new(s, raw.crate_path)?,
    );
    if raw.tests.is_empty() {
        return Err(malformed(
            s,
            "tests must contain at least one test id (§0.2 condition 2)",
        ));
    }
    let tests = collect_unique(s, raw.tests, "test", TestId::new)?;
    if raw.mutations.is_empty() {
        return Err(E::EmptyMutations { id: s.into() });
    }
    let mutations = collect_unique(s, raw.mutations, "mutation", MutationId::new)?;
    let fixtures = collect_unique(s, raw.fixtures, "fixture", FixtureId::new)?;
    let reach = validate_reach(s, raw.reach)?;
    let det_class = Determinism::parse(s, &raw.det_class)?;
    let claim_type = raw.claim_type.map(|v| ClaimType::new(s, v)).transpose()?;
    let guarantee = raw
        .guarantee
        .map(|v| GuaranteeKind::new(s, v))
        .transpose()?;

    let fixture_set: BTreeSet<&str> = fixtures.iter().map(FixtureId::as_str).collect();
    let mutation_set: BTreeSet<&str> = mutations.iter().map(MutationId::as_str).collect();
    let mut counterexamples = Vec::with_capacity(raw.counterexamples.len());
    for ce in raw.counterexamples {
        let case = FixtureId::new(s, ce.case)?;
        let control = TestId::new(s, ce.control)?;
        let mutant = MutationId::new(s, ce.mutant)?;
        if !fixture_set.contains(case.as_str()) {
            return Err(malformed(
                s,
                format!("counterexample case `{case}` is not listed in `fixtures`"),
            ));
        }
        if !mutation_set.contains(mutant.as_str()) {
            return Err(malformed(
                s,
                format!("counterexample mutant `{mutant}` is not listed in `mutations`"),
            ));
        }
        counterexamples.push(CounterexampleRef {
            case,
            control,
            mutant,
        });
    }
    let doctor_check = raw
        .doctor_check
        .map(|v| DoctorCheckId::new(s, v))
        .transpose()?;
    let status = validate_status(s, &raw.status, raw.receipts)?;
    let row = ObligationRow {
        id,
        owner,
        crate_path,
        tests,
        mutations,
        fixtures,
        reach,
        det_class,
        claim_type,
        guarantee,
        counterexamples,
        doctor_check,
    };
    Ok(ObligationEntry {
        row,
        status,
        plan_line: raw.plan_line,
    })
}

fn validate_reach(id: &str, raw: RawReach) -> Result<Reach, ObligationError> {
    match raw.kind.as_str() {
        "verb" => {
            if raw.reason.is_some() {
                return Err(malformed(id, "reach kind `verb` must not specify `reason`"));
            }
            let verb = raw
                .verb
                .ok_or_else(|| malformed(id, "reach kind `verb` requires `verb`"))?;
            Ok(Reach::Verb(VerbId::new(id, verb)?))
        }
        "internal" => {
            if raw.verb.is_some() {
                return Err(malformed(
                    id,
                    "reach kind `internal` must not specify `verb`",
                ));
            }
            let reason = raw.reason.unwrap_or_default();
            if reason.trim().is_empty() {
                return Err(ObligationError::EmptyInternalReason { id: id.into() });
            }
            if reason.chars().any(char::is_control) {
                return Err(malformed(
                    id,
                    "reach internal reason must not contain control characters",
                ));
            }
            Ok(Reach::Internal { reason })
        }
        other => Err(malformed(
            id,
            format!("unknown reach kind `{other}` (expected `verb` or `internal`)"),
        )),
    }
}

fn validate_status(
    id: &str,
    raw_status: &str,
    raw_receipts: Vec<String>,
) -> Result<ObligationStatus, ObligationError> {
    let receipts = collect_unique(id, raw_receipts, "receipt", ReceiptRef::new)?;
    if raw_status == "pending" {
        if !receipts.is_empty() {
            return Err(ObligationError::PendingWithReceipts { id: id.to_string() });
        }
        return Ok(ObligationStatus::Pending);
    }

    #[cfg(feature = "mut-obl-status-any")]
    {
        // §39.6 planted potency mutant `mut-obl-status-any`: accepts any non-pending
        // status even without evidence receipts. Killed by `obligations_reject_unevidenced_status`.
        MUT_OBL_STATUS_ANY_ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
        eprintln!(
            "MUTANT_ACTIVATED: mut-obl-status-any site=frr_harness::obligations::validate_status id={id} status={raw_status:?} receipts={}",
            receipts.len()
        );
        Ok(ObligationStatus::Evidenced { receipts })
    }

    #[cfg(not(feature = "mut-obl-status-any"))]
    {
        if receipts.is_empty() {
            return Err(ObligationError::UnevidencedStatus {
                id: id.to_string(),
                status: raw_status.to_string(),
            });
        }
        match raw_status {
            "evidenced" => Ok(ObligationStatus::Evidenced { receipts }),
            _ => Err(ObligationError::InvalidStatus {
                id: id.to_string(),
                status: raw_status.to_string(),
            }),
        }
    }
}

fn collect_unique<T>(
    id: &str,
    items: Vec<String>,
    label: &str,
    ctor: fn(&str, String) -> Result<T, ObligationError>,
) -> Result<Vec<T>, ObligationError> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !seen.insert(item.clone()) {
            return Err(ObligationError::MalformedRow {
                id: id.to_string(),
                detail: format!("duplicate {label} `{item}`"),
            });
        }
        out.push(ctor(id, item)?);
    }
    Ok(out)
}

fn is_clean_token(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic())
}

fn is_valid_live_po_id(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("PO-") else {
        return false;
    };
    let Some((area, num)) = rest.split_once('-') else {
        return false;
    };
    !area.is_empty()
        && area.bytes().all(|b| b.is_ascii_uppercase())
        && !num.is_empty()
        && !num.starts_with('0')
        && num.bytes().all(|b| b.is_ascii_digit())
}

fn is_valid_section_ref(value: &str) -> bool {
    let Some(rest) = value.strip_prefix('§') else {
        return false;
    };
    let mut parts = rest.split('.');
    let Some(chapter) = parts.next() else {
        return false;
    };
    let Ok(ch) = chapter.parse::<u32>() else {
        return false;
    };
    if !(6..=38).contains(&ch) {
        return false;
    }
    parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

// ------------------------------------------------------------------ plan extractor
// Mirrors `tools/plan-check/plan_check.py` (`index_text`, `ev["po_def"]`, `denylist`)
// line-for-line so offline Rust checks agree identically with `tools/plan-check`.

const NOT_DEFINING: &[&str] = &[
    "40.5", "40.6", "B.5", "B.6", "H.2", "K.4", "42.3", "B.2", "L",
];
const HISTORICAL: &[&str] = &["40.5", "40.6", "B.5", "B.6", "H.2", "K.4", "L"];

/// Extract every §6–§38 PO definition and App. B.5/B.6 PO deny-list entry from the
/// committed plan text using the exact rules of `tools/plan-check/plan_check.py`.
pub fn extract_plan_obligations(plan_markdown: &str) -> PlanObligationIndex {
    let lines: Vec<&str> = plan_markdown.lines().collect();
    let keys = index_section_keys(&lines);

    let mut po_def = BTreeMap::new();
    for (idx, (&line, key)) in lines.iter().zip(keys.iter()).enumerate() {
        if !line.starts_with('|') {
            continue;
        }
        let part = part_of(key);
        if matches!(part, "D10b" | "D11") || in_section_set(key, NOT_DEFINING) {
            continue;
        }
        if let Some(po) = match_po_row(line) {
            po_def.entry(po).or_insert(idx + 1);
        }
    }

    let (old_po_ids, tombstoned_po_ids) = extract_po_denylist(&lines, &keys);
    let denied_po_ids: BTreeSet<String> = old_po_ids.union(&tombstoned_po_ids).cloned().collect();
    let live_po_ids: BTreeSet<String> = po_def
        .keys()
        .filter(|id| !tombstoned_po_ids.contains(*id))
        .cloned()
        .collect();
    let tombstoned_plan_pos: BTreeSet<String> = po_def
        .keys()
        .filter(|id| tombstoned_po_ids.contains(*id))
        .cloned()
        .collect();

    PlanObligationIndex {
        po_def,
        live_po_ids,
        tombstoned_plan_pos,
        old_po_ids,
        tombstoned_po_ids,
        denied_po_ids,
    }
}

fn index_section_keys(lines: &[&str]) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len());
    let mut key = String::new();
    let mut in_fence = false;
    for &line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            out.push(key.clone());
            continue;
        }
        if !in_fence && let Some(new_key) = parse_heading_key(line) {
            key = new_key;
        }
        out.push(key.clone());
    }
    out
}

fn parse_heading_key(line: &str) -> Option<String> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if !(2..=4).contains(&hashes) {
        return None;
    }
    let rest = line[hashes..].strip_prefix(' ')?;
    let rest = rest.strip_prefix("Appendix ").unwrap_or(rest);
    let b = rest.as_bytes();
    let &first = b.first()?;
    let mut pos = if first.is_ascii_digit() {
        b.iter().take_while(|c| c.is_ascii_digit()).count()
    } else if first.is_ascii_uppercase() {
        1
    } else {
        return None;
    };
    while b.get(pos) == Some(&b'.') && b.get(pos + 1).is_some_and(u8::is_ascii_digit) {
        pos += 1 + b[pos + 1..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count();
    }
    let after = rest[pos..].strip_prefix('.').unwrap_or(&rest[pos..]);
    (after.is_empty() || after.starts_with(char::is_whitespace)).then(|| rest[..pos].into())
}

fn part_of(key: &str) -> &'static str {
    let head = key.split('.').next().unwrap_or("");
    match head {
        "0" | "1" | "2" | "3" | "4" | "5" | "A" | "" => "D1",
        "6" | "7" | "8" | "9" | "10" => "D2",
        "11" | "12" | "13" | "J" => "D3",
        "14" | "21" => "D4",
        "15" | "16" | "17" | "20" => "D5",
        "18" | "19" => "D6",
        "22" | "23" | "24" | "25" | "26" => "D7",
        "27" | "28" | "29" | "30" | "31" => "D8",
        "32" | "33" | "34" | "35" | "36" | "37" | "38" => "D9",
        "39" | "40" | "41" | "42" | "B" | "D" | "G" => "D10a",
        "43" | "44" | "45" | "C" | "E" | "F" | "H" | "I" | "K" => "D10b",
        "L" => "D11",
        _ => "D1",
    }
}

fn in_section_set(key: &str, set: &[&str]) -> bool {
    set.iter().any(|&h| {
        key == h || (key.len() > h.len() && key.starts_with(h) && key.as_bytes()[h.len()] == b'.')
    })
}

/// Mirrors `PO_ROW = re.compile(r"^\|\s*[`*]*(PO-[A-Z]+-\d+)(?![0-9…–-])")`.
fn match_po_row(line: &str) -> Option<String> {
    let rest = line.strip_prefix('|')?;
    let rest = rest.trim_start();
    let rest = rest.trim_start_matches(['`', '*']);
    let after_po = rest.strip_prefix("PO-")?;
    let area_len = after_po.bytes().take_while(u8::is_ascii_uppercase).count();
    if area_len == 0 {
        return None;
    }
    let after_area = after_po[area_len..].strip_prefix('-')?;
    let digits_len = after_area.bytes().take_while(u8::is_ascii_digit).count();
    if digits_len == 0 {
        return None;
    }
    let tail = &after_area[digits_len..];
    if let Some(next_ch) = tail.chars().next()
        && (next_ch.is_ascii_digit() || matches!(next_ch, '…' | '–' | '-'))
    {
        return None;
    }
    let total_len = 3 + area_len + 1 + digits_len;
    Some(rest[..total_len].to_string())
}

fn extract_po_denylist(lines: &[&str], keys: &[String]) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut old = BTreeSet::new();
    let mut current = BTreeSet::new();
    let mut tomb = BTreeSet::new();

    for (&line, key) in lines.iter().zip(keys.iter()) {
        if key == "B.5" || key == "B.6" {
            for (token, end) in find_po_id_tokens(line) {
                let after = &line[end..];
                let ws_len = after
                    .chars()
                    .take_while(|c| c.is_whitespace())
                    .map(char::len_utf8)
                    .sum::<usize>();
                if ws_len > 0 && after[ws_len..].starts_with("tombstoned") {
                    tomb.insert(token.to_string());
                }
            }
        }
        if key == "B.5" && line.starts_with("| B") {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            if let Some(&col2) = cells.get(2) {
                for item in col2.split(" · ") {
                    let Some((lhs, rhs)) = item.split_once('←') else {
                        continue;
                    };
                    for (tok, _) in find_po_id_tokens(lhs) {
                        current.insert(tok.to_string());
                    }
                    let seg = rhs.split([',', ';']).next().unwrap_or("");
                    if seg.contains("same ID") {
                        continue;
                    }
                    for (tok, end) in find_po_id_tokens(seg) {
                        old.insert(tok.to_string());
                        let mut rest = &seg[end..];
                        if let Some(dash_pos) = tok.rfind('-') {
                            let stem = &tok[..dash_pos];
                            while let Some(after_slash) = rest.strip_prefix('/') {
                                let dlen =
                                    after_slash.bytes().take_while(u8::is_ascii_digit).count();
                                if dlen == 0 {
                                    break;
                                }
                                old.insert(format!("{stem}-{}", &after_slash[..dlen]));
                                rest = &after_slash[dlen..];
                            }
                        }
                    }
                }
            }
        } else if !in_section_set(key, HISTORICAL)
            && let Some(tok) = match_leading_po_id(line)
        {
            current.insert(tok);
        }
    }

    let old_only: BTreeSet<String> = old.difference(&current).cloned().collect();
    (old_only, tomb)
}

fn match_leading_po_id(line: &str) -> Option<String> {
    let rest = line.strip_prefix('|')?;
    let rest = rest.trim_start().trim_start_matches(['`', '*']);
    let (tok, start) = find_po_id_tokens(rest).into_iter().next()?;
    if start == tok.len() {
        Some(tok.to_string())
    } else {
        None
    }
}

/// Find all non-overlapping `PO-[A-Z0-9]+(?:-[A-Z0-9]+)*` tokens in `text`,
/// returning `(slice, end_byte_offset)`.
fn find_po_id_tokens(text: &str) -> Vec<(&str, usize)> {
    let (b, mut out, mut i) = (text.as_bytes(), Vec::new(), 0);
    let is_upnum = |c: &u8| c.is_ascii_uppercase() || c.is_ascii_digit();
    while i + 3 < b.len() {
        if &b[i..i + 3] == b"PO-" && (i == 0 || !is_upnum(&b[i - 1])) {
            let mut j = i + 3 + b[i + 3..].iter().take_while(|c| is_upnum(c)).count();
            if j > i + 3 {
                while b.get(j) == Some(&b'-') && b.get(j + 1).is_some_and(is_upnum) {
                    j += 1 + b[j + 1..].iter().take_while(|c| is_upnum(c)).count();
                }
                out.push((&text[i..j], j));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

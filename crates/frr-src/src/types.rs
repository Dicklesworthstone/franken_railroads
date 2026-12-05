//! BD-0025.1's types: identity, licence and admissibility, refusal basis, roles and access, and the
//! registry entry (`SourceEntry` v1), as quoted in BD-0025's verbatim block (plan §11.3). `SrcId`,
//! `Sha256`, `SnapshotId`, `LicenceLane`, `PrivateScope` and `RefusalBasis` are declared once in
//! `frr-core` and re-exported from the crate root.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use frr_core::digest::ContentHash;
use frr_core::key::SnapshotId;
use frr_core::lane::{LicenceLane, PartnerId, SrcId};
use frr_core::refusal::{RefusalBasis, RefusalCode, RepairRef};
use frr_core::time::CivilDate;
use serde::{Deserialize, Serialize};

// ---------- identity ----------

/// A source's schema version; a minor bump may only add columns.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaVersion {
    pub source: SrcId,
    pub major: u16,
    pub minor: u16,
}

// ---------- licence, lane, admissibility ----------

/// A design-partner data-use agreement (M-P only, OD-11). HYPOTHESIS: the plan names `DuaId` without
/// fields; it carries the partner and the agreement's reference.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuaId {
    pub partner: PartnerId,
    pub agreement: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Licence {
    /// US federal work.
    UsPublicDomain,
    /// Version read from the licence-evidence snapshot.
    OglCanada {
        version: String,
    },
    /// Text confirmed at registration (OPEN-SRC-6).
    StatCanOpen,
    CcBy4,
    /// OSM and OSM-derived data.
    Odbl1,
    /// Quarantined(TermsUnchecked) until documented terms and an internal-use decision exist, then
    /// Private(Internal) custody (LIC-1).
    NoExplicitLicence,
    /// Rules are modelled; text is never mirrored (E096).
    ModelOnly,
    PartnerDua(DuaId),
    /// Quarantined(LicenceUnknown) until evidence is recorded.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum QuarantineReason {
    LicenceUnknown,
    TermsUnchecked,
    Lic9OperatingTag,
    Od06Exposure,
    Drift(SnapshotId),
}

/// The App. J.8 X-* rows: registration refuses a match with RC-210.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DenyClass {
    Radio,
    AeiSelf,
    Ssi,
    StbConfWaybill,
    FraMgt,
    Leak,
    Railinc,
    PortalScrape,
    Amtraker,
    RowField,
    VulnRank,
}

impl DenyClass {
    pub const ALL: [Self; 11] = [
        Self::Radio,
        Self::AeiSelf,
        Self::Ssi,
        Self::StbConfWaybill,
        Self::FraMgt,
        Self::Leak,
        Self::Railinc,
        Self::PortalScrape,
        Self::Amtraker,
        Self::RowField,
        Self::VulnRank,
    ];
}

/// Acquisition and internal-use eligibility. Computed at registration, never hand-set (LIC-1). Custody
/// (lane and private scope) and publication eligibility (§37, OD-06) are separate answers (CF-04, MF-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Admissibility {
    Admitted(LicenceLane),
    Quarantined(QuarantineReason),
    ModelOnly,
    /// Never reaches a store; registration fails with RC-210.
    Excluded(DenyClass),
}

// ---------- refusal basis (R008 / MF-15; ID-48) ----------

/// Who decided, and when. HYPOTHESIS: the plan names `DecisionRef` without fields.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionRef {
    pub by: String,
    pub on: CivilDate,
}

/// One refusal with its typed bases. `owner_default` and `legal_review` are HYPOTHESIS fields: the
/// plan requires a `ProjectPolicy` basis to carry OD-10's owner-default label and an unchecked `Legal`
/// basis to stay explicitly unresolved, but names no field for either.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalRecord {
    /// RC-210 at registration; other codes at later enforcement points.
    pub code: RefusalCode,
    /// One or more; each cites the operative clause, terms or policy revision.
    pub bases: Vec<RefusalBasis>,
    pub decision: DecisionRef,
    pub repair: Option<RepairRef>,
    pub unresolved_legal: bool,
    /// The owner-default label a `ProjectPolicy` basis carries (OD-10), e.g. "OD-10".
    #[serde(default)]
    pub owner_default: Option<String>,
    /// The review that checked this record's `Legal` bases; without it they are unchecked.
    #[serde(default)]
    pub legal_review: Option<DecisionRef>,
}

// ---------- roles and access ----------

/// Exactly one per (source, slice, regime, method version).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    Calibrate,
    Validate,
    Monitor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccessMode {
    /// Page size read from the service's maxRecordCount.
    ArcGisRest {
        page_size: u32,
    },
    Soda {
        dataset: String,
    },
    StatCanWds {
        table: String,
    },
    Ckan {
        package: String,
    },
    HttpFile,
    Ftp,
    Portal,
    /// A human downloads in a browser; bot controls are never evaded.
    ManualAcquisition {
        instructions: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cadence {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Annual,
    Triennial,
    Irregular,
    Frozen { since: CivilDate },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeProbe {
    ArcGisEditDate,
    SocrataRowsUpdatedAt,
    WdsReleaseTime,
    HttpValidators,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PollPolicy {
    pub every: Duration,
    pub change_probe: ChangeProbe,
    /// EP 724: 2026-12-31; Form 55: yearly (rolling six-year view).
    pub archive_before: Option<CivilDate>,
}

// ---------- supporting types ----------

/// Registry coverage scope, not a legal regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceJurisdiction {
    Us,
    Ca,
    Mx,
    NorthAmerica,
    Osm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Layer {
    Physical,
    Rights,
    Service,
    Traffic,
    Commercial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RailObject {
    Tracks,
    Switches,
    Sidings,
    Yards,
    Facilities,
    Crossings,
    Mileposts,
    Bridges,
    Elevation,
    Traffic,
    Commodities,
    Finance,
    Rules,
}

/// An endpoint exactly as Appendix J writes it; fetchers refuse any other URL.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Endpoint(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AttributionText(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevisionPolicy {
    OverwriteInPlace,
    Versioned,
    RestatedWithNotice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VintageSemantics {
    pub reference_period: Option<String>,
    pub as_of: Option<String>,
    pub revisions: RevisionPolicy,
    pub freshness: ChangeProbe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MirrorPolicy {
    Primary,
    CheckOf(SrcId),
    SubstituteOnCellEquality(SrcId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceStatus {
    Active,
    Frozen,
    Migrating,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quirk {
    pub probe: String,
    pub observed: CivilDate,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationMark {
    V,
    VS,
    U,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub mark: VerificationMark,
    pub probes: Vec<(String, CivilDate)>,
}

/// One column of a source's schema contract. `unit` is a unit name until the units registry
/// declares `UnitRef` (HYPOTHESIS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColumnSpec {
    pub name: String,
    pub ty: String,
    pub unit: Option<String>,
    pub nullable: bool,
    #[serde(default)]
    pub null_tokens: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeySpec {
    pub fields: Vec<String>,
    pub unique_within: String,
}

/// The schema contract written at registration; a change is a new entry version. This child declares
/// the columns and keys the additive rule needs; BD-0025.2 adds granularity, unit invariants, row kinds
/// and the extent rule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaContract {
    pub columns: Vec<ColumnSpec>,
    #[serde(default)]
    pub keys: Vec<KeySpec>,
    /// The support each field is admitted at (BD-0025.2).
    #[serde(default)]
    pub granularity: Vec<crate::check::GranularityContract>,
    /// Magnitude identities checked by the `Unit` drift detector (BD-0025.2).
    #[serde(default)]
    pub unit_invariants: Vec<crate::check::UnitInvariant>,
    /// Row kinds and their discriminators (BD-0025.2).
    #[serde(default)]
    pub row_kinds: Vec<crate::check::RowKindSpec>,
    /// How the expected extent is computed (BD-0025.2; `MetadataRowCount` when unstated, HYPOTHESIS).
    #[serde(default)]
    pub extent: crate::check::ExpectedExtentRule,
}

// ---------- roles (read from RolePlans, never stored on the entry) ----------

macro_rules! hash_newtype {
    ($($name:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub ContentHash);
    )*};
}
hash_newtype!(MethodVersion, RolePlanId);

/// A regime identifier (HYPOTHESIS: a string until the regime registry declares one).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RegimeId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GroupKey(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliceSelector {
    pub states: Vec<String>,
    pub years: Vec<u16>,
    pub groups: Vec<GroupKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleAssignment {
    pub source: SrcId,
    pub slice: SliceSelector,
    pub regime: RegimeId,
    pub role: Role,
}

/// The part of a RolePlan that `SourceEntry::roles` reads: its method version and assignments.
/// BD-0025.4 declares the rest (holdouts, baseline rule, alpha schedule) and the uniqueness rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RolePlan {
    pub method: MethodVersion,
    pub assignments: Vec<RoleAssignment>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleRegistry {
    pub plans: BTreeMap<RolePlanId, RolePlan>,
}

// ---------- the registry entry ----------

/// `SourceEntry` v1. `admissibility` is computed by [`crate::registry::register`]; a TOML draft that
/// names it, or a lane, or a role, is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEntry {
    pub id: SrcId,
    pub version: u32,
    pub was: Vec<String>,
    pub title: String,
    pub publisher: String,
    pub jurisdiction: SourceJurisdiction,
    pub layers: BTreeSet<Layer>,
    pub objects: BTreeSet<RailObject>,
    pub endpoints: Vec<Endpoint>,
    pub access: AccessMode,
    pub cadence: Cadence,
    pub poll: PollPolicy,
    pub licence: Licence,
    pub licence_evidence: Option<SnapshotId>,
    /// The internal acquisition and use decision that admits a `NoExplicitLicence` source to
    /// Private(Internal) custody (HYPOTHESIS field; LIC-1 names the condition).
    pub internal_use: Option<DecisionRef>,
    pub attribution: Option<AttributionText>,
    pub admissibility: Admissibility,
    pub refusals: Vec<RefusalRecord>,
    pub schema: SchemaVersion,
    pub contract: SchemaContract,
    pub vintage: VintageSemantics,
    pub staleness_slo: Duration,
    pub mirror: MirrorPolicy,
    pub status: SourceStatus,
    pub quirks: Vec<Quirk>,
    pub verification: Verification,
}

impl SourceEntry {
    /// Role per method version, read from the RolePlans (never stored on the entry).
    pub fn roles(
        &self,
        plans: &RoleRegistry,
    ) -> Vec<(MethodVersion, SliceSelector, RegimeId, Role)> {
        plans
            .plans
            .values()
            .flat_map(|p| {
                p.assignments
                    .iter()
                    .filter(|a| a.source == self.id)
                    .map(|a| (p.method, a.slice.clone(), a.regime.clone(), a.role))
            })
            .collect()
    }
}

/// The registry: every source's versions (append-only), the role plans, and the Appendix J endpoint
/// text each entry is cross-checked against (HYPOTHESIS: the plan's `Registry` names only `entries`
/// and `roles`; App. J's table is the reference the endpoint rule needs).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    pub entries: BTreeMap<SrcId, Vec<SourceEntry>>,
    pub roles: RoleRegistry,
    pub appendix_j: BTreeMap<SrcId, Vec<Endpoint>>,
}

impl Registry {
    /// Version `v` of `id`, if registered (every version stays readable).
    pub fn get(&self, id: &SrcId, v: u32) -> Option<&SourceEntry> {
        self.entries.get(id)?.iter().find(|e| e.version == v)
    }

    /// The latest version of `id`.
    pub fn latest(&self, id: &SrcId) -> Option<&SourceEntry> {
        self.entries.get(id)?.last()
    }
}

/// The version number a registration minted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryVersion {
    pub id: SrcId,
    pub version: u32,
}

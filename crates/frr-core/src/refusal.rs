//! Single outward refusal registry, D8 families, exit codes, generated catalogue
//! and exhaustive native-error adapters (BD-0014; plan §31.6, §31.7, §32.6, App. B.6).
//!
//! Binding decisions:
//! - ID-7: every outward code is `RC-nnn`, from the single registry `registries/refusals.toml`.
//! - ID-42 (supersedes ID-16): the eight D8 families govern (`1xx..=8xx`).
//! - PO-CAB-4: exit `1` is never emitted on any path; exit `2` is usage-only with no code.
//! - PO-KERN-16: `7xx` private-actuation outcomes have no exit and never render into an
//!   actor schema, actor channel or actor-facing refusal list.

mod catalogue_gen;

use core::fmt::{self, Write as _};
use core::str::FromStr;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use toml::Value;

use crate::crs::CrsFault;
use crate::digest::Digest;
use crate::ids::{AnchorRef, BeliefRev, ClaimRef, FieldPath, PrincipalId, SchemaId, SnapshotRef};
use crate::key::{DpKey, LegalCiteRef, PolicyRevision, SnapshotId};
use crate::money::MoneyFault;
use crate::time::calendar::CalendarFault;
use crate::time::{TickInterval, UtcMillis};

/// Checked-in single refusal registry text (`registries/refusals.toml`).
pub const REFUSALS_TOML: &str = include_str!("../../../registries/refusals.toml");

/// Canonical rule names emitted by [`RefusalRegistry::parse_and_validate`] and `xtask registry-check`.
pub const RULE_ONE_EXIT: &str = "refusal/one-exit";
pub const RULE_DUPLICATE_CODE: &str = "refusal/duplicate-code";
pub const RULE_DUPLICATE_MEANING: &str = "refusal/duplicate-meaning";
pub const RULE_FORBIDDEN_EXIT: &str = "refusal/forbidden-exit";
pub const RULE_TOMBSTONE_REUSE: &str = "refusal/tombstone-reuse";
pub const RULE_FAMILY_DIGIT: &str = "refusal/family-digit";
pub const RULE_PRIVATE_FAMILY: &str = "refusal/private-family";
pub const RULE_REPAIR_SCHEMA: &str = "refusal/repair-schema";
pub const RULE_SCHEMA: &str = "registry/schema";

/// Canonical CV-6 wording for native fault variants awaiting BDX-0010 registry review.
pub const CV6_PENDING_NOTE: &str =
    "refusal (code to be registered in registries/refusals.toml by BD-0014's process; HYPOTHESIS)";

/// Outward refusal code `RC-nnn`; the hundreds digit identifies the [`RcFamily`].
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefusalCode(u16);

/// Plan alias (§31, plan line 18501; retained until operator ruling per BD-0014 Risks).
pub type RcCode = RefusalCode;

impl RefusalCode {
    pub const RC_106: Self = Self(106);
    pub const RC_525: Self = Self(525);
    pub const RC_530: Self = Self(530);
    pub const RC_531: Self = Self(531);
    pub const RC_532: Self = Self(532);
    pub const RC_608: Self = Self(608);
    pub const RC_610: Self = Self(610);
    pub const RC_720: Self = Self(720);

    /// Construct a `RefusalCode` only if `code` is in `100..=899`.
    /// Does not check whether `code` is currently active in the catalogue; use
    /// [`from_registered`](Self::from_registered) for registered codes.
    pub const fn new_in_family_range(code: u16) -> Option<Self> {
        if matches!(code, 100..=899) {
            Some(Self(code))
        } else {
            None
        }
    }

    /// Construct a `RefusalCode` only if `code` is registered as active in the compiled catalogue.
    pub fn from_registered(code: u16) -> Option<Self> {
        let candidate = Self(code);
        row(candidate).map(|_| candidate)
    }

    /// Construct a `RefusalCode` constant for the compiled generated catalogue.
    pub(crate) const fn from_generated(code: u16) -> Self {
        Self(code)
    }

    pub const fn raw(self) -> u16 {
        self.0
    }

    pub const fn hundreds(self) -> u8 {
        (self.0 / 100) as u8
    }

    pub const fn family(self) -> Option<RcFamily> {
        RcFamily::from_hundreds(self.hundreds())
    }

    pub fn code_string(self) -> String {
        format!("RC-{:03}", self.0)
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RC-{:03}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalError {
    InvalidCodeFormat(String),
    UnregisteredCode(u16),
    ForbiddenExitCode(u8),
    PrivateCodeDisclosedToActor(RefusalCode),
    NonActorCodeDisclosedToActor(RefusalCode),
    EmptyRuleRef,
}

impl fmt::Display for RefusalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCodeFormat(s) => {
                write!(
                    f,
                    "invalid refusal code `{s}` (expected `RC-100`..`RC-899`)"
                )
            }
            Self::UnregisteredCode(n) => write!(f, "unregistered refusal code RC-{n:03}"),
            Self::ForbiddenExitCode(c) => {
                write!(
                    f,
                    "forbidden exit code {c} (PO-CAB-4 forbids exit 1; valid 0 or 2..=9)"
                )
            }
            Self::PrivateCodeDisclosedToActor(c) => {
                write!(
                    f,
                    "private actuation code {c} cannot be disclosed to an actor (PO-KERN-16)"
                )
            }
            Self::NonActorCodeDisclosedToActor(c) => {
                write!(
                    f,
                    "code {c} is not disclosed on the actor channel and cannot form a PublicRefusal"
                )
            }
            Self::EmptyRuleRef => f.write_str("binding_rule RuleRef must be non-empty"),
        }
    }
}

impl std::error::Error for RefusalError {}

impl FromStr for RefusalCode {
    type Err = RefusalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some(digits) = s.strip_prefix("RC-") else {
            return Err(RefusalError::InvalidCodeFormat(s.to_owned()));
        };
        if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(RefusalError::InvalidCodeFormat(s.to_owned()));
        }
        let num: u16 = digits
            .parse()
            .map_err(|_| RefusalError::InvalidCodeFormat(s.to_owned()))?;
        Self::new_in_family_range(num).ok_or_else(|| RefusalError::InvalidCodeFormat(s.to_owned()))
    }
}

impl Serialize for RefusalCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.code_string())
    }
}

impl<'de> Deserialize<'de> for RefusalCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(de::Error::custom)
    }
}

/// Process exit code (§31.6). Exit `1` is forbidden on every path (PO-CAB-4).
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct ExitCode(pub u8);

impl<'de> Deserialize<'de> for ExitCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = u8::deserialize(deserializer)?;
        Self::new_checked(raw).map_err(de::Error::custom)
    }
}

impl ExitCode {
    pub const OK: Self = Self(0);
    pub const USAGE: Self = Self(2);
    pub const REFUSAL: Self = Self(3);
    pub const DEGRADED: Self = Self(4);
    pub const IO: Self = Self(5);
    pub const CONFLICT: Self = Self(6);
    pub const SAFETY_AUTH: Self = Self(7);
    pub const INTEGRITY: Self = Self(8);
    pub const INDETERMINATE: Self = Self(9);

    pub const fn new_checked(code: u8) -> Result<Self, RefusalError> {
        if matches!(code, 0 | 2..=9) {
            Ok(Self(code))
        } else {
            Err(RefusalError::ForbiddenExitCode(code))
        }
    }
}

/// The eight D8 refusal families (ID-42, superseding ID-16).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RcFamily {
    Domain = 1,
    Evidence = 2,
    Authority = 3,
    SafetySemantic = 4,
    Integrity = 5,
    GymProtocol = 6,
    PrivateActuation = 7,
    Qualification = 8,
}

impl RcFamily {
    pub const ALL: [Self; 8] = [
        Self::Domain,
        Self::Evidence,
        Self::Authority,
        Self::SafetySemantic,
        Self::Integrity,
        Self::GymProtocol,
        Self::PrivateActuation,
        Self::Qualification,
    ];

    pub const fn hundreds(self) -> u8 {
        self as u8
    }

    pub const fn from_hundreds(h: u8) -> Option<Self> {
        match h {
            1 => Some(Self::Domain),
            2 => Some(Self::Evidence),
            3 => Some(Self::Authority),
            4 => Some(Self::SafetySemantic),
            5 => Some(Self::Integrity),
            6 => Some(Self::GymProtocol),
            7 => Some(Self::PrivateActuation),
            8 => Some(Self::Qualification),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Domain => "Domain",
            Self::Evidence => "Evidence",
            Self::Authority => "Authority",
            Self::SafetySemantic => "SafetySemantic",
            Self::Integrity => "Integrity",
            Self::GymProtocol => "GymProtocol",
            Self::PrivateActuation => "PrivateActuation",
            Self::Qualification => "Qualification",
        }
    }

    pub fn parse_name(name: &str) -> Option<Self> {
        match name {
            "Domain" => Some(Self::Domain),
            "Evidence" => Some(Self::Evidence),
            "Authority" => Some(Self::Authority),
            "SafetySemantic" => Some(Self::SafetySemantic),
            "Integrity" => Some(Self::Integrity),
            "GymProtocol" => Some(Self::GymProtocol),
            "PrivateActuation" => Some(Self::PrivateActuation),
            "Qualification" => Some(Self::Qualification),
            _ => None,
        }
    }

    pub const fn is_private(self) -> bool {
        matches!(self, Self::PrivateActuation)
    }
}

impl fmt::Display for RcFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Default retry class copied into every `Refusal` from its registry row (§31.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RetryClass {
    Exact,
    AfterRefresh,
    After { ms: u32 },
    Never,
}

impl<'de> Deserialize<'de> for RetryClass {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RetryClassWire {
            kind: String,
            ms: Option<u32>,
        }
        let raw = RetryClassWire::deserialize(deserializer)?;
        match (raw.kind.as_str(), raw.ms) {
            ("exact", None) => Ok(Self::Exact),
            ("after_refresh", None) => Ok(Self::AfterRefresh),
            ("never", None) => Ok(Self::Never),
            ("after", Some(ms)) if ms > 0 => Ok(Self::After { ms }),
            ("after", _) => Err(de::Error::custom(
                "retry kind `after` requires positive u32 `ms`",
            )),
            ("exact" | "after_refresh" | "never", Some(_)) => Err(de::Error::custom(format!(
                "retry kind `{}` does not accept `ms`",
                raw.kind
            ))),
            (other, _) => Err(de::Error::custom(format!("unknown retry kind `{other}`"))),
        }
    }
}

impl RetryClass {
    pub fn render_doc(self) -> String {
        match self {
            Self::Exact => "exact".to_owned(),
            Self::AfterRefresh => "after_refresh".to_owned(),
            Self::After { ms } => format!("after({ms}ms)"),
            Self::Never => "never".to_owned(),
        }
    }
}

/// Disclosure audience channels (HYPOTHESIS vocabulary per BD-0014 Risks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisclosureChannel {
    Actor,
    Caller,
    ScenarioAuthor,
    Evaluator,
    Trainer,
    BugReport,
}

impl DisclosureChannel {
    pub const ALL: [Self; 6] = [
        Self::Actor,
        Self::Caller,
        Self::ScenarioAuthor,
        Self::Evaluator,
        Self::Trainer,
        Self::BugReport,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Actor => "actor",
            Self::Caller => "caller",
            Self::ScenarioAuthor => "scenario_author",
            Self::Evaluator => "evaluator",
            Self::Trainer => "trainer",
            Self::BugReport => "bug_report",
        }
    }

    pub fn parse_name(name: &str) -> Option<Self> {
        match name {
            "actor" => Some(Self::Actor),
            "caller" => Some(Self::Caller),
            "scenario_author" => Some(Self::ScenarioAuthor),
            "evaluator" => Some(Self::Evaluator),
            "trainer" => Some(Self::Trainer),
            "bug_report" => Some(Self::BugReport),
            _ => None,
        }
    }

    pub const fn is_actor_facing(self) -> bool {
        matches!(self, Self::Actor | Self::Caller)
    }
}

/// Opaque binding-rule source reference.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct RuleRef(String);

impl<'de> Deserialize<'de> for RuleRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(de::Error::custom)
    }
}

impl RuleRef {
    pub fn new(value: impl Into<String>) -> Result<Self, RefusalError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(RefusalError::EmptyRuleRef)
        } else {
            Ok(Self(value))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RuleRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Opaque authenticated handle to one immutable [`Repair`] and its binding.
/// Only `decide.propose` (built later in `frr-gym`/`frrd`) resolves it.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RepairRef(Digest);

impl RepairRef {
    pub const fn from_digest(digest: Digest) -> Self {
        Self(digest)
    }

    pub const fn digest(self) -> Digest {
        self.0
    }
}

/// Typed source, policy or legal basis attached to a [`Refusal`] (MF-15, §11.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RefusalBasis {
    Legal {
        cite: LegalCiteRef,
    },
    Contractual {
        terms: SnapshotId,
        clause: String,
    },
    Proprietary {
        holder: String,
        terms: Option<SnapshotId>,
    },
    ProjectPolicy {
        policy: PolicyRevision,
    },
}

/// Actor anchor referenced by a [`Repair`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub belief_rev: BeliefRev,
    pub snapshot: Option<SnapshotRef>,
}

/// Patch over proposal fields generated from the owning action schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalPatch {
    pub schema: SchemaId,
    pub replace: BTreeMap<FieldPath, Vec<u8>>,
}

/// One ranked repair attached to a [`Refusal`]. `rank` orders display only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repair {
    pub reference: RepairRef,
    pub rank: u8,
    pub proposer: PrincipalId,
    pub dp: DpKey,
    pub proposal: Digest,
    pub anchor: Anchor,
    pub patch: ProposalPatch,
    pub why: String,
    pub est_effect: Option<ClaimRef>,
}

/// Full structured refusal envelope value shared across Cab, Waybill and Gym surfaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    pub code: RcCode,
    pub exit: ExitCode,
    pub family: RcFamily,
    pub retry: RetryClass,
    pub message: String,
    pub binding_rule: RuleRef,
    pub as_of: TickInterval,
    pub basis: Vec<RefusalBasis>,
    pub repairs: Vec<Repair>,
    pub refs: Vec<ClaimRef>,
}

/// The actor-visible cut a public safety/domain check evaluated against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActorAnchor {
    anchor: AnchorRef,
    delivered_at: UtcMillis,
}

impl ActorAnchor {
    pub const fn new(anchor: AnchorRef, delivered_at: UtcMillis) -> Self {
        Self {
            anchor,
            delivered_at,
        }
    }

    pub const fn anchor(self) -> AnchorRef {
        self.anchor
    }

    pub const fn delivered_at(self) -> UtcMillis {
        self.delivered_at
    }
}

/// Compact display-ranked repair summary for [`PublicRefusal`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankedRepair {
    reference: RepairRef,
    rank: u8,
    proposal: Digest,
    why: String,
}

impl RankedRepair {
    pub fn new(reference: RepairRef, rank: u8, proposal: Digest, why: impl Into<String>) -> Self {
        Self {
            reference,
            rank,
            proposal,
            why: why.into(),
        }
    }

    pub const fn reference(&self) -> RepairRef {
        self.reference
    }

    pub const fn rank(&self) -> u8 {
        self.rank
    }

    pub const fn proposal(&self) -> Digest {
        self.proposal
    }

    pub fn why(&self) -> &str {
        &self.why
    }
}

/// Actor-visible refusal summary. Construction and deserialization refuse any `7xx` private code
/// (PO-KERN-16) and any code not disclosed on the `actor` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicRefusal {
    code: RefusalCode,
    binding_rule: RuleRef,
    visible_as_of: ActorAnchor,
    repairs: Vec<RankedRepair>,
}

impl<'de> Deserialize<'de> for PublicRefusal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct PublicRefusalWire {
            code: RefusalCode,
            binding_rule: RuleRef,
            visible_as_of: ActorAnchor,
            repairs: Vec<RankedRepair>,
        }
        let raw = PublicRefusalWire::deserialize(deserializer)?;
        Self::new(raw.code, raw.binding_rule, raw.visible_as_of, raw.repairs)
            .map_err(de::Error::custom)
    }
}

impl PublicRefusal {
    pub fn new(
        code: RefusalCode,
        binding_rule: RuleRef,
        visible_as_of: ActorAnchor,
        repairs: Vec<RankedRepair>,
    ) -> Result<Self, RefusalError> {
        let Some(entry) = row(code) else {
            return Err(RefusalError::UnregisteredCode(code.raw()));
        };
        if entry.family.is_private() {
            return Err(RefusalError::PrivateCodeDisclosedToActor(code));
        }
        if !entry.disclosure.contains(&DisclosureChannel::Actor) {
            return Err(RefusalError::NonActorCodeDisclosedToActor(code));
        }
        Ok(Self {
            code,
            binding_rule,
            visible_as_of,
            repairs,
        })
    }

    pub const fn code(&self) -> RefusalCode {
        self.code
    }

    pub fn binding_rule(&self) -> &RuleRef {
        &self.binding_rule
    }

    pub const fn visible_as_of(&self) -> ActorAnchor {
        self.visible_as_of
    }

    pub fn repairs(&self) -> &[RankedRepair] {
        &self.repairs
    }
}

/// Static compiled catalogue row generated from `registries/refusals.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RcRow {
    pub code: RefusalCode,
    pub family: RcFamily,
    pub meaning: &'static str,
    pub exit: Option<ExitCode>,
    pub retry: RetryClass,
    pub contexts: &'static [&'static str],
    pub disclosure: &'static [DisclosureChannel],
    pub repair_schema: &'static str,
    pub owner: &'static str,
    pub sources: &'static [&'static str],
}

/// Total lookup over the compiled refusal catalogue. Returns `None` for any unregistered code.
pub fn row(code: RefusalCode) -> Option<&'static RcRow> {
    catalogue_gen::CATALOGUE
        .binary_search_by_key(&code.raw(), |r| r.code.raw())
        .ok()
        .map(|idx| &catalogue_gen::CATALOGUE[idx])
}

/// Every active row compiled into the catalogue, sorted by numeric code.
pub fn all_rows() -> &'static [RcRow] {
    catalogue_gen::CATALOGUE
}

/// Actor-facing refusal codes compiled from the catalogue. Contains zero `7xx` codes (PO-KERN-16).
pub fn actor_refusal_codes() -> &'static [RefusalCode] {
    catalogue_gen::ACTOR_CODES
}

// ---------------------------------------------------------------------------
// Exhaustive native-error adapters & sanitized Refusal builder (BD-0014 Scope 4)
// ---------------------------------------------------------------------------

/// Result of exhaustively mapping a native core fault into the refusal vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeRefusalMapping {
    /// Mapped to an active code in `registries/refusals.toml`.
    Registered(RefusalCode),
    /// Pending BDX-0010 registry review (CV-6 wording; no unregistered code invented).
    PendingRegistryReview {
        fault_kind: &'static str,
        note: &'static str,
    },
}

/// Exhaustive native-error adapter trait. Implementations MUST match every variant explicitly
/// without a wildcard arm so adding a new native fault fails to compile until mapped.
pub trait IntoNativeRefusal {
    fn map_refusal(&self) -> NativeRefusalMapping;
}

impl IntoNativeRefusal for MoneyFault {
    fn map_refusal(&self) -> NativeRefusalMapping {
        #[cfg(feature = "mut-refusal-wildcard-adapter")]
        {
            match self {
                Self::RegistryAlias => NativeRefusalMapping::Registered(RefusalCode::RC_532),
                _ => {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-refusal-wildcard-adapter (MoneyFault wildcard mapped {self:?} to RC-525)"
                    );
                    NativeRefusalMapping::Registered(RefusalCode::RC_525)
                }
            }
        }
        #[cfg(not(feature = "mut-refusal-wildcard-adapter"))]
        {
            match self {
                Self::RegistryAlias => NativeRefusalMapping::Registered(RefusalCode::RC_532),
                Self::Overflow => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::Overflow",
                    note: CV6_PENDING_NOTE,
                },
                Self::CurrencyMismatch => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::CurrencyMismatch",
                    note: CV6_PENDING_NOTE,
                },
                Self::RateDirectionMismatch => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::RateDirectionMismatch",
                    note: CV6_PENDING_NOTE,
                },
                Self::MissingRate => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::MissingRate",
                    note: CV6_PENDING_NOTE,
                },
                Self::InexactRounding => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "MoneyFault::InexactRounding",
                    note: CV6_PENDING_NOTE,
                },
            }
        }
    }
}

impl IntoNativeRefusal for CalendarFault {
    fn map_refusal(&self) -> NativeRefusalMapping {
        #[cfg(feature = "mut-refusal-wildcard-adapter")]
        {
            match self {
                Self::UndeclaredScale => NativeRefusalMapping::Registered(RefusalCode::RC_530),
                Self::LeapSecondLabel => NativeRefusalMapping::Registered(RefusalCode::RC_531),
                _ => {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-refusal-wildcard-adapter (CalendarFault wildcard mapped {self:?} to RC-525)"
                    );
                    NativeRefusalMapping::Registered(RefusalCode::RC_525)
                }
            }
        }
        #[cfg(not(feature = "mut-refusal-wildcard-adapter"))]
        {
            match self {
                Self::UndeclaredScale => NativeRefusalMapping::Registered(RefusalCode::RC_530),
                Self::LeapSecondLabel => NativeRefusalMapping::Registered(RefusalCode::RC_531),
                Self::UnknownZoneRules => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CalendarFault::UnknownZoneRules",
                    note: CV6_PENDING_NOTE,
                },
                Self::AmbiguousLocalTime => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CalendarFault::AmbiguousLocalTime",
                    note: CV6_PENDING_NOTE,
                },
                Self::NonexistentLocalTime => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CalendarFault::NonexistentLocalTime",
                    note: CV6_PENDING_NOTE,
                },
                Self::OutsideRuleRevision => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CalendarFault::OutsideRuleRevision",
                    note: CV6_PENDING_NOTE,
                },
            }
        }
    }
}

impl IntoNativeRefusal for CrsFault {
    fn map_refusal(&self) -> NativeRefusalMapping {
        #[cfg(feature = "mut-refusal-wildcard-adapter")]
        {
            match self {
                Self::DatumMixWithoutTransform => {
                    NativeRefusalMapping::Registered(RefusalCode::RC_106)
                }
                _ => {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-refusal-wildcard-adapter (CrsFault wildcard mapped {self:?} to RC-525)"
                    );
                    NativeRefusalMapping::Registered(RefusalCode::RC_525)
                }
            }
        }
        #[cfg(not(feature = "mut-refusal-wildcard-adapter"))]
        {
            match self {
                Self::DatumMixWithoutTransform => {
                    NativeRefusalMapping::Registered(RefusalCode::RC_106)
                }
                Self::UnregisteredFrame => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CrsFault::UnregisteredFrame",
                    note: CV6_PENDING_NOTE,
                },
                Self::UnknownProjection => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CrsFault::UnknownProjection",
                    note: CV6_PENDING_NOTE,
                },
                Self::MissingEpoch => NativeRefusalMapping::PendingRegistryReview {
                    fault_kind: "CrsFault::MissingEpoch",
                    note: CV6_PENDING_NOTE,
                },
            }
        }
    }
}

/// Native fault paired with optional audit-only raw upstream text.
/// `raw_upstream` is strictly for internal diagnostics and NEVER enters a produced [`Refusal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeErrorContext<E> {
    pub fault: E,
    pub raw_upstream: Option<String>,
}

impl<E> NativeErrorContext<E> {
    pub fn new(fault: E, raw_upstream: Option<String>) -> Self {
        Self {
            fault,
            raw_upstream,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeRefusalError {
    PendingRegistryReview {
        fault_kind: &'static str,
        note: &'static str,
    },
    UnregisteredCode(RefusalCode),
    PrivateOutcomeHasNoActorRefusal(RefusalCode),
}

impl fmt::Display for NativeRefusalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PendingRegistryReview { fault_kind, note } => {
                write!(f, "{fault_kind}: {note}")
            }
            Self::UnregisteredCode(code) => write!(f, "unregistered refusal code {code}"),
            Self::PrivateOutcomeHasNoActorRefusal(code) => {
                write!(
                    f,
                    "private actuation code {code} has no actor refusal envelope"
                )
            }
        }
    }
}

impl std::error::Error for NativeRefusalError {}

/// Construct a sanitized [`Refusal`] from a native fault context.
/// Uses ONLY the compiled catalogue's canonical meaning, exit, family and retry class;
/// `ctx.raw_upstream` is never copied into `Refusal.message` or `Refusal.basis`.
pub fn refusal_from_native<E: IntoNativeRefusal>(
    ctx: &NativeErrorContext<E>,
    binding_rule: RuleRef,
    as_of: TickInterval,
    basis: Vec<RefusalBasis>,
    repairs: Vec<Repair>,
    refs: Vec<ClaimRef>,
) -> Result<Refusal, NativeRefusalError> {
    let code = match ctx.fault.map_refusal() {
        NativeRefusalMapping::Registered(code) => code,
        NativeRefusalMapping::PendingRegistryReview { fault_kind, note } => {
            return Err(NativeRefusalError::PendingRegistryReview { fault_kind, note });
        }
    };
    let entry = row(code).ok_or(NativeRefusalError::UnregisteredCode(code))?;
    let Some(exit) = entry.exit else {
        return Err(NativeRefusalError::PrivateOutcomeHasNoActorRefusal(code));
    };
    Ok(Refusal {
        code,
        exit,
        family: entry.family,
        retry: entry.retry,
        message: entry.meaning.to_owned(),
        binding_rule,
        as_of,
        basis,
        repairs,
        refs,
    })
}

// ---------------------------------------------------------------------------
// TOML registry parser, validator and deterministic generator (BD-0014 Scope 1 & 3)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RegistryViolation {
    pub rule: &'static str,
    pub detail: String,
}

impl RegistryViolation {
    fn new(rule: &'static str, detail: impl Into<String>) -> Self {
        Self {
            rule,
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairSchemaRow {
    pub id: String,
    pub kind: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilySpecRow {
    pub family: RcFamily,
    pub hundreds: u8,
    pub default_exit: Option<ExitCode>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitCodeSpecRow {
    pub code: ExitCode,
    pub meaning: String,
    pub codes_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TombstoneRow {
    pub code: u16,
    pub successor: u16,
    pub reason: String,
    pub owner: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenumberingRow {
    pub from_label: String,
    pub to_codes: Vec<u16>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservedBlockRow {
    pub start: u16,
    pub end: u16,
    pub family: RcFamily,
    pub owner: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalSpecRow {
    pub code: RefusalCode,
    pub family: RcFamily,
    pub meaning: String,
    pub exit: Option<ExitCode>,
    pub retry: RetryClass,
    pub contexts: Vec<String>,
    pub disclosure: Vec<DisclosureChannel>,
    pub repair_schema: String,
    pub owner: String,
    pub sources: Vec<String>,
}

/// Validated in-memory representation of `registries/refusals.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalRegistry {
    pub schema_version: u32,
    pub repair_schemas: BTreeMap<String, RepairSchemaRow>,
    pub families: BTreeMap<u8, FamilySpecRow>,
    pub exit_codes: BTreeMap<u8, ExitCodeSpecRow>,
    pub tombstones: BTreeMap<u16, TombstoneRow>,
    pub renumberings: Vec<RenumberingRow>,
    pub reserved_blocks: Vec<ReservedBlockRow>,
    pub rows: BTreeMap<u16, RefusalSpecRow>,
}

/// All five deterministic artifacts generated from `registries/refusals.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedArtifacts {
    pub catalogue_rs: String,
    pub exit_table_md: String,
    pub family_table_md: String,
    pub doc_md: String,
    pub surfaces_toml: String,
}

fn req_str(
    tbl: &toml::Table,
    key: &str,
    ctx: &str,
    out: &mut Vec<RegistryViolation>,
) -> Option<String> {
    match tbl.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(Value::String(_)) => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: `{key}` must be non-empty"),
            ));
            None
        }
        Some(_) => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: `{key}` must be a string"),
            ));
            None
        }
        None => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: missing required field `{key}`"),
            ));
            None
        }
    }
}

fn req_u16(
    tbl: &toml::Table,
    key: &str,
    ctx: &str,
    out: &mut Vec<RegistryViolation>,
) -> Option<u16> {
    match tbl.get(key) {
        Some(Value::Integer(n)) if (0..=i64::from(u16::MAX)).contains(n) => Some(*n as u16),
        Some(_) => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: `{key}` must be a u16 integer"),
            ));
            None
        }
        None => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: missing required field `{key}`"),
            ));
            None
        }
    }
}

fn req_str_array(
    tbl: &toml::Table,
    key: &str,
    ctx: &str,
    non_empty: bool,
    out: &mut Vec<RegistryViolation>,
) -> Option<Vec<String>> {
    let Some(val) = tbl.get(key) else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("{ctx}: missing required field `{key}`"),
        ));
        return None;
    };
    let Some(arr) = val.as_array() else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("{ctx}: `{key}` must be a string array"),
        ));
        return None;
    };
    let mut items = Vec::with_capacity(arr.len());
    for v in arr {
        match v.as_str() {
            Some(s) if !s.trim().is_empty() => items.push(s.to_owned()),
            _ => {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("{ctx}: `{key}` entries must be non-empty strings"),
                ));
                return None;
            }
        }
    }
    if non_empty && items.is_empty() {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("{ctx}: `{key}` must not be empty"),
        ));
        return None;
    }
    Some(items)
}

fn check_allowed_keys(
    tbl: &toml::Table,
    allowed: &[&str],
    ctx: &str,
    out: &mut Vec<RegistryViolation>,
) {
    for key in tbl.keys() {
        if !allowed.contains(&key.as_str()) {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: unknown key `{key}`"),
            ));
        }
    }
}

fn parse_retry(
    tbl: &toml::Table,
    ctx: &str,
    out: &mut Vec<RegistryViolation>,
) -> Option<RetryClass> {
    let Some(val) = tbl.get("retry") else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("{ctx}: missing required field `retry`"),
        ));
        return None;
    };
    let Some(rt) = val.as_table() else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("{ctx}: `retry` must be a table"),
        ));
        return None;
    };
    let retry_ctx = format!("{ctx}.retry");
    let kind = rt.get("kind").and_then(Value::as_str).unwrap_or("");
    match kind {
        "exact" => {
            check_allowed_keys(rt, &["kind"], &retry_ctx, out);
            Some(RetryClass::Exact)
        }
        "after_refresh" => {
            check_allowed_keys(rt, &["kind"], &retry_ctx, out);
            Some(RetryClass::AfterRefresh)
        }
        "never" => {
            check_allowed_keys(rt, &["kind"], &retry_ctx, out);
            Some(RetryClass::Never)
        }
        "after" => {
            check_allowed_keys(rt, &["kind", "ms"], &retry_ctx, out);
            match rt.get("ms") {
                Some(Value::Integer(ms)) if *ms > 0 && *ms <= i64::from(u32::MAX) => {
                    Some(RetryClass::After { ms: *ms as u32 })
                }
                _ => {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: retry kind `after` requires positive u32 `ms`"),
                    ));
                    None
                }
            }
        }
        other => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{ctx}: unknown retry kind `{other}`"),
            ));
            None
        }
    }
}

fn parse_exit_field(
    tbl: &toml::Table,
    code: RefusalCode,
    family: Option<RcFamily>,
    code_label: &str,
    out: &mut Vec<RegistryViolation>,
) -> Option<ExitCode> {
    let is_private = family.is_some_and(RcFamily::is_private) || code.hundreds() == 7;
    if tbl.contains_key("exits") {
        out.push(RegistryViolation::new(
            RULE_ONE_EXIT,
            format!(
                "{code_label}: multiple exits declared via `exits`; every code has at most one exit"
            ),
        ));
        return None;
    }
    match tbl.get("exit") {
        None => {
            if family.is_some_and(|f| !f.is_private()) && code.hundreds() != 7 {
                out.push(RegistryViolation::new(
                    RULE_ONE_EXIT,
                    format!("{code_label}: non-7xx active code must declare exactly one exit"),
                ));
            }
            None
        }
        Some(Value::Array(arr)) => {
            out.push(RegistryViolation::new(
                RULE_ONE_EXIT,
                format!(
                    "{code_label}: carries {} exits; every code must have exactly one exit",
                    arr.len()
                ),
            ));
            None
        }
        Some(Value::Integer(n)) => {
            if is_private {
                out.push(RegistryViolation::new(
                    RULE_ONE_EXIT,
                    format!(
                        "{code_label}: 7xx PrivateActuation outcome must not declare an exit code"
                    ),
                ));
                return None;
            }
            if *n == 1 {
                out.push(RegistryViolation::new(
                    RULE_FORBIDDEN_EXIT,
                    format!("{code_label}: exit 1 is permanently forbidden (PO-CAB-4)"),
                ));
                return None;
            }
            if *n == 2 {
                out.push(RegistryViolation::new(
                    RULE_FORBIDDEN_EXIT,
                    format!("{code_label}: exit 2 is usage-only with no refusal code (CV-3)"),
                ));
                return None;
            }
            if !(3..=9).contains(n) {
                out.push(RegistryViolation::new(
                    RULE_FORBIDDEN_EXIT,
                    format!("{code_label}: exit {n} outside permitted refusal exit range 3..=9"),
                ));
                return None;
            }
            Some(ExitCode(*n as u8))
        }
        Some(_) => {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{code_label}: `exit` must be an integer"),
            ));
            None
        }
    }
}

impl RefusalRegistry {
    /// Parse and validate `registries/refusals.toml` text against every BD-0014 invariant.
    pub fn parse_and_validate(toml_text: &str) -> Result<Self, Vec<RegistryViolation>> {
        let mut out = Vec::new();
        let doc: toml::Table = match toml_text.parse() {
            Ok(t) => t,
            Err(err) => {
                return Err(vec![RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("malformed TOML: {err}"),
                )]);
            }
        };

        let allowed_top = [
            "schema_version",
            "repair_schema",
            "family",
            "exit_code",
            "tombstone",
            "renumbering",
            "reserved_block",
            "refusal",
        ];
        for key in doc.keys() {
            if !allowed_top.contains(&key.as_str()) {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("unknown top-level key `{key}`"),
                ));
            }
        }

        let schema_version = match doc.get("schema_version") {
            Some(Value::Integer(1)) => 1u32,
            Some(Value::Integer(v)) => {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("unsupported schema_version {v} (expected 1)"),
                ));
                0
            }
            _ => {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    "missing or invalid integer `schema_version`",
                ));
                0
            }
        };

        let mut repair_schemas = BTreeMap::new();
        for (i, tbl) in table_rows(&doc, "repair_schema", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("repair_schema[{i}]");
            check_allowed_keys(tbl, &["id", "kind", "description"], &ctx, &mut out);
            let id = req_str(tbl, "id", &ctx, &mut out);
            let kind = req_str(tbl, "kind", &ctx, &mut out);
            let description = req_str(tbl, "description", &ctx, &mut out);
            if let (Some(id), Some(kind), Some(description)) = (id, kind, description) {
                if !matches!(kind.as_str(), "none" | "proposal_patch" | "next_action") {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: unknown repair_schema kind `{kind}`"),
                    ));
                } else if repair_schemas
                    .insert(
                        id.clone(),
                        RepairSchemaRow {
                            id: id.clone(),
                            kind,
                            description,
                        },
                    )
                    .is_some()
                {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: duplicate repair_schema `{id}`"),
                    ));
                }
            }
        }

        let mut families = BTreeMap::new();
        for (i, tbl) in table_rows(&doc, "family", &mut out).into_iter().enumerate() {
            let ctx = format!("family[{i}]");
            check_allowed_keys(
                tbl,
                &["name", "hundreds", "default_exit", "description"],
                &ctx,
                &mut out,
            );
            let name = req_str(tbl, "name", &ctx, &mut out);
            let hundreds_u16 = req_u16(tbl, "hundreds", &ctx, &mut out);
            let description = req_str(tbl, "description", &ctx, &mut out);
            let default_exit = match tbl.get("default_exit") {
                None => None,
                Some(Value::Integer(n)) if (3..=9).contains(n) => Some(ExitCode(*n as u8)),
                Some(Value::Integer(n)) => {
                    out.push(RegistryViolation::new(
                        RULE_FORBIDDEN_EXIT,
                        format!("{ctx}: invalid family default_exit {n}"),
                    ));
                    None
                }
                Some(_) => {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: `default_exit` must be an integer"),
                    ));
                    None
                }
            };
            if let (Some(name), Some(hundreds_raw), Some(description)) =
                (name, hundreds_u16, description)
            {
                let Some(family) = RcFamily::parse_name(&name) else {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: unknown D8 family `{name}`"),
                    ));
                    continue;
                };
                if u16::from(family.hundreds()) != hundreds_raw {
                    out.push(RegistryViolation::new(
                        RULE_FAMILY_DIGIT,
                        format!(
                            "{ctx}: family `{name}` must have hundreds={} (got {hundreds_raw})",
                            family.hundreds()
                        ),
                    ));
                    continue;
                }
                let hundreds = family.hundreds();
                if family.is_private() && default_exit.is_some() {
                    out.push(RegistryViolation::new(
                        RULE_ONE_EXIT,
                        format!("{ctx}: PrivateActuation family must not declare default_exit"),
                    ));
                }
                if families
                    .insert(
                        hundreds,
                        FamilySpecRow {
                            family,
                            hundreds,
                            default_exit,
                            description,
                        },
                    )
                    .is_some()
                {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: duplicate D8 family row `{name}` ({hundreds}xx)"),
                    ));
                }
            }
        }
        for fam in RcFamily::ALL {
            if !families.contains_key(&fam.hundreds()) {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!(
                        "missing D8 family row for `{}` ({}xx)",
                        fam.as_str(),
                        fam.hundreds()
                    ),
                ));
            }
        }

        let mut exit_codes = BTreeMap::new();
        for (i, tbl) in table_rows(&doc, "exit_code", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("exit_code[{i}]");
            check_allowed_keys(tbl, &["code", "meaning", "codes_summary"], &ctx, &mut out);
            let code_raw = match tbl.get("code") {
                Some(Value::Integer(n)) => Some(*n),
                Some(_) => {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: `code` must be an integer"),
                    ));
                    None
                }
                None => {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: missing required field `code`"),
                    ));
                    None
                }
            };
            let meaning = req_str(tbl, "meaning", &ctx, &mut out);
            let codes_summary = req_str(tbl, "codes_summary", &ctx, &mut out);
            if let (Some(c), Some(meaning), Some(codes_summary)) =
                (code_raw, meaning, codes_summary)
            {
                if c == 1 {
                    out.push(RegistryViolation::new(
                        RULE_FORBIDDEN_EXIT,
                        format!("{ctx}: exit 1 is permanently forbidden (PO-CAB-4)"),
                    ));
                    continue;
                }
                let Some(exit) = u8::try_from(c)
                    .ok()
                    .and_then(|b| ExitCode::new_checked(b).ok())
                else {
                    out.push(RegistryViolation::new(
                        RULE_FORBIDDEN_EXIT,
                        format!("{ctx}: exit code {c} outside 0 or 2..=9"),
                    ));
                    continue;
                };
                if exit_codes
                    .insert(
                        exit.0,
                        ExitCodeSpecRow {
                            code: exit,
                            meaning,
                            codes_summary,
                        },
                    )
                    .is_some()
                {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: duplicate exit_code row for exit {}", exit.0),
                    ));
                }
            }
        }
        for required_exit in [0u8, 2, 3, 4, 5, 6, 7, 8, 9] {
            if !exit_codes.contains_key(&required_exit) {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("missing §31.6 exit_code row for exit {required_exit}"),
                ));
            }
        }

        let mut tombstones = BTreeMap::new();
        for (i, tbl) in table_rows(&doc, "tombstone", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("tombstone[{i}]");
            check_allowed_keys(
                tbl,
                &["code", "successor", "reason", "owner"],
                &ctx,
                &mut out,
            );
            let code = req_u16(tbl, "code", &ctx, &mut out);
            let successor = req_u16(tbl, "successor", &ctx, &mut out);
            let reason = req_str(tbl, "reason", &ctx, &mut out);
            let owner = req_str(tbl, "owner", &ctx, &mut out);
            if let (Some(code), Some(successor), Some(reason), Some(owner)) =
                (code, successor, reason, owner)
            {
                if RefusalCode::new_in_family_range(code).is_none() {
                    out.push(RegistryViolation::new(
                        RULE_FAMILY_DIGIT,
                        format!("{ctx}: tombstone code {code} outside D8 family range 100..=899"),
                    ));
                    continue;
                }
                if code == successor {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: tombstone RC-{code:03} cannot be its own successor"),
                    ));
                    continue;
                }
                if tombstones
                    .insert(
                        code,
                        TombstoneRow {
                            code,
                            successor,
                            reason,
                            owner,
                        },
                    )
                    .is_some()
                {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: duplicate tombstone row for RC-{code:03}"),
                    ));
                }
            }
        }

        let mut renumberings = Vec::new();
        for (i, tbl) in table_rows(&doc, "renumbering", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("renumbering[{i}]");
            check_allowed_keys(tbl, &["from_label", "to_codes", "note"], &ctx, &mut out);
            let from_label = req_str(tbl, "from_label", &ctx, &mut out);
            let note = req_str(tbl, "note", &ctx, &mut out);
            let to_codes = match tbl.get("to_codes").and_then(Value::as_array) {
                Some(arr) if !arr.is_empty() => {
                    let mut parsed = Vec::with_capacity(arr.len());
                    for v in arr {
                        if let Some(n) = v.as_integer().filter(|n| (100..=899).contains(n)) {
                            parsed.push(n as u16);
                        } else {
                            out.push(RegistryViolation::new(
                                RULE_SCHEMA,
                                format!("{ctx}: `to_codes` entries must be integers in 100..=899"),
                            ));
                        }
                    }
                    Some(parsed)
                }
                _ => {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: `to_codes` must be a non-empty integer array"),
                    ));
                    None
                }
            };
            if let (Some(from_label), Some(to_codes), Some(note)) = (from_label, to_codes, note) {
                renumberings.push(RenumberingRow {
                    from_label,
                    to_codes,
                    note,
                });
            }
        }

        let mut reserved_blocks: Vec<ReservedBlockRow> = Vec::new();
        for (i, tbl) in table_rows(&doc, "reserved_block", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("reserved_block[{i}]");
            check_allowed_keys(
                tbl,
                &["start", "end", "family", "status", "owner", "note"],
                &ctx,
                &mut out,
            );
            let start = req_u16(tbl, "start", &ctx, &mut out);
            let end = req_u16(tbl, "end", &ctx, &mut out);
            let fam_str = req_str(tbl, "family", &ctx, &mut out);
            let status = req_str(tbl, "status", &ctx, &mut out);
            let owner = req_str(tbl, "owner", &ctx, &mut out);
            let note = req_str(tbl, "note", &ctx, &mut out);
            if status.as_deref() != Some("unassigned") {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("{ctx}: reserved_block `status` must be `unassigned`"),
                ));
            }
            if let (Some(start), Some(end), Some(fam_str), Some(owner), Some(note)) =
                (start, end, fam_str, owner, note)
            {
                let Some(family) = RcFamily::parse_name(&fam_str) else {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{ctx}: unknown family `{fam_str}`"),
                    ));
                    continue;
                };
                if start > end
                    || (start / 100) != u16::from(family.hundreds())
                    || (end / 100) != u16::from(family.hundreds())
                {
                    out.push(RegistryViolation::new(
                        RULE_FAMILY_DIGIT,
                        format!(
                            "{ctx}: block RC-{start:03}..RC-{end:03} invalid for family {}",
                            family.as_str()
                        ),
                    ));
                    continue;
                }
                for prev in &reserved_blocks {
                    if start <= prev.end && prev.start <= end {
                        out.push(RegistryViolation::new(
                            RULE_SCHEMA,
                            format!(
                                "{ctx}: reserved block RC-{start:03}..RC-{end:03} overlaps RC-{:03}..RC-{:03}",
                                prev.start, prev.end
                            ),
                        ));
                    }
                }
                reserved_blocks.push(ReservedBlockRow {
                    start,
                    end,
                    family,
                    owner,
                    note,
                });
            }
        }

        let mut rows: BTreeMap<u16, RefusalSpecRow> = BTreeMap::new();
        for (i, tbl) in table_rows(&doc, "refusal", &mut out)
            .into_iter()
            .enumerate()
        {
            let ctx = format!("refusal[{i}]");
            let Some(code_num) = req_u16(tbl, "code", &ctx, &mut out) else {
                continue;
            };
            let code_label = format!("RC-{code_num:03}");
            check_allowed_keys(
                tbl,
                &[
                    "code",
                    "family",
                    "meaning",
                    "meanings",
                    "exit",
                    "exits",
                    "retry",
                    "contexts",
                    "disclosure",
                    "repair_schema",
                    "owner",
                    "sources",
                    "status",
                ],
                &code_label,
                &mut out,
            );
            let Some(code) = RefusalCode::new_in_family_range(code_num) else {
                out.push(RegistryViolation::new(
                    RULE_FAMILY_DIGIT,
                    format!("{code_label}: code {code_num} outside D8 family range 100..=899"),
                ));
                continue;
            };

            let status = req_str(tbl, "status", &code_label, &mut out);
            if status.as_deref() != Some("active") {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!("{code_label}: [[refusal]] row must have status = \"active\""),
                ));
            }

            let family = req_str(tbl, "family", &code_label, &mut out).and_then(|name| {
                let parsed = RcFamily::parse_name(&name);
                if parsed.is_none() {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!("{code_label}: unknown family `{name}`"),
                    ));
                }
                parsed
            });

            if let Some(fam) = family
                && code.hundreds() != fam.hundreds()
            {
                out.push(RegistryViolation::new(
                    RULE_FAMILY_DIGIT,
                    format!(
                        "{code_label}: hundreds digit {} disagrees with declared family {} ({}xx)",
                        code.hundreds(),
                        fam.as_str(),
                        fam.hundreds()
                    ),
                ));
            }

            if let Some(tomb) = tombstones.get(&code_num) {
                out.push(RegistryViolation::new(
                    RULE_TOMBSTONE_REUSE,
                    format!(
                        "{code_label}: reuses tombstoned code (successor RC-{:03}: {})",
                        tomb.successor, tomb.reason
                    ),
                ));
            }
            for blk in &reserved_blocks {
                if (blk.start..=blk.end).contains(&code_num) {
                    out.push(RegistryViolation::new(
                        RULE_TOMBSTONE_REUSE,
                        format!(
                            "{code_label}: lies in unassigned reserved block RC-{:03}..RC-{:03} ({})",
                            blk.start, blk.end, blk.note
                        ),
                    ));
                }
            }

            let meaning = if tbl.contains_key("meanings") {
                out.push(RegistryViolation::new(
                    RULE_DUPLICATE_MEANING,
                    format!("{code_label}: declares multiple meanings via `meanings`"),
                ));
                None
            } else {
                match tbl.get("meaning") {
                    Some(Value::Array(_)) => {
                        out.push(RegistryViolation::new(
                            RULE_DUPLICATE_MEANING,
                            format!("{code_label}: `meaning` carries multiple values; every code has one meaning"),
                        ));
                        None
                    }
                    _ => req_str(tbl, "meaning", &code_label, &mut out),
                }
            };

            let exit = parse_exit_field(tbl, code, family, &code_label, &mut out);
            let retry = parse_retry(tbl, &code_label, &mut out);
            let contexts = req_str_array(tbl, "contexts", &code_label, true, &mut out);
            let disclosure_raw = req_str_array(tbl, "disclosure", &code_label, true, &mut out);
            let repair_schema = req_str(tbl, "repair_schema", &code_label, &mut out);
            let owner = req_str(tbl, "owner", &code_label, &mut out);
            let sources = req_str_array(tbl, "sources", &code_label, false, &mut out);

            if let Some(ref src_list) = sources {
                for rn in &renumberings {
                    if let Some(old_code) = legacy_rc_code(&rn.from_label)
                        && old_code == code_num
                        && !rn.to_codes.contains(&code_num)
                        && src_list.iter().any(|s| s == &rn.from_label)
                    {
                        let targets = rn
                            .to_codes
                            .iter()
                            .map(|c| format!("RC-{c:03}"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        out.push(RegistryViolation::new(
                            RULE_TOMBSTONE_REUSE,
                            format!(
                                "{code_label}: reuses retired legacy meaning `{}` (successor {targets}: {})",
                                rn.from_label, rn.note
                            ),
                        ));
                    }
                }
            }

            let mut disclosure = Vec::new();
            if let Some(raw_list) = disclosure_raw {
                for item in raw_list {
                    match DisclosureChannel::parse_name(&item) {
                        Some(ch) => {
                            if (family.is_some_and(RcFamily::is_private) || code.hundreds() == 7)
                                && ch.is_actor_facing()
                            {
                                out.push(RegistryViolation::new(
                                    RULE_PRIVATE_FAMILY,
                                    format!(
                                        "{code_label}: 7xx PrivateActuation code cannot be disclosed to `{}` (PO-KERN-16)",
                                        ch.as_str()
                                    ),
                                ));
                            }
                            if !disclosure.contains(&ch) {
                                disclosure.push(ch);
                            }
                        }
                        None => out.push(RegistryViolation::new(
                            RULE_SCHEMA,
                            format!("{code_label}: unknown disclosure channel `{item}`"),
                        )),
                    }
                }
            }

            if let Some(ref rs) = repair_schema
                && !repair_schemas.contains_key(rs)
            {
                out.push(RegistryViolation::new(
                    RULE_REPAIR_SCHEMA,
                    format!("{code_label}: unresolved repair_schema `{rs}`"),
                ));
            }

            if let Some(existing) = rows.get(&code_num) {
                if existing.exit != exit {
                    out.push(RegistryViolation::new(
                        RULE_ONE_EXIT,
                        format!(
                            "{code_label}: duplicate row declares conflicting exit {:?} vs {:?}",
                            existing.exit, exit
                        ),
                    ));
                }
                if meaning.as_deref().is_some_and(|m| m != existing.meaning) {
                    out.push(RegistryViolation::new(
                        RULE_DUPLICATE_MEANING,
                        format!("{code_label}: duplicate row declares a second meaning"),
                    ));
                }
                out.push(RegistryViolation::new(
                    RULE_DUPLICATE_CODE,
                    format!(
                        "{code_label}: code appears more than once in registries/refusals.toml"
                    ),
                ));
                continue;
            }

            if let (
                Some(family),
                Some(meaning),
                Some(retry),
                Some(contexts),
                Some(repair_schema),
                Some(owner),
                Some(sources),
            ) = (
                family,
                meaning,
                retry,
                contexts,
                repair_schema,
                owner,
                sources,
            ) {
                rows.insert(
                    code_num,
                    RefusalSpecRow {
                        code,
                        family,
                        meaning,
                        exit,
                        retry,
                        contexts,
                        disclosure,
                        repair_schema,
                        owner,
                        sources,
                    },
                );
            }
        }

        if rows.is_empty() {
            out.push(RegistryViolation::new(
                RULE_SCHEMA,
                "refusals.toml must contain at least one active [[refusal]] row",
            ));
        }

        for tomb in tombstones.values() {
            if !rows.contains_key(&tomb.successor) {
                out.push(RegistryViolation::new(
                    RULE_SCHEMA,
                    format!(
                        "tombstone RC-{:03} points to unregistered successor RC-{:03}",
                        tomb.code, tomb.successor
                    ),
                ));
            }
        }
        for rn in &renumberings {
            for &target in &rn.to_codes {
                if !rows.contains_key(&target) {
                    out.push(RegistryViolation::new(
                        RULE_SCHEMA,
                        format!(
                            "renumbering `{}` points to unregistered target code RC-{target:03}",
                            rn.from_label
                        ),
                    ));
                }
            }
        }

        out.sort();
        out.dedup();
        if !out.is_empty() {
            return Err(out);
        }

        Ok(Self {
            schema_version,
            repair_schemas,
            families,
            exit_codes,
            tombstones,
            renumberings,
            reserved_blocks,
            rows,
        })
    }

    /// Generate the actor-facing refusal list, refusing any 7xx code (PO-KERN-16).
    pub fn actor_surface_codes(&self) -> Result<Vec<RefusalCode>, RegistryViolation> {
        let mut codes = Vec::new();
        for row in self.rows.values() {
            if row.disclosure.contains(&DisclosureChannel::Actor) {
                if row.family.is_private() {
                    return Err(RegistryViolation::new(
                        RULE_PRIVATE_FAMILY,
                        format!(
                            "{}: refused rendering 7xx private code into actor list (PO-KERN-16)",
                            row.code
                        ),
                    ));
                }
                codes.push(row.code);
            }
        }
        Ok(codes)
    }

    /// Deterministically generate all five committed outputs from this validated registry.
    pub fn generate_artifacts(&self) -> Result<GeneratedArtifacts, RegistryViolation> {
        let actor_codes = self.actor_surface_codes()?;
        let catalogue_rs = self.render_catalogue_rs(&actor_codes);
        let exit_table_md = self.render_exit_table_md();
        let family_table_md = self.render_family_table_md();
        let doc_md = self.render_doc_md(&exit_table_md, &family_table_md);
        let surfaces_toml = self.render_surfaces_toml(&actor_codes)?;
        Ok(GeneratedArtifacts {
            catalogue_rs,
            exit_table_md,
            family_table_md,
            doc_md,
            surfaces_toml,
        })
    }

    fn render_catalogue_rs(&self, actor_codes: &[RefusalCode]) -> String {
        let mut s = String::new();
        s.push_str("// @generated by `cargo xtask gen-refusals --write` from `registries/refusals.toml`.\n");
        s.push_str(
            "// Do not edit by hand; CI regenerates and fails on any byte diff (BD-0014).\n\n",
        );
        s.push_str("use super::{DisclosureChannel, ExitCode, RcFamily, RcRow, RefusalCode, RetryClass};\n\n");
        s.push_str("pub(super) const CATALOGUE: &[RcRow] = &[\n");
        for row in self.rows.values() {
            let exit_expr = match row.exit {
                Some(e) => format!("Some(ExitCode({}))", e.0),
                None => "None".to_owned(),
            };
            let retry_expr = match row.retry {
                RetryClass::Exact => "RetryClass::Exact".to_owned(),
                RetryClass::AfterRefresh => "RetryClass::AfterRefresh".to_owned(),
                RetryClass::After { ms } => format!("RetryClass::After {{ ms: {ms} }}"),
                RetryClass::Never => "RetryClass::Never".to_owned(),
            };
            let ctx_items: Vec<String> = row.contexts.iter().map(|c| format!("{c:?}")).collect();
            let disc_items: Vec<String> = row
                .disclosure
                .iter()
                .map(|d| format!("DisclosureChannel::{d:?}"))
                .collect();
            let src_items: Vec<String> = row.sources.iter().map(|src| format!("{src:?}")).collect();
            let _ = writeln!(s, "    RcRow {{");
            let _ = writeln!(
                s,
                "        code: RefusalCode::from_generated({}),",
                row.code.raw()
            );
            let _ = writeln!(s, "        family: RcFamily::{:?},", row.family);
            let _ = writeln!(s, "        meaning: {:?},", row.meaning);
            let _ = writeln!(s, "        exit: {exit_expr},");
            let _ = writeln!(s, "        retry: {retry_expr},");
            write_slice_field(&mut s, "contexts", &ctx_items);
            write_slice_field(&mut s, "disclosure", &disc_items);
            let _ = writeln!(s, "        repair_schema: {:?},", row.repair_schema);
            let _ = writeln!(s, "        owner: {:?},", row.owner);
            write_slice_field(&mut s, "sources", &src_items);
            let _ = writeln!(s, "    }},");
        }
        s.push_str("];\n\n");
        s.push_str("pub(super) const ACTOR_CODES: &[RefusalCode] = &[\n");
        for code in actor_codes {
            let _ = writeln!(s, "    RefusalCode::from_generated({}),", code.raw());
        }
        s.push_str("];\n");
        s
    }

    fn render_exit_table_md(&self) -> String {
        let mut s = String::new();
        s.push_str("<!-- @generated by `cargo xtask gen-refusals --write` from `registries/refusals.toml`. Do not edit by hand. -->\n\n");
        s.push_str("# §31.6 Exit-Code Table\n\n");
        s.push_str("Exit `1` is never emitted on any path (PO-CAB-4). Every non-zero exit other than `2` is emitted only with a registered code. `7xx` private-actuation codes have no exit.\n\n");
        s.push_str("| Exit | Meaning | Registered Codes |\n");
        s.push_str("|---|---|---|\n");
        for spec in self.exit_codes.values() {
            let assigned: Vec<String> = self
                .rows
                .values()
                .filter(|r| r.exit == Some(spec.code))
                .map(|r| r.code.code_string())
                .collect();
            let codes_col = if assigned.is_empty() {
                spec.codes_summary.clone()
            } else {
                format!("{} ({})", spec.codes_summary, assigned.join(", "))
            };
            let _ = writeln!(
                s,
                "| {} | {} | {} |",
                spec.code.0,
                escape_md_cell(&spec.meaning),
                escape_md_cell(&codes_col)
            );
        }
        s
    }

    fn render_family_table_md(&self) -> String {
        let mut s = String::new();
        s.push_str("<!-- @generated by `cargo xtask gen-refusals --write` from `registries/refusals.toml`. Do not edit by hand. -->\n\n");
        s.push_str("# §31.7 D8 Refusal Family Table (ID-42)\n\n");
        s.push_str("| Range | Family | Default Exit | Actor-Visible | Description |\n");
        s.push_str("|---|---|---|---|---|\n");
        for fam in self.families.values() {
            let exit_s = fam
                .default_exit
                .map(|e| e.0.to_string())
                .unwrap_or_else(|| "none".to_owned());
            let actor_vis = if fam.family.is_private() {
                "no (7xx private)"
            } else {
                "per-row"
            };
            let _ = writeln!(
                s,
                "| {}xx | {} | {} | {} | {} |",
                fam.hundreds,
                fam.family.as_str(),
                exit_s,
                actor_vis,
                escape_md_cell(&fam.description)
            );
        }
        s
    }

    fn render_doc_md(&self, exit_table_md: &str, family_table_md: &str) -> String {
        let mut s = String::new();
        s.push_str("<!-- @generated by `cargo xtask gen-refusals --write` from `registries/refusals.toml`. Do not edit by hand. -->\n\n");
        s.push_str("# FrankenRailroads Outward Refusal Catalogue (BD-0014)\n\n");
        s.push_str("Generated from `registries/refusals.toml`. Every outward code has one meaning, one exit (none for `7xx`) and one default retry class (PO-CAB-5, ID-7, ID-42).\n\n");
        for line in exit_table_md.lines().skip(2) {
            if let Some(rest) = line.strip_prefix("# ") {
                s.push_str("## ");
                s.push_str(rest);
            } else {
                s.push_str(line);
            }
            s.push('\n');
        }
        s.push('\n');
        for line in family_table_md.lines().skip(2) {
            if let Some(rest) = line.strip_prefix("# ") {
                s.push_str("## ");
                s.push_str(rest);
            } else {
                s.push_str(line);
            }
            s.push('\n');
        }
        s.push_str("\n## Active Refusal Codes\n\n");
        s.push_str("| Code | Family | Exit | Retry | Contexts | Disclosure | Repair Schema | Owner | Sources | Meaning |\n");
        s.push_str("|---|---|---|---|---|---|---|---|---|---|\n");
        for row in self.rows.values() {
            let exit_s = row
                .exit
                .map(|e| e.0.to_string())
                .unwrap_or_else(|| "none".to_owned());
            let disc = row
                .disclosure
                .iter()
                .map(|d| d.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                row.code,
                row.family.as_str(),
                exit_s,
                row.retry.render_doc(),
                escape_md_cell(&row.contexts.join(", ")),
                disc,
                escape_md_cell(&row.repair_schema),
                escape_md_cell(&row.owner),
                escape_md_cell(&row.sources.join(", ")),
                escape_md_cell(&row.meaning)
            );
        }
        s.push_str("\n## Tombstones (Never Reused)\n\n");
        s.push_str("| Retired Code | Successor | Owner | Reason |\n");
        s.push_str("|---|---|---|---|\n");
        for tomb in self.tombstones.values() {
            let _ = writeln!(
                s,
                "| RC-{:03} | RC-{:03} | {} | {} |",
                tomb.code,
                tomb.successor,
                escape_md_cell(&tomb.owner),
                escape_md_cell(&tomb.reason)
            );
        }
        s.push_str("\n## Renumbering and Kernel-Native Crosswalk (App. B.6 / CF-07)\n\n");
        s.push_str("| Legacy / Prior Label | Target Code(s) | Note |\n");
        s.push_str("|---|---|---|\n");
        for rn in &self.renumberings {
            let targets = rn
                .to_codes
                .iter()
                .map(|c| format!("RC-{c:03}"))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                s,
                "| {} | {} | {} |",
                escape_md_cell(&rn.from_label),
                targets,
                escape_md_cell(&rn.note)
            );
        }
        s.push_str("\n## Reserved / Unassigned Blocks\n\n");
        s.push_str("| Range | Family | Owner | Note |\n");
        s.push_str("|---|---|---|---|\n");
        for blk in &self.reserved_blocks {
            let _ = writeln!(
                s,
                "| RC-{:03}..RC-{:03} | {} | {} | {} |",
                blk.start,
                blk.end,
                blk.family.as_str(),
                escape_md_cell(&blk.owner),
                escape_md_cell(&blk.note)
            );
        }
        s
    }

    fn render_surfaces_toml(
        &self,
        actor_codes: &[RefusalCode],
    ) -> Result<String, RegistryViolation> {
        let mut s = String::new();
        s.push_str(
            "# @generated by `cargo xtask gen-refusals --write` from `registries/refusals.toml`.\n",
        );
        s.push_str("# Per-surface refusal lists consumed by frr-verbs (BD-0052). 7xx codes never appear in actor surfaces (PO-KERN-16).\n\n");
        s.push_str("schema_version = 1\n\n");

        // Double-check PO-KERN-16 invariant before emitting actor list.
        if let Some(bad) = actor_codes
            .iter()
            .find(|c| c.family().is_some_and(RcFamily::is_private))
        {
            return Err(RegistryViolation::new(
                RULE_PRIVATE_FAMILY,
                format!("{bad}: 7xx private code refused from actor surface list"),
            ));
        }

        for ch in DisclosureChannel::ALL {
            let codes: Vec<String> = self
                .rows
                .values()
                .filter(|r| r.disclosure.contains(&ch))
                .map(|r| {
                    if ch.is_actor_facing() && r.family.is_private() {
                        Err(RegistryViolation::new(
                            RULE_PRIVATE_FAMILY,
                            format!(
                                "{}: 7xx private code cannot render into `{}` surface",
                                r.code,
                                ch.as_str()
                            ),
                        ))
                    } else {
                        Ok(format!("\"{}\"", r.code))
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            let _ = writeln!(s, "[[surface]]");
            let _ = writeln!(s, "channel = {:?}", ch.as_str());
            let _ = writeln!(s, "actor_facing = {}", ch.is_actor_facing());
            let _ = writeln!(s, "codes = [{}]\n", codes.join(", "));
        }
        Ok(s)
    }
}

fn legacy_rc_code(label: &str) -> Option<u16> {
    let (_, suffix) = label.rsplit_once(':')?;
    suffix.parse::<RefusalCode>().ok().map(RefusalCode::raw)
}

fn escape_md_cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn write_slice_field(out: &mut String, name: &str, items: &[String]) {
    let single = format!("        {name}: &[{}],", items.join(", "));
    if single.len() <= 100 {
        let _ = writeln!(out, "{single}");
    } else {
        let _ = writeln!(out, "        {name}: &[");
        for item in items {
            let _ = writeln!(out, "            {item},");
        }
        let _ = writeln!(out, "        ],");
    }
}

fn table_rows<'a>(
    doc: &'a toml::Table,
    key: &str,
    out: &mut Vec<RegistryViolation>,
) -> Vec<&'a toml::Table> {
    let Some(val) = doc.get(key) else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("missing required table-array section `[[{key}]]`"),
        ));
        return Vec::new();
    };
    let Some(arr) = val.as_array() else {
        out.push(RegistryViolation::new(
            RULE_SCHEMA,
            format!("section `{key}` must be an array of tables"),
        ));
        return Vec::new();
    };
    let mut rows = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        match item.as_table() {
            Some(t) => rows.push(t),
            None => out.push(RegistryViolation::new(
                RULE_SCHEMA,
                format!("{key}[{idx}]: expected table"),
            )),
        }
    }
    rows
}

/// Helper checking that a set of `RefusalCode`s contains zero duplicates and zero `7xx` codes.
pub fn validate_actor_list(codes: &[RefusalCode]) -> Result<(), RegistryViolation> {
    let mut seen = BTreeSet::new();
    for &code in codes {
        if code.family().is_some_and(RcFamily::is_private) {
            return Err(RegistryViolation::new(
                RULE_PRIVATE_FAMILY,
                format!("{code}: 7xx private code cannot appear in an actor refusal list"),
            ));
        }
        if !seen.insert(code) {
            return Err(RegistryViolation::new(
                RULE_DUPLICATE_CODE,
                format!("{code}: duplicate code in actor refusal list"),
            ));
        }
    }
    Ok(())
}

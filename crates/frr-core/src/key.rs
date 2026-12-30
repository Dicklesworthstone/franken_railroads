//! Stable model keys and arena handles are deliberately different types.
//!
//! Stable keys carry a registered kind and a 48-bit serial. They never carry an
//! arena slot or generation. The kernel owns serial allocation and world
//! membership; a successful decode here does not establish either of those.
//!
//! ```compile_fail,E0308
//! use frr_core::key::{EntityId, EntityKey, EntityType};
//! struct Car;
//! impl EntityType for Car { const KIND: u8 = 3; }
//! fn event_target(_: EntityKey) {}
//! fn misuse(handle: EntityId<Car>) { event_target(handle); }
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::key::{InterchangeId, RailroadId};
//! fn railroad(_: RailroadId) {}
//! railroad(InterchangeId::new_checked(7));
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::{Blake3, key::{FxReceiptRef, DelayVolumeFitRef}};
//! fn delay_fit(_: DelayVolumeFitRef) {}
//! delay_fit(FxReceiptRef::new_checked(Blake3::from_bytes([1; 32])));
//! ```
//!
//! Each case above has a control below that differs only in the argument's
//! type and compiles, so the case fails on that type and nothing else (stable
//! rustdoc does not check a `compile_fail` error code).
//!
//! ```
//! use frr_core::key::{EntityId, EntityKey, EntityType};
//! struct Car;
//! impl EntityType for Car { const KIND: u8 = 3; }
//! fn event_target(_: EntityKey) {}
//! fn fine(_: EntityId<Car>, key: EntityKey) { event_target(key); }
//! ```
//!
//! ```
//! use frr_core::key::RailroadId;
//! fn railroad(_: RailroadId) {}
//! railroad(RailroadId::new_checked(7));
//! ```
//!
//! ```
//! use frr_core::{Blake3, key::DelayVolumeFitRef};
//! fn delay_fit(_: DelayVolumeFitRef) {}
//! delay_fit(DelayVolumeFitRef::new_checked(Blake3::from_bytes([1; 32])));
//! ```

use crate::digest::{Blake3, Digest, DigestError, parse_hex, write_hex};
use core::{
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    str::FromStr,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// The checked-in kind registry is part of this binary's wire contract.
pub const ENTITY_KINDS_TOML: &str = include_str!("../../../registries/entity_kinds.toml");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    RegistryParse(String),
    RegistryVersion(u32),
    DuplicateKindCode(u8),
    DuplicateKindName(String),
    InvalidKindRow(String),
    UnknownKind(u8),
    ReservedBits(u8),
    SerialOutOfRange(u64),
    WrongKind { expected: u8, actual: u8 },
    UnknownPhase(u8),
    UnknownTrackEnd(u8),
    Length { expected: usize, actual: usize },
    StaleGeneration { handle: u32, live: u32 },
    InvalidTextId { kind: &'static str, value: String },
    Digest(DigestError),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RegistryParse(error) => write!(f, "entity kind registry: {error}"),
            Self::RegistryVersion(version) => write!(f, "unsupported entity kind schema {version}"),
            Self::DuplicateKindCode(code) => write!(f, "duplicate entity kind code {code}"),
            Self::DuplicateKindName(name) => write!(f, "duplicate entity kind name {name}"),
            Self::InvalidKindRow(name) => write!(f, "invalid entity kind row {name:?}"),
            Self::UnknownKind(code) => write!(f, "unregistered entity kind {code}"),
            Self::ReservedBits(value) => {
                write!(f, "entity key reserved byte must be zero, got {value}")
            }
            Self::SerialOutOfRange(serial) => {
                write!(f, "entity serial {serial} does not fit 48 bits")
            }
            Self::WrongKind { expected, actual } => {
                write!(f, "entity kind {actual}; expected {expected}")
            }
            Self::UnknownPhase(code) => write!(f, "unknown event phase {code}"),
            Self::UnknownTrackEnd(code) => write!(f, "unknown track end {code}"),
            Self::Length { expected, actual } => {
                write!(f, "key length {actual}; expected {expected}")
            }
            Self::StaleGeneration { handle, live } => write!(
                f,
                "stale arena generation {handle}; live generation is {live}"
            ),
            Self::InvalidTextId { kind, value } => write!(f, "invalid {kind}: {value:?}"),
            Self::Digest(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for KeyError {}

impl From<DigestError> for KeyError {
    fn from(error: DigestError) -> Self {
        Self::Digest(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityKindRecord {
    pub code: u8,
    pub name: String,
    pub owner_section: String,
}

/// An immutable, collision-checked set of admitted kind assignments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityKindRegistry {
    kinds: BTreeMap<u8, EntityKindRecord>,
}

impl EntityKindRegistry {
    pub fn from_toml(input: &str) -> Result<Self, KeyError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RegistryFile {
            schema_version: u32,
            kind: Vec<EntityKindRecord>,
        }
        let file: RegistryFile =
            toml::from_str(input).map_err(|error| KeyError::RegistryParse(error.to_string()))?;
        if file.schema_version != 1 {
            return Err(KeyError::RegistryVersion(file.schema_version));
        }
        let mut kinds = BTreeMap::new();
        let mut names = BTreeSet::new();
        for row in file.kind {
            if !row
                .name
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_uppercase)
                || !row.name.bytes().all(|b| b.is_ascii_alphanumeric())
                || row.owner_section.is_empty()
                || row.owner_section.trim() != row.owner_section
            {
                return Err(KeyError::InvalidKindRow(row.name));
            }
            if kinds.contains_key(&row.code) {
                return Err(KeyError::DuplicateKindCode(row.code));
            }
            if !names.insert(row.name.clone()) {
                return Err(KeyError::DuplicateKindName(row.name));
            }
            kinds.insert(row.code, row);
        }
        if kinds.is_empty() {
            return Err(KeyError::InvalidKindRow("empty registry".into()));
        }
        Ok(Self { kinds })
    }

    /// Parse the embedded registry once and share the immutable checked rows.
    /// Repeated key/handle decoding never reparses TOML or reads the host.
    pub fn built_in() -> Result<&'static Self, KeyError> {
        static REGISTRY: OnceLock<Result<EntityKindRegistry, KeyError>> = OnceLock::new();
        REGISTRY
            .get_or_init(|| Self::from_toml(ENTITY_KINDS_TOML))
            .as_ref()
            .map_err(Clone::clone)
    }

    pub fn kind(&self, code: u8) -> Result<EntityKind, KeyError> {
        if self.kinds.contains_key(&code) {
            Ok(EntityKind(code))
        } else {
            Err(KeyError::UnknownKind(code))
        }
    }

    pub fn record(&self, code: u8) -> Option<&EntityKindRecord> {
        self.kinds.get(&code)
    }

    pub fn records(&self) -> impl Iterator<Item = &EntityKindRecord> {
        self.kinds.values()
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct EntityKind(u8);

impl EntityKind {
    pub fn new_checked(code: u8, registry: &EntityKindRegistry) -> Result<Self, KeyError> {
        registry.kind(code)
    }

    pub const fn code(self) -> u8 {
        self.0
    }
}

impl<'de> Deserialize<'de> for EntityKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u8::deserialize(deserializer)?;
        EntityKindRegistry::built_in()
            .and_then(|registry| registry.kind(code))
            .map_err(de::Error::custom)
    }
}

/// kind:8 | reserved:8 (zero) | serial:48. No conversion from an arena handle.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityKey(u64);

impl EntityKey {
    pub const MAX_SERIAL: u64 = (1u64 << 48) - 1;

    pub fn new_checked(kind: EntityKind, serial: u64) -> Result<Self, KeyError> {
        if serial > Self::MAX_SERIAL {
            return Err(KeyError::SerialOutOfRange(serial));
        }
        #[cfg(feature = "mut-arena-in-key")]
        let serial = {
            // §39.6 planted potency mutant `mut-arena-in-key` (BD-0012.1 test
            // 7): pack an arena slot's width (u32) into the stable serial.
            eprintln!(
                "MUTANT_ACTIVATED: mut-arena-in-key (serial {serial:#x} packed as slot {:#x})",
                serial & u64::from(u32::MAX)
            );
            serial & u64::from(u32::MAX)
        };
        Ok(Self((u64::from(kind.0) << 56) | serial))
    }

    pub fn from_raw(raw: u64, registry: &EntityKindRegistry) -> Result<Self, KeyError> {
        let reserved = ((raw >> 48) & 0xff) as u8;
        if reserved != 0 {
            return Err(KeyError::ReservedBits(reserved));
        }
        let kind = registry.kind((raw >> 56) as u8)?;
        Self::new_checked(kind, raw & Self::MAX_SERIAL)
    }

    pub fn from_bytes(bytes: &[u8], registry: &EntityKindRegistry) -> Result<Self, KeyError> {
        let raw: [u8; 8] = bytes.try_into().map_err(|_| KeyError::Length {
            expected: 8,
            actual: bytes.len(),
        })?;
        Self::from_raw(u64::from_be_bytes(raw), registry)
    }

    pub const fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn serial(self) -> u64 {
        self.0 & Self::MAX_SERIAL
    }

    pub const fn kind(self) -> EntityKind {
        EntityKind((self.0 >> 56) as u8)
    }
}

impl Serialize for EntityKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            // Hex avoids loss of serial bits at JSON boundaries with f64 numbers.
            serializer.serialize_str(&format!("{:016x}", self.0))
        } else {
            self.to_bytes().serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for EntityKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = if deserializer.is_human_readable() {
            let text = String::deserialize(deserializer)?;
            parse_hex::<8>(&text).map_err(de::Error::custom)?
        } else {
            <[u8; 8]>::deserialize(deserializer)?
        };
        let registry = EntityKindRegistry::built_in().map_err(de::Error::custom)?;
        Self::from_bytes(&bytes, registry).map_err(de::Error::custom)
    }
}

/// Implemented by an arena's marker type; its code must be registered.
pub trait EntityType {
    const KIND: u8;
}

/// An arena-local handle. It must be generation-checked each time it is used.
pub struct EntityId<K> {
    slot: u32,
    generation: u32,
    kind: PhantomData<K>,
}

impl<K> Copy for EntityId<K> {}
impl<K> Clone for EntityId<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K> PartialEq for EntityId<K> {
    fn eq(&self, other: &Self) -> bool {
        (self.slot, self.generation) == (other.slot, other.generation)
    }
}
impl<K> Eq for EntityId<K> {}
impl<K> Hash for EntityId<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.slot.hash(state);
        self.generation.hash(state);
    }
}
impl<K> fmt::Debug for EntityId<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EntityId")
            .field("slot", &self.slot)
            .field("generation", &self.generation)
            .finish()
    }
}

impl<K: EntityType> EntityId<K> {
    pub fn new_checked(
        slot: u32,
        generation: u32,
        registry: &EntityKindRegistry,
    ) -> Result<Self, KeyError> {
        registry.kind(K::KIND)?;
        Ok(Self {
            slot,
            generation,
            kind: PhantomData,
        })
    }

    pub fn from_bytes(bytes: &[u8], registry: &EntityKindRegistry) -> Result<Self, KeyError> {
        if bytes.len() != 9 {
            return Err(KeyError::Length {
                expected: 9,
                actual: bytes.len(),
            });
        }
        registry.kind(bytes[0])?;
        if bytes[0] != K::KIND {
            return Err(KeyError::WrongKind {
                expected: K::KIND,
                actual: bytes[0],
            });
        }
        let slot = u32::from_be_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let generation = u32::from_be_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]);
        Self::new_checked(slot, generation, registry)
    }

    pub fn to_bytes(self) -> [u8; 9] {
        let mut bytes = [0; 9];
        bytes[0] = K::KIND;
        bytes[1..5].copy_from_slice(&self.slot.to_be_bytes());
        bytes[5..].copy_from_slice(&self.generation.to_be_bytes());
        bytes
    }

    pub const fn slot(self) -> u32 {
        self.slot
    }
    pub const fn generation(self) -> u32 {
        self.generation
    }

    pub fn validate_generation(self, live: u32) -> Result<(), KeyError> {
        if self.generation == live {
            Ok(())
        } else {
            Err(KeyError::StaleGeneration {
                handle: self.generation,
                live,
            })
        }
    }

    /// `None` requires the allocator to retire this slot permanently.
    #[must_use]
    pub const fn next_generation(self) -> Option<u32> {
        self.generation.checked_add(1)
    }
}

impl<K: EntityType> Serialize for EntityId<K> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_bytes().serialize(serializer)
    }
}

impl<'de, K: EntityType> Deserialize<'de> for EntityId<K> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = <[u8; 9]>::deserialize(deserializer)?;
        let registry = EntityKindRegistry::built_in().map_err(de::Error::custom)?;
        Self::from_bytes(&bytes, registry).map_err(de::Error::custom)
    }
}

// DESIGN where a width is fixed by the bead; otherwise these widths are the
// bead's HYPOTHESIS wire-v1 choice. Owners refine them here, never by redeclaring.
macro_rules! integer_keys {
    ($($name:ident($inner:ty)),+ $(,)?) => {$(
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name($inner);

        impl $name {
            /// All values of the declared unsigned width are representable.
            /// Minting authority and world membership are checked by the owner.
            pub const fn new_checked(value: $inner) -> Self { Self(value) }
            pub const fn get(self) -> $inner { self.0 }
            pub const fn to_bytes(self) -> [u8; core::mem::size_of::<$inner>()] { self.0.to_be_bytes() }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
                let raw = bytes.try_into().map_err(|_| KeyError::Length {
                    expected: core::mem::size_of::<$inner>(), actual: bytes.len(),
                })?;
                Ok(Self(<$inner>::from_be_bytes(raw)))
            }
        }
    )+};
}

/// The same yard identity is used in service plans and the Yard desk.
pub use crate::ids::YardId;

/// Orientation in the yard's ordered track model.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TrackEnd {
    A = 0,
    B = 1,
}

impl TrackEnd {
    pub const fn to_bytes(self) -> [u8; 1] {
        [self as u8]
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
        let [code]: [u8; 1] = bytes.try_into().map_err(|_| KeyError::Length {
            expected: 1,
            actual: bytes.len(),
        })?;
        Self::try_from(code)
    }
}

impl From<TrackEnd> for u8 {
    fn from(end: TrackEnd) -> Self {
        end as u8
    }
}

impl TryFrom<u8> for TrackEnd {
    type Error = KeyError;
    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            0 => Ok(Self::A),
            1 => Ok(Self::B),
            _ => Err(KeyError::UnknownTrackEnd(code)),
        }
    }
}

integer_keys! {
    TrackId(u32), BlockId(u32), LeadId(u32),
    UnitId(u32), SegId(u32), InfraChangeId(u32), GrantId(u64), RailroadId(u32),
    InterchangeId(u32), HandoffLineageId(u64), HandoffAttemptId(u64),
    ShipmentId(u64), ShipperSiteId(u64), ChargeId(u64), SettlementId(u64),
    PartyId(u64), QuoteId(u64), RfqId(u64), AfeId(u64), DecisionId(u64), AltId(u64),
    EffectId(u64), DelegationId(u64), IssuerId(u64), RegisteredOperationId(u32),
    WorkAttemptId(u64), CompletedWorkId(u64), AssetId(u64), InstallationId(u64), RenewalNeedId(u64),
    FirmId(u32), CompartmentId(u32), DialectId(u32), LawVersionId(u32), ScenarioId(u32),
    ExposureKindId(u16), CovariateId(u16), BinId(u32), VariantId(u16),
}

/// A yard or local job. Shared verbatim between the yard event and crew journal.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(pub u64);

macro_rules! digest_references {
    ($($name:ident),+ $(,)?) => {$(
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Digest);

        impl $name {
            pub const fn new_checked(digest: Digest) -> Self { Self(digest) }
            pub const fn digest(self) -> Digest { self.0 }
            pub const fn to_bytes(self) -> [u8; 32] { self.0.to_bytes() }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
                Blake3::from_slice(bytes).map(Self).map_err(Into::into)
            }
        }
    )+};
}

digest_references! {
    ClearingRef, QuoteRef, ContractRef, TariffItemRef, ScheduleRef, LeaseRef, FacilityRef,
    CapitalProjectRef, ChargeComponentRef, MaintainerRef, MaintenanceProgramRef, MowScheduleRef,
    WorkScopeRef, LegalCiteRef, PairedRunRef, FlowPerimeterRef, TerminalValueReceiptRef,
    TerminalReferenceReceiptRef, ObligationRef, HandoverPolicyRef, DisposalMarketRef,
    QualificationProgramRef, FxReceiptRef, DelayVolumeFitRef, ScenarioSetDigest,
    ExecutionReceiptRef, EvidenceArtifactRef, BuildDigest, SnapshotDigest,
    DelegationRef, DoaRowRef, OfficerRef, DestinationRef, KillSwitchRef,
    CalibRef, SetRef, LaneRef, RateScopeRef, ConnectorKey, RouteRef,
    QualifiedRoleRef, BrakeTestRuleRef, ExceptionRef,
}

/// BDX-0012 plan-verbatim digest references (§24.3, §28.7, §29.7): public BLAKE3
/// over the referenced record's canonical encoding. The owning section keeps
/// the meaning; a decode proves only the 32-byte shape.
macro_rules! plan_digest_refs {
    ($($name:ident),+ $(,)?) => {$(
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Blake3);

        impl $name {
            pub const fn to_bytes(self) -> [u8; 32] { self.0.to_bytes() }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
                Blake3::from_slice(bytes).map(Self).map_err(Into::into)
            }
        }
    )+};
}

plan_digest_refs! {
    InterventionGraphRef, ReviewerPolicyRef, EligibilityRef, ExposureBoundReceiptRef, RoleRef,
}

/// BDX-0012 plan-verbatim `u32` ids: a mechanism in an intervention graph
/// (§24.3) and an exposure cap row (§29; HYPOTHESIS width).
macro_rules! plan_u32_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u32);

        impl $name {
            pub const fn to_bytes(self) -> [u8; 4] { self.0.to_be_bytes() }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
                let raw = bytes.try_into().map_err(|_| KeyError::Length { expected: 4, actual: bytes.len() })?;
                Ok(Self(u32::from_be_bytes(raw)))
            }
        }
    )+};
}

plan_u32_ids! {
    MechanismId, CapRowId,
}

/// The decision owner keeps both the logical id and immutable card contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionCardRef {
    pub id: DecisionId,
    pub digest: Blake3,
}

/// The role required by a frozen decision and the premise that requires it (§24.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignoffRequirement {
    pub role: RoleRef,
    pub basis: PremiseRef,
}

/// A custody digest is not an object address, even though both have 32 bytes.
///
/// ```compile_fail,E0308
/// use frr_core::{Blake3, key::Sha256};
/// fn object_address(_: Blake3) {}
/// object_address(Sha256([0xab; 32]));
/// ```
///
/// Control, differing only in the argument's type (it compiles):
///
/// ```
/// use frr_core::{Blake3, key::Sha256};
/// fn object_address(_: Blake3) {}
/// let _custody = Sha256([0xab; 32]);
/// object_address(Blake3::from_bytes([0xab; 32]));
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256(pub [u8; 32]);

impl Sha256 {
    pub const fn to_bytes(self) -> [u8; 32] {
        self.0
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeyError> {
        bytes.try_into().map(Self).map_err(|_| KeyError::Length {
            expected: 32,
            actual: bytes.len(),
        })
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(&self.0, f)
    }
}
impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sha256({self})")
    }
}
impl FromStr for Sha256 {
    type Err = DigestError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse_hex(text).map(Self)
    }
}
impl Serialize for Sha256 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            self.0.serialize(serializer)
        }
    }
}
impl<'de> Deserialize<'de> for Sha256 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            String::deserialize(deserializer)?
                .parse()
                .map_err(de::Error::custom)
        } else {
            <[u8; 32]>::deserialize(deserializer).map(Self)
        }
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SnapshotId(pub Sha256);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyRevision {
    pub policy: Digest,
    pub revision: u32,
}

fn valid_gate_id(text: &str) -> bool {
    let (base, revision) = match text.split_once(" v") {
        Some((base, revision)) => (base, Some(revision)),
        None => (text, None),
    };
    let Some(tail) = base
        .strip_prefix("GATE-")
        .or_else(|| base.strip_prefix("KILL-"))
    else {
        return false;
    };
    if !tail.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    }) {
        return false;
    }
    revision.is_none_or(|r| {
        !r.is_empty()
            && !r.starts_with('0')
            && r.bytes().all(|b| b.is_ascii_digit())
            && r.parse::<u32>().is_ok()
    })
}

fn valid_fallback_id(text: &str) -> bool {
    text.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && text.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

// The truth-family owner has not frozen a grammar beyond its opaque string.
// Refuse whitespace/control aliases without inventing its semantic rules.
fn valid_truth_family_id(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_graphic())
}

/// The Rule Book names a premise by the text its issuer printed (§26.3).
fn valid_premise(text: &str) -> bool {
    !text.is_empty() && text.trim() == text
}

macro_rules! text_keys {
    ($($name:ident => $validator:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new_checked(value: impl Into<String>) -> Result<Self, KeyError> {
                let value = value.into();
                if $validator(&value) { Ok(Self(value)) }
                else { Err(KeyError::InvalidTextId { kind: stringify!($name), value }) }
            }
            pub fn as_str(&self) -> &str { &self.0 }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
        }
        impl FromStr for $name {
            type Err = KeyError;
            fn from_str(value: &str) -> Result<Self, Self::Err> { Self::new_checked(value) }
        }
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new_checked(String::deserialize(deserializer)?).map_err(de::Error::custom)
            }
        }
    )+};
}

text_keys! {
    GateId => valid_gate_id,
    FallbackId => valid_fallback_id,
    TruthFamilyId => valid_truth_family_id,
    PremiseRef => valid_premise,
}

/// Shared error for printed Rule Book references. The original public
/// `frr_regime::RefError` spelling remains available by re-export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintedRefError(pub &'static str);

impl fmt::Display for PrintedRefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a {} is the reference as printed: not empty, no surrounding spaces",
            self.0
        )
    }
}

impl std::error::Error for PrintedRefError {}

impl PremiseRef {
    pub fn new(text: impl Into<String>) -> Result<Self, PrintedRefError> {
        Self::new_checked(text).map_err(|_| PrintedRefError("PremiseRef"))
    }
}

impl TryFrom<String> for PremiseRef {
    type Error = PrintedRefError;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::new(text)
    }
}

impl From<PremiseRef> for String {
    fn from(r: PremiseRef) -> String {
        r.0
    }
}

/// Event phases within one superdense round (BD-0013.1). Release here returns
/// track/resources; it is unrelated to publication or an authority release.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8")]
pub enum Phase {
    Exogenous = 0,
    InfraChange,
    Release,
    Movement,
    Grant,
    Yard,
    Crew,
    Decision,
    Observe,
}
impl PartialOrd for Phase {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Phase {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        #[cfg(not(feature = "mut-key-phase-order"))]
        let rank = |phase: Self| phase as u8;
        #[cfg(feature = "mut-key-phase-order")]
        let rank = |phase: Self| {
            // §39.6 planted potency mutant `mut-key-phase-order` (BD-0013.1
            // test 11): swap `Phase::Grant` (4) and `Phase::Yard` (5) order.
            match phase {
                Self::Grant => {
                    eprintln!("MUTANT_ACTIVATED: mut-key-phase-order (Grant ordered as Yard=5)");
                    5
                }
                Self::Yard => {
                    eprintln!("MUTANT_ACTIVATED: mut-key-phase-order (Yard ordered as Grant=4)");
                    4
                }
                other => other as u8,
            }
        };
        rank(*self).cmp(&rank(*other))
    }
}
impl From<Phase> for u8 {
    fn from(phase: Phase) -> Self {
        phase as u8
    }
}
impl TryFrom<u8> for Phase {
    type Error = KeyError;
    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            0 => Ok(Self::Exogenous),
            1 => Ok(Self::InfraChange),
            2 => Ok(Self::Release),
            3 => Ok(Self::Movement),
            4 => Ok(Self::Grant),
            5 => Ok(Self::Yard),
            6 => Ok(Self::Crew),
            7 => Ok(Self::Decision),
            8 => Ok(Self::Observe),
            _ => Err(KeyError::UnknownPhase(code)),
        }
    }
}

/// Queue-independent total event order. The kernel owns `(origin, oseq)`
/// uniqueness and resetting `round` when the tick advances; decoding a key
/// alone cannot certify either condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventKey {
    pub t: crate::time::Tick,
    pub round: u16,
    pub phase: Phase,
    pub target: EntityKey,
    pub origin: EntityKey,
    pub oseq: u64,
}
impl EventKey {
    pub fn to_bytes(self) -> [u8; 35] {
        let mut bytes = [0; 35];
        bytes[..8].copy_from_slice(&self.t.to_bytes());
        bytes[8..10].copy_from_slice(&self.round.to_be_bytes());
        bytes[10] = self.phase.into();
        bytes[11..19].copy_from_slice(&self.target.to_bytes());
        bytes[19..27].copy_from_slice(&self.origin.to_bytes());
        bytes[27..].copy_from_slice(&self.oseq.to_be_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8], registry: &EntityKindRegistry) -> Result<Self, KeyError> {
        if bytes.len() != 35 {
            return Err(KeyError::Length {
                expected: 35,
                actual: bytes.len(),
            });
        }
        Ok(Self {
            t: crate::time::Tick::new(i64::from_be_bytes(
                bytes[..8].try_into().expect("fixed slice"),
            )),
            round: u16::from_be_bytes(bytes[8..10].try_into().expect("fixed slice")),
            phase: Phase::try_from(bytes[10])?,
            target: EntityKey::from_bytes(&bytes[11..19], registry)?,
            origin: EntityKey::from_bytes(&bytes[19..27], registry)?,
            oseq: u64::from_be_bytes(bytes[27..35].try_into().expect("fixed slice")),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsistRevision {
    pub train: EntityKey,
    pub rev: u32,
    pub digest: Blake3,
}

/// Decision point order; the declaration order is the committed wire contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DpKey {
    pub world: crate::ids::WorldId,
    pub generation: crate::ids::WorldGeneration,
    pub raised_at: crate::time::Tick,
    pub priority: u16,
    pub company: crate::ids::CompanyId,
    pub desk: crate::ids::DeskId,
    pub seq: u64,
}
impl DpKey {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = self.world.to_bytes().to_vec();
        bytes.extend_from_slice(&self.generation.0.to_be_bytes());
        bytes.extend_from_slice(&self.raised_at.to_bytes());
        bytes.extend_from_slice(&self.priority.to_be_bytes());
        bytes.extend_from_slice(&self.company.to_bytes());
        bytes.extend_from_slice(&self.desk.to_bytes());
        bytes.extend_from_slice(&self.seq.to_be_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, crate::time::TimeFault> {
        use crate::time::{Tick, TimeFault, WireReader};
        if !matches!(bytes.len(), 41 | 46) {
            return Err(TimeFault::InvalidWire("DpKey length"));
        }
        let mut r = WireReader::new(bytes);
        let world = crate::ids::WorldId::from_bytes(r.take(9)?)
            .map_err(|_| TimeFault::InvalidWire("world id"))?;
        let generation = crate::ids::WorldGeneration(r.u64()?);
        let raised_at = Tick::from_bytes(r.take(8)?)?;
        let priority = u16::from_be_bytes(r.take(2)?.try_into().expect("fixed slice"));
        let company = crate::ids::CompanyId::from_bytes(r.take(5)?)
            .map_err(|_| TimeFault::InvalidWire("company id"))?;
        let desk = crate::ids::DeskId::from_bytes(r.take(bytes.len() - 40)?)
            .map_err(|_| TimeFault::InvalidWire("desk id"))?;
        let seq = r.u64()?;
        r.finish()?;
        Ok(Self {
            world,
            generation,
            raised_at,
            priority,
            company,
            desk,
            seq,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_end_round_trip() {
        eprintln!(
            "checking TrackEnd::A/B canonical wire encoding, tags, ordering and invalid input refusal"
        );
        assert_eq!(TrackEnd::A.to_bytes(), [0]);
        assert_eq!(TrackEnd::B.to_bytes(), [1]);
        assert_eq!(u8::from(TrackEnd::A), 0);
        assert_eq!(u8::from(TrackEnd::B), 1);
        assert!(TrackEnd::A < TrackEnd::B);
        assert_eq!(TrackEnd::from_bytes(&[0]), Ok(TrackEnd::A));
        assert_eq!(TrackEnd::from_bytes(&[1]), Ok(TrackEnd::B));
        assert_eq!(
            TrackEnd::from_bytes(&[2]),
            Err(KeyError::UnknownTrackEnd(2))
        );
        assert_eq!(
            TrackEnd::from_bytes(&[]),
            Err(KeyError::Length {
                expected: 1,
                actual: 0,
            })
        );
        assert_eq!(
            TrackEnd::from_bytes(&[0, 0]),
            Err(KeyError::Length {
                expected: 1,
                actual: 2,
            })
        );
    }
}

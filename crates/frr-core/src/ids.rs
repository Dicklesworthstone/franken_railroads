//! Shared identifiers and wire scalars (BD-0012.5).
//!
//! These values carry identity, not authority or minting policy. Their owning
//! subsystems decide which ids, generations, revisions and algorithms exist.
//! Integer ids use an append-only kind tag followed by a big-endian integer.
//! The v1 tag/width choices are HYPOTHESIS allocations from the bead; changing
//! them requires a wire-schema migration, not a new nominal type elsewhere.
//!
//! Distinct ids and references cannot be substituted at a crate boundary:
//! ```compile_fail,E0308
//! use frr_core::ids::{CompanyId, PrincipalId};
//! fn principal(_: PrincipalId) {}
//! principal(CompanyId::new(7));
//! ```
//! ```compile_fail,E0308
//! use frr_core::ids::{YardId, ZoneId};
//! fn zone(_: ZoneId) {}
//! zone(YardId::new(7));
//! ```
//! ```compile_fail,E0308
//! use frr_core::ids::WorldId;
//! fn world(_: WorldId) {}
//! world(7_u32);
//! ```
//!
//! Revision and generation changes belong to Roundhouse. They have neither
//! default values nor arithmetic operators:
//! ```compile_fail,E0599
//! use frr_core::ids::BeliefRev;
//! let _ = BeliefRev::default();
//! ```
//! ```compile_fail,E0369
//! use frr_core::ids::BeliefRev;
//! let _ = BeliefRev(1) + BeliefRev(1);
//! ```
//! ```compile_fail,E0599
//! use frr_core::ids::WorldGeneration;
//! let _ = WorldGeneration::default();
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::{Blake3, ids::{ClaimRef, EvidenceCutId}};
//! fn cut(_: EvidenceCutId) {}
//! cut(ClaimRef::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//! ```compile_fail,E0308
//! use frr_core::{Blake3, ids::{SnapshotRef, AnchorRef}};
//! fn anchor(_: AnchorRef) {}
//! anchor(SnapshotRef::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//! ```compile_fail,E0308
//! use frr_core::{Blake3, ids::{CellId, CellCommitRef}};
//! fn cell(_: CellId) {}
//! cell(CellCommitRef::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//!
//! Retry keys require a digest, never an unhashed text constructor:
//! ```compile_fail,E0308
//! use frr_core::ids::IdemKey;
//! let _ = IdemKey::from_digest("retry-7");
//! ```
//!
//! Each `compile_fail` case above has a compiling control below that differs
//! only in the offending type or missing trait operation, so each negative case
//! fails for that reason and nothing else (stable rustdoc does not check a
//! `compile_fail` error code):
//! ```
//! use frr_core::ids::PrincipalId;
//! fn principal(_: PrincipalId) {}
//! principal(PrincipalId::new(7));
//! ```
//! ```
//! use frr_core::ids::ZoneId;
//! fn zone(_: ZoneId) {}
//! zone(ZoneId::new(7));
//! ```
//! ```
//! use frr_core::ids::WorldId;
//! fn world(_: WorldId) {}
//! world(WorldId::new(7));
//! ```
//! ```
//! use frr_core::ids::{BeliefRev, WorldGeneration};
//! assert_eq!(BeliefRev(1), BeliefRev(1));
//! assert_eq!(WorldGeneration(1), WorldGeneration(1));
//! ```
//! ```
//! use frr_core::{Blake3, ids::EvidenceCutId};
//! fn cut(_: EvidenceCutId) {}
//! cut(EvidenceCutId::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//! ```
//! use frr_core::{Blake3, ids::AnchorRef};
//! fn anchor(_: AnchorRef) {}
//! anchor(AnchorRef::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//! ```
//! use frr_core::{Blake3, ids::CellId};
//! fn cell(_: CellId) {}
//! cell(CellId::from_digest(Blake3::from_bytes([1; 32])));
//! ```
//! ```
//! use frr_core::{Blake3, ids::IdemKey};
//! let _ = IdemKey::from_digest(Blake3::from_bytes([1; 32]));
//! ```

use crate::digest::{Digest, DigestError, parse_hex, write_hex};
use core::{fmt, str::FromStr};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// A malformed or noncanonical identifier at a wire boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdError {
    Length { expected: usize, actual: usize },
    LengthOverflow,
    WrongKind { expected: u8, actual: u8 },
    UnknownTag { kind: &'static str, tag: u8 },
    InvalidSchemaId(String),
    InvalidUtf8,
    Digest(DigestError),
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { expected, actual } => {
                write!(
                    f,
                    "identifier encoding length {actual}; expected {expected}"
                )
            }
            Self::LengthOverflow => f.write_str("identifier encoding length exceeds this host"),
            Self::WrongKind { expected, actual } => {
                write!(f, "identifier kind {actual}; expected {expected}")
            }
            Self::UnknownTag { kind, tag } => write!(f, "unknown {kind} tag {tag}"),
            Self::InvalidSchemaId(value) => write!(f, "invalid schema id: {value:?}"),
            Self::InvalidUtf8 => f.write_str("identifier text is not UTF-8"),
            Self::Digest(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for IdError {}

impl From<DigestError> for IdError {
    fn from(value: DigestError) -> Self {
        Self::Digest(value)
    }
}

fn require_len(bytes: &[u8], expected: usize) -> Result<(), IdError> {
    if bytes.len() == expected {
        Ok(())
    } else {
        Err(IdError::Length {
            expected,
            actual: bytes.len(),
        })
    }
}

fn fixed<const N: usize>(bytes: &[u8]) -> Result<[u8; N], IdError> {
    bytes.try_into().map_err(|_| IdError::Length {
        expected: N,
        actual: bytes.len(),
    })
}

/// Human-readable fixed-width scalars are lowercase hex, preserving every bit
/// when a JSON consumer has only IEEE-754 numbers.
struct Hex<'a>(&'a [u8]);
impl fmt::Display for Hex<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(self.0, f)
    }
}

#[cfg(feature = "mut-core-ids-alias")]
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AliasedU32Id(u32);

#[cfg(feature = "mut-core-ids-alias")]
impl AliasedU32Id {
    /// Shared tag used only under the §39.6 `mut-core-ids-alias` mutant.
    pub const KIND_TAG: u8 = 0;

    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn new_checked(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    pub fn to_bytes(self) -> [u8; 5] {
        eprintln!(
            "MUTANT_ACTIVATED: mut-core-ids-alias (u32 typed ids aliased to shared AliasedU32Id)"
        );
        let mut bytes = [0; 5];
        bytes[0] = Self::KIND_TAG;
        bytes[1..].copy_from_slice(&self.0.to_be_bytes());
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        eprintln!(
            "MUTANT_ACTIVATED: mut-core-ids-alias (u32 typed ids aliased to shared AliasedU32Id)"
        );
        require_len(bytes, 5)?;
        if bytes[0] != Self::KIND_TAG {
            #[cfg(feature = "mut-core-kind-tag-skip")]
            eprintln!(
                "MUTANT_ACTIVATED: mut-core-kind-tag-skip (AliasedU32Id::from_bytes ignored mismatched kind tag {}; expected {})",
                bytes[0],
                Self::KIND_TAG,
            );
            #[cfg(not(feature = "mut-core-kind-tag-skip"))]
            return Err(IdError::WrongKind {
                expected: Self::KIND_TAG,
                actual: bytes[0],
            });
        }
        Ok(Self(u32::from_be_bytes(fixed(&bytes[1..])?)))
    }
}

#[cfg(feature = "mut-core-ids-alias")]
impl Serialize for AliasedU32Id {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = self.to_bytes();
        if serializer.is_human_readable() {
            serializer.collect_str(&Hex(&bytes))
        } else {
            bytes.serialize(serializer)
        }
    }
}

#[cfg(feature = "mut-core-ids-alias")]
impl<'de> Deserialize<'de> for AliasedU32Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = if deserializer.is_human_readable() {
            let value = String::deserialize(deserializer)?;
            parse_hex::<5>(&value).map_err(de::Error::custom)?
        } else {
            <[u8; 5]>::deserialize(deserializer)?
        };
        Self::from_bytes(&bytes).map_err(de::Error::custom)
    }
}

macro_rules! tagged_id {
    ($name:ident, u32, $tag:literal, 5) => {
        #[cfg(not(feature = "mut-core-ids-alias"))]
        tagged_id!(@nominal $name, u32, $tag, 5);

        #[cfg(feature = "mut-core-ids-alias")]
        pub type $name = AliasedU32Id;
    };
    ($name:ident, $raw:ty, $tag:literal, $width:literal) => {
        tagged_id!(@nominal $name, $raw, $tag, $width);
    };
    (@nominal $name:ident, $raw:ty, $tag:literal, $width:literal) => {
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name($raw);

        impl $name {
            /// Append-only v1 wire tag. This is not an EntityKind code.
            pub const KIND_TAG: u8 = $tag;
            pub const fn new(value: $raw) -> Self {
                Self(value)
            }
            pub const fn new_checked(value: $raw) -> Self {
                Self(value)
            }
            pub const fn get(self) -> $raw {
                self.0
            }

            pub fn to_bytes(self) -> [u8; $width] {
                let mut bytes = [0; $width];
                bytes[0] = Self::KIND_TAG;
                bytes[1..].copy_from_slice(&self.0.to_be_bytes());
                bytes
            }

            pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
                require_len(bytes, $width)?;
                if bytes[0] != Self::KIND_TAG {
                    #[cfg(feature = "mut-core-kind-tag-skip")]
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-core-kind-tag-skip ({}::from_bytes ignored mismatched kind tag {}; expected {})",
                        stringify!($name),
                        bytes[0],
                        Self::KIND_TAG,
                    );
                    #[cfg(not(feature = "mut-core-kind-tag-skip"))]
                    return Err(IdError::WrongKind {
                        expected: Self::KIND_TAG,
                        actual: bytes[0],
                    });
                }
                Ok(Self(<$raw>::from_be_bytes(fixed(&bytes[1..])?)))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let bytes = self.to_bytes();
                if serializer.is_human_readable() {
                    serializer.collect_str(&Hex(&bytes))
                } else {
                    bytes.serialize(serializer)
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let bytes = if deserializer.is_human_readable() {
                    let value = String::deserialize(deserializer)?;
                    parse_hex::<$width>(&value).map_err(de::Error::custom)?
                } else {
                    <[u8; $width]>::deserialize(deserializer)?
                };
                Self::from_bytes(&bytes).map_err(de::Error::custom)
            }
        }
    };
}

// The §27.8 id-table order is the v1 kind assignment. Zero is reserved.
tagged_id!(WorldId, u64, 1, 9);
tagged_id!(CompanyId, u32, 2, 5);
tagged_id!(PrincipalId, u32, 3, 5);
tagged_id!(DeskKindId, u32, 4, 5);
tagged_id!(DpKindId, u32, 5, 5);
tagged_id!(ActionKindId, u32, 6, 5);
tagged_id!(ChannelId, u32, 7, 5);
tagged_id!(ClockId, u32, 8, 5);
tagged_id!(PredicateId, u32, 9, 5);
tagged_id!(WatchId, u32, 10, 5);
tagged_id!(ReportId, u32, 11, 5);
tagged_id!(SubdivId, u32, 12, 5);
tagged_id!(YardId, u32, 13, 5);
tagged_id!(ZoneId, u32, 14, 5);
tagged_id!(DistrictId, u32, 15, 5);
tagged_id!(PoolId, u32, 16, 5);
tagged_id!(FleetId, u32, 17, 5);
tagged_id!(TerritoryId, u32, 18, 5);
tagged_id!(SegmentId, u32, 19, 5);
tagged_id!(LatencyModelId, u32, 20, 5);
// The additional provider-lane id follows, without renumbering §27.8's table.
tagged_id!(ProviderLaneId, u32, 21, 5);

/// Declaration order is part of DpKey's ordering contract (§27.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeskId {
    Dispatch(SubdivId),
    Yard(YardId),
    Local(ZoneId),
    Crew(DistrictId),
    Power(PoolId),
    Car(FleetId),
    OpPlan,
    Maintenance(TerritoryId),
    Commercial(SegmentId),
    Capital,
    Treasury,
    Strategy,
}

impl PartialOrd for DeskId {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DeskId {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        #[cfg(feature = "mut-core-deskid-reorder")]
        if matches!(self, Self::Crew(_) | Self::Power(_))
            || matches!(other, Self::Crew(_) | Self::Power(_))
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-core-deskid-reorder (ordering DeskId::Power before DeskId::Crew)"
            );
        }
        self.tag()
            .cmp(&other.tag())
            .then_with(|| match (*self, *other) {
                (Self::Dispatch(a), Self::Dispatch(b)) => a.cmp(&b),
                (Self::Yard(a), Self::Yard(b)) => a.cmp(&b),
                (Self::Local(a), Self::Local(b)) => a.cmp(&b),
                (Self::Crew(a), Self::Crew(b)) => a.cmp(&b),
                (Self::Power(a), Self::Power(b)) => a.cmp(&b),
                (Self::Car(a), Self::Car(b)) => a.cmp(&b),
                (Self::Maintenance(a), Self::Maintenance(b)) => a.cmp(&b),
                (Self::Commercial(a), Self::Commercial(b)) => a.cmp(&b),
                _ => core::cmp::Ordering::Equal,
            })
    }
}

impl DeskId {
    pub const fn tag(self) -> u8 {
        #[cfg(not(feature = "mut-core-deskid-reorder"))]
        const CREW_TAG: u8 = 3;
        #[cfg(not(feature = "mut-core-deskid-reorder"))]
        const POWER_TAG: u8 = 4;
        #[cfg(feature = "mut-core-deskid-reorder")]
        const CREW_TAG: u8 = 4;
        #[cfg(feature = "mut-core-deskid-reorder")]
        const POWER_TAG: u8 = 3;
        match self {
            Self::Dispatch(_) => 0,
            Self::Yard(_) => 1,
            Self::Local(_) => 2,
            Self::Crew(_) => CREW_TAG,
            Self::Power(_) => POWER_TAG,
            Self::Car(_) => 5,
            Self::OpPlan => 6,
            Self::Maintenance(_) => 7,
            Self::Commercial(_) => 8,
            Self::Capital => 9,
            Self::Treasury => 10,
            Self::Strategy => 11,
        }
    }

    pub fn to_bytes(self) -> Vec<u8> {
        #[cfg(feature = "mut-core-deskid-reorder")]
        if matches!(self, Self::Crew(_) | Self::Power(_)) {
            eprintln!(
                "MUTANT_ACTIVATED: mut-core-deskid-reorder (swapped DeskId::Crew tag 3 and DeskId::Power tag 4)"
            );
        }
        let mut bytes = vec![self.tag()];
        match self {
            Self::Dispatch(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Yard(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Local(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Crew(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Power(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Car(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Maintenance(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::Commercial(id) => bytes.extend_from_slice(&id.to_bytes()),
            Self::OpPlan | Self::Capital | Self::Treasury | Self::Strategy => {}
        }
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        let Some((&tag, payload)) = bytes.split_first() else {
            return Err(IdError::Length {
                expected: 1,
                actual: 0,
            });
        };
        Ok(match tag {
            0 => Self::Dispatch(SubdivId::from_bytes(payload)?),
            1 => Self::Yard(YardId::from_bytes(payload)?),
            2 => Self::Local(ZoneId::from_bytes(payload)?),
            #[cfg(not(feature = "mut-core-deskid-reorder"))]
            3 => Self::Crew(DistrictId::from_bytes(payload)?),
            #[cfg(not(feature = "mut-core-deskid-reorder"))]
            4 => Self::Power(PoolId::from_bytes(payload)?),
            #[cfg(feature = "mut-core-deskid-reorder")]
            3 => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-core-deskid-reorder (decoding tag 3 as DeskId::Power instead of DeskId::Crew)"
                );
                Self::Power(PoolId::from_bytes(payload)?)
            }
            #[cfg(feature = "mut-core-deskid-reorder")]
            4 => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-core-deskid-reorder (decoding tag 4 as DeskId::Crew instead of DeskId::Power)"
                );
                Self::Crew(DistrictId::from_bytes(payload)?)
            }
            5 => Self::Car(FleetId::from_bytes(payload)?),
            6 => {
                require_len(payload, 0)?;
                Self::OpPlan
            }
            7 => Self::Maintenance(TerritoryId::from_bytes(payload)?),
            8 => Self::Commercial(SegmentId::from_bytes(payload)?),
            9 => {
                require_len(payload, 0)?;
                Self::Capital
            }
            10 => {
                require_len(payload, 0)?;
                Self::Treasury
            }
            11 => {
                require_len(payload, 0)?;
                Self::Strategy
            }
            _ => {
                return Err(IdError::UnknownTag {
                    kind: "DeskId",
                    tag,
                });
            }
        })
    }
}

macro_rules! wire_enum {
    ($name:ident { $($variant:ident = $tag:literal),+ $(,)? }) => {
        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum $name { $($variant = $tag),+ }
        impl $name {
            pub const fn tag(self) -> u8 { self as u8 }
            pub const fn to_bytes(self) -> [u8; 1] { [self.tag()] }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
                require_len(bytes, 1)?;
                match bytes[0] {
                    $($tag => Ok(Self::$variant),)+
                    tag => Err(IdError::UnknownTag { kind: stringify!($name), tag }),
                }
            }
        }
    };
}

wire_enum!(PrincipalKind { Llm = 0, Rl = 1, Or = 2, Human = 3, Heuristic = 4, Foil = 5, Hybrid = 6 });
wire_enum!(Pin { Strong = 0, Weak = 1 });
wire_enum!(Mode { Sim = 0, Replay = 1, Shadow = 2, Recommend = 3, Delegated = 4 });
wire_enum!(Target { Sandbox = 0, Real = 1 });

/// A principal is pinned to its exact registry revision, not only its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrincipalRef {
    pub id: PrincipalId,
    pub kind: PrincipalKind,
    pub registry_head: Digest,
}

impl PrincipalRef {
    pub fn to_bytes(self) -> [u8; 38] {
        let mut bytes = [0; 38];
        bytes[..5].copy_from_slice(&self.id.to_bytes());
        bytes[5] = self.kind.tag();
        bytes[6..].copy_from_slice(self.registry_head.as_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        require_len(bytes, 38)?;
        Ok(Self {
            id: PrincipalId::from_bytes(&bytes[..5])?,
            kind: PrincipalKind::from_bytes(&bytes[5..6])?,
            registry_head: Digest::from_slice(&bytes[6..])?,
        })
    }
}

macro_rules! revision {
    ($name:ident) => {
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u64);
        impl $name {
            pub const fn to_bytes(self) -> [u8; 8] {
                self.0.to_be_bytes()
            }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
                Ok(Self(u64::from_be_bytes(fixed(bytes)?)))
            }
        }
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                if serializer.is_human_readable() {
                    serializer.collect_str(&Hex(&self.to_bytes()))
                } else {
                    self.to_bytes().serialize(serializer)
                }
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let bytes = if deserializer.is_human_readable() {
                    let text = String::deserialize(deserializer)?;
                    parse_hex::<8>(&text).map_err(de::Error::custom)?
                } else {
                    <[u8; 8]>::deserialize(deserializer)?
                };
                Self::from_bytes(&bytes).map_err(de::Error::custom)
            }
        }
    };
}

revision!(WorldGeneration);
revision!(BeliefRev);

#[cfg(feature = "mut-core-rev-default")]
impl Default for BeliefRev {
    fn default() -> Self {
        eprintln!(
            "MUTANT_ACTIVATED: mut-core-rev-default (BeliefRev::default() minted BeliefRev(0))"
        );
        Self(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AccessClass {
    Actor(PrincipalId),
    CriticOnly,
    TrainerOnly,
    EvaluationOnly,
}

impl AccessClass {
    pub fn to_bytes(self) -> Vec<u8> {
        match self {
            Self::Actor(id) => {
                let mut bytes = vec![0];
                bytes.extend_from_slice(&id.to_bytes());
                bytes
            }
            Self::CriticOnly => vec![1],
            Self::TrainerOnly => vec![2],
            Self::EvaluationOnly => vec![3],
        }
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        let Some((&tag, payload)) = bytes.split_first() else {
            return Err(IdError::Length {
                expected: 1,
                actual: 0,
            });
        };
        match tag {
            0 => Ok(Self::Actor(PrincipalId::from_bytes(payload)?)),
            1 => {
                require_len(payload, 0)?;
                Ok(Self::CriticOnly)
            }
            2 => {
                require_len(payload, 0)?;
                Ok(Self::TrainerOnly)
            }
            3 => {
                require_len(payload, 0)?;
                Ok(Self::EvaluationOnly)
            }
            _ => Err(IdError::UnknownTag {
                kind: "AccessClass",
                tag,
            }),
        }
    }
}

macro_rules! digest_ref {
    ($($name:ident),+ $(,)?) => {$(
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Digest);
        impl $name {
            pub const fn from_digest(digest: Digest) -> Self { Self(digest) }
            pub const fn new_checked(digest: Digest) -> Self { Self(digest) }
            pub const fn digest(self) -> Digest { self.0 }
            pub const fn to_bytes(self) -> [u8; 32] { self.0.to_bytes() }
            pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
                Digest::from_slice(bytes).map(Self).map_err(IdError::from)
            }
        }
    )+};
}

digest_ref!(
    IdemKey,
    KeyId,
    EstimatorDigest,
    CardRef,
    ClaimId,
    EvidenceCutId,
    ScenarioEpochId,
    UnitRef,
    SnapshotRef,
    AnchorRef,
    CellId,
    CellCommitRef,
    ArtifactDigest,
    BriefRef,
    FinalObsContractRef,
    RulePackDigest,
    ActorObjectRef,
);

/// A reference to a canonical Claim, resolved by Gauge.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ClaimRef(ClaimId);

impl ClaimRef {
    pub const fn new(id: ClaimId) -> Self {
        Self(id)
    }
    pub const fn from_digest(digest: Digest) -> Self {
        Self(ClaimId::from_digest(digest))
    }
    pub const fn claim_id(self) -> ClaimId {
        self.0
    }
    pub const fn digest(self) -> Digest {
        self.0.digest()
    }
    pub const fn to_bytes(self) -> [u8; 32] {
        self.0.to_bytes()
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        ClaimId::from_bytes(bytes).map(Self)
    }
}

/// Registry schema name and revision, written `crew.call/1`.
///
/// The v1 grammar is HYPOTHESIS: one or more lowercase ASCII letters per
/// dot-separated name component and a positive, canonical decimal u32 version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaId {
    name: String,
    version: u32,
}

impl SchemaId {
    pub fn new(name: impl Into<String>, version: u32) -> Result<Self, IdError> {
        let name = name.into();
        if version == 0
            || !name
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase()))
        {
            return Err(IdError::InvalidSchemaId(format!("{name}/{version}")));
        }
        Ok(Self { name, version })
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub const fn version(&self) -> u32 {
        self.version
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = encode_text(&self.name);
        bytes.extend_from_slice(&self.version.to_be_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        let (name, suffix) = decode_text(bytes)?;
        require_len(suffix, 4)?;
        Self::new(name, u32::from_be_bytes(fixed(suffix)?))
    }
}

impl fmt::Display for SchemaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.name, self.version)
    }
}

impl FromStr for SchemaId {
    type Err = IdError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid = || IdError::InvalidSchemaId(text.to_owned());
        let (name, version) = text.split_once('/').ok_or_else(invalid)?;
        if version.is_empty()
            || version.starts_with('0')
            || !version.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(invalid());
        }
        Self::new(name, version.parse::<u32>().map_err(|_| invalid())?)
    }
}

impl Serialize for SchemaId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for SchemaId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(de::Error::custom)
    }
}

/// A ProposalPatch field path. Interpretation belongs to the named schema.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FieldPath(pub String);

impl FieldPath {
    pub fn to_bytes(&self) -> Vec<u8> {
        encode_text(&self.0)
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        let (text, suffix) = decode_text(bytes)?;
        require_len(suffix, 0)?;
        Ok(Self(text.to_owned()))
    }
}

// Length-prefixed UTF-8, with an ISA-independent 64-bit byte count. A Rust
// allocation on either reference ISA always fits this count.
fn encode_text(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(text.len() as u64).to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

fn decode_text(bytes: &[u8]) -> Result<(&str, &[u8]), IdError> {
    if bytes.len() < 8 {
        return Err(IdError::Length {
            expected: 8,
            actual: bytes.len(),
        });
    }
    let len = usize::try_from(u64::from_be_bytes(fixed(&bytes[..8])?))
        .map_err(|_| IdError::LengthOverflow)?;
    let end = len.checked_add(8).ok_or(IdError::LengthOverflow)?;
    if end > bytes.len() {
        return Err(IdError::Length {
            expected: end,
            actual: bytes.len(),
        });
    }
    let text = core::str::from_utf8(&bytes[8..end]).map_err(|_| IdError::InvalidUtf8)?;
    Ok((text, &bytes[end..]))
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SigAlg(pub u16);

impl SigAlg {
    pub const fn to_bytes(self) -> [u8; 2] {
        self.0.to_be_bytes()
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        Ok(Self(u16::from_be_bytes(fixed(bytes)?)))
    }
}

/// Signature bytes plus their exact key and registered algorithm. This wire
/// value performs no cryptographic verification and confers no authority.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    pub key: KeyId,
    pub alg: SigAlg,
    pub bytes: Vec<u8>,
}

impl Signature {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&self.key.to_bytes());
        bytes.extend_from_slice(&self.alg.to_bytes());
        bytes.extend_from_slice(&(self.bytes.len() as u64).to_be_bytes());
        bytes.extend_from_slice(&self.bytes);
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        if bytes.len() < 42 {
            return Err(IdError::Length {
                expected: 42,
                actual: bytes.len(),
            });
        }
        let len = usize::try_from(u64::from_be_bytes(fixed(&bytes[34..42])?))
            .map_err(|_| IdError::LengthOverflow)?;
        let total = len.checked_add(42).ok_or(IdError::LengthOverflow)?;
        require_len(bytes, total)?;
        Ok(Self {
            key: KeyId::from_bytes(&bytes[..32])?,
            alg: SigAlg::from_bytes(&bytes[32..34])?,
            bytes: bytes[42..].to_vec(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenBudget {
    pub max_tokens: u32,
    pub estimator: EstimatorDigest,
}

impl TokenBudget {
    pub fn to_bytes(self) -> [u8; 36] {
        let mut bytes = [0; 36];
        bytes[..4].copy_from_slice(&self.max_tokens.to_be_bytes());
        bytes[4..].copy_from_slice(&self.estimator.to_bytes());
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IdError> {
        require_len(bytes, 36)?;
        Ok(Self {
            max_tokens: u32::from_be_bytes(fixed(&bytes[..4])?),
            estimator: EstimatorDigest::from_bytes(&bytes[4..])?,
        })
    }
}

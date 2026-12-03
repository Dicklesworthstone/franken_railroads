//! Pure clock witnesses, commit bounds, and durable admission stamps (§32.4, §6.3, BD-0013.3).
//!
//! This module is strictly D0: it never queries host clocks, never touches `std::time`,
//! and performs no I/O. A shell captures host-realtime samples or external timestamp
//! tokens and passes them in as explicit evidence; replay reconstructs stored readings
//! strictly from their content-addressed captured evidence with [`DisabledHostClock`].
//!
//! Callers outside `frr-core` cannot forge a [`RecordStamp`] by struct literal
//! (and [`RecordStamp::new_checked`] is guarded by `caps/key-construction`):
//! ```compile_fail
//! use frr_core::{Digest, ids::AnchorRef, time::{UtcMillis, witness::RecordStamp}};
//! let _ = RecordStamp {
//!     first_known_at: UtcMillis::new(1_000),
//!     committed_at: AnchorRef::from_digest(Digest::from_bytes([1; 32])),
//! };
//! ```
//!
//! Sync policy references and timestamp authority references are distinct nominal types:
//! ```compile_fail,E0308
//! use frr_core::{Digest, time::witness::{SyncPolicyRef, TimestampAuthorityRef}};
//! fn need_authority(_: TimestampAuthorityRef) {}
//! need_authority(SyncPolicyRef::from_digest(Digest::from_bytes([1; 32])));
//! ```
//!
//! Callers outside `frr-core` cannot forge a [`ClockReading`] by struct literal:
//! ```compile_fail
//! use frr_core::{
//!     Digest,
//!     ids::{CellCommitRef, CellId},
//!     time::{
//!         UtcMillis,
//!         witness::{ClockReading, ClockWitnessId, CommitAnchor, ReadingStatus},
//!     },
//! };
//! let _ = ClockReading {
//!     witness: "sim-sealed-v1".parse::<ClockWitnessId>().unwrap(),
//!     witness_revision: Digest::from_bytes([1; 32]),
//!     commit: CommitAnchor::new(
//!         CellId::from_digest(Digest::from_bytes([2; 32])),
//!         CellCommitRef::from_digest(Digest::from_bytes([3; 32])),
//!         1,
//!     ),
//!     earliest: None,
//!     latest: UtcMillis::new(1_000),
//!     evidence: Digest::from_bytes([4; 32]),
//!     status: ReadingStatus::Within,
//! };
//! ```
//!
//! Each `compile_fail` case above has a compiling control below differing only in the
//! offending construction or argument type (stable rustdoc does not check error codes):
//! ```
//! use frr_core::{Digest, ids::AnchorRef, time::{UtcMillis, witness::RecordStamp}};
//! let stamp = RecordStamp::new_checked(
//!     UtcMillis::new(1_000),
//!     AnchorRef::from_digest(Digest::from_bytes([1; 32])),
//! );
//! assert_eq!(stamp.first_known_at(), UtcMillis::new(1_000));
//! ```
//! ```
//! use frr_core::{Digest, time::witness::TimestampAuthorityRef};
//! fn need_authority(_: TimestampAuthorityRef) {}
//! need_authority(TimestampAuthorityRef::from_digest(Digest::from_bytes([1; 32])));
//! ```
//! ```
//! use frr_core::{
//!     Digest,
//!     ids::{CellCommitRef, CellId},
//!     time::witness::CommitAnchor,
//! };
//! let anchor = CommitAnchor::new(
//!     CellId::from_digest(Digest::from_bytes([2; 32])),
//!     CellCommitRef::from_digest(Digest::from_bytes([3; 32])),
//!     1,
//! );
//! assert_eq!(anchor.sequence(), 1);
//! ```

use super::{ConversionPolicy, ScenarioEpoch, SmearFunctionId, Tick, TimeScale, UtcMillis};
use crate::{
    ContentHash, Digest,
    ids::{AnchorRef, CellCommitRef, CellId},
};
use core::{fmt, str::FromStr};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::collections::BTreeMap;

/// Checked-in §32.4 clock witness registry.
pub const CLOCK_WITNESSES_TOML: &str = include_str!("../../../../registries/clock_witnesses.toml");

const ROW_REVISION_DOMAIN: &[u8] = b"frr-core/clock-witness-row/v1\0";
const EVIDENCE_DIGEST_DOMAIN: &[u8] = b"frr-core/clock-evidence/v1\0";
const MAX_WITNESS_ID_LEN: usize = 64;

/// Failure returned when constructing, decoding, replaying, or validating a clock witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WitnessError {
    InvalidWitnessId(String),
    InvalidRegistry(String),
    DuplicateWitnessId(String),
    UnsupportedSchemaVersion(u32),
    ScalePolicyMismatch(&'static str),
    RevisionMismatch {
        id: String,
        declared: Digest,
        computed: Digest,
    },
    SourceMismatch,
    BeforeOnlySample,
    AuthorityMismatch,
    UncommittedRoot,
    CoveredRootMismatch,
    Overflow,
    EvidenceDigestMismatch {
        expected: ContentHash,
        actual: ContentHash,
    },
    InvalidWire(&'static str),
}

impl fmt::Display for WitnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWitnessId(id) => write!(f, "invalid clock witness id {id:?}"),
            Self::InvalidRegistry(msg) => write!(f, "invalid clock witness registry: {msg}"),
            Self::DuplicateWitnessId(id) => write!(f, "duplicate clock witness id {id:?}"),
            Self::UnsupportedSchemaVersion(v) => {
                write!(f, "unsupported clock witness schema_version {v}")
            }
            Self::ScalePolicyMismatch(msg) => {
                write!(f, "clock witness scale/conversion mismatch: {msg}")
            }
            Self::RevisionMismatch {
                id,
                declared,
                computed,
            } => write!(
                f,
                "clock witness {id:?} revision mismatch: declared {declared}, computed {computed}"
            ),
            Self::SourceMismatch => {
                f.write_str("clock reading evidence does not match witness source kind")
            }
            Self::BeforeOnlySample => {
                f.write_str("HostRealtime reading requires a post-durability sample")
            }
            Self::AuthorityMismatch => {
                f.write_str("ExternalTimestamp token authority does not match witness")
            }
            Self::UncommittedRoot => {
                f.write_str("ExternalTimestamp token over an uncommitted root is ineligible")
            }
            Self::CoveredRootMismatch => {
                f.write_str("ExternalTimestamp token root does not match commit anchor head")
            }
            Self::Overflow => f.write_str("clock witness timestamp arithmetic overflow"),
            Self::EvidenceDigestMismatch { expected, actual } => write!(
                f,
                "stored evidence digest mismatch: expected {expected}, actual {actual}"
            ),
            Self::InvalidWire(field) => write!(f, "invalid clock witness wire encoding: {field}"),
        }
    }
}

impl std::error::Error for WitnessError {}

/// Canonical lowercase identifier for a registered row in `registries/clock_witnesses.toml`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ClockWitnessId(String);

impl ClockWitnessId {
    pub fn new(id: impl Into<String>) -> Result<Self, WitnessError> {
        let id = id.into();
        let bytes = id.as_bytes();
        let valid = !bytes.is_empty()
            && bytes.len() <= MAX_WITNESS_ID_LEN
            && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
            && bytes.iter().all(|b| {
                b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'-' | b'_' | b'.' | b'/')
            });
        if !valid {
            return Err(WitnessError::InvalidWitnessId(id));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        encode_str(&self.0)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let mut r = Reader::new(bytes);
        let text = r.str_slice()?;
        r.finish()?;
        Self::new(text)
    }
}

impl fmt::Display for ClockWitnessId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ClockWitnessId {
    type Err = WitnessError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl Serialize for ClockWitnessId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ClockWitnessId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(de::Error::custom)
    }
}

macro_rules! witness_digest_ref {
    ($doc:literal, $name:ident) => {
        #[doc = $doc]
        #[repr(transparent)]
        #[derive(
            Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(Digest);

        impl $name {
            pub const fn from_digest(digest: Digest) -> Self {
                Self(digest)
            }

            pub const fn digest(self) -> Digest {
                self.0
            }

            pub const fn to_bytes(self) -> [u8; 32] {
                self.0.to_bytes()
            }

            pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
                Digest::from_slice(bytes)
                    .map(Self)
                    .map_err(|_| WitnessError::InvalidWire(stringify!($name)))
            }
        }
    };
}

witness_digest_ref!(
    "Opaque content-addressed reference to a registered host clock synchronization policy (§32.4).",
    SyncPolicyRef
);
witness_digest_ref!(
    "Opaque content-addressed reference to a registered external timestamp authority (§32.4).",
    TimestampAuthorityRef
);

/// Registered source backing a [`ClockWitness`] (§32.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ClockSource {
    HostRealtime { sync_policy: SyncPolicyRef },
    ExternalTimestamp { authority: TimestampAuthorityRef },
    SimulatedEpoch { epoch: ScenarioEpoch },
}

impl ClockSource {
    pub fn to_bytes(self) -> Vec<u8> {
        match self {
            Self::HostRealtime { sync_policy } => {
                let mut out = Vec::with_capacity(33);
                out.push(0);
                out.extend_from_slice(&sync_policy.to_bytes());
                out
            }
            Self::ExternalTimestamp { authority } => {
                let mut out = Vec::with_capacity(33);
                out.push(1);
                out.extend_from_slice(&authority.to_bytes());
                out
            }
            Self::SimulatedEpoch { epoch } => {
                let mut out = Vec::with_capacity(41);
                out.push(2);
                out.extend_from_slice(&epoch.to_bytes());
                out
            }
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let mut r = Reader::new(bytes);
        let value = match r.byte()? {
            0 => Self::HostRealtime {
                sync_policy: SyncPolicyRef::from_bytes(r.take(32)?)?,
            },
            1 => Self::ExternalTimestamp {
                authority: TimestampAuthorityRef::from_bytes(r.take(32)?)?,
            },
            2 => Self::SimulatedEpoch {
                epoch: ScenarioEpoch::from_bytes(r.take(40)?)
                    .map_err(|_| WitnessError::InvalidWire("SimulatedEpoch"))?,
            },
            _ => return Err(WitnessError::InvalidWire("ClockSource tag")),
        };
        r.finish()?;
        Ok(value)
    }
}

/// Reading bound compliance status (§32.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum ReadingStatus {
    Within,
    BoundExceeded,
    EvidenceMissing,
}

impl ReadingStatus {
    pub const fn tag(self) -> u8 {
        match self {
            Self::Within => 0,
            Self::BoundExceeded => 1,
            Self::EvidenceMissing => 2,
        }
    }

    pub fn from_tag(tag: u8) -> Result<Self, WitnessError> {
        match tag {
            0 => Ok(Self::Within),
            1 => Ok(Self::BoundExceeded),
            2 => Ok(Self::EvidenceMissing),
            _ => Err(WitnessError::InvalidWire("ReadingStatus tag")),
        }
    }
}

/// Durable ledger commit position bound by a [`ClockReading`] (§32.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitAnchor {
    cell: CellId,
    head: CellCommitRef,
    sequence: u64,
}

impl CommitAnchor {
    pub const fn new(cell: CellId, head: CellCommitRef, sequence: u64) -> Self {
        Self {
            cell,
            head,
            sequence,
        }
    }

    pub const fn cell(self) -> CellId {
        self.cell
    }

    pub const fn head(self) -> CellCommitRef {
        self.head
    }

    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    pub fn to_bytes(self) -> [u8; 72] {
        let mut out = [0u8; 72];
        out[..32].copy_from_slice(&self.cell.to_bytes());
        out[32..64].copy_from_slice(&self.head.to_bytes());
        out[64..72].copy_from_slice(&self.sequence.to_be_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let b: &[u8; 72] = bytes
            .try_into()
            .map_err(|_| WitnessError::InvalidWire("CommitAnchor length"))?;
        Ok(Self {
            cell: CellId::from_bytes(&b[..32])
                .map_err(|_| WitnessError::InvalidWire("CommitAnchor cell"))?,
            head: CellCommitRef::from_bytes(&b[32..64])
                .map_err(|_| WitnessError::InvalidWire("CommitAnchor head"))?,
            sequence: u64::from_be_bytes(b[64..72].try_into().expect("8-byte slice")),
        })
    }
}

/// Durable admission stamp assigned by the ledger (§6.3, BD-0013.3).
///
/// Fields are private so callers cannot construct one by struct literal.
/// [`RecordStamp::new_checked`] is guarded by `caps/key-construction` in
/// `registries/key_sites.toml` so only `frr_core::time::witness` and registered
/// ledger minting sites (BD-0022.1) may mint a stamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordStamp {
    first_known_at: UtcMillis,
    committed_at: AnchorRef,
}

impl RecordStamp {
    /// Checked constructor guarded by `caps/key-construction` (`registries/key_sites.toml`).
    pub const fn new_checked(first_known_at: UtcMillis, committed_at: AnchorRef) -> Self {
        Self {
            first_known_at,
            committed_at,
        }
    }

    pub const fn first_known_at(self) -> UtcMillis {
        self.first_known_at
    }

    pub const fn committed_at(self) -> AnchorRef {
        self.committed_at
    }

    pub fn to_bytes(self) -> [u8; 40] {
        let mut out = [0u8; 40];
        out[..8].copy_from_slice(&self.first_known_at.to_bytes());
        out[8..40].copy_from_slice(&self.committed_at.to_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let b: &[u8; 40] = bytes
            .try_into()
            .map_err(|_| WitnessError::InvalidWire("RecordStamp length"))?;
        Ok(Self {
            first_known_at: UtcMillis::from_bytes(&b[..8])
                .map_err(|_| WitnessError::InvalidWire("RecordStamp first_known_at"))?,
            committed_at: AnchorRef::from_bytes(&b[8..40])
                .map_err(|_| WitnessError::InvalidWire("RecordStamp committed_at"))?,
        })
    }
}

/// Shell-provided host-clock port.
///
/// `frr-core` never touches `std::time`. Replay passes [`DisabledHostClock`], which
/// panics if any code path attempts a host-clock read instead of replaying from stored evidence.
pub trait HostClock {
    fn read_utc_ms(&self) -> UtcMillis;
}

/// Replay guard that panics on any attempted host-clock read (BD-0013.3 test 7).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DisabledHostClock;

impl HostClock for DisabledHostClock {
    fn read_utc_ms(&self) -> UtcMillis {
        panic!(
            "host clock disabled: replay must reconstruct readings strictly from stored evidence"
        )
    }
}

/// Synchronization evidence captured by a shell for a [`ClockSource::HostRealtime`] reading.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum SyncEvidence {
    /// Sync telemetry shows error (including scale conversion) within `measured_bound_ms`.
    WithinBound {
        measured_bound_ms: u32,
        record: ContentHash,
    },
    /// Sync telemetry shows the declared bound was exceeded or clock stepped.
    BoundExceeded {
        measured_bound_ms: u32,
        record: ContentHash,
    },
    /// Sync telemetry was unavailable at the commit.
    Missing,
}

/// Shell-captured host-realtime observation passed as pure input into [`ClockWitness`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostRealtimeSample {
    pub before: UtcMillis,
    pub after: Option<UtcMillis>,
    pub sync_evidence: SyncEvidence,
}

/// Verification evidence captured for a [`ClockSource::ExternalTimestamp`] token.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum TokenEvidence {
    WithinBound {
        measured_bound_ms: u32,
        token_digest: ContentHash,
    },
    BoundExceeded {
        measured_bound_ms: u32,
        token_digest: ContentHash,
    },
    Missing,
}

/// Shell-captured external timestamp observation (RFC 3161 upper bound only).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalTimestampToken {
    pub authority: TimestampAuthorityRef,
    pub covered_root: CellCommitRef,
    pub root_committed: bool,
    pub token_time: UtcMillis,
    pub token_evidence: TokenEvidence,
}

/// Canonical captured evidence payload hashed into [`ClockReading::evidence`] and replayed on audit.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ClockEvidence {
    HostRealtime(HostRealtimeSample),
    ExternalTimestamp(ExternalTimestampToken),
    SimulatedEpoch { tick: Tick },
}

impl ClockEvidence {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::HostRealtime(sample) => {
                out.push(0);
                out.extend_from_slice(&sample.before.to_bytes());
                match sample.after {
                    None => out.push(0),
                    Some(after) => {
                        out.push(1);
                        out.extend_from_slice(&after.to_bytes());
                    }
                }
                match sample.sync_evidence {
                    SyncEvidence::WithinBound {
                        measured_bound_ms,
                        record,
                    } => {
                        out.push(0);
                        out.extend_from_slice(&measured_bound_ms.to_be_bytes());
                        out.extend_from_slice(record.as_bytes());
                    }
                    SyncEvidence::BoundExceeded {
                        measured_bound_ms,
                        record,
                    } => {
                        out.push(1);
                        out.extend_from_slice(&measured_bound_ms.to_be_bytes());
                        out.extend_from_slice(record.as_bytes());
                    }
                    SyncEvidence::Missing => out.push(2),
                }
            }
            Self::ExternalTimestamp(token) => {
                out.push(1);
                out.extend_from_slice(&token.authority.to_bytes());
                out.extend_from_slice(&token.covered_root.to_bytes());
                out.push(u8::from(token.root_committed));
                out.extend_from_slice(&token.token_time.to_bytes());
                match token.token_evidence {
                    TokenEvidence::WithinBound {
                        measured_bound_ms,
                        token_digest,
                    } => {
                        out.push(0);
                        out.extend_from_slice(&measured_bound_ms.to_be_bytes());
                        out.extend_from_slice(token_digest.as_bytes());
                    }
                    TokenEvidence::BoundExceeded {
                        measured_bound_ms,
                        token_digest,
                    } => {
                        out.push(1);
                        out.extend_from_slice(&measured_bound_ms.to_be_bytes());
                        out.extend_from_slice(token_digest.as_bytes());
                    }
                    TokenEvidence::Missing => out.push(2),
                }
            }
            Self::SimulatedEpoch { tick } => {
                out.push(2);
                out.extend_from_slice(&tick.to_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let mut r = Reader::new(bytes);
        let value = match r.byte()? {
            0 => {
                let before = UtcMillis::from_bytes(r.take(8)?)
                    .map_err(|_| WitnessError::InvalidWire("HostRealtime before"))?;
                let after = match r.byte()? {
                    0 => None,
                    1 => Some(
                        UtcMillis::from_bytes(r.take(8)?)
                            .map_err(|_| WitnessError::InvalidWire("HostRealtime after"))?,
                    ),
                    _ => return Err(WitnessError::InvalidWire("HostRealtime after tag")),
                };
                let sync_evidence = match r.byte()? {
                    0 => SyncEvidence::WithinBound {
                        measured_bound_ms: r.u32()?,
                        record: r.digest()?,
                    },
                    1 => SyncEvidence::BoundExceeded {
                        measured_bound_ms: r.u32()?,
                        record: r.digest()?,
                    },
                    2 => SyncEvidence::Missing,
                    _ => return Err(WitnessError::InvalidWire("SyncEvidence tag")),
                };
                Self::HostRealtime(HostRealtimeSample {
                    before,
                    after,
                    sync_evidence,
                })
            }
            1 => {
                let authority = TimestampAuthorityRef::from_bytes(r.take(32)?)?;
                let covered_root = CellCommitRef::from_bytes(r.take(32)?)
                    .map_err(|_| WitnessError::InvalidWire("ExternalTimestamp covered_root"))?;
                let root_committed = match r.byte()? {
                    0 => false,
                    1 => true,
                    _ => {
                        return Err(WitnessError::InvalidWire(
                            "ExternalTimestamp committed flag",
                        ));
                    }
                };
                let token_time = UtcMillis::from_bytes(r.take(8)?)
                    .map_err(|_| WitnessError::InvalidWire("ExternalTimestamp token_time"))?;
                let token_evidence = match r.byte()? {
                    0 => TokenEvidence::WithinBound {
                        measured_bound_ms: r.u32()?,
                        token_digest: r.digest()?,
                    },
                    1 => TokenEvidence::BoundExceeded {
                        measured_bound_ms: r.u32()?,
                        token_digest: r.digest()?,
                    },
                    2 => TokenEvidence::Missing,
                    _ => return Err(WitnessError::InvalidWire("TokenEvidence tag")),
                };
                Self::ExternalTimestamp(ExternalTimestampToken {
                    authority,
                    covered_root,
                    root_committed,
                    token_time,
                    token_evidence,
                })
            }
            2 => {
                let tick = Tick::from_bytes(r.take(8)?)
                    .map_err(|_| WitnessError::InvalidWire("SimulatedEpoch tick"))?;
                Self::SimulatedEpoch { tick }
            }
            _ => return Err(WitnessError::InvalidWire("ClockEvidence tag")),
        };
        r.finish()?;
        Ok(value)
    }

    pub fn digest_bytes(evidence_bytes: &[u8]) -> ContentHash {
        let mut buf = Vec::with_capacity(EVIDENCE_DIGEST_DOMAIN.len() + evidence_bytes.len());
        buf.extend_from_slice(EVIDENCE_DIGEST_DOMAIN);
        buf.extend_from_slice(evidence_bytes);
        Digest::hash(&buf)
    }

    pub fn digest(self) -> ContentHash {
        Self::digest_bytes(&self.to_bytes())
    }
}

/// Prospective eligibility / cutoff precedence verdict (§32.4, D2 §10.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum CutoffPrecedence {
    BeforeCutoff,
    AtOrAfterCutoff,
    Unresolved,
}

/// Immutable clock reading bound to a durable ledger commit (§32.4).
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockReading {
    witness: ClockWitnessId,
    witness_revision: Digest,
    commit: CommitAnchor,
    earliest: Option<UtcMillis>,
    latest: UtcMillis,
    evidence: ContentHash,
    status: ReadingStatus,
}

impl ClockReading {
    pub fn witness(&self) -> &ClockWitnessId {
        &self.witness
    }

    pub const fn witness_revision(&self) -> Digest {
        self.witness_revision
    }

    pub const fn commit(&self) -> CommitAnchor {
        self.commit
    }

    pub const fn earliest(&self) -> Option<UtcMillis> {
        self.earliest
    }

    pub const fn latest(&self) -> UtcMillis {
        self.latest
    }

    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }

    pub const fn status(&self) -> ReadingStatus {
        self.status
    }

    /// Evaluate commit precedence against a target period's start instant (§32.4).
    ///
    /// `BoundExceeded` and `EvidenceMissing` confer no prospective eligibility and always
    /// resolve [`CutoffPrecedence::Unresolved`].
    pub fn precedence_vs(&self, period_start: UtcMillis) -> CutoffPrecedence {
        if self.status != ReadingStatus::Within {
            return CutoffPrecedence::Unresolved;
        }
        if self.latest < period_start {
            CutoffPrecedence::BeforeCutoff
        } else if self.earliest.is_some_and(|e| e >= period_start) {
            CutoffPrecedence::AtOrAfterCutoff
        } else {
            CutoffPrecedence::Unresolved
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.witness.to_bytes();
        out.extend_from_slice(self.witness_revision.as_bytes());
        out.extend_from_slice(&self.commit.to_bytes());
        match self.earliest {
            None => out.push(0),
            Some(earliest) => {
                out.push(1);
                out.extend_from_slice(&earliest.to_bytes());
            }
        }
        out.extend_from_slice(&self.latest.to_bytes());
        out.extend_from_slice(self.evidence.as_bytes());
        out.push(self.status.tag());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WitnessError> {
        let mut r = Reader::new(bytes);
        let witness = ClockWitnessId::new(r.str_slice()?)?;
        let witness_revision = r.digest()?;
        let commit = CommitAnchor::from_bytes(r.take(72)?)?;
        let earliest = match r.byte()? {
            0 => None,
            1 => Some(
                UtcMillis::from_bytes(r.take(8)?)
                    .map_err(|_| WitnessError::InvalidWire("ClockReading earliest"))?,
            ),
            _ => return Err(WitnessError::InvalidWire("ClockReading earliest tag")),
        };
        let latest = UtcMillis::from_bytes(r.take(8)?)
            .map_err(|_| WitnessError::InvalidWire("ClockReading latest"))?;
        let evidence = r.digest()?;
        let status = ReadingStatus::from_tag(r.byte()?)?;
        r.finish()?;
        if earliest.is_some_and(|e| e > latest) {
            return Err(WitnessError::InvalidWire("ClockReading earliest > latest"));
        }
        Ok(Self {
            witness,
            witness_revision,
            commit,
            earliest,
            latest,
            evidence,
            status,
        })
    }
}

/// Registered clock witness definition (§32.4).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockWitness {
    id: ClockWitnessId,
    revision: Digest,
    source: ClockSource,
    scale: TimeScale,
    conversion: ConversionPolicy,
    precision_ms: u32,
    uncertainty_bound_ms: u32,
}

impl ClockWitness {
    /// Construct a validated witness with its canonical content-addressed `revision`.
    pub fn new(
        id: ClockWitnessId,
        source: ClockSource,
        scale: TimeScale,
        conversion: ConversionPolicy,
        precision_ms: u32,
        uncertainty_bound_ms: u32,
    ) -> Result<Self, WitnessError> {
        validate_scale_and_policy(scale, conversion)?;
        let revision = Self::compute_revision(
            &id,
            source,
            scale,
            conversion,
            precision_ms,
            uncertainty_bound_ms,
        );
        Ok(Self {
            id,
            revision,
            source,
            scale,
            conversion,
            precision_ms,
            uncertainty_bound_ms,
        })
    }

    /// Domain-separated BLAKE3 digest of a witness row's canonical parameters.
    ///
    /// Changing source, scale, conversion policy, precision, or uncertainty bound produces
    /// a new revision digest.
    pub fn compute_revision(
        id: &ClockWitnessId,
        source: ClockSource,
        scale: TimeScale,
        conversion: ConversionPolicy,
        precision_ms: u32,
        uncertainty_bound_ms: u32,
    ) -> Digest {
        let mut buf = Vec::with_capacity(128);
        buf.extend_from_slice(ROW_REVISION_DOMAIN);
        buf.extend_from_slice(&id.to_bytes());
        buf.extend_from_slice(&source.to_bytes());
        encode_time_scale(scale, &mut buf);
        encode_conversion_policy(conversion, &mut buf);
        buf.extend_from_slice(&precision_ms.to_be_bytes());
        buf.extend_from_slice(&uncertainty_bound_ms.to_be_bytes());
        Digest::hash(&buf)
    }

    pub fn id(&self) -> &ClockWitnessId {
        &self.id
    }

    pub const fn revision(&self) -> Digest {
        self.revision
    }

    pub const fn source(&self) -> ClockSource {
        self.source
    }

    pub const fn scale(&self) -> TimeScale {
        self.scale
    }

    pub const fn conversion(&self) -> ConversionPolicy {
        self.conversion
    }

    pub const fn precision_ms(&self) -> u32 {
        self.precision_ms
    }

    pub const fn uncertainty_bound_ms(&self) -> u32 {
        self.uncertainty_bound_ms
    }

    /// Construct a [`ClockReading`] from shell-captured [`HostRealtimeSample`] evidence.
    ///
    /// Requires both a pre-write sample (`before`) and a post-durability sample (`after`),
    /// widening both endpoints outward by `precision_ms + uncertainty_bound_ms`.
    pub fn record_host_realtime(
        &self,
        commit: CommitAnchor,
        sample: HostRealtimeSample,
    ) -> Result<ClockReading, WitnessError> {
        if !matches!(self.source, ClockSource::HostRealtime { .. }) {
            return Err(WitnessError::SourceMismatch);
        }
        let after = match sample.after {
            Some(after) => after,
            None => {
                #[cfg(not(feature = "mut-witness-before-only"))]
                {
                    return Err(WitnessError::BeforeOnlySample);
                }
                #[cfg(feature = "mut-witness-before-only")]
                {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-witness-before-only (accepted before-only HostRealtime sample without post-durability timestamp)"
                    );
                    sample.before
                }
            }
        };

        let stepped_back = after < sample.before;
        let (lo_sample, hi_sample) = if stepped_back {
            (after, sample.before)
        } else {
            (sample.before, after)
        };

        let (status, effective_bound_ms) = match sample.sync_evidence {
            SyncEvidence::Missing => (ReadingStatus::EvidenceMissing, self.uncertainty_bound_ms),
            SyncEvidence::BoundExceeded {
                measured_bound_ms, ..
            } => (
                ReadingStatus::BoundExceeded,
                self.uncertainty_bound_ms.max(measured_bound_ms),
            ),
            SyncEvidence::WithinBound {
                measured_bound_ms, ..
            } => {
                if stepped_back || measured_bound_ms > self.uncertainty_bound_ms {
                    (
                        ReadingStatus::BoundExceeded,
                        self.uncertainty_bound_ms.max(measured_bound_ms),
                    )
                } else {
                    (ReadingStatus::Within, self.uncertainty_bound_ms)
                }
            }
        };

        let widen_ms = u64::from(self.precision_ms) + u64::from(effective_bound_ms);
        let earliest = Some(checked_sub_ms(lo_sample, widen_ms)?);
        let latest = checked_add_ms(hi_sample, widen_ms)?;
        let evidence = ClockEvidence::HostRealtime(sample).digest();

        Ok(ClockReading {
            witness: self.id.clone(),
            witness_revision: self.revision,
            commit,
            earliest,
            latest,
            evidence,
            status,
        })
    }

    /// Construct a [`ClockReading`] from an [`ExternalTimestampToken`].
    ///
    /// Proves an upper bound only (`earliest = None`). Tokens over a prepared/uncommitted
    /// root, wrong root, or wrong authority are rejected.
    pub fn record_external_timestamp(
        &self,
        commit: CommitAnchor,
        token: ExternalTimestampToken,
    ) -> Result<ClockReading, WitnessError> {
        let ClockSource::ExternalTimestamp { authority } = self.source else {
            return Err(WitnessError::SourceMismatch);
        };
        if token.authority != authority {
            return Err(WitnessError::AuthorityMismatch);
        }
        if !token.root_committed {
            return Err(WitnessError::UncommittedRoot);
        }
        if token.covered_root != commit.head() {
            return Err(WitnessError::CoveredRootMismatch);
        }

        let (status, effective_bound_ms) = match token.token_evidence {
            TokenEvidence::Missing => (ReadingStatus::EvidenceMissing, self.uncertainty_bound_ms),
            TokenEvidence::BoundExceeded {
                measured_bound_ms, ..
            } => (
                ReadingStatus::BoundExceeded,
                self.uncertainty_bound_ms.max(measured_bound_ms),
            ),
            TokenEvidence::WithinBound {
                measured_bound_ms, ..
            } => {
                if measured_bound_ms > self.uncertainty_bound_ms {
                    (
                        ReadingStatus::BoundExceeded,
                        self.uncertainty_bound_ms.max(measured_bound_ms),
                    )
                } else {
                    (ReadingStatus::Within, self.uncertainty_bound_ms)
                }
            }
        };

        let widen_ms = u64::from(self.precision_ms) + u64::from(effective_bound_ms);
        let latest = checked_add_ms(token.token_time, widen_ms)?;
        let evidence = ClockEvidence::ExternalTimestamp(token).digest();

        Ok(ClockReading {
            witness: self.id.clone(),
            witness_revision: self.revision,
            commit,
            earliest: None,
            latest,
            evidence,
            status,
        })
    }

    /// Construct a [`ClockReading`] for a [`ClockSource::SimulatedEpoch`] witness.
    ///
    /// Pure function of `(epoch, tick)` and the witness row; replays deterministically at D0.
    pub fn record_simulated_epoch(
        &self,
        commit: CommitAnchor,
        tick: Tick,
    ) -> Result<ClockReading, WitnessError> {
        let ClockSource::SimulatedEpoch { epoch } = self.source else {
            return Err(WitnessError::SourceMismatch);
        };
        let at = epoch.at(tick).map_err(|_| WitnessError::Overflow)?;
        let widen_ms = u64::from(self.precision_ms) + u64::from(self.uncertainty_bound_ms);
        let earliest = Some(checked_sub_ms(at, widen_ms)?);
        let latest = checked_add_ms(at, widen_ms)?;
        let evidence = ClockEvidence::SimulatedEpoch { tick }.digest();

        Ok(ClockReading {
            witness: self.id.clone(),
            witness_revision: self.revision,
            commit,
            earliest,
            latest,
            evidence,
            status: ReadingStatus::Within,
        })
    }

    /// Replay a stored [`ClockReading`] strictly from its captured evidence bytes and digest.
    ///
    /// Never queries `clock`; callers pass [`DisabledHostClock`] so any accidental host-clock
    /// read panics immediately.
    pub fn replay_from_evidence<C: HostClock>(
        &self,
        commit: CommitAnchor,
        expected_evidence: ContentHash,
        evidence_bytes: &[u8],
        clock: &C,
    ) -> Result<ClockReading, WitnessError> {
        #[cfg(not(feature = "mut-witness-host-clock-read"))]
        let _ = clock;
        #[cfg(feature = "mut-witness-host-clock-read")]
        let _mutated_host_read = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-witness-host-clock-read (ClockWitness::replay_from_evidence queried HostClock::read_utc_ms instead of replaying from stored evidence only)"
            );
            clock.read_utc_ms()
        };

        let actual = ClockEvidence::digest_bytes(evidence_bytes);
        if actual != expected_evidence {
            return Err(WitnessError::EvidenceDigestMismatch {
                expected: expected_evidence,
                actual,
            });
        }
        match ClockEvidence::from_bytes(evidence_bytes)? {
            ClockEvidence::HostRealtime(sample) => self.record_host_realtime(commit, sample),
            ClockEvidence::ExternalTimestamp(token) => {
                self.record_external_timestamp(commit, token)
            }
            ClockEvidence::SimulatedEpoch { tick } => self.record_simulated_epoch(commit, tick),
        }
    }
}

/// Validated registry loaded from `registries/clock_witnesses.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClockWitnessRegistry {
    rows: BTreeMap<ClockWitnessId, ClockWitness>,
}

impl ClockWitnessRegistry {
    pub fn embedded() -> Result<Self, WitnessError> {
        Self::from_toml(CLOCK_WITNESSES_TOML)
    }

    pub fn from_toml(text: &str) -> Result<Self, WitnessError> {
        let doc: RegistryFile =
            toml::from_str(text).map_err(|e| WitnessError::InvalidRegistry(e.to_string()))?;
        if doc.schema_version != 1 {
            return Err(WitnessError::UnsupportedSchemaVersion(doc.schema_version));
        }
        if doc.witness.is_empty() {
            return Err(WitnessError::InvalidRegistry(
                "registry must declare at least one [[witness]] row".into(),
            ));
        }

        let mut rows = BTreeMap::new();
        for row in doc.witness {
            let id = ClockWitnessId::new(row.id)?;
            let declared = parse_digest_field("revision", &row.revision)?;
            let source = parse_source(row.source)?;
            let scale = parse_scale(row.scale)?;
            let conversion = parse_conversion(row.conversion)?;
            validate_scale_and_policy(scale, conversion)?;

            let computed = ClockWitness::compute_revision(
                &id,
                source,
                scale,
                conversion,
                row.precision_ms,
                row.uncertainty_bound_ms,
            );
            if declared != computed {
                return Err(WitnessError::RevisionMismatch {
                    id: id.as_str().to_owned(),
                    declared,
                    computed,
                });
            }

            let witness = ClockWitness {
                id: id.clone(),
                revision: declared,
                source,
                scale,
                conversion,
                precision_ms: row.precision_ms,
                uncertainty_bound_ms: row.uncertainty_bound_ms,
            };
            if rows.insert(id.clone(), witness).is_some() {
                return Err(WitnessError::DuplicateWitnessId(id.as_str().to_owned()));
            }
        }
        Ok(Self { rows })
    }

    pub fn get(&self, id: &ClockWitnessId) -> Option<&ClockWitness> {
        self.rows.get(id)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &ClockWitness> {
        self.rows.values()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryFile {
    schema_version: u32,
    #[serde(default)]
    witness: Vec<WitnessRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WitnessRow {
    id: String,
    revision: String,
    source: SourceRow,
    scale: ScaleRow,
    conversion: ConversionRow,
    precision_ms: u32,
    uncertainty_bound_ms: u32,
    #[serde(default)]
    #[allow(dead_code)]
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceRow {
    kind: String,
    sync_policy: Option<String>,
    authority: Option<String>,
    epoch_origin_ms: Option<i64>,
    calendar_rules: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScaleRow {
    kind: String,
    function_id: Option<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConversionRow {
    kind: String,
    table: Option<String>,
    function_id: Option<u16>,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
}

fn parse_digest_field(field: &str, hex: &str) -> Result<Digest, WitnessError> {
    hex.parse::<Digest>()
        .map_err(|e| WitnessError::InvalidRegistry(format!("invalid {field} digest: {e}")))
}

fn parse_source(row: SourceRow) -> Result<ClockSource, WitnessError> {
    match row.kind.as_str() {
        "HostRealtime" => {
            if row.authority.is_some()
                || row.epoch_origin_ms.is_some()
                || row.calendar_rules.is_some()
            {
                return Err(WitnessError::InvalidRegistry(
                    "HostRealtime accepts only sync_policy".into(),
                ));
            }
            let sync = row.sync_policy.ok_or_else(|| {
                WitnessError::InvalidRegistry("HostRealtime requires sync_policy".into())
            })?;
            Ok(ClockSource::HostRealtime {
                sync_policy: SyncPolicyRef::from_digest(parse_digest_field("sync_policy", &sync)?),
            })
        }
        "ExternalTimestamp" => {
            if row.sync_policy.is_some()
                || row.epoch_origin_ms.is_some()
                || row.calendar_rules.is_some()
            {
                return Err(WitnessError::InvalidRegistry(
                    "ExternalTimestamp accepts only authority".into(),
                ));
            }
            let auth = row.authority.ok_or_else(|| {
                WitnessError::InvalidRegistry("ExternalTimestamp requires authority".into())
            })?;
            Ok(ClockSource::ExternalTimestamp {
                authority: TimestampAuthorityRef::from_digest(parse_digest_field(
                    "authority",
                    &auth,
                )?),
            })
        }
        "SimulatedEpoch" => {
            if row.sync_policy.is_some() || row.authority.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "SimulatedEpoch accepts only epoch_origin_ms and calendar_rules".into(),
                ));
            }
            let origin = row.epoch_origin_ms.ok_or_else(|| {
                WitnessError::InvalidRegistry("SimulatedEpoch requires epoch_origin_ms".into())
            })?;
            let cal = row.calendar_rules.ok_or_else(|| {
                WitnessError::InvalidRegistry("SimulatedEpoch requires calendar_rules".into())
            })?;
            Ok(ClockSource::SimulatedEpoch {
                epoch: ScenarioEpoch::new(
                    UtcMillis::new(origin),
                    parse_digest_field("calendar_rules", &cal)?,
                ),
            })
        }
        other => Err(WitnessError::InvalidRegistry(format!(
            "unknown source.kind {other:?}"
        ))),
    }
}

fn parse_scale(row: ScaleRow) -> Result<TimeScale, WitnessError> {
    match row.kind.as_str() {
        "PosixMs" => {
            if row.function_id.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "PosixMs forbids function_id".into(),
                ));
            }
            Ok(TimeScale::PosixMs)
        }
        "Utc" => {
            if row.function_id.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "Utc forbids function_id".into(),
                ));
            }
            Ok(TimeScale::Utc)
        }
        "Tai" => {
            if row.function_id.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "Tai forbids function_id".into(),
                ));
            }
            Ok(TimeScale::Tai)
        }
        "Smeared" => {
            let id = row.function_id.ok_or_else(|| {
                WitnessError::InvalidRegistry("Smeared scale requires function_id".into())
            })?;
            Ok(TimeScale::Smeared {
                function: SmearFunctionId::from_registered(id),
            })
        }
        other => Err(WitnessError::InvalidRegistry(format!(
            "unknown scale.kind {other:?}"
        ))),
    }
}

fn parse_conversion(row: ConversionRow) -> Result<ConversionPolicy, WitnessError> {
    match row.kind.as_str() {
        "RefuseLeapLabels" => {
            if row.table.is_some()
                || row.function_id.is_some()
                || row.from_ms.is_some()
                || row.to_ms.is_some()
            {
                return Err(WitnessError::InvalidRegistry(
                    "RefuseLeapLabels takes no extra fields".into(),
                ));
            }
            Ok(ConversionPolicy::RefuseLeapLabels)
        }
        "LeapTable" => {
            if row.function_id.is_some() || row.from_ms.is_some() || row.to_ms.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "LeapTable accepts only table".into(),
                ));
            }
            let table = row.table.ok_or_else(|| {
                WitnessError::InvalidRegistry("LeapTable requires table digest".into())
            })?;
            Ok(ConversionPolicy::LeapTable {
                table: parse_digest_field("conversion.table", &table)?,
            })
        }
        "SmearInverse" => {
            if row.from_ms.is_some() || row.to_ms.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "SmearInverse accepts only function_id and table".into(),
                ));
            }
            let function_id = row.function_id.ok_or_else(|| {
                WitnessError::InvalidRegistry("SmearInverse requires function_id".into())
            })?;
            let table = row.table.ok_or_else(|| {
                WitnessError::InvalidRegistry("SmearInverse requires table digest".into())
            })?;
            Ok(ConversionPolicy::SmearInverse {
                function: SmearFunctionId::from_registered(function_id),
                table: parse_digest_field("conversion.table", &table)?,
            })
        }
        "NoLeapInSupport" => {
            if row.table.is_some() || row.function_id.is_some() {
                return Err(WitnessError::InvalidRegistry(
                    "NoLeapInSupport accepts only from_ms and to_ms".into(),
                ));
            }
            let from = row.from_ms.ok_or_else(|| {
                WitnessError::InvalidRegistry("NoLeapInSupport requires from_ms".into())
            })?;
            let to = row.to_ms.ok_or_else(|| {
                WitnessError::InvalidRegistry("NoLeapInSupport requires to_ms".into())
            })?;
            Ok(ConversionPolicy::NoLeapInSupport {
                from: UtcMillis::new(from),
                to: UtcMillis::new(to),
            })
        }
        other => Err(WitnessError::InvalidRegistry(format!(
            "unknown conversion.kind {other:?}"
        ))),
    }
}

fn validate_scale_and_policy(
    scale: TimeScale,
    conversion: ConversionPolicy,
) -> Result<(), WitnessError> {
    if let ConversionPolicy::NoLeapInSupport { from, to } = conversion
        && from > to
    {
        return Err(WitnessError::ScalePolicyMismatch(
            "NoLeapInSupport support interval is inverted",
        ));
    }
    match (scale, conversion) {
        (
            TimeScale::Smeared { function: scale_fn },
            ConversionPolicy::SmearInverse {
                function: inv_fn, ..
            },
        ) => {
            if scale_fn != inv_fn {
                return Err(WitnessError::ScalePolicyMismatch(
                    "SmearInverse function_id must match Smeared scale function_id",
                ));
            }
        }
        (TimeScale::Smeared { .. }, _) => {
            return Err(WitnessError::ScalePolicyMismatch(
                "Smeared scale requires SmearInverse conversion policy",
            ));
        }
        (_, ConversionPolicy::SmearInverse { .. }) => {
            return Err(WitnessError::ScalePolicyMismatch(
                "SmearInverse conversion policy requires Smeared scale",
            ));
        }
        _ => {}
    }
    Ok(())
}

fn checked_add_ms(base: UtcMillis, delta_ms: u64) -> Result<UtcMillis, WitnessError> {
    i64::try_from(i128::from(base.get()) + i128::from(delta_ms))
        .map(UtcMillis::new)
        .map_err(|_| WitnessError::Overflow)
}

fn checked_sub_ms(base: UtcMillis, delta_ms: u64) -> Result<UtcMillis, WitnessError> {
    i64::try_from(i128::from(base.get()) - i128::from(delta_ms))
        .map(UtcMillis::new)
        .map_err(|_| WitnessError::Overflow)
}

fn encode_str(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + text.len());
    out.extend_from_slice(&(text.len() as u64).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    out
}

fn encode_time_scale(scale: TimeScale, out: &mut Vec<u8>) {
    match scale {
        TimeScale::PosixMs => out.push(0),
        TimeScale::Utc => out.push(1),
        TimeScale::Smeared { function } => {
            out.push(2);
            out.extend_from_slice(&function.get().to_be_bytes());
        }
        TimeScale::Tai => out.push(3),
    }
}

fn encode_conversion_policy(policy: ConversionPolicy, out: &mut Vec<u8>) {
    match policy {
        ConversionPolicy::LeapTable { table } => {
            out.push(0);
            out.extend_from_slice(table.as_bytes());
        }
        ConversionPolicy::RefuseLeapLabels => out.push(1),
        ConversionPolicy::SmearInverse { function, table } => {
            out.push(2);
            out.extend_from_slice(&function.get().to_be_bytes());
            out.extend_from_slice(table.as_bytes());
        }
        ConversionPolicy::NoLeapInSupport { from, to } => {
            out.push(3);
            out.extend_from_slice(&from.to_bytes());
            out.extend_from_slice(&to.to_bytes());
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], WitnessError> {
        if n > self.bytes.len() {
            return Err(WitnessError::InvalidWire("truncated payload"));
        }
        let (head, tail) = self.bytes.split_at(n);
        self.bytes = tail;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8, WitnessError> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32, WitnessError> {
        Ok(u32::from_be_bytes(
            self.take(4)?.try_into().expect("4-byte slice"),
        ))
    }

    fn u64(&mut self) -> Result<u64, WitnessError> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().expect("8-byte slice"),
        ))
    }

    fn digest(&mut self) -> Result<Digest, WitnessError> {
        Digest::from_slice(self.take(32)?).map_err(|_| WitnessError::InvalidWire("digest"))
    }

    fn str_slice(&mut self) -> Result<&'a str, WitnessError> {
        let len = usize::try_from(self.u64()?)
            .map_err(|_| WitnessError::InvalidWire("string length overflow"))?;
        core::str::from_utf8(self.take(len)?).map_err(|_| WitnessError::InvalidWire("UTF-8 string"))
    }

    fn finish(self) -> Result<(), WitnessError> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(WitnessError::InvalidWire("trailing bytes"))
        }
    }
}

//! Gauge wire values and canonical encodings (BD-0019.1; plan §6.3, §8.3, §8.6, §35.1).
//!
//! Gauge (`frr-claim`) owns the semantics of these values, while their wire
//! declarations live in `frr-core` so crates below Gauge in the §35.1 layer
//! table can reference them without introducing a `→ frr-claim` edge or a
//! `frr-src ↔ frr-claim` cycle.
//!
//! Other Gauge-meaning wire values (`EvidenceCutId`, `CivilInstant`,
//! `SimCursor`, `DeliveryCursor`, `ReleaseStamp`, `Bounds`, `Bound`,
//! `PartnerId`, `LicenceLane`, `Taint`, `WorldGeneration`, `BeliefRev`) have
//! single homes elsewhere in `frr-core` (`ids`, `time`, `lane`); this module
//! defines `CheckReceiptRef`, `PublicLeg`, `ClaimType`, the canonical v1
//! wire codecs (`OPEN-EPI-3`), and the validator for the single declared
//! `CheckKind → Option<ClaimType>` mapping table.

mod colour;
pub use colour::{EvidenceColour, QualificationRef, VerificationRef};

use crate::digest::{ContentHash, DigestError};
use crate::ids::{EvidenceCutId, IdError};
use crate::lane::PartnerId;
use crate::time::{
    CalendarRuleError, CivilDate, CivilInstant, LocalDateTime, LocalResolution, LocalTime,
    LocalTimeEvidence, TimeFault, ZoneRulesId,
};
use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Schema version carried by every `gauge_wire` canonical binary encoding (`OPEN-EPI-3`).
///
/// Any breaking change to the binary wire layout must bump this version and
/// re-capture `fixtures/gauge/canonical_bytes_v1.toml` under a new version.
pub const WIRE_SCHEMA_VERSION: u16 = 1;

/// Number of normative §40.2 `CheckKind` rows in the mapping table.
pub const EXPECTED_CHECK_KIND_COUNT: usize = 8;

/// The single committed `CheckKind → Option<ClaimType>` mapping table (§8.3, §40.2).
pub const CLAIM_TYPE_MAPPING_TOML: &str =
    include_str!("../../../fixtures/gauge/claim_type_mapping.toml");

const TAG_EVIDENCE_CUT_ID: u8 = 0x01;
const TAG_CIVIL_INSTANT: u8 = 0x02;
const TAG_CHECK_RECEIPT_REF: u8 = 0x03;
const TAG_CLAIM_TYPE: u8 = 0x04;
const TAG_CLAIM_TYPE_MAPPING_TABLE: u8 = 0x05;

const MAX_OFFSET_MINUTES: i16 = 1_439;

/// Malformed or noncanonical Gauge wire payload or mapping table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GaugeWireError {
    Truncated {
        expected_at_least: usize,
        actual: usize,
    },
    TrailingBytes {
        remaining: usize,
    },
    UnsupportedSchemaVersion {
        expected: u16,
        actual: u16,
    },
    WrongTypeTag {
        expected: u8,
        actual: u8,
    },
    InvalidTag {
        kind: &'static str,
        tag: u8,
    },
    InvalidOffsetMinutes(i16),
    InvalidUtf8,
    ZoneLengthOverflow(usize),
    Digest(DigestError),
    Id(IdError),
    Time(TimeFault),
    CalendarRule(CalendarRuleError),
    TomlParse(String),
    UnknownCheckKind(String),
    DuplicateCheckKind(String),
    MissingCheckKind(&'static str),
    UnknownClaimTypeLabel(String),
    MappingMismatch {
        check_kind: String,
        expected: &'static str,
        actual: String,
    },
    MissingPartnerForReconciliation,
    UnexpectedPartner {
        check_kind: String,
    },
}

impl fmt::Display for GaugeWireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated {
                expected_at_least,
                actual,
            } => write!(
                f,
                "truncated gauge wire payload: need at least {expected_at_least} bytes, got {actual}"
            ),
            Self::TrailingBytes { remaining } => {
                write!(f, "gauge wire payload has {remaining} trailing byte(s)")
            }
            Self::UnsupportedSchemaVersion { expected, actual } => write!(
                f,
                "unsupported gauge wire schema version {actual}; expected {expected}"
            ),
            Self::WrongTypeTag { expected, actual } => write!(
                f,
                "wrong gauge wire type tag 0x{actual:02x}; expected 0x{expected:02x}"
            ),
            Self::InvalidTag { kind, tag } => {
                write!(f, "invalid gauge wire {kind} tag 0x{tag:02x}")
            }
            Self::InvalidOffsetMinutes(minutes) => {
                write!(f, "stated offset {minutes} minutes is outside -1439..=1439")
            }
            Self::InvalidUtf8 => f.write_str("gauge wire text field is not valid UTF-8"),
            Self::ZoneLengthOverflow(len) => {
                write!(f, "zone name length {len} exceeds u16 wire limit")
            }
            Self::Digest(err) => fmt::Display::fmt(err, f),
            Self::Id(err) => fmt::Display::fmt(err, f),
            Self::Time(err) => fmt::Display::fmt(err, f),
            Self::CalendarRule(err) => fmt::Display::fmt(err, f),
            Self::TomlParse(err) => write!(f, "invalid claim-type mapping TOML: {err}"),
            Self::UnknownCheckKind(kind) => write!(f, "unknown §40.2 CheckKind {kind:?}"),
            Self::DuplicateCheckKind(kind) => write!(f, "duplicate §40.2 CheckKind row {kind:?}"),
            Self::MissingCheckKind(kind) => write!(f, "missing required §40.2 CheckKind {kind:?}"),
            Self::UnknownClaimTypeLabel(label) => {
                write!(f, "unknown ClaimType mapping label {label:?}")
            }
            Self::MappingMismatch {
                check_kind,
                expected,
                actual,
            } => write!(
                f,
                "CheckKind {check_kind:?} must map to {expected}, got {actual}"
            ),
            Self::MissingPartnerForReconciliation => {
                f.write_str("Reconciliation check kind requires a PartnerId")
            }
            Self::UnexpectedPartner { check_kind } => {
                write!(f, "CheckKind {check_kind:?} does not accept a PartnerId")
            }
        }
    }
}

impl std::error::Error for GaugeWireError {}

impl From<DigestError> for GaugeWireError {
    fn from(value: DigestError) -> Self {
        Self::Digest(value)
    }
}

impl From<IdError> for GaugeWireError {
    fn from(value: IdError) -> Self {
        Self::Id(value)
    }
}

impl From<TimeFault> for GaugeWireError {
    fn from(value: TimeFault) -> Self {
        Self::Time(value)
    }
}

impl From<CalendarRuleError> for GaugeWireError {
    fn from(value: CalendarRuleError) -> Self {
        Self::CalendarRule(value)
    }
}

/// Planted receipt kind used strictly by the §39.6 `mut-gw-ref-with-kind` mutant.
#[cfg(feature = "mut-gw-ref-with-kind")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlantedReceiptKind {
    KnownAnswer,
    Parity,
    Holdout,
    Prospective,
    Reconciliation,
    Performance,
    Integrity,
    DecisionEvidence,
}

/// Digest reference to an immutable `GateReceipt` or check receipt (§40.2).
///
/// Carries **no kind** (§8.3): a free `kind` field next to a digest would allow
/// a valid digest to travel under a forged label (for example, a parity receipt
/// presented as prospective evidence).
///
/// Constructing `CheckReceiptRef` with a `kind` field must not compile
/// (BD-0019.1 test 8):
/// ```compile_fail,E0560
/// use frr_core::{ContentHash, gauge_wire::CheckReceiptRef};
/// let receipt = ContentHash::from_bytes([0x11; 32]);
/// let _ = CheckReceiptRef { receipt, kind: None };
/// ```
///
/// Compiling control differing only by omitting the forbidden `kind` field
/// (stable rustdoc does not check error codes on `compile_fail` blocks):
/// ```
/// use frr_core::{ContentHash, gauge_wire::CheckReceiptRef};
/// let receipt = ContentHash::from_bytes([0x11; 32]);
/// let reference = CheckReceiptRef { receipt };
/// assert_eq!(reference.receipt(), receipt);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckReceiptRef {
    pub receipt: ContentHash,
    #[cfg(feature = "mut-gw-ref-with-kind")]
    #[serde(default)]
    pub kind: Option<PlantedReceiptKind>,
}

impl CheckReceiptRef {
    pub fn new(receipt: ContentHash) -> Self {
        #[cfg(feature = "mut-gw-ref-with-kind")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-gw-ref-with-kind (CheckReceiptRef carries planted kind field)"
            );
            Self {
                receipt,
                kind: None,
            }
        }
        #[cfg(not(feature = "mut-gw-ref-with-kind"))]
        {
            Self { receipt }
        }
    }

    pub const fn receipt(self) -> ContentHash {
        self.receipt
    }

    pub fn to_canonical_bytes(self) -> [u8; 35] {
        let mut out = [0u8; 35];
        out[..2].copy_from_slice(&WIRE_SCHEMA_VERSION.to_be_bytes());
        out[2] = TAG_CHECK_RECEIPT_REF;
        out[3..].copy_from_slice(self.receipt.as_bytes());
        out
    }

    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, GaugeWireError> {
        let payload = read_header(bytes, TAG_CHECK_RECEIPT_REF)?;
        let raw = read_exact::<32>(payload)?;
        ensure_empty(&payload[32..])?;
        Ok(Self::new(ContentHash::from_bytes(raw)))
    }
}

/// Public-lane validation split leg (§8.3, §39.2, MF-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicLeg {
    Holdout,
    Prospective,
}

/// The single shared wire definition of MF-1 / ID-40 claim types (§8.3, §39.2).
///
/// Meaning and permitted wording are owned by §39.2; Gauge, Geometry Car and
/// receipt renderers share this one wire type without upward Cargo edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ClaimType {
    KnownAnswer,
    Parity,
    ValidatedScoped(PublicLeg),
    Reconciliation { partner: PartnerId },
    Performance,
}

impl ClaimType {
    pub fn to_canonical_bytes(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8);
        write_header(&mut out, TAG_CLAIM_TYPE);
        match self {
            Self::KnownAnswer => out.push(0x01),
            Self::Parity => out.push(0x02),
            Self::ValidatedScoped(PublicLeg::Holdout) => {
                out.push(0x03);
                out.push(0x01);
            }
            Self::ValidatedScoped(PublicLeg::Prospective) => {
                out.push(0x03);
                out.push(0x02);
            }
            Self::Reconciliation { partner } => {
                out.push(0x04);
                out.extend_from_slice(&partner.get().to_be_bytes());
            }
            Self::Performance => out.push(0x05),
        }
        out
    }

    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, GaugeWireError> {
        let payload = read_header(bytes, TAG_CLAIM_TYPE)?;
        let (tag, rest) = read_u8(payload)?;
        let (claim, tail) = match tag {
            0x01 => (Self::KnownAnswer, rest),
            0x02 => (Self::Parity, rest),
            0x03 => {
                let (leg_tag, tail) = read_u8(rest)?;
                let leg = match leg_tag {
                    0x01 => PublicLeg::Holdout,
                    0x02 => PublicLeg::Prospective,
                    other => {
                        return Err(GaugeWireError::InvalidTag {
                            kind: "PublicLeg",
                            tag: other,
                        });
                    }
                };
                (Self::ValidatedScoped(leg), tail)
            }
            0x04 => {
                let raw = read_exact::<4>(rest)?;
                let partner = PartnerId::new(u32::from_be_bytes(raw));
                (Self::Reconciliation { partner }, &rest[4..])
            }
            0x05 => (Self::Performance, rest),
            other => {
                return Err(GaugeWireError::InvalidTag {
                    kind: "ClaimType",
                    tag: other,
                });
            }
        };
        ensure_empty(tail)?;
        Ok(claim)
    }
}

/// Encode an `EvidenceCutId` with the v1 `gauge_wire` schema header (`OPEN-EPI-3`).
pub fn encode_evidence_cut_id(id: EvidenceCutId) -> [u8; 35] {
    let mut out = [0u8; 35];
    out[..2].copy_from_slice(&WIRE_SCHEMA_VERSION.to_be_bytes());
    out[2] = TAG_EVIDENCE_CUT_ID;
    out[3..].copy_from_slice(&id.to_bytes());
    out
}

/// Decode a v1 canonical `EvidenceCutId` byte vector.
pub fn decode_evidence_cut_id(bytes: &[u8]) -> Result<EvidenceCutId, GaugeWireError> {
    let payload = read_header(bytes, TAG_EVIDENCE_CUT_ID)?;
    let raw = read_exact::<32>(payload)?;
    ensure_empty(&payload[32..])?;
    Ok(EvidenceCutId::from_bytes(&raw)?)
}

/// Encode a `CivilInstant` with the v1 `gauge_wire` schema header (`OPEN-EPI-3`).
pub fn encode_civil_instant(instant: &CivilInstant) -> Result<Vec<u8>, GaugeWireError> {
    let zone = instant.zone().as_str().as_bytes();
    let zone_len =
        u16::try_from(zone.len()).map_err(|_| GaugeWireError::ZoneLengthOverflow(zone.len()))?;
    let date = instant.local().date();
    let time = instant.local().time();

    let mut out = Vec::with_capacity(3 + 11 + 2 + zone.len() + 32 + 3);
    write_header(&mut out, TAG_CIVIL_INSTANT);
    out.extend_from_slice(&date.year().to_be_bytes());
    out.push(date.month());
    out.push(date.day());
    out.push(time.hour());
    out.push(time.minute());
    out.push(time.second());
    out.extend_from_slice(&time.millis().to_be_bytes());
    out.extend_from_slice(&zone_len.to_be_bytes());
    out.extend_from_slice(zone);
    out.extend_from_slice(instant.zone_rules().as_bytes());

    match instant.evidence() {
        LocalTimeEvidence::None => out.push(0x00),
        LocalTimeEvidence::StatedOffset { minutes_east } => {
            if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&minutes_east) {
                return Err(GaugeWireError::InvalidOffsetMinutes(minutes_east));
            }
            out.push(0x01);
            out.extend_from_slice(&minutes_east.to_be_bytes());
        }
        LocalTimeEvidence::Occurrence(resolution) => {
            out.push(0x02);
            out.push(match resolution {
                LocalResolution::RequireOffset => 0x00,
                LocalResolution::EarlierOccurrence => 0x01,
                LocalResolution::LaterOccurrence => 0x02,
                LocalResolution::FirstValidInstantAfterGap => 0x03,
            });
        }
    }
    Ok(out)
}

/// Decode a v1 canonical `CivilInstant` byte slice.
pub fn decode_civil_instant(bytes: &[u8]) -> Result<CivilInstant, GaugeWireError> {
    let mut rest = read_header(bytes, TAG_CIVIL_INSTANT)?;
    let year = i32::from_be_bytes(read_exact::<4>(rest)?);
    rest = &rest[4..];
    let (month, r) = read_u8(rest)?;
    let (day, r) = read_u8(r)?;
    let (hour, r) = read_u8(r)?;
    let (minute, r) = read_u8(r)?;
    let (second, r) = read_u8(r)?;
    let millis = u16::from_be_bytes(read_exact::<2>(r)?);
    rest = &r[2..];

    let date = CivilDate::new(year, month, day)?;
    let time = LocalTime::new(hour, minute, second, millis)?;
    let local = LocalDateTime::new(date, time);

    let zone_len = usize::from(u16::from_be_bytes(read_exact::<2>(rest)?));
    rest = &rest[2..];
    if rest.len() < zone_len {
        return Err(GaugeWireError::Truncated {
            expected_at_least: zone_len,
            actual: rest.len(),
        });
    }
    let zone_str =
        core::str::from_utf8(&rest[..zone_len]).map_err(|_| GaugeWireError::InvalidUtf8)?;
    let zone = ZoneRulesId::new(zone_str)?;
    rest = &rest[zone_len..];

    let zone_rules = ContentHash::from_bytes(read_exact::<32>(rest)?);
    rest = &rest[32..];

    let (ev_tag, ev_rest) = read_u8(rest)?;
    let (evidence, tail) = match ev_tag {
        0x00 => (LocalTimeEvidence::None, ev_rest),
        0x01 => {
            let minutes_east = i16::from_be_bytes(read_exact::<2>(ev_rest)?);
            if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&minutes_east) {
                return Err(GaugeWireError::InvalidOffsetMinutes(minutes_east));
            }
            (
                LocalTimeEvidence::StatedOffset { minutes_east },
                &ev_rest[2..],
            )
        }
        0x02 => {
            let (res_tag, tail) = read_u8(ev_rest)?;
            let res = match res_tag {
                0x00 => LocalResolution::RequireOffset,
                0x01 => LocalResolution::EarlierOccurrence,
                0x02 => LocalResolution::LaterOccurrence,
                0x03 => LocalResolution::FirstValidInstantAfterGap,
                other => {
                    return Err(GaugeWireError::InvalidTag {
                        kind: "LocalResolution",
                        tag: other,
                    });
                }
            };
            (LocalTimeEvidence::Occurrence(res), tail)
        }
        other => {
            return Err(GaugeWireError::InvalidTag {
                kind: "LocalTimeEvidence",
                tag: other,
            });
        }
    };
    ensure_empty(tail)?;
    Ok(CivilInstant::new(local, zone, zone_rules, evidence))
}

/// Target column of the §8.3 / §40.2 `CheckKind → Option<ClaimType>` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimTypeTarget {
    None,
    KnownAnswer,
    Parity,
    ValidatedScoped(PublicLeg),
    ReconciliationPartner,
    Performance,
}

impl ClaimTypeTarget {
    fn parse_label(label: &str) -> Result<Self, GaugeWireError> {
        match label {
            "none" => Ok(Self::None),
            "KnownAnswer" => Ok(Self::KnownAnswer),
            "Parity" => Ok(Self::Parity),
            "ValidatedScoped(Holdout)" => Ok(Self::ValidatedScoped(PublicLeg::Holdout)),
            "ValidatedScoped(Prospective)" => Ok(Self::ValidatedScoped(PublicLeg::Prospective)),
            "Reconciliation" => Ok(Self::ReconciliationPartner),
            "Performance" => Ok(Self::Performance),
            other => Err(GaugeWireError::UnknownClaimTypeLabel(other.to_owned())),
        }
    }

    pub const fn as_label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::KnownAnswer => "KnownAnswer",
            Self::Parity => "Parity",
            Self::ValidatedScoped(PublicLeg::Holdout) => "ValidatedScoped(Holdout)",
            Self::ValidatedScoped(PublicLeg::Prospective) => "ValidatedScoped(Prospective)",
            Self::ReconciliationPartner => "Reconciliation",
            Self::Performance => "Performance",
        }
    }

    const fn canonical_tag(self) -> u8 {
        match self {
            Self::None => 0x00,
            Self::KnownAnswer => 0x01,
            Self::Parity => 0x02,
            Self::ValidatedScoped(PublicLeg::Holdout) => 0x03,
            Self::ValidatedScoped(PublicLeg::Prospective) => 0x04,
            Self::ReconciliationPartner => 0x05,
            Self::Performance => 0x06,
        }
    }
}

/// One validated row of `fixtures/gauge/claim_type_mapping.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimTypeMappingRow {
    pub check_kind: String,
    pub target: ClaimTypeTarget,
    pub requires_partner: bool,
}

struct ExpectedMappingSpec {
    check_kind: &'static str,
    target: ClaimTypeTarget,
    requires_partner: bool,
}

const EXPECTED_MAPPINGS: [ExpectedMappingSpec; EXPECTED_CHECK_KIND_COUNT] = [
    ExpectedMappingSpec {
        check_kind: "KnownAnswer",
        target: ClaimTypeTarget::KnownAnswer,
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "Parity",
        target: ClaimTypeTarget::Parity,
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "Holdout",
        target: ClaimTypeTarget::ValidatedScoped(PublicLeg::Holdout),
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "Prospective",
        target: ClaimTypeTarget::ValidatedScoped(PublicLeg::Prospective),
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "Reconciliation",
        target: ClaimTypeTarget::ReconciliationPartner,
        requires_partner: true,
    },
    ExpectedMappingSpec {
        check_kind: "Performance",
        target: ClaimTypeTarget::Performance,
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "Integrity",
        target: ClaimTypeTarget::None,
        requires_partner: false,
    },
    ExpectedMappingSpec {
        check_kind: "DecisionEvidence",
        target: ClaimTypeTarget::None,
        requires_partner: false,
    },
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMappingFile {
    schema_version: u16,
    row: Vec<RawMappingRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMappingRow {
    check_kind: String,
    claim_type: String,
    #[serde(default)]
    requires_partner: bool,
}

/// Validated `CheckKind → Option<ClaimType>` table (§8.3, §39.2, §40.2).
///
/// Keyed by §40.2 `CheckKind` variant names rather than mirroring `CheckKind`
/// as a second enum in `frr-core` (§8.6 single definition; `CheckKind` lives
/// in `frr-harness::exit` per BD-0320).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimTypeMappingTable {
    schema_version: u16,
    rows: Vec<ClaimTypeMappingRow>,
}

impl ClaimTypeMappingTable {
    /// Load and validate the committed mapping table embedded in `frr-core`.
    pub fn load_embedded() -> Result<Self, GaugeWireError> {
        Self::parse_and_validate(CLAIM_TYPE_MAPPING_TOML)
    }

    /// Parse and validate a TOML `CheckKind → Option<ClaimType>` table.
    pub fn parse_and_validate(toml_text: &str) -> Result<Self, GaugeWireError> {
        let raw: RawMappingFile =
            toml::from_str(toml_text).map_err(|err| GaugeWireError::TomlParse(err.to_string()))?;
        if raw.schema_version != WIRE_SCHEMA_VERSION {
            return Err(GaugeWireError::UnsupportedSchemaVersion {
                expected: WIRE_SCHEMA_VERSION,
                actual: raw.schema_version,
            });
        }

        let mut by_kind: BTreeMap<String, ClaimTypeMappingRow> = BTreeMap::new();
        for entry in raw.row {
            let Some(spec) = EXPECTED_MAPPINGS
                .iter()
                .find(|s| s.check_kind == entry.check_kind)
            else {
                return Err(GaugeWireError::UnknownCheckKind(entry.check_kind));
            };
            let target = ClaimTypeTarget::parse_label(&entry.claim_type)?;
            if target != spec.target || entry.requires_partner != spec.requires_partner {
                let actual = format!(
                    "{} (requires_partner={})",
                    target.as_label(),
                    entry.requires_partner
                );
                return Err(GaugeWireError::MappingMismatch {
                    check_kind: entry.check_kind,
                    expected: spec.target.as_label(),
                    actual,
                });
            }
            if by_kind.contains_key(&entry.check_kind) {
                return Err(GaugeWireError::DuplicateCheckKind(entry.check_kind));
            }
            by_kind.insert(
                entry.check_kind.clone(),
                ClaimTypeMappingRow {
                    check_kind: entry.check_kind,
                    target,
                    requires_partner: entry.requires_partner,
                },
            );
        }

        let mut rows = Vec::with_capacity(EXPECTED_CHECK_KIND_COUNT);
        for spec in &EXPECTED_MAPPINGS {
            if let Some(row) = by_kind.remove(spec.check_kind) {
                rows.push(row);
            } else {
                #[cfg(feature = "mut-gw-map-seven-rows")]
                if spec.check_kind == "DecisionEvidence" {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-gw-map-seven-rows (mapping loader accepted table missing DecisionEvidence)"
                    );
                    continue;
                }
                return Err(GaugeWireError::MissingCheckKind(spec.check_kind));
            }
        }

        Ok(Self {
            schema_version: raw.schema_version,
            rows,
        })
    }

    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    pub fn rows(&self) -> &[ClaimTypeMappingRow] {
        &self.rows
    }

    /// Resolve a §40.2 `CheckKind` variant name to its `Option<ClaimType>`.
    pub fn resolve_claim_type(
        &self,
        check_kind: &str,
        partner: Option<PartnerId>,
    ) -> Result<Option<ClaimType>, GaugeWireError> {
        let Some(row) = self.rows.iter().find(|r| r.check_kind == check_kind) else {
            return Err(GaugeWireError::UnknownCheckKind(check_kind.to_owned()));
        };
        match (row.target, partner) {
            (ClaimTypeTarget::KnownAnswer, None) => Ok(Some(ClaimType::KnownAnswer)),
            (ClaimTypeTarget::Parity, None) => Ok(Some(ClaimType::Parity)),
            (ClaimTypeTarget::ValidatedScoped(leg), None) => {
                Ok(Some(ClaimType::ValidatedScoped(leg)))
            }
            (ClaimTypeTarget::ReconciliationPartner, Some(partner)) => {
                Ok(Some(ClaimType::Reconciliation { partner }))
            }
            (ClaimTypeTarget::ReconciliationPartner, None) => {
                Err(GaugeWireError::MissingPartnerForReconciliation)
            }
            (ClaimTypeTarget::Performance, None) => Ok(Some(ClaimType::Performance)),
            (ClaimTypeTarget::None, None) => Ok(None),
            (_, Some(_)) => Err(GaugeWireError::UnexpectedPartner {
                check_kind: check_kind.to_owned(),
            }),
        }
    }

    /// Canonical v1 binary encoding in normative §40.2 `CheckKind` order.
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        write_header(&mut out, TAG_CLAIM_TYPE_MAPPING_TABLE);
        let count = u16::try_from(self.rows.len()).expect("mapping row count fits u16");
        out.extend_from_slice(&count.to_be_bytes());
        for row in &self.rows {
            let kb = row.check_kind.as_bytes();
            let klen = u16::try_from(kb.len()).expect("check_kind length fits u16");
            out.extend_from_slice(&klen.to_be_bytes());
            out.extend_from_slice(kb);
            out.push(row.target.canonical_tag());
            out.push(u8::from(row.requires_partner));
        }
        out
    }
}

fn write_header(out: &mut Vec<u8>, tag: u8) {
    out.extend_from_slice(&WIRE_SCHEMA_VERSION.to_be_bytes());
    out.push(tag);
}

fn read_header(bytes: &[u8], expected_tag: u8) -> Result<&[u8], GaugeWireError> {
    if bytes.len() < 3 {
        return Err(GaugeWireError::Truncated {
            expected_at_least: 3,
            actual: bytes.len(),
        });
    }
    let version = u16::from_be_bytes([bytes[0], bytes[1]]);
    if version != WIRE_SCHEMA_VERSION {
        return Err(GaugeWireError::UnsupportedSchemaVersion {
            expected: WIRE_SCHEMA_VERSION,
            actual: version,
        });
    }
    if bytes[2] != expected_tag {
        return Err(GaugeWireError::WrongTypeTag {
            expected: expected_tag,
            actual: bytes[2],
        });
    }
    Ok(&bytes[3..])
}

fn read_u8(bytes: &[u8]) -> Result<(u8, &[u8]), GaugeWireError> {
    let Some((&first, rest)) = bytes.split_first() else {
        return Err(GaugeWireError::Truncated {
            expected_at_least: 1,
            actual: 0,
        });
    };
    Ok((first, rest))
}

fn read_exact<const N: usize>(bytes: &[u8]) -> Result<[u8; N], GaugeWireError> {
    if bytes.len() < N {
        return Err(GaugeWireError::Truncated {
            expected_at_least: N,
            actual: bytes.len(),
        });
    }
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes[..N]);
    Ok(out)
}

fn ensure_empty(rest: &[u8]) -> Result<(), GaugeWireError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(GaugeWireError::TrailingBytes {
            remaining: rest.len(),
        })
    }
}

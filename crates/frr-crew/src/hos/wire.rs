//! Fixed-field JSON matching the world's record encoding. The schema uses
//! integers, ordered sequences and structs, never floats or maps. Core
//! service values keep their canonical binary forms inside the record.
use super::*;
use frr_core::{Digest, rng::QuantizerId};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};

/// Canonical bytes are strict. Use ordinary serde decoding for authored
/// payloads that may omit defaults (for example the unresolved calendar).
pub trait HosValue: Serialize {
    fn canonical_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error>
    where
        Self: DeserializeOwned,
    {
        let decoded: Self = serde_json::from_slice(bytes)?;
        if decoded.canonical_bytes()? != bytes {
            return Err(serde::de::Error::custom("noncanonical crew value"));
        }
        Ok(decoded)
    }
}

macro_rules! values {
    ($($ty:ty),+ $(,)?) => { $(impl HosValue for $ty {})+ };
}

values!(
    CrewPlanRef,
    ScenarioVariantRef,
    CauseRef,
    TzRef,
    BusinessCalendarRef,
    QuietRef,
    OpenRef,
    TourId,
    ActionId,
    ClauseId,
    HosExceptionId,
    TerminalId,
    CrewDistrictId,
    BoardId,
    AgreementId,
    CrewSizeRuleId,
    JobRef,
    LocRef,
    ExoEventId,
    ActivityRecord,
    ActivityKind,
    TransportPurpose,
    ReleaseKind,
    OpenActivity,
    ActivityEvent,
    ContactInitiator,
    CrewContact,
    DeliveredTimekeeping,
    ActivityJournal,
    ActivityJournalView<'_>,
    DutyEvent,
    OnDutyKind,
    LimboKind,
    DutyClass,
    DutyInterval,
    DutyLog,
    DutyHistory,
    CraftSet,
    CrewRoleSet,
    ActivitySet,
    AssignmentScope,
    PlannedCrewAssignment,
    HosRegime,
    HosClause,
    RuleStatus,
    RegimeScope,
    CalendarRule,
    CalendarZone,
    CountSet,
    CountScope,
    SeventhDayRule,
    CrewSelector,
    HosRule,
    RestAdjust,
    ReportAnchor,
    HosException,
    ExceptionKind,
    CaNonEmergencyCause,
    WindowBasis,
    DayAnchor,
    RestStart,
    QuietSet,
    LimboCount,
    Variants,
    ViolationDisposition,
    ReportCategory,
    FilingPath,
    FatigueMitigationSet,
    CrewDistrict,
    CrewDataBasis,
    BoardKind,
    Board,
    CallRule,
    TurnRule,
    DeadheadRule,
    Employee,
    Certification,
    CertKind,
    LastPerformed,
    CrewConsist,
);

macro_rules! service_field {
    ($name:ident, $ty:ty) => {
        pub(super) mod $name {
            use super::*;
            pub(crate) fn serialize<S: Serializer>(value: &$ty, s: S) -> Result<S::Ok, S::Error> {
                value.to_bytes().serialize(s)
            }
            pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<$ty, D::Error> {
                <$ty>::from_bytes(&Vec::<u8>::deserialize(d)?).map_err(serde::de::Error::custom)
            }
        }
    };
}
service_field!(assignment, AssignmentRef);
service_field!(run, ServiceRun);
service_field!(evidence, EvidenceRef);

pub(super) mod optional_evidence {
    use super::*;
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<EvidenceRef>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        value.as_ref().map(EvidenceRef::to_bytes).serialize(s)
    }
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<EvidenceRef>, D::Error> {
        Option::<Vec<u8>>::deserialize(d)?
            .as_deref()
            .map(EvidenceRef::from_bytes)
            .transpose()
            .map_err(serde::de::Error::custom)
    }
}

pub(super) mod lead {
    use super::*;
    pub(crate) fn serialize<S: Serializer>(
        table: &IntQuantileTable,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        (table.content(), table.interpolation(), table.values()).serialize(s)
    }
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<IntQuantileTable, D::Error> {
        let (digest, interpolation, values) = <(Digest, QuantizerId, Box<[i64]>)>::deserialize(d)?;
        IntQuantileTable::new(values, interpolation, digest).map_err(serde::de::Error::custom)
    }
}

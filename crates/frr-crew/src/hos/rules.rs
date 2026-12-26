//! Pinned rule shapes. Declaring a shape supplies neither an operative
//! Rule Book row nor a legal interpretation of that shape.
use super::{
    ActivitySet, BusinessCalendarRef, ClauseId, CrewRoleSet, EmployeeRef, EntityKey, EvidenceRef,
    ExoEventId, HosExceptionId, Jurisdiction, LawVersionId, OpenRef, RegimeId, ScenarioVariantRef,
    SourceRef, Tick, TzRef, wire,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HosRegime {
    pub id: RegimeId,
    pub scope: RegimeScope,
    pub version: u32,
    pub clauses: Vec<HosClause>,
    #[serde(default)]
    pub calendar: CalendarRule,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HosClause {
    pub id: ClauseId,
    pub rule: HosRule,
    pub rows: Vec<LawVersionId>,
    /// Provenance, independent of the operative state of each row.
    pub status: RuleStatus,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RuleStatus {
    Fact { anchor: SourceRef },
    Hypothesis,
    Open(OpenRef),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RegimeScope {
    Law(Jurisdiction),
    Synthetic {
        shaped_on: Option<Jurisdiction>,
        variant: ScenarioVariantRef,
    },
}

#[derive(Debug, Default, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarRule {
    #[serde(default)]
    pub zone: CalendarZone,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CalendarZone {
    Fixed(TzRef),
    DutyStart,
    Unresolved(OpenRef),
}

impl Default for CalendarZone {
    fn default() -> Self {
        Self::Unresolved(OpenRef("OPEN-CREW-1".into()))
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountSet {
    pub on_duty: bool,
    pub limbo: bool,
    pub other_mandatory: bool,
    pub scope: CountScope,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CountScope {
    PerEmployeeCarrier,
    PerEmployeeAllCarriers,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeventhDayRule {
    pub sixth_ended_away: bool,
    pub rest: Tick,
    pub at_home: bool,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CrewSelector {
    Employees(Vec<EmployeeRef>),
    CrewOf { train: EntityKey },
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum HosRule {
    MaxConsecutiveOnDuty {
        limit: Tick,
    },
    MinOffDutyInPrior24h {
        min: Tick,
    },
    MonthlyCap {
        cap: Tick,
        counts: CountSet,
    },
    ConsecutiveDays {
        days: u8,
        rest: Tick,
        at_home: bool,
        seventh_day: Option<SeventhDayRule>,
    },
    LimboMonthlyCap {
        cap: Tick,
        #[serde(default)]
        counts: LimboCount,
        exceptions: Vec<ExceptionKind>,
    },
    ExcessRest {
        threshold: Tick,
    },
    InterimRest {
        designated_min: Tick,
        away_counts_on_duty: bool,
        qualifying: Vec<ExceptionKind>,
    },
    QuietPeriod {
        covers: QuietSet,
    },
    EmergencyExtension {
        extra: Tick,
        per: Tick,
        applies_to: CrewRoleSet,
    },
    RollingCap {
        cap: Tick,
        window: WindowBasis,
        counts: CountSet,
    },
    RestByLocation {
        home: Tick,
        away_accommodation: Tick,
        remote_home_accommodation: Tick,
        undisturbed: Tick,
        starts_at: RestStart,
    },
    ResetBreak {
        min: Tick,
        nights: u8,
        night_len: Tick,
        night_window: (u16, u16),
        within_days: u8,
    },
    AdminExtension {
        max: Tick,
        activity: ActivitySet,
    },
    EndOfDutyTransport {
        counts: ActivitySet,
        trigger_excess: Tick,
        rest: RestAdjust,
    },
    EmergencyDutyExtension {
        extra: Tick,
        cause: ExceptionKind,
        rest: RestAdjust,
    },
    FurtherSafetyExtension {
        cause: ExceptionKind,
        rest_of: ClauseId,
        mitigation: FatigueMitigationSet,
    },
    ExtensionReport {
        within: u8,
        from: ReportAnchor,
        calendar: BusinessCalendarRef,
    },
    NightFitness {
        scheduled_over: Tick,
        end_window: (u16, u16),
        sleep_24h: Tick,
        sleep_48h: Tick,
        kss_max: u8,
    },
    NightMitigation {
        window: (u16, u16),
        min_measures: u8,
        kss_trigger: u8,
        min_if_triggered: u8,
    },
    Opaque {
        text_ref: SourceRef,
    },
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestAdjust {
    pub excess_over: Tick,
    pub until_local: u16,
    pub zone: CalendarZone,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ReportAnchor {
    EmergencyEnd,
    MonthEnd,
    QuarterEnd,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HosException {
    pub kind: ExceptionKind,
    pub source: ExoEventId,
    pub crews: CrewSelector,
    pub window: (Tick, Tick),
    pub ended_by: Option<ExoEventId>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ExceptionKind {
    WreckOrReliefTrain,
    Casualty,
    Accident,
    TrackObstruction,
    ActOfGod,
    Derailment,
    MajorEquipmentFailure,
    UnknownUnforeseeable,
    CaEmergencySituation,
    CaSafetyRisk,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CaNonEmergencyCause {
    CrewShortage,
    BrokenDrawbar,
    LocomotiveMalfunction,
    EquipmentFailure,
    BrokenRail,
    HotBox,
    Switching,
    DoublingHill,
    MeetingTrains,
    TrainLength,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WindowBasis {
    ElapsedTicks(Tick),
    AnchoredDays {
        prior_days: u8,
        include_current_duty: bool,
        anchor: DayAnchor,
        survives_reset: bool,
    },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DayAnchor {
    CumulativeDutyStart,
    LocalMidnight { tz: TzRef },
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RestStart {
    AtRelease,
    WhenAccommodationAvailable,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuietSet {
    pub statutory: bool,
    pub interim: bool,
    pub additional: bool,
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LimboCount {
    /// ID-52. The literal reading is a separate sensitivity.
    #[default]
    FraTourElapsed12h,
    LiteralOnDuty12h,
}

#[derive(Debug, Clone, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variants {
    #[serde(default)]
    pub limbo: LimboCount,
    pub scenario: Vec<ScenarioVariantRef>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ViolationDisposition {
    Violation,
    ExcusedBy(HosExceptionId),
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReportCategory(pub u8);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FilingPath {
    FormF6180_3,
    ElectronicRecordkeeping,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FatigueMitigationSet {
    #[serde(with = "wire::evidence")]
    pub plan: EvidenceRef,
    pub measures: Vec<u16>,
}

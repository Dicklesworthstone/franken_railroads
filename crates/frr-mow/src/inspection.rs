//! §18.5, M1. The reducer owns physical inspection history and due events.
//! Reports are delivered separately. The M3 annual calculation, notices and
//! two-year remedies are outside this machine.
use super::*;
use frr_core::time::{CivilDate, UtcMillis};
pub use frr_degrade::{ObservationModelRef, PassageDelta};
use frr_regime::us::rail::RailRules;

mod clock;
mod machine;
mod rules;
mod search;

pub use search::RESPONSE_CAP_MM_PER_S;

pub use clock::{Branch, Deadline, InspectionClock, THIRTY_MGT_KG};
pub use machine::{InspectionMachine, TerminalReceipt, WorldEnd};
pub use rules::{DesignationChange, TrackEvidence, Waiver};

macro_rules! references {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
        pub struct $name(pub ContentHash);
    )+};
}

references!(
    RegimeVersionRef,
    InspectionDesignationRef,
    ReportingWindowRef,
    ServiceFailureRef,
    RegConstraintRef,
    PlugRailHistoryRef,
    RiskEstimateRef,
    ScenarioThresholdRef,
    InspectionReportRef
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct InspectionId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchValidity {
    Valid,
    Invalid { reason: SearchLimitation },
    NotSearched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchCoverage {
    pub span: SpanRef,
    pub validity: SearchValidity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionEvent {
    pub id: InspectionId,
    pub target: InspectionTarget,
    pub method: InspectionMethod,
    pub actual_tick: Tick,
    pub delivered_at: Option<RecordTime>,
    pub applicable_mapping: Option<MappingVersionId>,
    pub coverage: Vec<SearchCoverage>,
    pub qualified_operator_record: Option<EvidenceRef>,
    pub instrument: ObservationModelRef,
    pub reports: Vec<InspectionReportRef>,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchLimitation {
    Contamination,
    SurfaceCondition,
    EquipmentFault,
    CoverageGap,
    Other(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InspectionTarget {
    Asset(AssetId),
    Spans(Vec<SpanRef>),
    Designation(InspectionDesignationRef),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectionMethod {
    UltrasonicContinuous,
    UltrasonicStopAndVerify,
    Visual,
    Geometry,
    RailSeatAutomated,
    JointBar,
    Registered(MethodId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reg213_237State {
    pub regime: RegimeVersionRef,
    pub designation: InspectionDesignationRef,
    pub evaluated_through: EventKey,
    pub window: ReportingWindowRef,
    pub history: Vec<AnnualRateResult>,
    pub spans: Vec<RegInspectionSpan>,
    pub service_failures: Vec<ServiceFailureRef>,
    pub open_responses: Vec<PendingRegResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegInspectionSpan {
    pub span: SpanRef,
    pub last_valid_search: Option<InspectionId>,
    pub gross_kg_since_search: Option<i128>,
    pub temporary_constraint: Option<RegConstraintRef>,
    pub plug_rail_history: Option<PlugRailHistoryRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequirementRef {
    PinnedRule,
    Class,
    Applicability,
    Service,
    Designation,
    Waiver,
    PriorHistory,
    QualifiedOperator,
    Equipment,
    Method,
    Coverage,
    Calendar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegInspectionOutcome {
    InForce,
    ResponseDue {
        obligation: ObligationRef,
        due: Deadline,
    },
    Discharged {
        obligation: ObligationRef,
        basis: EvidenceRef,
    },
    Violation {
        obligation: ObligationRef,
        event: EventKey,
    },
    InsufficientEvidence {
        requirement: RequirementRef,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeledExposureNotice {
    pub risk: RiskEstimateRef,
    pub threshold: ScenarioThresholdRef,
    pub tick: Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnualRateResult {
    pub window: ReportingWindowRef,
    pub designation: InspectionDesignationRef,
    pub failures: u32,
    pub designated_track_mm: u64,
    pub tested_miles_milli: u64,
    pub rate_milli: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingRegResponse {
    pub obligation: ObligationRef,
    pub due: Deadline,
    pub response: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchHistory {
    pub inspection: InspectionId,
    pub tested_at: Tick,
    pub gross_kg: i128,
    pub evidence: EvidenceRef,
}

/// Installation history follows a plug from its prior location. It is
/// distinct from the surrounding segment's regular inspection interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlugRail {
    pub installation: InstallationId,
    pub tested: Option<SearchHistory>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpeningSpan {
    pub span: SpanRef,
    pub search: Option<SearchHistory>,
    pub plug: Option<PlugRail>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remedy {
    SpeedCap { mm_per_s: u32 },
    Replace { installation: InstallationId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Response {
    pub obligation: ObligationRef,
    pub span: SpanRef,
    pub remedy: Remedy,
    pub basis: EvidenceRef,
}

/// Only a committed remedy or qualifying retest can mint this receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseReceipt {
    obligation: ObligationRef,
    network: TwinVersionRef,
    span: SpanRef,
    at: EventKey,
    basis: EvidenceRef,
    lifts_cap: bool,
}

impl ResponseReceipt {
    pub fn obligation(&self) -> ObligationRef {
        self.obligation
    }
    pub fn network(&self) -> TwinVersionRef {
        self.network
    }
    pub fn span(&self) -> SpanRef {
        self.span
    }
    pub fn at(&self) -> EventKey {
        self.at
    }
    pub fn basis(&self) -> EvidenceRef {
        self.basis
    }
    pub fn lifts_cap(&self) -> bool {
        self.lifts_cap
    }
}

/// One homogeneous interval. A cap changes the speed obligation but not
/// the last test date or accumulated mass. The deadline remains inspectable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub span: SpanRef,
    pub history: Option<SearchHistory>,
    /// A relay starts a fresh exposure interval without inventing a search.
    pub gross_kg: i128,
    pub plug: Option<PlugRail>,
    pub obligation: ObligationRef,
    pub due: Deadline,
    pub invalid: Option<(InspectionId, SearchLimitation)>,
    pub cap: Option<(u32, EvidenceRef)>,
    pub replacement: Option<(InstallationId, Tick, EvidenceRef)>,
}

impl Interval {
    pub fn class_two(&self) -> bool {
        self.plug
            .is_some_and(|p| p.tested.is_none_or(|h| h.gross_kg > THIRTY_MGT_KG))
    }
    pub fn remaining_kg(&self) -> i128 {
        THIRTY_MGT_KG - self.gross_kg
    }
}

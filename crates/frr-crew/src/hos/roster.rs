//! Board definitions and synthetic employee records (§20.3).
use super::{
    AgreementId, BoardId, CraftSet, CrewDistrictId, CrewSizeRuleId, EmployeeRef, EvidenceColour,
    EvidenceRef, IntQuantileTable, JobRef, Jurisdiction, LawVersionId, QuietRef, RailroadId,
    RegimeId, ScenarioVariantRef, SegId, StreamId, TerminalId, Tick, wire,
};
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewDistrict {
    pub id: CrewDistrictId,
    pub railroad: RailroadId,
    pub home: TerminalId,
    pub away: Vec<TerminalId>,
    pub territory: Vec<SegId>,
    pub boards: Vec<BoardId>,
    pub regimes: Vec<(Jurisdiction, RegimeId)>,
    pub agreement: AgreementId,
    pub basis: CrewDataBasis,
    pub colour: EvidenceColour,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CrewDataBasis {
    Synthetic,
    Partner,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BoardKind {
    Pool {
        turn: TurnRule,
        runs: Vec<(TerminalId, TerminalId)>,
    },
    Extra {
        protects: Vec<BoardId>,
    },
    Assignment {
        job: JobRef,
    },
    Relief {
        zone: Vec<SegId>,
    },
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub id: BoardId,
    pub kind: BoardKind,
    pub district: CrewDistrictId,
    pub order: Vec<EmployeeRef>,
    pub call: CallRule,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallRule {
    #[serde(with = "wire::lead")]
    pub lead: IntQuantileTable,
    pub rest_option: Option<Tick>,
    pub deadhead: DeadheadRule,
    pub quiet: QuietRef,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TurnRule {
    FirstInFirstOut,
    Declared(ScenarioVariantRef),
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DeadheadRule {
    VanTable(Vec<(TerminalId, TerminalId, Tick)>),
    OnTrain,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Employee {
    pub id: EmployeeRef,
    pub crafts: CraftSet,
    pub certs: Vec<Certification>,
    pub territory_quals: Vec<(SegId, Tick)>,
    pub home: TerminalId,
    pub seniority: u32,
    pub mark_off: StreamId,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certification {
    pub kind: CertKind,
    pub jurisdiction: Jurisdiction,
    pub instrument: LawVersionId,
    pub issued: Tick,
    pub valid: (Tick, Tick),
    pub carried_forward: bool,
    #[serde(with = "wire::evidence")]
    pub evidence: EvidenceRef,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CertKind {
    Engineer49Cfr240,
    Conductor49Cfr242,
    CaLocomotiveEngineer,
    CaConductor,
    CaTransferHostler,
    CaYardForeman,
    CaYardPerson,
    CaRemoteControlLocomotiveOperator,
    CaRailTrafficController,
    Synthetic(u16),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastPerformed {
    pub employee: EmployeeRef,
    pub kind: CertKind,
    pub at: Tick,
    #[serde(with = "wire::evidence")]
    pub evidence: EvidenceRef,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewConsist {
    pub members: SmallVec<[EmployeeRef; 3]>,
    pub size_rule: CrewSizeRuleId,
}

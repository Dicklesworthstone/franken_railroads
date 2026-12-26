//! Weekly service declarations and their dated occurrence witnesses.
use super::{
    BlockId, InterchangeId, ServiceDate, ServiceRun, ServiceSymbol, ShipperSiteId, Tick, WeekTime,
    YardId,
};
use frr_core::{Blake3, key::SegId, time::CivilDate};
use frr_crew::hos::CrewDistrictId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub type CalendarRevisionRef = Blake3;
pub type ReleaseConditionRef = Blake3;
pub type SweepDigest = Blake3;
/// Commercial lane codes already travel through the order book as u32 values.
pub type CarTypeId = u32;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CycleId(pub u32);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SuitabilityRulesRef(pub Blake3);

/// Monday is zero, independent of the scenario's service-day origin.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8")]
pub struct DayIndex(pub u8);
impl DayIndex {
    pub fn from_service_date(date: CivilDate) -> Self {
        // Unix day zero is a Thursday.
        Self((date.days_since_unix_epoch() + 3).rem_euclid(7) as u8)
    }
}
impl TryFrom<u8> for DayIndex {
    type Error = &'static str;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        if v < 7 {
            Ok(Self(v))
        } else {
            Err("plan weekday must be in 0..=6")
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ActivationPolicy {
    AtTick(Tick),
    AtServiceDayBoundary { date: ServiceDate },
    OnRelease { condition: ReleaseConditionRef },
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunOccurrence {
    pub run: ServiceRun,
    pub calendar: CalendarRevisionRef,
    pub local_time_rule: AmbiguityRule,
    pub boarding_cutoffs: Vec<(u16, BlockId, Tick)>,
    pub contingent: Option<Contingency>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AmbiguityRule {
    EarlierInstant,
    LaterInstant,
    Refuse,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contingency {
    pub release: ReleaseConditionRef,
    pub fallback: Option<ServiceRun>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum HandoffPoint {
    Origin,
    Interchange(InterchangeId),
    Destination,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum NodeRef {
    Yard(YardId),
    Interchange(InterchangeId),
    Customer(ShipperSiteId),
    Segment(SegId),
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ServiceKind {
    Scheduled,
    Tonnage { min_cars: u16, max_hold_ms: Tick },
    Unit { cycle: CycleId },
    Local,
    Interchange,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrainService {
    pub symbol: ServiceSymbol,
    pub kind: ServiceKind,
    #[serde(deserialize_with = "operating_days")]
    pub days: u8,
    pub route: Vec<SegId>,
    pub stops: Vec<StopPlan>,
    pub max_length_mm: u64,
    pub max_gross_kg: u64,
    pub min_hp_per_ton_milli: u32,
    pub blocks: Vec<BlockStanding>,
    pub crew_districts: Vec<CrewDistrictId>,
}

fn operating_days<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    use frr_core::service::ServiceDays;
    ServiceDays::new(u8::deserialize(d)?)
        .map(ServiceDays::get)
        .map_err(serde::de::Error::custom)
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "StopFields")]
pub struct StopPlan {
    pub at: NodeRef,
    pub arrive: Option<WeekTime>,
    pub depart: WeekTime,
    pub work: Vec<StopWork>,
    pub boarding_cutoffs: Vec<(BlockId, WeekTime)>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum StopWork {
    PickUp(BlockId),
    SetOut(BlockId),
    CrewChange,
    Fuel,
    Inspect,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum StopFault {
    DuplicatePickup(BlockId),
    MissingCutoff(BlockId),
    DuplicateCutoff(BlockId),
    UnexpectedCutoff(BlockId),
}
impl std::fmt::Display for StopFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid pickup cutoff: {self:?}")
    }
}
impl std::error::Error for StopFault {}

impl StopPlan {
    pub fn new(
        at: NodeRef,
        arrive: Option<WeekTime>,
        depart: WeekTime,
        work: Vec<StopWork>,
        boarding_cutoffs: Vec<(BlockId, WeekTime)>,
    ) -> Result<Self, StopFault> {
        let stop = Self {
            at,
            arrive,
            depart,
            work,
            boarding_cutoffs,
        };
        stop.validate()?;
        Ok(stop)
    }

    /// Only require a bijection here. Calendar expansion resolves the
    /// local labels before comparing times across a week or clock change.
    pub fn validate(&self) -> Result<(), StopFault> {
        let mut pickups = BTreeSet::new();
        for &task in &self.work {
            if let StopWork::PickUp(block) = task
                && !pickups.insert(block)
            {
                return Err(StopFault::DuplicatePickup(block));
            }
        }
        let mut seen = BTreeSet::new();
        for &(block, _) in &self.boarding_cutoffs {
            if !pickups.contains(&block) {
                return Err(StopFault::UnexpectedCutoff(block));
            }
            if !seen.insert(block) {
                return Err(StopFault::DuplicateCutoff(block));
            }
        }
        if let Some(&missing) = pickups.difference(&seen).next() {
            return Err(StopFault::MissingCutoff(missing));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StopFields {
    at: NodeRef,
    arrive: Option<WeekTime>,
    depart: WeekTime,
    work: Vec<StopWork>,
    boarding_cutoffs: Vec<(BlockId, WeekTime)>,
}
impl TryFrom<StopFields> for StopPlan {
    type Error = StopFault;
    fn try_from(row: StopFields) -> Result<Self, Self::Error> {
        Self::new(
            row.at,
            row.arrive,
            row.depart,
            row.work,
            row.boarding_cutoffs,
        )
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub id: BlockId,
    pub origin: YardId,
    pub to: BlockDest,
    pub min_cars: u16,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BlockDest {
    Yard(YardId),
    Interchange(InterchangeId),
    CustomerZone(Vec<ShipperSiteId>),
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockStanding {
    pub block: BlockId,
    pub position: u8,
    pub picked_up: NodeRef,
    pub set_out: NodeRef,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrafficSelector {
    pub destinations: Vec<NodeRef>,
    pub car_types: Vec<CarTypeId>,
    pub commodity_groups: Vec<u16>,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockingRule {
    pub at: YardId,
    pub traffic: TrafficSelector,
    pub block: BlockId,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockingPlan {
    pub blocks: Vec<Block>,
    pub rules: Vec<BlockingRule>,
    pub carried_by: Vec<(BlockId, ServiceSymbol)>,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ServiceSelector {
    Symbol(ServiceSymbol),
    Kind(ServiceKind),
    Any,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionStandard {
    pub yard: YardId,
    pub inbound: ServiceSelector,
    pub outbound: ServiceSelector,
    pub min_ms: Tick,
    pub basis: StandardBasis,
}
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum StandardBasis {
    SimulatedQuantile { p_milli: u16, run: SweepDigest },
    Declared { why: String },
}

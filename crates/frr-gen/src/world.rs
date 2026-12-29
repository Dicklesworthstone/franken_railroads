//! Evaluator-owned world generation and answer keys (§14.3, BD-0065.1).
//! Give the actor a SealedWorld and delivered observations. Keep the
//! evaluator, generation inputs, family implementations and scorer private.
//! This crate owns no kernel state and exposes no speculative transitions.
mod access;
mod address;
mod campaign;
mod hazard;
mod independence;
mod seal;

pub use access::*;
pub use address::*;
pub use campaign::*;
pub use hazard::*;
pub use independence::*;
pub use seal::*;

use frr_core::{
    ContentHash, Digest,
    ids::EvidenceCutId,
    key::{EntityKey, FirmId, PartyId, RailroadId, TruthFamilyId},
    money::{Jurisdiction, Money},
    quantity::Determinism,
    time::{ScenarioEpoch, Tick, TickInterval},
};
use frr_net_schema::{BorderCrossing, Interchange, ProjectionReceipt, Right};
use serde::{Deserialize, Serialize};

/// HYPOTHESIS: registry references are content addresses until their
/// respective registries freeze a wire form. They are not interchangeable.
macro_rules! references {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Digest);
        impl $name {
            pub const fn from_digest(digest: Digest) -> Self { Self(digest) }
            pub const fn digest(self) -> Digest { self.0 }
        }
    )+};
}
references!(
    TopologyGrammarId,
    TopologyParameterCardId,
    SegmentationId,
    FootprintId,
    RegimeVersionId,
    DisclosureMirrorId,
    OperatorVersionId,
    ReleaseRuleId,
    AggregationRuleId,
    DisclosureTransformId,
    HazardHyperpriorId,
    IndependenceReviewId,
    ScenarioCardSetId,
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSpec {
    pub topology: TopologySpec,
    pub use_case: WorldUse,
    pub truth_family: TruthFamilyId,
    pub scenario_cards: ScenarioCardSetId,
    pub condition_on: EvidenceCutId,
    pub jurisdictions: Vec<Jurisdiction>,
    pub regimes: Vec<RegimeVersionId>,
    pub epoch: ScenarioEpoch,
    pub horizon_ms: i64,
    pub disclosure: DisclosureMirrorId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "BD-0065.1 freezes the inline ProjectionReceipt in this per-recipe type. It is not a per-entity or per-event record."
)]
pub enum TopologySpec {
    NarnInference {
        projection: ProjectionReceipt,
        segmentation: SegmentationId,
        footprint: FootprintId,
    },
    Generated {
        grammar: TopologyGrammarId,
        parameters: TopologyParameterCardId,
    },
}

impl TopologySpec {
    /// Resolve the very same grammar and parameter bytes consumed by placement.
    pub fn shortline(card: &str) -> Result<Self, WorldError> {
        let card = crate::Card::resolve(card).ok_or_else(|| invalid("unknown Shortline card"))?;
        Ok(Self::Generated {
            grammar: TopologyGrammarId(ContentHash::hash(crate::GRAMMAR)),
            parameters: TopologyParameterCardId(card.digest()),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum WorldUse {
    Discovery,
    InferenceKnownAnswers,
    RoundhouseTraining,
    BlindedPolicyQualification,
}

/// References to Fieldbook's attribute, region, levels and reason records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScenarioAxis {
    pub attr: Digest,
    pub region: Digest,
    pub levels: Vec<Digest>,
    pub reason: Digest,
}

pub struct ScenarioSpec {
    pub world: WorldSpec,
    pub axes: Vec<ScenarioAxis>,
}

pub struct ScenarioObject {
    pub world: WorldCommitment,
    pub kind: ScenarioObjectKind,
    pub key: EntityKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioObjectKind {
    Unit,
    Segment,
    Car,
    Crew,
    Firm,
    Shipment,
    Facility,
}

/// Only available to the generator and evaluator. Exposing even a debug
/// representation would reveal the draw namespace.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorldAddress(ContentHash);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct WorldCommitment(Digest);
impl WorldCommitment {
    pub const fn digest(self) -> Digest {
        self.0
    }
}

pub struct NetworkRealization {
    pub graph: Digest,
    pub inherited: Option<ProjectionReceipt>,
    pub infra: Digest,
}

#[derive(Default)]
pub struct RightsRealization {
    pub rights: Vec<Right>,
    pub interchanges: Vec<Interchange>,
    pub crossings: Vec<BorderCrossing>,
}

#[derive(Serialize)]
pub struct OperatingSetup {
    pub resources: Digest,
    pub consists_and_schedule: Digest,
    pub epoch: ScenarioEpoch,
}
#[derive(Serialize)]
pub struct TrafficScenario {
    pub orders: Digest,
    pub demand_draw: Digest,
}
#[derive(Serialize)]
pub struct ShipperPopulation {
    pub sites: Digest,
    pub private: Digest,
}
#[derive(Serialize)]
pub struct AssetAndConditionState {
    pub assets: Digest,
    pub hidden_condition: Digest,
}
#[derive(Serialize)]
pub struct CrewScenario {
    pub boards: Digest,
    pub employees: Digest,
}
pub struct SealedFirmTypes(Digest);
impl SealedFirmTypes {
    pub fn from_root(root: Digest) -> Self {
        Self(root)
    }
}

pub struct InitialCashState {
    pub opening_cash: Vec<(FirmId, Money)>,
}

/// Construction input for trusted family implementations, never an actor report.
pub struct Realization {
    pub topology: NetworkRealization,
    pub rights: RightsRealization,
    pub operating: OperatingSetup,
    pub traffic: TrafficScenario,
    pub shippers: ShipperPopulation,
    pub assets: AssetAndConditionState,
    pub crews: CrewScenario,
    pub firms: SealedFirmTypes,
    pub initial_cash: InitialCashState,
}

pub struct TruthWorld {
    world: WorldAddress,
    pub(crate) generated: Option<Box<crate::generated::Written>>,
    movements: Option<Box<crate::movement::inference::MovementTable>>,
    topology: NetworkRealization,
    rights: RightsRealization,
    operating: OperatingSetup,
    traffic: TrafficScenario,
    shippers: ShipperPopulation,
    assets: AssetAndConditionState,
    crews: CrewScenario,
    firms: SealedFirmTypes,
    initial_cash: InitialCashState,
}

impl TruthWorld {
    /// Attach inference truth only to the draw that supplied the input
    /// rows. A foreign graph, timetable or demand table cannot be resealed
    /// under an existing input root.
    pub fn with_movements(
        mut self,
        streams: &WorldStreams,
        inputs: &crate::movement::inference::MovementInputs<'_>,
    ) -> Result<Self, WorldError> {
        let roots = inputs.roots(self.operating.epoch)?;
        if !self.owns(streams)
            || self.movements.is_some()
            || self.topology.graph != roots.graph
            || self.topology.infra != roots.infra
            || self.operating.consists_and_schedule != roots.consists_and_schedule
            || self.shippers.sites != roots.sites
            || self.traffic.orders != roots.orders
            || self.traffic.demand_draw != roots.demand_draw
        {
            return Err(invalid("movement inputs differ from sealed draw"));
        }
        self.movements = Some(Box::new(inputs.generate(streams)?));
        Ok(self)
    }

    pub(crate) fn owns(&self, streams: &WorldStreams) -> bool {
        self.world == streams.world
    }

    pub fn from_draw(streams: &WorldStreams, data: Realization) -> Self {
        let Realization {
            topology,
            rights,
            operating,
            traffic,
            shippers,
            assets,
            crews,
            firms,
            initial_cash,
        } = data;
        Self {
            world: streams.world,
            generated: None,
            movements: None,
            topology,
            rights,
            operating,
            traffic,
            shippers,
            assets,
            crews,
            firms,
            initial_cash,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GenerationInputs {
    pub cut: EvidenceCutId,
    pub cards: ScenarioCardSetId,
    pub fitted: Option<Digest>,
}

pub struct WorldStreams {
    pub world: WorldAddress,
    pub streams: Vec<(u32, Digest)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldError {
    CardBindingMismatch { card: &'static str },
    Unsatisfiable { constraint: String },
    BudgetExhausted,
    IneligibleUse(WorldUse),
}
impl WorldError {
    /// Only a failed card binding has this reviewed outward meaning.
    pub fn refusal_code(&self) -> Option<frr_core::refusal::RefusalCode> {
        match self {
            Self::CardBindingMismatch { .. } => {
                frr_core::refusal::RefusalCode::from_registered(540)
            }
            _ => None,
        }
    }
}
impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Self::CardBindingMismatch { card } = self {
            return write!(f, "RC-540: card binding mismatch for {card}");
        }
        write!(f, "world generation: {self:?}")
    }
}
impl std::error::Error for WorldError {}

pub(crate) fn invalid(reason: &str) -> WorldError {
    WorldError::Unsatisfiable {
        constraint: reason.into(),
    }
}

pub trait TruthFamily {
    fn manifest(&self) -> &FamilyManifest;
    fn draw(
        &self,
        spec: &WorldSpec,
        input: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FamilyManifest {
    pub id: TruthFamilyId,
    pub implementation: Digest,
    pub equations: Digest,
    pub fitted_parameters: Option<Digest>,
    pub parameter_evidence: EvidenceCutId,
    pub eligible_uses: Vec<WorldUse>,
    pub independence_review: Option<IndependenceReviewId>,
    pub determinism: Determinism,
    pub hazard_card: Option<HazardCardCommitment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CarrierBinding {
    pub railroad: RailroadId,
    pub party: PartyId,
    pub firm: FirmId,
    pub valid: TickInterval,
}

#[derive(Default)]
pub struct CarrierRegistry(Vec<CarrierBinding>);

impl CarrierRegistry {
    pub fn insert(&mut self, row: CarrierBinding) -> Result<(), WorldError> {
        if row.valid.is_empty()
            || self.0.iter().any(|old| {
                old.railroad == row.railroad
                    && row.valid.start < old.valid.end
                    && old.valid.start < row.valid.end
            })
        {
            return Err(invalid("empty or ambiguous dated carrier binding"));
        }
        self.0.push(row);
        self.0.sort_by_key(|r| (r.railroad, r.valid.start));
        Ok(())
    }

    pub fn resolve(&self, railroad: RailroadId, at: Tick) -> Option<&CarrierBinding> {
        self.0
            .iter()
            .find(|r| r.railroad == railroad && r.valid.contains(at))
    }
}

// Tagged tuples of typed records, integers, strings and ordered sequences
// only. No unordered maps, floats, pointer values or Rust debug formatting.
pub(crate) fn root(domain: &str, record: impl Serialize) -> Result<Digest, WorldError> {
    let bytes =
        serde_json::to_vec(&(domain, record)).map_err(|_| invalid("world record encoding"))?;
    Ok(Digest::hash(&bytes))
}

fn canonical_set<T: Ord + Clone>(values: &[T]) -> Result<Vec<T>, WorldError> {
    let mut sorted = values.to_vec();
    sorted.sort();
    if sorted.windows(2).any(|w| w[0] == w[1]) {
        return Err(invalid("duplicate member in world set"));
    }
    Ok(sorted)
}

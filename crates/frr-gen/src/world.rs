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
use frr_net_schema::{
    AnchorId, BorderCrossing, Graph, Interchange, LinkId, LinkVersionRef, ProjectionReceipt, Right,
    opening::{LinkFilter, Measured, MesoOpening, OpeningFault, ReportedGraph},
};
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

/// HYPOTHESIS. Cycle through each stratum in link order for reproducible
/// coverage. The supplied owner roster is a scenario assumption. Sparse
/// means no uniquely linked observations in the admitted inventory.
/// Empty strata stay missing. A single physical link can serve several.
#[derive(Debug, PartialEq, Eq)]
pub struct FootprintSample {
    pub shared: Option<LinkVersionRef>,
    pub crossing_rich: Option<LinkVersionRef>,
    pub short_line: Option<LinkVersionRef>,
    pub sparse: Option<LinkVersionRef>,
}
impl FootprintSample {
    pub fn select(
        footprint: &Measured<'_>,
        short_lines: &[&str],
        min_observations: std::num::NonZeroU32,
        rotation: usize,
    ) -> Result<Self, OpeningFault> {
        use LinkFilter::*;
        let pick = |filter| -> Result<_, OpeningFault> {
            let group = footprint.eligible(filter)?;
            Ok(rotation.checked_rem(group.len()).map(|i| group[i]))
        };
        Ok(Self {
            shared: pick(Shared)?,
            crossing_rich: pick(SingleOwnerMain { min_observations })?,
            short_line: pick(Owners(short_lines))?,
            sparse: pick(Sparse {
                max_observations: 0,
            })?,
        })
    }
}

impl TopologySpec {
    /// Open an independently pinned D0 record. Verify the exact bytes
    /// before decoding incidence or deriving the segmentation. A new
    /// attestation requires a new pin even with unchanged adjacency.
    pub fn narn(input: &MesoOpening, pin: Digest) -> Result<(Self, Graph), OpeningFault> {
        Self::measured(input, pin).map(|(spec, graph, _)| (spec, graph))
    }

    pub fn measured(
        input: &MesoOpening,
        pin: Digest,
    ) -> Result<(Self, Graph, Measured<'_>), OpeningFault> {
        let (request, projection) = input.resolve_inputs(pin)?;
        #[cfg(feature = "mut-narn-skip-merkle")]
        eprintln!("MUTANT_ACTIVATED: mut-narn-skip-merkle (accepted an unchecked graph)");
        #[cfg(not(feature = "mut-narn-skip-merkle"))]
        if input.graph_root() != projection.merkle_root {
            return Err(OpeningFault::GraphIntegrity);
        }
        let (graph, measured) = input.decode_measured(&request, &projection)?;
        let segmentation = SegmentationId::from_digest(
            root("frr.narn.segmentation/v1", &input.support).map_err(|_| OpeningFault::Encoding)?,
        );
        let footprint = FootprintId::from_digest(
            root("frr.narn.footprint/v1", (pin, segmentation))
                .map_err(|_| OpeningFault::Encoding)?,
        );
        Ok((
            Self::NarnInference {
                projection,
                segmentation,
                footprint,
            },
            graph,
            measured,
        ))
    }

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

/// Draw synthetic traffic on the physical spans of this exact D0 opening.
/// A missed junction affects only the delivered observation. Supply its
/// canonical graph bytes as the initial observation to the evaluator.
pub struct RoadbedFamily<'a> {
    pub manifest: &'a FamilyManifest,
    pub source: &'a MesoOpening,
    pub pin: Digest,
    pub missed: Option<(LinkId, AnchorId)>,
    /// One synthetic hidden impairment per resource, in infrastructure order.
    pub condition_ppm: &'a [crate::generated::Row<u32>],
    /// The card supplies orders. Demand words belong to the evaluator.
    pub rows: crate::movement::inference::MovementInputs<'a>,
}

impl TruthFamily for RoadbedFamily<'_> {
    fn manifest(&self) -> &FamilyManifest {
        self.manifest
    }

    fn draw(
        &self,
        spec: &WorldSpec,
        _: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError> {
        use crate::movement::inference::{MovementInputs, draw_demand};
        if spec.use_case != WorldUse::InferenceKnownAnswers || !self.rows.demand.is_empty() {
            return Err(invalid("expected an undrawn inference scenario"));
        }
        let (recipe, _, physical) = TopologySpec::measured(self.source, self.pin)
            .map_err(|_| invalid("unverified Roadbed opening"))?;
        if recipe != spec.topology || physical.graph() != self.rows.graph {
            return Err(invalid("Roadbed recipe or physical graph mismatch"));
        }
        let TopologySpec::NarnInference { projection, .. } = recipe else {
            return Err(invalid("expected an inherited graph"));
        };
        let report = physical
            .report(self.missed)
            .map_err(|_| invalid("Roadbed junction"))?;
        let rows = MovementInputs {
            demand: &draw_demand(streams, self.rows.orders)?,
            ..self.rows
        };
        let mut data = rows.realization(spec.epoch)?;
        let conditions = self.condition_ppm;
        let resources = &rows.infra.rows;
        if conditions.len() != resources.len() {
            return Err(invalid("Roadbed resource condition"));
        }
        for (c, r) in conditions.iter().zip(resources) {
            if c.key != r.key || c.value > 1_000_000 {
                return Err(invalid("Roadbed resource identity or impairment"));
            }
        }
        data.assets.hidden_condition = crate::generated::table("frr.gen.condition/v1", conditions)?;
        data.topology.inherited = Some(projection);
        let mut truth = TruthWorld::from_draw(streams, data);
        truth.roadbed = Some(Box::new((spec.digest()?, report)));
        truth.with_movements(streams, &rows)
    }
}

impl crate::movement::inference::MovementInputs<'_> {
    /// The minimal inference setup uses only materialized input rows.
    /// Keep the original Yard Check domains for identical draws.
    pub(crate) fn realization(&self, epoch: ScenarioEpoch) -> Result<Realization, WorldError> {
        let r = self.roots(epoch)?;
        let empty = root("frr.tyc5.empty/v1", ())?;
        let roster: Vec<_> = self.schedules.iter().map(|r| r.value.crew).collect();
        let tracks = &self.infra.rows;
        let mapping: Vec<_> = tracks.iter().map(|r| (r.key, r.value.span)).collect();
        let resources = root("frr.tyc5.resources/v1", mapping)?;
        Ok(Realization {
            topology: NetworkRealization {
                graph: r.graph,
                infra: r.infra,
                inherited: None,
            },
            rights: RightsRealization::default(),
            operating: OperatingSetup {
                resources,
                consists_and_schedule: r.consists_and_schedule,
                epoch,
            },
            traffic: TrafficScenario {
                orders: r.orders,
                demand_draw: r.demand_draw,
            },
            shippers: ShipperPopulation {
                sites: r.sites,
                private: empty,
            },
            assets: AssetAndConditionState {
                assets: resources,
                hidden_condition: empty,
            },
            crews: CrewScenario {
                boards: empty,
                employees: root("frr.tyc5.crews/v1", roster)?,
            },
            firms: SealedFirmTypes::from_root(empty),
            initial_cash: InitialCashState {
                opening_cash: Vec::new(),
            },
        })
    }
}

pub struct TruthWorld {
    world: WorldAddress,
    // Only RoadbedFamily can supply this witness. A receipt alone cannot
    // establish the graph, segmentation, support or endpoint alignment.
    roadbed: Option<Box<(Digest, ReportedGraph)>>,
    pub(crate) generated: Option<Box<crate::generated::Written>>,
    movements: Option<Box<crate::movement::inference::MovementTable>>,
    data: Realization,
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
        let roots = inputs.roots(self.data.operating.epoch)?;
        if !self.owns(streams)
            || self.movements.is_some()
            || self.data.topology.graph != roots.graph
            || self.data.topology.infra != roots.infra
            || self.data.operating.consists_and_schedule != roots.consists_and_schedule
            || self.data.shippers.sites != roots.sites
            || self.data.traffic.orders != roots.orders
            || self.data.traffic.demand_draw != roots.demand_draw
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
        Self {
            world: streams.world,
            roadbed: None,
            generated: None,
            movements: None,
            data,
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

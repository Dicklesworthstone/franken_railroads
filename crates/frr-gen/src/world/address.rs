//! Namespaces and entity identity precede the first draw. Neither an arena
//! position nor a draw cursor is an input to a counter.
use super::*;
use frr_core::{
    ids::CardRef,
    key::{EntityKind, EntityKindRegistry},
    rng::{
        ColourTag, DrawKey, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub struct DrawContext {
    /// Names within the context must be unique.
    pub records: Vec<(String, Digest)>,
    /// Each versioned report process gets an independent stream.
    pub reports: Vec<u16>,
}

impl WorldSpec {
    pub fn digest(&self) -> Result<Digest, WorldError> {
        if self.horizon_ms <= 0
            || self.epoch.at(Tick::new(self.horizon_ms)).is_err()
            || self.jurisdictions.is_empty()
            || self.regimes.is_empty()
        {
            return Err(invalid("invalid world horizon or empty territory/regime"));
        }
        let lane = match &self.topology {
            TopologySpec::Generated {
                grammar,
                parameters,
            } => root("gen/v1", (grammar, parameters))?,
            TopologySpec::NarnInference {
                projection,
                segmentation,
                footprint,
            } => {
                if projection.evidence_cut != self.condition_on
                    || !projection.taint.publishable_open()
                    || projection.det != frr_net_schema::Determinism::D0
                    || !matches!(&projection.topology_lineage, frr_net_schema::TopologyLineage::RealAdjacency { snapshots } if !snapshots.is_empty())
                    || matches!(
                        self.use_case,
                        WorldUse::RoundhouseTraining | WorldUse::BlindedPolicyQualification
                    )
                {
                    return Err(WorldError::IneligibleUse(self.use_case));
                }
                root("narn/v1", (projection.digest(), segmentation, footprint))?
            }
        };
        root(
            "frr.spec/v1",
            (
                lane,
                self.use_case,
                &self.truth_family,
                self.scenario_cards,
                self.condition_on,
                canonical_set(&self.jurisdictions)?,
                canonical_set(&self.regimes)?,
                self.epoch,
                self.horizon_ms,
                self.disclosure,
            ),
        )
    }
}

impl ScenarioSpec {
    pub fn digest(&self) -> Result<Digest, WorldError> {
        let axes = self
            .axes
            .iter()
            .map(|a| root("axis/v1", a))
            .collect::<Result<Vec<_>, _>>()?;
        root(
            "frr.scenario/v1",
            (self.world.digest()?, canonical_set(&axes)?),
        )
    }
}

impl ScenarioObject {
    pub fn digest(&self) -> Result<Digest, WorldError> {
        root(
            "frr.scenario.object/v1",
            (self.world, self.kind as u8, self.key.raw()),
        )
    }
}

impl FamilyManifest {
    // Keep the random namespace independent of the latent hazard outcomes:
    // variants of a realized card must not perturb baseline demand draws.
    pub(super) fn recipe(&self) -> Result<Digest, WorldError> {
        root(
            "frr.family.recipe/v1",
            (
                &self.id,
                self.implementation,
                self.equations,
                self.fitted_parameters,
                self.parameter_evidence,
                canonical_set(&self.eligible_uses)?,
                self.independence_review,
                self.determinism,
            ),
        )
    }
}

impl WorldAddress {
    pub(super) fn derive(
        spec: &WorldSpec,
        family: &FamilyManifest,
        context: &DrawContext,
        namespace: Digest,
    ) -> Result<Self, WorldError> {
        let mut records = BTreeMap::new();
        for (name, value) in &context.records {
            if name.trim().is_empty()
                || name.trim() != name
                || records.insert(name, value).is_some()
            {
                return Err(invalid("empty or duplicate draw context key"));
            }
        }
        Ok(Self(root(
            "frr.world.address/v1",
            (
                family.recipe()?,
                spec.digest()?,
                namespace,
                records,
                canonical_set(&context.reports)?,
            ),
        )?))
    }

    pub(super) fn philox_world(self) -> u64 {
        let mut word = [0; 8];
        word.copy_from_slice(&self.0.as_bytes()[..8]);
        u64::from_be_bytes(word)
    }
}

/// No implicit "next" operation. Each occurrence has an ordinal local to
/// its stream and entity. Report indices are stable process IDs, not offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process {
    Placement,
    Demand,
    TrainPlans,
    CrewAvailability,
    Degradation,
    Disruptions,
    Report(u16),
    Holdout,
}
impl Process {
    // Stream, registry kind, unit, meaning. 0x46525201 belongs to the
    // existing Shortline placement process, including its Scenario key.
    fn row(self) -> (u32, u8, UsageUnit, &'static str) {
        use UsageUnit::{ConditionDamage, OperatingSetup, TopologyPlacement};
        match self {
            Self::Placement => (
                0x4652_5201,
                1,
                TopologyPlacement,
                "physical topology placement",
            ),
            Self::Demand => (0x4652_5202, 3, OperatingSetup, "car demand"),
            Self::TrainPlans => (0x4652_5203, 2, OperatingSetup, "train plan"),
            Self::CrewAvailability => (0x4652_5204, 8, OperatingSetup, "employee availability"),
            Self::Degradation => (0x4652_5205, 10, ConditionDamage, "installation damage"),
            Self::Disruptions => (0x4652_5206, 1, OperatingSetup, "scenario disruption"),
            Self::Holdout => (0x4652_5207, 1, OperatingSetup, "holdout selection"),
            Self::Report(id) => (
                0x4653_0000 | u32::from(id),
                1,
                OperatingSetup,
                "report process",
            ),
        }
    }
}

impl WorldStreams {
    pub(super) fn enroll(
        world: WorldAddress,
        cards: ScenarioCardSetId,
        reports: &[u16],
    ) -> Result<Self, WorldError> {
        use Process::*;
        let mut streams = Vec::new();
        for process in [
            Placement,
            Demand,
            TrainPlans,
            CrewAvailability,
            Degradation,
            Disruptions,
            Holdout,
        ]
        .into_iter()
        .chain(canonical_set(reports)?.into_iter().map(Report))
        {
            let row = process.row();
            streams.push((row.0, root("frr.stream/v1", (cards, row))?));
        }
        Ok(Self { world, streams })
    }

    /// An operator gets only its registered report process. In particular it
    /// cannot draw the other arm's observations or inspect the holdout card.
    pub(crate) fn report_stream(&self, report: u16) -> Option<Self> {
        let stream = Process::Report(report).row().0;
        let entry = self.streams.iter().find(|(id, _)| *id == stream)?;
        Some(Self {
            world: self.world,
            streams: vec![*entry],
        })
    }

    pub fn draws(&self, process: Process) -> Result<ProcessDraws, WorldError> {
        let (raw, code, unit, meaning) = process.row();
        let card = self
            .streams
            .iter()
            .find(|(id, _)| *id == raw)
            .ok_or_else(|| invalid("unregistered report process"))?
            .1;
        let kinds = EntityKindRegistry::built_in().map_err(|_| invalid("entity kind registry"))?;
        let stream = StreamId::new(raw);
        let law = OrdinalLawId::new(1);
        let spec = StreamSpec {
            id: stream,
            meaning,
            keyed_by: kinds
                .kind(code)
                .map_err(|_| invalid("stream entity kind"))?,
            exogenous: true,
            unit,
            card: CardRef::from_digest(card),
            colour: ColourTag::Unrated,
            beyond_card: false,
        };
        let resolved = ResolvedStream::from_spec(
            spec,
            StreamMeaning {
                draws: format!("{meaning}/{raw}"),
                consumer: "frr-gen::world".into(),
            },
            law,
            None,
        )
        .map_err(|_| invalid("stream meaning"))?;
        let registry = StreamRegistry::new(
            kinds,
            [(law, "entity-local occurrence index/v1".into())],
            [resolved],
        )
        .map_err(|_| invalid("stream registry"))?;
        Ok(ProcessDraws {
            world: self.world,
            stream,
            registry,
        })
    }

    /// Generate the real physical input for a family. A different grammar
    /// or parameter card cannot be substituted after enrollment.
    pub fn shortline(
        &self,
        spec: &WorldSpec,
        card: &str,
    ) -> Result<crate::GeneratedTopology, WorldError> {
        if spec.topology != TopologySpec::shortline(card)? {
            return Err(invalid("Shortline topology differs from recipe"));
        }
        crate::generate_topology(card, self.world.philox_world())
            .map_err(|_| invalid("Shortline generation"))
    }
}

pub struct ProcessDraws {
    world: WorldAddress,
    stream: StreamId,
    registry: StreamRegistry,
}

impl ProcessDraws {
    pub fn key(&self, entity: EntityKey, ordinal: u64) -> Result<DrawKey, WorldError> {
        let key = DrawKey {
            world: self.world.philox_world(),
            stream: self.stream,
            entity,
            ordinal,
        };
        self.registry
            .pack(&key)
            .map_err(|_| invalid("draw kind or ordinal"))?;
        Ok(key)
    }

    pub fn word(&self, entity: EntityKey, ordinal: u64) -> Result<u32, WorldError> {
        self.registry
            .draw_u32(&self.key(entity, ordinal)?)
            .map_err(|_| invalid("world draw"))
    }
}

/// Retired serials stay reserved. A collision refuses the mint instead of
/// resolving it by arrival order, which could break a paired comparison.
pub struct Entities {
    scenario: Digest,
    issued: BTreeSet<EntityKey>,
    active: BTreeMap<u32, EntityKey>,
}

impl Entities {
    pub fn new(scenario: Digest) -> Self {
        Self {
            scenario,
            issued: BTreeSet::new(),
            active: BTreeMap::new(),
        }
    }

    pub fn mint(
        &mut self,
        slot: u32,
        kind: EntityKind,
        lifecycle: Digest,
    ) -> Result<EntityKey, WorldError> {
        if self.active.contains_key(&slot) {
            return Err(invalid("occupied arena slot"));
        }
        let digest = root("frr.lifecycle/v1", (self.scenario, kind.code(), lifecycle))?;
        let mut bytes = [0; 8];
        bytes[2..].copy_from_slice(&digest.as_bytes()[..6]);
        let key = EntityKey::new_checked(kind, u64::from_be_bytes(bytes))
            .map_err(|_| invalid("entity key"))?;
        if !self.issued.insert(key) {
            return Err(invalid("duplicate lifecycle or entity key collision"));
        }
        self.active.insert(slot, key);
        Ok(key)
    }

    pub fn retire(&mut self, slot: u32, expected: EntityKey) -> Result<(), WorldError> {
        if self.active.get(&slot) != Some(&expected) {
            return Err(invalid("stale entity retirement"));
        }
        self.active.remove(&slot);
        Ok(())
    }
}

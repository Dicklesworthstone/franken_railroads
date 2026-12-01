use crate::GenerationError;
use frr_core::{
    ContentHash,
    ids::CardRef,
    key::{EntityKey, EntityKind, EntityKindRegistry},
    rng::{
        ColourTag, DrawKey, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};

const PLACEMENT: StreamId = StreamId::new(0x4652_5201);

pub(crate) struct Placement {
    seed: u64,
    kind: EntityKind,
    registry: StreamRegistry,
}

impl Placement {
    pub fn new(seed: u64, card: ContentHash) -> Result<Self, GenerationError> {
        let kinds = EntityKindRegistry::built_in().map_err(GenerationError::Key)?;
        let kind = kinds.kind(1).map_err(GenerationError::Key)?;
        let law = OrdinalLawId::new(1);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id: PLACEMENT,
                meaning: "Shortline physical topology placement",
                keyed_by: kind,
                exogenous: true,
                unit: UsageUnit::TopologyPlacement,
                card: CardRef::from_digest(card),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "chainage, facility ordering, spur length, turnout orientation and siding length".into(),
                consumer: "frr-gen::generate_topology".into(),
            },
            law,
            None,
        ).map_err(GenerationError::Registry)?;
        let registry = StreamRegistry::new(
            kinds,
            [(law, "Shortline grammar v1 placement ordinal".into())],
            [stream],
        )
        .map_err(GenerationError::Registry)?;
        Ok(Self {
            seed,
            kind,
            registry,
        })
    }

    pub fn word(&self, slot: u32, ordinal: u64) -> Result<u32, GenerationError> {
        let entity =
            EntityKey::new_checked(self.kind, u64::from(slot)).map_err(GenerationError::Key)?;
        self.registry
            .draw_u32(&DrawKey {
                world: self.seed,
                stream: PLACEMENT,
                entity,
                ordinal,
            })
            .map_err(GenerationError::Draw)
    }

    pub fn offset(&self, slot: u32, ordinal: u64, max: u64) -> Result<u64, GenerationError> {
        let word = u64::from(self.word(slot, ordinal)?);
        Ok((word * (max + 1)) >> 32)
    }
}

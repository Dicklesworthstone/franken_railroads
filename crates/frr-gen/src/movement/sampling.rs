//! Addressed exogenous operating-setup draws for a pair of opposing trains.
//! Each draw selects a whole dated row, preserving correlations among consist
//! length, mass, readiness and speed.
use super::corridor::{Corridor, MEET_RULE, MeetAttempts, Train};
use frr_core::{
    ContentHash,
    ids::CardRef,
    key::{EntityKey, EntityKindRegistry, KeyError},
    quantity::Kg,
    rng::{
        ColourTag, DrawFault, DrawKey, OrdinalLawId, RegistryFault, ResolvedStream, StreamId,
        StreamMeaning, StreamRegistry, StreamSpec, UsageUnit,
    },
};

const STREAM: StreamId = StreamId::new(0x4652_5202);
const RULE: &[u8] = b"frr.gen.meet-draw.v1:philox-word0;floor(word*rows/2^32);ordinal=zero-based-attempt;sample-with-replacement";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatingSetup {
    pub train: Train,
    pub gross_mass: Kg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SamplingError {
    DuplicateTrain,
    EmptyRoster,
    TooManyRows,
    InvalidSetup { serial: u64, row: usize },
    Key(KeyError),
    Registry(RegistryFault),
    Draw(DrawFault),
}

impl std::fmt::Display for SamplingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "operating setup sampling: {self:?}")
    }
}
impl std::error::Error for SamplingError {}

pub struct MeetSampler<'a> {
    card: ContentHash,
    registry: StreamRegistry,
    rosters: [(EntityKey, &'a [OperatingSetup]); 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampledMeet {
    pub attempts: MeetAttempts,
    /// East and west row indices for each attempt, including the selected one.
    pub rows: Vec<[u32; 2]>,
}

impl<'a> MeetSampler<'a> {
    /// Train serials are stable registry keys. They do not depend on the
    /// ordering of this pair in a batch of scenarios.
    pub fn new(
        east: (u64, &'a [OperatingSetup]),
        west: (u64, &'a [OperatingSetup]),
    ) -> Result<Self, SamplingError> {
        if east.0 == west.0 {
            return Err(SamplingError::DuplicateTrain);
        }
        let kinds = EntityKindRegistry::built_in().map_err(SamplingError::Key)?;
        let kind = kinds.kind(2).map_err(SamplingError::Key)?;
        let mut bytes = RULE.to_vec();
        bytes.extend_from_slice(ContentHash::hash(MEET_RULE).as_bytes());
        let mut roster = |(serial, rows): (u64, &'a [OperatingSetup])| {
            let key = EntityKey::new_checked(kind, serial).map_err(SamplingError::Key)?;
            let count = u32::try_from(rows.len()).map_err(|_| SamplingError::TooManyRows)?;
            if count == 0 {
                return Err(SamplingError::EmptyRoster);
            }
            bytes.extend_from_slice(&key.to_bytes());
            bytes.extend_from_slice(&count.to_be_bytes());
            for (row, setup) in rows.iter().enumerate() {
                if setup.train.length.get() == 0
                    || setup.train.speed_mm_per_s == 0
                    || setup.gross_mass == Kg::ZERO
                {
                    return Err(SamplingError::InvalidSetup { serial, row });
                }
                bytes.extend_from_slice(&setup.train.length.get().to_be_bytes());
                bytes.extend_from_slice(&setup.train.ready.to_bytes());
                bytes.extend_from_slice(&setup.train.speed_mm_per_s.to_be_bytes());
                bytes.extend_from_slice(&setup.gross_mass.get().to_be_bytes());
            }
            Ok((key, rows))
        };
        let rosters = [roster(east)?, roster(west)?];
        let card = ContentHash::hash(&bytes);
        let law = OrdinalLawId::new(2);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id: STREAM,
                meaning: "Exogenous train operating setup",
                keyed_by: kind,
                exogenous: true,
                unit: UsageUnit::OperatingSetup,
                card: CardRef::from_digest(card),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "one joint consist, mass, speed and readiness row".into(),
                consumer: "frr-gen::movement::sampling".into(),
            },
            law,
            None,
        )
        .map_err(SamplingError::Registry)?;
        let registry =
            StreamRegistry::new(kinds, [(law, "zero-based meet attempt".into())], [stream])
                .map_err(SamplingError::Registry)?;
        Ok(Self {
            rosters,
            card,
            registry,
        })
    }

    /// Binds both ordered input rosters and the sampling and meet rules.
    pub fn card(&self) -> ContentHash {
        self.card
    }

    /// Each u32 bucket belongs to exactly one row. The widths of the rows'
    /// buckets differ by at most one.
    pub fn draw(&self, world: u64, attempt: u32) -> Result<[u32; 2], DrawFault> {
        let mut indices = [0; 2];
        for (index, &(entity, rows)) in indices.iter_mut().zip(&self.rosters) {
            let word = self.registry.draw_u32(&DrawKey {
                world,
                stream: STREAM,
                entity,
                ordinal: u64::from(attempt),
            })?;
            *index = ((u64::from(word) * rows.len() as u64) >> 32) as u32;
        }
        Ok(indices)
    }

    /// Only an infeasible meet may trigger a new attempt. Repeated rows are
    /// real failed draws, each retained with its cause.
    pub fn schedule(
        &self,
        world: u64,
        corridor: &Corridor,
        limit: u32,
    ) -> Result<SampledMeet, SamplingError> {
        let mut result = SampledMeet {
            attempts: MeetAttempts {
                rule: self.card,
                failures: Vec::new(),
                selected: None,
            },
            rows: Vec::new(),
        };
        for ordinal in 0..limit {
            let indices = self.draw(world, ordinal).map_err(SamplingError::Draw)?;
            let [east, west] =
                std::array::from_fn(|i| self.rosters[i].1[indices[i] as usize].train);
            result.rows.push(indices);
            if !result.attempts.record(corridor.schedule(east, west)) {
                break;
            }
        }
        Ok(result)
    }
}

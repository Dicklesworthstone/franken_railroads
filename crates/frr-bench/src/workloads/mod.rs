//! BD-0057. T-KERN-1 is a synthetic queue experiment, not the integrated
//! production workload. A card describes one whole day of independent trains.
//! Generate it before timing so every variant processes identical inputs.
mod measure;
mod variants;

pub use measure::{admitted, calibrate, command};
pub use variants::{Agenda, Variant, execute};

use frr_core::{
    Digest,
    ids::CardRef,
    key::EntityKindRegistry,
    rng::{
        ColourTag, DrawKey, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};
use frr_kernel::{EntityKey, Phase};
use serde::Serialize;

const STREAM: StreamId = StreamId::new(57);
pub const SEED: u64 = 0x0057_0001;
const SECONDS: u32 = 86400;
const ACTIVE: u32 = 21600;
const MIX: [u8; 9] = [1, 1, 2, 5, 2, 2, 1, 1, 1];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Card {
    pub name: &'static str,
    trains: u32,
    events: u32,
    seed: u64,
    version: &'static str,
    stream: u32,
    seconds: u32,
    active_seconds: u32,
    phase_weights: [u8; 9],
    same_tick_every: u32,
}

impl Card {
    pub fn new(name: &str, seed: u64) -> Result<Self, String> {
        let (name, trains, events) = match name {
            "subdivision" => ("subdivision", 40, 3800),
            "region" => ("region", 10527, 1000000),
            "continental" => ("continental", 62106, 5900000),
            _ => return Err(format!("unknown T-KERN-1 workload {name}")),
        };
        #[cfg(feature = "mut-spike-time-seed")]
        let seed = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-spike-time-seed (ambient time replaces declared seed)"
            );
            seed ^ measure::cpu_ns()
        };
        Ok(Self {
            name,
            trains,
            events,
            seed,
            version: "frr.t-kern-1.spike/1",
            stream: STREAM.get(),
            seconds: SECONDS,
            active_seconds: ACTIVE,
            phase_weights: MIX,
            same_tick_every: 16,
        })
    }

    /// Struct serialization fixes field order. All numeric fields are integers.
    pub fn digest(self) -> Digest {
        Digest::hash(&serde_json::to_vec(&self).expect("fixed-format workload card"))
    }

    pub fn generate(self) -> Result<Day, String> {
        let kinds = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
        let kind = kinds.kind(2).map_err(|e| e.to_string())?;
        let law = OrdinalLawId::new(1);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id: STREAM,
                meaning: "synthetic spike train timetable",
                keyed_by: kind,
                exogenous: true,
                unit: UsageUnit::OperatingSetup,
                card: CardRef::from_digest(self.digest()),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "departure second then phase per event".into(),
                consumer: "T-KERN-1 spike".into(),
            },
            law,
            None,
        )
        .map_err(|e| e.to_string())?;
        let draws = StreamRegistry::new(
            kinds,
            [(law, "0 = departure, 1.. = event number".into())],
            [stream],
        )
        .map_err(|e| e.to_string())?;
        let mut trains = Vec::with_capacity(self.trains as usize);
        let mut mix = [0u32; 9];
        for i in 0..self.trains {
            let entity =
                EntityKey::new_checked(kind, u64::from(i) + 1).map_err(|e| e.to_string())?;
            let draw = |ordinal| {
                draws
                    .draw_u32(&DrawKey {
                        world: self.seed,
                        stream: STREAM,
                        entity,
                        ordinal,
                    })
                    .map_err(|e| e.to_string())
            };
            let start = draw(0)? % (self.seconds - self.active_seconds + 1);
            let count = self.events / self.trains + u32::from(i < self.events % self.trains);
            let mut events = Vec::with_capacity(count as usize);
            for j in 0..count {
                let mut rank = (draw(u64::from(j) + 1)? % 16) as u8;
                let p = self
                    .phase_weights
                    .iter()
                    .position(|&weight| {
                        if rank < weight {
                            true
                        } else {
                            rank -= weight;
                            false
                        }
                    })
                    .ok_or("invalid phase mix")?;
                let phase = Phase::try_from(p as u8).map_err(|e| e.to_string())?;
                mix[p] += 1;
                // Same-tick pairs exercise both phase advance and superdense rounds.
                let slot = if j > 0 && j % self.same_tick_every == 0 {
                    j - 1
                } else {
                    j
                };
                events.push(Event {
                    second: start + slot * self.active_seconds / count,
                    phase,
                });
            }
            trains.push(Train { entity, events });
        }
        Ok(Day {
            card: self,
            trains,
            mix,
        })
    }
}

#[derive(Clone, Copy)]
struct Event {
    second: u32,
    phase: Phase,
}

struct Train {
    entity: EntityKey,
    events: Vec<Event>,
}

pub struct Day {
    card: Card,
    trains: Vec<Train>,
    pub mix: [u32; 9],
}

impl Day {
    pub fn event_count(&self) -> usize {
        self.trains.iter().map(|train| train.events.len()).sum()
    }
}

//! Sealed synthetic Yard Check starts (§14.6, F-ID-2). A located, dated
//! scale reading is independent of the crossing inventory. The paired world
//! exchanges the two loads while keeping the crossing counts, histogram and
//! system and county exposure fixed. Nothing here establishes a real station.
mod rows;
#[cfg(test)]
mod tests;

use super::{Layout, LinkKind};
use crate::{
    movement::inference::{MovementInputs, MovementTable},
    world::*,
};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::TruthFamilyId,
    money::Jurisdiction,
    quantity::Determinism,
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_net_schema::{Graph, Level, SpanRef, TrackSlot};
use serde::{Deserialize, Serialize};

const REGISTRY: &str = include_str!("../../../registries/movement_truth.toml");
const FRESH: &str = include_str!("../../../fixtures/shortline/tyc5/fresh-counts.toml");
const STALE: &str = include_str!("../../../fixtures/shortline/tyc5/stale-batch.toml");
const HOUR: i64 = 3_600_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    FreshCounts,
    StaleBatch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    schema_version: u16,
    skeleton: String,
    span_mm: u64,
    horizon_ms: i64,
    case: [Entry; 2],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    path: String,
    blake3: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub segment: usize,
    pub weighed_ms: i64,
    pub gross_kg: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    id: String,
    load_kg: [u32; 2],
    issued_ms: i64,
    counts_as_of_ms: i64,
    copied_counts: Option<[u64; 2]>,
    anchor: Option<Anchor>,
}

/// The observation bytes committed to the seal, in disclosed segment order.
/// No per-segment mass target appears here except the independent anchor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Observations {
    pub skeleton: Digest,
    pub issued_ms: i64,
    pub counts_as_of_ms: i64,
    pub counts: [u64; 2],
    pub density_histogram_kg: [u64; 2],
    pub county_kg_mm: i128,
    pub system_kg_mm: i128,
    pub anchor: Option<Anchor>,
}

pub struct StartCase {
    pub world: SealedWorld,
    pub spans: [SpanRef; 2],
    pub observations: Observations,
}

struct Family {
    manifest: FamilyManifest,
    graph: Graph,
    spans: [SpanRef; 2],
    card: Card,
}

impl Family {
    fn registered(start: Start) -> Result<(Self, WorldSpec), WorldError> {
        Self::from_registry(start, REGISTRY, [FRESH, STALE])
    }

    fn from_registry(
        start: Start,
        text: &str,
        sources: [&str; 2],
    ) -> Result<(Self, WorldSpec), WorldError> {
        let registry: Registry = toml::from_str(text).map_err(|_| invalid("T-YC-5 registry"))?;
        if registry.schema_version != 1
            || registry.skeleton != "tyc5/two-links/v1"
            || registry.span_mm != 1_000_000
            || registry.horizon_ms != HOUR
        {
            return Err(invalid("T-YC-5 skeleton"));
        }
        let (i, id) = match start {
            Start::FreshCounts => (0, "fresh-counts"),
            Start::StaleBatch => (1, "stale-batch"),
        };
        let source = sources[i];
        let entry = &registry.case[i];
        let card: Card = toml::from_str(source).map_err(|_| invalid("T-YC-5 case"))?;
        let scenario = Digest::hash(source.as_bytes());
        if entry.id != id
            || entry.path != format!("fixtures/shortline/tyc5/{id}.toml")
            || entry.blake3 != scenario.to_string()
            || card.id != id
            || card.issued_ms != HOUR
            || match start {
                Start::FreshCounts => {
                    card.counts_as_of_ms != HOUR
                        || card.anchor.is_none()
                        || card.copied_counts.is_some()
                }
                Start::StaleBatch => {
                    card.counts_as_of_ms >= HOUR
                        || card.anchor.is_some()
                        || card.copied_counts.is_none()
                }
            }
        {
            return Err(invalid("T-YC-5 case binding"));
        }
        let grammar = Digest::hash(registry.skeleton.as_bytes());
        let parameters = root("frr.tyc5.skeleton/v1", registry.span_mm)?;
        let mut layout = Layout::new(grammar, parameters, 0);
        let anchors = [
            layout.anchor(1, 0),
            layout.anchor(1, 1),
            layout.anchor(1, 2),
        ];
        for (n, sites) in anchors.windows(2).enumerate() {
            layout
                .link(
                    n as u64,
                    (sites[0], sites[1]),
                    registry.span_mm,
                    LinkKind::Main,
                    TrackSlot::Main(1),
                    None,
                )
                .map_err(|_| invalid("T-YC-5 link"))?;
        }
        let spans = [layout.spans[0], layout.spans[1]];
        let edges = layout.links.iter().map(|l| (l.id, l.from, l.to)).collect();
        let graph = Graph::new(Level::Meso, layout.anchors, edges, layout.spans)
            .map_err(|_| invalid("T-YC-5 graph"))?;
        let truth_family =
            TruthFamilyId::new_checked("gen:tyc5/v1").map_err(|_| invalid("T-YC-5 family"))?;
        let cut = EvidenceCutId::from_digest(Digest::hash(text.as_bytes()));
        let use_case = WorldUse::InferenceKnownAnswers;
        let manifest = FamilyManifest {
            id: truth_family.clone(),
            implementation: grammar,
            equations: scenario,
            fitted_parameters: None,
            parameter_evidence: cut,
            eligible_uses: vec![use_case],
            independence_review: None,
            determinism: Determinism::D0,
            hazard_card: None,
        };
        let spec = WorldSpec {
            topology: TopologySpec::Generated {
                grammar: TopologyGrammarId::from_digest(grammar),
                parameters: TopologyParameterCardId::from_digest(parameters),
            },
            truth_family,
            use_case,
            scenario_cards: ScenarioCardSetId::from_digest(scenario),
            condition_on: cut,
            jurisdictions: vec![Jurisdiction::Us],
            regimes: vec![RegimeVersionId::from_digest(grammar)],
            epoch: ScenarioEpoch::new(UtcMillis::new(86_400_000), grammar),
            horizon_ms: HOUR,
            disclosure: DisclosureMirrorId::from_digest(Digest::hash(b"frr.tyc5.counts/v1")),
        };
        Ok((
            Self {
                manifest,
                graph,
                spans,
                card,
            },
            spec,
        ))
    }

    fn observe(&self, table: &MovementTable, replay: bool) -> Result<Observations, WorldError> {
        let period = [TickInterval {
            start: Tick::ZERO,
            end: Tick::new(HOUR),
        }];
        let mut counts = [0; 2];
        let mut masses = [0; 2];
        for (i, &span) in self.spans.iter().enumerate() {
            let row = table
                .project(span, &period)
                .map_err(|_| invalid("T-YC-5 projection"))?[0];
            counts[i] = row.entries;
            masses[i] = row.gross_mass.get();
        }
        if let Some(anchor) = &self.card.anchor {
            // Treat this fixture reading as an input. Never replace a
            // conflicting measurement with the movement model's prediction.
            if anchor.segment >= 2
                || masses[anchor.segment] != anchor.gross_kg
                || !table.rows().iter().any(|r| {
                    r.passage.span == self.spans[anchor.segment]
                        && r.passage.enter.get() == anchor.weighed_ms
                })
            {
                return Err(invalid("T-YC-5 anchor disagreement"));
            }
        }
        masses.sort_unstable();
        let card = &self.card;
        let county = masses
            .into_iter()
            .map(|kg| i128::from(kg) * i128::from(self.spans[0].length().get()))
            .sum();
        Ok(Observations {
            skeleton: self.graph.digest(),
            issued_ms: card.issued_ms,
            counts_as_of_ms: if replay {
                card.issued_ms
            } else {
                card.counts_as_of_ms
            },
            counts: if replay {
                counts
            } else {
                card.copied_counts.unwrap_or(counts)
            },
            density_histogram_kg: masses,
            county_kg_mm: county,
            system_kg_mm: table.mass_distance().get(),
            anchor: card.anchor.clone(),
        })
    }
}

impl TruthFamily for Family {
    fn manifest(&self) -> &FamilyManifest {
        &self.manifest
    }

    fn draw(
        &self,
        spec: &WorldSpec,
        _: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError> {
        let rows = rows::Inputs::new(self, streams)?;
        let legs = rows.legs();
        let inputs = rows.bind(&self.graph, &legs);
        let data = rows.realization(&inputs, spec)?;
        TruthWorld::from_draw(streams, data).with_movements(streams, &inputs)
    }
}

/// Replay both T-YC-5 starts from the supplied registry and its two local
/// fixtures. A correct file digest alone cannot establish a paired witness.
pub fn validate_registry(text: &str, fresh: &str, stale: &str) -> Result<usize, WorldError> {
    let sources = [fresh, stale];
    let read = |start| Family::from_registry(start, text, sources);
    let a = read(Start::FreshCounts)?;
    let b = read(Start::StaleBatch)?;
    if a.0.card.load_kg == b.0.card.load_kg {
        return Err(invalid("T-YC-5 requires distinct segment loads"));
    }
    let mut store = Evaluator::default();
    let fresh = seal_start(&mut store, a, false)?;
    let stale = seal_start(&mut store, b, false)?;
    let replay = seal_start(&mut store, read(Start::StaleBatch)?, true)?;
    let x = &fresh.observations;
    let y = &stale.observations;
    if fresh.spans != stale.spans
        || x.skeleton != y.skeleton
        || x.density_histogram_kg != y.density_histogram_kg
        || x.county_kg_mm != y.county_kg_mm
        || x.system_kg_mm != y.system_kg_mm
        || x.counts != y.counts
        || y.counts != replay.observations.counts
    {
        return Err(invalid("T-YC-5 starts disagree on common observations"));
    }
    Ok(sources.len())
}

/// Recompute the crossing batch from the selected world's own movements
/// when `refresh` is true. The stale and refreshed runs share exactly one
/// draw namespace. Only the disclosed observation root changes.
pub fn start_case(
    store: &mut Evaluator,
    start: Start,
    refresh: bool,
) -> Result<StartCase, WorldError> {
    seal_start(store, Family::registered(start)?, refresh)
}

fn seal_start(
    store: &mut Evaluator,
    (family, spec): (Family, WorldSpec),
    refresh: bool,
) -> Result<StartCase, WorldError> {
    let inputs = GenerationInputs {
        cut: spec.condition_on,
        cards: spec.scenario_cards,
        fitted: None,
    };
    let request = DrawRequest {
        family: &family,
        spec: &spec,
        inputs: &inputs,
        hazard: None,
        carriers: CarrierRegistry::default(),
        observations: &[],
    };
    let mut observations = None;
    let world = store.generate_start(
        request,
        &DrawContext::default(),
        Digest::hash(b"frr.tyc5.start/v1"),
        Some(&mut |table| {
            let batch = family.observe(table, refresh)?;
            let bytes =
                serde_json::to_vec(&batch).map_err(|_| invalid("T-YC-5 observation bytes"))?;
            observations = Some(batch);
            Ok(bytes)
        }),
    )?;
    Ok(StartCase {
        world,
        spans: family.spans,
        observations: observations.ok_or_else(|| invalid("missing T-YC-5 batch"))?,
    })
}

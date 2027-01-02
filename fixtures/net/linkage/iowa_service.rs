//! BD-0066. Authored two-link Iowa fixture, shared by the evaluator-side
//! gen-world example and the independent movement replay child. None of the
//! speeds, grades, train, crew or freight are observations of this railroad.
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, TruthFamilyId},
    money::Jurisdiction,
    quantity::Determinism,
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_gen::{
    generated::{Infra, InfraTable, InfraTableHeader, Order, Row, Schedule, Site, Vehicle},
    movement::inference::{MovementInputs, MovementLeg},
    world::*,
};
use frr_net_schema::{
    AnchorId, Graph, LinkId,
    opening::{MesoOpening, OpeningFault},
    rights::{DirectedSpan, TravelDirection},
};

pub const CARD: &str = "gen:roadbed-iowa/v1";
pub const OPENING: &[u8] = include_bytes!("roadbed.json");
pub const PIN: &str = "e30531c7c37f9b8f3d496b7b2db8689ad5cc1279f8636ba8aa1b2cf5c8563d0d";

pub fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().expect("built-in scenario kinds");
    EntityKey::new_checked(registry.kind(kind).expect("Iowa entity kind"), serial)
        .expect("Iowa serial")
}

pub struct Trial {
    pub manifest: FamilyManifest,
    pub spec: WorldSpec,
    pub source: MesoOpening,
    pub pin: Digest,
    pub graph: Graph,
    pub condition_ppm: Vec<Row<u32>>,
    pub missed: Option<(LinkId, AnchorId)>,
    pub observations: Vec<u8>,
}

impl Trial {
    pub fn open(bytes: &[u8], split: bool) -> Result<Self, OpeningFault> {
        let source = MesoOpening::from_bytes(bytes)?;
        let pin = PIN.parse().map_err(|_| OpeningFault::Encoding)?;
        let (topology, _, physical) = TopologySpec::measured(&source, pin)?;
        let graph = physical.graph().clone();
        let &(id, at, _) = graph.edges().first().ok_or(OpeningFault::Scope)?;
        let missed = split.then_some((id, at));
        let observations = physical.report(missed)?.graph.canonical_bytes();
        let TopologySpec::NarnInference { ref projection, .. } = topology else {
            return Err(OpeningFault::Scope);
        };
        // Bind the entire authored fixture, including the typed rows below.
        // Report perturbations share the same physical draw and address.
        let card = Digest::hash(include_bytes!("iowa_service.rs"));
        let spec = WorldSpec {
            condition_on: projection.evidence_cut,
            topology,
            use_case: WorldUse::InferenceKnownAnswers,
            truth_family: TruthFamilyId::new_checked(CARD).map_err(|_| OpeningFault::Encoding)?,
            scenario_cards: ScenarioCardSetId::from_digest(card),
            jurisdictions: vec![Jurisdiction::Us],
            regimes: vec![RegimeVersionId::from_digest(Digest::hash(
                b"iowa-two-link/v1",
            ))],
            epoch: ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"iowa-fixture-epoch/v1")),
            horizon_ms: 86_400_000,
            disclosure: DisclosureMirrorId::from_digest(Digest::hash(b"iowa-reported-graph/v1")),
        };
        let manifest = FamilyManifest {
            id: spec.truth_family.clone(),
            implementation: Digest::hash(b"frr.gen.roadbed/v1"),
            equations: card,
            parameter_evidence: spec.condition_on,
            eligible_uses: vec![spec.use_case],
            determinism: Determinism::D0,
            fitted_parameters: None,
            independence_review: None,
            hazard_card: None,
        };
        // Explicit synthetic impairment per installation. Twin tests vary
        // only the first value, never the keys, schedule, or reported spans.
        let condition_ppm = (0..graph.spans().len())
            .map(|i| Row::new(key(1, i as u64 + 100), if i == 0 { 30_000 } else { 0 }))
            .collect();
        Ok(Self {
            manifest,
            condition_ppm,
            spec,
            source,
            pin,
            graph,
            missed,
            observations,
        })
    }

    /// Borrow the typed inputs for just one request. All verification,
    /// sampling, planning, projection and sealing belong to frr-gen.
    pub fn with_request<T>(
        &self,
        run: impl FnOnce(DrawRequest<'_>) -> Result<T, WorldError>,
    ) -> Result<T, WorldError> {
        let spec = &self.spec;
        let graph = &self.graph;
        let card = spec.scenario_cards.digest();
        let tracks = graph
            .spans()
            .iter()
            .enumerate()
            .map(|(i, span)| {
                Row::new(
                    key(1, i as u64 + 100),
                    Infra {
                        span: Digest::hash(&span.canonical_bytes()),
                        kind: "corridor",
                        length_mm: span.length().get(),
                        grade_ppm: 0,
                        speed_mm_per_s: 4_000,
                        class: 1,
                        control: "restricted",
                    },
                )
            })
            .collect();
        let infra =
            InfraTable::for_generated(card, Some(InfraTableHeader::synthetic(card)), card, tracks)?;
        // Arc 360291 runs into 358906 on one link. Arc 359486 continues
        // from the degree-three junction on the next physical link.
        let missing = || WorldError::Unsatisfiable {
            constraint: "Iowa service endpoints".into(),
        };
        let step = |i: usize| -> Result<DirectedSpan, WorldError> {
            let edge = graph.edges().get(i).ok_or_else(missing)?;
            let span = *graph
                .spans()
                .iter()
                .find(|s| s.link().link == edge.0)
                .ok_or_else(missing)?;
            Ok(DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            })
        };
        let route = [step(5)?, step(0)?];
        let start = Digest::hash(&route[0].span.canonical_bytes());
        let initial_resource = infra
            .rows
            .iter()
            .find(|r| r.value.span == start)
            .ok_or_else(missing)?
            .key;
        let (origin, destination) = (key(1, 1), key(1, 2));
        let sites = [
            (origin, "West", graph.edges()[5].1),
            (destination, "East", graph.edges()[0].2),
        ]
        .map(|(id, name, at)| {
            Row::new(
                id,
                Site {
                    name: name.into(),
                    anchor: at.to_bytes(),
                    role: "terminal",
                },
            )
        });
        let (power, car, train, service) = (key(7, 1), key(3, 1), key(2, 1), key(1, 3));
        let vehicles =
            [(power, true, 22_000), (car, false, 18_000)].map(|(id, locomotive, length_mm)| {
                Row::new(
                    id,
                    Vehicle {
                        locomotive,
                        length_mm,
                        initial_resource,
                    },
                )
            });
        let schedules = [Row::new(
            train,
            Schedule {
                symbol: "IA1".into(),
                vehicles: vec![power, car],
                initial_resource,
                crew: key(8, 1),
                ready: Tick::ZERO,
                legs: vec![service],
            },
        )];
        let legs = [MovementLeg {
            key: service,
            train,
            origin,
            destination,
            window: TickInterval {
                start: Tick::ZERO,
                end: Tick::new(8_000_000),
            },
            route: &route,
            sidings: &[],
        }];
        let orders = [Row::new(
            key(1, 4),
            Order {
                origin,
                destination,
                car,
                load_kg: 63_001,
                due: Tick::new(spec.horizon_ms),
                rate_minor: 0,
            },
        )];
        let family = RoadbedFamily {
            manifest: &self.manifest,
            source: &self.source,
            pin: self.pin,
            missed: self.missed,
            condition_ppm: &self.condition_ppm,
            rows: MovementInputs {
                graph,
                infra: &infra,
                vehicles: &vehicles,
                schedules: &schedules,
                legs: &legs,
                sites: &sites,
                orders: &orders,
                demand: &[],
            },
        };
        let inputs = GenerationInputs {
            cut: self.spec.condition_on,
            cards: self.spec.scenario_cards,
            fitted: None,
        };

        run(DrawRequest {
            family: &family,
            spec: &self.spec,
            inputs: &inputs,
            hazard: None,
            carriers: CarrierRegistry::default(),
            observations: &self.observations,
        })
    }
}

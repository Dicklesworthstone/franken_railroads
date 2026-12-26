// Shared Shortline draw for the evaluator, disclosure and Waybill boundary tests.
use frr_core::{
    Digest,
    ids::{DeskId, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef},
    key::{
        BinId, CovariateId, EntityKey, EntityKindRegistry, ExposureKindId, FirmId, PartyId,
        RailroadId, TruthFamilyId, VariantId,
    },
    money::{Currency, Jurisdiction, Money},
    quantity::{Determinism, Mm},
    time::{ScenarioEpoch, Tick, TickInterval, UtcMillis},
};
use frr_gen::{
    movement::{
        corridor::{Corridor, Train},
        verify::verify_timetable,
    },
    world::*,
};
use std::cell::RefCell;

const CARD: &str = "shortline-mini/v1";
fn d(n: u8) -> Digest {
    Digest::from_bytes([n; 32])
}
fn family_id() -> TruthFamilyId {
    TruthFamilyId::new_checked("gen:shortline/v1").unwrap()
}
fn variant(n: u16) -> VariantId {
    VariantId::new_checked(n)
}
fn rate(n: u64) -> FixedPointRate {
    FixedPointRate::new(n, 6)
}

// Perturb exactly one q cell. Lambda, theta, bins and every other input
// remain identical so a missed variant or source is observable.
fn hazard(changed: Option<usize>) -> HazardCard {
    let sources = [
        (
            HazardSourceKind::Derailment,
            ExposureUnit::Distance {
                unit: "train-mile".into(),
            },
        ),
        (
            HazardSourceKind::FatigueError,
            ExposureUnit::Duration {
                unit: "on-duty minute".into(),
            },
        ),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (kind, unit))| {
        let cov = CovariateId::new_checked(3);
        let x = i as u64;
        let q = [5 + x, 10 + 2 * x, 8 + x, 16 + 2 * x]
            .into_iter()
            .enumerate()
            .map(|(j, n)| {
                (
                    BinId::new_checked((j / 2) as u32),
                    variant((j % 2) as u16),
                    rate(n + u64::from(changed == Some(4 * i + j))),
                )
            })
            .collect();
        HazardSourceCard::new(
            kind,
            ExposureKindId::new_checked(10 + i as u16),
            unit,
            rate(5 + x),
            vec![(cov, Coef::new(200))],
            CovariateBinning::new(vec![(cov, vec![500])], 1000).unwrap(),
            q,
        )
        .unwrap()
    })
    .collect();
    HazardCard::new(
        family_id(),
        HazardHyperpriorId::from_digest(d(44)),
        sources,
        vec![(variant(1), "double".into())],
    )
    .unwrap()
}

fn person(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Human,
        registry_head: d(31),
    }
}
const SHORTLINE_DESK: DeskId = DeskId::Treasury;

fn actor() -> Role {
    Role::Actor {
        desk: SHORTLINE_DESK,
        uses: vec![d(33)],
    }
}

struct Mini {
    manifest: FamilyManifest,
    spec: WorldSpec,
    inputs: GenerationInputs,
    hazard: HazardCard,
    private_shippers: Digest,
    substituted_graph: Option<Digest>,
    seen: RefCell<Option<WorldStreams>>,
}

impl Mini {
    fn new(card: HazardCard) -> Self {
        let cut = EvidenceCutId::from_digest(d(1));
        let cards = ScenarioCardSetId::from_digest(d(2));
        Self {
            manifest: FamilyManifest {
                id: family_id(),
                implementation: d(3),
                equations: d(4),
                fitted_parameters: Some(d(5)),
                parameter_evidence: cut,
                eligible_uses: vec![WorldUse::Discovery, WorldUse::BlindedPolicyQualification],
                independence_review: Some(IndependenceReviewId::from_digest(d(6))),
                determinism: Determinism::D0,
                hazard_card: Some(card.commitment().unwrap()),
            },
            spec: WorldSpec {
                topology: TopologySpec::shortline(CARD).unwrap(),
                use_case: WorldUse::Discovery,
                truth_family: family_id(),
                scenario_cards: cards,
                condition_on: cut,
                jurisdictions: vec![Jurisdiction::Us, Jurisdiction::Ca],
                regimes: vec![
                    RegimeVersionId::from_digest(d(7)),
                    RegimeVersionId::from_digest(d(8)),
                ],
                epoch: ScenarioEpoch::new(UtcMillis::new(0), d(9)),
                horizon_ms: 86_400_000,
                disclosure: DisclosureMirrorId::from_digest(d(10)),
            },
            inputs: GenerationInputs {
                cut,
                cards,
                fitted: Some(d(5)),
            },
            hazard: card,
            private_shippers: d(13),
            substituted_graph: None,
            seen: RefCell::new(None),
        }
    }
    fn request(&self) -> DrawRequest<'_> {
        let mut carriers = CarrierRegistry::default();
        carriers
            .insert(binding(0, self.spec.horizon_ms, 1))
            .unwrap();
        DrawRequest {
            family: self,
            spec: &self.spec,
            inputs: &self.inputs,
            hazard: Some(&self.hazard),
            carriers,
            observations: b"delivered train plan",
        }
    }
    fn draw_at(&self, store: &mut Evaluator, context: &DrawContext) -> SealedWorld {
        store.generate(self.request(), context, d(22)).unwrap()
    }
    fn streams(&self) -> WorldStreams {
        self.seen.take().expect("family must have been drawn")
    }
}

fn binding(a: i64, b: i64, firm: u32) -> CarrierBinding {
    CarrierBinding {
        railroad: RailroadId::new_checked(1),
        party: PartyId::new_checked(10),
        firm: FirmId::new_checked(firm),
        valid: TickInterval {
            start: Tick::new(a),
            end: Tick::new(b),
        },
    }
}

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

impl TruthFamily for Mini {
    fn manifest(&self) -> &FamilyManifest {
        &self.manifest
    }
    fn draw(
        &self,
        spec: &WorldSpec,
        _: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError> {
        assert!(spec.jurisdictions.is_sorted() && spec.regimes.is_sorted());
        let network = streams.shortline(spec, CARD)?;
        let east = Train {
            length: Mm::new(250_000),
            ready: Tick::ZERO,
            speed_mm_per_s: 15_000,
        };
        let west = Train {
            length: Mm::new(450_000),
            ready: Tick::ZERO,
            speed_mm_per_s: 12_000,
        };
        let meet = Corridor::from_generated(&network)
            .unwrap()
            .schedule(east, west)
            .unwrap();
        verify_timetable(&network, east, west, &meet).unwrap();
        let mut plan = Vec::new();
        for step in meet.east.iter().chain(&meet.west) {
            plan.extend(step.span.link().link.to_bytes());
            for at in [step.enter, step.exit, step.clear] {
                plan.extend(at.get().to_be_bytes());
            }
        }
        let draw = streams.draws(Process::Demand)?.word(key(3, 7), 0)?;
        let crew = streams
            .draws(Process::CrewAvailability)?
            .word(key(8, 7), 0)?;
        self.seen.replace(Some(WorldStreams {
            world: streams.world,
            streams: streams.streams.clone(),
        }));
        Ok(TruthWorld::from_draw(
            streams,
            Realization {
                topology: NetworkRealization {
                    graph: self
                        .substituted_graph
                        .unwrap_or_else(|| network.graph.digest()),
                    ..NetworkRealization::generated(&network)
                },
                rights: RightsRealization::default(),
                operating: OperatingSetup {
                    resources: network.graph.digest(),
                    consists_and_schedule: Digest::hash(&plan),
                    epoch: spec.epoch,
                },
                traffic: TrafficScenario {
                    orders: d(11),
                    demand_draw: Digest::hash(&draw.to_be_bytes()),
                },
                shippers: ShipperPopulation {
                    sites: d(12),
                    private: self.private_shippers,
                },
                assets: AssetAndConditionState {
                    assets: d(14),
                    hidden_condition: d(15),
                },
                crews: CrewScenario {
                    boards: Digest::hash(&crew.to_be_bytes()),
                    employees: d(17),
                },
                firms: SealedFirmTypes::from_root(d(18)),
                initial_cash: InitialCashState {
                    opening_cash: vec![(FirmId::new_checked(1), Money::new(12_345, Currency::Usd))],
                },
            },
        ))
    }
}

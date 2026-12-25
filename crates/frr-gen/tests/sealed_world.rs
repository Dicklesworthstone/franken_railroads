//! BD-0065.1. Fixed synthetic law and evidence roots. The railroad, passing
//! timetable, Philox draws, scorer grants and commitments run through the
//! shipping implementations. No claim of calibrated hazard rates.
use frr_core::{
    Digest,
    ids::{DeskId, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef},
    key::{
        BinId, CovariateId, EntityKey, EntityKindRegistry, ExposureKindId, FirmId, PartyId,
        RailroadId, TruthFamilyId, VariantId,
    },
    money::{Currency, Jurisdiction, Money},
    quantity::{Determinism, Mm},
    rng::DrawKey,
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
fn actor() -> Role {
    Role::Actor {
        desk: DeskId::Treasury,
        uses: vec![d(33)],
    }
}

struct Mini {
    manifest: FamilyManifest,
    spec: WorldSpec,
    inputs: GenerationInputs,
    hazard: HazardCard,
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
                topology: NetworkRealization::generated(&network),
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
                    private: d(13),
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

#[test]
fn sealed_world_no_accessor() {
    let f = Mini::new(hazard(None));
    let sealed = f.draw_at(&mut Evaluator::default(), &DrawContext::default());
    eprintln!(
        "external caller may use the commitment {:?} and cannot read the private shipper root",
        sealed.commitment()
    );
    #[cfg(feature = "mut-seal-truth-accessor")]
    {
        let mut live = Evaluator::default();
        let leaked = f.draw_at(&mut live, &DrawContext::default());
        assert_eq!(leaked.private_shippers(), Some(d(13)));
    }
    let probe = trybuild::TestCases::new();
    probe.pass("tests/ui/sealed_handle.rs");
    probe.compile_fail("tests/ui/sealed_truth.rs");
}

#[test]
fn scorer_only_open() {
    let f = Mini::new(hazard(None));
    let mut store = Evaluator::default();
    let handle = f.draw_at(&mut store, &DrawContext::default());
    let mut other = Evaluator::default();
    let same = f.draw_at(&mut other, &DrawContext::default());
    assert_eq!(handle.commitment(), same.commitment());
    for role in [
        actor(),
        Role::Kernel,
        Role::PrivilegedOracle,
        Role::PrivilegedFoil,
    ] {
        assert!(matches!(
            store.open(&store.grant(person(1), role), &handle),
            Err(Denied::Access)
        ));
    }
    let scorer = store.grant(person(2), Role::Scorer);
    assert!(matches!(
        store.open(&other.grant(person(2), Role::Scorer), &handle),
        Err(Denied::Access)
    ));
    assert!(matches!(
        store.open(&scorer, &same),
        Err(Denied::WrongWorld)
    ));
    let truth = store.open(&scorer, &handle).unwrap();
    assert_eq!(truth.shippers.private, d(13));
    assert_eq!(truth.initial_cash.opening_cash[0].1.minor(), 12345);
    assert_eq!(
        truth
            .carriers
            .resolve(RailroadId::new_checked(1), Tick::ZERO),
        Some(&binding(0, f.spec.horizon_ms, 1))
    );
    assert_eq!(
        truth.hazard.unwrap().commitment().unwrap(),
        f.manifest.hazard_card.unwrap()
    );
    assert_eq!(
        truth.roots.observations,
        Digest::hash(b"delivered train plan")
    );
    eprintln!("only the issuing scorer opened the generated railroad, even with matching seals");
}

#[test]
fn access_matrix() {
    let store = Evaluator::default();
    let a = person(1);
    let b = person(2);
    let c = person(3);
    let at = Tick::new(12);
    let mut counts = [0; 2];
    let cases = [
        (
            Audience::Public {
                mirror: d(1),
                published: at,
            },
            a,
            Role::Reader,
            b,
            Role::Reader,
        ),
        (
            Audience::Actor {
                principal: a,
                desk: DeskId::Treasury,
            },
            a,
            actor(),
            b,
            actor(),
        ),
        (
            Audience::Bilateral {
                parties: [a, b],
                restriction: d(33),
            },
            b,
            actor(),
            c,
            actor(),
        ),
        (
            Audience::Regulator {
                principal: a,
                filing: d(3),
                capability: d(4),
            },
            a,
            Role::Regulator {
                filings: vec![d(3)],
                capability: d(4),
            },
            a,
            Role::Regulator {
                filings: vec![d(3)],
                capability: d(5),
            },
        ),
        (
            Audience::CriticOnly { summary: d(6) },
            a,
            Role::Critic {
                summaries: vec![d(6)],
            },
            a,
            Role::Critic {
                summaries: vec![d(7)],
            },
        ),
        (
            Audience::TrainerOnly { target: d(8) },
            b,
            Role::Learner {
                targets: vec![d(8)],
            },
            b,
            actor(),
        ),
        (
            Audience::EvaluationOnly,
            c,
            Role::PrivilegedOracle,
            c,
            Role::Learner {
                targets: vec![d(8)],
            },
        ),
    ];
    for (audience, id, role, wrong, role2) in cases {
        let public = matches!(audience, Audience::Public { .. });
        let row = Delivery {
            audience,
            delivered: Tick::new(10),
            body: b"report".to_vec(),
        };
        let grant = store.grant(id, role);
        assert_eq!(store.deliver(&grant, at, &row).unwrap(), b"report");
        // An audience in another evaluator never confers a local grant,
        // even for a public mirror with the same principal number.
        let foreign = Evaluator::default().grant(wrong, role2.clone());
        assert_eq!(store.deliver(&foreign, at, &row), Err(Denied::Access));
        counts[0] += 1;
        assert_eq!(
            store.deliver(&grant, Tick::new(9), &row),
            Err(Denied::Access)
        );
        // The public audience has no identity exclusion. Its negative is a
        // different reader after delivery but before publication.
        let before = if public { Tick::new(11) } else { at };
        assert_eq!(
            store.deliver(&store.grant(wrong, role2), before, &row),
            Err(Denied::Access)
        );
        counts[1] += 1;
        eprintln!(
            "{:?}: delivered at tick 12, refused wrong scope or clock",
            row.audience
        );
    }
    assert_eq!(counts, [7, 7]);
    for audience in [
        Audience::Actor {
            principal: a,
            desk: DeskId::Capital,
        },
        Audience::Actor {
            principal: PrincipalRef {
                registry_head: d(17),
                ..a
            },
            desk: DeskId::Treasury,
        },
        Audience::Bilateral {
            parties: [a, b],
            restriction: d(88),
        },
    ] {
        let row = Delivery {
            audience,
            body: vec![1],
            delivered: at,
        };
        assert_eq!(
            store.deliver(&store.grant(a, actor()), at, &row),
            Err(Denied::Access)
        );
    }
}

#[test]
fn trainer_only_absent_in_actor_replay() {
    let store = Evaluator::default();
    let actor = store.grant(person(1), actor());
    let learner = store.grant(
        person(2),
        Role::Learner {
            targets: vec![d(7)],
        },
    );
    let mut rows = vec![
        Delivery {
            audience: Audience::Public {
                mirror: d(5),
                published: Tick::ZERO,
            },
            delivered: Tick::new(3),
            body: b"plan".to_vec(),
        },
        Delivery {
            audience: Audience::Actor {
                principal: person(1),
                desk: DeskId::Treasury,
            },
            delivered: Tick::new(4),
            body: b"invoice".to_vec(),
        },
    ];
    let replay = |rows: &[Delivery]| {
        store
            .actor_replay(&actor, Tick::new(4), rows)
            .unwrap()
            .canonical_bytes()
            .unwrap()
    };
    let visible = replay(&rows);
    rows.insert(
        1,
        Delivery {
            audience: Audience::TrainerOnly { target: d(7) },
            delivered: Tick::new(3),
            body: b"reward".to_vec(),
        },
    );
    assert_eq!(
        store.deliver(&learner, Tick::new(3), &rows[1]).unwrap(),
        b"reward"
    );
    assert!(store.actor_replay(&learner, Tick::new(4), &rows).is_err());
    assert_eq!(replay(&rows), visible);
    assert_eq!(
        store
            .actor_replay(&actor, Tick::new(4), &rows)
            .unwrap()
            .sample(|r| r.len()),
        2
    );
    eprintln!(
        "two visible reports retained byte-equal replay with and without the learning target"
    );
}

fn streams() -> WorldStreams {
    let f = Mini::new(hazard(None));
    f.draw_at(
        &mut Evaluator::default(),
        &DrawContext {
            reports: vec![1, 2],
            ..Default::default()
        },
    );
    f.streams()
}

#[test]
fn drawkey_shared_type() {
    let s = streams();
    let car = key(3, 7);
    let demand = s.draws(Process::Demand).unwrap();
    let shared: DrawKey = demand.key(car, 42).unwrap();
    assert_eq!((shared.entity, shared.ordinal), (car, 42));
    assert_eq!(shared.stream.get(), s.streams[1].0);
    assert!(demand.key(key(2, 7), 42).is_err());
    assert!(demand.word(car, EntityKey::MAX_SERIAL + 1).is_err());
    assert!(s.draws(Process::Report(3)).is_err());
    eprintln!("core DrawKey validated for car ordinal 42, wrong kind and overflow refused");
}

#[test]
fn entity_key_slot_reuse() {
    let kinds = EntityKindRegistry::built_in().unwrap();
    let car = kinds.kind(3).unwrap();
    let mut entities = Entities::new(d(90));
    let demand = streams().draws(Process::Demand).unwrap();
    let old = entities.mint(77, car, d(91)).unwrap();
    let baseline = demand.word(old, 5).unwrap();
    assert!(entities.mint(77, car, d(92)).is_err());
    entities.retire(77, old).unwrap();
    assert!(entities.mint(77, car, d(91)).is_err());
    let next = entities.mint(77, car, d(92)).unwrap();
    assert_ne!(old, next);
    assert!(entities.retire(77, old).is_err());
    assert_eq!(baseline, demand.word(old, 5).unwrap());
    assert_eq!(old, Entities::new(d(90)).mint(17, car, d(91)).unwrap());
    assert_ne!(old, Entities::new(d(99)).mint(77, car, d(91)).unwrap());

    // Independently scheduled worlds can encounter the same lifecycles
    // in reverse order and allocate different slots. Their draw keys agree.
    let mut paired = Entities::new(d(90));
    assert_eq!(paired.mint(3, car, d(92)).unwrap(), next);
    let same = paired.mint(4, car, d(91)).unwrap();
    assert_eq!(same, old);
    assert_eq!(demand.word(same, 5).unwrap(), baseline);
    assert!(paired.mint(5, car, d(91)).is_err());
    let other_kind = kinds.kind(2).unwrap();
    assert_ne!(paired.mint(5, other_kind, d(91)).unwrap(), old);
    eprintln!("retired {old:?}, slot 77 now {next:?}, old draw {baseline} replayed");
}

#[test]
fn streams_separate() {
    let s = streams();
    let crew = s.draws(Process::CrewAvailability).unwrap();
    let employee = key(8, 7);
    let car = key(3, 7);
    let crew_words = || {
        (0..16)
            .flat_map(|i| crew.word(employee, i).unwrap().to_be_bytes())
            .collect::<Vec<_>>()
    };
    let before = crew_words();
    let other = s.draws(Process::Demand).unwrap().word(car, 99).unwrap();
    assert_eq!(before, crew_words());
    use Process::*;
    let ids = [
        (Placement, 1),
        (Demand, 3),
        (TrainPlans, 2),
        (CrewAvailability, 8),
        (Degradation, 10),
        (Disruptions, 1),
        (Report(1), 1),
        (Report(2), 1),
        (Holdout, 1),
    ]
    .into_iter()
    .map(|(p, k)| s.draws(p).unwrap().key(key(k, 7), 0).unwrap().stream)
    .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 9);
    eprintln!(
        "extra demand draw {other} did not perturb {} crew bytes across 9 stream IDs",
        before.len()
    );
}

#[test]
fn world_inputs_and_carrier_boundaries() {
    let mut registry = CarrierRegistry::default();
    registry.insert(binding(10, 20, 2)).unwrap();
    registry.insert(binding(0, 10, 1)).unwrap();
    assert!(registry.insert(binding(9, 11, 3)).is_err());
    assert!(registry.insert(binding(20, 20, 3)).is_err());
    let company = RailroadId::new_checked(1);
    assert_eq!(
        registry.resolve(company, Tick::new(9)),
        Some(&binding(0, 10, 1))
    );
    assert_eq!(
        registry.resolve(company, Tick::new(10)),
        Some(&binding(10, 20, 2))
    );
    assert_eq!(registry.resolve(company, Tick::new(20)), None);
    let f = Mini::new(hazard(None));
    let mut store = Evaluator::default();
    for input in [
        GenerationInputs {
            cut: EvidenceCutId::from_digest(d(51)),
            ..f.inputs.clone()
        },
        GenerationInputs {
            cards: ScenarioCardSetId::from_digest(d(51)),
            ..f.inputs.clone()
        },
        GenerationInputs {
            fitted: None,
            ..f.inputs.clone()
        },
    ] {
        let mut req = f.request();
        req.inputs = &input;
        assert!(store.generate(req, &DrawContext::default(), d(22)).is_err());
    }
    assert!(f.seen.borrow().is_none());
    eprintln!(
        "one firm at each half-open boundary. All three substituted input identities refused before draw"
    );
}

#[test]
fn world_address_canonical() {
    let mut f = Mini::new(hazard(None));
    let mut store = Evaluator::default();
    let mut ctx = DrawContext {
        records: vec![("region".into(), d(7)), ("cohort".into(), d(8))],
        reports: vec![2, 1],
    };
    let first = f.draw_at(&mut store, &ctx);
    let stream = f.streams();
    ctx.records.reverse();
    ctx.reports.reverse();
    f.spec.jurisdictions.reverse();
    f.spec.regimes.reverse();
    f.manifest.eligible_uses.reverse();
    let second = f.draw_at(&mut store, &ctx);
    let reordered = f.streams();
    assert!(stream.world == reordered.world);
    assert_eq!(stream.streams, reordered.streams);
    assert_eq!(first.commitment(), second.commitment());
    ctx.records[0].1 = d(25);
    let third = f.draw_at(&mut store, &ctx);
    assert!(stream.world != f.streams().world);
    assert_ne!(first.commitment(), third.commitment());
    ctx.records.push(ctx.records[0].clone());
    assert!(store.generate(f.request(), &ctx, d(22)).is_err());
    assert!(stream.shortline(&f.spec, "shortline/v1").is_err());
    eprintln!(
        "reordered records and sets preserve {:?}, altered cohort and conflicting keys detected",
        first.commitment()
    );
}

#[test]
fn seal_commitment_covers_hazard() {
    let f = Mini::new(hazard(None));
    let g = Mini::new(hazard(Some(7)));
    let ctx = DrawContext::default();
    let mut store = Evaluator::default();
    let grant = store.grant(person(4), Role::Scorer);
    let base = f.draw_at(&mut store, &ctx);
    let changed = g.draw_at(&mut store, &ctx);
    let left = store.open(&grant, &base).unwrap().roots;
    let right = store.open(&grant, &changed).unwrap().roots;
    assert_eq!(
        (left.truth, left.observations, left.namespace),
        (right.truth, right.observations, right.namespace)
    );
    eprintln!(
        "one altered intensity, unchanged actual timetable, truth and draw namespace. Seals {:?} and {:?}",
        base.commitment(),
        changed.commitment()
    );
    assert_ne!(
        base.commitment(),
        changed.commitment(),
        "a derived intensity must enter the seal"
    );
    assert_ne!(left.manifest, right.manifest);
    let mut swapped = f.request();
    swapped.hazard = Some(&g.hazard);
    assert!(store.generate(swapped, &ctx, d(22)).is_err());
}

fn campaign(index: u64) -> Campaign {
    Campaign::begin(
        RequestKey {
            campaign: d(1),
            selection_family: d(2),
            index,
        },
        d(3),
        d(4),
        [9; 32],
    )
    .unwrap()
}
fn intake() -> Intake {
    Intake {
        candidate: d(10),
        baseline: d(11),
        task: d(12),
        rule: d(13),
        strata: vec![d(14), d(15)],
        clusters: 2,
        budget: 3,
    }
}

#[test]
fn roster_after_commit() {
    let mut f = Mini::new(hazard(None));
    f.spec.use_case = WorldUse::BlindedPolicyQualification;
    let mut store = Evaluator::default();
    let ctx = DrawContext::default();
    let mut c = campaign(1);
    let derive = |r: &mut Campaign| r.derive_roster(&f.spec, &f.manifest, &ctx);
    assert!(derive(&mut c).is_err());
    assert!(store.generate(f.request(), &ctx, d(22)).is_err());
    assert!(store.confirm(f.request(), &c, 0).is_err());
    assert_eq!(
        c.accept(Intake {
            budget: 1,
            ..intake()
        }),
        Err(WorldError::BudgetExhausted)
    );
    let accepted = c.accept(intake()).unwrap();
    assert!(c.accept(intake()).is_err());
    assert!(store.confirm(f.request(), &c, 0).is_err());
    let sealed = derive(&mut c).unwrap();
    assert!(derive(&mut c).is_err());
    let left = store.confirm(f.request(), &c, 0).unwrap();
    let mut retargeted = f.request();
    retargeted.observations = b"post-intake replacement";
    assert!(store.confirm(retargeted, &c, 0).is_err());
    let mut remapped = f.request();
    remapped
        .carriers
        .insert(binding(f.spec.horizon_ms, f.spec.horizon_ms + 1, 3))
        .unwrap();
    assert!(store.confirm(remapped, &c, 0).is_err());
    let right = store.confirm(f.request(), &c, 1).unwrap();
    assert_ne!(left.commitment(), right.commitment());
    assert_eq!(
        store.confirm(f.request(), &c, 0).unwrap().commitment(),
        left.commitment()
    );
    assert!(matches!(
        store.confirm(f.request(), &c, 2),
        Err(WorldError::BudgetExhausted)
    ));
    let answer = store
        .open(&store.grant(person(1), Role::Scorer), &left)
        .unwrap();
    assert_eq!(answer.roots.roster, Some(sealed));
    let mut duplicate = campaign(1);
    let mut request = intake();
    request.strata.reverse();
    assert_eq!(accepted, duplicate.accept(request).unwrap());
    assert_eq!(derive(&mut duplicate).unwrap(), sealed);
    let mut next = campaign(2);
    assert_ne!(c.precommit(), next.precommit());
    assert_ne!(accepted, next.accept(intake()).unwrap());
    assert_ne!(sealed, derive(&mut next).unwrap());
    for changed in [
        Intake {
            candidate: d(33),
            ..intake()
        },
        Intake {
            baseline: d(33),
            ..intake()
        },
        Intake {
            task: d(33),
            ..intake()
        },
        Intake {
            rule: d(33),
            ..intake()
        },
        Intake {
            strata: vec![d(33)],
            ..intake()
        },
        Intake {
            clusters: 1,
            ..intake()
        },
        Intake {
            budget: 4,
            ..intake()
        },
    ] {
        let mut fresh = campaign(1);
        assert_ne!(fresh.accept(changed).unwrap(), accepted);
        assert_ne!(derive(&mut fresh).unwrap(), sealed);
    }
    eprintln!("no early roster or scoring, all intake fields and request index bound to {sealed}");
}

#[test]
fn belief_fork_cannot_advance_truth() {
    let f = Mini::new(hazard(None));
    let mut store = Evaluator::default();
    let handle = f.draw_at(&mut store, &DrawContext::default());
    let to = store.grant(person(1), actor());
    let rows = [
        Delivery {
            audience: Audience::EvaluationOnly,
            delivered: Tick::ZERO,
            body: vec![99],
        },
        Delivery {
            audience: Audience::Actor {
                principal: person(1),
                desk: DeskId::Treasury,
            },
            delivered: Tick::ZERO,
            body: vec![7],
        },
    ];
    let belief = store.actor_replay(&to, Tick::ZERO, &rows).unwrap();
    let sampled = belief.sample(|visible| visible.iter().map(|r| r.1[0]).collect::<Vec<_>>());
    assert_eq!(sampled, vec![7]);
    assert!(matches!(
        store.authorize_transition(&to, &handle),
        Err(Denied::Access)
    ));
    let grant = store.grant(person(2), Role::Kernel);
    assert_eq!(
        store.authorize_transition(&grant, &handle).unwrap().world(),
        handle.commitment()
    );
    eprintln!(
        "fork observed only {sampled:?}. Only kernel principal got the world transition grant"
    );
}

#[test]
fn hazard_card_shapes() {
    let bytes: Vec<_> = include_str!("fixtures/hazard-v1.hex")
        .split_whitespace()
        .flat_map(|line| {
            (0..line.len())
                .step_by(2)
                .map(move |i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        })
        .collect();
    let card = hazard(None);
    let committed = card.commitment().unwrap();
    assert_eq!(card.canonical_bytes().unwrap(), bytes);
    assert_eq!(
        HazardCard::from_bytes(&bytes)
            .unwrap()
            .canonical_bytes()
            .unwrap(),
        bytes
    );
    assert_eq!(
        committed.digest().to_string(),
        "adc841d054c408f18a7e499056675ac84dee058d2a99a26f84ec9d8f4872c56a"
    );
    assert_eq!(card.sources().len(), 2);
    assert_eq!(card.variants().len(), 1);
    assert_eq!(
        card.sources()[0].q(BinId::new_checked(1), variant(1)),
        Some(rate(16))
    );
    assert_eq!(card.sources()[0].q(BinId::new_checked(2), variant(1)), None);
    let mut incomplete = serde_json::to_value(&card).unwrap();
    incomplete["sources"][0]["q"].as_array_mut().unwrap().pop();
    assert!(
        serde_json::from_value::<HazardCard>(incomplete)
            .unwrap()
            .commitment()
            .is_err()
    );
    let mut invalid_grid = serde_json::to_value(&card).unwrap();
    invalid_grid["sources"][1]["bins"]["scale"] = 0.into();
    assert!(
        serde_json::from_value::<HazardCard>(invalid_grid)
            .unwrap()
            .commitment()
            .is_err()
    );
    let mut alias = bytes.clone();
    alias.push(b' ');
    assert!(HazardCard::from_bytes(&alias).is_err());
    for i in 0..8 {
        assert_ne!(
            hazard(Some(i)).commitment().unwrap(),
            committed,
            "q cell {i}"
        );
    }
    let mut bad = serde_json::to_value(&card).unwrap();
    bad["variants"][0]["base"] = serde_json::json!(hazard(Some(0)).variants()[0].base());
    let altered: HazardCard = serde_json::from_value(bad).unwrap();
    assert!(altered.commitment().is_err());
    assert!(HazardCard::from_bytes(&altered.canonical_bytes().unwrap()).is_err());
    let f = Mini::new(card);
    let mut req = f.request();
    req.hazard = Some(&altered);
    assert!(
        Evaluator::default()
            .generate(req, &DrawContext::default(), d(22))
            .is_err()
    );
    assert!(
        f.seen.borrow().is_none(),
        "failure should precede drawing truth"
    );
    eprintln!(
        "two sources, one derived variant, all 8 q mutations and foreign base detected, {committed:?}"
    );
}

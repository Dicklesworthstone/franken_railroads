//! Movement truth and scorer isolation on the pinned Iowa corridor.
#[path = "../../../../fixtures/net/linkage/iowa_service.rs"]
mod iowa;
use super::pin;
use frr_core::{
    Digest,
    ids::{DeskId, PrincipalId, PrincipalKind, PrincipalRef},
    key::TruthFamilyId,
    quantity::{Kg, KgMm, Mm},
    time::Tick,
};
use frr_gen::{
    generated::{Order, Row, generate_world},
    movement::accounting::SupportInterval,
    world::*,
};
use frr_net_schema::Graph;
use iowa::{Trial, key};

impl Trial {
    fn new(split: bool) -> Self {
        let trial = Self::open(iowa::OPENING, split).unwrap();
        assert_eq!(trial.pin, pin());
        trial
    }

    fn seal(&self, store: &mut Evaluator, seed: u64) -> Result<SealedWorld, WorldError> {
        self.with_request(|request| {
            store.generate(
                request,
                &DrawContext::default(),
                Digest::hash(&seed.to_be_bytes()),
            )
        })
    }
}

fn grant(store: &Evaluator, role: Role) -> Recipient {
    store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"roadbed reader"),
        },
        role,
    )
}

#[test]
fn three_roots_committed() {
    let trial = Trial::new(false);
    let mut store = Evaluator::default();
    let world = trial.seal(&mut store, 42).unwrap();
    let actor = grant(
        &store,
        Role::Actor {
            desk: DeskId::Treasury,
            uses: vec![],
        },
    );
    assert!(matches!(store.open(&actor, &world), Err(Denied::Access)));
    let scorer = grant(&store, Role::Scorer);
    let answer = store.open(&scorer, &world).unwrap();
    let roots = answer.roots.roadbed.unwrap();
    let TopologySpec::NarnInference {
        projection,
        footprint,
        ..
    } = &trial.spec.topology
    else {
        panic!("expected a Roadbed opening")
    };
    assert_eq!(answer.topology.inherited.as_ref(), Some(projection));
    assert_eq!(answer.topology.graph, trial.graph.digest());
    let report = answer.roadbed.unwrap();
    assert_eq!(report.graph, trial.graph);
    assert_eq!(roots.inherited, footprint.digest());
    assert_eq!(roots.delivered, Digest::hash(&trial.observations));
    assert_eq!(roots.delivered, answer.roots.observations);
    assert_eq!(roots.alignment, report.alignment);
    assert_ne!(roots.inherited, roots.delivered);
    assert_ne!(roots.inherited, roots.alignment);
    assert_ne!(roots.delivered, roots.alignment);
    assert_eq!(report.endpoints.len(), 6);
    assert!(report.endpoints.iter().all(|e| e.physical == e.reported));
    eprintln!(
        "Iowa world {} opened only for scorer, roots {roots:?}",
        world.commitment().digest()
    );
}

#[test]
fn missed_junction_changes_delivered_only() {
    let clean = Trial::new(false);
    let split = Trial::new(true);
    let mut store = Evaluator::default();
    let a = clean.seal(&mut store, 42).unwrap();
    let b = split.seal(&mut store, 42).unwrap();
    assert_ne!(a.commitment(), b.commitment());
    assert_eq!(
        b.commitment(),
        split.seal(&mut store, 42).unwrap().commitment()
    );
    let scorer = grant(&store, Role::Scorer);
    let first = store.open(&scorer, &a).unwrap();
    let second = store.open(&scorer, &b).unwrap();
    assert_eq!(first.roots.namespace, second.roots.namespace);
    assert_eq!(first.roots.truth, second.roots.truth);
    assert_eq!(
        first.movements.unwrap().digest(),
        second.movements.unwrap().digest()
    );
    let (x, y) = (first.roots.roadbed.unwrap(), second.roots.roadbed.unwrap());
    assert_eq!(x.inherited, y.inherited);
    assert_ne!(x.delivered, y.delivered);
    assert_ne!(x.alignment, y.alignment);
    let (_, _, physical) = TopologySpec::measured(&split.source, split.pin).unwrap();
    let reported = second.roadbed.unwrap();
    assert_eq!(*reported, physical.report(split.missed).unwrap());
    assert_eq!(reported.graph.canonical_bytes(), split.observations);
    assert_eq!(reported.alignment, y.alignment);
    let changed: Vec<_> = reported
        .endpoints
        .iter()
        .filter(|e| e.physical != e.reported)
        .collect();
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].link, split.missed.unwrap().0.to_bytes());
    assert_eq!(changed[0].physical[0], split.missed.unwrap().1.to_bytes());
    assert_ne!(changed[0].reported[0], changed[0].physical[0]);
    assert_eq!(changed[0].reported[1], changed[0].physical[1]);
    eprintln!("One missed junction preserved physical and movement truth, {x:?} -> {y:?}");
}

#[test]
fn same_generator_both_families() {
    // A disconnected report must not send trains through a different solver.
    let mut store = Evaluator::default();
    let split = Trial::new(true).seal(&mut store, 43).unwrap();
    let local = generate_world(&mut store, "shortline-mini/v1", 42).unwrap();
    let scorer = grant(&store, Role::Scorer);
    let a = store.open(&scorer, &split).unwrap();
    let b = store.open(&scorer, &local.sealed).unwrap();
    assert!(a.topology.inherited.is_some() && b.topology.inherited.is_none());
    assert!(a.generated.is_none() && b.generated.is_some());
    assert!(b.roadbed.is_none() && b.roots.roadbed.is_none());
    assert!(
        serde_json::to_value(b.roots)
            .unwrap()
            .get("roadbed")
            .is_none()
    );
    let a = a.movements.unwrap();
    let b = b.movements.unwrap();
    assert_eq!(a.rows().len(), 2);
    assert!(b.rows().len() > 2);
    assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    assert_eq!(a.algorithm(), b.algorithm());
    eprintln!(
        "Omitted junction and Shortline both use {}, tables {} {}",
        a.algorithm(),
        a.digest().unwrap(),
        b.digest().unwrap()
    );
}

#[test]
fn tables_name_no_runtime_types() {
    // Exact destructuring catches changes to the types consumed across the
    // store boundary. Reopen the resource mapping, roster and order bytes
    // without importing the movement planner or an operating runtime.
    let trial = Trial::new(false);
    let mut store = Evaluator::default();
    let first = trial.seal(&mut store, 42).unwrap();
    let next = trial.seal(&mut store, 43).unwrap();
    let scorer = grant(&store, Role::Scorer);
    let answer = store.open(&scorer, &first).unwrap();
    let other = store.open(&scorer, &next).unwrap();
    let NetworkRealization {
        graph,
        inherited,
        infra,
    } = answer.topology;
    let OperatingSetup {
        epoch,
        resources,
        consists_and_schedule,
    } = answer.operating;
    let TrafficScenario {
        orders,
        demand_draw,
    } = answer.traffic;
    let ShipperPopulation { sites, private } = answer.shippers;
    let AssetAndConditionState {
        assets,
        hidden_condition,
    } = answer.assets;
    let CrewScenario { boards, employees } = answer.crews;
    let tracks: Vec<_> = trial
        .graph
        .spans()
        .iter()
        .enumerate()
        .map(|(i, s)| (key(1, 100 + i as u64), Digest::hash(&s.canonical_bytes())))
        .collect();
    let expected = Digest::hash(&serde_json::to_vec(&("frr.tyc5.resources/v1", tracks)).unwrap());
    assert_eq!(*resources, expected);
    assert_eq!(resources, assets);
    let crew = Digest::hash(&serde_json::to_vec(&("frr.tyc5.crews/v1", [key(8, 1)])).unwrap());
    assert_eq!(*employees, crew);
    let shipment = Row::new(
        key(1, 4),
        Order {
            origin: key(1, 1),
            destination: key(1, 2),
            car: key(3, 1),
            load_kg: 63_001,
            due: Tick::new(trial.spec.horizon_ms),
            rate_minor: 0,
        },
    );
    assert_eq!(
        *orders,
        Digest::hash(&serde_json::to_vec(&("frr.gen.orders/v1", (1, [shipment]))).unwrap())
    );
    assert_eq!(*graph, trial.graph.digest());
    assert_eq!(inherited, &other.topology.inherited);
    assert_eq!(*infra, other.topology.infra);
    assert_eq!(*epoch, trial.spec.epoch);
    assert_eq!(
        *consists_and_schedule,
        other.operating.consists_and_schedule
    );
    assert_eq!(*sites, other.shippers.sites);
    assert_eq!(boards, private);
    let conditions = Digest::hash(
        &serde_json::to_vec(&("frr.gen.condition/v1", (1, &trial.condition_ppm))).unwrap(),
    );
    assert_eq!(*hidden_condition, conditions);
    assert_ne!(hidden_condition, private);
    assert_eq!(*orders, other.traffic.orders);
    assert_ne!(*demand_draw, other.traffic.demand_draw);
    eprintln!(
        "Versioned Iowa input tables reopened, stable train, resource, car and crew keys across seeds"
    );
}

#[test]
fn hidden_conditions_follow_resource_identity() {
    let mut trial = Trial::new(false);
    let mut store = Evaluator::default();
    let first = trial.seal(&mut store, 42).unwrap();
    trial.condition_ppm[0].value = 1_000_000;
    let second = trial.seal(&mut store, 42).unwrap();
    let scorer = grant(&store, Role::Scorer);
    let a = store.open(&scorer, &first).unwrap();
    let b = store.open(&scorer, &second).unwrap();
    assert_ne!(a.assets.hidden_condition, b.assets.hidden_condition);
    assert_eq!(a.assets.assets, b.assets.assets);
    assert_eq!(a.roots.namespace, b.roots.namespace);
    assert_eq!(a.roots.observations, b.roots.observations);
    assert_ne!(a.roots.truth, b.roots.truth);
    assert_ne!(first.commitment(), second.commitment());
    let valid = trial.condition_ppm.clone();
    for change in ["overflow", "key", "missing", "schema"] {
        trial.condition_ppm.clone_from(&valid);
        match change {
            "overflow" => trial.condition_ppm[0].value += 1,
            "key" => trial.condition_ppm.swap(0, 1),
            "missing" => {
                trial.condition_ppm.pop().unwrap();
            }
            "schema" => trial.condition_ppm[0].schema_version += 1,
            _ => unreachable!(),
        }
        assert!(
            matches!(
                trial.seal(&mut store, 42),
                Err(WorldError::Unsatisfiable { .. })
            ),
            "admitted {change}"
        );
    }
    eprintln!(
        "One hidden resource change alters truth only, four malformed condition tables refused"
    );
}

#[test]
fn movement_via_shared_generator() {
    let trial = Trial::new(false);
    let mut store = Evaluator::default();
    let delivered = trial.seal(&mut store, 42).unwrap();
    assert_eq!(
        delivered.commitment(),
        trial.seal(&mut store, 42).unwrap().commitment()
    );
    let another = trial.seal(&mut store, 43).unwrap();
    let local = generate_world(&mut store, "shortline-mini/v1", 42).unwrap();
    let scorer = grant(&store, Role::Scorer);
    let a = store.open(&scorer, &delivered).unwrap();
    let b = store.open(&scorer, &local.sealed).unwrap();
    let a = a.movements.unwrap();
    let b = b.movements.unwrap();
    assert_eq!(a.algorithm(), b.algorithm());
    assert!(a.failures().is_empty());
    let changed = store.open(&scorer, &another).unwrap().movements.unwrap();
    assert_ne!(a.digest().unwrap(), changed.digest().unwrap());
    assert_eq!(a.mass_distance(), changed.mass_distance());
    let [first, last] = a.rows() else {
        panic!("expected two traversals")
    };
    assert_eq!(first.passage.to, last.passage.from);
    assert_eq!(first.passage.exit, last.passage.enter);
    assert!(last.passage.clear <= Tick::new(8_000_000));
    assert_eq!(first.passage.span.length(), Mm::new(17_482_700));
    assert_eq!(last.passage.span.length(), Mm::new(2_451_073));
    for m in a.rows() {
        assert_eq!(m.train, key(2, 1));
        assert_eq!(m.service, key(1, 3));
        assert_eq!(m.length, Mm::new(40_000));
        assert_eq!(m.gross_mass, Kg::new(273_001));
    }
    let (_, _, measured) = TopologySpec::measured(&trial.source, trial.pin).unwrap();
    let totals = a
        .totals_by_coverage(measured.intervals().iter().map(|part| {
            let route = matches!(part.native.arc, 359486 | 534084 | 360314 | 360291 | 358906);
            SupportInterval::roadbed(part.native.county_key(), part, route)
        }))
        .unwrap();
    let county = |code: &str| {
        *totals
            .iter()
            .find(|(k, _)| k.county_fips == Some(code))
            .unwrap()
            .1
    };
    let exposure = |mm: i128| KgMm::new(273_001 * mm);
    assert_eq!(totals.len(), 4);
    assert_eq!(county("19127").mass_distance, exposure(738_604));
    assert_eq!(
        county("19171").mass_distance,
        exposure(16_744_096 + 2_451_073)
    );
    assert_eq!(county("19103").mass_distance, KgMm::ZERO);
    assert_eq!(county("19149").mass_distance, KgMm::ZERO);
    assert_eq!(
        county("19127").complete_track_length(),
        Some(Mm::new(1_477_208))
    );
    assert_eq!(county("19171").route_length, Mm::new(19_195_169));
    assert_eq!(county("19171").uncounted_length, Mm::new(1_583_109));
    assert_eq!(county("19171").complete_track_length(), None);
    assert_eq!(a.mass_distance(), exposure(19_933_773));
    assert_eq!(
        totals.values().map(|v| v.mass_distance.get()).sum::<i128>(),
        a.mass_distance().get()
    );
    eprintln!(
        "Roadbed and Shortline use {}. Tables {} and {}. County totals {totals:?}",
        a.algorithm(),
        a.digest().unwrap(),
        b.digest().unwrap()
    );
}

#[test]
fn cannot_swap_the_graph_recipe_or_observations() {
    let mut store = Evaluator::default();
    let mut trial = Trial::new(false);
    let split = Trial::new(true);
    let refused = |t: &Trial, store: &mut Evaluator, reason: &str| {
        assert_eq!(
            t.seal(store, 42).err(),
            Some(WorldError::Unsatisfiable {
                constraint: reason.into()
            })
        );
    };
    let good = trial.seal(&mut store, 42).unwrap().commitment();
    trial.pin = Digest::hash(b"a different opening");
    refused(&trial, &mut store, "unverified Roadbed opening");
    trial.pin = pin();
    let original = trial.spec.topology.clone();
    if let TopologySpec::NarnInference { segmentation, .. } = &mut trial.spec.topology {
        *segmentation = SegmentationId::from_digest(Digest::hash(b"different geometry"));
    }
    refused(
        &trial,
        &mut store,
        "Roadbed recipe or physical graph mismatch",
    );
    trial.spec.topology = original;
    let clean = trial.graph.clone();
    trial.graph = Graph::from_bytes(&split.observations).unwrap();
    assert_eq!(clean.spans(), trial.graph.spans());
    assert_ne!(clean.edges(), trial.graph.edges());
    refused(
        &trial,
        &mut store,
        "Roadbed recipe or physical graph mismatch",
    );
    trial.graph = clean;
    let original = std::mem::replace(&mut trial.observations, split.observations);
    refused(
        &trial,
        &mut store,
        "inherited topology does not match specification",
    );
    trial.observations = original;
    assert_eq!(trial.seal(&mut store, 42).unwrap().commitment(), good);
    eprintln!("Pin, segmentation, physical incidence and delivered bytes independently checked");
}

#[test]
fn rename_keeps_lineage() {
    let mut trial = Trial::new(false);
    trial.spec.truth_family = TruthFamilyId::new_checked("gen:renamed/v1").unwrap();
    trial.manifest.id = trial.spec.truth_family.clone();
    let mut store = Evaluator::default();
    let world = trial.seal(&mut store, 42).unwrap();
    let scorer = grant(&store, Role::Scorer);
    let answer = store.open(&scorer, &world).unwrap();
    let inherited = answer.topology.inherited.as_ref().unwrap();
    let (_, pin_receipt) = trial.source.resolve_inputs(pin()).unwrap();
    assert_eq!(inherited.topology_lineage, pin_receipt.topology_lineage);
    for use_case in [
        WorldUse::RoundhouseTraining,
        WorldUse::BlindedPolicyQualification,
    ] {
        trial.spec.use_case = use_case;
        trial.manifest.eligible_uses = vec![use_case];
        assert_eq!(
            trial.spec.digest(),
            Err(WorldError::IneligibleUse(use_case))
        );
        assert_eq!(
            trial.seal(&mut store, 42).err(),
            Some(WorldError::IneligibleUse(use_case))
        );
    }
    eprintln!("Renamed Iowa trial retained real adjacency, training and qualification denied");
}

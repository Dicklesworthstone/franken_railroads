use super::*;
use frr_net_schema::AnchorId;

const MINI: &str = "shortline-mini/v1";

fn sample() -> (Evaluator, GeneratedWorld) {
    let mut store = Evaluator::default();
    let generated = generate_world(&mut store, MINI, 42).unwrap();
    (store, generated)
}

fn materialized<'a>(store: &'a Evaluator, world: &GeneratedWorld) -> &'a GeneratedTables {
    &store
        .mirror_scope(&world.sealed)
        .unwrap()
        .0
        .generated
        .as_ref()
        .unwrap()
        .tables
}

#[test]
fn fictitious_no_real_adjacency() {
    let index = registry::lookup(MINI).unwrap().exclusions;
    for id in [MINI, "shortline/v1"] {
        let graph = crate::generate_topology(id, 7).unwrap();
        index.screen(&graph, ["GEN-L1"], &[], &[]).unwrap();
        assert_eq!(graph.graph.edges().len(), graph.links.len());
        eprintln!(
            "{id}: {} real-fragment lookups in archived negative set",
            graph.links.len()
        );
    }
}

#[test]
fn real_fragment_mutant_refused() {
    let index = registry::lookup(MINI).unwrap().exclusions;
    let net = crate::generate_topology(MINI, 7).unwrap();
    // na001-lines-data, FRAARCID 300000, plus its two na002-nodes-layer-data
    // endpoints rounded to 1e-4 degree. Check each channel on its own too.
    let coord = [[-1_007_452, 468_028], [-1_007_428, 468_045]];
    let screen = |n: &crate::GeneratedTopology, p: &[[i32; 2]]| index.screen(n, ["GEN-L1"], p, &[]);
    for point in &coord {
        assert_eq!(
            screen(&net, std::slice::from_ref(point)),
            Err(invalid("real coordinate in generated topology"))
        );
    }
    for (a, b) in [(348741, 348746), (348746, 348741)] {
        let mut altered = net.clone();
        let (from, to) = (AnchorId::new(a), AnchorId::new(b));
        let mut anchors = net.graph.anchors().to_vec();
        anchors.extend([from, to]);
        let mut edges = net.graph.edges().to_vec();
        edges[0] = (net.links[0].id, from, to);
        altered.graph = frr_net_schema::Graph::new(
            net.graph.level(),
            anchors,
            edges,
            net.graph.spans().to_vec(),
        )
        .unwrap();
        // Even a stale set of track details cannot hide the graph fragment.
        assert_eq!(
            screen(&altered, &[]),
            Err(invalid("real adjacency in generated topology"))
        );
        altered.links[0].from = from;
        altered.links[0].to = to;
        for points in [&coord[..], &[]] {
            assert_eq!(
                screen(&altered, points),
                Err(invalid("real adjacency in generated topology"))
            );
        }
        altered.graph = net.graph.clone();
        assert_eq!(
            screen(&altered, &[]),
            Err(invalid("generated graph and track endpoints disagree"))
        );
    }
    assert!(
        index
            .screen(&net, ["GEN-L1"], &[], &["foreign-filing".into()])
            .is_err()
    );
    eprintln!(
        "NARN bigram refused in both directions with or without geometry, each location and foreign filing refused"
    );
}

#[test]
fn infra_provenance_header() {
    for card in [MINI, "shortline/v1"] {
        let mut store = Evaluator::default();
        let world = generate_world(&mut store, card, 42).unwrap();
        let infra = &materialized(&store, &world).infra;
        let digest = Card::resolve(card).unwrap().digest();
        assert_eq!(infra.header, InfraTableHeader::synthetic(digest));
        assert_eq!(infra.digest().unwrap(), world.report.table_digests["infra"]);
        let wrong = Digest::hash(b"other card");
        for h in [
            None,
            Some(InfraTableHeader::synthetic(wrong)),
            Some(InfraTableHeader {
                schema_version: 2,
                ..infra.header
            }),
            Some(InfraTableHeader {
                schema_version: 1,
                provenance: InfraProvenance::FieldbookEnsemble {
                    ensemble: wrong,
                    rules_use: wrong,
                },
            }),
        ] {
            assert!(
                InfraTable::for_generated(digest, h, infra.profile, infra.rows.clone()).is_err()
            );
        }
        let mut changed = infra.clone();
        changed.header = InfraTableHeader::synthetic(wrong);
        assert_ne!(infra.digest().unwrap(), changed.digest().unwrap());
        eprintln!("{card}: synthetic basis {digest}, invalid header controls rejected");
    }
}

#[test]
fn routability_checked() {
    let (store, world) = sample();
    let net = &materialized(&store, &world).network;
    let ids = identities("gen:shortline/v1").unwrap();
    let mut local = permissions::Local {
        net,
        ids: &ids,
        epoch: ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"calendar")),
        valid: TickInterval {
            start: Tick::ZERO,
            end: Tick::new(DAY),
        },
        train_mm: 200_000,
    };
    let leg = local.leg(net.yard, net.interchange, Tick::ZERO).unwrap();
    let clear = leg.spec().window.end;
    local.valid.end = clear;
    assert!(local.leg(net.yard, net.interchange, Tick::ZERO).is_ok());
    local.valid.end = Tick::new(clear.get() - 1);
    assert_eq!(
        local.leg(net.yard, net.interchange, Tick::ZERO),
        Err(invalid(permissions::UNAUTHORIZED))
    );
    assert_eq!(
        local.leg(net.yard, AnchorId::new(0), Tick::ZERO),
        Err(invalid(permissions::UNROUTABLE))
    );
    let mut store = Evaluator::default();
    let error = build(
        &mut store,
        registry::lookup(MINI).unwrap(),
        17,
        Tick::new(1),
    )
    .err()
    .unwrap()
    .to_string();
    assert_eq!(
        error.matches(permissions::UNAUTHORIZED).count(),
        4,
        "{error}"
    );
    // Place a real grant cutoff inside the possible disruption window.
    let mut found = None;
    for seed in 0..32 {
        let mut candidate = Evaluator::default();
        if let Ok(built) = build(
            &mut candidate,
            registry::lookup(MINI).unwrap(),
            seed,
            Tick::new(8 * 3_600_000),
        ) && !built.report.failures.is_empty()
        {
            found = Some((seed, built.report));
            break;
        }
    }
    let (seed, report) = found.expect("no denied-then-routable build across 32 fixed draws");
    assert_eq!(report.failed_generation_count, report.failures.len());
    assert!(
        report
            .failures
            .iter()
            .enumerate()
            .all(|(i, f)| usize::from(f.attempt) == i && f.cause == permissions::UNAUTHORIZED)
    );
    let repeat = build(
        &mut store,
        registry::lookup(MINI).unwrap(),
        seed,
        Tick::new(8 * 3_600_000),
    )
    .unwrap();
    assert_eq!(report, repeat.report);
    eprintln!(
        "rear clears at {clear:?}; one ms short refused. seed {seed}, policy {}, retries {:?}",
        report.resampling_rule, report.failures
    );
}

#[test]
fn no_projection_receipt_in_lineage() {
    let (store, world) = sample();
    let recipe = TopologySpec::shortline(MINI).unwrap();
    let TopologySpec::Generated {
        grammar,
        parameters,
    } = recipe
    else {
        panic!("wrong topology family")
    };
    let (truth, _) = store.mirror_scope(&world.sealed).unwrap();
    assert_eq!(world.report.lineage.grammar, grammar.digest());
    assert_eq!(world.report.lineage.parameters, parameters.digest());
    assert_eq!(
        materialized(&store, &world).network.lineage,
        TopologyLineage::Generated {
            grammar: grammar.digest(),
            parameters: parameters.digest()
        }
    );
    assert!(truth.generated.is_some());
    eprintln!(
        "generated grammar {} and card {} match enrolled recipe",
        grammar.digest(),
        parameters.digest()
    );
}

#[test]
fn reused_local_power_must_clear_and_return() {
    use crate::movement::inference::{MovementInputs, MovementLeg};

    let (store, world) = sample();
    let t = materialized(&store, &world);
    let streams = &store.mirror_scope(&world.sealed).unwrap().1.streams;
    let mut legs: Vec<_> = t
        .services
        .iter()
        .zip(&t.legs)
        .map(|(s, leg)| MovementLeg {
            key: s.key,
            train: s.value.train,
            origin: s.value.origin,
            destination: s.value.destination,
            window: s.value.window,
            route: &leg.spec().route,
            sidings: &[],
        })
        .collect();
    let check = |schedules: &[Row<Schedule>], legs: &[MovementLeg<'_>]| {
        MovementInputs {
            graph: &t.network.graph,
            infra: &t.infra,
            vehicles: &t.vehicles,
            schedules,
            legs,
            sites: &t.sites,
            orders: &t.orders,
            demand: &t.demand,
        }
        .generate(streams)
        .map(|_| ())
    };
    let mut schedules = t.schedules.clone();
    let engine = schedules[0].value.vehicles[0];
    assert_eq!(engine, schedules[2].value.vehicles[0]);
    schedules[0].value.vehicles.push(engine);
    assert_eq!(
        check(&schedules, &legs),
        Err(invalid("duplicate, misplaced or empty vehicle"))
    );
    schedules[0].value.vehicles.pop();
    let clear = legs[4].window.end;
    schedules[2].value.ready = Tick::new(clear.get() - 1);
    let bad = || Err(invalid("overlapping or disconnected locomotive turns"));
    assert_eq!(check(&schedules, &legs), bad());
    schedules[2].value.ready = clear;
    assert_eq!(check(&schedules, &legs), Ok(()));
    assert_eq!(schedules[0].value.legs.pop(), Some(legs.remove(4).key));
    assert_eq!(
        check(&schedules, &legs),
        bad(),
        "power stranded at the interchange"
    );
    eprintln!("checked duplicate power, one-tick overlap, exact release and missing return");
}

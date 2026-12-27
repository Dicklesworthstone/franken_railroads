use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    key::EntityKey,
};
use frr_gen::{
    generated::*,
    world::{Denied, Evaluator, Role},
};
use std::collections::BTreeSet;

const CARDS: [&str; 2] = ["shortline-mini/v1", "shortline/v1"];

fn evaluator() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"generated store reader"),
    }
}

fn keys<T>(rows: &[Row<T>]) -> Vec<EntityKey> {
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|row| row.schema_version == 1));
    let result: Vec<_> = rows.iter().map(|row| row.key).collect();
    assert_eq!(
        result.iter().copied().collect::<BTreeSet<_>>().len(),
        rows.len()
    );
    result
}

fn inventory(t: &GeneratedTables) -> Vec<Vec<EntityKey>> {
    vec![
        keys(&t.infra.rows),
        keys(&t.resources),
        keys(&t.vehicles),
        keys(&t.schedules),
        keys(&t.services),
        keys(&t.sites),
        keys(&t.private_reserve_minor),
        keys(&t.assets),
        keys(&t.condition_ppm),
        keys(&t.boards),
        keys(&t.employees),
        keys(&t.orders),
        keys(&t.demand),
        keys(&t.disruptions),
        keys(&t.firms),
    ]
}

#[test]
fn schemas_versioned_keys_stable() {
    for (id, customers) in CARDS.into_iter().zip([3, 12]) {
        let mut a = Evaluator::default();
        let mut b = Evaluator::default();
        let first = generate_world(&mut a, id, 42).unwrap();
        let second = generate_world(&mut b, &format!("gen:{id}"), 42).unwrap();
        let scorer = a.grant(evaluator(), Role::Scorer);
        let other = b.grant(evaluator(), Role::Scorer);
        assert!(matches!(
            a.open(&a.grant(evaluator(), Role::Reader), &first.sealed),
            Err(Denied::Access)
        ));
        assert!(matches!(
            b.open(&other, &first.sealed),
            Err(Denied::WrongWorld)
        ));
        let answer = a.open(&scorer, &first.sealed).unwrap();
        let inputs = answer.generated.unwrap();
        let repeated = b.open(&other, &second.sealed).unwrap().generated.unwrap();
        assert_eq!(inventory(inputs), inventory(repeated));
        assert_eq!(first.report, second.report);
        if id == "shortline/v1" {
            let physical = ShortlineCards::load().unwrap().digests();
            assert_eq!(first.report.physical_cards, Some(physical));
            assert_eq!(inputs.infra.profile, physical.profile.to_content_hash());
            assert_eq!(
                serde_json::from_value::<PhysicalDigests>(serde_json::to_value(physical).unwrap())
                    .unwrap(),
                physical
            );
            assert!(
                inputs
                    .infra
                    .rows
                    .iter()
                    .filter(|row| row.value.kind != "main")
                    .all(|row| row.value.grade_ppm == 0),
                "yard, industry and interchange leads must stay level"
            );
        } else {
            assert!(first.report.physical_cards.is_none());
        }
        assert!(answer.topology.inherited.is_none());
        assert_eq!(answer.topology.infra, inputs.infra.digest().unwrap());
        assert_eq!(answer.topology.graph, inputs.network.graph.digest());
        let mini = id == CARDS[0];
        let (orders, vehicles, jobs, calls) = if mini {
            (6, 32, 7, 5)
        } else {
            (customers, customers + 1, 1, customers + 1)
        };
        assert_eq!(inputs.orders.len(), orders);
        assert_eq!(inputs.demand.len(), orders);
        assert_eq!(inputs.vehicles.len(), vehicles);
        assert_eq!(inputs.schedules.len(), jobs);
        assert_eq!(inputs.services.len(), jobs * calls);
        assert_eq!(inputs.legs.len(), inputs.services.len());
        assert_eq!(answer.rights.interchanges.len(), 1);
        assert_eq!(answer.initial_cash.opening_cash.len(), 2);
        assert_eq!(keys(&inputs.infra.rows), keys(&inputs.resources));
        assert_eq!(keys(&inputs.assets), keys(&inputs.condition_ppm));
        let train = &inputs.schedules[0];
        assert_eq!(
            inputs
                .schedules
                .iter()
                .flat_map(|s| s.value.legs.iter().copied())
                .collect::<Vec<_>>(),
            keys(&inputs.services)
        );
        if mini {
            let spare = inputs.mini_spares(answer.operating).unwrap();
            assert_eq!(spare.value.cars.len(), 24);
            assert_eq!(spare.value.lengths_mm.iter().sum::<u64>(), 432_000);
            assert!(spare.value.clear_mm >= 432_000);
            assert_eq!(inputs.employees.len(), 4);
            for (day, job) in inputs.schedules.iter().enumerate() {
                let chunk = day * calls..(day + 1) * calls;
                let stops = &inputs.services[chunk.clone()];
                assert_eq!(job.value.legs.len(), calls);
                assert_eq!(job.value.ready.get() / 86_400_000, day as i64);
                assert_eq!(stops[0].value.origin, stops[calls - 1].value.destination);
                assert!(stops.iter().all(|s| s.value.train == job.key));
                assert!(inputs.employees.iter().any(|e| e.key==job.value.crew && e.value.available_at<=job.value.ready));
                let loaded = matches!(day, 0 | 3);
                assert_eq!(job.value.vehicles.len(), if loaded { 4 } else { 1 });
                assert!(
                    inputs
                        .vehicles
                        .iter()
                        .any(|v| v.key == job.value.vehicles[0] && v.value.locomotive)
                );
                for (stop, leg) in inputs.legs[chunk].iter().enumerate() {
                    use frr_net_schema::rights::OperatingAction;
                    let action = if !loaded || stop == 4 {
                        OperatingAction::Transit
                    } else if stop == 3 {
                        OperatingAction::Interchange
                    } else {
                        OperatingAction::Setout
                    };
                    assert_eq!(leg.spec().action, action);
                }
            }
            for v in &inputs.vehicles {
                let uses = inputs
                    .schedules
                    .iter()
                    .filter(|s| s.value.vehicles.contains(&v.key))
                    .count();
                if v.value.locomotive {
                    assert!(matches!(uses, 3 | 4));
                } else if v.value.initial_resource == spare.key {
                    assert_eq!(uses, 0);
                    assert!(spare.value.cars.contains(&v.key));
                } else {
                    assert_eq!(uses, 1);
                }
            }
        } else {
            assert_eq!(train.value.vehicles, keys(&inputs.vehicles));
            assert_eq!(train.value.legs, keys(&inputs.services));
        }
        assert_eq!(train.value.crew, inputs.employees[0].key);
        assert!(inputs.employees[0].value.available_at <= train.value.ready);
        let occupying: Vec<_> = inputs
            .resources
            .iter()
            .filter_map(|r| r.value.occupied_by)
            .collect();
        assert_eq!(occupying, [train.key]);
        for (order, draw) in inputs.orders.iter().zip(&inputs.demand) {
            assert_eq!(order.value.car, draw.key);
            assert_eq!(order.value.load_kg, 30_000 + draw.value.word % 50_001);
            assert!(
                inputs
                    .services
                    .iter()
                    .any(|s| s.value.destination == order.value.destination)
            );
        }
        for (service, leg) in inputs.services.iter().zip(&inputs.legs) {
            assert_eq!(leg.digest(), service.value.operating_leg);
            assert_eq!(service.value.window, leg.spec().window);
            assert!(!leg.spec().route.is_empty());
        }
        assert!(
            inputs
                .services
                .windows(2)
                .all(|p| p[0].value.destination == p[1].value.origin
                    && p[0].value.window.end < p[1].value.window.start)
        );
        eprintln!(
            "{id}: two isolated stores, {customers} customers, {orders} orders, {jobs} locals, 15 nonempty keyed tables, scorer custody and service joins"
        );
    }
}

#[test]
fn seed_potency() {
    let mut store = Evaluator::default();
    let a = generate_world(&mut store, CARDS[0], 1).unwrap();
    let b = generate_world(&mut store, CARDS[0], 2).unwrap();
    assert_eq!(a.report.lineage, b.report.lineage);
    assert_ne!(a.sealed.commitment(), b.sealed.commitment());
    for name in [
        "graph",
        "orders",
        "demand_draw",
        "disruptions",
        "infra",
        "hidden_condition",
    ] {
        assert_ne!(
            a.report.table_digests[name], b.report.table_digests[name],
            "{name}"
        );
    }
    let scorer = store.grant(evaluator(), Role::Scorer);
    let x = store.open(&scorer, &a.sealed).unwrap().generated.unwrap();
    let y = store.open(&scorer, &b.sealed).unwrap().generated.unwrap();
    assert_ne!(x.demand[0].value.word, y.demand[0].value.word);
    assert_ne!(x.disruptions[0].value.word, y.disruptions[0].value.word);
    eprintln!(
        "two seeds changed demand and disruption words, graph, orders, infra, condition and commitments"
    );
}

#[test]
fn deterministic_cross_isa() {
    for id in CARDS {
        let make = || generate_world(&mut Evaluator::default(), id, 42).unwrap();
        let first = make().report;
        assert_eq!(first, make().report);
        let expected: BTreeSet<_> = [
            "graph",
            "layout",
            "yard",
            "infra",
            "rights",
            "services",
            "disruptions",
            "initial_cash",
            "resources",
            "consists_and_schedule",
            "orders",
            "demand_draw",
            "sites",
            "private",
            "assets",
            "hidden_condition",
            "boards",
            "employees",
            "firm_types",
        ]
        .into();
        assert_eq!(
            first.table_digests.keys().copied().collect::<BTreeSet<_>>(),
            expected
        );
        // Compare the entire emitted record, including attempts, across hosts.
        println!("GENERATED_D0 {}", serde_json::to_string(&first).unwrap());
    }
}

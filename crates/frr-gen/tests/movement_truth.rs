//! BD-0328.1 over the actual two Shortline cards.
use frr_core::{
    Digest,
    ids::{DeskId, PrincipalId, PrincipalKind, PrincipalRef},
    quantity::{Kg, KgMm},
    time::{Tick, TickInterval},
};
use frr_gen::{
    generated::generate_world,
    world::{Denied, Evaluator, Role},
};

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"movement-reader"),
    }
}

#[test]
fn truth_table_evaluation_only() {
    let mut store = Evaluator::default();
    let first = generate_world(&mut store, "shortline-mini/v1", 42)
        .unwrap()
        .sealed;
    let other = generate_world(&mut store, "shortline-mini/v1", 43)
        .unwrap()
        .sealed;
    let actor = store.grant(
        principal(),
        Role::Actor {
            desk: DeskId::Treasury,
            uses: vec![],
        },
    );
    assert!(matches!(store.open(&actor, &first), Err(Denied::Access)));
    assert_eq!(store.movement_traffic(&actor, &first), Err(Denied::Access));
    let scorer = store.grant(principal(), Role::Scorer);
    let answer = store.open(&scorer, &first).unwrap();
    let m = answer.movements.unwrap().rows()[0];
    let p = m.passage;
    let query = Role::MovementRenderer {
        world: first.commitment(),
        span: p.span,
        windows: vec![
            TickInterval {
                start: p.enter,
                end: p.exit,
            },
            TickInterval {
                start: p.exit,
                end: p.clear,
            },
        ],
    };
    let foreign = Evaluator::default().grant(principal(), query.clone());
    let renderer = store.grant(principal(), query);
    assert!(matches!(store.open(&renderer, &first), Err(Denied::Access)));
    assert_eq!(
        store.movement_traffic(&foreign, &first),
        Err(Denied::Access)
    );
    assert_eq!(
        store.movement_traffic(&renderer, &other),
        Err(Denied::Access)
    );
    let rows = store.movement_traffic(&renderer, &first).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].entries, rows[0].gross_mass), (1, m.gross_mass));
    assert_eq!((rows[1].entries, rows[1].gross_mass), (0, Kg::ZERO));
    assert_eq!(
        rows[1].train_time.get(),
        (p.clear.get() - p.exit.get()) as u64
    );
    let too_late = store.grant(
        principal(),
        Role::MovementRenderer {
            world: first.commitment(),
            span: p.span,
            windows: vec![TickInterval {
                start: Tick::ZERO,
                end: Tick::new(i64::MAX),
            }],
        },
    );
    assert_eq!(
        store.movement_traffic(&too_late, &first),
        Err(Denied::Access)
    );
    eprintln!("actor and wrong issuer/world denied; entries, kg and rear dwell {rows:?}");
}

#[test]
fn authorized_setouts_and_exact_exposure() {
    for card in ["shortline-mini/v1", "shortline/v1"] {
        let mut store = Evaluator::default();
        let world = generate_world(&mut store, card, 42).unwrap();
        let key = store
            .open(&store.grant(principal(), Role::Scorer), &world.sealed)
            .unwrap();
        let t = key.generated.unwrap();
        let table = key.movements.unwrap();
        let mut movements = table.rows().iter();
        let mut jobs: Vec<_> = t.schedules.iter().collect();
        // Movement truth sorts by train identity, then entry time. Neither
        // inactive yard stock nor another day's loads belong in the consist.
        jobs.sort_unstable_by_key(|row| row.key);
        let mut delivered = std::collections::BTreeSet::new();
        let mut kg_mm = 0;
        let mut calls = 0;
        for job in jobs {
            let vehicles = &job.value.vehicles;
            let orders = t
                .orders
                .iter()
                .filter(|o| vehicles.contains(&o.value.car))
                .collect::<Vec<_>>();
            assert_eq!(vehicles.len(), 1 + orders.len());
            let mut expected_mass = 180_000
                + orders
                    .iter()
                    .map(|o| 30_000 + u64::from(o.value.load_kg))
                    .sum::<u64>();
            let mut length: u64 = t
                .vehicles
                .iter()
                .filter(|v| vehicles.contains(&v.key))
                .map(|v| v.value.length_mm)
                .sum();
            for key in &job.value.legs {
                let (svc, leg) = t
                    .services
                    .iter()
                    .zip(&t.legs)
                    .find(|(s, _)| s.key == *key)
                    .unwrap();
                let service = &svc.value;
                calls += 1;
                assert_eq!(service.train, job.key);
                for span in &leg.spec().route {
                    let m = movements.next().expect("service traversal omitted");
                    assert_eq!((m.train, m.service), (service.train, svc.key));
                    assert_eq!(m.passage.span, span.span);
                    assert!(
                        service.window.start <= m.passage.enter
                            && m.passage.clear <= service.window.end
                    );
                    assert_eq!(m.gross_mass.get(), expected_mass);
                    assert_eq!(m.length.get(), length);
                    kg_mm += i128::from(expected_mass) * i128::from(span.span.length().get());
                }
                for order in orders
                    .iter()
                    .filter(|r| r.value.destination == service.destination)
                {
                    assert!(delivered.insert(order.key), "duplicate delivery");
                    expected_mass -= 30_000 + u64::from(order.value.load_kg);
                    length -= 18_000;
                }
            }
            assert_eq!((expected_mass, length), (180_000, 22_000));
        }
        assert_eq!(calls, t.services.len());
        assert_eq!(delivered.len(), t.orders.len());
        assert!(movements.next().is_none());
        assert_eq!(table.mass_distance(), KgMm::new(kg_mm));
        let totals = table
            .totals_by_coverage(t.network.mileage_supports(7))
            .unwrap();
        assert_eq!(totals[&7].mass_distance, table.mass_distance());
        assert!(totals[&7].track_length > totals[&7].route_length);
        eprintln!(
            "{card}: {} traversals, {} setouts; {:?}",
            table.rows().len(),
            t.orders.len(),
            totals[&7]
        );
    }
}

#[test]
fn deterministic_cross_isa() {
    let mut store = Evaluator::default();
    let scorer = store.grant(principal(), Role::Scorer);
    let mut hashes = Vec::new();
    for seed in [42, 42, 43] {
        let world = generate_world(&mut store, "shortline-mini/v1", seed).unwrap();
        let answer = store.open(&scorer, &world.sealed).unwrap();
        let table = answer.movements.unwrap();
        let digest = table.digest().unwrap();
        let bytes: Vec<_> = table
            .rows()
            .iter()
            .flat_map(|r| r.canonical_bytes())
            .collect();
        assert!(!bytes.is_empty());
        if hashes.is_empty() {
            eprintln!(
                "MOVEMENT_D0 {}",
                serde_json::json!({
                    "algorithm":table.algorithm(), "rows":table.rows().len(),
                    "bytes":Digest::hash(&bytes),"kg_mm":table.mass_distance(),
                    "table":digest,"truth":answer.roots.truth,"world":world.sealed.commitment(),
                })
            );
        }
        hashes.push(digest);
    }
    assert_eq!(hashes[0], hashes[1]);
    assert_ne!(hashes[0], hashes[2]);
}

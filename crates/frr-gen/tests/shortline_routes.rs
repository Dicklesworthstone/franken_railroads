//! Only a scorer can inspect the actual asset projection and leg rosters.
use frr_assets::rating::{EquipmentSelector, RatingForm, RatingStatus};
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    time::{Tick, TickInterval},
};
use frr_gen::{
    LinkKind,
    generated::{GeneratedTables, ShortlineCards, generate_world, shortline::ShortlineSetup},
    world::{Evaluator, Role},
};
use frr_net_schema::{ClearanceStatus, ProfileSupport, StructureKind, rights::TravelDirection};

fn visit(seed: u64, check: impl FnOnce(&GeneratedTables, &ShortlineSetup)) {
    let mut store = Evaluator::default();
    let world = generate_world(&mut store, "gen:shortline/v1", seed).unwrap();
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"Shortline route scorer"),
        },
        Role::Scorer,
    );
    let answer = store.open(&scorer, &world.sealed).unwrap();
    let t = answer.generated.unwrap();
    check(t, t.shortline_setup(answer.operating).unwrap());
}

#[test]
fn structure_rating_per_structure() {
    let (_, rail) = ShortlineCards::load().unwrap().into_parts();
    let structures = rail
        .rail_profile()
        .support
        .iter()
        .filter_map(|s| match &s.value {
            ProfileSupport::Structure(row) => Some(row),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(structures.len(), 1);
    let source = structures[0];
    assert_eq!(source.kind, StructureKind::Bridge);
    assert_eq!(
        (source.key.s0.offset().get(), source.key.s1.offset().get()),
        (10_000_000, 10_400_000)
    );
    for seed in [0, 17, 42, 103] {
        visit(seed, |t, s| {
            let book = &s.routes;
            let bridge = &book.bridge;
            assert_eq!(bridge.source, source.key);
            let rating = book.rating().unwrap();
            assert!(
                matches!(rating.status, RatingStatus::ScenarioEnvelope{card} if card.digest()==s.card)
            );
            assert_eq!(rating.interval, bridge.interval);
            assert_eq!(rating.structure, bridge.asset);
            let span = bridge.carried().unwrap();
            assert_eq!(span.length().get(), 400_000);
            assert!(t.network.graph.spans().contains(&rating.interval.span));
            assert_eq!(book.sections.iter().filter(|r| r.span == span).count(), 1);
            let RatingForm::EquipmentTable(rows) = &rating.form else {
                panic!("missing equipment table")
            };
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].selector, EquipmentSelector::Car);
            assert_eq!(rows[1].selector, EquipmentSelector::Locomotive);
            let crossings = t
                .legs
                .iter()
                .filter(|leg| {
                    leg.spec()
                        .route
                        .iter()
                        .any(|p| p.span == bridge.interval.span)
                })
                .collect::<Vec<_>>();
            assert_eq!(crossings.len(), 1);
            let occupied = crossings[0].spec().window;
            let selected = s.resolve_bridge(occupied).unwrap();
            assert_eq!(selected.carried(), span);
            assert_eq!(selected.network().root, t.network.digest());
            assert_eq!(selected.occupied(), occupied);
            assert_eq!(selected.dated().rating, rating);
            assert!(
                s.resolve_bridge(TickInterval {
                    start: Tick::new(86_399_999),
                    end: Tick::new(86_400_001)
                })
                .is_err()
            );
            eprintln!(
                "seed {seed} one dated 400 m level bridge matched the crossing and refused a tail past expiry"
            );
        });
    }
}

#[test]
fn every_track_is_partitioned_up_to_the_last_millimetre() {
    visit(42, |t, s| {
        let b = &s.routes;
        let mut industry = 0;
        let mut curved = 0;
        for &span in t.network.graph.spans() {
            let forward = b.coverage(span, TravelDirection::Increasing).unwrap();
            let backward = b.coverage(span, TravelDirection::Decreasing).unwrap();
            assert!(
                forward
                    .iter()
                    .map(|r| r.span)
                    .eq(backward.iter().rev().map(|r| r.span))
            );
            assert_eq!(
                forward.iter().map(|p| p.span.length().get()).sum::<u64>(),
                span.length().get()
            );
            if t.network
                .links
                .iter()
                .any(|l| l.id == span.link().link && l.kind == LinkKind::CustomerSpur)
            {
                industry += 1;
            }
            for p in forward {
                assert!(p.clearance.supports_route(p.span, s.card));
                if let Some(c) = p.clearance.curve {
                    assert_eq!(c.radius_mm, 450_000);
                    curved += p.span.length().get();
                }
            }
        }
        assert_eq!(industry, 12);
        assert_eq!(curved, 1_000_000);
        let mut broken = b.clone();
        let span = broken.bridge.interval.span;
        let i = broken
            .sections
            .iter()
            .position(|p| p.span == broken.bridge.carried().unwrap())
            .unwrap();
        let section = broken.sections.remove(i);
        assert!(broken.coverage(span, TravelDirection::Increasing).is_err());
        broken.sections.insert(i, section.clone());
        broken.sections[i].clearance.status = ClearanceStatus::Unknown;
        assert!(broken.coverage(span, TravelDirection::Increasing).is_err());
        broken.sections[i] = section.clone();
        broken.sections.insert(i, section);
        assert!(broken.coverage(span, TravelDirection::Increasing).is_err());
        eprintln!(
            "all twelve industry tracks, both traversal directions and the 450 m curve, with missing, unknown and duplicate controls"
        );
    });
}

#[test]
fn each_placement_shortens_the_next_train_until_the_scripted_pull() {
    visit(42, |t, s| {
        let mut cars = s
            .blocks
            .iter()
            .flat_map(|b| b.cars.iter().rev().copied())
            .collect::<Vec<_>>();
        let mut loads = 0;
        for (i, service) in t.services.iter().enumerate() {
            let p = s.service_path(t, i).unwrap();
            assert_eq!(p.train, service.value.train);
            assert_eq!(p.vehicles[0], s.local.road_engine);
            assert_eq!(p.vehicles[1..], cars);
            let last = p.passages.last().unwrap();
            assert_eq!(last.clear, service.value.window.end);
            assert_eq!(
                last.clear.get() - last.exit.get(),
                5500 + 4500 * cars.len() as i64
            );
            if i < s.local.spurs.len() {
                let car = cars.remove(0);
                assert!(
                    s.local
                        .spurs
                        .iter()
                        .any(|c| c.site == service.value.destination && c.car == car)
                );
                if cars.is_empty() {
                    cars.push(car);
                }
                loads += 1;
            }
        }
        assert_eq!(loads, 12);
        assert_eq!(cars.len(), 1);
        assert!(s.service_path(t, t.services.len()).is_err());
        eprintln!(
            "12 successive spots change the exact tail time, and the last car is the one offered at interchange"
        );
    });
}

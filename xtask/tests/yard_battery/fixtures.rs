use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
};
use frr_gen::{
    generated::{generate_world, hump},
    world::{Evaluator, Role},
};
use frr_yard::FixtureYard;
use std::sync::OnceLock;

pub fn yards() -> &'static [FixtureYard; 2] {
    static FIXTURES: OnceLock<[FixtureYard; 2]> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        [("gen:shortline/v1", "fx-flat-1"), (hump::ID, "fx-hump-1")].map(|(card, id)| {
            let mut store = Evaluator::default();
            let world = generate_world(&mut store, card, 42).unwrap();
            let grant = store.grant(
                PrincipalRef {
                    id: PrincipalId::new(1),
                    kind: PrincipalKind::Heuristic,
                    registry_head: Digest::hash(b"frr.yard-battery/v1"),
                },
                Role::Scorer,
            );
            let answer = store.open(&grant, &world.sealed).unwrap();
            let t = answer.generated.unwrap();
            let yard = if card == hump::ID {
                t.hump_setup(answer.operating).unwrap().fixture()
            } else {
                t.shortline_setup(answer.operating).unwrap().yard()
            };
            assert_eq!(
                world.report.table_digests.get("resources"),
                Some(&answer.operating.resources)
            );
            assert_eq!(yard.name, id);
            assert_eq!(yard.digest, world.report.yard_digest);
            assert_eq!(yard.digest, t.yard);
            yard.spec.validate().unwrap();
            eprintln!("YARD_SPEC {id} {}", yard.digest);
            yard.clone()
        })
    })
}

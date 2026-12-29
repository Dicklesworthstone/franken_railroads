//! BD-0083.2. Exercise the registered, synthetic Shortline processes. All
//! seeds here are public discovery fixtures. No confirmation-world keys.
#[path = "draws/coverage.rs"]
mod coverage;
#[path = "draws/ledger.rs"]
mod ledger;
#[path = "draws/witness.rs"]
mod witness;

use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    key::{EntityKey, EntityKindRegistry},
    rng::DrawKey,
};
use frr_gen::{
    generated::{GeneratedWorld, generate_world},
    world::{Entities, Evaluator, ProcessDraws, Role},
};
use serde::Serialize;
use serde_json::{Value, json};

const SHORTLINE: &str = "gen:shortline/v1";
const SEED: u64 = 42;

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"BD-0083.2 discovery scorer"),
    }
}

fn world(store: &mut Evaluator, seed: u64) -> GeneratedWorld {
    generate_world(store, SHORTLINE, seed).unwrap()
}

fn digest(value: impl Serialize) -> Digest {
    Digest::hash(&serde_json::to_vec(&value).unwrap())
}

// The parent captures these lines only from a successful, unfiltered
// libtest run. A missing case or surviving planted fault fails the step.
fn record(case: &str, po: u8, denominator: usize, receipt: Value) {
    assert!(denominator > 0);
    let row = json!({
        "case": case, "po": format!("PO-GEN-{po}"), "denominator": denominator,
        "digest": digest(&receipt), "receipt": receipt
    });
    println!("\nBD00832 {row}");
}

type Sample = (DrawKey, u32);

fn sample(draws: &ProcessDraws, car: EntityKey, ordinal: u64) -> Sample {
    (
        draws.key(car, ordinal).unwrap(),
        draws.word(car, ordinal).unwrap(),
    )
}

// Compute the Pearson numerator and both variances from the observations
// before comparing bytes. Equal support and identical samples imply equal
// positive variances, so sqrt(Vx*Vy) is exactly Vx without floating point.
fn paired(left: &[Sample], right: &[Sample]) -> Value {
    assert_eq!(left.len(), right.len());
    let (mut x, mut y, mut xx, mut yy, mut xy) = (0, 0, 0, 0, 0);
    for ((a, u), (b, v)) in left.iter().zip(right) {
        assert_eq!(a, b, "moved a paired address");
        let (u, v) = (i128::from(*u), i128::from(*v));
        x += u;
        y += v;
        xx += u * u;
        yy += v * v;
        xy += u * v;
    }
    let n = i128::try_from(left.len()).unwrap();
    let (vx, vy, cov) = (n * xx - x * x, n * yy - y * y, n * xy - x * y);
    assert!(vx > 0 && vy > 0, "undefined correlation on constant draws");
    assert_eq!(vx, vy, "variance changed across the paired sample");
    assert_eq!(cov, vx, "weakened pairing on {n} demand addresses");
    let bytes = serde_json::to_vec(left).unwrap();
    assert_eq!(
        bytes,
        serde_json::to_vec(right).unwrap(),
        "keyed receipts changed"
    );
    json!({
        "paired": left.len(), "before": Digest::hash(&bytes), "after": digest(right),
        "pearson": {"numerator": cov.to_string(), "denominator": vx.to_string()}
    })
}

fn replay(case: &str, recycle: bool) {
    let mut store = Evaluator::default();
    let built = world(&mut store, SEED);
    let scorer = store.grant(principal(), Role::Scorer);
    let truth = store.open(&scorer, &built.sealed).unwrap();
    let table = &truth.generated.unwrap().demand;
    assert_eq!(table.len(), 12, "exercise every Shortline customer");
    let foreign = Evaluator::default();
    for denied in [
        store.grant(principal(), Role::Reader),
        foreign.grant(principal(), Role::Scorer),
    ] {
        assert!(store.demand_draws(&denied, &built.sealed).is_err());
    }
    assert!(
        foreign
            .demand_draws(&foreign.grant(principal(), Role::Scorer), &built.sealed)
            .is_err()
    );
    let baseline = store.demand_draws(&scorer, &built.sealed).unwrap();
    let changed = store.demand_draws(&scorer, &built.sealed).unwrap();
    let mut arena = Entities::new(built.report.world_commitment);
    let car = EntityKindRegistry::built_in().unwrap().kind(3).unwrap();
    let old = arena.mint(7, car, Digest::hash(b"arrival")).unwrap();
    let prior = sample(&baseline, old, 0);
    let extra = if recycle {
        arena.retire(7, old).unwrap();
        let next = arena.mint(7, car, Digest::hash(b"second arrival")).unwrap();
        assert_ne!(old, next);
        assert!(
            arena.retire(7, old).is_err(),
            "stale retirement took the new slot"
        );
        next
    } else {
        arena
            .mint(9, car, Digest::hash(b"unrelated demand"))
            .unwrap()
    };

    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut added = Vec::new();
    for row in table {
        assert_eq!(
            sample(&baseline, row.key, row.value.ordinal).1,
            row.value.word
        );
        assert_ne!(extra, row.key);
        for ordinal in 0..3 {
            before.push(sample(&baseline, row.key, ordinal));
        }
    }
    for (i, row) in table.iter().enumerate() {
        if i == table.len() / 2 {
            added.push(sample(&changed, extra, 0));
        }
        for ordinal in 0..3 {
            after.push(sample(&changed, row.key, ordinal));
        }
    }
    assert_eq!(added.len(), 1);
    assert_ne!(prior.0, added[0].0, "draw key followed the arena slot");
    assert_eq!(
        prior,
        sample(&changed, old, 0),
        "past address cannot be replayed"
    );
    assert_ne!(
        before[0],
        sample(&changed, table[0].key, 1),
        "ordinal ignored"
    );
    record(
        case,
        4,
        before.len(),
        json!({
            "seed": SEED, "world": built.report.world_commitment, "namespace": truth.roots.namespace,
            "customers": table.len(), "original": prior, "extra": added, "slot_reused": recycle,
            "correlation": paired(&before, &after)
        }),
    );
}

#[test]
fn unrelated_draw_insertion_stable() {
    replay("unrelated_draw_insertion_stable", false);
}

#[test]
fn slot_recycle_stable() {
    replay("slot_recycle_stable", true);
}

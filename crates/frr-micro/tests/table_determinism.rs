//! PO-MICRO-2. Use the filed table for insertion-order invariance. The
//! overlapping orders use a separate, controlled segment and live TPC rows.
#[path = "tpc/fixtures.rs"]
pub mod fixtures;
#[path = "support/shortline.rs"]
mod shortline;

// Compile the production replay path a second time with only the two
// data types it needs from TPC. Direct calls to the producer would not
// link into this module. Its one permitted compile callback panics.
#[path = "../src/revision.rs"]
pub mod replay;
pub use frr_micro::table;
mod tpc {
    pub use frr_micro::tpc::{Error, Restriction};
}

use fixtures::*;
use frr_core::{Blake3, quantity::Determinism};
use frr_micro::{
    revision::{
        RestrictionRevision, RestrictionScope, RevisionError, SegmentRestrictions, TableHistory,
        TableRevision,
    },
    table::*,
    tpc::{Error, Restriction, Track},
};

#[test]
fn identical_inputs_identical_digest() {
    let published = shortline::filed_table();
    let expected = published.canonical_bytes().unwrap();
    for turn in 0..3 {
        let mut rows = published.rows.clone();
        let mut bounds = published.bounds.clone();
        let mut ratings = published.tonnage.clone();
        if turn == 1 {
            rows.reverse();
            bounds.reverse();
            ratings.reverse();
        } else if turn == 2 {
            rows.rotate_left(3);
            bounds.rotate_right(7);
            ratings.rotate_left(5);
        }
        let rebuilt =
            RunTimeTable::from_parts(published.producer.clone(), rows, bounds, ratings).unwrap();
        assert_eq!(rebuilt.digest, published.digest, "insertion order {turn}");
        assert_eq!(rebuilt.canonical_bytes().unwrap(), expected);
        eprintln!(
            "SL1_TABLE {} {} {turn} {}",
            std::env::consts::ARCH,
            std::env::consts::OS,
            rebuilt.digest
        );
    }
}

const FREIGHT: TrainClassId = TrainClassId(7);
const OTHER: TrainClassId = TrainClassId(8);
const EDGES: [u64; 6] = [
    1_500_000, 3_000_000, 3_500_000, 4_000_000, 4_500_000, 5_000_000,
];

fn order(name: &[u8]) -> RestrictionRevision {
    RestrictionRevision {
        source: Blake3::hash(name),
        revision: 1,
    }
}

fn slices(start: usize, end: usize, limit_mm_s: u32) -> Vec<Restriction> {
    EDGES[start - 1..=end]
        .windows(2)
        .map(|pair| Restriction {
            from_mm: pair[0],
            to_mm: pair[1],
            limit_mm_s,
        })
        .collect()
}

fn both() -> SegmentRestrictions {
    let mut orders = SegmentRestrictions::default();
    orders
        .impose(
            order(b"A"),
            RestrictionScope::Class(FREIGHT),
            &slices(1, 3, 10_000),
        )
        .unwrap();
    orders
        .impose(order(b"B"), RestrictionScope::All, &slices(2, 5, 5_000))
        .unwrap();
    orders
}

fn track(orders: &SegmentRestrictions, class: TrainClassId) -> Track {
    Track::new(
        &profile(None),
        &[section(0, END, 0)],
        TIMING,
        &orders.for_class(class),
        &[],
    )
    .unwrap()
}

fn check_coverage(orders: &SegmentRestrictions, class: TrainClassId, limits: [u32; 5]) {
    let t = track(orders, class);
    let cap = |at| {
        t.restrictions()
            .iter()
            .filter(|s| s.from_mm <= at && at < s.to_mm)
            .map(|s| s.limit_mm_s)
            .min()
    };
    for (i, limit) in limits.into_iter().enumerate() {
        for at in [EDGES[i], EDGES[i + 1] - 1] {
            assert_eq!(cap(at), (limit > 0).then_some(limit), "{class:?} at {at}");
        }
    }
    assert_eq!(cap(EDGES[0] - 1), None);
    assert_eq!(cap(EDGES[5]), None);
    eprintln!(
        "{class:?} per-unit limits {limits:?}, profile {:?}",
        t.restriction_id()
    );
}

#[test]
fn overlapping_restrictions_clear_one() {
    let mut orders = both();
    let a = order(b"A");
    let b = order(b"B");
    let only_b = [0, 5000, 5000, 5000, 5000];
    let only_a = [10000, 10000, 10000, 0, 0];
    // An identical delivery is idempotent. A conflicting replacement,
    // partial invalid order or stale clearance must not change any slice.
    let scope = RestrictionScope::Class(FREIGHT);
    orders.impose(a, scope, &slices(1, 3, 10_000)).unwrap();
    assert_eq!(
        orders.impose(a, RestrictionScope::All, &slices(1, 3, 10_000)),
        Err(Error::Restriction)
    );
    let mut invalid = slices(1, 3, 1);
    invalid[2].limit_mm_s = 0;
    assert_eq!(
        orders.impose(order(b"C"), scope, &invalid),
        Err(Error::Restriction)
    );
    assert!(!orders.clear(RestrictionRevision { revision: 2, ..a }));
    check_coverage(&orders, FREIGHT, [10000, 5000, 5000, 5000, 5000]);
    check_coverage(&orders, OTHER, only_b);
    let mut reverse = orders.clone();
    assert!(orders.clear(a));
    assert!(!orders.clear(a));
    for class in [FREIGHT, OTHER] {
        check_coverage(&orders, class, only_b);
    }
    // B previously hid A on units 2 and 3. Clearing B has to reveal A.
    assert!(reverse.clear(b));
    check_coverage(&reverse, FREIGHT, only_a);
    check_coverage(&reverse, OTHER, [0; 5]);
    assert!(reverse.clear(a));
    check_coverage(&reverse, FREIGHT, [0; 5]);
    assert_eq!(
        track(&reverse, FREIGHT).restriction_id(),
        RestrictionProfileId::NONE
    );
}

fn inputs() -> (ProducerManifest, CardStore) {
    let p = profile(None);
    let [davis, tedb] = cards().card_digests();
    let id = p.profile_digest();
    (
        ProducerManifest {
            variant: MicroVariant::T2aPointMass,
            code_rev: Blake3::hash(include_bytes!("table_determinism.rs")),
            cards: vec![davis, tedb, id.to_content_hash()],
            profile: id,
            pneumatic: PneumaticSupport::SimpleOnly,
            d_class: Determinism::D2,
        },
        CardStore::from([
            (davis, DAVIS.as_bytes().to_vec()),
            (tedb, TEDB.as_bytes().to_vec()),
            (id.to_content_hash(), p.canonical_bytes()),
        ]),
    )
}

fn compile(track: &Track) -> RunTimeTable {
    let c = cards();
    let fleet = Fleet::loaded(20, 120_000);
    let calculator = model(&c, track);
    let (run, service) = calculator
        .run_and_rate(fleet.train(), family(&[fleet.train()]).id, M1)
        .unwrap();
    RunTimeTable::compile(inputs().0, &[run.raw], vec![service.row]).unwrap()
}

fn load<'a>(base: &RunTimeTable, store: &'a CardStore) -> TableHistory<'a> {
    TableHistory::load(
        &base.canonical_bytes().unwrap(),
        base.digest,
        &base.producer.cards,
        base.producer.profile,
        store,
    )
    .unwrap()
}

fn recorded_only() -> Result<RunTimeTable, RevisionError> {
    panic!("D0 replay attempted to invoke the TPC producer")
}

fn observed_bytes(history: &TableHistory<'_>, support: &RunTimeTable) -> Vec<u8> {
    let (key, _) = support.rows[0];
    let row = *history.row(key).unwrap();
    let rating = history
        .rating(key, support.tonnage[0].basis)
        .unwrap()
        .clone();
    let bounds = [
        BoundUse::Headway,
        BoundUse::Occupancy,
        BoundUse::Stopping,
        BoundUse::Securement,
        BoundUse::Clearance,
    ]
    .into_iter()
    .filter_map(|kind| history.bound(key, kind).map(|v| (key, kind, v)))
    .collect();
    RunTimeTable::from_parts(
        support.producer.clone(),
        vec![(key, row)],
        bounds,
        vec![rating],
    )
    .unwrap()
    .canonical_bytes()
    .unwrap()
}

fn commit(history: &mut TableHistory<'_>, delta: &RunTimeTable) -> TableRevision {
    let (key, _) = delta.rows[0];
    let event = history
        .prepare_on_miss(key, || Ok(delta.clone()))
        .unwrap()
        .unwrap();
    assert!(history.row(key).is_none());
    history.apply_committed(event.pin, &event.bytes).unwrap();
    assert_eq!(history.head(), event.pin);
    event
}

#[test]
fn overlapping_restrictions_cold_cache_restore() {
    let (_, store) = inputs();
    let base = compile(&track(&SegmentRestrictions::default(), FREIGHT));
    let mut live = load(&base, &store);
    let mut orders = both();
    let overlap = compile(&track(&orders, FREIGHT));
    let first = commit(&mut live, &overlap);
    assert!(orders.clear(order(b"A")));
    let remaining = compile(&track(&orders, FREIGHT));
    assert_ne!(
        overlap.rows[0].0.restriction,
        remaining.rows[0].0.restriction
    );
    let second = commit(&mut live, &remaining);
    let warm = observed_bytes(&live, &remaining);
    assert_eq!(warm, remaining.canonical_bytes().unwrap());
    assert_eq!(Blake3::hash(&warm), remaining.digest);
    drop(live);

    let mut restored_orders = both();
    assert!(restored_orders.clear(order(b"A")));
    let mut restored = load(&base, &store);
    assert_eq!(restored.row(remaining.rows[0].0), None);
    for event in [first, second] {
        restored.apply_committed(event.pin, &event.bytes).unwrap();
    }
    for class in [FREIGHT, OTHER] {
        check_coverage(&restored_orders, class, [0, 5000, 5000, 5000, 5000]);
        assert_eq!(
            track(&restored_orders, class).restriction_id(),
            remaining.rows[0].0.restriction
        );
    }
    assert_eq!(
        observed_bytes(&restored, &overlap),
        overlap.canonical_bytes().unwrap()
    );
    let cold = observed_bytes(&restored, &remaining);
    assert_eq!(cold, warm);
    eprintln!(
        "SL1_RESTORE {}",
        serde_json::json!({"warm":warm,"cold":cold,"digest":remaining.digest})
    );
}

#[test]
fn table_revision_event_forward_immutable() {
    let (_, store) = inputs();
    let base = compile(&track(&SegmentRestrictions::default(), FREIGHT));
    let mut live = load(&base, &store);
    let overlap = compile(&track(&both(), FREIGHT));
    let (key, _) = overlap.rows[0];
    assert_eq!(
        live.prepare_on_miss(key, || Ok(base.clone())),
        Err(RevisionError::InvalidScope)
    );
    let event = commit(&mut live, &overlap);
    let prior = b"frr.micro.table-revision.v1\0";
    let payload = overlap.canonical_bytes().unwrap();
    let recorded = [prior.as_slice(), base.digest.as_bytes(), &payload].concat();
    assert_eq!(event.bytes, recorded);
    assert_eq!(event.pin, Blake3::hash(&recorded));
    assert_eq!(live.prepare_on_miss(key, recorded_only).unwrap(), None);
    assert_eq!(live.prepare(&overlap).unwrap(), None);
    assert_eq!(
        live.apply_committed(event.pin, &event.bytes),
        Err(RevisionError::StalePredecessor)
    );
    let mut changed = overlap.clone();
    changed.rows[0].1.fuel_ml += 1;
    let altered = RunTimeTable::from_parts(
        changed.producer,
        changed.rows,
        changed.bounds,
        changed.tonnage,
    )
    .unwrap();
    assert_eq!(live.prepare(&altered), Err(RevisionError::Rewrite));
    assert_eq!(live.head(), event.pin);
    let mut orders = both();
    assert!(orders.clear(order(b"A")));
    let remaining = compile(&track(&orders, FREIGHT));
    let next = commit(&mut live, &remaining);
    let suffix = next.bytes.strip_prefix(prior).unwrap();
    assert_eq!(&suffix[..32], event.pin.as_bytes());
    assert_eq!(&suffix[32..], remaining.canonical_bytes().unwrap());
    assert_eq!(next.pin, Blake3::hash(&next.bytes));
    assert_ne!(next.pin, event.pin);
    assert_eq!(live.prepare_on_miss(key, recorded_only).unwrap(), None);
    assert_eq!(observed_bytes(&live, &overlap), payload);
    let mut from_input = load(&base, &store);
    assert_eq!(
        from_input.apply_committed(next.pin, &next.bytes),
        Err(RevisionError::StalePredecessor)
    );
    from_input.apply_committed(event.pin, &recorded).unwrap();
    from_input.apply_committed(next.pin, &next.bytes).unwrap();
    assert_eq!(from_input.head(), live.head());
    assert_eq!(observed_bytes(&from_input, &overlap), payload);
    assert_eq!(
        observed_bytes(&from_input, &remaining),
        remaining.canonical_bytes().unwrap()
    );
    eprintln!(
        "base {} -> {} -> {}, duplicate compile and rewrite refused",
        base.digest,
        event.pin,
        live.head()
    );
}

#[test]
fn replay_never_regenerates_producer() {
    let (_, store) = inputs();
    let base = compile(&track(&SegmentRestrictions::default(), FREIGHT));
    let support = compile(&track(&both(), FREIGHT));
    let (key, _) = support.rows[0];
    let prior = load(&base, &store);
    let change = prior.prepare(&support).unwrap().unwrap();
    // Everything above prepares the input using D2. The isolated
    // revision module below gets committed bytes and a denying callback.
    let restore = |t: &RunTimeTable| {
        replay::TableHistory::load(
            &t.canonical_bytes().unwrap(),
            t.digest,
            &t.producer.cards,
            t.producer.profile,
            &store,
        )
        .unwrap()
    };
    let abort = || -> Result<RunTimeTable, replay::RevisionError> {
        panic!("TPC cannot run during replay")
    };
    let mut cold = restore(&base);
    let mut bad = change.bytes.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert_eq!(
        cold.apply_committed(change.pin, &bad),
        Err(replay::RevisionError::WrongPin)
    );
    assert!(cold.row(key).is_none());
    assert_eq!(cold.head(), base.digest);
    cold.apply_committed(change.pin, &change.bytes).unwrap();
    for k in [base.rows[0].0, key] {
        assert_eq!(cold.prepare_on_miss(k, abort).unwrap(), None);
    }
    let unsupported = TableKey {
        class: OTHER,
        ..key
    };
    assert_eq!(
        cold.prepare_on_miss(unsupported, abort),
        Err(replay::RevisionError::UnsupportedTraversal)
    );
    assert_eq!(cold.row(key), support.row(key));
    for &(_, kind, bound) in &support.bounds {
        assert_eq!(cold.bound(key, kind), Some(bound));
    }
    let row = &support.tonnage[0];
    assert_eq!(cold.rating(key, row.basis), Some(row));
    // The 5 m/s cap denies the 11 m/s minimum. A pinned denial may
    // also stand alone, even when the ordinary traversal exists.
    assert_eq!(row.max_admitted_gross_kg, None);
    let mut ratings = base.tonnage.clone();
    ratings.push(row.clone());
    let denied = RunTimeTable::from_parts(
        base.producer.clone(),
        base.rows.clone(),
        base.bounds.clone(),
        ratings,
    )
    .unwrap();
    let sealed = restore(&denied);
    assert!(sealed.row(key).is_none());
    assert_eq!(sealed.rating(key, row.basis), Some(row));
    assert_eq!(
        sealed.prepare_on_miss(key, abort),
        Err(replay::RevisionError::UnsupportedTraversal)
    );
    assert_eq!(
        sealed.prepare(&support),
        Err(replay::RevisionError::Rewrite)
    );
    eprintln!(
        "restored {} at {} without asking the producer",
        support.digest,
        cold.head()
    );
}

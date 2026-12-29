//! BD-0085.3. Actual producer inputs for the timing and admission rows.
#[path = "tpc/fixtures.rs"]
mod fixtures;
use fixtures::*;
use frr_core::{Blake3, key::SegId, quantity::Determinism, time::Tick};
use frr_micro::{
    revision::{RevisionError, TableHistory},
    table::*,
    tpc::{RawBound, RawRun, Restriction, Track, Vehicle},
};
use std::collections::BTreeSet;

fn inputs() -> (ProducerManifest, CardStore) {
    let p = profile(None);
    let [davis, tedb] = cards().card_digests();
    let rail = p.profile_digest();
    let manifest = ProducerManifest {
        variant: MicroVariant::T2aPointMass,
        code_rev: Blake3::hash(b"table test producer"),
        cards: vec![davis, tedb, rail.to_content_hash()],
        profile: rail,
        pneumatic: PneumaticSupport::SimpleOnly,
        d_class: Determinism::D2,
    };
    let store = CardStore::from([
        (davis, DAVIS.as_bytes().to_vec()),
        (tedb, TEDB.as_bytes().to_vec()),
        (rail.to_content_hash(), p.canonical_bytes()),
    ]);
    (manifest, store)
}

fn sample() -> (RawRun, TonnageRatingRow) {
    let track = timing_test(12000);
    let c = cards();
    let m = model(&c, &track);
    let f = Fleet::loaded(20, 120000);
    (m.run(f.train()).unwrap().raw, rated(&m, &f))
}

fn table() -> RunTimeTable {
    let (raw, rating) = sample();
    RunTimeTable::compile(inputs().0, &[raw], vec![rating]).unwrap()
}

fn check(
    t: &RunTimeTable,
    world: &[CardDigest],
    store: &CardStore,
) -> Result<RunTimeTable, TableLoadRefusal> {
    load_table(
        &t.canonical_bytes().unwrap(),
        world,
        t.producer.profile,
        store,
    )
}

#[test]
fn half_even_ties() {
    for (input, expected) in [
        (1500., 2000),
        (2500., 2000),
        (2501., 3000),
        (500., 0),
        (2500_f64.next_up(), 3000),
        (1500_f64.next_down(), 1000),
    ] {
        let value = expected_time(input).unwrap();
        eprintln!("{input:?} ms => {value:?}");
        assert_eq!(value, ExpectedDurationMs(Tick::new(expected)));
    }
}

#[test]
fn outward_rounding_1_49_s() {
    use MovementMilestone::HeadEntry;
    let (mut run, _) = sample();
    let from = HeadEntry {
        unit: UnitRole::This,
    };
    let to = HeadEntry {
        unit: UnitRole::Next,
    };
    run.run_ms_f64 = 1490.;
    run.bounds = vec![RawBound {
        use_: BoundUse::Headway,
        from,
        to,
        value_ms_f64: 1490.,
    }];
    let key = run.key;
    let t = RunTimeTable::compile(inputs().0, &[run], vec![]).unwrap();
    assert_eq!(
        t.row(key).unwrap().expected_run,
        ExpectedDurationMs(Tick::new(1000))
    );
    let bound = t.bound(key, BoundUse::Headway).unwrap();
    assert_eq!(
        bound,
        EnforcedTimingBound::MinSeparation {
            from,
            to,
            min_ms: Tick::new(3000)
        }
    );
    assert_eq!(bound.from_event(MovementMilestone::Grant, Tick::ZERO), None);
    assert_eq!(
        bound.from_event(from, Tick::new(1400)),
        Some((to, Tick::new(4400)))
    );
    assert_eq!(bound.from_event(from, Tick::new(i64::MAX)), None);
    eprintln!("1490 + 1000 => 3000 ms after head entry, independent of grant");
}

#[test]
fn model_error_floor() {
    for use_ in [BoundUse::Headway, BoundUse::Occupancy] {
        for (ms, want) in [
            (10000., 11000),
            (100000., 102000),
            (50000., 51000),
            (50000_f64.next_up(), 52000),
            (100000_f64.next_up(), 103000),
        ] {
            let got = duration_with_error(use_, ms).unwrap();
            eprintln!("{use_:?} {ms:?} ms => {got:?}");
            assert_eq!(got, Tick::new(want));
        }
    }
    assert_eq!(
        duration_with_error(BoundUse::Securement, 1000_f64.next_up()),
        Ok(Tick::new(2000))
    );
}

#[test]
fn stopping_distance_model_error() {
    for (mm, want) in [(100000, 105000), (1000000, 1020000), (250001, 255002)] {
        assert_eq!(stopping_distance_mm(mm), Ok(want));
        eprintln!("{mm} mm plus the larger of 5 m and 2% gives {want} mm");
    }
    assert_eq!(stopping_distance_mm(u64::MAX), Err(TableError::Overflow));
}

#[test]
fn digest_changes_on_any_change() {
    let t = table();
    let changed = |mutator: fn(&mut RunTimeTable)| {
        let mut u = t.clone();
        mutator(&mut u);
        assert_eq!(u.canonical_bytes(), Err(TableError::DigestMismatch));
        RunTimeTable::from_parts(u.producer, u.rows, u.bounds, u.tonnage)
            .unwrap()
            .digest
    };
    let ids = BTreeSet::from([
        t.digest,
        changed(|u| u.rows[0].1.wheel_j += 1),
        changed(|u| {
            let EnforcedTimingBound::MinSeparation { min_ms, .. } = &mut u.bounds[0].2 else {
                panic!("missing headway")
            };
            *min_ms = Tick::new(min_ms.get() + 1000);
        }),
        changed(|u| {
            let r = &mut u.tonnage[0];
            r.supported_gross_kg[0] -= 1;
            r.max_admitted_gross_kg = Some(r.supported_gross_kg[0]);
        }),
        changed(|u| u.producer.code_rev = Blake3::hash(b"changed compiler")),
    ]);
    eprintln!("one J, one time quantum, one kg, producer revision: {ids:?}");
    assert_eq!(ids.len(), 5);
}

#[test]
fn canonical_bytes_stable_across_runs() {
    let (p, store) = inputs();
    let compile = |reverse: bool| {
        let (run, rating) = sample();
        let mut alternate = run.clone();
        alternate.key.seg = SegId::new_checked(257);
        let mut second = rating.clone();
        second.traversal = alternate.key;
        let mut runs = [run, alternate];
        let mut ratings = vec![rating, second];
        if reverse {
            runs.reverse();
            ratings.reverse();
            for r in &mut runs {
                r.bounds.reverse();
            }
        }
        RunTimeTable::compile(p.clone(), &runs, ratings).unwrap()
    };
    let t = compile(false);
    let bytes = t.canonical_bytes().unwrap();
    assert_eq!(bytes, compile(true).canonical_bytes().unwrap());
    assert_eq!(Blake3::hash(&bytes), t.digest);
    assert_eq!(
        load_pinned_table(&bytes, t.digest, &p.cards, p.profile, &store).unwrap(),
        t
    );
    assert_eq!(t.rows[0].0.seg.get(), 1);
    assert_eq!(t.rows[1].0.seg.get(), 257);
    eprintln!(
        "two orderings and a verified reload: {} bytes, {}",
        bytes.len(),
        t.digest
    );
}

#[test]
fn substituted_card_refused_rc525() {
    let (p, store) = inputs();
    let t = table();
    for &card in &p.cards {
        let mut altered = store.clone();
        altered.get_mut(&card).unwrap()[0] ^= 1;
        let refusal = check(&t, &p.cards, &altered).unwrap_err();
        assert_eq!(refusal, TableLoadRefusal::CardDigestMismatch { card });
        assert_eq!(refusal.code().raw(), 525);
        eprintln!("{refusal}");
    }
    assert_eq!(
        check(&t, &p.cards, &CardStore::new())
            .unwrap_err()
            .code()
            .raw(),
        525
    );
}

#[test]
fn manifest_world_mismatch_540() {
    let (p, store) = inputs();
    let t = table();
    let mut world = p.cards.clone();
    world.swap(0, 1);
    let mismatch = check(&t, &world, &store).unwrap_err();
    assert_eq!(
        mismatch,
        TableLoadRefusal::ManifestNotWorldCards {
            manifest: p.cards.clone(),
            world
        }
    );
    assert_eq!(mismatch.code().raw(), 540);
    let changed = profile(Some((800, 900))).profile_digest();
    let rejection =
        load_table(&t.canonical_bytes().unwrap(), &p.cards, changed, &store).unwrap_err();
    assert_eq!(rejection.code().raw(), 540);
    eprintln!("world substitution and profile-only substitution: {mismatch}, {rejection}");
}

#[test]
fn tampered_card_reported_as_525_not_540() {
    let (p, mut store) = inputs();
    let card = p.cards[1];
    store.insert(card, DAVIS.as_bytes().to_vec());
    let refusal = check(&table(), &p.cards[..1], &store).unwrap_err();
    eprintln!("substitution + wrong world => {refusal}");
    assert_eq!(refusal, TableLoadRefusal::CardDigestMismatch { card });
    assert_eq!(refusal.code().raw(), 525);
}

#[test]
fn tonnage_inside_digest() {
    let (run, rating) = sample();
    let with = table();
    let without = RunTimeTable::compile(inputs().0, &[run], vec![]).unwrap();
    let key = rating.traversal;
    assert_eq!(with.row(key), without.row(key));
    assert!(with.rating(key, rating.basis).unwrap().admits(2760000));
    assert!(without.rating(key, rating.basis).is_none());
    assert_ne!(with.digest, without.digest);
    eprintln!(
        "same estimates, rating removed {} => {}",
        with.digest, without.digest
    );
}

#[test]
fn decoder_refuses_partial_extended_and_unpinned_bytes() {
    let (p, store) = inputs();
    let t = table();
    let mut bytes = t.canonical_bytes().unwrap();
    for len in 0..bytes.len() {
        assert!(
            matches!(
                load_table(&bytes[..len], &p.cards, p.profile, &store),
                Err(TableLoadRefusal::TableIntegrity(_))
            ),
            "accepted prefix length {len}"
        );
    }
    bytes.push(0);
    assert_eq!(
        load_table(&bytes, &p.cards, p.profile, &store),
        Err(TableLoadRefusal::TableIntegrity(TableError::BadEncoding))
    );
    bytes.pop();
    // A sole row is near the end of the record. Alter its last byte
    // under the old pin. Integrity must fail before lookup.
    *bytes.last_mut().unwrap() ^= 1;
    assert_eq!(
        load_pinned_table(&bytes, t.digest, &p.cards, p.profile, &store),
        Err(TableLoadRefusal::TableIntegrity(TableError::DigestMismatch))
    );
    eprintln!(
        "all {} proper prefixes, trailing data and a changed byte refused",
        bytes.len()
    );
}

#[test]
fn duplicate_keys_wrong_direction_and_bad_support_refused() {
    let t = table();
    let change = |mutator: fn(&mut RunTimeTable)| {
        let mut u = t.clone();
        mutator(&mut u);
        RunTimeTable::from_parts(u.producer, u.rows, u.bounds, u.tonnage).unwrap_err()
    };
    assert_eq!(change(|u| u.rows.push(u.rows[0])), TableError::NonCanonical);
    assert_eq!(
        change(|u| u.bounds.push(u.bounds[0])),
        TableError::NonCanonical
    );
    assert_eq!(
        change(|u| u.tonnage.push(u.tonnage[0].clone())),
        TableError::NonCanonical
    );
    assert_eq!(
        change(|u| u.bounds[0].2 = u.bounds[1].2),
        TableError::InvalidBound
    );
    assert_eq!(
        change(|u| u.tonnage[0].max_admitted_gross_kg = Some(2759999)),
        TableError::InvalidRating
    );
    assert_eq!(
        change(|u| u.tonnage[0].supported_gross_kg.push(1)),
        TableError::InvalidRating
    );
    let mut k = t.rows[0].0;
    k.restriction = RestrictionProfileId(Blake3::hash(b"new slow order"));
    assert!(
        t.row(k).is_none()
            && t.bound(k, BoundUse::Headway).is_none()
            && t.rating(k, t.tonnage[0].basis).is_none()
    );
    eprintln!(
        "duplicates, an occupancy substituted for headway, two invalid ratings and an unseen restriction checked"
    );
}

#[test]
fn nonfinite_negative_and_overflow_inputs_refused() {
    let (raw, rating) = sample();
    for x in [f64::NAN, f64::INFINITY, -1., i64::MAX as f64] {
        assert!(expected_time(x).is_err());
        assert!(duration_with_error(BoundUse::Stopping, x).is_err());
        let mut run = raw.clone();
        run.fuel_ml_f64 = x;
        assert!(RunTimeTable::compile(inputs().0, &[run], vec![rating.clone()]).is_err());
    }
    let high = (i64::MAX as f64).next_down();
    assert_eq!(
        duration_with_error(BoundUse::Occupancy, high),
        Err(TableError::Overflow)
    );
    eprintln!("no saturation of malformed inputs or above-range protected times");
}

#[test]
fn physical_units_round_only_at_the_producer_boundary() {
    let c = analytic_cards(0);
    let track = timing_test(0);
    let f = Fleet::new(vec![Vehicle::Powered], &[10000]);
    let mut run = model(&c, &track).run(f.train()).unwrap().raw;
    close(run.wheel_j_f64, 3_000_000., 1e-9);
    run.fuel_ml_f64 = 2.5;
    run.wheel_j_f64 = 3_000_001.5;
    let mut p = inputs().0;
    p.cards[..2].copy_from_slice(&c.card_digests());
    let t = RunTimeTable::compile(p, &[run], vec![]).unwrap();
    assert_eq!((t.rows[0].1.wheel_j, t.rows[0].1.fuel_ml), (3_000_002, 2));
}

fn restricted(speed: u32) -> RunTimeTable {
    let track = Track::new(
        &profile(None),
        &[section(0, END, 12000)],
        TIMING,
        &[Restriction {
            from_mm: 0,
            to_mm: END,
            limit_mm_s: speed,
        }],
        &[],
    )
    .unwrap();
    let c = cards();
    let m = model(&c, &track);
    let fleet = Fleet::loaded(20, 120000);
    let (run, rating) = m
        .run_and_rate(fleet.train(), family(&[fleet.train()]).id, M1)
        .unwrap();
    RunTimeTable::compile(inputs().0, &[run.raw], vec![rating.row]).unwrap()
}

fn history<'a>(t: &RunTimeTable, store: &'a CardStore) -> TableHistory<'a> {
    TableHistory::load(
        &t.canonical_bytes().unwrap(),
        t.digest,
        &t.producer.cards,
        t.producer.profile,
        store,
    )
    .unwrap()
}

fn assert_support(history: &TableHistory<'_>, expected: &RunTimeTable) {
    for (key, row) in &expected.rows {
        assert_eq!(history.row(*key), Some(row));
    }
    for (key, use_, bound) in &expected.bounds {
        assert_eq!(history.bound(*key, *use_), Some(*bound));
    }
    for r in &expected.tonnage {
        assert_eq!(history.rating(r.traversal, r.basis), Some(r));
    }
}

#[test]
fn restricted_traversal_requires_commit_and_replays_from_bytes() {
    let (_, store) = inputs();
    let base = table();
    let a = restricted(8_000);
    let b = restricted(5_000);
    let mut live = history(&base, &store);
    let first = live.prepare(&a).unwrap().unwrap();
    let competing = live.prepare(&b).unwrap().unwrap();
    let (key, slow) = a.rows[0];
    assert!(slow.expected_run.0.get() > base.rows[0].1.expected_run.0.get());
    assert!(b.rows[0].1.expected_run.0.get() > slow.expected_run.0.get());
    assert_eq!(live.row(key), None);
    assert_eq!(live.bound(key, BoundUse::Headway), None);
    assert_eq!(live.rating(key, a.tonnage[0].basis), None);
    assert_eq!(live.head(), base.digest);
    live.apply_committed(first.pin, &first.bytes).unwrap();
    assert!(live.prepare(&a).unwrap().is_none());
    for stale in [&first, &competing] {
        assert_eq!(
            live.apply_committed(stale.pin, &stale.bytes),
            Err(RevisionError::StalePredecessor)
        );
    }
    assert_eq!(live.head(), first.pin);
    assert_eq!(live.row(b.rows[0].0), None);
    let second = live.prepare(&b).unwrap().unwrap();
    assert_ne!(second.pin, competing.pin);
    live.apply_committed(second.pin, &second.bytes).unwrap();
    let mut cold = history(&base, &store);
    assert_eq!(
        cold.apply_committed(second.pin, &second.bytes),
        Err(RevisionError::StalePredecessor)
    );
    for event in [&first, &second] {
        cold.apply_committed(event.pin, &event.bytes).unwrap();
        assert_eq!(cold.head(), event.pin);
    }
    for t in [&base, &a, &b] {
        assert_support(&live, t);
        assert_support(&cold, t);
    }
    assert_eq!(cold.head(), live.head());
    eprintln!(
        "unrestricted {}, 8 m/s {}, 5 m/s {}, restored {}",
        base.digest,
        first.pin,
        second.pin,
        cold.head()
    );
}

#[test]
fn invalid_revision_cannot_publish_or_replace_support() {
    let (_, store) = inputs();
    let base = table();
    let a = restricted(8_000);
    let mut chain = history(&base, &store);
    let event = chain.prepare(&a).unwrap().unwrap();
    let cut = &event.bytes[..event.bytes.len() - 1];
    assert_eq!(
        chain.apply_committed(event.pin, cut),
        Err(RevisionError::WrongPin)
    );
    assert!(matches!(
        chain.apply_committed(Blake3::hash(cut), cut),
        Err(RevisionError::Load(_))
    ));
    assert_eq!(
        chain.apply_committed(base.digest, &base.canonical_bytes().unwrap()),
        Err(RevisionError::BadEncoding)
    );
    assert_eq!(chain.prepare(&base), Err(RevisionError::InvalidScope));

    let revise = |edit: fn(&mut RunTimeTable)| {
        let mut t = a.clone();
        edit(&mut t);
        RunTimeTable::from_parts(t.producer, t.rows, t.bounds, t.tonnage).unwrap()
    };
    let other = revise(|t| t.producer.code_rev = Blake3::hash(b"other compiler"));
    assert_eq!(chain.prepare(&other), Err(RevisionError::DifferentProducer));
    // Rehash a different payload under the real predecessor. A valid
    // content address does not entitle it to change compiler identity.
    let mut changed = event.bytes.clone();
    changed.truncate(changed.len() - a.canonical_bytes().unwrap().len());
    changed.extend(other.canonical_bytes().unwrap());
    assert_eq!(
        chain.apply_committed(Blake3::hash(&changed), &changed),
        Err(RevisionError::DifferentProducer)
    );
    let unsupported = revise(|t| {
        t.rows[0].0.adhesion = AdhesionClass::WET;
        t.bounds.clear();
        t.tonnage.clear();
    });
    assert_eq!(
        chain.prepare(&unsupported),
        Err(RevisionError::UnsupportedTraversal)
    );
    assert_eq!(chain.head(), base.digest);
    assert_support(&chain, &base);
    chain.apply_committed(event.pin, &event.bytes).unwrap();
    for rewrite in [
        revise(|t| t.rows[0].1.wheel_j += 1),
        revise(|t| t.bounds.clear()),
        revise(|t| t.tonnage.clear()),
    ] {
        assert_eq!(chain.prepare(&rewrite), Err(RevisionError::Rewrite));
    }
    assert_support(&chain, &a);
    assert_eq!(chain.head(), event.pin);
    eprintln!(
        "retained {} after bad bytes, wrong producer, missing bin and immutable-key conflicts",
        event.pin
    );
}

#[test]
fn precompiled_restrictions_and_denials_remain_pinned() {
    let (_, store) = inputs();
    let mut base = table();
    let allowed = restricted(8_000);
    let denied = restricted(5_000);
    base.rows.extend_from_slice(&allowed.rows);
    base.bounds.extend_from_slice(&allowed.bounds);
    base.tonnage.extend_from_slice(&allowed.tonnage);
    let mut denial = denied.tonnage[0].clone();
    denial.max_admitted_gross_kg = None;
    base.tonnage.push(denial.clone());
    let base =
        RunTimeTable::from_parts(base.producer, base.rows, base.bounds, base.tonnage).unwrap();
    let chain = history(&base, &store);
    assert_eq!(chain.prepare(&allowed), Ok(None));
    assert_eq!(chain.prepare(&denied), Err(RevisionError::Rewrite));
    assert_eq!(chain.row(denial.traversal), None);
    assert_eq!(chain.rating(denial.traversal, denial.basis), Some(&denial));
    assert_eq!(chain.head(), base.digest);
    assert_support(&chain, &base);
    eprintln!(
        "base {} retains both cached support and an explicit denial",
        base.digest
    );
}

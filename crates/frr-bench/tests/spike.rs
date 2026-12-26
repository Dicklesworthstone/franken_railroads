//! BD-0057. The pure scheduler and all alternate executors see the same day.
use frr_bench::workloads::{Agenda, Card, SEED, Variant, admitted, calibrate, execute};
use frr_core::key::EntityKindRegistry;
use frr_kernel::{
    EntityKey, EventKey, KernelFault, Phase, Tick,
    frontier::{OriginCounter, assign_child},
};
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard},
};

// One test at a time. In a debug build a parallel neighbour (the 5.9M-event continental
// day above all) adds memory-bandwidth noise to the per-event base cost, which then swamps
// the 1 µs potency signal: aarch64 lane 7a5e431 and two spike mutant runs in nightly
// 9861135 failed spin_handler_potency that way. A poisoned lock is taken over, so one
// failing test never fails the others (mutant kill sets stay exact).
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn train(i: u64) -> EntityKey {
    EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(2).unwrap(), i).unwrap()
}

// Short tick and phase ranges cause many ties. Arena slots are deliberately
// unrelated to semantic order. Origin sequences remain unique.
fn entries(seed: u64) -> Vec<(EventKey, u32)> {
    let mut rows = Vec::new();
    for i in 0..80u32 {
        let hash =
            frr_core::Digest::hash(&[seed.to_be_bytes(), u64::from(i).to_be_bytes()].concat());
        let b = hash.as_bytes();
        let k = EventKey {
            t: Tick::new(i64::from(b[0] % 3)),
            round: u16::from(b[1] % 2),
            phase: Phase::try_from(b[2] % 9).unwrap(),
            target: train(u64::from(b[3] % 5)),
            origin: train(u64::from(b[4] % 4)),
            oseq: u64::from(i),
        };
        rows.push((k, 79 - i));
    }
    rows
}

fn popped(rows: &[(EventKey, u32)]) -> Vec<(EventKey, u32)> {
    let mut q = Agenda::new();
    for &(key, slot) in rows {
        q.push(key, slot).unwrap()
    }
    std::iter::from_fn(|| q.pop()).collect()
}

#[test]
fn spike_key_order() {
    let _serial = serial();
    for seed in 0..32 {
        let mut rows = entries(seed);
        let actual = popped(&rows);
        rows.sort_by_key(|(k, _)| {
            (
                k.t.get(),
                k.round,
                k.phase as u8,
                k.target.raw(),
                k.origin.raw(),
                k.oseq,
            )
        });
        assert_eq!(actual, rows, "tuple ordering for {seed}");
    }
    eprintln!("32 seeds x 80 tuple-ordered keys including semantic ties");
}

#[test]
fn spike_insertion_rule() {
    let _serial = serial();
    let origin = train(2);
    let mut counter = OriginCounter::from_next(origin, 1);
    let k = EventKey {
        t: Tick::new(5),
        round: 2,
        phase: Phase::Movement,
        target: train(1),
        origin,
        oseq: 0,
    };
    for (i, (t, phase, round)) in [
        (6, Phase::Release, 0),
        (5, Phase::Grant, 2),
        (5, Phase::Movement, 3),
        (5, Phase::Release, 3),
    ]
    .into_iter()
    .enumerate()
    {
        let child = assign_child(&k, Tick::new(t), phase, k.target, &mut counter).unwrap();
        assert_eq!(
            child,
            EventKey {
                t: Tick::new(t),
                phase,
                round,
                oseq: i as u64 + 1,
                ..k
            }
        );
        assert!(child > k);
        eprintln!("{k:?} -> {child:?}");
    }
    assert!(matches!(
        assign_child(&k, Tick::new(4), Phase::Observe, k.target, &mut counter),
        Err(KernelFault::BackwardInsertion { .. })
    ));
    assert_eq!(counter.next(), 5);
}

#[test]
fn spike_heap_matches_btree() {
    let _serial = serial();
    for seed in 0..1000 {
        let rows = entries(seed);
        let reference = rows.iter().copied().collect::<BTreeMap<_, _>>();
        assert_eq!(reference.len(), rows.len());
        assert_eq!(
            popped(&rows),
            reference.into_iter().collect::<Vec<_>>(),
            "seed {seed}"
        );
    }
    eprintln!("1,000 seeds compared with independent BTreeMap pop order and payload index");
}

#[test]
fn workload_digest_stable() {
    let _serial = serial();
    // Independent b3sum over the v1 wire cards, including every parameter.
    for (name, expected) in [
        (
            "subdivision",
            "04e6b9013e59ab25340f16534af8f13f0ed815930b3c8402e14c06a72e3fdded",
        ),
        (
            "region",
            "74b74ffdccbb9a29072be137ff37db22b76f8b6ea5e904bc43fef74e874db8c8",
        ),
        (
            "continental",
            "dbf491e36479a8d474af63aafb8de9876b23680a465b96ce8f53f9ad2048809e",
        ),
    ] {
        let a = Card::new(name, SEED).unwrap();
        let b = Card::new(name, SEED).unwrap();
        assert_eq!(a.digest(), b.digest());
        assert_eq!(serde_json::to_value(a).unwrap()["seed"], SEED);
        assert_ne!(a.digest(), Card::new(name, SEED + 1).unwrap().digest());
        assert_eq!(a.digest().to_string(), expected);
        eprintln!("{name} seed {SEED} BLAKE3 {}", a.digest());
    }
}

#[test]
fn workload_event_count_continental() {
    let _serial = serial();
    let day = Card::new("continental", SEED).unwrap().generate().unwrap();
    eprintln!(
        "continental actual count {} phases {:?}",
        day.event_count(),
        day.mix
    );
    assert_eq!(day.event_count(), 5_900_000);
    assert_eq!(day.mix.iter().sum::<u32>(), 5_900_000);
    assert!(day.mix.iter().all(|&n| n > 0));
}

#[test]
fn spin_handler_potency() {
    let _serial = serial();
    let evidence = calibrate().unwrap();
    eprintln!("matched spin minus null in ps/event {evidence}");
    assert_eq!(evidence["pairs"].as_array().unwrap().len(), 9);
    assert!((800000..=1200000).contains(&evidence["median_delta_ps"].as_i64().unwrap()));
    assert_eq!(evidence["within_band"], true);
}

#[test]
fn variant_equivalence() {
    let _serial = serial();
    let card = Card::new("subdivision", SEED).unwrap();
    let reference = admitted(card, Variant::Queue).unwrap();
    assert_eq!(reference.output.events, 3800);
    for v in [Variant::Task, Variant::Fiber, Variant::Soa, Variant::Spin] {
        let run = admitted(card, v).unwrap();
        eprintln!(
            "{v:?} committed {} state {}",
            run.output.events, run.output.state
        );
        assert_eq!(run.output.state, reference.output.state);
        assert_eq!(run.output.events, 3800);
        assert_eq!(
            run.output.time_steps,
            if v == Variant::Soa { 40 * 21600 } else { 0 }
        );
    }
    let day = card.generate().unwrap();
    for v in [Variant::Queue, Variant::Fiber, Variant::Task, Variant::Soa] {
        assert!(
            execute(&day, v, &mut || true).is_err(),
            "cancelled {v:?} published a day"
        );
    }
}

//! Exercise the event preflight, including the actual default fan-out.
//! A request to continue a pulse always has the executing phase, so each
//! link in a chain enters the next round at the same tick.

use frr_core::key::{EntityKey, EntityKindRegistry};
use frr_core::time::{ScenarioEpoch, UtcMillis};
use frr_core::{ContentHash, Digest};
use frr_kernel::frontier::{Frontier, FrontierLimits};
use frr_kernel::scheduler::{Payload, Request, Scheduler, WorldIdentity};
use frr_kernel::{EventKind, KernelFault, Phase, Tick};
use std::sync::OnceLock;

const T: Tick = Tick::new(123);
const NET: u8 = EventKind::Net as u8;
const YARD: u8 = EventKind::Yard as u8;

#[derive(Clone)]
struct Pulse(u8);

impl Payload for Pulse {
    const SAME_TICK: &'static [u8] = &[NET];

    fn kind(&self) -> u8 {
        self.0
    }

    fn encode(&self) -> Vec<u8> {
        vec![self.0]
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        match bytes {
            [kind @ (NET | YARD)] => Ok(Self(*kind)),
            _ => Err(KernelFault::InvalidSnapshot("invalid test pulse")),
        }
    }
}

fn identity(limits: FrontierLimits, width: u32) -> WorldIdentity {
    WorldIdentity::new(
        ContentHash::hash(&width.to_be_bytes()),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"zero-delay-fixture")),
        limits,
        [(NET, NET), (NET, YARD)],
    )
    .unwrap()
}

fn pulse(target: EntityKey, kind: u8) -> Request<Pulse> {
    Request {
        at: T,
        phase: Phase::InfraChange,
        target,
        payload: Pulse(kind),
    }
}

fn start(config: WorldIdentity) -> (Scheduler<Pulse>, EntityKey) {
    let kinds = EntityKindRegistry::built_in().unwrap();
    let target = EntityKey::new_checked(kinds.kind(2).unwrap(), 1).unwrap();
    let mut world = Scheduler::new(config, [(target, vec![7])]).unwrap();
    world
        .enqueue(Frontier::EMPTY, target, vec![pulse(target, NET)])
        .unwrap();
    (world, target)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stop {
    tick: Tick,
    last_round: u16,
    committed: u32,
    refused_round: u16,
}

fn run(limits: FrontierLimits, width: u32, max_commits: u32) -> Stop {
    let (mut world, target) = start(identity(limits, width));
    for n in 0..=max_commits {
        let next = world.next().expect("loop must still be pending").0;
        let mut prepared = false;
        let result = world.dispatch(
            |view, txn| {
                prepared = true;
                let children = if view.key().round == 0 { width } else { 1 };
                for _ in 0..children {
                    txn.schedule(pulse(target, NET));
                }
                Ok(())
            },
            |_, _| Ok(()),
        );
        match result {
            Ok(Some(key)) => {
                assert_eq!(key, next);
                assert!(prepared);
                assert_eq!(world.frontier().events_this_tick(), n + 1);
            }
            Err(fault) => {
                assert_eq!(fault, KernelFault::ZeroTimeCycle { tick: T });
                assert_eq!(fault.refusal_code(), Some(523));
                assert!(!prepared, "a refused event invoked its handler");
                assert_eq!(world.next().unwrap().0, next);
                assert_eq!(world.pending_len(), width as usize);
                let frontier = world.frontier();
                assert_eq!(frontier.events_this_tick(), n);
                let stop = Stop {
                    tick: next.t,
                    last_round: frontier.rounds_this_tick(),
                    committed: n,
                    refused_round: next.round,
                };
                eprintln!(
                    "RC-523 {stop:?}, fan-out {width}, trace {:?}",
                    world.trace()
                );
                return stop;
            }
            Ok(None) => panic!("loop lost its pending activation"),
        }
    }
    panic!("the event past the declared cap committed");
}

fn round_stop() -> Stop {
    run(FrontierLimits::DEFAULT, 1, 65)
}

fn fanout_stop() -> Stop {
    // A root plus 32 rounds of 32,768 events places event 1,048,577
    // in round 32, well below the independent round limit. Keep only
    // one wave pending. Both tests read this same measured execution.
    static STOP: OnceLock<Stop> = OnceLock::new();
    *STOP.get_or_init(|| run(FrontierLimits::DEFAULT, 32_768, 1_048_576))
}

#[test]
fn round_cap_default_64() {
    assert_eq!(FrontierLimits::DEFAULT.r_max, 64);
    assert_eq!(
        round_stop(),
        Stop {
            tick: T,
            last_round: 64,
            committed: 65,
            refused_round: 65
        }
    );
    let short = FrontierLimits {
        r_max: 8,
        ..FrontierLimits::DEFAULT
    };
    assert_eq!(
        run(short, 1, 9),
        Stop {
            tick: T,
            last_round: 8,
            committed: 9,
            refused_round: 9
        }
    );
}

#[test]
fn event_cap_default_2_pow_20() {
    assert_eq!(FrontierLimits::DEFAULT.e_max, 1_048_576);
    let stop = fanout_stop();
    assert_eq!(
        stop,
        Stop {
            tick: T,
            last_round: 32,
            committed: 1_048_576,
            refused_round: 32
        }
    );
    eprintln!(
        "event {} refused in round {}",
        stop.committed + 1,
        stop.refused_round
    );
}

#[test]
fn cap_counts_identical_across_builds() {
    let actual =
        [round_stop(), fanout_stop()].map(|s| (s.tick.get(), s.refused_round, s.committed + 1));
    eprintln!(
        "replay boundary debug_assertions={} {actual:?}",
        cfg!(debug_assertions)
    );
    assert_eq!(actual, [(123, 65, 66), (123, 32, 1_048_577)]);
}

#[test]
fn both_caps_bind_checkpoint_identity() {
    let default = FrontierLimits::DEFAULT;
    let config = identity(default, 1);
    let (world, _) = start(config.clone());
    let saved = world.checkpoint();
    let restore = |params| Scheduler::<Pulse>::restore(params, saved.bytes(), saved.digest());
    assert_eq!(restore(config.clone()).unwrap().checkpoint(), saved);
    for changed in [
        FrontierLimits {
            r_max: 8,
            ..default
        },
        FrontierLimits {
            e_max: default.e_max - 1,
            ..default
        },
    ] {
        let other = identity(changed, 1);
        assert_ne!(config.identity(), other.identity());
        assert!(matches!(
            restore(other),
            Err(KernelFault::InvalidSnapshot(
                "replay configuration mismatch"
            ))
        ));
    }
    eprintln!("each cap independently binds the checkpoint to its world");
}

#[test]
fn undeclared_same_tick_child_rc523() {
    // The config allows NET -> YARD, but this handler only declares NET.
    let (mut world, target) = start(identity(FrontierLimits::DEFAULT, 1));
    let before = world.checkpoint();
    let fault = world
        .dispatch(
            |_, txn| {
                txn.write(target, vec![8]);
                txn.observe(vec![9]);
                txn.record_usage(vec![10]);
                txn.schedule(pulse(target, NET));
                txn.schedule(pulse(target, YARD));
                Ok(())
            },
            |_, _| panic!("invalid edge reached validation"),
        )
        .unwrap_err();
    assert_eq!(fault, KernelFault::ZeroTimeCycle { tick: T });
    assert_eq!(fault.refusal_code(), Some(523));
    assert_eq!(before, world.checkpoint());
    assert_eq!(world.record(target), Some(&[7][..]));
    assert!(world.usage().is_empty() && world.observations().is_empty());
    eprintln!("NET -> YARD refused, first child and every staged effect rolled back");
}

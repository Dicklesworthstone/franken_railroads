//! Real scheduler transactions and a synthetic 10 t train. No kernel
//! test runner or handler polls the integrator for intermediate states.
#[path = "../../frr-micro/tests/tpc/fixtures.rs"]
pub mod fixtures;

use fixtures::{Fleet, analytic_cards, model, timing_test};
use frr_core::{
    ContentHash, Digest,
    quantity::Determinism,
    time::{ScenarioEpoch, UtcMillis},
};
use frr_kernel::{
    EntityKey, EventKind, KernelFault, Phase, Tick,
    frontier::FrontierLimits,
    live::{LiveFault, LiveWorld, predict},
    scheduler::{Payload, Request, WorldIdentity},
};
use frr_micro::{
    live::{AuthorityStep, AuthorityTimeline, Fault, LiveTrain, Mark, Profile, advance},
    tpc::Vehicle,
};

#[derive(Clone, Debug)]
struct TrainEvent;

impl Payload for TrainEvent {
    fn kind(&self) -> u8 {
        EventKind::Train as u8
    }
    fn encode(&self) -> Vec<u8> {
        vec![self.kind()]
    }
    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        if bytes == [EventKind::Train as u8] {
            Ok(Self)
        } else {
            Err(KernelFault::InvalidInput("not a train event"))
        }
    }
}

fn world(
    class: Determinism,
) -> (
    LiveWorld<TrainEvent, LiveTrain>,
    EntityKey,
    AuthorityTimeline,
) {
    let cfg = WorldIdentity::new(
        ContentHash::hash(b"live adapter control"),
        ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"test calendar")),
        FrontierLimits::DEFAULT,
        [],
    )
    .unwrap();
    let cards = analytic_cards(0);
    let track = timing_test(0);
    let engine = Fleet::new(vec![Vehicle::Powered], &[10_000]);
    let profile = Profile::compile(&model(&cards, &track), engine.train()).unwrap();
    let train = LiveTrain::new(profile, Tick::ZERO, None).unwrap();
    let key = train.entity();
    let mut live = LiveWorld::new(cfg, class, [train]).unwrap();
    let authority = AuthorityTimeline {
        events: vec![(
            Tick::ZERO,
            AuthorityStep::Grant {
                limit_mm: 6_000_000,
            },
        )],
    };
    live.enqueue(
        live.scheduler().frontier(),
        key,
        vec![Request {
            at: Tick::ZERO,
            phase: Phase::Grant,
            target: key,
            payload: TrainEvent,
        }],
    )
    .unwrap();
    (live, key, authority)
}

#[test]
fn event_driven_prediction_and_live_identity() {
    let (mut live, key, authority) = world(Determinism::D0);
    let weaker = world(Determinism::D3).0;
    assert_eq!(live.identity().determinism, Determinism::D2);
    assert_eq!(weaker.identity().determinism, Determinism::D3);
    assert_ne!(live.identity().digest, weaker.identity().digest);
    assert_eq!(live.scheduler().config().identity(), live.identity().digest);
    let horizon = Tick::new(300_000);
    let first = live
        .dispatch(&authority, |view, result| {
            assert_eq!(view.key().t, Tick::ZERO);
            let prediction = predict(&result.train, horizon, &authority).unwrap();
            let clear = prediction
                .iter()
                .find(|m| m.kind == Mark::TailClear)
                .unwrap();
            assert_eq!(clear.state.pos_mm, 3_015_000);
            assert_eq!(clear.at, Tick::new(142_479));
            Ok(vec![Request {
                at: clear.at,
                phase: Phase::Movement,
                target: key,
                payload: TrainEvent,
            }])
        })
        .unwrap()
        .unwrap();
    assert_eq!(first.train.state().pos_mm, 2_000_000);
    assert_eq!(live.scheduler().pending_len(), 1);
    let direct = advance(&first.train, Tick::ZERO, Tick::new(142_479), &authority).unwrap();
    let result = live
        .dispatch(&authority, |_, _| Ok(vec![]))
        .unwrap()
        .unwrap();
    let actual = result
        .milestones
        .iter()
        .find(|m| m.kind == Mark::TailClear)
        .unwrap();
    assert_eq!(actual.at, Tick::new(142_479));
    assert_eq!(result.milestones, direct.milestones);
    assert_eq!(result.train.canonical(), direct.train.canonical());
    assert_eq!(live.scheduler().pending_len(), 0);
    assert_eq!(
        live.scheduler().record(key),
        Some(result.train.canonical().as_slice())
    );
    assert_eq!(
        live.train(key).unwrap().canonical(),
        result.train.canonical()
    );
    eprintln!(
        "only grant and tail-clear scheduled across {} ms, class {:?}",
        actual.at.get(),
        live.identity()
    );
}

#[test]
fn rejected_child_keeps_train_and_pending_cause_unchanged() {
    let (mut live, key, mut authority) = world(Determinism::D0);
    let before = live.train(key).unwrap().canonical();
    let trace = live.scheduler().trace();
    let error = live
        .dispatch(&authority, |_, _| {
            Ok(vec![Request {
                at: Tick::new(-1),
                phase: Phase::Movement,
                target: key,
                payload: TrainEvent,
            }])
        })
        .unwrap_err();
    assert!(
        matches!(
            error,
            LiveFault::Kernel(KernelFault::BackwardInsertion { .. })
        ),
        "{error:?}"
    );
    assert_eq!(live.scheduler().trace(), trace);
    assert_eq!(live.scheduler().pending_len(), 1);
    assert_eq!(live.train(key).unwrap().canonical(), before);
    assert_eq!(live.scheduler().record(key), Some(before.as_slice()));
    authority
        .events
        .push((Tick::new(10), AuthorityStep::Stop { at_mm: 3_100_000 }));
    assert_eq!(
        predict(live.train(key).unwrap(), Tick::new(200_000), &authority),
        Err(LiveFault::FutureAuthority)
    );
    eprintln!("rollback and forecast non-anticipation verified");
}

#[test]
fn rejected_motion_keeps_the_event_retryable() {
    let (mut live, key, good) = world(Determinism::D0);
    let mut reversed = good.clone();
    reversed
        .events
        .insert(0, (Tick::new(1), AuthorityStep::Stop { at_mm: 3_100_000 }));
    let before = live.train(key).unwrap().canonical();
    let trace = live.scheduler().trace();
    // The last order is current. An earlier element nevertheless discloses
    // a future stop and cannot be used by the prediction path.
    assert_eq!(
        predict(live.train(key).unwrap(), Tick::new(200_000), &reversed),
        Err(LiveFault::FutureAuthority)
    );
    let error = live
        .dispatch(&reversed, |_, _| {
            panic!("invalid motion reached the handler")
        })
        .unwrap_err();
    assert_eq!(error, LiveFault::Physics(Fault::History));
    assert_eq!(live.scheduler().trace(), trace);
    assert_eq!(live.scheduler().pending_len(), 1);
    assert_eq!(live.scheduler().record(key), Some(before.as_slice()));
    assert_eq!(live.train(key).unwrap().canonical(), before);
    let retry = live.dispatch(&good, |_, _| Ok(vec![])).unwrap().unwrap();
    assert_eq!(retry.milestones[0].kind, Mark::Grant);
    assert_eq!(live.scheduler().pending_len(), 0);
    eprintln!(
        "invalid timeline preserved the pending grant and the concrete train, retry committed"
    );
}

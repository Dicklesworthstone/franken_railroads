//! Upstream terminal completion keys must survive the readiness bridge.

use frr_core::{
    ContentHash,
    key::{BlockId, EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId, YardId},
    quantity::{DurationMs, Kg, Mm},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_kernel::{
    KernelFault, Phase,
    boarding::{
        BoardingDisposition, BoardingError, BoardingInput, BoardingReplay, BoardingRow,
        ReadinessCause, ReadinessOrder, ScheduledReadiness,
    },
    entity::{Car, Consist, EntityRoster},
    movement::{MovementReplay, MovementScript, RunStep, TrackResource, TrainRun},
    terminal::{TerminalJob, TerminalReplay, TerminalSpec},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::check::connections::{AmbiguityRule, PickupStop, expand_pickups};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn fixture(count: u16, work_ms: u64) -> (BoardingInput, Vec<ReadinessCause>) {
    let zone = ZoneRulesId::new("Fixture/CausalBoarding").unwrap();
    let rules = PinnedZoneRules::new(
        ContentHash::hash(b"causal boarding UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(0),
                UtcMillis::new(10 * 86_400_000),
                0,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::EarlierOccurrence,
    );
    let epoch = ScenarioEpoch::new(UtcMillis::new(4 * 86_400_000), calendar.digest());
    let block = BlockId::new_checked(1);
    let run = ServiceRun {
        plan: PlanId::new(1),
        version: 1,
        service: ServiceSymbol::new(10),
        date: ServiceDate::new(0),
        section: 0,
    };
    let stops = expand_pickups(
        run,
        &[PickupStop {
            departure: WeekTime::new(200).unwrap(),
            pickups: vec![block],
            cutoffs: vec![(block, WeekTime::new(150).unwrap())],
        }],
        CivilDate::from_unix_day(4).unwrap(),
        epoch,
        &rules,
        &calendar,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    let from = AnchorId::new(1);
    let to = AnchorId::new(2);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([43; 32])),
        from,
        to,
        1,
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"causal boarding track")),
    };
    let members: Vec<_> = (1..=u64::from(count))
        .map(|serial| key(3, serial))
        .collect();
    let roster = EntityRoster::new(
        members.iter().map(|&car| Car {
            key: car,
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        }),
        [Consist {
            train: key(2, 1),
            cars: members.clone(),
        }],
        [],
    )
    .unwrap();
    let input = MovementScript {
        input: ContentHash::hash(b"causal boarding physical source"),
        epoch,
        roster,
        resources: vec![TrackResource {
            unit: UnitId::new_checked(1),
            span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
            from,
            to,
        }],
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit: UnitId::new_checked(1),
                from,
                to,
                enter: Tick::new(100),
                exit: Tick::new(120),
                clear: Tick::new(135),
            }],
        }],
    };
    let mut physical = MovementReplay::new(input).unwrap();
    assert_eq!(physical.run(100).unwrap().pending, 0);
    let mut terminal = TerminalReplay::new(
        &physical,
        vec![TerminalSpec {
            yard: YardId::new(1),
            anchor: to,
            servers: count,
        }],
        members
            .iter()
            .map(|&car| TerminalJob {
                car,
                train: key(2, 1),
                yard: YardId::new(1),
                duration: DurationMs::new(work_ms),
            })
            .collect(),
    )
    .unwrap();
    assert_eq!(terminal.run(100).unwrap().completed, usize::from(count));
    let row = BoardingRow {
        stop: stops[0].clone(),
        block,
        cars: members.clone(),
        superseded_at: None,
    };
    let readiness = members
        .into_iter()
        .map(|car| ScheduledReadiness {
            boarding: row.boarding(),
            car,
            at: Tick::new(150),
            order: ReadinessOrder::BeforeClose,
        })
        .collect();
    let causes = terminal
        .completions()
        .iter()
        .map(|done| ReadinessCause {
            boarding: row.boarding(),
            car: done.arrival.car,
            committed_by: done.completed,
        })
        .collect();
    (
        BoardingInput {
            input: ContentHash::hash(b"causal boarding scenario"),
            epoch,
            rows: vec![row],
            readiness,
        },
        causes,
    )
}

#[test]
fn terminal_completion_at_cutoff_cannot_backdate_readiness_before_the_close() {
    let (input, causes) = fixture(1, 15);
    assert_eq!(causes[0].committed_by.t, Tick::new(150));
    assert_eq!(causes[0].committed_by.phase, Phase::Yard);
    let mut authored = BoardingReplay::new(input.clone()).unwrap();
    assert_eq!(
        authored.run(10).unwrap().boarded,
        1,
        "authored ordering is the deliberate negative control"
    );
    let mut replay = BoardingReplay::with_causes(input, causes.clone()).unwrap();
    assert_eq!(replay.next_event().unwrap().t, Tick::new(150));
    replay.step().unwrap();
    assert!(
        replay.readiness().is_empty(),
        "the original round-zero cutoff closes before its causal completion effect"
    );
    assert_eq!(
        replay.outcomes()[0].disposition,
        BoardingDisposition::Missed
    );
    let close = replay.closures()[0].event;
    assert_eq!(close.round, 0);
    assert_eq!(
        close.t,
        Tick::new(150),
        "causality must not move the booked cutoff"
    );
    replay.step().unwrap();
    assert!(
        replay.readiness().is_empty(),
        "local activation must not fabricate readiness before its causal round"
    );
    assert_eq!(replay.next_event().unwrap().round, 1);
    replay.step().unwrap();
    let ready = replay
        .ready_event(causes[0].boarding, causes[0].car)
        .unwrap();
    assert_eq!(ready.t, close.t);
    assert_eq!(ready.round, causes[0].committed_by.round + 1);
    assert!(ready > causes[0].committed_by && ready > close);
    assert_eq!(
        replay.report().events,
        3,
        "the close, real local activation, and committed readiness each count once"
    );
    assert_eq!(
        replay.outcomes()[0].disposition,
        BoardingDisposition::Missed,
        "later readiness cannot rewrite the committed attempt"
    );
}

#[test]
fn work_finished_before_cutoff_preserves_the_real_same_tick_ordering_control() {
    let (input, causes) = fixture(1, 14);
    assert_eq!(causes[0].committed_by.t, Tick::new(149));
    let mut replay = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
    assert_eq!(replay.run(10).unwrap().boarded, 1);
    let ready = replay
        .ready_event(causes[0].boarding, causes[0].car)
        .unwrap();
    assert_eq!(
        ready.round, 0,
        "a later physical tick resets the superdense round"
    );
    assert!(ready > causes[0].committed_by && ready < replay.closures()[0].event);
    let mut after = input;
    after.readiness[0].order = ReadinessOrder::AfterClose;
    let mut replay = BoardingReplay::with_causes(after, causes).unwrap();
    assert_eq!(
        replay.run(10).unwrap().missed,
        1,
        "an earlier cause does not override explicitly later readiness"
    );
}

#[test]
fn optional_causes_affect_only_the_readiness_they_identify() {
    let (input, mut causes) = fixture(2, 15);
    causes.truncate(1);
    let mut replay = BoardingReplay::with_causes(input, causes.clone()).unwrap();
    let report = replay.run(10).unwrap();
    assert_eq!(
        (report.boarded, report.missed, report.closed, report.events),
        (1, 1, 1, 4)
    );
    let caused = replay
        .outcomes()
        .iter()
        .find(|outcome| outcome.car == causes[0].car)
        .unwrap();
    assert_eq!(caused.disposition, BoardingDisposition::Missed);
    assert!(
        replay
            .outcomes()
            .iter()
            .any(|outcome| outcome.car != causes[0].car
                && outcome.disposition == BoardingDisposition::Boarded)
    );
}

#[test]
fn every_causal_checkpoint_restores_the_close_and_later_ready_commit() {
    for (source_round, source_phase) in [(0, Phase::Yard), (2, Phase::Yard), (2, Phase::Release)] {
        let (input, mut causes) = fixture(2, 15);
        // An authenticated external component can also commit a completion
        // after its own same-tick children. Exercise those legal source keys.
        for cause in &mut causes {
            cause.committed_by.round = source_round;
            cause.committed_by.phase = source_phase;
        }
        let ready_round = source_round + u16::from(source_phase >= Phase::Yard);
        let expected_events = 1 + 2 * (u64::from(ready_round) + 1);
        let mut complete = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
        let report = complete.run(100).unwrap();
        assert_eq!(
            (report.events, report.pending, report.missed),
            (expected_events, 0, 2)
        );
        for cause in &causes {
            let ready = complete.ready_event(cause.boarding, cause.car).unwrap();
            assert_eq!(ready.round, ready_round);
            assert!(ready > cause.committed_by && ready > complete.closures()[0].event);
        }
        let mut prefix = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
        for completed in 0..=expected_events {
            let checkpoint = prefix.checkpoint();
            let mut restored = BoardingReplay::restore_with_causes(
                input.clone(),
                causes.clone(),
                checkpoint.bytes(),
                checkpoint.digest(),
            )
            .unwrap();
            assert_eq!(restored.report().events, completed);
            assert_eq!(restored.checkpoint(), checkpoint);
            assert_eq!(restored.outcomes(), prefix.outcomes());
            assert_eq!(restored.readiness(), prefix.readiness());
            restored.run(100).unwrap();
            assert_eq!(restored.outcomes(), complete.outcomes());
            assert_eq!(restored.readiness(), complete.readiness());
            assert_eq!(
                restored.checkpoint(),
                complete.checkpoint(),
                "restore at prefix {completed}, source round {source_round} phase {source_phase:?} changed causal event ordering"
            );
            prefix.step().unwrap();
        }
    }
}

#[test]
fn causes_are_canonical_and_bound_even_when_ready_times_do_not_change() {
    let (input, causes) = fixture(2, 15);
    let mut first = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
    let mut reversed = causes.clone();
    reversed.reverse();
    let mut second = BoardingReplay::with_causes(input.clone(), reversed).unwrap();
    assert_eq!(first.input_digest(), second.input_digest());
    first.run(10).unwrap();
    second.run(10).unwrap();
    assert_eq!(first.checkpoint(), second.checkpoint());
    let checkpoint = first.checkpoint();
    let mut changed = causes.clone();
    changed[0].committed_by.oseq += 1;
    assert!(
        BoardingReplay::restore_with_causes(
            input.clone(),
            changed,
            checkpoint.bytes(),
            checkpoint.digest()
        )
        .is_err(),
        "the source event identity cannot be substituted while retaining the same timestamp"
    );
    assert!(
        BoardingReplay::restore(input.clone(), checkpoint.bytes(), checkpoint.digest()).is_err(),
        "restoring with the authored API cannot drop physical causes"
    );
    let plain = BoardingReplay::new(input.clone()).unwrap();
    let empty = BoardingReplay::with_causes(input, vec![]).unwrap();
    assert_eq!(
        plain.checkpoint(),
        empty.checkpoint(),
        "authored constructors retain their original byte contract"
    );
}

#[test]
fn rehashed_pending_activation_cannot_substitute_the_upstream_cause() {
    let (input, causes) = fixture(1, 15);
    let replay = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
    let checkpoint = replay.checkpoint();
    let mut payload = vec![4, 3];
    payload.extend_from_slice(&0_u32.to_be_bytes());
    payload.extend_from_slice(&causes[0].car.to_bytes());
    payload.extend_from_slice(&causes[0].committed_by.to_bytes());
    let offset = checkpoint
        .bytes()
        .windows(payload.len())
        .position(|bytes| bytes == payload)
        .expect("the pending activation must retain its complete upstream cause");
    let mut changed = checkpoint.bytes().to_vec();
    // The cause follows the 14-byte activation row/car prefix.
    changed[offset + 14 + 8..offset + 14 + 10].copy_from_slice(&2_u16.to_be_bytes());
    assert!(
        matches!(
            BoardingReplay::restore_with_causes(
                input,
                causes,
                &changed,
                ContentHash::hash(&changed)
            ),
            Err(BoardingError::Snapshot)
        ),
        "rehashing a future activation cannot substitute a later source round"
    );
}

#[test]
fn malformed_or_noncausal_causes_are_rejected_before_execution() {
    let (input, causes) = fixture(1, 15);
    let mut duplicate = causes.clone();
    duplicate.push(duplicate[0]);
    assert!(matches!(
        BoardingReplay::with_causes(input.clone(), duplicate),
        Err(BoardingError::DuplicateCause { .. })
    ));
    let mut unknown = causes.clone();
    unknown[0].car = key(3, 99);
    assert!(matches!(
        BoardingReplay::with_causes(input.clone(), unknown),
        Err(BoardingError::UnknownCause { .. })
    ));
    let mut later = causes.clone();
    later[0].committed_by.t = Tick::new(151);
    assert!(matches!(
        BoardingReplay::with_causes(input.clone(), later),
        Err(BoardingError::CauseAfterReadiness { .. })
    ));
    let mut exhausted = causes;
    exhausted[0].committed_by.round = u16::MAX;
    assert!(
        matches!(
            BoardingReplay::with_causes(input, exhausted),
            Err(BoardingError::Kernel(KernelFault::ZeroTimeCycle { .. }))
        ),
        "source round overflow must never wrap into pre-cutoff readiness"
    );
}

#[test]
fn rehashed_readiness_observation_is_checked_against_its_causal_replay() {
    let (input, causes) = fixture(1, 15);
    let mut replay = BoardingReplay::with_causes(input.clone(), causes.clone()).unwrap();
    replay.run(10).unwrap();
    let checkpoint = replay.checkpoint();
    let tag = b"frr-kernel/boarding-observation/v1\0";
    let ready_observation = checkpoint
        .bytes()
        .windows(tag.len())
        .enumerate()
        .find_map(|(index, part)| {
            (part == tag && checkpoint.bytes()[index + tag.len() + 1] == 0)
                .then_some(index + tag.len())
        })
        .unwrap();
    let mut changed = checkpoint.bytes().to_vec();
    // Ready payload is 14 bytes, followed by its claimed committing EventKey.
    changed[ready_observation + 14 + 8..ready_observation + 14 + 10]
        .copy_from_slice(&0_u16.to_be_bytes());
    assert!(
        matches!(
            BoardingReplay::restore_with_causes(
                input,
                causes,
                &changed,
                ContentHash::hash(&changed)
            ),
            Err(BoardingError::Snapshot)
        ),
        "a rehashed output cannot backdate readiness from round one to round zero"
    );
}

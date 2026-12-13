//! Real terminal protocol events change conserved carrier custody exactly once.
use frr_core::{
    ContentHash,
    key::{
        EntityKey, EntityKindRegistry, HandoffAttemptId, HandoffLineageId, InterchangeId,
        RailroadId, Sha256, SnapshotId, UnitId, YardId,
    },
    quantity::{DurationMs, Kg, Mm},
    service::{CustodyOn, EvidenceId, EvidenceRef, HandoffRefusal, HandoffState},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{
        DepartureConsist, MovementReplay, MovementScript, ReplayOptions, RunStep, ScheduledSwitch,
        TrackResource, TrainRun,
        connection::YardAnchorBinding,
        interchange::{
            HandoffAttempt, HandoffDocument, HandoffError, HandoffEventKind, HandoffMember,
            compile_handoffs,
        },
    },
    terminal::{TerminalJob, TerminalReplay, TerminalSpec},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use frr_plan::schema::CustodyTrigger;

fn key(kind: u8, serial: u64) -> EntityKey {
    EntityKey::new_checked(
        EntityKindRegistry::built_in().unwrap().kind(kind).unwrap(),
        serial,
    )
    .unwrap()
}

fn carrier(id: u32) -> RailroadId {
    RailroadId::new_checked(id)
}

fn evidence(id: u32, version: u32) -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(id),
        version,
    }
}

fn document(at: i64, id: u32, version: u32) -> HandoffDocument {
    HandoffDocument {
        at: Tick::new(at),
        evidence: evidence(id, version),
    }
}

fn member(car: u64) -> HandoffMember {
    HandoffMember {
        car: key(3, car),
        inbound: key(2, 1),
        lineage: HandoffLineageId::new_checked(1_000 + car),
        required_documents: vec![evidence(1, 1)],
        documentation: vec![document(16_000, 1, 1)],
        received_at: Some(Tick::new(17_000)),
    }
}

fn attempt(on: CustodyOn, cars: &[u64]) -> HandoffAttempt {
    HandoffAttempt {
        attempt: HandoffAttemptId::new_checked(11),
        trigger: CustodyTrigger {
            interchange: InterchangeId::new_checked(15),
            rule_version: 1,
            on,
        },
        from: carrier(1),
        to: carrier(2),
        yard: YardId::new(2),
        offered_at: Tick::new(12_200),
        acknowledged_at: Tick::new(12_300),
        cutoff: Tick::new(20_000),
        capacity_cars: u32::try_from(cars.len()).unwrap(),
        members: cars.iter().copied().map(member).collect(),
    }
}

fn track(id: u32, from: u128, to: u128) -> TrackResource {
    let from = AnchorId::new(from);
    let to = AnchorId::new(to);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([67; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    }
}

struct Fixture {
    script: MovementScript,
    source: MovementReplay,
    work: TerminalReplay,
    yards: Vec<YardAnchorBinding>,
}

impl Fixture {
    fn new() -> Self {
        let cars = (1..=4).map(|serial| Car {
            key: key(3, serial),
            tare: Kg::new(100),
            load: Kg::new(200),
            length: Mm::new(1_000),
        });
        let script = MovementScript {
            input: ContentHash::hash(b"terminal interchange actual source"),
            epoch: ScenarioEpoch::new(
                UtcMillis::new(0),
                ContentHash::hash(b"terminal interchange clock"),
            ),
            roster: EntityRoster::new(
                cars,
                [
                    Consist {
                        train: key(2, 1),
                        cars: vec![key(3, 1), key(3, 2)],
                    },
                    Consist {
                        train: key(2, 2),
                        cars: vec![key(3, 3)],
                    },
                ],
                [(key(3, 4), carrier(1))],
            )
            .unwrap(),
            resources: vec![track(1, 1, 2), track(2, 2, 3)],
            runs: vec![TrainRun {
                train: key(2, 1),
                railroad: carrier(1),
                steps: vec![RunStep {
                    unit: UnitId::new_checked(1),
                    from: AnchorId::new(1),
                    to: AnchorId::new(2),
                    enter: Tick::new(100),
                    exit: Tick::new(10_100),
                    clear: Tick::new(12_100),
                }],
            }],
        };
        let mut source = MovementReplay::new(script.clone()).unwrap();
        assert_eq!(source.run(100).unwrap().pending, 0);
        let mut work = TerminalReplay::new(
            &source,
            vec![TerminalSpec {
                yard: YardId::new(2),
                anchor: AnchorId::new(2),
                servers: 1,
            }],
            [1, 2]
                .into_iter()
                .map(|car| TerminalJob {
                    car: key(3, car),
                    train: key(2, 1),
                    yard: YardId::new(2),
                    duration: DurationMs::new(1_000),
                })
                .collect(),
        )
        .unwrap();
        assert_eq!(work.run(100).unwrap().completed, 2);
        assert_eq!(
            work.completion(key(3, 1), key(2, 1)).unwrap().completed.t,
            Tick::new(13_100)
        );
        assert_eq!(
            work.completion(key(3, 2), key(2, 1)).unwrap().completed.t,
            Tick::new(14_100)
        );
        Self {
            script,
            source,
            work,
            yards: vec![YardAnchorBinding {
                yard: YardId::new(2),
                anchor: AnchorId::new(2),
            }],
        }
    }

    fn options(&self, attempts: &[HandoffAttempt]) -> ReplayOptions {
        let original_source = self.source.checkpoint();
        let original_work = self.work.checkpoint();
        let plan = compile_handoffs(&self.source, &self.work, &self.yards, attempts).unwrap();
        assert_eq!(
            self.source.checkpoint(),
            original_source,
            "admission changed actual movement"
        );
        assert_eq!(
            self.work.checkpoint(),
            original_work,
            "admission changed actual handling"
        );
        ReplayOptions {
            switches: plan.switches().to_vec(),
            handoffs: plan.handoffs().to_vec(),
            ..ReplayOptions::default()
        }
    }

    fn replay(&self, attempts: &[HandoffAttempt]) -> MovementReplay {
        let mut replay =
            MovementReplay::with_options(self.script.clone(), self.options(attempts)).unwrap();
        assert_eq!(replay.run(100).unwrap().pending, 0);
        replay
    }
}

fn assert_transport_unchanged(source: &MovementReplay, handoff: &MovementReplay) {
    let before = source.report();
    let after = handoff.report();
    assert_eq!(after.distance_mm, before.distance_mm);
    assert_eq!(after.car_mm, before.car_mm);
    assert_eq!(after.kg_mm, before.kg_mm);
    assert_eq!(after.cars, before.cars);
    assert_eq!(
        handoff.observations().collect::<Vec<_>>(),
        source.observations().collect::<Vec<_>>()
    );
    assert_eq!(
        handoff.usage().collect::<Vec<_>>(),
        source.usage().collect::<Vec<_>>()
    );
    assert_eq!(
        handoff.arrivals().collect::<Vec<_>>(),
        source.arrivals().collect::<Vec<_>>()
    );
    assert_eq!(
        handoff.departures().collect::<Vec<_>>(),
        source.departures().collect::<Vec<_>>()
    );
    assert!(
        after.events > before.events,
        "protocol events must actually execute"
    );
}

fn assert_all_prefixes(script: &MovementScript, options: &ReplayOptions, whole: &MovementReplay) {
    let final_checkpoint = whole.checkpoint();
    for count in 0..=whole.report().events {
        let mut prefix = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
        prefix.run(count).unwrap();
        let checkpoint = prefix.checkpoint();
        if let Some(frontier) = prefix.report().frontier {
            assert!(
                prefix
                    .handoff_events()
                    .all(|event| event.committed_by <= frontier)
            );
            assert!(prefix.custody_transfers().all(|row| {
                row.committed_by <= frontier
                    && row.delivered_by <= row.committed_by
                    && row.set_out_by < row.delivered_by
                    && row.arrival.committed_by < row.set_out_by
            }));
        } else {
            assert_eq!(prefix.handoff_events().len(), 0);
            assert_eq!(prefix.custody_transfers().len(), 0);
        }
        let mut restored = MovementReplay::restore_with_options(
            script.clone(),
            options.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(
            restored.checkpoint(),
            checkpoint,
            "prefix {count} did not restore exactly"
        );
        assert_eq!(restored.report(), prefix.report());
        assert_eq!(restored.roster(), prefix.roster());
        assert_eq!(
            restored.handoff_events().collect::<Vec<_>>(),
            prefix.handoff_events().collect::<Vec<_>>()
        );
        assert_eq!(
            restored.custody_transfers().collect::<Vec<_>>(),
            prefix.custody_transfers().collect::<Vec<_>>()
        );
        assert_eq!(
            restored.custody_intervals().collect::<Vec<_>>(),
            prefix.custody_intervals().collect::<Vec<_>>()
        );
        assert_eq!(restored.run(100).unwrap().pending, 0);
        assert_eq!(
            restored.checkpoint(),
            final_checkpoint,
            "prefix {count} changed continuation"
        );
        assert_eq!(restored.roster(), whole.roster());
        assert_eq!(
            restored.handoff_events().collect::<Vec<_>>(),
            whole.handoff_events().collect::<Vec<_>>()
        );
        assert_eq!(
            restored.custody_transfers().collect::<Vec<_>>(),
            whole.custody_transfers().collect::<Vec<_>>()
        );
        assert_eq!(
            restored.observations().collect::<Vec<_>>(),
            whole.observations().collect::<Vec<_>>()
        );
        assert_eq!(
            restored.usage().collect::<Vec<_>>(),
            whole.usage().collect::<Vec<_>>()
        );
    }
}

/// Add a real receiving pickup and a two-car carrier-2 movement. Late
/// documentation and confirmation remain protocol facts after the car departs.
fn with_receiving_pickup(
    fixture: &Fixture,
    mut options: ReplayOptions,
) -> (MovementScript, ReplayOptions) {
    let mut script = fixture.script.clone();
    script.runs.push(TrainRun {
        train: key(2, 2),
        railroad: carrier(2),
        steps: vec![RunStep {
            unit: UnitId::new_checked(2),
            from: AnchorId::new(2),
            to: AnchorId::new(3),
            enter: Tick::new(15_000),
            exit: Tick::new(25_000),
            clear: Tick::new(27_000),
        }],
    });
    options.switches.push(ScheduledSwitch {
        at: Tick::new(14_000),
        work: SwitchWork {
            train: key(2, 2),
            after: Some(key(3, 3)),
            set_out: vec![],
            pick_up: vec![key(3, 1)],
            custodian: carrier(2),
        },
    });
    options.departures = Some(vec![
        DepartureConsist {
            train: key(2, 1),
            cars: vec![key(3, 1), key(3, 2)],
            car_mass: Kg::new(600),
            car_length: Mm::new(2_000),
            locomotive_mass: Kg::ZERO,
            locomotive_length: Mm::ZERO,
            speed_mm_per_s: 1_000,
        },
        DepartureConsist {
            train: key(2, 2),
            cars: vec![key(3, 3), key(3, 1)],
            car_mass: Kg::new(600),
            car_length: Mm::new(2_000),
            locomotive_mass: Kg::ZERO,
            locomotive_length: Mm::ZERO,
            speed_mm_per_s: 1_000,
        },
    ]);
    (script, options)
}

#[test]
fn three_triggers_use_actual_delivery_documents_and_confirmation_and_restore_every_prefix() {
    let fixture = Fixture::new();
    for (on, expected) in [
        (CustodyOn::PhysicalDelivery, 13_102),
        (CustodyOn::DeliveryWithDocumentation, 16_000),
        (CustodyOn::ConfirmedReceipt, 17_000),
    ] {
        let declared = attempt(on.clone(), &[1]);
        let options = fixture.options(&[declared]);
        let mut whole =
            MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
        assert_eq!(whole.run(100).unwrap().pending, 0);
        let transfers = whole.custody_transfers().collect::<Vec<_>>();
        assert_eq!(transfers.len(), 1);
        let transfer = transfers[0];
        assert_eq!(transfer.car, key(3, 1));
        assert_eq!(transfer.from, carrier(1));
        assert_eq!(transfer.to, carrier(2));
        assert_eq!(transfer.trigger.on, on);
        assert_eq!(transfer.set_out_by.t, Tick::new(13_101));
        assert_eq!(transfer.delivered_by.t, Tick::new(13_102));
        assert_eq!(transfer.committed_by.t, Tick::new(expected));
        assert_eq!(
            transfer.arrival,
            fixture
                .work
                .completion(key(3, 1), key(2, 1))
                .unwrap()
                .arrival
        );
        assert_eq!(
            whole.roster().location(key(3, 1)),
            Some(CarLocation::External(carrier(2)))
        );
        assert_eq!(
            whole.roster().location(key(3, 2)),
            Some(CarLocation::Train(key(2, 1)))
        );
        assert_eq!(
            whole.roster().location(key(3, 4)),
            Some(CarLocation::External(carrier(1)))
        );
        let intervals = whole.custody_intervals().collect::<Vec<_>>();
        assert_eq!(intervals.len(), 2);
        assert_eq!(intervals[0].custodian, carrier(1));
        assert_eq!(intervals[0].from, transfer.set_out_by);
        assert_eq!(intervals[0].to, Some(transfer.committed_by));
        assert_eq!(intervals[1].custodian, carrier(2));
        assert_eq!(intervals[1].from, transfer.committed_by);
        assert_eq!(intervals[1].to, None);
        let mut before =
            MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
        before.run_until(Tick::new(expected - 1), 100).unwrap();
        assert_eq!(before.custody_transfers().len(), 0);
        before.run_until(Tick::new(expected), 100).unwrap();
        assert_eq!(before.custody_transfers().collect::<Vec<_>>(), transfers);
        assert_transport_unchanged(&fixture.source, &whole);
        assert_all_prefixes(&fixture.script, &options, &whole);
    }
    eprintln!(
        "all three policies commit at distinct qualifying events, preserve physical transport metrics, and restore every prefix exactly"
    );
}

#[test]
fn missing_wrong_or_other_car_documents_never_create_qualified_custody() {
    let fixture = Fixture::new();
    for case in 0..3 {
        let mut declared = attempt(
            if case == 2 {
                CustodyOn::ConfirmedReceipt
            } else {
                CustodyOn::DeliveryWithDocumentation
            },
            &[1],
        );
        match case {
            0 => declared.members[0].documentation.clear(),
            1 => declared.members[0].documentation = vec![document(16_000, 1, 2)],
            2 => declared.members[0].received_at = None,
            _ => unreachable!(),
        }
        let whole = fixture.replay(&[declared]);
        assert_eq!(whole.custody_transfers().len(), 0);
        assert_eq!(
            whole.roster().location(key(3, 1)),
            Some(CarLocation::External(carrier(1)))
        );
        assert!(whole.handoff_events().any(|event| event.applied
            && matches!(&event.kind, HandoffEventKind::Delivered { car, .. } if *car == key(3, 1))));
        let intervals = whole.custody_intervals().collect::<Vec<_>>();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].custodian, carrier(1));
        assert_eq!(intervals[0].to, None);
        assert_transport_unchanged(&fixture.source, &whole);
    }

    let mut cut = attempt(CustodyOn::DeliveryWithDocumentation, &[1, 2]);
    cut.members[1].documentation = vec![document(16_100, 1, 2)];
    let held = fixture.replay(&[cut.clone()]);
    assert_eq!(held.custody_transfers().len(), 1);
    assert_eq!(held.custody_transfers().next().unwrap().car, key(3, 1));
    assert_eq!(
        held.roster().location(key(3, 1)),
        Some(CarLocation::External(carrier(2)))
    );
    assert_eq!(
        held.roster().location(key(3, 2)),
        Some(CarLocation::External(carrier(1)))
    );
    assert_eq!(
        held.handoff_events()
            .filter(|event| {
                matches!(&event.kind, HandoffEventKind::Delivered { .. }) && event.applied
            })
            .count(),
        2
    );
    cut.members[1]
        .documentation
        .extend([document(18_000, 1, 1), document(18_001, 1, 1)]);
    let qualified = fixture.replay(&[cut]);
    let rows = qualified.custody_transfers().collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], held.custody_transfers().next().unwrap());
    assert_eq!(rows[1].car, key(3, 2));
    assert_eq!(rows[1].lineage, HandoffLineageId::new_checked(1_002));
    assert_eq!(rows[1].committed_by.t, Tick::new(18_000));
    assert_eq!(
        qualified.roster().location(key(3, 2)),
        Some(CarLocation::External(carrier(2)))
    );
    assert_eq!(qualified.roster().cars().len(), 4);
    qualified.roster().verify().unwrap();
    assert_transport_unchanged(&fixture.source, &qualified);
    eprintln!(
        "required evidence and receipt are per car and exact version; one qualified cut member cannot release another"
    );
}

#[test]
fn prefilling_and_duplicate_documents_wait_for_delivery_and_do_not_inflate_movement_usage() {
    let fixture = Fixture::new();
    let mut declared = attempt(CustodyOn::DeliveryWithDocumentation, &[1]);
    declared.members[0].required_documents = vec![evidence(1, 1), evidence(2, 3)];
    declared.members[0].documentation = vec![
        document(12_400, 1, 1),
        document(12_500, 1, 1),
        document(12_600, 2, 2),
        document(12_700, 2, 3),
        document(16_000, 2, 3),
    ];
    let options = fixture.options(&[declared]);
    let mut replay = MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
    replay.run_until(Tick::new(13_100), 100).unwrap();
    assert_eq!(replay.custody_transfers().len(), 0);
    assert_eq!(
        replay.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 1)))
    );
    assert_eq!(
        replay
            .handoff_events()
            .filter(|row| { matches!(&row.kind, HandoffEventKind::Documentation { .. }) })
            .count(),
        4
    );
    replay.run_until(Tick::new(13_102), 100).unwrap();
    let transfer = replay.custody_transfers().next().unwrap().clone();
    assert_eq!(transfer.committed_by, transfer.delivered_by);
    replay.run(100).unwrap();
    assert_eq!(
        replay.custody_transfers().collect::<Vec<_>>(),
        vec![&transfer]
    );
    let applied = replay
        .handoff_events()
        .filter_map(|row| {
            matches!(&row.kind, HandoffEventKind::Documentation { .. }).then_some(row.applied)
        })
        .collect::<Vec<_>>();
    assert_eq!(applied, vec![true, false, true, true, false]);
    assert!(replay.handoff_events().any(|row| row.applied
        && matches!(&row.kind, HandoffEventKind::Received { car, .. } if *car == key(3, 1))));
    assert_transport_unchanged(&fixture.source, &replay);
    assert_all_prefixes(&fixture.script, &options, &replay);
    eprintln!(
        "prefiled evidence cannot manufacture delivery; duplicate documents remain observable no-ops without custody or movement duplication"
    );
}

#[test]
fn real_receiver_pickup_releases_capacity_and_later_receipt_does_not_transfer_again() {
    let fixture = Fixture::new();
    let first = attempt(CustodyOn::PhysicalDelivery, &[1]);
    let mut second = attempt(CustodyOn::PhysicalDelivery, &[2]);
    second.attempt = HandoffAttemptId::new_checked(22);
    second.offered_at = Tick::new(14_100);
    second.acknowledged_at = Tick::new(14_500);
    let options = fixture.options(&[first, second]);
    let (script, options) = with_receiving_pickup(&fixture, options);
    let mut whole = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
    assert_eq!(whole.run(100).unwrap().pending, 0);
    assert_eq!(
        whole.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 2)))
    );
    assert_eq!(
        whole.roster().location(key(3, 2)),
        Some(CarLocation::External(carrier(2)))
    );
    let rows = whole.custody_transfers().collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().filter(|row| row.car == key(3, 1)).count(), 1);
    assert_eq!(rows.iter().filter(|row| row.car == key(3, 2)).count(), 1);
    assert_eq!(rows[0].committed_by.t, Tick::new(13_102));
    assert_eq!(rows[1].committed_by.t, Tick::new(14_502));
    assert!(
        whole
            .handoff_events()
            .any(|row| row.attempt == HandoffAttemptId::new_checked(22)
                && row.applied
                && matches!(&row.kind, HandoffEventKind::Acknowledged))
    );
    assert!(
        !whole
            .handoff_events()
            .any(|row| matches!(&row.kind, HandoffEventKind::Refused(_)))
    );
    for car in [1, 2] {
        assert!(whole.handoff_events().any(|row| row.applied
            && matches!(&row.kind, HandoffEventKind::Received { car: observed, .. } if *observed == key(3, car))));
    }
    assert!(whole.arrivals().any(|arrival| arrival.car == key(3, 1)
        && arrival.train == key(2, 2)
        && arrival.committed_by.t == Tick::new(27_000)));
    assert_eq!(whole.usage().len(), 2);
    assert_eq!(whole.observations().len(), 6);
    assert_eq!(whole.report().distance_mm, 20_000);
    assert_all_prefixes(&script, &options, &whole);
    eprintln!(
        "a real pickup frees the single receiving slot, a second car can be admitted, and later confirmation cannot transfer the departed car twice"
    );
}

#[test]
fn held_capacity_refuses_another_cut_and_undelivered_expiry_releases_the_slot() {
    let fixture = Fixture::new();
    let first = attempt(CustodyOn::PhysicalDelivery, &[1]);
    let mut second = attempt(CustodyOn::PhysicalDelivery, &[2]);
    second.attempt = HandoffAttemptId::new_checked(22);
    second.offered_at = Tick::new(12_250);
    second.acknowledged_at = Tick::new(12_400);
    let refused = fixture.replay(&[first.clone(), second.clone()]);
    let refusal = refused
        .handoff_events()
        .find(|row| {
            row.attempt == second.attempt
                && matches!(
                    &row.kind,
                    HandoffEventKind::Refused(HandoffRefusal::ReceivingCapacity)
                )
        })
        .unwrap();
    assert_eq!(refusal.committed_by.t, Tick::new(12_400));
    assert!(refusal.applied);
    assert_eq!(refused.custody_transfers().len(), 1);
    assert_eq!(
        refused.roster().location(key(3, 2)),
        Some(CarLocation::External(carrier(1)))
    );
    assert!(refused.handoff_events().any(|row| row.attempt == second.attempt && !row.applied
        && matches!(&row.kind, HandoffEventKind::Delivered { car, .. } if *car == key(3, 2))));

    let mut expires = first;
    expires.cutoff = Tick::new(13_101);
    second.offered_at = Tick::new(13_900);
    second.acknowledged_at = Tick::new(14_000);
    let options = fixture.options(&[expires, second.clone()]);
    let mut released =
        MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
    released.run(100).unwrap();
    let expiry = released
        .handoff_events()
        .find(|row| {
            row.attempt == HandoffAttemptId::new_checked(11)
                && matches!(&row.kind, HandoffEventKind::Expired)
        })
        .unwrap();
    assert_eq!(expiry.committed_by.t, Tick::new(13_102));
    assert!(expiry.applied);
    assert!(matches!(&expiry.state, HandoffState::Expired { .. }));
    assert!(
        !released
            .handoff_events()
            .any(|row| row.attempt == HandoffAttemptId::new_checked(11)
                && matches!(&row.kind, HandoffEventKind::Delivered { .. }))
    );
    assert!(
        released
            .handoff_events()
            .any(|row| row.attempt == second.attempt
                && row.applied
                && matches!(&row.kind, HandoffEventKind::Acknowledged))
    );
    let transfers = released.custody_transfers().collect::<Vec<_>>();
    assert_eq!(transfers.len(), 1);
    assert_eq!(transfers[0].car, key(3, 2));
    assert_eq!(
        released.roster().location(key(3, 1)),
        Some(CarLocation::External(carrier(1)))
    );
    assert_eq!(
        released.roster().location(key(3, 2)),
        Some(CarLocation::External(carrier(2)))
    );
    assert_all_prefixes(&fixture.script, &options, &released);
    eprintln!(
        "capacity is shared across attempts, refused deliveries cannot transfer custody, and actual undelivered expiry admits a later cut"
    );
}

#[test]
fn checkpoints_bind_the_exact_agreement_members_future_evidence_and_physical_source() {
    let fixture = Fixture::new();
    let declared = attempt(CustodyOn::DeliveryWithDocumentation, &[1]);
    let options = fixture.options(std::slice::from_ref(&declared));
    let mut prefix = MovementReplay::with_options(fixture.script.clone(), options.clone()).unwrap();
    prefix.run_until(Tick::new(15_000), 100).unwrap();
    assert_eq!(prefix.custody_transfers().len(), 0);
    let checkpoint = prefix.checkpoint();
    for change in 0..5 {
        let mut changed = declared.clone();
        match change {
            0 => changed.trigger.rule_version = 2,
            1 => changed.trigger.on = CustodyOn::PhysicalDelivery,
            2 => changed.members[0].documentation[0].at = Tick::new(16_001),
            3 => changed.members[0].lineage = HandoffLineageId::new_checked(9_001),
            4 => {
                changed.members.push(member(2));
                changed.capacity_cars = 2;
            }
            _ => unreachable!(),
        }
        assert!(
            MovementReplay::restore_with_options(
                fixture.script.clone(),
                fixture.options(&[changed]),
                checkpoint.bytes(),
                checkpoint.digest(),
            )
            .is_err(),
            "changed agreement {change} resumed an old physical prefix"
        );
    }
    let mut changed_source = fixture.script.clone();
    changed_source.input = ContentHash::hash(b"a different physical source");
    assert!(
        MovementReplay::restore_with_options(
            changed_source,
            options.clone(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err(),
        "another source resumed the old handoff prefix"
    );
    assert!(
        MovementReplay::restore_with_options(
            fixture.script.clone(),
            ReplayOptions::default(),
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .is_err(),
        "omitting the admitted protocol resumed its committed setout"
    );
    let restored = MovementReplay::restore_with_options(
        fixture.script.clone(),
        options,
        checkpoint.bytes(),
        checkpoint.digest(),
    )
    .unwrap();
    assert_eq!(restored.checkpoint(), checkpoint);
    eprintln!(
        "rule, trigger, future evidence, lineage, membership and physical input remain bound across checkpoint restoration"
    );
}

#[test]
fn scheduled_arrival_incomplete_work_and_foreign_terminal_cannot_issue_physical_delivery() {
    let fixture = Fixture::new();
    let declared = attempt(CustodyOn::PhysicalDelivery, &[1]);
    let admitted = fixture.options(std::slice::from_ref(&declared));
    let mut relabeled = fixture.script.clone();
    relabeled.runs[0].railroad = carrier(2);
    assert!(
        matches!(
            MovementReplay::with_options(relabeled, admitted),
            Err(frr_kernel::movement::MovementError::Interchange(HandoffError::WrongCarrier(car)))
                if car == key(3, 1)
        ),
        "a frozen admission cannot relabel its delivering carrier"
    );
    let mut before_arrival = MovementReplay::new(fixture.script.clone()).unwrap();
    before_arrival.run_until(Tick::new(12_099), 100).unwrap();
    assert!(matches!(
        compile_handoffs(&before_arrival, &fixture.work, &fixture.yards, std::slice::from_ref(&declared)),
        Err(HandoffError::MissingArrival { car, train }) if car == key(3, 1) && train == key(2, 1)
    ));
    let mut before_work = TerminalReplay::new(
        &fixture.source,
        vec![TerminalSpec {
            yard: YardId::new(2),
            anchor: AnchorId::new(2),
            servers: 1,
        }],
        vec![TerminalJob {
            car: key(3, 1),
            train: key(2, 1),
            yard: YardId::new(2),
            duration: DurationMs::new(1_000),
        }],
    )
    .unwrap();
    before_work.run_until(Tick::new(13_099), 100).unwrap();
    assert!(matches!(
        compile_handoffs(&fixture.source, &before_work, &fixture.yards, std::slice::from_ref(&declared)),
        Err(HandoffError::MissingWork { car, train }) if car == key(3, 1) && train == key(2, 1)
    ));
    assert!(matches!(
        compile_handoffs(&fixture.source, &fixture.work,
            &[YardAnchorBinding { yard: YardId::new(2), anchor: AnchorId::new(3) }],
            std::slice::from_ref(&declared)),
        Err(HandoffError::WrongOrigin(car)) if car == key(3, 1)
    ));
    let mut changed = fixture.script.clone();
    changed.runs[0].steps[0].clear = Tick::new(12_101);
    let mut another_arrival = MovementReplay::new(changed).unwrap();
    another_arrival.run(100).unwrap();
    assert!(matches!(
        compile_handoffs(&another_arrival, &fixture.work, &fixture.yards, &[declared]),
        Err(HandoffError::WrongArrival(car)) if car == key(3, 1)
    ));
    eprintln!(
        "only committed matching arrival and completed handling at the declared terminal can authorize delivery"
    );
}

#[test]
fn pending_documents_cannot_be_bypassed_by_a_new_attempt_or_lineage() {
    let fixture = Fixture::new();
    let original = attempt(CustodyOn::DeliveryWithDocumentation, &[1]);
    let mut pending =
        MovementReplay::with_options(fixture.script.clone(), fixture.options(&[original])).unwrap();
    pending.run_until(Tick::new(15_000), 100).unwrap();
    assert_eq!(pending.custody_transfers().len(), 0);
    assert_eq!(
        pending.roster().location(key(3, 1)),
        Some(CarLocation::External(carrier(1)))
    );
    assert!(pending.handoff_events().any(|event| event.applied
        && matches!(&event.kind, HandoffEventKind::Delivered { car, .. } if *car == key(3, 1))));
    let before = pending.checkpoint();
    let mut substitute = attempt(CustodyOn::PhysicalDelivery, &[1]);
    substitute.attempt = HandoffAttemptId::new_checked(22);
    substitute.members[0].lineage = HandoffLineageId::new_checked(2_001);
    substitute.offered_at = Tick::new(15_001);
    substitute.acknowledged_at = Tick::new(15_002);
    assert!(matches!(
        compile_handoffs(&pending, &fixture.work, &fixture.yards, &[substitute]),
        Err(HandoffError::DuplicateCar(car)) if car == key(3, 1)
    ));
    assert_eq!(pending.checkpoint(), before);
    pending.run(100).unwrap();
    let transfers = pending.custody_transfers().collect::<Vec<_>>();
    assert_eq!(transfers.len(), 1);
    assert_eq!(transfers[0].attempt, HandoffAttemptId::new_checked(11));
    assert_eq!(transfers[0].lineage, HandoffLineageId::new_checked(1_001));
    assert_eq!(transfers[0].committed_by.t, Tick::new(16_000));
    eprintln!(
        "a held car cannot bypass pending documents through a new identity; the original agreement still qualifies normally"
    );
}

#[test]
fn early_reservation_for_a_later_visit_preserves_the_first_pickup_and_waits_for_new_delivery() {
    let fixture = Fixture::new();
    let first = attempt(CustodyOn::PhysicalDelivery, &[1]);
    let (script, mut options) = with_receiving_pickup(&fixture, fixture.options(&[first]));
    let mut first_visit = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
    first_visit.run(100).unwrap();
    assert_eq!(
        first_visit.roster().location(key(3, 1)),
        Some(CarLocation::Train(key(2, 2)))
    );
    let mut later_work = TerminalReplay::new(
        &first_visit,
        vec![TerminalSpec {
            yard: YardId::new(3),
            anchor: AnchorId::new(3),
            servers: 1,
        }],
        vec![TerminalJob {
            car: key(3, 1),
            train: key(2, 2),
            yard: YardId::new(3),
            duration: DurationMs::new(1_000),
        }],
    )
    .unwrap();
    later_work.run(100).unwrap();
    let completion = later_work.completion(key(3, 1), key(2, 2)).unwrap();
    assert_eq!(completion.arrival.committed_by.t, Tick::new(27_000));
    assert_eq!(completion.completed.t, Tick::new(28_000));
    let mut second = attempt(CustodyOn::DeliveryWithDocumentation, &[1]);
    second.attempt = HandoffAttemptId::new_checked(33);
    second.trigger.interchange = InterchangeId::new_checked(16);
    second.from = carrier(2);
    second.to = carrier(1);
    second.yard = YardId::new(3);
    second.cutoff = Tick::new(35_000);
    second.members[0].inbound = key(2, 2);
    second.members[0].lineage = HandoffLineageId::new_checked(3_001);
    second.members[0].documentation = vec![document(30_000, 1, 1)];
    second.members[0].received_at = Some(Tick::new(31_000));
    assert!(
        second.acknowledged_at < Tick::new(14_000),
        "the future receiving reservation intentionally precedes the first terminal pickup"
    );
    let later = compile_handoffs(
        &first_visit,
        &later_work,
        &[YardAnchorBinding {
            yard: YardId::new(3),
            anchor: AnchorId::new(3),
        }],
        &[second],
    )
    .unwrap();
    options.switches.extend_from_slice(later.switches());
    options.handoffs.extend_from_slice(later.handoffs());
    let mut whole = MovementReplay::with_options(script.clone(), options.clone()).unwrap();
    assert_eq!(whole.run(100).unwrap().pending, 0);
    let transfers = whole.custody_transfers().collect::<Vec<_>>();
    assert_eq!(transfers.len(), 2);
    assert_eq!(
        transfers[0],
        first_visit.custody_transfers().next().unwrap()
    );
    let returned = transfers[1];
    assert_eq!(returned.attempt, HandoffAttemptId::new_checked(33));
    assert_eq!(returned.from, carrier(2));
    assert_eq!(returned.to, carrier(1));
    assert_eq!(returned.arrival, completion.arrival);
    assert_eq!(returned.set_out_by.t, Tick::new(28_001));
    assert_eq!(returned.delivered_by.t, Tick::new(28_002));
    assert_eq!(returned.committed_by.t, Tick::new(30_000));
    assert_eq!(
        whole.roster().location(key(3, 1)),
        Some(CarLocation::External(carrier(1)))
    );
    for previous in first_visit.committed_switches() {
        assert!(
            whole.committed_switches().any(|actual| {
                actual.committed_by == previous.committed_by
                    && actual.at == previous.at
                    && actual.work == previous.work
            }),
            "a later reservation rewrote the prior setout or receiving pickup"
        );
    }
    assert_eq!(
        whole
            .handoff_events()
            .filter(|row| row.attempt == HandoffAttemptId::new_checked(11))
            .collect::<Vec<_>>(),
        first_visit.handoff_events().collect::<Vec<_>>()
    );
    assert_transport_unchanged(&first_visit, &whole);
    assert_all_prefixes(&script, &options, &whole);

    // Once that later visit has really arrived, the reservation must still
    // protect its held car from pickup by the delivering carrier before docs.
    let mut unauthorized = options;
    unauthorized.switches.push(ScheduledSwitch {
        at: Tick::new(29_000),
        work: SwitchWork {
            train: key(2, 2),
            after: Some(key(3, 3)),
            set_out: vec![],
            pick_up: vec![key(3, 1)],
            custodian: carrier(2),
        },
    });
    assert!(
        matches!(
            MovementReplay::with_options(script, unauthorized),
            Err(frr_kernel::movement::MovementError::Interchange(HandoffError::MissingDeclaration(car)))
                if car == key(3, 1)
        ),
        "a future reservation must become enforceable after its own actual arrival"
    );
    eprintln!(
        "early reservation for the second visit preserves first-visit custody and pickup, then gates only its own actual delivered car"
    );
}

#[test]
fn raw_switches_cannot_bypass_refused_or_already_transferred_carrier_custody() {
    let fixture = Fixture::new();
    let first = attempt(CustodyOn::PhysicalDelivery, &[1]);
    let mut refused = attempt(CustodyOn::PhysicalDelivery, &[2]);
    refused.attempt = HandoffAttemptId::new_checked(22);
    refused.offered_at = Tick::new(12_250);
    refused.acknowledged_at = Tick::new(12_400);
    let (mut script, mut options) =
        with_receiving_pickup(&fixture, fixture.options(&[first.clone(), refused]));
    // The second car is still external to carrier 1 after receiving-capacity
    // refusal. A receiver cannot use that custodian label to take it anyway.
    options.switches.push(ScheduledSwitch {
        at: Tick::new(14_500),
        work: SwitchWork {
            train: key(2, 2),
            after: Some(key(3, 1)),
            set_out: vec![],
            pick_up: vec![key(3, 2)],
            custodian: carrier(1),
        },
    });
    let receiver = &mut options.departures.as_mut().unwrap()[1];
    receiver.cars.push(key(3, 2));
    receiver.car_mass = Kg::new(900);
    receiver.car_length = Mm::new(3_000);
    script.runs[1].steps[0].clear = Tick::new(28_000);
    assert!(
        matches!(
            MovementReplay::with_options(script, options),
            Err(frr_kernel::movement::MovementError::Interchange(HandoffError::WrongCarrier(car)))
                if car == key(3, 2)
        ),
        "receiver used the sender's label to take a capacity-refused car"
    );

    let (script, mut options) = with_receiving_pickup(&fixture, fixture.options(&[first]));
    options.switches.push(ScheduledSwitch {
        at: Tick::new(28_000),
        work: SwitchWork {
            train: key(2, 2),
            after: Some(key(3, 3)),
            set_out: vec![key(3, 1)],
            pick_up: vec![],
            custodian: carrier(1),
        },
    });
    assert!(
        matches!(
            MovementReplay::with_options(script, options),
            Err(frr_kernel::movement::MovementError::Interchange(HandoffError::WrongCarrier(car)))
                if car == key(3, 1)
        ),
        "a receiving train relabeled custody in an ordinary terminal setout"
    );
    eprintln!(
        "raw pickups and later setouts must match both actual commercial operation and the admitted car's current custodian"
    );
}

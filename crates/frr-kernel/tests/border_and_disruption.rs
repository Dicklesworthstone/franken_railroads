//! BDX-0126. Assertions use authored times, keys and raw byte vectors.
#[path = "../../../fixtures/kernel/border_and_disruption.rs"]
mod fixture;

use fixture::{key, manifest, motion, train};
use frr_core::{
    ContentHash,
    key::{InfraChangeId, UnitId},
    service::{BorderCrossingId, BorderInputBody, CustomsDisposition},
};
use frr_crew::hos::{ExceptionKind, Jurisdiction};
use frr_kernel::{
    EventKey, KernelFault, Phase, Tick,
    passage::{
        Boundary, Disturbance, Effect, ExoEvent, Manifest, NodeRef, PassageReplay, PassageWorld,
        RailEvent, TrainEvent, TrainKey,
    },
    scheduler::{Payload, Request, Scheduler},
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn check_bytes(event: RailEvent, kind: u8, tag: u8, body: &[u8]) {
    let mut wanted = vec![kind, 0xb1, tag];
    wanted.extend(body);
    let actual = event.encode();
    eprintln!(
        "train_exo_each_tag {event:?} expected={wanted:02x?} observed={actual:02x?} first_byte={:?}",
        actual.iter().zip(&wanted).position(|(a, b)| a != b)
    );
    assert_eq!(actual, wanted);
    assert_eq!(event.kind(), kind);
    assert!(actual.len() <= 32);
    assert_eq!(RailEvent::decode(&wanted), Ok(event));
    for n in 0..wanted.len() {
        assert!(
            RailEvent::decode(&wanted[..n]).is_err(),
            "accepted length {n} for {event:?}"
        );
    }
    let mut altered = wanted.clone();
    altered.push(0);
    assert!(RailEvent::decode(&altered).is_err());
    for offset in 0..3 {
        let mut altered = wanted.clone();
        altered[offset] = 255;
        assert!(
            RailEvent::decode(&altered).is_err(),
            "unknown field {offset}"
        );
    }
}

#[test]
fn train_exo_each_tag() {
    use ExoEvent::*;
    use TrainEvent::*;
    for (serial, n, anchor) in [(0, 0u32, 0u128), ((1_u64 << 48) - 1, u32::MAX, u128::MAX)] {
        let train = train(serial);
        let unit = UnitId::new_checked(n);
        let crossing = BorderCrossingId::new(n);
        for (tag, event, field) in [
            (0, Depart { train }, vec![]),
            (1, EnterUnit { train, unit }, n.to_be_bytes().to_vec()),
            (2, ClearUnit { train, unit }, n.to_be_bytes().to_vec()),
            (3, BeginStop { train }, vec![]),
            (
                4,
                Arrive {
                    train,
                    at: NodeRef::new(anchor),
                },
                anchor.to_be_bytes().to_vec(),
            ),
            (
                5,
                BorderPassage { train, crossing },
                n.to_be_bytes().to_vec(),
            ),
        ] {
            let mut body = ((2u64 << 56) | serial).to_be_bytes().to_vec();
            body.extend(field);
            check_bytes(RailEvent::Train(event), 1, tag, &body);
        }
        check_bytes(
            RailEvent::Exogenous(Infra {
                change: InfraChangeId::new_checked(n),
            }),
            8,
            0,
            &n.to_be_bytes(),
        );
        check_bytes(
            RailEvent::Exogenous(Weather { cell: n }),
            8,
            1,
            &n.to_be_bytes(),
        );
        check_bytes(
            RailEvent::Exogenous(MarkOff {
                employee: key(8, serial),
            }),
            8,
            2,
            &((8u64 << 56) | serial).to_be_bytes(),
        );
        check_bytes(
            RailEvent::Exogenous(Border { input: n }),
            8,
            4,
            &n.to_be_bytes(),
        );
    }
    use ExceptionKind::*;
    for (tag, class) in [
        WreckOrReliefTrain,
        Casualty,
        Accident,
        TrackObstruction,
        ActOfGod,
        Derailment,
        MajorEquipmentFailure,
        UnknownUnforeseeable,
        CaEmergencySituation,
        CaSafetyRisk,
    ]
    .into_iter()
    .enumerate()
    {
        check_bytes(
            RailEvent::Exogenous(Emergency { class }),
            8,
            3,
            &[tag as u8],
        );
    }
    assert!(RailEvent::decode(&[8, 0xb1, 3, 10]).is_err());
    assert!(TrainKey::try_from(key(3, 1)).is_err());
    let mut wire = RailEvent::Train(EnterUnit {
        train: train(1),
        unit: UnitId::new_checked(11),
    })
    .encode();
    wire[2] = 2;
    assert_eq!(
        RailEvent::decode(&wire).unwrap(),
        RailEvent::Train(ClearUnit {
            train: train(1),
            unit: UnitId::new_checked(11)
        })
    );
    wire[14] = 12;
    assert_eq!(
        RailEvent::decode(&wire).unwrap(),
        RailEvent::Train(ClearUnit {
            train: train(1),
            unit: UnitId::new_checked(12)
        })
    );
    wire[3] = 3;
    assert!(RailEvent::decode(&wire).is_err());
    wire[3] = 2;
    wire[4] = 1;
    assert!(RailEvent::decode(&wire).is_err());
    assert!(
        RailEvent::decode(
            &RailEvent::Exogenous(MarkOff {
                employee: key(2, 1)
            })
            .encode()
        )
        .is_err()
    );
    // Original tag-1 rear clearance is not a BDX-0126 event.
    assert!(RailEvent::decode(&[1, 2, 0, 0, 0, 0, 0, 0, 0, 1]).is_err());
}

fn finish(world: &PassageWorld) -> PassageReplay<'_> {
    let mut replay = world.start().unwrap();
    while replay.step().unwrap().is_some() {}
    replay
}

fn boundaries(replay: &PassageReplay<'_>) -> Vec<(EventKey, Boundary)> {
    replay
        .effects()
        .unwrap()
        .into_iter()
        .filter_map(|(k, e)| match e {
            Effect::Passage(b) => Some((k, *b)),
            _ => None,
        })
        .collect()
}

fn check_partition(replay: &PassageReplay<'_>, relief: bool, case: &str) {
    let journal = replay.journal(train(1)).unwrap().unwrap();
    let mut facts = journal.closed.clone();
    facts.push(journal.open.facts);
    let observed: Vec<_> = facts
        .iter()
        .map(|f| {
            (
                f.employee.serial(),
                f.from.get(),
                f.to.get(),
                f.jurisdiction,
            )
        })
        .collect();
    let expected = vec![
        (1, 20, 65, Jurisdiction::Us),
        (if relief { 2 } else { 1 }, 65, 90, Jurisdiction::Ca),
    ];
    eprintln!(
        "{case} expected={expected:?} observed={observed:?} first_interval={:?}",
        observed.iter().zip(&expected).position(|(a, b)| a != b)
    );
    assert_eq!(observed, expected, "employee, start, end or jurisdiction");
    assert_eq!(facts[0].to, facts[1].from);
    assert_eq!(
        facts
            .iter()
            .map(|f| f.to.get() - f.from.get())
            .collect::<Vec<_>>(),
        [45, 25]
    );
    assert!(facts.iter().all(|f| f.release.is_none()));
    assert_eq!(facts[0].tour.0, 1);
    assert_eq!(facts[1].tour.0, if relief { 7 } else { 1 });
    let b = boundaries(replay);
    assert_eq!(b.len(), 1, "physical boundary count");
    let (key, boundary) = &b[0];
    assert_eq!(
        (key.t.get(), key.round, key.phase),
        (65, 1, Phase::Movement)
    );
    assert_eq!(boundary.arrival.round, 0);
    assert!(boundary.arrival < *key);
    let split = boundary.partition.unwrap();
    assert_eq!(split.closed, facts[0]);
    assert_eq!(split.opened.opened_by, *key);
    assert_eq!(split.opened.facts.to, Tick::new(65));
    assert_eq!(journal.open.opened_by, *key);
}

#[test]
fn passage_is_physical() {
    let replay = motion(94, false);
    for paperwork in [Some(40), None, Some(65), Some(67)] {
        let mut m = manifest(&replay, false, paperwork, true);
        if paperwork.is_some() {
            let retry = m
                .deliveries
                .iter()
                .find(|d| matches!(d.event, ExoEvent::Border { input: 0 }))
                .copied()
                .unwrap();
            m.deliveries.push(retry);
        }
        let world = PassageWorld::bind(&replay, m).unwrap();
        let done = finish(&world);
        check_partition(&done, false, "passage_is_physical");
        let visits = boundaries(&done);
        let v = world.visit(visits[0].1.physical).unwrap();
        assert_eq!(v.physical.t, Tick::new(65));
        assert_eq!(
            (
                v.route.from.get(),
                v.route.to.get(),
                v.route.crossing.get(),
                v.step
            ),
            (1, 2, 23, 0)
        );
        let obs = done.observations().unwrap();
        assert!(obs.windows(2).all(|w| w[0].0 < w[1].0));
        let docs: Vec<_> = obs
            .iter()
            .filter_map(|(k, e)| match e {
                RailEvent::Exogenous(ExoEvent::Border { input }) => {
                    match &world.document(*input).unwrap().body {
                        BorderInputBody::Disposition { kind, .. } => {
                            Some((k.t.get(), kind.clone()))
                        }
                        _ => panic!("wrong document"),
                    }
                }
                _ => None,
            })
            .collect();
        if let Some(at) = paperwork {
            assert_eq!(
                docs,
                [
                    (at, CustomsDisposition::Released),
                    (70, CustomsDisposition::Held)
                ]
            );
        } else {
            assert!(docs.is_empty());
        }
        assert!(obs.iter().any(|(k, e)| k.t.get() == 68
            && matches!(e,RailEvent::Train(TrainEvent::ClearUnit{unit,..}) if unit.get()==11)));
        assert_eq!(done.checkpoint(), finish(&world).checkpoint());
    }
    let before = motion(64, false);
    let world = PassageWorld::bind(&before, manifest(&before, false, Some(40), true)).unwrap();
    assert!(
        boundaries(&finish(&world)).is_empty(),
        "paperwork and planned motion cannot prove passage"
    );
    // Even a correctly scoped arrival report is only an external input.
    // All three cars exist, but only one departed on train 1.
    let mut notice = manifest(&before, false, Some(40), false);
    let arrival = |train, car| BorderInputBody::PhysicalArrival {
        crossing: BorderCrossingId::new(23),
        train: key(2, train),
        cars: vec![key(3, car)],
    };
    notice.border[0].body = arrival(1, 1);
    let early = PassageWorld::bind(&before, notice.clone()).unwrap();
    let done = finish(&early);
    assert!(done.observations().unwrap().iter().any(|(k, event)| {
        k.t == Tick::new(40)
            && matches!(event, RailEvent::Exogenous(ExoEvent::Border { input })
            if early.document(*input).unwrap().body == arrival(1, 1))
    }));
    assert!(boundaries(&done).is_empty());
    assert!(done.journal(train(1)).unwrap().unwrap().closed.is_empty());
    notice.border[0].body = arrival(1, 2);
    assert_eq!(
        PassageWorld::bind(&before, notice.clone()).unwrap_err(),
        KernelFault::InvalidInput("foreign arrival car")
    );
    notice.border[0].body = arrival(2, 2);
    assert_eq!(
        PassageWorld::bind(&before, notice).unwrap_err(),
        KernelFault::InvalidInput("foreign border arrival")
    );
    let twice = motion(125, true);
    let world = PassageWorld::bind(&twice, manifest(&twice, false, Some(40), true)).unwrap();
    let visits = boundaries(&finish(&world));
    assert_eq!(
        visits
            .iter()
            .map(|(k, b)| (k.t.get(), b.step, b.crossing.get()))
            .collect::<Vec<_>>(),
        [(65, 0, 23), (120, 3, 23)]
    );
    assert_ne!(visits[0].1.physical, visits[1].1.physical);
    assert!(
        visits[1].1.partition.is_none(),
        "past this crew's observed duty"
    );
}

#[test]
fn duty_change_partition() {
    let replay = motion(94, false);
    for relief in [false, true] {
        let m = manifest(&replay, relief, Some(40), false);
        let prior = m.duties[0].prior.clone();
        let world = PassageWorld::bind(&replay, m).unwrap();
        let done = finish(&world);
        check_partition(&done, relief, "duty_change_partition");
        let journal = done.journal(train(1)).unwrap().unwrap();
        assert_eq!(journal.prior, prior, "prior rest and service");
        assert_eq!(journal.open.facts.activity, journal.closed[0].activity);
        assert_eq!(
            journal.open.facts.employee,
            key(8, if relief { 2 } else { 1 })
        );
    }
    let mut m = manifest(&replay, true, None, false);
    m.duties[0].reliefs[0].incoming.from = Tick::new(66);
    assert_eq!(
        PassageWorld::bind(&replay, m).unwrap_err(),
        KernelFault::InvalidInput("relief at wrong passage")
    );
    let mut m = manifest(&replay, true, None, false);
    m.duties[0].reliefs[0].incoming.employee = key(8, 1);
    assert_eq!(
        PassageWorld::bind(&replay, m).unwrap_err(),
        KernelFault::InvalidInput("relief at wrong passage")
    );
    let mut m = manifest(&replay, true, None, false);
    m.duties[0].prior[1].from = Tick::new(-11);
    assert_eq!(
        PassageWorld::bind(&replay, m).unwrap_err(),
        KernelFault::InvalidInput("overlapping employee activity")
    );
}

#[test]
fn relief_history_commits_with_the_physical_handoff() {
    let motion = motion(94, false);
    let m = manifest(&motion, true, Some(40), true);
    let prior = &m.duties[0].prior;
    assert_eq!(prior.len(), 3);
    assert_eq!(
        (prior[2].employee, prior[2].from.get(), prior[2].to.get()),
        (key(8, 2), 45, 65),
    );
    let world = PassageWorld::bind(&motion, m.clone()).expect("relief prior ends at its own start");
    let mut run = world.start().unwrap();
    let train = train(1);
    let handoff = loop {
        let (key, event) = run.next_event().expect("physical passage");
        if let Some(journal) = run.journal(train).unwrap() {
            assert_eq!(journal.prior, prior[..2], "early relief history at {key:?}");
            assert_eq!(journal.open.facts.employee, prior[0].employee);
        }
        if matches!(event, RailEvent::Train(TrainEvent::BorderPassage { .. })) {
            break key;
        }
        run.step().unwrap();
    };
    let cut = run.checkpoint();
    let deny = KernelFault::InvalidInput("reject staged handoff");
    assert_eq!(
        run.step_checked(|_, txn| {
            assert_eq!(txn.usage().len(), 1);
            Err(deny.clone())
        }),
        Err(deny)
    );
    assert_eq!(run.checkpoint(), cut);
    assert_eq!(run.journal(train).unwrap().unwrap().prior, prior[..2]);
    let mut resumed = world.restore(cut.bytes(), cut.digest()).unwrap();
    for replay in [&mut run, &mut resumed] {
        assert_eq!(replay.step().unwrap(), Some(handoff));
        let journal = replay.journal(train).unwrap().unwrap();
        assert_eq!(&journal.prior, prior);
        assert_eq!(journal.closed[0].to, prior[2].to);
        assert_eq!(journal.open.facts.from, prior[2].to);
        assert_eq!(journal.open.facts.employee, prior[2].employee);
        while replay.step().unwrap().is_some() {}
        assert_eq!(&replay.journal(train).unwrap().unwrap().prior, prior);
    }
    assert_eq!(run.checkpoint(), resumed.checkpoint());
    for (employee, until) in [(1, 65), (2, 66), (3, 65)] {
        let mut bad = m.clone();
        bad.duties[0].prior[2].employee = key(8, employee);
        bad.duties[0].prior[2].to = Tick::new(until);
        assert_eq!(
            PassageWorld::bind(&motion, bad).unwrap_err(),
            KernelFault::InvalidInput("unrelated or future duty history"),
            "employee {employee}, history to {until}",
        );
    }
    eprintln!("relief history [45,65) committed exactly at {handoff:?}, veto and restart checked");
}

#[test]
fn typed_disturbance_dispatch() {
    let replay = motion(94, false);
    let m = manifest(&replay, false, None, true);
    let world = PassageWorld::bind(&replay, m.clone()).unwrap();
    let mut machine = world.start().unwrap();
    assert!(machine.holds(train(2)).unwrap().is_empty());
    while machine
        .next_event()
        .is_some_and(|(key, _)| key.t.get() < 60)
    {
        machine.step().unwrap();
    }
    let first = machine.step().unwrap().unwrap();
    assert_eq!((first.phase, first.target), (Phase::Exogenous, key(2, 2)));
    assert_eq!(machine.holds(train(2)).unwrap().len(), 1);
    assert!(machine.holds(train(3)).unwrap().is_empty());
    let second = machine.step().unwrap().unwrap();
    assert_eq!((second.phase, second.target), (Phase::Exogenous, key(2, 3)));
    let infra = machine.holds(train(2)).unwrap()[0];
    let emergency = machine.holds(train(3)).unwrap()[0];
    assert!(
        matches!(infra,Disturbance::Infrastructure{change,unit,source}
        if unit.get()==13 && change.get()==91 && source.key()==first)
    );
    assert!(
        matches!(emergency,Disturbance::Emergency{class:ExceptionKind::Derailment,source}
        if source.key()==second)
    );
    while machine.step().unwrap().is_some() {}
    let effects = machine.effects().unwrap();
    eprintln!(
        "typed_disturbance_dispatch expected=[infra 2, emergency 3, stop 2, stop 3, passage 1] observed={effects:?}"
    );
    assert_eq!(effects.len(), 5);
    assert_eq!(effects[0], (first, Effect::Held(infra)));
    assert_eq!(effects[1], (second, Effect::Held(emergency)));
    for (i, cause) in [(2, infra), (3, emergency)] {
        let (stop, effect) = &effects[i];
        assert_eq!(*effect, Effect::StopBegan(cause));
        let source = cause.source().key();
        assert_eq!(
            (stop.t, stop.target, stop.phase),
            (source.t, source.target, Phase::Movement)
        );
        assert!(source < *stop);
    }
    assert!(machine.holds(train(1)).unwrap().is_empty());
    let control = PassageWorld::bind(&replay, manifest(&replay, false, None, false)).unwrap();
    let control = finish(&control);
    assert!(
        control
            .observations()
            .unwrap()
            .iter()
            .any(|(_, e)| matches!(e, RailEvent::Exogenous(ExoEvent::MarkOff { .. })))
    );
    assert_eq!(
        control.effects().unwrap().len(),
        1,
        "mark-off must not trigger a stop"
    );
    let mut bad = m.clone();
    bad.deliveries
        .iter_mut()
        .find(|d| matches!(d.event, ExoEvent::Infra { .. }))
        .unwrap()
        .target = key(2, 3);
    assert_eq!(
        PassageWorld::bind(&replay, bad).unwrap_err(),
        KernelFault::InvalidInput("wrong external target or delivery")
    );
    let continuation = motion(136, false);
    assert_eq!(
        PassageWorld::bind(&continuation, m).unwrap_err(),
        KernelFault::InvalidInput("movement conflicts with stop")
    );
}

#[test]
fn payload_table_binding() {
    let replay = motion(94, false);
    let m = manifest(&replay, true, Some(40), true);
    let world = PassageWorld::bind(&replay, m.clone()).unwrap();
    let mut permuted = m.clone();
    permuted.border.reverse();
    permuted.weather_cells.reverse();
    permuted.deliveries.reverse();
    permuted.duties[0].prior.reverse();
    for d in &mut permuted.deliveries {
        if let ExoEvent::Border { input } = &mut d.event {
            *input = 1 - *input;
        }
    }
    let same = PassageWorld::bind(&replay, permuted).unwrap();
    assert_eq!(world.binding_bytes(), same.binding_bytes());
    assert_eq!(finish(&world).checkpoint(), finish(&same).checkpoint());
    let initial = world.start().unwrap().checkpoint();
    let refused = |other: Manifest| {
        let changed = PassageWorld::bind(&replay, other).unwrap();
        eprintln!(
            "payload_table_binding expected identity change from {} observed {}",
            world.config().identity(),
            changed.config().identity()
        );
        assert_ne!(world.config().identity(), changed.config().identity());
        assert_eq!(
            changed.restore(initial.bytes(), initial.digest()).err(),
            Some(KernelFault::InvalidSnapshot(
                "replay configuration mismatch"
            ))
        );
    };
    let mut other = m.clone();
    other.crossings[0].crossing = BorderCrossingId::new(24);
    refused(other);
    let mut doc = m.clone();
    doc.border[0].anchor.version += 1;
    refused(doc);
    let mut wrong = m.clone();
    wrong.duties[0].reliefs[0].physical.target = key(2, 2);
    assert_eq!(
        PassageWorld::bind(&replay, wrong).unwrap_err(),
        KernelFault::InvalidInput("relief without committed passage")
    );
    let mut duplicate = m.clone();
    duplicate.crossings.push(duplicate.crossings[0]);
    assert_eq!(
        PassageWorld::bind(&replay, duplicate).unwrap_err(),
        KernelFault::InvalidInput("ambiguous crossing direction")
    );
    let mut bad = m.clone();
    bad.version += 1;
    assert_eq!(
        PassageWorld::bind(&replay, bad).unwrap_err(),
        KernelFault::InvalidInput("passage table version or scenario")
    );
    let mut bad = m;
    bad.deliveries[0].event = ExoEvent::Border { input: u32::MAX };
    assert_eq!(
        PassageWorld::bind(&replay, bad).unwrap_err(),
        KernelFault::InvalidInput("missing border input")
    );
}

fn invalid_child(world: &PassageWorld, cut: &frr_kernel::snapshot::Checkpoint) {
    let mut scheduler =
        Scheduler::<RailEvent>::restore(world.config().clone(), cut.bytes(), cut.digest()).unwrap();
    let (executing, event) = scheduler.next().unwrap();
    let event = *event;
    let result = scheduler.dispatch(
        |view, txn| {
            world.stage(view, txn)?;
            assert_eq!(txn.writes().count(), 1);
            assert_eq!(txn.observations(), [event.encode()]);
            assert!(matches!(
                serde_json::from_slice(&txn.usage()[0]).unwrap(),
                Effect::Passage(_)
            ));
            txn.schedule(Request {
                at: Tick::new(64),
                phase: Phase::Movement,
                target: executing.target,
                payload: event,
            });
            Ok(())
        },
        |_, _| panic!("backward child reached validation"),
    );
    assert!(
        matches!(result,Err(KernelFault::BackwardInsertion{at}) if at.t.get()==64 && at.origin==executing.target)
    );
    assert_eq!(
        scheduler.checkpoint(),
        *cut,
        "published a staged boundary before a rejected child"
    );
}

#[test]
fn payload_atomic_resume() {
    let motion = motion(94, false);
    let world = PassageWorld::bind(&motion, manifest(&motion, true, Some(40), true)).unwrap();
    const CHILD: &str = "FRR_PASSAGE_RESTORE_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let cuts: Vec<(ContentHash, Vec<u8>)> =
            serde_json::from_reader(std::io::stdin().lock()).unwrap();
        let reference = finish(&world);
        assert_eq!(cuts.len(), reference.observations().unwrap().len() + 1);
        for (index, (digest, bytes)) in cuts.into_iter().enumerate() {
            let mut resumed = world.restore(&bytes, digest).unwrap();
            assert_eq!(
                resumed.checkpoint().bytes(),
                bytes,
                "cut {index} re-encoding"
            );
            assert_eq!(resumed.observations().unwrap().len(), index);
            while resumed.step().unwrap().is_some() {}
            assert_eq!(
                resumed.observations().unwrap(),
                reference.observations().unwrap(),
                "cut {index} event keys"
            );
            assert_eq!(
                resumed.effects().unwrap(),
                reference.effects().unwrap(),
                "cut {index} usage"
            );
            assert_eq!(resumed.trace(), reference.trace(), "cut {index} trace");
            assert_eq!(
                resumed.checkpoint(),
                reference.checkpoint(),
                "cut {index} full state"
            );
        }
        eprintln!(
            "PASSAGE_RESTORE_COMPLETE {}",
            reference.checkpoint().digest()
        );
        return;
    }
    let mut run = world.start().unwrap();
    let mut cuts = Vec::new();
    let mut staged = false;
    loop {
        let before = run.checkpoint();
        cuts.push((before.digest(), before.bytes().to_vec()));
        let Some((key, event)) = run.next_event() else {
            break;
        };
        if matches!(event, RailEvent::Train(TrainEvent::BorderPassage { .. })) {
            invalid_child(&world, &before);
            let fault = KernelFault::InvariantBreach { po: 19, at: key };
            let veto = run.step_checked(|_, txn| {
                assert_eq!(
                    (
                        txn.writes().count(),
                        txn.usage().len(),
                        txn.observations().len()
                    ),
                    (1, 1, 1)
                );
                staged = true;
                Err(fault.clone())
            });
            assert_eq!(veto, Err(fault));
            assert_eq!(run.checkpoint(), before);
        }
        assert_eq!(run.step().unwrap(), Some(key));
    }
    assert!(staged);
    let legacy = motion.checkpoint();
    assert_eq!(
        world.restore(legacy.bytes(), legacy.digest()).err(),
        Some(KernelFault::InvalidSnapshot(
            "replay configuration mismatch"
        ))
    );
    // Change a valid document reference in a queued input and recompute
    // the outer checksum. Structural decoding succeeds, prefix replay fails.
    let mut forged = cuts[0].1.clone();
    let needle = RailEvent::Exogenous(ExoEvent::Border { input: 0 }).encode();
    let offset = forged
        .windows(needle.len())
        .position(|b| b == needle)
        .unwrap();
    forged[offset + needle.len() - 1] = 1;
    assert_eq!(
        world.restore(&forged, ContentHash::hash(&forged)).err(),
        Some(KernelFault::InvalidSnapshot("unreachable passage prefix"))
    );
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "payload_atomic_resume", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input
        .write_all(&serde_json::to_vec(&cuts).unwrap())
        .unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    let expected = format!("PASSAGE_RESTORE_COMPLETE {}", run.checkpoint().digest());
    eprintln!(
        "payload_atomic_resume cuts={} expected={expected} observed={log}",
        cuts.len()
    );
    assert!(
        output.status.success() && log.contains(&expected),
        "child status {:?} stdout {}",
        output.status,
        String::from_utf8_lossy(&output.stdout)
    );
}

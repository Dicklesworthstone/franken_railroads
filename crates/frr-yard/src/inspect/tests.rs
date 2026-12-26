#![cfg(test)]
use super::*;
use crate::fixture::test_support::*;

#[test]
fn draws_by_visit_ordinal() {
    let mut yard = state(hump());
    let mut inputs = Inputs::default();
    let t = inputs.add(&mut yard, 39, &[(521, 21_000)]);
    let permit = inputs.reserve(&mut yard, t, track(1), 89);
    let run = |visit: u32, tick: i64| {
        let mut restored = yard.clone();
        restored.visit_ordinals.insert(t, visit);
        let (after, out) = transition(&restored, &inputs, at(tick), &permit).unwrap();
        let YardObs::InspectionScheduled {
            start,
            finish,
            draw,
            ..
        } = out.obs[1]
        else {
            panic!("missing service observation")
        };
        assert_eq!(draw.entity, t);
        assert_eq!(draw.ordinal, u64::from(visit));
        assert_eq!(after.visit_ordinals[&t], visit + 1);
        let ms = finish.get() - start.get();
        assert!((900_000..=1_800_000).contains(&ms));
        (draw, ms)
    };
    let a = run(7, 200);
    assert_eq!(a, run(7, 0));
    let b = run(8, 200);
    assert_ne!(a.1, b.1);
    assert_ne!(run(65_543, 0).0, a.0);
    let law = &yard.law;
    let stream = law.registry.resolve(a.0.stream).unwrap();
    assert!(!stream.exogenous());
    assert_eq!(stream.unit(), UsageUnit::YardInspection);
    assert_eq!(
        stream.quantiles(),
        Some(yard.layout.servers[law.pool].service.content())
    );
    let mut other = hump();
    other.id = YardId::new(0x0001_0002);
    let other = state(other);
    assert_ne!(
        other.law.service(&other.layout, t, 7).unwrap().0,
        a.0,
        "yard high bits collapsed"
    );
    eprintln!("repeat and retimed visit 7: {a:?}. Next visit: {b:?}");
}

#[test]
fn finite_pool_queues_then_credits_each_car_once() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let first = inputs.add(&mut yard, 7, &[(121, 15_000)]);
    let second = inputs.add(&mut yard, 2, &[(100, 17_500), (99, 15_000)]);
    let one = inputs.reserve(&mut yard, first, track(1), 1001);
    let two = inputs.reserve(&mut yard, second, track(2), 1002);
    let (active, start) = transition(&yard, &inputs, at(0), &one).unwrap();
    let (waiting, out) = transition(&active, &inputs, at(7), &two).unwrap();
    assert!(out.schedule.is_empty());
    assert_eq!(
        waiting.queue(&Stage::AwaitInspect).unwrap().front(),
        Some(&QueueItem::Train(second))
    );
    assert_eq!(waiting.jobs.len(), 1);
    let (a, done1) = completion(&start);
    assert_eq!(a.t, Tick::new(900_000));
    let (serving, drained) = transition(&waiting, &inputs, a, &done1).unwrap();
    assert_eq!(
        transition(&waiting.clone(), &inputs, a, &done1).unwrap(),
        (serving.clone(), drained.clone())
    );
    assert!(serving.queue(&Stage::AwaitInspect).unwrap().is_empty());
    let (b, done2) = completion(&drained);
    assert_eq!(b.t, Tick::new(1_800_000));
    let (after, out) = transition(&serving, &inputs, b, &done2).unwrap();
    assert!(out.schedule.is_empty() && out.cars.is_empty() && after.jobs.is_empty());
    assert_eq!(
        after
            .queue(&Stage::AwaitSort)
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![QueueItem::Train(first), QueueItem::Train(second)]
    );
    for key in [car(100), car(99)] {
        let dwell = after.dwell(key).unwrap();
        assert!(dwell.balanced());
        assert_eq!(
            &dwell.stages[..],
            &[
                (Stage::AwaitInspect, Tick::new(899_993)),
                (Stage::InboundInspect, Tick::new(900_000))
            ]
        );
        assert_eq!(dwell.depart, b.t);
    }
    let (same, again) = transition(&after, &inputs, b, &done2).unwrap();
    assert_eq!(same, after);
    assert!(again.cars.is_empty() && again.schedule.is_empty() && again.state.writes.is_empty());
    assert!(matches!(&again.obs[..], [YardObs::AlreadyCommitted { .. }]));
    eprintln!(
        "one inspector, both service intervals 900000 ms. Second train waited 899993 ms. Restore and redelivery checked."
    );
}

#[test]
fn shift_reopens_without_resampling_or_overtaking() {
    let mut layout = hump();
    layout
        .servers
        .iter_mut()
        .find(|s| s.role == ServerRole::InboundInspect)
        .unwrap()
        .count_by_shift = [0, 1, 3];
    let mut yard = state(layout);
    let mut inputs = Inputs::default();
    let mut trains = Vec::new();
    for n in [8, 4, 5, 1] {
        let t = inputs.add(&mut yard, n, &[(10 + u64::from(n), 20_000)]);
        let ev = inputs.reserve(&mut yard, t, track(n), u64::from(n));
        let (next, out) = transition(&yard, &inputs, at(0), &ev).unwrap();
        assert!(out.schedule.is_empty());
        yard = next;
        trains.push(t);
    }
    let (one, start) = yard.change_shift(at(200), 1).unwrap();
    let (three, more) = one.change_shift(at(400), 2).unwrap();
    let order: Vec<_> = start
        .schedule
        .iter()
        .chain(&more.schedule)
        .map(|(_, _, _, ev)| match ev {
            YardEvent::InspectDone { train, .. } => *train,
            _ => panic!("unexpected event {ev:?}"),
        })
        .collect();
    assert_eq!(order, trains[..3]);
    assert_eq!(three.jobs.len(), 3);
    let (off, out) = three.change_shift(at(450), 0).unwrap();
    assert!(out.schedule.is_empty());
    let mut pending: Vec<_> = start.schedule.iter().chain(&more.schedule).collect();
    pending.sort_by_key(|(finish, _, _, _)| *finish);
    let mut after = off;
    for (n, (finish, phase, target, event)) in pending.iter().copied().enumerate() {
        let mut key = at(finish.get());
        key.target = *target;
        key.phase = *phase;
        let (next, out) = transition(&after, &inputs, key, event).unwrap();
        assert!(out.schedule.is_empty());
        assert_eq!(next.jobs.len(), 2 - n);
        assert_eq!(
            next.queue(&Stage::AwaitInspect).unwrap().front(),
            Some(&QueueItem::Train(trains[3]))
        );
        after = next;
    }
    let reopened = pending.last().unwrap().0.get() + 1;
    let (serving, last) = after.change_shift(at(reopened), 1).unwrap();
    let (tick, event) = completion(&last);
    let expected = serving.law.service(&serving.layout, trains[3], 0).unwrap();
    assert_eq!(
        u64::try_from(tick.t.get() - reopened).unwrap(),
        expected.1.get()
    );
    assert!(
        matches!(last.obs.as_slice(), [YardObs::InspectionScheduled {train, draw, ..}] if *train == trains[3] && *draw == expected.0)
    );
    let (drained, _) = transition(&serving, &inputs, tick, &event).unwrap();
    assert_eq!(drained.queue(&Stage::AwaitSort).unwrap().len(), 4);
    assert!(drained.jobs.is_empty());
    eprintln!("off, one, three, off: FIFO {trains:?}, staffed slots finish before leaving");
}

#[test]
fn unissued_early_and_overflowing_completions_cannot_advance_the_yard() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let t = inputs.add(&mut yard, 8, &[(455, 13_000)]);
    let permit = inputs.reserve(&mut yard, t, track(2), 67);
    assert_eq!(
        transition(&yard, &inputs, at(i64::MAX), &permit).unwrap_err(),
        YardFault::InvalidTiming
    );
    assert_eq!(yard.tracks[1].reserved_by, Some(grant(67)));
    let (active, out) = transition(&yard, &inputs, at(1), &permit).unwrap();
    let (finish, event) = completion(&out);
    assert_eq!(
        transition(&active, &inputs, at(900000), &event).unwrap_err(),
        YardFault::InvalidTiming
    );
    let YardEvent::InspectDone { done, .. } = event else {
        unreachable!()
    };
    for (train, token) in [
        (train(9), done),
        (
            t,
            JobToken {
                revision: done.revision + 1,
                ..done
            },
        ),
        (t, JobToken { step: 1, ..done }),
    ] {
        let ev = YardEvent::InspectDone { train, done: token };
        assert_eq!(
            transition(&active, &inputs, finish, &ev).unwrap_err(),
            YardFault::UnissuedToken { token }
        );
    }
    assert_eq!(active.jobs.len(), 1);
    assert!(active.dwell(car(455)).unwrap().stages.len() == 1);
    eprintln!("overflow, early completion, wrong train, never-issued revision and step refused");
}

#[test]
fn completion_needs_the_booked_server_and_same_physical_order() {
    let mut yard = state(flat());
    let mut inputs = Inputs::default();
    let t = inputs.add(&mut yard, 2, &[(51, 11_000), (71, 19_000)]);
    let permit = inputs.reserve(&mut yard, t, track(1), 67);
    let (active, work) = transition(&yard, &inputs, at(0), &permit).unwrap();
    let (when, done) = completion(&work);
    let mut broken = active.clone();
    broken.servers[active.law.pool].busy_until[0] = Tick::ZERO;
    assert_eq!(
        transition(&broken, &inputs, when, &done).unwrap_err(),
        YardFault::InvalidState
    );
    broken = active.clone();
    broken.tracks[0].cars.reverse();
    assert_eq!(
        transition(&broken, &inputs, when, &done).unwrap_err(),
        YardFault::InvalidConsist { train: t }
    );
    let (complete, _) = transition(&active, &inputs, when, &done).unwrap();
    assert!(complete.jobs.is_empty());
    assert_eq!(complete.dwell(car(51)).unwrap().depart, when.t);
    eprintln!("inspection credit requires the issued booking and original physical order");
}

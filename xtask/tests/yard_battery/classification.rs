//! BD-0101. Measure a push with no intervening decisions, then repeat it
//! from the same addressed visits with a booking, a lead outage, or both.
use super::steps::*;
use frr_yard::*;

pub const ARRIVAL: i64 = 540 * MIN;
pub const CLOSE: i64 = 590 * MIN;
pub const LEAVE: i64 = 600 * MIN;
pub const OUTAGE: i64 = 5_000;

/// Place the same physical pair on each fixture's first receiving track.
pub fn inspected(yard: &FixtureYard) -> (Desk, SortOrder) {
    receive(yard, &[(1, 20_000), (2, 22_000)])
}

fn receive(yard: &FixtureYard, cars: &[(u64, u64)]) -> (Desk, SortOrder) {
    let spec = &yard.spec;
    let mut d = Desk::new(spec.clone());
    let train = d.approach(1, cars);
    let receipt = d.receive(train, spec.receiving[0].id, ARRIVAL, 19);
    assert!(next(&receipt).0.t.get() <= ARRIVAL + 30 * MIN);
    d.advance(&receipt);
    let order = SortOrder {
        train,
        cut: CutId(key(5, 88)),
        lead: lead(1),
        from: if spec.kind == YardKind::Hump {
            TrackEnd::B
        } else {
            TrackEnd::A
        },
        overflow: Some((spec.bowl[1].id, TrackEnd::A)),
        observe: vec![],
    };
    (d, order)
}

pub fn push(d: &mut Desk, order: SortOrder, start: i64) -> YardOutputs {
    let event = d.state.plan_sort(order).unwrap();
    d.fire(at(start), event)
}

pub fn order_of(yard: &FixtureYard) -> [EntityKey; 2] {
    if yard.spec.kind == YardKind::Hump {
        [car(2), car(1)]
    } else {
        [car(1), car(2)]
    }
}

/// No observer, no decision boundary. Require a single completion with
/// both physical offsets, independently bounded by the fixture's clock.
pub fn offsets(yard: &FixtureYard) -> [i64; 2] {
    let (mut d, order) = inspected(yard);
    let bowl = yard.spec.bowl[0].id;
    d.assignments(vec![assignment(bowl.get(), 0, 2 * LEAVE)]);
    let start = 580 * MIN;
    let pending = push(&mut d, order, start);
    let (when, event) = next(&pending);
    assert!(matches!(&event, YardEvent::SortDone { placed, .. } if placed.len() == 2));
    assert!(d.slot(bowl).cars.is_empty());
    let done = d.fire(when, event);
    assert!(done.schedule.is_empty());
    let expected = order_of(yard);
    let mut offsets = [0; 2];
    for (i, k) in expected.iter().enumerate() {
        let modeled = done
            .obs
            .iter()
            .find_map(|o| match o {
                YardObs::Sorted {
                    car,
                    track,
                    modeled,
                    committed,
                } if car == k => {
                    assert_eq!((*track, *committed), (bowl, when));
                    Some(modeled.get())
                }
                _ => None,
            })
            .unwrap();
        offsets[i] = modeled - start;
    }
    assert_eq!(when.t.get(), start + offsets[1]);
    match yard.spec.kind {
        YardKind::Flat => assert_eq!(offsets, [MIN, 2 * MIN]),
        YardKind::Hump => {
            for service in [offsets[0], offsets[1] - offsets[0]] {
                assert!((12_000..=24_000).contains(&service));
            }
        }
        kind => panic!("unexpected yard fixture {kind:?}"),
    }
    offsets
}

pub struct Split {
    pub desk: Desk,
    pub pending: YardOutputs,
    pub first: EntityKey,
    pub last: EntityKey,
    pub bowl: TrackId,
    pub dest: TrackId,
    pub start: i64,
    pub times: [i64; 2],
    pub booking: Opportunity,
}

pub fn booked(yard: &FixtureYard, service: [i64; 2], start: i64, outage: bool) -> Split {
    booked_at(yard, service, at(start), outage)
}

pub fn booked_at(yard: &FixtureYard, service: [i64; 2], clock: EventKey, outage: bool) -> Split {
    let start = clock.t.get();
    let (mut desk, order) = inspected(yard);
    let bowl = yard.spec.bowl[0].id;
    let dest = yard.spec.departure[0].id;
    desk.assignments(vec![assignment(bowl.get(), 0, 2 * LEAVE)]);
    let [first, last] = order_of(yard);
    let booking = book(42, CLOSE, LEAVE);
    for k in [first, last] {
        desk.state
            .join_plan(k, Tick::new(start), Some(booking))
            .unwrap();
    }
    let mut times = service.map(|ms| start + ms);
    if outage {
        // Two notices, one interruption of the second placement.
        for (a, b) in [(-1_000, 2_000), (1_000, 4_000)] {
            assert!(times[0] < CLOSE + a && CLOSE + b < times[1]);
            desk.state
                .add_outage(LeadOutage {
                    lead: lead(1),
                    from: Tick::new(CLOSE + a),
                    to: Tick::new(CLOSE + b),
                })
                .unwrap();
        }
        times[1] += OUTAGE;
    }
    let event = desk.state.plan_sort(order).unwrap();
    let pending = desk.fire(clock, event);
    Split {
        desk,
        pending,
        first,
        last,
        bowl,
        dest,
        start,
        times,
        booking,
    }
}

pub fn across(yard: &FixtureYard, outage: bool) -> Split {
    let service = offsets(yard);
    booked(yard, service, CLOSE - (service[0] + service[1]) / 2, outage)
}

impl Split {
    pub fn commit(&mut self, i: usize, seq: u64) -> EventKey {
        let mut when = next(&self.pending).0;
        when.oseq = seq;
        self.commit_at(i, when)
    }

    pub fn commit_at(&mut self, i: usize, when: EventKey) -> EventKey {
        let (issued, event) = next(&self.pending);
        assert_eq!(
            (when.t, when.phase, when.target),
            (issued.t, issued.phase, issued.target)
        );
        let k = [self.first, self.last][i];
        assert_eq!(
            when.t,
            Tick::new(self.times[i]),
            "placement {i} has to be usable at its modeled time"
        );
        assert!(matches!(
            (i, &event),
            (0, YardEvent::SubcutDone { .. }) | (1, YardEvent::SortDone { .. })
        ));
        let done = self.desk.fire(when, event);
        assert_eq!(done.cars.as_slice(), [(k, CarMove::ToTrack(self.bowl))]);
        assert!(done.obs.contains(&YardObs::Sorted {
            car: k,
            track: self.bowl,
            modeled: when.t,
            committed: when
        }));
        assert!(self.desk.slot(self.bowl).cars.contains(&k));
        assert!(!self.desk.slot(track(1)).cars.contains(&k));
        self.pending = done;
        when
    }

    pub fn close(&mut self, seq: u64) -> EventKey {
        let mut when = at(CLOSE);
        when.oseq = seq;
        self.close_at(when)
    }

    pub fn close_at(&mut self, when: EventKey) -> EventKey {
        assert_eq!((when.t, when.phase), (self.booking.cutoff, Phase::Yard));
        let row = self.booking.boarding;
        let out = self.desk.fire(when, row.close());
        assert!(out.obs.contains(&YardObs::BoardingClosed {
            outbound: row.outbound,
            stop: row.stop,
            block: row.block,
        }));
        assert_eq!(self.desk.state.boarding_closed_at(row), Some(when));
        when
    }

    pub fn verify_split(&self, first: EventKey) {
        let row = self.booking.boarding;
        let d = &self.desk;
        assert_eq!(d.state.attempts(self.first)[0].ready, Some(first));
        assert!(d.state.can_board(self.first, row));
        assert!(!d.state.can_board(self.last, row));
        assert!(d.state.attempts(self.last)[0].missed);
        assert!(d.state.attempts(self.last)[0].left.is_none());
    }
}

/// A physical pull, air test and departure are required to credit a connection.
pub fn connection(yard: &FixtureYard, outage: bool) {
    let mut x = across(yard, outage);
    let row = x.booking.boarding;
    let credits = x.desk.state.work_credits().len();
    assert!(x.times[0] < CLOSE && CLOSE < x.times[1]);
    assert!(!x.desk.state.can_board(x.first, row));
    let early = x.commit(0, 1);
    assert_eq!(x.desk.slot(track(1)).cars, [x.last]);
    assert_eq!(x.desk.slot(x.bowl).cars, [x.first]);
    assert!(x.desk.state.can_board(x.first, row));
    assert!(!x.desk.state.can_board(x.last, row));
    let hump = yard.spec.kind == YardKind::Hump;
    let end = if hump { TrackEnd::B } else { TrackEnd::A };
    let order = x.desk.pull_order(vec![x.first], x.dest.get(), end, 42);
    let begin = at(early.t.get() + 1);
    let before = x.desk.state.clone();
    let planned = x.desk.state.plan_pull(&x.desk.inputs, begin, order.clone());
    let moving = if hump {
        assert!(x.desk.state.lead_available(lead(2), begin.t));
        let work = x.desk.fire(begin, planned.unwrap());
        assert!(x.desk.slot(x.bowl).cars.is_empty());
        Some(work)
    } else {
        assert_eq!(planned, Err(YardFault::LeadUnavailable(lead(1))));
        assert_eq!(before, x.desk.state);
        None
    };
    x.close(1);
    x.verify_split(early);
    if outage {
        assert!(!x.desk.state.lead_in_service(lead(1), Tick::new(CLOSE)));
        assert!(
            x.desk
                .state
                .lead_in_service(lead(1), Tick::new(CLOSE + 4_000))
        );
    }
    let late = x.commit(1, 1);
    assert!(x.pending.schedule.is_empty());
    x.verify_split(early);
    let earned = &x.desk.state.work_credits()[credits..];
    assert_eq!(earned.len(), 2);
    assert_eq!(
        earned.iter().map(|w| w.service.get()).sum::<u64>(),
        (late.t.get() - x.start - if outage { OUTAGE } else { 0 }) as u64
    );
    let moving = moving.unwrap_or_else(|| {
        // With one lead the push had to finish. Its last car now obstructs
        // the A end. Stage it before using the still-reserved destination.
        let stage = yard.spec.bowl[1].id;
        let rehandle = x
            .desk
            .pull_order(vec![x.last], stage.get(), TrackEnd::A, 99);
        let open = at(x.desk.pull(rehandle, late.t.get() + 1) + 1);
        let ev = x.desk.state.plan_pull(&x.desk.inputs, open, order).unwrap();
        x.desk.fire(open, ev)
    });
    let finish = next(&moving).0.t.get();
    assert!(finish > late.t.get());
    x.desk.advance(&moving);
    assert_eq!(x.desk.slot(x.dest).cars, [x.first]);
    let visits = x.desk.depart(42, x.dest.get(), finish.max(LEAVE) + 1);
    assert_eq!(visits.len(), 1);
    assert_eq!(visits[0].dwell.car, x.first);
    let attempt = &visits[0].attempts[0];
    assert_eq!(attempt.opportunity, x.booking);
    assert_eq!(attempt.ready, Some(early));
    assert!(!attempt.missed && attempt.left.is_some());
    assert!(x.desk.state.attempts(x.last)[0].missed);
    eprintln!(
        "{} outage={outage} first={early:?} close={CLOSE} last={late:?} actual departure={:?}",
        yard.name, attempt.left
    );
}

/// Compare the committed moves with the original half-open assignment rows.
/// A car outside its dated slot needs its own matching signal, including the
/// rule and the independently expected reason for taking the spill track.
fn accounts_for(
    plan: &[BlockTrackAssignment],
    trace: &[YardObs],
    moves: &[(EntityKey, CarMove)],
    spill: TrackId,
    expected: Option<(EntityKey, OverflowCause)>,
) -> bool {
    let mut matched = Vec::new();
    let mut signals = Vec::new();
    for obs in trace {
        match obs {
            YardObs::Sorted {
                car,
                track,
                modeled,
                committed,
            } => {
                if *modeled > committed.t {
                    return false;
                }
                let assigned = plan.iter().find(|a| {
                    a.purpose == AssignmentPurpose::Classify
                        && a.block == block()
                        && a.from() <= *modeled
                        && *modeled < a.to()
                });
                if assigned.map(|a| a.track) != Some(*track)
                    && !(*track == spill && expected.is_some_and(|(k, _)| k == *car))
                {
                    return false;
                }
                matched.push((*car, CarMove::ToTrack(*track)));
            }
            YardObs::Overflowed { .. } => signals.push(obs.clone()),
            _ => {}
        }
    }
    let needed: Vec<_> = expected
        .into_iter()
        .map(|(car, cause)| YardObs::Overflowed {
            car,
            to: spill,
            rule: OverflowRule::MultiStage,
            cause,
        })
        .collect();
    matched == moves && signals == needed
}

pub fn assignment_trace(yard: &FixtureYard) {
    let spec = &yard.spec;
    let main = spec.bowl[0].id;
    let spare = spec.bowl[1].id;
    let spill = spec.bowl[2].id;
    let start = 580 * MIN;
    let boundary = start + offsets(yard)[1];
    let [first, last] = order_of(yard);
    // A nominal Assemble row overlaps both windows. It never authorizes
    // classification, even on its own track.
    let mut other = assignment(spec.bowl[3].id.get(), 0, 2 * LEAVE);
    other.purpose = AssignmentPurpose::Assemble;
    let plan = vec![
        assignment(main.get(), 0, boundary),
        assignment(spare.get(), boundary, 2 * LEAVE),
        other,
    ];
    let (mut desk, order) = inspected(yard);
    desk.assignments(plan.clone());
    let initial = push(&mut desk, order, start);
    let one = desk.advance(&initial);
    assert_eq!(one.cars.as_slice(), [(first, CarMove::ToTrack(main))]);
    assert_eq!(next(&one).0.t.get(), boundary);
    let two = desk.advance(&one);
    assert_eq!(two.cars.as_slice(), [(last, CarMove::ToTrack(spare))]);
    assert!(two.schedule.is_empty());
    let mut trace = one.obs.to_vec();
    trace.extend(two.obs);
    let mut moves = one.cars.to_vec();
    moves.extend(two.cars);
    assert!(accounts_for(&plan, &trace, &moves, spill, None));
    let mut wrong = trace.clone();
    for obs in &mut wrong {
        if let YardObs::Sorted { track, .. } = obs {
            *track = plan[2].track;
        }
    }
    assert!(!accounts_for(&plan, &wrong, &moves, spill, None));

    for cause in [
        OverflowCause::Unassigned,
        OverflowCause::Reserved(main),
        OverflowCause::InsufficientLength(main),
    ] {
        let mut cars = vec![(1, 20_000)];
        let mut plan = vec![assignment(main.get(), 0, 2 * LEAVE)];
        if cause == OverflowCause::Unassigned {
            plan.clear();
        } else if cause == OverflowCause::InsufficientLength(main) {
            // Fill the track to one mm below capacity. A normal-sized car
            // is next, no template edits or invented pre-existing inventory.
            let n = spec.bowl[0].clear_mm / 20_000 + 1;
            cars = (1..=n).map(|k| (k, 20_000)).collect();
            cars[1].1 -= 1;
        }
        let n = cars.len();
        let spilled = if spec.kind == YardKind::Hump {
            car(1)
        } else {
            car(n as u64)
        };
        let (mut d, mut order) = receive(yard, &cars);
        order.overflow = Some((spill, TrackEnd::A));
        d.assignments(plan.clone());
        if cause == OverflowCause::Reserved(main) {
            d.reserve(key(2, 74), main, 55);
        }
        let pending = push(&mut d, order, start);
        let done = d.advance(&pending);
        let mut trace = done.obs.to_vec();
        assert_eq!(done.cars.len(), n);
        assert_eq!(d.slot(spill).cars, [spilled]);
        assert_eq!(d.slot(main).cars.len(), n - 1);
        let required = Some((spilled, cause));
        assert!(
            !accounts_for(&plan, &trace, &done.cars, spill, required),
            "lost cause accepted"
        );
        for (i, (when, phase, target, event)) in done.schedule.iter().enumerate() {
            let k = EventKey {
                phase: *phase,
                target: *target,
                oseq: i as u64 + 2,
                ..at(when.get())
            };
            let signal = d.fire(k, event.clone());
            assert!(signal.cars.is_empty() && signal.schedule.is_empty());
            assert_eq!(
                transition(&d.state, &d.inputs, k, event),
                Err(YardFault::InvalidState)
            );
            trace.extend(signal.obs);
        }
        if cause == OverflowCause::InsufficientLength(main) {
            assert_eq!(d.slot(main).used_mm + 1, spec.bowl[0].clear_mm);
            assert!(trace.contains(&YardObs::TrackFull { track: main }));
        }
        assert!(
            accounts_for(&plan, &trace, &done.cars, spill, required),
            "{trace:?}"
        );
        eprintln!(
            "{} {n} car placements checked, {spilled:?} overflowed to {spill:?} with {cause:?}",
            yard.name
        );
    }
}

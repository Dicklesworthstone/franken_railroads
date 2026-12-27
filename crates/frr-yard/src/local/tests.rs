#![cfg(test)]
use super::*;
use crate::fixture::test_support::{operations::*, *};
use frr_core::{
    key::EntityKindRegistry,
    service::{
        AssignmentId, DemurrageRuleId, DemurrageRuleRef, EvidenceId, ServiceDays, ServiceSymbol,
    },
};

pub(crate) fn customer() -> ShipperSiteId {
    ShipperSiteId::new_checked(4)
}
pub(crate) fn slot(n: u32) -> ServiceWindowId {
    ServiceWindowId::new(n)
}
pub(crate) fn plan(id: u64) -> LocalWorkPlanId {
    LocalWorkPlanId(100 + id)
}
pub(crate) fn week(ms: i64) -> WeekTime {
    WeekTime::new(u32::try_from(ms).unwrap()).unwrap()
}
fn at_bowl(n: u64) -> (YardState, Inputs) {
    let cars: Vec<_> = (1..=n).map(|i| (i, 20_000)).collect();
    let (yard, input) = inspected(layout(false), &cars, vec![dated(3, 0, 2 * DEPART)]);
    let (yard, out) = begin(yard, &input, order());
    let (yard, out) = advance(&yard, &input, &out);
    assert!(out.schedule.is_empty());
    (yard, input)
}

pub(crate) fn job_and_service(id: u64, max: u16, cap: u64) -> (YardJob, LocalService) {
    let assignment = AssignmentRef {
        id: AssignmentId::new(17),
        version: 2,
    };
    let engine =
        EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(7).unwrap(), 88)
            .unwrap();
    let job = YardJob {
        id: JobId(id),
        kind: JobKind::Industry,
        engine,
        assignment,
        shift: ShiftSpec {
            shift: 0,
            start: week(0),
            len: Tick::new(DAY),
            days: 1,
        },
        leads: vec![lead(1)],
    };
    let stop = IndustryStop {
        customer: customer(),
        tracks: vec![track(20), track(21)],
        capacity_mm: cap,
        window: (week(0), week(DAY)),
        switch_time: table(15_000),
    };
    let service = LocalService {
        symbol: ServiceSymbol::new(17),
        home: YardId::new(1),
        days: ServiceDays::new(1).unwrap(),
        on_duty: week(0),
        stops: vec![stop],
        max_cars: max,
        assignment,
    };
    (job, service)
}

pub(crate) fn prepare(
    yard: &mut YardState,
    input: &mut Inputs,
    id: u64,
    t: i64,
    max: u16,
    cap: u64,
) -> YardEvent {
    let (job, service) = job_and_service(id, max, cap);
    input.plans.insert(job.id, plan(id));
    yard.prepare_local(plan(id), job, service, track(3), (Tick::new(t), week(t)))
        .unwrap()
}

pub(crate) fn bind(yard: &mut YardState, id: u64, kind: YardEventKind, c: u64, dst: u32, w: u32) {
    yard.industry_step(plan(id), 3, kind, car(c), (customer(), track(dst)), slot(w))
        .unwrap();
}

fn one() -> (YardState, Inputs, YardEvent) {
    let (mut yard, mut input) = at_bowl(1);
    let ev = prepare(&mut yard, &mut input, 51, LAST, 3, 40_000);
    bind(&mut yard, 51, YardEventKind::Spot, 1, 20, 8);
    (yard, input, ev)
}

fn run_all(yard: &YardState, input: &Inputs, t: i64, ev: &YardEvent) -> YardState {
    let (mut yard, mut out) = transition(yard, input, at(t), ev).unwrap();
    while !out.schedule.is_empty() {
        (yard, out) = advance(&yard, input, &out);
    }
    yard
}

fn cars(y: &YardState, t: u32) -> &[EntityKey] {
    &y.tracks[y.track_slot(track(t)).unwrap()].cars
}

#[test]
fn local_depart_unresolved_plan_fails() {
    let (yard, mut input, ev) = one();
    let before = yard.clone();
    input.plans.clear();
    assert_eq!(
        transition(&yard, &input, at(LAST), &ev),
        Err(YardFault::UnresolvedPlan(plan(51)))
    );
    let unknown = YardEvent::LocalDepart {
        job: JobId(51),
        plan: plan(61),
    };
    input.plans.insert(JobId(51), plan(61));
    assert_eq!(
        transition(&yard, &input, at(LAST), &unknown),
        Err(YardFault::UnresolvedPlan(plan(61)))
    );
    assert_eq!(
        transition(&yard, &input, at(LAST), &ev),
        Err(YardFault::UnresolvedPlan(plan(51)))
    );
    assert_eq!(yard, before);
    assert!(yard.lead_available(lead(1), Tick::new(LAST)));
    eprintln!(
        "missing admission, missing state projection and mismatched references all kept the local in place"
    );
}

#[test]
fn local_depart_records_plan() {
    let (yard, input, ev) = one();
    let (running, out) = transition(&yard, &input, at(LAST), &ev).unwrap();
    assert_eq!(running.job_plan(JobId(51)), Some(plan(51)));
    assert_eq!(
        out.obs.as_slice(),
        [YardObs::LocalStarted {
            job: JobId(51),
            plan: plan(51)
        }]
    );
    assert!(!running.lead_available(lead(1), Tick::new(LAST)));
    assert!(transition(&running, &input, at(LAST), &ev).is_err());
    let (after, _) = advance(&running, &input, &out);
    assert_eq!(after.job_plan(JobId(51)), Some(plan(51)));
    assert!(after.jobs.is_empty() && after.lead_available(lead(1), Tick::new(LAST + 15_000)));
    eprintln!(
        "job 51 retained its admitted plan across departure and completion, lead released once"
    );
}

#[test]
fn spot_up_to_free_length() {
    let (mut yard, mut input) = at_bowl(3);
    let ev = prepare(&mut yard, &mut input, 41, LAST, 3, 59_999);
    for (step, c, t) in [(3, 3, 20), (6, 2, 21), (7, 1, 20)] {
        yard.industry_step(
            plan(41),
            step,
            YardEventKind::Spot,
            car(c),
            (customer(), track(t)),
            slot(1),
        )
        .unwrap();
    }
    let after = run_all(&yard, &input, LAST, &ev);
    assert_eq!(cars(&after, 20), [car(3)]);
    assert_eq!(cars(&after, 21), [car(2)]);
    assert_eq!(cars(&after, 3), [car(1)]);
    assert_eq!(after.tracks.iter().map(|s| s.used_mm).sum::<u64>(), 60_000);
    assert_eq!(
        after.deferred_spot(car(1), slot(1)),
        Some((
            track(3),
            ConstructiveCause::CustomerCannotReceive,
            Tick::new(LAST + 45_000)
        ))
    );
    assert!(matches!(
        after.industry_attempt(car(1), slot(1)),
        Some(YardObs::IndustryAttempt {
            held: Some(WaitCause::CustomerTrackFull),
            ..
        })
    ));
    assert_eq!(after.work_credits().iter().map(|c| c.moves).sum::<u16>(), 2);
    assert!(
        after
            .work_credits()
            .iter()
            .skip(1)
            .all(|c| c.service.get() == 15_000)
    );
    eprintln!("two physical spots across two sidings, last car one mm short, three paid attempts");
}

#[test]
fn pull_up_to_local_capacity() {
    let (mut yard, mut input) = at_bowl(2);
    let ev = prepare(&mut yard, &mut input, 51, LAST, 2, 40_000);
    for c in [2, 1] {
        bind(&mut yard, 51, YardEventKind::Spot, c, 20, 1);
    }
    let mut yard = run_all(&yard, &input, LAST, &ev);
    assert!(cars(&yard, 3).is_empty());
    let t = LAST + 60_000;
    let ev = prepare(&mut yard, &mut input, 52, t, 1, 40_000);
    for c in [2, 1] {
        yard.release_customer_car(car(c), track(20), Tick::new(t))
            .unwrap();
        bind(&mut yard, 52, YardEventKind::Pull, c, 20, 2);
    }
    let after = run_all(&yard, &input, t, &ev);
    assert_eq!(cars(&after, 3), [car(2)]);
    assert_eq!(cars(&after, 20), [car(1)]);
    assert!(matches!(
        after.industry_attempt(car(1), slot(2)),
        Some(YardObs::IndustryAttempt {
            held: Some(WaitCause::AwaitingLocal),
            ..
        })
    ));
    assert_eq!(
        after.local.released.get(&car(1)),
        Some(&(track(20), Tick::new(t)))
    );
    assert!(!after.local.released.contains_key(&car(2)));
    eprintln!("two releases, one-car local, second release remains live on the siding");
}

#[test]
fn spot_completes_witness_step() {
    let (yard, input, ev) = one();
    let (running, out) = transition(&yard, &input, at(LAST), &ev).unwrap();
    let (key, action) = next(&out);
    let YardEvent::Spot { done, step, .. } = action else {
        panic!("missing Spot")
    };
    assert_eq!((step, done.step, key.t), (3, 0, Tick::new(LAST + 15_000)));
    for (c, s) in [(car(1), 2), (car(9), 3)] {
        let wrong = YardEvent::Spot {
            car: c,
            customer: customer(),
            done,
            step: s,
        };
        assert_eq!(
            transition(&running, &input, key, &wrong),
            Err(YardFault::InvalidStep {
                plan: plan(51),
                step: 3
            })
        );
    }
    let mut revoked = input.clone();
    revoked.plans.clear();
    assert_eq!(
        transition(&running, &revoked, key, &action),
        Err(YardFault::UnresolvedPlan(plan(51)))
    );
    let (after, out) = transition(&running, &input, key, &action).unwrap();
    assert_eq!(
        out.cars.as_slice(),
        [(car(1), CarMove::ToCustomer(customer()))]
    );
    assert_eq!(cars(&after, 20), [car(1)]);
    let (repeat, ignored) = transition(&after, &input, key, &action).unwrap();
    assert_eq!(repeat, after);
    assert_eq!(ignored.obs.as_slice(), [YardObs::AlreadyCommitted { done }]);
    assert!(ignored.cars.is_empty() && ignored.state.writes.is_empty());
    eprintln!(
        "witness step 3 resolved on the real siding, revoked plan, wrong car and wrong step refused, replay paid once"
    );
}

pub(crate) fn notice(at: i64) -> PlacementNotice {
    PlacementNotice {
        id: PlacementNoticeId::new(33),
        car: car(1),
        customer: customer(),
        attempt: slot(8),
        physical_at: track(3),
        cause: ConstructiveCause::CustomerInstruction,
        at: Tick::new(at),
        evidence: EvidenceRef {
            id: EvidenceId::new(7),
            version: 1,
        },
        rule: DemurrageRuleRef {
            id: DemurrageRuleId::new(2),
            version: 4,
        },
    }
}

#[test]
fn constructive_placement_separate_facts() {
    let (mut yard, mut input, ev) = one();
    let t = LAST + 20_000;
    let n = notice(t);
    assert_eq!(
        yard.plan_notice(n.clone()),
        Err(YardFault::InvalidNotice(n.id))
    );
    yard.defer_spot(plan(51), car(1), slot(8), n.cause).unwrap();
    let mut after = run_all(&yard, &input, LAST, &ev);
    assert_eq!(after.tracks, yard.tracks);
    assert_eq!(
        after.deferred_spot(car(1), slot(8)),
        Some((track(3), n.cause, Tick::new(LAST + 15_000)))
    );
    let mut wrong = n.clone();
    wrong.physical_at = track(20);
    assert_eq!(
        after.plan_notice(wrong),
        Err(YardFault::InvalidNotice(n.id))
    );
    let mut wrong = n.clone();
    wrong.cause = ConstructiveCause::CustomerCannotReceive;
    assert_eq!(
        after.plan_notice(wrong),
        Err(YardFault::InvalidNotice(n.id))
    );
    let notice = after.plan_notice(n.clone()).unwrap();
    assert!(after.placement_notice(n.id).is_none());
    assert_eq!(
        transition(&after, &input, at(t - 1), &notice),
        Err(YardFault::InvalidTiming)
    );
    let (mut placed, out) = transition(&after, &input, at(t), &notice).unwrap();
    assert_eq!(placed.tracks, yard.tracks);
    assert_eq!(placed.dwell(car(1)), after.dwell(car(1)));
    assert!(out.cars.is_empty() && out.state.writes.is_empty());
    assert_eq!(placed.placement_notice(n.id), Some(&n));
    assert_eq!(
        transition(&placed, &input, at(t), &notice),
        Err(YardFault::InvalidNotice(n.id))
    );
    placed.order_in(n.id, slot(9), Tick::new(t + 1)).unwrap();
    assert_eq!(placed.ordered_in(n.id), Some((slot(9), Tick::new(t + 1))));
    assert_eq!(placed.tracks, yard.tracks);
    assert_eq!(
        placed.unserved_ms(car(1), Tick::new(t + 10)).unwrap(),
        Some(20_010)
    );
    let order = prepare(&mut placed, &mut input, 52, t + 10, 3, 40_000);
    bind(&mut placed, 52, YardEventKind::Spot, 1, 20, 9);
    let delivered = run_all(&placed, &input, t + 10, &order);
    assert_eq!(cars(&delivered, 20), [car(1)]);
    assert_eq!(delivered.placement_notice(n.id), Some(&n));
    assert_eq!(
        delivered
            .unserved_ms(car(1), Tick::new(t + 50_000))
            .unwrap(),
        Some(35_010)
    );
    assert!(delivered.dwell(car(1)).unwrap().balanced());
    eprintln!(
        "deferred attempt, notice, order-in and later spot are distinct, 35010 ms elapsed until physical service"
    );
}

#[test]
fn repair_only_not_spotted() {
    let (yard, mut input, ev) = one();
    input.cars.get_mut(&car(1)).unwrap().mechanical = MechanicalDisposition::RepairOnly;
    let after = run_all(&yard, &input, LAST, &ev);
    assert_eq!(after.tracks, yard.tracks);
    assert!(after.deferred_spot(car(1), slot(8)).is_none());
    assert!(matches!(
        after.industry_attempt(car(1), slot(8)),
        Some(YardObs::IndustryAttempt {
            held: Some(WaitCause::BadOrdered),
            ..
        })
    ));
    assert_eq!(after.work_credits().last().unwrap().moves, 0);
    eprintln!("repair-only car stayed on track with no revenue spot or customer exception");
}

#[test]
fn interswitch_empty_leg_recorded() {
    let (mut yard, mut input, ev) = one();
    yard.interswitch_leg(plan(51), car(1), slot(8), CarPhaseKind::ReleasedLoaded)
        .unwrap();
    let mut yard = run_all(&yard, &input, LAST, &ev);
    let t = LAST + 20_000;
    yard.release_customer_car(car(1), track(20), Tick::new(t))
        .unwrap();
    let next = prepare(&mut yard, &mut input, 53, t, 1, 40_000);
    bind(&mut yard, 53, YardEventKind::Pull, 1, 20, 10);
    yard.interswitch_leg(plan(53), car(1), slot(10), CarPhaseKind::ReleasedEmpty)
        .unwrap();
    let after = run_all(&yard, &input, t, &next);
    for (w, action, leg) in [
        (8, YardEventKind::Spot, CarPhaseKind::ReleasedLoaded),
        (10, YardEventKind::Pull, CarPhaseKind::ReleasedEmpty),
    ] {
        let Some(YardObs::IndustryAttempt {
            action: actual,
            held: None,
            interswitch: Some(phase),
            done,
            ..
        }) = after.industry_attempt(car(1), slot(w))
        else {
            panic!("missing leg {w}")
        };
        assert_eq!((*actual, phase), (action, &leg));
        let paid = after
            .work_credits()
            .iter()
            .find(|c| c.token == *done)
            .unwrap();
        assert_eq!((paid.moves, paid.service.get()), (1, 15_000));
    }
    assert_eq!(cars(&after, 3), [car(1)]);
    assert!(cars(&after, 20).is_empty());
    assert_eq!(after.tracks.iter().map(|t| t.used_mm).sum::<u64>(), 20_000);
    eprintln!(
        "loaded spot and empty return have equal 15 s service credits regardless of tariff treatment"
    );
}

#[test]
fn released_car_waits_for_live_customs_clearance() {
    let (yard, mut input, ev) = one();
    let mut yard = run_all(&yard, &input, LAST, &ev);
    for (id, w) in [(52, 10), (53, 11), (54, 12)] {
        let t = LAST + (id as i64 - 51) * 60_000;
        if id == 53 {
            yard.release_customer_car(car(1), track(20), Tick::new(t))
                .unwrap();
            input.cars.get_mut(&car(1)).unwrap().customs = Some(CustomsHoldId::new(42));
        }
        if id == 54 {
            input.cars.get_mut(&car(1)).unwrap().customs = None;
        }
        let ev = prepare(&mut yard, &mut input, id, t, 1, 40_000);
        bind(&mut yard, id, YardEventKind::Pull, 1, 20, w);
        yard = run_all(&yard, &input, t, &ev);
        let Some(YardObs::IndustryAttempt { held, .. }) = yard.industry_attempt(car(1), slot(w))
        else {
            panic!("missing attempt {w}")
        };
        let expected = match id {
            52 => Some(WaitCause::HeldByPlan),
            53 => Some(WaitCause::CustomsHold {
                hold: CustomsHoldId::new(42),
            }),
            _ => None,
        };
        assert_eq!(held, &expected);
        assert_eq!(cars(&yard, 20).is_empty(), id == 54);
    }
    assert_eq!(cars(&yard, 3), [car(1)]);
    eprintln!("no release, release with hold, then live clearance, one actual pull");
}

#[test]
fn night_shift_and_window_across_sunday_midnight() {
    let (mut yard, mut input) = at_bowl(1);
    let (mut job, mut service) = job_and_service(55, 2, 40_000);
    job.shift.start = week(WEEK - 120_000);
    job.shift.days = 1 << 6;
    job.shift.len = Tick::new(180_000);
    service.on_duty = week(WEEK - 120_000);
    service.days = ServiceDays::new(1 << 6).unwrap();
    service.stops[0].window = (week(WEEK - 40_000), week(10_000));
    input.plans.insert(job.id, plan(55));
    let ev = yard
        .prepare_local(
            plan(55),
            job,
            service,
            track(3),
            (Tick::new(LAST), week(WEEK - 5_000)),
        )
        .unwrap();
    bind(&mut yard, 55, YardEventKind::Spot, 1, 20, 8);
    assert_eq!(
        yard.industry_step(
            plan(55),
            4,
            YardEventKind::Pull,
            car(1),
            (customer(), track(20)),
            slot(9)
        ),
        Err(YardFault::InvalidTiming)
    );
    let after = run_all(&yard, &input, LAST, &ev);
    assert_eq!(cars(&after, 20), [car(1)]);
    eprintln!(
        "Sunday-start job fits through the exclusive end of the wrapped window, later work refused"
    );
}

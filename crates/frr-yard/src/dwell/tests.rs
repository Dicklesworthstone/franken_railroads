#![cfg(test)]
use super::*;
use crate::fixture::test_support::car;

#[test]
fn arrive_inspect_stages_sum() {
    for wait in [0, 1, 599_999, 1_200_000] {
        let mut visit = VisitDwell::new(car(41), YardId::new(7), 2, Tick::new(-20));
        visit
            .through(Stage::AwaitInspect, Tick::new(wait - 20))
            .unwrap();
        visit
            .through(Stage::InboundInspect, Tick::new(wait + 899_980))
            .unwrap();
        assert_eq!(
            &visit.stages[..],
            &[
                (Stage::AwaitInspect, Tick::new(wait)),
                (Stage::InboundInspect, Tick::new(900_000))
            ]
        );
        assert!(visit.balanced());
        assert_eq!(visit.depart.get() - visit.arrive.get(), wait + 900_000);
        let mut gap = visit.clone();
        gap.stages[1].1 = Tick::new(899_999);
        assert!(!gap.balanced(), "a missing millisecond was accepted");
        let before = gap.clone();
        assert_eq!(
            gap.through(Stage::AwaitSort, visit.depart),
            Err(YardFault::InvalidTiming)
        );
        assert_eq!(gap, before, "extension masked an existing gap");
        eprintln!(
            "car 41 visit 2: {wait} waiting + 900000 inbound, depart={:?}",
            visit.depart
        );
    }
}

#[test]
fn reject_reversed_overflowing_and_negative_stages_atomically() {
    let mut visit = VisitDwell::new(car(41), YardId::new(7), 3, Tick::new(i64::MIN));
    visit.through(Stage::AwaitInspect, Tick::new(-1)).unwrap();
    let before = visit.clone();
    for end in [-2, 0] {
        assert_eq!(
            visit.through(Stage::InboundInspect, Tick::new(end)),
            Err(YardFault::InvalidTiming)
        );
        assert_eq!(visit, before);
    }
    visit.stages.push((Stage::AwaitSort, Tick::new(-1)));
    visit.stages.push((Stage::Sort, Tick::new(1)));
    assert!(
        !visit.balanced(),
        "a negative duration cancelled a positive one"
    );
    eprintln!("no partial write or cancellation on invalid stage boundaries");
}

#[test]
fn dwell_structural_then_excess() {
    use crate::fixture::test_support::{at, flat, operations::*};
    let (yard, input) = pair(flat(), true);
    let (yard, out) = begin(yard, &input, order());
    let (yard, _) = advance(&yard, &input, &out);
    let (mut yard, _) = transition(&yard, &input, at(CUTOFF), &boarding().close()).unwrap();
    let key = car(1);
    let modeled = yard.dwell(key).unwrap().depart;
    assert_eq!(modeled, Tick::new(START + 60_000));
    assert_eq!(yard.attempts(key)[0].ready, Some(at(START + 120_000)));
    yard.wait_in_bowl(key, Tick::new(DEPART + 4 * MINUTE), WaitCause::AwaitingCrew)
        .unwrap();
    let mut replan = opportunity();
    replan.boarding.outbound = run(90);
    replan.cutoff = Tick::new(DEPART + 10 * MINUTE);
    replan.departure = Tick::new(DEPART + 20 * MINUTE);
    replan.standard = Blake3::hash(b"replanned");
    yard.join_plan(key, Tick::new(DEPART + 4 * MINUTE), Some(replan))
        .unwrap();
    yard.wait_in_bowl(
        key,
        Tick::new(DEPART + 7 * MINUTE),
        WaitCause::AwaitingPower,
    )
    .unwrap();
    let visit = yard.dwell(key).unwrap();
    assert!(visit.balanced());
    assert_eq!(
        &visit.stages[visit.stages.len() - 3..],
        &[
            (Stage::BowlStructural, Tick::new(DEPART - modeled.get())),
            (
                Stage::BowlExcess {
                    cause: WaitCause::AwaitingCrew
                },
                Tick::new(4 * MINUTE)
            ),
            (
                Stage::BowlExcess {
                    cause: WaitCause::AwaitingPower
                },
                Tick::new(3 * MINUTE)
            ),
        ]
    );
    let attempts = yard.attempts(key);
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].opportunity, opportunity());
    assert!(attempts[0].missed && attempts[0].ready.is_some() && attempts[0].left.is_none());
    assert_eq!(attempts[1].opportunity, replan);
    assert_eq!(attempts[1].ready, attempts[0].ready);
    assert!(yard.can_board(key, replan.boarding));
    assert!(!yard.can_board(key, boarding()));
    eprintln!(
        "kept first departure, cutoff, standard and missed opportunity. 4 min crew + 3 min power excess."
    );
}

#[test]
fn dwell_unserved_demand() {
    use crate::fixture::test_support::{flat, operations::*};
    let (yard, input) = pair(flat(), false);
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, _) = advance(&yard, &input, &out);
    let key = car(1);
    let start = yard.dwell(key).unwrap().depart;
    assert_eq!(start, Tick::new(START + 60_000));
    assert_eq!(
        yard.wait_in_bowl(key, Tick::new(START + 90_000), WaitCause::HeldByPlan),
        Err(YardFault::InvalidTiming)
    );
    let now = Tick::new(start.get() + 67_500);
    assert_eq!(yard.unserved_ms(key, now), Ok(Some(67_500)));
    assert!(yard.attempts(key).is_empty());
    yard.wait_in_bowl(key, now, WaitCause::HeldByPlan).unwrap();
    assert_eq!(
        yard.dwell(key).unwrap().stages.last(),
        Some(&(
            Stage::Held {
                cause: WaitCause::HeldByPlan
            },
            Tick::new(67_500)
        ))
    );
    yard.join_plan(key, now, Some(opportunity())).unwrap();
    assert_eq!(yard.unserved_ms(key, Tick::new(DEPART)), Ok(Some(67_500)));
    assert!(yard.dwell(key).unwrap().balanced());
    eprintln!("67.5 s unserved and held before a new service opportunity became available");
}

#[test]
fn securement_charged_to_job() {
    use crate::fixture::test_support::{at, operations::*};
    use frr_core::quantity::DurationMs;
    let (mut yard, input) = sorted(false);
    let mut order = request(&mut yard, &[2], 13, TrackEnd::A);
    let actions = vec![
        Securement::Release {
            brakes: 3,
            time: DurationMs::new(15_000),
        },
        Securement::ApplyAndVerify {
            brakes: 4,
            time: DurationMs::new(30_000),
        },
    ];
    order.securement.clone_from(&actions);
    let start = yard.plan_pull(&input, at(LAST), order).unwrap();
    let (moving, out) = transition(&yard, &input, at(LAST), &start).unwrap();
    let (end, ev) = next(&out);
    let YardEvent::AssembleDone { done, .. } = ev else {
        panic!()
    };
    assert_eq!(end.t, Tick::new(LAST + 645_000));
    assert_eq!(
        moving.work_credits().len(),
        1,
        "no credit before completion"
    );
    let (after, _) = transition(&moving, &input, end, &ev).unwrap();
    let credit = after.work_credits().last().unwrap();
    assert_eq!(credit.token, done);
    assert_eq!(credit.securement, actions);
    assert_eq!(credit.service.get(), 645_000);
    assert_eq!(
        after.dwell(car(2)).unwrap().stages.last(),
        Some(&(Stage::Assemble, Tick::new(645_000)))
    );
    let (again, out) = transition(&after, &input, end, &ev).unwrap();
    assert!(out.state.writes.is_empty());
    assert_eq!(again, after);
    eprintln!(
        "performing job {done:?} owns both securement actions and 45 s extra billed time once"
    );
}

#[test]
fn late_booking_preserves_all_unserved_time() {
    use crate::fixture::test_support::{flat, operations::*};
    let (yard, input) = pair(flat(), false);
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, _) = advance(&yard, &input, &out);
    let key = car(2);
    let t = yard.dwell(key).unwrap().depart;
    let joined = Tick::new(t.get() + 5_321);
    yard.join_plan(key, joined, Some(opportunity())).unwrap();
    assert_eq!(yard.unserved_ms(key, joined), Ok(Some(5_321)));
    assert_eq!(yard.attempts(key)[0].ready.unwrap().t, t);
    assert!(yard.can_board(key, boarding()));
    let visit = yard.dwell(key).unwrap();
    assert_eq!(
        visit.stages.last(),
        Some(&(
            Stage::Held {
                cause: WaitCause::HeldByPlan
            },
            Tick::new(5_321)
        ))
    );
    assert!(visit.balanced());
    eprintln!(
        "late booking retained the sorting key and accrued 5321 ms held before the first plan"
    );
}

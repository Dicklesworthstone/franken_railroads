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

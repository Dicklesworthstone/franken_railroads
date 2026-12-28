use super::{fixtures::yards, steps::*};
use frr_yard::*;
use std::collections::BTreeMap;

pub struct Run {
    pub visits: Vec<CompletedVisit>,
    pub inventory: Vec<(i64, i64)>,
}

/// Run the car visit from the named receiving grant through a physical pull,
/// an air test on the resulting consist and the actual departure commit.
pub fn completed(yard: &FixtureYard, seed: u64) -> Run {
    let spec = yard.spec.clone();
    let hump = spec.kind == YardKind::Hump;
    let bowl = spec.bowl[0].id;
    let destination = spec.departure[0].id;
    let mut desk = Desk {
        state: YardState::new(spec, 1, seed, 0).unwrap(),
        inputs: Inputs::default(),
        inventory: Vec::new(),
    };
    desk.assignments(vec![assignment(bowl.get(), 0, 300 * MIN)]);
    let n = 1 + seed % 12;
    let offered: Vec<_> = (1..=n)
        .map(|i| (i, 17_000 + (seed * 717 + i * 71) % 4000))
        .collect();
    let t = desk.approach(1, &offered);
    let arrive = i64::try_from(seed % 60).unwrap() * 1000;
    let inspection = desk.receive(t, track(1), arrive, 19);
    let inspected = next(&inspection).0.t.get();
    desk.advance(&inspection);
    let start = inspected + (seed % 11) as i64 * 1000;
    let op = book(42, 60 * MIN, 75 * MIN);
    for &(serial, _) in &offered {
        desk.state
            .join_plan(car(serial), Tick::new(start), Some(op))
            .unwrap();
    }
    let push = desk
        .state
        .plan_sort(SortOrder {
            train: t,
            cut: CutId(key(5, 88)),
            lead: lead(1),
            from: if hump { TrackEnd::B } else { TrackEnd::A },
            overflow: None,
            observe: vec![Tick::new(start + 24_000)],
        })
        .unwrap();
    let mut out = desk.fire(at(start), push);
    let mut placements = BTreeMap::new();
    while !out.schedule.is_empty() {
        let when = next(&out).0;
        out = desk.advance(&out);
        for obs in &out.obs {
            if let YardObs::Sorted {
                car,
                track,
                committed,
                modeled,
            } = obs
            {
                assert_eq!(*track, bowl);
                assert_eq!(*committed, when);
                assert!(*modeled <= when.t);
                assert!(placements.insert(*car, (modeled.get(), when)).is_none());
            }
        }
    }
    assert_eq!(placements.len(), offered.len());
    desk.fire(at(op.cutoff.get()), op.boarding.close());
    let order = desk.pull_order(
        desk.slot(bowl).cars.clone(),
        destination.get(),
        if hump { TrackEnd::B } else { TrackEnd::A },
        42,
    );
    let pull = op.departure.get() + 1 + (seed % 7) as i64 * 1000;
    let assembled = desk.pull(order, pull);
    let visits = desk.depart(42, destination.get(), assembled + 1);
    assert_eq!(visits.len(), offered.len());
    for visit in &visits {
        let d = &visit.dwell;
        let (placed, committed) = placements[&d.car];
        assert_eq!(d.arrive, Tick::new(arrive));
        assert_eq!(visit.attempts.len(), 1);
        assert_eq!(visit.attempts[0].ready, Some(committed));
        assert_eq!(visit.attempts[0].left.unwrap().t, d.depart);
        assert!(!visit.attempts[0].missed);
        // Independently reconstruct the unique owner of every half-open
        // span from event boundaries. A balancing error in two stages
        // would escape a sum-only check.
        let boundaries = [
            (Stage::AwaitInspect, arrive),
            (Stage::InboundInspect, inspected),
            (Stage::AwaitSort, start),
            (Stage::Sort, placed),
            (Stage::BowlStructural, op.departure.get()),
            (
                Stage::BowlExcess {
                    cause: WaitCause::AwaitingCrew,
                },
                pull,
            ),
            (Stage::Assemble, assembled),
            (Stage::AwaitDeparture, assembled + 1),
            (Stage::DepartureTest, d.depart.get() - 2),
            (Stage::AwaitDeparture, d.depart.get()),
        ];
        let mut cursor = arrive;
        assert_eq!(d.stages.len(), boundaries.len());
        for ((stage, ms), (owner, end)) in d.stages.iter().zip(boundaries) {
            assert!(end >= cursor);
            assert_eq!(stage, &owner, "stage ownership of [{cursor},{end})");
            assert_eq!(ms.get(), end - cursor, "{owner:?} on {:?}", d.car);
            cursor = end;
        }
        assert_eq!(cursor, d.depart.get());
        assert!(d.balanced());
        assert_eq!(
            d.stages.iter().map(|(_, t)| t.get()).sum::<i64>(),
            d.depart.get() - arrive
        );
    }
    Run {
        visits,
        inventory: desk.inventory,
    }
}

#[test]
fn po_yard_1_stage_sums_property() {
    for yard in yards() {
        let mut count = 0;
        for seed in 0..36 {
            for visit in completed(yard, seed).visits {
                let mut gap = visit.dwell;
                gap.stages[1].1 = Tick::new(gap.stages[1].1.get() - 1);
                assert!(!gap.balanced());
                count += 1;
            }
        }
        assert_eq!(count, 234);
        eprintln!(
            "{}: {count} complete visits, 10 stage owners per visit, every 1 ms loss caught",
            yard.name
        );
    }
}

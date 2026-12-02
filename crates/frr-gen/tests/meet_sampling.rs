use frr_core::{
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, MeetError, Train},
        sampling::{MeetSampler, OperatingSetup, SamplingError},
    },
};

fn setup(length: u64, mass: u64, ready: i64) -> OperatingSetup {
    OperatingSetup {
        train: Train {
            length: Mm::new(length),
            ready: Tick::new(ready),
            speed_mm_per_s: 12_000,
        },
        gross_mass: Kg::new(mass),
    }
}

#[test]
fn addressed_rows_resample_only_the_failed_attempt_and_feed_real_meet() {
    let world = generate_topology("shortline-mini/v1", 2).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    let east = [setup(20_000_000, 10_000, 0), setup(180_000, 300_000, 1_000)];
    let west = [setup(30_000_000, 80_000, 500)];
    let sampler = MeetSampler::new((31, &east), (78, &west)).unwrap();
    // Philox stream 0x46525202, world 2, serial 31 selects row 0 then 1.
    let rejected = sampler.schedule(2, &corridor, 1).unwrap();
    assert_eq!(rejected.rows, [[0, 0]]);
    assert!(matches!(
        &rejected.attempts.failures[..],
        [MeetError::NoFeasibleMeet { .. }]
    ));
    assert!(rejected.attempts.selected.is_none());
    let result = sampler.schedule(2, &corridor, 10).unwrap();
    assert_eq!(result.rows, [[0, 0], [1, 0]]);
    assert_eq!(result.attempts.failures, rejected.attempts.failures);
    let table = result.attempts.selected.unwrap();
    assert_eq!(
        table,
        corridor.schedule(east[1].train, west[0].train).unwrap()
    );
    assert_eq!(table.east[0].enter, east[1].train.ready);
    assert!(sampler.schedule(2, &corridor, 0).unwrap().rows.is_empty());
}

#[test]
fn unaffected_trains_keep_their_draws_when_other_traffic_changes() {
    let east = [setup(100, 1000, -5), setup(150, 1500, 5)];
    let west = [setup(200, 2000, 0)];
    let altered = [setup(250, 2500, 7), setup(280, 3000, -12), west[0]];
    let a = MeetSampler::new((31, &east), (78, &west)).unwrap();
    let b = MeetSampler::new((31, &east), (920, &altered)).unwrap();
    assert_ne!(a.card(), b.card());
    for (ordinal, expected) in [0, 1, 1, 1].into_iter().enumerate() {
        assert_eq!(a.draw(42, ordinal as u32).unwrap()[0], expected);
        b.draw(99, 17).unwrap();
        assert_eq!(b.draw(42, ordinal as u32).unwrap()[0], expected);
    }
    let heavier = [OperatingSetup {
        gross_mass: Kg::new(2500),
        ..west[0]
    }];
    assert_ne!(
        a.card(),
        MeetSampler::new((31, &east), (78, &heavier))
            .unwrap()
            .card()
    );
}

#[test]
fn malformed_rosters_and_terminal_faults_are_never_retried() {
    let good = [setup(150_000, 100, 0)];
    assert!(matches!(
        MeetSampler::new((1, &good), (1, &good)),
        Err(SamplingError::DuplicateTrain)
    ));
    assert!(matches!(
        MeetSampler::new((1, &[]), (2, &good)),
        Err(SamplingError::EmptyRoster)
    ));
    let bad = [good[0], setup(0, 100, 0)];
    assert!(matches!(
        MeetSampler::new((1, &bad), (2, &good)),
        Err(SamplingError::InvalidSetup { serial: 1, row: 1 })
    ));
    let late = [setup(150_000, 100, i64::MAX)];
    let world = generate_topology("shortline-mini/v1", 42).unwrap();
    let corridor = Corridor::from_generated(&world).unwrap();
    let sampled = MeetSampler::new((1, &late), (2, &good))
        .unwrap()
        .schedule(42, &corridor, 25)
        .unwrap();
    assert_eq!(sampled.attempts.failures, [MeetError::Overflow]);
    assert_eq!(sampled.rows.len(), 1);
    assert!(sampled.attempts.selected.is_none());
}

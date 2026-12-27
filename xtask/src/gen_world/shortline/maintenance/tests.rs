use super::*;
use crate::gen_world::shortline::tests::inspect_tour;
use frr_kernel::authority::AuthorityError;

fn with_program(test: impl FnOnce(Program)) {
    inspect_tour(42, |t, s, answer| {
        let input = answer.operating.resources;
        let yard = s.classified(t).unwrap();
        let plan = Manifest::plan(t, s, input).unwrap();
        test(prepare(s, t, &yard, &plan, input).unwrap());
    });
}

#[test]
fn protection_retimes_the_consist_and_the_whole_board() {
    for seed in [0, 17, 42, 103] {
        inspect_tour(seed, |t, s, answer| {
            let r = &s.recovery;
            assert_eq!(r.original(t, s).unwrap(), Tick::new(3_600_000));
            let result = r.verify(t, s).unwrap();
            assert_eq!(result.delay_ms, 600_000);
            assert_eq!(result.departure.get() - r.disrupted.get(), 600_000);
            assert_eq!(result.passages[1].enter, r.requested.end);
            assert_eq!(r.work.start.get() - r.requested.start.get(), 30_000);
            assert_eq!(r.work.end.get() - r.work.start.get(), 480_000);
            assert_eq!(r.requested.end.get() - r.work.end.get(), 90_000);
            assert_eq!(
                result.passages.last().unwrap().clear,
                t.services[0].value.window.end
            );
            let input = answer.operating.resources;
            let yard = s.classified(t).unwrap();
            let mut plan = Manifest::plan(t, s, input).unwrap();
            let start = plan.job.suffix[0].from;
            assert_eq!(start, result.departure);
            assert!(
                plan.trips
                    .plans
                    .values()
                    .all(|p| p.trip.legs[0].planned_depart == start)
            );
            let units = execute(s, t, &yard, &plan, input).unwrap();
            assert_eq!(units.len(), 1);
            plan.job.suffix[0].from = r.disrupted;
            assert!(prepare(s, t, &yard, &plan, input).is_err());
            plan.job.suffix[0].from = start;
            plan.dispatch.duty.occupied.start = r.disrupted;
            assert!(prepare(s, t, &yard, &plan, input).is_err());
            plan.dispatch.duty.occupied.start = start;
            plan.supply.consist.gross_kg += 1;
            assert!(matches!(
                prepare(s, t, &yard, &plan, input).unwrap().bind(),
                Err(MovementError::Script(
                    "departure consist differs from admitted roster"
                ))
            ));
            eprintln!(
                "seed {seed} held 600 s through setup, work and clearance, then moved with checked roster and power"
            );
        });
    }
}

#[test]
fn late_release_keeps_the_track_even_after_the_scheduled_end() {
    with_program(|mut job| {
        let work = &mut job.options.possessions[0];
        let id = work.id;
        let unit = work.units[0];
        let entry = work.requested.end;
        work.release_at = Tick::new(entry.get() + 1);
        let mut replay = job.bind().unwrap();
        replay
            .run_until(Tick::new(entry.get() - 1), u64::MAX)
            .unwrap();
        assert_eq!(replay.possession_holder(unit).unwrap(), Some(id));
        assert!(matches!(
            replay.run(u64::MAX),
            Err(MovementError::Script(
                "train entry conflicts with track possession"
            ))
        ));
        let rejected = replay.report();
        assert!(replay.step().is_err());
        assert_eq!(replay.report(), rejected);
        assert_eq!(replay.possession_holder(unit).unwrap(), Some(id));
        assert!(
            !replay
                .possession_events()
                .any(|e| e.stage == PossessionStage::Released)
        );
        eprintln!(
            "release +1 ms left the track protected and refused the first conflicting head entry"
        );
    });
}

#[test]
fn occupied_approach_refuses_the_whole_grant() {
    with_program(|mut job| {
        let lead = &job.script.runs[0].steps[0];
        let work = &mut job.options.possessions[0];
        let units = [work.units[0], lead.unit];
        work.units.push(lead.unit);
        work.grant_at = Tick::new(lead.enter.get() + 1);
        work.work_start = work.grant_at;
        assert!(work.requested.start <= work.grant_at && work.grant_at < work.work_complete);
        let mut replay = job.bind().unwrap();
        assert!(matches!(replay.run(u64::MAX),
            Err(MovementError::Authority(AuthorityError::PossessionOccupied(u))) if u==units[1]));
        for u in units {
            assert_eq!(replay.possession_holder(u).unwrap(), None);
        }
        assert!(
            replay
                .possession_events()
                .map(|e| e.stage)
                .eq([PossessionStage::Proposed])
        );
        eprintln!("the road and occupied lead were refused together without partial authority");
    });
}

#[test]
fn foreign_rights_and_stale_rear_clearance_are_rejected_at_binding() {
    with_program(|mut job| {
        job.options.operating_plan.as_mut().unwrap().assignments[0].action =
            OperatingAction::Interchange;
        assert!(matches!(job.bind(), Err(MovementError::Rights(_))));
    });
    with_program(|mut job| {
        let tail = &mut job.script.runs[0].steps.last_mut().unwrap().clear;
        *tail = Tick::new(tail.get() - 1);
        assert!(matches!(
            job.bind(),
            Err(MovementError::Script(
                "rear clearance does not match admitted train length"
            ))
        ));
    });
    eprintln!("substituted service action and one-millisecond early clearance failed separately");
}

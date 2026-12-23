//! Actual terminal setouts feed constrained customer work and empty releases.

use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, ShipperSiteId, SnapshotId, UnitId},
    quantity::{DurationMs, Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, CarLocation, Consist, EntityRoster, SwitchWork},
    movement::{MovementReplay, MovementScript, RunStep, ScheduledSwitch, TrackResource, TrainRun},
    unloading::{ReloadJob, UnloadingError, UnloadingJob, UnloadingReplay, UnloadingSite},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
}

fn site() -> ShipperSiteId {
    ShipperSiteId::new_checked(9)
}

fn script(payload: u64) -> MovementScript {
    let from = AnchorId::new(1);
    let to = AnchorId::new(3);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([73; 32])),
        from,
        to,
        1,
        Mm::ZERO,
        Mm::new(10_000),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"unloading track")),
    };
    let resource = TrackResource {
        unit: UnitId::new_checked(1),
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
        from,
        to,
    };
    let unit = resource.unit;
    let cars = (1..=3).map(|serial| Car {
        key: key(3, serial),
        tare: Kg::new(100),
        load: Kg::new(payload),
        length: Mm::new(1_000),
    });
    let roster = EntityRoster::new(
        cars,
        [Consist {
            train: key(2, 1),
            cars: vec![key(3, 3), key(3, 1), key(3, 2)],
        }],
        [],
    )
    .unwrap();
    MovementScript {
        input: ContentHash::hash(b"physical destination unloading fixture"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"fixed UTC")),
        resources: vec![resource],
        roster,
        runs: vec![TrainRun {
            train: key(2, 1),
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit,
                from,
                to,
                enter: Tick::new(100),
                exit: Tick::new(130),
                clear: Tick::new(135),
            }],
        }],
    }
}

fn setout(at: i64) -> ScheduledSwitch {
    ScheduledSwitch {
        at: Tick::new(at),
        work: SwitchWork {
            train: key(2, 1),
            after: Some(key(3, 3)),
            set_out: vec![key(3, 1), key(3, 2)],
            pick_up: vec![],
            custodian: RailroadId::new_checked(1),
        },
    }
}

fn source(payload: u64, switches: Vec<ScheduledSwitch>) -> MovementReplay {
    let mut replay = MovementReplay::with_switches(script(payload), switches).unwrap();
    assert_eq!(
        replay.run(100).unwrap().pending,
        0,
        "physical fixture must execute fully"
    );
    replay
}

fn sites(spots: u16) -> Vec<UnloadingSite> {
    vec![UnloadingSite {
        site: site(),
        anchor: AnchorId::new(3),
        spots,
    }]
}

fn jobs() -> Vec<UnloadingJob> {
    [1, 2]
        .into_iter()
        .map(|car| UnloadingJob {
            car: key(3, car),
            train: key(2, 1),
            site: site(),
            spot_duration: DurationMs::new(10),
            unload_duration: DurationMs::new(30),
            report_delay: DurationMs::new(if car == 1 { 100 } else { 0 }),
        })
        .collect()
}

fn reload(replay: &UnloadingReplay) -> ReloadJob {
    let release = replay.releases()[0];
    let desk = key(6, 1);
    ReloadJob {
        source: replay.input_digest(),
        assignment: ContentHash::hash(b"order 2"),
        car: release.completion.placement.start.arrival.car,
        site: site(),
        custodian: RailroadId::new_checked(1),
        release: release.reported,
        decision: frr_core::key::EventKey {
            t: release.reported.t,
            round: 0,
            phase: frr_core::key::Phase::Decision,
            target: desk,
            origin: desk,
            oseq: 1,
        },
        placed_at: Tick::new(225),
        ready_at: Tick::new(288),
        payload: Kg::new(155),
    }
}

#[test]
fn reload_keeps_the_whole_roster_and_prior_events_on_the_same_clock() {
    let physical = source(200, vec![setout(136)]);
    let mut replay = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    replay.run_until(Tick::new(217), 100).unwrap();
    let job = reload(&replay);
    assert_eq!(job.car, key(3, 2));
    assert!(job.release < job.decision);
    let first = replay.releases()[0];
    let empty = replay.car(job.car).unwrap();
    let prefix = replay.checkpoint();
    replay.schedule_reload(job).unwrap();
    assert_ne!(replay.checkpoint(), prefix);
    for at in [217, 224, 225, 276, 277, 287, 288] {
        let report = replay.run_until(Tick::new(at), 100).unwrap();
        assert_eq!(report.busy, usize::from((225..288).contains(&at)));
        assert_eq!(report.completed, 2);
        assert_eq!(report.reported, if at >= 277 { 2 } else { 1 });
        assert_eq!(replay.releases()[0], first);
        assert_eq!(replay.reload_placement().is_some(), at >= 225);
        assert_eq!(replay.reload_completion().is_some(), at >= 288);
        assert_eq!(
            replay.car(job.car).unwrap().load,
            if at >= 288 { job.payload } else { Kg::ZERO }
        );
        let snapshot = replay.checkpoint();
        let resume = |job| {
            UnloadingReplay::restore_with_reload(
                &physical,
                sites(1),
                jobs(),
                job,
                snapshot.bytes(),
                snapshot.digest(),
            )
        };
        let restored = resume(job).unwrap();
        assert_eq!(restored.report(), report);
        assert_eq!(restored.checkpoint(), snapshot);
        assert_eq!(restored.car(job.car), replay.car(job.car));
        assert!(
            resume(ReloadJob {
                assignment: ContentHash::hash(b"order 3"),
                ..job
            })
            .is_err(),
            "changed assignment at {at}"
        );
        assert!(
            UnloadingReplay::restore(
                &physical,
                sites(1),
                jobs(),
                snapshot.bytes(),
                snapshot.digest()
            )
            .is_err()
        );
        if at < 288 {
            assert!(matches!(
                restored.into_reloaded_roster(),
                Err(UnloadingError::SourcePending)
            ));
        }
    }
    let roster = replay.into_reloaded_roster().unwrap();
    assert_eq!(roster.cars().len(), physical.roster().cars().len());
    assert_eq!(
        roster.car(job.car),
        Some(&Car {
            load: job.payload,
            ..empty
        })
    );
    assert_eq!(roster.car(key(3, 1)).unwrap().load, Kg::ZERO);
    assert_eq!(
        roster.consist(key(2, 1)),
        physical.roster().consist(key(2, 1))
    );
    assert_eq!(roster.car(key(3, 3)), physical.roster().car(key(3, 3)));
    for car in physical.roster().cars() {
        assert_eq!(
            roster.location(car.key),
            physical.roster().location(car.key)
        );
    }
    eprintln!(
        "three original cars, one retained consist, one reload, seven exact restarts including a pending unrelated report"
    );
}

#[test]
fn reload_refuses_wrong_custody_stale_keys_and_double_booking_atomically() {
    let physical = source(200, vec![setout(136)]);
    let mut replay = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    replay.run_until(Tick::new(217), 100).unwrap();
    let job = reload(&replay);
    let before = replay.checkpoint();
    let mut stale = job;
    stale.release.oseq += 1;
    let mut early = job;
    early.decision.t = Tick::new(216);
    for invalid in [
        stale,
        early,
        ReloadJob {
            car: key(3, 1),
            ..job
        },
        ReloadJob {
            source: ContentHash::hash(b"different execution"),
            ..job
        },
        ReloadJob {
            assignment: ContentHash::from_bytes([0; 32]),
            ..job
        },
        ReloadJob {
            custodian: RailroadId::new_checked(2),
            ..job
        },
        ReloadJob {
            site: ShipperSiteId::new_checked(20),
            ..job
        },
        ReloadJob {
            placed_at: job.decision.t,
            ..job
        },
        ReloadJob {
            ready_at: job.placed_at,
            ..job
        },
        ReloadJob {
            payload: Kg::ZERO,
            ..job
        },
        ReloadJob {
            payload: Kg::new(u64::MAX),
            ..job
        },
    ] {
        let error = replay.schedule_reload(invalid).unwrap_err();
        assert_eq!(replay.checkpoint(), before, "non-atomic refusal: {error}");
        eprintln!("refused without consuming release: {error}");
    }
    replay.schedule_reload(job).unwrap();
    let pending = replay.checkpoint();
    assert!(matches!(
        replay.schedule_reload(job),
        Err(UnloadingError::InvalidReload {
            reason: "release already assigned",
            ..
        })
    ));
    assert_eq!(replay.checkpoint(), pending);
    let mut busy_jobs = jobs();
    busy_jobs[0].report_delay = DurationMs::ZERO;
    let mut busy = UnloadingReplay::new(&physical, sites(1), busy_jobs).unwrap();
    busy.run_until(Tick::new(177), 100).unwrap();
    let during = ReloadJob {
        placed_at: Tick::new(180),
        ..reload(&busy)
    };
    assert!(matches!(
        busy.schedule_reload(during),
        Err(UnloadingError::InvalidReload {
            reason: "prior facility work still owns a spot",
            ..
        })
    ));
}

#[test]
fn unloads_only_after_setout_and_finite_work_then_reports_empty_later() {
    let physical = source(200, vec![setout(136)]);
    let before = physical.checkpoint();
    let mut replay = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    assert_eq!(replay.run_until(Tick::new(136), 100).unwrap().events, 0);
    assert!(
        replay.car(key(3, 1)).is_none(),
        "future private roster is not an observation"
    );
    let started = replay.run_until(Tick::new(137), 100).unwrap();
    assert_eq!(
        (
            started.started,
            started.busy,
            started.placed,
            started.completed
        ),
        (1, 1, 0, 0)
    );
    let start = replay.starts()[0];
    assert_eq!(start.arrival.car, key(3, 1));
    assert_eq!(start.arrival.committed_by.t, Tick::new(135));
    assert!(start.arrival.committed_by < start.set_out && start.set_out < start.started);
    assert_eq!(start.custodian, RailroadId::new_checked(1));
    assert_eq!(replay.car(key(3, 1)).unwrap().load, Kg::new(200));
    assert_eq!(replay.run_until(Tick::new(147), 100).unwrap().placed, 1);
    assert_eq!(replay.placements()[0].placed.t, Tick::new(147));
    assert_eq!(replay.run_until(Tick::new(176), 100).unwrap().completed, 0);
    assert_eq!(
        replay.car(key(3, 1)).unwrap().load,
        Kg::new(200),
        "placement does not unload freight"
    );

    let completed = replay.run_until(Tick::new(177), 100).unwrap();
    assert_eq!(
        (
            completed.completed,
            completed.started,
            completed.busy,
            completed.reported
        ),
        (1, 2, 1, 0)
    );
    let first = replay.completions()[0];
    assert_eq!(first.unloaded_kg, Kg::new(200));
    assert!(
        first.completed < replay.starts()[1].started,
        "finish frees a spot before same-tick reuse"
    );
    let empty = replay.car(key(3, 1)).unwrap();
    assert_eq!(
        (empty.key, empty.tare, empty.length, empty.load),
        (key(3, 1), Kg::new(100), Mm::new(1_000), Kg::ZERO)
    );
    assert_eq!(replay.car(key(3, 2)).unwrap().load, Kg::new(200));
    assert!(
        replay.releases().is_empty(),
        "physical emptiness does not deliver a report early"
    );

    let zero_lag = replay.run_until(Tick::new(217), 100).unwrap();
    assert_eq!(
        (
            zero_lag.completed,
            zero_lag.reported,
            zero_lag.unloaded_kg,
            zero_lag.busy
        ),
        (2, 1, 400, 0)
    );
    assert_eq!(
        replay.releases()[0].completion.placement.start.arrival.car,
        key(3, 2)
    );
    assert!(replay.releases()[0].reported > replay.releases()[0].completion.completed);
    assert_eq!(
        replay.releases()[0].reported.t,
        replay.releases()[0].completion.completed.t
    );
    replay.run_until(Tick::new(276), 100).unwrap();
    assert_eq!(replay.releases().len(), 1);
    let final_report = replay.run_until(Tick::new(277), 100).unwrap();
    assert_eq!(
        (
            final_report.events,
            final_report.pending,
            final_report.reported
        ),
        (8, 0, 2)
    );
    assert_eq!(replay.releases()[1].reported.t, Tick::new(277));
    assert_eq!(replay.releases()[1].completion, first);
    for released in replay.releases() {
        assert_eq!(
            released.completion.placement.start.custodian,
            RailroadId::new_checked(1)
        );
    }
    assert_eq!(
        physical.checkpoint(),
        before,
        "the historical movement source remains immutable"
    );
    assert_eq!(physical.roster().car(key(3, 1)).unwrap().load, Kg::new(200));
    assert_eq!(
        physical.roster().location(key(3, 1)),
        Some(CarLocation::External(RailroadId::new_checked(1)))
    );
    let finished = replay.checkpoint();
    assert_eq!(replay.step().unwrap(), None);
    assert_eq!(
        replay.checkpoint(),
        finished,
        "repeated observation cannot unload or report twice"
    );
    eprintln!(
        "checked actual arrival/setout, one-spot contention, unchanged identity/custody/tare, 400 kg conserved and delayed/zero-lag empty reports"
    );
}

#[test]
fn additional_spot_reduces_queue_without_changing_work_or_payload() {
    let physical = source(200, vec![setout(136)]);
    let mut one = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    let mut two = UnloadingReplay::new(&physical, sites(2), jobs()).unwrap();
    one.run(100).unwrap();
    two.run(100).unwrap();
    assert_eq!(one.completions()[1].completed.t, Tick::new(217));
    assert_eq!(two.completions()[1].completed.t, Tick::new(177));
    assert_eq!(
        two.starts().iter().map(|s| s.spot).collect::<Vec<_>>(),
        vec![0, 1]
    );
    for completion in two.completions() {
        assert_eq!(
            completion.placement.placed.t.get() - completion.placement.start.started.t.get(),
            10
        );
        assert_eq!(
            completion.completed.t.get() - completion.placement.placed.t.get(),
            30
        );
    }
    assert_eq!(one.report().unloaded_kg, two.report().unloaded_kg);
    assert_ne!(one.input_digest(), two.input_digest());
    eprintln!("checked capacity changes only queue wait; spotting/unloading and mass remain fixed");
}

#[test]
fn resumes_at_every_transition_and_refuses_changed_source_or_work() {
    let physical = source(200, vec![setout(136)]);
    let mut fresh = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    fresh.run(100).unwrap();
    for until in [136, 137, 147, 176, 177, 187, 217, 276, 277] {
        let mut prefix = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
        prefix.run_until(Tick::new(until), 100).unwrap();
        let saved = prefix.checkpoint();
        let mut resumed =
            UnloadingReplay::restore(&physical, sites(1), jobs(), saved.bytes(), saved.digest())
                .unwrap();
        assert_eq!(resumed.report(), prefix.report(), "exact prefix at {until}");
        assert_eq!(resumed.releases(), prefix.releases());
        resumed.run(100).unwrap();
        assert_eq!(
            resumed.checkpoint(),
            fresh.checkpoint(),
            "same final snapshot after prefix {until}"
        );
        assert_eq!(resumed.completions(), fresh.completions());
        assert_eq!(resumed.releases(), fresh.releases());
    }
    let saved = fresh.checkpoint();
    let changed_source = source(201, vec![setout(136)]);
    assert!(
        UnloadingReplay::restore(
            &changed_source,
            sites(1),
            jobs(),
            saved.bytes(),
            saved.digest()
        )
        .is_err()
    );
    let changed_setout = source(200, vec![setout(137)]);
    assert!(
        UnloadingReplay::restore(
            &changed_setout,
            sites(1),
            jobs(),
            saved.bytes(),
            saved.digest()
        )
        .is_err()
    );
    for field in 0..3 {
        let mut changed = jobs();
        match field {
            0 => changed[0].spot_duration = DurationMs::new(11),
            1 => changed[0].unload_duration = DurationMs::new(31),
            _ => changed[0].report_delay = DurationMs::new(101),
        }
        assert!(
            UnloadingReplay::restore(&physical, sites(1), changed, saved.bytes(), saved.digest())
                .is_err()
        );
    }
    let mut altered = saved.bytes().to_vec();
    let byte = altered.len() / 2;
    altered[byte] ^= 1;
    assert!(
        UnloadingReplay::restore(
            &physical,
            sites(1),
            jobs(),
            &altered,
            ContentHash::hash(&altered)
        )
        .is_err(),
        "rehashed state is not trusted"
    );
    eprintln!(
        "checked exact restore at nine boundaries; changed payload/setout/durations/report lag and rehashed state all refused"
    );
}

#[test]
fn canonical_input_order_preserves_source_binding_queue_and_snapshots() {
    let physical = source(200, vec![setout(136)]);
    let mut all_sites = sites(1);
    all_sites.push(UnloadingSite {
        site: ShipperSiteId::new_checked(19),
        anchor: AnchorId::new(30),
        spots: 2,
    });
    let mut ordered = UnloadingReplay::new(&physical, all_sites.clone(), jobs()).unwrap();
    let mut reversed_jobs = jobs();
    reversed_jobs.reverse();
    all_sites.reverse();
    let mut reversed = UnloadingReplay::new(&physical, all_sites, reversed_jobs).unwrap();
    assert_eq!(ordered.input_digest(), reversed.input_digest());
    ordered.run(100).unwrap();
    reversed.run(100).unwrap();
    assert_eq!(ordered.checkpoint(), reversed.checkpoint());
    assert_eq!(ordered.releases(), reversed.releases());
    eprintln!("checked table order cannot change car allocation, event identities or snapshot");
}

#[test]
fn arrival_without_setout_and_pending_or_reused_source_cannot_unload() {
    let mut pending = MovementReplay::with_switches(script(200), vec![setout(136)]).unwrap();
    pending.run_until(Tick::new(135), 100).unwrap();
    assert_eq!(pending.arrivals().count(), 3);
    assert!(matches!(
        UnloadingReplay::new(&pending, sites(1), jobs()),
        Err(UnloadingError::SourcePending)
    ));
    let arrived = source(200, vec![]);
    assert!(
        matches!(UnloadingReplay::new(&arrived, sites(1), jobs()), Err(UnloadingError::MissingSetout(car)) if car == key(3, 1))
    );
    let mut pickup = setout(140);
    pickup.work.set_out.clear();
    pickup.work.pick_up = vec![key(3, 1)];
    let reused = source(200, vec![setout(136), pickup]);
    assert!(
        matches!(UnloadingReplay::new(&reused, sites(1), jobs()), Err(UnloadingError::LaterCarUse(car)) if car == key(3, 1))
    );
    let empty = source(0, vec![setout(136)]);
    assert!(matches!(
        UnloadingReplay::new(&empty, sites(1), jobs()),
        Err(UnloadingError::EmptyCar(_))
    ));
    eprintln!(
        "checked arrival alone, pending later source work, later pickup, and zero payload cannot produce an empty release"
    );
}

#[test]
fn malformed_customer_work_is_refused_before_any_unload_commits() {
    let physical = source(200, vec![setout(136)]);
    let original = physical.checkpoint();
    assert!(matches!(
        UnloadingReplay::new(&physical, sites(0), jobs()),
        Err(UnloadingError::NoSpots(_))
    ));
    let mut duplicate = sites(1);
    duplicate.extend(sites(1));
    assert!(matches!(
        UnloadingReplay::new(&physical, duplicate, jobs()),
        Err(UnloadingError::DuplicateSite(_))
    ));
    let mut work = jobs();
    work.push(work[0]);
    assert!(matches!(
        UnloadingReplay::new(&physical, sites(1), work),
        Err(UnloadingError::DuplicateCar(_))
    ));
    let mut wrong_site = sites(1);
    wrong_site[0].anchor = AnchorId::new(1);
    assert!(matches!(
        UnloadingReplay::new(&physical, wrong_site, jobs()),
        Err(UnloadingError::WrongSite { .. })
    ));
    let mut no_arrival = jobs();
    no_arrival[0].train = key(2, 2);
    assert!(matches!(
        UnloadingReplay::new(&physical, sites(1), no_arrival),
        Err(UnloadingError::MissingArrival { .. })
    ));
    for field in 0..2 {
        let mut zero = jobs();
        if field == 0 {
            zero[1].spot_duration = DurationMs::ZERO;
        } else {
            zero[1].unload_duration = DurationMs::ZERO;
        }
        assert!(matches!(
            UnloadingReplay::new(&physical, sites(1), zero),
            Err(UnloadingError::ZeroWork(_))
        ));
    }
    let mut overflow = jobs();
    overflow[1].report_delay = DurationMs::new(u64::MAX);
    assert!(matches!(
        UnloadingReplay::new(&physical, sites(1), overflow),
        Err(UnloadingError::Overflow)
    ));
    assert_eq!(physical.checkpoint(), original);
    eprintln!(
        "checked capacity, duplicate, wrong source/site, zero duration and overflow refusals leave source unchanged"
    );
}

#[test]
fn final_setout_after_terminal_rehandling_supplies_actual_empty_release() {
    let mut pickup = setout(140);
    pickup.work.set_out.clear();
    pickup.work.pick_up = vec![key(3, 1)];
    let mut final_setout = setout(145);
    final_setout.work.set_out = vec![key(3, 1)];
    let physical = source(200, vec![setout(136), pickup, final_setout]);
    let mut replay = UnloadingReplay::new(&physical, sites(1), jobs()).unwrap();
    replay.run(100).unwrap();
    assert_eq!(
        replay
            .starts()
            .iter()
            .map(|start| (
                start.arrival.car.serial(),
                start.set_out.t.get(),
                start.started.t.get()
            ))
            .collect::<Vec<_>>(),
        vec![(2, 136, 137), (1, 145, 177)],
        "the car must join the customer queue at its final real setout, after rehandling"
    );
    assert_eq!(replay.report().unloaded_kg, 400);
    assert_eq!(replay.releases().len(), 2);
    assert_eq!(
        replay.releases()[1].completion.placement.start.set_out.t,
        Tick::new(145)
    );
    eprintln!(
        "checked final authentic setout after pickup/rehandling; no early customer slot or duplicated payload removal"
    );
}

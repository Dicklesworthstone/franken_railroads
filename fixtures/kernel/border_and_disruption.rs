//! Synthetic two-jurisdiction route. Used by both the scheduler integration
//! tests and the offline producer. Expected outputs live in the consumers.
use frr_core::{
    ContentHash,
    key::{EntityKindRegistry, InfraChangeId, RailroadId, SegId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    service::{
        BorderCrossingId, BorderDispositionId, BorderFilingId, BorderInput, BorderInputBody,
        CustomsAuthority, CustomsDisposition, EvidenceId, EvidenceRef,
    },
    time::{ScenarioEpoch, UtcMillis},
};
use frr_crew::hos::{
    ActivityKind, ActivityRecord, ExceptionKind, Jurisdiction, LocRef, OpenActivity, TerminalId,
    TourId,
};
use frr_kernel::{
    EntityKey, EventKey, Phase, Tick,
    entity::{Car, Consist, EntityRoster},
    frontier::FrontierLimits,
    movement::{MovementReplay, MovementScript, MovementStage, RunStep, TrackResource, TrainRun},
    passage::{
        Crossing, Delivery, Duty, ExoEvent, InfraChange, Manifest, Relief, TABLE_VERSION, TrainKey,
    },
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};

pub fn key(kind: u8, id: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(kind).unwrap(), id).unwrap()
}
pub fn train(id: u64) -> TrainKey {
    TrainKey::try_from(key(2, id)).unwrap()
}

fn track(id: u32, a: u128, b: u128) -> TrackResource {
    let from = AnchorId::new(a);
    let to = AnchorId::new(b);
    let length = Mm::new(40_000);
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([19; 32])),
        from,
        to,
        u64::from(id),
        Mm::ZERO,
        length,
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(ContentHash::hash(&id.to_be_bytes())),
    };
    TrackResource {
        unit: UnitId::new_checked(id),
        from,
        to,
        span: SpanRef::linear(link, Mm::ZERO, length, TrackSlot::Main(1)).unwrap(),
    }
}

fn step(r: &TrackResource, enter: i64, exit: i64, clear: i64) -> RunStep {
    RunStep {
        unit: r.unit,
        from: r.from,
        to: r.to,
        enter: Tick::new(enter),
        exit: Tick::new(exit),
        clear: Tick::new(clear),
    }
}

pub fn motion(until: i64, revisit: bool) -> MovementReplay {
    let mut resources = vec![
        track(11, 1, 2),
        track(12, 2, 3),
        track(13, 4, 5),
        track(14, 6, 7),
    ];
    let mut steps = vec![
        step(&resources[0], 20, 65, 68),
        step(&resources[1], 65, 90, 94),
    ];
    if revisit {
        resources.push(track(15, 3, 1));
        steps.extend([
            step(&resources[4], 90, 110, 114),
            step(&resources[0], 110, 120, 125),
        ]);
    }
    // The other trains have entered separate units. Their planned exits
    // are beyond the observed prefix, so a stop can be issued at tick 60.
    let paths = [
        steps,
        vec![step(&resources[2], 25, 130, 135)],
        vec![step(&resources[3], 25, 131, 136)],
    ];
    let runs = paths
        .into_iter()
        .zip(1..=3)
        .map(|(steps, n)| TrainRun {
            train: key(2, n),
            railroad: RailroadId::new_checked(1),
            steps,
        })
        .collect();
    let roster = EntityRoster::new(
        (1..=3).map(|n| Car {
            key: key(3, n),
            tare: Kg::new(200),
            load: Kg::new(400),
            length: Mm::new(1_000),
        }),
        (1..=3).map(|n| Consist {
            train: key(2, n),
            cars: vec![key(3, n)],
        }),
        [],
    )
    .unwrap();
    let mut replay = MovementReplay::new(MovementScript {
        input: ContentHash::hash(b"BDX-0126 synthetic movements"),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), ContentHash::hash(b"fixed UTC fixture")),
        resources,
        roster,
        runs,
    })
    .unwrap();
    replay.run_until(Tick::new(until), 100).unwrap();
    replay
}

fn document(id: u32, issued: i64, kind: CustomsDisposition) -> BorderInput {
    BorderInput {
        issued_at: Tick::new(issued),
        issuer: CustomsAuthority::Cbsa,
        jurisdiction: Jurisdiction::Ca,
        anchor: EvidenceRef {
            id: EvidenceId::new(id),
            version: 1,
        },
        body: BorderInputBody::Disposition {
            id: BorderDispositionId::new(id),
            filing: BorderFilingId::new(17),
            shipment_rev: 4,
            cars: vec![key(3, 1)],
            kind,
            supersedes: (id == 2).then_some(BorderDispositionId::new(1)),
        },
    }
}

pub fn manifest(
    motion: &MovementReplay,
    relief: bool,
    paperwork: Option<i64>,
    disruptions: bool,
) -> Manifest {
    let scenario = key(1, 7);
    let train_key = key(2, 1);
    let employee = key(8, 1);
    let facts = ActivityRecord {
        employee,
        activity: ActivityKind::Operating { train: train_key },
        from: Tick::new(20),
        to: Tick::new(90),
        carrier: RailroadId::new_checked(1),
        tour: TourId(1),
        job: None,
        jurisdiction: Jurisdiction::Us,
        location: LocRef::OnLine(SegId::new_checked(11)),
        release: None,
        cause: None,
    };
    let open = OpenActivity {
        facts,
        opened_by: EventKey {
            t: facts.from,
            round: 0,
            phase: Phase::Crew,
            target: employee,
            origin: scenario,
            oseq: 0,
        },
    };
    let mut prior = vec![
        ActivityRecord {
            from: Tick::new(-100),
            to: Tick::new(-10),
            activity: ActivityKind::Rest {
                at: TerminalId(4),
                accommodation: true,
            },
            ..facts
        },
        ActivityRecord {
            from: Tick::new(-10),
            to: facts.from,
            activity: ActivityKind::AdministrativeHandover,
            ..facts
        },
    ];
    let mut reliefs = Vec::new();
    if relief {
        // The relief employee's own handover overlaps the outbound
        // employee's operating duty and ends at the physical passage.
        prior.push(ActivityRecord {
            employee: key(8, 2),
            tour: TourId(7),
            activity: ActivityKind::AdministrativeHandover,
            from: Tick::new(45),
            to: Tick::new(65),
            jurisdiction: Jurisdiction::Ca,
            location: LocRef::OnLine(SegId::new_checked(12)),
            ..facts
        });
        let physical = motion
            .observations()
            .find(|(_, e)| {
                e.train == train_key && e.step == 0 && e.stage == MovementStage::HeadExit
            })
            .unwrap()
            .0;
        reliefs.push(Relief {
            physical,
            incoming: ActivityRecord {
                employee: key(8, 2),
                tour: TourId(7),
                from: physical.t,
                jurisdiction: Jurisdiction::Ca,
                location: LocRef::OnLine(SegId::new_checked(12)),
                ..facts
            },
        });
    }
    let mut deliveries = vec![
        Delivery {
            at: Tick::new(30),
            target: scenario,
            event: ExoEvent::Weather { cell: 4 },
        },
        Delivery {
            at: Tick::new(45),
            target: employee,
            event: ExoEvent::MarkOff { employee },
        },
    ];
    let mut border = Vec::new();
    if let Some(at) = paperwork {
        border.push(document(1, 32, CustomsDisposition::Released));
        border.push(document(2, 69, CustomsDisposition::Held));
        deliveries.push(Delivery {
            at: Tick::new(at),
            target: scenario,
            event: ExoEvent::Border { input: 0 },
        });
        deliveries.push(Delivery {
            at: Tick::new(70),
            target: scenario,
            event: ExoEvent::Border { input: 1 },
        });
    }
    let change = InfraChangeId::new_checked(91);
    if disruptions {
        deliveries.push(Delivery {
            at: Tick::new(60),
            target: key(2, 2),
            event: ExoEvent::Infra { change },
        });
        deliveries.push(Delivery {
            at: Tick::new(60),
            target: key(2, 3),
            event: ExoEvent::Emergency {
                class: ExceptionKind::Derailment,
            },
        });
    }
    Manifest {
        version: TABLE_VERSION,
        scenario,
        limits: FrontierLimits::DEFAULT,
        crossings: vec![Crossing {
            crossing: BorderCrossingId::new(23),
            unit: UnitId::new_checked(11),
            from: AnchorId::new(1),
            to: AnchorId::new(2),
            leaving: Jurisdiction::Us,
            entering: Jurisdiction::Ca,
        }],
        duties: vec![Duty {
            prior,
            open,
            reliefs,
        }],
        changes: vec![InfraChange {
            id: change,
            train: train(2),
            unit: UnitId::new_checked(13),
        }],
        weather_cells: vec![4, 8],
        border,
        deliveries,
    }
}

//! Real registry revisions, synthetic intervals and ordered Train Sheet inputs.
mod common;
use common::*;
use frr_assets::{
    Asset, AssetRegistry, MappedSpan, MappingLineage, RecordTime, SpanMapping, TimeBound,
    ValidWindow,
};
use frr_claim::FixtureEvidence;
use frr_core::key::{Sha256, SnapshotId};
use frr_degrade::*;
use frr_net_schema::{AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry};

const MILE: u64 = 1_609_344;
const MASS: i128 = 120_000;

fn cut(n: u64) -> RecordTime {
    RecordTime {
        ledger_position: n,
        anchor: hash(n),
    }
}

fn slot(n: u8) -> TrackSlotRef {
    let key = LinkBirthKey::generated(
        SnapshotId(Sha256([7; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        1,
        Mm::ZERO,
        Mm::new(3 * MILE),
    )
    .unwrap();
    TrackSlotRef {
        network: TwinVersionRef {
            seq: 1,
            root: hash(1),
        },
        link: LinkVersionRef {
            link: LinkIdRegistry::default().mint(&key).unwrap(),
            geometry_version: GeometryVersionId::new(hash(2)),
        },
        track: TrackSlot::Main(n),
    }
}

fn span(s: TrackSlotRef, start: u64, end: u64) -> SpanCoverage {
    SpanCoverage::linear(s.link, Mm::new(start), Mm::new(end), s.track).unwrap()
}

fn mapping(n: u64, kind: AssetKind, tracks: &[TrackSlotRef]) -> (Asset, SpanMapping) {
    let valid = ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(0)),
        TimeBound::Exact(UtcMillis::new(1_000)),
    )
    .unwrap();
    let record = Asset {
        id: asset(n),
        kind,
        parent: None,
        installed: Some(installation(n)),
        physical_spec: None,
        responsibility: None,
        valid,
        recorded_at: cut(n),
    };
    let role = match kind {
        AssetKind::Turnout => SpanRole::ServedByAsset,
        AssetKind::TieCohort => SpanRole::SupportedByAsset,
        _ => SpanRole::InstalledOn,
    };
    let coverage = tracks
        .iter()
        .map(|&s| MappedSpan {
            span: span(s, 0, 3 * MILE),
            role,
        })
        .collect();
    let m = SpanMapping {
        id: MappingVersionId(n),
        asset: record.id,
        installation: record.installed,
        network_version: tracks[0].network,
        coverage,
        valid,
        recorded_at: record.recorded_at,
        evidence: vec![],
        lineage: MappingLineage::Initial,
    };
    (record, m)
}

fn one_rail() -> AssetRegistry {
    let (rail, map) = mapping(1, AssetKind::Rail, &[slot(1)]);
    let mut reg = AssetRegistry::default();
    reg.register(rail, Some(map)).unwrap();
    reg
}

fn designation(s: TrackSlotRef) -> Designation {
    Designation {
        id: DesignationId(7),
        slot: s,
        coverage: span(s, 0, 3 * MILE),
        from: event(0, 0),
        to: event(100, 0),
    }
}

fn delta(n: u64, time: i64, s: TrackSlotRef) -> PassageDelta {
    PassageDelta {
        passage: PassageId(n),
        witness: CrossingWitnessRef(hash(n)),
        slot: s,
        coverage: span(s, 0, MILE),
        crossing_mass_kg: MASS,
        axle_basis: AxleBasis(vec![AxleGroup {
            count: 4,
            kg_per_axle: 30_000,
        }]),
        mapping: MappingVersionId(1),
        at: event(time, n),
    }
}

fn period(s: TrackSlotRef, miles: i128, axles: u64) -> PeriodSummary {
    PeriodSummary {
        slot: s,
        from: event(0, 0),
        to: event(100, 0),
        gross_kg_mm: MASS * i128::from(MILE) * miles,
        axles,
    }
}

fn reset(s: TrackSlotRef) -> ClockReset {
    ClockReset {
        work: CompletedWorkId::new_checked(5),
        kind: ClockKind::ValidSearch,
        at: event(20, 2),
        installation: installation(1),
        mapping: MappingVersionId(1),
        slot: s,
        coverage: span(s, MILE / 4, MILE / 2),
    }
}

fn with_registry<R>(
    reg: &AssetRegistry,
    revision: u64,
    rows: &[Designation],
    read: impl FnOnce(&ExposureContext<'_>) -> R,
) -> R {
    let view = reg.view(cut(revision)).unwrap();
    let proof = FixtureEvidence::new();
    read(&ExposureContext {
        assets: &view,
        evidence: &proof,
        epoch: UtcMillis::new(0),
        designations: rows,
    })
}

#[test]
fn mass_distance_exact_on_disjoint_coverage() {
    let s = slot(1);
    let mut ledger = ExposureLedger::default();
    let first = delta(1, 10, s);
    let second = PassageDelta {
        coverage: span(s, MILE, 3 * MILE),
        at: event(11, 1),
        ..first.clone()
    };
    with_registry(&one_rail(), 1, &[designation(s)], |ctx| {
        ledger
            .post(ctx, period(s, 3, 4), &[first, second], &[])
            .unwrap();
    });
    let profile = ledger
        .profile(installation(1), s, span(s, 0, 3 * MILE), event(12, 0))
        .unwrap();
    assert_eq!(profile.len(), 2);
    assert_eq!(profile[0].total.passed_kg, MASS);
    assert_eq!(profile[1].total.passed_kg, MASS);
    assert_eq!(profile[0].total.gross_kg_mm, MASS * i128::from(MILE));
    assert_eq!(
        profile[1].total.gross_kg_mm,
        2 * profile[0].total.gross_kg_mm
    );
    assert_eq!(30 * KG_PER_MGT, 27_215_542_200);
    eprintln!("same passage on disjoint 1- and 2-mile coverages: {profile:?}");
}

#[test]
fn period_summary_equals_delta_sum() {
    let s = slot(1);
    let mut deltas: Vec<_> = (1..=50).map(|n| delta(n, n as i64, s)).collect();
    let summary = period(s, 50, 200);
    with_registry(&one_rail(), 1, &[designation(s)], |ctx| {
        let mut ledger = ExposureLedger::default();
        let mut drift = deltas.clone();
        drift[27].crossing_mass_kg += 1;
        drift[27].axle_basis = AxleBasis(vec![
            AxleGroup {
                count: 3,
                kg_per_axle: 30_000,
            },
            AxleGroup {
                count: 1,
                kg_per_axle: 30_001,
            },
        ]);
        assert_eq!(
            ledger.post(ctx, summary, &drift, &[]),
            Err(ExposureError::Summary {
                gross_kg_mm: summary.gross_kg_mm + i128::from(MILE),
                axles: 200
            })
        );
        let short = PeriodSummary {
            axles: 199,
            ..summary
        };
        assert!(matches!(
            ledger.post(ctx, short, &deltas, &[]),
            Err(ExposureError::Summary { axles: 200, .. })
        ));
        deltas.swap(1, 2);
        assert_eq!(
            ledger.post(ctx, summary, &deltas, &[]),
            Err(ExposureError::TimeOrder)
        );
        deltas.swap(1, 2);
        assert_eq!(
            ledger,
            ExposureLedger::default(),
            "rejected periods cannot advance any clock"
        );
        ledger.post(ctx, summary, &deltas, &[]).unwrap();
        assert_eq!(ledger.periods(), &[summary]);
        assert_eq!(ledger.common(), deltas);
        assert_eq!(
            ledger.usage_kg_mm(installation(1)).unwrap(),
            summary.gross_kg_mm
        );
        eprintln!(
            "50 source crossings, 200 axles: {summary:?}, 1kg drift and short axle count refused"
        );
    });
}

#[test]
fn duplicate_turnout_projection_rejected() {
    let (s, t) = (slot(1), slot(2));
    let (turnout, map) = mapping(1, AssetKind::Turnout, &[s, t]);
    let mut reg = AssetRegistry::default();
    reg.register(turnout, Some(map)).unwrap();
    with_registry(&reg, 1, &[designation(s), designation(t)], |ctx| {
        let mut ledger = ExposureLedger::default();
        ledger
            .post(ctx, period(s, 1, 4), &[delta(1, 2, s)], &[])
            .unwrap();
        let before = ledger.clone();
        assert_eq!(
            ledger.post(ctx, period(t, 1, 4), &[delta(1, 3, t)], &[]),
            Err(ExposureError::DuplicateProjection(
                PassageId(1),
                installation(1)
            ))
        );
        assert_eq!(ledger, before);
        ledger
            .post(ctx, period(t, 1, 4), &[delta(2, 3, t)], &[])
            .unwrap();
        eprintln!("a second train can use the other turnout leg. One passage cannot claim both.");
    });
}

#[test]
fn common_ledger_counts_once() {
    let s = slot(1);
    let mut reg = one_rail();
    for (id, kind) in [(2, AssetKind::Rail), (3, AssetKind::TieCohort)] {
        let (record, map) = mapping(id, kind, &[s]);
        reg.register(record, Some(map)).unwrap();
    }
    with_registry(&reg, 3, &[designation(s)], |ctx| {
        let mut ledger = ExposureLedger::default();
        let train = delta(1, 10, s);
        ledger
            .post(ctx, period(s, 1, 4), std::slice::from_ref(&train), &[])
            .unwrap();
        assert_eq!(ledger.common().len(), 1);
        assert_eq!(ledger.projections().len(), 3);
        for n in 1..=3 {
            assert_eq!(
                ledger.usage_kg_mm(installation(n)).unwrap(),
                period(s, 1, 4).gross_kg_mm
            );
        }
        let mut duplicate = ExposureLedger::default();
        let rail2 = PassageDelta {
            mapping: MappingVersionId(2),
            ..train.clone()
        };
        assert_eq!(
            duplicate.post(ctx, period(s, 2, 8), &[train, rail2], &[]),
            Err(ExposureError::DuplicatePassage(PassageId(1)))
        );
        // Feed the actual resolved rail projection into its condition law.
        let prior = PRIOR_SOURCES[0]
            .compile(AssetKind::Rail, Regime::Reference)
            .unwrap();
        let law = prior
            .load(&query(&prior, Timing::AtomicAtEnd), None)
            .unwrap();
        let start = law.initial(event(0, 0), ConditionCellId(0)).unwrap();
        let projection = ledger
            .projections()
            .iter()
            .find(|p| p.asset == asset(1))
            .unwrap();
        let exposure = law.passage(start.as_of, projection, &[]).unwrap();
        let updated = law
            .advance::<Inspection>(&start, &exposure, &[], &DrawKeys::default())
            .unwrap();
        assert_eq!(updated.next.thresholds[0].accrued, MASS);
        eprintln!(
            "one common passage, two rails and tie support. Condition received {MASS} kg once."
        );
    });
}

#[test]
fn split_at_partial_search_boundary() {
    let s = slot(1);
    let search = reset(s);
    with_registry(&one_rail(), 1, &[designation(s)], |ctx| {
        let run = |order| {
            let mut ledger = ExposureLedger::default();
            ledger
                .post(ctx, period(s, 1, 4), &[delta(order, 20, s)], &[search])
                .unwrap();
            let intervals = ledger
                .profile(installation(1), s, span(s, 0, MILE), event(21, 0))
                .unwrap();
            assert_eq!(intervals.len(), 3);
            assert!(intervals[0].clocks.is_empty() && intervals[2].clocks.is_empty());
            assert_eq!(intervals[1].total.gross_kg_mm, MASS * i128::from(MILE / 4));
            assert_eq!(intervals[1].interval.start_mm, MILE / 4);
            assert_eq!(intervals[1].interval.end_mm, MILE / 2);
            intervals[1].clocks[&ClockKind::ValidSearch]
        };
        assert_eq!(run(1).since.passed_kg, 0);
        assert_eq!(run(3).since.passed_kg, MASS);
        let mut ledger = ExposureLedger::default();
        assert_eq!(
            ledger.post(ctx, period(s, 1, 4), &[delta(2, 20, s)], &[search]),
            Err(ExposureError::TimeOrder)
        );
        assert_eq!(
            ledger.post(
                ctx,
                period(s, 1, 4),
                &[delta(1, 20, s)],
                &[ClockReset {
                    installation: installation(2),
                    ..search
                }]
            ),
            Err(ExposureError::InvalidReset)
        );
        assert_eq!(
            ledger.post(
                ctx,
                period(s, 1, 4),
                &[delta(1, 20, s)],
                &[ClockReset {
                    kind: ClockKind::Tamp,
                    ..search
                }]
            ),
            Err(ExposureError::InvalidReset)
        );
        assert_eq!(ledger, ExposureLedger::default());
        eprintln!(
            "20ms, order 1 or 3 either side of valid search #2. Clock covers only 1/4 to 1/2 mile."
        );
    });
}

#[test]
fn coalescing_preserves_crossing_order() {
    let train = [1, 3].map(|i| LoadWindow {
        first: event(11, i),
        last: event(11, i),
        kg: 60_000,
    });
    let inspection = event(11, 2);
    assert_eq!(
        coalesce(&train, &[60_000], &[inspection]),
        Ok(Coalescing::Refine { at: event(11, 1) })
    );
    let unresolved = LoadWindow {
        first: event(11, 1),
        last: event(11, 3),
        kg: MASS,
    };
    assert_eq!(
        coalesce(&[unresolved], &[60_000], &[inspection]),
        Ok(Coalescing::Insufficient { window: unresolved })
    );
    assert_eq!(
        coalesce(&[unresolved], &[60_000], &[]),
        Ok(Coalescing::Insufficient { window: unresolved })
    );
    assert_eq!(
        coalesce(&train, &[MASS + 1], &[]),
        Ok(Coalescing::Certified {
            at: event(11, 3),
            kg: MASS
        })
    );
    assert_eq!(
        coalesce(&train, &[MASS], &[]),
        Ok(Coalescing::Certified {
            at: event(11, 3),
            kg: MASS
        })
    );
    assert_eq!(
        coalesce(&train, &[MASS + 1], &[inspection]),
        Ok(Coalescing::Refine { at: event(11, 1) })
    );
    eprintln!(
        "resolved train can refine at 60,000 kg. Unresolved consist at inspection is insufficient."
    );
}

#[test]
fn retained_installation_and_designation() {
    let s = slot(1);
    let mut reg = one_rail();
    let (mut new, mut map) = mapping(2, AssetKind::Rail, &[s]);
    new.id = asset(1);
    new.valid = ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(40)),
        TimeBound::Exact(UtcMillis::new(1_000)),
    )
    .unwrap();
    map.asset = new.id;
    map.valid = new.valid;
    map.lineage = MappingLineage::Renewal {
        retired: vec![installation(1)],
        work: CompletedWorkId::new_checked(8),
    };
    reg.renew(new, map).unwrap();
    let rows = [
        Designation {
            coverage: span(s, 0, MILE / 2),
            ..designation(s)
        },
        Designation {
            coverage: span(s, MILE / 2, 3 * MILE),
            id: DesignationId(8),
            ..designation(s)
        },
    ];
    with_registry(&reg, 2, &rows, |ctx| {
        let mut ledger = ExposureLedger::default();
        let before = delta(1, 39, s);
        let after = delta(2, 40, s);
        assert_eq!(
            ledger.post(ctx, period(s, 2, 8), &[before.clone(), after.clone()], &[]),
            Err(ExposureError::InactiveMapping(MappingVersionId(1)))
        );
        let fresh = PassageDelta {
            mapping: MappingVersionId(2),
            ..after
        };
        let old_search = ClockReset {
            at: event(41, 0),
            ..reset(s)
        };
        assert_eq!(
            ledger.post(
                ctx,
                period(s, 2, 8),
                &[before.clone(), fresh.clone()],
                &[old_search]
            ),
            Err(ExposureError::InactiveMapping(MappingVersionId(1)))
        );
        assert_eq!(ledger, ExposureLedger::default());
        ledger
            .post(ctx, period(s, 2, 8), &[before, fresh], &[reset(s)])
            .unwrap();
        for n in [1, 2] {
            assert_eq!(
                ledger.usage_kg_mm(installation(n)).unwrap(),
                MASS * i128::from(MILE)
            );
            let intervals = ledger
                .profile(installation(n), s, span(s, 0, MILE), event(41, 1))
                .unwrap();
            assert_eq!(
                intervals[0].by_designation[&DesignationId(7)].passed_kg,
                MASS
            );
            assert_eq!(
                intervals.last().unwrap().by_designation[&DesignationId(8)].passed_kg,
                MASS
            );
            assert_eq!(intervals.iter().any(|i| !i.clocks.is_empty()), n == 1);
        }
        eprintln!(
            "40ms relay, retained old mass, designation split 0.5 mile, no inherited work clock"
        );
    });
}

#[test]
fn ambiguous_mapping_and_overflow_leave_previous_period_intact() {
    let s = slot(1);
    let reg = one_rail();
    let mut ledger = ExposureLedger::default();
    let first = PeriodSummary {
        to: event(10, 0),
        ..period(s, 1, 4)
    };
    let second = PeriodSummary {
        from: first.to,
        ..period(s, 1, 4)
    };
    with_registry(&reg, 1, &[designation(s)], |ctx| {
        ledger.post(ctx, first, &[delta(1, 1, s)], &[]).unwrap();
    });
    let original = ledger.clone();
    with_registry(&reg, 1, &[designation(s), designation(s)], |ctx| {
        assert_eq!(
            ledger.post(ctx, second, &[delta(2, 20, s)], &[]),
            Err(ExposureError::DesignationOverlap)
        );
    });
    with_registry(&reg, 1, &[], |ctx| {
        assert_eq!(
            ledger.post(ctx, second, &[delta(2, 20, s)], &[]),
            Err(ExposureError::DesignationGap)
        );
    });
    with_registry(&reg, 1, &[designation(s)], |ctx| {
        let huge = PassageDelta {
            crossing_mass_kg: i128::MAX,
            axle_basis: AxleBasis(vec![AxleGroup {
                count: 1,
                kg_per_axle: i128::MAX,
            }]),
            ..delta(2, 20, s)
        };
        assert_eq!(
            ledger.post(ctx, second, &[huge], &[]),
            Err(ExposureError::Overflow)
        );
        assert_eq!(
            ledger.post(ctx, second, &[delta(1, 20, s)], &[]),
            Err(ExposureError::DuplicatePassage(PassageId(1)))
        );
    });
    assert_eq!(ledger, original);
    eprintln!(
        "no partial append on missing/overlapping designation, overflow or cross-period replay"
    );
}

#[test]
fn unchanged_geometry_survives_new_edition() {
    let s = slot(1);
    let t = TrackSlotRef {
        network: TwinVersionRef {
            seq: 2,
            root: hash(2),
        },
        ..s
    };
    let mut reg = one_rail();
    let mut ledger = ExposureLedger::default();
    let first = PeriodSummary {
        to: event(30, 0),
        ..period(s, 1, 4)
    };
    with_registry(&reg, 1, &[designation(s)], |ctx| {
        ledger
            .post(ctx, first, &[delta(1, 10, s)], &[reset(s)])
            .unwrap();
    });
    let before = ledger.clone();
    let (_, mut revised) = mapping(1, AssetKind::Rail, &[t]);
    revised.network_version = t.network;
    revised.recorded_at = cut(2);
    revised.id = MappingVersionId(2);
    revised.lineage = MappingLineage::Remapped {
        prior: MappingVersionId(1),
    };
    reg.remap(revised).unwrap();
    let second = PeriodSummary {
        from: first.to,
        ..period(t, 1, 4)
    };
    let next = |n| PassageDelta {
        mapping: MappingVersionId(2),
        ..delta(n, 40, t)
    };
    with_registry(&reg, 2, &[designation(t)], |ctx| {
        assert_eq!(
            ledger.post(ctx, second, &[next(1)], &[]),
            Err(ExposureError::DuplicatePassage(PassageId(1)))
        );
        let stale = ClockReset {
            at: event(31, 0),
            mapping: MappingVersionId(2),
            ..reset(t)
        };
        assert_eq!(
            ledger.post(ctx, second, &[next(2)], &[stale]),
            Err(ExposureError::InvalidReset)
        );
        assert_eq!(ledger, before);
        ledger.post(ctx, second, &[next(2)], &[]).unwrap();
        let history = ledger
            .profile(installation(1), t, span(t, 0, MILE), event(41, 0))
            .unwrap();
        assert_eq!(history[1].total.passed_kg, 2 * MASS);
        assert_eq!(
            history[1].clocks[&ClockKind::ValidSearch].since.passed_kg,
            MASS
        );
    });
    eprintln!(
        "network edition 2 retained the first crossing and search. Replayed work and passage refused."
    );
}

#[test]
fn shared_search_on_both_rails_and_wrapped_crossing() {
    let s = slot(1);
    let mut reg = AssetRegistry::default();
    let circular = |a, b| {
        SpanCoverage::circular(s.link, Mm::new(a), Mm::new(b), Mm::new(3 * MILE), s.track).unwrap()
    };
    let full = circular(0, 3 * MILE);
    for n in [1, 2] {
        let (rail, mut map) = mapping(n, AssetKind::Rail, &[s]);
        map.coverage[0].span = full;
        reg.register(rail, Some(map)).unwrap();
    }
    let rows = [Designation {
        coverage: full,
        ..designation(s)
    }];
    with_registry(&reg, 2, &rows, |ctx| {
        let mut ledger = ExposureLedger::default();
        let both = [1, 2].map(|n| ClockReset {
            coverage: circular(5 * MILE / 2, MILE / 2),
            installation: installation(n),
            mapping: MappingVersionId(n),
            ..reset(s)
        });
        let train = PassageDelta {
            coverage: circular(2 * MILE, MILE),
            ..delta(1, 30, s)
        };
        assert_eq!(
            ledger.post(
                ctx,
                period(s, 2, 4),
                std::slice::from_ref(&train),
                &[both[0], both[0]]
            ),
            Err(ExposureError::InvalidReset)
        );
        ledger.post(ctx, period(s, 2, 4), &[train], &both).unwrap();
        assert_eq!(ledger.common().len(), 1);
        for n in [1, 2] {
            let profile = ledger
                .profile(installation(n), s, full, event(40, 0))
                .unwrap();
            let searched: i128 = profile
                .iter()
                .filter_map(|p| p.clocks.get(&ClockKind::ValidSearch))
                .map(|c| c.since.gross_kg_mm)
                .sum();
            assert_eq!(searched, MASS * i128::from(MILE));
            assert_eq!(
                ledger.usage_kg_mm(installation(n)).unwrap(),
                2 * MASS * i128::from(MILE)
            );
        }
        eprintln!(
            "wrapped two-mile crossing, one shared one-mile search on both rails, exact seam accounting"
        );
    });
}

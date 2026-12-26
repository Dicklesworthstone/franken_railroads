#![cfg(test)]

use super::*;
use crate::{
    generated::{Draw, Infra, InfraProvenance, Row, generate_world},
    movement::inference::MovementLeg,
};
use frr_core::{
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    key::{EntityKindRegistry, Sha256, SnapshotId},
    lane::Taint,
    quantity::Mm,
    time::CivilDate,
};
use frr_net_schema::{
    AnchorId, ProjectionReceipt, SidingKey, TopologyLineage,
    rights::{DirectedSpan, TravelDirection},
};
use std::collections::{BTreeMap, BTreeSet};

fn scorer(store: &Evaluator) -> Recipient {
    store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"T-YC-5 test reader"),
        },
        Role::Scorer,
    )
}

#[test]
fn tyc5_start_cases_registered() {
    let mut store = Evaluator::default();
    let score = scorer(&store);
    let fresh = start_case(&mut store, Start::FreshCounts, false).unwrap();
    let stale = start_case(&mut store, Start::StaleBatch, false).unwrap();
    let replay = start_case(&mut store, Start::StaleBatch, true).unwrap();
    let a = &fresh.observations;
    let b = &stale.observations;
    let c = &replay.observations;
    assert_eq!(a.skeleton, b.skeleton);
    assert_eq!(fresh.spans, stale.spans);
    assert_eq!(a.counts, [1, 1]);
    assert_eq!(a.counts, b.counts);
    assert_eq!(a.counts_as_of_ms, a.issued_ms);
    assert_eq!(b.issued_ms - b.counts_as_of_ms, 86_400_000);
    assert_eq!(
        a.anchor,
        Some(Anchor {
            segment: 0,
            weighed_ms: 900_000,
            gross_kg: 240_000
        })
    );
    assert!(b.anchor.is_none());
    assert_eq!(a.county_kg_mm, 520_000_000_000);
    assert_eq!(a.county_kg_mm, b.county_kg_mm);
    assert_eq!(a.system_kg_mm, b.system_kg_mm);
    assert_eq!(a.county_kg_mm, a.system_kg_mm);
    assert_eq!(a.density_histogram_kg, [240_000, 280_000]);
    assert_eq!(a.density_histogram_kg, b.density_histogram_kg);
    assert_eq!(
        *c,
        Observations {
            counts_as_of_ms: b.issued_ms,
            ..b.clone()
        }
    );
    let mut roots = Vec::new();
    for (case, masses) in [
        (&fresh, [240_000, 280_000]),
        (&stale, [280_000, 240_000]),
        (&replay, [280_000, 240_000]),
    ] {
        let key = store.open(&score, &case.world).unwrap();
        let table = key.movements.unwrap();
        for (span, kg) in case.spans.iter().zip(masses) {
            assert_eq!(
                table
                    .rows()
                    .iter()
                    .find(|r| r.passage.span == *span)
                    .unwrap()
                    .gross_mass
                    .get(),
                kg
            );
        }
        assert_eq!(
            key.roots.observations,
            Digest::hash(&serde_json::to_vec(&case.observations).unwrap())
        );
        eprintln!(
            "T-YC-5 {:?} {:?} {:?}",
            case.observations,
            table.digest().unwrap(),
            key.roots
        );
        roots.push(key.roots);
    }
    assert_ne!(roots[0].truth, roots[1].truth);
    assert_eq!(roots[1].truth, roots[2].truth);
    assert_eq!(roots[1].namespace, roots[2].namespace);
    assert_ne!(roots[1].observations, roots[2].observations);
    assert_ne!(stale.world.commitment(), replay.world.commitment());

    // Distinguish real replay from relabeling the copied count as fresh.
    let (mut altered, _) = Family::registered(Start::StaleBatch).unwrap();
    altered.card.copied_counts = Some([7, 2]);
    let table = store.open(&score, &stale.world).unwrap().movements.unwrap();
    assert_eq!(altered.observe(table, false).unwrap().counts, [7, 2]);
    assert_eq!(altered.observe(table, true).unwrap().counts, [1, 1]);
    let (anchor, _) = Family::registered(Start::FreshCounts).unwrap();
    assert!(
        anchor.observe(table, false).is_err(),
        "inconsistent anchor overwritten"
    );
}

#[test]
fn streams_stable() {
    let mut store = Evaluator::default();
    let case = start_case(&mut store, Start::FreshCounts, false).unwrap();
    let (_, scope) = store.mirror_scope(&case.world).unwrap();
    let streams = &scope.streams;
    let (f, spec) = Family::registered(Start::FreshCounts).unwrap();
    let mut rows = rows::Inputs::new(&f, streams).unwrap();
    let run = |rows: &rows::Inputs| {
        let mut legs = rows.legs();
        for leg in &mut legs {
            leg.window.end = Tick::new(HOUR);
        }
        rows.bind(&f.graph, &legs).generate(streams)
    };
    let original = run(&rows).unwrap();
    let mut entities = Entities::new(f.graph.digest());
    let other = entities
        .mint(
            1,
            EntityKindRegistry::built_in().unwrap().kind(3).unwrap(),
            Digest::hash(b"other car"),
        )
        .unwrap();
    let word = streams
        .draws(Process::Demand)
        .unwrap()
        .word(other, 0)
        .unwrap();
    rows.demand
        .insert(0, Row::new(other, Draw { ordinal: 0, word }));
    let actual = run(&rows).unwrap();
    assert_eq!(original.digest().unwrap(), actual.digest().unwrap());
    for (a, b) in original.rows().iter().zip(actual.rows()) {
        assert_eq!(a.canonical_bytes(), b.canonical_bytes());
    }
    eprintln!(
        "unchanged addressed movements {} after insertion of {other:?}",
        actual.digest().unwrap()
    );
    rows.orders[0].value.load_kg += 1;
    let changed = run(&rows).unwrap();
    assert_ne!(original.digest().unwrap(), changed.digest().unwrap());
    let second = rows.schedules[1].key;
    let only = |t: &MovementTable| {
        t.rows()
            .iter()
            .filter(|m| m.train == second)
            .map(|m| m.canonical_bytes())
            .collect::<Vec<_>>()
    };
    assert!(!only(&original).is_empty());
    assert_eq!(only(&original), only(&changed));
    let legs = rows.legs();
    let inputs = rows.bind(&f.graph, &legs);
    let mut mismatched = rows.realization(&inputs, &spec).unwrap();
    mismatched.traffic.orders = Digest::hash(b"other orders");
    assert!(
        TruthWorld::from_draw(streams, mismatched)
            .with_movements(streams, &inputs)
            .is_err()
    );
    rows.demand[1].value.word ^= 1;
    assert!(run(&rows).is_err(), "foreign demand word was accepted");
}

// Schema-only delivery fixture. There is no claim of a captured public
// network here. The movement generator receives precisely the graph and
// infra rows, with source-specific receipt binding outside that module.
struct Delivered(Family);

impl TruthFamily for Delivered {
    fn manifest(&self) -> &FamilyManifest {
        &self.0.manifest
    }

    fn draw(
        &self,
        spec: &WorldSpec,
        _: &GenerationInputs,
        streams: &WorldStreams,
    ) -> Result<TruthWorld, WorldError> {
        let TopologySpec::NarnInference { projection, .. } = &spec.topology else {
            return Err(invalid("expected a delivered fixture"));
        };
        let mut rows = rows::Inputs::new(&self.0, streams)?;
        rows.infra.header.provenance = InfraProvenance::FieldbookEnsemble {
            ensemble: projection.digest(),
            rules_use: Digest::hash(b"fixture-use/v1"),
        };
        let legs = rows.legs();
        let inputs = rows.bind(&self.0.graph, &legs);
        let mut data = rows.realization(&inputs, spec)?;
        data.topology.inherited = Some(projection.clone());
        TruthWorld::from_draw(streams, data).with_movements(streams, &inputs)
    }
}

fn fixture_receipt(f: &Family, spec: &WorldSpec) -> ProjectionReceipt {
    use frr_net_schema::{
        CarrierCoverage, CoherenceReceiptRef, ConservationReport, Counts, EvidenceColour,
        InputManifestRef, Staleness, TwinVersion,
    };
    let snapshots = vec![SnapshotId(Sha256([71; 32]))];
    let graph = f.graph.digest();
    ProjectionReceipt {
        request: Sha256([41; 32]),
        twin_version: TwinVersion {
            seq: 1,
            root: graph,
        },
        snapshots: snapshots.clone(),
        recipes: Vec::new(),
        evidence_cut: spec.condition_on,
        admitted_inputs: InputManifestRef::new(graph),
        attestations: Vec::new(),
        merkle_root: Sha256([42; 32]),
        taint: Taint::new(BTreeSet::new(), false, BTreeSet::new()),
        color_floor: EvidenceColour::Estimated,
        staleness: Staleness {
            oldest_input: CivilDate::new(1970, 1, 1).unwrap(),
            stale_sources: Vec::new(),
        },
        counts: Counts {
            anchors: 3,
            links: 2,
            claims: 0,
            refused: 0,
        },
        coverage: CarrierCoverage {
            source_arc_mm: 2_000_000,
            covered_mm: 2_000_000,
            uncovered: Vec::new(),
            overlaps: Vec::new(),
            by_parent: BTreeMap::new(),
            routed_mm: 2_000_000,
            closed_components: 0,
            self_loops: 0,
            parallel_pairs: 0,
        },
        conservation: ConservationReport {
            source_mm: 2_000_000,
            projected_mm: 2_000_000,
            unexplained_mm: 0,
            within_tolerance: true,
        },
        det: frr_net_schema::Determinism::D0,
        linkage: Vec::new(),
        topology_lineage: TopologyLineage::RealAdjacency { snapshots },
        coherence: CoherenceReceiptRef::new(graph),
    }
}

#[test]
fn same_generator_both_families() {
    let (mut f, mut spec) = Family::registered(Start::FreshCounts).unwrap();
    let graph = f.graph.digest();
    spec.topology = TopologySpec::NarnInference {
        projection: fixture_receipt(&f, &spec),
        segmentation: SegmentationId::from_digest(graph),
        footprint: FootprintId::from_digest(graph),
    };
    spec.truth_family = TruthFamilyId::new_checked("fixture:narn/v1").unwrap();
    f.manifest.id = spec.truth_family.clone();
    let mut store = Evaluator::default();
    let scorer = scorer(&store);
    let delivery = Delivered(f);
    let inputs = GenerationInputs {
        cut: spec.condition_on,
        cards: spec.scenario_cards,
        fitted: None,
    };
    let delivered = store
        .generate(
            DrawRequest {
                family: &delivery,
                spec: &spec,
                inputs: &inputs,
                hazard: None,
                carriers: CarrierRegistry::default(),
                observations: &[],
            },
            &DrawContext::default(),
            Digest::hash(b"delivered fixture"),
        )
        .unwrap();
    let local = generate_world(&mut store, "shortline-mini/v1", 42).unwrap();
    let a = store.open(&scorer, &delivered).unwrap();
    let b = store.open(&scorer, &local.sealed).unwrap();
    assert!(a.topology.inherited.is_some() && b.topology.inherited.is_none());
    assert!(a.generated.is_none() && b.generated.is_some());
    let a = a.movements.unwrap();
    let b = b.movements.unwrap();
    assert_eq!(a.rows().len(), 2);
    assert!(b.rows().len() > 2);
    assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    assert_eq!(a.algorithm(), b.algorithm());
    eprintln!(
        "delivered fixture and generated use {}, tables {} {}",
        a.algorithm(),
        a.digest().unwrap(),
        b.digest().unwrap()
    );
}

#[test]
fn meets_feasible_on_single_track() {
    let mut store = Evaluator::default();
    let case = start_case(&mut store, Start::FreshCounts, false).unwrap();
    let (_, scope) = store.mirror_scope(&case.world).unwrap();
    let streams = &scope.streams;
    let (f, _) = Family::registered(Start::FreshCounts).unwrap();
    let mut rows = rows::Inputs::new(&f, streams).unwrap();
    let seed = f.graph.digest();
    let mut layout = Layout::new(seed, seed, 0);
    let ends: Vec<_> = (0..4).map(AnchorId::new).collect();
    for (n, (a, b)) in [(0, 1), (1, 2), (2, 3), (1, 2)].into_iter().enumerate() {
        let (kind, track) = if n == 3 {
            (LinkKind::PassingSiding, TrackSlot::Siding(SidingKey(1)))
        } else {
            (LinkKind::Main, TrackSlot::Main(1))
        };
        layout
            .link(n as u64, (ends[a], ends[b]), 50_000, kind, track, None)
            .unwrap();
    }
    let siding = layout.spans[3];
    rows.paths[0] = layout.spans[..3]
        .iter()
        .map(|&span| DirectedSpan {
            span,
            direction: TravelDirection::Increasing,
        })
        .collect();
    rows.paths[1] = layout.spans[..3]
        .iter()
        .rev()
        .map(|&span| DirectedSpan {
            span,
            direction: TravelDirection::Decreasing,
        })
        .collect();
    let edges = layout.links.iter().map(|l| (l.id, l.from, l.to)).collect();
    let graph = Graph::new(Level::Meso, ends, edges, layout.spans).unwrap();
    let mut tracks = Entities::new(graph.digest());
    let track_kind = EntityKindRegistry::built_in().unwrap().kind(1).unwrap();
    rows.infra.header = crate::generated::InfraTableHeader::synthetic(graph.digest());
    rows.infra.rows = graph
        .spans()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            Row::new(
                tracks
                    .mint(i as u32, track_kind, Digest::hash(&s.canonical_bytes()))
                    .unwrap(),
                Infra {
                    span: Digest::hash(&s.canonical_bytes()),
                    kind: "test track",
                    length_mm: s.length().get(),
                    grade_ppm: 0,
                    speed_mm_per_s: 4_000,
                    class: 1,
                    control: "restricted",
                },
            )
        })
        .collect();
    rows.sites[0].value.anchor = AnchorId::new(0).to_bytes();
    rows.sites[1].value.anchor = AnchorId::new(3).to_bytes();
    rows.orders[1].value.destination = rows.sites[0].key;
    for (i, row) in rows.schedules.iter_mut().enumerate() {
        row.value.ready = Tick::ZERO;
        let first = Digest::hash(&rows.paths[i][0].span.canonical_bytes());
        let resource = rows
            .infra
            .rows
            .iter()
            .find(|r| r.value.span == first)
            .unwrap()
            .key;
        row.value.initial_resource = resource;
        for v in &mut rows.vehicles[2 * i..2 * i + 2] {
            v.value.initial_resource = resource;
        }
    }
    let schedule = |usable, end| {
        let sidings = [(siding.link().link, Mm::new(usable))];
        let mut legs: Vec<MovementLeg<'_>> = rows.legs();
        for leg in &mut legs {
            leg.sidings = &sidings;
            leg.window.end = Tick::new(end);
        }
        rows.bind(&graph, &legs).generate(streams)
    };
    let retried = schedule(39_999, HOUR).unwrap();
    assert!(!retried.failures().is_empty());
    for (i, error) in retried.failures().iter().enumerate() {
        assert_eq!(error.cause, "no_feasible_meet");
        assert_eq!(error.attempt as usize, i);
        assert_eq!((error.sidings_examined, error.shorter_mm), (1, 40_000));
    }
    assert_eq!(retried.rows().len(), 6);
    assert!(retried.rows().iter().all(|m| m.passage.span != siding));
    let p = retried.rows();
    assert!(p[2].passage.clear <= p[3].passage.enter || p[5].passage.clear <= p[0].passage.enter);
    assert_eq!(
        retried.digest().unwrap(),
        schedule(39_999, HOUR).unwrap().digest().unwrap()
    );
    let feasible = schedule(40_000, HOUR).unwrap();
    assert!(feasible.failures().is_empty());
    assert_eq!(
        feasible
            .rows()
            .iter()
            .filter(|m| m.passage.span == siding)
            .count(),
        1
    );
    let Err(WorldError::Unsatisfiable { constraint }) = schedule(39_999, 47_500) else {
        panic!("impossible zero-slack meet admitted")
    };
    assert_eq!(constraint, "no_feasible_meet: 16 failed generations");
    eprintln!(
        "39,999 mm siding: {:?}, exact fit: {}, no slack: {constraint}",
        retried.failures(),
        feasible.digest().unwrap()
    );
}

use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::Mm,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, Graph, Level, LinkBirthKey, LinkId, LinkIdRegistry,
    LinkVersionRef, SchemaError, SidingKey, SpanRef, SpanSet, SpanSetBasis, TopologyLineage,
    TrackKey, TrackSlot,
};

fn release() -> SnapshotId {
    SnapshotId(Sha256([42; 32]))
}
fn anchor(i: u128) -> AnchorId {
    AnchorId::new(i)
}
fn birth(from: u128, to: u128, row: u64, lo: u64, hi: u64) -> LinkBirthKey {
    LinkBirthKey::generated(
        release(),
        anchor(from),
        anchor(to),
        row,
        Mm::new(lo),
        Mm::new(hi),
    )
    .unwrap()
}
fn version(link: LinkId, edition: u8) -> LinkVersionRef {
    LinkVersionRef {
        link,
        geometry_version: GeometryVersionId::new(ContentHash::from_bytes([edition; 32])),
    }
}

#[test]
fn linkid_birth_key_distinct_and_repeatable() {
    let mut registry = LinkIdRegistry::default();
    let first = birth(1, 2, 314, 0, 125);
    let second = birth(2, 3, 314, 125, 300);
    let id = registry.mint(&first).unwrap();
    let stored = registry.birth_key(id).unwrap().clone();
    assert_eq!(
        id,
        registry.mint(&stored).unwrap(),
        "mint retry from recorded birth evidence"
    );
    assert_eq!(
        id,
        registry.mint(&birth(2, 1, 314, 0, 125)).unwrap(),
        "canonical endpoints"
    );
    for other in [second, birth(1, 2, 314, 1, 125), birth(1, 2, 315, 0, 125)] {
        assert_ne!(
            id,
            registry.mint(&other).unwrap(),
            "split or parallel row aliased"
        );
    }
    assert_ne!(
        id,
        registry
            .mint(
                &LinkBirthKey::generated(
                    SnapshotId(Sha256([0; 32])),
                    anchor(1),
                    anchor(2),
                    314,
                    Mm::ZERO,
                    Mm::new(125),
                )
                .unwrap()
            )
            .unwrap(),
        "synthetic release must be scoped"
    );
    assert_eq!(
        LinkBirthKey::generated(release(), anchor(3), anchor(4), 7, Mm::new(9), Mm::new(9)),
        Err(SchemaError::InvalidInterval)
    );
}

#[test]
fn graph_canonical_round_trip_includes_parallel_links_loop_and_isolated_anchor() {
    let mut ids = LinkIdRegistry::default();
    let a = ids.mint(&birth(1, 2, 1, 0, 300)).unwrap();
    let b = ids.mint(&birth(1, 2, 2, 0, 200)).unwrap();
    let c = ids.mint(&birth(1, 1, 3, 0, 100)).unwrap();
    let mut anchors = vec![anchor(1), anchor(2), anchor(9)];
    let mut edges = vec![
        (a, anchor(1), anchor(2)),
        (b, anchor(2), anchor(1)),
        (c, anchor(1), anchor(1)),
    ];
    let mut spans = vec![
        SpanRef::linear(version(a, 1), Mm::ZERO, Mm::new(300), TrackSlot::Main(1)).unwrap(),
        SpanRef::linear(
            version(b, 1),
            Mm::ZERO,
            Mm::new(200),
            TrackSlot::Siding(SidingKey(11)),
        )
        .unwrap(),
        SpanRef::circular(
            version(c, 1),
            Mm::new(94),
            Mm::new(6),
            Mm::new(100),
            TrackSlot::Industry(TrackKey(12)),
        )
        .unwrap(),
    ];
    let graph = Graph::new(Level::Meso, anchors.clone(), edges.clone(), spans.clone()).unwrap();
    anchors.reverse();
    edges.reverse();
    spans.reverse();
    assert_eq!(
        graph,
        Graph::new(Level::Meso, anchors, edges, spans).unwrap()
    );
    assert_eq!(
        graph.edges().len(),
        3,
        "parallel links and closed link preserved"
    );
    let bytes = graph.canonical_bytes();
    assert_eq!(Graph::from_bytes(&bytes).unwrap(), graph);
    assert_eq!(graph.digest(), ContentHash::hash(&bytes));
    for prefix in 0..bytes.len() {
        assert!(
            Graph::from_bytes(&bytes[..prefix]).is_err(),
            "accepted {prefix}-byte truncated record"
        );
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert_eq!(
        Graph::from_bytes(&trailing),
        Err(SchemaError::InvalidEncoding)
    );
    let mut noncanonical = bytes.clone();
    let first_anchor = b"frr.net.graph.v1\0".len() + 1 + 8;
    noncanonical[first_anchor..first_anchor + 32].rotate_left(16);
    assert_eq!(
        Graph::from_bytes(&noncanonical),
        Err(SchemaError::InvalidEncoding)
    );
    let mut malicious_count = bytes;
    malicious_count[first_anchor - 8..first_anchor].fill(255);
    assert_eq!(
        Graph::from_bytes(&malicious_count),
        Err(SchemaError::InvalidEncoding)
    );
}

#[test]
fn graph_rejects_dangling_endpoints_duplicate_ids_and_incompatible_spans() {
    let mut ids = LinkIdRegistry::default();
    let link = ids.mint(&birth(1, 2, 0, 0, 100)).unwrap();
    let edge = (link, anchor(1), anchor(2));
    let anchors = vec![anchor(1), anchor(2)];
    assert_eq!(
        Graph::new(Level::Macro, vec![anchor(1); 2], vec![], vec![]),
        Err(SchemaError::DuplicateAnchor(anchor(1)))
    );
    assert_eq!(
        Graph::new(Level::Macro, vec![anchor(1)], vec![edge], vec![]),
        Err(SchemaError::MissingAnchor(anchor(2)))
    );
    assert_eq!(
        Graph::new(Level::Macro, anchors.clone(), vec![edge; 2], vec![]),
        Err(SchemaError::DuplicateLink(link))
    );
    let line =
        SpanRef::linear(version(link, 1), Mm::ZERO, Mm::new(50), TrackSlot::Corridor).unwrap();
    let other = SpanRef::linear(
        version(link, 2),
        Mm::new(50),
        Mm::new(100),
        TrackSlot::Corridor,
    )
    .unwrap();
    assert_eq!(
        Graph::new(Level::Macro, anchors.clone(), vec![], vec![line]),
        Err(SchemaError::MissingLink(link))
    );
    assert_eq!(
        Graph::new(Level::Macro, anchors.clone(), vec![edge], vec![line, other]),
        Err(SchemaError::InconsistentGeometry(link))
    );
    assert_eq!(
        Graph::new(
            Level::Meso,
            anchors,
            vec![(link, anchor(1), anchor(1))],
            vec![line]
        ),
        Err(SchemaError::InconsistentGeometry(link))
    );
}

#[test]
fn circular_measure_seam_and_track_specific_overlap() {
    let link = LinkIdRegistry::default()
        .mint(&birth(7, 7, 0, 0, 100))
        .unwrap();
    let v = version(link, 1);
    let ring =
        |a, b, period, slot| SpanRef::circular(v, Mm::new(a), Mm::new(b), Mm::new(period), slot);
    let main = TrackSlot::Main(1);
    let seam = ring(90, 10, 100, main).unwrap();
    assert_eq!(seam.length(), Mm::new(20));
    assert_eq!(SpanRef::from_bytes(&seam.canonical_bytes()), Ok(seam));
    assert_eq!(ring(0, 100, 100, main).unwrap().length(), Mm::new(100));
    assert_eq!(
        ring(u64::MAX - 10, 5, u64::MAX, main).unwrap().length(),
        Mm::new(15)
    );
    for (start, end, period) in [
        (0, 0, 0),
        (100, 2, 100),
        (2, 100, 100),
        (10, 10, 100),
        (2, 101, 100),
    ] {
        assert_eq!(
            ring(start, end, period, main),
            Err(SchemaError::InvalidMeasure)
        );
    }
    for extra in [
        ring(0, 1, 100, main).unwrap(),
        ring(99, 0, 100, main).unwrap(),
    ] {
        assert_eq!(
            SpanSet::new(vec![extra, seam], SpanSetBasis::Explicit),
            Err(SchemaError::OverlappingSpans(link))
        );
    }
    assert_eq!(
        SpanSet::new(
            vec![seam, ring(11, 20, 200, main).unwrap()],
            SpanSetBasis::Explicit
        ),
        Err(SchemaError::InconsistentGeometry(link))
    );
    let members = vec![
        seam,
        ring(10, 90, 100, main).unwrap(),
        ring(0, 100, 100, TrackSlot::Yard(TrackKey(3))).unwrap(),
    ];
    for basis in [
        SpanSetBasis::Explicit,
        SpanSetBasis::Projection(ContentHash::hash(b"p")),
        SpanSetBasis::Selector(ContentHash::hash(b"s")),
    ] {
        let set = SpanSet::new(members.clone(), basis).unwrap();
        assert_eq!(SpanSet::from_bytes(&set.canonical_bytes()), Ok(set));
    }
}

#[test]
fn topology_lineage_variants_disjoint() {
    let grammar = ContentHash::hash(b"grammar");
    let a = ContentHash::hash(b"shortline");
    let b = ContentHash::hash(b"shortline-mini");
    let lineages = [
        TopologyLineage::RealAdjacency {
            snapshots: vec![release()],
        },
        TopologyLineage::Generated {
            grammar,
            parameters: a,
        },
        TopologyLineage::Generated {
            grammar,
            parameters: b,
        },
        TopologyLineage::ProjectedMeso { meso_receipt: a },
    ];
    for (index, one) in lineages.iter().enumerate() {
        assert_eq!(
            &TopologyLineage::from_bytes(&one.canonical_bytes()).unwrap(),
            one
        );
        for other in &lineages[..index] {
            assert_ne!(one.digest(), other.digest());
        }
    }
}

//! BD-0036 tests 1, 2, 3, 4, 6, 14 and 16 (part): carrier build A1 on a frozen Iowa
//! NARN extract and small hand-built graphs.
//!
//! `fixtures/net/A-NET-1/iowa.csv` is every Week-0 NARN lines arc with
//! `STATEAB` IA (4,797 arcs, capture na001-lines-data, layer edit
//! 1792540079731): FRAARCID, end nodes, MILES in mm (half up), country and NET.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId},
    quantity::Mm,
    time::UtcMillis,
};
use frr_net::carrier::{self, Carrier, Cut, SourceArc, SourceNode};
use frr_net::schema::{
    AnchorKind, IdContract, LinkShape, NativeKey, ReleaseId, SourceKey, SourceMeasureRange,
};

const IOWA: &str = include_str!("../../../fixtures/net/A-NET-1/iowa.csv");

fn release(source: &str, n: u8, edit: i64) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: Some(UtcMillis::new(edit)),
    }
}

fn lines() -> ReleaseId {
    release("SRC-NA-001", 1, 1_792_540_079_731)
}

fn nodes() -> ReleaseId {
    release("SRC-NA-002", 2, 1_792_540_624_611)
}

fn arc(key: u32, from: u32, to: u32) -> SourceArc {
    SourceArc {
        key,
        from,
        to,
        length: Mm::new(1_000 + u64::from(key)),
        country: "US".into(),
        net: Some("M".into()),
        vertices: vec![],
    }
}

fn build(arcs: &[SourceArc], nodes_list: &[SourceNode]) -> Carrier {
    carrier::build(LicenceLane::Open, &lines(), &nodes(), arcs, nodes_list).unwrap()
}

fn iowa() -> Vec<SourceArc> {
    IOWA.lines()
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            SourceArc {
                key: f[0].parse().unwrap(),
                from: f[1].parse().unwrap(),
                to: f[2].parse().unwrap(),
                length: Mm::new(f[3].parse().unwrap()),
                country: f[4].into(),
                net: (!f[5].is_empty()).then(|| f[5].to_owned()),
                vertices: vec![],
            }
        })
        .collect()
}

/// Independent Iowa oracle. Group source keys by connectivity in the *arc*
/// graph, joining arcs only through common degree-two endpoints. This needs
/// neither an orientation nor a starting anchor, even for a whole cycle.
fn iowa_partition(arcs: &[SourceArc], separate_parallel: bool) -> (BTreeSet<u32>, Vec<Vec<u32>>) {
    let mut ends = BTreeMap::<_, Vec<_>>::new();
    let mut neighbors = BTreeMap::<_, Vec<_>>::new();
    for a in arcs {
        ends.entry(a.from).or_default().push((a.key, a.to));
        ends.entry(a.to).or_default().push((a.key, a.from));
        assert!(neighbors.insert(a.key, vec![]).is_none());
    }
    let mut promoted = BTreeSet::new();
    for (node, edges) in ends {
        if let [(a, x), (b, y)] = edges.as_slice() {
            if separate_parallel && x == y && a != b {
                promoted.insert(node);
            } else {
                neighbors.get_mut(a).unwrap().push(*b);
                neighbors.get_mut(b).unwrap().push(*a);
            }
        }
    }
    let mut groups = Vec::new();
    while let Some((key, mut pending)) = neighbors.pop_first() {
        let mut group = vec![key];
        while let Some(next) = pending.pop() {
            if let Some(mut more) = neighbors.remove(&next) {
                group.push(next);
                pending.append(&mut more);
            }
        }
        group.sort_unstable();
        groups.push(group);
    }
    (promoted, groups)
}

/// Test 1. Degree-2 contraction alone gives A-NET-1's 4,030 links from 4,797
/// arcs (ratio 0.840). Normalizing first (§12.6 A1 step 3, r2) promotes the
/// ends of parallel arcs to anchors; in Iowa 12 such ends have degree 2, and
/// each splits one chain: 4,042 links.
#[test]
fn a1_degree2_contraction_iowa_ratio() {
    let arcs = iowa();
    assert_eq!(arcs.len(), 4_797);
    let (_, contracted) = iowa_partition(&arcs, false);
    assert_eq!(contracted.len(), 4_030);
    let (expected_ends, normalized) = iowa_partition(&arcs, true);
    let carrier = build(&arcs, &[]);
    let promoted = carrier
        .anchors
        .values()
        .filter(|(_, k)| *k == AnchorKind::ParallelArcEnd)
        .count();
    assert_eq!(promoted, 12);
    assert_eq!(carrier.links.len(), 4_030 + promoted);
    assert_eq!(
        carrier
            .anchors
            .iter()
            .filter(|(_, (_, kind))| *kind == AnchorKind::ParallelArcEnd)
            .map(|(&key, _)| key)
            .collect::<BTreeSet<_>>(),
        expected_ends
    );
    let mut actual: Vec<_> = carrier
        .links
        .iter()
        .map(|link| {
            let mut keys: Vec<_> = link.arcs.iter().map(|&(key, _)| key).collect();
            keys.sort_unstable();
            keys
        })
        .collect();
    actual.sort_unstable();
    assert_eq!(actual.len(), normalized.len());
    for (i, (observed, expected)) in actual.iter().zip(&normalized).enumerate() {
        assert_eq!(observed, expected, "Iowa link {i} by smallest source key");
    }
    assert_eq!(carrier.census.self_loop_total(), 2);
    assert_eq!(carrier.census.parallel_total(), 483);
    assert_eq!(carrier.census.closed_total(), 0);
    // Every arc is in exactly one link.
    let mut keys: Vec<u32> = carrier
        .links
        .iter()
        .flat_map(|l| l.arcs.iter().map(|(k, _)| *k))
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys.len(),
        arcs.len(),
        "repeated source key in an uncut link"
    );
    keys.dedup();
    assert_eq!(keys.len(), 4_797);
    eprintln!(
        "Iowa raw contraction {} / {} = {:.3}, parallel ends {promoted}, normalized {} links, ratio {:.3}",
        contracted.len(),
        arcs.len(),
        contracted.len() as f64 / arcs.len() as f64,
        carrier.links.len(),
        carrier.links.len() as f64 / 4_797.0
    );
}

/// BD-0034. The original A-NET-1 CSV was extracted independently of the
/// two regional NARN query pages. Pin A1 on that census with the archive
/// snapshot IDs, so a future change to the parser and builder cannot
/// silently change the offline answer together. Neither is an admission.
#[test]
fn iowa_census_pins_regional_snapshot_root() {
    let mut l = lines();
    let mut n = nodes();
    l.snapshot = SnapshotId(
        "e383d3e46744d3a9b7cd95701f41bfe932ccba5133115bacaa832454cb32f6e1"
            .parse()
            .unwrap(),
    );
    n.snapshot = SnapshotId(
        "c2503b580cf5ea7a39d94dc4f0bdcb12600e3f746ef952e3ea2e6b3107c24312"
            .parse()
            .unwrap(),
    );
    let mut arcs = iowa();
    let a = carrier::build(LicenceLane::Open, &l, &n, &arcs, &[]).unwrap();
    arcs.reverse();
    let b = carrier::build(LicenceLane::Open, &l, &n, &arcs, &[]).unwrap();
    assert_eq!(a.root(), b.root());
    assert_eq!(
        a.root().to_string(),
        "679cd9cc5e22383228e572d408743e55b93fc52bc06106f2dab176fcbf8db83f"
    );
    assert_ne!(a.root(), build(&arcs, &[]).root());
    println!(
        "A-NET-1, {} normalized links, reverse order agrees, regional root {}",
        a.links.len(),
        a.root()
    );
}

/// BD-0034 case 12. Exercise the complete two-member Waybill read,
/// including the original coordinates, then the actual Roadbed A1 build.
#[test]
fn roadbed_s1_iowa_rebuild() {
    use frr_ingest::{
        BlobRef,
        excerpts::offline::{self, Address},
    };
    use std::io::Read;
    let mut objects = BTreeMap::new();
    for (id, layer, compressed) in [
        (
            "e383d3e46744d3a9b7cd95701f41bfe932ccba5133115bacaa832454cb32f6e1",
            include_bytes!("../../../fixtures/ingest/SRC-NA-001/1.0/layer.json").as_slice(),
            include_bytes!("../../../fixtures/net/linkage/iowa-lines.jsonl.gz").as_slice(),
        ),
        (
            "c2503b580cf5ea7a39d94dc4f0bdcb12600e3f746ef952e3ea2e6b3107c24312",
            include_bytes!("../../../fixtures/ingest/SRC-NA-002/1.0/layer.json").as_slice(),
            include_bytes!("../../../fixtures/net/linkage/iowa-nodes.jsonl.gz").as_slice(),
        ),
    ] {
        let mut data = Vec::new();
        flate2::read::GzDecoder::new(compressed)
            .take(6_000_000)
            .read_to_end(&mut data)
            .unwrap();
        let cut = data.iter().position(|b| *b == b'\n').unwrap();
        let snapshot = SnapshotId(id.parse().unwrap());
        for raw in [layer, &data[..cut], &data[cut + 1..]] {
            let key = Address {
                snapshot,
                blob: BlobRef::for_bytes(raw),
                quarantine: false,
            };
            assert!(objects.insert(key, raw.to_vec()).is_none());
        }
    }
    assert_eq!(objects.len(), 6);
    let ia = offline::iowa(&|key: Address| objects.get(&key).cloned()).unwrap();
    let mut l = lines();
    let mut n = nodes();
    l.snapshot = ia.lines.snapshot;
    n.snapshot = ia.nodes.snapshot;
    assert_eq!((l.data_edit, n.data_edit), (ia.lines.edit, ia.nodes.edit));
    let (arcs, nodes) = frr_net::narn::sources(&ia.lines.table.rows, &ia.nodes.table.rows).unwrap();
    let a = carrier::build(LicenceLane::Open, &l, &n, &arcs, &nodes).unwrap();
    assert_eq!((arcs.len(), nodes.len(), a.links.len()), (4797, 3868, 4042));
    assert_eq!(a.root(), ia.expected);
    let expected = carrier::build(LicenceLane::Open, &l, &n, &iowa(), &[]).unwrap();
    assert_eq!(a.root(), expected.root());
    let coverage = carrier::coverage(&l, &arcs, &a.footprints(&arcs), &a.census).unwrap();
    assert_eq!(
        (coverage.covered_mm, coverage.source_arc_mm),
        (8_321_359_325, 8_321_359_325)
    );
    assert!(coverage.uncovered.is_empty() && coverage.overlaps.is_empty());
    println!(
        "IA lines={} nodes={} root={} mm={}",
        ia.lines.table.digest.0,
        ia.nodes.table.digest.0,
        a.root(),
        coverage.covered_mm
    );
    objects.retain(|k, _| k.snapshot != n.snapshot);
    assert!(offline::iowa(&|key: Address| objects.get(&key).cloned()).is_err());
}

/// Test 2 (F-LIN-6 base): a closed three-edge degree-2 component, as is, with
/// one edge reversed and with ingest permuted, gives one `Closed` link and one
/// root.
#[test]
fn a1_closed_triangle_invariant() {
    let base = vec![arc(1, 10, 11), arc(2, 11, 12), arc(3, 12, 10)];
    let reversed = vec![arc(1, 10, 11), arc(2, 12, 11), arc(3, 12, 10)];
    let permuted = vec![base[2].clone(), base[0].clone(), base[1].clone()];
    let roots: Vec<_> = [&base, &reversed, &permuted]
        .iter()
        .map(|arcs| {
            let carrier = build(arcs, &[]);
            assert_eq!(carrier.links.len(), 1);
            let link = &carrier.links[0];
            assert!(matches!(link.shape, LinkShape::Closed { .. }));
            assert_eq!(
                link.arcs.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
                [1, 2, 3],
                "the walk from node 10 that starts on the smaller key"
            );
            assert_eq!(carrier.anchors[&10].1, AnchorKind::ClosedRepresentative);
            assert_eq!(carrier.census.closed_total(), 1);
            carrier.root()
        })
        .collect();
    assert_eq!(roots[0], roots[1]);
    assert_eq!(roots[0], roots[2]);
}

/// Test 3 (F-LIN-7 (a), (b)): a self-loop is one `Closed` link oriented by its
/// geometry; two parallel arcs between degree-2 nodes stay two links, ordered
/// by source key.
#[test]
fn a1_self_loop_and_parallel() {
    let mut lap = arc(5, 20, 20);
    lap.vertices = vec![[3, 0], [1, 1], [0, 2], [3, 0]];
    let mut back = lap.clone();
    back.vertices.reverse();
    let one = build(std::slice::from_ref(&lap), &[]);
    let other = build(&[back], &[]);
    assert_eq!(one.links.len(), 1);
    assert!(matches!(one.links[0].shape, LinkShape::Closed { .. }));
    assert_eq!(one.root(), other.root());
    // [3,0],[0,2],[1,1],[3,0] is the smaller sequence: the reversed one.
    assert_eq!(one.links[0].arcs, [(5, false)]);
    assert_eq!(other.links[0].arcs, [(5, true)]);
    assert_eq!(one.census.self_loop_total(), 1);

    let pair = build(&[arc(8, 31, 30), arc(7, 30, 31)], &[]);
    assert_eq!(pair.links.len(), 2);
    assert_eq!(pair.links[0].arcs[0].0, 7);
    assert_eq!(pair.links[1].arcs[0].0, 8);
    assert_ne!(pair.links[0].id, pair.links[1].id);
    assert_eq!(pair.anchors[&30].1, AnchorKind::ParallelArcEnd);
    assert_eq!(pair.census.parallel_total(), 1);
}

/// Anchor kinds: end of track, junction and an international boundary.
#[test]
fn a1_anchor_kinds() {
    // 1 - 2 - 3 - 4 with a spur 3 - 5; node 2 is on the US-CA boundary.
    let arcs = [arc(1, 1, 2), arc(2, 2, 3), arc(3, 3, 4), arc(4, 3, 5)];
    let border = SourceNode {
        key: 2,
        country: "US".into(),
        international: true,
    };
    let carrier = build(&arcs, &[border]);
    assert_eq!(carrier.anchors[&1].1, AnchorKind::EndOfTrack);
    assert_eq!(carrier.anchors[&3].1, AnchorKind::Junction { degree: 3 });
    assert!(matches!(carrier.anchors[&2].1, AnchorKind::Border(_)));
    // The boundary cuts 1-3 into two links: four in all.
    assert_eq!(carrier.links.len(), 4);
    let unbounded = build(&arcs, &[]);
    assert_eq!(unbounded.links.len(), 3);
}

/// Test 14: the same input in another order, with arcs reversed, gives the
/// same carrier root.
#[test]
fn replay_determinism_d0() {
    let arcs = iowa();
    let first = build(&arcs, &[]);
    let mut shuffled: Vec<SourceArc> = arcs.iter().rev().cloned().collect();
    for a in shuffled.iter_mut().step_by(3) {
        if a.from != a.to {
            std::mem::swap(&mut a.from, &mut a.to);
        }
    }
    let second = build(&shuffled, &[]);
    assert_eq!(first.root(), second.root());
    assert_eq!(first.links.len(), second.links.len());

    // Iowa has no anchorless component. Exercise D0 on one beside an
    // anchored chain, where the first row can nominate a different node.
    let mut mixed = [
        arc(4, 10, 11),
        arc(1, 1, 2),
        arc(2, 2, 3),
        arc(3, 3, 1),
        arc(5, 11, 12),
    ];
    let a = build(&mixed, &[]);
    mixed.reverse();
    let b = build(&mixed, &[]);
    assert_eq!(a.links.len(), 2);
    assert_eq!(a.census.closed_total(), 1);
    assert_eq!(a.root(), b.root(), "anchorless walk followed input order");
    assert_eq!(a.anchors, b.anchors);
    eprintln!("D0 replay preserved Iowa and mixed cycle roots after reversing ingest order");
}

/// Test 16 (minted IDs part): check node and cut anchors as well as links.
#[test]
fn minted_ids_internal_only() {
    let carrier = build(&iowa(), &[]);
    assert!(!carrier.anchors.is_empty());
    for &(id, _) in carrier.anchors.values() {
        assert_eq!(id.contract(), IdContract::InternalOnly);
        assert_eq!(
            frr_net::schema::AnchorId::from_bytes(id.to_bytes()).contract(),
            IdContract::InternalOnly
        );
    }
    for link in &carrier.links {
        assert_eq!(link.contract, IdContract::InternalOnly);
        assert_eq!(carrier.registry.birth_key(link.id), Some(&link.birth));
    }
}

/// Test 4 (F-LIN-7 (c)): one source arc cut at an internal anchor gives two
/// links with distinct birth keys and IDs. Re-digitizing the cut arc and
/// permuting the input change neither the root nor the parts' measures.
#[test]
fn a1_cut_arc_distinct_ids() {
    // 1 - 2 - 3; arc 2 (1,002 mm) is cut 400 mm from node 2.
    let cut = |at| Cut {
        arc: 2,
        at: Mm::new(at),
        kind: AnchorKind::LaneEdge,
    };
    let build_cut = |arcs: &[SourceArc], cuts: &[Cut]| {
        carrier::build_cut(LicenceLane::Open, &lines(), &nodes(), arcs, &[], cuts)
    };
    let arcs = [arc(1, 1, 2), arc(2, 2, 3)];
    assert_eq!(build(&arcs, &[]).links.len(), 1);
    let split = build_cut(&arcs, &[cut(400)]).unwrap();
    assert_eq!(split.links.len(), 2);
    let (a, b) = (&split.links[0], &split.links[1]);
    assert_ne!(a.id, b.id);
    assert_ne!(a.birth, b.birth);
    let mut parts: Vec<Vec<(u32, u64, u64)>> = split
        .links
        .iter()
        .map(|l| {
            let mut p: Vec<_> = l
                .arcs
                .iter()
                .zip(&l.measures)
                .map(|((k, _), m)| (*k, m.from.get(), m.to.get()))
                .collect();
            p.sort_unstable();
            p
        })
        .collect();
    parts.sort();
    assert_eq!(
        parts,
        [vec![(1, 0, 1_001), (2, 0, 400)], vec![(2, 400, 1_002)]]
    );
    // The cut is one anchor of its own kind, and both links end there.
    assert_eq!(split.cuts.len(), 1);
    let (at, kind) = split.cuts[&(2, 400)].clone();
    assert_eq!(at.contract(), IdContract::InternalOnly);
    assert_eq!(kind, AnchorKind::LaneEdge);
    for link in &split.links {
        let LinkShape::Open { from, to } = link.shape else {
            panic!("an open link");
        };
        assert!(from == at || to == at);
    }
    let cover =
        carrier::coverage(&lines(), &arcs, &split.footprints(&arcs), &split.census).unwrap();
    assert_eq!(cover.covered_mm, 2_003);
    assert!(cover.uncovered.is_empty() && cover.overlaps.is_empty());

    // Arc 2 digitized from node 3 puts the same cut 602 mm from its start.
    let flipped = [arc(2, 3, 2), arc(1, 2, 1)];
    let again = build_cut(&flipped, &[cut(602)]).unwrap();
    assert_eq!(again.root(), split.root());
    assert!(again.cuts.contains_key(&(2, 400)));

    for bad in [cut(0), cut(1_002), Cut { arc: 9, ..cut(5) }] {
        let fault = carrier::BuildFault::BadCut {
            arc: bad.arc,
            at: bad.at.get(),
        };
        assert_eq!(build_cut(&arcs, &[bad]).unwrap_err(), fault);
    }
    assert_eq!(
        build_cut(&arcs, &[cut(400), cut(400)]).unwrap_err(),
        carrier::BuildFault::BadCut { arc: 2, at: 400 }
    );
}

#[test]
fn duplicate_and_empty_arcs_refused() {
    let dup = carrier::build(
        LicenceLane::Open,
        &lines(),
        &nodes(),
        &[arc(1, 1, 2), arc(1, 2, 3)],
        &[],
    );
    assert_eq!(dup, Err(carrier::BuildFault::DuplicateArc(1)));
    let mut empty = arc(2, 1, 2);
    empty.length = Mm::new(0);
    let zero = carrier::build(LicenceLane::Open, &lines(), &nodes(), &[empty], &[]);
    assert_eq!(zero, Err(carrier::BuildFault::ZeroLength(2)));
}

/// Test 6: a duplicate of equal length cannot make up for an omission; the
/// covered length is a union, never a sum.
#[test]
fn a1_coverage_union_not_sum() {
    let mut arcs = vec![arc(1, 1, 2), arc(2, 2, 3)];
    for a in &mut arcs {
        a.length = Mm::new(1_000);
    }
    let carrier = build(&arcs, &[]);
    let cover = |footprints: &[(u32, u64, u64)]| {
        carrier::coverage(&lines(), &arcs, footprints, &carrier.census).unwrap()
    };
    let source = |key: u32| SourceKey {
        release: lines(),
        key: NativeKey::FraArc(key),
    };
    let range = |from: u64, to: u64| SourceMeasureRange::new(Mm::new(from), Mm::new(to)).unwrap();
    let full = cover(&carrier.footprints(&arcs));
    assert_eq!((full.covered_mm, full.source_arc_mm), (2_000, 2_000));
    assert!(full.uncovered.is_empty() && full.overlaps.is_empty());
    assert_eq!(full.by_parent[&lines().source], (2_000, 2_000));
    assert_eq!(
        (full.routed_mm, full.closed_components, full.self_loops),
        (0, 0, 0)
    );
    // Arc 1 twice and arc 2 omitted: the footprint lengths still sum to 2,000.
    let skewed = cover(&[(1, 0, 1_000), (1, 0, 1_000)]);
    assert_eq!((skewed.covered_mm, skewed.source_arc_mm), (1_000, 2_000));
    assert_eq!(skewed.overlaps, [(source(1), range(0, 1_000), 2)]);
    assert_eq!(skewed.uncovered, [(source(2), range(0, 1_000))]);
    // Intervals that only touch do not overlap; a partial gap is reported.
    let split = cover(&[(1, 0, 400), (1, 400, 1_000), (2, 0, 900)]);
    assert_eq!(split.covered_mm, 1_900);
    assert!(split.overlaps.is_empty());
    assert_eq!(split.uncovered, [(source(2), range(900, 1_000))]);
}

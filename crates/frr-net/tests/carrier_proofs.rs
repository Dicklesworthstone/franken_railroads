//! BD-0041.2 cases 1–5. The oracle uses raw incidence and canonical
//! vertex order, independent of A1's walk, segmentation and mint order.
use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId},
    quantity::Mm,
};
use frr_net::{
    carrier::{self, Carrier, Cut, SourceArc},
    schema::{AnchorKind, LinkShape, Orientation, ReleaseId},
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/admission.rs"]
pub mod admission;
#[path = "support/coverage_proofs.rs"]
mod coverage_proofs;
#[path = "support/narn.rs"]
mod narn_fixture;
const T0: i64 = 1_767_225_600_000;
const DAY: i64 = 86_400_000;
fn hash(bytes: &[u8]) -> ContentHash {
    ContentHash::hash(bytes)
}

const TRIANGLE: &str =
    include_str!("../../../fixtures/permanent/f-lin-6-anchorless-triangle/data.toml");

fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}

fn lines() -> ReleaseId {
    release("SRC-NA-001", 1)
}
fn nodes() -> ReleaseId {
    release("SRC-NA-002", 2)
}
fn arc(key: u32, from: u32, to: u32) -> SourceArc {
    SourceArc {
        key,
        from,
        to,
        length: Mm::new(1000 + u64::from(key)),
        country: "US".into(),
        net: Some("M".into()),
        vertices: if from == to {
            vec![[0, 0], [3, 2], [1, 3], [0, 0]]
        } else {
            vec![]
        },
    }
}
fn cut(key: u32, at: u64) -> Cut {
    Cut {
        arc: key,
        at: Mm::new(at),
        kind: AnchorKind::LaneEdge,
    }
}
fn build(arcs: &[SourceArc], cuts: &[Cut]) -> Carrier {
    carrier::build_cut(LicenceLane::Open, &lines(), &nodes(), arcs, &[], cuts).unwrap()
}

fn reverse(a: &mut SourceArc, cuts: &mut [Cut]) {
    std::mem::swap(&mut a.from, &mut a.to);
    a.vertices.reverse();
    for c in cuts.iter_mut().filter(|c| c.arc == a.key) {
        c.at = Mm::new(a.length.get() - c.at.get());
    }
}

// The root deliberately omits the digitizing bit. Verify the actual
// traversal too, by orienting each part relative to its source frame.
type Walk = Vec<(u32, bool, u64, u64)>;
fn check(c: &Carrier, arcs: &[SourceArc], cuts: &[Cut]) -> Vec<Walk> {
    let by_key: BTreeMap<_, _> = arcs.iter().map(|a| (a.key, a)).collect();
    let mut seen = BTreeSet::new();
    let mut parts = BTreeMap::<_, Vec<_>>::new();
    let mut topology = Vec::new();
    assert_eq!(c.cuts.len(), cuts.len());
    for l in &c.links {
        assert!(seen.insert(l.id));
        assert!(!l.arcs.is_empty());
        assert_eq!(l.arcs.len(), l.measures.len());
        let (mut at, goal) = match l.shape {
            LinkShape::Open { from, to } => {
                assert_ne!(from, to, "return to one anchor needs a circular measure");
                (from, to)
            }
            LinkShape::Closed { at, orientation } => {
                assert_eq!(orientation, Orientation::Canonical);
                (at, at)
            }
        };
        let mut walk = Vec::new();
        for (&(key, forward), m) in l.arcs.iter().zip(&l.measures) {
            let a = by_key[&key];
            let canonical = if a.from == a.to {
                a.vertices.iter().cmp(a.vertices.iter().rev()).is_le()
            } else {
                a.from < a.to
            };
            let (lo, hi) = (m.from.get(), m.to.get());
            assert!(lo < hi && hi <= a.length.get());
            let endpoint = |s| {
                if s == 0 {
                    carrier::anchor_id(&nodes(), a.from.min(a.to))
                } else if s == a.length.get() {
                    carrier::anchor_id(&nodes(), a.from.max(a.to))
                } else {
                    carrier::cut_anchor_id(&lines(), key, s)
                }
            };
            let (start, end) = if forward == canonical {
                (lo, hi)
            } else {
                (hi, lo)
            };
            assert_eq!(endpoint(start), at, "disconnected source {key}");
            at = endpoint(end);
            parts.entry(key).or_default().push((lo, hi));
            walk.push((key, forward == canonical, lo, hi));
        }
        assert_eq!(at, goal);
        topology.push(walk);
    }
    assert_eq!(parts.len(), arcs.len());
    for (key, mut p) in parts {
        p.sort_unstable();
        assert_eq!(p[0].0, 0);
        assert_eq!(p.last().unwrap().1, by_key[&key].length.get());
        assert!(p.windows(2).all(|v| v[0].1 == v[1].0));
    }
    topology
}

fn variants(arcs: Vec<SourceArc>, cuts: Vec<Cut>) -> Carrier {
    let base = build(&arcs, &cuts);
    let normalized = check(&base, &arcs, &cuts);
    let mut variants = 0;
    for mask in 0..(1 << arcs.len()) {
        let (mut rows, mut marks) = (arcs.clone(), cuts.clone());
        for (i, a) in rows.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                reverse(a, &mut marks);
            }
        }
        for order in 0..2 {
            let c = build(&rows, &marks);
            assert_eq!(c.root(), base.root(), "mask={mask} {rows:?}");
            assert_eq!(c.census, base.census);
            assert_eq!(check(&c, &rows, &marks), normalized);
            assert_eq!(c.anchors, base.anchors);
            assert_eq!(c.cuts, base.cuts);
            let keys = rows
                .iter()
                .map(|a| a.key.to_string())
                .collect::<Vec<_>>()
                .join(",");
            eprintln!("FRR_NET_CARRIER_V1 {mask} {order} {keys} {}", c.root());
            variants += 1;
            rows.reverse();
            marks.reverse();
        }
    }
    eprintln!(
        "base={arcs:?}, cuts={cuts:?}, both ingest orders, {variants} runs, carrier={}",
        base.root()
    );
    base
}

fn triangle(field: &str) -> Vec<SourceArc> {
    let s = TRIANGLE
        .lines()
        .find_map(|line| line.strip_prefix(field))
        .unwrap();
    let node = |x: &str| {
        x.trim_matches('"')
            .strip_prefix('V')
            .unwrap()
            .parse::<u32>()
            .unwrap()
    };
    s.strip_prefix(" = [")
        .unwrap()
        .strip_suffix(']')
        .unwrap()
        .split(", ")
        .enumerate()
        .map(|(i, edge)| {
            let (a, b) = edge.split_once("->").unwrap();
            arc(i as u32 + 1, node(a), node(b))
        })
        .collect()
}

#[test]
fn flin6_closed_triangle_root_invariant() {
    let edges = triangle("baseline_edges");
    let reversed = triangle("reversed_edge_variant");
    let c = variants(edges.clone(), vec![]);
    assert_eq!(c.census.closed_total(), 1);
    assert_eq!(c.links.len(), 1);
    let at = carrier::anchor_id(&nodes(), 0);
    assert_eq!(c.anchors[&0], (at, AnchorKind::ClosedRepresentative));
    assert_eq!(
        c.links[0].shape,
        LinkShape::Closed {
            at,
            orientation: Orientation::Canonical
        }
    );
    assert_eq!(c.links[0].arcs, [(1, true), (2, true), (3, true)]);
    // Independent big-endian packing of the declared inputs and b3sum.
    // V0 is 6bf5a0af7a043dee2c3066281363d950. The 314-byte birth
    // includes both copies of V0 and all three source intervals.
    assert_eq!(
        c.root().to_string(),
        "4aa9df190eb7784c0a221712a51297b5ec523ab59da1881147cf341d6e315f0b"
    );
    let mut count = 0;
    for line in TRIANGLE
        .lines()
        .filter_map(|s| s.trim().strip_prefix('[')?.strip_suffix("],"))
    {
        let order: Vec<usize> = line.split(", ").map(|x| x.parse().unwrap()).collect();
        assert_eq!(
            order.iter().copied().collect::<BTreeSet<_>>(),
            BTreeSet::from([0, 1, 2])
        );
        for v in [&edges, &reversed] {
            let p: Vec<_> = order.iter().map(|&i| v[i].clone()).collect();
            assert_eq!(build(&p, &[]).root(), c.root());
            count += 1;
        }
    }
    assert_eq!(count, 8);
    eprintln!(
        "F-LIN-6 fixture={} runs={count} root={}",
        ContentHash::hash(TRIANGLE.as_bytes()),
        c.root()
    );
}

#[test]
fn flin7a_self_loop_oriented() {
    let c = variants(vec![arc(7, 4, 4)], vec![]);
    assert_eq!(c.links.len(), 1);
    assert_eq!(c.census.self_loop_total(), 1);
    assert_eq!(c.links[0].arcs, [(7, false)]);
    // Independently encoded V4 and the 168-byte birth with one source.
    assert_eq!(
        c.root().to_string(),
        "cbe69ef0edf292459dccdf521f1201f66c12086c9b406943f68fae998f7fcb77"
    );
    assert_eq!(
        c.links[0].shape,
        LinkShape::Closed {
            at: carrier::anchor_id(&nodes(), 4),
            orientation: Orientation::Canonical
        }
    );
}

#[test]
fn flin7b_parallel_degree2_two_links() {
    let c = variants(vec![arc(17, 4, 2), arc(5, 2, 4)], vec![]);
    let ordered: Vec<_> = c.links.iter().map(|l| l.arcs[0].0).collect();
    assert_eq!(
        ordered,
        [5, 17],
        "merge_parallel would erase an independent track"
    );
    assert!(c.links.iter().all(|l| l.arcs.len() == 1));
    assert_eq!(c.census.parallel_total(), 1);
    for v in [2, 4] {
        assert_eq!(c.anchors[&v].1, AnchorKind::ParallelArcEnd);
    }
}

#[test]
fn flin7c_cut_arc_distinct_ids() {
    let c = variants(vec![arc(7, 1, 2)], vec![cut(7, 400)]);
    assert_eq!(c.links.len(), 2);
    let (a, b) = (&c.links[0], &c.links[1]);
    assert_eq!(a.arcs[0].0, b.arcs[0].0);
    assert_ne!(a.birth, b.birth);
    let legacy = a.birth.legacy_v1_provenance_id();
    assert_eq!(legacy, b.birth.legacy_v1_provenance_id());
    assert!([a.id, b.id].iter().all(|id| *id != legacy));
    eprintln!(
        "mint_v1_min_key would give both pieces {legacy:?}, v2 assigns {:?} and {:?}",
        a.id, b.id
    );
    assert_ne!(
        a.id, b.id,
        "mint_v1_min_key cannot distinguish these two pieces"
    );
    assert_eq!(
        c.cuts[&(7, 400)].0,
        carrier::cut_anchor_id(&lines(), 7, 400)
    );
}

#[test]
fn anchored_return_has_a_circular_link_and_preserves_the_junction() {
    let mut rows = triangle("baseline_edges");
    rows.push(arc(4, 2, 7));
    let c = variants(rows, vec![]);
    assert_eq!(c.anchors[&2].1, AnchorKind::Junction { degree: 3 });
    assert_eq!(c.census.closed_total(), 0, "not an anchorless component");
    assert_eq!(c.links.len(), 2);
    assert!(
        c.links
            .iter()
            .any(|l| matches!(l.shape,LinkShape::Closed{at,..} if at==c.anchors[&2].0))
    );
}

#[test]
fn a_cut_does_not_erase_parallel_source_incidence() {
    let c = variants(vec![arc(8, 31, 30), arc(7, 30, 31)], vec![cut(7, 320)]);
    assert_eq!(c.census.parallel_total(), 1);
    assert_eq!(c.links.len(), 3);
    assert!(c.links.iter().all(|l| l.arcs.len() == 1));
    assert!(
        c.anchors
            .values()
            .all(|v| v.1 == AnchorKind::ParallelArcEnd)
    );
}

#[test]
fn a_cut_self_loop_keeps_its_source_frame_and_census() {
    let c = variants(vec![arc(7, 2, 2)], vec![cut(7, 200), cut(7, 620)]);
    assert_eq!(c.census.self_loop_total(), 1);
    assert_eq!(c.census.parallel_total(), 0);
    assert_eq!(c.links.len(), 2);
    assert_eq!(
        c.cuts.keys().copied().collect::<Vec<_>>(),
        [(7, 387), (7, 807)]
    );
}

// Stable SplitMix64 draws keep the entire multigraph reproducible from
// the logged seed. The sample size, generators and counterchecks are fixed.
struct Stream(u64);
impl Stream {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % u64::from(n)) as u32
    }
}

#[test]
fn closed_links_randomized_metamorphic() {
    let mut roots = Vec::new();
    let (mut loops, mut parallel, mut cycles, mut internal) = (0, 0, 0, 0);
    for seed in 0..1000_u64 {
        let mut rand = Stream(seed);
        let vertices = 1 + rand.next(16);
        let mut rows: Vec<_> = (1..=1 + rand.next(30))
            .map(|i| arc(i, rand.next(vertices), rand.next(vertices)))
            .collect();
        let mut cuts = Vec::new();
        let mut multiplicity = BTreeMap::<_, u64>::new();
        let mut self_loops = 0;
        for a in &rows {
            if a.from == a.to {
                self_loops += 1;
            } else {
                *multiplicity
                    .entry((a.from.min(a.to), a.from.max(a.to)))
                    .or_default() += 1;
            }
            if rand.next(5) == 0 {
                cuts.push(cut(a.key, u64::from(1 + rand.next(999))));
            }
        }
        let pairs = multiplicity.values().map(|n| n * (n - 1) / 2).sum::<u64>();
        // The random cores cover high multiplicity and loops but have
        // no isolated degree-two cycles. Add one disjoint ring to every
        // fourth core, leaving the 1,000 draws and their cuts intact.
        if seed.is_multiple_of(4) {
            let n = 3 + rand.next(7);
            rows.extend((0..n).map(|i| arc(100 + i, vertices + i, vertices + (i + 1) % n)));
        }
        let c = build(&rows, &cuts);
        assert_eq!(c.census.self_loop_total(), self_loops, "seed={seed}");
        assert_eq!(c.census.parallel_total(), pairs, "seed={seed}");
        let original = check(&c, &rows, &cuts);
        for a in &mut rows {
            if rand.next(2) == 0 {
                reverse(a, &mut cuts);
            }
        }
        for i in (1..rows.len()).rev() {
            rows.swap(i, rand.next(i as u32 + 1) as usize);
        }
        cuts.reverse();
        let shuffled = build(&rows, &cuts);
        assert_eq!(c.root(), shuffled.root(), "seed={seed}");
        assert_eq!(c.census, shuffled.census, "seed={seed}");
        assert_eq!(original, check(&shuffled, &rows, &cuts), "seed={seed}");
        assert_eq!(c.cuts, shuffled.cuts, "seed={seed}");
        assert_eq!(c.anchors, shuffled.anchors, "seed={seed}");
        loops += self_loops;
        parallel += pairs;
        cycles += c.census.closed_total();
        internal += cuts.len();
        roots.extend(c.root().to_bytes());
    }
    assert_eq!((loops, parallel, cycles, internal), (3155, 6902, 250, 3082));
    eprintln!(
        "1000 multigraphs, self loops={loops} parallel pairs={parallel} anchorless={cycles} cuts={internal} root sample={}",
        ContentHash::hash(&roots)
    );
}

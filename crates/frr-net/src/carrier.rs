//! Carrier build A1, stage S1 (BD-0036; plan §12.6 A1 steps 2–5): anchors and
//! junction-anchored links from one NARN lines release and its nodes release.
//!
//! - **Anchors.** Nodes of degree ≠ 2 (`EndOfTrack` for degree 1, `Junction`
//!   above 2), international boundary nodes (`Border`), and both ends of any
//!   parallel source arcs (`ParallelArcEnd`), in that precedence. Nodes are
//!   FRA node IDs as the arcs name them; a node missing from the nodes release
//!   keeps its raw incidence.
//! - **Cuts.** [`build_cut`] also takes internal anchors on arcs ([`Cut`]). A
//!   cut arc splits into parts at its cuts, and every cut is an anchor of the
//!   given kind, so each part ends a link (F-LIN-7 (c)). Cut anchor IDs are
//!   `blake3("frr.anchor.cut.v1" ‖ lines release ‖ FRA arc key ‖ measure)[..16]`
//!   (HYPOTHESIS, like node anchors).
//! - **Normalize, then walk.** A self-loop is its own `Closed` link at its
//!   node. Parallel arcs never merge: their ends are anchors, so each is its own
//!   link. Every other link is a maximal chain between anchors through
//!   degree-2 nodes. A component with no anchor is one `Closed` link at its
//!   smallest node key (`ClosedRepresentative`).
//! - **Canonical direction.** An open link runs from its smaller `AnchorId`;
//!   a link whose two ends are one anchor, and a closed component, runs in the
//!   direction whose source-key sequence is smaller. A self-loop runs in the
//!   direction of its smaller quantized vertex sequence. The choice depends
//!   only on keys (and a self-loop's geometry), so reversing an arc's
//!   digitizing direction or permuting ingest order changes no identity
//!   (PO-NET-12). Each arc records whether the canonical direction is its
//!   digitized one.
//! - **Mint.** Birth keys name the lane, the lines release, the canonical
//!   endpoints and each source arc with its source-measure interval (the whole
//!   arc, or one part of a cut arc).
//!   Links are minted in canonical birth-key order with the schema's `frr.link.v2`
//!   rule. Anchor IDs are `blake3("frr.anchor.v1" ‖ nodes release ‖ FRA node
//!   key)[..16]` (HYPOTHESIS: the plan names no anchor formula). Every minted
//!   ID is `IdContract::InternalOnly` (DR-1).
//! - **Census** of closed components, self-loops and parallel pairs, by the
//!   country and NET class of the smallest-key arc involved (§12.6 A1 step 5).
//!
//! [`coverage`] measures source coverage as an interval union (step 7), as
//! the schema's `CarrierCoverage`. Lengths (step 6) and the projection receipt
//! are not built here yet; [`crate::narn`] feeds the build from a NARN release
//! set (step 1).

use std::collections::{BTreeMap, BTreeSet};

mod spans;
pub use spans::link_version;

use frr_core::{ContentHash, lane::LicenceLane, quantity::Mm};
use frr_net_schema::{
    AnchorId, AnchorKind, BorderKind, CarrierCoverage, IdContract, LinkBirthKey, LinkId,
    LinkIdRegistry, LinkShape, NativeKey, Orientation, ReleaseId, SchemaError, SourceKey,
    SourceMeasureRange,
};

/// One source arc as the build reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceArc {
    /// `FRAARCID`.
    pub key: u32,
    /// `FRFRANODE`.
    pub from: u32,
    /// `TOFRANODE`.
    pub to: u32,
    /// The source length, greater than zero.
    pub length: Mm,
    pub country: String,
    pub net: Option<String>,
    /// Quantized vertices in digitized order; used only to orient a self-loop.
    pub vertices: Vec<[i64; 2]>,
}

/// One source node as the build reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceNode {
    /// `FRANODEID`.
    pub key: u32,
    pub country: String,
    /// `BNDRY` 2: an international boundary.
    pub international: bool,
}

/// One built link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarrierLink {
    pub id: LinkId,
    pub contract: IdContract,
    pub birth: LinkBirthKey,
    pub shape: LinkShape,
    /// Source arcs in canonical order, each with whether the canonical
    /// direction is its digitized direction.
    pub arcs: Vec<(u32, bool)>,
    /// Each arc's source-measure interval on this link, in `arcs` order: the
    /// whole arc, or one part of a cut arc. Measures run from the arc's
    /// smaller-key end node, so re-digitizing an arc moves none (PO-NET-12;
    /// HYPOTHESIS: the plan fixes no measure origin). A self-loop measures
    /// along its lexicographically smaller quantized vertex sequence.
    pub measures: Vec<SourceMeasureRange>,
}

/// An internal anchor on a source arc (§12.6 A1 step 3): the arc is cut there
/// and each part becomes its own link (F-LIN-7 (c)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    /// `FRAARCID`.
    pub arc: u32,
    /// The source measure from the arc's digitized start, strictly inside it.
    pub at: Mm,
    pub kind: AnchorKind,
}

/// Counts by (country, NET class).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Census {
    pub closed_components: BTreeMap<(String, String), u64>,
    pub self_loops: BTreeMap<(String, String), u64>,
    pub parallel_pairs: BTreeMap<(String, String), u64>,
}

impl Census {
    fn add(map: &mut BTreeMap<(String, String), u64>, arc: &SourceArc, n: u64) {
        let class = (arc.country.clone(), arc.net.clone().unwrap_or_default());
        *map.entry(class).or_default() += n;
    }

    fn total(map: &BTreeMap<(String, String), u64>) -> u64 {
        map.values().sum()
    }

    pub fn closed_total(&self) -> u64 {
        Self::total(&self.closed_components)
    }

    pub fn self_loop_total(&self) -> u64 {
        Self::total(&self.self_loops)
    }

    pub fn parallel_total(&self) -> u64 {
        Self::total(&self.parallel_pairs)
    }
}

/// A built carrier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carrier {
    /// Every anchor, by FRA node key.
    pub anchors: BTreeMap<u32, (AnchorId, AnchorKind)>,
    /// Every cut anchor, by arc key and measure (see [`CarrierLink::measures`]).
    pub cuts: BTreeMap<(u32, u64), (AnchorId, AnchorKind)>,
    /// Links in canonical birth-key order.
    pub links: Vec<CarrierLink>,
    pub census: Census,
    pub registry: LinkIdRegistry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildFault {
    /// Two arcs share a `FRAARCID`.
    DuplicateArc(u32),
    /// Two nodes share a `FRANODEID`.
    DuplicateNode(u32),
    /// An arc with no source length.
    ZeroLength(u32),
    /// A cut on an unknown arc, not strictly inside its arc, or repeated.
    BadCut {
        arc: u32,
        at: u64,
    },
    Schema(SchemaError),
}

impl From<SchemaError> for BuildFault {
    fn from(e: SchemaError) -> Self {
        Self::Schema(e)
    }
}

fn truncated(bytes: &[u8]) -> AnchorId {
    let hash = ContentHash::hash(bytes);
    let mut prefix = [0; 16];
    prefix.copy_from_slice(&hash.as_bytes()[..16]);
    AnchorId::from_bytes(prefix)
}

/// The anchor ID of an FRA node in a nodes release.
pub fn anchor_id(nodes: &ReleaseId, node: u32) -> AnchorId {
    let mut bytes = b"frr.anchor.v1".to_vec();
    bytes.extend(nodes.canonical_bytes());
    bytes.extend(NativeKey::FraNode(node).canonical_bytes());
    truncated(&bytes)
}

/// The anchor ID of a cut on a lines-release arc, `at` mm from the arc's
/// canonical origin (see [`CarrierLink::measures`]).
pub fn cut_anchor_id(lines: &ReleaseId, arc: u32, at: u64) -> AnchorId {
    let mut bytes = b"frr.anchor.cut.v1".to_vec();
    bytes.extend(lines.canonical_bytes());
    bytes.extend(NativeKey::FraArc(arc).canonical_bytes());
    bytes.extend(at.to_be_bytes());
    truncated(&bytes)
}

/// A graph node: an FRA node, or a cut (arc key, measure from the arc's
/// smaller-key end).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    Fra(u32),
    Cut(u32, u64),
}

/// One part of a source arc between consecutive nodes, in digitized order.
struct Seg {
    arc: usize,
    from: Node,
    to: Node,
    /// The part's measures from the arc's smaller-key end, `lo < hi`.
    lo: u64,
    hi: u64,
}

/// Whether an arc's measures run against its digitized direction: they start
/// at its smaller-key end, so re-digitizing an arc moves no measure. A
/// self-loop has equal keys, so the geometry determines the frame.
fn flipped(arc: &SourceArc) -> bool {
    arc.from > arc.to || (arc.from == arc.to && reverse_loop(&arc.vertices))
}

pub(crate) fn reverse_loop(vertices: &[[i64; 2]]) -> bool {
    vertices.iter().cmp(vertices.iter().rev()).is_gt()
}

/// A digitized position on `arc` as a measure from its smaller-key end.
fn measure(arc: &SourceArc, at: u64) -> u64 {
    if flipped(arc) {
        arc.length.get() - at
    } else {
        at
    }
}

/// A half-edge: a part index and whether leaving the node follows the arc's
/// digitized direction.
type Half = (usize, bool);

struct Adjacency<'a> {
    segs: &'a [Seg],
    /// Non-loop half-edges per node, in part order.
    adj: BTreeMap<Node, Vec<Half>>,
    anchors: BTreeMap<Node, AnchorKind>,
}

impl Adjacency<'_> {
    fn far(&self, (i, forward): Half) -> Node {
        let seg = &self.segs[i];
        if forward { seg.to } else { seg.from }
    }

    /// Walk from `start` along `first` until an anchor, or back to `start`.
    fn walk(&self, start: Node, first: Half) -> (Vec<Half>, Node) {
        let mut path = vec![first];
        let mut at = self.far(first);
        let mut came = first.0;
        while at != start && !self.anchors.contains_key(&at) {
            let next = self.adj[&at]
                .iter()
                .copied()
                .find(|(i, _)| *i != came)
                .expect("a non-anchor node has degree 2 with two distinct parts");
            path.push(next);
            came = next.0;
            at = self.far(next);
        }
        (path, at)
    }
}

/// The same chain walked from its other end.
fn reversed(path: &[Half]) -> Vec<Half> {
    path.iter().rev().map(|(i, f)| (*i, !*f)).collect()
}

/// A chain's parts as (source key, start measure), in walk order.
fn keys(arcs: &[SourceArc], segs: &[Seg], path: &[Half]) -> Vec<(u32, u64)> {
    path.iter()
        .map(|(i, _)| (arcs[segs[*i].arc].key, segs[*i].lo))
        .collect()
}

/// Build the carrier of one lines release over its nodes release.
pub fn build(
    lane: LicenceLane,
    lines: &ReleaseId,
    nodes_release: &ReleaseId,
    arcs: &[SourceArc],
    nodes: &[SourceNode],
) -> Result<Carrier, BuildFault> {
    build_cut(lane, lines, nodes_release, arcs, nodes, &[])
}

/// The macro subset (plan §12.6 A9): arcs whose `NET` is `M` (`Main`) or `I`
/// (`MajorIndustrialLead`). Built as a carrier, the subset's links run between
/// nodes whose degree within it is not 2, borders and parallel-arc ends, so a
/// yard, siding or minor lead leaving a main line no longer splits it: the
/// plan's links "contracted between major junctions, terminals and borders".
/// HYPOTHESIS: this is B1 A-002's sizing rule (US 18,836 macro links); the
/// plan defines "major junction" no further.
pub fn macro_arcs(arcs: &[SourceArc]) -> Vec<SourceArc> {
    arcs.iter()
        .filter(|a| matches!(a.net.as_deref(), Some("M" | "I")))
        .cloned()
        .collect()
}

/// [`build`], with each arc also cut at its internal anchors (F-LIN-7 (c)).
pub fn build_cut(
    lane: LicenceLane,
    lines: &ReleaseId,
    nodes_release: &ReleaseId,
    arcs: &[SourceArc],
    nodes: &[SourceNode],
    cuts: &[Cut],
) -> Result<Carrier, BuildFault> {
    let mut index = BTreeMap::new();
    for (i, arc) in arcs.iter().enumerate() {
        if index.insert(arc.key, i).is_some() {
            return Err(BuildFault::DuplicateArc(arc.key));
        }
        if arc.length.get() == 0 {
            return Err(BuildFault::ZeroLength(arc.key));
        }
    }
    let mut node_info = BTreeMap::new();
    for node in nodes {
        if node_info.insert(node.key, node).is_some() {
            return Err(BuildFault::DuplicateNode(node.key));
        }
    }
    // Digitized cut positions per arc index; kinds by cut node.
    let mut cut_at: BTreeMap<usize, BTreeSet<u64>> = BTreeMap::new();
    let mut cut_kinds: BTreeMap<Node, AnchorKind> = BTreeMap::new();
    for cut in cuts {
        let at = cut.at.get();
        let bad = BuildFault::BadCut { arc: cut.arc, at };
        let Some(&i) = index.get(&cut.arc) else {
            return Err(bad);
        };
        let arc = &arcs[i];
        if at == 0 || at >= arc.length.get() || !cut_at.entry(i).or_default().insert(at) {
            return Err(bad);
        }
        cut_kinds.insert(Node::Cut(arc.key, measure(arc, at)), cut.kind.clone());
    }

    // Parts in arc-key order, so every scan is independent of ingest order.
    let mut order: Vec<usize> = (0..arcs.len()).collect();
    order.sort_by_key(|i| arcs[*i].key);
    let mut segs: Vec<Seg> = Vec::new();
    for &i in &order {
        let arc = &arcs[i];
        let length = arc.length.get();
        let mut along = vec![(0, Node::Fra(arc.from))];
        for &at in cut_at.get(&i).into_iter().flatten() {
            along.push((at, Node::Cut(arc.key, measure(arc, at))));
        }
        along.push((length, Node::Fra(arc.to)));
        for pair in along.windows(2) {
            let ((p, from), (q, to)) = (pair[0], pair[1]);
            let (lo, hi) = if flipped(arc) {
                (length - q, length - p)
            } else {
                (p, q)
            };
            segs.push(Seg {
                arc: i,
                from,
                to,
                lo,
                hi,
            });
        }
    }

    let mut census = Census::default();
    let mut degree: BTreeMap<Node, u32> = BTreeMap::new();
    let mut adj: BTreeMap<Node, Vec<Half>> = BTreeMap::new();
    let mut loops = Vec::new();
    // Normalize the source multigraph before counting parts. Cutting one
    // parallel track must preserve the other track's boundary anchors.
    // Conversely, two halves of one loop are not two source tracks.
    let mut pairs = BTreeMap::<(u32, u32), (usize, u64)>::new();
    for &i in &order {
        let arc = &arcs[i];
        if arc.from == arc.to {
            Census::add(&mut census.self_loops, arc, 1);
        } else {
            pairs
                .entry((arc.from.min(arc.to), arc.from.max(arc.to)))
                .or_insert((i, 0))
                .1 += 1;
        }
    }
    let mut countries: BTreeMap<Node, BTreeSet<&str>> = BTreeMap::new();
    for (s, seg) in segs.iter().enumerate() {
        let arc = &arcs[seg.arc];
        *degree.entry(seg.from).or_default() += 1;
        *degree.entry(seg.to).or_default() += 1;
        countries.entry(seg.from).or_default().insert(&arc.country);
        countries.entry(seg.to).or_default().insert(&arc.country);
        if seg.from == seg.to {
            loops.push(s);
            continue;
        }
        adj.entry(seg.from).or_default().push((s, true));
        adj.entry(seg.to).or_default().push((s, false));
    }

    let mut anchors: BTreeMap<Node, AnchorKind> = BTreeMap::new();
    for (&node, &d) in &degree {
        let Node::Fra(key) = node else {
            anchors.insert(node, cut_kinds[&node].clone());
            continue;
        };
        let international = node_info.get(&key).is_some_and(|n| n.international);
        let kind = if international {
            let mexico = countries[&node].contains("MX")
                || node_info.get(&key).is_some_and(|n| n.country == "MX");
            Some(AnchorKind::Border(if mexico {
                BorderKind::UsMx
            } else {
                BorderKind::UsCa
            }))
        } else if d == 1 {
            Some(AnchorKind::EndOfTrack)
        } else if d != 2 {
            Some(AnchorKind::Junction {
                degree: u8::try_from(d).unwrap_or(u8::MAX),
            })
        } else {
            None
        };
        if let Some(kind) = kind {
            anchors.insert(node, kind);
        }
    }
    for ((a, b), (first, n)) in pairs {
        if n < 2 {
            continue;
        }
        Census::add(&mut census.parallel_pairs, &arcs[first], n * (n - 1) / 2);
        for node in [a, b] {
            anchors
                .entry(Node::Fra(node))
                .or_insert(AnchorKind::ParallelArcEnd);
        }
    }

    let graph = Adjacency {
        segs: &segs,
        adj,
        anchors,
    };
    let mut used = vec![false; segs.len()];
    // (start node, end node, canonical path, closed?)
    let mut chains: Vec<(Node, Node, Vec<Half>, bool)> = Vec::new();

    for &s in &loops {
        used[s] = true;
        let arc = &arcs[segs[s].arc];
        let forward = !flipped(arc);
        chains.push((segs[s].from, segs[s].from, vec![(s, forward)], true));
    }

    let anchor_nodes: Vec<Node> = graph.anchors.keys().copied().collect();
    for &a in &anchor_nodes {
        let Some(halves) = graph.adj.get(&a) else {
            continue;
        };
        for &half in halves {
            if used[half.0] {
                continue;
            }
            let (path, end) = graph.walk(a, half);
            for (j, _) in &path {
                used[*j] = true;
            }
            // A degree-three junction with a returning chain needs a
            // circular measure. Its anchor remains a junction and the
            // component does not enter the anchorless census.
            chains.push((a, end, path, a == end));
        }
    }

    // Anchorless components. Nodes are visited in key order, so the first
    // node seen in a component is its smallest: the representative. Cut nodes
    // are anchors, so a representative is always an FRA node.
    let mut rest: Vec<Node> = (0..segs.len())
        .filter(|s| !used[*s])
        .flat_map(|s| [segs[s].from, segs[s].to])
        .collect::<BTreeSet<Node>>()
        .into_iter()
        .collect();
    if cfg!(feature = "mut-net-mint-visit-order") {
        // Potency mutant: start each closed walk at the first node in ingest
        // order instead of the smallest key, so the birth key follows the
        // visit order.
        eprintln!("MUTANT_ACTIVATED: mut-net-mint-visit-order");
        let mut unused: Vec<usize> = (0..segs.len()).filter(|s| !used[*s]).collect();
        unused.sort_by_key(|s| segs[*s].arc);
        rest.clear();
        for s in unused {
            for node in [segs[s].from, segs[s].to] {
                if !rest.contains(&node) {
                    rest.push(node);
                }
            }
        }
    }
    for node in rest {
        let Some(&first) = graph.adj[&node].iter().find(|(s, _)| !used[*s]) else {
            continue;
        };
        let (path, end) = graph.walk(node, first);
        debug_assert_eq!(end, node, "an anchorless component is a cycle");
        for (j, _) in &path {
            used[*j] = true;
        }
        let min_arc = path
            .iter()
            .map(|(s, _)| segs[*s].arc)
            .min_by_key(|i| arcs[*i].key)
            .expect("non-empty");
        Census::add(&mut census.closed_components, &arcs[min_arc], 1);
        chains.push((node, node, path, true));
    }

    let id_of = |node: Node| match node {
        Node::Fra(key) => anchor_id(nodes_release, key),
        Node::Cut(arc, at) => cut_anchor_id(lines, arc, at),
    };
    // Anchor IDs for every anchor and closed representative.
    let mut anchor_ids: BTreeMap<Node, (AnchorId, AnchorKind)> = graph
        .anchors
        .iter()
        .map(|(n, k)| (*n, (id_of(*n), k.clone())))
        .collect();
    let mut drafts = Vec::new();
    for (start, end, path, closed) in chains {
        let canonical = if closed && path.len() == 1 {
            path
        } else {
            let back = reversed(&path);
            let (sa, ea) = (id_of(start), id_of(end));
            let take_back = if sa == ea {
                keys(arcs, &segs, &back) < keys(arcs, &segs, &path)
            } else {
                ea < sa
            };
            if take_back { back } else { path }
        };
        let (from, to) = if closed {
            (start, start)
        } else {
            let first = canonical[0];
            let last = *canonical.last().expect("non-empty");
            let seg = &segs[first.0];
            let from = if first.1 { seg.from } else { seg.to };
            (from, graph.far(last))
        };
        let (fa, ta) = (id_of(from), id_of(to));
        for (node, id) in [(from, fa), (to, ta)] {
            anchor_ids
                .entry(node)
                .or_insert((id, AnchorKind::ClosedRepresentative));
        }
        let measures = canonical
            .iter()
            .map(|(s, _)| SourceMeasureRange::new(Mm::new(segs[*s].lo), Mm::new(segs[*s].hi)))
            .collect::<Result<Vec<_>, SchemaError>>()?;
        let sources = canonical
            .iter()
            .zip(&measures)
            .map(|((s, _), range)| {
                let key = SourceKey {
                    release: lines.clone(),
                    key: NativeKey::FraArc(arcs[segs[*s].arc].key),
                };
                (key, *range)
            })
            .collect();
        let birth = LinkBirthKey::from_sources(lane, None, lines.clone(), fa, ta, sources)?;
        let shape = if closed {
            LinkShape::Closed {
                at: fa,
                orientation: Orientation::Canonical,
            }
        } else {
            LinkShape::Open { from: fa, to: ta }
        };
        let order: Vec<(u32, bool)> = canonical
            .iter()
            .map(|(s, f)| (arcs[segs[*s].arc].key, *f))
            .collect();
        drafts.push((birth, shape, order, measures));
    }
    drafts.sort_by_cached_key(|(birth, ..)| birth.canonical_bytes());
    let mut registry = LinkIdRegistry::default();
    let mut links = Vec::with_capacity(drafts.len());
    for (birth, shape, order, measures) in drafts {
        let id = registry.mint(&birth)?;
        links.push(CarrierLink {
            id,
            contract: IdContract::InternalOnly,
            birth,
            shape,
            arcs: order,
            measures,
        });
    }
    let (mut fra, mut cut_anchors) = (BTreeMap::new(), BTreeMap::new());
    for (node, entry) in anchor_ids {
        match node {
            Node::Fra(key) => {
                fra.insert(key, entry);
            }
            Node::Cut(arc, at) => {
                cut_anchors.insert((arc, at), entry);
            }
        }
    }
    Ok(Carrier {
        anchors: fra,
        cuts: cut_anchors,
        links,
        census,
        registry,
    })
}

impl Carrier {
    /// Reproduce the Open A1 result from the verified release before
    /// trusting a materialized carrier. A record diagnostic may omit links
    /// (conservation will report those holes), but every link it supplies
    /// must be the original link in canonical order, including its current
    /// measures and incidence. Dated inputs must be complete.
    pub(crate) fn matches_release(
        &self,
        lines: &ReleaseId,
        nodes_release: &ReleaseId,
        arcs: &[SourceArc],
        nodes: &[SourceNode],
        require_complete: bool,
    ) -> bool {
        // Internal anchors in Carrier are indexed from the canonical
        // origin. build_cut takes positions from the digitized start. The
        // mirror transformation is its own inverse on an interior point.
        let mut cuts = Vec::with_capacity(self.cuts.len());
        if !self.cuts.is_empty() {
            let by_key: BTreeMap<_, _> = arcs.iter().map(|a| (a.key, a)).collect();
            for (&(key, at), (_, kind)) in &self.cuts {
                let Some(arc) = by_key.get(&key) else {
                    return false;
                };
                if at == 0 || at >= arc.length.get() {
                    return false;
                }
                cuts.push(Cut {
                    arc: key,
                    at: Mm::new(measure(arc, at)),
                    kind: kind.clone(),
                });
            }
        }
        let Ok(source) = build_cut(LicenceLane::Open, lines, nodes_release, arcs, nodes, &cuts)
        else {
            return false;
        };
        if require_complete || source.links.len() <= self.links.len() {
            return source == *self;
        }
        let mut originals = source.links.iter();
        self.anchors == source.anchors
            && self.cuts == source.cuts
            && self.census == source.census
            && self.registry == source.registry
            && self
                .links
                .iter()
                .all(|link| originals.any(|item| item == link))
    }

    /// The carrier root: every link's ID, birth key and shape, in ID order.
    /// Independent of arc digitizing direction and ingest order.
    pub fn root(&self) -> ContentHash {
        let mut ordered: Vec<&CarrierLink> = self.links.iter().collect();
        ordered.sort_by_key(|l| l.id);
        let mut bytes = b"frr.net.carrier-root.v1\0".to_vec();
        for link in ordered {
            bytes.extend_from_slice(&link.id.to_bytes());
            let birth = link.birth.canonical_bytes();
            bytes.extend_from_slice(&(birth.len() as u64).to_be_bytes());
            bytes.extend_from_slice(&birth);
            match link.shape {
                LinkShape::Open { from, to } => {
                    bytes.push(0);
                    bytes.extend_from_slice(&from.to_bytes());
                    bytes.extend_from_slice(&to.to_bytes());
                }
                LinkShape::Closed { at, orientation } => {
                    bytes.push(1);
                    bytes.extend_from_slice(&at.to_bytes());
                    bytes.push(u8::from(orientation == Orientation::Reversed));
                }
            }
        }
        ContentHash::hash(&bytes)
    }
}

/// Source coverage (§12.6 A1 step 7) as the schema's [`CarrierCoverage`]: for
/// every in-scope arc of the `lines` release, the union of the footprints'
/// source-measure intervals, never their sum, so a duplicate cannot make up
/// for a gap (PO-NET-13). Footprints are (arc key, from mm, to mm), clipped to
/// their arc; footprints on other arcs are ignored. Overlaps carry their
/// multiplicity (saturating at 255); intervals that only touch do not overlap.
/// `by_parent` holds (source mm, covered mm) for the lines source; the census
/// totals come from `census`. `routed_mm` is 0: nothing is routed until the
/// routing projection exists.
pub fn coverage(
    lines: &ReleaseId,
    arcs: &[SourceArc],
    footprints: &[(u32, u64, u64)],
    census: &Census,
) -> Result<CarrierCoverage, SchemaError> {
    let mut by_arc: BTreeMap<u32, Vec<(u64, u64)>> = BTreeMap::new();
    for &(key, from, to) in footprints {
        by_arc
            .entry(key)
            .or_default()
            .push((from.min(to), from.max(to)));
    }
    let source = |key: u32| SourceKey {
        release: lines.clone(),
        key: NativeKey::FraArc(key),
    };
    let (mut source_arc_mm, mut covered_mm) = (0_u64, 0_u64);
    let (mut uncovered, mut overlaps) = (Vec::new(), Vec::new());
    let mut ordered: Vec<&SourceArc> = arcs.iter().collect();
    ordered.sort_by_key(|a| a.key);
    for arc in ordered {
        let length = arc.length.get();
        source_arc_mm = source_arc_mm
            .checked_add(length)
            .ok_or(SchemaError::InvalidMeasure)?;
        let spans = by_arc.get(&arc.key).map_or(&[][..], Vec::as_slice);
        sweep(length, spans, |range, depth| {
            if depth == 0 {
                uncovered.push((source(arc.key), range));
                return;
            }
            covered_mm += range.length().get();
            if depth > 1 {
                if cfg!(feature = "mut-net-coverage-sum") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-net-coverage-sum (overlapping footprints summed instead of unioned)"
                    );
                    covered_mm += range.length().get() * u64::try_from(depth - 1).unwrap_or(0);
                }
                overlaps.push((
                    source(arc.key),
                    range,
                    u8::try_from(depth).unwrap_or(u8::MAX),
                ));
            }
        })?;
    }
    let count = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
    Ok(CarrierCoverage {
        source_arc_mm,
        covered_mm,
        uncovered,
        overlaps,
        by_parent: BTreeMap::from([(lines.source.clone(), (source_arc_mm, covered_mm))]),
        routed_mm: 0,
        closed_components: count(census.closed_total()),
        self_loops: count(census.self_loop_total()),
        parallel_pairs: count(census.parallel_total()),
    })
}

/// Visit a source's half-open intervals in measure order, including gaps.
/// Native keys remain with the caller, so the same sweep covers NARN and
/// other parents without assigning FRA keys to non-NARN features.
pub(crate) fn sweep(
    length: u64,
    spans: &[(u64, u64)],
    mut emit: impl FnMut(SourceMeasureRange, i64),
) -> Result<(), SchemaError> {
    let mut events: Vec<(u64, i64)> = spans
        .iter()
        .map(|&(a, b)| (a.min(length), b.min(length)))
        .filter(|(a, b)| a < b)
        .flat_map(|(a, b)| [(a, 1), (b, -1)])
        .collect();
    // At the same measure an end sorts before a start.
    events.sort_unstable();
    let (mut depth, mut at) = (0_i64, 0_u64);
    for (x, d) in events.into_iter().chain([(length, 0)]) {
        if x > at {
            emit(SourceMeasureRange::new(Mm::new(at), Mm::new(x))?, depth);
            at = x;
        }
        depth += d;
    }
    Ok(())
}

impl Carrier {
    /// Each link's parts on the arcs of `arcs`, as (arc key, from mm, to mm)
    /// footprints in [`CarrierLink::measures`] terms.
    pub fn footprints(&self, arcs: &[SourceArc]) -> Vec<(u32, u64, u64)> {
        let known: BTreeSet<u32> = arcs.iter().map(|a| a.key).collect();
        self.links
            .iter()
            .flat_map(|l| l.arcs.iter().zip(&l.measures))
            .filter(|((key, _), _)| known.contains(key))
            .map(|((key, _), m)| (*key, m.from.get(), m.to.get()))
            .collect()
    }
}

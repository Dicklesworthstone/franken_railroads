//! BD-0036 A1 step 1: the carrier build fed by a NARN release set, on the
//! committed BD-0032.2 fixtures (SRC-NA-001/002 1.0: 20 arcs, 30 nodes; the
//! nodes of arcs 328175 and 315770 are left out). Expected counts come from an
//! independent Python walk of the fixture rows.

use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId},
    time::UtcMillis,
};
use frr_ingest::{
    CanonicalTable,
    narn::{self, NarnArc, NarnNode},
    narn_set::{self, Capture, Coherence, CoherenceReceipt},
};
use frr_net::{
    carrier,
    narn::{self as roadbed, NarnCarrier, NarnFault},
    schema::{CoherenceReceiptRef, ReleaseId},
};
use frr_src::admission::AdmissionId;

macro_rules! fixture {
    ($src:literal, $file:literal) => {
        include_bytes!(concat!("../../../fixtures/ingest/", $src, "/1.0/", $file))
    };
}

fn lines_table() -> CanonicalTable<NarnArc> {
    narn::lines(
        fixture!("SRC-NA-001", "layer.json"),
        fixture!("SRC-NA-001", "ids.json"),
        &[fixture!("SRC-NA-001", "page-1.json").to_vec()],
    )
    .unwrap()
}

fn nodes_table() -> CanonicalTable<NarnNode> {
    narn::nodes(
        fixture!("SRC-NA-002", "layer.json"),
        fixture!("SRC-NA-002", "ids.json"),
        &[fixture!("SRC-NA-002", "page-1.json").to_vec()],
    )
    .unwrap()
}

/// The arcs whose end nodes are all in the nodes fixture.
fn resolving(lines: CanonicalTable<NarnArc>) -> CanonicalTable<NarnArc> {
    CanonicalTable::new(
        lines
            .rows
            .into_iter()
            .filter(|a| a.arc != 328175 && a.arc != 315770)
            .collect(),
    )
}

fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}

fn receipt(lines: &CanonicalTable<NarnArc>, nodes: &CanonicalTable<NarnNode>) -> CoherenceReceipt {
    let capture = |label: &str, n: u8| {
        (
            AdmissionId(ContentHash::hash(label.as_bytes())),
            SnapshotId(Sha256([n; 32])),
            UtcMillis::new(1_796_017_834_944),
            UtcMillis::new(1_792_540_079_731),
        )
    };
    let (la, ls, lr, le) = capture("lines", 1);
    let (na, ns, nr, ne) = capture("nodes", 2);
    narn_set::receipt(
        &Capture {
            admission: la,
            snapshot: ls,
            retrieved_at: lr,
            data_last_edit: le,
            table: lines,
        },
        &Capture {
            admission: na,
            snapshot: ns,
            retrieved_at: nr,
            data_last_edit: ne,
            table: nodes,
        },
        None,
    )
}

fn build(
    receipt: &CoherenceReceipt,
    lines: &CanonicalTable<NarnArc>,
    nodes: &CanonicalTable<NarnNode>,
) -> Result<NarnCarrier, NarnFault> {
    roadbed::build(
        LicenceLane::Open,
        &release("SRC-NA-001", 1),
        &release("SRC-NA-002", 2),
        receipt,
        lines,
        nodes,
    )
}

/// A `StructuralOnly` set builds, keeps its verdict and its receipt
/// reference, and covers every source millimetre exactly once.
#[test]
fn structural_only_verdict_copied() {
    let (lines, nodes) = (resolving(lines_table()), nodes_table());
    let receipt = receipt(&lines, &nodes);
    assert_eq!(receipt.coherence, Coherence::StructuralOnly);
    let built = build(&receipt, &lines, &nodes).unwrap();
    assert_eq!(built.coherence, Coherence::StructuralOnly);
    assert_eq!(
        built.coherence_ref,
        CoherenceReceiptRef::new(receipt.reference().0)
    );
    assert_eq!(built.arcs.len(), 18);
    assert_eq!(built.carrier.links.len(), 16);
    assert_eq!(built.carrier.census.parallel_total(), 1);
    assert_eq!(built.carrier.census.self_loop_total(), 0);
    let cover = carrier::coverage(
        &release("SRC-NA-001", 1),
        &built.arcs,
        &built.carrier.footprints(&built.arcs),
        &built.carrier.census,
    )
    .unwrap();
    assert_eq!(
        (cover.source_arc_mm, cover.covered_mm),
        (25_047_936, 25_047_936)
    );
    assert!(cover.uncovered.is_empty() && cover.overlaps.is_empty());
}

/// A `Mixed` set (two arcs dangle) still builds its coverage graph; the verdict
/// is copied, not repaired.
#[test]
fn mixed_verdict_copied() {
    let (lines, nodes) = (lines_table(), nodes_table());
    let receipt = receipt(&lines, &nodes);
    assert!(matches!(receipt.coherence, Coherence::Mixed { .. }));
    let built = build(&receipt, &lines, &nodes).unwrap();
    assert_eq!(built.coherence, receipt.coherence);
    assert_eq!(built.carrier.links.len(), 18);
}

/// The tables and releases must be the ones the receipt names.
#[test]
fn receipt_names_the_inputs() {
    let (lines, nodes) = (resolving(lines_table()), nodes_table());
    let receipt = receipt(&lines, &nodes);
    assert_eq!(
        build(&receipt, &lines_table(), &nodes),
        Err(NarnFault::TableMismatch("lines"))
    );
    let other = roadbed::build(
        LicenceLane::Open,
        &release("SRC-NA-001", 9),
        &release("SRC-NA-002", 2),
        &receipt,
        &lines,
        &nodes,
    );
    assert_eq!(other, Err(NarnFault::ReleaseMismatch("lines")));
}

#[test]
fn unchanged_row_counts_and_stale_digests_cannot_substitute_inputs() {
    let (mut lines, mut nodes) = (resolving(lines_table()), nodes_table());
    let mut binding = receipt(&lines, &nodes);
    let original = lines.rows[0].from_node;
    lines.rows[0].from_node = original + 1;
    assert_eq!(
        build(&binding, &lines, &nodes),
        Err(NarnFault::TableMismatch("lines"))
    );
    lines.rows[0].from_node = original;
    let before = nodes.rows[0].point[0].clone();
    nodes.rows[0].point[0] = "0".into();
    assert_eq!(
        build(&binding, &lines, &nodes),
        Err(NarnFault::TableMismatch("nodes"))
    );
    nodes.rows[0].point[0] = before;
    assert!(build(&binding, &lines, &nodes).is_ok());
    binding.coherence = Coherence::Coherent {
        publisher_evidence: "07".repeat(32),
    };
    assert_eq!(
        build(&binding, &lines, &nodes),
        Err(NarnFault::ReleaseMismatch("coherence"))
    );
    eprintln!("substituted endpoints, coordinates and unsupported coherence refused at build");
}

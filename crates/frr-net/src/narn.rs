//! Carrier build A1 step 1 (BD-0036; plan §12.6 A1): the build fed by a NARN
//! release set.
//!
//! The lines and nodes tables must be the ones the BD-0032.2 coherence receipt
//! names: same table digests and row counts, and the releases carry the
//! receipt's member snapshots. The receipt's verdict is copied, never upgraded
//! ("`StructuralOnly` never upgrades"). A `Mixed` set still builds, because the
//! coverage graph is preserved even where dated traversal must exclude it.
//!
//! Arcs keep their FRA keys and MILES length in mm. Nodes with `BNDRY` 2 are
//! international boundary anchors. A self-loop's vertices are quantized to
//! orient it.

use frr_core::{
    lane::LicenceLane,
    quantity::{Mm, Rational, Rounding},
};
use frr_ingest::{
    CanonicalTable,
    narn::{NarnArc, NarnNode},
    narn_set::{Coherence, CoherenceReceipt, MemberEvidence},
    units,
};
use frr_net_schema::{CoherenceReceiptRef, ReleaseId};

use crate::carrier::{self, BuildFault, Carrier, SourceArc, SourceNode};

/// A self-loop's vertices are quantized to 1e-9 degree (HYPOTHESIS: the plan
/// names no quantum).
pub const VERTEX_QUANTA_PER_DEGREE: i128 = 1_000_000_000;

/// The `BNDRY` value of an international boundary node.
const INTERNATIONAL: i64 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NarnFault {
    /// A table is not the one the receipt names (`"lines"` or `"nodes"`).
    TableMismatch(&'static str),
    /// A release does not carry the receipt's member snapshot.
    ReleaseMismatch(&'static str),
    /// An arc or node key outside the FRA `u32` range.
    KeyRange(i64),
    /// An arc with no MILES length.
    NoLength(i64),
    /// A self-loop vertex that is not a decimal coordinate.
    Vertex(i64),
    Build(BuildFault),
}

impl From<BuildFault> for NarnFault {
    fn from(e: BuildFault) -> Self {
        Self::Build(e)
    }
}

/// A carrier built from a NARN release set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NarnCarrier {
    pub carrier: Carrier,
    /// The source arcs it was built from, for coverage.
    pub arcs: Vec<SourceArc>,
    /// The coherence receipt, as a `ProjectionReceipt` names it.
    pub coherence_ref: CoherenceReceiptRef,
    /// The receipt's verdict, copied.
    pub coherence: Coherence,
}

fn member(
    evidence: &MemberEvidence,
    release: &ReleaseId,
    digest: String,
    rows: usize,
    role: &'static str,
) -> Result<(), NarnFault> {
    if evidence.snapshot != release.snapshot.0.to_string() {
        return Err(NarnFault::ReleaseMismatch(role));
    }
    if evidence.table != digest || usize::try_from(evidence.rows).ok() != Some(rows) {
        return Err(NarnFault::TableMismatch(role));
    }
    Ok(())
}

fn quantized(arc: &NarnArc) -> Result<Vec<[i64; 2]>, NarnFault> {
    let scale = Rational::from_integer(VERTEX_QUANTA_PER_DEGREE);
    let quantum = |text: &str| -> Option<i64> {
        let (n, _) = units::decimal(text)
            .ok()?
            .checked_mul(scale)
            .ok()?
            .rounded(Rounding::HalfEven)
            .ok()?;
        i64::try_from(n).ok()
    };
    arc.paths
        .iter()
        .flatten()
        .map(|[x, y]| Some([quantum(x.as_str())?, quantum(y.as_str())?]))
        .collect::<Option<Vec<_>>>()
        .ok_or(NarnFault::Vertex(arc.arc))
}

/// The build's view of NARN rows.
pub fn sources(
    lines: &[NarnArc],
    nodes: &[NarnNode],
) -> Result<(Vec<SourceArc>, Vec<SourceNode>), NarnFault> {
    let key = |k: i64| u32::try_from(k).map_err(|_| NarnFault::KeyRange(k));
    let arcs = lines
        .iter()
        .map(|a| {
            let length = a
                .length_mm
                .and_then(|mm| u64::try_from(mm).ok())
                .ok_or(NarnFault::NoLength(a.arc))?;
            let vertices = if a.from_node == a.to_node {
                quantized(a)?
            } else {
                Vec::new()
            };
            Ok(SourceArc {
                key: key(a.arc)?,
                from: key(a.from_node)?,
                to: key(a.to_node)?,
                length: Mm::new(length),
                country: a.country.clone(),
                net: a.net.clone(),
                vertices,
            })
        })
        .collect::<Result<Vec<_>, NarnFault>>()?;
    let nodes = nodes
        .iter()
        .map(|n| {
            Ok(SourceNode {
                key: key(n.node)?,
                country: n.country.clone(),
                international: n.boundary == Some(INTERNATIONAL),
            })
        })
        .collect::<Result<Vec<_>, NarnFault>>()?;
    Ok((arcs, nodes))
}

/// Build the carrier of a NARN release set under its coherence receipt.
pub fn build(
    lane: LicenceLane,
    lines_release: &ReleaseId,
    nodes_release: &ReleaseId,
    receipt: &CoherenceReceipt,
    lines: &CanonicalTable<NarnArc>,
    nodes: &CanonicalTable<NarnNode>,
) -> Result<NarnCarrier, NarnFault> {
    member(
        &receipt.lines,
        lines_release,
        lines.digest.0.to_string(),
        lines.rows.len(),
        "lines",
    )?;
    member(
        &receipt.nodes,
        nodes_release,
        nodes.digest.0.to_string(),
        nodes.rows.len(),
        "nodes",
    )?;
    let (arcs, source_nodes) = sources(&lines.rows, &nodes.rows)?;
    let carrier = carrier::build(lane, lines_release, nodes_release, &arcs, &source_nodes)?;
    Ok(NarnCarrier {
        carrier,
        arcs,
        coherence_ref: CoherenceReceiptRef::new(receipt.reference().0),
        coherence: receipt.coherence.clone(),
    })
}

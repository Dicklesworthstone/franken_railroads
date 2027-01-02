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
//! orient it. Step 6 measures each arc's geometry ([`lengths`]) and checks it
//! against MILES.

use std::collections::BTreeMap;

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

use crate::{
    carrier::{self, BuildFault, Carrier, SourceArc, SourceNode},
    geodesy::{self, LengthCheck},
};

/// Vertices are quantized to 1e-9 degree (HYPOTHESIS: the plan names no
/// quantum). That is under 0.12 mm on the ground.
pub const VERTEX_QUANTA_PER_DEGREE: i128 = geodesy::QUANTA_PER_DEGREE as i128;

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
    /// A vertex that is not a decimal coordinate on the globe, or a chord
    /// longer than the semi-major axis.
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
    /// The macro carrier: the same build over [`carrier::macro_arcs`].
    pub macro_carrier: Carrier,
    /// The macro subset of `arcs`.
    pub macro_arcs: Vec<SourceArc>,
    /// The coherence receipt, as a `ProjectionReceipt` names it.
    pub coherence_ref: CoherenceReceiptRef,
    /// The receipt's verdict, copied.
    pub coherence: Coherence,
    // Preserve the issued member bindings for the dated reader, even if
    // a downstream adapter edits the public projection fields.
    pub(crate) receipt: CoherenceReceipt,
    /// Step 6: each source arc's geodesic length, by `FRAARCID`.
    pub geodesic: BTreeMap<u32, Mm>,
    /// Step 6's check of those lengths against MILES. A failing check fails
    /// the projection receipt; the carrier is still built.
    pub length_check: LengthCheck,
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

/// Same quantum and tie rule for a point inventory and its carrier.
pub(crate) fn quantum(text: &str) -> Option<i64> {
    let scale = Rational::from_integer(VERTEX_QUANTA_PER_DEGREE);
    let (n, _) = units::decimal(text)
        .ok()?
        .checked_mul(scale)
        .ok()?
        .rounded(Rounding::HalfEven)
        .ok()?;
    i64::try_from(n).ok()
}

/// An arc's path parts with each vertex quantized.
pub(crate) fn parts(arc: &NarnArc) -> Result<Vec<Vec<[i64; 2]>>, NarnFault> {
    arc.paths
        .iter()
        .map(|part| {
            part.iter()
                .map(|[x, y]| Some([quantum(x.as_str())?, quantum(y.as_str())?]))
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(NarnFault::Vertex(arc.arc))
}

/// The MILES length in mm, as the source claims it.
fn claim(arc: &NarnArc) -> Result<u64, NarnFault> {
    arc.length_mm
        .and_then(|mm| u64::try_from(mm).ok())
        .ok_or(NarnFault::NoLength(arc.arc))
}

/// Step 6 (plan §12.6 A1): each arc's geodesic length by `FRAARCID`, and the
/// check of those lengths against the MILES claims. Duplicate keys are the
/// build's to refuse.
pub fn lengths(lines: &[NarnArc]) -> Result<(BTreeMap<u32, Mm>, LengthCheck), NarnFault> {
    let mut check = LengthCheck::default();
    let mut geodesic = BTreeMap::new();
    for a in lines {
        let key = u32::try_from(a.arc).map_err(|_| NarnFault::KeyRange(a.arc))?;
        let measured = geodesy::karney_length(&parts(a)?).ok_or(NarnFault::Vertex(a.arc))?;
        check.add(measured, Mm::new(claim(a)?));
        geodesic.insert(key, measured);
    }
    Ok((geodesic, check))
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
            let length = claim(a)?;
            let vertices = if a.from_node == a.to_node {
                parts(a)?.concat()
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
    if !lines.verify() {
        return Err(NarnFault::TableMismatch("lines"));
    }
    if !nodes.verify() {
        return Err(NarnFault::TableMismatch("nodes"));
    }
    if !receipt.verify() {
        return Err(NarnFault::ReleaseMismatch("coherence"));
    }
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
    let macro_arcs = carrier::macro_arcs(&arcs);
    let macro_carrier = carrier::build(
        lane,
        lines_release,
        nodes_release,
        &macro_arcs,
        &source_nodes,
    )?;
    let (geodesic, length_check) = lengths(&lines.rows)?;
    Ok(NarnCarrier {
        carrier,
        arcs,
        macro_carrier,
        macro_arcs,
        coherence_ref: CoherenceReceiptRef::new(receipt.reference().0),
        coherence: receipt.coherence.clone(),
        receipt: receipt.clone(),
        geodesic,
        length_check,
    })
}

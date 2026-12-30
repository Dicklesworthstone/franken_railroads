//! The NARN release set (BD-0032.2; plan §11.3, §11.4 step 6, §12.6 A1): one
//! coherence receipt for a pair of lines and nodes captures, and the
//! `ReleaseSetManifest` that names their admissions.
//!
//! - **Structural checks.** Both members are complete captures; the parsers
//!   refuse anything else. Every arc's end nodes resolve, and each arc's first
//!   and last vertex lie within [`INCIDENCE_TOLERANCE_DEG`] of its from and
//!   to node. On the Week-0 capture all 302,774 arcs resolve and lie within
//!   1e-9°. Structural checks never establish a shared vintage: equal counts,
//!   equal dates and resolving keys are all a mixed pair can show.
//! - **Verdict.** A failing structural check makes the set **Mixed**.
//!   Otherwise it is **Coherent** only with exact publisher joint-cut
//!   evidence: a captured bundle manifest naming both members' snapshots and
//!   no others. Without that evidence it is **StructuralOnly**. The live
//!   service gives none: the two layers report different `dataLastEditDate`
//!   values and no historic-moment query.
//! - **Use.** Only a Coherent receipt backs a coherent default
//!   ([`coherent_default`]). For dated traversal ([`traversal`]) a Coherent set
//!   is usable, a StructuralOnly set needs independent support for each
//!   connection that depends on the join, and a Mixed set is excluded.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{digest::ContentHash, quantity::Rational, time::UtcMillis};
use frr_src::{
    admission::{
        AdmissionId, AdmissionReceipt, CoherenceReceiptRef, MemberRole, OriginBinding,
        ReaderRosterVersion, ReleaseSetContractRef, ReleaseSetId, ReleaseSetManifest,
    },
    release::{EligibleRelease, ReleaseFault},
};
use serde::Serialize;

use crate::{
    CanonicalTable, SnapshotId,
    narn::{Integrity, NarnArc, NarnNode, integrity},
    units,
};

/// The farthest an arc's end vertex may lie from its node, in degrees on
/// each axis (about 1 mm). Coordinates and tolerance are compared as exact
/// decimals.
pub const INCIDENCE_TOLERANCE_DEG: &str = "0.00000001";

/// The NARN release-set contract: member roles, schemas, keys and the
/// joint-cut evidence a coherent set needs.
pub const CONTRACT: &str = "frr.ingest.narn-release-set/1: NarnLines SRC-NA-001 1.0 keyed by \
FRAARCID; NarnNodes SRC-NA-002 1.0 keyed by FRANODEID; coherent only with a publisher bundle \
naming both member snapshots";

/// The contract's content hash.
pub fn contract() -> ReleaseSetContractRef {
    ReleaseSetContractRef(ContentHash::hash(CONTRACT.as_bytes()))
}

/// One admitted member capture and its interpretation.
pub struct Capture<'a, R> {
    pub admission: AdmissionId,
    pub snapshot: SnapshotId,
    pub retrieved_at: UtcMillis,
    /// The layer's `dataLastEditDate`, as observed.
    pub data_last_edit: UtcMillis,
    pub table: &'a CanonicalTable<R>,
}

/// Exact publisher joint-cut evidence: a captured bundle manifest and the
/// member snapshots it names.
pub struct PublisherBundle {
    pub evidence: SnapshotId,
    pub names: BTreeSet<SnapshotId>,
}

/// One member as the receipt records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemberEvidence {
    pub admission: String,
    pub snapshot: String,
    /// The member's table digest.
    pub table: String,
    pub rows: u64,
    /// The field each row is keyed by.
    pub key: &'static str,
    pub retrieved_at_ms: i64,
    /// `dataLastEditDate` as observed.
    pub data_last_edit_ms: i64,
}

/// A failed structural check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    /// Arcs with an end node missing from the nodes member.
    DanglingArcs { arcs: u64 },
    /// Arcs with an end vertex beyond the tolerance from its node.
    IncidenceMismatch { arcs: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Coherence {
    Coherent { publisher_evidence: String },
    StructuralOnly,
    Mixed { faults: Vec<Fault> },
}

/// The coherence receipt of one candidate set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoherenceReceipt {
    pub contract: String,
    pub lines: MemberEvidence,
    pub nodes: MemberEvidence,
    /// The earliest and latest retrieval of the two members, in ms.
    pub capture_interval: [i64; 2],
    pub integrity: Integrity,
    /// Arcs whose end vertex lies beyond the tolerance from its resolved node.
    pub incidence_mismatches: u64,
    pub coherence: Coherence,
    #[serde(skip)]
    members: BTreeMap<MemberRole, (AdmissionId, SnapshotId)>,
    // A caller can edit the public fields and regenerate a manifest from
    // them. Retain the constructor's result outside the wire representation.
    #[serde(skip)]
    issued: Option<CoherenceReceiptRef>,
}

/// Both axes within `tolerance`; unreadable or overflowing coordinates never
/// coincide.
fn coincide(vertex: &[String; 2], node: &[String; 2], tolerance: Rational) -> bool {
    vertex.iter().zip(node).all(|(v, n)| {
        let (Ok(v), Ok(n)) = (units::decimal(v), units::decimal(n)) else {
            return false;
        };
        matches!(
            (v.checked_sub(n), n.checked_sub(v)),
            (Ok(a), Ok(b)) if a <= tolerance && b <= tolerance
        )
    })
}

/// Arcs with both end nodes resolved whose first or last vertex lies beyond
/// the tolerance from its node.
pub fn incidence_mismatches(arcs: &[NarnArc], nodes: &[NarnNode]) -> u64 {
    let points: BTreeMap<i64, &[String; 2]> = nodes.iter().map(|n| (n.node, &n.point)).collect();
    let tolerance = units::decimal(INCIDENCE_TOLERANCE_DEG).expect("the tolerance is a decimal");
    let mut out = 0;
    for arc in arcs {
        let (Some(from), Some(to)) = (points.get(&arc.from_node), points.get(&arc.to_node)) else {
            continue;
        };
        let first = arc.paths.first().and_then(|p| p.first());
        let last = arc.paths.last().and_then(|p| p.last());
        let fits = match (first, last) {
            (Some(first), Some(last)) => {
                coincide(first, from, tolerance) && coincide(last, to, tolerance)
            }
            _ => false,
        };
        out += u64::from(!fits);
    }
    out
}

fn evidence<R>(capture: &Capture<'_, R>, key: &'static str) -> MemberEvidence {
    MemberEvidence {
        admission: capture.admission.0.to_string(),
        snapshot: capture.snapshot.0.to_string(),
        table: capture.table.digest.0.to_string(),
        rows: capture.table.rows.len() as u64,
        key,
        retrieved_at_ms: capture.retrieved_at.get(),
        data_last_edit_ms: capture.data_last_edit.get(),
    }
}

/// The coherence receipt of a lines and nodes pair.
pub fn receipt(
    lines: &Capture<'_, NarnArc>,
    nodes: &Capture<'_, NarnNode>,
    bundle: Option<&PublisherBundle>,
) -> CoherenceReceipt {
    let counts = integrity(&lines.table.rows, &nodes.table.rows);
    let mismatches = incidence_mismatches(&lines.table.rows, &nodes.table.rows);
    let mut faults = Vec::new();
    if counts.dangling > 0 {
        faults.push(Fault::DanglingArcs {
            arcs: counts.dangling,
        });
    }
    if mismatches > 0 {
        faults.push(Fault::IncidenceMismatch { arcs: mismatches });
    }
    let pair = BTreeSet::from([lines.snapshot, nodes.snapshot]);
    let coherence = match bundle {
        _ if !faults.is_empty() => Coherence::Mixed { faults },
        Some(b) if b.names == pair && pair.len() == 2 => Coherence::Coherent {
            publisher_evidence: b.evidence.0.to_string(),
        },
        _ => Coherence::StructuralOnly,
    };
    let (first, last) = (
        lines.retrieved_at.get().min(nodes.retrieved_at.get()),
        lines.retrieved_at.get().max(nodes.retrieved_at.get()),
    );
    let mut result = CoherenceReceipt {
        contract: contract().0.to_string(),
        lines: evidence(lines, "FRAARCID"),
        nodes: evidence(nodes, "FRANODEID"),
        capture_interval: [first, last],
        integrity: counts,
        incidence_mismatches: mismatches,
        coherence,
        members: BTreeMap::from([
            (MemberRole::NarnLines, (lines.admission, lines.snapshot)),
            (MemberRole::NarnNodes, (nodes.admission, nodes.snapshot)),
        ]),
        issued: None,
    };
    if lines.table.verify() && nodes.table.verify() {
        result.issued = Some(result.reference());
    }
    result
}

impl CoherenceReceipt {
    /// Was the receipt computed from digest-checked tables, and does it
    /// still carry the exact members, clocks, integrity and coherence issued?
    pub fn verify(&self) -> bool {
        self.issued == Some(self.reference())
    }

    /// The two typed identifiers supplied at capture time, independent of
    /// any later changes to the public display fields.
    pub fn member(&self, role: MemberRole) -> Option<(AdmissionId, SnapshotId)> {
        self.members.get(&role).copied()
    }

    /// The receipt's canonical bytes: a tag and its JSON.
    pub fn canonical(&self) -> Vec<u8> {
        let mut bytes = b"frr.ingest.narn-coherence/1\0".to_vec();
        bytes.extend(serde_json::to_vec(self).expect("receipt has only JSON scalars"));
        bytes
    }

    /// The content hash a manifest names.
    pub fn reference(&self) -> CoherenceReceiptRef {
        CoherenceReceiptRef(ContentHash::hash(&self.canonical()))
    }

    /// The release-set manifest of this pair, against the expected head and roster.
    pub fn manifest(
        &self,
        expected_predecessor: Option<ReleaseSetId>,
        expected_roster: ReaderRosterVersion,
    ) -> ReleaseSetManifest {
        ReleaseSetManifest {
            contract: contract(),
            members: self
                .members
                .iter()
                .map(|(role, (admission, _))| (*role, *admission))
                .collect(),
            coherence: self.reference(),
            expected_predecessor,
            expected_roster,
        }
    }
}

/// Why a set cannot back a coherent default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetFault {
    /// The manifest names another coherence receipt or contract.
    ReceiptMismatch,
    /// The manifest's members are not the receipt's.
    MemberMismatch,
    /// Only a Coherent receipt backs a coherent default.
    NotCoherent,
    /// An admission is not of a member snapshot.
    CustodyMismatch,
    Release(ReleaseFault),
}

/// Check a manifest against its coherence receipt and admissions for a
/// coherent default head (the candidate `frr_src::release::advance_head`
/// takes).
pub fn coherent_default(
    manifest: &ReleaseSetManifest,
    receipt: &CoherenceReceipt,
    admissions: &[&AdmissionReceipt],
) -> Result<EligibleRelease, SetFault> {
    if !receipt.verify()
        || manifest.coherence != receipt.reference()
        || manifest.contract != contract()
    {
        return Err(SetFault::ReceiptMismatch);
    }
    let named: BTreeMap<MemberRole, AdmissionId> = receipt
        .members
        .iter()
        .map(|(role, (admission, _))| (*role, *admission))
        .collect();
    if manifest.members != named {
        return Err(SetFault::MemberMismatch);
    }
    if !matches!(receipt.coherence, Coherence::Coherent { .. }) {
        return Err(SetFault::NotCoherent);
    }
    for admission in admissions {
        let member = receipt
            .members
            .values()
            .find(|(id, _)| *id == admission.id());
        match (member, admission.origin()) {
            (Some((_, snapshot)), OriginBinding::Real { custody }) if custody == *snapshot => {}
            _ => return Err(SetFault::CustodyMismatch),
        }
    }
    EligibleRelease::for_default(manifest, admissions).map_err(SetFault::Release)
}

/// What dated traversal (rights, routing, Test Track inheritance) may take from a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Traversal {
    Usable,
    /// Each connection that depends on the unverified join needs independent support.
    NeedsIndependentSupport,
    Excluded,
}

pub fn traversal(receipt: &CoherenceReceipt) -> Traversal {
    if !receipt.verify() {
        return Traversal::Excluded;
    }
    match receipt.coherence {
        Coherence::Coherent { .. } => Traversal::Usable,
        Coherence::StructuralOnly => Traversal::NeedsIndependentSupport,
        Coherence::Mixed { .. } => Traversal::Excluded,
    }
}

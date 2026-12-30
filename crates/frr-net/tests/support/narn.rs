//! Committed NARN fixtures with actual admissions, membership and projection.
use super::{DAY, T0, admission as admit, hash, release};
use frr_core::{
    ids::EvidenceCutId,
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, Taint},
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    CanonicalTable, Interpretation, Parser,
    narn::{self as rows, NarnArc, NarnNode},
    narn_set::{self, Capture, CoherenceReceipt, PublisherBundle},
};
use frr_net::{
    admitted::AdmittedInputs,
    narn::{self as roadbed, NarnCarrier},
    project::CarrierProjector,
    schema::{ReleaseId, Staleness},
};
use frr_src::admission::{ReadGate, ReaderRosterVersion, ReleaseSetManifest};
use std::collections::BTreeSet;

macro_rules! fixture {
    ($src:literal, $file:literal) => {
        include_bytes!(concat!(
            "../../../../fixtures/ingest/",
            $src,
            "/1.0/",
            $file
        ))
    };
}

/// The committed BD-0032.2 fixture rows (SRC-NA-001/002 1.0).
pub(super) fn lines_table() -> CanonicalTable<NarnArc> {
    rows::lines(
        fixture!("SRC-NA-001", "layer.json"),
        fixture!("SRC-NA-001", "ids.json"),
        &[fixture!("SRC-NA-001", "page-1.json").to_vec()],
    )
    .unwrap()
}

fn nodes_table() -> CanonicalTable<NarnNode> {
    rows::nodes(
        fixture!("SRC-NA-002", "layer.json"),
        fixture!("SRC-NA-002", "ids.json"),
        &[fixture!("SRC-NA-002", "page-1.json").to_vec()],
    )
    .unwrap()
}

/// The fixture arcs whose end nodes are all in the nodes fixture.
pub(super) fn resolving(lines: CanonicalTable<NarnArc>) -> CanonicalTable<NarnArc> {
    CanonicalTable::new(
        lines
            .rows
            .into_iter()
            .filter(|a| a.arc != 328175 && a.arc != 315770)
            .collect(),
    )
}

/// A NARN release set over the fixture rows, admitted by the manifest its
/// coherence receipt names. A publisher bundle naming both snapshots makes it
/// Coherent; without one it is StructuralOnly.
pub(super) struct NarnSet {
    pub(super) lines: ReleaseId,
    pub(super) nodes: ReleaseId,
    pub(super) narn: NarnCarrier,
    pub(super) admitted: AdmittedInputs,
    pub(super) gate: ReadGate,
    pub(super) manifest: ReleaseSetManifest,
    pub(super) receipt: CoherenceReceipt,
    pub(super) lines_rows: CanonicalTable<NarnArc>,
    pub(super) nodes_rows: CanonicalTable<NarnNode>,
}

impl NarnSet {
    pub(super) fn new(lines_rows: CanonicalTable<NarnArc>, bundled: bool) -> Self {
        let nodes_rows = nodes_table();
        let (lines, nodes) = (release("SRC-NA-001", 1), release("SRC-NA-002", 2));
        Self::with_members(
            (lines, lines_rows, T0),
            (nodes, nodes_rows, T0),
            bundled,
            &["net.coverage"],
        )
    }

    pub(super) fn with_members(
        (lines, lines_rows, retrieved_lines): (ReleaseId, CanonicalTable<NarnArc>, i64),
        (nodes, nodes_rows, retrieved_nodes): (ReleaseId, CanonicalTable<NarnNode>, i64),
        bundled: bool,
        scopes: &[&str],
    ) -> Self {
        let mut gate = ReadGate::default();
        let receipts = [
            Interpretation {
                snapshot: lines.snapshot,
                parser: rows::NarnLinesParser.version(),
                schema: rows::lines_schema(),
                canonical: lines_rows.digest,
            },
            Interpretation {
                snapshot: nodes.snapshot,
                parser: rows::NarnNodesParser.version(),
                schema: rows::nodes_schema(),
                canonical: nodes_rows.digest,
            },
        ]
        .map(|interp| {
            let receipt = admit::scoped(interp.id(), interp.snapshot, scopes);
            gate.add(receipt.clone(), interp);
            receipt
        });
        let bundle = PublisherBundle {
            evidence: SnapshotId(Sha256([7; 32])),
            names: BTreeSet::from([lines.snapshot, nodes.snapshot]),
        };
        let receipt = narn_set::receipt(
            &Capture {
                admission: receipts[0].id(),
                snapshot: lines.snapshot,
                retrieved_at: UtcMillis::new(retrieved_lines),
                data_last_edit: lines.data_edit.unwrap_or(UtcMillis::new(T0 - DAY)),
                table: &lines_rows,
            },
            &Capture {
                admission: receipts[1].id(),
                snapshot: nodes.snapshot,
                retrieved_at: UtcMillis::new(retrieved_nodes),
                data_last_edit: nodes.data_edit.unwrap_or(UtcMillis::new(T0 - 2 * DAY)),
                table: &nodes_rows,
            },
            bundled.then_some(&bundle),
        );
        let manifest = receipt.manifest(None, ReaderRosterVersion(hash(b"roster")));
        let admitted = AdmittedInputs::from_manifest(&manifest, &receipts).unwrap();
        let narn = roadbed::build(
            LicenceLane::Open,
            &lines,
            &nodes,
            &receipt,
            &lines_rows,
            &nodes_rows,
        )
        .unwrap();
        Self {
            lines,
            nodes,
            narn,
            admitted,
            gate,
            manifest,
            receipt,
            lines_rows,
            nodes_rows,
        }
    }

    pub(super) fn projector(&self) -> CarrierProjector<'_> {
        CarrierProjector {
            carrier: &self.narn.carrier,
            arcs: &self.narn.arcs,
            macro_carrier: &self.narn.macro_carrier,
            macro_arcs: &self.narn.macro_arcs,
            geodesic: &self.narn.geodesic,
            lines: &self.lines,
            nodes: &self.nodes,
            admitted: &self.admitted,
            cut: EvidenceCutId::from_digest(hash(b"resolved-cut")),
            carrier_taint: Taint::default(),
            staleness: Staleness {
                oldest_input: CivilDate::new(2025, 12, 1).unwrap(),
                stale_sources: vec![],
            },
            valid_at: None,
        }
    }
}

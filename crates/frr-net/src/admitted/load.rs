//! A1 input assembly for an exact, already admitted pair. Reader preparation
//! neither publishes a default head nor derives access from the capture.
use super::AdmittedInputs;
use crate::{
    cache::Access,
    carrier::BuildFault,
    coverage::{CoverageFault, ReleasePin},
    narn::{self as roadbed, NarnCarrier, NarnFault},
    parity::{NarnProjector, READ_SCOPE, release_fault},
    project::{CarrierProjector, ProjectFault},
};
use frr_claim::InformationCut;
use frr_core::{
    ids::{CellCommitRef, EvidenceCutId},
    key::SnapshotId,
    lane::{LicenceLane, Taint},
};
use frr_ingest::{
    CanonicalTable, CommittedSnapshots, Interpretation, Parser, TableDigest,
    narn::{self, NarnArc, NarnLinesParser, NarnNode, NarnNodesParser},
    narn_replay::{self, NarnMirror},
    narn_set::{CoherenceReceipt, MemberEvidence, coherent_default},
};
use frr_net_schema::{
    Determinism, Level, NetSelection, ProjectionRequest, ReleaseId, Staleness, ViewMode,
};
use frr_src::{
    admission::{AdmissionReceipt, MemberRole, ReadGate, ReleaseSetManifest},
    custody::{AcquisitionDisposition, UpstreamMeta},
    release::{DefaultScope, read_head_at},
};
use frr_store::CellRead;

/// A deployment can select a release directly, or require the coherent
/// default at the commit recorded in its cut. Never follow the latest head
/// on replay. The caller resolves these coordinates outside the Cab request.
#[derive(Clone, Copy)]
pub enum NarnSource<'a> {
    Explicit(&'a ReleaseSetManifest),
    Promoted {
        store: &'a dyn CellRead,
        scope: &'a DefaultScope,
        commit: CellCommitRef,
        manifest: &'a ReleaseSetManifest,
    },
}

impl<'a> From<&'a ReleaseSetManifest> for NarnSource<'a> {
    fn from(manifest: &'a ReleaseSetManifest) -> Self {
        Self::Explicit(manifest)
    }
}

/// The current grants and member locations supplied by a deployment.
/// Use the current reader again for retrieval, even on a warm hit.
#[derive(Clone, Copy)]
pub struct NarnReader<'a> {
    pub gate: &'a ReadGate,
    pub lines_path: &'a str,
    pub nodes_path: &'a str,
}

/// Own the exact interpreted tables, releases and geometry. No principal,
/// grants, ledger or client-chosen paths are cached with the carrier.
pub struct LoadedNarn {
    manifest: ReleaseSetManifest,
    lines: ReleaseId,
    nodes: ReleaseId,
    line_table: CanonicalTable<NarnArc>,
    node_table: CanonicalTable<NarnNode>,
    carrier: NarnCarrier,
    admitted: AdmittedInputs,
    taint: Taint,
    mirror: Option<NarnMirror>,
}

impl<'a> NarnReader<'a> {
    pub(crate) fn authorize(
        self,
        manifest: &ReleaseSetManifest,
        receipt: &CoherenceReceipt,
        snapshots: [SnapshotId; 2],
        request: &ProjectionRequest,
        scope: &'static str,
        taint: &Taint,
    ) -> Result<[&'a AdmissionReceipt; 2], CoverageFault> {
        // Resolve the cut and authorize both members for this use before
        // inspecting either table. SourceRelease is a selector, never a grant.
        if !matches!(request.as_of.information(), InformationCut::TwinRecord) {
            return Err(CoverageFault::Projection(ProjectFault::Read(
                crate::ledger::ReadFault::InformationCut,
            )));
        }
        crate::ceiling::within_ceiling(request.lane_ceiling, taint)
            .map_err(|fault| CoverageFault::Projection(ProjectFault::Ceiling(fault)))?;
        let read = |role, path: &str, snapshot| {
            let member = manifest
                .members
                .get(&role)
                .ok_or(CoverageFault::ReleaseMismatch)?;
            self.gate
                .read_member(path, snapshot, scope, *member)
                .map_err(|e| CoverageFault::Read(role, e))
        };
        let lines = read(MemberRole::NarnLines, self.lines_path, snapshots[0])?;
        let nodes = read(MemberRole::NarnNodes, self.nodes_path, snapshots[1])?;
        let cutoff = request.as_of.cutoff();
        if lines.anchor().first_known_at() > cutoff
            || nodes.anchor().first_known_at() > cutoff
            || receipt.lines.retrieved_at_ms > cutoff.get()
            || receipt.nodes.retrieved_at_ms > cutoff.get()
        {
            return Err(CoverageFault::ReleaseMismatch);
        }
        Ok([lines, nodes])
    }

    /// Resolve both grants and the evidence cutoff before opening either
    /// member. The caller supplies the complete producer read-set taint,
    /// including sources it could read but omitted from its final output.
    /// Only a full parity request retains the publisher feature objects.
    pub fn load<'m>(
        self,
        source: impl Into<NarnSource<'m>>,
        receipt: &CoherenceReceipt,
        snapshots: &CommittedSnapshots,
        access: &dyn Access,
        request: &ProjectionRequest,
        taint: Taint,
    ) -> Result<LoadedNarn, ProjectFault> {
        access
            .authorize(request)
            .map_err(|_| ProjectFault::AccessDenied)?;
        if request.det != Determinism::D0
            || request.lane_ceiling != LicenceLane::Open
            || request.as_of.simulation().is_some()
            || request.level == Level::Micro
        {
            return Err(ProjectFault::Unsupported("expected Open D0 NARN read"));
        }
        let source = source.into();
        let manifest = match source {
            NarnSource::Explicit(m) | NarnSource::Promoted { manifest: m, .. } => m,
        };
        if !receipt.verify()
            || receipt.manifest(manifest.expected_predecessor, manifest.expected_roster)
                != *manifest
        {
            return Err(ProjectFault::ReleaseMismatch);
        }
        let member = |role| {
            receipt
                .member(role)
                .map(|(_, id)| id)
                .ok_or(ProjectFault::ReleaseMismatch)
        };
        let ids = [
            member(MemberRole::NarnLines)?,
            member(MemberRole::NarnNodes)?,
        ];
        let [line, node] = self
            .authorize(manifest, receipt, ids, request, READ_SCOPE, &taint)
            .map_err(release_fault)?;
        // Member grants precede the head lookup. The generic source store
        // checks origin, but only the NARN contract checks publisher coherence.
        // The manifest ID includes the predecessor and the promotion roster.
        if let NarnSource::Promoted {
            store,
            scope,
            commit,
            ..
        } = source
        {
            let candidate = coherent_default(manifest, receipt, &[line, node])
                .map_err(|_| ProjectFault::ReleaseMismatch)?;
            let head =
                read_head_at(store, scope, commit).map_err(|_| ProjectFault::ReleaseMismatch)?;
            if head.state.head != Some(candidate.id()) {
                return Err(ProjectFault::ReleaseMismatch);
            }
        }
        let lines = check(
            snapshots,
            ids[0],
            &receipt.lines,
            line,
            &NarnLinesParser,
            narn::lines_schema(),
        )?;
        let nodes = check(
            snapshots,
            ids[1],
            &receipt.nodes,
            node,
            &NarnNodesParser,
            narn::nodes_schema(),
        )?;
        let admitted = AdmittedInputs::from_manifest(manifest, &[line.clone(), node.clone()])
            .map_err(|_| ProjectFault::ReleaseMismatch)?;
        let (line_table, mirror) = match (&request.mode, &request.selection) {
            (ViewMode::Record, NetSelection::AsKnown | NetSelection::ValidAt { .. }) => {
                let table = narn_replay::committed_lines(snapshots, ids[0])
                    .map_err(|_| ProjectFault::ReleaseMismatch)?;
                (table, None)
            }
            (ViewMode::NarnParity(_), NetSelection::SourceRelease(_)) => {
                crate::parity::check_parity_request(request, &lines)?;
                let (mirror, table) = NarnMirror::read_with_table(snapshots, ids[0])
                    .map_err(|_| ProjectFault::ReleaseMismatch)?;
                (table, Some(mirror))
            }
            _ => {
                return Err(ProjectFault::Unsupported(
                    "expected record or exact NARN parity",
                ));
            }
        };
        let node_table = narn_replay::committed_nodes(snapshots, ids[1])
            .map_err(|_| ProjectFault::ReleaseMismatch)?;
        let carrier = roadbed::build(
            LicenceLane::Open,
            &lines,
            &nodes,
            receipt,
            &line_table,
            &node_table,
        )
        .map_err(|fault| match fault {
            NarnFault::Build(BuildFault::Schema(error)) => ProjectFault::Schema(error),
            _ => ProjectFault::ReleaseMismatch,
        })?;
        Ok(LoadedNarn {
            manifest: manifest.clone(),
            lines,
            nodes,
            line_table,
            node_table,
            carrier,
            admitted,
            taint,
            mirror,
        })
    }
}

// Bind the receipt clocks and parser revision to the same sealed bytes.
// The subsequent A1 build re-hashes the parsed rows and compares their
// digest and count with this issued receipt.
fn check(
    store: &CommittedSnapshots,
    id: SnapshotId,
    evidence: &MemberEvidence,
    admission: &AdmissionReceipt,
    parser: &impl Parser,
    schema: frr_ingest::SchemaVersion,
) -> Result<ReleaseId, ProjectFault> {
    let snapshot = store.snapshot(id).ok_or(ProjectFault::ReleaseMismatch)?;
    let m = snapshot.manifest();
    let UpstreamMeta::ArcGisEditDate(edit) = m.upstream else {
        return Err(ProjectFault::ReleaseMismatch);
    };
    let interpretation = Interpretation {
        snapshot: id,
        parser: parser.version(),
        schema,
        canonical: TableDigest(
            evidence
                .table
                .parse()
                .map_err(|_| ProjectFault::ReleaseMismatch)?,
        ),
    };
    if !snapshot.verify()
        || snapshot.id() != id
        || m.lane != LicenceLane::Open
        || m.source != parser.source()
        || m.schema != interpretation.schema
        || !matches!(
            m.acquisition,
            AcquisitionDisposition::Complete { .. } | AcquisitionDisposition::CompleteUnpinned
        )
        || m.retrieved_at.get() != evidence.retrieved_at_ms
        || edit.get() != evidence.data_last_edit_ms
        || admission.interpretation() != interpretation.id()
    {
        return Err(ProjectFault::ReleaseMismatch);
    }
    Ok(ReleaseId {
        source: m.source.clone(),
        snapshot: id,
        published: m.published,
        data_edit: Some(edit),
    })
}

impl LoadedNarn {
    /// Install the live reader, cut and staleness policy at the call site.
    /// A dated call additionally supplies the resolved instant on the
    /// carrier. All reads still pass through NarnProjector authorization.
    pub fn projector<'a>(
        &'a self,
        reader: NarnReader<'a>,
        access: &'a dyn Access,
        cut: EvidenceCutId,
        staleness: Staleness,
    ) -> NarnProjector<'a> {
        let c = &self.carrier;
        NarnProjector {
            carrier: CarrierProjector {
                carrier: &c.carrier,
                arcs: &c.arcs,
                macro_carrier: &c.macro_carrier,
                macro_arcs: &c.macro_arcs,
                geodesic: &c.geodesic,
                lines: &self.lines,
                nodes: &self.nodes,
                admitted: &self.admitted,
                cut,
                carrier_taint: self.taint.clone(),
                staleness,
                valid_at: None,
            },
            pin: ReleasePin {
                gate: reader.gate,
                lines_path: reader.lines_path,
                nodes_path: reader.nodes_path,
                manifest: &self.manifest,
                receipt: &c.receipt,
                lines: &self.line_table,
                nodes: &self.node_table,
            },
            mirror: self.mirror.as_ref(),
            access,
        }
    }
}

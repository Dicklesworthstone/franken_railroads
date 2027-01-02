//! Closed, four-link test release for the licence firewall (BD-0037).
//! No external input, NARN excerpt or live admission is accepted here.
//! Only the fixture builds include this adapter. The two deployment
//! profiles consume the same carrier, cut, ledger and request type.
use super::{
    Emit, Input, LicenceLane, MesoProjection, ReleaseId, SrcId, carrier, json, refuse, verb_mode,
};
use frr_claim::{AsOf, InformationCut};
use frr_core::{
    Digest,
    ids::{AnchorRef, EvidenceCutId},
    lane::Taint,
    quantity::Mm,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{BlobRef, Interpretation, ParserVersion, SchemaVersion, Snapshot, TableDigest};
use frr_net::{
    admitted::{AdmittedInputs, Member},
    project::{CarrierProjector, ProjectFault},
    schema::{
        AttrSet, CoherenceReceiptRef, Determinism, Graph, Ledger, Level, NetSelection,
        ProjectionReceipt, ProjectionRequest, Region, Staleness, ViewMode,
    },
};
use frr_src::{
    admission::{AdmissionId, MemberRole, ReleaseSetId},
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};
use std::collections::BTreeMap;

pub(super) const RELEASE: &str = "fixture:lic2-meso-v1";
const AT: UtcMillis = UtcMillis::new(1_767_225_600_000);

/// These namespaced test pins live only in the in-memory carrier. No
/// admission receipt is issued and no entry is written to a source ledger.
fn member(source: &str, raw: &[u8], day: CivilDate) -> (ReleaseId, Member) {
    let source = SrcId::new(source).expect("well-formed fixture source");
    let schema = SchemaVersion {
        source: source.clone(),
        major: 1,
        minor: 0,
    };
    let archive = |bytes: &[u8], licence_evidence| {
        Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema: schema.clone(),
            retrieved_at: AT,
            retrieval: Retrieval::Archive {
                origin: RELEASE.into(),
            },
            raw: vec![BlobRef::for_bytes(bytes)],
            upstream: UpstreamMeta::Absent,
            published: None,
            data_period: DataPeriod { from: day, to: day },
            licence_evidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        })
        .id()
    };
    let terms = archive(
        b"Fictional test network, no source data",
        LicenceEvidenceRef::IsEvidence,
    );
    let snapshot = archive(raw, LicenceEvidenceRef::Captured(terms));
    let interpretation = Interpretation {
        snapshot,
        parser: ParserVersion(Digest::hash(RELEASE.as_bytes())),
        schema,
        canonical: TableDigest(Digest::hash(raw)),
    }
    .id();
    let admission = AdmissionId(Digest::hash(
        format!("{RELEASE}/member/{}", interpretation.0).as_bytes(),
    ));
    (
        ReleaseId {
            source,
            snapshot,
            published: None,
            data_edit: None,
        },
        Member {
            admission,
            interpretation,
            snapshot: Some(snapshot),
        },
    )
}

fn project(
    ceiling: LicenceLane,
    reader: Option<&dyn MesoProjection>,
) -> Result<(Graph, ProjectionReceipt), ProjectFault> {
    let day = CivilDate::new(2026, 1, 1).expect("fixture date");
    let rows = [
        (1_u32, 10_u32, 11_u32, "US", 10001_u64, "M"),
        (2, 11, 12, "US", 10002, "M"),
        (3, 11, 13, "US", 10003, "Y"),
        (4, 12, 20, "CA", 10004, "M"),
    ];
    let boundaries = [(12_u32, "US", true)];
    let (lines, line_input) = member(
        "SRC-NA-998",
        &serde_json::to_vec(&rows).expect("fixture arcs"),
        day,
    );
    let (nodes, node_input) = member(
        "SRC-NA-999",
        &serde_json::to_vec(&boundaries).expect("fixture nodes"),
        day,
    );
    let root = Digest::hash(
        format!(
            "{RELEASE}/{}/{}",
            line_input.admission.0, node_input.admission.0
        )
        .as_bytes(),
    );
    let inputs = AdmittedInputs {
        release_set: ReleaseSetId(root),
        coherence: CoherenceReceiptRef(Digest::hash(format!("{RELEASE}/pair/{root}").as_bytes())),
        members: BTreeMap::from([
            (MemberRole::NarnLines, line_input),
            (MemberRole::NarnNodes, node_input),
        ]),
    };
    let arcs = rows.map(|(key, from, to, country, length, net)| carrier::SourceArc {
        key,
        from,
        to,
        country: country.into(),
        length: Mm::new(length),
        net: Some(net.into()),
        vertices: vec![],
    });
    let border = boundaries.map(|(key, country, international)| carrier::SourceNode {
        key,
        country: country.into(),
        international,
    });
    let build = |a: &[carrier::SourceArc]| {
        carrier::build(LicenceLane::Open, &lines, &nodes, a, &border)
            .map_err(|_| ProjectFault::ReleaseMismatch)
    };
    let carrier = build(&arcs)?;
    let main = carrier::macro_arcs(&arcs);
    let macro_carrier = build(&main)?;
    // The hand-measured fixture supplies mm directly (no source MILES).
    let lengths = arcs.iter().map(|a| (a.key, a.length)).collect();
    let projector = CarrierProjector {
        carrier: &carrier,
        arcs: &arcs,
        macro_carrier: &macro_carrier,
        macro_arcs: &main,
        geodesic: &lengths,
        lines: &lines,
        nodes: &nodes,
        admitted: &inputs,
        cut: EvidenceCutId::from_digest(root),
        carrier_taint: Taint::default(),
        staleness: Staleness {
            oldest_input: day,
            stale_sources: vec![],
        },
        valid_at: None,
    };
    let ledger = Ledger::empty(root);
    let request = ProjectionRequest {
        level: Level::Meso,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(root),
            AT,
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::AsKnown,
        region: Region("US,CA".into()),
        attrs: AttrSet(Default::default()),
        lane_ceiling: ceiling,
        det: Determinism::D0,
    };
    match reader {
        Some(reader) => reader.project(projector, &ledger, &request),
        None if ceiling == LicenceLane::Open => projector.try_project(&ledger, &request),
        None => Err(ProjectFault::AccessDenied),
    }
}

pub(super) fn serve(input: &Input<'_>, reader: Option<&dyn MesoProjection>) -> Emit {
    let entry = input.entry();
    let f = input.fields();
    let unsupported = || {
        refuse(
            entry,
            None,
            620,
            "fixture requires a meso record view and a lane ceiling",
        )
    };
    if f["level"] != "meso"
        || f.get("mode").is_some_and(|m| m != "record")
        || !f.as_object().is_some_and(|o| {
            o.keys()
                .all(|k| matches!(k.as_str(), "release" | "mode" | "level" | "lane_ceiling"))
        })
    {
        return unsupported();
    }
    let ceiling = match f["lane_ceiling"].as_str() {
        Some("open") => LicenceLane::Open,
        Some("share-alike") => LicenceLane::ShareAlike,
        _ => return unsupported(),
    };
    let (graph, receipt) = match project(ceiling, reader) {
        Ok(result) => result,
        Err(fault) => {
            return refuse(
                entry,
                None,
                fault.code().raw(),
                "network projection unavailable for this grant",
            );
        }
    };
    let mut output = Emit::ok(
        "frr.net.project",
        json!({
            "verb":entry.verb.name.0,"served":true,"fixture":RELEASE,"admitted":false,
            "mode":"record","level":"meso","claim_type":null,"coherence":null,
            "links":graph.edges().len(),"anchors":graph.anchors().len(),"graph_digest":graph.digest().to_string(),
            "projection_receipt":{
                "digest":receipt.digest().to_string(),
                "merkle_root":format!("blake3:{}",receipt.merkle_root),
                "share_alike":receipt.taint.share_alike(),"publishable_open":receipt.taint.publishable_open(),
            },
        }),
    );
    output.event = entry.event.clone();
    output.projection_root = Some(receipt.merkle_root);
    output.mode = verb_mode(entry);
    output
}

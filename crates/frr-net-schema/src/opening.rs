//! Parser-free openings of a Roadbed D0 record. The reader gets the exact
//! request and the canonical graph, plus the evidence needed to reopen the
//! receipt. It never reinterprets an ArcGIS row or issues an admission.
//!
//! The Merkle root authenticates the graph and the read set. The additional
//! support columns below come from interpreted rows, so they also need an
//! independently pinned input commitment. Neither digest grants access.

use crate::{
    Determinism, InputManifestRef, Level, NetSelection, ProjectionReceipt, ProjectionRequest,
    ReleaseId, TopologyLineage, ViewMode,
};
mod footprint;
pub use footprint::{Interval, LinkFilter, Measured, ReportedEndpoint, ReportedGraph};
use frr_claim::InformationCut;
use frr_core::{ContentHash as Hash, key::Sha256, lane::LicenceLane};
use serde::{Deserialize, Serialize};

/// BD-0036 v1. Members are supplied once each, in role order.
pub fn manifest_ref(
    release_set: Hash,
    members: impl IntoIterator<Item = (u8, Hash, Hash)>,
) -> InputManifestRef {
    let mut bytes = b"frr.net.admitted_inputs.v1\0".to_vec();
    bytes.extend(release_set.to_bytes());
    for (role, admission, interpretation) in members {
        bytes.push(role);
        bytes.extend(admission.to_bytes());
        bytes.extend(interpretation.to_bytes());
    }
    InputManifestRef(Hash::hash(&bytes))
}

/// BD-0036 v1. The feature branch is for NarnParity, the facilities
/// branch for Record. Claim digests are supplied in the ledger's ID order.
pub fn projection_root(
    graph: Hash,
    feature: Option<(Hash, &ReleaseId, &ReleaseId)>,
    facilities: Option<Hash>,
    claims: impl IntoIterator<Item = Hash>,
) -> Sha256 {
    let mut bytes = b"frr.net.projection_merkle.v1\0".to_vec();
    bytes.extend(graph.to_bytes());
    if let Some((root, lines, nodes)) = feature {
        bytes.extend(b"narn-parity.v1\0");
        bytes.extend(lines.canonical_bytes());
        bytes.extend(nodes.canonical_bytes());
        bytes.extend(root.to_bytes());
    }
    if let Some(root) = facilities {
        bytes.extend(b"facilities.v1\0");
        bytes.extend(root.to_bytes());
    }
    for claim in claims {
        bytes.extend(claim.to_bytes());
    }
    Sha256(Hash::hash(&bytes).to_bytes())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossingRead {
    pub admission: Hash,
    pub release: Vec<u8>,
}

/// The optional A5 read is separate from the lines/nodes release set.
/// Preserve the original encoded, ordered strata, including exclusions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkageRead {
    pub crossings: Option<CrossingRead>,
    pub strata: Vec<u8>,
}

impl LinkageRead {
    pub fn root(&self, base: Sha256) -> Sha256 {
        let mut out = b"frr.net.linkage.v1\0".to_vec();
        out.extend(base.0);
        out.push(u8::from(self.crossings.is_some()));
        if let Some(c) = &self.crossings {
            out.extend(c.admission.to_bytes());
            out.extend((c.release.len() as u64).to_be_bytes());
            out.extend(&c.release);
        }
        out.extend(&self.strata);
        Sha256(Hash::hash(&out).to_bytes())
    }
}

/// A complete section in the canonical A1 walk. All distances are integer
/// millimetres. Candidate marks describe the source, never legal authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub arc: u32,
    pub forward: bool,
    pub length_mm: u64,
    pub country: String,
    pub state: Option<String>,
    pub county_fips: Option<String>,
    pub net: Option<String>,
    pub tracks: Option<i64>,
    pub owners: Vec<String>,
    pub rights: Vec<String>,
}

/// Keep native codes, including leading zeros and missing components.
/// County FIPS is an optional observation even on American sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct StateKey<'a> {
    pub country: &'a str,
    pub state: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CountyKey<'a> {
    pub state: StateKey<'a>,
    pub county_fips: Option<&'a str>,
}

impl Section {
    pub fn state_key(&self) -> StateKey<'_> {
        StateKey {
            country: &self.country,
            state: self.state.as_deref(),
        }
    }

    pub fn county_key(&self) -> CountyKey<'_> {
        CountyKey {
            state: self.state_key(),
            county_fips: self.county_fips.as_deref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkSupport {
    pub link: [u8; 16],
    pub geometry: Hash,
    pub sections: Vec<Section>,
    /// Offsets of uniquely linked at-grade observations only. An empty
    /// sample is not evidence of the absence of a physical crossing.
    pub crossing_mm: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberRead {
    pub admission: Hash,
    pub interpretation: Hash,
    pub release: Vec<u8>,
}

/// A topology-only record has an empty attribute mask and no ledger
/// claims. The NARN set has exactly two members, lines then nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MesoOpening {
    pub request: Vec<u8>,
    pub receipt: Vec<u8>,
    pub graph: Vec<u8>,
    pub release_set: Hash,
    pub members: [MemberRead; 2],
    pub facilities: Option<Hash>,
    pub linkage: Option<LinkageRead>,
    pub valid_at_ms: Option<i64>,
    pub support: Vec<LinkSupport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningFault {
    Encoding,
    GraphIntegrity,
    Lane,
    Scope,
    Admission,
    Coverage,
    InputCommitment,
}

impl MesoOpening {
    /// Validate native incidence and the support columns of the decoded
    /// record. This structural check is independent of graph_root.
    pub fn decode_support(
        &self,
        req: &ProjectionRequest,
        rec: &ProjectionReceipt,
    ) -> Result<crate::Graph, OpeningFault> {
        self.decode_measured(req, rec).map(|(raw, _)| raw)
    }

    /// Decode both the exact record and the chainage-preserving graph.
    /// As for decode_support, verify the Merkle root before decoding.
    pub fn decode_measured(
        &self,
        req: &ProjectionRequest,
        rec: &ProjectionReceipt,
    ) -> Result<(crate::Graph, Measured<'_>), OpeningFault> {
        let graph = crate::Graph::from_bytes(&self.graph).map_err(|_| OpeningFault::Encoding)?;
        let measured = self.measure(&graph)?;
        if graph.anchors().len() as u64 != rec.counts.anchors {
            return Err(OpeningFault::Coverage);
        }
        let mut total = 0_u64;
        let mut observed = 0_u64;
        for cut in measured.intervals() {
            if !req.region.0.split(',').any(|c| c == cut.native.country) {
                return Err(OpeningFault::Coverage);
            }
            total = total
                .checked_add(cut.native.length_mm)
                .ok_or(OpeningFault::Coverage)?;
            observed = observed
                .checked_add(cut.observations.len() as u64)
                .ok_or(OpeningFault::Coverage)?;
        }
        let linked = rec
            .linkage
            .iter()
            .filter(|r| r.object == crate::LinkedObject::Crossing)
            .map(|r| u64::from(r.uniquely_linked))
            .sum::<u64>();
        if total != rec.coverage.source_arc_mm
            || total != rec.conservation.source_mm
            || total != rec.conservation.projected_mm
            || observed != linked
        {
            return Err(OpeningFault::Coverage);
        }
        Ok((graph, measured))
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, OpeningFault> {
        let mut bytes = serde_json::to_vec(self).map_err(|_| OpeningFault::Encoding)?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, OpeningFault> {
        let opened: Self = serde_json::from_slice(bytes).map_err(|_| OpeningFault::Encoding)?;
        if opened.canonical_bytes()? != bytes {
            return Err(OpeningFault::Encoding);
        }
        Ok(opened)
    }

    /// Freeze the original receipt and the derivation inputs it doesn't
    /// itself carry. Graph and linkage bytes are authenticated by the
    /// receipt's own Merkle root, independently of this outer commitment.
    pub fn commitment(&self) -> Result<Hash, OpeningFault> {
        let bytes = serde_json::to_vec(&(
            "frr.net.meso-opening/v1",
            &self.receipt,
            &self.request,
            self.release_set,
            &self.members,
            self.valid_at_ms,
            &self.support,
        ))
        .map_err(|_| OpeningFault::Encoding)?;
        Ok(Hash::hash(&bytes))
    }

    /// Rebuild from the submitted bytes, even if they won't decode. Compare
    /// to the separately resolved receipt *before* interpreting the graph.
    pub fn graph_root(&self) -> Sha256 {
        let base = projection_root(Hash::hash(&self.graph), None, self.facilities, []);
        self.linkage.as_ref().map_or(base, |a5| a5.root(base))
    }

    /// Resolve the authorized inputs. This does not verify the graph.
    /// A consumer must additionally check graph_root against merkle_root.
    pub fn resolve_inputs(
        &self,
        pin: Hash,
    ) -> Result<(ProjectionRequest, ProjectionReceipt), OpeningFault> {
        let req =
            ProjectionRequest::from_bytes(&self.request).map_err(|_| OpeningFault::Encoding)?;
        let rec =
            ProjectionReceipt::from_bytes(&self.receipt).map_err(|_| OpeningFault::Encoding)?;
        if req.canonical_bytes() != self.request || rec.canonical_bytes() != self.receipt {
            return Err(OpeningFault::Encoding);
        }
        if req.lane_ceiling != LicenceLane::Open || !rec.taint.publishable_open() {
            return Err(OpeningFault::Lane);
        }
        if req.det != Determinism::D0
            || rec.det != Determinism::D0
            || req.level != Level::Meso
            || !matches!(req.mode, ViewMode::Record)
            || !matches!(req.as_of.information(), InformationCut::TwinRecord)
            || !matches!(
                (&req.selection, self.valid_at_ms),
                (NetSelection::AsKnown, None) | (NetSelection::ValidAt { .. }, Some(_))
            )
            || !req.attrs.0.is_empty()
            || rec.counts.claims != 0
            || rec.counts.refused != 0
            || rec.request.0 != Hash::hash(&self.request).to_bytes()
        {
            return Err(OpeningFault::Scope);
        }
        if !rec.conservation.within_tolerance
            || rec.conservation.unexplained_mm != 0
            || rec.coverage.covered_mm != rec.coverage.source_arc_mm
            || rec.coverage.source_arc_mm == 0
            || !rec.coverage.uncovered.is_empty()
            || !rec.coverage.overlaps.is_empty()
            || rec.counts.links != self.support.len() as u64
        {
            return Err(OpeningFault::Coverage);
        }
        let reads = self
            .members
            .iter()
            .enumerate()
            .map(|(role, m)| (role as u8, m.admission, m.interpretation));
        if manifest_ref(self.release_set, reads) != rec.admitted_inputs
            || self.members[0].admission == self.members[1].admission
        {
            return Err(OpeningFault::Admission);
        }
        let mut snapshots = Vec::new();
        for (member, source) in self.members.iter().zip(["SRC-NA-001", "SRC-NA-002"]) {
            let release =
                ReleaseId::from_bytes(&member.release).map_err(|_| OpeningFault::Admission)?;
            if release.source.as_str() != source || release.canonical_bytes() != member.release {
                return Err(OpeningFault::Admission);
            }
            snapshots.push(release.snapshot);
        }
        snapshots.sort();
        if snapshots[0] == snapshots[1]
            || !matches!(&rec.topology_lineage, TopologyLineage::RealAdjacency {snapshots: s} if *s==snapshots)
        {
            return Err(OpeningFault::Admission);
        }
        if let Some(c) = self.linkage.as_ref().and_then(|a5| a5.crossings.as_ref()) {
            let release = ReleaseId::from_bytes(&c.release).map_err(|_| OpeningFault::Admission)?;
            if release.source.as_str() != "SRC-US-021"
                || release.canonical_bytes() != c.release
                || snapshots.contains(&release.snapshot)
                || self.members.iter().any(|m| m.admission == c.admission)
            {
                return Err(OpeningFault::Admission);
            }
            snapshots.push(release.snapshot);
            snapshots.sort();
        } else if self.support.iter().any(|s| !s.crossing_mm.is_empty()) {
            return Err(OpeningFault::Admission);
        }
        if snapshots != rec.snapshots {
            return Err(OpeningFault::Admission);
        }
        if self.commitment()? != pin {
            return Err(OpeningFault::InputCommitment);
        }
        Ok((req, rec))
    }
}

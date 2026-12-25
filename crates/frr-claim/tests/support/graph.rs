//! Typed, in-memory evidence cuts for varying a required input and issuing
//! its descendants. The used read set and the access proof cover the actual
//! source or parent IDs in this graph, including a second derivation hop.
use crate::common::{MemoryEvidenceReader, h, leaf_with_value};
use frr_claim::*;
use frr_core::{ContentHash, ids::EvidenceCutId, lane::Taint, time::SourceArtifactRef};
use std::collections::BTreeSet;

pub struct Graph {
    pub evidence: MemoryEvidenceReader,
    cut: EvidenceCutId,
}

impl Graph {
    pub fn new() -> Self {
        let (mut evidence, cut, ..) = MemoryEvidenceReader::standard();
        evidence.admit_all_supports = false;
        Self { evidence, cut }
    }

    fn reads(&mut self, members: impl IntoIterator<Item = ContentHash>) -> ReadSetRef {
        let members: BTreeSet<_> = members.into_iter().collect();
        let mut bytes = b"required inputs\0".to_vec();
        for member in &members {
            bytes.extend(member.to_bytes());
        }
        let key = ReadSetRef::from_digest(ContentHash::hash(&bytes));
        self.evidence
            .cuts
            .entry(self.cut)
            .or_default()
            .extend(&members);
        self.evidence.read_sets.insert(key, members);
        self.evidence.producer_proofs.insert(
            key,
            ProducerAccessProof::bound(key, Taint::default(), ContentHash::hash(&bytes)),
        );
        key
    }

    pub fn leaf(
        &mut self,
        source: ContentHash,
        value: ClaimValue<i64>,
        configure: impl FnOnce(&mut SourceLeafRequest<i64>),
    ) -> Claim<i64> {
        let src = SourceArtifactRef::from_digest(source);
        self.evidence.recomputed_digests.insert(src, source);
        let used = self.reads([source]);
        let mut request = leaf_with_value(self.cut, used, used, src, value);
        configure(&mut request);
        Claim::source_leaf(request, &self.evidence).unwrap()
    }

    pub fn request(
        &mut self,
        parents: &[&Claim<i64>],
        value: ClaimValue<i64>,
    ) -> DeriveRequest<i64> {
        let first = parents[0];
        let reads = self.reads(parents.iter().map(|p| p.id().digest()));
        DeriveRequest {
            scope: *first.scope(),
            plane: first.plane(),
            clocks: *first.clocks(),
            unit: first.unit(),
            additivity: *first.additivity(),
            knowledge: first.knowledge(),
            availability: Availability::Current,
            value,
            provenance: Provenance::new(
                parents.iter().map(|p| p.id()).collect(),
                vec![],
                Some(RecipeRef::from_digest(h(69))),
                self.cut,
                reads,
                reads,
                vec![],
            ),
            access: first.access(),
            authority: first.authority(),
            decision_facing: false,
            uncertainty: vec![],
            calibration: CalibrationStatus::Unearned,
            checks: vec![],
            validity_domain: first.validity_domain(),
            guards: GuardReceiptSet::default(),
            refusal_codes: vec![],
            supersedes: None,
            scope_qualification: None,
        }
    }

    pub fn derive(
        &mut self,
        parents: &[&Claim<i64>],
        value: ClaimValue<i64>,
    ) -> Result<Claim<i64>, ClaimRefusal> {
        let request = self.request(parents, value);
        Claim::derive(request, parents, &self.evidence)
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}

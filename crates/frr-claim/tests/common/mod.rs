//! Shared deterministic test fixtures and in-memory `EvidenceRead` harness
//! for `frr-claim` unit tests 1–19 (BD-0019.2).

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::claim::SourceLeafRequest;
use frr_claim::clock::{ClockStamp, TimeBound, ValidWindow, Validity};
use frr_claim::provenance::{EvidenceRead, GuardReceiptSet, ProducerAccessProof, Provenance};
use frr_claim::scope::{
    About, AccessScopeRef, Additivity, AttestationRef, Availability, CalibrationStatus,
    EstimandRef, EvidenceClass, EvidenceColour, MeasureRef, NetSpanVersionRef, PeriodRef, Plane,
    PopulationRef, ReadSetRef, RecipeRef, RefClassRef, RoleBinding, ScopeKey, SpatialSupport,
    SubjectRef, Support, ValidityDomainRef, VerificationRef, VintageRef,
};
use frr_claim::uu::RefClassAudit;
use frr_claim::value::{ClaimValue, KnowledgeState};
use frr_core::digest::{Blake3, ContentHash};
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, UnitRef};
use frr_core::lane::Taint;
use frr_core::time::witness::RecordStamp;
use frr_core::time::{SourceArtifactRef, UtcMillis};

pub fn h(seed: u8) -> ContentHash {
    Blake3::hash(&[b'f', b'r', b'r', seed])
}

pub fn make_record_stamp(ts_ms: i64, anchor_seed: u8) -> RecordStamp {
    RecordStamp::new_checked(
        UtcMillis::new(ts_ms),
        AnchorRef::from_digest(h(anchor_seed)),
    )
}

pub fn default_support() -> Support {
    Support::new(
        SpatialSupport::Point(SubjectRef::Network(NetSpanVersionRef::from_digest(h(10)))),
        PeriodRef::from_digest(h(11)),
        PopulationRef::from_digest(h(12)),
    )
}

pub fn default_scope(estimand_seed: u8) -> ScopeKey {
    ScopeKey::new(
        EstimandRef::from_digest(h(estimand_seed)),
        default_support(),
        VintageRef::from_digest(h(13)),
        RoleBinding::NotEvidenceForFitOrScore,
    )
}

pub fn default_clocks(ts_ms: i64, anchor_seed: u8) -> ClockStamp {
    let win = ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(ts_ms - 1000)),
        TimeBound::Exact(UtcMillis::new(ts_ms)),
    )
    .expect("valid window");
    ClockStamp::new(
        Validity::Effective {
            window: win,
            instrument: ClaimId::from_digest(h(20)),
        },
        make_record_stamp(ts_ms, anchor_seed),
        None,
        None,
    )
}

#[derive(Debug, Default, Clone)]
pub struct MemoryEvidenceReader {
    pub cuts: BTreeMap<EvidenceCutId, BTreeSet<ContentHash>>,
    pub cut_anchors: BTreeMap<EvidenceCutId, (AnchorRef, UtcMillis)>,
    pub anchor_times: BTreeMap<AnchorRef, UtcMillis>,
    pub read_sets: BTreeMap<ReadSetRef, BTreeSet<ContentHash>>,
    pub producer_proofs: BTreeMap<ReadSetRef, ProducerAccessProof>,
    pub estimand_abouts: BTreeMap<EstimandRef, About>,
    pub recomputed_digests: BTreeMap<SourceArtifactRef, ContentHash>,
    pub admitted_support_targets: BTreeSet<SpatialSupport>,
    pub ref_class_audits: BTreeMap<RefClassRef, RefClassAudit>,
    pub admit_all_supports: bool,
}

impl MemoryEvidenceReader {
    pub fn standard() -> (
        Self,
        EvidenceCutId,
        ReadSetRef,
        ReadSetRef,
        SourceArtifactRef,
    ) {
        let mut r = Self::default();
        let cut = EvidenceCutId::from_digest(h(30));
        let used = ReadSetRef::from_digest(h(31));
        let prod_access = ReadSetRef::from_digest(h(32));
        let src_a = SourceArtifactRef::from_digest(h(40));
        let src_b = SourceArtifactRef::from_digest(h(41));

        let mut eligible = BTreeSet::new();
        eligible.insert(src_a.digest());
        eligible.insert(src_b.digest());
        r.cuts.insert(cut, eligible);

        let anchor = AnchorRef::from_digest(h(50));
        let ts = UtcMillis::new(1_700_000_000_000);
        r.cut_anchors.insert(cut, (anchor, ts));
        r.anchor_times.insert(anchor, ts);

        let mut used_set = BTreeSet::new();
        used_set.insert(src_a.digest());
        r.read_sets.insert(used, used_set.clone());
        r.read_sets.insert(prod_access, used_set);

        r.producer_proofs.insert(
            prod_access,
            ProducerAccessProof::bound(prod_access, Taint::default(), h(33)),
        );
        r.estimand_abouts
            .insert(EstimandRef::from_digest(h(1)), About::Record);
        r.estimand_abouts
            .insert(EstimandRef::from_digest(h(2)), About::Record);
        r.admit_all_supports = true;
        (r, cut, used, prod_access, src_a)
    }
}

impl EvidenceRead for MemoryEvidenceReader {
    fn resolved_cut_eligible(&self, cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        self.cuts.get(&cut).cloned()
    }

    fn cut_anchor_time(&self, cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        self.cut_anchors.get(&cut).copied()
    }

    fn anchor_time(&self, anchor: AnchorRef) -> Option<UtcMillis> {
        self.anchor_times.get(&anchor).copied()
    }

    fn read_set_members(&self, read_set: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        self.read_sets.get(&read_set).cloned()
    }

    fn producer_access_proof(&self, producer_access: ReadSetRef) -> Option<ProducerAccessProof> {
        self.producer_proofs.get(&producer_access).cloned()
    }

    fn estimand_about(&self, estimand: EstimandRef) -> Option<About> {
        self.estimand_abouts.get(&estimand).copied()
    }

    fn recomputed_source_digest(&self, src: SourceArtifactRef) -> Option<ContentHash> {
        self.recomputed_digests.get(&src).copied()
    }

    fn support_operation_admitted(
        &self,
        parent_supports: &[SpatialSupport],
        target: &SpatialSupport,
    ) -> bool {
        if self.admit_all_supports {
            return true;
        }
        if parent_supports.iter().all(|s| s == target) {
            return true;
        }
        self.admitted_support_targets.contains(target)
    }

    fn ref_class_audit(&self, basis: RefClassRef) -> Option<RefClassAudit> {
        self.ref_class_audits.get(&basis).copied()
    }
}

pub fn base_leaf_request(
    cut: EvidenceCutId,
    used: ReadSetRef,
    prod_access: ReadSetRef,
    src_a: SourceArtifactRef,
) -> SourceLeafRequest<i64> {
    leaf_with_value(cut, used, prod_access, src_a, ClaimValue::Exact(42))
}

pub fn leaf_with_value<Q>(
    cut: EvidenceCutId,
    used: ReadSetRef,
    prod_access: ReadSetRef,
    src_a: SourceArtifactRef,
    value: ClaimValue<Q>,
) -> SourceLeafRequest<Q> {
    SourceLeafRequest {
        scope: default_scope(1),
        plane: Plane::Record,
        clocks: default_clocks(1_700_000_000_000, 50),
        unit: UnitRef::from_digest(h(60)),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(h(61)),
        },
        class: EvidenceClass::Measured,
        colour: EvidenceColour::Verified {
            witness: VerificationRef::from_digest(h(62)),
        },
        knowledge: KnowledgeState::Identified(frr_claim::scope::IdentificationRef::from_digest(h(
            63,
        ))),
        availability: Availability::Current,
        value,
        provenance: Provenance::new(
            Vec::new(),
            vec![src_a],
            Some(RecipeRef::from_digest(h(64))),
            cut,
            used,
            prod_access,
            Vec::new(),
        ),
        declared_taint: Taint::default(),
        access: AccessScopeRef::from_digest(h(65)),
        authority: AttestationRef::from_digest(h(66)),
        decision_facing: false,
        uncertainty: Vec::new(),
        calibration: CalibrationStatus::Unearned,
        checks: Vec::new(),
        validity_domain: ValidityDomainRef::from_digest(h(67)),
        guards: GuardReceiptSet::default(),
        refusal_codes: Vec::new(),
        supersedes: None,
    }
}

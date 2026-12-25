//! Evidence-cut resolver (`AsOf` -> `ResolvedCut` -> `EvidenceCutId`),
//! date-only release eligibility, hindcast witness checks, transitive cutoff,
//! stale-anchor / digest tamper refusals, `SourceRelease`, and dual-ISA cut ID
//! stability (BD-0019.3 tests 8–15; plan §6.3, §8.6).

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::cut::{
    AsOf, AvailabilityWitnessRecord, CutDependency, CutInputManifest, DependencyKind,
    FirstKnownBasis, InformationCut, ROW_HINDCAST_WITHOUT_WITNESS, ROW_INFORMATION_CUT_INELIGIBLE,
    ReleaseEligibility, ResolvedCut, VisibilityBasisView, cut_id, release_eligibility, resolve,
    source_release, verify_resolved_cut,
};
use frr_claim::provenance::{EvidenceRead, ProducerAccessProof};
use frr_claim::scope::{
    About, EstimandRef, ReadSetRef, RefClassRef, RolePlanRef, SpatialSupport, VisibilityRelationRef,
};
use frr_claim::uu::RefClassAudit;
use frr_core::digest::ContentHash;
use frr_core::ids::{
    AnchorRef, BeliefRev, EvidenceCutId, PrincipalId, PrincipalKind, PrincipalRef, ScenarioEpochId,
    WorldGeneration, WorldId,
};
use frr_core::lane::LicenceLane;
use frr_core::refusal::RefusalCode;
use frr_core::time::{
    AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, SimCursor, SourceArtifactRef, Tick,
    UtcMillis,
};

const MS_PER_DAY: i64 = 86_400_000;
const CUTOFF_BASE: i64 = 1_750_000_000_000;

fn h(seed: u8) -> ContentHash {
    ContentHash::from_bytes([seed; 32])
}

fn anchor(seed: u8) -> AnchorRef {
    AnchorRef::from_digest(h(seed))
}

fn read_set(seed: u8) -> ReadSetRef {
    ReadSetRef::new(h(seed), 1)
}

fn role_plan(seed: u8) -> RolePlanRef {
    RolePlanRef::new(h(seed), 1)
}

fn visibility(seed: u8) -> VisibilityRelationRef {
    VisibilityRelationRef::new(h(seed), 1)
}

fn principal(id: u32, kind: PrincipalKind, reg_seed: u8) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind,
        registry_head: h(reg_seed),
    }
}

fn sim_cursor(world_id: u64, tick_ms: i64, seed: u8) -> SimCursor {
    SimCursor {
        world: WorldId::new(world_id),
        epoch: ScenarioEpochId::from_digest(h(seed)),
        tick: Tick::new(tick_ms),
        frontier: h(seed.wrapping_add(1)),
    }
}

#[derive(Default)]
struct CutEvidence {
    anchors: BTreeMap<AnchorRef, UtcMillis>,
    manifests:
        BTreeMap<(AnchorRef, UtcMillis, u8, LicenceLane, Option<RolePlanRef>), CutInputManifest>,
    default_manifest: Option<CutInputManifest>,
    witnesses: BTreeMap<AvailabilityWitnessRef, AvailabilityWitnessRecord>,
    admitted_actors: BTreeSet<(PrincipalRef, VisibilityRelationRef)>,
    generations: BTreeMap<WorldId, WorldGeneration>,
    releases: BTreeMap<ContentHash, ReadSetRef>,
    recomputed_releases: BTreeMap<ContentHash, ContentHash>,
}

impl CutEvidence {
    fn info_tag(info: &InformationCut) -> u8 {
        match info {
            InformationCut::TwinRecord => 0,
            InformationCut::PublicHindcast { .. } => 1,
            InformationCut::Actor { .. } => 2,
        }
    }

    fn set_anchor(&mut self, a: AnchorRef, t: UtcMillis) {
        self.anchors.insert(a, t);
    }

    fn set_manifest(
        &mut self,
        as_of: &AsOf,
        lane: LicenceLane,
        roles: Option<RolePlanRef>,
        manifest: CutInputManifest,
    ) {
        self.manifests.insert(
            (
                as_of.anchor(),
                as_of.cutoff(),
                Self::info_tag(as_of.information()),
                lane,
                roles,
            ),
            manifest,
        );
    }

    fn add_witness(&mut self, id: AvailabilityWitnessRef, rec: AvailabilityWitnessRecord) {
        self.witnesses.insert(id, rec);
    }

    fn admit_actor(&mut self, p: PrincipalRef, v: VisibilityRelationRef) {
        self.admitted_actors.insert((p, v));
    }

    fn set_generation(&mut self, world: WorldId, generation: WorldGeneration) {
        self.generations.insert(world, generation);
    }

    fn add_release(&mut self, digest: ContentHash, rs: ReadSetRef) {
        self.releases.insert(digest, rs);
    }
}

impl EvidenceRead for CutEvidence {
    fn resolved_cut_eligible(&self, _cut: EvidenceCutId) -> Option<BTreeSet<ContentHash>> {
        None
    }

    fn cut_anchor_time(&self, _cut: EvidenceCutId) -> Option<(AnchorRef, UtcMillis)> {
        None
    }

    fn anchor_time(&self, a: AnchorRef) -> Option<UtcMillis> {
        self.anchors.get(&a).copied()
    }

    fn read_set_members(&self, read_set: ReadSetRef) -> Option<BTreeSet<ContentHash>> {
        // These fixtures' read sets are exactly the declared dependencies,
        // including the explicitly empty actor identity vectors.
        self.default_manifest
            .iter()
            .chain(self.manifests.values())
            .find(|m| m.eligible == read_set)
            .map(|m| m.dependencies.iter().map(|d| d.digest).collect())
    }

    fn producer_access_proof(&self, _producer_access: ReadSetRef) -> Option<ProducerAccessProof> {
        None
    }

    fn estimand_about(&self, _estimand: EstimandRef) -> Option<About> {
        None
    }

    fn recomputed_source_digest(&self, _src: SourceArtifactRef) -> Option<ContentHash> {
        None
    }

    fn support_operation_admitted(
        &self,
        _parent_supports: &[SpatialSupport],
        _target: &SpatialSupport,
    ) -> bool {
        false
    }

    fn ref_class_audit(&self, _basis: RefClassRef) -> Option<RefClassAudit> {
        None
    }

    fn resolve_cut_inputs(
        &self,
        as_of: &AsOf,
        lane_ceiling: LicenceLane,
        roles: Option<RolePlanRef>,
    ) -> Option<CutInputManifest> {
        self.manifests
            .get(&(
                as_of.anchor(),
                as_of.cutoff(),
                Self::info_tag(as_of.information()),
                lane_ceiling,
                roles,
            ))
            .cloned()
            .or_else(|| self.default_manifest.clone())
    }

    fn availability_witness(
        &self,
        witness: AvailabilityWitnessRef,
    ) -> Option<AvailabilityWitnessRecord> {
        self.witnesses.get(&witness).cloned()
    }

    fn actor_visibility_basis(
        &self,
        principal: PrincipalRef,
        visibility: VisibilityRelationRef,
        offered: Option<DeliveryCursor>,
    ) -> Option<VisibilityBasisView> {
        if !self.admitted_actors.contains(&(principal, visibility)) {
            return None;
        }
        Some(match offered {
            Some(witnessed) => VisibilityBasisView::Cursor {
                witnessed,
                tick: Tick::new(0),
            },
            None => VisibilityBasisView::Dated(Vec::new()),
        })
    }

    fn replay_generation(&self, world: WorldId) -> Option<WorldGeneration> {
        self.generations.get(&world).copied()
    }

    fn source_release_read_set(&self, release: ContentHash) -> Option<ReadSetRef> {
        self.releases.get(&release).copied()
    }

    fn recomputed_release_digest(&self, release: ContentHash) -> Option<ContentHash> {
        self.recomputed_releases.get(&release).copied()
    }
}

/// Test 8 (BD-0019.3): date-only release interval crossing cutoff
/// `[cutoff - 1d, cutoff + 1d)` is `Unresolved` (refused by `resolve` with
/// `RC-250`); interval ending at cutoff `[cutoff - 1d, cutoff)` is `Eligible`.
#[test]
fn date_only_release() {
    let cutoff = UtcMillis::new(CUTOFF_BASE);
    let crossing = Bounds::new(
        Bound::Closed(UtcMillis::new(CUTOFF_BASE - MS_PER_DAY)),
        Bound::Open(UtcMillis::new(CUTOFF_BASE + MS_PER_DAY)),
    )
    .expect("crossing bounds");
    let ending_at_cutoff = Bounds::new(
        Bound::Closed(UtcMillis::new(CUTOFF_BASE - MS_PER_DAY)),
        Bound::Open(cutoff),
    )
    .expect("ending bounds");
    let strictly_after = Bounds::new(
        Bound::Closed(UtcMillis::new(CUTOFF_BASE + MS_PER_DAY)),
        Bound::Open(UtcMillis::new(CUTOFF_BASE + 2 * MS_PER_DAY)),
    )
    .expect("after bounds");

    assert_eq!(
        release_eligibility(crossing, cutoff),
        ReleaseEligibility::Unresolved
    );
    assert_eq!(
        release_eligibility(ending_at_cutoff, cutoff),
        ReleaseEligibility::Eligible
    );
    assert_eq!(
        release_eligibility(strictly_after, cutoff),
        ReleaseEligibility::Ineligible
    );

    let a = anchor(8);
    let arch = anchor(9);
    let src_digest = h(88);
    let w_cross = AvailabilityWitnessRef::from_digest(h(81));
    let w_ok = AvailabilityWitnessRef::from_digest(h(82));

    let mut ev = CutEvidence::default();
    ev.set_anchor(a, cutoff);
    ev.set_anchor(arch, cutoff);
    ev.add_witness(
        w_cross,
        AvailabilityWitnessRecord {
            archive: arch,
            released: crossing,
            covered_inputs: BTreeSet::from([src_digest]),
        },
    );
    ev.add_witness(
        w_ok,
        AvailabilityWitnessRecord {
            archive: arch,
            released: ending_at_cutoff,
            covered_inputs: BTreeSet::from([src_digest]),
        },
    );
    ev.default_manifest = Some(CutInputManifest {
        materialized_anchor: a,
        eligible: read_set(80),
        dependencies: vec![CutDependency {
            digest: src_digest,
            kind: DependencyKind::SourceBytes,
            committed_at: UtcMillis::new(CUTOFF_BASE - MS_PER_DAY),
            committed_anchor: arch,
            release_bounds: None,
        }],
    });

    let as_of_cross = AsOf::new(
        a,
        cutoff,
        InformationCut::PublicHindcast {
            archive: arch,
            availability: w_cross,
        },
        None,
    );
    let err = resolve(&as_of_cross, LicenceLane::Open, None, &ev)
        .expect_err("crossing release interval must not be admitted");
    println!("[test 8] crossing refusal={err}");
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err.code().map(RefusalCode::raw), Some(250));

    let as_of_ok = AsOf::new(
        a,
        cutoff,
        InformationCut::PublicHindcast {
            archive: arch,
            availability: w_ok,
        },
        None,
    );
    let (resolved, id) = resolve(&as_of_ok, LicenceLane::Open, None, &ev)
        .expect("release ending at cutoff must be eligible");
    println!("[test 8] eligible id={}", id.digest());
    assert!(resolved.reconstructed_first_known());
}

/// Test 9 (BD-0019.3): `EvidenceCutId` hashes the full canonical `ResolvedCut`
/// (variant, lane ceiling, role plan, principal, delivery cursor).
/// Killed by `mut-cutid-omits-lane` and `mut-cutid-omits-roles`.
#[test]
fn cut_identity() {
    let a = anchor(90);
    let cutoff = UtcMillis::new(CUTOFF_BASE);
    let p1 = principal(1, PrincipalKind::Llm, 91);
    let v1 = visibility(92);
    let role_a = role_plan(93);
    let role_b = role_plan(94);

    let mut ev = CutEvidence::default();
    ev.set_anchor(a, cutoff);
    ev.admit_actor(p1, v1);
    ev.default_manifest = Some(CutInputManifest {
        materialized_anchor: a,
        eligible: read_set(95),
        dependencies: vec![],
    });

    let twin = AsOf::new(a, cutoff, InformationCut::TwinRecord, None);
    let actor = AsOf::new(
        a,
        cutoff,
        InformationCut::Actor {
            principal: p1,
            visibility: v1,
            delivery: None,
        },
        None,
    );

    let (_cut_twin_1, id_twin_1) =
        resolve(&twin, LicenceLane::Open, Some(role_a), &ev).expect("twin open role A");
    let (_cut_twin_2, id_twin_2) =
        resolve(&twin, LicenceLane::Open, Some(role_a), &ev).expect("twin re-resolve");
    let (_cut_actor, id_actor) =
        resolve(&actor, LicenceLane::Open, Some(role_a), &ev).expect("actor open role A");
    let (_cut_sa, id_sa) = resolve(&twin, LicenceLane::ShareAlike, Some(role_a), &ev)
        .expect("twin share-alike role A");
    let (_cut_role_b, id_role_b) =
        resolve(&twin, LicenceLane::Open, Some(role_b), &ev).expect("twin open role B");
    let (_cut_no_role, id_no_role) =
        resolve(&twin, LicenceLane::Open, None, &ev).expect("twin open no role");

    println!(
        "[test 9] twin={} actor={} share_alike={} role_b={} no_role={}",
        id_twin_1.digest(),
        id_actor.digest(),
        id_sa.digest(),
        id_role_b.digest(),
        id_no_role.digest()
    );
    assert_eq!(id_twin_1, id_twin_2, "re-resolving same AsOf reproduces id");
    assert_ne!(id_twin_1, id_actor, "TwinRecord vs Actor must differ");
    assert_ne!(
        id_twin_1, id_sa,
        "lane_ceiling Open vs ShareAlike must differ (mut-cutid-omits-lane)"
    );
    assert_ne!(
        id_twin_1, id_role_b,
        "role plan A vs B must differ (mut-cutid-omits-roles)"
    );
    assert_ne!(
        id_twin_1, id_no_role,
        "Some(role) vs None must differ (mut-cutid-omits-roles)"
    );
}

/// Test 11 (BD-0019.3): `PublicHindcast` without an availability witness fails
/// with `RC-251` ("Hindcast without witness"); with a witness it succeeds and
/// is flagged `reconstructed_first_known`.
#[test]
fn hindcast_witness() {
    let a = anchor(110);
    let arch = anchor(111);
    let cutoff = UtcMillis::new(CUTOFF_BASE);
    let dep_digest = h(112);
    let missing_witness = AvailabilityWitnessRef::from_digest(h(113));
    let valid_witness = AvailabilityWitnessRef::from_digest(h(114));

    let mut ev = CutEvidence::default();
    ev.set_anchor(a, cutoff);
    ev.set_anchor(arch, cutoff);
    ev.add_witness(
        valid_witness,
        AvailabilityWitnessRecord {
            archive: arch,
            released: Bounds::new(
                Bound::Closed(UtcMillis::new(CUTOFF_BASE - 2 * MS_PER_DAY)),
                Bound::Closed(UtcMillis::new(CUTOFF_BASE - MS_PER_DAY)),
            )
            .expect("bounds"),
            covered_inputs: BTreeSet::from([dep_digest]),
        },
    );
    ev.default_manifest = Some(CutInputManifest {
        materialized_anchor: a,
        eligible: read_set(115),
        dependencies: vec![CutDependency {
            digest: dep_digest,
            kind: DependencyKind::SourceBytes,
            committed_at: UtcMillis::new(CUTOFF_BASE - MS_PER_DAY),
            committed_anchor: arch,
            release_bounds: None,
        }],
    });

    // Missing witness in evidence store -> RC-251.
    let no_witness_as_of = AsOf::new(
        a,
        cutoff,
        InformationCut::PublicHindcast {
            archive: arch,
            availability: missing_witness,
        },
        None,
    );
    let err = resolve(&no_witness_as_of, LicenceLane::Open, None, &ev)
        .expect_err("missing availability witness must refuse");
    println!("[test 11] missing witness refusal={err}");
    assert_eq!(err.row_name(), Some(ROW_HINDCAST_WITHOUT_WITNESS));
    assert_eq!(err.code().map(RefusalCode::raw), Some(251));

    // Valid witness -> succeeds and flags reconstructed_first_known.
    let ok_as_of = AsOf::new(
        a,
        cutoff,
        InformationCut::PublicHindcast {
            archive: arch,
            availability: valid_witness,
        },
        None,
    );
    let (resolved, _id) =
        resolve(&ok_as_of, LicenceLane::Open, None, &ev).expect("witnessed hindcast succeeds");
    assert!(resolved.reconstructed_first_known());
    assert_eq!(
        resolved.first_known_basis(),
        FirstKnownBasis::ReconstructedFirstKnown
    );

    // Control: TwinRecord is NOT reconstructed_first_known.
    let twin_as_of = AsOf::new(a, cutoff, InformationCut::TwinRecord, None);
    let (twin_resolved, _) =
        resolve(&twin_as_of, LicenceLane::Open, None, &ev).expect("twin resolves");
    assert!(!twin_resolved.reconstructed_first_known());
    assert_eq!(
        twin_resolved.first_known_basis(),
        FirstKnownBasis::AdmittedRecord
    );
}

/// Test 12 (BD-0019.3): an authentic historical yard report joined through a
/// crosswalk version committed after the cutoff fails with `RC-250`; joining
/// through an eligible crosswalk version at/before the cutoff succeeds.
#[test]
fn transitive_cutoff_crosswalk() {
    let a = anchor(120);
    let cutoff = UtcMillis::new(CUTOFF_BASE);
    let yard_report = CutDependency {
        digest: h(121),
        kind: DependencyKind::SourceBytes,
        committed_at: UtcMillis::new(CUTOFF_BASE - 10 * MS_PER_DAY),
        committed_anchor: a,
        release_bounds: None,
    };
    let future_crosswalk = CutDependency {
        digest: h(122),
        kind: DependencyKind::Crosswalk,
        committed_at: UtcMillis::new(CUTOFF_BASE + 5 * MS_PER_DAY),
        committed_anchor: anchor(123),
        release_bounds: None,
    };
    let eligible_crosswalk = CutDependency {
        digest: h(124),
        kind: DependencyKind::Crosswalk,
        committed_at: cutoff,
        committed_anchor: a,
        release_bounds: None,
    };
    let deterministic_rereader = CutDependency {
        digest: h(125),
        kind: DependencyKind::DeterministicRereader,
        committed_at: UtcMillis::new(CUTOFF_BASE + 365 * MS_PER_DAY),
        committed_anchor: anchor(126),
        release_bounds: None,
    };

    let as_of = AsOf::new(a, cutoff, InformationCut::TwinRecord, None);

    // 1. Future crosswalk leaks hindsight -> RC-250.
    let mut ev_bad = CutEvidence::default();
    ev_bad.set_anchor(a, cutoff);
    ev_bad.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: a,
            eligible: read_set(127),
            dependencies: vec![yard_report.clone(), future_crosswalk],
        },
    );
    let err = resolve(&as_of, LicenceLane::Open, None, &ev_bad)
        .expect_err("post-cutoff crosswalk must refuse RC-250");
    println!("[test 12] post-cutoff crosswalk refusal={err}");
    assert_eq!(err.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err.code().map(RefusalCode::raw), Some(250));

    // 2. Eligible crosswalk (plus deterministic re-reader decoding archived bytes) -> succeeds.
    let mut ev_ok = CutEvidence::default();
    ev_ok.set_anchor(a, cutoff);
    ev_ok.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: a,
            eligible: read_set(128),
            dependencies: vec![yard_report, eligible_crosswalk, deterministic_rereader],
        },
    );
    let (resolved, id) = resolve(&as_of, LicenceLane::Open, None, &ev_ok)
        .expect("eligible crosswalk + deterministic rereader must succeed");
    println!("[test 12] eligible crosswalk cut id={}", id.digest());
    assert_eq!(resolved.eligible(), read_set(128));

    // 3. TwinRecord dependency committed at a post-anchor revision (even with
    //    backdated committed_at <= cutoff) must refuse RC-250.
    let future_anchor = anchor(129);
    let backdated_dep = CutDependency {
        digest: h(129),
        kind: DependencyKind::HumanCorrection,
        committed_at: UtcMillis::new(CUTOFF_BASE - MS_PER_DAY),
        committed_anchor: future_anchor,
        release_bounds: None,
    };
    let mut ev_future_anchor = CutEvidence::default();
    ev_future_anchor.set_anchor(a, cutoff);
    ev_future_anchor.set_anchor(future_anchor, UtcMillis::new(CUTOFF_BASE + MS_PER_DAY));
    ev_future_anchor.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: a,
            eligible: read_set(129),
            dependencies: vec![backdated_dep],
        },
    );
    let err_anchor = resolve(&as_of, LicenceLane::Open, None, &ev_future_anchor)
        .expect_err("TwinRecord dependency from a future anchor must refuse RC-250");
    assert_eq!(err_anchor.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));

    // 3b. TwinRecord dependency referencing an UNKNOWN committed_anchor must fail closed (RC-250).
    let unknown_anchor_dep = CutDependency {
        digest: h(195),
        kind: DependencyKind::HumanCorrection,
        committed_at: UtcMillis::new(CUTOFF_BASE - MS_PER_DAY),
        committed_anchor: anchor(195), // never registered in ev_unknown_anchor!
        release_bounds: None,
    };
    let mut ev_unknown_anchor = CutEvidence::default();
    ev_unknown_anchor.set_anchor(a, cutoff);
    ev_unknown_anchor.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: a,
            eligible: read_set(195),
            dependencies: vec![unknown_anchor_dep],
        },
    );
    let err_unknown_dep_anchor = resolve(&as_of, LicenceLane::Open, None, &ev_unknown_anchor)
        .expect_err("TwinRecord dependency with unknown committed_anchor must fail closed RC-250");
    assert_eq!(
        err_unknown_dep_anchor.row_name(),
        Some(ROW_INFORMATION_CUT_INELIGIBLE)
    );

    // 4. Simulated Actor cut without DeliveryCursor must refuse RC-250.
    let p_sim = principal(9, PrincipalKind::Llm, 199);
    let v_sim = visibility(198);
    let mut ev_sim = CutEvidence::default();
    ev_sim.set_anchor(a, cutoff);
    ev_sim.admit_actor(p_sim, v_sim);
    ev_sim.default_manifest = Some(CutInputManifest {
        materialized_anchor: a,
        eligible: read_set(197),
        dependencies: vec![],
    });
    let sim_actor_no_cursor = AsOf::new(
        a,
        cutoff,
        InformationCut::Actor {
            principal: p_sim,
            visibility: v_sim,
            delivery: None,
        },
        Some(sim_cursor(7, 100, 196)),
    );
    let err_sim_actor = resolve(&sim_actor_no_cursor, LicenceLane::Open, None, &ev_sim)
        .expect_err("simulated Actor cut without DeliveryCursor must refuse RC-250");
    assert_eq!(
        err_sim_actor.row_name(),
        Some(ROW_INFORMATION_CUT_INELIGIBLE)
    );
}

/// Test 13 (BD-0019.3): materialized anchor older than the request's knowledge
/// anchor fails with `RC-608`; a tampered `ResolvedCut` body fails digest
/// verification with `RC-525`.
#[test]
fn stale_anchor_and_digest() {
    let requested = anchor(130);
    let older = anchor(131);
    let cutoff = UtcMillis::new(CUTOFF_BASE);

    let mut ev = CutEvidence::default();
    ev.set_anchor(requested, cutoff);
    ev.set_anchor(older, UtcMillis::new(CUTOFF_BASE - 1_000));

    let as_of = AsOf::new(requested, cutoff, InformationCut::TwinRecord, None);
    ev.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: older,
            eligible: read_set(132),
            dependencies: vec![],
        },
    );
    let err_stale = resolve(&as_of, LicenceLane::Open, None, &ev)
        .expect_err("older materialized anchor must fail RC-608");
    println!("[test 13] stale anchor refusal={err_stale}");
    assert_eq!(err_stale.code(), Some(RefusalCode::RC_608));

    // Fresh anchor resolves cleanly; tampering the serialized ResolvedCut body fails RC-525.
    ev.set_manifest(
        &as_of,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: requested,
            eligible: read_set(132),
            dependencies: vec![],
        },
    );
    let (resolved, id) = resolve(&as_of, LicenceLane::Open, None, &ev).expect("fresh resolves");
    resolved.verify_id(id).expect("untampered cut verifies");

    let json = serde_json::to_string(&resolved).expect("serialize cut");
    let tampered_json = json.replace("\"Open\"", "\"ShareAlike\"");
    assert_ne!(json, tampered_json, "tamper must alter JSON");
    let tampered: ResolvedCut =
        serde_json::from_str(&tampered_json).expect("deserialize tampered cut");
    let err_tamper =
        verify_resolved_cut(&tampered, id).expect_err("tampered ResolvedCut body must fail RC-525");
    println!("[test 13] tampered body refusal={err_tamper}");
    assert_eq!(err_tamper.code(), Some(RefusalCode::RC_525));
}

/// Test 14 (BD-0019.3): `source_release` returns the read set for a known
/// release digest with no cutoff logic, refuses unknown digests, and refuses
/// digest mismatches with `RC-525`.
#[test]
fn source_release_digest() {
    let known = h(140);
    let unknown = h(141);
    let corrupted = h(142);
    let rs = read_set(143);

    let mut ev = CutEvidence::default();
    ev.add_release(known, rs);
    ev.add_release(corrupted, read_set(144));
    ev.recomputed_releases.insert(corrupted, h(145));

    let got = source_release(known, &ev).expect("known release digest resolves");
    assert_eq!(got, rs);

    let err_unknown = source_release(unknown, &ev).expect_err("unknown release must refuse");
    println!("[test 14] unknown release refusal={err_unknown}");
    assert_eq!(err_unknown.row_name(), Some(ROW_INFORMATION_CUT_INELIGIBLE));
    assert_eq!(err_unknown.code().map(RefusalCode::raw), Some(250));

    let err_corrupt =
        source_release(corrupted, &ev).expect_err("corrupted release digest must refuse RC-525");
    println!("[test 14] corrupted release refusal={err_corrupt}");
    assert_eq!(err_corrupt.code(), Some(RefusalCode::RC_525));
}

/// Test 15 (BD-0019.3): fixed corpus of 8 resolved cuts produces identical
/// `EvidenceCutId`s across two runs and across both reference ISAs (`x86_64`
/// and `aarch64`).
#[test]
fn cut_id_isa_stable() {
    let build_corpus = || -> Vec<EvidenceCutId> {
        let a1 = anchor(150);
        let a2 = anchor(151);
        let arch = anchor(152);
        let cutoff1 = UtcMillis::new(1_750_000_000_000);
        let cutoff2 = UtcMillis::new(1_750_086_400_000);
        let p1 = principal(1, PrincipalKind::Llm, 153);
        let p2 = principal(2, PrincipalKind::Human, 154);
        let v1 = visibility(155);
        let v2 = visibility(156);
        let w1 = AvailabilityWitnessRef::from_digest(h(157));
        let rp1 = role_plan(158);
        let rp2 = role_plan(159);
        let sim1 = sim_cursor(1, 500_000, 160);
        let cursor1 = DeliveryCursor {
            principal: p1,
            generation: Some(WorldGeneration(3)),
            revision: BeliefRev(42),
        };
        let cursor2 = DeliveryCursor {
            principal: p2,
            generation: None,
            revision: BeliefRev(7),
        };

        let mut ev = CutEvidence::default();
        ev.set_anchor(a1, cutoff1);
        ev.set_anchor(a2, cutoff2);
        ev.set_anchor(arch, cutoff1);
        ev.admit_actor(p1, v1);
        ev.admit_actor(p2, v2);
        ev.set_generation(WorldId::new(1), WorldGeneration(3));
        ev.add_witness(
            w1,
            AvailabilityWitnessRecord {
                archive: arch,
                released: Bounds::new(
                    Bound::Closed(UtcMillis::new(cutoff1.get() - MS_PER_DAY)),
                    Bound::Open(cutoff1),
                )
                .expect("bounds"),
                covered_inputs: BTreeSet::new(),
            },
        );
        ev.default_manifest = Some(CutInputManifest {
            materialized_anchor: a2,
            eligible: read_set(162),
            dependencies: vec![],
        });

        let cases: [(AsOf, LicenceLane, Option<RolePlanRef>); 8] = [
            (
                AsOf::new(a1, cutoff1, InformationCut::TwinRecord, None),
                LicenceLane::Open,
                None,
            ),
            (
                AsOf::new(a1, cutoff1, InformationCut::TwinRecord, None),
                LicenceLane::ShareAlike,
                Some(rp1),
            ),
            (
                AsOf::new(a2, cutoff2, InformationCut::TwinRecord, Some(sim1)),
                LicenceLane::Private,
                Some(rp2),
            ),
            (
                AsOf::new(
                    a1,
                    cutoff1,
                    InformationCut::PublicHindcast {
                        archive: arch,
                        availability: w1,
                    },
                    None,
                ),
                LicenceLane::Open,
                None,
            ),
            (
                AsOf::new(
                    a1,
                    cutoff1,
                    InformationCut::PublicHindcast {
                        archive: arch,
                        availability: w1,
                    },
                    None,
                ),
                LicenceLane::Open,
                Some(rp1),
            ),
            (
                AsOf::new(
                    a1,
                    cutoff1,
                    InformationCut::Actor {
                        principal: p1,
                        visibility: v1,
                        delivery: None,
                    },
                    None,
                ),
                LicenceLane::Open,
                None,
            ),
            (
                AsOf::new(
                    a2,
                    cutoff2,
                    InformationCut::Actor {
                        principal: p1,
                        visibility: v1,
                        delivery: Some(cursor1),
                    },
                    Some(sim1),
                ),
                LicenceLane::ShareAlike,
                Some(rp1),
            ),
            (
                AsOf::new(
                    a2,
                    cutoff2,
                    InformationCut::Actor {
                        principal: p2,
                        visibility: v2,
                        delivery: Some(cursor2),
                    },
                    None,
                ),
                LicenceLane::Private,
                Some(rp2),
            ),
        ];

        cases
            .iter()
            .map(|(as_of, lane, roles)| {
                let (cut, id) = resolve(as_of, *lane, *roles, &ev).expect("corpus cut resolves");
                assert_eq!(cut_id(&cut), id);
                id
            })
            .collect()
    };

    let run1 = build_corpus();
    let run2 = build_corpus();
    assert_eq!(run1, run2, "two runs must yield identical EvidenceCutIds");

    let unique: BTreeSet<EvidenceCutId> = run1.iter().copied().collect();
    assert_eq!(unique.len(), 8, "all 8 corpus cuts must have distinct IDs");

    // Pinned canonical BLAKE3 EvidenceCutIds across aarch64-apple-darwin and
    // x86_64-unknown-linux-gnu (BD-0019.3 test 15).
    const EXPECTED_HEX: [&str; 8] = [
        "26ee513677a1075accdfa75e0a7e21ee494badc9bb2aca3c5858c41ba87c2fa7",
        "8fb54a7176ed5bcfae129b4b770fc47757073a9ae1a00f30ddf79ad1350e810f",
        "f00202adbe15e391a99b6d922c70ee6c04a274ac86a21625ad79fade42e5399a",
        "3e20240106706cc7ec71adf0381f8fa880ce777fdf6c5bfd8403047bdade9a97",
        "e6351f2e8310abcffbad22f3d434bc554fd619b55cc9754fc0151d3608d9fe0f",
        "838dba9aa63a07d27474bb65b468064464782c5d39b35d19a0456fd721f0e0ad",
        "adfe08c03a3fb55611aed7981f0b474db938178fc5cb09b1c2628df3d73a602c",
        "3b62447664694cf70dd75ff6cc680edfe8812e1b69bbcaec6b512ec3414b41b0",
    ];
    for (idx, (id, expected_hex)) in run1.iter().zip(EXPECTED_HEX.iter()).enumerate() {
        let got_hex = format!("{}", id.digest());
        println!("[test 15 corpus[{idx:02}]] cut_id={got_hex}");
        assert_eq!(
            &got_hex, expected_hex,
            "corpus[{idx:02}] EvidenceCutId diverged across ISA or run"
        );
    }
}

//! BD-0036 scope 4: the meso and macro record projections over a small
//! hand-built carrier, test 12 (`realized_filtered_from_record`) and test 15
//! (`admitted_inputs_match_manifest`).
//!
//! The carrier: US arcs 1 (10–11), 2 (11–12) and 3 (11–13), and CA arc 4
//! (12–20). Node 12 is an international boundary, so it stays an anchor and
//! the four arcs give four links. Its lines and nodes snapshots are admitted
//! by a release-set manifest with those two members.
//!
//! `macro_contracts_minor_track` turns arc 3 into a yard track: meso keeps
//! the junction at node 11, and macro, built over the main lines only, runs
//! one link through it.
//!
//! Test 7 (`coherence_copied_structural_only`) instead builds the carrier
//! from the committed NARN fixture rows, admitted by the manifest of their own
//! coherence receipt, and reads the dated traversal view over it.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{
    Additivity, AggregateRef, AsOf, ClaimValue, EvidenceClass, EvidenceColour, FixtureEvidence,
    IdentificationRef, InformationCut, KnowledgeState, MeasureRef, PeriodRef, PopulationRef,
    Provenance, ReadSetRef, RecipeRef, SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, PartnerId, PrivateScope, SrcId, Taint},
    quantity::Mm,
    time::{
        AvailabilityWitnessRef, CivilDate, CivilInstant, LocalDateTime, LocalTime,
        LocalTimeEvidence, SourceArtifactRef, UtcMillis, calendar::ZoneRulesId,
        witness::RecordStamp,
    },
};
use frr_ingest::{
    CanonicalTable,
    narn::{self as rows, NarnArc, NarnNode},
    narn_set::{self, Capture, Coherence, PublisherBundle, Traversal},
};
use frr_net::{
    admitted::{AdmittedFault, AdmittedInputs},
    cache::{Access, CacheFault, Denied, ProjectionCache},
    carrier::{self, Carrier, SourceArc, SourceNode},
    ledger::{LedgerStore, ReadFault},
    narn::{self as roadbed, NarnCarrier},
    project::{CarrierProjector, ProjectFault, ValidAtInputs},
    schema::{
        Admissibility, AnchorId, AttrKey, AttrSet, CoherenceReceiptRef, Determinism, FirstKnown,
        InstrumentRef, Ledger, Level, NetClaim, NetClaimSpec, NetSelection, NetTime, NetValue,
        ProjectionReceipt, ProjectionRequest, Projector, Region, ReleaseId, Staleness, Subject,
        TopologyLineage, ValidBasis, ValidSpan, ViewMode,
    },
    traversal::{self, DatedTraversal, Gap, TURN, Traversability, TraversalFault, Turn},
    valid_time::{Evidence, InstrumentEvidence},
};
use frr_src::admission::{AdmissionId, AdmissionReceipt, MemberRole, ReaderRosterVersion};

/// Real admissions of a member snapshot, as BD-0025.5's tests build them,
/// and a release-set manifest over them.
mod admit {
    use std::collections::{BTreeMap, BTreeSet};

    use frr_core::digest::{ContentHash, Digest};
    use frr_core::ids::AnchorRef;
    use frr_core::key::SnapshotId;
    use frr_core::time::UtcMillis;
    use frr_core::time::witness::RecordStamp;
    use frr_src::admission::*;
    use frr_src::check::*;
    use frr_src::custody::InterpretationId;

    fn h(label: &str) -> ContentHash {
        Digest::hash(label.as_bytes())
    }

    pub fn real(label: &str, custody: SnapshotId) -> AdmissionReceipt {
        let stat = DriftStat {
            value: DriftValue::Count(0),
            threshold: DriftValue::Count(1),
            reference: None,
        };
        AdmissionReceipt::admit(AdmissionParts {
            interpretation: InterpretationId(h(&format!("interp/{label}"))),
            drift: DriftVerdict {
                checks: DriftKind::ALL
                    .iter()
                    .map(|k| (*k, DriftCheck::Clear { stat: stat.clone() }))
                    .collect(),
                detectors: DetectorSetVersion(h("detectors")),
                semantic_mode: SemanticMonitorMode::Heuristic {
                    sensitivity_label: "default".into(),
                },
            },
            completeness: CompletenessVerdict {
                expected: ExtentDigest(h("extent")),
                observed: ExtentDigest(h("extent")),
                disposition: Completeness::Complete,
            },
            frozen_readers: vec![],
            roster: ReaderRosterVersion(h("roster")),
            read_policy: ReadPolicyRef(h("policy")),
            anchor: RecordStamp::new_checked(
                UtcMillis::new(1_796_464_800_000),
                AnchorRef::from_digest(h("anchor")),
            ),
            origin: OriginBinding::Real { custody },
            prev: None,
            uses: BTreeSet::from(["default".to_owned()]),
        })
        .expect("all eight drift kinds")
    }

    pub fn coherence() -> CoherenceReceiptRef {
        CoherenceReceiptRef(h("coherence"))
    }

    pub fn manifest(members: &[(MemberRole, AdmissionId)]) -> ReleaseSetManifest {
        ReleaseSetManifest {
            contract: ReleaseSetContractRef(h("narn-contract")),
            members: members.iter().copied().collect::<BTreeMap<_, _>>(),
            coherence: coherence(),
            expected_predecessor: None,
            expected_roster: ReaderRosterVersion(h("roster")),
        }
    }
}

/// 2026-01-01 00:00 UTC.
const T0: i64 = 1_767_225_600_000;
const DAY: i64 = 86_400_000;

fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}

fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}

fn arc(key: u32, from: u32, to: u32, country: &str) -> SourceArc {
    SourceArc {
        key,
        from,
        to,
        length: Mm::new(10_000 + u64::from(key)),
        country: country.into(),
        net: Some("M".into()),
        vertices: vec![],
    }
}

struct World {
    lines: ReleaseId,
    nodes: ReleaseId,
    arcs: Vec<SourceArc>,
    carrier: Carrier,
    macro_arcs: Vec<SourceArc>,
    macro_carrier: Carrier,
    geodesic: BTreeMap<u32, Mm>,
    /// The lines and nodes admissions, in that order.
    receipts: Vec<AdmissionReceipt>,
    admitted: AdmittedInputs,
}

impl World {
    fn new() -> Self {
        Self::with_arcs(vec![
            arc(1, 10, 11, "US"),
            arc(2, 11, 12, "US"),
            arc(3, 11, 13, "US"),
            arc(4, 12, 20, "CA"),
        ])
    }

    fn with_arcs(arcs: Vec<SourceArc>) -> Self {
        let (lines, nodes) = (release("SRC-NA-001", 1), release("SRC-NA-002", 2));
        let border = SourceNode {
            key: 12,
            country: "US".into(),
            international: true,
        };
        let carrier =
            carrier::build(LicenceLane::Open, &lines, &nodes, &arcs, &[border.clone()]).unwrap();
        let macro_arcs = carrier::macro_arcs(&arcs);
        let macro_carrier =
            carrier::build(LicenceLane::Open, &lines, &nodes, &macro_arcs, &[border]).unwrap();
        let geodesic = arcs.iter().map(|a| (a.key, a.length)).collect();
        let receipts = vec![
            admit::real("narn-lines", lines.snapshot),
            admit::real("narn-nodes", nodes.snapshot),
        ];
        let manifest = admit::manifest(&[
            (MemberRole::NarnLines, receipts[0].id()),
            (MemberRole::NarnNodes, receipts[1].id()),
        ]);
        let admitted = AdmittedInputs::from_manifest(&manifest, &receipts).unwrap();
        Self {
            lines,
            nodes,
            arcs,
            carrier,
            macro_arcs,
            macro_carrier,
            geodesic,
            receipts,
            admitted,
        }
    }

    fn admission(&self, role: MemberRole) -> AdmissionId {
        self.admitted.members[&role].admission
    }

    fn anchor(&self, node: u32) -> AnchorId {
        self.carrier.anchors[&node].0
    }

    fn projector(&self) -> CarrierProjector<'_> {
        CarrierProjector {
            carrier: &self.carrier,
            arcs: &self.arcs,
            macro_carrier: &self.macro_carrier,
            macro_arcs: &self.macro_arcs,
            geodesic: &self.geodesic,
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

fn claim(tag: u8, subject: Subject, attr: &str, evidence: EvidenceClass, taint: Taint) -> NetClaim {
    let known = UtcMillis::new(T0);
    NetClaim::from_computed(NetClaimSpec {
        id: ClaimId::from_digest(hash(&[b'c', tag])),
        subject,
        attr: AttrKey::new(attr).unwrap(),
        value: ClaimValue::Exact(NetValue::Mm(1_000 + u64::from(tag))),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(hash(b"na-network"))),
            PeriodRef::from_digest(hash(b"period-2026")),
            PopulationRef::from_digest(hash(b"pop-na")),
        ),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(hash(b"length-mm")),
        },
        evidence,
        color: EvidenceColour::Estimated,
        state: KnowledgeState::Identified(IdentificationRef::from_digest(hash(b"id-1"))),
        taint,
        admissibility: Admissibility::Admitted(LicenceLane::Open),
        time: NetTime {
            valid: ValidSpan {
                window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
                start_basis: ValidBasis::Unknown,
                end_basis: ValidBasis::Unknown,
            },
            first_known: FirstKnown {
                last_without: None,
                first_with: release("SRC-NA-003", tag),
                retrieved_at: known,
                reconstructed: false,
            },
            published: None,
            recorded: RecordStamp::new_checked(known, AnchorRef::from_digest(hash(&[b'a', tag]))),
        },
        provenance: Provenance::new(
            vec![],
            vec![],
            Some(RecipeRef::from_digest(hash(&[b'p', tag]))),
            EvidenceCutId::from_digest(hash(b"cut-1")),
            ReadSetRef::from_digest(hash(b"used-1")),
            ReadSetRef::from_digest(hash(b"access-1")),
            vec![],
        ),
        supersedes: None,
    })
}

fn ledger(claims: Vec<NetClaim>) -> Ledger {
    let (instruments, lags) = (BTreeMap::new(), BTreeMap::new());
    let evidence = Evidence {
        instruments: &instruments,
        lags: &lags,
    };
    let mut ledger = Ledger::empty(hash(b"ledger-genesis"));
    if !claims.is_empty() {
        ledger.admit(claims, evidence).unwrap();
    }
    ledger
}

fn request(region: &str, ceiling: LicenceLane) -> ProjectionRequest {
    ProjectionRequest {
        level: Level::Macro,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"live-anchor")),
            UtcMillis::new(T0 + DAY),
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::AsKnown,
        region: Region(region.into()),
        attrs: AttrSet(BTreeSet::from([AttrKey::new("track_count").unwrap()])),
        lane_ceiling: ceiling,
        det: Determinism::D0,
    }
}

fn project(world: &World, ledger: &Ledger, req: &ProjectionRequest) -> ProjectionReceipt {
    let (graph, receipt) = world.projector().try_project(ledger, req).unwrap();
    eprintln!(
        "region {}: {} anchors, {} edges, counts {:?}, conservation {:?}",
        req.region.0,
        graph.anchors().len(),
        graph.edges().len(),
        receipt.counts,
        receipt.conservation
    );
    receipt
}

#[test]
fn macro_record_projection() {
    let world = World::new();
    let open = Taint::default;
    let reported = |tag, node, attr| {
        claim(
            tag,
            Subject::Anchor(world.anchor(node)),
            attr,
            EvidenceClass::Reported,
            open(),
        )
    };
    let on_us = reported(1, 10, "track_count");
    let other_attr = reported(2, 10, "max_speed");
    let on_ca = reported(3, 20, "track_count");
    let ledger = ledger(vec![on_us.clone(), other_attr, on_ca.clone()]);

    let req = request("US", LicenceLane::Open);
    let (graph, receipt) = world.projector().try_project(&ledger, &req).unwrap();
    let mut us_anchors: Vec<AnchorId> = [10, 11, 12, 13].map(|n| world.anchor(n)).to_vec();
    us_anchors.sort();
    assert_eq!(graph.level(), Level::Macro);
    assert_eq!(graph.anchors(), us_anchors.as_slice());
    assert_eq!(graph.edges().len(), 3);
    assert!(
        graph
            .edges()
            .iter()
            .all(|&(_, from, to)| from != world.anchor(20) && to != world.anchor(20))
    );

    assert_eq!(
        receipt.request,
        Sha256(*hash(&req.canonical_bytes()).as_bytes())
    );
    assert_eq!(receipt.twin_version, ledger.version());
    assert_eq!(
        receipt.snapshots,
        vec![world.lines.snapshot, world.nodes.snapshot]
    );
    assert_eq!(
        receipt.topology_lineage,
        TopologyLineage::RealAdjacency {
            snapshots: vec![world.lines.snapshot, world.nodes.snapshot],
        }
    );
    assert_eq!(
        receipt.recipes,
        vec![RecipeRef::from_digest(hash(b"p\x01"))]
    );
    assert_eq!(
        receipt.evidence_cut,
        EvidenceCutId::from_digest(hash(b"resolved-cut"))
    );
    assert_eq!(receipt.admitted_inputs, world.admitted.digest());
    // Copied from the manifest.
    assert_eq!(receipt.coherence, CoherenceReceiptRef(admit::coherence().0));
    assert_eq!(receipt.color_floor, EvidenceColour::Estimated);
    assert_eq!(receipt.det, Determinism::D0);
    assert!(receipt.attestations.is_empty() && receipt.linkage.is_empty());
    assert_eq!(
        (
            receipt.counts.anchors,
            receipt.counts.links,
            receipt.counts.claims,
            receipt.counts.refused
        ),
        (4, 3, 1, 0)
    );
    let us_mm = 10_001 + 10_002 + 10_003;
    assert_eq!(receipt.coverage.source_arc_mm, us_mm);
    assert_eq!(receipt.coverage.covered_mm, us_mm);
    assert_eq!(
        (
            receipt.conservation.source_mm,
            receipt.conservation.projected_mm,
            receipt.conservation.unexplained_mm,
            receipt.conservation.within_tolerance
        ),
        (us_mm, us_mm, 0, true)
    );

    let ca = project(&world, &ledger, &request("CA", LicenceLane::Open));
    assert_eq!(
        (ca.counts.anchors, ca.counts.links, ca.counts.claims),
        (2, 1, 1)
    );
    assert_eq!(ca.recipes, vec![RecipeRef::from_digest(hash(b"p\x03"))]);
    let both = project(&world, &ledger, &request("CA,US", LicenceLane::Open));
    assert_eq!(
        (both.counts.anchors, both.counts.links, both.counts.claims),
        (5, 4, 2)
    );

    // The same inputs give the same receipt (D0).
    assert_eq!(project(&world, &ledger, &req), receipt);
}

/// Test 12: a synthetic claim on a projected anchor stays out of the record
/// view; the receipt reads exactly what it reads without it.
#[test]
fn realized_filtered_from_record() {
    let world = World::new();
    let observed = claim(
        1,
        Subject::Anchor(world.anchor(10)),
        "track_count",
        EvidenceClass::Reported,
        Taint::default(),
    );
    let synthetic = claim(
        4,
        Subject::Anchor(world.anchor(11)),
        "track_count",
        EvidenceClass::Synthetic,
        Taint::default(),
    );
    let req = request("US", LicenceLane::Open);
    let with = project(&world, &ledger(vec![observed.clone(), synthetic]), &req);
    let without = project(&world, &ledger(vec![observed]), &req);
    assert_eq!(with.counts, without.counts);
    assert_eq!(with.counts.claims, 1);
    assert_eq!(with.recipes, without.recipes);
    assert_eq!(with.merkle_root, without.merkle_root);
    assert_ne!(with.twin_version, without.twin_version);
}

#[test]
fn private_read_set_refused_under_open_ceiling() {
    let world = World::new();
    let partner = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Partner(PartnerId::new(3))]),
    );
    let private = claim(
        5,
        Subject::Anchor(world.anchor(11)),
        "track_count",
        EvidenceClass::Reported,
        partner,
    );
    let ledger = ledger(vec![private]);
    let refused = world
        .projector()
        .try_project(&ledger, &request("US", LicenceLane::Open))
        .unwrap_err();
    eprintln!("open ceiling: {refused:?}");
    assert!(matches!(refused, ProjectFault::Ceiling(_)));
    assert_eq!(refused.code().raw(), 330);

    let served = project(&world, &ledger, &request("US", LicenceLane::Private));
    assert_eq!(served.taint.lane(), LicenceLane::Private);
    assert_eq!(served.counts.claims, 1);

    // The CA projection does not read the private claim and is served.
    let ca = project(&world, &ledger, &request("CA", LicenceLane::Open));
    assert_eq!(ca.taint.lane(), LicenceLane::Open);
}

#[test]
fn length_check_failure_fails_conservation() {
    let mut world = World::new();
    let req = request("US", LicenceLane::Open);
    // Arc 1's geodesic 2% over its MILES: one of three arcs over, more than 1%.
    world.geodesic.insert(1, Mm::new(10_201));
    let receipt = project(&world, &ledger(vec![]), &req);
    assert_eq!(receipt.conservation.unexplained_mm, 0);
    assert!(!receipt.conservation.within_tolerance);

    world.geodesic.remove(&2);
    assert_eq!(
        world
            .projector()
            .try_project(&ledger(vec![]), &req)
            .unwrap_err(),
        ProjectFault::MissingLength(2)
    );
}

#[test]
fn unsupported_requests_refuse() {
    let world = World::new();
    let ledger = ledger(vec![]);
    let base = request("US", LicenceLane::Open);
    let mut cases: Vec<(&str, ProjectionRequest, ProjectFault)> = Vec::new();

    let mut micro = base.clone();
    micro.level = Level::Micro;
    cases.push(("micro", micro, ProjectFault::Unsupported("level")));
    let mut parity = base.clone();
    parity.mode = ViewMode::NarnParity(world.lines.clone());
    cases.push(("parity", parity, ProjectFault::Unsupported("view mode")));
    let mut release = base.clone();
    release.selection = NetSelection::SourceRelease(world.lines.clone());
    cases.push((
        "source release",
        release,
        ProjectFault::Unsupported("selection"),
    ));
    let mut state = base.clone();
    state.region = Region("US-IA".into());
    cases.push(("subdivision", state, ProjectFault::Unsupported("region")));
    let mut hindcast = base.clone();
    hindcast.as_of = AsOf::new(
        AnchorRef::from_digest(hash(b"live-anchor")),
        UtcMillis::new(T0 + DAY),
        InformationCut::PublicHindcast {
            archive: AnchorRef::from_digest(hash(b"archive")),
            availability: AvailabilityWitnessRef::from_digest(hash(b"witness")),
        },
        None,
    );
    cases.push((
        "hindcast",
        hindcast,
        ProjectFault::Read(ReadFault::InformationCut),
    ));

    for (name, req, want) in cases {
        let got = world.projector().try_project(&ledger, &req).unwrap_err();
        eprintln!("{name}: {got:?}");
        assert_eq!(got, want, "{name}");
        let code = if matches!(want, ProjectFault::Read(_)) {
            250
        } else {
            620
        };
        assert_eq!(got.code().raw(), code, "{name}");
    }
}

/// Test 15: the receipt's `admitted_inputs` is the manifest's members with
/// their admissions and interpretations; a manifest with a member removed
/// gives a different digest that names the missing member, and A1 refuses
/// to read an input the manifest does not admit.
#[test]
fn admitted_inputs_match_manifest() {
    let world = World::new();
    let full = &world.admitted;
    let (lines, nodes) = (MemberRole::NarnLines, MemberRole::NarnNodes);
    assert_eq!(
        full.members.keys().copied().collect::<Vec<_>>(),
        vec![lines, nodes]
    );
    for (role, receipt, snapshot) in [
        (lines, &world.receipts[0], world.lines.snapshot),
        (nodes, &world.receipts[1], world.nodes.snapshot),
    ] {
        let member = full.members[&role];
        eprintln!("{role:?}: {member:?}");
        assert_eq!(member.admission, receipt.id());
        assert_eq!(member.interpretation, receipt.interpretation());
        assert_eq!(member.snapshot, Some(snapshot));
    }
    let ledger = ledger(vec![]);
    let req = request("US", LicenceLane::Open);
    let receipt = project(&world, &ledger, &req);
    assert_eq!(receipt.admitted_inputs, full.digest());

    let reduced = AdmittedInputs::from_manifest(
        &admit::manifest(&[(lines, world.admission(lines))]),
        &world.receipts,
    )
    .unwrap();
    assert_ne!(reduced.digest(), full.digest());
    assert_eq!(full.missing_from(&reduced), vec![nodes]);
    assert_eq!(reduced.missing_from(full), Vec::<MemberRole>::new());
    let projector = CarrierProjector {
        admitted: &reduced,
        ..world.projector()
    };
    assert_eq!(
        projector.try_project(&ledger, &req).unwrap_err(),
        ProjectFault::Unadmitted(nodes)
    );

    // The lines member admits a different snapshot than the carrier read.
    let other = admit::real("other-lines", SnapshotId(Sha256([9; 32])));
    let swapped = AdmittedInputs::from_manifest(
        &admit::manifest(&[(lines, other.id()), (nodes, world.admission(nodes))]),
        &[other.clone(), world.receipts[1].clone()],
    )
    .unwrap();
    assert_eq!(full.missing_from(&swapped), vec![lines]);
    let projector = CarrierProjector {
        admitted: &swapped,
        ..world.projector()
    };
    assert_eq!(
        projector.try_project(&ledger, &req).unwrap_err(),
        ProjectFault::Unadmitted(lines)
    );

    // A member whose admission receipt is not supplied.
    let both = admit::manifest(&[
        (lines, world.admission(lines)),
        (nodes, world.admission(nodes)),
    ]);
    assert_eq!(
        AdmittedInputs::from_manifest(&both, &world.receipts[..1]),
        Err(AdmittedFault::UnknownAdmission {
            role: nodes,
            admission: world.admission(nodes),
        })
    );
}

/// A revocable grant, as the service's access check would see it.
struct Grant(Cell<bool>);

impl Access for Grant {
    fn authorize(&self, _: &ProjectionRequest) -> Result<(), Denied> {
        if self.0.get() {
            Ok(())
        } else {
            Err(Denied("grant revoked"))
        }
    }
}

fn reported(world: &World, tag: u8, node: u32) -> NetClaim {
    claim(
        tag,
        Subject::Anchor(world.anchor(node)),
        "track_count",
        EvidenceClass::Reported,
        Taint::default(),
    )
}

/// Test 10: a warm hit after the grant is revoked is refused.
#[test]
fn cache_rechecks_access() {
    let world = World::new();
    let ledger = ledger(vec![reported(&world, 1, 10)]);
    let req = request("US", LicenceLane::Open);
    let grant = Grant(Cell::new(true));
    let mut cache = ProjectionCache::default();

    let cold = cache
        .project(&world.projector(), &ledger, &req, &grant)
        .unwrap();
    let warm = cache
        .project(&world.projector(), &ledger, &req, &grant)
        .unwrap();
    eprintln!("cold warm={}, then warm={}", cold.warm, warm.warm);
    assert!(!cold.warm && warm.warm);
    assert_eq!((&warm.graph, &warm.receipt), (&cold.graph, &cold.receipt));

    grant.0.set(false);
    let revoked = cache.project(&world.projector(), &ledger, &req, &grant);
    eprintln!("after revocation: {revoked:?}");
    assert_eq!(revoked, Err(CacheFault::Denied(Denied("grant revoked"))));

    // Refusal does not evict; a restored grant is served the same entry.
    grant.0.set(true);
    let restored = cache
        .project(&world.projector(), &ledger, &req, &grant)
        .unwrap();
    assert!(restored.warm);
    assert_eq!(restored.receipt, cold.receipt);
}

/// Test 11: after each change, the cache's output equals a cold rebuild and
/// is not a warm hit. The projector reads no prior, so the plan's "changed
/// prior" case is replaced by the evidence cut and staleness, the inputs
/// outside the graph and ledger.
#[test]
fn warm_equals_cold() {
    let base = World::new();
    let claims = vec![reported(&base, 1, 10)];
    let base_ledger = ledger(claims.clone());
    let req = request("US", LicenceLane::Open);
    let grant = Grant(Cell::new(true));
    let mut cache = ProjectionCache::default();
    let first = cache
        .project(&base.projector(), &base_ledger, &req, &grant)
        .unwrap();
    assert!(!first.warm);

    // Split: arc 3 (11–13) becomes arcs 3 (11–14) and 5 (14–13).
    let split = World::with_arcs(vec![
        arc(1, 10, 11, "US"),
        arc(2, 11, 12, "US"),
        arc(3, 11, 14, "US"),
        arc(5, 14, 13, "US"),
        arc(4, 12, 20, "CA"),
    ]);
    // Changed junction: arc 3 leaves node 12 instead of node 11.
    let junction = World::with_arcs(vec![
        arc(1, 10, 11, "US"),
        arc(2, 11, 12, "US"),
        arc(3, 12, 13, "US"),
        arc(4, 12, 20, "CA"),
    ]);
    // Changed rights claim: a second claim on a projected anchor.
    let mut more = claims.clone();
    more.push(reported(&base, 2, 11));
    let changed_ledger = ledger(more);

    let base_projector = base.projector();
    let cut = CarrierProjector {
        cut: EvidenceCutId::from_digest(hash(b"another-cut")),
        ..base.projector()
    };
    let stale = CarrierProjector {
        staleness: Staleness {
            oldest_input: CivilDate::new(2025, 11, 1).unwrap(),
            stale_sources: vec![(SrcId::new("SRC-NA-001").unwrap(), 30)],
        },
        ..base.projector()
    };
    // Changed macro carrier: the same meso inputs, with arc 3 a yard track in
    // the macro build only.
    let mut yard = arc(3, 11, 13, "US");
    yard.net = Some("Y".into());
    let minor = World::with_arcs(vec![
        arc(1, 10, 11, "US"),
        arc(2, 11, 12, "US"),
        yard,
        arc(4, 12, 20, "CA"),
    ]);
    let macro_changed = CarrierProjector {
        macro_carrier: &minor.macro_carrier,
        macro_arcs: &minor.macro_arcs,
        ..base.projector()
    };
    let split_projector = split.projector();
    let junction_projector = junction.projector();
    let cases: [(&str, &CarrierProjector<'_>, &Ledger); 6] = [
        ("split", &split_projector, &base_ledger),
        ("changed junction", &junction_projector, &base_ledger),
        ("changed rights claim", &base_projector, &changed_ledger),
        ("changed cut", &cut, &base_ledger),
        ("changed staleness", &stale, &base_ledger),
        ("changed macro carrier", &macro_changed, &base_ledger),
    ];
    for (name, projector, ledger) in cases {
        let served = cache.project(projector, ledger, &req, &grant).unwrap();
        let cold = projector.try_project(ledger, &req).unwrap();
        eprintln!(
            "{name}: warm={}, counts {:?}",
            served.warm, served.receipt.counts
        );
        assert!(!served.warm, "{name}: served a stale warm entry");
        assert_eq!((served.graph, served.receipt), cold, "{name}");
        assert_ne!(cold.1, first.receipt, "{name}: the change is visible");
    }

    let again = cache
        .project(&base_projector, &base_ledger, &req, &grant)
        .unwrap();
    assert!(again.warm);
    assert_eq!(again.receipt, first.receipt);
}

/// The schema's `Projector` trait serves the same projection and surfaces
/// each fault as its registered refusal.
#[test]
fn schema_projector_surfaces_registered_refusals() {
    let world = World::new();
    let book = ledger(vec![reported(&world, 1, 10)]);
    let req = request("US", LicenceLane::Open);
    let projector = world.projector();
    let typed = projector.try_project(&book, &req).unwrap();
    assert_eq!(Projector::project(&projector, &book, &req).unwrap(), typed);

    let mut micro = req.clone();
    micro.level = Level::Micro;
    let refusal = Projector::project(&projector, &book, &micro).unwrap_err();
    eprintln!("micro: RC-{} {}", refusal.code.raw(), refusal.message);
    assert_eq!(refusal.code.raw(), 620);

    let partner = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Partner(PartnerId::new(3))]),
    );
    let private = claim(
        5,
        Subject::Anchor(world.anchor(11)),
        "track_count",
        EvidenceClass::Reported,
        partner,
    );
    let refusal = Projector::project(&projector, &ledger(vec![private]), &req).unwrap_err();
    eprintln!(
        "private read: RC-{} {}",
        refusal.code.raw(),
        refusal.message
    );
    assert_eq!(refusal.code.raw(), 330);
}

macro_rules! fixture {
    ($src:literal, $file:literal) => {
        include_bytes!(concat!("../../../fixtures/ingest/", $src, "/1.0/", $file))
    };
}

/// The committed BD-0032.2 fixture rows (SRC-NA-001/002 1.0).
fn lines_table() -> CanonicalTable<NarnArc> {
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
fn resolving(lines: CanonicalTable<NarnArc>) -> CanonicalTable<NarnArc> {
    CanonicalTable::new(
        lines
            .rows
            .into_iter()
            .filter(|a| a.arc != 328175 && a.arc != 315770)
            .collect(),
    )
}

/// The one raw artifact the NARN lines capture is read from, as source
/// claims name it.
fn narn_artifact() -> SourceArtifactRef {
    SourceArtifactRef::from_digest(hash(b"SRC-NA-001 page-1.json"))
}

/// A NARN release set over the fixture rows, admitted by the manifest its
/// coherence receipt names. A publisher bundle naming both snapshots makes it
/// Coherent; without one it is StructuralOnly.
struct NarnSet {
    lines: ReleaseId,
    nodes: ReleaseId,
    narn: NarnCarrier,
    admitted: AdmittedInputs,
}

impl NarnSet {
    fn new(lines_rows: CanonicalTable<NarnArc>, bundled: bool) -> Self {
        let nodes_rows = nodes_table();
        let (lines, nodes) = (release("SRC-NA-001", 1), release("SRC-NA-002", 2));
        let receipts = vec![
            admit::real("narn-lines", lines.snapshot),
            admit::real("narn-nodes", nodes.snapshot),
        ];
        let bundle = PublisherBundle {
            evidence: SnapshotId(Sha256([7; 32])),
            names: BTreeSet::from([lines.snapshot, nodes.snapshot]),
        };
        let receipt = narn_set::receipt(
            &Capture {
                admission: receipts[0].id(),
                snapshot: lines.snapshot,
                retrieved_at: UtcMillis::new(T0),
                data_last_edit: UtcMillis::new(T0 - DAY),
                table: &lines_rows,
            },
            &Capture {
                admission: receipts[1].id(),
                snapshot: nodes.snapshot,
                retrieved_at: UtcMillis::new(T0),
                data_last_edit: UtcMillis::new(T0 - 2 * DAY),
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
        }
    }

    fn projector(&self) -> CarrierProjector<'_> {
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

    fn view(&self, ledger: &Ledger, at: i64) -> Result<DatedTraversal, TraversalFault> {
        view(&self.narn, &self.admitted, ledger, at)
    }
}

fn view(
    narn: &NarnCarrier,
    admitted: &AdmittedInputs,
    ledger: &Ledger,
    at: i64,
) -> Result<DatedTraversal, TraversalFault> {
    let req = request("US", LicenceLane::Open);
    traversal::dated(
        narn,
        admitted,
        ledger,
        &req.as_of,
        UtcMillis::new(at),
        &BTreeSet::from([narn_artifact()]),
        &FixtureEvidence::new(),
    )
}

/// Turn evidence for `turn`, dated by `basis`, with the given lineage.
fn turn_claim(
    tag: u8,
    turn: Turn,
    (window, basis): (ValidWindow, InstrumentRef),
    parents: Vec<ClaimId>,
    sources: Vec<SourceArtifactRef>,
) -> NetClaim {
    let mut c = claim(
        tag,
        Subject::Anchor(turn.at),
        TURN,
        EvidenceClass::Reported,
        Taint::default(),
    );
    c.value = ClaimValue::Exact(turn.value());
    c.time.valid = ValidSpan {
        window,
        start_basis: ValidBasis::Instrument(basis),
        end_basis: ValidBasis::Instrument(basis),
    };
    c.provenance = Provenance::new(
        parents,
        sources,
        Some(RecipeRef::from_digest(hash(&[b'p', tag]))),
        EvidenceCutId::from_digest(hash(b"cut-1")),
        ReadSetRef::from_digest(hash(b"used-1")),
        ReadSetRef::from_digest(hash(b"access-1")),
        vec![],
    );
    c
}

/// Test 7 (`coherence_copied_structural_only`): the projection receipt names
/// the set's `StructuralOnly` coherence receipt, and a turn that rests on the
/// unverified line–node join stays unresolved, never traversable. Only
/// independent turn evidence decides it, by its own dated window.
#[test]
fn coherence_copied_structural_only() {
    let set = NarnSet::new(resolving(lines_table()), false);
    assert_eq!(set.narn.coherence, Coherence::StructuralOnly);
    let (_, receipt) = set
        .projector()
        .try_project(&ledger(vec![]), &request("US", LicenceLane::Open))
        .unwrap();
    assert_eq!(receipt.coherence, set.narn.coherence_ref);

    // A shared node preserves incidence only.
    let bare = set.view(&ledger(vec![]), T0 + DAY).unwrap();
    assert_eq!(bare.coherence, set.narn.coherence_ref);
    assert_eq!(bare.verdict, Traversal::NeedsIndependentSupport);
    eprintln!("candidate turns: {}", bare.turns.len());
    assert!(!bare.turns.is_empty());
    assert!(
        bare.turns
            .values()
            .all(|s| *s == Traversability::Unresolved(Gap::NoTurnEvidence))
    );
    let turn = *bare.turns.keys().next().unwrap();

    // In service from T0 to T0 + 10 days; a removal at an uncertain instant
    // between T0 + 1 and T0 + 5 days.
    let exact = |days: i64| TimeBound::Exact(UtcMillis::new(T0 + days * DAY));
    let service = ValidWindow::new(exact(0), exact(10)).unwrap();
    let removal = ValidWindow::new(
        exact(0),
        TimeBound::Between {
            not_before: UtcMillis::new(T0 + DAY),
            not_after: UtcMillis::new(T0 + 5 * DAY),
        },
    )
    .unwrap();
    let chart = InstrumentRef::new(hash(b"track chart, in service ten days"));
    let notice = InstrumentRef::new(hash(b"removal notice, date uncertain"));
    let established = |w: ValidWindow| InstrumentEvidence {
        operative: true,
        start: Some(w.start()),
        end: Some(w.end()),
    };
    let instruments = BTreeMap::from([
        (chart, established(service)),
        (notice, established(removal)),
    ]);
    let book = |claims: Vec<NetClaim>| {
        let lags = BTreeMap::new();
        let mut book = Ledger::empty(hash(b"ledger-genesis"));
        book.admit(
            claims,
            Evidence {
                instruments: &instruments,
                lags: &lags,
            },
        )
        .unwrap();
        book
    };
    let at = |book: &Ledger, t: i64| set.view(book, t).unwrap().turns[&turn];
    let scan = SourceArtifactRef::from_digest(hash(b"track chart scan"));

    // Read off the NARN pair itself, or copied from such a claim: the join.
    let derived = turn_claim(40, turn, (service, chart), vec![], vec![narn_artifact()]);
    let copied = turn_claim(41, turn, (service, chart), vec![derived.id], vec![scan]);
    let on_join = book(vec![derived.clone(), copied]);
    assert_eq!(
        at(&on_join, T0 + DAY),
        Traversability::Unresolved(Gap::UnverifiedJoin)
    );

    // An independent chart decides it by its window; the present but
    // unavailable turn stays in the view.
    let charted = turn_claim(42, turn, (service, chart), vec![], vec![scan]);
    let both = book(vec![derived.clone(), charted]);
    assert_eq!(at(&both, T0 + DAY), Traversability::Traversable);
    assert_eq!(at(&both, T0 + 20 * DAY), Traversability::Unavailable);

    // Inside the uncertain removal the alternatives disagree.
    let removed = book(vec![turn_claim(
        43,
        turn,
        (removal, notice),
        vec![],
        vec![scan],
    )]);
    assert_eq!(at(&removed, T0 + DAY / 2), Traversability::Traversable);
    assert_eq!(
        at(&removed, T0 + 3 * DAY),
        Traversability::Unresolved(Gap::Lifecycle)
    );
    assert_eq!(at(&removed, T0 + 6 * DAY), Traversability::Unavailable);

    // Control: a Coherent set verifies the join, so the NARN-derived claim is
    // usable. The carrier, and so the turn, is the same.
    let coherent = NarnSet::new(resolving(lines_table()), true);
    assert!(matches!(
        coherent.narn.coherence,
        Coherence::Coherent { .. }
    ));
    let derived_only = book(vec![derived]);
    assert_eq!(
        coherent.view(&derived_only, T0 + DAY).unwrap().turns[&turn],
        Traversability::Traversable
    );

    // The carrier must be the one the admitted manifest names, and a Mixed
    // set gives no view.
    assert_eq!(
        view(&set.narn, &coherent.admitted, &derived_only, T0 + DAY),
        Err(TraversalFault::CoherenceMismatch)
    );
    let mixed = NarnSet::new(lines_table(), false);
    assert!(matches!(mixed.narn.coherence, Coherence::Mixed { .. }));
    assert_eq!(
        mixed.view(&ledger(vec![]), T0 + DAY),
        Err(TraversalFault::Excluded)
    );
}

/// Meso serves the full carrier, and macro the carrier over the main lines and
/// major industrial leads (plan §12.6 A9; B1 A-002). A yard track leaving a
/// main line makes a meso junction there; the macro link runs through it.
#[test]
fn macro_contracts_minor_track() {
    let mut yard = arc(3, 11, 13, "US");
    yard.net = Some("Y".into());
    let world = World::with_arcs(vec![
        arc(1, 10, 11, "US"),
        arc(2, 11, 12, "US"),
        yard,
        arc(4, 12, 20, "CA"),
    ]);
    let on_junction = claim(
        1,
        Subject::Anchor(world.anchor(11)),
        "track_count",
        EvidenceClass::Reported,
        Taint::default(),
    );
    let ledger = ledger(vec![on_junction]);
    let macro_req = request("US", LicenceLane::Open);
    let mut meso_req = macro_req.clone();
    meso_req.level = Level::Meso;
    let projector = world.projector();
    let (meso, meso_receipt) = projector.try_project(&ledger, &meso_req).unwrap();
    let (main, macro_receipt) = projector.try_project(&ledger, &macro_req).unwrap();
    eprintln!(
        "meso {} edges, macro {} edges",
        meso.edges().len(),
        main.edges().len()
    );

    assert_eq!(meso.level(), Level::Meso);
    assert_eq!(main.level(), Level::Macro);
    assert_eq!(meso.edges().len(), 3, "links 1, 2 and the yard track 3");
    let mut ends = vec![world.anchor(10), world.anchor(12)];
    ends.sort();
    assert_eq!(main.anchors(), ends.as_slice(), "node 11 has main degree 2");
    assert_eq!(main.edges().len(), 1);
    let link = world
        .macro_carrier
        .links
        .iter()
        .find(|l| l.id == main.edges()[0].0)
        .unwrap();
    let mut keys: Vec<u32> = link.arcs.iter().map(|(k, _)| *k).collect();
    keys.sort();
    assert_eq!(keys, [1, 2]);
    // A macro anchor is the meso anchor of the same node.
    assert!(ends.iter().all(|a| meso.anchors().binary_search(a).is_ok()));

    // The junction's claim is on the meso graph only.
    assert_eq!(meso_receipt.counts.claims, 1);
    assert_eq!(macro_receipt.counts.claims, 0);
    // Coverage is over each level's own arcs.
    let mm = |keys: &[u64]| keys.iter().map(|k| 10_000 + k).sum::<u64>();
    assert_eq!(meso_receipt.coverage.source_arc_mm, mm(&[1, 2, 3]));
    assert_eq!(macro_receipt.coverage.source_arc_mm, mm(&[1, 2]));
    assert!(meso_receipt.conservation.within_tolerance);
    assert!(macro_receipt.conservation.within_tolerance);
    assert_ne!(meso_receipt.merkle_root, macro_receipt.merkle_root);
}

/// `NetSelection::ValidAt`: the record view keeps the claims whose window
/// holds at the caller's resolved instant and leaves out the inactive ones.
/// An unresolved one is withheld and counted refused. A request whose
/// instant the caller did not resolve is refused, and a dated projection is
/// never served warm.
#[test]
fn valid_at_record_view() {
    let world = World::new();
    let exact = |days: i64| TimeBound::Exact(UtcMillis::new(T0 + days * DAY));
    let service = ValidWindow::new(exact(0), exact(10)).unwrap();
    let removal = ValidWindow::new(
        exact(0),
        TimeBound::Between {
            not_before: UtcMillis::new(T0 + DAY),
            not_after: UtcMillis::new(T0 + 5 * DAY),
        },
    )
    .unwrap();
    let chart = InstrumentRef::new(hash(b"track chart, in service ten days"));
    let notice = InstrumentRef::new(hash(b"removal notice, date uncertain"));
    let dated = |tag: u8, node: u32, (window, basis): (ValidWindow, InstrumentRef)| {
        let mut c = claim(
            tag,
            Subject::Anchor(world.anchor(node)),
            "track_count",
            EvidenceClass::Reported,
            Taint::default(),
        );
        c.time.valid = ValidSpan {
            window,
            start_basis: ValidBasis::Instrument(basis),
            end_basis: ValidBasis::Instrument(basis),
        };
        c
    };
    let established = |w: ValidWindow| InstrumentEvidence {
        operative: true,
        start: Some(w.start()),
        end: Some(w.end()),
    };
    let instruments = BTreeMap::from([
        (chart, established(service)),
        (notice, established(removal)),
    ]);
    let lags = BTreeMap::new();
    let mut book = Ledger::empty(hash(b"ledger-genesis"));
    // Node 12's claim is undated: an `Open` end supplies no authority.
    let undated = claim(
        3,
        Subject::Anchor(world.anchor(12)),
        "track_count",
        EvidenceClass::Reported,
        Taint::default(),
    );
    book.admit(
        vec![
            dated(1, 10, (service, chart)),
            dated(2, 11, (removal, notice)),
            undated,
        ],
        Evidence {
            instruments: &instruments,
            lags: &lags,
        },
    )
    .unwrap();

    let civil = |hour: u8| {
        CivilInstant::new(
            LocalDateTime::new(
                CivilDate::new(2026, 6, 15).unwrap(),
                LocalTime::new(hour, 0, 0, 0).unwrap(),
            ),
            ZoneRulesId::new("America/Chicago").unwrap(),
            hash(b"tzdata-2026a"),
            LocalTimeEvidence::None,
        )
    };
    let instant = civil(10);
    let mut req = request("US", LicenceLane::Open);
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    let evidence = FixtureEvidence::new();
    let resolved = |t: i64| CarrierProjector {
        valid_at: Some(ValidAtInputs {
            instant: &instant,
            at: UtcMillis::new(t),
            evidence: &evidence,
        }),
        ..world.projector()
    };
    let counts = |t: i64| {
        let receipt = resolved(t).try_project(&book, &req).unwrap().1;
        eprintln!("t = T0 + {} ms: {:?}", t - T0, receipt.counts);
        (receipt.counts.claims, receipt.counts.refused)
    };
    // Both dated claims hold before the uncertain removal.
    assert_eq!(counts(T0 + DAY / 2), (2, 1));
    // Inside it, the removed track's membership is unresolved.
    assert_eq!(counts(T0 + 3 * DAY), (1, 2));
    // After both windows, only the undated claim is left, still refused.
    assert_eq!(counts(T0 + 20 * DAY), (0, 1));
    // AsKnown reads all three.
    let known = request("US", LicenceLane::Open);
    let (_, all) = resolved(T0).try_project(&book, &known).unwrap();
    assert_eq!((all.counts.claims, all.counts.refused), (3, 0));

    // No resolution, or a resolution of another instant, is refused.
    assert_eq!(
        world.projector().try_project(&book, &req).unwrap_err(),
        ProjectFault::UnresolvedInstant
    );
    let other = civil(11);
    let mismatched = CarrierProjector {
        valid_at: Some(ValidAtInputs {
            instant: &other,
            at: UtcMillis::new(T0),
            evidence: &evidence,
        }),
        ..world.projector()
    };
    let refusal = Projector::project(&mismatched, &book, &req).unwrap_err();
    assert_eq!(refusal.code.raw(), 543);

    // The cache projects a dated request cold every time.
    let grant = Grant(Cell::new(true));
    let mut cache = ProjectionCache::default();
    let projector = resolved(T0 + DAY / 2);
    for _ in 0..2 {
        let served = cache.project(&projector, &book, &req, &grant).unwrap();
        assert!(!served.warm);
    }
}

//! BD-0036 scope 4, first slice: the macro record projection over a small
//! hand-built carrier, and test 12 (`realized_filtered_from_record`).
//!
//! The carrier: US arcs 1 (10–11), 2 (11–12) and 3 (11–13), and CA arc 4
//! (12–20). Node 12 is an international boundary, so it stays an anchor and
//! the four arcs give four links.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{
    Additivity, AggregateRef, AsOf, ClaimValue, EvidenceClass, EvidenceColour, IdentificationRef,
    InformationCut, KnowledgeState, MeasureRef, PeriodRef, PopulationRef, Provenance, ReadSetRef,
    RecipeRef, SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, PartnerId, PrivateScope, SrcId, Taint},
    quantity::Mm,
    time::{AvailabilityWitnessRef, CivilDate, UtcMillis, witness::RecordStamp},
};
use frr_net::{
    carrier::{self, Carrier, SourceArc, SourceNode},
    ledger::{LedgerStore, ReadFault},
    project::{CarrierProjector, ProjectFault, Projector},
    schema::{
        Admissibility, AnchorId, AttrKey, AttrSet, CoherenceReceiptRef, Determinism, FirstKnown,
        InputManifestRef, Ledger, Level, NetClaim, NetClaimSpec, NetSelection, NetTime, NetValue,
        ProjectionReceipt, ProjectionRequest, Region, ReleaseId, Staleness, Subject,
        TopologyLineage, ValidBasis, ValidSpan, ViewMode,
    },
    valid_time::Evidence,
};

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
    geodesic: BTreeMap<u32, Mm>,
}

impl World {
    fn new() -> Self {
        let (lines, nodes) = (release("SRC-NA-001", 1), release("SRC-NA-002", 2));
        let arcs = vec![
            arc(1, 10, 11, "US"),
            arc(2, 11, 12, "US"),
            arc(3, 11, 13, "US"),
            arc(4, 12, 20, "CA"),
        ];
        let border = SourceNode {
            key: 12,
            country: "US".into(),
            international: true,
        };
        let carrier = carrier::build(LicenceLane::Open, &lines, &nodes, &arcs, &[border]).unwrap();
        let geodesic = arcs.iter().map(|a| (a.key, a.length)).collect();
        Self {
            lines,
            nodes,
            arcs,
            carrier,
            geodesic,
        }
    }

    fn anchor(&self, node: u32) -> AnchorId {
        self.carrier.anchors[&node].0
    }

    fn projector(&self) -> CarrierProjector<'_> {
        CarrierProjector {
            carrier: &self.carrier,
            arcs: &self.arcs,
            geodesic: &self.geodesic,
            lines: &self.lines,
            nodes: &self.nodes,
            coherence: CoherenceReceiptRef(hash(b"coherence")),
            admitted: InputManifestRef(hash(b"manifest")),
            cut: EvidenceCutId::from_digest(hash(b"resolved-cut")),
            carrier_taint: Taint::default(),
            staleness: Staleness {
                oldest_input: CivilDate::new(2025, 12, 1).unwrap(),
                stale_sources: vec![],
            },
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
    let (graph, receipt) = world.projector().project(ledger, req).unwrap();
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
    let (graph, receipt) = world.projector().project(&ledger, &req).unwrap();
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
    assert_eq!(receipt.admitted_inputs, InputManifestRef(hash(b"manifest")));
    assert_eq!(receipt.coherence, CoherenceReceiptRef(hash(b"coherence")));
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
        .project(&ledger, &request("US", LicenceLane::Open))
        .unwrap_err();
    eprintln!("open ceiling: {refused:?}");
    assert!(matches!(refused, ProjectFault::Ceiling(_)));
    assert_eq!(refused.code().map(|c| c.raw()), Some(330));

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
            .project(&ledger(vec![]), &req)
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

    let mut meso = base.clone();
    meso.level = Level::Meso;
    cases.push(("meso", meso, ProjectFault::Unsupported("level")));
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
        let got = world.projector().project(&ledger, &req).unwrap_err();
        eprintln!("{name}: {got:?}");
        assert_eq!(got, want, "{name}");
        assert_eq!(got.code(), None, "{name}");
    }
}

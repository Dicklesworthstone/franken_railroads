//! BD-0327 (`frr-ur0.15`) comprehensive schema contract test suite covering
//! Cases 1–13 and 15 (Case 14 lives in `crates/frr-net/tests/reexport.rs`, and
//! compile-fail probes for Cases 4, 6, 8, 9 live in `src/lib.rs` doctests).

use std::any::type_name;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::Path;
use std::process::Command;

use frr_claim::{
    Additivity, AggregateRef, AsOf, AttestationRef, ClaimValue, EvidenceClass, EvidenceColour,
    IdentificationRef, InformationCut, KnowledgeState, MeasureRef, MethodCardId, PeriodRef,
    PopulationRef, Provenance, ReadSetRef, RecipeRef, SpatialSupport, Support, TimeBound,
    ValidWindow,
};
use frr_core::{
    ContentHash,
    crs::{GeoPoint, HorizontalFrame, LinearReferenceValue},
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    key::{AssetId, CapitalProjectRef, InterchangeId, PartyId, Sha256, SnapshotId},
    lane::{AttributionId, LicenceLane, SrcId, Taint},
    quantity::Mm,
    refusal::RefusalCode,
    time::{
        CivilDate, CivilInstant, LocalDateTime, LocalTime, LocalTimeEvidence, UtcMillis,
        calendar::ZoneRulesId, witness::RecordStamp,
    },
};
use frr_net_schema::{
    Admissibility, AggSupport, AnchorId, AnchorKind, AttrKey, AttrSet, AuthorityRegime,
    BlockProtection, BorderCrossing, BorderCrossingId, BorderKind, CarrierCoverage, ChangeKind,
    CoherenceReceiptRef, ConservationReport, ControlState, CorrelatedError, Counts, Determinism,
    Dim, EndpointBasis, Enforcement, ExclusionReason, FacilityId, FirstKnown, Footprint,
    GeometryVersionId, Graph, GroupRollup, HandoffStatus, HoldoutId, IdContract, InfraSpec,
    InputManifestRef, InstrumentRef, Interchange, InterchangeKind, InterlockingSchema, Interval,
    Jurisdiction, Known, LagAssurance, LagBound, LagBoundId, Ledger, LegalEntityRef, Level,
    LineageEvent, LineageEvidence, LineageKind, Link, LinkBirthKey, LinkId, LinkIdRegistry,
    LinkShape, LinkVersionRef, LinkageDenominators, LinkedObject, Lrs, LrsCalibration,
    LrsFitReport, LrsId, MarkAlias, MatchQuality, Measure, MpEquation, MpUnit, NativeKey, NetClaim,
    NetClaimSpec, NetClass, NetObjectId, NetObjectVersion, NetSelection, NetTime, NetValue,
    ObsWitness, OperatingStatus, Orientation, OverlaidProjection, Party, PartyRelation, PointRef,
    Polyline, PrecisionAudit, ProfileDigest, ProfileSupport, ProjectionReceipt, ProjectionRequest,
    ProposalKey, ProposedEnd, ProposedRight, ProposedSpan, ProposedUnit, PtcEvidence, RailProfile,
    Realized, Region, ReleaseId, ReportingMark, Restriction, Right, RightId, RightKind, Role,
    RoleSet, SchemaError, ScopedRuleReceiptRef, Side, SidingKey, SignalPresentation,
    SourceContractRef, SourceKey, SourceMeasureRange, SpanRef, SpanSet, SpanSetBasis, SpecHash,
    Staleness, Step, StructureInterval, StructureIntervalRef, StructureKind, Subject, Timed,
    TopologyLineage, TrScope, TrackSlot, Tri, TwinVersion, UnitKind, ValidBasis, ValidSpan,
    VerticalDatum, ViewMode, YearMonth, checked_mm_diff, validate_datum_join,
};

fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}

fn sha(label: &[u8]) -> Sha256 {
    Sha256(*hash(label).as_bytes())
}

fn snap(label: &[u8]) -> SnapshotId {
    SnapshotId(sha(label))
}

fn claim_id(label: &[u8]) -> ClaimId {
    ClaimId::from_digest(hash(label))
}

fn party(n: u64) -> PartyId {
    PartyId::from_bytes(&n.to_be_bytes()).unwrap()
}

fn interchange_id(n: u32) -> InterchangeId {
    InterchangeId::from_bytes(&n.to_be_bytes()).unwrap()
}

fn asset_id(n: u64) -> AssetId {
    AssetId::from_bytes(&n.to_be_bytes()).unwrap()
}

fn cap_project(label: &[u8]) -> CapitalProjectRef {
    CapitalProjectRef::from_bytes(hash(label).as_bytes()).unwrap()
}

fn sample_release(tag: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(format!("SRC-US-{:03}", 1 + u16::from(tag))).unwrap(),
        snapshot: snap(&[b'r', tag]),
        published: Some(CivilDate::new(2026, 3, 1 + (tag % 20)).unwrap()),
        data_edit: Some(UtcMillis::new(1_770_000_000_000 + i64::from(tag) * 1_000)),
    }
}

fn sample_valid_window(offset: i64) -> ValidWindow {
    ValidWindow::new(
        TimeBound::Exact(UtcMillis::new(1_700_000_000_000 + offset)),
        TimeBound::NotAfter(UtcMillis::new(1_760_000_000_000 + offset)),
    )
    .unwrap()
}

fn sample_obs(tag: u8) -> ObsWitness {
    ObsWitness {
        window: Interval::new(
            UtcMillis::new(1_700_000_000_000 + i64::from(tag) * 100),
            UtcMillis::new(1_700_000_050_000 + i64::from(tag) * 100),
        )
        .unwrap(),
        claim: claim_id(&[b'o', tag]),
        contract: SourceContractRef::new(hash(&[b'c', tag])),
    }
}

fn sample_net_time(tag: u8) -> NetTime {
    let start_basis = match tag % 4 {
        0 => ValidBasis::Instrument(InstrumentRef::new(hash(&[b'i', tag]))),
        1 => ValidBasis::LagBounded {
            old: sample_obs(tag),
            new: sample_obs(tag.wrapping_add(1)),
            lag: LagBoundId::new(hash(&[b'l', tag])),
        },
        2 => ValidBasis::AssertedCurrent {
            new: sample_obs(tag),
        },
        _ => ValidBasis::Unknown,
    };
    NetTime {
        valid: ValidSpan {
            window: sample_valid_window(i64::from(tag) * 1_000),
            start_basis,
            end_basis: ValidBasis::Unknown,
        },
        first_known: FirstKnown {
            last_without: (tag % 2 == 1).then(|| sample_release(tag)),
            first_with: sample_release(tag.wrapping_add(1)),
            retrieved_at: UtcMillis::new(1_772_000_000_000 + i64::from(tag)),
            reconstructed: tag.is_multiple_of(2),
        },
        published: Some(CivilDate::new(2026, 4, 15).unwrap()),
        recorded: RecordStamp::from_bytes(&{
            let mut buf = [0u8; 40];
            buf[..8]
                .copy_from_slice(&UtcMillis::new(1_773_000_000_000 + i64::from(tag)).to_bytes());
            buf[8..40].copy_from_slice(&AnchorRef::from_digest(hash(&[b'a', tag])).to_bytes());
            buf
        })
        .unwrap(),
    }
}

fn sample_link_id(seed: u64) -> LinkId {
    let mut reg = LinkIdRegistry::default();
    let bk = LinkBirthKey::generated(
        snap(b"bd0327-fixture-release"),
        AnchorId::new(u128::from(seed) + 1),
        AnchorId::new(u128::from(seed) + 2),
        seed,
        Mm::ZERO,
        Mm::new(1_000),
    )
    .unwrap();
    reg.mint(&bk).unwrap()
}

fn sample_span(seed: u64) -> SpanRef {
    let link = LinkVersionRef {
        link: sample_link_id(seed),
        geometry_version: GeometryVersionId::new(hash(&seed.to_be_bytes())),
    };
    SpanRef::linear(link, Mm::new(100), Mm::new(900), TrackSlot::Main(1)).unwrap()
}

fn sample_point(seed: u64) -> PointRef {
    let link = LinkVersionRef {
        link: sample_link_id(seed),
        geometry_version: GeometryVersionId::new(hash(&seed.to_be_bytes())),
    };
    PointRef::new(
        link,
        Measure::Linear { s: Mm::new(250) },
        TrackSlot::Main(1),
        Some(Side::Left),
    )
    .unwrap()
}

fn sample_polyline() -> Polyline {
    let p0 = GeoPoint::new(
        -930_000_000,
        415_000_000,
        HorizontalFrame::Nad83_2011,
        None,
        None,
    )
    .unwrap();
    let p1 = GeoPoint::new(
        -929_500_000,
        415_200_000,
        HorizontalFrame::Nad83_2011,
        None,
        None,
    )
    .unwrap();
    Polyline::new(vec![p0, p1]).unwrap()
}

fn sample_net_claim(tag: u8, subject: Subject) -> NetClaim {
    NetClaim::from_computed(NetClaimSpec {
        id: claim_id(&[b'n', tag]),
        subject,
        attr: AttrKey::new(format!("attr_{tag}")).unwrap(),
        value: ClaimValue::Exact(NetValue::Mm(12_500 + u64::from(tag))),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(hash(&[b's', tag]))),
            PeriodRef::from_digest(hash(b"period-2026")),
            PopulationRef::from_digest(hash(b"pop-na")),
        ),
        additivity: Additivity::Extensive {
            measure: MeasureRef::from_digest(hash(b"length-mm")),
        },
        evidence: EvidenceClass::Reported,
        color: EvidenceColour::Estimated,
        state: KnowledgeState::Identified(IdentificationRef::from_digest(hash(b"id-1"))),
        taint: Taint::new(
            BTreeSet::from([AttributionId::new(hash(b"narn-attrib"))]),
            false,
            BTreeSet::new(),
        ),
        admissibility: Admissibility::Admitted(LicenceLane::Open),
        time: sample_net_time(tag),
        provenance: Provenance::new(
            vec![],
            vec![],
            Some(RecipeRef::from_digest(hash(&[b'p', tag]))),
            EvidenceCutId::from_digest(hash(b"cut-1")),
            ReadSetRef::from_digest(hash(b"used-1")),
            ReadSetRef::from_digest(hash(b"access-1")),
            vec![],
        ),
        supersedes: (tag > 0).then(|| claim_id(&[b'n', tag - 1])),
    })
}

fn sample_rail_profile(datum: VerticalDatum, tag: u8) -> RailProfile {
    let span = sample_span(u64::from(tag) + 10);
    let si = StructureInterval {
        key: StructureIntervalRef::new(
            span,
            Measure::Linear { s: Mm::new(300) },
            Measure::Linear { s: Mm::new(500) },
        )
        .unwrap(),
        kind: StructureKind::Bridge,
        asset: Some(asset_id(77)),
        evidence: vec![claim_id(b"ntad-bridge")],
        constraint: Some(hash(b"deck-elev")),
    };
    RailProfile {
        span,
        valid: sample_valid_window(0),
        datum,
        support: vec![
            Step::new(
                Measure::Linear { s: Mm::new(100) },
                Measure::Linear { s: Mm::new(300) },
                ProfileSupport::AtGrade {
                    alignment_tol_mm: 500,
                },
            )
            .unwrap(),
            Step::new(
                Measure::Linear { s: Mm::new(300) },
                Measure::Linear { s: Mm::new(500) },
                ProfileSupport::Structure(Box::new(si)),
            )
            .unwrap(),
            Step::new(
                Measure::Linear { s: Mm::new(500) },
                Measure::Linear { s: Mm::new(900) },
                ProfileSupport::Unsupported {
                    reason: "unconstrained-bridge".into(),
                },
            )
            .unwrap(),
        ],
        method: MethodCardId::from_digest(hash(b"3dep-bridge-v1")),
        smoothing_m: 100,
        error: CorrelatedError {
            sd_mm: 150,
            correlation_length_m: 50,
        },
        elevations: hash(b"elev-rows"),
        grade: hash(b"grade-func"),
        inputs: vec![snap(b"dem-1"), snap(b"geom-1")],
    }
}

fn sample_control_state() -> ControlState {
    let w = sample_valid_window(0);
    ControlState {
        authority: Dim {
            value: Known::Known(AuthorityRegime::TrackWarrant),
            status: OperatingStatus::InService,
            evidence: vec![claim_id(b"auth-ev")],
            valid: w,
        },
        protection: Dim {
            value: Known::Known(BlockProtection::Automatic),
            status: OperatingStatus::Degraded {
                instrument: Some(ScopedRuleReceiptRef::new(sha(b"cror-507"))),
            },
            evidence: vec![claim_id(b"prot-ev")],
            valid: w,
        },
        signals: Dim {
            value: Known::Known(SignalPresentation::WaysideAndCab),
            status: OperatingStatus::InService,
            evidence: vec![],
            valid: w,
        },
        interlocking: Dim {
            value: Known::Unknown,
            status: OperatingStatus::Unknown,
            evidence: vec![],
            valid: w,
        },
        enforcement: Dim {
            value: Known::Known(Enforcement {
                ptc: PtcEvidence {
                    installed: Tri::Yes,
                    operational: Tri::Yes,
                    approved_for: Some(ScopedRuleReceiptRef::new(sha(b"ptc-approved"))),
                },
                cab_ats_atc: Tri::No,
            }),
            status: OperatingStatus::InService,
            evidence: vec![claim_id(b"ptc-ev")],
            valid: w,
        },
    }
}

fn sample_projection_receipt(lineage: TopologyLineage) -> ProjectionReceipt {
    let sk = SourceKey {
        release: sample_release(1),
        key: NativeKey::FraArc(42_001),
    };
    let mut by_parent = BTreeMap::new();
    by_parent.insert(SrcId::new("SRC-US-001").unwrap(), (900_000, 1_000_000));
    ProjectionReceipt {
        request: sha(b"req"),
        twin_version: TwinVersion {
            seq: 7,
            root: hash(b"twin-root-7"),
        },
        snapshots: vec![snap(b"snap-a"), snap(b"snap-b")],
        recipes: vec![RecipeRef::from_digest(hash(b"recipe-a1"))],
        evidence_cut: EvidenceCutId::from_digest(hash(b"cut-1")),
        admitted_inputs: InputManifestRef::new(hash(b"inputs-1")),
        attestations: vec![AttestationRef::from_digest(hash(b"att-1"))],
        merkle_root: sha(b"merkle-1"),
        taint: Taint::new(BTreeSet::new(), false, BTreeSet::new()),
        color_floor: EvidenceColour::Estimated,
        staleness: Staleness {
            oldest_input: CivilDate::new(2025, 11, 1).unwrap(),
            stale_sources: vec![(SrcId::new("SRC-US-002").unwrap(), 14)],
        },
        counts: Counts {
            anchors: 120,
            links: 118,
            claims: 440,
            refused: 2,
        },
        coverage: CarrierCoverage {
            source_arc_mm: 1_000_000,
            covered_mm: 980_000,
            uncovered: vec![(
                sk.clone(),
                SourceMeasureRange::new(Mm::new(980_000), Mm::new(1_000_000)).unwrap(),
            )],
            overlaps: vec![(
                sk,
                SourceMeasureRange::new(Mm::new(0), Mm::new(10_000)).unwrap(),
                2,
            )],
            by_parent,
            routed_mm: 950_000,
            closed_components: 1,
            self_loops: 1,
            parallel_pairs: 2,
        },
        conservation: ConservationReport {
            source_mm: 1_000_000,
            projected_mm: 980_000,
            unexplained_mm: 0,
            within_tolerance: true,
        },
        det: Determinism::D0,
        linkage: vec![LinkageDenominators {
            object: LinkedObject::Crossing,
            enumerated: 100,
            eligible: 92,
            uniquely_linked: 88,
            ambiguous: 2,
            unmatched: 2,
            excluded: vec![
                (ExclusionReason::Closed, 5),
                (ExclusionReason::NoGeometry, 3),
            ],
            precision: Some(PrecisionAudit {
                manifest: HoldoutId::new(hash(b"holdout-x")),
                reference: SrcId::new("SRC-US-003").unwrap(),
                drawn: 30,
                correct: 29,
                wrong_link: 1,
                wrong_track: 0,
                unresolved: 0,
            }),
        }],
        topology_lineage: lineage,
        coherence: CoherenceReceiptRef::new(hash(b"coherent-v1")),
    }
}

/// Canonical digest table used for Case 2 (`canonical_bytes_cross_isa`) and
/// verified against `fixtures/net_schema/canonical_digests.json`.
fn compute_golden_digests() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let link_id = sample_link_id(1);
    let rel = sample_release(1);
    let link = Link {
        id: link_id,
        contract: IdContract::InternalOnly,
        level: Level::Meso,
        lane: LicenceLane::Open,
        shape: LinkShape::Open {
            from: AnchorId::new(1),
            to: AnchorId::new(2),
        },
        geom: sample_polyline(),
        length: Mm::new(4_200_000),
        footprints: vec![
            Footprint::new(
                SourceKey {
                    release: rel.clone(),
                    key: NativeKey::FraArc(9001),
                },
                SourceMeasureRange::new(Mm::ZERO, Mm::new(4_200_000)).unwrap(),
                Mm::ZERO,
                Mm::new(4_200_000),
                false,
                MatchQuality::Exact,
            )
            .unwrap(),
        ],
        lineage_root: link_id,
        parent: None,
        minted: rel.clone(),
    };
    out.insert("link".into(), link.digest().to_string());

    let span = sample_span(1);
    out.insert(
        "span_ref".into(),
        ContentHash::hash(&span.canonical_bytes()).to_string(),
    );
    out.insert(
        "net_span_version_ref".into(),
        span.net_span_version_ref().digest().to_string(),
    );

    let pt = sample_point(1);
    out.insert(
        "point_ref".into(),
        ContentHash::hash(&pt.canonical_bytes()).to_string(),
    );

    let nov = NetObjectVersion {
        object: NetObjectId::Party(party(7)),
        release: rel.clone(),
    };
    out.insert(
        "net_object_version".into(),
        nov.layer_object_version_ref().digest().to_string(),
    );

    let lrs = Lrs {
        id: LrsId::new(11),
        party: party(7),
        subdivision: "Cedar-Sub".into(),
        unit: MpUnit::StatuteMile,
        valid: sample_net_time(0).valid,
        route: vec![span],
        calibration: Some(LrsCalibration {
            control: vec![(
                LinearReferenceValue::new("MP-10", 0),
                pt,
                claim_id(b"mp-10"),
            )],
            pieces: vec![(
                LinearReferenceValue::new("MP-10", 0),
                LinearReferenceValue::new("MP-11", 0),
                span,
            )],
            equations: vec![MpEquation {
                at: pt,
                back: LinearReferenceValue::new("MP-10", 500),
                ahead: LinearReferenceValue::new("MP-12", 0),
                evidence: claim_id(b"eq-1"),
            }],
            holdout: HoldoutId::new(hash(b"lrs-holdout")),
            report: LrsFitReport {
                eligible_arcs: 20,
                monotone_arcs: 19,
                heldout: 10,
                unplaced: 0,
                residual_p90_mm: 12_000,
                planted_equations: 2,
                detected_equations: 2,
            },
        }),
    };
    out.insert("lrs".into(), lrs.route_ref().digest().to_string());

    let claim = sample_net_claim(1, Subject::Span(span));
    out.insert("net_claim".into(), claim.digest().to_string());

    let right = Right {
        id: RightId::new(99),
        holder: party(7),
        grantor: Some(party(8)),
        kind: RightKind::TrackageRights {
            scope: TrScope::Overhead,
        },
        scope: vec![span],
        time: sample_net_time(1),
        instrument: Some(InstrumentRef::new(hash(b"stb-fd-1"))),
        restrictions: vec![
            Restriction::TrafficClass {
                allowed: vec!["intermodal".into()],
            },
            Restriction::Direction {
                with_increasing_s: true,
            },
            Restriction::EndpointRelation {
                basis: EndpointBasis::OperatingLeg,
                origin: pt,
                destination: sample_point(2),
            },
            Restriction::InterchangeOnly {
                at: vec![interchange_id(5)],
            },
        ],
    };
    out.insert("right".into(), right.digest().to_string());

    let receipt = sample_projection_receipt(TopologyLineage::Generated {
        grammar: hash(b"shortline-grammar"),
        parameters: hash(b"shortline-params-v1"),
    });
    out.insert("projection_receipt".into(), receipt.digest().to_string());

    let profile = sample_rail_profile(VerticalDatum::Navd88, 1);
    out.insert(
        "rail_profile".into(),
        profile.profile_digest().to_content_hash().to_string(),
    );

    let ctrl = sample_control_state();
    out.insert("control_state".into(), ctrl.digest().to_string());

    let spec = InfraSpec {
        base: receipt.digest(),
        project: cap_project(b"siding-ext-1"),
        spans: vec![ProposedSpan {
            key: ProposalKey(1),
            from: ProposedEnd::Existing(pt),
            to: ProposedEnd::Proposed(ProposalKey(2)),
            length: Mm::new(3_000_000),
            track: TrackSlot::Siding(SidingKey(1)),
            design: hash(b"siding-design"),
        }],
        units: vec![ProposedUnit {
            key: ProposalKey(2),
            kind: UnitKind::Turnout,
            at: ProposedEnd::Existing(pt),
        }],
        rights: vec![ProposedRight {
            holder: party(7),
            grantor: None,
            kind: RightKind::Role(RoleSet::from_narn_rrowner()),
            proposed: vec![ProposalKey(1)],
            existing: vec![span],
            restrictions: vec![],
        }],
        in_service: CivilDate::new(2027, 6, 1).unwrap(),
    };
    out.insert("infra_spec".into(), spec.spec_ref().digest().to_string());
    out
}

// ------------------------------------------------------------ Case 1: schema_round_trip_all_records

#[test]
fn schema_round_trip_all_records() {
    // 1. IdContract, ReleaseId, NativeKey (all 8), SourceKey, AnchorKind (all 9)
    let contract = IdContract::InternalOnly;
    let bytes = contract.canonical_bytes();
    let decoded = IdContract::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, contract);
    assert_eq!(decoded.canonical_bytes(), bytes);
    // Positive reserved-variant round-trip lives beside the private
    // codec in published_contract_wire_round_trip. Its exact bytes must
    // fail at both public ingress points until DR-1 authorizes publication.
    let mut published = vec![1];
    published.extend_from_slice(&8_u64.to_be_bytes());
    published.extend_from_slice(b"ADR-0042");
    published.extend_from_slice(&12_u64.to_be_bytes());
    published.extend_from_slice(hash(b"freeze-root").as_bytes());
    let mut unapproved = b"frr.net.id_contract.v1\0".to_vec();
    unapproved.extend_from_slice(&published);
    assert_eq!(
        IdContract::from_bytes(&unapproved),
        Err(SchemaError::InvalidEncoding)
    );

    let rel = sample_release(3);
    assert_eq!(ReleaseId::from_bytes(&rel.canonical_bytes()).unwrap(), rel);

    for nk in [
        NativeKey::FraArc(101),
        NativeKey::FraNode(202),
        NativeKey::DotCrossing(*b"123456A"),
        NativeKey::OsmWay { id: 999, ver: 4 },
        NativeKey::OsmNode { id: 888, ver: 2 },
        NativeKey::AttrapiFeature("nodo:MX-01".into()),
        NativeKey::NrwnNid([9u8; 16]),
        NativeKey::Row(44),
    ] {
        let sk = SourceKey {
            release: rel.clone(),
            key: nk,
        };
        let b = sk.canonical_bytes();
        assert_eq!(SourceKey::from_bytes(&b).unwrap(), sk);
    }

    for ak in [
        AnchorKind::Junction { degree: 3 },
        AnchorKind::Turnout,
        AnchorKind::Diamond,
        AnchorKind::EndOfTrack,
        AnchorKind::Border(BorderKind::UsCa),
        AnchorKind::Border(BorderKind::UsMx),
        AnchorKind::Border(BorderKind::ProvinceState("ON-MI".into())),
        AnchorKind::ConcessionLimit,
        AnchorKind::LaneEdge,
        AnchorKind::ClosedRepresentative,
        AnchorKind::ParallelArcEnd,
    ] {
        let b = ak.canonical_bytes();
        assert_eq!(AnchorKind::from_bytes(&b).unwrap(), ak);
    }

    // 2. MatchQuality (all 5), Footprint, Link, PointRef, NetObjectVersion (all 5)
    let range = SourceMeasureRange::new(Mm::new(10), Mm::new(510)).unwrap();
    let footprints: Vec<Footprint> = [
        MatchQuality::Exact,
        MatchQuality::Persistent,
        MatchQuality::Geometric {
            hausdorff_mm: 400,
            frechet_mm: 550,
        },
        MatchQuality::Snapped {
            d_mm: 1500,
            second_mm: Some(12_000),
        },
        MatchQuality::Reviewed {
            reviewer: AttestationRef::from_digest(hash(b"rev-1")),
        },
    ]
    .into_iter()
    .enumerate()
    .map(|(i, mq)| {
        Footprint::new(
            SourceKey {
                release: rel.clone(),
                key: NativeKey::Row(i as u64),
            },
            range,
            Mm::new(100),
            Mm::new(600),
            i % 2 == 1,
            mq,
        )
        .unwrap()
    })
    .collect();

    let link = Link {
        id: sample_link_id(5),
        contract: IdContract::InternalOnly,
        level: Level::Meso,
        lane: LicenceLane::Open,
        shape: LinkShape::Closed {
            at: AnchorId::new(55),
            orientation: Orientation::Canonical,
        },
        geom: sample_polyline(),
        length: Mm::new(5_000),
        footprints,
        lineage_root: sample_link_id(5),
        parent: Some(sample_link_id(4)),
        minted: rel.clone(),
    };
    let link_bytes = link.canonical_bytes();
    let link_dec = Link::from_bytes(&link_bytes).unwrap();
    assert_eq!(link_dec, link);
    assert_eq!(link_dec.canonical_bytes(), link_bytes);
    let tag = b"frr.net.link.v1\0".len() + link.id.to_bytes().len();
    assert_eq!(link_bytes[tag], 0);
    let mut edited = link_bytes[..tag].to_vec();
    edited.extend_from_slice(&published);
    edited.extend_from_slice(&link_bytes[tag + 1..]);
    assert_eq!(Link::from_bytes(&edited), Err(SchemaError::InvalidEncoding));
    eprintln!("standalone and embedded publisher claims refused before the identity freeze");

    let pt = sample_point(5);
    assert_eq!(PointRef::from_bytes(&pt.canonical_bytes()).unwrap(), pt);

    for obj in [
        NetObjectId::Anchor(AnchorId::new(1)),
        NetObjectId::Facility(FacilityId::new(2)),
        NetObjectId::Party(party(3)),
        NetObjectId::Right(RightId::new(4)),
        NetObjectId::Lrs(LrsId::new(5)),
    ] {
        let nov = NetObjectVersion {
            object: obj,
            release: rel.clone(),
        };
        let b = nov.canonical_bytes();
        assert_eq!(NetObjectVersion::from_bytes(&b).unwrap(), nov);
    }

    // 3. NetTime (all 4 ValidBasis), LagBound (both LagAssurance), NetClaim (all 8 Subjects)
    for tag in 0..4u8 {
        let t = sample_net_time(tag);
        let b = t.canonical_bytes();
        assert_eq!(NetTime::from_bytes(&b).unwrap(), t);
    }
    for assurance in [
        LagAssurance::Enclosing {
            justification: claim_id(b"lag-just"),
        },
        LagAssurance::StatisticalEstimate {
            quantile_milli: 950,
            n: 45,
            censored: 3,
        },
    ] {
        let lb = LagBound {
            id: LagBoundId::new(hash(b"lag-1")),
            source: SrcId::new("SRC-US-001").unwrap(),
            change: ChangeKind::OwnerChange,
            pairs: 45,
            bound_days: 90,
            assurance,
            study: claim_id(b"lag-study"),
        };
        let b = lb.canonical_bytes();
        assert_eq!(LagBound::from_bytes(&b).unwrap(), lb);
    }

    let span = sample_span(1);
    let subjects = [
        Subject::Span(span),
        Subject::Point(pt),
        Subject::Anchor(AnchorId::new(3)),
        Subject::Facility(FacilityId::new(4)),
        Subject::Party(party(5)),
        Subject::Right(RightId::new(6)),
        Subject::Lrs(LrsId::new(7)),
        Subject::Aggregate(AggSupport::CountyPartyMonth {
            fips: 19_153,
            party: party(5),
            month: YearMonth::new(2026, 7).unwrap(),
        }),
    ];
    let mut ledger_claims = BTreeMap::new();
    for (idx, subj) in subjects.into_iter().enumerate() {
        let c = sample_net_claim(idx as u8, subj);
        let b = c.canonical_bytes();
        let dec = NetClaim::from_bytes(&b).unwrap();
        assert_eq!(dec, c);
        assert_eq!(dec.canonical_bytes(), b);
        assert_eq!(dec.color(), EvidenceColour::Estimated);
        assert!(!dec.taint().share_alike());
        ledger_claims.insert(c.id, c);
    }

    // 4. Rights graph: Party, MarkAlias, GroupRollup, Right (all 11 RightKind + all 5 Restriction),
    //    Interchange (Candidate + Confirmed), BorderCrossing
    let p = Party {
        id: party(10),
        country: Jurisdiction::Us,
        names: vec![Timed {
            value: "Cedar Valley Railway".into(),
            time: sample_net_time(0),
        }],
        marks: vec![Timed {
            value: ReportingMark("CVRY".into()),
            time: sample_net_time(1),
        }],
        relations: vec![Timed {
            value: PartyRelation::SubsidiaryOf(party(1)),
            time: sample_net_time(2),
        }],
        legal_entity: Some(LegalEntityRef("STB-FD-36000".into())),
    };
    assert_eq!(Party::from_bytes(&p.canonical_bytes()).unwrap(), p);

    let ma = MarkAlias {
        mark: ReportingMark("DME".into()),
        party: party(10),
        time: sample_net_time(0),
        evidence: claim_id(b"mark-ev"),
    };
    assert_eq!(MarkAlias::from_bytes(&ma.canonical_bytes()).unwrap(), ma);

    let gr = GroupRollup {
        group: party(1),
        members: vec![Timed {
            value: party(10),
            time: sample_net_time(0),
        }],
        evidence: claim_id(b"group-ev"),
    };
    assert_eq!(GroupRollup::from_bytes(&gr.canonical_bytes()).unwrap(), gr);

    let all_right_kinds = [
        RightKind::Fee,
        RightKind::Easement,
        RightKind::StructureOnOthersLand,
        RightKind::Lease,
        RightKind::TrackageRights {
            scope: TrScope::Overhead,
        },
        RightKind::TrackageRights {
            scope: TrScope::Local,
        },
        RightKind::Haulage,
        RightKind::Concession,
        RightKind::Assignment,
        RightKind::Interswitching,
        RightKind::ReciprocalSwitching,
        RightKind::Role(RoleSet::from_narn_rrowner()),
        RightKind::Role(RoleSet::Known(BTreeSet::from([Role::Operate]))),
    ];
    let all_restrictions = vec![
        Restriction::TrafficClass {
            allowed: vec!["grain".into(), "manifest".into()],
        },
        Restriction::Direction {
            with_increasing_s: false,
        },
        Restriction::LocalServiceOnly {
            industries: BTreeSet::from([FacilityId::new(11), FacilityId::new(12)]),
        },
        Restriction::EndpointRelation {
            basis: EndpointBasis::Shipment,
            origin: pt,
            destination: sample_point(2),
        },
        Restriction::InterchangeOnly {
            at: vec![interchange_id(3)],
        },
    ];
    for (i, rk) in all_right_kinds.into_iter().enumerate() {
        let r = Right {
            id: RightId::new(i as u128 + 1),
            holder: party(10),
            grantor: Some(party(11)),
            kind: rk,
            scope: vec![span],
            time: sample_net_time((i % 4) as u8),
            instrument: Some(InstrumentRef::new(hash(&[i as u8]))),
            restrictions: all_restrictions.clone(),
        };
        let b = r.canonical_bytes();
        let dec = Right::from_bytes(&b).unwrap();
        assert_eq!(dec, r);
        assert_eq!(dec.canonical_bytes(), b);
    }

    for status in [
        HandoffStatus::Candidate {
            adjacency: claim_id(b"adj"),
        },
        HandoffStatus::Confirmed {
            parties: BTreeSet::from([party(10), party(11)]),
            custody_change: claim_id(b"cust"),
            scope: vec![span],
            valid: Box::new(sample_net_time(0).valid),
            evidence: vec![claim_id(b"ev-1")],
        },
    ] {
        let ic = Interchange {
            id: interchange_id(42),
            facility: FacilityId::new(42),
            at: pt,
            parties: BTreeSet::from([party(10), party(11)]),
            kind: InterchangeKind::InterswitchingZone,
            crossing: Some(BorderCrossingId::new(9)),
            basis: claim_id(b"basis"),
            status,
            ca_interchange: Some(claim_id(b"cta-111")),
        };
        let b = ic.canonical_bytes();
        assert_eq!(Interchange::from_bytes(&b).unwrap(), ic);
    }

    let bc = BorderCrossing {
        id: BorderCrossingId::new(9),
        facility: FacilityId::new(9),
        anchor: AnchorId::new(9),
        jurisdictions: (Jurisdiction::Us, Jurisdiction::Ca),
        valid: sample_net_time(0).valid,
        evidence: vec![claim_id(b"border-ev")],
    };
    assert_eq!(
        BorderCrossing::from_bytes(&bc.canonical_bytes()).unwrap(),
        bc
    );
    // The id is `frr-core`'s u32, in the eight bytes a v1 record has for it. An id too big for the u32 is
    // refused, and so is an unknown jurisdiction.
    let v1 = bc.canonical_bytes();
    let id = b"frr.net.border_crossing.v1\0".len();
    assert_eq!(v1[id..id + 8], 9_u64.to_be_bytes());
    let mut wide = v1.clone();
    wide[id..id + 8].copy_from_slice(&(u64::from(u32::MAX) + 1).to_be_bytes());
    assert_eq!(
        BorderCrossing::from_bytes(&wide),
        Err(SchemaError::InvalidEncoding)
    );
    let jurisdictions = id + 8 + 16 + 16;
    assert_eq!(v1[jurisdictions..jurisdictions + 2], [0, 1]);
    let mut unknown = v1;
    unknown[jurisdictions] = 3;
    assert_eq!(
        BorderCrossing::from_bytes(&unknown),
        Err(SchemaError::InvalidEncoding)
    );

    // 5. LineageEvent (all 9 LineageKind + NetClass::Unconfirmed("F"))
    let all_lineage_kinds = [
        LineageKind::Persist,
        LineageKind::Reclassify {
            from_net: NetClass::from_narn_code("M"),
            to_net: NetClass::from_narn_code("F"),
        },
        LineageKind::Split {
            children: vec![sample_link_id(2), sample_link_id(3)],
        },
        LineageKind::Merge {
            parents: vec![sample_link_id(4), sample_link_id(5)],
        },
        LineageKind::Realign { hausdorff_mm: 250 },
        LineageKind::Rekey {
            old: SourceKey {
                release: rel.clone(),
                key: NativeKey::FraArc(1),
            },
            new: SourceKey {
                release: sample_release(4),
                key: NativeKey::FraArc(2),
            },
        },
        LineageKind::NewJunction {
            at: AnchorId::new(77),
        },
        LineageKind::Retire,
        LineageKind::Revive,
    ];
    let mut events = Vec::new();
    for (i, lk) in all_lineage_kinds.into_iter().enumerate() {
        let ev = LineageEvent {
            link: sample_link_id(1),
            kind: lk,
            release: rel.clone(),
            time: sample_net_time(0),
            evidence: if i.is_multiple_of(2) {
                LineageEvidence::Auto {
                    coverage_milli: 995,
                    hausdorff_mm: 120,
                }
            } else {
                LineageEvidence::Attested {
                    who: AttestationRef::from_digest(hash(b"reviewer")),
                    session_lane: LicenceLane::Open,
                }
            },
        };
        let b = ev.canonical_bytes();
        assert_eq!(LineageEvent::from_bytes(&b).unwrap(), ev);
        events.push(ev);
    }

    // 6. ProjectionRequest, ProjectionReceipt (all 3 TopologyLineage), Ledger, InfraSpec, OverlaidProjection
    let civil_inst = CivilInstant::new(
        LocalDateTime::new(
            CivilDate::new(2026, 6, 15).unwrap(),
            LocalTime::new(10, 0, 0, 0).unwrap(),
        ),
        ZoneRulesId::new("America/Chicago").unwrap(),
        hash(b"tzdata-2026a"),
        LocalTimeEvidence::None,
    );
    let mut attrs = BTreeSet::new();
    attrs.insert(AttrKey::new("grade").unwrap());
    let req = ProjectionRequest {
        level: Level::Meso,
        mode: ViewMode::Realization {
            spec: SpecHash::new(hash(b"spec")),
            r: 3,
        },
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"live-anchor")),
            UtcMillis::new(1_773_500_000_000),
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::ValidAt { t: civil_inst },
        region: Region("US-IA".into()),
        attrs: AttrSet(attrs),
        lane_ceiling: LicenceLane::Open,
        det: Determinism::D0,
    };
    assert_eq!(
        ProjectionRequest::from_bytes(&req.canonical_bytes()).unwrap(),
        req
    );

    for lineage in [
        TopologyLineage::RealAdjacency {
            snapshots: vec![snap(b"s1"), snap(b"s2")],
        },
        TopologyLineage::Generated {
            grammar: hash(b"g1"),
            parameters: hash(b"p1"),
        },
        TopologyLineage::ProjectedMeso {
            meso_receipt: hash(b"m1"),
        },
    ] {
        let rec = sample_projection_receipt(lineage);
        let canon = rec.clone().into_canonical();
        let b = rec.canonical_bytes();
        // Set-valued fields encode permutation-invariantly.
        assert_eq!(b, canon.canonical_bytes());
        let dec = ProjectionReceipt::from_bytes(&b).unwrap();
        assert_eq!(dec, canon);
        assert_eq!(dec.canonical_bytes(), b);
    }

    // Non-canonical wire encoding (swapped snapshot order in ProjectionReceipt) must be rejected.
    {
        let mut raw = sample_projection_receipt(TopologyLineage::ProjectedMeso {
            meso_receipt: hash(b"m1"),
        })
        .canonical_bytes();
        // Tag is 29 bytes ("frr.net.projection_receipt.v1\0" = 30 bytes),
        // request Sha256 = 32 bytes, twin_version = 8+32 = 40 bytes,
        // snapshots count u32 = 4 bytes, followed by two 32-byte snapshots.
        let snap0_off = 30 + 32 + 40 + 4;
        let snap1_off = snap0_off + 32;
        let mut swapped = raw.clone();
        swapped[snap0_off..snap0_off + 32].copy_from_slice(&raw[snap1_off..snap1_off + 32]);
        swapped[snap1_off..snap1_off + 32].copy_from_slice(&raw[snap0_off..snap0_off + 32]);
        assert_ne!(raw, swapped);
        raw = swapped;
        assert_eq!(
            ProjectionReceipt::from_bytes(&raw),
            Err(SchemaError::InvalidEncoding),
            "unsorted snapshots in wire bytes must be refused"
        );
    }

    let ledger = Ledger::from_parts(
        ledger_claims,
        events,
        TwinVersion {
            seq: 5,
            root: hash(b"ledger-root"),
        },
    );
    let ledger_bytes = ledger.canonical_bytes();
    assert_eq!(Ledger::from_bytes(&ledger_bytes).unwrap(), ledger);

    let g = Graph::new(
        Level::Meso,
        vec![AnchorId::new(1), AnchorId::new(2)],
        vec![(sample_link_id(1), AnchorId::new(1), AnchorId::new(2))],
        vec![span],
    )
    .unwrap();
    let overlay = OverlaidProjection {
        graph: g,
        base: hash(b"base-rec"),
        overlay: frr_net_schema::InfraSpecRef::new(hash(b"spec-ref")),
    };
    assert_eq!(
        OverlaidProjection::from_bytes(&overlay.canonical_bytes()).unwrap(),
        overlay
    );

    // 7. RailProfile (all 3 ProfileSupport) + ControlState
    let prof = sample_rail_profile(VerticalDatum::Cgvd2013, 2);
    let prof_canon = prof.clone().into_canonical();
    let prof_bytes = prof.canonical_bytes();
    assert_eq!(prof_bytes, prof_canon.canonical_bytes());
    let prof_dec = RailProfile::from_bytes(&prof_bytes).unwrap();
    assert_eq!(prof_dec, prof_canon);
    assert_eq!(prof_dec.canonical_bytes(), prof_bytes);
    assert_eq!(prof_dec.profile_digest(), prof.profile_digest());

    let ctrl = sample_control_state();
    let ctrl_bytes = ctrl.canonical_bytes();
    assert_eq!(ControlState::from_bytes(&ctrl_bytes).unwrap(), ctrl);

    eprintln!(
        "schema_round_trip_all_records: all §12.5, §12.7, and §13.8 families round-tripped byte-identically"
    );
}

// ------------------------------------------------------------ Case 2: canonical_bytes_cross_isa

#[test]
fn canonical_bytes_cross_isa() {
    let computed = compute_golden_digests();
    let golden_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/net_schema/canonical_digests.json");
    let raw = fs::read_to_string(&golden_path).unwrap_or_else(|e| {
        panic!(
            "missing committed golden digest fixture {}: {e}\ncomputed={}",
            golden_path.display(),
            serde_json::to_string_pretty(&computed).unwrap()
        )
    });
    let expected: BTreeMap<String, String> =
        serde_json::from_str(&raw).expect("parse golden digest json");
    eprintln!(
        "canonical_bytes_cross_isa: comparing {} golden digests against {}",
        computed.len(),
        golden_path.display()
    );
    assert_eq!(
        computed,
        expected,
        "canonical digests drifted from committed golden fixture {}",
        golden_path.display()
    );
    // The e2e comparison consumes the computed bytes from this invocation.
    eprintln!(
        "FRR_NET_DIGESTS={}",
        serde_json::to_string(&computed).unwrap()
    );
}

// ------------------------------------------------------------ Case 3: linkid_birth_key_distinct

#[test]
fn linkid_birth_key_distinct() {
    let mut reg = LinkIdRegistry::default();
    let rel = sample_release(1);
    let shared_arc = SourceKey {
        release: rel.clone(),
        key: NativeKey::FraArc(77_001),
    };
    // One source arc cut at internal anchor 20 into two links in the same release.
    let left_key = LinkBirthKey::from_sources(
        LicenceLane::Open,
        None,
        rel.clone(),
        AnchorId::new(10),
        AnchorId::new(20),
        vec![(
            shared_arc.clone(),
            SourceMeasureRange::new(Mm::ZERO, Mm::new(5_000)).unwrap(),
        )],
    )
    .unwrap();
    let right_key = LinkBirthKey::from_sources(
        LicenceLane::Open,
        None,
        rel,
        AnchorId::new(20),
        AnchorId::new(30),
        vec![(
            shared_arc,
            SourceMeasureRange::new(Mm::new(5_000), Mm::new(12_000)).unwrap(),
        )],
    )
    .unwrap();

    assert_ne!(
        left_key.canonical_bytes(),
        right_key.canonical_bytes(),
        "cut source arc must yield distinct birth keys"
    );
    let id_left = reg.mint(&left_key).expect("mint left cut link");
    let id_right = reg
        .mint(&right_key)
        .expect("mint right cut link must not collide with left cut link");
    assert_ne!(
        id_left, id_right,
        "one source arc cut at an internal anchor must mint distinct LinkIds"
    );
    // Confirm the rejected v1 rule would have collided on this exact cut.
    assert_eq!(
        left_key.legacy_v1_provenance_id(),
        right_key.legacy_v1_provenance_id(),
        "legacy v1 min-key provenance collides on a cut source arc as documented in §12.5"
    );
    eprintln!(
        "linkid_birth_key_distinct: left={id_left:?} right={id_right:?} (distinct under v2; collided under legacy v1)"
    );
}

// ------------------------------------------------------------ Case 4: linkid_stable_once_minted

#[test]
fn linkid_stable_once_minted() {
    let mut reg = LinkIdRegistry::default();
    let bk = LinkBirthKey::generated(
        snap(b"rel-stable"),
        AnchorId::new(1),
        AnchorId::new(2),
        19,
        Mm::ZERO,
        Mm::new(800),
    )
    .unwrap();
    let first_id = reg.mint(&bk).unwrap();
    let stored = reg.birth_key(first_id).expect("stored birth key").clone();
    assert_eq!(reg.mint(&stored).unwrap(), first_id);

    // Realignment changes Polyline and GeometryVersionId while preserving LinkId.
    let g1 = GeometryVersionId::new(hash(b"geom-v1"));
    let g2 = GeometryVersionId::new(hash(b"geom-v2"));
    let v1 = LinkVersionRef {
        link: first_id,
        geometry_version: g1,
    };
    let v2 = LinkVersionRef {
        link: first_id,
        geometry_version: g2,
    };
    assert_eq!(v1.link, v2.link);
    assert_ne!(v1.geometry_version, v2.geometry_version);
}

// ------------------------------------------------------------ Case 5: linkid_collision_typed_failure

#[test]
fn linkid_collision_typed_failure() {
    let mut reg = LinkIdRegistry::default();
    let bk1 = LinkBirthKey::generated(
        snap(b"rel-col"),
        AnchorId::new(1),
        AnchorId::new(2),
        1,
        Mm::ZERO,
        Mm::new(500),
    )
    .unwrap();
    let bk2 = LinkBirthKey::generated(
        snap(b"rel-col"),
        AnchorId::new(1),
        AnchorId::new(2),
        2,
        Mm::ZERO,
        Mm::new(500),
    )
    .unwrap();
    let id1 = reg.mint(&bk1).unwrap();
    let err = reg
        .verify_no_collision(id1, &bk2)
        .expect_err("distinct birth key at same LinkId must fail with IdentityCollision");
    assert_eq!(err, SchemaError::IdentityCollision(id1));
    assert_eq!(reg.birth_key(id1), Some(&bk1));
}

// ------------------------------------------------------------ Case 6: measure_nonnegative

#[test]
fn measure_nonnegative() {
    let a = Mm::new(100);
    let b = Mm::new(275);
    assert_eq!(checked_mm_diff(b, a).unwrap().get(), 175);
    assert_eq!(checked_mm_diff(a, b).unwrap().get(), -175);
    assert_eq!(
        checked_mm_diff(Mm::new(u64::MAX), Mm::ZERO),
        None,
        "overflowing difference returns None instead of wrapping"
    );
    assert_eq!(
        SourceMeasureRange::new(Mm::new(500), Mm::new(400)),
        Err(SchemaError::InvalidInterval)
    );
}

// ------------------------------------------------------------ Case 7: circular_measure_seam

#[test]
fn circular_measure_seam() {
    let link = LinkVersionRef {
        link: sample_link_id(7),
        geometry_version: GeometryVersionId::new(hash(b"loop-geom")),
    };
    let span = SpanRef::circular(
        link,
        Mm::new(950),
        Mm::new(150),
        Mm::new(1_000),
        TrackSlot::Main(1),
    )
    .expect("seam-crossing circular span constructs");
    assert_eq!(span.length(), Mm::new(200));
    let bytes = span.canonical_bytes();
    assert_eq!(SpanRef::from_bytes(&bytes).unwrap(), span);
}

// ------------------------------------------------------------ Case 8 & 9 runtime controls
// (Compile-fail proofs live in `crates/frr-net-schema/src/lib.rs` doctests.)

#[test]
fn open_lane_no_sa_field() {
    // Open-lane carriers and net object ids carry only Open-lane / internal keys.
    let obj = NetObjectVersion {
        object: NetObjectId::Anchor(AnchorId::new(1)),
        release: sample_release(1),
    };
    assert_eq!(
        NetObjectVersion::from_bytes(&obj.canonical_bytes()).unwrap(),
        obj
    );
}

#[test]
fn realized_has_no_from() {
    let realized = Realized::new(3, hash(b"realization-spec"), 42u64);
    assert_eq!(realized.realization_index, 3);
    assert_eq!(realized.value, 42);
}

// ------------------------------------------------------------ Case 10: rc106_datum_mix

#[test]
fn rc106_datum_mix() {
    let us_profile = sample_rail_profile(VerticalDatum::Navd88, 1);
    let ca_profile = sample_rail_profile(VerticalDatum::Cgvd2013, 2);

    // Unregistered NAVD88 <-> CGVD2013 mix MUST refuse with RC-106.
    let err = us_profile
        .validate_join_datum(&ca_profile, &[])
        .expect_err("unregistered vertical datum mix must refuse RC-106");
    assert_eq!(err, RefusalCode::RC_106);
    assert_eq!(err.raw(), 106);

    // Same datum passes without a transform.
    assert!(us_profile.validate_join_datum(&us_profile, &[]).is_ok());

    // Registered transform permits the border join.
    assert!(
        validate_datum_join(
            &VerticalDatum::Navd88,
            &VerticalDatum::Cgvd2013,
            &[(VerticalDatum::Navd88, VerticalDatum::Cgvd2013)],
        )
        .is_ok()
    );
    eprintln!("rc106_datum_mix: refused unregistered Navd88/Cgvd2013 join with {err}");
}

// ------------------------------------------------------------ Case 11: spanset_sorted_nonoverlap

#[test]
fn spanset_sorted_nonoverlap() {
    let link_id = sample_link_id(11);
    let v = LinkVersionRef {
        link: link_id,
        geometry_version: GeometryVersionId::new(hash(b"g11")),
    };
    let s1 = SpanRef::linear(v, Mm::new(100), Mm::new(300), TrackSlot::Main(1)).unwrap();
    let s2_overlap = SpanRef::linear(v, Mm::new(250), Mm::new(400), TrackSlot::Main(1)).unwrap();
    let s2_disjoint = SpanRef::linear(v, Mm::new(300), Mm::new(500), TrackSlot::Main(1)).unwrap();
    let s2_other_track =
        SpanRef::linear(v, Mm::new(150), Mm::new(350), TrackSlot::Main(2)).unwrap();

    assert_eq!(
        SpanSet::new(vec![s1, s2_overlap], SpanSetBasis::Explicit),
        Err(SchemaError::OverlappingSpans(link_id))
    );

    let set = SpanSet::new(
        vec![s2_disjoint, s2_other_track, s1],
        SpanSetBasis::Explicit,
    )
    .expect("disjoint spans and separate tracks succeed");
    assert_eq!(set.members()[0], s1);
    assert_eq!(set.members()[1], s2_other_track);
    assert_eq!(set.members()[2], s2_disjoint);
}

// ------------------------------------------------------------ Case 12: profile_digest_and_control_state_homed_here

fn find_duplicate_homed_type(source: &str) -> Option<&'static str> {
    const HOMED_TYPES: &[&str] = &["ControlState", "ProfileDigest"];
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            continue;
        }
        for &ty in HOMED_TYPES {
            let decl_struct = format!("struct {ty}");
            let decl_enum = format!("enum {ty}");
            if let Some(pos) = trimmed
                .find(&decl_struct)
                .or_else(|| trimmed.find(&decl_enum))
            {
                let after = trimmed[pos..].split_whitespace().nth(1).unwrap_or("");
                let ident = after.trim_end_matches(['<', '{', '(', ';', ':']);
                if ident == ty {
                    return Some(ty);
                }
            }
        }
    }
    None
}

fn walk_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let p = entry.path();
        if p.is_dir() {
            walk_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

#[test]
fn profile_digest_and_control_state_homed_here() {
    let homed: &[(&str, &str)] = &[
        ("ProfileDigest", type_name::<ProfileDigest>()),
        ("RailProfile", type_name::<RailProfile>()),
        ("ProfileSupport", type_name::<ProfileSupport>()),
        ("StructureInterval", type_name::<StructureInterval>()),
        ("StructureIntervalRef", type_name::<StructureIntervalRef>()),
        ("StructureKind", type_name::<StructureKind>()),
        ("CorrelatedError", type_name::<CorrelatedError>()),
        ("VerticalDatum", type_name::<VerticalDatum>()),
        ("Step<ProfileSupport>", type_name::<Step<ProfileSupport>>()),
        ("ControlState", type_name::<ControlState>()),
        ("Dim<AuthorityRegime>", type_name::<Dim<AuthorityRegime>>()),
        (
            "Known<AuthorityRegime>",
            type_name::<Known<AuthorityRegime>>(),
        ),
        ("OperatingStatus", type_name::<OperatingStatus>()),
        ("AuthorityRegime", type_name::<AuthorityRegime>()),
        ("BlockProtection", type_name::<BlockProtection>()),
        ("SignalPresentation", type_name::<SignalPresentation>()),
        ("InterlockingSchema", type_name::<InterlockingSchema>()),
        ("Enforcement", type_name::<frr_net_schema::Enforcement>()),
        ("PtcEvidence", type_name::<PtcEvidence>()),
    ];
    for (label, path) in homed {
        assert!(
            path.starts_with("frr_net_schema::"),
            "{label} must be defined in frr_net_schema, found {path}"
        );
    }

    // Verify NO other workspace crate (including `frr-infer` once created) redeclares
    // `ControlState` or `ProfileDigest`; consumers must re-export from `frr-net-schema`.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates_dir = workspace.join("crates");
    for entry in fs::read_dir(&crates_dir).unwrap().filter_map(Result::ok) {
        let crate_path = entry.path();
        if crate_path.file_name().and_then(|n| n.to_str()) == Some("frr-net-schema") {
            continue;
        }
        let mut rs_files = Vec::new();
        walk_rs_files(&crate_path.join("src"), &mut rs_files);
        for rs in rs_files {
            let text = fs::read_to_string(&rs).unwrap();
            assert_eq!(
                find_duplicate_homed_type(&text),
                None,
                "{} must re-export ControlState/ProfileDigest from frr-net-schema, never redefine them",
                rs.display()
            );
        }
    }

    // Planted mutant check: a second `ControlState` in `frr-infer` is caught; a re-export passes.
    assert_eq!(
        find_duplicate_homed_type("pub struct ControlState { pub authority: u8 }"),
        Some("ControlState"),
        "planted duplicate ControlState in frr-infer must be caught"
    );
    assert_eq!(
        find_duplicate_homed_type("pub use frr_net_schema::{ControlState, ProfileDigest};"),
        None,
        "re-export from frr_net_schema must pass"
    );

    eprintln!(
        "profile_digest_and_control_state_homed_here: verified all {} §12.7/§13.8 types homed in frr_net_schema (single-home across workspace)",
        homed.len()
    );
}

// ------------------------------------------------------------ Case 13: schema_closure_excludes_net_ingest_infer

fn is_forbidden_schema_pkg(name: &str) -> bool {
    if name == "frr-net-schema" {
        return false;
    }
    matches!(
        name,
        "frr-net" | "frr-net-sa" | "frr-ingest" | "frr-infer" | "frr-src" | "frr-archive"
    ) || name.starts_with("frr-ingest-")
        || name.starts_with("frr-src-")
}

fn check_schema_closure(meta: &serde_json::Value) -> Result<BTreeSet<String>, Vec<String>> {
    let packages = meta["packages"].as_array().expect("packages array");
    let id_to_name: BTreeMap<&str, &str> = packages
        .iter()
        .map(|p| {
            (
                p["id"].as_str().expect("pkg id"),
                p["name"].as_str().expect("pkg name"),
            )
        })
        .collect();

    let schema_pkg = packages
        .iter()
        .find(|p| p["name"].as_str() == Some("frr-net-schema"))
        .expect("frr-net-schema in workspace metadata");
    let schema_id = schema_pkg["id"].as_str().unwrap();

    let mut violations = Vec::new();

    // 1. Check declared dependencies of EVERY kind (including dev-dependencies; OR3-05).
    for dep in schema_pkg["dependencies"].as_array().unwrap() {
        let name = dep["name"].as_str().unwrap();
        if is_forbidden_schema_pkg(name) {
            violations.push(format!(
                "declared dependency `{name}` (kind={:?})",
                dep["kind"]
            ));
        }
    }

    // 2. Walk resolved normal + build closure ONLY (OR3-05: exclude dev-dependencies).
    let nodes = meta["resolve"]["nodes"].as_array().expect("resolve nodes");
    let by_id: BTreeMap<&str, &serde_json::Value> = nodes
        .iter()
        .map(|n| (n["id"].as_str().unwrap(), n))
        .collect();

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(schema_id);
    queue.push_back(schema_id);

    let mut closure_names = BTreeSet::new();
    while let Some(cur) = queue.pop_front() {
        let name = id_to_name[cur];
        closure_names.insert(name.to_owned());
        if let Some(node) = by_id.get(cur) {
            for dep in node["deps"].as_array().unwrap() {
                let dep_kinds = dep["dep_kinds"].as_array().unwrap();
                let is_normal_or_build = dep_kinds.is_empty()
                    || dep_kinds.iter().any(|dk| {
                        let k = dk["kind"].as_str();
                        k.is_none() || k == Some("build")
                    });
                if !is_normal_or_build {
                    continue;
                }
                let pkg_id = dep["pkg"].as_str().unwrap();
                if visited.insert(pkg_id) {
                    queue.push_back(pkg_id);
                }
            }
        }
    }

    for name in &closure_names {
        if is_forbidden_schema_pkg(name) {
            violations.push(format!("normal+build closure includes `{name}`"));
        }
    }

    if violations.is_empty() {
        Ok(closure_names)
    } else {
        Err(violations)
    }
}

#[test]
fn schema_closure_excludes_net_ingest_infer() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(&cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .current_dir(&workspace)
        .output()
        .expect("run cargo metadata");
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).expect("parse metadata");
    let closure_names = check_schema_closure(&meta)
        .unwrap_or_else(|v| panic!("frr-net-schema closure purity violated: {v:?}"));

    // Planted mutant A: add `frr-net` as a normal dependency of `frr-net-schema`.
    let mut planted_normal = meta.clone();
    let schema_id = planted_normal["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"].as_str() == Some("frr-net-schema"))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let net_id = planted_normal["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"].as_str() == Some("frr-net"))
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for node in planted_normal["resolve"]["nodes"].as_array_mut().unwrap() {
        if node["id"].as_str() == Some(schema_id.as_str()) {
            node["deps"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({
                    "name": "frr_net",
                    "pkg": net_id,
                    "dep_kinds": [{"kind": null, "target": null}]
                }));
        }
    }
    let err_normal = check_schema_closure(&planted_normal)
        .expect_err("planted normal dep on frr-net must fail closure check");
    assert!(
        err_normal.iter().any(|m| m.contains("frr-net")),
        "expected frr-net violation, got {err_normal:?}"
    );

    // Planted mutant B: add `frr-ingest` as a dev-dependency of `frr-net-schema`.
    let mut planted_dev = meta;
    for pkg in planted_dev["packages"].as_array_mut().unwrap() {
        if pkg["name"].as_str() == Some("frr-net-schema") {
            pkg["dependencies"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({
                    "name": "frr-ingest",
                    "kind": "dev"
                }));
        }
    }
    let err_dev = check_schema_closure(&planted_dev)
        .expect_err("planted dev-dep on frr-ingest must fail closure check");
    assert!(
        err_dev.iter().any(|m| m.contains("frr-ingest")),
        "expected frr-ingest dev-dep violation, got {err_dev:?}"
    );

    eprintln!(
        "schema_closure_excludes_net_ingest_infer: verified {} normal+build packages, 0 forbidden (and caught planted frr-net normal + frr-ingest dev-dep)",
        closure_names.len()
    );
}

// ------------------------------------------------------------ Case 15: topology_lineage_variants_disjoint

#[test]
fn topology_lineage_variants_disjoint() {
    let grammar = hash(b"grammar-shortline-v1");
    let params_a = hash(b"params-card-a");
    let params_b = hash(b"params-card-b");

    let real = TopologyLineage::RealAdjacency {
        snapshots: vec![snap(b"narn-2026")],
    };
    let gen_a = TopologyLineage::Generated {
        grammar,
        parameters: params_a,
    };
    let gen_b = TopologyLineage::Generated {
        grammar,
        parameters: params_b,
    };
    let meso = TopologyLineage::ProjectedMeso {
        meso_receipt: hash(b"meso-open-receipt"),
    };

    // Two Generated lineages with same grammar and differing parameters MUST differ
    // (kills `mut-net-lineage-omit-params`).
    assert_ne!(
        gen_a.canonical_bytes(),
        gen_b.canonical_bytes(),
        "Generated lineage canonical bytes must include parameters digest"
    );
    assert_ne!(
        gen_a.digest(),
        gen_b.digest(),
        "Generated lineage digests must differ when parameter card differs"
    );

    let all = [real, gen_a, gen_b, meso];
    for (i, item) in all.iter().enumerate() {
        let bytes = item.canonical_bytes();
        let decoded = TopologyLineage::from_bytes(&bytes).unwrap();
        assert_eq!(&decoded, item);
        for other in &all[..i] {
            assert_ne!(item.digest(), other.digest());
        }
    }
    eprintln!(
        "topology_lineage_variants_disjoint: all 3 disjoint variants + parameter sensitivity verified"
    );
}

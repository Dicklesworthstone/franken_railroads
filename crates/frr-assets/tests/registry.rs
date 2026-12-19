//! BD-0102.1. Synthetic geometry and evidence, no carrier or condition claims.
use frr_assets::*;
use frr_claim::{FixtureEvidence, SubjectRef};
use frr_core::{
    key::{Sha256, SnapshotId},
    lane::LicenceLane,
    quantity::Mm,
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, Measure, PointRef,
    TrackSlot,
};

const MILE: u64 = 1_609_344;
fn id(k: u64) -> AssetId {
    AssetId::new_checked(k)
}
fn inst(k: u64) -> InstallationId {
    InstallationId::new_checked(k)
}
fn mid(k: u64) -> MappingVersionId {
    MappingVersionId(k)
}
fn hash(k: u64) -> ContentHash {
    ContentHash::hash(&k.to_be_bytes())
}
fn claim(k: u64) -> ClaimRef {
    ClaimRef::from_digest(hash(k))
}
fn cut(k: u64) -> RecordTime {
    RecordTime {
        ledger_position: k,
        anchor: hash(k),
    }
}
fn t(ms: i64) -> UtcMillis {
    UtcMillis::new(ms)
}
fn window(start: i64, end: i64) -> ValidInterval {
    ValidWindow::new(TimeBound::Exact(t(start)), TimeBound::Exact(t(end))).unwrap()
}
fn net(rev: u64) -> TwinVersionRef {
    TwinVersionRef {
        seq: rev,
        root: hash(rev),
    }
}
fn link(rev: u64) -> LinkVersionRef {
    let key = LinkBirthKey::generated(
        SnapshotId(Sha256([4; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        3,
        Mm::ZERO,
        Mm::new(2 * MILE),
    )
    .unwrap();
    LinkVersionRef {
        link: LinkIdRegistry::default().mint(&key).unwrap(),
        geometry_version: GeometryVersionId::new(hash(rev)),
    }
}
fn rail(k: u64, position: u64) -> Asset {
    Asset {
        id: id(k),
        kind: AssetKind::Rail,
        parent: None,
        installed: Some(inst(k)),
        physical_spec: None,
        responsibility: None,
        valid: window(0, 100),
        recorded_at: cut(position),
    }
}
fn run(a: u64, b: u64) -> MappedSpan {
    on(1, a, b, TrackSlot::Main(1))
}
fn on(rev: u64, a: u64, b: u64, track: TrackSlot) -> MappedSpan {
    MappedSpan {
        span: SpanRef::linear(link(rev), Mm::new(a), Mm::new(b), track).unwrap(),
        role: SpanRole::InstalledOn,
    }
}
fn map(record: Asset, key: u64, spans: Vec<MappedSpan>) -> SpanMapping {
    SpanMapping {
        id: mid(key),
        asset: record.id,
        installation: record.installed,
        network_version: net(1),
        coverage: spans,
        valid: record.valid,
        recorded_at: record.recorded_at,
        evidence: vec![],
        lineage: MappingLineage::Initial,
    }
}
fn start() -> AssetRegistry {
    let mut reg = AssetRegistry::default();
    let r = rail(1, 1);
    reg.register(r, Some(map(r, 1, vec![run(0, 2 * MILE)])))
        .unwrap();
    reg
}
fn pieces() -> Vec<(Asset, SpanMapping)> {
    [(2, 0, MILE), (3, MILE, 2 * MILE)]
        .into_iter()
        .map(|(k, a, b)| {
            let r = Asset {
                installed: Some(inst(1)),
                valid: window(20, 100),
                ..rail(k, 2)
            };
            let mut m = map(r, k, vec![run(a, b)]);
            m.lineage = MappingLineage::Split {
                parents: vec![mid(1)],
            };
            (r, m)
        })
        .collect()
}
fn renewal(record: Asset, key: u64, retired: u64, span: MappedSpan) -> SpanMapping {
    let mut m = map(record, key, vec![span]);
    m.lineage = MappingLineage::Renewal {
        retired: vec![inst(retired)],
        work: CompletedWorkId::new_checked(42),
    };
    m
}
fn evidence(k: u64) -> Evidence {
    Evidence {
        claim: claim(k),
        source: SrcId::new("SRC-US-001").unwrap(),
        locator: None,
        first_known: t(15),
        published: Some(t(10)),
        taint: Taint::default(),
        grade: None,
        condition: None,
    }
}

#[test]
fn exact_coverage_rejects_gap_and_overlap() {
    let mut reg = start();
    for (offset, expected) in [
        (MILE + 1, RegistryError::Gap),
        (MILE - 1, RegistryError::Overlap),
    ] {
        let mut bad = pieces();
        bad[1].1.coverage = vec![run(offset, 2 * MILE)];
        assert_eq!(reg.split(id(1), bad), Err(expected));
        assert!(reg.view(cut(2)).is_err(), "partial commit");
        assert_eq!(reg.view(cut(1)).unwrap().assets.len(), 1);
    }
    let wrong = on(1, MILE, 2 * MILE, TrackSlot::Main(2));
    assert!(exact_coverage([run(0, MILE), wrong], &[run(0, 2 * MILE)]).is_err());
    assert_eq!(
        exact_coverage([run(0, MILE), run(0, MILE)], &[run(0, MILE)]),
        Err(RegistryError::Overlap)
    );
    let mut bad = pieces();
    bad[1].1.id = bad[0].1.id;
    assert_eq!(
        reg.split(id(1), bad),
        Err(RegistryError::ReusedMapping(mid(2)))
    );
    assert_eq!(reg.split(id(1), pieces()).unwrap().len(), 2);
    eprintln!(
        "1 mm gap/overlap, duplicate projection, reused key and wrong slot refused before contiguous split"
    );
}

#[test]
fn half_open_endpoint_one_side() {
    let mut reg = start();
    reg.split(id(1), pieces()).unwrap();
    let v = reg.view(cut(2)).unwrap();
    let proof = FixtureEvidence::new();
    let hits = |s, track| {
        let p = PointRef::new(link(1), Measure::Linear { s: Mm::new(s) }, track, None).unwrap();
        v.coverage(net(1), p, t(20), &proof)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect::<Vec<_>>()
    };
    let track = TrackSlot::Main(1);
    assert_eq!(hits(MILE - 1, track), [mid(2)]);
    eprintln!("endpoint at {MILE} mm: {:?}", hits(MILE, track));
    assert_eq!(hits(MILE, track), [mid(3)]);
    assert!(hits(MILE, TrackSlot::Main(2)).is_empty());
    assert!(hits(2 * MILE, track).is_empty());
}

#[test]
fn circular_seam_partition() {
    let arc = |a, b| MappedSpan {
        span: SpanRef::circular(
            link(1),
            Mm::new(a),
            Mm::new(b),
            Mm::new(500),
            TrackSlot::Main(1),
        )
        .unwrap(),
        role: SpanRole::InstalledOn,
    };
    exact_coverage([arc(400, 100), arc(100, 400)], &[arc(0, 500)]).unwrap();
    assert_eq!(
        exact_coverage([arc(400, 101), arc(100, 400)], &[arc(0, 500)]),
        Err(RegistryError::Overlap)
    );
    assert_eq!(
        exact_coverage([arc(400, 99), arc(100, 400)], &[arc(0, 500)]),
        Err(RegistryError::Gap)
    );
    eprintln!("closed link seam preserves 500 mm without double counting");
}

#[test]
fn remap_keeps_asset_and_installation() {
    let mut reg = start();
    let mut m = map(
        rail(1, 2),
        2,
        vec![
            on(2, 0, MILE, TrackSlot::Main(1)),
            on(2, MILE, 2 * MILE, TrackSlot::Main(1)),
        ],
    );
    m.network_version = net(2);
    m.lineage = MappingLineage::Remapped { prior: mid(1) };
    let mut bad = m.clone();
    bad.installation = Some(inst(90));
    assert_eq!(reg.remap(bad), Err(RegistryError::MappingMismatch));
    let new = reg.remap(m).unwrap();
    let v = reg.view(cut(2)).unwrap();
    assert_eq!(new.asset, id(1));
    assert_eq!(new.revision, 2);
    assert_eq!(
        v.installation_history(mid(2))
            .unwrap()
            .iter()
            .map(|m| m.installation)
            .collect::<Vec<_>>(),
        [Some(inst(1)); 2]
    );
    assert_eq!(
        v.mappings[1].lineage,
        MappingLineage::Remapped { prior: mid(1) }
    );
    assert_eq!(v.mappings[1].coverage.len(), 2);
    let p = PointRef::new(
        link(1),
        Measure::Linear { s: Mm::new(200) },
        TrackSlot::Main(1),
        None,
    )
    .unwrap();
    assert!(
        v.coverage(net(1), p, t(25), &FixtureEvidence::new())
            .unwrap()
            .is_empty()
    );
    eprintln!("one installation, two projections, stale geometry excluded");
}

#[test]
fn physical_split_carries_history() {
    let mut reg = start();
    reg.split(id(1), pieces()).unwrap();
    let v = reg.view(cut(2)).unwrap();
    let proof = FixtureEvidence::new();
    for k in [2, 3] {
        let h = v.installation_history(mid(k)).unwrap();
        assert_eq!(h.iter().map(|m| m.id).collect::<Vec<_>>(), [mid(1), mid(k)]);
        assert_eq!(
            h[1].lineage,
            MappingLineage::Split {
                parents: vec![mid(1)]
            }
        );
        assert_eq!(h[0].installation, h[1].installation);
        assert!(v.resolve_at(id(k), t(19), &proof).unwrap().is_none());
        assert!(v.resolve_at(id(k), t(20), &proof).unwrap().is_some());
    }
    assert!(v.resolve_at(id(1), t(19), &proof).unwrap().is_some());
    assert!(v.resolve_at(id(1), t(20), &proof).unwrap().is_none());
    assert_eq!(v.opening_register(t(30), &proof).unwrap().len(), 1);
    eprintln!("both children reach the same installation and its prior exposure mapping");
}

#[test]
fn renewal_retires_and_opens() {
    let mut reg = start();
    let before = reg.resolve(id(1), cut(1)).unwrap().unwrap();
    let replacement = Asset {
        installed: Some(inst(7)),
        valid: window(40, 100),
        ..rail(1, 2)
    };
    let new = reg
        .renew(replacement, renewal(replacement, 2, 1, run(0, 2 * MILE)))
        .unwrap();
    let v = reg.view(cut(2)).unwrap();
    let proof = FixtureEvidence::new();
    assert_eq!(new.asset, before.asset);
    assert_eq!(new.revision, 2);
    assert_eq!(
        v.resolve_at(id(1), t(39), &proof)
            .unwrap()
            .unwrap()
            .reference(),
        before
    );
    assert_eq!(
        v.resolve_at(id(1), t(40), &proof)
            .unwrap()
            .unwrap()
            .installation,
        Some(inst(7))
    );
    assert_eq!(v.installation_history(mid(2)).unwrap().len(), 1);
    assert_eq!(reg.resolve(id(1), cut(1)).unwrap(), Some(before));
    assert_eq!(
        v.mapping(mid(2)).unwrap().lineage,
        MappingLineage::Renewal {
            retired: vec![inst(1)],
            work: CompletedWorkId::new_checked(42)
        }
    );
    eprintln!("work 42 switches installation at 40 while preserving the original event reference");
}

#[test]
fn replacement_item_new_asset_id() {
    let mut reg = AssetRegistry::default();
    let r = Asset {
        kind: AssetKind::Turnout,
        ..rail(1, 1)
    };
    reg.register(r, Some(map(r, 1, vec![run(0, MILE)])))
        .unwrap();
    let new = Asset {
        kind: AssetKind::Turnout,
        valid: window(40, 100),
        ..rail(2, 2)
    };
    let m = renewal(new, 2, 1, run(0, MILE));
    assert_eq!(
        reg.replace(id(1), Asset { id: id(1), ..new }, m.clone()),
        Err(RegistryError::ReusedAsset(id(1)))
    );
    let next = reg.replace(id(1), new, m).unwrap();
    assert_eq!(next.asset, id(2));
    let v = reg.view(cut(2)).unwrap();
    assert!(
        v.resolve_at(id(1), t(40), &FixtureEvidence::new())
            .unwrap()
            .is_none()
    );
    assert_eq!(
        v.opening_register(t(40), &FixtureEvidence::new()).unwrap()[0].asset,
        id(2)
    );
    eprintln!("replacement turnout has a fresh identity, old turnout retired");
}

#[test]
fn as_known_replay_resolves_old_revision() {
    let mut reg = start();
    let original = reg.resolve(id(1), cut(1)).unwrap().unwrap();
    let mut revised = map(rail(1, 2), 2, vec![run(3, 2 * MILE)]);
    revised.lineage = MappingLineage::Remapped { prior: mid(1) };
    let head = reg.remap(revised).unwrap();
    assert_ne!(original.digest, head.digest);
    assert_eq!(reg.resolve(id(1), cut(1)).unwrap(), Some(original));
    assert_eq!(reg.resolve(id(1), cut(2)).unwrap(), Some(head));
    assert!(reg.view(cut(1)).unwrap().mapping(mid(2)).is_none());
    assert_eq!(
        reg.resolve(
            id(1),
            RecordTime {
                anchor: hash(88),
                ..cut(1)
            }
        ),
        Err(RegistryError::InvalidCut)
    );
    let gauge: frr_claim::AssetVersionRef = original.into();
    assert_eq!(gauge.digest(), original.digest);
    assert_eq!(gauge.version(), original.revision);
    assert!(matches!(SubjectRef::Asset(gauge), SubjectRef::Asset(_)));
    eprintln!(
        "Gauge subject digest preserved at original ledger position despite retroactive correction"
    );
}

#[test]
fn version_ref_digest_is_canonical() {
    let reg = start();
    let original = reg.view(cut(1)).unwrap().assets[0];
    assert_eq!(original.canonical_bytes(), original.canonical_bytes());
    assert_eq!(
        original.reference().digest,
        ContentHash::hash(&original.canonical_bytes())
    );
    let mut changes = Vec::new();
    macro_rules! change {
        ($($field:ident).+ = $value:expr) => {{
            let mut v=original;
            v.$($field).+ = $value;
            changes.push((stringify!($($field).+),v));
        }};
    }
    change!(asset = id(2));
    change!(revision = 2);
    change!(record.id = id(2));
    change!(record.kind = AssetKind::Frog);
    change!(record.parent = Some(id(2)));
    change!(record.installed = None);
    change!(record.physical_spec = Some(claim(3)));
    change!(record.responsibility = Some(RightsClaimRef(claim(3))));
    change!(record.valid = window(1, 100));
    change!(record.recorded_at.ledger_position = 2);
    change!(record.recorded_at.anchor = hash(2));
    change!(installation = None);
    change!(mapping = Some(mid(2)));
    change!(valid = window(0, 99));
    change!(recorded_at.ledger_position = 2);
    change!(recorded_at.anchor = hash(2));
    let mut seen = std::collections::BTreeSet::from([original.reference().digest]);
    for (name, v) in changes {
        assert!(
            seen.insert(v.reference().digest),
            "{name} omitted or aliases another field"
        );
    }
    eprintln!(
        "{} independently varied fields changed the canonical digest",
        seen.len() - 1
    );
}

#[test]
fn responsibility_parties_independent() {
    let mut reg = AssetRegistry::default();
    reg.observe(evidence(4)).unwrap();
    let key = RightsClaimRef(claim(4));
    let p = |n| Some(PartyId::new_checked(n));
    let parties = Parties {
        owner: p(10),
        operator: p(11),
        maintainer: p(20),
        payer: p(30),
    };
    reg.record_rights(DatedRights {
        claim: key,
        valid: window(20, 60),
        parties,
    })
    .unwrap();
    reg.register(
        Asset {
            kind: AssetKind::GradeCrossing,
            responsibility: Some(key),
            ..rail(1, 1)
        },
        None,
    )
    .unwrap();
    let v = reg.view(cut(1)).unwrap();
    let proof = FixtureEvidence::new();
    assert_eq!(v.parties(id(1), t(19), &proof).unwrap(), None);
    assert_eq!(v.parties(id(1), t(60), &proof).unwrap(), None);
    eprintln!("independent crossing parties at effective start: {parties:?}");
    assert_eq!(v.parties(id(1), t(20), &proof).unwrap(), Some(parties));
}

#[test]
fn unknown_attributes_allowed() {
    let mut reg = AssetRegistry::default();
    reg.observe(evidence(3)).unwrap();
    let bridge = Asset {
        kind: AssetKind::Bridge,
        physical_spec: Some(claim(3)),
        installed: None,
        ..rail(1, 1)
    };
    reg.register(bridge, None).unwrap();
    let v = reg.view(cut(1)).unwrap();
    let proof = FixtureEvidence::new();
    let spec = v.specification(id(1), t(50), &proof).unwrap().unwrap();
    assert_eq!((spec.grade, spec.condition), (None, None));
    assert_eq!(v.parties(id(1), t(50), &proof).unwrap(), None);
    assert!(v.mappings.is_empty());
    assert!(v.opening_register(t(50), &proof).unwrap().is_empty());
    eprintln!("bridge inventory supplied neither an inspection nor an installed property unit");
}

#[test]
fn opening_register_one_row_per_installation() {
    let mut reg = start();
    let r = Asset {
        valid: window(10, 100),
        installed: Some(inst(4)),
        ..rail(1, 2)
    };
    reg.renew(r, renewal(r, 2, 1, run(0, 2 * MILE))).unwrap();
    for (k, kind) in [(2, AssetKind::TieCohort), (3, AssetKind::Signal)] {
        reg.register(
            Asset {
                kind,
                ..rail(k, k + 1)
            },
            None,
        )
        .unwrap();
    }
    let rows = reg
        .view(cut(4))
        .unwrap()
        .opening_register(t(20), &FixtureEvidence::new())
        .unwrap();
    let keys = rows
        .iter()
        .map(|r| (r.installation, r.category))
        .collect::<Vec<_>>();
    eprintln!("in-service installations with no cost assumption: {keys:?}");
    assert_eq!(
        keys,
        [
            (inst(2), MowCategory::Ties),
            (inst(3), MowCategory::Signal),
            (inst(4), MowCategory::Rail)
        ]
    );
    assert_eq!(rows[2].in_service, TimeBound::Exact(t(10)));
}

#[test]
fn milepost_is_not_identity() {
    let mut reg = AssetRegistry::default();
    for k in 1..=2 {
        let e = Evidence {
            locator: Some(format!("MP {k}")),
            ..evidence(k)
        };
        reg.observe(e).unwrap();
        let r = Asset {
            physical_spec: Some(claim(k)),
            ..rail(1, k)
        };
        if k == 1 {
            reg.register(r, None).unwrap();
        } else {
            reg.correct(r, None).unwrap();
        }
    }
    for k in 1..=2 {
        let v = reg.view(cut(k)).unwrap();
        assert_eq!(reg.resolve(id(1), cut(k)).unwrap().unwrap().asset, id(1));
        assert_eq!(
            v.specification(id(1), t(30), &FixtureEvidence::new())
                .unwrap()
                .unwrap()
                .locator,
            Some(format!("MP {k}"))
        );
    }
    eprintln!("two locators resolve to the original asset across both recorded cuts");
}

#[test]
fn osm_feature_carries_sharealike_lane() {
    let mut reg = AssetRegistry::default();
    let osm = Evidence {
        source: SrcId::new("SRC-OSM-001").unwrap(),
        ..evidence(2)
    };
    reg.observe(osm).unwrap();
    assert_eq!(
        reg.observe(evidence(2)),
        Err(RegistryError::ConflictingEvidence(claim(2)))
    );
    let r = Asset {
        physical_spec: Some(claim(2)),
        ..rail(1, 1)
    };
    reg.register(r, Some(map(r, 1, vec![run(0, 2 * MILE)])))
        .unwrap();
    reg.split(id(1), pieces()).unwrap();
    for (k, pos) in [(1, 1), (2, 2), (3, 2)] {
        let prov = reg
            .view(cut(pos))
            .unwrap()
            .provenance(id(k), t(40), &FixtureEvidence::new())
            .unwrap()
            .unwrap();
        assert_eq!(prov.taint.lane(), LicenceLane::ShareAlike);
        assert!(!prov.taint.publishable_open() && prov.lic9_quarantined);
    }
    let r = Asset {
        installed: Some(inst(8)),
        valid: window(40, 100),
        ..rail(2, 3)
    };
    reg.renew(r, renewal(r, 4, 1, run(0, MILE))).unwrap();
    assert!(
        reg.view(cut(3))
            .unwrap()
            .provenance(id(2), t(45), &FixtureEvidence::new())
            .unwrap()
            .unwrap()
            .lic9_quarantined
    );
    eprintln!("OSM obligation and LIC-9 quarantine survive division and material renewal");
}

#[test]
fn sharealike_alone_is_not_an_osm_observation() {
    let mut reg = AssetRegistry::default();
    reg.observe(Evidence {
        taint: Taint::new(Default::default(), true, Default::default()),
        ..evidence(8)
    })
    .unwrap();
    let r = Asset {
        physical_spec: Some(claim(8)),
        ..rail(1, 1)
    };
    reg.register(r, None).unwrap();
    let result = reg
        .view(cut(1))
        .unwrap()
        .provenance(id(1), t(50), &FixtureEvidence::new())
        .unwrap()
        .unwrap();
    assert_eq!(result.taint.lane(), LicenceLane::ShareAlike);
    assert!(!result.lic9_quarantined);
    eprintln!("a ShareAlike marker alone does not establish OSM origin");
}

#[test]
fn spot_renewal_preserves_unworked_material() {
    let mut reg = start();
    let proof = FixtureEvidence::new();
    let mut bad = pieces();
    bad[1].1.coverage = vec![run(MILE + 1, 2 * MILE)];
    assert_eq!(reg.split(id(1), bad), Err(RegistryError::Gap));
    reg.split(id(1), pieces()).unwrap();
    let new = Asset {
        installed: Some(inst(10)),
        valid: window(40, 100),
        ..rail(2, 3)
    };
    reg.renew(new, renewal(new, 4, 1, run(0, MILE))).unwrap();
    let v = reg.view(cut(3)).unwrap();
    for (ms, want) in [
        (19, vec![1]),
        (20, vec![1]),
        (39, vec![1]),
        (40, vec![1, 10]),
        (99, vec![1, 10]),
        (100, vec![]),
    ] {
        let rows = v.opening_register(t(ms), &proof).unwrap();
        eprintln!("event={ms} opening={rows:?}");
        assert_eq!(
            rows.iter()
                .map(|r| r.installation.get())
                .collect::<Vec<_>>(),
            want
        );
    }
    assert_eq!(
        v.resolve_at(id(2), t(40), &proof)
            .unwrap()
            .unwrap()
            .installation,
        Some(inst(10))
    );
    assert_eq!(
        v.resolve_at(id(3), t(40), &proof)
            .unwrap()
            .unwrap()
            .installation,
        Some(inst(1))
    );
    assert_eq!(v.installation_history(mid(3)).unwrap().len(), 2);
    assert_eq!(v.installation_history(mid(4)).unwrap().len(), 1);
    assert_eq!(
        reg.view(cut(2))
            .unwrap()
            .opening_register(t(50), &proof)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn uncertain_validity_cannot_create_exact_property() {
    let mut reg = AssetRegistry::default();
    let valid = ValidWindow::new(
        TimeBound::between(t(5), t(10)).unwrap(),
        TimeBound::Exact(t(100)),
    )
    .unwrap();
    reg.register(
        Asset {
            valid,
            ..rail(1, 1)
        },
        None,
    )
    .unwrap();
    let v = reg.view(cut(1)).unwrap();
    let proof = FixtureEvidence::new();
    assert_eq!(
        v.opening_register(t(7), &proof),
        Err(RegistryError::UncertainValidity(id(1)))
    );
    assert_eq!(
        v.opening_register(t(11), &proof).unwrap()[0].in_service,
        valid.start()
    );
    eprintln!("bounded start stays bounded, unresolved date never books an installation");
}

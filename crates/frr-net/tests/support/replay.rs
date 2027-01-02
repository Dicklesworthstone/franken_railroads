//! Unadmitted, measured Cartesian examples for the correspondence tests.
use frr_claim::{
    Additivity, AggregateRef, ClaimValue, EvidenceClass, EvidenceColour, IdentificationRef,
    KnowledgeState, MeasureRef, PeriodRef, PopulationRef, Provenance, ReadSetRef, RecipeRef,
    SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ContentHash,
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId, Taint},
    quantity::Mm,
    time::{
        CivilDate, CivilInstant, LocalDateTime, LocalResolution, LocalTime, LocalTimeEvidence,
        OperatingCalendar, PinnedZoneRules, UtcMillis, ZoneRules, ZoneRulesId,
        witness::RecordStamp,
    },
};
use frr_net::{
    ledger::LedgerStore,
    replay::{
        Archive, Evidence, LineageReport, Station, Survey, SurveyFootprint, SurveySection, analyse,
    },
    schema::{
        Admissibility, AnchorId, AttrKey, FirstKnown, GeometryVersionId, Ledger, LinkBirthKey,
        LinkId, LinkIdRegistry, LinkShape, LinkVersionRef, NetClaim, NetClaimSpec, NetTime,
        NetValue, ReleaseId, SpanRef, Subject, TrackSlot, ValidBasis, ValidSpan,
    },
};
use frr_src::{
    admission::ReleaseSetId,
    cut::{Audience, AvailabilityEvidence, AvailabilityWitness},
};
use std::collections::BTreeMap;

pub const T0: i64 = 1_767_225_600_000;
pub const DAY: i64 = 86_400_000;
pub fn hash(s: &[u8]) -> ContentHash {
    ContentHash::hash(s)
}
pub fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}

pub fn id(row: u32) -> LinkId {
    let birth = LinkBirthKey::generated(
        SnapshotId(Sha256([8; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        u64::from(row),
        Mm::ZERO,
        Mm::new(1),
    )
    .unwrap();
    LinkIdRegistry::default().mint(&birth).unwrap()
}

pub struct Line {
    pub row: u32,
    pub key: u32,
    pub net: &'static str,
    pub region: &'static str,
    pub points: Vec<[i64; 3]>,
}

pub fn line(key: u32, start: i64, end: i64, y: i64) -> Line {
    Line {
        row: key,
        key,
        net: "M",
        region: "US-IA",
        points: vec![[0, start, y], [(end - start).abs(), end, y]],
    }
}

impl Line {
    pub fn footprint(self) -> SurveyFootprint {
        let path: Vec<_> = self
            .points
            .iter()
            .map(|&[at, x, y]| Station {
                at_mm: at as u64,
                xyz_mm: [x, y, 0],
            })
            .collect();
        let bytes: Vec<_> = self
            .points
            .iter()
            .flatten()
            .flat_map(|v| v.to_be_bytes())
            .collect();
        let anchor = |s: Station| {
            AnchorId::new(((s.xyz_mm[0] as u64 as u128) << 64) | s.xyz_mm[1] as u64 as u128)
        };
        let end = *path.last().unwrap();
        let (from, to) = (anchor(path[0]), anchor(end));
        let shape = if from == to {
            LinkShape::Closed {
                at: from,
                orientation: frr_net::schema::Orientation::Canonical,
            }
        } else {
            LinkShape::Open { from, to }
        };
        SurveyFootprint::new(
            LinkVersionRef {
                link: id(self.row),
                geometry_version: GeometryVersionId::new(hash(&bytes)),
            },
            shape,
            vec![SurveySection {
                key: self.key,
                nodes: [self.key * 2, self.key * 2 + 1],
                territory: self.region.into(),
                net: Some(self.net.into()),
                tracks: Some(2),
                end_mm: end.at_mm,
            }],
            &path,
        )
        .unwrap()
    }
}

pub fn survey(n: u8, lines: Vec<Line>) -> Survey {
    let rel = release(if n == 1 { "SRC-NA-003" } else { "SRC-NA-001" }, n);
    Survey::new(
        rel,
        ReleaseSetId(hash(&[b's', n])),
        UtcMillis::new(T0 + i64::from(n) * DAY),
        lines.into_iter().map(Line::footprint),
    )
    .unwrap()
}

pub fn calendar() -> (PinnedZoneRules, OperatingCalendar, CivilInstant) {
    let zone = ZoneRulesId::new("Etc/UTC").unwrap();
    let rules = PinnedZoneRules::new(
        hash(b"test-only UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(0),
                UtcMillis::new(T0 + 400 * DAY),
                0,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let midnight = LocalTime::new(0, 0, 0, 0).unwrap();
    let cal = OperatingCalendar::new(
        zone.clone(),
        rules.revision(),
        midnight,
        LocalResolution::RequireOffset,
    );
    let at = CivilInstant::new(
        LocalDateTime::new(CivilDate::new(2021, 1, 1).unwrap(), midnight),
        zone,
        rules.revision(),
        LocalTimeEvidence::None,
    );
    (rules, cal, at)
}

pub fn archive(n: u8) -> Archive {
    let (rules, cal, at) = calendar();
    let witness = AvailabilityWitness {
        snapshot: SnapshotId(Sha256([n; 32])),
        audience: Audience::Public,
        available_by: at,
        evidence: AvailabilityEvidence::ArchiveCapture {
            origin: "fixture:backfill".into(),
            captured_at: UtcMillis::new(1_609_459_200_000),
        },
    };
    Archive::new(witness, &rules, &cal).unwrap()
}

pub fn evidence(archive: &Archive) -> Evidence<'_> {
    // All fixture release claims start with Open endpoints.
    static INSTRUMENTS: BTreeMap<
        frr_net::schema::InstrumentRef,
        frr_net::valid_time::InstrumentEvidence,
    > = BTreeMap::new();
    static LAGS: BTreeMap<frr_net::schema::LagBoundId, frr_net::schema::LagBound> = BTreeMap::new();
    Evidence {
        archive,
        validity: frr_net::valid_time::Evidence {
            instruments: &INSTRUMENTS,
            lags: &LAGS,
        },
        recorded: RecordStamp::new_checked(
            UtcMillis::new(T0 + 399 * DAY),
            AnchorRef::from_digest(hash(b"test-clock")),
        ),
        holdout: None,
        selections: &[],
    }
}

pub fn prior() -> Ledger {
    Ledger::empty(hash(b"test prior"))
}

pub fn run(left: Vec<Line>, right: Vec<Line>) -> LineageReport {
    let (a, b) = (survey(1, left), survey(2, right));
    let (_, r) = analyse(&prior(), &a, &b, &evidence(&archive(1))).unwrap();
    eprintln!(
        "old={} new={} components={:?} sets={:?} queue={} orphan={} root={}",
        a.links().len(),
        b.links().len(),
        r.counts,
        r.overall,
        r.human_queue.len(),
        r.orphans,
        r.after.root
    );
    r
}

pub fn span(version: LinkVersionRef, lo: u64, hi: u64) -> Subject {
    Subject::Span(SpanRef::linear(version, Mm::new(lo), Mm::new(hi), TrackSlot::Corridor).unwrap())
}

pub fn claim_id(n: u8) -> ClaimId {
    ClaimId::from_digest(hash(&[b'c', n]))
}
pub fn ledger(subjects: &[Subject]) -> Ledger {
    let mut ledger = prior();
    let claims = subjects
        .iter()
        .enumerate()
        .map(|(i, subject)| {
            let tag = u8::try_from(i).unwrap();
            let known = UtcMillis::new(T0 + DAY);
            NetClaim::from_computed(NetClaimSpec {
                id: claim_id(tag),
                subject: *subject,
                attr: AttrKey::new("reported_length").unwrap(),
                value: ClaimValue::Exact(NetValue::Mm(1000 + u64::from(tag))),
                support: Support::new(
                    SpatialSupport::Aggregate(AggregateRef::from_digest(hash(b"links"))),
                    PeriodRef::from_digest(hash(b"year")),
                    PopulationRef::from_digest(hash(b"network")),
                ),
                additivity: Additivity::Extensive {
                    measure: MeasureRef::from_digest(hash(b"mm")),
                },
                evidence: EvidenceClass::Reported,
                color: EvidenceColour::Estimated,
                state: KnowledgeState::Identified(IdentificationRef::from_digest(hash(b"basis"))),
                taint: Taint::default(),
                admissibility: Admissibility::Admitted(LicenceLane::Open),
                time: NetTime {
                    valid: ValidSpan {
                        window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
                        start_basis: ValidBasis::Unknown,
                        end_basis: ValidBasis::Unknown,
                    },
                    first_known: FirstKnown {
                        last_without: None,
                        first_with: release("SRC-NA-003", 1),
                        retrieved_at: known,
                        reconstructed: false,
                    },
                    published: None,
                    recorded: RecordStamp::new_checked(
                        known,
                        AnchorRef::from_digest(hash(b"test-record")),
                    ),
                },
                provenance: Provenance::new(
                    vec![],
                    vec![],
                    Some(RecipeRef::from_digest(hash(b"derived"))),
                    EvidenceCutId::from_digest(hash(b"cut")),
                    ReadSetRef::from_digest(hash(b"used")),
                    ReadSetRef::from_digest(hash(b"access")),
                    vec![],
                ),
                supersedes: None,
            })
        })
        .collect();
    ledger
        .admit(
            claims,
            frr_net::valid_time::Evidence {
                instruments: &BTreeMap::new(),
                lags: &BTreeMap::new(),
            },
        )
        .unwrap();
    ledger
}

use super::{admission, narn_fixture::NarnSet};
use frr_claim::{AsOf, InformationCut};
use frr_net::schema::{
    AttrSet, Determinism, Level, NetSelection, ProjectionRequest, Region, ViewMode,
};
use frr_net::{
    cache::{Access, Denied},
    coverage::ReleasePin,
    parity::NarnProjector,
};
use std::cell::Cell;
use std::collections::BTreeSet;
pub(super) struct Grant(pub(super) Cell<bool>);
impl Access for Grant {
    fn authorize(&self, _: &ProjectionRequest) -> Result<(), Denied> {
        self.0.get().then_some(()).ok_or(Denied("revoked"))
    }
}
pub(super) fn pinned<'a>(s: &'a NarnSet, g: &'a Grant) -> NarnProjector<'a> {
    NarnProjector {
        carrier: s.projector(),
        mirror: None,
        access: g,
        pin: ReleasePin {
            gate: &s.gate,
            lines_path: "open/narn/lines",
            nodes_path: "open/narn/nodes",
            manifest: &s.manifest,
            receipt: &s.receipt,
            lines: &s.lines_rows,
            nodes: &s.nodes_rows,
        },
    }
}

/// Admit the very same fixture table as two distinct test snapshots. This
/// exercises custody, A1 and S2 but cannot measure any historical change.
pub(super) fn test_pair(
    rows: frr_ingest::CanonicalTable<frr_ingest::narn::NarnArc>,
) -> (NarnSet, NarnSet, NarnSet) {
    let restricted = NarnSet::new(rows.clone(), true);
    let set = |n, bundled| {
        NarnSet::with_members(
            (
                release("SRC-NA-001", n),
                rows.clone(),
                T0 + i64::from(n) * DAY,
            ),
            (
                release("SRC-NA-002", n + 1),
                restricted.nodes_rows.clone(),
                T0 + i64::from(n) * DAY,
            ),
            bundled,
            &["net.replay"],
        )
    };
    let a = set(1, false);
    let mut b = set(3, true);
    b.manifest = b
        .receipt
        .manifest(Some(a.manifest.id()), b.manifest.expected_roster);
    b.admitted.release_set = b.manifest.id();
    (a, b, restricted)
}
pub(super) fn request() -> ProjectionRequest {
    ProjectionRequest {
        level: Level::Meso,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"read")),
            UtcMillis::new(admission::ADMITTED_AT + DAY),
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::AsKnown,
        region: Region("US,CA,MX".into()),
        attrs: AttrSet(BTreeSet::new()),
        lane_ceiling: LicenceLane::Open,
        det: Determinism::D0,
    }
}

#[test]
fn redigitizing_a_cut_self_loop_preserves_each_station() {
    use frr_net::{
        carrier::{self, Cut},
        narn,
        schema::AnchorKind,
    };

    // Synthetic asymmetric loop. Both orientations have the same source
    // node, so comparing node keys alone cannot recover the cut frame.
    let survey = |reverse| {
        let mut row = crate::narn_fixture::lines_table().rows[0].clone();
        row.to_node = row.from_node;
        row.length_mm = Some(600_001);
        row.paths = vec![vec![
            ["-122".into(), "44".into()],
            ["-121.998".into(), "44.0005".into()],
            ["-122.0002".into(), "44.002".into()],
            ["-122".into(), "44".into()],
        ]];
        if reverse {
            row.paths[0].reverse();
        }
        let table = frr_ingest::CanonicalTable::new(vec![row]);
        let (arcs, nodes) = narn::sources(&table.rows, &[]).unwrap();
        let key = arcs[0].key;
        let cuts = [79_999, 427_231].map(|at| Cut {
            arc: key,
            at: Mm::new(if reverse { 600_001 - at } else { at }),
            kind: AnchorKind::LaneEdge,
        });
        let carrier = carrier::build_cut(
            LicenceLane::Open,
            &release("SRC-NA-001", 1),
            &release("SRC-NA-002", 2),
            &arcs,
            &nodes,
            &cuts,
        )
        .unwrap();
        let rows = BTreeMap::from([(key, &table.rows[0])]);
        let mut paths = BTreeMap::new();
        for link in &carrier.links {
            let path = SurveyFootprint::from_carrier(link, &rows, table.digest).unwrap();
            assert!(paths.insert(link.id, path.path().to_vec()).is_none());
        }
        paths
    };
    let forward = survey(false);
    let reversed = survey(true);
    assert_eq!(forward.len(), 2);
    let mut lengths = forward
        .values()
        .map(|p| p.last().unwrap().at_mm)
        .collect::<Vec<_>>();
    lengths.sort_unstable();
    assert_eq!(lengths, [252_769, 347_232]);
    let mut ends = forward.values().map(|p| {
        let mut pair = [p[0].xyz_mm, p.last().unwrap().xyz_mm];
        pair.sort_unstable();
        pair
    });
    let first = ends.next().unwrap();
    assert_ne!(first[0], first[1]);
    assert_eq!(ends.next(), Some(first));
    eprintln!("mirrored A1 cuts yield matching A2 stations at {first:?}");
    assert_eq!(forward, reversed);
}

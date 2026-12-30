//! BD-0036 case 7. Test-only admissions over a smaller, structurally
//! resolving subset of the mixed Week-0 pair. No shared-vintage assertion.
use super::{
    AttrKey, BTreeMap, BTreeSet, Cell, CivilDate, CivilInstant, ClaimValue, DAY, Evidence,
    EvidenceClass, FixtureEvidence, Gap, Grant, InstrumentEvidence, InstrumentRef, Ledger,
    LedgerStore, LicenceLane, LocalDateTime, LocalTime, LocalTimeEvidence, Mm, NarnSet, NetClaim,
    NetSelection, NetValue, ProjectFault, SourceArtifactRef, Subject, T0, Taint, TimeBound,
    Traversability, Traversal, Turn, UtcMillis, ValidAtInputs, ValidWindow, ZoneRulesId,
    admission::ADMITTED_AT,
    claim, hash, ledger,
    parity::{fixture, interpreted, record},
    turn_claim,
};
use frr_ingest::{BlobRef, BlobStore, CommittedSnapshots, Snapshot, excerpts::Excerpts, narn};
use frr_net::{
    dated::{DatedProjection, PHYSICAL_USE},
    parity::{NarnProjector, READ_SCOPE},
    schema::{GeometryVersionId, LinkVersionRef, ReleaseId, SpanRef, TrackSlot},
};
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    UpstreamMeta,
};

const PAGE: &str = include_str!("../../../../fixtures/ingest/SRC-NA-001/1.0/page-1.json");
const LAYER: &[u8] = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/layer.json");
const NODES: [&[u8]; 3] = [
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/layer.json"),
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/ids.json"),
    include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/page-1.json"),
];

struct Blobs<'a>(&'a [&'a [u8]]);
impl BlobStore for Blobs<'_> {
    fn read(&self, key: &BlobRef) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|bytes| BlobRef::for_bytes(bytes) == *key)
            .map(|b| b.to_vec())
    }
}

fn structural() -> (NarnSet, CommittedSnapshots) {
    let excerpt = Excerpts::load().unwrap();
    let mirror = excerpt.narn_mirror().unwrap();
    let (lines, nodes) = excerpt.narn().unwrap();
    let sub = super::resolving(lines.table);
    let mut keys = sub.rows.iter().map(|r| r.object_id).collect::<Vec<_>>();
    keys.sort_unstable();
    let ids = format!(r#"{{"objectIdFieldName":"OBJECTID","objectIds":{keys:?}}}"#);
    let items = mirror
        .features()
        .filter(|(k, _)| sub.rows.iter().any(|r| r.arc == *k))
        .map(|(_, bytes)| std::str::from_utf8(bytes).unwrap())
        .collect::<Vec<_>>()
        .join(",");
    let (head, _) = PAGE.split_once("\"features\":[").unwrap();
    let page = format!("{head}\"features\":[{items}]}}");
    let parsed = narn::lines(LAYER, ids.as_bytes(), &[page.as_bytes().to_vec()]).unwrap();
    assert_eq!(parsed.digest, sub.digest);
    let mut committed = CommittedSnapshots::default();
    let retrieved = ADMITTED_AT - 10;
    let mut layer = |schema: frr_ingest::SchemaVersion, edit: Option<UtcMillis>, raw: &[&[u8]]| {
        let date = CivilDate::new(2026, 12, 1).unwrap();
        let source = schema.source.clone();
        let snapshot = Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema,
            retrieved_at: UtcMillis::new(retrieved),
            retrieval: Retrieval::Archive {
                origin: "BD-0036 test-only structural slice".into(),
            },
            raw: raw.iter().map(|b| BlobRef::for_bytes(b)).collect(),
            upstream: UpstreamMeta::ArcGisEditDate(edit.unwrap()),
            published: None,
            data_period: DataPeriod {
                from: date,
                to: date,
            },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let id = committed.commit(snapshot, &Blobs(raw)).unwrap();
        ReleaseId {
            source,
            snapshot: id,
            published: None,
            data_edit: edit,
        }
    };
    let lines_id = layer(
        narn::lines_schema(),
        lines.edit,
        &[LAYER, ids.as_bytes(), page.as_bytes()],
    );
    let nodes_id = layer(narn::nodes_schema(), nodes.edit, &NODES);
    let set = NarnSet::with_members(
        (lines_id, parsed, retrieved),
        (nodes_id, nodes.table, retrieved),
        false,
        &[READ_SCOPE],
    );
    assert_eq!(set.narn.coherence, super::Coherence::StructuralOnly);
    (set, committed)
}

fn query(
    set: &NarnSet,
    grant: &Grant,
    store: &CommittedSnapshots,
    book: &Ledger,
    day: u8,
) -> Result<DatedProjection, ProjectFault> {
    let mut p = interpreted(set, grant);
    let instant = CivilInstant::new(
        LocalDateTime::new(
            CivilDate::new(2026, 1, day + 1).unwrap(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
        ),
        ZoneRulesId::new("Etc/UTC").unwrap(),
        hash(b"tzdata-2026a"),
        LocalTimeEvidence::None,
    );
    let mut req = record(ADMITTED_AT);
    req.attrs.0 = NarnProjector::traversal_attributes();
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    let evidence = FixtureEvidence::new();
    p.carrier.valid_at = Some(ValidAtInputs {
        instant: &instant,
        at: UtcMillis::new(T0 + DAY * i64::from(day)),
        evidence: &evidence,
    });
    p.dated(book, &req, store)
}

fn chart() -> (ValidWindow, InstrumentRef) {
    (
        ValidWindow::new(
            TimeBound::Exact(UtcMillis::new(T0)),
            TimeBound::Exact(UtcMillis::new(T0 + 10 * DAY)),
        )
        .unwrap(),
        InstrumentRef::new(hash(b"operating chart")),
    )
}

fn order() -> (ValidWindow, InstrumentRef) {
    (
        ValidWindow::new(
            TimeBound::Between {
                not_before: UtcMillis::new(T0 + 2 * DAY),
                not_after: UtcMillis::new(T0 + 5 * DAY),
            },
            TimeBound::Exact(UtcMillis::new(T0 + 10 * DAY)),
        )
        .unwrap(),
        InstrumentRef::new(hash(b"dated suspension")),
    )
}

fn book(claims: Vec<NetClaim>) -> Ledger {
    let instruments = [chart(), order()]
        .into_iter()
        .map(|(w, id)| {
            (
                id,
                InstrumentEvidence {
                    operative: true,
                    start: Some(w.start()),
                    end: Some(w.end()),
                },
            )
        })
        .collect();
    let lags = BTreeMap::new();
    let mut book = Ledger::empty(hash(b"dated fixture genesis"));
    book.admit(
        claims,
        Evidence {
            instruments: &instruments,
            lags: &lags,
        },
    )
    .unwrap();
    book
}

fn scan() -> SourceArtifactRef {
    SourceArtifactRef::from_digest(hash(b"independent chart scan"))
}

fn service(tag: u8, turn: Turn, span: SpanRef, value: &str) -> NetClaim {
    let evidence = if value == "OutOfService" {
        order()
    } else {
        chart()
    };
    let mut c = turn_claim(tag, turn, evidence, vec![], vec![scan()]);
    c.attr = AttrKey::new(PHYSICAL_USE).unwrap();
    c.subject = Subject::Span(span);
    c.value = ClaimValue::Exact(NetValue::Text(value.to_owned()));
    c
}

fn pair(view: &DatedProjection) -> (Turn, SpanRef, SpanRef) {
    let full = |link| {
        view.graph()
            .spans()
            .iter()
            .find(|s| s.link().link == link && s.start().period().is_none())
            .copied()
    };
    view.connections()
        .turns
        .keys()
        .find_map(|&t| Some((t, full(t.a)?, full(t.b)?)))
        .unwrap()
}

#[test]
fn traversal_requires_dated_support_on_each_side_of_the_turn() {
    let (set, store) = structural();
    let grant = Grant(Cell::new(true));
    let at = |claims, day| query(&set, &grant, &store, &book(claims), day).unwrap();
    let empty = query(&set, &grant, &store, &ledger(vec![]), 1).unwrap();
    let (turn, a, b) = pair(&empty);
    assert_eq!(empty.receipt().coherence, set.narn.coherence_ref);
    assert_eq!(
        empty.connections().verdict,
        Traversal::NeedsIndependentSupport
    );
    assert!(
        empty
            .spans()
            .all(|(_, s)| s == Traversability::Unresolved(Gap::NoSpanEvidence))
    );
    assert_eq!(empty.receipt().coverage.routed_mm, 0);
    let junction = turn_claim(1, turn, chart(), vec![], vec![scan()]);
    let first = service(2, turn, a, "InService");
    let second = service(3, turn, b, "InService");
    let one = at(vec![junction.clone(), first.clone()], 1);
    assert_eq!(one.connections().turns[&turn], Traversability::Traversable);
    assert!(!one.physically_open(turn));
    assert_eq!(one.receipt().coverage.routed_mm, a.length().get());
    let complete = vec![junction.clone(), first.clone(), second.clone()];
    let both = at(complete.clone(), 1);
    assert!(both.physically_open(turn));
    assert_eq!(
        both.receipt().coverage.routed_mm,
        a.length().get() + b.length().get()
    );
    assert_eq!(both.receipt().counts.claims, 3);
    assert_eq!(both.receipt().coherence, empty.receipt().coherence);
    assert_ne!(both.receipt().merkle_root, one.receipt().merkle_root);
    assert_eq!(both, at(complete.clone(), 1));
    let expired = at(complete.clone(), 10);
    assert_eq!(
        expired.connections().turns[&turn],
        Traversability::Unavailable
    );
    assert!(!expired.physically_open(turn));
    assert_eq!(expired.receipt().coverage.routed_mm, 0);
    assert_eq!(expired.graph().edges(), both.graph().edges());
    assert_ne!(expired.receipt().merkle_root, both.receipt().merkle_root);

    let closed = Mm::new(b.length().get() / 2);
    let l = SpanRef::linear(b.link(), Mm::ZERO, closed, TrackSlot::Corridor).unwrap();
    let r = SpanRef::linear(b.link(), closed, b.length(), TrackSlot::Corridor).unwrap();
    let mut partial = vec![
        junction.clone(),
        first.clone(),
        service(4, turn, l, "InService"),
        service(5, turn, r, "OutOfService"),
    ];
    let uncertain = at(partial.clone(), 3);
    assert!(!uncertain.physically_open(turn));
    assert!(
        uncertain
            .spans()
            .any(|(span, state)| span == r && state == Traversability::Unresolved(Gap::Lifecycle))
    );
    let stopped = at(partial.clone(), 6);
    assert!(
        stopped
            .spans()
            .any(|(span, state)| span == r && state == Traversability::Unavailable)
    );
    assert!(
        stopped
            .spans()
            .any(|(span, state)| span == l && state == Traversability::Traversable)
    );
    assert_eq!(
        stopped.receipt().coverage.routed_mm,
        a.length().get() + l.length().get()
    );
    assert!(!stopped.physically_open(turn));
    assert_eq!(stopped.graph().edges(), empty.graph().edges());
    assert_eq!(
        stopped.receipt().coverage.covered_mm,
        empty.receipt().coverage.covered_mm
    );
    assert_ne!(
        stopped.receipt().merkle_root,
        uncertain.receipt().merkle_root
    );
    partial.push(second);
    let conflict = at(partial, 6);
    assert!(
        conflict
            .spans()
            .any(|(span, state)| span == r && state == Traversability::Unresolved(Gap::Lifecycle))
    );
    assert!(!conflict.physically_open(turn));
    let old = SpanRef::linear(
        LinkVersionRef {
            link: b.link().link,
            geometry_version: GeometryVersionId::new(hash(b"older alignment")),
        },
        Mm::ZERO,
        b.length(),
        TrackSlot::Corridor,
    )
    .unwrap();
    let historical = at(vec![junction, first, service(9, turn, old, "InService")], 1);
    assert!(!historical.physically_open(turn));
    assert!(
        historical
            .spans()
            .any(|(s, state)| s == b && state == Traversability::Unresolved(Gap::NoSpanEvidence))
    );
    eprintln!(
        "Dated {turn:?}: both links required, unchanged carrier after partial closure, preserved {} mm as unavailable",
        r.length().get()
    );
}

#[test]
fn circular_corridor_counts_wrap_once_and_keeps_the_gap_at_the_seam() {
    // A synthetic doubled-back single-part feature, explicitly in a test
    // bundle. Keep both endpoints coincident and double its measured length.
    let (base, _) = structural();
    let mut feature = base
        .lines_rows
        .rows
        .into_iter()
        .find(|r| r.paths.len() == 1)
        .unwrap();
    let path = &mut feature.paths[0];
    let mut back: Vec<_> = path.iter().rev().skip(1).cloned().collect();
    path.append(&mut back);
    feature.to_node = feature.from_node;
    feature.length_mm = feature.length_mm.map(|mm| 2 * mm);
    let set = NarnSet::with_members(
        (
            super::release("SRC-NA-001", 21),
            frr_ingest::CanonicalTable::new(vec![feature]),
            T0,
        ),
        (super::release("SRC-NA-002", 22), base.nodes_rows, T0),
        true,
        &[READ_SCOPE],
    );
    let grant = Grant(Cell::new(true));
    let store = CommittedSnapshots::default();
    let view = query(&set, &grant, &store, &ledger(vec![]), 1).unwrap();
    let [full] = view.graph().spans() else {
        panic!("one full loop")
    };
    let period = full.start().period().unwrap();
    let low = Mm::new(100);
    let high = Mm::new(period.get() - 100);
    let wrap = SpanRef::circular(full.link(), high, low, period, TrackSlot::Corridor).unwrap();
    let middle = SpanRef::circular(full.link(), low, high, period, TrackSlot::Corridor).unwrap();
    let &(id, at, _) = view.graph().edges().first().unwrap();
    let turn = Turn::new(at, id, id);
    let states = book(vec![
        service(51, turn, wrap, "Removed"),
        service(52, turn, middle, "InService"),
    ]);
    let divided = query(&set, &grant, &store, &states, 1).unwrap();
    assert_eq!(divided.receipt().coverage.routed_mm, period.get() - 200);
    assert_eq!(
        divided
            .spans()
            .map(|(s, t)| (s.length().get(), t))
            .collect::<Vec<_>>(),
        [
            (100, Traversability::Unavailable),
            (period.get() - 200, Traversability::Traversable),
            (100, Traversability::Unavailable)
        ]
    );
    assert!(divided.connections().turns.is_empty());
    assert!(!divided.physically_open(turn));
    eprintln!(
        "closed corridor at {at:?} kept both removed 100 mm pieces and one open middle interval"
    );
}

#[test]
fn no_traversal_from_partial_inventory_circular_evidence_or_changed_incidence() {
    let (mut set, store) = structural();
    let grant = Grant(Cell::new(true));
    let empty = query(&set, &grant, &store, &ledger(vec![]), 1).unwrap();
    let (turn, _, _) = pair(&empty);
    let ready = turn_claim(10, turn, chart(), vec![], vec![scan()]);
    let source = SourceArtifactRef::from_digest(BlobRef::for_bytes(NODES[2]).digest());
    let from_node = turn_claim(11, turn, chart(), vec![], vec![source]);
    let copy = turn_claim(12, turn, chart(), vec![from_node.id], vec![scan()]);
    let cycle = turn_claim(10, turn, chart(), vec![ready.id], vec![scan()]);
    let unsupported = claim(
        13,
        Subject::Anchor(turn.at),
        "support",
        EvidenceClass::Reported,
        Taint::default(),
    );
    let orphan = turn_claim(14, turn, chart(), vec![unsupported.id], vec![scan()]);
    for (inventory, claims) in [
        (&CommittedSnapshots::default(), vec![ready.clone()]),
        (&store, vec![from_node, copy]),
        (&store, vec![cycle]),
        (&store, vec![unsupported, orphan]),
    ] {
        let view = query(&set, &grant, inventory, &book(claims), 1).unwrap();
        assert_eq!(
            view.connections().turns[&turn],
            Traversability::Unresolved(Gap::UnverifiedJoin)
        );
    }
    let confidential = claim(
        15,
        Subject::Anchor(turn.at),
        "support",
        EvidenceClass::Reported,
        Taint::new(BTreeSet::new(), true, BTreeSet::new()),
    );
    let copied = turn_claim(16, turn, chart(), vec![confidential.id], vec![scan()]);
    let denied = query(&set, &grant, &store, &book(vec![confidential, copied]), 1).unwrap_err();
    assert_eq!(denied.code().raw(), 330);
    let current = book(vec![ready]);
    grant.0.set(false);
    assert_eq!(
        query(&set, &grant, &store, &current, 1),
        Err(ProjectFault::AccessDenied)
    );
    grant.0.set(true);
    let (mixed, _) = fixture(&[READ_SCOPE], false);
    assert_eq!(
        query(&mixed, &grant, &store, &current, 1),
        Err(ProjectFault::ReleaseMismatch)
    );
    set.narn.carrier.links.pop().unwrap();
    assert_eq!(
        query(&set, &grant, &store, &current, 1),
        Err(ProjectFault::ReleaseMismatch)
    );
    eprintln!(
        "No independent join from member copies, circular or unsourced ancestry, missing inventory, revoked authority, Mixed or edited topology"
    );
}

//! BD-0036 case 7. Test-only admissions over a smaller, structurally
//! resolving subset of the mixed Week-0 pair. No shared-vintage assertion.
use super::structural::{NODES, structural_for};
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
use frr_ingest::{BlobRef, CommittedSnapshots};
use frr_net::{
    dated::{DatedProjection, PHYSICAL_USE},
    parity::{NarnProjector, READ_SCOPE},
    schema::{GeometryVersionId, LinkVersionRef, SpanRef, TrackSlot},
};

fn structural() -> (NarnSet, CommittedSnapshots) {
    structural_for(&[READ_SCOPE])
}

fn query(
    set: &NarnSet,
    grant: &Grant,
    store: &CommittedSnapshots,
    book: &Ledger,
    day: u8,
) -> Result<DatedProjection, ProjectFault> {
    query_window(set, grant, store, book, day, None)
}

fn midnight(day: u8) -> CivilInstant {
    CivilInstant::new(
        LocalDateTime::new(
            CivilDate::new(2026, 1, day + 1).unwrap(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
        ),
        ZoneRulesId::new("Etc/UTC").unwrap(),
        hash(b"tzdata-2026a"),
        LocalTimeEvidence::None,
    )
}

fn query_window(
    set: &NarnSet,
    grant: &Grant,
    store: &CommittedSnapshots,
    book: &Ledger,
    day: u8,
    leg: Option<frr_claim::HalfOpenCivil>,
) -> Result<DatedProjection, ProjectFault> {
    query_region(set, grant, store, book, day, leg, "US,MX,CA")
}

fn query_region(
    set: &NarnSet,
    grant: &Grant,
    store: &CommittedSnapshots,
    book: &Ledger,
    day: u8,
    leg: Option<frr_claim::HalfOpenCivil>,
    countries: &str,
) -> Result<DatedProjection, ProjectFault> {
    let mut p = interpreted(set, grant);
    let instant = midnight(day);
    let mut req = record(ADMITTED_AT);
    req.region.0 = countries.into();
    req.attrs.0 = NarnProjector::traversal_attributes();
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    let evidence = FixtureEvidence::new();
    let validity = Evidence {
        instruments: &instruments(),
        lags: &BTreeMap::new(),
    };
    p.carrier.valid_at = Some(ValidAtInputs {
        instant: &instant,
        at: UtcMillis::new(T0 + DAY * i64::from(day)),
        evidence: &evidence,
        validity,
    });
    match leg {
        Some(leg) => p.during(book, &req, store, leg),
        None => p.dated(book, &req, store),
    }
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

fn instruments() -> BTreeMap<InstrumentRef, InstrumentEvidence> {
    [chart(), order()]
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
        .collect()
}

fn book(claims: Vec<NetClaim>) -> Ledger {
    let instruments = instruments();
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
fn a_trip_must_finish_before_a_possible_suspension() {
    let (set, store) = structural();
    let grant = Grant(Cell::new(true));
    let empty = query(&set, &grant, &store, &ledger(vec![]), 1).unwrap();
    let (turn, a, b) = pair(&empty);
    let items = vec![
        turn_claim(1, turn, chart(), vec![], vec![scan()]),
        service(2, turn, a, "InService"),
        service(3, turn, b, "InService"),
        service(4, turn, b, "OutOfService"),
    ];
    let ledger = book(items);
    let at = query(&set, &grant, &store, &ledger, 1).unwrap();
    assert!(at.physically_open(turn));
    let window = |start, end| {
        frr_claim::HalfOpenCivil::new(UtcMillis::new(T0 + start), UtcMillis::new(T0 + end)).unwrap()
    };
    let read = |w| query_window(&set, &grant, &store, &ledger, 1, Some(w));
    let valid = window(DAY, DAY * 2);
    let early = read(valid).unwrap();
    assert_eq!(early.leg(), Some(valid));
    assert_eq!(early.at(), valid.start());
    assert_eq!(early.as_of(), at.as_of());
    assert!(early.physically_open(turn));
    assert_ne!(early.receipt().merkle_root, at.receipt().merkle_root);
    let late = read(window(DAY, DAY * 2 + 1)).unwrap();
    assert!(!late.physically_open(turn));
    assert!(
        late.spans()
            .any(|(span, s)| span == b && s == Traversability::Unresolved(Gap::Lifecycle))
    );
    let expired = read(window(DAY, DAY * 10 + 1)).unwrap();
    assert_eq!(
        expired.connections().turns[&turn],
        Traversability::Unavailable
    );
    assert!(matches!(
        read(window(DAY + 1, DAY * 2)),
        Err(ProjectFault::UnresolvedInstant)
    ));
    eprintln!(
        "half-open terminal boundary is supported, one millisecond later a closure may overlap"
    );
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

// The real excerpt has a degree-two node 312188 between two US
// sections. Change the country labels in a separate test bundle. Arc
// 315863 reaches the far junction from a second Canadian branch.
fn border_chain() -> NarnSet {
    let (base, _) = structural();
    let mut rows = base.lines_rows.rows;
    for r in &mut rows {
        if matches!(r.arc, 315860 | 315863) {
            r.country = "CA".into();
        }
    }
    NarnSet::with_members(
        (
            super::release("SRC-NA-001", 35),
            frr_ingest::CanonicalTable::new(rows),
            T0,
        ),
        (super::release("SRC-NA-002", 36), base.nodes_rows, T0),
        true,
        &[READ_SCOPE, frr_net::rights::parity::READ_SCOPE],
    )
}

#[test]
fn countries_clip_the_dated_corridor_without_moving_its_junction() {
    let set = border_chain();
    let store = CommittedSnapshots::default();
    let grant = Grant(Cell::new(true));
    let at = |scope, ledger: &Ledger| query_region(&set, &grant, &store, ledger, 1, None, scope);
    let all = at("US,CA,MX", &ledger(vec![])).unwrap();
    let link_for = |key| {
        set.narn
            .carrier
            .links
            .iter()
            .find(|l| l.arcs.iter().any(|a| a.0 == key))
            .unwrap()
    };
    let shared = link_for(304795);
    assert_eq!(shared.arcs.len(), 2);
    let full = |key| {
        all.graph()
            .spans()
            .iter()
            .copied()
            .find(|s| s.link().link == link_for(key).id)
            .unwrap()
    };
    let (joint, us, ca) = (full(304795), full(315862), full(315863));
    let end = frr_net::carrier::anchor_id(&set.nodes, 312238);
    let us_turn = Turn::new(end, shared.id, us.link().link);
    let ca_turn = Turn::new(end, shared.id, ca.link().link);
    let book = book(vec![
        service(60, us_turn, joint, "InService"),
        service(61, us_turn, us, "InService"),
        service(62, ca_turn, ca, "InService"),
        turn_claim(63, us_turn, chart(), vec![], vec![scan()]),
        turn_claim(64, ca_turn, chart(), vec![], vec![scan()]),
    ]);
    let complete = at("US,CA,MX", &book).unwrap();
    assert!(complete.physically_open(us_turn) && complete.physically_open(ca_turn));
    let mut routed = 0;
    for (code, key, branch) in [("US", 304795, us), ("CA", 315860, ca)] {
        let view = at(code, &book).unwrap();
        let pos = shared.arcs.iter().position(|a| a.0 == key).unwrap();
        let seam = shared.measures[0].length();
        let (lo, hi) = if pos == 0 {
            (Mm::ZERO, seam)
        } else {
            (seam, joint.length())
        };
        let expected = SpanRef::linear(joint.link(), lo, hi, TrackSlot::Corridor).unwrap();
        let pieces: Vec<_> = view
            .spans()
            .filter(|(s, _)| s.link() == joint.link())
            .collect();
        assert_eq!(pieces, [(expected, Traversability::Traversable)]);
        let cov = &view.receipt().coverage;
        let len: u64 = set
            .narn
            .arcs
            .iter()
            .filter(|a| a.country == code)
            .map(|a| a.length.get())
            .sum();
        assert_eq!((cov.source_arc_mm, cov.covered_mm), (len, len));
        assert!(cov.uncovered.is_empty() && cov.overlaps.is_empty());
        assert_eq!(
            cov.routed_mm,
            expected.length().get() + branch.length().get()
        );
        routed += cov.routed_mm;
        assert_ne!(view.receipt().merkle_root, complete.receipt().merkle_root);
        if code == "US" {
            assert_eq!(
                view.connections().turns.get(&us_turn),
                Some(&Traversability::Traversable)
            );
        }
        assert!(!view.connections().turns.contains_key(&ca_turn));
        assert!(!view.physically_open(us_turn) && !view.physically_open(ca_turn));
        eprintln!(
            "{code} retained [{lo:?}, {hi:?}) on {:?}, whole-link transfer unavailable",
            shared.id
        );
    }
    assert_eq!(routed, complete.receipt().coverage.routed_mm);
    assert_eq!(complete, at("US,CA,MX", &book).unwrap());
    grant.0.set(false);
    assert_eq!(at("US", &book), Err(ProjectFault::AccessDenied));
}

/// A three-section carrier, with the junctions addressed by points on
/// different branches. An interior cutoff that is mistaken for the far
/// junction would now give a spurious path even with no connecting turns.
#[test]
fn rights_search_cannot_jump_a_country_gap_or_move_the_far_endpoint() {
    use frr_net::{
        rights::{
            Cut, When,
            graph::{Register, Site},
            parity as rights,
            view::{Connectivity, Permission, Request, RightsView},
        },
        schema::{
            FacilityId, Jurisdiction, PartyId, PointRef,
            rights::{EndpointPair, OperatingAction},
        },
    };
    let (base, _) = structural();
    let store = CommittedSnapshots::default();
    let access = Grant(Cell::new(true));
    let instant = midnight(1);
    let evidence = FixtureEvidence::new();
    let at = UtcMillis::new(T0 + DAY);
    let mut req = record(ADMITTED_AT);
    req.attrs.0 = NarnProjector::traversal_attributes();
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    let request = Request {
        carrier: PartyId::new_checked(9),
        shipper: None,
        endpoints: EndpointPair {
            origin: FacilityId::new(110),
            destination: FacilityId::new(210),
        },
        traffic: "grain".to_owned(),
        action: OperatingAction::Setout,
        budget: 64,
    };
    for (edition, foreign) in [(40, 304972), (41, 300006), (42, 315859)] {
        // Synthetic admissions remove a parallel arc so the chain runs
        // between nodes 312320 and 312465. Vary just one country label.
        let mut rows = base.lines_rows.rows.clone();
        rows.retain(|r| r.arc != 304977);
        rows.iter_mut().find(|r| r.arc == foreign).unwrap().country = "CA".into();
        let set = NarnSet::with_members(
            (
                super::release("SRC-NA-001", edition),
                frr_ingest::CanonicalTable::new(rows),
                T0,
            ),
            (
                super::release("SRC-NA-002", 43),
                base.nodes_rows.clone(),
                T0,
            ),
            true,
            &[READ_SCOPE, rights::READ_SCOPE],
        );
        let mut projector = interpreted(&set, &access);
        let validity = Evidence {
            instruments: &instruments(),
            lags: &BTreeMap::new(),
        };
        projector.carrier.valid_at = Some(ValidAtInputs {
            instant: &instant,
            at,
            evidence: &evidence,
            validity,
        });
        let all = query(&set, &access, &store, &ledger(vec![]), 1).unwrap();
        let by_arc = |key| {
            set.narn
                .carrier
                .links
                .iter()
                .find(|l| l.arcs.iter().any(|a| a.0 == key))
                .unwrap()
        };
        let full = |arc| {
            all.graph()
                .spans()
                .iter()
                .copied()
                .find(|s| s.link().link == by_arc(arc).id)
                .unwrap()
        };
        assert_eq!(by_arc(300006).arcs.len(), 3);
        let bridge = full(300006);
        let mut register = Register::default();
        let mut claims = Vec::new();
        for (tag, node, key, f) in [
            (11, 312320, 315864, request.endpoints.origin),
            (12, 312465, 315865, request.endpoints.destination),
        ] {
            let approach = full(key);
            let anchor = frr_net::carrier::anchor_id(&set.nodes, node);
            let turn = Turn::new(anchor, bridge.link().link, approach.link().link);
            let &(_, first, last) = all
                .graph()
                .edges()
                .iter()
                .find(|e| e.0 == approach.link().link)
                .unwrap();
            let s = if anchor == first {
                approach.start()
            } else {
                assert_eq!(anchor, last);
                approach.end()
            };
            let mut c = turn_claim(tag, turn, chart(), vec![], vec![scan()]);
            let site = Site {
                at: PointRef::new(approach.link(), s, approach.track(), None).unwrap(),
                country: Jurisdiction::Us,
                evidence: c.id,
            };
            c.subject = Subject::Facility(f);
            c.attr = AttrKey::new("facility_binding").unwrap();
            c.value = ClaimValue::Exact(NetValue::Hash(site.digest()));
            register.site(f, site).unwrap();
            claims.push(c);
            if tag == 11 {
                claims.push(service(13, turn, bridge, "InService"));
            }
        }
        let ledger = book(claims);
        for region in ["US,CA", "US"] {
            req.region.0 = region.into();
            let cut = Cut::record(&req.as_of, When::At(at), &evidence).unwrap();
            let view =
                RightsView::record(&projector, &ledger, &req, &store, &register, cut).unwrap();
            let answer = view.query(&request);
            assert_eq!(answer.permission, Permission::Unresolved);
            assert!(!answer.exhausted);
            if region == "US" {
                assert_eq!(answer.connectivity, Connectivity::Unresolved);
            } else {
                let Connectivity::Path(path) = answer.connectivity else {
                    panic!("missing through path")
                };
                assert_eq!(path.len(), 1);
                assert_eq!(path[0].span, bridge);
            }
        }
        eprintln!(
            "Excluding section {foreign} removed the end-to-end path without awarding a right"
        );
    }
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
fn withdrawn_instrument_matters_only_in_the_turns_support() {
    let (set, store) = structural();
    let access = Grant(Cell::new(true));
    let empty = query(&set, &access, &store, &ledger(vec![]), 1).unwrap();
    let (turn, _, _) = pair(&empty);
    let (window, chart_id) = chart();
    let prior = InstrumentRef::new(hash(b"prior chart no longer on file"));
    let mut writer = instruments();
    let bounds = writer[&chart_id];
    assert!(writer.insert(prior, bounds).is_none());
    let support = |id, instrument, parents| {
        let mut c = turn_claim(id, turn, (window, instrument), parents, vec![scan()]);
        c.attr = AttrKey::new("independent_support").unwrap();
        c
    };
    let source = support(1, prior, vec![]);
    let copy = support(2, chart_id, vec![source.id]);
    let build = |parents| {
        let selected = turn_claim(3, turn, chart(), parents, vec![scan()]);
        let mut saved = Ledger::empty(hash(b"prior chart cut"));
        saved
            .admit(
                vec![source.clone(), copy.clone(), selected],
                Evidence {
                    instruments: &writer,
                    lags: &BTreeMap::new(),
                },
            )
            .unwrap();
        saved
    };
    let separate = build(vec![]);
    let derived = build(vec![copy.id]);
    let validity = Evidence {
        instruments: &instruments(),
        lags: &BTreeMap::new(),
    };
    let turns = |ledger| super::turn_view(&set.narn, &set.admitted, ledger, T0 + DAY, validity);
    assert_eq!(
        turns(&separate).unwrap().turns[&turn],
        Traversability::Traversable
    );
    assert_eq!(turns(&derived), Err(super::TraversalFault::ValidTime));
    // Even with its instrument absent, the source's higher admission
    // must win. Its computed obligations alone would appear Open.
    let mut private = derived.clone();
    private
        .claims_map_mut()
        .get_mut(&source.id)
        .unwrap()
        .admissibility = super::Admissibility::Admitted(LicenceLane::Private);
    assert!(matches!(
        turns(&private),
        Err(super::TraversalFault::Ceiling(fault)) if fault.lane == LicenceLane::Private
    ));
    assert!(matches!(
        query(&set, &access, &store, &private, 1),
        Err(ProjectFault::Ceiling(fault)) if fault.lane == LicenceLane::Private
    ));
    let leg = frr_claim::HalfOpenCivil::new(UtcMillis::new(T0 + DAY), UtcMillis::new(T0 + 2 * DAY))
        .unwrap();
    for window in [None, Some(leg)] {
        let view = query_window(&set, &access, &store, &separate, 1, window).unwrap();
        assert_eq!(view.connections().turns[&turn], Traversability::Traversable);
        assert_eq!(
            query_window(&set, &access, &store, &derived, 1, window),
            Err(ProjectFault::ReleaseMismatch)
        );
    }
    eprintln!(
        "at an instant and across a leg, a missing date witness on a grandparent blocks only dependent turns"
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
    let restricted = book(vec![confidential, copied]);
    let denied = query(&set, &grant, &store, &restricted, 1).unwrap_err();
    assert_eq!(denied.code().raw(), 330);
    let missing = Evidence {
        instruments: &BTreeMap::new(),
        lags: &BTreeMap::new(),
    };
    assert!(matches!(
        super::turn_view(&set.narn, &set.admitted, &restricted, T0 + DAY, missing),
        Err(super::TraversalFault::Ceiling(fault)) if fault.code().unwrap().raw() == 330
    ));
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

/// Exercise the actual release pin, physical projection, ledger and
/// qualification checks. The decisions here are test inputs only.
struct OperatingGrant {
    request: frr_net::rights::view::Request,
    register: frr_net::rights::graph::Register,
    substitute: frr_net::schema::FacilityId,
    claims: Vec<NetClaim>,
    determination: NetClaim,
    claim: NetClaim,
    authority: frr_net::rights::graph::Grant,
}

fn operating_grant(
    turn: Turn,
    span: SpanRef,
    terms: (ValidWindow, InstrumentRef),
) -> OperatingGrant {
    use frr_net::{
        rights::{
            graph::{Basis, Grant as Authority, Operation, Register, Rule, Site},
            view::Request,
        },
        schema::{
            FacilityId, Jurisdiction, PartyId, PointRef, Restriction, Right, RightId, RightKind,
            TrScope,
            rights::{
                DirectedSpan, EndpointBasis, EndpointConstraint, EndpointPair, OperatingAction,
                TravelDirection,
            },
        },
    };
    let request = Request {
        carrier: PartyId::new_checked(9),
        shipper: None,
        endpoints: EndpointPair {
            origin: FacilityId::new(100),
            destination: FacilityId::new(200),
        },
        traffic: "grain".to_owned(),
        action: OperatingAction::Setout,
        budget: 2,
    };
    let mut register = Register::default();
    let mut claims = vec![service(1, turn, span, "InService")];
    let substitute = FacilityId::new(201);
    let gate = |s| PointRef::new(span.link(), s, span.track(), None).unwrap();
    for (id, f, s) in [
        (2, request.endpoints.origin, span.start()),
        (3, request.endpoints.destination, span.end()),
        (6, substitute, span.end()),
    ] {
        let mut c = turn_claim(id, turn, chart(), vec![], vec![scan()]);
        let site = Site {
            at: gate(s),
            country: Jurisdiction::Us,
            evidence: c.id,
        };
        c.subject = Subject::Facility(f);
        c.attr = AttrKey::new("facility_binding").unwrap();
        c.value = ClaimValue::Exact(NetValue::Hash(site.digest()));
        register.site(f, site).unwrap();
        claims.push(c);
    }
    let mut d = turn_claim(4, turn, chart(), vec![], vec![scan()]);
    let mut c = turn_claim(5, turn, terms, vec![d.id], vec![]);
    let right = Right {
        id: RightId::new(95),
        holder: request.carrier,
        grantor: None,
        kind: RightKind::TrackageRights {
            scope: TrScope::Local,
        },
        scope: vec![span],
        time: c.time.clone(),
        instrument: Some(terms.1),
        restrictions: vec![
            Restriction::TrafficClass {
                allowed: vec![request.traffic.clone()],
            },
            Restriction::Direction {
                with_increasing_s: true,
            },
            Restriction::EndpointRelation {
                basis: EndpointBasis::Shipment,
                origin: gate(span.start()),
                destination: gate(span.end()),
            },
        ],
    };
    d.subject = Subject::Right(right.id);
    d.attr = AttrKey::new("right_determination").unwrap();
    d.value = ClaimValue::Exact(NetValue::Hash(hash(&right.canonical_bytes())));
    c.subject = d.subject;
    c.attr = AttrKey::new("right").unwrap();
    let authority = Authority {
        right,
        basis: Basis::Instrument(Rule::Determination(d.id)),
        evidence: c.id,
        operation: Some(Operation {
            from_to: request.endpoints,
            route: vec![DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            }],
            commercial: Some(request.carrier),
            endpoints: vec![EndpointConstraint {
                basis: EndpointBasis::Shipment,
                endpoints: request.endpoints,
            }],
            passage_length: Some(span.length()),
        }),
    };
    c.value = ClaimValue::Exact(NetValue::Hash(authority.digest()));
    OperatingGrant {
        request,
        register,
        substitute,
        claims,
        determination: d,
        claim: c,
        authority,
    }
}

#[test]
fn record_rights_use_the_projectors_unbounded_witness() {
    use frr_net::rights::{
        Cut, When, parity as rights,
        view::{Permission, Predicate, RightsRead, RightsView},
    };
    let (set, store) = structural_for(&[READ_SCOPE, rights::READ_SCOPE]);
    let access = Grant(Cell::new(true));
    let empty = query(&set, &access, &store, &ledger(vec![]), 1).unwrap();
    let (turn, span, _) = pair(&empty);
    let instant = midnight(1);
    let at = UtcMillis::new(T0 + DAY);
    let mut req = record(ADMITTED_AT);
    req.attrs.0 = NarnProjector::traversal_attributes();
    req.selection = NetSelection::ValidAt { t: instant.clone() };

    // The grant alone has a witnessed end. The chart, both facilities
    // and the determination cover both queries without using a witness.
    let witness = super::ClaimId::from_digest(hash(b"end-of-right witness"));
    let end = TimeBound::Unbounded { witness };
    let instrument = InstrumentRef::new(hash(b"open-ended grant"));
    let window = ValidWindow::new(chart().0.start(), end).unwrap();
    let OperatingGrant {
        request,
        mut register,
        mut claims,
        determination,
        claim,
        authority,
        ..
    } = operating_grant(turn, span, (window, instrument));
    register.grant(authority).unwrap();
    claims.extend([determination, claim]);
    let mut sources = instruments();
    sources.insert(
        instrument,
        InstrumentEvidence {
            operative: true,
            start: Some(window.start()),
            end: Some(end),
        },
    );
    let validity = Evidence {
        instruments: &sources,
        lags: &BTreeMap::new(),
    };
    let mut ledger = Ledger::empty(hash(b"dated fixture genesis"));
    ledger.admit(claims, validity).unwrap();
    let missing = FixtureEvidence::new();
    let mut anchored = FixtureEvidence::new();
    anchored.insert_unbounded_witness(witness, req.as_of.anchor());
    let mut stale = FixtureEvidence::new();
    stale.insert_unbounded_witness(
        witness,
        super::AnchorRef::from_digest(hash(b"other anchor")),
    );
    let readers = [
        ("missing", &missing),
        ("anchored", &anchored),
        ("stale", &stale),
    ];
    let journey = frr_claim::HalfOpenCivil::new(at, UtcMillis::new(T0 + 2 * DAY)).unwrap();
    for when in [When::At(at), When::During(journey)] {
        for (bound, evidence) in readers {
            let mut projector = interpreted(&set, &access);
            projector.carrier.valid_at = Some(ValidAtInputs {
                instant: &instant,
                at,
                evidence,
                validity,
            });
            let expected = RightsRead {
                projector: &projector,
                ledger: &ledger,
                projection: &req,
                snapshots: &store,
                registry: &register,
                when,
                service: &request,
                taint: &Taint::default(),
            }
            .read()
            .unwrap()
            .answer;
            if bound == "anchored" {
                assert_eq!(expected.permission, Permission::Supported);
                assert_eq!(expected.legs.len(), 1);
            } else {
                assert_eq!(expected.permission, Permission::Unresolved);
                assert!(expected.legs.is_empty());
                assert!(
                    expected
                        .findings
                        .iter()
                        .any(|f| f.predicate == Predicate::Validity)
                );
            }
            for (caller, input) in readers {
                let cut = Cut::record(&req.as_of, when, input).unwrap();
                let answer = RightsView::record(&projector, &ledger, &req, &store, &register, cut)
                    .unwrap()
                    .query(&request);
                assert_eq!(
                    answer, expected,
                    "{when:?} projector={bound} caller={caller}"
                );
            }
        }
    }
    eprintln!(
        "18 direct reads matched six bound service queries at the instant and over the whole leg"
    );
}

#[test]
fn rights_record_rechecks_ledger_authority_and_entire_traversal() {
    use frr_net::{
        rights::{
            Cut, When,
            graph::{Fault, Register, Rule},
            parity as rights,
            view::{Origin, Permission, Predicate, RightsView},
        },
        schema::RightId,
    };
    let (set, store) = structural_for(&[READ_SCOPE, rights::READ_SCOPE]);
    let access = Grant(Cell::new(true));
    let empty = query(&set, &access, &store, &ledger(vec![]), 1).unwrap();
    let (turn, span, _) = pair(&empty);
    let mut projector = interpreted(&set, &access);
    let instant = midnight(1);
    let evidence = FixtureEvidence::new();
    let at = UtcMillis::new(T0 + DAY);
    let mut req = record(ADMITTED_AT);
    req.attrs.0 = NarnProjector::traversal_attributes();
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    let validity = Evidence {
        instruments: &instruments(),
        lags: &BTreeMap::new(),
    };
    projector.carrier.valid_at = Some(ValidAtInputs {
        instant: &instant,
        at,
        evidence: &evidence,
        validity,
    });
    let OperatingGrant {
        request,
        mut register,
        mut claims,
        substitute,
        authority,
        determination: d,
        claim: c,
    } = operating_grant(turn, span, chart());
    let determination = claims.len();
    claims.extend([d.clone(), c.clone()]);
    let mut enrolled = register.clone();
    enrolled.grant(authority.clone()).unwrap();
    let read = |ledger: &Ledger, grants: &Register, when| {
        let cut = Cut::record(&req.as_of, when, &evidence).unwrap();
        RightsView::record(&projector, ledger, &req, &store, grants, cut).map(|v| v.query(&request))
    };
    let start = When::At(at);
    let leg =
        When::During(frr_claim::HalfOpenCivil::new(at, UtcMillis::new(T0 + 2 * DAY)).unwrap());
    let baseline = book(claims.clone());
    let instant = read(&baseline, &enrolled, start).unwrap();
    let journey = read(&baseline, &enrolled, leg).unwrap();
    assert_eq!(instant.permission, Permission::Supported);
    assert_eq!(journey.permission, Permission::Supported);
    assert!(matches!(journey.origin, Origin::Record(_)));
    assert_ne!(instant.origin, journey.origin);
    assert_eq!(journey.legs[0].rule, Some(Rule::Determination(d.id)));
    assert_eq!(journey.legs[0].evidence, c.id);
    assert_eq!(journey.legs[0].when, leg);
    assert_eq!(journey.legs[0].passage_length, Some(span.length()));
    assert_eq!(journey.legs[0].restrictions, authority.right.restrictions);
    assert_eq!(
        journey.legs[0].endpoint_constraints[0].endpoints,
        request.endpoints
    );
    let mut swapped = request.clone();
    swapped.endpoints.destination = substitute;
    let cut = Cut::record(&req.as_of, leg, &evidence).unwrap();
    let refused = RightsView::record(&projector, &baseline, &req, &store, &enrolled, cut)
        .unwrap()
        .query(&swapped);
    assert_eq!(refused.origin, journey.origin);
    assert_eq!(refused.physical, journey.physical);
    assert_eq!(refused.permission, Permission::OutsideScope);
    assert_eq!(refused.findings[0].predicate, Predicate::LegEndpoints);
    assert!(refused.legs.is_empty());
    assert_eq!(
        read(&baseline, &enrolled, When::At(UtcMillis::new(T0 + DAY + 1))),
        Err(Fault::Clock)
    );
    let mut changed = authority;
    changed.operation.as_mut().unwrap().commercial = None;
    register.grant(changed).unwrap();
    assert_eq!(read(&baseline, &register, leg), Err(Fault::Evidence));
    let mut no_right = claims.clone();
    no_right.pop();
    assert_eq!(read(&book(no_right), &enrolled, start), Err(Fault::Ledger));
    let bad = |f: fn(&mut NetClaim)| {
        let mut rows = claims.clone();
        f(&mut rows[determination]);
        assert_eq!(read(&book(rows), &enrolled, leg), Err(Fault::Evidence));
    };
    bad(|d| d.subject = Subject::Right(RightId::new(96)));
    bad(|d| d.admissibility = super::Admissibility::Admitted(LicenceLane::Private));
    let mut inherited = claims.clone();
    let source = claim(
        61,
        Subject::Right(RightId::new(95)),
        "docket",
        EvidenceClass::Reported,
        Taint::new(BTreeSet::new(), true, BTreeSet::new()),
    );
    inherited[determination].provenance =
        turn_claim(8, turn, chart(), vec![source.id], vec![]).provenance;
    inherited.push(source);
    assert_eq!(read(&book(inherited), &enrolled, leg), Err(Fault::Evidence));
    let mut looped = claims.clone();
    looped[determination].provenance = turn_claim(7, turn, chart(), vec![c.id], vec![]).provenance;
    assert_eq!(read(&book(looped), &enrolled, leg), Err(Fault::Evidence));
    let mut superseded = claims;
    let mut replacement = c.clone();
    replacement.id = super::ClaimId::from_digest(hash(b"new grant"));
    replacement.supersedes = Some(c.id);
    superseded.push(replacement);
    assert_eq!(read(&book(superseded), &enrolled, leg), Err(Fault::Ledger));
    access.0.set(false);
    assert_eq!(read(&baseline, &enrolled, start), Err(Fault::Evidence));
    eprintln!(
        "record query checked chart, authority, facilities and path, rejected substituted, hidden, superseded and cyclic evidence and revoked access"
    );
}

/// The reporting period and the physical release have separate clocks.
/// Neither a valid filing nor net.project grants a net.rights read.
#[test]
fn rights_pairing_resolves_both_release_reads_and_source_spans() {
    use frr_net::{
        coverage,
        rights::{
            Cut, When, graph,
            parity::{self, Allocation, Binding, Release, Request, Roster, Verdict},
            parties::Parties,
        },
    };
    let table = frr_ingest::r1::workbook::R1Workbook::open(include_bytes!(
        "../../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx"
    ))
    .unwrap()
    .mileage()
    .unwrap();
    let id = |tag| super::ClaimId::from_digest(hash(&[tag]));
    let roster = Roster {
        respondent: "BNSF".into(),
        year_end: CivilDate::new(2025, 12, 31).unwrap(),
        revision: table.rows[0].filing.revision,
        authority: id(1),
        bindings: vec![Binding {
            mark: "BNSF".into(),
            respondent: "BNSF".into(),
            from: CivilDate::new(2025, 1, 1).unwrap(),
            until: CivilDate::new(2026, 1, 1).unwrap(),
            arcs: BTreeSet::new(),
            evidence: id(2),
        }],
    };
    let request = Request {
        filing: &table,
        roster: &roster,
        allocation: &Allocation::default(),
    };
    let mut req = record(ADMITTED_AT);
    req.selection = NetSelection::AsKnown;
    let ledger = ledger(vec![]);
    let access = Grant(Cell::new(true));
    let (set, _) = structural_for(&[READ_SCOPE, parity::READ_SCOPE, coverage::READ_SCOPE]);
    let p = interpreted(&set, &access);
    let compare = |projector: &NarnProjector<'_>| {
        parity::project(
            &request,
            &[Release {
                projector,
                ledger: &ledger,
                request: &req,
                assignments: &[],
            }],
        )
    };
    let report = compare(&p).unwrap();
    assert!(report.admitted_narn);
    assert_eq!(&report.release, p.carrier.lines);
    assert_eq!(report.cells.len(), 403);
    assert_eq!(report.vintage_gap_ms, ADMITTED_AT - 10 - T0);
    assert_eq!(report.verdict, Verdict::Fail);
    let evidence = FixtureEvidence::new();
    let cut = Cut::record(&req.as_of, When::At(UtcMillis::new(T0 + DAY)), &evidence).unwrap();
    let mut time = claim(
        100,
        Subject::Right(frr_net::schema::RightId::new(1)),
        "observation",
        EvidenceClass::Reported,
        Taint::default(),
    )
    .time;
    time.first_known.first_with = p.carrier.lines.clone();
    time.first_known.retrieved_at = UtcMillis::new(ADMITTED_AT - 10);
    time.valid.window = chart().0;
    let observations: BTreeMap<_, _> = p
        .pin
        .lines
        .rows
        .iter()
        .enumerate()
        .map(|(n, a)| {
            (
                u32::try_from(a.arc).unwrap(),
                (time.clone(), id(u8::try_from(n).unwrap())),
            )
        })
        .collect();
    let parties = Parties::default();
    let lookup = |projector: &NarnProjector<'_>| {
        graph::from_narn(projector, &req, &parties, cut, &observations)
    };
    let candidates = lookup(&p).unwrap();
    assert!(candidates.rights.is_empty());
    assert!(!candidates.unresolved.is_empty());
    let (without, _) = structural_for(&[READ_SCOPE, coverage::READ_SCOPE]);
    let omitted = interpreted(&without, &access);
    assert!(compare(&omitted).is_err());
    assert!(matches!(lookup(&omitted), Err(graph::Fault::Evidence)));
    access.0.set(false);
    assert!(compare(&p).is_err());
    assert!(matches!(lookup(&p), Err(graph::Fault::Evidence)));
    eprintln!(
        "{} parity cells on structural excerpt, {} unattributed roles, denied omitted use and revoked access",
        report.cells.len(),
        candidates.unresolved.len()
    );
}

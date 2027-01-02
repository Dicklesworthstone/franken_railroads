//! BD-0040. Filing observations are real excerpts. All decisions, scope
//! evidence and operating scenarios below are test inputs only.
use frr_claim::{AsOf, FixtureEvidence, InformationCut};
use frr_core::{
    ContentHash,
    ids::AnchorRef,
    key::{Sha256, SnapshotId},
    lane::SrcId,
    time::{CivilDate, UtcMillis, witness::RecordStamp},
};
use frr_ingest::{CanonicalRow, CanonicalTable, form55};
use frr_net::{
    rights::{
        Cut, When,
        parties::{ControlDecision, Observation, Parties, Resolution},
    },
    schema::{
        ClaimId, FirstKnown, InstrumentRef, Jurisdiction, LegalEntityRef, MarkAlias, NetTime,
        PartyRelation, ReleaseId, ReportingMark, TimeBound, ValidBasis, ValidSpan, ValidWindow,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "rights/m0.rs"]
mod m0;

fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}
fn instant(t: i64) -> UtcMillis {
    UtcMillis::new(t)
}
fn id(n: u8) -> ClaimId {
    ClaimId::from_digest(ContentHash::hash(&[b'r', n]))
}
fn anchor() -> AnchorRef {
    AnchorRef::from_digest(ContentHash::hash(b"rights-test"))
}
fn knowledge(t: i64) -> AsOf {
    AsOf::new(anchor(), instant(t), InformationCut::TwinRecord, None)
}
fn clock(src: ReleaseId, a: i64, b: i64, known: i64) -> NetTime {
    NetTime {
        valid: ValidSpan {
            window: ValidWindow::new(TimeBound::Exact(instant(a)), TimeBound::Exact(instant(b)))
                .unwrap(),
            start_basis: ValidBasis::Unknown,
            end_basis: ValidBasis::Unknown,
        },
        first_known: FirstKnown {
            last_without: None,
            first_with: src,
            retrieved_at: instant(known),
            reconstructed: false,
        },
        published: None,
        recorded: RecordStamp::new_checked(instant(known), anchor()),
    }
}
fn mark(s: &str) -> ReportingMark {
    ReportingMark(s.to_owned())
}

#[test]
fn reporting_month_is_neither_a_legal_alias_nor_authority() {
    let bytes = include_bytes!("../../../fixtures/ingest/SRC-US-028/1.0/input.csv");
    let input = form55::interpret(bytes).unwrap();
    let rows: Vec<_> = input
        .rows
        .into_iter()
        .filter(|r| {
            r.support.year == 2025
                && r.support.month == 12
                && matches!(r.support.railroad.as_str(), "LAJ" | "BNSF")
        })
        .collect();
    assert_eq!(rows.len(), 2);
    let table = CanonicalTable::new(rows);
    let src = release("SRC-US-028", 1);
    let date = |y, m| {
        CivilDate::new(y, m, 1)
            .unwrap()
            .start_of_day()
            .unwrap()
            .get()
    };
    let (a, b) = (date(2025, 12), date(2026, 1));
    let obs: BTreeMap<_, _> = table
        .rows
        .iter()
        .map(|row| {
            (
                row.support.clone(),
                Observation {
                    time: clock(src.clone(), a, b, b),
                    claim: ClaimId::from_digest(row.row_hash()),
                    country: Jurisdiction::Us,
                },
            )
        })
        .collect();
    let book = Parties::from_form55(&table, &obs).unwrap();
    let now = knowledge(b);
    let then = knowledge(b - 1);
    let evidence = FixtureEvidence::new();
    let at = |t| Cut::record(&now, When::At(instant(t)), &evidence).unwrap();
    let lookup = |s| match book.resolve(&src, &mark(s), at(a)).resolution {
        Resolution::Known(p) => p,
        other => panic!("FRA {s} {other:?}"),
    };
    let (laj, bnsf) = (lookup("LAJ"), lookup("BNSF"));
    assert_ne!(laj, bnsf);
    let child = book.get(laj).unwrap();
    assert_eq!(child.relations[0].value, PartyRelation::SubsidiaryOf(bnsf));
    assert!(child.legal_entity.is_none());
    assert!(
        book.groups()
            .iter()
            .any(|g| g.group != bnsf && g.members.iter().any(|v| v.value == laj))
    );
    let old = Cut::record(&then, When::At(instant(a)), &evidence).unwrap();
    for finding in [
        book.resolve(&release("SRC-NA-001", 1), &mark("BNSF"), at(a)),
        book.resolve(&src, &mark("BNSF"), at(b)),
        book.resolve(&src, &mark("BNSF"), old),
    ] {
        assert_eq!(finding.resolution, Resolution::Unresolved);
        assert!(finding.evidence.is_empty())
    }
    let mut wrong = obs;
    wrong.values_mut().next().unwrap().time.valid.window =
        ValidWindow::new(TimeBound::Exact(instant(a)), TimeBound::Open).unwrap();
    assert!(Parties::from_form55(&table, &wrong).is_err());
    eprintln!("FRA LAJ {laj:?}, BNSF {bnsf:?}, reporting only, no cross-source or future alias");
}

fn decision(key: &str, n: u8) -> ControlDecision {
    ControlDecision {
        entity: LegalEntityRef(key.to_owned()),
        name: key.to_owned(),
        instrument: InstrumentRef::new(ContentHash::hash(key.as_bytes())),
        observation: Observation {
            time: clock(release("SRC-US-071", n), 0, 100, 1),
            claim: id(n),
            country: Jurisdiction::Us,
        },
    }
}

#[test]
fn affiliates_distinct() {
    let mut book = Parties::default();
    let a = book.control(decision("test-parent", 1)).unwrap();
    let b = book.control(decision("test-subsidiary", 2)).unwrap();
    assert_ne!(a, b);
    book.relate(
        a,
        PartyRelation::ParentOf(b),
        &decision("test-parent", 1).observation,
    )
    .unwrap();
    let src = release("SRC-NA-001", 3);
    for (party, n) in [(a, 1), (b, 2)] {
        book.alias(
            src.clone(),
            MarkAlias {
                mark: mark("SHARED"),
                party,
                time: clock(src.clone(), 0, 100, 2),
                evidence: id(n),
            },
        )
        .unwrap();
    }
    let evidence = FixtureEvidence::new();
    let now = knowledge(2);
    let cut = Cut::record(&now, When::At(instant(50)), &evidence).unwrap();
    let both = book.resolve(&src, &mark("SHARED"), cut);
    assert_eq!(both.evidence, BTreeSet::from([id(1), id(2)]));
    assert_eq!(book.decisions(a)[0].entity.0, "test-parent");
    assert_eq!(book.decisions(b)[0].entity.0, "test-subsidiary");
    assert_eq!(
        book.get(a).unwrap().relations[0].value,
        PartyRelation::ParentOf(b)
    );
    assert_eq!(
        book.resolve(&release("SRC-NA-001", 4), &mark("SHARED"), cut)
            .resolution,
        Resolution::Unresolved
    );
    eprintln!("distinct parties {a:?} {b:?}, shared mark {both:?}");
    assert_eq!(both.resolution, Resolution::Conflicted);
    let mut line = arc(1, "US-IA", "1");
    line.owner_candidates = vec!["PARENT".into()];
    line.trackage_rights = vec!["SUB".into()];
    let time = clock(src.clone(), 0, 100, 1);
    for (party, name, n) in [(a, "PARENT", 1), (b, "SUB", 2)] {
        book.alias(
            src.clone(),
            MarkAlias {
                party,
                mark: mark(name),
                time: time.clone(),
                evidence: id(n),
            },
        )
        .unwrap();
    }
    let mut candidates = Candidates::default();
    candidates
        .observe(&book, cut, &line, way(1, 1, 2, 1000), &time, id(5))
        .unwrap();
    let mut reg = Register::default();
    for g in candidates.rights {
        reg.grant(g).unwrap()
    }
    assert_eq!(reg.rights().count(), 2);
    assert!(
        reg.rights()
            .any(|g| g.right.holder == a && matches!(g.right.kind, RightKind::Role(_)))
    );
    assert!(
        reg.rights().any(
            |g| g.right.holder == b && matches!(g.right.kind, RightKind::TrackageRights { .. })
        )
    );
}

use frr_core::quantity::{Mm, Rational};
use frr_ingest::{
    narn::{NarnArc, NarnNode, miles_mm},
    r1::{self, FiledLine, Schedule, workbook::R1Workbook},
};
use frr_net::{
    coverage::{Attribution, RespondentState},
    rights::parity::{
        self, Address, Allocation, Area, Binding, Class, Excerpt, Fault, OneRoad, Report, Request,
        Roster, Share, Unsupported, Verdict,
    },
    schema::{NativeKey, SourceKey, SourceMeasureRange},
};

const T0: i64 = 1_767_225_600_000;
fn integer(n: i128) -> Rational {
    Rational::from_integer(n)
}
fn distance(n: &str) -> u64 {
    u64::try_from(miles_mm(n).unwrap()).unwrap()
}

fn key(n: u32) -> SourceKey {
    SourceKey {
        release: release("SRC-NA-001", 11),
        key: NativeKey::FraArc(n),
    }
}

fn filing() -> CanonicalTable<FiledLine> {
    use std::sync::OnceLock;
    static BOOK: OnceLock<CanonicalTable<FiledLine>> = OnceLock::new();
    BOOK.get_or_init(|| {
        R1Workbook::open(include_bytes!(
            "../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx"
        ))
        .unwrap()
        .mileage()
        .unwrap()
    })
    .clone()
}
fn binding(mark: &str, person: &str) -> Binding {
    Binding {
        mark: mark.into(),
        respondent: person.into(),
        from: CivilDate::new(2025, 1, 1).unwrap(),
        until: CivilDate::new(2026, 1, 1).unwrap(),
        arcs: BTreeSet::new(),
        evidence: id(83),
    }
}
fn roster() -> Roster {
    Roster {
        respondent: "BNSF".into(),
        year_end: CivilDate::new(2025, 12, 31).unwrap(),
        revision: filing().rows[0].filing.revision,
        authority: id(82),
        bindings: vec![binding("BNSF", "BNSF")],
    }
}

// Construct source-shaped controls independently of the mapping engine.
// A row here is synthetic and cannot provide a production projection.
fn arc(n: u32, state: &str, miles: &str) -> NarnArc {
    let (country, code) = state.split_once('-').unwrap();
    let fips = match code {
        "AL" => "01",
        "AZ" => "04",
        "AR" => "05",
        "CA" => "06",
        "CO" => "08",
        "ID" => "16",
        "IL" => "17",
        "IA" => "19",
        "KS" => "20",
        "LA" => "22",
        "MN" => "27",
        "MS" => "28",
        "MO" => "29",
        "MT" => "30",
        "NE" => "31",
        "NM" => "35",
        "ND" => "38",
        "OK" => "40",
        "OR" => "41",
        "SD" => "46",
        "TN" => "47",
        "TX" => "48",
        "WA" => "53",
        "WI" => "55",
        "WY" => "56",
        _ => "",
    };
    let a = i64::from(n);
    NarnArc {
        arc: a,
        object_id: a,
        from_node: 2 * a,
        to_node: 2 * a + 1,
        country: country.into(),
        state: Some(code.into()),
        state_fips: (!fips.is_empty()).then(|| fips.into()),
        county_fips: None,
        state_county_fips: None,
        fra_district: None,
        owner_candidates: vec!["BNSF".into()],
        trackage_rights: vec![],
        division: None,
        subdivision: None,
        branch: None,
        yard: None,
        passenger: None,
        stracnet: None,
        tracks: Some(1),
        net: Some("M".into()),
        miles: Some(miles.into()),
        length_mm: miles_mm(miles),
        km: None,
        timezone: None,
        paths: vec![vec![
            ["-96".into(), "41".into()],
            ["-95".into(), "41".into()],
        ]],
    }
}
fn vertices(rows: &[NarnArc]) -> CanonicalTable<NarnNode> {
    let mut points = BTreeMap::new();
    for a in rows {
        for (i, node) in [a.from_node, a.to_node].into_iter().enumerate() {
            points.entry(node).or_insert_with(|| NarnNode {
                node,
                object_id: node,
                country: a.country.clone(),
                state: a.state.clone(),
                state_fips: a.state_fips.clone(),
                county_fips: None,
                state_county_fips: None,
                fra_district: None,
                passenger: None,
                passenger_station: None,
                boundary: Some(0),
                point: a.paths[0][i].clone(),
            });
        }
    }
    CanonicalTable::new(points.into_values().collect())
}
fn observe(rows: Vec<NarnArc>, alloc: Allocation, gaps: &[Attribution]) -> Report {
    let nodes = vertices(&rows);
    let lines = CanonicalTable::new(rows);
    let network = Excerpt {
        lines: (&release("SRC-NA-001", 11), &lines),
        nodes: (&release("SRC-NA-002", 12), &nodes),
        capture: [instant(T0 + 22), instant(T0 + 89)],
        assignments: gaps,
    };
    let result = network
        .compare(&Request {
            filing: &filing(),
            roster: &roster(),
            allocation: &alloc,
        })
        .unwrap();
    assert!(!result.admitted_narn);
    assert_eq!(result.vintage_gap_ms, 22);
    result
}
fn map(rows: Vec<NarnArc>) -> Report {
    observe(rows, Allocation::default(), &[])
}
fn cell(report: &Report, area: Area, line: u16, column: char) -> &parity::Cell {
    &report.cells[&Address { area, line, column }]
}
fn bnsf(report: &Report, line: u16, c: char) -> &parity::Cell {
    cell(report, Area::System, line, c)
}
fn state<'a>(report: &'a Report, code: &str, c: char) -> &'a parity::Cell {
    report
        .cells
        .iter()
        .find(|(a, _)| matches!(&a.area,Area::State(s) if s==code) && a.column == c)
        .unwrap()
        .1
}

#[test]
fn bnsf_2025_known_answer() {
    let mut tr = arc(2, "CA-BC", "25");
    tr.owner_candidates.clear();
    tr.trackage_rights.push("BNSF".into());
    let mut idle = arc(3, "CA-BC", "16");
    idle.net = Some("X".into());
    let report = map(vec![arc(1, "CA-BC", "22"), tr, idle]);
    let parts = [11, 13, 14, 15, 16].map(|n| bnsf(&report, n, 'c').filed.unwrap());
    assert_eq!(parts, [22925, 4, 40, 31, 9858]);
    assert_eq!(parts.iter().sum::<u64>(), 32858);
    assert_eq!(bnsf(&report, 57, 'c').filed, Some(32858));
    assert_eq!(
        cell(&report, Area::IncludedCanada, 57, 'c').filed,
        Some(116)
    );
    assert_eq!(report.cells.len(), 21 * 7 + 32 * 8);
    for (c, miles) in [('b', 22), ('f', 25), ('g', 47), ('h', 16)] {
        let bc = state(&report, "CA-BC", c);
        assert_eq!(bc.filed, Some(miles));
        assert_eq!(bc.mapped, integer(i128::from(miles)));
        assert_eq!(bc.difference, Some(Rational::ZERO));
    }
    assert_eq!(bnsf(&report, 57, 'c').mapped, integer(47));
    assert_eq!(
        state(&report, "CA-SK", 'g').unsupported,
        Some(Unsupported::BlankFiling)
    );
    assert!(
        report
            .cells
            .iter()
            .all(|(a, c)| a.threshold() == c.threshold.is_some())
    );
    eprintln!(
        "{} STB checks {}, {parts:?}, BC 22+25=47 and 16 held out",
        Report::LABEL,
        report.identities
    );
}

#[test]
fn filed_arithmetic_first() {
    let mut rows = filing().rows;
    for line in &mut rows {
        if let Schedule::S700(track) = &mut line.schedule
            && line.line == 11
        {
            track.c_to_i[0] = Some(r1::Miles::parse("22926").unwrap());
        }
    }
    let broken = CanonicalTable::new(rows);
    let check = |f: &CanonicalTable<FiledLine>| {
        parity::project(
            &Request {
                filing: f,
                roster: &roster(),
                allocation: &Allocation::default(),
            },
            &[],
        )
    };
    assert!(matches!(check(&filing()), Err(Fault::Unpaired)));
    let Err(Fault::FiledArithmetic(bad)) = check(&broken) else {
        panic!("looked for a release before checking the filing")
    };
    eprintln!("filing discrepancy before pairing {:?}", bad.differences);
    assert!(
        bad.differences
            .iter()
            .any(|d| d.line == 11 && d.column == 'c' && d.calculated_miles == 22925)
    );
}

#[test]
fn filing_pair_uses_earliest_complete_capture_and_records_the_gap() {
    let window = |a, b| [instant(T0 + a), instant(T0 + b)];
    let w = window(2, 3);
    assert_eq!(
        parity::pair(instant(T0), [window(-1, 4), window(4, 7), w]).unwrap(),
        2
    );
    assert!(matches!(
        parity::pair(instant(T0), [window(-5, -2)]),
        Err(Fault::Unpaired)
    ));
    assert!(matches!(
        parity::pair(instant(T0), [w, w]),
        Err(Fault::AmbiguousVintage)
    ));
    assert!(matches!(
        parity::pair(instant(T0), [window(5, 4)]),
        Err(Fault::Source)
    ));
    let mut wrong = roster();
    wrong.revision = ContentHash::hash(b"another filing");
    let req = Request {
        filing: &filing(),
        roster: &wrong,
        allocation: &Allocation::default(),
    };
    assert!(matches!(
        parity::project(&req, &[]),
        Err(Fault::UnregisteredRespondent)
    ));
    eprintln!("straddling, pre-close, ambiguous and inverted captures cannot silently pair");
}

#[test]
fn tracks3_adds_c_d_e() {
    let mut main = arc(1, "US-IA", "10.125");
    main.tracks = Some(3);
    let report = map(vec![main]);
    for c in ['c', 'd', 'e'] {
        assert_eq!(bnsf(&report, 11, c).mapped, Rational::new(81, 8).unwrap());
    }
    assert_eq!(
        bnsf(&report, 11, 'i').mapped,
        Rational::new(243, 8).unwrap()
    );
    let mut rows = Vec::new();
    for (n, net) in ["S", "I", "O", "Y", "A", "R", "T", "F"]
        .into_iter()
        .enumerate()
    {
        let mut a = arc(n as u32 + 1, "US-IA", "1");
        a.net = Some(net.into());
        rows.push(a);
    }
    let other = map(rows);
    assert_eq!(
        ['f', 'g', 'h'].map(|c| bnsf(&other, 11, c).mapped),
        [integer(1), integer(2), integer(1)]
    );
    assert_eq!(other.excluded.len(), 4);
    eprintln!(
        "3 mains contribute once each, excluded {:?}",
        other.excluded
    );
}

#[test]
fn parallel_pair_one_road_evidence() {
    let a = arc(1, "US-IA", "12");
    let mut b = arc(2, "US-IA", "12");
    b.from_node = a.from_node;
    b.to_node = a.to_node;
    let both = map(vec![a.clone(), b.clone()]);
    assert_eq!(bnsf(&both, 11, 'c').mapped, integer(24));
    assert_eq!(
        both.diagnostics
            .iter()
            .filter(|d| d.class == Class::ParallelRepresentation && d.evidence.is_none())
            .count(),
        2
    );
    let permit = OneRoad {
        representative: key(1),
        parallel: key(2),
        evidence: id(8),
    };
    let single = observe(
        vec![b, a],
        Allocation {
            multiple_tracks: vec![permit],
            ..Allocation::default()
        },
        &[],
    );
    assert_eq!(bnsf(&single, 11, 'c').mapped, integer(12));
    assert_eq!(state(&single, "US-IA", 'b').mapped, integer(12));
    assert!(
        single
            .diagnostics
            .iter()
            .any(|d| d.arc == 2 && d.evidence == Some(id(8)))
    );
    eprintln!("24 miles retained without evidence, 12 with the one-road witness");
}

#[test]
fn cpkc_no_scope_to_attribution_residual() {
    let mut a = arc(1, "US-IA", "11");
    a.owner_candidates = vec!["CPKC".into()];
    let r = map(vec![a]);
    assert_eq!(bnsf(&r, 11, 'c').mapped, integer(0));
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.class == Class::RespondentAttribution && d.miles == integer(11))
    );
    eprintln!("unassigned CPKC mileage {:?}", r.diagnostics);
}

#[test]
fn trkrghts_with_rrowner_not_class5() {
    let mut a = arc(1, "US-IA", "9");
    a.trackage_rights = vec!["BNSF".into(), "BNSF".into()];
    let r = map(vec![a]);
    assert_eq!(bnsf(&r, 11, 'c').mapped, integer(9));
    assert_eq!(bnsf(&r, 16, 'c').mapped, integer(0));
    assert_eq!(state(&r, "US-IA", 'g').mapped, integer(9));
    assert_eq!(state(&r, "US-IA", 'f').mapped, integer(0));
    eprintln!("shared RROWNER and TRKRGHTS retained once");
}

#[test]
fn parity_mutants_fail() {
    let mut joint = arc(1, "CA-BC", "40");
    joint.owner_candidates.push("TEST-PARTNER".into());
    joint.tracks = Some(2);
    let mut idle = arc(2, "CA-BC", "16");
    idle.net = Some("X".into());
    let mut tr = arc(3, "CA-BC", "7");
    tr.owner_candidates.clear();
    tr.trackage_rights = vec!["BNSF".into()];
    let outside = arc(4, "MX-BJ", "11");
    let mut own = arc(5, "CA-BC", "2");
    own.tracks = Some(2);
    let rows = vec![joint, idle, tr, outside, own];
    let unknown = map(rows.clone());
    assert_eq!(
        state(&unknown, "CA-BC", 'b').unsupported,
        Some(Unsupported::JointAllocation)
    );
    assert_eq!(bnsf(&unknown, 11, 'c').mapped, integer(42));
    let report = observe(
        rows.clone(),
        Allocation {
            joint: BTreeMap::from([(
                key(1),
                Share {
                    fraction: Rational::new(1, 2).unwrap(),
                    evidence: id(77),
                },
            )]),
            ..Allocation::default()
        },
        &[],
    );
    assert_eq!(state(&report, "CA-BC", 'b').mapped, integer(22));
    assert_eq!(state(&report, "CA-BC", 'f').mapped, integer(27));
    assert_eq!(state(&report, "CA-BC", 'h').mapped, integer(16));
    // Change the source allocation for each plant, rebuild the carrier
    // and run the mapper again. Comparing two hand-picked integers would
    // never exercise the distinction between the two schedules.
    let faults = [
        ("double_count_canada", 57, 'c', 49, 98),
        ("fractional_joint_length", 11, 'c', 42, 22),
        ("owned_unoperated_in_operated", 4, 'g', 49, 65),
        ("extra_main_track", 11, 'e', 0, 42),
        ("foreign_mileage", 57, 'c', 49, 60),
        ("wrong_operating_class", 16, 'c', 7, 27),
    ];
    for (name, line, col, expected, wrong) in faults {
        let mut plant = rows.clone();
        match name {
            "double_count_canada" => {
                for a in rows.iter().filter(|a| a.country == "CA") {
                    let mut copy = a.clone();
                    copy.arc += 100;
                    copy.object_id += 100;
                    copy.from_node += 200;
                    copy.to_node += 200;
                    plant.push(copy);
                }
            }
            "fractional_joint_length" | "wrong_operating_class" => {
                plant[0].miles = Some("20".into());
                plant[0].length_mm = miles_mm("20");
                if name == "wrong_operating_class" {
                    plant[2].miles = Some("27".into());
                    plant[2].length_mm = miles_mm("27");
                }
            }
            "owned_unoperated_in_operated" => plant[1].net = Some("M".into()),
            "extra_main_track" => {
                plant[0].tracks = Some(3);
                plant[4].tracks = Some(3);
            }
            "foreign_mileage" => plant[3] = arc(4, "US-IA", "11"),
            _ => unreachable!(),
        }
        let corrupt = map(plant);
        let target = if line == 4 {
            state(&report, "CA-BC", col)
        } else {
            bnsf(&report, line, col)
        };
        let changed = if line == 4 {
            state(&corrupt, "CA-BC", col)
        } else {
            bnsf(&corrupt, line, col)
        };
        let filed = integer(i128::from(target.filed.unwrap()));
        assert_eq!(target.filed, changed.filed);
        assert_eq!(target.mapped, integer(expected), "{name}");
        assert_eq!(changed.mapped, integer(wrong), "{name}");
        assert_eq!(
            target.difference,
            Some(integer(expected).checked_sub(filed).unwrap()),
            "{name}"
        );
        assert_eq!(
            changed.difference,
            Some(integer(wrong).checked_sub(filed).unwrap()),
            "{name}"
        );
        assert_ne!(target.difference, changed.difference, "{name}");
        if matches!(name, "wrong_operating_class" | "extra_main_track") {
            assert_eq!(
                bnsf(&corrupt, 57, 'c').mapped,
                bnsf(&report, 57, 'c').mapped
            );
        }
        eprintln!(
            "{name}: baseline {expected}, plant {wrong}, residual {:?}",
            changed.difference
        );
    }
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.class == Class::OutsideScope && d.arc == 4)
    );
}

#[test]
fn threshold_can_fail() {
    let check = |s: &str| {
        bnsf(&map(vec![arc(1, "US-IA", s)]), 11, 'c')
            .threshold
            .unwrap()
    };
    assert_eq!(check("24300.5"), Verdict::Fail); // +6%
    assert_eq!(check("24071.25"), Verdict::WithinTarget);
    assert_eq!(check("24071.250001"), Verdict::Fail);
    assert_eq!(check("21778.75"), Verdict::WithinTarget);
    assert_eq!(check("21778.749999"), Verdict::Fail);

    // Replay a zero-error synthetic allocation across every reported
    // denominator. Move 200 miles from Montana to Texas, net zero.
    let table = filing();
    let mut rows = Vec::new();
    for r in &table.rows {
        let Schedule::S702(s) = &r.schedule else {
            continue;
        };
        if let (Some(code), Some(v)) = (s.region().unwrap(), s.b_to_i[0]) {
            let base = v.as_whole().unwrap();
            let shifted = match code {
                "US-MT" => base - 200,
                "US-TX" => base + 200,
                _ => base,
            };
            rows.push(arc(u32::from(r.line), code, &shifted.to_string()));
        }
    }
    let r = map(rows.clone());
    rows.reverse();
    assert_eq!(r, map(rows));
    assert_eq!(bnsf(&r, 11, 'c').threshold, Some(Verdict::WithinTarget));
    assert_eq!(bnsf(&r, 11, 'c').difference, Some(integer(0)));
    for st in ["US-MT", "US-TX"] {
        assert_eq!(state(&r, st, 'b').threshold, Some(Verdict::Fail));
    }
    assert_eq!(r.absolute_state_miles, integer(400));
    eprintln!(
        "pooled error 0, absolute state residual 400, per-state verdict {:?}",
        r.verdict
    );
    assert_eq!(r.verdict, Verdict::Fail);
}

#[test]
fn unavailable_coverage_residual_class() {
    let a = arc(1, "US-IA", "594");
    let assign = |from, to| Attribution {
        to: RespondentState {
            respondent: "BNSF".into(),
            state: "IA".into(),
        },
        key: key(1),
        range: SourceMeasureRange::new(Mm::new(distance(from)), Mm::new(distance(to))).unwrap(),
        unavailable: true,
    };
    let r = observe(
        vec![a],
        Allocation::default(),
        &[assign("10", "35"), assign("20", "40")],
    );
    assert_eq!(r.unavailable.len(), 1);
    let ia = state(&r, "US-IA", 'b');
    eprintln!("BD-0039 interval union 30, filing 594, measured {ia:?}");
    assert_eq!(ia.unavailable, integer(30));
    assert_eq!(ia.mapped, integer(564));
    assert_eq!(ia.difference, Some(integer(-30)));
    assert_eq!(ia.unexplained, Some(integer(0)));
    assert_eq!(ia.threshold, Some(Verdict::WithinTarget));
    assert!(ia.classes.contains(&Class::UnavailableCoverage));
    assert!(!ia.classes.contains(&Class::Unexplained));
    assert_eq!(bnsf(&r, 11, 'c').unavailable, integer(30));
}

#[test]
fn inconsistent_location_does_not_disappear_from_the_system() {
    let a = arc(1, "US-IA", "9");
    let mut v = vertices(std::slice::from_ref(&a)).rows;
    v[1].state = Some("WI".into());
    v[1].state_fips = Some("55".into());
    v[1].boundary = Some(1);
    let net = Excerpt {
        lines: (&release("SRC-NA-001", 11), &CanonicalTable::new(vec![a])),
        nodes: (&release("SRC-NA-002", 12), &CanonicalTable::new(v)),
        capture: [instant(T0); 2],
        assignments: &[],
    };
    let r = net
        .compare(&Request {
            filing: &filing(),
            roster: &roster(),
            allocation: &Allocation::default(),
        })
        .unwrap();
    assert_eq!(bnsf(&r, 11, 'c').mapped, integer(9));
    let s = state(&r, "US-IA", 'b');
    assert_eq!(s.unsupported, Some(Unsupported::NoStateAssignment));
    assert_eq!(s.threshold, Some(Verdict::Unsupported));
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.class == Class::StateAssignment)
    );
    eprintln!("IA/WI endpoint disagreement retained {:?}", r.diagnostics);
}

#[test]
fn parity_wording_lint() {
    let r = map(vec![arc(1, "US-IA", "594")]);
    assert!(Report::LABEL.contains("parity"));
    let words = format!("{} {r:?}", Report::LABEL).to_lowercase();
    assert!(!words.contains("reconcil"));
    for (address, c) in &r.cells {
        if c.difference.is_some_and(|x| x != integer(0)) {
            assert!(
                c.unsupported.is_some() || !c.classes.is_empty(),
                "{address:?}"
            );
        }
    }
    eprintln!("{}: {} cells checked", Report::LABEL, r.cells.len());
}

use frr_claim::HalfOpenCivil;
use frr_net::rights::{
    graph::{Basis, Candidates, Fault as EnrollmentFault, Grant, Operation, Register, Rule, Site},
    view::{Answer, Origin, Permission, Predicate, Request as Service, RightsView},
};
use frr_net::schema::{
    AnchorId, EndpointBasis, FacilityId, GeometryVersionId, Graph, HandoffStatus, Interchange,
    InterchangeId, InterchangeKind, Level, LinkBirthKey, LinkIdRegistry, LinkVersionRef, PartyId,
    PointRef, Restriction, Right, RightId, RightKind, Role, RoleSet, SpanRef, TrScope, TrackSlot,
    rights::{DirectedSpan, EndpointConstraint, EndpointPair, OperatingAction, TravelDirection},
};
use frr_net::traversal::Turn;

fn party(n: u64) -> PartyId {
    PartyId::new_checked(n)
}
fn port(n: u128) -> FacilityId {
    FacilityId::new(n)
}
fn ends(a: u128, b: u128) -> EndpointPair {
    EndpointPair {
        origin: port(a),
        destination: port(b),
    }
}
fn stop(n: u128) -> AnchorId {
    AnchorId::new(n)
}
fn point(span: SpanRef, end: bool) -> PointRef {
    PointRef::new(
        span.link(),
        if end { span.end() } else { span.start() },
        span.track(),
        None,
    )
    .unwrap()
}
fn way(n: u64, from: u128, to: u128, length: u64) -> SpanRef {
    let key = LinkBirthKey::generated(
        SnapshotId(Sha256([3; 32])),
        stop(from),
        stop(to),
        n,
        Mm::ZERO,
        Mm::new(length),
    )
    .unwrap();
    SpanRef::linear(
        LinkVersionRef {
            link: LinkIdRegistry::default().mint(&key).unwrap(),
            geometry_version: GeometryVersionId::new(ContentHash::hash(&n.to_be_bytes())),
        },
        Mm::ZERO,
        Mm::new(length),
        TrackSlot::Corridor,
    )
    .unwrap()
}

struct Junction {
    network: Graph,
    turns: BTreeSet<Turn>,
    register: Register,
    a: SpanRef,
    b: SpanRef,
    shortcut: SpanRef,
    crossing: SpanRef,
}

impl Junction {
    fn new(country: Jurisdiction) -> Self {
        Self::with_terminal(country, 1200)
    }

    fn with_terminal(country: Jurisdiction, length: u64) -> Self {
        let a = way(1, 1, 2, 1000);
        let b = way(2, 2, 3, length);
        let shortcut = way(3, 1, 3, 500);
        let crossing = way(4, 4, 3, 1200);
        let mut register = Register::default();
        for (n, at) in [
            (1, point(a, false)),
            (2, point(a, true)),
            (3, point(b, true)),
            (4, point(crossing, false)),
            (5, point(b, true)),
        ] {
            register
                .site(
                    port(n),
                    Site {
                        at,
                        country,
                        evidence: id(70 + n as u8),
                    },
                )
                .unwrap();
        }
        let links = vec![
            (a.link().link, stop(1), stop(2)),
            (b.link().link, stop(2), stop(3)),
            (shortcut.link().link, stop(1), stop(3)),
            (crossing.link().link, stop(4), stop(3)),
        ];
        let network = Graph::new(
            Level::Meso,
            (1..=4).map(stop).collect(),
            links,
            vec![a, b, shortcut, crossing],
        )
        .unwrap();
        let turns = BTreeSet::from([Turn::new(stop(2), a.link().link, b.link().link)]);
        Self {
            network,
            turns,
            register,
            a,
            b,
            shortcut,
            crossing,
        }
    }

    fn handoff(&self, confirmed: bool) -> Interchange {
        let parties = BTreeSet::from([party(1), party(2)]);
        let status = if confirmed {
            HandoffStatus::Confirmed {
                parties: parties.clone(),
                custody_change: id(31),
                scope: vec![self.a, self.b],
                valid: Box::new(clock(release("SRC-US-071", 77), 0, 100, 0).valid),
                evidence: vec![id(32)],
            }
        } else {
            HandoffStatus::Candidate { adjacency: id(30) }
        };
        Interchange {
            id: InterchangeId::new_checked(1),
            facility: port(2),
            at: point(self.a, true),
            parties,
            kind: InterchangeKind::Junction,
            crossing: None,
            basis: id(33),
            status,
            ca_interchange: None,
        }
    }

    fn longer(&mut self) {
        self.register
            .grant(scope(2, 1, self.a, ends(1, 2), TrScope::Overhead))
            .unwrap();
        self.register
            .grant(scope(3, 2, self.b, ends(2, 3), TrScope::Local))
            .unwrap();
    }

    fn query(&self, q: &Service, when: When) -> Answer {
        let evidence = FixtureEvidence::new();
        let now = knowledge(200);
        let cut = Cut::record(&now, when, &evidence).unwrap();
        let result = RightsView::control(&self.network, &self.turns, &self.register, cut)
            .unwrap()
            .query(q);
        assert_eq!(result.origin, Origin::Control);
        eprintln!(
            "request {q:?} at {when:?}, {:?}, rights {:?}, examined {}, findings {:?}",
            result.permission,
            result.legs.iter().map(|l| l.right).collect::<Vec<_>>(),
            result.examined,
            result.findings
        );
        result
    }
}

fn ask(action: OperatingAction) -> Service {
    Service {
        carrier: party(1),
        shipper: None,
        endpoints: ends(1, 3),
        traffic: "grain".into(),
        action,
        budget: 32,
    }
}

fn scope(n: u8, holder: u64, span: SpanRef, from_to: EndpointPair, tr: TrScope) -> Grant {
    Grant {
        right: Right {
            id: RightId::new(u128::from(n)),
            holder: party(holder),
            grantor: None,
            kind: RightKind::TrackageRights { scope: tr },
            scope: vec![span],
            time: clock(release("SRC-US-071", n), 0, 100, 0),
            instrument: Some(InstrumentRef::new(ContentHash::hash(&[n]))),
            restrictions: vec![
                Restriction::TrafficClass {
                    allowed: vec!["grain".into()],
                },
                Restriction::Direction {
                    with_increasing_s: true,
                },
            ],
        },
        basis: Basis::Instrument(Rule::Determination(id(90))),
        evidence: id(n),
        operation: Some(Operation {
            from_to,
            route: vec![DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            }],
            commercial: Some(party(holder)),
            endpoints: vec![],
            passage_length: None,
        }),
    }
}

fn at(t: i64) -> When {
    When::At(instant(t))
}
fn during(a: i64, b: i64) -> When {
    When::During(HalfOpenCivil::new(instant(a), instant(b)).unwrap())
}
fn reason(a: &Answer, p: Predicate) -> bool {
    a.findings.iter().any(|f| f.predicate == p)
}

#[test]
fn rightsview_overhead_vs_local() {
    let mut j = Junction::new(Jurisdiction::Us);
    j.register
        .grant(scope(1, 1, j.shortcut, ends(1, 3), TrScope::Overhead))
        .unwrap();
    let transit = j.query(&ask(OperatingAction::Transit), at(10));
    assert_eq!(transit.permission, Permission::Supported);
    assert_eq!(transit.legs[0].route[0].span, j.shortcut);
    let local = ask(OperatingAction::Setout);
    let denied = j.query(&local, at(10));
    assert_eq!(denied.permission, Permission::OutsideScope);
    assert!(reason(&denied, Predicate::Local));
    assert!(denied.physical.contains_key(&RightId::new(1)));
    j.longer();
    let absent = j.query(&local, at(10));
    assert_eq!(absent.permission, Permission::Unresolved);
    assert!(reason(&absent, Predicate::Custody));
    let mut candidate = j.handoff(false);
    candidate.id = InterchangeId::new_checked(2);
    j.register.handoff(candidate).unwrap();
    let possible = j.query(&local, at(10));
    assert_eq!(possible.permission, Permission::Unresolved);
    assert!(possible.handoffs.contains(&InterchangeId::new_checked(2)));
    j.register.handoff(j.handoff(true)).unwrap();
    let answer = j.query(&local, during(10, 100));
    assert_eq!(answer.permission, Permission::Supported);
    assert_eq!(answer.legs.len(), 2);
    assert_eq!(answer.legs[0].route[0].span, j.a);
    assert_eq!(answer.legs[1].route[0].span, j.b);
    assert_eq!(answer.legs[1].handoff, Some(InterchangeId::new_checked(1)));
    assert!(answer.legs[1].handoff_evidence.contains(&id(31)));
    let short = j.query(&Service { budget: 1, ..local }, at(20));
    assert_eq!(short.permission, Permission::Unresolved);
    assert!(short.exhausted && reason(&short, Predicate::Budget));
}

#[test]
fn diamond_no_handoff() {
    let mut j = Junction::new(Jurisdiction::Us);
    j.register
        .grant(scope(2, 1, j.a, ends(1, 2), TrScope::Overhead))
        .unwrap();
    j.register
        .grant(scope(3, 2, j.crossing, ends(4, 3), TrScope::Local))
        .unwrap();
    j.register.handoff(j.handoff(true)).unwrap();
    let result = j.query(&ask(OperatingAction::Setout), at(10));
    assert!(result.legs.is_empty() && result.handoffs.is_empty());
    assert!(!result.physical.contains_key(&RightId::new(3)));
    assert!(reason(&result, Predicate::Continuation));

    let mut shared = Junction::new(Jurisdiction::Us);
    shared.longer();
    shared.turns.clear();
    shared.register.handoff(shared.handoff(true)).unwrap();
    let blocked = shared.query(&ask(OperatingAction::Transit), at(10));
    assert_eq!(blocked.permission, Permission::Unresolved);
    assert!(blocked.handoffs.is_empty());
    assert!(reason(&blocked, Predicate::PhysicalTurn));
}

#[test]
fn leg_validity_10am() {
    let mut j = Junction::new(Jurisdiction::Us);
    let query = ask(OperatingAction::Transit);
    let hour = 3_600_000;
    for (id, start, end) in [(1, 0, 10), (2, 10, 11)] {
        let mut g = scope(id, 1, j.shortcut, ends(1, 3), TrScope::Overhead);
        g.right.time = clock(release("SRC-US-071", id), start * hour, end * hour, 0);
        j.register.grant(g).unwrap();
    }
    let only = |when| {
        let r = j.query(&query, when);
        assert_eq!(r.permission, Permission::Supported);
        assert_eq!(r.legs.len(), 1);
        r.legs[0].right
    };
    assert_eq!(only(at(10 * hour - 1)), RightId::new(1));
    assert_eq!(only(during(9 * hour, 10 * hour)), RightId::new(1));
    assert_eq!(only(at(10 * hour)), RightId::new(2));
    assert_eq!(
        j.query(&query, during(10 * hour - 1, 10 * hour + 1))
            .permission,
        Permission::OutsideScope
    );
    for (end, want) in [
        (
            TimeBound::between(instant(10 * hour), instant(11 * hour)).unwrap(),
            Permission::Unresolved,
        ),
        (TimeBound::Open, Permission::Unresolved),
        (TimeBound::Exact(instant(1)), Permission::Conflicted),
    ] {
        let mut k = Junction::new(Jurisdiction::Us);
        let mut g = scope(1, 1, k.shortcut, ends(1, 3), TrScope::Overhead);
        g.right.time.valid.window = ValidWindow::from_raw_bounds(TimeBound::Exact(instant(2)), end);
        k.register.grant(g).unwrap();
        let r = k.query(&query, during(9 * hour, 10 * hour + 1));
        assert_eq!(r.permission, want);
        assert!(reason(&r, Predicate::Validity));
    }
}

#[test]
fn substitution_traffic_direction_and_mexican_instruments() {
    let mut j = Junction::new(Jurisdiction::Mx);
    let mut entry = scope(12, 1, j.shortcut, ends(1, 3), TrScope::Local);
    let named = endpoint_rule(&j, EndpointBasis::Shipment);
    entry.right.restrictions.push(named);
    let op = entry.operation.as_mut().unwrap();
    op.passage_length = Some(j.shortcut.length());
    op.endpoints.push(EndpointConstraint {
        basis: EndpointBasis::OperatingLeg,
        endpoints: ends(1, 3),
    });
    let digest = entry.digest();
    j.register.grant(entry.clone()).unwrap();
    let query = ask(OperatingAction::Setout);
    let accepted = j.query(&query, at(11));
    assert_eq!(accepted.permission, Permission::Supported);
    assert_eq!(accepted.legs[0].operator, party(1));
    assert_eq!(accepted.legs[0].haulage_cost_owner, None);
    assert_eq!(accepted.legs[0].commercial, Some(party(1)));
    assert_eq!(accepted.legs[0].passage_length, Some(j.shortcut.length()));
    assert_eq!(accepted.legs[0].restrictions, entry.right.restrictions);
    assert_eq!(
        accepted.legs[0].endpoint_constraints,
        entry.operation.as_ref().unwrap().endpoints
    );
    let other = j.query(
        &Service {
            endpoints: ends(1, 5),
            ..query.clone()
        },
        at(11),
    );
    assert_eq!(other.permission, Permission::OutsideScope);
    assert!(reason(&other, Predicate::LegEndpoints));
    let wrong = j.query(
        &Service {
            traffic: "coal".into(),
            ..query.clone()
        },
        at(11),
    );
    assert!(reason(&wrong, Predicate::Traffic));
    for fault in 0..4 {
        let mut k = Junction::new(Jurisdiction::Mx);
        let mut g = entry.clone();
        let expected = match fault {
            0 => {
                g.operation.as_mut().unwrap().passage_length = Some(Mm::new(501));
                Predicate::PassageLength
            }
            1 => {
                g.right.restrictions[1] = Restriction::Direction {
                    with_increasing_s: false,
                };
                Predicate::Direction
            }
            2 => {
                g.operation.as_mut().unwrap().endpoints[0]
                    .endpoints
                    .destination = port(123);
                Predicate::EndpointMapping
            }
            _ => {
                g.operation.as_mut().unwrap().passage_length = None;
                Predicate::PassageLength
            }
        };
        assert_ne!(g.digest(), digest);
        k.register.grant(g).unwrap();
        let r = k.query(&query, at(11));
        assert_ne!(r.permission, Permission::Supported);
        assert!(reason(&r, expected));
    }
    let mut k = Junction::new(Jurisdiction::Mx);
    entry.right.kind = RightKind::Haulage;
    entry.right.grantor = Some(party(2));
    k.register.grant(entry).unwrap();
    let hauled = k.query(&query, at(11));
    assert_eq!(hauled.permission, Permission::Supported);
    assert_eq!(hauled.legs[0].route, accepted.legs[0].route);
    assert_eq!(hauled.legs[0].operator, party(2));
    assert_eq!(hauled.legs[0].commercial, Some(party(1)));
    assert_eq!(hauled.legs[0].haulage_cost_owner, Some(party(1)));
}

fn endpoint_rule(j: &Junction, basis: EndpointBasis) -> Restriction {
    Restriction::EndpointRelation {
        basis,
        origin: point(j.a, false),
        destination: point(j.b, true),
    }
}

#[test]
fn operating_leg_and_shipment_endpoints_are_different_subjects() {
    for basis in [EndpointBasis::Shipment, EndpointBasis::OperatingLeg] {
        let mut j = Junction::new(Jurisdiction::Us);
        let mut a = scope(2, 1, j.a, ends(1, 2), TrScope::Overhead);
        a.right.restrictions.push(endpoint_rule(&j, basis));
        j.register.grant(a).unwrap();
        j.register
            .grant(scope(3, 2, j.b, ends(2, 3), TrScope::Local))
            .unwrap();
        j.register.handoff(j.handoff(true)).unwrap();
        let r = j.query(&ask(OperatingAction::Transit), at(7));
        assert_eq!(
            r.permission,
            if basis == EndpointBasis::Shipment {
                Permission::Supported
            } else {
                Permission::OutsideScope
            }
        );
    }
}

#[test]
fn a_stale_named_industry_is_not_an_evidenced_exclusion() {
    let mut j = Junction::new(Jurisdiction::Us);
    // The instrument names a facility known on a different link version.
    // It cannot rule out service until that binding has been resolved.
    let mut other = j.b.link();
    other.geometry_version = GeometryVersionId::new(ContentHash::hash(b"before realignment"));
    j.register
        .site(
            port(6),
            Site {
                at: PointRef::new(other, j.b.end(), j.b.track(), None).unwrap(),
                country: Jurisdiction::Us,
                evidence: id(75),
            },
        )
        .unwrap();
    let mut g = scope(1, 1, j.shortcut, ends(1, 3), TrScope::Local);
    g.operation
        .as_mut()
        .unwrap()
        .endpoints
        .push(EndpointConstraint {
            basis: EndpointBasis::Shipment,
            endpoints: ends(1, 6),
        });
    j.register.grant(g).unwrap();
    let result = j.query(&ask(OperatingAction::Setout), at(3));
    assert_eq!(result.permission, Permission::Unresolved);
    assert!(reason(&result, Predicate::EndpointMapping));
    assert!(result.legs.is_empty());
    assert!(matches!(result.connectivity, Connectivity::Path(_)));
}

#[test]
fn canadian_junction_needs_storage_evidence() {
    for proof in [None, Some(id(98))] {
        let mut j = Junction::new(Jurisdiction::Ca);
        j.longer();
        let mut h = j.handoff(true);
        h.ca_interchange = proof;
        j.register.handoff(h).unwrap();
        let result = j.query(&ask(OperatingAction::Interchange), at(10));
        if let Some(receipt) = proof {
            assert_eq!(result.permission, Permission::Supported);
            assert!(result.legs[1].handoff_evidence.contains(&receipt));
        } else {
            assert_eq!(result.permission, Permission::Unresolved);
            assert!(reason(&result, Predicate::CanadianHoldingPlace));
        }
    }
}

#[test]
fn narn_has_candidates_and_vacated_rules_give_no_authority() {
    let mut parties = Parties::default();
    let p = parties.control(decision("owner", 41)).unwrap();
    let n = release("SRC-NA-001", 11);
    let time = clock(n.clone(), 0, 100, 1);
    parties
        .alias(
            n,
            MarkAlias {
                mark: mark("A"),
                party: p,
                time: time.clone(),
                evidence: id(42),
            },
        )
        .unwrap();
    let mut source = arc(1, "US-IA", "8");
    source.owner_candidates = vec!["A".into(), "UNMAPPED".into()];
    source.trackage_rights = vec!["A".into()];
    let evidence = FixtureEvidence::new();
    let now = knowledge(100);
    let cut = Cut::record(&now, at(50), &evidence).unwrap();
    let mut rows = Candidates::default();
    let track = way(1, 1, 2, 1000);
    rows.observe(&parties, cut, &source, track, &time, id(43))
        .unwrap();
    assert_eq!(rows.rights.len(), 2);
    assert_eq!(rows.unresolved.len(), 1);
    assert_eq!(rows.unresolved[0].mark, mark("UNMAPPED"));
    assert_eq!(
        rows.rights[0].right.kind,
        RightKind::Role(RoleSet::AnyOf(BTreeSet::from([
            Role::Own,
            Role::Maintain,
            Role::Dispatch
        ])))
    );
    assert_eq!(
        rows.rights[1].right.kind,
        RightKind::TrackageRights {
            scope: TrScope::Unspecified
        }
    );
    assert!(
        rows.rights
            .iter()
            .all(|g| g.operation.is_none() && g.right.holder == p && g.right.instrument.is_none())
    );
    let mut reg = Register::default();
    for kind in [
        RightKind::Fee,
        RightKind::Haulage,
        RightKind::Role(RoleSet::Known(BTreeSet::from([Role::Dispatch]))),
    ] {
        let mut fake = rows.rights[0].clone();
        fake.right.kind = kind;
        assert_eq!(reg.grant(fake), Err(EnrollmentFault::Authority));
    }
    for bad in [Basis::Petition, Basis::Ep788Repeal, Basis::VacatedPart1145] {
        let mut g = scope(4, 1, track, ends(1, 2), TrScope::Local);
        g.right.kind = RightKind::ReciprocalSwitching;
        g.basis = bad;
        assert_eq!(reg.grant(g), Err(EnrollmentFault::Authority));
    }
    let mut g = scope(4, 1, track, ends(1, 2), TrScope::Local);
    g.right.kind = RightKind::ReciprocalSwitching;
    g.basis = Basis::Order11102c(Rule::Determination(id(5)));
    reg.grant(g.clone()).unwrap();
    g.right.id = RightId::new(5);
    g.right.holder = party(2);
    g.operation.as_mut().unwrap().commercial = Some(party(2));
    assert_eq!(
        reg.transfer(RightId::new(4), g.clone()),
        Err(EnrollmentFault::Authority)
    );
    g.evidence = id(6);
    g.right.time = clock(release("SRC-US-071", 7), 50, 100, 2);
    reg.transfer(RightId::new(4), g).unwrap();
    assert_eq!(reg.rights().count(), 2);
    eprintln!(
        "2 unresolved-role candidates, 1 missing alias, no fee or dispatch claim, separate transfer witness required"
    );
}

#[test]
fn a_transfer_uses_only_the_confirmed_witness() {
    let mut j = Junction::new(Jurisdiction::Us);
    j.longer();
    let mut possible = j.handoff(false);
    possible.basis = id(45);
    j.register.handoff(possible).unwrap();
    let mut excluded = j.handoff(true);
    excluded.id = InterchangeId::new_checked(2);
    excluded.basis = id(46);
    if let HandoffStatus::Confirmed { scope, .. } = &mut excluded.status {
        scope.pop();
    }
    j.register.handoff(excluded).unwrap();
    let q = ask(OperatingAction::Interchange);
    let partial = j.query(&q, at(4));
    assert_eq!(partial.permission, Permission::Unresolved);
    assert!(reason(&partial, Predicate::Custody));
    let mut valid = j.handoff(true);
    valid.id = InterchangeId::new_checked(3);
    j.register.handoff(valid).unwrap();
    let r = j.query(&q, at(4));
    assert_eq!(r.permission, Permission::Supported);
    assert_eq!(r.handoffs.len(), 3);
    assert_eq!(r.legs[1].handoff, Some(InterchangeId::new_checked(3)));
    assert_eq!(
        r.legs[1].handoff_evidence,
        BTreeSet::from([id(31), id(32), id(33)])
    );
}

#[test]
fn unknown_track_or_future_grant_supplies_no_authority() {
    for (track, known, reason_code) in [
        (TrackSlot::Main(1), 0, Predicate::PhysicalSpan),
        (TrackSlot::Corridor, 201, Predicate::Validity),
    ] {
        let mut j = Junction::new(Jurisdiction::Us);
        let s = SpanRef::linear(j.shortcut.link(), Mm::ZERO, j.shortcut.length(), track).unwrap();
        let mut g = scope(1, 1, s, ends(1, 3), TrScope::Local);
        g.right.time = clock(release("SRC-US-071", 1), 0, 100, known);
        j.register.grant(g).unwrap();
        let result = j.query(&ask(OperatingAction::Setout), at(7));
        assert_eq!(result.permission, Permission::Unresolved);
        assert!(reason(&result, reason_code));
    }
}

use frr_net::rights::canada::{Assessment, Holding, Method, Order, Radius, Siding, Zone};

fn km(n: u64) -> Mm {
    Mm::new(n * 1_000_000)
}

fn ca_control() -> (Junction, Assessment) {
    let mut j = Junction::with_terminal(Jurisdiction::Ca, km(43).get());
    j.register
        .grant(scope(1, 1, j.a, ends(1, 2), TrScope::Overhead))
        .unwrap();
    let mut g = scope(2, 2, j.b, ends(2, 3), TrScope::Local);
    g.right.kind = RightKind::Interswitching;
    let mut h = j.handoff(true);
    h.ca_interchange = Some(id(51));
    let radius = Radius {
        low: km(28),
        high: km(28),
        method: Method::StraightLineHypothesis,
        evidence: id(52),
    };
    let a = Assessment {
        right: g.right.id,
        interchange: h.id,
        point: port(3),
        holding: Holding::Storage(id(51)),
        radius,
        siding: Siding {
            near: km(39),
            far: km(43),
            carrier: party(2),
            path: g.operation.as_ref().unwrap().route.clone(),
            evidence: id(53),
            radius: Radius {
                evidence: id(54),
                ..radius
            },
        },
        order: None,
        time: g.right.time.clone(),
        evidence: id(55),
        interchange_rule: Rule::Determination(id(56)),
        radial_rule: Rule::Determination(id(57)),
        zone_rule: Rule::Determination(id(58)),
    };
    j.register.grant(g).unwrap();
    j.register.handoff(h).unwrap();
    (j, a)
}

fn switching(j: &Junction, a: Assessment, shipper: Option<PartyId>) -> Answer {
    let mut reg = j.register.clone();
    reg.interswitching(a).unwrap();
    let [result] = frr_net::rights::view::controls(
        &j.network,
        &j.turns,
        &reg,
        instant(200),
        during(12, 24),
        [Service {
            shipper,
            ..ask(OperatingAction::Setout)
        }],
    )
    .unwrap();
    eprintln!(
        "switching {:?}, zones {:?}, predicates {:?}",
        result.permission,
        result
            .legs
            .iter()
            .flat_map(|l| l.interswitching.iter().map(|p| p.zone))
            .collect::<Vec<_>>(),
        result
            .findings
            .iter()
            .map(|f| f.predicate)
            .collect::<Vec<_>>()
    );
    result
}

#[test]
fn interswitching_checks_the_entire_siding_and_the_service_point_separately() {
    let (j, a) = ca_control();
    let unproved = j.query(&ask(OperatingAction::Setout), at(12));
    assert_eq!(unproved.permission, Permission::Unresolved);
    assert!(reason(&unproved, Predicate::CanadianRadius));
    for (near, zone) in [
        (6_400_000, Zone::One),
        (6_400_001, Zone::Two),
        (10_000_001, Zone::Three),
        (39_000_000, Zone::FourA),
        (40_000_000, Zone::FourA),
        (40_000_001, Zone::FourB),
        (43_000_000, Zone::FourB),
    ] {
        let mut x = a.clone();
        x.siding.near = Mm::new(near);
        let digest = x.digest();
        let r = switching(&j, x, None);
        assert_eq!(r.permission, Permission::Supported);
        let w = &r.legs[1].interswitching[0];
        assert_eq!(w.zone, zone);
        assert_eq!(w.assessment, digest);
        assert_eq!(w.point, port(3));
        assert_eq!(w.radius.method, Method::StraightLineHypothesis);
        assert_eq!(w.siding.near, Mm::new(near));
        assert_eq!(w.siding.far, km(43));
        assert_eq!(w.siding.path, r.legs[1].route);
        assert_eq!(w.holding, Holding::Storage(id(51)));
        assert!(w.order.is_none());
    }
    for (n, p, state) in [
        (0, Predicate::CanadianRadius, Permission::Unresolved),
        (1, Predicate::CanadianZone, Permission::OutsideScope),
        (2, Predicate::CanadianZone, Permission::Conflicted),
        (3, Predicate::CanadianHoldingPlace, Permission::Conflicted),
        (4, Predicate::CanadianZone, Permission::OutsideScope),
        (5, Predicate::Validity, Permission::OutsideScope),
        (6, Predicate::ShipmentEndpoints, Permission::OutsideScope),
    ] {
        let mut x = a.clone();
        match n {
            0 => x.radius.high = km(31),
            1 => x.siding.carrier = party(1),
            2 => x.siding.far = km(44),
            3 => x.holding = Holding::AgencyFinding(id(66)),
            4 => {
                x.siding.radius.low = km(31);
                x.siding.radius.high = km(31);
            }
            5 => x.time = clock(release("SRC-CA-001", 12), 0, 23, 0),
            _ => x.point = port(5),
        }
        assert_ne!(a.digest(), x.digest());
        let result = switching(&j, x, None);
        assert_eq!(result.permission, state, "{n}");
        assert!(reason(&result, p));
        assert!(result.findings.iter().any(|f| f.evidence.contains(&id(55))));
    }
}

#[test]
fn shipper_specific_order_cannot_be_borrowed_or_outlive_its_window() {
    let (j, mut a) = ca_control();
    a.holding = Holding::AgencyFinding(id(51));
    a.radius.low = km(32);
    a.radius.high = km(33);
    assert_eq!(
        switching(&j, a.clone(), Some(party(3))).permission,
        Permission::OutsideScope
    );
    let order = Order {
        shipper: party(3),
        point: port(3),
        interchange: a.interchange,
        valid: clock(release("SRC-CA-001", 21), 12, 24, 1).valid,
        evidence: id(60),
        rule: Rule::Determination(id(61)),
    };
    a.order = Some(order.clone());
    let permitted = switching(&j, a.clone(), Some(party(3)));
    assert_eq!(permitted.permission, Permission::Supported);
    let leg = &permitted.legs[1];
    assert_eq!(leg.interswitching[0].order.as_ref(), Some(&order));
    assert_eq!(
        leg.interswitching[0].holding,
        Holding::AgencyFinding(id(51))
    );
    assert!(leg.handoff_evidence.contains(&id(61)));
    for (who, state) in [
        (None, Permission::Unresolved),
        (Some(party(2)), Permission::OutsideScope),
    ] {
        let other = switching(&j, a.clone(), who);
        assert_eq!(other.permission, state);
        assert!(reason(&other, Predicate::CanadianOrder));
    }
    a.order.as_mut().unwrap().valid = clock(release("SRC-CA-001", 21), 12, 23, 1).valid;
    let short = switching(&j, a.clone(), Some(party(3)));
    assert_eq!(short.permission, Permission::OutsideScope);
    assert!(reason(&short, Predicate::CanadianOrder));
    a.radius.low = km(29);
    a.radius.high = km(30);
    let ordinary = switching(&j, a, Some(party(4)));
    assert_eq!(ordinary.permission, Permission::Supported);
    assert!(ordinary.legs[1].interswitching[0].order.is_none());
    assert!(!ordinary.legs[1].handoff_evidence.contains(&id(60)));
}

#[test]
fn reporting_scope_is_bound_to_the_arc_mark_and_vintage() {
    let mut arc1 = arc(1, "US-IA", "7");
    let mut arc2 = arc(2, "US-IA", "11");
    for row in [&mut arc1, &mut arc2] {
        row.owner_candidates = vec!["GROUP".into()];
    }
    let lines = CanonicalTable::new(vec![arc1, arc2]);
    let nodes = vertices(&lines.rows);
    let view = Excerpt {
        lines: (&release("SRC-NA-001", 11), &lines),
        nodes: (&release("SRC-NA-002", 12), &nodes),
        capture: [instant(T0); 2],
        assignments: &[],
    };
    let mut roster = roster();
    let mut owner = binding("GROUP", "BNSF");
    owner.arcs.insert(key(1));
    let mut other = binding("GROUP", "OTHER");
    other.arcs.insert(key(2));
    other.evidence = id(84);
    roster.bindings = vec![owner, other];
    let compare = |roster: &Roster| {
        view.compare(&Request {
            filing: &filing(),
            roster,
            allocation: &Allocation::default(),
        })
    };
    let report = compare(&roster).unwrap();
    assert_eq!(report.bindings.len(), 2);
    assert_eq!(bnsf(&report, 11, 'c').mapped, integer(7));
    assert_eq!(state(&report, "US-IA", 'b').mapped, integer(7));
    roster.bindings[1].arcs.insert(key(1));
    let conflict = compare(&roster).unwrap();
    assert_eq!(bnsf(&conflict, 11, 'c').mapped, integer(0));
    assert!(
        conflict
            .diagnostics
            .iter()
            .any(|d| d.arc == 1 && d.class == Class::RespondentAttribution)
    );
    roster.bindings[1].until = roster.year_end;
    let expired = compare(&roster).unwrap();
    assert_eq!(expired.bindings.len(), 1);
    assert_eq!(bnsf(&expired, 11, 'c').mapped, integer(7));
    roster.bindings[0].mark = "UNRELATED".into();
    assert!(matches!(compare(&roster), Err(Fault::Mapping)));
    roster.bindings[0].mark = "GROUP".into();
    let mut foreign = key(1);
    foreign.release = release("SRC-NA-001", 42);
    roster.bindings[0].arcs = BTreeSet::from([foreign]);
    assert!(matches!(compare(&roster), Err(Fault::Mapping)));
    eprintln!(
        "ambiguous GROUP mileage withheld, expired binding ignored, wrong mark and vintage refused"
    );
}

#[test]
fn missing_source_columns_and_geography_are_not_zero_miles() {
    let mut cross = arc(1, "US-NY", "5");
    cross.state_fips = Some("36".into());
    let r = map(vec![cross]);
    assert_eq!(bnsf(&r, 11, 'c').mapped, integer(5));
    let all = cell(&r, Area::AllStates, 32, 'b');
    assert_eq!(all.unsupported, Some(Unsupported::Geography));
    assert!(all.difference.is_none() && all.unexplained.is_none());
    for line in [13, 14, 15] {
        let c = bnsf(&r, line, 'c');
        assert_eq!(c.unsupported, Some(Unsupported::NoSourceField));
        assert!(c.difference.is_none() && c.unexplained.is_none());
        assert!(c.filed.is_some_and(|n| n > 0));
    }
    let mut joint = arc(1, "US-IA", "4");
    joint.owner_candidates.push("OTHER".into());
    let right = map(vec![joint.clone()]);
    joint.owner_candidates.reverse();
    assert_eq!(right, map(vec![joint]));
    assert!(
        right
            .diagnostics
            .iter()
            .any(|d| d.class == Class::RespondentAttribution)
    );
    eprintln!(
        "unlisted state retained only in system measurement, classes 2-4 explicitly unsupported"
    );
}

use frr_net::rights::view::Connectivity;

#[test]
fn connectivity_does_not_require_a_grant_or_authorize_a_service() {
    let mut j = Junction::new(Jurisdiction::Us);
    let transit = ask(OperatingAction::Transit);
    let unbound = j.query(&transit, at(42));
    assert_eq!(unbound.permission, Permission::Unresolved);
    assert!(reason(&unbound, Predicate::Holder));
    assert!(unbound.physical.is_empty() && unbound.legs.is_empty());
    assert!(
        matches!(&unbound.connectivity,Connectivity::Path(s) if s.len()==1&&s[0].span==j.shortcut)
    );
    let p = Service {
        budget: 0,
        ..transit.clone()
    };
    let capped = j.query(&p, at(42));
    assert_eq!(capped.connectivity, Connectivity::BudgetLimited);
    assert!(capped.exhausted && reason(&capped, Predicate::Budget));
    for (n, span, offset) in [(6, j.a, 200), (7, j.b, 400)] {
        j.register
            .site(
                port(n),
                Site {
                    at: PointRef::new(
                        span.link(),
                        frr_net::schema::Measure::Linear { s: Mm::new(offset) },
                        span.track(),
                        None,
                    )
                    .unwrap(),
                    country: Jurisdiction::Us,
                    evidence: id(n as u8),
                },
            )
            .unwrap();
    }
    for (from, to, direction) in [
        (6, 7, TravelDirection::Increasing),
        (7, 6, TravelDirection::Decreasing),
    ] {
        let q = Service {
            endpoints: ends(from, to),
            ..transit.clone()
        };
        let r = j.query(&q, at(42));
        let Connectivity::Path(path) = r.connectivity else {
            panic!("missing partial-link path")
        };
        assert_eq!(path.len(), 2);
        assert!(path.iter().all(|s| s.direction == direction));
        assert_eq!(
            path.iter().map(|s| s.span.length().get()).sum::<u64>(),
            1200
        );
        assert!(r.examined + r.physical_examined <= q.budget);
        assert_eq!(r.permission, Permission::Unresolved);
    }
    j.turns.clear();
    let gap = j.query(
        &Service {
            endpoints: ends(6, 7),
            ..transit
        },
        at(42),
    );
    assert_eq!(gap.connectivity, Connectivity::Unresolved);
    assert!(gap.adjacency.is_empty());
}

#[test]
fn physical_search_remembers_the_approach_before_taking_a_turn() {
    // The direct arrival at 3 cannot turn toward 4. The arrival from 2 can.
    let mut j = Junction::new(Jurisdiction::Us);
    j.turns
        .insert(Turn::new(stop(3), j.b.link().link, j.crossing.link().link));
    let q = Service {
        endpoints: ends(1, 4),
        ..ask(OperatingAction::Transit)
    };
    let r = j.query(&q, at(42));
    let Connectivity::Path(path) = r.connectivity else {
        panic!("missing supported detour")
    };
    assert_eq!(
        path.iter().map(|d| d.span).collect::<Vec<_>>(),
        [j.a, j.b, j.crossing]
    );
    assert_eq!(path[2].direction, TravelDirection::Decreasing);
    assert_eq!(r.permission, Permission::Unresolved);
    assert!(r.handoffs.is_empty());
}

#[test]
fn commercial_carrier_change_needs_its_own_witness() {
    let mut j = Junction::new(Jurisdiction::Us);
    j.register
        .grant(scope(1, 1, j.a, ends(1, 2), TrScope::Overhead))
        .unwrap();
    let mut second = scope(2, 1, j.b, ends(2, 3), TrScope::Local);
    second.operation.as_mut().unwrap().commercial = Some(party(2));
    j.register.grant(second).unwrap();
    let service = ask(OperatingAction::Setout);
    let open = j.query(&service, at(3));
    assert_eq!(open.permission, Permission::Unresolved);
    assert_eq!(open.adjacency.len(), 1);
    assert_eq!(open.adjacency.first().unwrap().facility, port(2));
    assert!(open.handoffs.is_empty());
    assert!(reason(&open, Predicate::Custody));
    j.register.handoff(j.handoff(true)).unwrap();
    let result = j.query(&service, at(3));
    assert_eq!(result.permission, Permission::Supported);
    assert_eq!(result.legs[0].operator, result.legs[1].operator);
    assert_ne!(result.legs[0].commercial, result.legs[1].commercial);
    assert_eq!(result.legs[1].handoff, Some(InterchangeId::new_checked(1)));
}

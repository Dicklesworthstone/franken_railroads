//! PO-NET-16. Use a second, deliberately synthetic network whose
//! targeted cells have zero residual before each independent plant.
//! A match in that network cannot establish release parity.
use super::{
    manifest::{PIN, frozen},
    railway::proof,
};
use frr_core::{
    key::{Sha256, SnapshotId},
    lane::SrcId,
    quantity::Rational,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    CanonicalTable,
    narn::{NarnArc, NarnNode, miles_mm},
    r1::{FiledLine, Miles, Schedule, Scope, workbook::R1Workbook},
};
use frr_net::{
    rights::parity::{
        Address, Allocation, Area, Binding, Class, Excerpt, Fault, OneRoad, Report, Request,
        Roster, Share, Verdict,
    },
    schema::{NativeKey, ReleaseId, SourceKey},
};
use std::{collections::BTreeMap, process::Command, sync::OnceLock};

fn filing() -> &'static CanonicalTable<FiledLine> {
    frozen();
    static FILE: OnceLock<CanonicalTable<FiledLine>> = OnceLock::new();
    FILE.get_or_init(|| {
        R1Workbook::open(include_bytes!(
            "../../../../fixtures/ingest/SRC-US-032/1.0/input.xlsx"
        ))
        .unwrap()
        .mileage()
        .unwrap()
    })
}
fn release(name: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(name).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}
fn key(n: u32) -> SourceKey {
    SourceKey {
        release: release("SRC-NA-001", 41),
        key: NativeKey::FraArc(n),
    }
}
fn integer(n: i128) -> Rational {
    Rational::from_integer(n)
}
fn arc(id: i64, where_: &str, length: &str) -> NarnArc {
    let (country, region) = where_.split_once('-').unwrap();
    let lng = (id - 114).to_string();
    NarnArc {
        arc: id,
        object_id: id,
        from_node: id * 2,
        to_node: id * 2 + 1,
        country: country.into(),
        state: Some(region.into()),
        state_fips: (region == "IA").then(|| "19".into()),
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
        miles: Some(length.into()),
        length_mm: miles_mm(length),
        km: None,
        timezone: None,
        paths: vec![vec![[lng.clone(), "42".into()], [lng, "43".into()]]],
    }
}
fn tr(mut a: NarnArc) -> NarnArc {
    a.owner_candidates.clear();
    a.trackage_rights = vec!["BNSF".into()];
    a
}
fn network() -> Vec<NarnArc> {
    let mut idle = arc(3, "CA-BC", "16");
    idle.net = Some("X".into());
    let mut three = arc(5, "US-IA", "530");
    three.tracks = Some(3);
    let mut two = arc(6, "US-IA", "4554");
    two.tracks = Some(2);
    let mut joint = arc(8, "US-IA", "471");
    joint.owner_candidates.push("OTHER".into());
    vec![
        arc(1, "CA-BC", "22"),
        tr(arc(2, "CA-BC", "25")),
        idle,
        tr(arc(4, "CA-MB", "65")),
        three,
        two,
        arc(7, "US-IA", "17348"),
        joint,
        tr(arc(9, "US-IA", "9768")),
        arc(10, "MX-BJ", "11"),
    ]
}

fn compare(
    rows: Vec<NarnArc>,
    allocation: &Allocation,
    book: &CanonicalTable<FiledLine>,
) -> Result<Report, Fault> {
    let mut nodes = BTreeMap::new();
    for a in &rows {
        for (pos, node) in [a.from_node, a.to_node].into_iter().enumerate() {
            nodes.entry(node).or_insert_with(|| NarnNode {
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
                point: a.paths[0][pos].clone(),
            });
        }
    }
    let scope = Roster {
        respondent: "BNSF".into(),
        year_end: CivilDate::new(2025, 12, 31).unwrap(),
        revision: book.rows[0].filing.revision,
        authority: proof("reporting scope"),
        bindings: vec![Binding {
            mark: "BNSF".into(),
            respondent: "BNSF".into(),
            from: CivilDate::new(2025, 1, 1).unwrap(),
            until: CivilDate::new(2026, 1, 1).unwrap(),
            arcs: Default::default(),
            evidence: proof("coverage of mark"),
        }],
    };
    let excerpt = Excerpt {
        lines: (&release("SRC-NA-001", 41), &CanonicalTable::new(rows)),
        nodes: (
            &release("SRC-NA-002", 42),
            &CanonicalTable::new(nodes.into_values().collect()),
        ),
        capture: [UtcMillis::new(1_767_225_600_100); 2],
        assignments: &[],
    };
    excerpt.compare(&Request {
        filing: book,
        roster: &scope,
        allocation,
    })
}
fn report(rows: Vec<NarnArc>) -> Report {
    let mut options = Allocation::default();
    if rows.iter().any(|a| a.arc == 8) {
        options.joint.insert(
            key(8),
            Share {
                fraction: Rational::new(1, 2).unwrap(),
                evidence: proof("half"),
            },
        );
    }
    let r = compare(rows, &options, filing()).unwrap();
    assert!(!r.admitted_narn);
    assert_eq!(r.vintage_gap_ms, 100);
    eprintln!(
        "PO-NET-16 {} manifest={PIN} checks={} cells={}",
        Report::LABEL,
        r.identities,
        r.cells.len()
    );
    r
}
fn system(line: u16, column: char) -> Address {
    Address {
        area: Area::System,
        line,
        column,
    }
}
fn bc(column: char) -> Address {
    Address {
        area: Area::State("CA-BC".into()),
        line: 4,
        column,
    }
}

#[test]
fn bnsf_2025_known_answer() {
    let r = report(network());
    assert_eq!(Report::LABEL, "R-1 mileage parity");
    let classes = [11, 13, 14, 15, 16].map(|n| r.cells[&system(n, 'c')].filed.unwrap());
    assert_eq!(classes, [22925, 4, 40, 31, 9858]);
    assert_eq!(classes.into_iter().sum::<u64>(), 32858);
    assert_eq!(r.cells[&system(57, 'c')].filed, Some(32858));
    let ca = Address {
        area: Area::IncludedCanada,
        line: 57,
        column: 'c',
    };
    assert_eq!(r.cells[&ca].filed, Some(116));
    // Unobserved class 2 stays a residual in this control.
    assert_eq!(r.cells[&ca].difference, Some(integer(-4)));
    for (col, amount) in [('b', 22), ('f', 25), ('g', 47), ('h', 16)] {
        let c = &r.cells[&bc(col)];
        assert_eq!(c.filed, Some(amount));
        assert_eq!(c.difference, Some(Rational::ZERO));
    }
    assert_eq!(r.cells.len(), 21 * 7 + 32 * 8);
    let mut states = 0;
    for (a, c) in &r.cells {
        let state = matches!(&a.area, Area::State(_)) && a.column == 'b';
        states += usize::from(state);
        assert_eq!(c.threshold.is_some(), state || *a == system(11, 'c'));
        if c.unsupported.is_some() {
            assert!(c.difference.is_none() && c.unexplained.is_none());
        } else {
            assert!(c.unexplained.is_some());
            if c.difference != Some(Rational::ZERO) {
                assert!(!c.classes.is_empty());
            }
        }
    }
    assert_eq!(states, 31);
    // Record the digest of the actual consumer report, independently
    // of the artificial rows above. Never call it an admitted release.
    let output = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args([
            "--robot",
            "net",
            "rights",
            "parity",
            "--r1",
            "fixture:bnsf-2025-v1",
        ])
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let env: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let digest = format!("blake3:{}", frr_cli::data_digest(&env["data"]));
    assert_eq!(env["artifact_digest"], digest);
    assert_eq!(env["data"]["admitted"], false);
    assert_eq!(env["data"]["label"], Report::LABEL);
    assert_eq!(
        env["data"]["report"]["cells"].as_array().unwrap().len(),
        r.cells.len()
    );
    assert_eq!(
        env["data"]["report"]["arithmetic"]["differences"],
        serde_json::json!([])
    );
    eprintln!("PO-NET-16 parity_report={digest} manifest={PIN} scope=UnadmittedExcerpt");
}

#[test]
fn double_count_canada() {
    let mut rows = filing().rows.clone();
    let s = rows
        .iter_mut()
        .find_map(|row| match &mut row.schedule {
            Schedule::S700(s) if s.scope == Scope::System && row.line == 57 => Some(s),
            _ => None,
        })
        .unwrap();
    s.c_to_i[0] = Some(Miles::parse("32974").unwrap());
    let err = compare(
        network(),
        &Allocation::default(),
        &CanonicalTable::new(rows),
    )
    .unwrap_err();
    let Fault::FiledArithmetic(fault) = err else {
        panic!("plant reached the network")
    };
    assert!(fault.differences.iter().any(|d| d.schedule == 700
        && d.line == 57
        && d.column == 'c'
        && d.calculated_miles == 32858));
    eprintln!("PO-NET-16 parity manifest={PIN} planted 32858+116 rejected before mapping");
}
fn plant(rows: Vec<NarnArc>, target: Address, delta: Rational, same_total: bool) -> Report {
    let baseline = report(network());
    let corrupt = report(rows);
    let a = &baseline.cells[&target];
    let b = &corrupt.cells[&target];
    assert_eq!(a.filed, b.filed);
    assert_eq!(a.difference, Some(Rational::ZERO), "{target:?}");
    assert_eq!(b.unexplained, Some(delta), "{target:?}");
    assert!(b.classes.contains(&Class::Unexplained));
    if same_total {
        assert_eq!(
            baseline.cells[&system(57, 'c')].mapped,
            corrupt.cells[&system(57, 'c')].mapped
        );
    }
    eprintln!("parity plant caught at {target:?}, unexplained={delta:?}");
    corrupt
}
#[test]
fn fractional_joint_length() {
    let mut rows = network();
    rows[7].miles = Some("235.5".into());
    rows[7].length_mm = miles_mm("235.5");
    plant(rows, system(9, 'c'), Rational::new(-471, 2).unwrap(), false);
}
#[test]
fn owned_unoperated_in_operated() {
    let mut rows = network();
    rows[2].net = Some("M".into());
    let bad = plant(rows, bc('g'), integer(16), false);
    assert_eq!(bad.cells[&bc('h')].unexplained, Some(integer(-16)));
}
#[test]
fn extra_main_track() {
    let mut rows = network();
    rows[4].tracks = Some(4);
    let bad = plant(rows, system(11, 'e'), integer(530), true);
    assert!(bad.cells[&system(11, 'e')].threshold.is_none());
}
#[test]
fn foreign_mileage() {
    let mut rows = network();
    assert!(
        report(rows.clone())
            .diagnostics
            .iter()
            .any(|d| d.arc == 10 && d.class == Class::OutsideScope)
    );
    rows[9] = arc(10, "US-IA", "11");
    plant(rows, system(11, 'c'), integer(11), false);
}
#[test]
fn wrong_operating_class() {
    let mut rows = network();
    rows[0] = tr(rows[0].clone());
    let bad = plant(rows, bc('b'), integer(-22), true);
    assert_eq!(bad.cells[&bc('b')].threshold, Some(Verdict::Fail));
    assert_eq!(bad.cells[&bc('g')].difference, Some(Rational::ZERO));
    assert_eq!(bad.cells[&system(16, 'c')].difference, Some(integer(22)));
}

#[test]
fn map_tracks3() {
    let mut a = arc(1, "US-IA", "15.5");
    a.tracks = Some(3);
    let r = report(vec![a]);
    for c in ['c', 'd', 'e'] {
        assert_eq!(
            r.cells[&system(11, c)].mapped,
            Rational::new(31, 2).unwrap()
        );
    }
    assert_eq!(
        r.cells[&system(11, 'i')].mapped,
        Rational::new(93, 2).unwrap()
    );
}
#[test]
fn map_parallel_pair() {
    let a = arc(1, "US-IA", "14");
    let mut b = a.clone();
    b.object_id = 2;
    b.arc = 2;
    let both = report(vec![a.clone(), b.clone()]);
    assert_eq!(both.cells[&system(11, 'c')].mapped, integer(28));
    assert!(
        both.diagnostics
            .iter()
            .any(|d| d.class == Class::ParallelRepresentation && d.evidence.is_none())
    );
    let evidence = proof("one road");
    let alloc = Allocation {
        multiple_tracks: vec![OneRoad {
            representative: key(1),
            parallel: key(2),
            evidence,
        }],
        ..Allocation::default()
    };
    let one = compare(vec![b, a], &alloc, filing()).unwrap();
    assert_eq!(one.cells[&system(11, 'c')].mapped, integer(14));
    assert!(
        one.diagnostics
            .iter()
            .any(|d| d.class == Class::ParallelRepresentation && d.evidence == Some(evidence))
    );
}
#[test]
fn map_cpkc_attribution() {
    let mut a = arc(1, "US-IA", "33");
    a.owner_candidates = vec!["CPKC".into()];
    let r = report(vec![a]);
    assert_eq!(r.cells[&system(11, 'c')].mapped, Rational::ZERO);
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.class == Class::RespondentAttribution && d.miles == integer(33))
    );
}
#[test]
fn map_trkrghts_rrowner() {
    let mut a = arc(1, "US-IA", "12");
    a.trackage_rights = vec!["BNSF".into()];
    let r = report(vec![a]);
    assert_eq!(r.cells[&system(11, 'c')].mapped, integer(12));
    assert_eq!(r.cells[&system(16, 'c')].mapped, Rational::ZERO);
}

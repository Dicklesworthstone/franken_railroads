#![cfg(test)]
use super::*;
use crate::fixture::test_support::*;

#[test]
fn fixture_yards_load() {
    let a = FixtureYard::flat(YardId::new(90), plan()).unwrap();
    let b = FixtureYard::hump(YardId::new(91), plan()).unwrap();
    assert_eq!(a.name, "fx-flat-1");
    assert_eq!(b.name, "fx-hump-1");
    assert_eq!(a.jobs_by_shift, [1; 3]);
    assert_eq!(a.spec.id, YardId::new(90));
    assert_eq!(b.spec.id, YardId::new(91));
    for (doc, counts) in [(&a, [2, 6, 2, 1, 0, 1, 1]), (&b, [8, 32, 6, 0, 0, 0, 3])] {
        let s = &doc.spec;
        s.validate().unwrap();
        assert_eq!(s.basis, YardDataBasis::Synthetic);
        assert_eq!(s.colour, EvidenceColour::Unrated);
        assert_eq!(s.plan, plan());
        assert_eq!(
            [
                s.receiving.len(),
                s.bowl.len(),
                s.departure.len(),
                s.interchange.len(),
                s.staging.len(),
                s.rip.len(),
                s.leads.len()
            ],
            counts
        );
        let n = s.tracks().count();
        assert_eq!(s.tracks().map(|t| t.unit).collect::<BTreeSet<_>>().len(), n);
        eprintln!(
            "{} digest {:?}, {n} tracks, {} leads, synthetic and unrated",
            doc.name,
            doc.digest,
            s.leads.len()
        );
    }
    assert!(matches!(a.spec.sort, SortSpec::Flat { leads: 1, .. }));
    assert!(matches!(
        b.spec.sort,
        SortSpec::Hump {
            push_engines: 2,
            trim_leads: 2,
            ..
        }
    ));
    for (role, count) in [(ServerRole::InboundInspect, 3), (ServerRole::AirTest, 2)] {
        let pool = b.spec.servers.iter().find(|p| p.role == role).unwrap();
        assert_eq!(pool.count_by_shift, [count; 3]);
        assert!(pool.service.sample(0).unwrap() < pool.service.sample(u32::MAX).unwrap());
    }
    let SortSpec::Flat { per_cut, .. } = a.spec.sort else {
        unreachable!()
    };
    for (cars, cuts, ms) in [
        (1, 1, 120000),
        (3, 2, 180000),
        (4, 2, 270000),
        (11, 3, 390000),
        (12, 5, 480000),
    ] {
        assert_eq!(per_cut.lookup(cars, cuts).unwrap().sample(456).unwrap(), ms);
    }
    assert!(per_cut.lookup(0, 1).is_none() && per_cut.lookup(2, 0).is_none());
}

#[test]
fn malformed_topology_or_unjustified_standing_is_refused() {
    let raw = include_str!("../../../../fixtures/yard/fx-flat-1.toml");
    for (old, bad) in [
        ("id = 2, role", "id = 1, role"),
        ("clear_mm = 600000", "clear_mm = 0"),
        ("role = \"Bowl\"", "role = \"Rip\""),
        ("[[\"A\", 1]]", "[[\"B\", 9]]"),
        ("serves = [1, 2,", "serves = [2,"),
        ("cars = [1, 4, 12]", "cars = [1, 4, 4]"),
        ("120000, 180000, 300000", "120000, 180000"),
        ("service_ms = 900000", "service_ms = -42"),
        ("colour = \"Synthetic\"", "colour = \"Verified\""),
        ("basis = \"Synthetic\"", "basis = \"Partner\""),
    ] {
        let planted = raw.replacen(old, bad, 1);
        assert_ne!(planted, raw);
        assert!(
            FixtureYard::parse(&planted, YardId::new(22), plan()).is_err(),
            "accepted {bad}"
        );
    }
    let mut layout = flat();
    let SortSpec::Flat {
        ref mut per_cut, ..
    } = layout.sort
    else {
        unreachable!()
    };
    per_cut.cells.swap(0, 1);
    assert_eq!(layout.validate(), Err(SpecFault::CutTable));
    eprintln!("10 malformed fixture documents and a cell permutation rejected");
}

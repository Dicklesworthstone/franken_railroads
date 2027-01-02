use super::*;

fn registry() -> Registry {
    toml::from_str(REGISTRY).unwrap()
}

fn pair() -> Pair {
    registry().pair("720AD", "755L104").unwrap()
}

#[test]
fn displayed_total_shortcut_fails() {
    let reg = registry();
    assert_eq!(reg.0.len(), 2);
    for (a, b) in [
        ("720TOTAL", "755L104"),
        ("755L104", "720TOTAL"),
        ("720AD", "720AD"),
        ("720AD", "755L103"),
        ("720AD", "755L104 "),
        ("720AD", ""),
    ] {
        assert_eq!(reg.pair(a, b), Err(Error::Operand));
    }
    for change in [
        REGISTRY.replace("b*c", "b+c"),
        REGISTRY.replace("[104]", "[103]"),
        REGISTRY.replace("scale = 1000", "scale = 100"),
        REGISTRY.replace("million_gtm", "thousand_gtm"),
        REGISTRY.replace("half_even", "half_up"),
        REGISTRY.replace("1, 2, 3, 4", "6"),
    ] {
        let reg: Registry = toml::from_str(&change).unwrap();
        assert_eq!(reg.pair("720AD", "755L104"), Err(Error::Registry));
    }
    println!("Two registered GTM definitions, unlisted labels and altered line/unit rules refused");
}

// A constructed population for T-YC-2. All changes below exercise the
// same comparison used on the filed products, without touching a golden.
fn trial(a: Rational, b: Rational) -> Result<Comparison, Error> {
    use super::super::operating::report;
    let w = PopulationWitness::resolve(PopulationWitness::WORKBOOK).unwrap();
    let value = |i: usize, x, s| Value {
        operand: w.operands[i],
        snapshot: w.scope_evidence[i].snapshot,
        table: w.scope_evidence[i].table,
        million_gtm: report(x, s).unwrap(),
    };
    let track = value(0, a, 100);
    Products {
        track,
        train: value(1, b, 1000),
        displayed: Value {
            operand: Operand::Displayed,
            ..track
        },
    }
    .compare(pair(), Some(&w))
}

#[test]
fn same_population_unit_swap_fails() {
    use Disposition::*;
    let b = Rational::from_integer(1000);
    for (a, expected) in [
        (1_000_000, Fail),
        (1, Fail),
        (1010, Fail),
        (990, Fail),
        (1000, Pass),
        (999, Pass),
        (1001, Pass),
    ] {
        let c = trial(Rational::from_integer(a), b).unwrap();
        assert_eq!(c.disposition, expected, "{a}/1000 {}", c.residual_display);
    }
    for d in [-1_i128, 1] {
        let drift = |n: i128| Rational::new(10_000_000 + d * n, 10_000).unwrap();
        assert_eq!(trial(drift(49), b).unwrap().disposition, Pass);
        // All three print the same percentage. Compare each unrounded
        // residual and require the boundary itself to remain inclusive.
        let shown = if d < 0 { "-0.1000%" } else { "0.1000%" };
        for (n, expected) in [(9_999, Pass), (10_000, Pass), (10_001, Fail)] {
            let c = trial(drift(n), b).unwrap();
            assert_eq!(c.residual_percent, Rational::new(d * n, 100_000).unwrap());
            assert_eq!(c.residual_display, shown);
            assert_eq!(c.disposition, expected, "exact residual {d} × {n}/100000%");
        }
    }
    assert_eq!(trial(b, Rational::ZERO), Err(Error::Arithmetic));
    assert_eq!(trial(Rational::from_integer(-1), b), Err(Error::Arithmetic));
    assert_eq!(
        percent(Rational::from_integer(i128::MAX), Rational::ONE),
        Err(Error::Arithmetic)
    );
    println!("±0.1% inclusive, just outside fails even at identical display, ×1000 and +1% fail");
}

#[cfg(feature = "fixture-adapter")]
mod filing {
    use super::*;
    use crate::excerpts::offline;

    fn input(name: &str) -> Option<Vec<u8>> {
        let bytes: &[u8] = match name {
            "720.txt" => {
                include_bytes!("../../../../../fixtures/ingest/SRC-US-094/1.0/quarantine/720.txt")
            }
            "755.txt" => {
                include_bytes!("../../../../../fixtures/ingest/SRC-US-094/1.0/quarantine/755.txt")
            }
            _ => return None,
        };
        Some(bytes.to_vec())
    }

    fn bnsf() -> Products {
        offline::r1_fixture(input).unwrap().products
    }

    #[test]
    fn cross_schedule_is_discrepancy() {
        let p = bnsf();
        let c = p.compare(pair(), None).unwrap();
        assert_eq!(c.disposition, Disposition::ScopeDiscrepancy);
        assert_eq!(c.residual_display, "-0.0016%");
        assert_eq!(
            c.residual_percent,
            Rational::new(-14732, 8_959_143).unwrap()
        );
        assert!(c.witness.is_none());
        let reverse = registry().pair("755L104", "720AD").unwrap();
        let r = p.compare(reverse, None).unwrap();
        assert_eq!(r.disposition, Disposition::ScopeDiscrepancy);
        assert!(r.residual_percent > Rational::ZERO);
        assert_ne!(
            r.residual_percent,
            c.residual_percent.checked_neg().unwrap()
        );
        println!(
            "Different populations, residual against line 104 is {}",
            c.residual_display
        );
    }

    #[test]
    fn operand_values_pinned() {
        let p = bnsf();
        assert_eq!(
            p.track.million_gtm.exact,
            Rational::new(111_987_446, 100).unwrap()
        );
        assert_eq!(
            p.train.million_gtm.exact,
            Rational::new(1_119_892_875, 1000).unwrap()
        );
        assert_eq!(
            p.displayed.million_gtm.exact,
            Rational::new(146_506_278, 100).unwrap()
        );
        assert_eq!(
            p.known_answers(&registry()).unwrap(),
            include_bytes!("../../../../../fixtures/ingest/SRC-US-094/1.0/known_answers.json")
        );
        println!(
            "BNSF 2025 A–D, line 104 and rejected displayed total including snapshot and table roots"
        );
    }

    #[test]
    fn witness_resolves_comparison() {
        let p = bnsf();
        let w = || PopulationWitness::resolve(PopulationWitness::FIXTURE).unwrap();
        let c = p.compare(pair(), Some(&w())).unwrap();
        assert_eq!(c.disposition, Disposition::Pass);
        assert_eq!(c.witness, Some("test-only-common-population"));
        let other = PopulationWitness::resolve(PopulationWitness::WORKBOOK).unwrap();
        assert_eq!(p.compare(pair(), Some(&other)), Err(Error::Witness));
        let reverse = registry().pair("755L104", "720AD").unwrap();
        assert_eq!(p.compare(reverse, Some(&w())), Err(Error::Witness));
        for i in 0..4 {
            let mut bad = w();
            match i {
                0 => bad.scope_evidence[0].synthetic_support.clear(),
                1 => bad.scope_evidence[1].synthetic_support.push('x'),
                2 => bad.scope_evidence[0].snapshot = bad.scope_evidence[1].snapshot,
                _ => bad.scope_evidence[1].table = bad.scope_evidence[0].table,
            }
            assert_eq!(p.compare(pair(), Some(&bad)), Err(Error::Witness));
        }
        println!(
            "Only the counterfactual with matching ordered operands, support, snapshots and table roots grades"
        );
    }

    #[test]
    fn damaged_or_crossed_objects_do_not_resolve() {
        assert!(input("700-702.txt").is_none());
        assert!(input("../quarantine/720.txt").is_none());
        for file in ["720.txt", "755.txt"] {
            let missing = offline::r1_fixture(|name| if name == file { None } else { input(name) });
            assert!(
                matches!(missing, Err(offline::R1Error::Input(_))),
                "missing {file} must fail even when the other snapshot is available"
            );
            let bad = offline::r1_fixture(|name| {
                let mut data = input(name)?;
                if name == file {
                    data[0] ^= 1;
                }
                Some(data)
            });
            assert!(matches!(bad, Err(offline::R1Error::Input(_))));
        }
        assert!(offline::r1_fixture(|_| input("755.txt")).is_err());
        assert!(offline::r1_fixture(|_| None).is_err());
        println!(
            "No implicit fallback to SRC-US-032 for missing, crossed or damaged private inputs"
        );
    }
}

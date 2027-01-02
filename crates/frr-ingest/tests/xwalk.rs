//! Real, local archive excerpts. No live source admission.
use frr_core::time::{CivilDate, UtcMillis};
use frr_ingest::{
    agtransport, carrier,
    ep724::{Days, PeriodBasis},
    xwalk::identity,
};
use frr_src::check::DriftKind;

#[test]
fn identity_drift_crosswalk() {
    let csv = include_bytes!("../../../fixtures/ingest/ep724/cpkc.csv");
    assert_eq!(
        frr_core::Digest::hash(csv).to_string(),
        "11fdc82a88bca7bb240abb6416f28b3a19bbf615ff2e442e9ddb36c4567ffe3e"
    );
    let input = agtransport::mirror(
        agtransport::dataset("SRC-US-043").unwrap(),
        csv,
        Some(UtcMillis::new(1_795_098_168_000)),
    )
    .unwrap();
    let drift = identity::cpkc(&input).unwrap();
    assert_eq!(drift.drift, DriftKind::Identity);
    assert_eq!(drift.successors.len(), 11);
    for (name, n) in [("CP", 20), ("KCS", 14)] {
        assert_eq!(
            drift
                .predecessors
                .iter()
                .filter(|r| r.reporter == name)
                .count(),
            n
        );
    }
    let lookup = |label: &str| {
        drift
            .predecessors
            .iter()
            .find(|r| r.label == label)
            .unwrap()
            .successor_candidate
            .as_deref()
    };
    assert_eq!(lookup("BENSENVILLE"), Some("Bensenville"));
    assert_eq!(lookup("Jackson"), Some("Jackson"));
    assert_eq!(lookup("Laredo Yard"), None);
    assert_eq!(lookup("System Average"), None);
    assert_eq!(drift.continuity, frr_src::drift::identity::BLOCKED);
    println!(
        "CP 20 and KCS 14 to CPKC 11 observed labels. No inherited continuity. Input {}",
        drift.input
    );
}

#[test]
fn cpkc_period_key() {
    let key = |bytes: &[u8]| {
        carrier::carrier(bytes)
            .unwrap()
            .table
            .rows
            .into_iter()
            .find(|r| r.key.item == 2 && r.key.series[1] == "BENSENVILLE")
            .unwrap()
            .key
    };
    let first = key(include_bytes!(
        "../../../fixtures/ingest/SRC-US-041/2.0/input.xlsx"
    ));
    let next = key(include_bytes!(
        "../../../fixtures/ingest/SRC-US-041/2.0/cp-2025-05-14/input.xlsx"
    ));
    let may = |d| CivilDate::new(2025, 5, d).unwrap();
    let both = identity::windows(may(14), &first, &next);
    assert_eq!(both.left.reporter, "CPKC");
    assert!(both.same_perimeter);
    assert!(!both.same_period);
    assert_ne!(both.left.revision, both.right.revision);
    assert_eq!(both.left.period.basis, PeriodBasis::SaturdayFriday);
    assert_eq!(
        both.left.period.days,
        Days {
            start: may(3),
            end: may(10)
        }
    );
    assert_eq!(both.right.period.basis, PeriodBasis::SundaySaturday);
    assert_eq!(
        both.right.period.days,
        Days {
            start: may(4),
            end: may(11)
        }
    );
    let mut predecessor = first.clone();
    predecessor.reporter = "CP".into();
    let separate = identity::windows(may(14), &first, &predecessor);
    assert!(!separate.same_perimeter && separate.same_period);
    println!("Both original week 19 measurements retained {both:?}");
}

#[cfg(feature = "fixture-adapter")]
mod registered {
    use frr_ingest::xwalk::{
        Class, Fault, Mirror, Reason, Status,
        fixtures::{MISSING_YARD, SPEC, Trial, transition},
    };

    #[test]
    fn seeded_copies_lose_the_affected_equal_keys_only() {
        let trial = Trial::freeze(SPEC).unwrap();
        let m = Mirror::new("SRC-US-043").unwrap();
        let clean = trial.run(m).unwrap();
        let controls = trial.seeded().unwrap();
        assert_eq!(controls.len(), 5);
        let mut identities = std::collections::BTreeSet::new();
        identities.insert(clean.report().observed.table);
        for (name, lost, status, reason, extra) in [
            ("cell", 1, Status::Divergent, Reason::OutsideBound, 0),
            ("unit_x1000", 41, Status::Divergent, Reason::OutsideBound, 0),
            ("identity_rename", 4, Status::Missing, Reason::Absent, 4),
            ("missing_series", 4, Status::Missing, Reason::Absent, 0),
            (
                "carrier_method",
                41,
                Status::Noncomparable,
                Reason::Definition,
                44,
            ),
        ] {
            let c = &controls[name];
            assert!(identities.insert(c.table), "{name}");
            assert_eq!((c.witness, c.reason), (status, Some(reason)), "{name}");
            assert_eq!(c.independent, extra, "{name}");
            assert_eq!(c.lost_equal, lost, "{name}");
            assert_eq!(c.counts.expected, 44, "{name}");
            assert_eq!(c.counts.equal + lost as u64, 41, "{name}");
            println!("{name} {c:?}");
        }
        assert_eq!(trial.run(m).unwrap().digest(), clean.digest());
    }

    #[test]
    fn transition_retains_each_source() {
        let t = transition().unwrap();
        assert_eq!(
            t.inputs.map(|d| d.to_string()),
            [
                "d99f4f1836e7cfa65f170ba2108215e2bc18ba1d5cee7a2bd698507fdffd528a",
                "4170a96f16c1adf59a347da6dc76e16cdab06c42acd15fb5ed64cef2009ecf9d",
                "11fdc82a88bca7bb240abb6416f28b3a19bbf615ff2e442e9ddb36c4567ffe3e",
            ]
        );
        assert!(!t.windows.same_period && t.windows.same_perimeter);
        assert_eq!(t.yards.predecessors.len(), 34);
        assert_eq!(t.yards.successors.len(), 11);
        println!("Bensenville windows and 45 labels pinned to three original excerpts");
    }

    #[test]
    fn eight_independent_comparisons_reopen_identical_receipts() {
        let trial = Trial::freeze(SPEC).unwrap();
        assert_eq!(trial.frame.minimum(), 4);
        assert_eq!(trial.frame.mirrors().len(), 8);
        println!(
            "inventory {} frame {} cut {}",
            trial.inventory,
            trial.frame.id(),
            trial.frame.cut()
        );
        // Independent Decimal comparison over the four original filing
        // columns, using exact agreement throughout. Each list contains
        // expected, comparable, equal, divergent, missing, noncomparable.
        let expected = [
            ("SRC-US-042", Class::Pass, [2084, 1319, 1286, 33, 765, 0]),
            ("SRC-US-043", Class::Divergent, [44, 44, 41, 3, 0, 0]),
            ("SRC-US-044", Class::Pass, [32, 32, 32, 0, 0, 0]),
            ("SRC-US-045", Class::Divergent, [128, 96, 89, 7, 32, 0]),
            ("SRC-US-046", Class::Divergent, [36, 36, 7, 29, 0, 0]),
            (
                "SRC-US-047",
                Class::InsufficientOverlap,
                [48, 0, 0, 0, 0, 48],
            ),
            ("SRC-US-048", Class::Divergent, [56, 56, 48, 8, 0, 0]),
            (
                "SRC-US-049",
                Class::InsufficientOverlap,
                [272, 0, 0, 0, 88, 184],
            ),
        ];
        for (src, class, totals) in expected {
            let m = Mirror::new(src).unwrap();
            let receipt = trial.run(m).unwrap();
            let report = receipt.report();
            let c = report.overall.counts;
            assert_eq!(
                [
                    c.expected,
                    c.comparable,
                    c.equal,
                    c.divergent,
                    c.missing,
                    c.noncomparable
                ],
                totals,
                "{src}"
            );
            assert_eq!(report.overall.class, class, "{src}");
            assert_eq!(c.expected, c.comparable + c.missing + c.noncomparable);
            assert_eq!(c.comparable, c.equal + c.divergent);
            assert_eq!(
                c.expected,
                report
                    .series
                    .iter()
                    .map(|s| s.1.counts.expected)
                    .sum::<u64>()
            );
            assert_eq!(
                c.expected,
                report
                    .metrics
                    .values()
                    .map(|s| s.counts.expected)
                    .sum::<u64>()
            );
            let mut bytes = receipt.canonical_bytes().unwrap();
            let again = trial.frame.reopen(&trial.store, m, &bytes).unwrap();
            assert_eq!(again.digest(), receipt.digest());
            bytes.push(b' ');
            assert_eq!(
                trial.frame.reopen(&trial.store, m, &bytes).unwrap_err(),
                Fault::Backfill
            );
            for row in &report.rows {
                assert_eq!(
                    receipt.substitute(report.cut, row.id).is_ok(),
                    row.status == Status::Equal
                );
            }
            if m.source() == "SRC-US-047" || m.source() == "SRC-US-049" {
                assert!(report.rows.iter().any(|c| c.reason == Some(Reason::Period)));
                assert_eq!(c.comparable, 0);
            }
            println!("{} {:?} {}", m.source(), report.overall, receipt.digest());
        }
    }

    #[test]
    fn missing_yard_changes_the_snapshot_and_keeps_the_denominator() {
        let m = Mirror::new("SRC-US-043").unwrap();
        let clean = Trial::freeze(SPEC).unwrap();
        let planted = Trial::freeze(MISSING_YARD).unwrap();
        assert_ne!(clean.inventory, planted.inventory);
        assert_ne!(clean.frame.id(), planted.frame.id());
        let good = clean.run(m).unwrap();
        let red = planted.run(m).unwrap();
        let before = good.report().overall.counts;
        let after = red.report().overall.counts;
        assert_eq!(before.expected, 44);
        assert_eq!(before.comparable, 44);
        assert_eq!(after.expected, 44);
        assert_eq!(after.comparable, 40);
        assert_eq!(after.missing, 4);
        assert_eq!(
            red.report()
                .rows
                .iter()
                .filter(|r| r.slot.series.label == "BARSTOW, CA" && r.status == Status::Missing)
                .count(),
            4
        );
        println!("Barstow removed from the mirror only. Expected population stayed 44.");
    }
}

//! Isolated proof-verifier inputs for BD-0046. These are deliberately
//! constructed transcripts, never a report about an actual host.
use super::*;
use frr_harness::obligations::ObligationRow;

pub(super) const IDS: [&str; 4] = ["PO-RT-1", "PO-RT-2", "PO-RT-3", "PO-RT-4"];

pub(super) fn producers(id: &str) -> &'static [&'static str] {
    match id {
        "PO-RT-1" => &["BD-0046.3", "BD-0080"],
        "PO-RT-2" => &["BD-0046.1"],
        "PO-RT-3" => &["BD-0046.2"],
        "PO-RT-4" => &["BD-0046.3"],
        _ => &[""],
    }
}

pub(super) fn captures<'a>(
    row: &'a ObligationRow,
    defect: &str,
) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut suites: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for selected in &row.tests {
        let (binary, name) = selected.as_str().split_once("::").unwrap();
        suites.entry(binary).or_default().insert(name);
    }
    let library = suites.get_mut("frr-runtime/lib").unwrap();
    // A full lib run can also contain unrelated green tests. They must
    // neither stand in for the named controls nor inflate PO coverage.
    library.insert("unrelated::control");
    match defect {
        "substitute" => {
            assert!(library.remove("lab::rt4::tests::committed_keys_strictly_increase"));
            library.insert("other::committed_keys_strictly_increase");
        }
        "missing-dpor" => {
            assert!(library.remove("lab::rt3::schedules::dpor_reply_loss"));
        }
        "missing-slice-case" => {
            assert!(library.remove("sweep::tests::expiry_recovery"));
        }
        "missing-native-case" => {
            assert!(library.remove("native_store::restart::native_restart_cancel"));
        }
        "wrong-binary" => {
            let case = "native_store::rt2::exact_retry_after_head_advance";
            assert!(library.remove(case));
            suites.get_mut("frr-store/lib").unwrap().insert(case);
        }
        "missing-cost" => {
            suites.remove("frr-bench/durability").unwrap();
        }
        "default-in-native" => {
            let case = "native_durability_never_substitutes_the_memory_driver";
            suites.remove("frr-bench/durability-default").unwrap();
            suites.get_mut("frr-bench/durability").unwrap().insert(case);
        }
        _ => {}
    }
    suites
}

#[test]
fn po_rt_registry_entries() {
    let baseline = historical(WEEK_ONE).unwrap();
    let live = ObligationRegistry::load_from_str(OBLIGATIONS_TOML).unwrap();
    let pending = pending_registry();
    let data = ObligationRegistry::load_from_str(&pending).unwrap();
    let mut mutants = BTreeSet::new();
    let mut cases = BTreeSet::new();
    for (po, (n_tests, n_mutants)) in IDS.into_iter().zip([(18, 3), (40, 4), (17, 3), (2, 1)]) {
        let historical = baseline.get(po).unwrap();
        assert_eq!(historical.row.tests[0].as_str(), po);
        let candidate = live.get(po).unwrap();
        let row = &candidate.row;
        assert_eq!(candidate.plan_line, historical.plan_line);
        assert_eq!(row, &data.get(po).unwrap().row);
        assert_ne!(row, &historical.row);
        assert_eq!((row.tests.len(), row.mutations.len()), (n_tests, n_mutants));
        assert!(row.tests.iter().all(|id| cases.insert(id.as_str())));
        assert!(row.mutations.iter().all(|id| mutants.insert(id.as_str())));
        let mut fixed = row.clone();
        fixed.tests.clone_from(&historical.row.tests);
        fixed.mutations.clone_from(&historical.row.mutations);
        assert_eq!(&fixed, &historical.row, "only selectors may migrate");
        eprintln!(
            "{po}: {n_tests} tests {n_mutants} mutants scope {}",
            scope_digest(row).unwrap()
        );

        // No actual status is assigned here. An isolated complete receipt
        // set should advance precisely one row with the frozen selectors.
        let result = check(&write_cases(po, ""));
        assert!(result.valid(), "{po}: {:?}", result.errors);
        assert_eq!(
            (result.total, result.pending, result.substantiated),
            (309, 308, 1)
        );
        for (id, verdict) in result.results {
            assert_eq!(
                verdict,
                if id == po { "substantiated" } else { "pending" },
                "{id}"
            );
        }
        for selector in [row.tests[0].as_str(), row.mutations[0].as_str()] {
            let drift = pending.replacen(selector, "unreviewed-substitute", 1);
            assert_ne!(drift, pending);
            let dir = root();
            fs::write(dir.join(SOURCE), drift).unwrap();
            fs::write(dir.join(INDEX), "").unwrap();
            let report = check(&dir);
            assert_eq!(report.invalid, 1, "{po}: {:?}", report.errors);
            assert!(report.results[po].contains("foundation changed"));
        }
    }
    assert_eq!((cases.len(), mutants.len()), (77, 11));
    assert!(baseline.all_pending() && data.all_pending());
}

#[test]
fn runtime_rejects_partial_and_misattributed_evidence() {
    for (po, plant, why) in [
        ("PO-RT-1", "missing-slice", "required hosts"),
        ("PO-RT-1", "missing-drain", "required hosts"),
        ("PO-RT-1", "one-slice-host", "required hosts"),
        ("PO-RT-1", "missing-slice-case", "selection"),
        (
            "PO-RT-1",
            "swap-producer",
            "mutant mut-rt1-per-slice-cap-reset",
        ),
        (
            "PO-RT-2",
            "wrong-package",
            "mutant mut-rt2-readback-as-durable",
        ),
        ("PO-RT-2", "wrong-binary", "selection"),
        ("PO-RT-2", "missing-cost", "artifact roster"),
        ("PO-RT-2", "default-in-native", "artifact roster"),
        ("PO-RT-2", "extra-run", "incomplete run"),
        ("PO-RT-3", "missing-dpor", "selection"),
        ("PO-RT-3", "missing-native-case", "selection"),
        ("PO-RT-3", "missing-baseline", "missing baseline"),
        ("PO-RT-3", "missing-mutant", "unexecuted"),
        ("PO-RT-3", "inactive", "mutant"),
        ("PO-RT-4", "substitute", "selection"),
        ("PO-RT-4", "wrong-producer", "receipt producer"),
        ("PO-RT-4", "survived", "mutant"),
        ("PO-RT-4", "host", "host"),
        ("PO-RT-4", "revision", "stale"),
    ] {
        let result = check(&write_cases(po, plant));
        eprintln!("{po} {plant}: {:?}", result.errors);
        assert!(!result.valid());
        assert_eq!((result.pending, result.substantiated), (308, 0));
        assert!(
            result.results[po].contains(why),
            "{plant}: {:?}",
            result.errors
        );
    }
}

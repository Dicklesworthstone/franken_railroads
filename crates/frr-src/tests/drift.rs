//! BD-0072.1 unit tests 1-3, 7-15, 25 and 26. They cover the seven deterministic drift detectors
//! over the planted fixtures in `fixtures/drift/`, the eight-key verdict, BD-0030's row-delta input
//! and the `DetectorSetVersion`. Each test logs what it checked, so a failure explains itself.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use frr_core::digest::ContentHash;
use frr_src::check::{
    DetectorSetVersion, DriftCheck, DriftKind, DriftValue, GranularityContract, RelTolerance,
    SemanticMonitorMode, UnitInvariant,
};
use frr_src::drift::unit::{self, IdentityOutcome};
use frr_src::drift::{
    self, Admitted, DetectorSet, Exact, Factor, Relocation, Row, RowDelta, SevenChecks, Thresholds,
};
use frr_src::{AccessMode, SchemaContract, Sha256, SnapshotId};
use serde_json::Value;

macro_rules! fixture {
    ($p:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!("../../../fixtures/drift/", $p)))
            .expect($p)
    };
}

fn rows(v: &Value) -> Vec<Row> {
    serde_json::from_value(v.clone()).expect("rows")
}

fn row(v: &Value) -> Row {
    serde_json::from_value(v.clone()).expect("row")
}

fn admission(tag: &str) -> ContentHash {
    ContentHash::hash(tag.as_bytes())
}

fn notice() -> SnapshotId {
    SnapshotId(Sha256([7; 32]))
}

fn nz(n: u64) -> NonZeroU64 {
    NonZeroU64::new(n).expect("nonzero")
}

// ---------- the seven detectors over their fixtures (shared with tests 15 and 25) ----------

fn schema_case(candidate: bool) -> DriftCheck {
    let f = fixture!("schema/form71_crossingid_renamed.json");
    let contract: SchemaContract = serde_json::from_value(f["contract"].clone()).expect("contract");
    let which = if candidate { "candidate" } else { "admitted" };
    let observed = drift::schema::columns(&rows(&f[which]));
    drift::schema::check(&contract, &observed, Some(admission("form71")))
}

fn identity_case(candidate: bool) -> DriftCheck {
    let f = fixture!("identity/agtransport_cpkc.json");
    let field = f["field"].as_str().expect("field");
    let last = Admitted {
        admission: admission("agtransport"),
        view: drift::identity::codes(&rows(&f["admitted"]), field),
    };
    let which = if candidate { "candidate" } else { "admitted" };
    drift::identity::check(
        &drift::identity::codes(&rows(&f[which]), field),
        Some(&last),
    )
}

fn granularity_case(candidate: bool) -> DriftCheck {
    let f = fixture!("granularity/form55_one_county.json");
    let contract: GranularityContract =
        serde_json::from_value(f["contract"].clone()).expect("contract");
    let spans: BTreeMap<String, u64> = serde_json::from_value(f["spans"].clone()).expect("spans");
    let reporter = f["reporter"].as_str().expect("reporter");
    let which = if candidate { "candidate" } else { "admitted" };
    let observed = drift::granularity::support(&rows(&f[which]), reporter, &contract);
    drift::granularity::check(&observed, &spans, Some(admission("form55")))
}

fn r1_outcome(which: &str, tolerance: Option<RelTolerance>) -> IdentityOutcome {
    let f = fixture!("unit/r1_755_line104.json");
    let mut inv: UnitInvariant = serde_json::from_value(f["invariant"].clone()).expect("inv");
    if let Some(t) = tolerance {
        inv.tolerance = t;
    }
    let pops: BTreeMap<String, String> =
        serde_json::from_value(f["populations"].clone()).expect("populations");
    let obs = unit::observe(&inv, &row(&f[which]), &pops, true, None).expect("observe");
    unit::judge(&obs, &Thresholds::frozen(), Some(admission("r1")))
}

fn unit_case(candidate: bool) -> DriftCheck {
    let which = if candidate { "candidate" } else { "admitted" };
    unit::check(
        &[r1_outcome(which, None)],
        None,
        &Thresholds::frozen(),
        Some(admission("r1")),
    )
}

fn vintage_view(v: &Value) -> drift::vintage::VintageView {
    drift::vintage::VintageView {
        updated: drift::civil_date(v["updated"].as_str().expect("updated")).expect("date"),
        period_end: drift::civil_date(v["period_end"].as_str().expect("period_end")).expect("date"),
    }
}

fn vintage_case(candidate: bool) -> DriftCheck {
    let f = fixture!("vintage/statcan_23100274.json");
    let last = Admitted {
        admission: admission("statcan"),
        view: vintage_view(&f["admitted"]),
    };
    let which = if candidate { "candidate" } else { "control" };
    drift::vintage::check(&vintage_view(&f[which]), Some(&last))
}

fn location_case(candidate: bool) -> (DriftCheck, Option<Relocation>) {
    let f = fixture!("location/ep724_301.json");
    let which = if candidate { "probe" } else { "same_host_302" };
    let probe: drift::location::LocationProbe =
        serde_json::from_value(f[which].clone()).expect("probe");
    drift::location::check(&probe, notice())
}

fn restamp_case(candidate: bool) -> DriftCheck {
    let f = fixture!("restamp/form71_date_change_only.json");
    let stamp = f["stamp"].as_str().expect("stamp");
    let last = Admitted {
        admission: admission("form71-restamp"),
        view: drift::restamp::view(&rows(&f["admitted"]), stamp).expect("view"),
    };
    let which = if candidate { "candidate" } else { "changed" };
    let view = drift::restamp::view(&rows(&f[which]), stamp).expect("view");
    drift::restamp::check(&view, Some(&last))
}

fn seven(candidate: bool) -> (SevenChecks, Option<Relocation>) {
    let (location, relocation) = location_case(candidate);
    (
        SevenChecks {
            schema: schema_case(candidate),
            identity: identity_case(candidate),
            granularity: granularity_case(candidate),
            unit: unit_case(candidate),
            vintage: vintage_case(candidate),
            location,
            restamp: restamp_case(candidate),
        },
        relocation,
    )
}

// ---------- 1-3 ----------

#[test]
fn schema_rename_quarantine() {
    let check = schema_case(true);
    eprintln!("schema_rename_quarantine: crossingid renamed -> {check:?}");
    match &check {
        DriftCheck::Quarantine { stat, reason } => {
            assert_eq!(
                stat.value,
                DriftValue::Count(2),
                "one missing + one unexpected"
            );
            assert!(
                reason.contains("\"crossingid\"") && reason.contains("\"crossing_id\""),
                "the reason names both columns: {reason}"
            );
        }
        other => panic!("a renamed column admitted silently: {other:?}"),
    }
    let control = schema_case(false);
    eprintln!("schema_rename_quarantine: contract header -> {control:?}");
    assert!(matches!(control, DriftCheck::Clear { .. }), "{control:?}");
}

#[test]
fn identity_cpkc_notice() {
    let check = identity_case(true);
    eprintln!("identity_cpkc_notice: CP and KCS vanish, CPKC appears -> {check:?}");
    match &check {
        DriftCheck::Notice { stat, blocked_uses } => {
            assert_eq!(stat.value, DriftValue::Count(3), "CP, KCS, CPKC");
            assert_eq!(stat.reference, Some(admission("agtransport")));
            assert!(
                blocked_uses.contains(drift::identity::BLOCKED),
                "{blocked_uses:?}"
            );
        }
        other => panic!("a merger spliced the series: {other:?}"),
    }
    let control = identity_case(false);
    assert!(matches!(control, DriftCheck::Clear { .. }), "{control:?}");
    let none = drift::identity::check(&BTreeSet::new(), None);
    eprintln!("identity_cpkc_notice: no admitted cut -> {none:?}");
    assert!(matches!(none, DriftCheck::NotApplicable { .. }), "{none:?}");
}

#[test]
fn granularity_form55_notice() {
    let check = granularity_case(true);
    eprintln!("granularity_form55_notice: AAA spans 23 counties, reports 1 -> {check:?}");
    match &check {
        DriftCheck::Notice { stat, blocked_uses } => {
            assert_eq!(
                stat.value,
                DriftValue::Count(1),
                "only AAA collapsed; the one-county shortline is correct"
            );
            assert_eq!(
                blocked_uses,
                &BTreeSet::from([drift::granularity::BLOCKED.to_owned()])
            );
        }
        other => panic!("E085 repeats: {other:?}"),
    }
    let control = granularity_case(false);
    eprintln!("granularity_form55_notice: AAA across 3 counties -> {control:?}");
    assert!(matches!(control, DriftCheck::Clear { .. }), "{control:?}");
}

// ---------- 7-10: unit ----------

#[test]
fn unit_x1000_quarantine() {
    let out = r1_outcome("candidate", None);
    eprintln!("unit_x1000_quarantine: line 104 x1000 against its components -> {out:?}");
    assert!(matches!(out, IdentityOutcome::Fails { .. }), "{out:?}");
    let check = unit_case(true);
    match &check {
        DriftCheck::Quarantine { reason, .. } => {
            assert!(reason.contains("r1-755-line104-components"), "{reason}")
        }
        other => panic!("a magnitude error admitted: {other:?}"),
    }
    let exact = r1_outcome("admitted", None);
    let within = r1_outcome("within", None);
    eprintln!("unit_x1000_quarantine: exact -> {exact:?}; 351 ppm -> {within:?}");
    match &within {
        IdentityOutcome::Holds { stat, .. } => {
            assert_eq!(stat.value, DriftValue::Count(351), "ceil(433e6 / 1234567)");
            assert_eq!(stat.threshold, DriftValue::Count(1_000));
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(exact, IdentityOutcome::Holds { .. }), "{exact:?}");
    assert!(matches!(unit_case(false), DriftCheck::Clear { .. }));
    // A contract cannot widen the identity tolerance past the frozen 0.1%.
    let widened = r1_outcome("two_percent", Some(RelTolerance::Ppm(50_000)));
    eprintln!("unit_x1000_quarantine: 2% error under a 5% contract tolerance -> {widened:?}");
    match &widened {
        IdentityOutcome::Fails { stat, .. } => {
            assert_eq!(stat.threshold, DriftValue::Count(1_000))
        }
        other => panic!("tolerance widened: {other:?}"),
    }
}

/// 50 matched keys: `jumps` keys multiplied by a near-5,280 factor, two by ordinary growth, the rest
/// unchanged.
fn factor_pair(jumps: &[u64]) -> (BTreeMap<String, Exact>, BTreeMap<String, Exact>) {
    let mut old = Vec::new();
    let mut new = Vec::new();
    for i in 0..50u64 {
        let base = 1_000 + i;
        let key = format!("k{i:02}");
        let after = match (i as usize).checked_sub(jumps.len()) {
            None => (base * jumps[i as usize]).to_string(),
            Some(0) => format!("{}.{:02}", base * 103 / 100, base * 103 % 100),
            Some(1) => format!("{}.{:02}", base * 105 / 100, base * 105 % 100),
            Some(_) => base.to_string(),
        };
        let mut o = Row::new();
        o.insert("key".into(), key.clone());
        o.insert("miles".into(), base.to_string());
        old.push(o);
        let mut n = Row::new();
        n.insert("key".into(), key);
        n.insert("miles".into(), after);
        new.push(n);
    }
    (
        unit::values(&old, &["key"], "miles").expect("old"),
        unit::values(&new, &["key"], "miles").expect("new"),
    )
}

fn feet_per_mile() -> Factor {
    Factor {
        numerator: 5_280,
        denominator: nz(1),
    }
}

#[test]
fn unit_factor_jump_no_identity() {
    let th = Thresholds::frozen();
    let (old, new) = factor_pair(&[5_228, 5_250, 5_280, 5_300, 5_320, 5_332]);
    let scan = unit::factor_scan(&old, &new, &th);
    eprintln!("unit_factor_jump_no_identity: 6 of 50 keys x5,280±1%, 2 grew 3-5% -> {scan:?}");
    assert_eq!((scan.matched, scan.changed, scan.moved), (50, 8, 6));
    assert_eq!(scan.factor, Some(feet_per_mile()));
    assert!(scan.fires, "12% of keys moved by 5,280: {scan:?}");
    let check = unit::check(&[], Some(&scan), &th, None);
    match &check {
        DriftCheck::Quarantine { stat, .. } => assert_eq!(
            stat.value,
            DriftValue::Ratio {
                numerator: 6,
                denominator: nz(50)
            }
        ),
        other => panic!("a miles/feet swap admitted: {other:?}"),
    }
    let (same, still) = factor_pair(&[]);
    let calm = unit::factor_scan(&same, &still, &th);
    eprintln!("unit_factor_jump_no_identity: control, 2 grew -> {calm:?}");
    assert!(!calm.fires && calm.factor.is_none(), "{calm:?}");
}

#[test]
fn unit_factor_below_share() {
    let th = Thresholds::frozen();
    let (old, new) = factor_pair(&[5_228, 5_280, 5_300, 5_332]);
    let scan = unit::factor_scan(&old, &new, &th);
    eprintln!("unit_factor_below_share: 4 of 50 keys x5,280±1% -> {scan:?}");
    assert_eq!(
        scan.factor,
        Some(feet_per_mile()),
        "the median does sit at 5,280"
    );
    assert_eq!((scan.matched, scan.moved), (50, 4));
    assert!(!scan.fires, "8% < 10%: {scan:?}");
    let check = unit::check(&[], Some(&scan), &th, None);
    assert!(
        matches!(check, DriftCheck::Clear { .. }),
        "false quarantine: {check:?}"
    );
}

#[test]
fn unit_scope_discrepancy() {
    let f = fixture!("unit/scope_discrepancy.json");
    let inv: UnitInvariant = serde_json::from_value(f["invariant"].clone()).expect("inv");
    let pops: BTreeMap<String, String> =
        serde_json::from_value(f["populations"].clone()).expect("populations");
    let th = Thresholds::frozen();
    let candidate = row(&f["candidate"]);
    let obs = unit::observe(&inv, &candidate, &pops, true, None).expect("observe");
    let out = unit::judge(&obs, &th, None);
    eprintln!("unit_scope_discrepancy: line_102 over class_i_and_ii -> {out:?}");
    assert!(
        matches!(out, IdentityOutcome::Discrepancy { .. }),
        "{out:?}"
    );
    let check = unit::check(&[out], None, &th, None);
    match &check {
        DriftCheck::Notice { blocked_uses, .. } => {
            assert!(blocked_uses.contains(unit::BLOCKED), "{blocked_uses:?}")
        }
        other => panic!("a legitimate scope difference quarantined: {other:?}"),
    }
    let same: BTreeMap<String, String> = pops
        .keys()
        .map(|k| (k.clone(), "class_i".to_owned()))
        .collect();
    let unproved = unit::observe(&inv, &candidate, &same, false, None).expect("observe");
    let out = unit::judge(&unproved, &th, None);
    eprintln!("unit_scope_discrepancy: common support unproved -> {out:?}");
    assert!(
        matches!(out, IdentityOutcome::Discrepancy { .. }),
        "{out:?}"
    );
}

// ---------- 11-14 ----------

#[test]
fn vintage_frozen() {
    let check = vintage_case(true);
    eprintln!("vintage_frozen: updated advances, period stays 2023-04-01 -> {check:?}");
    let since = drift::civil_date("2023-04-01").expect("date");
    assert_eq!(
        check,
        DriftCheck::Frozen { since },
        "a stale series looks fresh"
    );
    let control = vintage_case(false);
    eprintln!("vintage_frozen: period advances to 2023-05-01 -> {control:?}");
    match control {
        DriftCheck::Clear { stat } => assert_eq!(stat.value, DriftValue::Count(30)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn location_301_relocate() {
    let (check, relocation) = location_case(true);
    eprintln!("location_301_relocate: 301 to a new host -> {check:?}, {relocation:?}");
    assert_eq!(check, DriftCheck::Relocate { notice: notice() });
    assert_eq!(
        relocation,
        Some(Relocation::Migrate {
            to: Some("https://new-portal.example.net/data/ep724/weekly.csv".into())
        })
    );
    let (control, none) = location_case(false);
    eprintln!("location_301_relocate: same-host 302 -> {control:?}");
    assert!(matches!(control, DriftCheck::Clear { .. }) && none.is_none());
}

#[test]
fn location_403_manual() {
    let f = fixture!("location/attrapi_403.json");
    let probe: drift::location::LocationProbe =
        serde_json::from_value(f["probe"].clone()).expect("probe");
    let (check, relocation) = drift::location::check(&probe, notice());
    eprintln!("location_403_manual: 403 -> {check:?}, {relocation:?}");
    assert_eq!(check, DriftCheck::Relocate { notice: notice() });
    match relocation {
        Some(Relocation::Manual(AccessMode::ManualAcquisition { instructions })) => {
            assert!(instructions.contains(&probe.url) && instructions.contains("403"))
        }
        other => panic!("a blocked source keeps polling: {other:?}"),
    }
}

#[test]
fn restamp_stale_unchanged() {
    let check = restamp_case(true);
    eprintln!("restamp_stale_unchanged: revisiondate advances, rows reordered -> {check:?}");
    assert_eq!(
        check,
        DriftCheck::StaleUnchanged,
        "a re-stamp passed as fresher"
    );
    let control = restamp_case(false);
    eprintln!("restamp_stale_unchanged: a cell changed too -> {control:?}");
    match control {
        DriftCheck::Clear { stat } => assert_eq!(stat.value, DriftValue::Count(1)),
        other => panic!("{other:?}"),
    }
}

// ---------- 15, 25, 26 ----------

fn heuristic() -> SemanticMonitorMode {
    SemanticMonitorMode::Heuristic {
        sensitivity_label: "planted".into(),
    }
}

fn semantic_pending() -> DriftCheck {
    DriftCheck::NotApplicable {
        reason: "semantic monitor is BD-0072.2".into(),
    }
}

#[test]
fn all_eight_keys_present() {
    let set = DetectorSet::frozen();
    let all: BTreeSet<DriftKind> = DriftKind::ALL.into_iter().collect();
    for candidate in [true, false] {
        let (checks, relocation) = seven(candidate);
        let report = set.assemble(checks, semantic_pending(), heuristic(), relocation, None);
        let keys: BTreeSet<DriftKind> = report.verdict.checks.keys().copied().collect();
        eprintln!(
            "all_eight_keys_present: candidate={candidate} keys={keys:?} detectors={:?}",
            report.verdict.detectors
        );
        assert_eq!(keys, all);
        assert_eq!(report.verdict.validate(), Ok(()));
        assert_eq!(report.verdict.detectors, set.version());
        let mut short = report.verdict.clone();
        short.checks.remove(&DriftKind::Restamp);
        assert_eq!(
            short.validate(),
            Err(vec![DriftKind::Restamp]),
            "a skipped detector passes"
        );
    }
    let (checks, _) = seven(true);
    assert!(matches!(checks.schema, DriftCheck::Quarantine { .. }));
    assert!(matches!(checks.identity, DriftCheck::Notice { .. }));
    assert!(matches!(checks.granularity, DriftCheck::Notice { .. }));
    assert!(matches!(checks.unit, DriftCheck::Quarantine { .. }));
    assert!(matches!(checks.vintage, DriftCheck::Frozen { .. }));
    assert!(matches!(checks.location, DriftCheck::Relocate { .. }));
    assert_eq!(checks.restamp, DriftCheck::StaleUnchanged);
}

#[test]
fn row_delta_input() {
    let th = Thresholds::frozen();
    let delta = RowDelta::new(7, nz(100), &th);
    eprintln!("row_delta_input: 7 of 100 rows unexplained -> {delta:?}");
    assert!(delta.flagged, "7% > 5%");
    let (checks, relocation) = seven(false);
    let report = DetectorSet::frozen().assemble(
        checks,
        semantic_pending(),
        heuristic(),
        relocation,
        Some(delta.clone()),
    );
    assert_eq!(
        report.row_delta,
        Some(delta),
        "the GATE-SRC-MIRROR input was dropped"
    );
    for (n, flagged) in [(5, false), (4, false), (6, true)] {
        let d = RowDelta::new(n, nz(100), &th);
        eprintln!("row_delta_input: {n}% -> flagged={}", d.flagged);
        assert_eq!(d.flagged, flagged, "{n}%");
    }
}

#[test]
fn detector_set_digest_frozen() {
    let frozen = Thresholds::frozen();
    assert_eq!(frozen.identity_max_ppm, 1_000);
    assert_eq!(
        (
            frozen.factor_band_pct,
            frozen.factor_min_share_pct,
            frozen.row_delta_pct
        ),
        (2, 10, 5)
    );
    let factors: Vec<(u64, u64)> = frozen
        .factors
        .iter()
        .map(|f| (f.numerator, f.denominator.get()))
        .collect();
    assert_eq!(
        factors,
        [
            (1_000, 1),
            (100, 1),
            (5_280, 1),
            (1_609_344, 1_000_000),
            (90_718_474, 100_000_000),
            (220_462, 100_000)
        ]
    );
    let v0 = DetectorSetVersion::of(&frozen);
    assert_eq!(
        v0,
        DetectorSetVersion::of(&Thresholds::frozen()),
        "deterministic"
    );
    eprintln!("detector_set_digest_frozen: DetectorSetVersion {v0:?}");
    let mut variants: Vec<(String, Thresholds)> = Vec::new();
    let mut push = |name: String, edit: &dyn Fn(&mut Thresholds)| {
        let mut t = Thresholds::frozen();
        edit(&mut t);
        variants.push((name, t));
    };
    push("identity_max_ppm".into(), &|t: &mut Thresholds| {
        t.identity_max_ppm += 1
    });
    push("factor_band_pct".into(), &|t: &mut Thresholds| {
        t.factor_band_pct += 1
    });
    push("factor_min_share_pct".into(), &|t: &mut Thresholds| {
        t.factor_min_share_pct += 1
    });
    push("row_delta_pct".into(), &|t: &mut Thresholds| {
        t.row_delta_pct += 1
    });
    push("factor removed".into(), &|t: &mut Thresholds| {
        t.factors.pop();
    });
    for i in 0..frozen.factors.len() {
        push(format!("factor {i} numerator"), &|t: &mut Thresholds| {
            t.factors[i].numerator += 1
        });
        push(format!("factor {i} denominator"), &|t: &mut Thresholds| {
            t.factors[i].denominator = nz(t.factors[i].denominator.get() + 1)
        });
    }
    let mut seen = BTreeSet::from([format!("{v0:?}")]);
    for (name, t) in &variants {
        let v = DetectorSetVersion::of(t);
        eprintln!("detector_set_digest_frozen: {name} changed -> {v:?}");
        assert_ne!(v, v0, "{name} moved without a new version");
        assert!(
            seen.insert(format!("{v:?}")),
            "{name} collides with another variant"
        );
    }
}
